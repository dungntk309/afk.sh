"""Exercise combat sprites with isolated encounters, without reading the player's save."""

import unittest

from afk_sh import bigscene, studio
from afk_sh import choreography as fx
from afk_sh import engine as e


class CombatMotion(unittest.TestCase):
    def test_cast_layouts(self):
        g = e.new()
        g.update(stage=65, effects="normal")
        for hero in range(10):
            for rank in range(5):
                g["_preview_form"] = rank
                for width, height in ((80, 24), (100, 32), (160, 44)):
                    lines = studio.preview(g, hero, None, 0.55, width, height >= 32, height=height)
                    self.assertEqual(len(lines), 26 if height == 44 else 14 if height == 32 else 7)
                    self.assertTrue(
                        all(len(row) < width and len(row.colors) == len(row) for row in lines)
                    )
                    self.assertIn(fx.MARK[hero], "".join(lines))

    def test_motion_stays_on_stage(self):
        g = e.new()
        g["_preview_form"] = 4
        for large in (False, True):
            for hero in range(10):
                for ms in (-480, -320, -240, -160, -80, 0, 80, 200, 360):
                    st = bigscene.Stage(158 if large else 98, 12 if large else 0)
                    fx.actor(st, g, fx.Action(hero, 3, ms, True), 9, st.w - 8, large)
                    self.assertFalse(any(x.strip() for x in st.ch[0]))
                    self.assertTrue(any("▀" in row for row in st.ch))
                    self.assertFalse(any("".join(row).strip() for row in st.ch[-4:]))

    def test_clock_and_fallback(self):
        g = e.new()
        g.update(owned=[0, 1, 2], team=[0, 1, 2], stage=1, boss=True)
        fight = dict(e.encounter(g))
        event = fight["frames"][1]._replace(skill="Test", hits=((3, 0, ""),))
        fight["frames"] = [fight["frames"][0], event]
        for ms in (-400, 0, 100):
            g["elapsed"] = event.at + ms / 1000
            recent = [f for f in fight["frames"] if f.at <= g["elapsed"]]
            action = fx.actions(g, fight, recent)[event.actor]
            self.assertEqual(action.ms, ms)
            self.assertFalse(action.landed)
            for flag in (dict(_classic=True), dict(_still=True), dict(effects="low")):
                self.assertFalse(fx.actions(dict(g, **flag), fight, recent))

    def test_idle_uses_battle_rig_at_all_sizes(self):
        from unittest.mock import patch

        from afk_sh import battle_view, chibi, field_art, motion, panels, pixel, showcase

        g = e.new()
        g.update(stage=65, boss=True, elapsed=0, effects="low")
        with patch.object(battle_view, "look", side_effect=AssertionError("legacy portrait")):
            for w, h in ((64, 18), (80, 24), (96, 26), (100, 32), (166, 46)):
                lines = battle_view.combat(g, w, h)
                self.assertLessEqual(len(lines), h)
                self.assertTrue(any("▀" in row for row in lines))
                self.assertTrue(any("▀" in row for row in panels.card(g, 0, w, h)))
            for hero in range(10):
                field_art.hero.cache_clear()
                pixel.portrait.cache_clear()
                pixel.sprite.cache_clear()
                with patch.object(motion, "prop", wraps=motion.prop) as draw_prop:
                    bigscene.hero_rows(g, hero, 0)
                    bigscene.hero_rows(g, hero, 0, large=True)
                    self.assertGreaterEqual(draw_prop.call_count, 2)
                with patch.object(chibi, "hero", wraps=chibi.hero) as portrait:
                    lines = showcase.wardrobe(dict(g, _still=True), hero, 0, 96, 24)
                    portrait.assert_called_once_with(hero, None, 0, 32)
                    self.assertTrue(any("▀" in line for line in lines))
