import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from afk_sh import engine as e
from afk_sh import progress as pg
from afk_sh import ui


class Progress(unittest.TestCase):
    def setUp(self):
        self.g = e.new()
        self.g.update(record=50, best=20, frontier=21, dust=300)

    def test_cp_and_skills(self):
        g = self.g
        cp = e.team_cp(g)
        pg.act(g, "skill", 0, 3)
        self.assertEqual(e.team_cp(g), cp)
        pg.act(g, "skill", 0, 1)
        self.assertGreater(e.team_cp(g), cp)
        self.assertEqual(pg.points(g, 1), 0)
        pg.act(g, "skill", 2, 1)
        self.assertEqual(e.team_cp(g), cp)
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
        pg.act(g, "smith", 1, 6)
        self.assertEqual(g["bag"][0][:2], [6, 1])
        self.assertGreaterEqual(g["bag"][0][2], 3)
        self.assertIn(19, g["book"])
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
        g["level"] = [9999] * 8
        for _ in range(2):
            pg.act(g, "daily", 0, 0)
        self.assertEqual(g["dust"], 325)
        g["tower"] = 100
        pg.act(g, "tower", 0, 0)
        self.assertEqual(g["tower"], 101)

    def test_rebirth(self):
        g = self.g
        with tempfile.TemporaryDirectory() as tmp, patch.object(e, "HOME", Path(tmp)):
            pg.rebirth(g)
            self.assertEqual(
                json.loads((Path(tmp) / "before-rebirth-1.json").read_text())["best"], 20
            )
            self.assertEqual(g["best"], 0)
            self.assertEqual(g["souls"], 1)
            self.assertEqual(e.roster(g), 8)
            pg.rebirth(g)
            self.assertEqual(g["souls"], 1)
