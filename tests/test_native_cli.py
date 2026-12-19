"""The Rust `afk` (cli/) against `python3 -m afk_sh`: same stdout, exit code
and save file after every command, with a fixed clock and random seed."""

import json
import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RUST = ROOT / "cli" / "target" / "release" / "afk"


def run(cmd, home, now, seed=7, extra=None):
    env = dict(os.environ, AFK_HOME=str(home), AFK_NOW=repr(now), AFK_SEED=str(seed))
    env.pop("AFK_MOD", None)
    env.update(extra or {})
    p = subprocess.run(cmd, capture_output=True, env=env, timeout=60, cwd=ROOT)
    return p.returncode, p.stdout.decode(), p.stderr.decode()


# (args, seconds to wait before it); outputs that hold a path are compared by shape
STEPS = [
    (["tmux"], 0),
    (["status"], 0),
    (["collect"], 0),
    (["status"], 5),
    (["--json", "status"], 0),
    (["tmux"], 30),
    (["collect"], 1800),
    (["open", "all"], 0),
    (["inventory"], 0),
    (["--json", "inventory"], 0),
    (["equip", "--best"], 0),
    (["upgrade", "iris", "--max"], 60),
    (["upgrade", "bram"], 0),
    (["upgrade", "sora"], 0),
    (["ascend", "bram"], 0),
    (["boss"], 0),
    (["boss"], 0),
    (["stats"], 3600),
    (["--json", "stats"], 0),
    (["expedition"], 0),
    (["expedition", "5"], 0),
    (["expedition"], 30),
    (["--json", "expedition"], 0),
    (["expedition", "claim"], 0),
    (["open", "0"], 0),
    (["open", "x"], 0),
    (["collect"], 8 * 3600),
    (["open", "3"], 0),
    (["--json", "status"], 0),
    (["--hardcore", "collect"], 0),
    (["--hardcore", "status"], 600),
    (["--version"], 0),
]


@unittest.skipUnless(RUST.is_file(), "cargo build --release --manifest-path cli/Cargo.toml")
class Cli(unittest.TestCase):
    def test_gallery_and_help_without_python(self):
        from afk_sh import gallery

        with tempfile.TemporaryDirectory() as folder:
            env = dict(AFK_PYTHON="/missing", COLUMNS="80", NO_COLOR="1")
            for args in (["--help"], ["gallery", "-h"], ["cloud", "--help"]):
                got = run([str(RUST), *args], folder, 0, extra=env)
                self.assertEqual(got[0], 0)
                self.assertIn("usage: afk", got[1])
                if sys.version_info[:2] == (3, 14):
                    self.assertEqual(got, run([sys.executable, "-m", "afk_sh", *args], folder, 0, extra=env))
            for width in (50, 80, 130):
                env["COLUMNS"] = str(width)
                got = run([str(RUST), "gallery"], folder, 0, extra=env)
                self.assertEqual(got, (0, "\n".join(gallery.render(width)) + "\n", ""))
            path = Path(folder, "gallery.html")
            got = run([str(RUST), "gallery", "--html", str(path)], folder, 0, extra=env)
            self.assertEqual(got[0], 0, got[2])
            frames = [gallery.render(130, gallery.T + i * gallery.STEP) for i in range(gallery.FRAMES)]
            self.assertEqual(path.read_bytes(), gallery.html(frames).encode())

    def test_same_as_python(self):
        now = float(int(time.time()))
        with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
            for i, (args, wait) in enumerate(STEPS):
                now += wait
                py = run([sys.executable, "-m", "afk_sh", *args], a, now)
                rs = run([str(RUST), *args], b, now)
                where = f"step {i} {args}"
                self.assertEqual(py[0], rs[0], f"{where}: exit {py} vs {rs}")
                self.assertEqual(py[1], rs[1], where)
                if py[0]:
                    self.assertEqual(py[2], rs[2], where)
                for sub in ("", "hardcore"):
                    fa, fb = Path(a, sub, "party.json"), Path(b, sub, "party.json")
                    self.assertEqual(fa.exists(), fb.exists(), where)
                    if fa.exists():
                        self.assertEqual(fa.read_bytes(), fb.read_bytes(), f"{where} {sub} save")

    def test_backup_restore_reset(self):
        now = float(int(time.time()))
        with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
            for home, exe in ((a, [sys.executable, "-m", "afk_sh"]), (b, [str(RUST)])):
                self.assertEqual(run([*exe, "collect"], home, now)[0], 0)
                before = Path(home, "party.json").read_bytes()
                code, out, _ = run([*exe, "backup"], home, now)
                self.assertEqual(code, 0)
                backup = out.strip()
                self.assertTrue(Path(backup).is_file())
                run([*exe, "open", "all"], home, now + 60)
                code, out, err = run([*exe, "restore", backup, "--yes"], home, now + 60)
                self.assertEqual(code, 0, err)
                self.assertTrue(out.startswith("Backup "), out)
                self.assertEqual(json.loads(before), json.loads(Path(home, "party.json").read_bytes()))
                code, out, _ = run([*exe, "reset", "--yes"], home, now + 120)
                self.assertEqual(code, 0)
                self.assertIn("Đã xóa và tạo đội mới · bản sao lưu:", out)
            ga = json.loads(Path(a, "party.json").read_text())
            gb = json.loads(Path(b, "party.json").read_text())
            self.assertEqual(ga, gb)

    def test_lock(self):
        with tempfile.TemporaryDirectory() as d:
            import fcntl

            Path(d).mkdir(exist_ok=True)
            with open(Path(d, "party.lock"), "a+b") as f:
                fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
                code, _, err = run([str(RUST), "collect"], d, time.time())
                self.assertEqual(code, 1)
                self.assertIn("Đội đang mở", err)
                self.assertEqual(run([str(RUST), "tmux"], d, time.time())[0], 0)


@unittest.skipUnless(os.name == "posix" and RUST.is_file(), "build Unix CLI first")
class CheckoutLauncher(unittest.TestCase):
    def test_gallery_with_closed_reader(self):
        with tempfile.TemporaryDirectory() as home:
            with subprocess.Popen([RUST, "gallery"], env=dict(os.environ, AFK_HOME=home),
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE) as proc:
                proc.stdout.close()
                self.assertEqual(proc.wait(timeout=10), 0, proc.stderr.read())

    def test_without_interpreters(self):
        with tempfile.TemporaryDirectory() as home:
            env = dict(os.environ, PATH="", AFK_HOME=home, AFK_CORE="rust", AFK_PYTHON="/missing")
            env.pop("AFK_MOD", None)
            for cmd in (["--version"], ["--help"], ["--json", "status"]):
                def output(exe):
                    return subprocess.check_output([exe, *cmd], cwd=home, env=env)
                self.assertEqual(output(ROOT / "afk"), output(RUST))


if __name__ == "__main__":
    unittest.main()
