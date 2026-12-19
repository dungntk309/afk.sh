"""Player actions in afk-core against the Python reference, one command at a time."""

import copy
import json
import unittest
from unittest.mock import patch

from afk_sh import arena, engine, native

HAVE = native.LIB.is_file() and native.has_action()


def saved(g):
    return json.dumps({k: v for k, v in g.items() if not k.startswith("_")}, ensure_ascii=False)


def clear():
    arena.fight.cache_clear()
    native._rates.cache_clear()


def base(seed=7, **fields):
    g = engine.new()
    g.update(seed=seed, stamp=1800000000, **fields)
    return g


def stocked(seed, level=30, recycle=False):
    import random

    state = random.getstate()
    random.seed(seed)
    try:
        g = base(seed=seed, recycle=recycle)
        g["chests"] = {"12:2": 30, "8:1": 20, "30:3": 4}
        for h in g["owned"]:
            g["level"][h] = level
            g["breaks"][h] = level // 10
        engine.open_boxes(g, 54)
    finally:
        random.setstate(state)
    return g


def scenarios():
    out = []
    g = stocked(3)
    out.append(("gear", g, [
        ("equip", 0), ("equip", 3), ("equip", 3), ("equip_best",), ("equip_best",),
        ("salvage", {0, 1, 2}), ("salvage", None), ("salvage", set()),
    ]))
    g = stocked(4, level=9)
    g["bag"][1][7]["locked"] = True
    g["bag"][2].append({"level": 2, "stars": 1, "runes": []})
    out.append(("low level", g, [("equip", 0), ("equip_best",), ("salvage", None)]))
    g = stocked(5, level=40)
    engine.equip_best(g)
    for h in g["owned"]:
        g["level"][h] = 5  # worn items now ask for more than the hero has
    g["filter"] = 3
    out.append(("attune", g, [("equip_best",), ("equip", 0), ("salvage", None)]))
    g = base(recycle=True, filter=2)
    g["chests"] = {"12:2": 30, "8:1": 20, "30:3:1": 4, "1:0": 3, "1:0:1": 2, "120:4": 2}
    for h in g["owned"]:
        g["level"][h] = 30
    out.append(("boxes", g, [
        ("open_boxes", 0), ("open_boxes", 25), ("open_boxes", 10, True), ("equip_best",),
        ("open_boxes", 100, True), ("open_boxes", 5),
    ]))
    g = stocked(8, level=60, recycle=True)
    engine.equip_best(g)
    g["chests"] = {"40:3": 12, "41:2": 8}
    g["filter"] = 4
    g["tasks"] = {"day": "2999-01-01", "claimed": []}
    out.append(("recycle geared", g, [("open_boxes", 15), ("open_boxes", 15, True)]))
    g = stocked(12, level=20)
    g["chests"] = {"5:0": 120, "15:1": 60}
    engine.open_boxes(g, 180)
    groups = {}
    for n, i in enumerate(g["bag"]):
        groups.setdefault(tuple(i[:3]), []).append(n)
    trio = [ns for ns in groups.values() if len(ns) >= 3]
    first = trio[0][0]
    g["bag"][trio[1][1]][7]["locked"] = True
    g["bag"][trio[2][0]][7].pop("source_level", None)
    g["bag"][trio[2][1]][7]["source_level"] = 0
    out.append(("fuse", g, [
        ("fuse_items", first), ("fuse_items", 0), ("fuse_items", trio[1][0]),
        ("fuse_items", trio[2][0], set(trio[2])), ("fuse_items", 5, {5}),
        *[("fuse_items", n) for n in range(0, 40, 3)],
    ]))
    g = base()
    g["bag"] = [[1, 0, 5, 30, 50, {}, ""], [1, 0, 1, 3, 1, {}, ""], [1, 0, 1, 3, 1, {}, ""],
                [1, 0, 1, 3, 1, {}, ""]]
    out.append(("fuse legacy", g, [("fuse_items", 0), ("fuse_items", 1), ("fuse_items", 0)]))
    g = stocked(9)
    g["rune_bag"] = []
    engine.equip_best(g)
    g["chests"] = {"20:2": 6}
    out.append(("boxes with runes", g, [("open_boxes", 6, True)]))
    g = stocked(6)
    g["rune_bag"] = []
    out.append(("rune lists", g, [("equip", 2), ("equip_best",), ("upgrade", 0, True)]))
    g = base()
    out.append(("fresh", g, [
        ("claim",), ("upgrade", 0, False), ("upgrade", 1, True), ("rune", 0), ("fuse_keys",),
        ("changed",),
    ]))
    g = base(gold=10**7, xp=10**7, dust=5000)
    g["pending"].update(gold=50, xp=7, coins=2, chests={"3:1": 2, "1:0": 1})
    g["chests"]["3:1"] = 1
    out.append(("rich", g, [
        ("claim",), ("claim",), ("upgrade", 0, True), ("upgrade", 0, True), ("upgrade", 1, False),
        *[("rune", i) for i in (0, 1, 2, 3, 4, 0, 0, 0)],
    ]))
    g = base(gold=10**9, xp=10**9, dust=10**6, record=40, best=39, frontier=40, stage=12)
    for h in g["owned"]:
        g["level"][h] = 60
        g["breaks"][h] = 9
    g["elapsed"] = 3.5
    g["keys"] = {"3": 2, "7": 1, "40": 1, "12": 4}
    out.append(("mid game", g, [
        ("upgrade", 0, True), ("upgrade", 1, True), *[("rune", 2)] * 6, ("fuse_keys",),
        ("fuse_keys",), ("fuse_keys",), ("changed",),
    ]))
    for p in range(5):
        g = base(gold=10**8, xp=10**8, record=30, best=30, frontier=31, priority=p)
        for h in g["owned"]:
            g["level"][h] = 45
            g["breaks"][h] = 4
        g["keys"] = {"31": 1}
        out.append((f"priority {p}", g, [("changed",), ("upgrade", 0, True)]))
    g = base(pin=4, frontier=9, best=8)
    out.append(("pinned", g, [("changed",)]))
    g = base(boss=True, stage=1)
    out.append(("in boss fight", g, [("changed",), ("upgrade", 0, True)]))
    g = base(gold=10**6, xp=10**6, kit_auto=False)
    out.append(("manual skills", g, [("upgrade", 0, True)]))
    g = base(gold=10**6, xp=10**6)
    g["snapshot"] = engine.encounter(g)["team"]
    g["elapsed"] = 1.25
    out.append(("fight in progress", g, [("upgrade", 1, True), ("rune", 0)]))
    g = base(dust=10**6, runes=[19, 20, 0, 0, 0], record=100, best=100)
    out.append(("rune caps", g, [("rune", 0), ("rune", 1), ("rune", 0)]))
    g = base()
    g.pop("keys", None)
    out.append(("no key store", g, [("fuse_keys",)]))
    return out


