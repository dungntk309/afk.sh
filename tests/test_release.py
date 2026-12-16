import json
import os
import random
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock
from unittest.mock import patch

from afk_sh import cli, endgame, forge, progress, reports, ui
from afk_sh import engine as e


class Release(unittest.TestCase):
    def setUp(self):
        self.g = e.new()
        self.g.update(dust=500, best=51, record=51, frontier=52)
        self.g.update(owned=list(range(8)), team=[0, 1, 2])

    def test_builds(self):
        g = self.g
        for h in range(8):
            g["team"] = [h, (h + 1) % 8, (h + 2) % 8]
            for path in (1, 2, 3):
                g["paths"] = [path] * 8
                for boss in (False, True):
                    for stage in (8, 17, 26):
                        a = e.encounter(g, stage, boss)
                        hp = list(a["frames"][0].hp + a["frames"][0].mobs)
                        for f in a["frames"][1:]:
                            for j, n, _ in f.hits:
                                hp[j] += n
                            self.assertEqual(tuple(hp), f.hp + f.mobs)
                            self.assertGreaterEqual(min(hp), 0)

    def test_forge(self):
        g = self.g
        # Use flat ATK. Small percentage rolls can round to the same team power.
        item = e.roll(20, 4, target=(1, 0), rng=random.Random(1))
        twin = json.loads(json.dumps(item))
        g["bag"] = [twin]
        g["gear"][1][0] = item
        base = e.team_cp(g)
        for i in [1, 1, 2]:  # enhance twice, then star with the twin
            forge.apply(g, item, i)
        self.assertGreater(e.team_cp(g), base)
        forge.apply(g, item, 4)  # a reroll may go either way
        self.assertEqual(g["bag"], [])
        self.assertEqual(forge.meta(item)["stars"], 1)
        forge.apply(g, item, 0)
        before = json.dumps(g)
        forge.apply(g, item, 1)
        self.assertEqual(json.dumps(g), before)
        g["bag"] = [item]
        g["filter"] = 5
        e.salvage(g)
        self.assertEqual(len(g["bag"]), 1)

    @mock.patch.object(e, "keys", lambda g, s=None: 1)
    def test_difficulty_and_abyss(self):
        g = self.g
        g.update(best=99, frontier=100, level=[10**8] * 8)
        e.challenge(g)
        fight = e.encounter(g)
        self.assertTrue(fight["win"])
        e.advance(g, fight["duration"])
        self.assertEqual(g["unlocked"], 1)
        endgame.act(g, "difficulty", 1, 0)
        self.assertEqual(g["frontier"], 1)
        hard = e.reward(g, 1)[0]
        self.assertGreaterEqual(hard, e.reward(dict(g, difficulty=0), 100)[0])  # Hard 1 ≥ Normal 100
        self.assertGreater(max(e.roll(101, 4, target=(0, 0))[3] for _ in range(30)), 20)
        endgame.act(g, "difficulty", 0, 0)
        self.assertEqual(g["best"], 100)
        g.update(difficulty=4, best=99, frontier=100, level=[10**10] * 8)
        e.challenge(g)
        e.advance(g, 4)
        self.assertEqual(g["depth"], 1)

    def test_presets(self):
        g = self.g
        endgame.act(g, "sets", 5, 0)
        g["team"] = [4, 5, 6]
        endgame.act(g, "sets", 8, 0)
        self.assertEqual([u.hero for u in e.encounter(g, 1, True)["team"]], [0, 1, 2])
        self.assertEqual([u.hero for u in e.encounter(g, 1, False)["team"]], [4, 5, 6])

    def test_all_pages(self):
        g = self.g
        for page in progress.PAGES:
            for h in (5, 24):
                self.assertLessEqual(len(progress.panel(g, page, 0, 0, h)), h)
        for theme in cli.config.themes:
            args = cli.parse(["--theme", theme, "--ascii"])
            for still in (True, False):
                lines = ui.style(ui.combat(g, 90, 24, 4, still), args, 90)
                self.assertTrue(all(x.isascii() for x in lines))

    def test_challenges(self):
        g = self.g
        g["level"] = [99999] * 8
        for m in ("world", "vault", "rush", "mirror", "ruins"):
            endgame.act(g, m, 0, 0)
        for _ in range(5):
            endgame.act(g, "ruins", 0, 0)
        self.assertIsNone(g["dungeon"])
        self.assertEqual(g["rush"], 5)
        n = e.loot_count(g)
        endgame.act(g, "world", 0, 0)
        self.assertEqual(e.loot_count(g), n)

    def test_reports(self):
        g = self.g
        wallet = g["gold"]
        e.advance(g, 600)
        r = reports.summary(g)
        self.assertEqual(r["gold"], g["gold"] - wallet)
        self.assertEqual(r["boxes"], e.loot_count(g["pending"]))
        self.assertGreater(sum(r["damage"].values()), 0)
        e.advance(g, 2400)
        self.assertLessEqual(len(g["analytics"]), 30)

    def test_cli(self):
        with tempfile.TemporaryDirectory() as d:

            def call(*args, ok=True):
                p = subprocess.run(
                    [sys.executable, "-m", "afk_sh", *args],
                    capture_output=True,
                    env=dict(os.environ, AFK_HOME=d),
                    timeout=8,
                )
                self.assertEqual(p.returncode == 0, ok, p.stderr)
                return p.stdout.decode().strip()

            call("collect")
            path = Path(d) / "party.json"
            before = path.read_bytes()
            backup = call("backup")
            call("open", "all")
            call("equip", "--best")
            call("upgrade", "iris", "--max")
            call("boss")
            self.assertIn("dự bị", call("expedition", "5", ok=False) or "dự bị")
            for mode in ("status", "stats", "inventory", "expedition"):
                json.loads(call("--json", mode))
            call("tmux")
            with patch.object(e, "HOME", Path(d)), cli.lock():
                call("collect", ok=False)
                call("tmux")
            call("restore", backup, "--yes")
            self.assertEqual(json.loads(before), json.loads(path.read_bytes()))
            call("--hardcore", "collect")
            self.assertTrue((Path(d) / "hardcore" / "party.json").exists())
            self.assertEqual(before, path.read_bytes())
