"""Gear actions in afk-core (forge, rune sockets, rune bag, dungeon sweeps)
against the Python reference."""

import copy
import json
import random
import unittest
from unittest.mock import patch

from afk_sh import arena, engine, forge, native, runes

HAVE = native.LIB.is_file() and native.has_action()


def saved(g):
    return json.dumps({k: v for k, v in g.items() if not k.startswith("_")}, ensure_ascii=False)


def clear():
    arena.fight.cache_clear()
    native._rates.cache_clear()


def item(stage, tier, hero, slot, seed, rarity=None, **meta):
    i = engine.roll(stage, tier, target=(hero, slot), rng=random.Random(seed))
    if rarity is not None:
        i[2] = rarity
    i[7].update(meta)
    return i


def bag_runes(n, seed, grades=(1, 2, 3, 4, 5, 6)):
    rng = random.Random(seed)
    out = [runes.roll(grades[k % len(grades)], rng) for k in range(n)]
    out.append(runes.roll(6, rng, runes.SKILL))
    return out


def base(**fields):
    g = engine.new()
    g.update(seed=7, stamp=1800000000, **fields)
    return g


def scenarios():
    out = []

    # Enhance, stars, lock, rarity work and lines on items in the bag and worn.
    g = base(dust=400, record=60, best=60, frontier=60)
    g["stones"] = [3, 2, 3, 2]
    g["bag"] = [
        item(40, 2, 0, 1, 1, rarity=3),
        item(40, 2, 0, 1, 2, rarity=3),  # duplicates for stars
        item(40, 2, 0, 1, 3, rarity=3),
        item(40, 2, 1, 4, 4, rarity=4),
        item(20, 1, 0, 1, 5, rarity=1),
    ]
    g["gear"][0][0] = item(40, 2, 0, 0, 6, rarity=2)
    steps = [
        ("forge", ["bag", 0], 1), ("forge", ["bag", 0], 1), ("forge", ["bag", 0], 2),
        ("forge", ["bag", 0], 2), ("forge", ["bag", 1], 2), ("forge", ["bag", 0], 0),
        ("forge", ["bag", 0], 1), ("forge", ["bag", 0], 0), ("forge", ["bag", 0], 3),
        ("forge", ["bag", 0], 3), ("forge", ["bag", 0], 4), ("forge", ["bag", 0], 4),
        ("forge", ["bag", 0], 4), ("forge", ["bag", 0], 4), ("forge", ["bag", 0], 4),
        ("forge", ["bag", 0], 9), ("forge", ["bag", 0], 9), ("forge", ["bag", 0], 9),
        ("forge", ["bag", 0], 14), ("forge", ["bag", 0], 14), ("forge", ["bag", 0], 14),
        ("forge", ["gear", 0, 0], 1), ("forge", ["gear", 0, 0], 3), ("forge", ["gear", 0, 0], 3),
        ("forge", ["gear", 0, 0], 3), ("forge", ["gear", 0, 0], 4), ("forge", ["bag", 1], 3),
        ("forge", ["bag", 1], 2), ("forge", ["bag", 2], 2), ("forge", ["bag", 1], 1),
        ("forge", ["bag", 0], -1),
    ]
    out.append(("forge", g, steps))

    # Old items: 5 and 7 fields get their meta, stars with nothing to use.
    g = base(dust=50)
    old = item(10, 1, 1, 2, 7)[:5]
    seven = item(10, 1, 1, 2, 8)[:7]
    g["bag"] = [old, seven, item(10, 1, 1, 2, 9)]
    g["stones"] = [0, 0, 0, 0]
    out.append(("old items", g, [
        ("forge", ["bag", 0], 1), ("forge", ["bag", 1], 2), ("forge", ["bag", 2], 2),
        ("forge", ["bag", 0], 3), ("forge", ["bag", 0], 4), ("forge", ["bag", 0], 5),
        ("forge", ["bag", 0], 7),
    ]))

    # A stronger copy blocks stars on the weaker one.
    g = base(dust=100)
    g["bag"] = [item(10, 2, 4, 2, 50, rarity=2), item(90, 2, 4, 2, 51, rarity=2)]
    out.append(("stronger copy", g, [("forge", ["bag", 0], 2), ("forge", ["bag", 1], 2)]))

    # Ascend to the top with pity, passive line, album, many lines; no stones key.
    g = base(dust=1)
    g.pop("stones")
    g["bag"] = [item(80, 3, 0, 5, 10, rarity=1)]
    steps = [("forge", ["bag", 0], 3), ("forge", ["bag", 0], 1)]
    g2 = copy.deepcopy(g)
    g2["dust"] = 10**4
    g2["stones"] = [10, 10, 40, 10]
    steps2 = [("forge", ["bag", 0], 3)] * 30 + [("forge", ["bag", 0], 6)] * 3
    out.append(("no stones", g, steps))
    out.append(("ascend to top", g2, steps2))

    # Max level and stars, refine to the cap, dust instead of a stone.
    g = base(dust=10**4)
    g["stones"] = [0, 0, 0, 12]
    top = item(60, 3, 2, 3, 11, rarity=2, level=30, stars=5)
    g["bag"] = [top]
    first = next(iter(top[5]))
    top[5][first] = round(forge.items["affixes"][first][2] * 1.5)  # a big roll, at the cap
    refine = 4 + 2 * len(top[5])
    out.append(("caps", g, [
        ("forge", ["bag", 0], 1), ("forge", ["bag", 0], 2), ("forge", ["bag", 0], refine),
        *[("forge", ["bag", 0], refine + 1)] * 3, ("forge", ["bag", 0], 4),
        ("forge", ["bag", 0], 5),
    ]))

    # forge.ascend called directly with its own stream (as daily.legendary does).
    g = base()
    g["stones"] = [0, 0, 6, 0]
    g["bag"] = [item(50, 3, 3, 6, 12, rarity=2, pity=10)]
    out.append(("direct ascend", g, [("ascend", ["bag", 0], s) for s in range(6)]))

    # Rune sockets from forge.apply, runes.put_in/take_out and runes.auto.
    g = base(gold=10**8, dust=10**5)
    g["team"] = [0, 1, -1]
    for s in range(4):
        g["gear"][0][s] = item(40, 2, 0, s, 20 + s, rarity=s + 2)
        g["gear"][1][s] = item(40, 2, 1, s, 30 + s, rarity=5 - s)
    g["gear"][1][5] = item(40, 2, 1, 5, 40, rarity=0)
    g["bag"] = [item(40, 2, 2, 1, 41, rarity=4)]
    g["rune_bag"] = bag_runes(14, 3)
    n = len(g["gear"][0][1][5])
    steps = [
        ("forge", ["gear", 0, 1], 4 + 3 * n), ("forge", ["gear", 0, 1], 4 + 3 * n),
        ("forge", ["gear", 0, 1], 5 + 3 * n), ("forge", ["gear", 0, 1], 4 + 3 * n),
        ("take", ["gear", 1, 0], 0), ("put", ["gear", 1, 0], 0), ("put", ["gear", 1, 5], 0),
        *[("enhance", ["rune_bag", 3], k) for k in range(6)], ("enhance", ["rune_bag", 0], 1),
        ("auto",), ("auto",), ("put", ["gear", 0, 0], 0), ("take", ["gear", 0, 3], 1),
        ("take", ["bag", 0], 0), ("put", ["bag", 0], 0),
        *[("enhance", ["gear", 0, 3, 0], k) for k in range(11)],
        ("enhance", ["gear", 1, 0, 1], 2), ("salvage", 2), ("salvage", 4), ("auto",),
    ]
    out.append(("sockets", g, steps))

    # Enhance short of gold, then of dust; salvage of an empty bag.
    g = base(gold=2000, dust=4)
    g["rune_bag"] = bag_runes(3, 5, grades=(3,))
    out.append(("rune costs", g, [
        ("enhance", ["rune_bag", 0], 1), ("enhance", ["rune_bag", 1], 1), ("salvage", 2),
        ("salvage", 3), ("salvage", 6), ("auto",),
    ]))

    # Salvage a bag of mixed grades, skill runes kept.
    g = base(dust=3)
    g["rune_bag"] = bag_runes(18, 7) + bag_runes(4, 8, grades=(1, 2))
    out.append(("salvage", g, [("salvage", 1), ("salvage", 2), ("salvage", 5), ("salvage", 6)]))

    # Dungeon sweeps on cleared floors, both dungeons, until the tickets run out.
    g = base(difficulty=2)
    g["dungeon_best"] = [10, 7]
    g["seals"] = {"0:3": 1}
    steps = [("run", 0, f, 100 + f) for f in (1, 4, 6, 9, 10)] + [
        ("run", 1, f, 200 + f) for f in (1, 3, 5, 7)
    ] + [("run", 0, 0, 1), ("run", 0, 11, 1), ("run", 1, 9, 1), ("run", 0, 10, 300)]
    out.append(("dungeon sweeps", g, steps))
    g = base()
    g["dungeon_best"] = [10, 10]
    g["tickets"] = ["2001-01-01", 10]
    out.append(("stale tickets", g, [("run", 0, 10, s) for s in range(12)]))
    g = base(difficulty=4)
    g["dungeon_best"] = [0, 10]
    out.append(("seal dungeon", g, [("run", 1, 10 - s % 10, 400 + s) for s in range(11)]))
    return out


