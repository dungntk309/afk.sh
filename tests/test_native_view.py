"""The bundled tables (core/data/tables.json) and the read-only views afk-core
prints without Python (core/src/view.rs) against the Python game."""

import copy
import ctypes
import datetime
import json
import random
import subprocess
import sys
import unittest
from pathlib import Path
from unittest.mock import patch

from afk_sh import arena, cli, engine, events, loot, native, reports

ROOT = Path(__file__).resolve().parent.parent
HAVE = native.LIB.is_file() and hasattr(native.library(), "afk_view")


def view(**request):
    lib = native.library()
    lib.afk_view.argtypes = [ctypes.c_char_p]
    lib.afk_view.restype = ctypes.c_void_p
    ptr = lib.afk_view(json.dumps(request, ensure_ascii=False).encode())
    if not ptr:
        return None
    try:
        return json.loads(ctypes.string_at(ptr))
    finally:
        lib.afk_free(ptr)


def plain(g):
    return json.loads(json.dumps({k: v for k, v in g.items() if not k.startswith("_")}))


def saves():
    """Saves from a new game to a geared late one, all built in Python."""
    out = []
    with patch.object(arena, "BACKEND", "python"):
        random.seed(11)
        g = engine.new()
        g.update(seed=5, stamp=1800000000.0)
        out.append(("new", copy.deepcopy(g)))
        engine.advance(g, 1800)
        out.append(("half hour", copy.deepcopy(g)))
        engine.open_boxes(g, engine.loot_count(g))
        engine.equip_best(g)
        out.append(("geared", copy.deepcopy(g)))
        g["level"] = [140, 120, 90, 60, 1, 1, 1, 1, 1, 1][: len(engine.HERO)]
        g["owned"] = [0, 1, 2, 3]
        g["team"] = [2, 0, 3]
        g["gold"] = 123456789
        random.seed(3)
        for _ in range(4):
            engine.open_boxes(g, 0)
        for t in range(5):
            engine.chest(g["pending"], 80, t, 3)
        engine.claim(g)
        engine.open_boxes(g, engine.loot_count(g))
        engine.equip_best(g)
        g["bag"][0][7:] = [dict(locked=True, level=5, stars=2)]
        engine.advance(g, 2.5)  # leaves a fight snapshot
        out.append(("late, snapshot", copy.deepcopy(g)))
        g2 = copy.deepcopy(g)
        g2.update(boss=True, snapshot=None, fallen=False, mission=[1, 300.0, 2, 5])
        out.append(("boss, mission", g2))
        g3 = copy.deepcopy(g)
        g3.update(fallen=True, hardcore=True, analytics=[])
        out.append(("fallen, no analytics", g3))
    return out


@unittest.skipUnless(HAVE, "build release core")
class Tables(unittest.TestCase):
    def test_bundle_is_fresh(self):
        p = subprocess.run([sys.executable, str(ROOT / "tools" / "export_tables.py"), "--check"])
        self.assertEqual(p.returncode, 0, "run python3 tools/export_tables.py")

    def test_bundle_matches_python(self):
        t = view(do="tables")
        self.assertEqual(t["data"], json.loads(json.dumps(native.team_data())))
        self.assertEqual(t["names"], json.loads(json.dumps(native.wave_names())))
        self.assertEqual(t["gear"], json.loads(json.dumps(native.gear_tables())))
        self.assertEqual(t["fights"], json.loads(json.dumps(native.fight_tables())))
        self.assertEqual(t["endgame"], json.loads(json.dumps(native.endgame_tables())))

    def test_week(self):
        day = datetime.date(2024, 12, 28)
        for _ in range(120):
            label, featured, title = events.week(day)
            self.assertEqual(view(do="week", day=day.isoformat()), [label, featured, title], day)
            day += datetime.timedelta(days=5)


@unittest.skipUnless(HAVE, "build release core")
class Views(unittest.TestCase):
    def test_items(self):
        n = 0
        for name, g in saves():
            for i in [x for row in g["gear"] for x in row if x] + g["bag"]:
                self.assertEqual(view(do="label", item=i), engine.label(i), name)
                self.assertEqual(view(do="details", item=i), loot.details(i), name)
                n += 1
        self.assertGreater(n, 50)

    def test_status_and_tmux(self):
        for name, g in saves():
            with patch.object(arena, "BACKEND", "python"):
                want = cli.status(g)
                tmux = (
                    f"AFK {g['stage']:02} | {engine.team_cp(g)} LC | {g['gold']}G | "
                    f"{engine.loot_count(g['pending'])}▣"
                )
            got = view(do="status", state=plain(g))
            self.assertEqual(json.dumps(want, ensure_ascii=False), json.dumps(got, ensure_ascii=False), name)
            lines = []
            for k, v in want.items():
                if k == "heroes":
                    for hero, x in v.items():
                        lines.append(f"{hero:10} Lv{x['level']:<4} {x['exp']:g}/{x['needed']} EXP")
                else:
                    lines.append(f"{k:18} {v}")
            self.assertEqual(view(do="status_lines", state=plain(g)), lines, name)
            self.assertEqual(view(do="tmux", state=plain(g)), tmux, name)

    def test_reports(self):
        for name, g in saves():
            self.assertEqual(view(do="summary", state=plain(g)), reports.summary(g), name)
            self.assertEqual(view(do="lines", state=plain(g)), reports.lines(g, engine.HERO), name)


if __name__ == "__main__":
    unittest.main()
