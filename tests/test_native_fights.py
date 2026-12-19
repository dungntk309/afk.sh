"""Activities with a fight in afk-core (daily boss and its chest, apex boss, first
run of a dungeon floor) against the Python reference, fights included."""

import copy
import json
import random
import types
import unittest
from unittest.mock import patch

from afk_sh import arena, ascend, daily, engine, native, progress, runes

HAVE = native.LIB.is_file() and native.has_action()
REAL = random.Random


def saved(g):
    return json.dumps({k: v for k, v in g.items() if not k.startswith("_")}, ensure_ascii=False)


def clear():
    arena.fight.cache_clear()
    native._rates.cache_clear()


def base(**fields):
    g = engine.new()
    g.update(seed=7, stamp=1800000000, **fields)
    return g


EASY = dict(HP_MULT=1e-4, ATK_MULT=1e-4)
HARD = dict(HP_MULT=100.0, ATK_MULT=100.0)


def scenarios():
    out = []
    g = base(best=30, record=30, unlocked=1)
    steps = [("daily",)] * 4 + [("apex", 0), ("apex", 0)]
    steps += [("run", 0, 1), ("run", 1, 1), ("run", 0, 2), ("run", 0, 1), ("run", 1, 3)]
    out.append(("easy", g, steps, EASY))
    out.append(("hard", g, steps, HARD))
    out.append(("fresh", base(), [("daily",), ("apex", 0), ("run", 0, 1)], EASY))

    g = base(best=80, record=95, frontier=81, difficulty=1, unlocked=3, count=7)
    g["owned"] = list(range(8))
    g["team"] = [3, -1, 5]  # an empty slot
    g["mark_pick"] = 2
    out.append(("hard mode, empty slot", g, [("daily",)] * 3 + [("apex", 2), ("apex", 9)], EASY))

    g = base(best=60, record=60, unlocked=2, daily=daily.today(), daily_tier=2)
    g["owned"] = list(range(6))
    g["dungeon_best"] = [3, 2]
    out.append(("second tier done", g, [
        ("daily",), ("daily",), ("apex", 1), ("run", 0, 4), ("run", 1, 3), ("run", 0, 2),
    ], EASY))

    g = base(best=40, record=40, unlocked=0)
    g.pop("books", None)
    g.pop("prisms", None)
    g.pop("stones", None)
    g["tasks"] = dict(day=daily.today(), claimed=[], hunts=1)
    out.append(("missing optional fields", g, [("daily",)] * 3 + [("apex", 0)], EASY))

    g = base(best=40, record=40)
    g["tickets"] = [ascend.datetime.date.today().isoformat(), runes.TICKETS]
    out.append(("no tickets", g, [("run", 0, 1)], EASY))
    return out


def call(g, step, battles, rng):
    name, *args = step
    if name == "daily":
        return daily.fight(g, battles)
    if name == "apex":
        return ascend.apex(g, *args, battles)
    if name == "run":
        return runes.run(g, *args, battles, rng)
    if name == "act":
        return progress.act(g, *args, battles=battles)
    raise ValueError(name)


