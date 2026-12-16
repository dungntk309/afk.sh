import copy
import json
import random
import tempfile
import unittest
from pathlib import Path
from unittest import mock
from unittest.mock import patch

from afk_sh import engine as e
from afk_sh import loot, ui


class UpgradeTests(unittest.TestCase):
    def test_migration(self):
        g = e.new()
        g.update(version=1, stage=7, best=6, frontier=7, kills=120)
        g["gear"][1][0] = [1, 0, 4, 12, 6]
        g["bag"] = [[0, 1, 3, 15, 7]]
        g["pending"]["gold"] = 130
        with (
            tempfile.TemporaryDirectory() as d,
            patch.object(e, "HOME", Path(d)),
            patch.object(e, "SAVE", Path(d) / "party.json"),
        ):
            e.save(g)
            first = e.load()
            self.assertEqual(json.loads((Path(d) / "party-v1.json").read_text()), g)
            self.assertEqual(first["gear"][1][0][:5], g["gear"][1][0])
            self.assertEqual(first["bag"][0][:5], g["bag"][0])
            self.assertEqual(first["pending"], dict(g["pending"], gold=0))
            self.assertEqual(first["gold"], g["gold"] + 130)  # pending gold moves to the wallet
            self.assertEqual(first["kills"], 120)
            self.assertEqual(first, e.load())
            e.save(first)
            self.assertEqual(first, e.load())

    def test_roll(self):
        rng = random.Random(2026)
        greater = 0
        for n in range(1200):
            r = n % 6
            i = loot.enrich([1, n % 3, r, 10, 20], rng)
            self.assertEqual(len(i[5]), loot.LINES[r])
            self.assertEqual(bool(i[6]), r >= 4)
            for key, value in i[5].items():
                _, lo, hi = loot.AFFIX[key]
                self.assertTrue(lo <= value <= hi or (r >= 3 and value == round(hi * 1.5)))
                greater += int(value > hi)
        self.assertGreater(greater, 0)

    def test_mods(self):
        g = e.new()
        g["gear"][1][0] = [1, 0, 4, 5, 1, dict(force=10, speed=10, crit=11, life=10), "echo"]
        u = e.profile(g, 1)
        self.assertEqual((u.atk, u.hp, u.crit), (26, 86, 16))
        self.assertAlmostEqual(u.speed, 1.375)
        self.assertTrue(u.echo)

    def test_frames_and_kills(self):
        g = e.new()
        g["auto"] = False
        sizes = set()
        for _ in range(6):
            a = e.encounter(g)
            first = a["frames"][0]
            size = len(first.mobs)
            sizes.add(size)
            hp = list(first.hp + first.mobs)
            for f in a["frames"][1:]:
                for target, n, mark in f.hits:
                    hp[target] += n
                self.assertEqual(tuple(hp), f.hp + f.mobs)
            self.assertFalse(any(a["frames"][-1].mobs))
            old = g["kills"]
            e.advance(g, a["duration"])
            self.assertEqual(g["kills"] - old, size)
        self.assertEqual(sizes, set(range(3, 9)))

    @mock.patch.object(e, "keys", lambda g, s=None: 1)
    def test_freeze(self):
        g = e.new()
        e.challenge(g)
        e.advance(g, 1.1)
        a = e.encounter(g)
        g["bag"] = [[1, 0, 5, 100, 1, {"speed": 15}, "echo"]]
        e.equip(g, 0)
        self.assertEqual(a, e.encounter(json.loads(json.dumps(g))))
        e.advance(g, a["duration"] - 1.1)
        self.assertGreater(e.encounter(g)["team"][1].atk, a["team"][1].atk)
        self.assertTrue(any(f.phase == 2 for f in a["frames"]))

    def test_day(self):
        a = e.new()
        a["runes"][3] = 12
        b = copy.deepcopy(a)
        e.sync(a, a["stamp"] + 86400)
        for i in range(8640):
            e.sync(b, b["stamp"] + 10)
        self.assertEqual(a["pending"], b["pending"])
        self.assertEqual(a["best"], b["best"])
        self.assertEqual(a["kills"], b["kills"])

    def test_small_screen(self):
        g = e.new()
        g["bag"] = [e.roll(1, 4) for _ in range(10)]
        for h in range(5, 25):
            for m in ("o", "g", "worn"):
                self.assertLessEqual(len(ui.panel(g, m, 2, g["bag"], 60, h)), h)
            for boss in [True, False]:
                g.update(boss=boss, stage=6, elapsed=1.8)
                self.assertLessEqual(len(ui.combat(g, 40, h)), h)
