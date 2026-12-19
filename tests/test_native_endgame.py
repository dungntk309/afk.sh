"""Endgame pages in afk-core (endgame.act: team sets, filter, badges, difficulty,
ruins and the ruins journey, boss rush, vault, mirror, weekly boss; progress.play:
pets, trips, stage pin, loss, orders, legacy, tower; endgame.tower_season) against
the Python reference after every step, fights included."""

import copy
import json
import random
import unittest
from datetime import date, timedelta
from unittest.mock import patch

from afk_sh import arena, endgame, engine, journey, native, progress

HAVE = native.LIB.is_file() and native.has_action()


def saved(g):
    return json.dumps({k: v for k, v in g.items() if not k.startswith("_")}, ensure_ascii=False)


def clear():
    arena.fight.cache_clear()
    native._rates.cache_clear()


def base(**fields):
    g = engine.new()
    g.update(seed=7, stamp=1800000000, **fields)
    return g


EASY = dict(HP_MULT=1e-4, ATK_MULT=1e-4)
HARD = dict(HP_MULT=100.0, ATK_MULT=100.0)
SAME = dict(HP_MULT=None, ATK_MULT=None)

# (m, j) for endgame.act; h is the focused hero, 0 unless given
RUINS = [("end", "ruins", 0)] + [("end", "ruins", j) for j in (0, 1, 2, 0, 1)]
HARD_RUINS = [("end", "ruins", 1)] + [("end", "ruins", j) for j in (2, 3, 0, 1, 2)]
JOURNEY = [("end", "ruins", 2)] + [("end", "ruins", j) for j in (0, 1, 1, 0, 0, 0)]
JOURNEY_SHOP = [("end", "ruins", 2)] + [("end", "ruins", j) for j in (0, 1, 0, 1, 1, 1, 0)]
WEEKLY = [("end", m, j) for m, j in (("rush", 0), ("vault", 3), ("vault", 1), ("vault", 0),
                                     ("mirror", 0), ("mirror", 0), ("world", 0), ("world", 0))]


def scenarios():
    out = []
    g = base(best=40, record=40, unlocked=2)
    g["owned"] = list(range(6))
    g["team"] = [0, 1, 2]
    sets = [("end", "sets", 1), ("end", "sets", 4), ("set", "team", [3, 4, 5]),
            ("end", "sets", 5), ("end", "sets", 0), ("end", "sets", 1), ("end", "sets", 8),
            ("end", "sets", 8), ("set", "mission", [0, 600, 0, 40]), ("end", "sets", 0)]
    sets += [("end", "filter", j) for j in (3, 6, 0, 6)]
    sets += [("end", "badges", 0), ("end", "report", 0), ("end", "codex", 0)]
    sets += [("end", "difficulty", j) for j in (3, 0, 1, 1, 0)]
    out.append(("sets, filter, difficulty", g, sets, SAME))

    g = base(best=50, record=50, unlocked=1)
    g["owned"] = list(range(6))
    out.append(("ruins won", g, RUINS, EASY))
    out.append(("ruins hard won", g, HARD_RUINS + [("end", "ruins", 9)], EASY))
    out.append(("ruins lost", g, RUINS[:3], HARD))
    out.append(("journey won", g, JOURNEY, EASY))
    out.append(("journey with shop and rest", g, JOURNEY_SHOP, EASY))
    out.append(("journey lost", g, JOURNEY[:3], HARD))
    out.append(("weekly won", g, WEEKLY, EASY))
    out.append(("weekly lost", g, WEEKLY, HARD))

    g = base(best=30, record=30, frontier=31, dust=200, souls=3)
    g["owned"] = list(range(6))
    g["team"] = [0, 1, -1]
    play = [("play", "pets", 0), ("play", "pets", 0), ("play", "pets", 1), ("play", "pets", 0)]
    play += [("play", "trip", 1, 4), ("play", "trip", 0, 0), ("play", "trip", 0, 4)]
    play += [("set", "mission", [4, 0, 1, 30]), ("play", "trip", 0, 4)]
    play += [("play", "stage", 2), ("play", "stage", 0)]
    play += [("play", "orders", 0, 0), ("play", "orders", 1, 0), ("play", "orders", 0, 1)]
    play += [("play", "legacy", 0), ("play", "legacy", 0), ("play", "legacy", 1),
             ("play", "legacy", 2), ("play", "legacy", len(g["legacy"]))]
    play += [("play", "loss", 0)]
    out.append(("pets, trips, tactics", g, play, SAME))

    g = base(best=30, record=30, frontier=31)
    g["keys"] = {"31": 1}
    g["loss"] = dict(stage=31, name="Boss", trait="", reason="Hết giờ", left=40, at=60.0,
                     heroes=[[0, 10, 5, 0, None], [1, 4, 9, 0, 30.5]], tips=["Suýt thắng"])
    loss = [("play", "loss", 0), ("play", "loss", 2), ("play", "loss", 2)]
    out.append(("loss retry", g, loss, SAME))

    g = base(best=5, record=5, dust=50)
    out.append(("pets locked", g, [("play", "pets", 0), ("play", "pets", 3)], SAME))
    g = base(best=20, record=20, dust=3)
    out.append(("pets poor", g, [("play", "pets", 0), ("play", "pets", 3)], SAME))

    g = base(best=60, record=60, unlocked=1)
    g["owned"] = list(range(6))
    tower = [("play", "tower", 3), ("play", "tower", 0), ("play", "tower", 1), ("play", "tower", 2),
             ("play", "tower", 3), ("play", "tower", 4), ("play", "tower", 4), ("play", "tower", 0)]
    out.append(("tower won", g, tower, EASY))
    out.append(("tower lost", g, tower[:3], HARD))

    g = base(best=60, record=60, tower=23)
    old = (date.today() - timedelta(days=endgame.SEASON * 2 + 3)).isoformat()
    season = [("season",), ("set", "tower_season", old), ("season",), ("season",),
              ("set", "tower_season", None), ("season",)]
    out.append(("tower season", g, season, SAME))
    return out


