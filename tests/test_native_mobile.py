"""The web adapter (mobile/src/bridge.py run, candidate, restore) in afk-core
(core/src/mobile.rs) against the Python bridge, page by page and command by command.

The browser build runs this Rust code through WebAssembly instead of Pyodide, so
every view the bridge builds has to come out the same: panel rows of every
activity, the bag, item and hero pages, the running fight, replays, the save."""

import copy
import datetime
import json
import random
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path
from contextlib import contextmanager
from unittest.mock import patch

from afk_sh import arena, cloud, engine, native, progress
from mobile.src import bridge

HAVE = native.LIB.is_file() and native.has_mobile()
NOW = 1_800_000_000.0


@contextmanager
def reference():
    """bridge.run as the browser ran it: Pyodide has no ctypes, so every helper is Python."""
    mode = arena.BACKEND
    arena.BACKEND = "python"
    try:
        yield
    finally:
        arena.BACKEND = mode


class Fresh:
    """random.Random() with no seed, made deterministic for the comparison."""

    def __init__(self, seeds):
        self.seeds = list(seeds)
        self.real = random.Random

    def __call__(self, *args):
        if args:
            return self.real(*args)
        return self.real(self.seeds.pop(0))


class Clock(datetime.datetime):
    """datetime.datetime with now() at the request's time (the worker passes Date.now())."""

    at = 0.0

    @classmethod
    def now(cls, tz=None):
        return cls.fromtimestamp(cls.at, tz)


def python_run(save, request, now, state, seeds):
    arena.fight.cache_clear()
    Clock.at = now
    random.setstate(state)
    fresh = Fresh(seeds)
    with reference(), patch("time.time", return_value=now), \
            patch("afk_sh.events.datetime.datetime", Clock), \
            patch("afk_sh.daily.random.Random", fresh), patch("afk_sh.runes.random.Random", fresh):
        try:
            out = bridge.run(save, json.dumps(request))
        except Exception as error:  # the worker reports it; the save stays
            return dict(error=type(error).__name__), random.getstate()
    return json.loads(out), random.getstate()


def rust_run(save, request, now, state, seeds):
    _, words, _ = state
    reply = native.mobile(dict(save=save, request=request, now=now,
                               random=[list(words[:624]), words[624]], fresh=seeds))
    if reply is None:
        return None, None
    words, pos = reply["random"]
    return reply["out"], (3, tuple(words) + (pos,), None)


def first_difference(a, b, path="out"):
    def opened(x):
        if isinstance(x, dict) and isinstance(x.get("save"), str):
            return dict(x, save=json.loads(x["save"]))
        return x

    d = native.first_difference(opened(a), opened(b), path)
    return d if d is None or len(d) < 3000 else d[:3000] + "…"


def base(**fields):
    random.seed(11)
    with reference(), patch("time.time", return_value=NOW):
        g = engine.new()
    g.update(seed=7, stamp=NOW, **fields)
    return g


def late():
    """A save deep in the game: every activity open, gear, runes, pets, a loss report."""
    g = base(record=100, best=100, frontier=100, stage=100, unlocked=2, souls=3, dust=5000,
             gold=10**9, xp=10**8, coins=40, books=30, prisms=12, tower=17, omni=30)
    g["owned"] = list(range(10))
    g["team"] = [0, 1, 4]
    g["level"] = [120, 95, 40, 60, 150, 10, 30, 70, 200, 5]
    g["pets"] = [10, 3, 0, 1, 0, 0, 2, 0, 0]
    g["pet"] = 0
    g["shards"] = [12, 4, 0, 30, 0, 0, 0, 0, 0, 0]
    g["stars"] = [2, 0, 0, 5, 0, 0, 0, 0, 0, 0]
    g["legacy"] = [1, 0, 0]
    g["seals"] = {"0:1": 4, "1:1": 2}
    g["marks"] = [3, 1, 0, 2]
    g["soul_gems"] = {"1": 2}
    g["skins"] = [0, 3]
    g["claimed"] = []
    g["codex"] = {"0": 120, "1": 600, "4": 30}
    g["album"] = list(range(0, 60, 3))
    g["book"] = [0, 1, 2, 5, 9]
    g["dungeon_best"] = [3, 1]
    g["breaks"] = [11, 9, 3, 5, 14, 0, 2, 6, 19, 0]
    g["loss"] = dict(stage=101, name="Boss", trait="Giáp dày: x", reason="Hết giờ", left=40, at=60.0,
                     heroes=[[0, 10000, 5000, 0, None], [1, 4000, 9000, 120, 30.5]],
                     tips=["Suýt thắng", "Nâng đồ"])
    random.seed(5)
    with reference(), patch("time.time", return_value=NOW):
        engine.chest(g, 60, 3, n=20)
        engine.chest(g, 90, 4, n=6, boss=True)
        engine.open_boxes(g, 26)
        engine.equip_best(g)
    g["rune_bag"] = [
        dict(kind="force", grade=4, level=2, subs={"crit": 2.5}, main=7.3),
        dict(kind="skill", grade=5, level=0, subs={}, slot=1, plus=2),
        dict(kind="life", grade=1, level=0, subs={}, main=1.0),
    ]
    return g


