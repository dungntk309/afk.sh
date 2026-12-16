import unittest

from afk_sh import daily, kits, ui
from afk_sh import engine as e
from afk_sh import progress as pg


class Progress(unittest.TestCase):
    def setUp(self):
        self.g = e.new()
        self.g.update(record=50, best=20, frontier=21, dust=300)

    def test_cp_and_skills(self):
        g = self.g
        g["kit_auto"] = False
        g["kit"][1] = kits.blank()
        cp = e.team_cp(g)
        pg.act(g, "skill", 6, 1)  # Mắt ưng: Iris passive
        self.assertGreater(e.team_cp(g), cp)
        cp = e.team_cp(g)
        pg.act(g, "pets", 1, 1)
        self.assertGreater(e.team_cp(g), cp)
        self.assertEqual(g["dust"], 296)

    def test_trip(self):
        g = self.g
        pg.act(g, "trip", 0, 5)
        ui.swap(g, 5, 1)
        self.assertNotIn(5, g["team"])
        e.advance(g, 301)
        self.assertEqual(g["mission"][1], 0)
        pg.act(g, "trip", 0, 5)
        self.assertEqual(g["dust"], 305)
        self.assertIsNone(g["mission"])

    def test_craft(self):
        g = self.g
        self.assertNotIn("smith", pg.MENU)
        e.chest(g, 6, 0)
        pg.fuse(g, 0)
        self.assertIn("2:1", g["chests"])
        self.assertEqual(pg.stock(g, 0), 0)

    def test_extra_heroes(self):
        g = self.g
        for team in ([4, 5, 6], [6, 7, 3]):
            g.update(team=team, stage=18)
            for b in [True, False]:
                g["boss"] = b
                a = e.encounter(g)
                for f in a["frames"]:
                    g["elapsed"] = f.at
                    for w, h in [(40, 12), (72, 20), (114, 24)]:
                        self.assertLessEqual(len(ui.combat(g, w, h)), h)

    def test_daily_tower(self):
        g = self.g
        g["level"] = [10**8] * 8
        dust = g["dust"]
        for _ in range(4):
            pg.act(g, "daily", min(2, daily.done(g)), 0)
        self.assertEqual(g["dust"], dust + 25 + 50 + 75)  # three tiers, then done for today
        self.assertEqual(daily.done(g), 3)
        g["tower"] = 80  # floor 81 fights like stage 97
        pg.act(g, "tower", 0, 0)
        self.assertEqual(g["tower"], 81)

