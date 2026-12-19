"""Activity actions in afk-core (stars, quests, wheel, shop, feats, wardrobe,
daily tasks) against the Python reference."""

import copy
import json
import random
import unittest
from unittest.mock import patch

from afk_sh import arena, daily, engine, events, native

HAVE = native.LIB.is_file() and native.has_action()


def saved(g):
    return json.dumps({k: v for k, v in g.items() if not k.startswith("_")}, ensure_ascii=False)


def clear():
    arena.fight.cache_clear()
    native._rates.cache_clear()


def base(**fields):
    g = engine.new()
    g.update(seed=7, stamp=1800000000, **fields)
    return g


def tasks(day, **counts):
    return dict(day=day, claimed=[], **counts)


def scenarios():
    today = daily.today()
    monday = daily.monday(today)
    out = []
    g = base()
    out.append(("fresh", g, [
        ("star_up", 0), ("star_up", 9), ("quest",), ("spins", 1), ("spins", 10), ("buy", 0, 0),
        *[("feat", j) for j in range(6)], ("wardrobe", 0, 0), ("wardrobe", 1, 0),
        ("task", 0, "tasks"), ("task", 0, "weekly"), ("task", 99, "tasks"), ("task", -1, "tasks"),
        ("act", "stars", 0, 0), ("act", "stars", 99, 0), ("act", "quest", 0, 0),
        ("act", "wheel", 0, 0), ("act", "shop", 0, 0), ("act", "feats", 1, 0),
        ("act", "wardrobe", 0, 1),
    ]))

    g = base(coins=320, best=40, record=40, frontier=40, kills=120000, spins=0)
    g["owned"] = list(range(8))
    g["shards"] = [45] * len(g["shards"])
    g["tally"].update(kills=30000, bosses=150, chests=1500)
    g["gear"][0][0] = engine.roll(20, 3, target=(0, 0), rng=random.Random(4))
    g["gear"][0][0][7]["level"] = 31
    out.append(("rich", g, [
        *[("star_up", h) for h in (0, 0, 0, 0, 0, 0, 1, 2)],
        *[("quest",)] * 7,
        *[("feat", j) for j in range(6)], ("feat", 0), ("feat", 0), ("feat", 3), ("feat", 3),
        *[("spins", 10)] * 12, *[("spin",)] * 40,
        *[("buy", j, 3) for j in range(0, 30, 3)], ("buy", 0, 3), ("buy", 99, 0),
        ("wardrobe", 1, 0), ("wardrobe", 2, 0), ("wardrobe", 0, 0), ("wardrobe", 1, 2),
        ("act", "stars", 2, 0), ("act", "wardrobe", 2, 1),
    ]))

    g = base(coins=4, pity=58)  # a new team has an empty slot for the unlocked hero
    out.append(("pity and empty slot", g, [("spins", 1), ("spins", 1), ("spins", 10)]))

    g = base(coins=200, pity=0)
    g["owned"] = list(range(len(g["owned"]) + 2))
    g.update(
        skins=[s["id"] for s in events.SKINS],
        titles=list(events.TITLES),
        pets=[10] * len(g["pets"]),
    )
    out.append(("everything unlocked", g, [*[("spins", 10)] * 20, ("spins", 5)]))

    g = base(coins=60, best=12)
    g["pets"] = [0] * len(g["pets"])
    for k in engine.PET_WHEEL:
        g["pets"][k] = 9
    g.pop("books", None)
    out.append(("pets near max, no books", g, [*[("spins", 10)] * 6, ("buy", 1, 0)]))

    every = {k: goal for k, _, goal, _ in daily.TASKS}
    weekly = {k: goal for k, _, goal, _ in daily.WEEKLY}
    g = base(frontier=33, difficulty=1)
    g["tasks"] = tasks(today, **every)
    g["week_tasks"] = tasks(monday, **weekly)
    out.append(("all tasks", g, [
        *[("task", i, "tasks") for i in range(len(daily.TASKS) + len(daily.MILESTONES) + 1)],
        *[("task", i, "tasks") for i in range(3)],
        *[("task", i, "weekly") for i in range(len(daily.WEEKLY) + 1)],
        ("task", 0, "weekly"), ("task", 2, "other"),
    ]))
    g = base()
    g["tasks"] = tasks("2000-01-01", kills=99)
    g["week_tasks"] = tasks(monday, kills=5, chests=40)
    out.append(("old day", g, [("task", 0, "tasks"), ("task", 0, "weekly"), ("task", 1, "weekly")]))
    g = base(omni=2)
    g["tasks"] = tasks(today, kills=30, chests=3)
    g.pop("books", None)
    out.append(("half tasks", g, [
        ("task", 0, "tasks"), ("task", 1, "tasks"), ("task", 7, "tasks"), ("task", 8, "tasks"),
    ]))
    return out


CALLS = {
    "star_up": events.star_up, "quest": events.finish_quest, "spins": events.spins,
    "buy": events.buy, "feat": events.feat, "wardrobe": lambda g, j, h: events.act(g, "wardrobe", j, h),
    "task": daily.claim_task, "act": events.act,
}


