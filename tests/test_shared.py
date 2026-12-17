import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest.mock import patch

from afk_sh import engine as e
from afk_sh.cloud import Cloud


class CloudTest(unittest.TestCase):
    def test_snapshot(self):
        a = Cloud.__new__(Cloud)
        a.rev = 0
        row = {}

        def rpc(known, candidate=None):
            if candidate and known == 0:
                row.update(payload=candidate, revision=1)
                return dict(ok=True, revision=1)
            return dict(ok=False, **row)

        a.rpc = rpc
        game = e.new()
        self.assertTrue(a.write(game))
        self.assertFalse(a.write(game))
        self.assertEqual(a.load()["gold"], game["gold"])


@unittest.skipIf(os.name == "nt", "Unix socket")
class LocalTest(unittest.TestCase):
    def test_two_sessions(self):
        from afk_sh.shared import Session, SharedGame

        with (
            tempfile.TemporaryDirectory(dir="/tmp") as tmp,
            patch.object(e, "HOME", Path(tmp)),
            patch.object(e, "SAVE", Path(tmp) / "party.json"),
        ):
            a = Session()
            b = Session()
            x, y = SharedGame(), SharedGame()
            try:
                a.frame(x)
                b.frame(y)
                self.assertFalse(a.frame(x, "begin"))
                x["auto"] = not x["auto"]
                a.frame(x)
                self.assertTrue(b.frame(y, "begin"))
                self.assertEqual(x["auto"], y["auto"])
                a.close()
                self.assertFalse(b.frame(y, "begin"))
                y["priority"] = 1
                b.frame(y)
                self.assertEqual(e.load()["priority"], 1)
            finally:
                a.close()
                b.close()
            for _ in range(80):
                if not (e.HOME / "party.sock").exists():
                    break
                time.sleep(0.025)
            self.assertEqual(e.load()["auto"], x["auto"])

    def test_terminals(self):
        import pty
        import select

        with tempfile.TemporaryDirectory(dir="/tmp") as tmp:
            games = []
            try:
                for _ in range(2):
                    master, slave = pty.openpty()
                    proc = subprocess.Popen(
                        [sys.executable, "afk", "--compact", "--no-animation"],
                        stdin=slave,
                        stdout=slave,
                        stderr=subprocess.PIPE,
                        env=dict(os.environ, AFK_HOME=tmp),
                    )
                    os.close(slave)
                    games.append((master, proc))
                    self.assertTrue(select.select([master], [], [], 6)[0])
                    self.assertIn(b"1049h", os.read(master, 65536), proc.poll())
                time.sleep(0.25)
                # F5 from the second terminal must not close either client.
                master = games[1][0]
                os.write(master, b"\x1b[15~")
                output = b""
                end = time.monotonic() + 4
                while b"Local" not in output and time.monotonic() < end:
                    if select.select([master], [], [], 0.1)[0]:
                        output += os.read(master, 65536)
                self.assertIn(b"Local", output)
                self.assertTrue((Path(tmp) / "party.json").exists())
                os.write(games[0][0], b"a")
                time.sleep(0.4)
                for master, proc in games:
                    os.write(master, b"q")
                    end = time.monotonic() + 4
                    while proc.poll() is None and time.monotonic() < end:
                        if select.select([master], [], [], 0.1)[0]:
                            try:
                                os.read(master, 65536)
                            except OSError:
                                break
                    proc.wait(timeout=1)
                    self.assertEqual(proc.returncode, 0, proc.stderr.read())
                time.sleep(0.3)
                self.assertTrue((Path(tmp) / "party.json").exists())
            finally:
                for master, proc in games:
                    os.close(master)
                    proc.wait(timeout=5)
                    proc.stderr.close()
