import unittest

from afk_sh import arena, chibi, dots, engine, kits, showcase


class BramLive(unittest.TestCase):
    def test_elemental_cast_survives_reaction_and_burn_ticks(self):
        game = engine.new()
        game.update(stage=30, boss=False)
        for variant in range(3):
            sid = f"a{variant}"
            for element in (1, 2, 3):
                kits.state(game, 0)["mods"][sid] = [None, element - 1]
                act = kits.active(game, 0, sid)
                unit = engine.profile(game, 0)._replace(hp=999999, atk=1, acts=(act,))
                fight = arena.fight((unit, engine.blank(), engine.blank()), 30, False, 0).copy()
                index = min(fight["casts"])
                frames = list(fight["frames"])
                frame = frames[index] = frames[index]._replace(skill="Sốc nhiệt")
                fight["frames"] = frames
                game["elapsed"] = frame.at
                snapshot = dots.snapshot(game, fight, frame, [])
                actions = snapshot["actions"]
                landed = {j for j, n, _ in frame.hits if j >= 3 and n < 0}
                self.assertEqual({(j, el) for j, el, *_ in snapshot["bramEffects"]},
                                 {(j, element) for j in landed})
                cast = next(a for a in actions if a["actor"] == 0 and a["age"] == 0 and a["skill"])
                self.assertEqual((cast["variant"], cast["element"], cast["skill"]), (variant, element, act[0]))
                if element == 1:
                    tick = next(f for f in frames if f.skill == "Cháy")
                    game["elapsed"] = tick.at
                    state = dots.snapshot(game, fight, tick, [])
                    self.assertTrue(any(round(tick.at * 1000) in fx[4] for fx in state["bramEffects"]))
                    self.assertFalse(any(a["skill"] == "Cháy" for a in state["actions"]))

    def test_enemy_ice_tracks_only_landed_hits_until_shattered(self):
        game = engine.new()
        kits.state(game, 0)["mods"]["a0"] = [None, 1]
        act = kits.active(game, 0, "a0")
        unit = engine.profile(game, 0)._replace(acts=(act,))
        fight = arena.fight((unit, engine.blank(), engine.blank()), 1, False, 0).copy()
        first = fight["frames"][0]
        cast = first._replace(at=1, actor=0, skill=act[0], hits=((3, -1, ""), (4, 0, "MISS")))
        broken = cast._replace(at=1.3, skill="Vỡ băng", hits=((3, -1, ""),))
        fight.update(frames=[first, cast, broken], casts={1: (act[0], 2)})
        for at, expected in [(1.3, []), (1.2, [(3, 2, 1000, 1300, [])]), (.9, [])]:
            game["elapsed"] = at
            self.assertEqual(dots.snapshot(game, fight, first, [])["bramEffects"], expected)

    def test_passive_events_follow_resolution(self):
        game = engine.new()
        unit = engine.profile(game, 0)
        bram = unit._replace(
            hp=200, atk=30, block=100, resist=30,
            spec=(("guardian", 5), ("thorns", 4), ("onkill", 5), ("undying", 20)),
        )
        team = (bram, unit._replace(hero=1), unit._replace(hero=3))
        seen = set()
        for stage, boss in [(1, True), (2, False), (2, True), (4, True)]:
            game.update(stage=stage, boss=boss)
            fight = arena.fight(team, stage, boss, 0)
            reference = arena.reference_fight(team, stage, boss, 0)
            self.assertEqual(fight["frames"], reference["frames"])
            for frame in fight["frames"]:
                if not frame.triggers:
                    continue
                game["elapsed"] = frame.at
                state = dots.snapshot(game, fight, frame, [])
                for kind, owner, target in frame.triggers:
                    if owner == 0:
                        self.assertIn((0, kind, owner, target), state["triggers"])
                        seen.add(kind)
        self.assertEqual(seen, {"guardian", "block", "thorns", "resist", "onkill", "undying"})

    def test_halo_breaks_once_on_next_damage_even_when_seeking(self):
        game = engine.new()
        unit = engine.profile(game, 0)
        team = (unit._replace(hero=1), unit, unit._replace(hero=3))
        fight = arena.fight(team, 1, True, 0).copy()
        first = fight["frames"][0]
        def event(at, hits, triggers=()):
            return first._replace(at=at, actor=3, hits=hits, triggers=triggers)

        fight["frames"] = (
            first,
            event(1, ((1, -20, ""), (1, 40, "+"), (1, -4, "")), (("undying", 1, 1),)),
            event(2, ((1, 0, "MISS"), (0, -10, ""), (1, 12, "+"))),
            event(3, ((1, -5, ""), (1, 10, "+"))),
            event(4, ((1, -7, ""),)),
        )
        def halo(at):
            game["elapsed"] = at
            frame = next(f for f in reversed(fight["frames"]) if f.at <= at)
            return dots.snapshot(game, fight, frame, [])["halo"]

        self.assertEqual(halo(1), dict(owner=1, age=0, broken=None))
        self.assertEqual(halo(3.1)["broken"], 100)
        self.assertEqual(halo(4)["broken"], 1000)
        self.assertEqual(halo(2.9), dict(owner=1, age=1900, broken=None))
        self.assertIsNone(halo(.9))

    def test_gear_and_expedition_cycle(self):
        g = engine.new()
        self.assertFalse(chibi.equipment(g, 0))
        faces = []
        for n in range(3):
            g["gear"][0][1] = [0, 1, 4, 100, 6, {}, "", {"set": n}]
            self.assertEqual(showcase.sprite_gear(g, 0), {"armor": 4, "sets": {"armor": n}})
            gear = chibi.equipment(g, 0)
            faces.append(chibi.hero(0, None, 0, 32, gear))
        self.assertEqual(faces[0], faces[1])
        self.assertEqual(faces[1], faces[2])
        self.assertNotEqual(faces[0], chibi.hero(0, 0, 0, 32, gear))
        for step in range(64):
            for name in ("face", "trail", "trail0", "trail1"):
                self.assertEqual(len(chibi.bram_frame(name, step, gear)), 1024)
            for route in range(3):
                self.assertEqual(len(chibi.bram_frame(f"road{route}", step)), 5120)
        self.assertEqual(len(chibi.trail(0, 1, 2, 44, 128, 20, gear)), 20)
