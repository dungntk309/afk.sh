"""Regression coverage for the wide battlefield."""

import unittest

from afk_sh import battle_view, bigscene, field_art
from afk_sh import engine as e


class WideBattle(unittest.TestCase):
    def test_layouts(self):
        for stage, boss in [(6, False), (65, True), (10, True)]:
            g = e.new()
            g.update(owned=[0, 1, 2], team=[0, 1, 2], stage=stage, boss=boss, pet=0)
            g["pets"][0] = 1
            g["reborn"][0] = 1
            a = e.encounter(g)
            for w, h, extra in [(159, 44, 0), (160, 43, 0), (160, 44, 12), (210, 58, 12)]:
                for f in a["frames"][:4]:
                    g["elapsed"] = f.at
                    recent = [r for r in a["frames"] if r.at <= f.at]
                    lines = bigscene.scene(g, a, f, recent, w, height=h, now=0.32)
                    self.assertEqual(len(lines), bigscene.ROWS + extra)
                    self.assertTrue(
                        all(len(line) < w and len(line.colors) == len(line) for line in lines)
                    )
                    self.assertLessEqual(len(battle_view.combat(g, w, h)), h)
            self.assertEqual(len(bigscene.hero_rows(dict(g, _classic=True), 0, 0, large=True)), 9)

    def test_motion(self):
        self.assertNotEqual(field_art.bear(0, False, False), field_art.bear(0, True, False))
        for i in range(10):
            idle = field_art.hero(i, 4, None, 0, 0, 0)
            self.assertEqual((len(idle[0]), len(idle)), (30, 40))
            self.assertNotEqual(idle, field_art.hero(i, 4, None, 0, 0, 3))

    def test_effect_preserves_pixel_background(self):
        st = bigscene.Stage(4, 12)
        st.put(2, 1, "▀", (231, False, 153))
        st.effects = True
        st.put(2, 1, "│", 221)
        self.assertEqual(st.ch[14][1], "▀")
        st.put(2, 1, "✦", 221)
        self.assertEqual(st.tint[14][1], (221, False, 153))