def saves():
    out = [("new", "")]
    g = base()
    out.append(("start", json.dumps(g)))
    g = base(record=30, best=30, frontier=31, stage=31, gold=10**6, dust=300, coins=3)
    g["owned"] = [0, 1, 2, 3]
    g["team"] = [0, 1, 2]
    out.append(("mid", json.dumps(g)))
    out.append(("late", json.dumps(late())))
    g = late()
    g["mission"] = [3, 0, 1, 30]
    g["boss"] = True
    g["auto"] = False
    out.append(("late boss", json.dumps(g)))
    return out


PAGES = [p for p in progress.MENU if p != "reset"] + ["home", "bag", "heroes", "training", "book"]


def requests(save):
    g = json.loads(save) if save else None
    yield dict(page="home", hero=0, idx=-1, start=0)
    for page in PAGES:
        for idx in (-1, 0, 2):
            yield dict(page=page, hero=1, idx=idx, start=0)
    if g and g["bag"]:
        yield dict(page="bag", hero=0, idx=-1, start=20)
        yield dict(page="bag", hero=0, idx=-1, start=999)
        for idx in (0, len(g["bag"]) - 1, -1, -2):
            yield dict(page="item", hero=0, idx=idx, start=0)
    for h in range(10):
        yield dict(page="skill", hero=h, idx=h % 4, start=0)
        yield dict(page="wardrobe", hero=h, idx=h % 3, start=0)


def commands(save):
    """(request) sequences: each runs on the save the last one returned."""
    g = json.loads(save) if save else None
    seq = [dict(page="home", cmd="claim"), dict(page="bag", cmd="open", j=5),
           dict(page="bag", cmd="best"), dict(page="bag", cmd="equip", idx=0),
           dict(page="heroes", cmd="up", hero=0, j=1), dict(page="heroes", cmd="up", hero=1, j=0),
           dict(page="home", cmd="auto"), dict(page="home", cmd="boss"),
           dict(page="home", cmd="swap", hero=3, j=2), dict(page="home", cmd="swap", hero=1, j=0),
           dict(page="dungeon", cmd="dungeon", j=1), dict(page="dungeon", cmd="dungeon", j=0),
           dict(page="item", cmd="forge", idx=0, j=1), dict(page="item", cmd="forge", idx=-1, j=0),
           dict(page="skill", cmd="place", hero=0, idx=1), dict(page="skill", cmd="branch", hero=0, idx=0, j=0, sub=1),
           dict(page="skill", cmd="refund", hero=0),
           dict(page="wardrobe", cmd="look", hero=0, idx=1), dict(page="ascend", cmd="omni"),
           dict(page="training", cmd="practice", hero=0, j=40, sub=2, element=1),
           dict(page="training", cmd="practice", hero=1, j=500, sub=0)]
    for page in PAGES:
        for j in (0, 1):
            seq.append(dict(page=page, cmd="act", j=j, hero=1))
    seq += [dict(page="tower", cmd="continue", j=0, sub=(g or {}).get("tower", 0) + 1),
            dict(page="tower", cmd="continue", j=0, sub=99),
            dict(page="dungeon", cmd="continue", j=0, sub=0)]
    for r in seq:
        r.setdefault("hero", 0)
        r.setdefault("idx", -1)
        r.setdefault("start", 0)
        r.setdefault("j", 0)
        r.setdefault("sub", 0)
    return seq


