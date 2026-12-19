"""`afk bar` of the Rust CLI (cli/src/statusbar.rs) against afk_sh/statusbar.py:
both lines, every width class, tmux markup and plain, over a growing save,
with a fixed clock and seed."""

import sys
import tempfile
import time
import unittest

from tests.test_native_cli import RUST, run

# (args that change the save, seconds to wait before it)
STEPS = [
    (None, 0),
    (["collect"], 1),
    (None, 7),
    (["collect"], 1800),
    (["open", "all"], 0),
    (["equip", "--best"], 0),
    (None, 3),
    (["upgrade", "iris", "--max"], 60),
    (["upgrade", "bram", "--max"], 0),
    (["boss"], 0),
    (None, 2),
    (None, 11),
    (["collect"], 4000),
    (None, 30),
    (None, 9 * 3600),
    (None, 3 * 3600),
    (["collect"], 0),
    (["open", "all"], 0),
    (["equip", "--best"], 0),
    (["boss"], 0),
    (None, 1),
]

BARS = [
    [],
    ["--line", "1"],
    ["--plain"],
    ["--line=1", "--plain"],
    ["--width", "20"],
    ["--width", "60", "--line", "1"],
    ["--width", "79"],
    ["--width", "80", "--plain"],
    ["--width", "109", "--line", "1", "--plain"],
    ["--width", "110"],
    ["--width=200", "--line=1"],
    ["--width", "-5"],
]

ERRORS = [
    ["--line", "3"],
    ["--width", "x"],
    ["--width"],
    ["--line"],
    ["--bogus"],
    ["extra"],
    ["--width", "1e2"],
]


@unittest.skipUnless(RUST.is_file(), "cargo build --release --manifest-path cli/Cargo.toml")
class Bar(unittest.TestCase):
    def both(self, args, a, b, now, where):
        py = run([sys.executable, "-m", "afk_sh", *args], a, now)
        rs = run([str(RUST), *args], b, now)
        self.assertEqual(py[0], rs[0], f"{where}: exit {py} vs {rs}")
        self.assertEqual(py[1], rs[1], where)
        self.assertEqual(py[2], rs[2], where)
        return py

    def test_same_as_python(self):
        now = float(int(time.time()))
        shown, seen = 0, ""
        with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
            for i, (args, wait) in enumerate(STEPS):
                now += wait
                if args:
                    self.both(args, a, b, now, f"step {i} {args}")
                for bar in BARS:
                    for hard in ([], ["--hardcore"]):
                        code, out, _ = self.both([*hard, "bar", *bar], a, b, now, f"step {i} bar {hard} {bar}")
                        self.assertEqual(code, 0)
                        shown += out != "AFK · —\n"
                        seen += out
            for bad in ERRORS:
                code, _, _ = self.both(["bar", *bad], a, b, now, f"usage {bad}")
                self.assertEqual(code, 2)
        self.assertGreater(shown, 200)
        marks = (" BOSS ", "⚠", "bg=colour221,bold", "#[fg=colour114]", "▣/h", "✓", "/6")
        self.assertEqual([m for m in marks if m not in seen], [])


if __name__ == "__main__":
    unittest.main()
