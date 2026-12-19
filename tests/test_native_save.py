"""The save schema (engine.new, engine.migrate and every upgrade step) in afk-core
against the Python reference: same state, same JSON bytes, same errors."""

import copy
import json
import random
import unittest
from unittest.mock import patch

from afk_sh import arena, engine, native

HAVE = native.LIB.is_file() and native.has_action()


def saved(g):
    return json.dumps({k: v for k, v in g.items() if not k.startswith("_")}, ensure_ascii=False)


def base(seed=7):
    with patch.object(arena, "BACKEND", "python"):
        g = engine.new()
    g.update(seed=seed, stamp=1800000000.5)
    return json.loads(json.dumps(g))  # as a save file gives it back


def item(h, slot, r, v=10, s=5, lines=None, passive="", meta=None):
    i = [h, slot, r, v, s]
    if lines is not None:
        i += [lines, passive]
    if meta is not None:
        i.append(meta)
    return i


def v7():
    g = base()
    g.update(version=7, skill_lv=[[4, 2] for _ in engine.HERO], skills=[[3, 2] for _ in engine.HERO])
    g["talents"] = [[0] * 15 for _ in engine.HERO]
    g["paths"] = [1] * len(engine.HERO)
    g["level"][0] = 40
    g["level"][1] = 130
    g["owned"] = [0, 1, 4]
    g["presets"][1] = dict(team=[0, 1, 4], skills=[[1, 1]] * len(engine.HERO), paths=[0] * len(engine.HERO))
    del g["kit"]
    return g


def v6():
    g = v7()
    g["version"] = 6
    for row in g["gear"]:
        del row[7:]
    g["gear"][0][0] = item(0, 0, 5, lines={"force": 3}, passive="echo")
    g["gear"][1][2] = item(1, 2, 3, lines={})
    g["bag"] = [item(2, 1, 4, lines={"life": 2}, passive="echo"), item(3, 4, 1, lines={})]
    g["pets"] = g["pets"][:6]
    g["presets"][2] = dict(team=[1, 0, -1], gear=[[None] * 7 for _ in engine.HERO])
    return g


def v5():
    g = base()
    for k in ("owned", "quest", "tally", "coins", "pity", "spins", "skins", "skin", "titles"):
        del g[k]
    g.update(version=5, team=[2, 0, 1], modheroes=engine.HERO[:8])
    g.update(paths=[0] * 10, skills=[[0, 0] for _ in range(10)], skill_lv=[[2, 1]] * 8)
    for k in ("level", "personal", "peak", "paths", "gear", "skills"):
        g[k] = g[k][:8]
    g["level"][2] = 40
    g["mission"] = [3, 100]
    g["presets"][0] = dict(team=[3, 1, 0], paths=[0] * 8)
    del g["pending"]["coins"]
    return g


def v4():
    g = base()
    g.update(version=4, paths=[3] + [0] * 7, skill_lv=[[1, 1]] * 10)
    g["presets"][3] = dict(team=[0, 1, -1], paths=[0, 4] + [0] * 6)
    g["gear"][0][0] = [0, 0, 2, 11, 20, {}, ""]
    g["bag"] = [[0, 0, 1, 2, 1, {}, ""]]
    del g["personal"], g["peak"]
    return g


def v3(best=100):
    g = v4()
    g.update(version=3, best=best, snapshot=[[1, 2]], elapsed=4.5)
    for k in ("presets", "difficulty", "unlocked", "paths", "records"):
        g.pop(k, None)
    g["paths"] = [2] * 10
    g["presets"] = [None] * 4
    return g


def v1():
    g = base(seed=987654321)
    g.update(version=1, stage=7, best=6, frontier=7, kills=120)
    g["gear"] = [row[:3] for row in g["gear"][:6]]
    g["level"] = g["level"][:6]
    g["gear"][1][0] = [1, 0, 4, 12, 6]
    g["gear"][0][2] = [0, 2, 5, 30, 9]
    g["bag"] = [[0, 1, 3, 15, 7], [2, 0, 0, 1, 1]]
    g["pending"]["gold"] = 130
    g["pending"]["xp"] = 7
    for k in ("presets", "paths", "skills"):
        g.pop(k, None)
    g["presets"] = [None] * 4
    return g


def current():
    g = base()
    g["level"] = [130, 55, 1, 1, 1, 1, 1, 1, 1, 1][: len(engine.HERO)]
    for k in ("reborn", "held", "appearance", "keys", "pin", "stones", "tutorial", "fresh",
              "rune_bag", "tickets"):
        g.pop(k)
    g["kit"] = g["kit"][:3]
    g["pets"] = g["pets"][:7]
    g["stars"] = g["stars"][:4]
    g["gear"][0][1] = item(0, 1, 4, lines={"life": 1}, passive="echo", meta=dict(gems=["Ruby", "Opal", "Topaz"]))
    g["bag"] = [item(1, 0, 2, lines={}, meta=dict(gems=["Onyx"], uid=4)), item(2, 3, 5, lines={})]
    g["album"] = [3, 1]
    g["pending"] = None
    return g


