import copy
import datetime
import json
import os
import time
import unittest
from unittest.mock import patch

from afk_sh import arena, engine, native, studio

HAVE_CORE = native.LIB.is_file() and native.has_advance()
STAMP = 1800000000


def setUpModule():
    # Windows lacks tzset. Midnight fixtures use the local calendar on both sides.
    if not hasattr(time, "tzset"):
        return
    global _TZ
    _TZ = os.environ.get("TZ")
    os.environ["TZ"] = "Asia/Ho_Chi_Minh"
    time.tzset()


def tearDownModule():
    if not hasattr(time, "tzset"):
        return
    if _TZ is None:
        os.environ.pop("TZ", None)
    else:
        os.environ["TZ"] = _TZ
    time.tzset()


def saved(g):
    return json.dumps({k: v for k, v in g.items() if k not in ("_when", "_away")}, ensure_ascii=False)


def clear():
    arena.fight.cache_clear()
    native._rates.cache_clear()


def game(seed=6102026, stamp=STAMP, **fields):
    g = engine.new()
    g.update(seed=seed, stamp=stamp, **fields)
    return g


def strong(g, level=45, stage=34, best=None):
    for h in g["owned"]:
        g["level"][h] = level
        g["peak"][h] = level
        g["breaks"][h] = level // 10
    best = stage - 1 if best is None else best
    g.update(stage=stage, frontier=best + 1, best=best, record=best)
    return g


def geared(g):
    """Worn and bagged items from seeded chests, with rune lists as the game leaves them."""
    import random

    state = random.getstate()
    random.seed(g["seed"])
    try:
        g["chests"] = {"12:2": 30, "8:1": 20}
        engine.open_boxes(g, 50)
        engine.equip_best(g)
        for h in g["owned"]:
            engine.profile(g, h)
    finally:
        random.setstate(state)
    return g


