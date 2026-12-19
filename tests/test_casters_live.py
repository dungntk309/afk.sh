import unittest

from afk_sh import arena, chibi, dots, engine, kits


class CasterArt(unittest.TestCase):
    def test_animated_portraits_and_expeditions(self):
        for h, code in [(2, 'S'), (3, 'E')]:
            for kind in ['face', 'trail']:
                skins = set()
                for skin in ['', str(h*2), str(h*2+1)]:
                    name = kind + code + skin
                    frames = {chibi.bram_frame(name, t) for t in range(64)}
                    self.assertEqual({len(f) for f in frames}, {1024})
                    self.assertGreater(len(frames), 1)
                    skins.add(chibi.bram_frame(name, 0))
                self.assertEqual(len(skins), 3)

    def test_caster_actions_match_simulation(self):
        for h in (2, 3):
            for i in range(6):
                game = engine.new()
                game.update(stage=30, boss=False, reborn=[1]*10)
                key = f'a{i}'
                state = kits.state(game, h)
                state['lv'][key] = 20
                act = kits.active(game, h, key)
                unit = arena.Unit(h, 10, 999999, 1, 0, 0, 0, 0, 0, 0, 0, False, False, False,
                                  element=2 if h == 2 else 0, acts=(act,))
                ally = unit._replace(hero=0, acts=())
                fight = arena.fight((unit, ally, ally._replace(hp=0)), 30, False, 0)
                index = min(fight['casts'])
                frame = fight['frames'][index]
                game['elapsed'] = frame.at
                snapshot = dots.snapshot(game, fight, frame, [])
                action = next(a for a in snapshot['actions'] if a['actor'] == 0 and a['age'] == 0)
                self.assertEqual(action['variant'], i)
                self.assertEqual(action['element'], fight['casts'][index][1])
                self.assertEqual(action['targets'], list(dict.fromkeys(j for j,n,_ in frame.hits if j >= 3 and n <= 0)))
                if h == 3:
                    expected = {j for j,n,_ in frame.hits if j < 3 and n > 0}
                    if i in (2, 5):
                        expected.update(j for j,hp in enumerate(frame.hp) if hp)
                    self.assertEqual(set(action['aid']), expected)

    def test_sora_status_requires_a_real_effect(self):
        game = engine.new()
        for variant, status, duration in [(0, None, 0), (2, 2, 1800), (5, 4, 3000)]:
            act = kits.active(game, 2, f'a{variant}')
            unit = engine.profile(game, 2)._replace(acts=(act,), element=2)
            fight = arena.fight((unit, engine.blank(), engine.blank()), 1, False, 0).copy()
            first = fight['frames'][0]
            cast = first._replace(at=1, actor=0, skill=act[0], hits=((3, -1, ''), (4, 0, 'MISS')))
            fight.update(frames=[first, cast], casts={1: (act[0], 2)})
            game['elapsed'] = 1.333
            expected = [(3, status, 1000, 1000 + duration, [])] if status else []
            self.assertEqual(dots.snapshot(game, fight, cast, [])['bramEffects'], expected)
            game['elapsed'] = 1 + duration / 1000
            self.assertEqual(dots.snapshot(game, fight, cast, [])['bramEffects'], [])