def scenarios():
    played = base()
    played["record"], played["tally"]["chests"] = 9, 4
    played.pop("tutorial")
    return [
        ("v1", v1()),
        ("v3 at the cap", v3()),
        ("v3 before the cap", v3(best=40)),
        ("v4", v4()),
        ("v5", v5()),
        ("v6", v6()),
        ("v7", v7()),
        ("v8 missing fields", current()),
        ("v8 played, no tutorial", played),
        ("v8 as is", base()),
    ]


def failing():
    wrong = base()
    wrong["modheroes"] = ["Ai đó"] + engine.HERO[1:]
    future = base()
    future["version"] = 9
    short = v7()
    short["level"] = short["level"][:5]  # ascend.normalise reads every hero's level
    del short["reborn"]
    return [("other mod", wrong), ("future version", future), ("short levels", short)]


@unittest.skipUnless(HAVE, "build release core")
class Save(unittest.TestCase):
    def migrate(self, g, mode):
        g = copy.deepcopy(g)
        before = native.STATS.get("actions", 0)
        stops = dict(native.STATS["stops"])
        with patch.object(arena, "BACKEND", mode):
            try:
                engine.migrate(g)
                err = None
            except Exception as x:  # noqa: BLE001 - the same error must come from both
                err = (type(x), str(x))
        fell = {k: v - stops.get(k, 0) for k, v in native.STATS["stops"].items() if v != stops.get(k, 0)}
        return g, err, native.STATS.get("actions", 0) - before, fell

    def test_migrate_matrix(self):
        ran = 0
        for name, g in scenarios():
            want, err, _, _ = self.migrate(g, "python")
            self.assertIsNone(err, name)
            self.assertEqual(want["version"], 8, name)
            for mode in ("rust", "verify"):
                got, err, n, fell = self.migrate(g, mode)
                self.assertIsNone(err, f"{name} {mode}")
                self.assertIsNone(native.first_difference(want, got), f"{name} {mode}")
                self.assertEqual(saved(want), saved(got), f"{name} {mode} bytes")
                if mode == "rust":
                    self.assertFalse(fell, f"{name}: Python ran {fell}")
                    ran += n
            # migrating again changes nothing
            again, err, _, _ = self.migrate(want, "rust")
            self.assertEqual(saved(again), saved(want), name)
        self.assertEqual(ran, len(scenarios()))

    def test_details(self):
        out = {name: self.migrate(g, "rust")[0] for name, g in scenarios()}
        self.assertEqual(out["v1"]["gold"], base()["gold"] + 130)
        self.assertEqual(len(out["v1"]["gear"][1][0]), 7)  # enriched with lines and passive
        self.assertEqual(out["v3 at the cap"]["unlocked"], 1)
        self.assertIsNone(out["v3 at the cap"]["snapshot"])
        self.assertEqual(out["v4"]["peak"][0], 9)
        self.assertEqual(out["v4"]["peak"][1], 12)
        self.assertEqual(out["v5"]["team"], [engine.EMPTY, 0, 1])
        self.assertIsNone(out["v5"]["mission"])
        self.assertEqual(len(out["v6"]["gear"][0]), len(engine.SLOT))
        self.assertGreater(len(out["v6"]["gear"][0][0][5]), 1)  # topped up
        m = out["v8 missing fields"]
        self.assertEqual([r["kind"] for r in m["rune_bag"]], ["force", "crit", "guard"])
        self.assertEqual(m["gear"][0][1][7]["gems"], [])
        self.assertEqual(m["reborn"][0], 0)
        self.assertEqual(m["breaks"][0], 12)
        self.assertEqual(out["v8 played, no tutorial"]["tutorial"], 7)
        self.assertEqual(len(m["kit"]), len(engine.HERO))

    def test_errors_match(self):
        for name, g in failing():
            _, want, _, _ = self.migrate(g, "python")
            self.assertIsNotNone(want, name)
            for mode in ("rust", "verify"):
                _, got, _, _ = self.migrate(g, mode)
                self.assertEqual(want, got, f"{name} {mode}")

    def test_new_game(self):
        out = {}
        for mode in ("python", "rust", "verify"):
            random.seed(42)
            before = native.STATS.get("actions", 0)
            with patch.object(arena, "BACKEND", mode), patch("time.time", return_value=1800000123.25):
                out[mode] = engine.new()
            if mode == "rust":
                self.assertEqual(native.STATS.get("actions", 0), before + 1)
            self.assertEqual(random.random(), _after(42), mode)
        for mode in ("rust", "verify"):
            self.assertEqual(saved(out["python"]), saved(out[mode]), mode)
        self.assertEqual(out["rust"]["kit"][0]["act"], ["a0"])

    def test_patched_schema_runs_python(self):
        def extras():
            return dict(real(), souls=5)

        real = engine.extras
        g = v1()
        with patch.object(engine, "extras", extras):
            want, _, _, _ = self.migrate(g, "python")
            got, _, n, fell = self.migrate(g, "rust")
        self.assertEqual(want["souls"], 5)
        self.assertEqual(saved(want), saved(got))
        self.assertIn("action:migrate", fell)

    def test_verify_catches_a_difference(self):
        real = native.action

        def wrong(g, *a, **k):
            done, msg = real(g, *a, **k)
            g["gold"] += 1
            return done, msg

        with patch.object(arena, "BACKEND", "verify"), patch.object(native, "action", wrong):
            with self.assertRaises(AssertionError):
                engine.migrate(v4())


