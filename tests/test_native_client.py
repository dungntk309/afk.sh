"""Exercise the native client on a real terminal without any external interpreter."""
import json
import os
import select
import subprocess
import tempfile
import time
import unittest
from pathlib import Path

from tests.test_native_cli import RUST


@unittest.skipUnless(os.name == "posix" and RUST.exists(), "build Unix CLI first")
class Client(unittest.TestCase):
    def exercise(self, demo=False, hd=False, tcp=False):
        import pty
        import termios

        with tempfile.TemporaryDirectory(dir="/tmp") as root:
            home = Path(root)
            env = dict(os.environ, PATH="", AFK_HOME=root, HOME=root, AFK_UI="rust",
                       AFK_NO_DOTS="" if hd else "1", TERM="xterm-kitty",
                       AFK_TRANSPORT="tcp" if tcp else "unix", NO_COLOR="1")
            if hd:
                env.pop("NO_COLOR")  # monochrome draws text only, as in ui.play
            for k in ("TMUX", "TMUX_PANE", "AFK_MOD"):
                env.pop(k, None)
            master, slave = pty.openpty()
            self.addCleanup(os.close, master)
            self.addCleanup(os.close, slave)
            termios.tcsetwinsize(slave, (40, 110))
            old = termios.tcgetattr(slave)
            p = subprocess.Popen([str(RUST)] + (["dots"] if demo else []), env=env,
                                 stdin=slave, stdout=slave, stderr=slave)
            buf = bytearray()

            def expect(s, timeout=10):
                stop = time.monotonic() + timeout
                while s.encode() not in buf:
                    if time.monotonic() > stop:
                        self.fail((s, p.poll(), buf[-600:]))
                    if select.select([master], [], [], .05)[0]:
                        buf.extend(os.read(master, 65536))
                buf.clear()

            try:
                if not demo:
                    expect("Thoát")  # the key row of ui.play: [Q] Thoát
                if hd:
                    expect("\033_Ga=t,f=100")
                if demo:
                    os.write(master, b"v")
                    expect("Vực Băng")
                else:
                    os.write(master, b"j")
                    expect("Đã ẩn trận")
                    termios.tcsetwinsize(slave, (14, 60))
                    os.write(master, b"v")
                    expect("\033[2J")
                    os.write(master, b"m")
                    expect("nhóm")  # the narrow menu footer: ↑↓ chọn  ←→ nhóm
                    os.write(master, b"\033[B")
                    time.sleep(.15)
                    os.write(master, b"\033[15~")
                    expect("Đã lưu Local")
                os.write(master, b"q")
                expect("\033[?1049l")
                self.assertEqual(p.wait(timeout=10), 0)
                restored = termios.tcgetattr(slave)
                # Darwin marks pending input for reprocessing on return to canonical mode.
                if os.uname().sysname == "Darwin":
                    restored[3] &= ~termios.PENDIN
                    old[3] &= ~termios.PENDIN
                self.assertEqual(restored, old)
                if not demo:
                    save = json.loads((home / "party.json").read_text())
                    self.assertTrue(save["hide_battle"])
                    self.assertTrue(save["compact"])
                    for _ in range(100):
                        if not any((home / f).exists() for f in ("party.sock", "party.port")):
                            break
                        time.sleep(.02)
                    else:
                        self.fail("writer still listening")
            finally:
                if p.poll() is None:
                    p.kill()
                    p.wait()

    def test_keys(self):
        for tcp in (False, True):
            self.exercise(tcp=tcp)

    @unittest.skipUnless((RUST.parents[3] / "renderer/target/release/afk-render").exists(), "build renderer")
    def test_graphics(self):
        self.exercise(demo=True, hd=True)
        self.exercise(hd=True)