@unittest.skipUnless(HAVE, "afk-core library missing or without afk_mobile")
class MobileCore(unittest.TestCase):
    def check(self, save, request, now, seed):
        random.seed(seed)
        state = random.getstate()
        seeds = [seed * 7 + k for k in range(8)]
        expected, after = python_run(save, request, now, state, seeds)
        actual, rng = rust_run(save, request, now, state, seeds)
        self.assertIsNotNone(actual, f"afk-core declined {request}")
        if "error" in expected:  # Python raised: afk-core reports an error too
            self.assertIn("error", actual, f"{request}: {expected}")
            return expected
        d = first_difference(expected, actual)
        self.assertIsNone(d, f"{request}: {d}")
        self.assertEqual(after, rng, f"{request}: random state")
        return expected

    def test_views(self):
        for name, save in saves():
            for n, request in enumerate(requests(save)):
                with self.subTest(save=name, request=request):
                    self.check(save, request, NOW + 1800 * (n % 3), n)

    def test_commands(self):
        for name, save in saves():
            for n, request in enumerate(commands(save)):
                with self.subTest(save=name, request=request):
                    out = self.check(save, request, NOW + 60 * n, 100 + n)
                    save = out.get("save", save)

    def test_candidate_and_restore(self):
        g = late()
        payload = cloud.pack(g, [], "base")
        save = json.dumps(dict(g, gold=1))
        expected = bridge.candidate(payload, 4, save, "op-1")
        actual = native.mobile_call("candidate", payload=payload, rev=4, save=save, op="op-1")
        self.assertEqual(cloud.unpack(expected), cloud.unpack(actual))
        expected = bridge.restore(payload)
        actual = native.mobile_call("restore", payload=payload)
        self.assertEqual(json.loads(expected), json.loads(actual))


WASM = Path(__file__).resolve().parent.parent / "mobile" / "src" / "afk_core.wasm"


@unittest.skipUnless(HAVE and WASM.is_file() and shutil.which("node"), "afk-core WASM or node missing")
class MobileWasm(unittest.TestCase):
    """The browser worker runs the same afk_mobile through mobile/src/core.js."""

    def test_same_bytes(self):
        calls = []
        for name, save in saves():
            for n, request in enumerate(list(requests(save))[::7] + commands(save)[::5]):
                random.seed(n)
                _, words, _ = random.getstate()
                calls.append(["afk_mobile", json.dumps(dict(
                    save=save, request=request, now=NOW + 60 * n,
                    random=[list(words[:624]), words[624]], fresh=[n, n + 1]), ensure_ascii=False)])
        calls.append(["afk_mobile", json.dumps(dict(do="restore", payload=cloud.pack(late(), [], "base")))])
        calls.append(["afk_mobile", json.dumps(dict(save="", request=dict(page="home", hero=0, idx=-1, start=0),
                                                    now=NOW, seed="00ff" * 16))])
        lib = native.library()
        lib.afk_mobile.argtypes = [native.ctypes.c_char_p]
        lib.afk_mobile.restype = native.ctypes.c_void_p
        want = []
        for _, text in calls:
            ptr = lib.afk_mobile(text.encode())
            want.append(native.ctypes.string_at(ptr).decode() if ptr else None)
            if ptr:
                lib.afk_free(ptr)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "calls.json"
            path.write_text(json.dumps(calls), encoding="utf8")
            out = subprocess.run(["node", str(WASM.parent.parent.parent / "tools" / "wasm_replay.cjs"), str(WASM), str(path)],
                                 capture_output=True, text=True, check=True)
        got = json.loads(out.stdout)
        self.assertEqual(len(got), len(want))
        for k, (a, b) in enumerate(zip(want, got)):
            self.assertEqual(a, b, f"call {k}: {calls[k][1][:200]}")
        self.assertIn("save", json.loads(got[-1])["out"])


if __name__ == "__main__":
    unittest.main()