def scenarios():
    """(name, base game, [(action, value)]). Values for sync are offsets from stamp."""
    out = []
    g = game()
    d = engine.encounter(g)["duration"]
    out.append(("fresh ticks", g, [
        ("advance", -1), ("advance", 0), ("advance", 1e-9), ("advance", d - 2e-7),
        ("advance", 2e-7), *[("advance", 0.5)] * 30, ("advance", d * 3 + 0.25),
    ]))
    out.append(("offline", game(), [
        ("sync", 60), ("sync", 3660), ("sync", 3660), ("sync", 3000),
        ("sync", 3660 + 28800), ("sync", 3660 + 28800 + 12 * 3600),
        ("sync", 3660 + 28800 + 12 * 3600 + 13 * 3600),
    ]))
    g = game()
    g["runes"][3] = 2
    out.append(("rune limit", g, [("sync", 14 * 3600), ("sync", 14 * 3600 + 15 * 3600)]))
    g = strong(game(seed=11), stage=34)
    g.update(keys={"34": 1}, waves=4, count=149)
    out.append(("auto boss and chest 150", g, [("sync", 1800), ("sync", 7200)]))
    g = strong(game(seed=12), level=60, stage=99, best=99)
    g.update(keys={"100": 2}, waves=4)
    out.append(("cap", g, [("sync", 3600)], dict(HP_MULT=0.001, ATK_MULT=0.001)))
    g = strong(game(seed=12), level=300, stage=99, best=99)
    g.update(difficulty=4, unlocked=4, keys={"100": 2}, waves=4)
    out.append(("depth", g, [("sync", 1800), ("sync", 3 * 3600)], dict(HP_MULT=1e-6, ATK_MULT=1e-6)))
    g = strong(game(seed=13), level=1, stage=60, best=59)
    g["hardcore"] = True
    out.append(("hardcore boss", g, [("advance", 120), ("advance", 120), ("sync", 3600)]))
    for level in (6, 8):  # falls in a Rust wave, then at a boss in Python
        g = strong(game(seed=13), level=level, stage=10, best=9)
        g["hardcore"] = True
        out.append((f"hardcore {level}", g, [("sync", 3600), ("sync", 7200)]))
    g = strong(game(seed=14), level=8, stage=40, best=39)
    g["next_stage"] = 7
    out.append(("loss and next_stage", g, [("sync", 600), ("sync", 3600)]))
    g = strong(game(seed=15), level=30, stage=25)
    g.update(gate=True, auto=False, keys={"25": 3})
    out.append(("gate manual", g, [("sync", 1800)]))
    g = strong(game(seed=16), level=50, stage=45)
    g["team"] = [0, -1, -1]
    out.append(("empty slots elite", g, [("sync", 2400)]))
    g = strong(game(seed=17), level=20, stage=12)
    g["mission"] = [0, 30]
    g["mastery"] = [3995, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    out.append(("mission and mastery", g, [("advance", 45), ("sync", 1200)]))
    g = game(seed=18)
    for h in g["owned"]:
        g["personal"][h] = engine.xp_limit(1) - 5
    out.append(("level up", g, [("sync", 900)]))
    g = game(seed=19, extra={"mod": [3, 1]}, unknown={"x": [1, 2.5]})
    for k in ("key_gap", "stones", "xp_tenths", "history", "tasks", "week_tasks"):
        g.pop(k, None)
    out.append(("missing optional and extra", g, [("sync", 1800)]))
    g = game(seed=20)
    for k in ("legacy", "orders", "guides", "history", "ruin_runs"):
        g.pop(k, None)
    engine.migrate(g)
    out.append(("migrated save", g, [("sync", 1800)]))
    for day in (18, 20):  # Fri → Sat, Sun → Mon in Asia/Ho_Chi_Minh
        midnight = datetime.datetime(2026, 12, day + 1).timestamp()
        g = strong(game(seed=21 + day, stamp=midnight - 900), level=25, stage=20)
        out.append((f"midnight {day}", g, [("sync", 600), ("sync", 1800), ("sync", 1800)]))
    g = game(seed=22, gold=2**70)
    out.append(("big numbers", g, [("sync", 600)]))
    g = geared(game(seed=23))
    out.append(("gear and runes", g, [("sync", 3600)]))
    g = geared(game(seed=24))
    g["presets"][0] = dict(copy.deepcopy({k: g[k] for k in ("team", "kit", "pet", "orders")}),
                           gear=engine.gear_ids(g))
    g["presets"][2] = dict(g["presets"][0], team=[1, 0, -1])
    g["presets"][0]["gear"] = {k: v[::-1] for k, v in g["presets"][0]["gear"].items()}
    g["bag"].extend(g["gear"][0][:2])
    g.update(auto_sets=True)
    out.append(("saved sets", g, [("sync", 1800)]))
    g2 = copy.deepcopy(g)
    g2["priority"] = 1
    out.append(("saved sets gold", g2, [("sync", 1800)]))
    g = strong(game(seed=25), level=19, stage=5, best=4)
    for h in g["owned"]:
        g["personal"][h] = engine.xp_limit(19) - 300
        g["breaks"][h] = 5
    g.update(gate=True, waves=0)  # a level up wins the boss check and lifts the gate
    out.append(("gate after level up", g, [("sync", 1200)]))
    g = game(seed=26, kit_auto=False)
    out.append(("manual skills", g, [("sync", 1800)]))
    out.extend(boss_scenarios())
    return [o if len(o) == 4 else (*o, {}) for o in out]


def boss_scenarios():
    """Won bosses that afk-core resolves inside afk_advance."""
    out = []
    g = strong(game(seed=27), level=60, stage=20, best=19)
    g.update(keys={"20": 1, "21": 1, "22": 2}, waves=4, fresh=["tower"])
    easy = dict(HP_MULT=0.05, ATK_MULT=0.05)
    out.append(("boss unique and features", g, [("sync", 1200), ("sync", 3 * 3600)], easy))
    g = strong(game(seed=28), level=70, stage=29, best=28)
    g.update(keys={"29": 1, "30": 1}, waves=4, pin=29)
    g.pop("fresh", None)
    out.append(("boss pin and new fresh", g, [("sync", 2 * 3600)], easy))
    g = geared(strong(game(seed=29), level=55, stage=14, best=14))
    g.update(keys={"15": 1}, waves=4, priority=1)
    out.append(("boss with gear", g, [("sync", 2400)], {}))
    for seed, stage in ((27, 20), (28, 29), (30, 7)):  # lost: reports.defeat, gate, reset
        g = strong(game(seed=seed), level=60 if stage > 10 else 4, stage=stage, best=stage - 1)
        g.update(keys={str(stage): 2}, waves=4)
        out.append((f"boss defeat {stage}", g, [("sync", 1200), ("sync", 3 * 3600)], {}))
    return out


@unittest.skipUnless(HAVE_CORE, "build release core")
class Matrix(unittest.TestCase):
    def setUp(self):
        self.addCleanup(clear)
        self.addCleanup(setattr, native, "LIMIT", None)
        self.addCleanup(setattr, native, "FULL", True)

    def run_steps(self, base, steps, mode, limit=None, tweaks=None, full=True):
        native.FULL = full
        for k, v in (tweaks or {}).items():
            p = patch.object(arena, k, v)
            p.start()
            self.addCleanup(p.stop)
        clear()
        native.LIMIT = limit
        g = copy.deepcopy(base)
        pending = g["pending"]
        start = base["stamp"]
        states = []
        before = native.STATS["waves"]
        with patch.object(arena, "BACKEND", mode):
            for action, value in steps:
                arg = start + value if action == "sync" else value
                result = getattr(engine, action)(g, arg)
                self.assertIs(g["pending"], pending)
                states.append((result, copy.deepcopy(g), saved(g)))
        for k in tweaks or {}:
            setattr(arena, k, None)
        native.FULL = True
        return states, native.STATS["waves"] - before

    def test_matrix(self):
        rust_waves = 0
        for name, base, steps, tweaks in scenarios():
            expected, _ = self.run_steps(base, steps, "python", tweaks=tweaks)
            short = sum(v for a, v in steps if a == "sync") <= 4 * 3600
            # whole advance in afk_advance_full, then the wave-by-wave hand-off
            runs = [("rust", None, True), ("verify", None, True), ("rust", None, False)]
            if short:  # small hand-offs make every wave cross the boundary
                runs += [("rust", 1, False), ("rust", 3, False)]
            for mode, limit, full in runs:
                rejected = native.STATS["stops"].get("full-rejected", 0)
                actual, waves = self.run_steps(base, steps, mode, limit, tweaks, full)
                if mode == "rust":
                    rust_waves += waves
                if full and name != "big numbers":
                    fell = native.STATS["stops"].get("full-rejected", 0) - rejected
                    self.assertEqual(fell, 0, f"{name}: afk_advance_full declined")
                for i, (want, got) in enumerate(zip(expected, actual)):
                    diff = native.first_difference(want[1], got[1])
                    where = f"{name} mode={mode} limit={limit} step={i} {steps[i]} seed={base['seed']}"
                    self.assertIsNone(diff, where)
                    self.assertEqual(want[0], got[0], where)
                    self.assertEqual(want[2], got[2], where)
                if name == "big numbers" and mode == "rust":
                    self.assertEqual(waves, 0, "numbers past i64 must stay in Python")
        self.assertGreater(rust_waves, 1000)

    def test_rust_path_runs(self):
        g = game()
        full = native.STATS.get("full", 0)
        with patch.object(arena, "BACKEND", "rust"):
            engine.sync(g, g["stamp"] + 3600)
        self.assertEqual(native.STATS.get("full", 0), full + 1)
        self.assertGreater(g["kills"], 0)
        g = game()
        calls = native.STATS["calls"]
        with patch.object(arena, "BACKEND", "rust"), patch.object(native, "FULL", False):
            engine.sync(g, g["stamp"] + 3600)
        self.assertGreater(native.STATS["calls"], calls)

    def test_full_advance_keeps_the_fight(self):
        """A short tick keeps the running fight's snapshot as the same units."""
        g = game(seed=33)
        with patch.object(arena, "BACKEND", "rust"):
            engine.advance(g, 0.5)
            snap = g["snapshot"]
            self.assertIsInstance(snap, tuple)
            self.assertIsInstance(snap[0], arena.Unit)
            engine.advance(g, 0.5)
            self.assertIs(g["snapshot"], snap)
            bag = g["bag"]
            engine.advance(g, 3600)
            self.assertIs(g["bag"], bag)

    def test_full_limit_falls_back(self):
        """afk_advance_full giving up half way leaves g untouched for Python."""
        base = game(seed=34)
        expected, _ = self.run_steps(base, [("sync", 1800)], "python")
        rejected = native.STATS["stops"].get("full-rejected", 0)
        with patch.object(native, "FULL_LIMIT", 3):
            got, _ = self.run_steps(base, [("sync", 1800)], "rust")
        self.assertGreater(native.STATS["stops"].get("full-rejected", 0), rejected)
        self.assertIsNone(native.first_difference(expected[0][1], got[0][1]))

    def test_boss_runs_in_rust(self):
        """Won bosses after a normal wave run in afk_advance, not in Python."""
        for name, base, steps, tweaks in boss_scenarios():
            expected, _ = self.run_steps(base, steps, "python", tweaks=tweaks)
            for full in (True, False):
                bosses = native.STATS["bosses"]
                actual, _ = self.run_steps(base, steps, "rust", tweaks=tweaks, full=full)
                self.assertGreater(native.STATS["bosses"], bosses, name)
                if name.startswith("boss defeat"):
                    self.assertTrue(actual[0][1]["loss"], name)
                for want, got in zip(expected, actual):
                    self.assertIsNone(native.first_difference(want[1], got[1]), name)
                    self.assertEqual(want[2], got[2], name)

    def test_boss_unique_item_from_rust(self):
        _, base, _, easy = boss_scenarios()[0]
        expected, _ = self.run_steps(base, [("sync", 1200)], "python", tweaks=easy)
        bosses = native.STATS["bosses"]
        actual, _ = self.run_steps(base, [("sync", 1200)], "rust", tweaks=easy)
        self.assertGreater(native.STATS["bosses"], bosses)
        g = actual[0][1]
        unique = [i for i in g["bag"] if len(i) > 7 and i[7].get("unique")]
        self.assertEqual(len(unique), 1)
        self.assertGreaterEqual(g["record"], 20)
        self.assertIn("dungeon", g["fresh"])
        self.assertEqual(expected[0][2], actual[0][2])

    def test_fallback_keeps_one_result(self):
        """A core that rejects every call or loses symbols must give the Python result."""
        base = game(seed=31)
        expected, _ = self.run_steps(base, [("sync", 7200)], "python")
        lib = native.library()
        with patch.object(lib, "afk_advance_full", lambda payload: None):
            got, _ = self.run_steps(base, [("sync", 7200)], "rust")
        self.assertIsNone(native.first_difference(expected[0][1], got[0][1]))
        native.FULL = False
        self.addCleanup(setattr, native, "FULL", True)
        with patch.object(native, "advance_waves", lambda *a, **k: None):
            got, _ = self.run_steps(base, [("sync", 7200)], "rust", full=False)
        self.assertIsNone(native.first_difference(expected[0][1], got[0][1]))
        with patch.object(native, "has_advance", lambda: False):
            got, _ = self.run_steps(base, [("sync", 7200)], "rust")
        self.assertIsNone(native.first_difference(expected[0][1], got[0][1]))
        real = lib.afk_advance
        with patch.object(lib, "afk_advance", lambda payload: None):
            got, _ = self.run_steps(base, [("sync", 7200)], "rust", full=False)
        self.assertIs(lib.afk_advance, real)
        self.assertIsNone(native.first_difference(expected[0][1], got[0][1]))

    def test_verify_reports_mismatch(self):
        g = game(seed=32)
        real = native.advance_waves

        def wrong(g, party, spent, limit=None):
            out = real(g, party, spent, limit)
            if out and out[2]:
                g["gold"] += 1
            return out

        with patch.object(arena, "BACKEND", "verify"), patch.object(native, "advance_waves", wrong), \
                patch.object(native, "FULL", False):
            with self.assertRaisesRegex(AssertionError, r"g\['gold'\]"):
                engine.sync(g, g["stamp"] + 3600)
        real_full = native.advance_full

        def wrong_full(g, seconds):
            done = real_full(g, seconds)
            g["gold"] += 1
            return done

        g = game(seed=32)
        with patch.object(arena, "BACKEND", "verify"), patch.object(native, "advance_full", wrong_full):
            with self.assertRaisesRegex(AssertionError, r"g\['gold'\]"):
                engine.sync(g, g["stamp"] + 3600)


class Offline(unittest.TestCase):
    def test_limit_notice(self):
        g = engine.new()
        g["runes"][3] = 2
        before = engine.snapshot(g)
        g["stamp"] += 14 * 3600
        self.assertNotIn("Giới hạn", engine.away(before, g))
        g["stamp"] += 3600
        self.assertIn("Giới hạn AFK 14 giờ", engine.away(before, g))
        self.assertIn("Giới hạn AFK 14 giờ", "\n".join(studio.welcome(g, before)))

    def test_reference_sync_is_python(self):
        g = engine.new()
        with patch.object(native, "advance_waves", side_effect=AssertionError):
            engine.reference_sync(g, g["stamp"] + 600)

    @unittest.skipUnless(native.LIB.is_file(), "build release core")
    def test_actions(self):
        self.addCleanup(arena.fight.cache_clear)
        self.addCleanup(native._rates.cache_clear)
        for day in (19, 21):
            midnight = datetime.datetime(2026, 12, day).timestamp()
            base = engine.new()
            base.update(seed=6102026, stamp=midnight - 260, count=149, mission=[0, 120],
                        extra={"mod": [3, 1]}, next_stage=1)
            duration = engine.encounter(base)["duration"]
            steps = [
                ("advance", -1), ("advance", 0), ("advance", duration - 2e-7),
                ("advance", 2e-7), ("sync", midnight - 200), ("sync", midnight + 500),
                ("sync", midnight + 500), ("sync", midnight - 10),
            ]
            expected = []
            for mode in ("python", "rust", "verify"):
                arena.fight.cache_clear()
                native._rates.cache_clear()
                g = copy.deepcopy(base)
                pending = g["pending"]
                full = native.STATS.get("full", 0)
                with patch.object(arena, "BACKEND", mode), patch.object(
                    native, "wave", wraps=native.wave
                ) as wave:
                    for i, (action, value) in enumerate(steps):
                        with self.subTest(day=day, mode=mode, step=i, action=action, value=value):
                            result = getattr(engine, action)(g, value)
                            self.assertIs(g["pending"], pending)
                            save = {k: v for k, v in g.items() if k not in ("_when", "_away")}
                            state = result, g, json.dumps(save, ensure_ascii=False)
                            if mode == "python":
                                expected.append(copy.deepcopy(state))
                            else:
                                self.assertEqual(expected[i], state)
                    self.assertEqual(g["tasks"]["day"], f"2026-12-{day}")
                    self.assertEqual(g["mission"][1], 0)
                    if mode != "python":
                        self.assertGreater(wave.call_count + native.STATS.get("full", 0) - full, 0)
