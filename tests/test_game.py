import copy
import json
import os
from unittest import mock

if os.name != "nt":
    import pty
import select
import subprocess
import tempfile

if os.name != "nt":
    import termios
import time
import unittest
from pathlib import Path

from afk_sh import engine as e
from afk_sh import ui


class TestGame(unittest.TestCase):
    @mock.patch.object(e, "keys", lambda g, s=None: 1)
    def test_offline_equals_live(self):
        g = e.new()
        other = copy.deepcopy(g)
        for _ in range(2400):
            e.advance(g, 0.5)
        e.advance(other, 1200)
        self.assertEqual(g["pending"], other["pending"])
        self.assertAlmostEqual(g["elapsed"], other["elapsed"])
        self.assertEqual(g["stage"], other["stage"])
        self.assertEqual(g["gate"], other["gate"])
        self.assertEqual(g["level"], other["level"])
        self.assertEqual(g["personal"], other["personal"])
        self.assertGreater(g["best"], 0)

    def test_cap_claim(self):
        g = e.new()
        e.sync(g, g["stamp"] + 86400)
        self.assertEqual(g["pending"]["seconds"], 43200)
        before = g["gold"] + g["pending"]["gold"]
        count = e.loot_count(g) + e.loot_count(g["pending"])
        e.claim(g)
        e.claim(g)
        self.assertEqual(g["gold"], before)
        self.assertEqual(e.loot_count(g), count)
        self.assertEqual(len(e.open_boxes(g, count)), count)
        self.assertFalse(g["chests"])

    def test_items(self):
        g = e.new()
        g["level"][1] = 2
        g["bag"] = [[1, 0, 0, 2, 1], [1, 0, 1, 4, 2], [1, 0, 4, 3, 1]]
        e.equip_best(g)
        self.assertEqual(e.power(g["gear"][1][0]), 4)
        e.salvage(g)
        self.assertEqual(g["dust"], 1)
        self.assertEqual(len(g["bag"]), 1)
        self.assertEqual(g["bag"][0][2], 4)
        g["dust"] = 6
        e.rune(g, 3)
        self.assertEqual(g["runes"][3], 1)
        self.assertEqual(g["dust"], 0)

    def test_party(self):
        g = e.new()
        g.update(owned=[0, 1, 2, 3], team=[0, 1, 2])
        ui.swap(g, 3, 0)
        ui.swap(g, 1, 2)
        self.assertEqual(g["team"], [3, 2, 1])
        e.upgrade(g, 1, True)
        self.assertGreater(g["level"][1], 1)
        self.assertGreaterEqual(min(g["xp"], g["gold"]), 0)
        for i in range(5):
            g["priority"] = i
            e.reset(g)
            self.assertTrue(e.encounter(g)["win"])

    @mock.patch.object(e, "keys", lambda g, s=None: 1)
    def test_clear(self):
        g = e.new()
        g["level"] = [10**8] * len(e.HERO)  # gearless: needs a huge level now
        e.advance(g, 3600)
        self.assertEqual(g["best"], 100)
        self.assertFalse(g["boss"])
        self.assertEqual(g["stage"], 100)
        self.assertIn("100:4:1", g["pending"]["chests"])

    def test_layout(self):
        g = e.new()
        for h in range(5, 25):
            self.assertLessEqual(len(ui.combat(g, 60, h)), h)
            for m in ui.PAGES:
                self.assertLessEqual(len(ui.panel(g, m, 0, [], 60, h)), h)
        self.assertLessEqual(len(ui.compact(g)), 40)

    @unittest.skipIf(os.name == "nt", "requires Unix PTY")
    @mock.patch.object(e, "keys", lambda g, s=None: 1)
    def test_terminal(self):
        with tempfile.TemporaryDirectory() as tmp:
            master, slave = pty.openpty()

            def play(keys, rows):
                termios.tcsetwinsize(slave, (rows, 72))
                proc = subprocess.Popen(
                    ["./afk"],
                    stdin=slave,
                    stdout=slave,
                    stderr=slave,
                    env=dict(os.environ, AFK_HOME=tmp),
                )
                out = b""
                try:
                    end = time.monotonic() + 3
                    while time.monotonic() < end and b"\x1b[1;1H" not in out:
                        if select.select([master], [], [], 0.03)[0]:
                            out += os.read(master, 65536)
                    os.write(master, keys)
                    while time.monotonic() < end and proc.poll() is None:
                        if select.select([master], [], [], 0.03)[0]:
                            out += os.read(master, 65536)
                    self.assertEqual(proc.poll(), 0, out[-400:])
                finally:
                    if proc.poll() is None:
                        proc.kill()
                        proc.wait()
                return json.loads((Path(tmp) / "party.json").read_text())

            try:
                g = play(b"i3esh\x1b[B\rcvq", 8)
                self.assertTrue(g["compact"])
                self.assertEqual(g["level"][1], 2)
                self.assertTrue(any(any(row) for row in g["gear"]))
                g["stamp"] -= 600
                (Path(tmp) / "party.json").write_text(json.dumps(g))
                g = play(b"z", 1)
                self.assertGreater(g["pending"]["kills"], 0)
                g["keys"] = {str(n): 1 for n in range(1, 101)}
                (Path(tmp) / "party.json").write_text(json.dumps(g))
                g = play(b"vci3esh\x1b[A1fbq", 24)
                self.assertEqual(g["team"][0], e.roster(g) - 1)
                self.assertTrue(g["boss"])
                self.assertFalse(g["compact"])
            finally:
                os.close(master)
                os.close(slave)