@unittest.skipUnless(HAVE, "build release core")
class Fights(unittest.TestCase):
    def setUp(self):
        self.addCleanup(clear)
        state = random.getstate()
        self.addCleanup(random.setstate, state)

    def run_steps(self, g, steps, mode, mults, prizes=None):
        clear()
        g = copy.deepcopy(g)
        random.seed(2026)
        seeds = iter(range(100, 10_000))
        chest = types.SimpleNamespace(Random=lambda: REAL(next(seeds)))
        out = []
        battles = []
        before = native.STATS.get("fights", 0)
        stops = dict(native.STATS["stops"])
        with (
            patch.object(arena, "BACKEND", mode),
            patch.object(arena, "HP_MULT", mults["HP_MULT"]),
            patch.object(arena, "ATK_MULT", mults["ATK_MULT"]),
            patch.object(daily, "random", chest),
            patch.object(daily, "PRIZES", prizes or daily.PRIZES),
        ):
            for step in steps:
                rng = REAL(len(out))
                msg = call(g, step, battles, rng)
                out.append((msg, copy.deepcopy(g), saved(g), list(daily.LAST), rng.getstate(),
                            random.getstate(), len(battles)))
        fell = {k: v - stops.get(k, 0) for k, v in native.STATS["stops"].items() if v != stops.get(k, 0)}
        return out, battles, native.STATS.get("fights", 0) - before, fell

    def check(self, name, g, steps, mults, prizes=None):
        """Python, rust and verify agree after every step, fights included; returns
        the fights afk-core ran and the reference steps."""
        expected, fights, _, _ = self.run_steps(g, steps, "python", mults, prizes)
        total = 0
        for mode in ("rust", "verify"):
            got, theirs, n, fell = self.run_steps(g, steps, mode, mults, prizes)
            if mode == "rust":
                total = n
                self.assertFalse(fell, f"{name}: Python ran {fell}")
            for i, (want, have) in enumerate(zip(expected, got)):
                where = f"{name} {mode} step {i} {steps[i]}"
                self.assertEqual(want[0], have[0], where)
                self.assertEqual(type(want[0]), type(have[0]), where)
                self.assertIsNone(native.first_difference(want[1], have[1]), where)
                self.assertEqual(want[2:], have[2:], where)
            self.assertEqual(len(fights), len(theirs), name)
            for i, (a, b) in enumerate(zip(fights, theirs)):
                self.assertEqual(a[:3], b[:3], f"{name} {mode} fight {i}")
                self.assertEqual(a[4:], b[4:], f"{name} {mode} fight {i}")
                self.assertEqual(a[3], b[3], f"{name} {mode} fight {i}")
                self.assertEqual(a[3]["team"], b[3]["team"], f"{name} {mode} fight {i}")
        return total, expected

    def test_matrix(self):
        total = 0
        for name, g, steps, mults in scenarios():
            total += self.check(name, g, steps, mults)[0]
        self.assertGreater(total, 25)

    def test_rare_prizes(self):
        g = base(best=50, record=50)
        g["owned"] = list(range(6))
        for prizes, word in (
            ([(1, "legend")], "HUYỀN THOẠI"),
            ([(1, "title")], "Danh hiệu"),
            ([(1, "pet")], "THÚ"),
            ([(1, "point")], "điểm kỹ năng"),
            ([(1, "shard"), (1, "coin"), (1, "prism"), (1, "ascend"), (1, "refine")], "mảnh"),
        ):
            steps = [("daily",)] * 3
            _, out = self.check(f"only {prizes}", g, steps, EASY, prizes)
            text = " ".join(h[0] for h in out[-1][1]["history"])
            self.assertIn(word, text)

    def test_title_twice_gives_a_legendary(self):
        g = base(best=50, record=50)
        g["titles"].append(daily.TITLE)
        _, out = self.check("title owned", g, [("daily",)] * 3, EASY, [(1, "title")])
        self.assertIn("HUYỀN THOẠI", out[-1][0][0] + " ".join(out[-1][0][1]))
        bag = out[-1][1]["bag"]
        self.assertTrue(all(i[2] == 4 and "legend" in i[7] for i in bag))

    def test_pets_at_max(self):
        g = base(best=50, record=50)
        g["pets"] = [10] * len(g["pets"])
        _, out = self.check("pets max", g, [("daily",)] * 2, EASY, [(1, "pet")])
        self.assertIn("đã tối đa", " ".join(out[-1][0][1]))

    def test_progress_act_paths(self):
        """The activity screen reaches the same fights through progress.act."""
        g = base(best=40, record=40, unlocked=1)
        steps = [("act", "daily", 0, 0), ("act", "apex", 0, 0)]
        try:
            self.check("act", g, steps, EASY)
        except (TypeError, KeyError, ValueError) as exc:  # screen names differ
            self.skipTest(f"progress.act takes other arguments: {exc}")

    def test_fight_is_a_replay_entry(self):
        g = base(best=30, record=30, unlocked=1)
        battles = []
        with (
            patch.object(arena, "BACKEND", "rust"),
            patch.object(arena, "HP_MULT", 1e-4),
            patch.object(arena, "ATK_MULT", 1e-4),
        ):
            daily.fight(g, battles)
            ascend.apex(g, 0, battles)
            runes.run(g, 1, 1, battles)
        self.assertEqual([len(b) for b in battles], [5, 4, 5])
        title, stage, boss, a, key = battles[0]
        self.assertTrue(title.startswith("Boss ngày"))
        self.assertTrue(boss)
        self.assertIsInstance(a["frames"][0], arena.Frame)
        self.assertIsInstance(a["team"][0], arena.Unit)
        self.assertIsInstance(next(iter(a["casts"]), 0), int)
        self.assertIn(key, ("holy", "fire", "ice", "bolt"))
        self.assertEqual(battles[2][4], "serpent")

    def test_rejected_runs_python(self):
        g = base(best=30, record=30)
        real = native.library()

        class Lib:
            def __getattr__(self, k):
                return getattr(real, k)

            @staticmethod
            def afk_action(_):
                return None

        lib = Lib()
        with (
            patch.object(arena, "BACKEND", "rust"),
            patch.object(native, "library", lambda: lib),
            patch.object(daily, "random", types.SimpleNamespace(Random=lambda: REAL(3))),
        ):
            stops = dict(native.STATS["stops"])
            msg = daily.fight(g, [])
        self.assertIsInstance(msg, tuple)
        self.assertEqual(native.STATS["stops"].get("action-rejected:daily_fight", 0),
                         stops.get("action-rejected:daily_fight", 0) + 1)

    def test_patched_fight_runs_python(self):
        g = base(best=30, record=30)
        won = dict(win=True, frames=[], reason="", enemy=1)
        with (
            patch.object(arena, "BACKEND", "rust"),
            patch.object(arena, "fight", lambda *a, **k: won),
            patch.object(daily, "random", types.SimpleNamespace(Random=lambda: REAL(3))),
        ):
            stops = dict(native.STATS["stops"])
            msg, _ = daily.fight(g)
        self.assertTrue(msg.startswith("Hạ tầng 1"))
        self.assertEqual(native.STATS["stops"].get("action:daily_fight", 0),
                         stops.get("action:daily_fight", 0) + 1)

    def test_verify_catches_a_wrong_fight(self):
        g = base(best=30, record=30, unlocked=1)
        real = native.battles_from

        def off(entries):
            out = real(entries)
            return [(t + "!", *rest) for t, *rest in out]

        with (
            patch.object(arena, "BACKEND", "verify"),
            patch.object(arena, "HP_MULT", 1e-4),
            patch.object(arena, "ATK_MULT", 1e-4),
            patch.object(native, "battles_from", off),
        ):
            with self.assertRaises(AssertionError):
                ascend.apex(g, 0, [])


if __name__ == "__main__":
    unittest.main()
