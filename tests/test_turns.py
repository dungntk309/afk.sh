import unittest

from afk_sh import battle_view, dots, engine as e


class TurnDisplay(unittest.TestCase):
    def test_position_uses_wins_not_monster_or_lifetime_count(self):
        g = dict(e.new(), count=881)
        for completed, expected in ((0, (1, 1)), (4, (1, 5)), (5, (2, 1)), (14, (3, 5)), (15, (4, 1))):
            g["waves"] = completed
            state = dots.snapshot(g, *battle_view.state(g))
            self.assertEqual(state["position"], expected)
            self.assertEqual(len(state["mobs"]), 8)

    def test_fifth_win_without_key_and_time_carried(self):
        g = dict(e.new(), waves=4, keys={}, seed=123)
        fight = e.encounter(g)
        self.assertTrue(fight["win"])
        e.advance(g, fight["duration"] + .25)
        state = dots.snapshot(g, *battle_view.state(g))
        self.assertEqual(state["position"], (2, 1))
        self.assertEqual(state["clock"], 250)
        self.assertEqual(state["duration"], round(e.encounter(g)["duration"] * 1000))

    def test_boss_is_not_a_sixth_turn(self):
        g = dict(e.new(), waves=4, keys={"1": 1}, auto=True)
        e.advance(g, e.encounter(g)["duration"] + .125)
        state = dots.snapshot(g, *battle_view.state(g))
        self.assertTrue(state["boss"])
        self.assertIsNone(state["position"])
        self.assertEqual(state["clock"], 125)
        e.reset(g)
        self.assertEqual(battle_view.wave_position(g), (1, 1))
