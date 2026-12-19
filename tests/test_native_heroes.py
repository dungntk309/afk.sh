"""Hero actions in afk-core (skills, forms, breakthroughs) against the Python reference."""

import copy
import json
import unittest
from unittest.mock import patch

from afk_sh import arena, ascend, engine, forms, kits, native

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


def leveled(level, breaks=None, **fields):
    g = base(**fields)
    for h in range(len(g["level"])):
        g["level"][h] = g["peak"][h] = level
        g["breaks"][h] = level // 10 if breaks is None else breaks
    return g


SKILLS = [
    ("learn", 0, "a0"), ("learn", 0, "a1"), ("learn", 0, "a2"), ("learn", 0, "p0"),
    ("learn", 0, "p0"), ("learn", 0, "p3"), ("place", 0, "a1"), ("place", 0, "a1"),
    ("place", 0, "a1", True), ("place", 0, "p0"), ("place", 0, "p0"), ("place", 0, "p7"),
    ("choose", 0, "a0", 0, 1), ("choose", 0, "p0", 0, 0), ("choose", 0, "a0", 5, 0),
    ("reset", 0),
]


def scenarios():
    out = [("fresh", base(), SKILLS)]
    g = leveled(60, books=40, prisms=1, dust=200, kit_auto=False)
    steps = [("learn", 2, "a0")] * 14 + [("learn", 2, "a1")] * 4 + [
        ("learn", 2, "a2"), ("learn", 2, "a3"), ("learn", 2, "p0"), ("learn", 2, "p1"),
        ("place", 2, "a2"), ("place", 2, "a1"), ("place", 2, "a2"), ("place", 2, "a3"),
        ("choose", 2, "a0", 0, 0), ("choose", 2, "a0", 0, 0), ("choose", 2, "a0", 0, 1),
        ("choose", 2, "a0", 0, 2), ("choose", 2, "a0", 1, 1), ("choose", 2, "a0", 3, 0),
        ("choose", 2, "a0", 0, 9), ("reset", 2), ("reset", 2), ("reset", 2), ("reset", 2),
        ("learn", 2, "a0"),
    ]
    out.append(("skills at 60", g, steps))
    g = leveled(150, books=500, prisms=0)
    g["reborn"][4] = 2
    g["kit"][4]["lv"]["a0"] = 20
    g["kit"][4]["mods"]["a0"] = [0]
    out.append(("reborn skills", g, [
        ("learn", 4, "a0"), ("choose", 4, "a0", 3, 1), ("choose", 4, "a0", 3, 0),
        ("choose", 4, "a0", 1, 0), ("choose", 4, "a0", 0, 1), ("learn", 4, "a4"),
        ("learn", 4, "a5"), ("place", 4, "a4"), ("place", 4, "a5"), ("learn", 4, "p7"),
    ]))
    g = base()
    g.pop("books")
    out.append(("no book field", g, [("learn", 1, "a1"), ("learn", 1, "a1")]))

    g = leveled(1, breaks=0)
    g["breaks"][3] = 12
    g["breaks"][5] = 22
    g["reborn"][6] = 1
    out.append(("forms", g, [
        ("pin", 0, 0), ("pin", 0, 1), ("pin", 0, 4), ("pin", 3, 2), ("pin", 3, 2), ("pin", 3, 3),
        ("pin", 5, 3), ("pin", 5, 1), ("pin", 6, 4), ("pin", 6, 4), ("pin", 6, 0),
    ]))
    g = base()
    g.pop("form_pins", None)
    g["breaks"] = []
    out.append(("forms no breaks", g, [("pin", 0, 0), ("pin", 0, 2)]))

    g = base(gold=10**7, record=60, best=60, frontier=60, dust=450)
    g["seals"] = {"0:1": 40, "1:1": 3}
    g["personal"][0] = 400
    g["level"][0] = 10
    g["level"][1] = 9
    out.append(("breakthrough", g, [
        ("ascend", 0), ("ascend", 0), ("ascend", 1), ("ascend", 7), ("toggle_omni",),
        ("toggle_omni",), *[("trade_dust",)] * 7,
    ]))
    g = leveled(50, breaks=4, gold=10**8, record=100, best=100, frontier=100, omni=12)
    for h in range(len(g["level"])):
        g["personal"][h] = 10**6
        g["held"][h] = 4 * 10**6
    g["seals"] = {"0:1": 80}
    g["marks"] = [3, 3, 3, 3]
    g["shards"][0] = 4
    g["shards"][1] = 20
    out.append(("big milestone", g, [
        ("ascend", 0), ("ascend", 1), ("ascend", 0), ("toggle_omni",), ("ascend", 1),
    ]))
    g = leveled(200, breaks=19, gold=10**9, unlocked=1, souls=3)
    g["owned"] = list(range(10))
    g["seals"] = {"3:1": 30}
    g["marks"] = [40, 40, 40, 40]
    g["shards"] = [60] * 10
    g["soul_gems"] = {"1": 25}
    g["records"] = {"1": [60, 0]}
    out.append(("rebirth", g, [
        ("ascend", 2), ("ascend", 3), ("ascend", 2), ("ascend", 9),
    ]))
    g = leveled(30, breaks=2, gold=10**6, record=20, best=20, xp_tenths=7)
    g["seals"] = {"0:1": 10}
    g["held"][0] = 10**5
    g["log"] = ["x"]
    out.append(("held EXP", g, [("ascend", 0), ("ascend", 0)]))
    g = base(gold=10**6, best=40, record=40, dust=500)
    g["seals"] = {"0:1": 5}
    g["level"][0] = 10
    g["history"] = [["Kiếm Sĩ đột phá Lv10", 3]]
    g["omni_day"] = [ascend.datetime.date.today().isoformat(), 4]
    out.append(("repeat log", g, [("ascend", 0), ("trade_dust",), ("trade_dust",)]))
    g = leveled(100, books=0)
    g["kit"][1]["lv"]["p0"] = 10
    g["kit"][1]["pas"] = ["p0"]
    out.append(("passive cap", g, [("learn", 1, "p0"), ("learn", 1, "a0")]))
    g = leveled(50, breaks=4, gold=10, difficulty=1, best=3, depth=2)
    g["records"] = {"0": [12, 0]}
    g["seals"] = {"0:1": 1}
    g["shards"][0] = 2
    g["omni"] = 3
    out.append(("short of everything", g, [("ascend", 0), ("toggle_omni",), ("ascend", 0)]))
    g = leveled(520, breaks=51, gold=10**12, difficulty=4, best=30, depth=0, unlocked=4)
    g["reborn"] = [4] * 10
    g["seals"] = {"0:5": 100, "3:5": 100}
    g["marks"] = [100] * 4
    g["shards"] = [100] * 10
    out.append(("abyss", g, [("ascend", 0), ("ascend", 1), ("ascend", 0)]))
    return out


