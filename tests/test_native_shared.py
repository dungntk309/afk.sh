"""Run the Rust writer directly so a Python fallback cannot mask protocol regressions."""
import json
import os
import socket
import subprocess
import tempfile
import time
import unittest
from pathlib import Path
from unittest.mock import patch

from afk_sh import engine, shared
from tests.test_native_cli import RUST


@unittest.skipUnless(os.name == "posix" and RUST.is_file(), "build the Unix CLI")
class NativeShared(unittest.TestCase):
    def test_two_writers(self):
        for tcp in (False, True):
            with self.subTest(tcp=tcp), tempfile.TemporaryDirectory(dir="/tmp") as tmp:
                home = Path(tmp)
                with patch.object(engine, "HOME", home), patch.object(shared, "TCP", tcp):
                    self.exercise(home, tcp)

    def exercise(self, home, tcp):
        env = dict(os.environ, AFK_TRANSPORT="tcp" if tcp else "unix", AFK_HOME=str(home), PATH="")
        cmd = [str(RUST), "__shared", str(home), "0"]
        with subprocess.Popen(cmd, env=env, stderr=subprocess.PIPE) as daemon:
            try:
                for _ in range(150):
                    if shared.endpoint().exists() or daemon.poll() is not None:
                        break
                    time.sleep(0.02)
                self.assertIsNone(daemon.poll())
                self.assertEqual(subprocess.run(cmd, env=env, timeout=5).returncode, 75)
                with shared.connect() as a, shared.connect() as b, a.makefile("rb") as ar, b.makefile("rb") as br:
                    def call(sock, stream, req):
                        sock.sendall(shared.encode(req))
                        return json.loads(stream.readline())

                    version, game, before, _, conflict = call(a, ar, ["get", -1])
                    self.assertFalse(conflict)
                    self.assertEqual(before["levels"], game["level"])
                    self.assertEqual(before["bag"], len(game["bag"]))
                    self.assertIsNone(call(b, br, ["get", -1])[2])
                    view = call(a, ar, ["get", [version, len(game["bag"])]])
                    self.assertNotIn("bag", view[1])
                    game = call(a, ar, ["begin", version])[1]
                    game["auto"] = not game["auto"]
                    self.assertEqual(call(a, ar, game), [1, ""])
                    self.assertTrue(call(b, br, ["begin", version])[4])
                    self.assertEqual(call(b, br, ["save", 1]), "✓ Đã lưu Local")
                    self.assertEqual(json.loads((home / "party.json").read_text())["auto"], game["auto"])
                    call(a, ar, ["begin", 1])
                    a.shutdown(socket.SHUT_RDWR)
                    self.assertEqual(call(b, br, ["close", 1]), "")
                self.assertFalse(shared.endpoint().exists())
                self.assertEqual(daemon.wait(timeout=5), 0)
            finally:
                if daemon.poll() is None:
                    daemon.terminate()

    def test_cloud_recovery(self):
        from tests.test_native_cloud_cli import Player
        with tempfile.TemporaryDirectory(dir="/tmp") as root:
            p = Player([str(RUST)], root)
            self.addCleanup(p.server.close)
            now = time.time()
            for args in (["collect"], ["cloud", "init"]):
                self.assertEqual(p.run(args, now)[0], 0)
            env = dict(os.environ, HOME=str(p.home), AFK_HOME=str(p.save), PATH="",
                       AFK_TRANSPORT="unix", AFK_CLOUD_ENDPOINT=p.server.url)
            original = p.server.call
            p.server.call = lambda *args: (503, {})
            for offline in (True, False):
                if not offline:
                    p.server.call = original
                with patch.object(engine, "HOME", p.save), patch.object(shared, "TCP", False), subprocess.Popen(
                    [str(RUST), "__shared", str(p.save), "0"], env=env
                ) as daemon:
                    try:
                        for _ in range(200):
                            if shared.endpoint().exists() or daemon.poll() is not None:
                                break
                            time.sleep(.02)
                        with shared.connect() as sock, sock.makefile("rb") as reader:
                            sock.settimeout(10)
                            def call(req):
                                sock.sendall(shared.encode(req))
                                return json.loads(reader.readline())
                            v, game, _, notice, _ = call(["get", -1])
                            if offline:
                                self.assertIn("Offline", notice)
                                game = call(["begin", v])[1]
                                changed = game["auto"] = not game["auto"]
                                v, err = call(game)
                                self.assertFalse(err)
                                self.assertIn("Chờ đồng bộ", call(["save", v]))
                            else:
                                self.assertEqual(game["auto"], changed)
                                self.assertIn("Local & Cloud", call(["save", v]))
                            call(["close", v])
                        self.assertEqual(daemon.wait(timeout=5), 0)
                        self.assertEqual((p.save / ".cloud-pending").exists(), offline)
                    finally:
                        if daemon.poll() is None:
                            daemon.terminate()
            self.assertEqual(p.server.state()[1]["auto"], changed)