@unittest.skipUnless(HAVE, "build release core")
class Events(unittest.TestCase):
    def setUp(self):
        self.addCleanup(clear)
        state = random.getstate()
        self.addCleanup(random.setstate, state)

    def run_steps(self, g, steps, mode):
        clear()
        g = copy.deepcopy(g)
        random.seed(2026)
        rng = random.Random(77)
        out = []
        before = native.STATS.get("actions", 0)
        stops = dict(native.STATS["stops"])
        with patch.object(arena, "BACKEND", mode):
            for name, *args in steps:
                if name == "spin":
                    msg = events.spin(g, rng)
                else:
                    msg = CALLS[name](g, *args)
                last = list(events.LAST) if name in ("spins", "act") else None
                out.append((msg, copy.deepcopy(g), saved(g), last, random.getstate(), rng.getstate()))
        fell = {k: v - stops.get(k, 0) for k, v in native.STATS["stops"].items() if v != stops.get(k, 0)}
        return out, native.STATS.get("actions", 0) - before, fell

    def check(self, name, g, steps):
        """Python, rust and verify agree after every step; returns Rust calls."""
        expected, _, _ = self.run_steps(g, steps, "python")
        total = 0
        for mode in ("rust", "verify"):
            got, n, fell = self.run_steps(g, steps, mode)
            if mode == "rust":
                total = n
                self.assertFalse(fell, f"{name}: Python ran {fell}")
            for i, (want, have) in enumerate(zip(expected, got)):
                where = f"{name} {mode} step {i} {steps[i]}"
                self.assertEqual(want[0], have[0], where)
                self.assertIsNone(native.first_difference(want[1], have[1]), where)
                self.assertEqual(want[2:], have[2:], where)
        return total, expected

    def test_matrix(self):
        total = sum(self.check(*s)[0] for s in scenarios())
        self.assertGreater(total, 150)

    def test_rare_prizes(self):
        g = base(coins=40)
        g["owned"] = list(range(len(g["shards"])))
        steps = [("spins", 10)] * 4 + [("spin",)] * 4
        for prizes in ([(1, "title"), (1, "superskin")], [(1, "title")], [(3, "pet"), (1, "relic")]):
            with patch.object(events, "PRIZES", prizes):
                _, out = self.check(f"only {prizes}", g, steps)
            text = " ".join(h[0] for h in out[-1][1]["history"])
            self.assertIn(("Danh hiệu" if prizes[0][1] == "title" else "THÚ"), text)

    def test_prizes_cover_branches(self):
        seen = set()
        for _name, g, steps in scenarios():
            got, _, _ = self.run_steps(g, steps, "rust")
            for msg, g, *_ in got:
                seen.update(p.split(" ")[0] for p in g["log"])
                seen.add(msg.split(" ")[0] if msg else "")
        for word in (
            "Vòng", "Mở", "Đã", "Cần", "Chưa", "Thành", "Dùng", "Bỏ", "Không", "★", "+1",
        ):
            self.assertIn(word, seen)
        text = " ".join(
            " ".join(h[0] for h in g["history"])
            for _name, g0, steps in scenarios()
            for _msg, g, *_ in self.run_steps(g0, steps, "rust")[0][-1:]
        )
        for word in ("Thần khí", "Skin", "THÚ", "TIẾN HÓA", "rương", "sách", "Trùng", "TƯỚNG"):
            self.assertIn(word, text)

    def test_relic_is_the_bag_object(self):
        g = base(coins=1, best=30)
        with patch.object(arena, "BACKEND", "rust"), patch.object(events, "PRIZES", [(1, "relic")]):
            stops = dict(native.STATS["stops"])
            msg = events.spins(g, 1)
        self.assertEqual(native.STATS["stops"], stops)
        self.assertIn("Thần khí", msg)
        item = g["bag"][-1]
        self.assertTrue(item[7]["unique"])
        self.assertEqual(item[2], 5)

    def test_patched_stream_runs_python(self):
        g = base(coins=5)
        rng = random.Random(1)
        with patch.object(arena, "BACKEND", "rust"), patch.object(rng, "choices", return_value=["books"]):
            stops = dict(native.STATS["stops"])
            self.assertEqual(events.spin(g, rng), "+3 sách kỹ năng")
        self.assertEqual(native.STATS["stops"].get("action-random:spin", 0),
                         stops.get("action-random:spin", 0) + 1)
        with patch.object(arena, "BACKEND", "rust"), patch("random.choices", return_value=["books"]):
            events.spins(g, 1)
        self.assertEqual(native.STATS["stops"].get("action-random:spins", 0),
                         stops.get("action-random:spins", 0) + 1)

    def test_patched_feat_runs_python(self):
        g = base()
        feats = list(events.FEATS)
        feats[0] = ("Hạ 1 quái", lambda g: 1, 1, feats[0][3])
        with patch.object(arena, "BACKEND", "rust"), patch.object(events, "FEATS", feats):
            stops = dict(native.STATS["stops"])
            self.assertIn("Thành tựu!", events.feat(g, 0))
        self.assertEqual(native.STATS["stops"].get("action-rejected:feat", 0),
                         stops.get("action-rejected:feat", 0) + 1)

    def test_fallback(self):
        g = base(coins=10)
        want = copy.deepcopy(g)
        msg = events.reference_buy(want, 0, 0)
        lib = native.library()
        with patch.object(arena, "BACKEND", "rust"), patch.object(lib, "afk_action", lambda p: None):
            self.assertEqual(events.buy(g, 0, 0), msg)
        self.assertIsNone(native.first_difference(want, g))
        g = base(coins=10)
        with patch.object(arena, "BACKEND", "rust"), self.assertRaises(IndexError):
            events.buy(g, len(events.shop(g)) - 1, 99)  # Python raises after paying, as before
        self.assertEqual(g["coins"], 7)

    def test_verify_catches_difference(self):
        g = base(coins=3)
        real = native.action

        def wrong(g, name, *args, **kw):
            done, msg = real(g, name, *args, **kw)
            g["coins"] += 1
            return done, msg

        with patch.object(arena, "BACKEND", "verify"), patch.object(native, "action", wrong):
            with self.assertRaisesRegex(AssertionError, r"g\['coins'\]"):
                events.buy(g, len(events.shop(g)) - 2, 0)


if __name__ == "__main__":
    unittest.main()
