import random
import unittest
from unittest import mock

from afk_sh import engine as e
from afk_sh import progress, ui


class XP(unittest.TestCase):
    def test_shares(self):
        g = e.new()
        g.update(owned=[0, 1, 2, 3], team=[0, 1, 2])
        g["presets"][0] = {"team": [0, 1, 3]}
        g["auto_sets"] = True
        a = e.encounter(g)
        e.advance(g, a["duration"])
        self.assertEqual(g["personal"], [40, 40, 12, 40, 0, 0, 0, 0, 0, 0])
        old = g["personal"].copy()
        e.claim(g)
        self.assertEqual(g["personal"], old)
        self.assertEqual(g["xp"], 94)
        e.upgrade(g, 2)
        self.assertEqual(g["personal"], old)
        e.award(g, a["team"], 100)
        self.assertGreater(g["level"][0], 2)
        self.assertLess(g["personal"][0], e.xp_limit(g["level"][0]))

    @mock.patch.object(e, "keys", lambda g, s=None: 1)
    def test_boss(self):
        g = e.new()
        g.update(owned=[0, 1, 2, 3], team=[0, 1, 2])
        e.challenge(g)
        a = e.encounter(g)
        self.assertTrue(a["win"])
        wallet = g["xp"]
        e.advance(g, a["duration"])
        self.assertEqual(g["personal"][0], 90)
        self.assertEqual(g["level"][0], 2)
        self.assertEqual(g["personal"][3], 72)
        self.assertEqual(g["xp"] - wallet, 24)
        e.claim(g)
        self.assertIn("1:1:1", g["chests"])
        loot = e.open_boxes(g, 6)
        self.assertEqual(sum("Boss" in i[7]["origin"] for i in loot), 1)

    def test_drops(self):
        rng = random.Random(4)
        self.assertEqual({e.drop_level(25, False, rng) for _ in range(400)}, set(range(22, 29)))
        self.assertEqual(
            {e.drop_level(25, True, rng) for _ in range(400)}, set(range(22, 29)) | {30}
        )
        self.assertEqual(e.drop_level(1), 1)

    def test_gate(self):
        g = e.new()
        high = [1, 0, 0, 20, 25, {}, ""]
        low = [1, 0, 0, 1, 1, {}, ""]
        g["bag"] = [high, low]
        e.equip(g, 0)
        self.assertIsNone(g["gear"][1][0])
        e.equip_best(g)
        self.assertIs(g["gear"][1][0], low)
        e.salvage(g)
        self.assertEqual(g["bag"], [high])
        g["level"][1] = 25
        e.equip_best(g)
        self.assertIs(g["gear"][1][0], high)

    def test_legacy(self):
        g = e.new()
        g.update(version=4, paths=[3] + [0] * 7)
        g["gear"][0][0] = [0, 0, 2, 11, 20, {}, ""]
        g["bag"] = [[0, 0, 1, 2, 1, {}, ""]]
        del g["personal"], g["peak"]
        e.migrate(g)
        self.assertEqual(g["peak"][0], 9)
        e.equip(g, 0)
        self.assertTrue(e.can_wear(g, g["bag"][0]))
        e.equip(g, 0)
        self.assertEqual(g["gear"][0][0][4], 20)

    def test_skill_points_follow_levels(self):
        from afk_sh import kits

        g = e.new()
        self.assertEqual(kits.points(g, 1), 1)
        while g["level"][1] < 9:
            e.award(g, e.lineup(g), 1)
        self.assertEqual(kits.points(g, 1), 1 + g["level"][1] // 2)
        self.assertEqual(kits.free(g, 1), 0)  # auto-spent

    def test_layout(self):
        g = e.new()
        g["bag"] = [e.roll(25, 4) for _ in range(38)]
        for w, h in [(40, 5), (52, 9), (72, 20), (82, 20), (96, 24), (120, 32)]:
            for m in ["h", "g", "i", "o", "worn"]:
                for detail in [True, False]:
                    rows = ui.panel(g, m, 0, g["bag"], w, h, detail)
                    self.assertLessEqual(len(rows), h, (m, w, h))
            self.assertLessEqual(len(progress.panel(g, "m", 0, 0, h, w)), h)
