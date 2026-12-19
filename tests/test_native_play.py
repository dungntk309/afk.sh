"""The Rust client loop (cli/src/ui.rs) against afk_sh.ui.play, key for key.

Both sides start from the same save in a temporary folder with a fixed clock,
random seed, terminal size and key list; every frame (the lines before
styling) and the final save must match. Python's play runs in process with its
keyboard, clocks and terminal mocked; the Rust one is `afk __script`."""

import copy
import datetime as dt
import io
import json
import os
import random
import shutil
import subprocess
import sys
import tempfile
import time
import types
import unittest
from pathlib import Path
from unittest import mock

from tests.test_native_cli import ROOT, RUST
from tests.test_native_ui import lines as js

NOW = 1_800_000_000.0
MONO = 1000.0
SEED = 7
FRESH = 4242  # seed of the first unseeded random.Random() (dungeon, runes, daily chest)


def python_play(home, g, keys, w, h, step, argv=(), away=None):
    from afk_sh import cli, daily, runes, ui
    from afk_sh import engine as e
    from afk_sh import progress as pg

    random.seed(SEED)
    pg.RESET_ARMED[0] = 0.0  # a new process on the Rust side
    args = cli.parse(list(argv))
    if away:
        g["_away"] = tuple(away)
    clock = [MONO]
    frames = []
    queue = ["\x1b" if k == "esc" else k for k in keys]

    def fake_key(timeout=0.12):
        clock[0] += step
        if not queue:
            raise KeyboardInterrupt
        return queue.pop(0)

    real_style = ui.style

    def capture(lines, a, width):
        frames.append(js(lines))
        return real_style(lines, a, width)

    class Canvas:
        failed = True
        visible = False

        def frame(self, *a, **k):
            return ""

        def clear(self):
            pass

    class FakeDateTime(dt.datetime):
        @classmethod
        def now(cls, tz=None):
            return cls.fromtimestamp(NOW, tz)

    class FakeDate(dt.date):
        @classmethod
        def today(cls):
            return cls.fromtimestamp(NOW)

    fresh = [0]

    def fresh_random(*a):
        if a:
            return random.Random(*a)
        fresh[0] += 1
        return random.Random(FRESH + fresh[0] - 1)

    shim = types.SimpleNamespace(**{k: getattr(random, k) for k in dir(random) if not k.startswith("__")})
    shim.Random = fresh_random
    patches = [
        mock.patch.object(e, "HOME", home),
        mock.patch.object(e, "SAVE", home / "party.json"),
        mock.patch.object(runes, "random", shim),
        mock.patch.object(daily, "random", shim),
        mock.patch.object(dt, "datetime", FakeDateTime),
        mock.patch.object(dt, "date", FakeDate),
        mock.patch.object(ui, "key", fake_key),
        mock.patch.object(ui, "style", capture),
        mock.patch.object(shutil, "get_terminal_size", lambda *a: os.terminal_size((w, h))),
        mock.patch.object(time, "monotonic", lambda: clock[0]),
        mock.patch.object(time, "time", lambda: NOW),
        mock.patch.object(sys, "stdout", io.StringIO()),
    ]
    for p in patches:
        p.start()
    try:
        ui.play(g, args, Canvas())
    except KeyboardInterrupt:
        pass
    finally:
        for p in reversed(patches):
            p.stop()
    g.pop("_away", None)
    return frames, json.loads(json.dumps(g))


def rust_play(home, g, keys, w, h, step, argv=(), away=None):
    spec = {"g": g, "keys": list(keys), "w": w, "h": h, "mono": MONO, "step": step, "argv": list(argv)}
    if away:
        spec["summary"], spec["before"] = away
    env = dict(os.environ, AFK_NOW=repr(NOW), AFK_SEED=str(SEED), AFK_HOME=str(home), AFK_FRESH=str(FRESH))
    env.pop("AFK_MOD", None)
    p = subprocess.run([str(RUST), "__script"], input=json.dumps(spec, ensure_ascii=False), capture_output=True,
                       text=True, encoding="utf8", env=env, timeout=300, cwd=ROOT)
    if p.returncode:
        raise AssertionError(p.stderr)
    out = json.loads(p.stdout)
    return [f["lines"] for f in out["frames"]], out["g"]


