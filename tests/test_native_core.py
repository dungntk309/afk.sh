import copy
import datetime
import json
import random
import unittest
from unittest.mock import patch

from afk_sh import arena, ascend, engine, forge, kits, loot, native, runes


@unittest.skipUnless(native.LIB.is_file(), "build core/Cargo.toml in release mode")
class NativeCore(unittest.TestCase):
    def setUp(self):
        self.addCleanup(arena.fight.cache_clear)
        arena.fight.cache_clear()

    def test_legacy_flags_and_extreme_stage(self):
        team = tuple(u._replace(ward=1, echo=0, rage=0) for u in engine.lineup(engine.new()))
        for stage in (1, 100, 9999999):
            args = team, stage, True, 0
            expected = arena.reference_fight(*args)
            actual = native.fight(*args)
            self.assertEqual(json.dumps(actual), json.dumps(expected))

    def test_skill_branches_and_replacement(self):
        rng = random.Random(8413)
        g = engine.new()
        for hero in range(10):
            gear = [engine.roll(90, 4, target=(hero, k), rng=rng) for k in range(10)]
            g["gear"][hero] = gear
            for index, item in enumerate(gear):
                forge.meta(item).update(
                    gems=["Ruby", "Onyx"],
                    legend=index % 8,
                    unique=index % 2,
                    level=30,
                    stars=3,
                    runes=[runes.roll(6, rng, "crit"), runes.roll(6, rng, "skill")],
                )
            g.update(pets=[10] * 9, pet=hero % 9, legacy=[4, 4, 4])
            g["orders"][str(hero)] = {"row": 2, "a2": 3}
            state = kits.state(g, hero)
            state.update(
                lv={k: rng.randrange(1, 21) for k in kits.ids(hero)},
                pas=[f"p{i}" for i in range(8)],
            )
            for skill in range(6):
                sid = f"a{skill}"
                state["act"] = [sid]
                for choice in range(6):
                    state["mods"][sid] = [
                        choice % len(options) for options in kits.skill(hero, sid)["mods"]
                    ]
                    item = engine.roll(40, 3, target=(hero, 2), rng=rng) if choice % 2 else None
                    expected = loot.reference_unit(g, hero, engine.BASE, item)
                    actual = native.unit(g, hero, engine.BASE, item, None)
                    self.assertEqual(json.dumps(actual), json.dumps(expected), (hero, sid, choice))

    def test_midnight(self):
        with patch.object(arena, "BACKEND", "verify"):
            for day in (18, 19, 20, 21):
                stamp = datetime.datetime(2026, 12, day).timestamp()
                for offset in (-1, -0.000001, -0.0000004, 0, 0.0000004, 1):
                    t = stamp + offset
                    self.assertEqual(
                        engine.weekend(t), datetime.datetime.fromtimestamp(t).weekday() >= 5
                    )

    def test_progress(self):
        g = engine.new()
        with patch.object(arena, "BACKEND", "verify"):
            for level in (1, 4, 5, 10, 99, 100, 101, 999, 100000):
                g["level"][0] = level
                g["breaks"][0] = (level - 1) // 10
                g["personal"][0] = engine.xp_limit(level) * 25 + 3
                ascend.climb(g, 0)
            for tier in range(6):
                g.update(difficulty=min(tier, 4), depth=max(0, tier - 4), souls=11)
                g["runes"][:3] = [12, 3, 7]
                g["pets"][6:9] = [9, 10, 11]
                g["pet"] = 6 + tier % 3
                for stage in range(1, 101):
                    self.assertEqual(engine.reward(g, stage), engine.reference_reward(g, stage))

    def test_auto_skills(self):
        with patch.object(arena, "BACKEND", "verify"):
            g = engine.new()
            for level in (1, 5, 20, 40, 50, 60, 100, 120, 150, 180, 200, 300, 501, 620):
                for books in (0, 1, 200):
                    g["level"][0] = level
                    g["kit"][0] = kits.blank()
                    g["breaks"][0] = level // 10
                    g["reborn"][0] = max(0, min(4, level // 100 - 1))
                    g["books"] = books
                    kits.auto(g, 0)
                    kits.auto(g, 0)

    def test_milestones(self):
        g = engine.new()
        for n in range(1000):
            r = min(4, max(0, n // 10 - 1))
            g["breaks"][0], g["reborn"][0] = n, r
            self.assertEqual(native.milestone(n, r), ascend.reference_cost(g, 0), (n, r))

    def test_oversized_save_fields(self):
        g = engine.new()
        g["souls"] = 2**63
        self.assertEqual(native.reward(g, 100), engine.reference_reward(g, 100))

    def test_farm_rates(self):
        with patch.object(arena, "BACKEND", "verify"):
            for level in (1, 100, 1000, 10000):
                g = engine.new()
                g["level"] = [level] * len(engine.HERO)
                for stage in (1, 10, 15, 25, 30, 45, 60, 99, 100):
                    engine.rates(g, stage)

    def test_farm_duration_integer_prefix(self):
        g = engine.new()
        g.update(
            team=[0, 1, 2],
            level=[74480] * 10,
            depth=0,
            difficulty=1,
            pets=[8, 15, 12, 1, 19, 15, 2, 5, 1],
            pet=-1,
            souls=8390,
        )
        team = engine.activity_team(g, 0)
        with patch.object(arena, "BACKEND", "python"):
            self.assertEqual(native.rates(g, 16, team), engine.reference_rates(g, 16, team))

    def test_offline_state(self):
        g = engine.new()
        g.update(seed=6102026, stamp=datetime.datetime(2026, 12, 18, 23, 55).timestamp(), count=149)
        states = []
        for mode in ("python", "verify", "rust"):
            with patch.object(arena, "BACKEND", mode):
                arena.fight.cache_clear()
                state = copy.deepcopy(g)
                for seconds in (0.1, 60, 3600):
                    engine.advance(state, seconds)
                states.append(state)
        self.assertEqual(states[0], states[1])
        self.assertEqual(states[0], states[2])
