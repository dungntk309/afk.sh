"""afk-core built for WASM (mobile/src/afk_core.wasm, tools/build_wasm.py)
answers every recorded call exactly as the native library does.

A play-through in the rust backend records each JSON call the game makes
through ctypes (fights, units, waves, the full advance, actions, cloud packing,
views); Node replays the inputs on the WASM module through mobile/src/core.js
and the outputs must match byte for byte, so the web game can use the same
core as the terminal one."""

import copy
import ctypes
import json
import random
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from afk_sh import arena, cloud, engine, native

ROOT = Path(__file__).resolve().parent.parent
WASM = ROOT / "mobile" / "src" / "afk_core.wasm"
NODE = shutil.which("node")
TEXT_CALLS = ("afk_fight", "afk_unit", "afk_auto", "afk_advance", "afk_advance_full", "afk_action", "afk_store", "afk_view")
NO_FILES = ("save", "load", "reset")  # store requests that touch the disk stay native


class Recorder:
    def __init__(self, name, fn, calls):
        self.name, self.fn, self.calls = name, fn, calls
        fn.argtypes = [ctypes.c_char_p]
        fn.restype = ctypes.c_void_p

    def __call__(self, arg):
        ptr = self.fn(arg)
        text = arg.decode()
        if not (self.name == "afk_store" and json.loads(text).get("do") in NO_FILES):
            self.calls.append([self.name, text, ctypes.string_at(ptr).decode() if ptr else None])
        return ptr


def play(calls):
    lib = native.library()
    saved = {n: getattr(lib, n) for n in TEXT_CALLS if hasattr(lib, n)}
    try:
        for n, fn in saved.items():
            setattr(lib, n, Recorder(n, fn, calls))
        with patch.object(arena, "BACKEND", "rust"):
            random.seed(4)
            g = engine.new()
            engine.advance(g, 900)
            engine.claim(g)
            engine.open_boxes(g, engine.loot_count(g))
            engine.equip_best(g)
            for h in engine.owned(g):
                engine.upgrade(g, h, True)
            engine.challenge(g)
            engine.advance(g, 3 * 3600)
            engine.claim(g)
            engine.open_boxes(g, engine.loot_count(g))
            engine.equip_best(g)
            engine.salvage(g)
            engine.advance(g, 12.5)
            for stage, boss in ((5, False), (10, True), (37, True)):
                arena.fight(engine.activity_team(g, 1), engine.effective(g, stage), boss, 0)
            plain = json.loads(json.dumps(native._jsonable({k: v for k, v in g.items() if not k.startswith("_")})))
            payload = cloud.pack(plain, {"1": ["a"]}, "op-1")
            cloud.unpack(payload)
            if hasattr(lib, "afk_view"):
                for do in ("status", "tmux", "lines", "summary"):
                    lib.afk_view(json.dumps(dict(do=do, state=plain), ensure_ascii=False).encode())
                for i in g["bag"][:20]:
                    lib.afk_view(json.dumps(dict(do="label", item=i), ensure_ascii=False).encode())
    finally:
        for n, fn in saved.items():
            setattr(lib, n, fn)


@unittest.skipUnless(WASM.is_file() and NODE and native.LIB.is_file(), "python3 tools/build_wasm.py, node")
class Wasm(unittest.TestCase):
    def test_same_answers_as_native(self):
        self.replay()

    def test_other_time_zone(self):
        """Dates come from JS Date in WASM and from localtime_r natively."""
        import os
        import time

        old = os.environ.get("TZ")
        os.environ["TZ"] = "Pacific/Auckland"
        time.tzset()
        try:
            self.replay(dict(os.environ))
        finally:
            if old is None:
                os.environ.pop("TZ")
            else:
                os.environ["TZ"] = old
            time.tzset()

    def replay(self, env=None):
        calls = []
        play(calls)
        names = {c[0] for c in calls}
        for n in ("afk_action", "afk_advance_full", "afk_store"):
            self.assertIn(n, names)
        with tempfile.TemporaryDirectory() as d:
            src = Path(d, "calls.json")
            src.write_text(json.dumps([c[:2] for c in calls], ensure_ascii=False))
            p = subprocess.run([NODE, str(ROOT / "tools" / "wasm_replay.cjs"), str(WASM), str(src)],
                               capture_output=True, text=True, timeout=600, env=env)
            self.assertEqual(p.returncode, 0, p.stderr)
            got = json.loads(p.stdout)
        self.assertEqual(len(got), len(calls))
        for (name, text, want), out in zip(calls, got):
            self.assertEqual(out, want, f"{name} {text[:200]}")


if __name__ == "__main__":
    unittest.main()