def save(kind):
    """A save two hours into a new game, or a late game with a full bag."""
    from afk_sh import engine as e

    random.seed(3)
    g = e.new()
    g["stamp"] = NOW - 2 * 3600
    e.sync(g, NOW)
    if kind == "late":
        g["level"] = [90] * len(g["level"])
        g["gold"] = 10**7
        g["record"] = g["frontier"] = 90
        g["coins"] = 30
        g["dust"] = 5000
        e.claim(g)
        e.open_boxes(g, 50)
        e.equip_best(g)
    g["stamp"] = NOW
    g.pop("_when", None)
    return json.loads(json.dumps(g))


@unittest.skipUnless(RUST.is_file(), "cargo build --release --manifest-path cli/Cargo.toml")
class Play(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.new = save("new")
        cls.late = save("late")
        from afk_sh import progress as pg

        cls.menu = pg.menu_of(cls.late)

    def go(self, page):
        return ["m"] + ["down"] * self.menu.index(page) + ["\r"]

    def check(self, g, keys, w=100, h=30, argv=("--hide-battle",), step=0.3, away=None):
        with tempfile.TemporaryDirectory(prefix="afk-play-") as tmp:
            home = Path(tmp)
            want, want_g = python_play(home, copy.deepcopy(g), keys, w, h, step, argv, copy.deepcopy(away))
            for f in home.iterdir():
                f.unlink()
            got, got_g = rust_play(home, copy.deepcopy(g), keys, w, h, step, argv, copy.deepcopy(away))
        self.assertEqual(len(want), len(got))
        for n, (a, b) in enumerate(zip(want, got)):
            self.assertEqual(a, b, f"frame {n} after {keys[:n]}")
        self.assertEqual(want_g, got_g)

    def test_navigation(self):
        self.check(self.new, ["i", "down", "esc", "h", "down", "d", "right", "esc", "r", "f", "l", "?", "esc",
                              "m", "down", "down", "\r", "esc", "esc"])

    def test_toggle_battle_and_open_chests(self):
        g = copy.deepcopy(self.late)
        g["chests"] = {"12:2": 35}
        self.check(g, ["j", "j", "i", "1", "i", "2", "i", "3", "esc", "j", "j"], argv=())

    def test_auto_set_uses_bag_during_battle_toggle(self):
        from afk_sh import engine

        g = copy.deepcopy(self.late)
        g["presets"][0] = dict(team=g["team"][:], gear=engine.gear_ids(g))
        g.update(auto_sets=True, priority=0, snapshot=None, elapsed=0.0)
        for row in g["gear"]:
            for slot, item in enumerate(row):
                if item:
                    g["bag"].append(item)
                    row[slot] = None
        self.check(g, ["j", "j", "i", "esc"], argv=())

    def test_loot(self):
        self.check(self.new, ["c", "esc", "i", "3", "down", "d", "g", "esc", "e", "esc", "i", "\r", "\r", "esc",
                              "f", "s", "esc", "h", "\r", "x", "2", "s", "esc", "p", "esc", "esc"])

    def test_late_game(self):
        self.check(self.late, ["i", "t", "right", "down", "right", "\r", "\r", "esc", "esc", "h", "d", "right",
                               "down", "\r", "u", "\r", "esc", "esc", "r", "\r", "down", "\r", "f", "down", "\r",
                               "b", "a", "l", "?", "esc"])

    def test_every_activity(self):
        """Enter each page of the menu, read its guide, act twice, watch the replay."""
        for page in self.menu:
            with self.subTest(page=page):
                self.check(self.late, self.go(page) + ["d", "d", "", "down", "\r", "", "", "\r", "\r", "", "", "\r",
                                                       "", "left", "right", "a", "", "", "\r", "", "esc", "esc",
                                                       "esc"], argv=(), step=0.15)

    def test_fight_screen(self):
        self.check(self.late, ["", "", "j", "", "j", "", "v", "", "v", "y", "y", "y", "b", "", "", "a", ""],
                   argv=(), step=0.07)

    def test_climb(self):
        self.check(self.late, self.go("tower") + ["a"] + [""] * 14 + ["a", "n", "", "esc", "esc"], argv=(), step=0.4)
        self.check(self.late, self.go("dungeon") + ["right", "left", "a"] + [""] * 8
                   + ["n", "", "esc", "\r", "\r", "", "esc"], argv=(), step=0.4)

    def test_spins(self):
        self.check(self.late, self.go("wheel") + ["", "\r"] + [""] * 12 + ["\r", "down", "\r", "\r", "", "l", "esc",
                                                                             "esc"], argv=(), step=0.3)
        self.check(self.late, self.go("daily") + ["left", "right", "\r", "esc", "\r"] + [""] * 11
                   + ["\r", "\r", "", "esc", "esc"], argv=(), step=0.4)

    def test_studio(self):
        self.check(self.late, ["h", "k", "p", "down", "\r", "esc", "t", "\r", "\r", "", "", "esc", "down", "1",
                               "esc", "right", "l", "esc"], argv=(), step=0.2)
        self.check(self.late, self.go("wardrobe") + ["]", "]", "[", "g", "right", "x", "down", "x", "p", "esc", "t",
                                                     "down", "\r", "s", "esc", "esc"], argv=(), step=0.3)
        self.check(self.late, self.go("skill") + ["1", "2", "\r", "down", "1", "\r", "esc", "4", "l", "down",
                                                  "down", "down", "down", "\r", "esc", "k", "esc", "esc"])
        self.check(self.late, self.go("pets") + ["down", "\r", "p", "\r", "esc", "right", "esc"])

    def test_bag_and_heroes(self):
        self.check(self.late, ["h", "d", "u", "down", "\r", "\r", "esc", "esc", "i", "\r", "u", "\r", "esc", "esc",
                               "esc"])
        self.check(self.late, ["i", "t", "right", "right", "down", "right", "down", "down", "right", "0", "\r", "f",
                               "k", "s", "a", "down", "\r", "esc", "esc"])
        self.check(self.late, self.go("album") + ["g", "right", "left", "\r", "esc", "esc", "down", "\r", "esc",
                                                  "right", "\r", "esc", "esc"])
        self.check(self.late, ["h", "down", "1", "2", "3", "e", "s", "esc", "p", "esc", "k", "esc", "m", "esc", "f",
                               "down", "\r", "?", "esc", "esc"])
        self.check(self.late, ["h", "d", "right", "right", "]", "[", "t", "down", "down", "up", "\r", "?", "d", "d",
                               "esc", "w", "s", "esc", "e", "d", "esc"])

    def test_reset(self):
        self.check(self.late, self.go("reset") + ["\r", "down", "\r", "", "\r", "", "", "esc"])

    def test_mouse_and_tab(self):
        self.check(self.late, ["click:3:1", "click:10:29", "i", "click:5:5", "click:5:5", "esc", "\t", "\t", "\r",
                               "backtab", "\r", "esc", "h", "click:4:3", "click:4:3", "esc"])

    def test_layouts(self):
        self.check(self.late, ["", "i", "esc", "m", "\r", "esc"], w=39, h=10, argv=())
        self.check(self.late, ["", "i", "esc", "v", ""], argv=("--compact",))
        self.check(self.late, ["", "j", "", "i"], argv=("--minimal",))
        self.check(self.late, ["", "i", "esc", "h", "m", "\r"], argv=("--ascii", "--theme", "nord"))
        self.check(self.late, ["", "m", "\r", "\r"], argv=("--no-animation",))

    def test_welcome(self):
        from afk_sh import engine as e

        g = copy.deepcopy(self.new)
        g["stamp"] = NOW - 9 * 3600
        before = json.loads(json.dumps(e.snapshot(g)))
        e.sync(g, NOW)
        g.pop("_when", None)
        g = json.loads(json.dumps(g))
        away = (e.away(before, g), before)
        self.assertTrue(away[0])
        self.check(g, ["", "", "c", "esc", "", ""], argv=(), away=away)
        self.check(g, ["", "i"], h=9, argv=(), away=away)
        late = copy.deepcopy(self.late)
        late["stamp"] = NOW - 3600
        self.check(late, ["", ""], argv=())


if __name__ == "__main__":
    unittest.main()