def call(g, step):
    name, *args = step
    if name == "open_boxes" and len(args) == 2:
        return engine.open_boxes(g, args[0], ranked=args[1])
    return getattr(engine, name)(g, *args)


@unittest.skipUnless(HAVE, "build release core")
class Actions(unittest.TestCase):
    def setUp(self):
        self.addCleanup(clear)

    def run_steps(self, g, steps, mode):
        clear()
        g = copy.deepcopy(g)
        out = []
        before = native.STATS.get("actions", 0)
        import random

        state = random.getstate()
        random.seed(11)
        try:
            with patch.object(arena, "BACKEND", mode):
                for step in steps:
                    msg = call(g, step)
                    out.append((msg, copy.deepcopy(g), saved(g), random.getstate()))
        finally:
            random.setstate(state)
        return out, native.STATS.get("actions", 0) - before

    def test_matrix(self):
        total = 0
        for name, g, steps in scenarios():
            expected, _ = self.run_steps(g, steps, "python")
            for mode in ("rust", "verify"):
                got, n = self.run_steps(g, steps, mode)
                if mode == "rust":
                    total += n
                for i, (want, have) in enumerate(zip(expected, got)):
                    where = f"{name} {mode} step {i} {steps[i]}"
                    self.assertEqual(want[0], have[0], where)
                    self.assertIsNone(native.first_difference(want[1], have[1]), where)
                    self.assertEqual(want[2], have[2], where)
                    self.assertEqual(want[3], have[3], where + " random")
        self.assertGreater(total, 40)

    def test_snapshot_object_kept(self):
        g = base(gold=10, xp=10)
        g["snapshot"] = snap = engine.encounter(g)["team"]
        with patch.object(arena, "BACKEND", "rust"):
            engine.claim(g)
        self.assertIs(g["snapshot"], snap)

    def test_fallback(self):
        g = base(gold=10**6, xp=10**6)
        want = copy.deepcopy(g)
        msg = engine.reference_upgrade(want, 0, True)
        lib = native.library()
        with patch.object(arena, "BACKEND", "rust"), patch.object(lib, "afk_action", lambda p: None):
            self.assertEqual(engine.upgrade(g, 0, True), msg)
        self.assertIsNone(native.first_difference(want, g))
        g = base(gold=2**70)
        with patch.object(arena, "BACKEND", "rust"):
            stops = dict(native.STATS["stops"])
            engine.claim(g)
        self.assertGreater(native.STATS["stops"].get("action-input:claim", 0),
                           stops.get("action-input:claim", 0))

    def test_verify_catches_difference(self):
        g = base(gold=10**6, xp=10**6)
        real = native.action

        def wrong(g, name, *args):
            done, msg = real(g, name, *args)
            g["xp"] += 1
            return done, msg

        with patch.object(arena, "BACKEND", "verify"), patch.object(native, "action", wrong):
            with self.assertRaisesRegex(AssertionError, r"g\['xp'\]"):
                engine.upgrade(g, 0, True)
