import json
import re
import unittest

from afk_sh import engine as e
from afk_sh import statusbar


def plain(text):
    return re.sub(r"#\[[^\]]*\]", "", text).replace("##", "#")


class StatusBar(unittest.TestCase):
    def game(self, boss=False, seconds=37.3):
        g = e.new()
        g.update(best=24, record=24, frontier=25, stage=24)
        if boss:
            g["frontier"] = 25
            e.challenge(g)
        e.advance(g, seconds)
        return g

    def test_fits_every_width(self):
        for boss in (False, True):
            for seconds in (0.0, 0.4, 3.7, 61.2, 900):
                g = self.game(boss, seconds)
                for w in (20, 44, 60, 80, 110, 160):
                    for line in (0, 1):
                        text = statusbar.render(g, w, line, tmux=False)
                        self.assertLessEqual(statusbar.width(text), max(w, 20), (boss, w, line))
                        self.assertNotIn("\n", text)
                        self.assertEqual(plain(statusbar.render(g, w, line)), text)

    def test_shows_battle_and_income(self):
        g = self.game()
        scene = statusbar.render(g, 160, 0, tmux=False)
        self.assertIn(f"Ải {g['stage']:02}", scene)
        self.assertIn(e.HERO[g["team"][0]], scene)
        info = statusbar.render(g, 160, 1, tmux=False)
        self.assertIn(f"{statusbar.short(g['gold'])}G", info)
        self.assertIn(f"▣ {e.loot_count(g['pending'])}", info)

    def test_does_not_mutate(self):
        g = self.game()
        before = repr(g)
        statusbar.render(g, 120, 0)
        statusbar.render(g, 120, 1)
        self.assertEqual(before, repr(g))

    def test_warns_near_offline_cap(self):
        g = self.game()
        self.assertNotIn("⚠", statusbar.render(g, 200, 1, tmux=False, away=60))
        self.assertIn("⚠ AFK", statusbar.render(g, 200, 1, tmux=False, away=11 * 3600))
        self.assertIn("ĐẦY", statusbar.render(g, 200, 1, tmux=False, away=13 * 3600))

    def test_flashes_events(self):
        g = self.game()
        before = json.loads(json.dumps(g))
        g["level"][g["team"][0]] += 1
        g["best"] += 1
        g["pending"]["chests"]["24:3"] = 1
        news = statusbar.events(before, g)
        self.assertTrue(any("Thắng boss" in n for n in news))
        self.assertTrue(any(e.CHEST[3] in n for n in news))
        self.assertTrue(any("Lv" in n for n in news))
        self.assertIn("Thắng boss", statusbar.render(g, 200, 0, tmux=False, before=before))
        self.assertEqual(statusbar.events(g, g), [])

    def test_boss_forecast(self):
        g = self.game()
        tip = statusbar.forecast(g)
        self.assertIn(f"Boss {g['frontier']}", tip[0])