CALLS = {
    "learn": kits.learn, "place": kits.place, "choose": kits.choose, "reset": kits.reset,
    "pin": forms.pin, "ascend": ascend.advance, "toggle_omni": ascend.toggle_omni,
    "trade_dust": ascend.trade_dust,
}


def call(g, step):
    name, *args = step
    if name == "place" and len(args) == 3:
        return kits.place(g, *args[:2], quiet=args[2])
    return CALLS[name](g, *args)


@unittest.skipUnless(HAVE, "build release core")
class Heroes(unittest.TestCase):
    def setUp(self):
        self.addCleanup(clear)

    def run_steps(self, g, steps, mode):
        clear()
        g = copy.deepcopy(g)
        out = []
        before = native.STATS.get("actions", 0)
        stops = dict(native.STATS["stops"])
        with patch.object(arena, "BACKEND", mode):
            for step in steps:
                msg = call(g, step)
                out.append((msg, copy.deepcopy(g), saved(g)))
        fell = {k: v - stops.get(k, 0) for k, v in native.STATS["stops"].items() if v != stops.get(k, 0)}
        return out, native.STATS.get("actions", 0) - before, fell

    def test_matrix(self):
        total = 0
        for name, g, steps in scenarios():
            expected, _, _ = self.run_steps(g, steps, "python")
            for mode in ("rust", "verify"):
                got, n, fell = self.run_steps(g, steps, mode)
                if mode == "rust":
                    total += n
                    self.assertEqual(n, len(steps), f"{name}: Python ran {fell}")
                for i, (want, have) in enumerate(zip(expected, got)):
                    where = f"{name} {mode} step {i} {steps[i]}"
                    self.assertEqual(want[0], have[0], where)
                    self.assertIsNone(native.first_difference(want[1], have[1]), where)
                    self.assertEqual(want[2], have[2], where)
        self.assertGreater(total, 100)

    def test_messages_cover_branches(self):
        seen = set()
        for _name, g, steps in scenarios():
            got, _, _ = self.run_steps(g, steps, "rust")
            seen.update(msg.split(" ")[0] for msg, *_ in got if msg)
        for word in ("Thiếu:", "✦", "Đã", "Cần", "Hết", "Tháo", "Lắp", "Học", "Đủ", "Đang", "+1", "Tự"):
            self.assertIn(word, seen)

    def test_fallback(self):
        g = leveled(60, books=10)
        want = copy.deepcopy(g)
        msg = kits.reference_learn(want, 0, "a2")
        lib = native.library()
        with patch.object(arena, "BACKEND", "rust"), patch.object(lib, "afk_action", lambda p: None):
            self.assertEqual(kits.learn(g, 0, "a2"), msg)
        self.assertIsNone(native.first_difference(want, g))
        g = base()
        g["kit"] = g["kit"][:3]  # Python adds the missing rows
        want = copy.deepcopy(g)
        msg = kits.reference_place(want, 5, "a0")
        with patch.object(arena, "BACKEND", "rust"):
            stops = dict(native.STATS["stops"])
            self.assertEqual(kits.place(g, 5, "a0"), msg)
        self.assertEqual(native.STATS["stops"].get("action-rejected:place", 0),
                         stops.get("action-rejected:place", 0) + 1)
        self.assertIsNone(native.first_difference(want, g))

    def test_patched_rule_runs_python(self):
        g = leveled(60, books=10)
        with patch.object(arena, "BACKEND", "rust"), patch.object(kits, "cap", lambda *a: 99):
            stops = dict(native.STATS["stops"])
            kits.learn(g, 0, "a0")
        self.assertEqual(native.STATS["stops"].get("action:learn", 0),
                         stops.get("action:learn", 0) + 1)

    def test_verify_catches_difference(self):
        g = leveled(60, books=10)
        real = native.action

        def wrong(g, name, *args):
            done, msg = real(g, name, *args)
            g["books"] += 1
            return done, msg

        with patch.object(arena, "BACKEND", "verify"), patch.object(native, "action", wrong):
            with self.assertRaisesRegex(AssertionError, r"g\['books'\]"):
                kits.learn(g, 0, "a1")


if __name__ == "__main__":
    unittest.main()