def item_at(g, spot):
    if spot[0] == "gear":
        return g["gear"][spot[1]][spot[2]]
    return g["bag"][spot[1]]


def rune_at(g, path):
    if path[0] == "rune_bag":
        return g["rune_bag"][path[1]]
    return forge.meta(item_at(g, path[:-1]))["runes"][path[-1]]


def call(g, step):
    name, *args = step
    if name == "forge":
        return forge.apply(g, item_at(g, args[0]), args[1])
    if name == "ascend":
        return forge.ascend(g, item_at(g, args[0]), random.Random(args[1]))
    if name == "put":
        return runes.put_in(g, item_at(g, args[0]), args[1])
    if name == "take":
        return runes.take_out(g, item_at(g, args[0]), args[1])
    if name == "enhance":
        return runes.enhance(g, rune_at(g, args[0]), random.Random(args[1]))
    if name == "auto":
        return runes.auto(g)
    if name == "salvage":
        return runes.salvage_low(g, args[0])
    if name == "run":
        return runes.run(g, args[0], args[1], [], random.Random(args[2]))
    raise ValueError(name)


@unittest.skipUnless(HAVE, "build release core")
class Gear(unittest.TestCase):
    def setUp(self):
        self.addCleanup(clear)
        self.addCleanup(random.setstate, random.getstate())

    def run_steps(self, g, steps, mode):
        clear()
        g = copy.deepcopy(g)
        random.seed(2026)  # forge.apply rerolls draw from the global stream
        out = []
        before = native.STATS.get("actions", 0)
        stops = dict(native.STATS["stops"])
        with patch.object(arena, "BACKEND", mode):
            for step in steps:
                msg = call(g, step)
                out.append((msg, copy.deepcopy(g), saved(g), random.getstate()))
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
                    self.assertEqual(want[3], have[3], where)
        self.assertGreater(total, 150)

    def test_messages_cover_branches(self):
        seen = set()
        for _name, g, steps in scenarios():
            got, _, _ = self.run_steps(g, steps, "rust")
            seen.update(msg.split(" ")[0] for msg, *_ in got if msg)
        for word in (
            "Cường", "Lên", "Đã", "Hãy", "Cần", "Bản", "Thăng", "Thất", "Khắc", "Tinh",
            "Chưa", "Khảm", "Tháo", "Món", "Đồ", "Túi", "Phân", "Quét", "Chọn", "Hết", "+1",
            "+3", "Không",
        ):
            self.assertIn(word, seen)

    def test_worked_item_keeps_its_identity(self):
        g = base(dust=500)
        g["stones"] = [0, 0, 5, 0]
        g["bag"] = [item(40, 2, 0, 1, 1, rarity=3), item(40, 2, 0, 1, 2, rarity=3),
                    item(40, 2, 0, 1, 3, rarity=3)]
        g["rune_bag"] = bag_runes(4, 9)
        g["gear"][0][2] = item(40, 2, 0, 2, 4, rarity=5)
        last = g["bag"][2]
        worn = g["gear"][0][2]
        with patch.object(arena, "BACKEND", "rust"):
            before = native.STATS.get("actions", 0)
            forge.apply(g, last, 2)  # a weaker copy before it leaves the bag
            self.assertIn(last, g["bag"])
            self.assertTrue(any(i is last for i in g["bag"]))
            forge.apply(g, last, 3)
            self.assertTrue(any(i is last for i in g["bag"]))
            moved = g["rune_bag"][-1]
            runes.put_in(g, worn, 0)
            runes.put_in(g, worn, 0)
            self.assertIs(g["gear"][0][2], worn)
            kept = forge.meta(worn)["runes"][0]
            runes.take_out(g, worn, 0)
            self.assertIs(g["rune_bag"][-1], kept)
            runes.enhance(g, forge.meta(worn)["runes"][0], random.Random(1))
            self.assertIs(g["gear"][0][2], worn)
            self.assertEqual(native.STATS.get("actions", 0) - before, 6)
        self.assertIsInstance(moved, dict)

    def test_fight_floor_runs_rust_and_loose_items_run_python(self):
        g = base()
        g["level"] = [10**6] * len(engine.HERO)
        want = copy.deepcopy(g)
        msg = runes.reference_run(want, 0, 1, [], random.Random(4))
        with patch.object(arena, "BACKEND", "rust"):
            stops = dict(native.STATS["stops"])
            fights = native.STATS.get("fights", 0)
            battles = []
            self.assertEqual(runes.run(g, 0, 1, battles, random.Random(4)), msg)
            self.assertEqual(len(battles), 1)
            self.assertEqual(native.STATS["stops"], stops)
            self.assertEqual(native.STATS.get("fights", 0), fights + 1)
            self.assertIsNone(native.first_difference(want, g))
            loose = item(10, 1, 0, 0, 1)
            g["stones"] = [0, 0, 3, 0]
            forge.ascend(g, loose, random.Random(2))
            self.assertEqual(native.STATS["stops"].get("action-unplaced:forge_ascend", 0),
                             stops.get("action-unplaced:forge_ascend", 0) + 1)

    def test_refine_past_the_roll_range_fails_in_both(self):
        # Known Python behaviour kept as is: a line refined past hi + (hi - lo) // 2
        # makes randint raise after the stone is spent. The core declines it.
        for mode in ("python", "rust"):
            g = base()
            g["stones"] = [0, 0, 0, 2]
            g["bag"] = [item(40, 2, 0, 1, 1, rarity=2)]
            key = next(iter(g["bag"][0][5]))
            _, lo, hi = forge.items["affixes"][key]
            g["bag"][0][5][key] = hi + (hi - lo) // 2 + 1
            if g["bag"][0][5][key] >= round(hi * 1.5):
                continue
            with patch.object(arena, "BACKEND", mode), self.assertRaises(ValueError):
                forge.apply(g, g["bag"][0], 4 + 2 * len(g["bag"][0][5]))
            self.assertEqual(g["stones"], [0, 0, 0, 1], mode)

    def test_fallback(self):
        g = base(dust=100)
        g["bag"] = [item(40, 2, 0, 1, 1, rarity=3)]
        want = copy.deepcopy(g)
        msg = forge.reference_apply(want, want["bag"][0], 1)
        lib = native.library()
        with patch.object(arena, "BACKEND", "rust"), patch.object(lib, "afk_action", lambda p: None):
            self.assertEqual(forge.apply(g, g["bag"][0], 1), msg)
        self.assertIsNone(native.first_difference(want, g))

    def test_patched_rule_runs_python(self):
        g = base(dust=100)
        g["bag"] = [item(40, 2, 0, 1, 1, rarity=3)]
        with patch.object(arena, "BACKEND", "rust"), patch.object(runes, "score", lambda r: 0):
            stops = dict(native.STATS["stops"])
            forge.apply(g, g["bag"][0], 1)
        self.assertEqual(native.STATS["stops"].get("action:forge", 0),
                         stops.get("action:forge", 0) + 1)

    def test_verify_catches_difference(self):
        g = base(dust=100)
        g["bag"] = [item(40, 2, 0, 1, 1, rarity=3)]
        real = native.action

        def wrong(g, name, *args, **kw):
            done, msg = real(g, name, *args, **kw)
            g["dust"] += 1
            return done, msg

        with patch.object(arena, "BACKEND", "verify"), patch.object(native, "action", wrong):
            with self.assertRaisesRegex(AssertionError, r"g\['dust'\]"):
                forge.apply(g, g["bag"][0], 1)


if __name__ == "__main__":
    unittest.main()
