import struct
import unittest
from pathlib import Path

from afk_sh import battle_view, dots, engine


class PixelCastTest(unittest.TestCase):
    def test_atlases(self):
        data = Path(dots.__file__).parent / "data"
        for name in ("bram", "iris", "sora", "dusk", "dawn", "wild", "night", "lords", "myth"):
            with self.subTest(name=name):
                raw = (data / f"cast-{name}.png").read_bytes()
                self.assertEqual(raw[:8], b"\x89PNG\r\n\x1a\n")
                grid = {"bram": (8, 6), "iris": (8, 6), "sora": (4, 9)}.get(name, (4, 4))
                self.assertEqual(struct.unpack(">II", raw[16:24]), (192 * grid[0], 144 * grid[1]))

    def test_battle_timing(self):
        g = dict(engine.new(), stage=6, effects="low")
        encounter = engine.encounter(g)
        event = next(f for f in encounter["frames"] if f.actor == 0 and len(f.hits) >= 3)
        g["elapsed"] = event.at
        state = dots.snapshot(g, *battle_view.state(g))
        self.assertTrue(state["reduced"])
        self.assertEqual(state["victory"], -1)
        action = next(a for a in state["actions"] if a["actor"] == 0 and a["age"] == 0)
        self.assertEqual(action["targets"], [j for j, n, _ in event.hits if j >= 3 and n <= 0])
        g["elapsed"] = encounter["duration"] - 0.05
        end = dots.snapshot(g, *battle_view.state(g))
        self.assertFalse(any(end["mobs"]))
        self.assertGreater(end["victory"], 100)

    def test_meteor_targets_and_element(self):
        from afk_sh import kits

        g = dict(engine.new(), stage=6, owned=[0, 1, 2])
        arena, initial, recent = battle_view.state(g)
        team = list(arena["team"])
        team[0] = team[0]._replace(hero=2)
        hits = tuple((j, -100, "") for j in range(3, 11))
        meteor = initial._replace(at=1, actor=0, skill=kits.skill(2, "a4")["name"], hits=hits)
        scene = dict(arena, team=team, frames=[initial, meteor])
        for picks, element in [([], 1), ([None, 1], 2), ([None, 2], 3)]:
            kits.state(g, 2)["mods"]["a4"] = picks
            for t in (0.8, 1, 1.2):
                g["elapsed"] = t
                state = dots.snapshot(g, scene, initial, recent)
                action, = state["actions"]
                self.assertEqual(action["element"], element)
                self.assertEqual(action["targets"], list(range(3, 11)))
                self.assertEqual(action["age"], round((t - 1) * 1000))
                self.assertEqual(len(state["hits"]), 8)

    def test_meteor_keeps_cast_when_thermal_shock_overrides_label(self):
        from afk_sh import kits

        g = dict(engine.new(), stage=66, team=[2, 0, 1], owned=[0, 1, 2])
        g["level"][:3] = [100] * 3
        kits.state(g, 2).update(act=["a4"], lv={"a4": 1})
        arena = engine.encounter(g)
        event = next(f for f in arena["frames"] if f.actor == 0 and f.skill == "Sốc nhiệt")
        g["elapsed"] = event.at
        state = dots.snapshot(g, *battle_view.state(g))
        cast = next(a for a in state["actions"] if a["actor"] == 0 and a["age"] == 0)
        self.assertEqual((cast["skill"], cast["variant"], cast["element"]), ("Thiên thạch", 4, 1))
        self.assertEqual(cast["targets"], list(range(3, 11)))
        self.assertEqual(event.skill, "Sốc nhiệt")