@unittest.skipUnless(HAVE and native.has_store(), "build release core")
class SaveFile(unittest.TestCase):
    """engine.save, load and reset_save on disk (core/src/store.rs)."""

    def home(self, mode):
        import tempfile
        from pathlib import Path

        d = Path(tempfile.mkdtemp())
        self.addCleanup(__import__("shutil").rmtree, d, True)
        return (
            d,
            patch.object(engine, "HOME", d),
            patch.object(engine, "SAVE", d / "party.json"),
            patch.object(arena, "BACKEND", mode),
        )

    def played(self):
        g = base()
        with patch.object(arena, "BACKEND", "python"):
            engine.advance(g, 900.0)
            engine.open_boxes(g, 3)
        g["minutes"] = 1e-05
        g["records"]["x"] = [1.5e16, -0.0, 1 / 3, 2**61, "é\n\u0001\"\\"]
        return g

    def test_save_bytes_match(self):
        for g in [base(), self.played(), *[s for _, s in scenarios()]]:
            files = {}
            for mode in ("python", "rust", "verify"):
                d, *ps = self.home(mode)
                with ps[0], ps[1], ps[2]:
                    engine.save(copy.deepcopy(g))
                files[mode] = (d / "party.json").read_bytes()
                self.assertFalse((d / "party.tmp").exists())
            self.assertEqual(files["python"], files["rust"])
            self.assertEqual(files["python"], files["verify"])

    def test_big_number_saves_in_python(self):
        g = base()
        g["gold"] = 2**70
        d, *ps = self.home("rust")
        stops = native.STATS["stops"].get("store-input:save", 0)
        with ps[0], ps[1], ps[2]:
            engine.save(g)
            self.assertEqual(engine.load()["gold"], 2**70)
        self.assertEqual(native.STATS["stops"]["store-input:save"], stops + 1)

    def test_load_matches(self):
        for name, g in scenarios() + [("played", self.played())]:
            out = {}
            for mode in ("python", "rust", "verify"):
                d, *ps = self.home(mode)
                (d / "party.json").write_text(json.dumps(g, ensure_ascii=False), encoding="utf8")
                with ps[0], ps[1], ps[2]:
                    out[mode] = engine.load()
                backups = sorted(p.name for p in d.glob("party-v*.json"))
                v = g["version"]
                self.assertEqual(backups, [f"party-v{v}.json"] if v < 8 else [], f"{name} {mode}")
                if backups:
                    self.assertEqual((d / backups[0]).read_text(encoding="utf8"), json.dumps(g, ensure_ascii=False))
            for mode in ("rust", "verify"):
                self.assertIsNone(native.first_difference(out["python"], out[mode]), f"{name} {mode}")
                self.assertEqual(saved(out["python"]), saved(out[mode]), f"{name} {mode}")

    def test_load_keeps_an_existing_backup(self):
        d, *ps = self.home("rust")
        (d / "party.json").write_text(json.dumps(v4()), encoding="utf8")
        (d / "party-v4.json").write_text("older", encoding="utf8")
        with ps[0], ps[1], ps[2]:
            engine.load()
        self.assertEqual((d / "party-v4.json").read_text(), "older")

    def test_missing_and_broken(self):
        for mode in ("python", "rust", "verify"):
            d, *ps = self.home(mode)
            with ps[0], ps[1], ps[2]:
                self.assertEqual(engine.load()["version"], 8)
                (d / "party.json").write_text("{broken", encoding="utf8")
                with self.assertRaises(json.JSONDecodeError):
                    engine.load()
                (d / "party.json").write_text(json.dumps(dict(base(), version=9)), encoding="utf8")
                with self.assertRaisesRegex(ValueError, "Unsupported save version"):
                    engine.load()

    def test_reset(self):
        for purge in (False, True):
            d, *ps = self.home("rust")
            g = self.played()
            (d / "party-v3.json").write_text("{}", encoding="utf8")
            before = native.STATS.get("stores", 0)
            with ps[0], ps[1], ps[2]:
                msg = engine.reset_save(g, purge=purge)
                self.assertEqual(engine.load(), g)
            self.assertEqual(native.STATS.get("stores", 0), before + 2)
            self.assertEqual(g["version"], 8)
            self.assertEqual(g["stage"], 1)
            kept = sorted(p.name for p in d.glob("*.json"))
            if purge:
                self.assertEqual(msg, "Đã xóa hết dữ liệu và tạo đội mới")
                self.assertEqual(kept, ["party.json"])
            else:
                self.assertIn("bản sao lưu", msg)
                self.assertEqual(len(kept), 3)


def _after(seed):
    """random.random() after new() drew its seed from a stream seeded with seed."""
    r = random.Random(seed)
    r.randrange(2**32)
    return r.random()


if __name__ == "__main__":
    unittest.main()