def call(g, step, battles):
    name, *args = step
    if name == "set":
        g[args[0]] = copy.deepcopy(args[1])
        return None
    if name == "end":
        m, j, *h = args
        return endgame.act(g, m, j, h[0] if h else 0, battles)
    if name == "play":
        m, j, *h = args
        return progress.play(g, m, j, h[0] if h else 0, battles)
    if name == "act":
        m, j, *h = args
        return progress.act(g, m, j, h[0] if h else 0, battles)
    if name == "season":
        return endgame.tower_season(g)
    raise ValueError(name)


@unittest.skipUnless(HAVE, "build release core")
class Endgame(unittest.TestCase):
    def setUp(self):
        self.addCleanup(clear)
        state = random.getstate()
        self.addCleanup(random.setstate, state)

    def run_steps(self, g, steps, mode, mults):
        clear()
        g = copy.deepcopy(g)
        random.seed(2026)
        out = []
        battles = []
        before = native.STATS.get("actions", 0)
        stops = dict(native.STATS["stops"])
        with (
            patch.object(arena, "BACKEND", mode),
            patch.object(arena, "HP_MULT", mults["HP_MULT"]),
            patch.object(arena, "ATK_MULT", mults["ATK_MULT"]),
        ):
            for step in steps:
                msg = call(g, step, battles)
                out.append((msg, copy.deepcopy(g), saved(g), random.getstate(), len(battles)))
        fell = {k: v - stops.get(k, 0) for k, v in native.STATS["stops"].items() if v != stops.get(k, 0)}
        return out, battles, native.STATS.get("actions", 0) - before, fell

    def check(self, name, g, steps, mults):
        """Python, rust and verify agree after every step, fights included; returns
        how many actions afk-core ran and the reference steps."""
        expected, fights, _, _ = self.run_steps(g, steps, "python", mults)
        total = 0
        for mode in ("rust", "verify"):
            got, theirs, n, fell = self.run_steps(g, steps, mode, mults)
            if mode == "rust":
                total = n
                self.assertFalse(fell, f"{name}: Python ran {fell}")
            for i, (want, have) in enumerate(zip(expected, got)):
                where = f"{name} {mode} step {i} {steps[i]}"
                self.assertEqual(want[0], have[0], where)
                self.assertEqual(type(want[0]), type(have[0]), where)
                self.assertIsNone(native.first_difference(want[1], have[1]), where)
                self.assertEqual(want[2:], have[2:], where)
            self.assertEqual(len(fights), len(theirs), name)
            for i, (a, b) in enumerate(zip(fights, theirs)):
                where = f"{name} {mode} fight {i}"
                self.assertEqual(a[:3], b[:3], where)
                self.assertEqual(a[3], b[3], where)
                self.assertEqual(a[3]["team"], b[3]["team"], where)
        return total, expected

    def test_matrix(self):
        total = 0
        for name, g, steps, mults in scenarios():
            total += self.check(name, g, steps, mults)[0]
        self.assertGreater(total, 100)

    def test_outcomes_are_reached(self):
        """The matrix covers wins and losses, not one outcome by accident."""
        found = {}
        for name, g, steps, mults in scenarios():
            out, battles, _, _ = self.run_steps(g, steps, "python", mults)
            found[name] = (out, battles)
        out, _ = found["ruins won"]
        self.assertIsNone(out[-1][1]["dungeon"])
        self.assertIn("rương Thiên", out[-1][0])
        self.assertIn("Thua phòng", found["ruins lost"][0][1][0])
        out, _ = found["journey won"]
        self.assertIn("rương Thiên", out[-1][0])
        self.assertIn("Đội đã gục", found["journey lost"][0][1][0])
        self.assertIn("Đã nhận kỳ này", found["weekly won"][0][-1][0])
        self.assertIn("Chưa thắng", found["weekly lost"][0][-1][0])
        out, _ = found["tower won"]
        self.assertTrue(any(m and m.startswith("Quét tầng") for m, *_ in out))
        self.assertTrue(found["tower lost"][0][1][0].startswith("Thua"))
        out, _ = found["tower season"]
        self.assertTrue(out[2][0].startswith("Mùa Tháp mới"))
        self.assertEqual(out[2][1]["tower"], 0)
        out, _ = found["pets, trips, tactics"]
        self.assertTrue(any(m and m.startswith("+") and "mảnh" in m for m, *_ in out))
        self.assertIn("Qua ải 10", found["pets locked"][0][0][0])
        self.assertEqual(found["pets poor"][0][0][0], "Chưa đủ bụi")
        self.assertTrue(found["loss retry"][0][1][1]["boss"])

    def test_journey_after_reload(self):
        """A journey read back from JSON (party as lists) keeps going the same way."""
        g = base(best=50, record=50)
        g["owned"] = list(range(6))
        with patch.object(arena, "BACKEND", "python"):
            endgame.act(g, "ruins", 2, 0)
        g = json.loads(json.dumps(g))
        engine.migrate(g)
        steps = [("end", "ruins", j) for j in (0, 1, 0, 1, 1)]
        self.check("journey reloaded", g, steps, EASY)

    def test_party_is_units(self):
        g = base(best=50, record=50)
        g["owned"] = list(range(6))
        with (
            patch.object(arena, "BACKEND", "rust"),
            patch.object(arena, "HP_MULT", 1e-4),
            patch.object(arena, "ATK_MULT", 1e-4),
        ):
            for j in (2, 0, 1, 0, 1):
                endgame.act(g, "ruins", j, 0, [])
        party = g["dungeon"]["party"]
        self.assertIsInstance(party, tuple)
        self.assertIsInstance(party[0], arena.Unit)
        self.assertEqual(journey.party(g["dungeon"]), party)

    def test_view_cache_is_shared_in_verify(self):
        """A view of the save carries _catalog; verify compares without copying it."""
        g = base(best=60, record=60)
        view = dict(g, _catalog=object())
        with patch.object(arena, "BACKEND", "verify"):
            endgame.tower_season(view)
        self.assertIn("tower_season", view)

    def test_null_library_runs_python(self):
        g = base(best=50, record=50)
        with (
            patch.object(arena, "BACKEND", "rust"),
            patch.object(native, "action", lambda *a, **k: (False, None)),
        ):
            before = g["recycle"]
            self.assertEqual(endgame.act(g, "filter", 6, 0), "Đã cập nhật bộ lọc")
        self.assertEqual(g["recycle"], not before)

    def test_verify_catches_a_difference(self):
        g = base(best=50, record=50)
        real = native.action

        def wrong(g, *a, **k):
            done, msg = real(g, *a, **k)
            g["dust"] += 1
            return done, msg

        with patch.object(arena, "BACKEND", "verify"), patch.object(native, "action", wrong):
            with self.assertRaises(AssertionError):
                endgame.act(g, "filter", 6, 0)


if __name__ == "__main__":
    unittest.main()
