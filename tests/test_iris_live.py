import unittest

from afk_sh import arena, chibi, dots, engine, iris, kits


class IrisLive(unittest.TestCase):
    def fight(self, skill, element, boss=False):
        game = engine.new()
        game.update(stage=30, boss=boss, reborn=[0, 1] + [0] * 8)
        state = kits.state(game, 1)
        state["lv"][skill] = 20
        state["mods"][skill] = [0, element - 1, 0, 0]
        act = kits.active(game, 1, skill)
        unit = arena.Unit(1, 10, 999999, 1, 0, 0, 0, 0, 0, 0, 0, False, False, False,
                          element=3, acts=(act,))
        empty = unit._replace(hp=0, acts=())
        team = (unit, empty, empty)
        fight = arena.fight(team, 30, boss, 0)
        return game, fight

    def test_reaction_does_not_replace_cast(self):
        for variant in range(6):
            for element in (1, 2, 3):
                game, fight = self.fight(f"a{variant}", element)
                index = min(fight["casts"])
                frame = fight["frames"][index]
                shot = iris.event(fight, index, frame._replace(skill="Tê cóng"))
                self.assertEqual((variant, element), (shot["variant"], shot["element"]))
                self.assertEqual(shot["arrows"], [j for j, n, _ in frame.hits if j >= 3 and n <= 0])
                game["elapsed"] = frame.at
                snapshot = dots.snapshot(game, fight, frame, [])
                self.assertIn(dict(shot, age=0), snapshot["iris"])

    def test_burn_is_not_another_volley(self):
        game, fight = self.fight("a0", 1)
        frame = next(f for f in fight["frames"] if f.skill == "Cháy")
        game["elapsed"] = frame.at
        state = dots.snapshot(game, fight, frame, [])
        self.assertTrue(any(s["dot"] and not s["age"] for s in state["iris"]))
        # A normal attack and three burn ticks share this simulation time.
        attacks = [a for a in state["actions"] if a["actor"] == 0 and not a["age"]]
        self.assertEqual(len(attacks), 1)
        self.assertFalse(attacks[0]["dot"])
        self.assertEqual(attacks[0]["arrows"], [3])

    def test_boss_delay_matches_reference(self):
        _, fight = self.fight("a5", 3, True)
        index = min(fight["casts"])
        reference = arena.reference_fight(fight["team"], 30, True, 0)
        frame = fight["frames"][index]
        self.assertEqual(frame.triggers, reference["frames"][index].triggers)
        flags = iris.event(fight, index, frame)["flags"]
        self.assertIn(("resist", 3), flags)
        self.assertLessEqual(flags.count(("delay", 3)), 15)

    def test_terminal_portrait_and_expedition(self):
        for name in ("faceI", "trailI"):
            for skin in ("", "2", "3"):
                frames = {chibi.bram_frame(name + skin, t) for t in range(64)}
                self.assertGreater(len(frames), 1)
                self.assertEqual({len(f) for f in frames}, {1024})
