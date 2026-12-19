"""The tutorial (onboard.check) and new-page marks (onboard.seen) in afk-core
against the Python reference after every step."""

import copy
import json
import unittest
from unittest.mock import patch

from afk_sh import arena, engine, native, onboard

HAVE = native.LIB.is_file() and native.has_action()


def saved(g):
    return json.dumps({k: v for k, v in g.items() if not k.startswith("_")}, ensure_ascii=False)


def base(**fields):
    g = engine.new()
    g.update(seed=7, stamp=1800000000, **fields)
    return g


# Pages in the order a new player meets the tutorial, with wrong keys between.
WALK = ["", "h", "i", "i", "", "e", "x", "", "skill", "h", "", "m", "skill", "", "m", "i"]


def scenarios():
    out = []
    g = base()
    walk = []
    for m in WALK:
        walk.append(("check", m))
        if m == "i":  # the bag screen: chests opened, then gear worn
            walk.append(("tally", 3))
        if m == "e":
            walk.append(("wear",))
    out.append(("new player", g, walk))

    g = base()
    out.append(("waits on each step", g, [("check", m) for m in ("m", "h", "", "skill", "x")]))

    g = base()
    g["tutorial"] = 6
    out.append(("last step", g, [("check", "h"), ("check", "m"), ("check", "m"), ("check", "i")]))

    g = base()
    g.pop("tutorial")
    out.append(("old save, no step", g, [("check", "i"), ("check", "i")]))

    g = base()
    g["tutorial"] = 99
    out.append(("past the end", g, [("check", "m")]))

    g = base()
    g["tutorial"] = 2
    g["gear"][3][1] = [0]  # a worn item that is not the first hero's
    out.append(("worn by another hero", g, [("check", "x")]))

    g = base()
    g["fresh"] = ["tower", "daily", "tower", "pets"]
    seen = [("seen", p) for p in ("tower", "shop", "daily", "tower", "tower", "pets")]
    out.append(("fresh marks", g, seen))

    g = base()
    g.pop("fresh")
    out.append(("no marks", g, [("seen", "tower")]))
    return out


def call(g, step):
    name, *args = step
    if name == "check":
        return onboard.check(g, *args)
    if name == "seen":
        return onboard.seen(g, *args)
    if name == "tally":
        g["tally"]["chests"] += args[0]
        return None
    if name == "wear":
        g["gear"][0][0] = [0, 1, 0, 1, 1, 0]
        return None
    raise ValueError(name)


@unittest.skipUnless(HAVE, "build release core")
class Onboard(unittest.TestCase):
    def run_steps(self, g, steps, mode):
        g = copy.deepcopy(g)
        out = []
        before = native.STATS.get("actions", 0)
        stops = dict(native.STATS["stops"])
        with patch.object(arena, "BACKEND", mode):
            for step in steps:
                msg = call(g, step)
                out.append((msg, copy.deepcopy(g), saved(g)))
        fell = {k: v - stops.get(k, 0) for k, v in native.STATS["stops"].items() if v != stops.get(k, 0)}
        return out, native.STATS.get("actions", 0) - before, fell

    def check(self, name, g, steps):
        expected, _, _ = self.run_steps(g, steps, "python")
        total = 0
        for mode in ("rust", "verify"):
            got, n, fell = self.run_steps(g, steps, mode)
            if mode == "rust":
                total = n
                self.assertFalse(fell, f"{name}: Python ran {fell}")
            for i, (want, have) in enumerate(zip(expected, got)):
                where = f"{name} {mode} step {i} {steps[i]}"
                self.assertEqual(want[0], have[0], where)
                self.assertEqual(type(want[0]), type(have[0]), where)
                self.assertIsNone(native.first_difference(want[1], have[1]), where)
                self.assertEqual(want[2], have[2], where)
        return total, expected

    def test_matrix(self):
        total = 0
        found = {}
        for name, g, steps in scenarios():
            n, found[name] = self.check(name, g, steps)
            total += n
        self.assertGreater(total, 20)
        out = found["new player"]
        self.assertEqual(out[-1][1]["tutorial"], len(onboard.STEPS))
        self.assertIn("Xong hướng dẫn", " ".join(m for m, *_ in out if m))
        self.assertEqual(found["waits on each step"][-1][1]["tutorial"], 0)
        self.assertEqual(found["fresh marks"][-1][1]["fresh"], [])
        self.assertEqual(found["old save, no step"][0][1]["tutorial"], 1)
        self.assertEqual(found["worn by another hero"][0][1]["tutorial"], 3)

    def test_done_tutorial_skips_the_core(self):
        g = base()
        g["tutorial"] = len(onboard.STEPS)
        before = native.STATS.get("actions", 0)
        with patch.object(arena, "BACKEND", "rust"):
            self.assertEqual(onboard.check(g, "m"), "")
            onboard.seen(g, "tower")
        self.assertEqual(native.STATS.get("actions", 0), before)

    def test_negative_step_runs_python(self):
        g = base()
        g["tutorial"] = -1  # Python reads STEPS[-1]
        stops = native.STATS["stops"].get("action-rejected:onboard_check", 0)
        with patch.object(arena, "BACKEND", "rust"):
            msg = onboard.check(g, "m")
        self.assertEqual(msg, "✓ Xong: " + onboard.STEPS[-1][0])
        self.assertEqual(g["tutorial"], 0)
        self.assertEqual(native.STATS["stops"]["action-rejected:onboard_check"], stops + 1)

    def test_reworded_step_is_followed(self):
        g = base()
        steps = [(("Mở kho đi",) + onboard.STEPS[0][1:])] + onboard.STEPS[1:]
        with patch.object(onboard, "STEPS", steps), patch.object(arena, "BACKEND", "rust"):
            self.assertEqual(onboard.check(g, "i"), "✓ Xong: Mở kho đi")

    def test_changed_check_runs_python(self):
        g = base()
        steps = [onboard.STEPS[0][:2] + ((lambda g, m: m == "z"),)] + onboard.STEPS[1:]
        with patch.object(onboard, "STEPS", steps), patch.object(arena, "BACKEND", "rust"):
            self.assertEqual(onboard.check(g, "i"), "")
            self.assertTrue(onboard.check(g, "z").startswith("✓"))
        self.assertGreater(native.STATS["stops"].get("action-steps:onboard_check", 0), 0)

    def test_verify_catches_a_difference(self):
        g = base()
        real = native.action

        def wrong(g, *a, **k):
            done, msg = real(g, *a, **k)
            g["tutorial"] += 1
            return done, msg

        with patch.object(arena, "BACKEND", "verify"), patch.object(native, "action", wrong):
            with self.assertRaises(AssertionError):
                onboard.check(g, "i")


if __name__ == "__main__":
    unittest.main()
