import io
import random
import unittest
from copy import deepcopy
from unittest.mock import patch

from afk_sh import arena, cli, daily, endgame, forge, talents, ui
from afk_sh import engine as e
from afk_sh import progress as pg
from afk_sh.replay import Replay


class Activities(unittest.TestCase):
    def setUp(self):
        self.g = e.new()
        self.g["seed"] = 2
        self.addCleanup(daily.LAST.clear)

    def test_layout(self):
        for w, h in [(40, 5), (80, 13), (96, 24)]:
            for page in ["m", *pg.PAGES]:
                opts = pg.rows(self.g, page, 0)[1]
                for j in {0, max(0, len(opts) - 1)}:
                    with self.subTest(page=page, j=j, w=w):
                        lines = pg.panel(self.g, page, j, 0, h, w)
                        self.assertLessEqual(len(lines), h)
                        self.assertTrue(all(ui.cells(line) < w for line in lines), lines)
                        self.assertIn("Esc", lines[-1])
        for page in ["report", "codex"]:
            self.assertNotIn("Enter", pg.panel(self.g, page, 0, 0, 24)[-1])

    def test_tabs_and_unlock_sources(self):
        g = self.g
        self.assertEqual(pg.destination(g, "album", 0, 0), ("i", 0, 0))
        self.assertEqual(pg.destination(g, "book", 1, 0), ("i", 0, 1))
        self.assertEqual(pg.destination(g, "book", 2, 0)[0], "quest")
        self.assertEqual(pg.destination(g, "book", 8, 0)[0], "wheel")
        e.discover(g, [[0, 0, 0], [0, 0, 1], [0, 0, 0]])
        self.assertEqual(g["book"], [0])
        self.assertEqual(g["album"], [0, 1])
        for n, bonus in [(14, 0), (15, 2), (29, 2), (30, 4), (59, 4), (60, 8)]:
            g["album"] = [i // 6 * 10 + i % 6 for i in range(n)]
            self.assertEqual(talents.album_bonus(g)["force"], bonus)

    def test_ascend_and_backfill(self):
        g = self.g
        item = e.roll(1, 0, target=(0, 0), rng=random.Random(1))
        g["bag"].append(item)
        e.discover(g, [item])
        forge.meta(item)["pity"] = 100
        forge.stones(g)[2] = 1
        forge.apply(g, item, 3)  # ascend
        self.assertEqual(g["album"], [0, 1])
        g["album"] = [0]
        e.migrate(g)
        self.assertEqual(g["album"], [0, 1])

    def test_daily_and_vault(self):
        g = self.g
        g["level"] = [100] * len(e.HERO)
        before = deepcopy(g)
        self.assertIn("trước", pg.act(g, "daily", 2, 0))
        self.assertEqual(g, before)
        pg.act(g, "daily", 0, 0)
        pg.act(g, "daily", 0, 0)
        self.assertEqual(daily.done(g), 1)
        self.assertTrue(pg.ready(g, "vault"))
        count = e.loot_count(g)
        for _ in range(2):
            pg.act(g, "vault", 0, 0)
        self.assertEqual(e.loot_count(g), count + 5)
        self.assertFalse(pg.ready(g, "vault"))
        self.assertIn("Đã nhận", pg.rows(g, "vault", 0)[1][0])
        with patch.object(endgame, "period", return_value=("vault", "tomorrow")):
            self.assertTrue(pg.ready(g, "vault"))

    def test_tower_stances_practice_and_milestones(self):
        g = self.g
        g["level"] = [10**8] * len(e.HERO)
        for floor in [5, 10, 81]:
            g["tower"] = floor - 1
            dust, boxes = g["dust"], e.loot_count(g)
            b = []
            pg.act(g, "tower", 1, 0, b)
            self.assertEqual(g["tower"], floor)
            self.assertEqual(g["dust"], dust + 3)
            self.assertEqual(e.loot_count(g), boxes + int(floor % 5 == 0))
            self.assertEqual(bool(b[0][3]["warning"]), floor % 5 == 0)
            before = deepcopy(g)
            pg.act(g, "tower", 3, 0)
            self.assertEqual(g, before)
        team = e.activity_team(e.new(), 3)
        self.assertIsNone(arena.fight(team, 5, True, 1)["warning"])
        for floor, skill in [(5, "Địa chấn"), (10, "Bão lửa")]:
            tank = tuple(u._replace(hp=99999, atk=1) if u.hp else u for u in team)
            a = arena.fight(tank, floor, True, 1, tower=True)
            self.assertTrue(any(f.skill == skill for f in a["frames"]))

    def test_ruins_branch_resume_and_loss(self):
        g = self.g
        g["level"] = [200] * len(e.HERO)
        start = e.loot_count(g)
        b = []
        for j in [0, 0, 3, 1, 2, 3]:
            pg.act(g, "ruins", j, 0, b)
            if g["dungeon"]:
                e.migrate(g)
        self.assertEqual([boss for _, _, boss, _ in b], [False, True, False, False, True])
        self.assertEqual(e.loot_count(g), start + 1)
        self.assertIsNone(g["dungeon"])
        g = e.new()
        g["record"] = 100
        for _ in range(2):
            pg.act(g, "ruins", 0, 0)
        self.assertIsNone(g["dungeon"])

    def test_playback_is_read_only(self):
        for mode in pg.BATTLES:
            g = e.new()
            if mode == "ruins":
                pg.act(g, mode, 0, 0)
            battles = []
            msg = pg.act(g, mode, 0, 0, battles)
            before = deepcopy(g)
            r = Replay(battles, msg, mode, g, 0, 1, [])
            for w, h in [(40, 5), (80, 13), (96, 24)]:
                r.restart(0)
                for t in (0, 0.8, 1.6, 2.4, 1000):
                    lines = r.render(t, w, h)
                    self.assertLessEqual(len(lines), h)
                    self.assertIn("Esc" if not r.done else "xem lại", lines[-1])
                self.assertTrue(r.done)
            self.assertEqual(g, before)

    def run_keys(self, keys, args=()):
        out = io.StringIO()
        parsed = cli.parse(["--theme", "monochrome", *args])
        with (
            patch.object(ui, "key", side_effect=keys),
            patch.object(ui.sys, "stdout", out),
            patch.object(ui.shutil, "get_terminal_size", return_value=(96, 24)),
            patch.object(e, "save"),
        ):
            ui.loop(self.g, parsed)
        return out.getvalue()

    def test_hidden_battle_keeps_controls_and_menus(self):
        for w, h in [(40, 5), (80, 13), (96, 24)]:
            lines = ui.dashboard(self.g, w, h)
            self.assertLessEqual(len(lines), h)
            self.assertTrue(set("cihebm?qj").issubset({b[3] for b in ui.buttons(lines)}))
        self.g["record"] = 5  # the tower opens at stage 5
        with patch("afk_sh.battle_view.scene", side_effect=AssertionError):
            text = self.run_keys(["m", "right", "\r", "\r", "q"], ["--hide-battle"])
        self.assertIn("Hiện trận", text)
        self.assertIn("HOẠT ĐỘNG", text)
        self.assertIn("THẮNG", text)
        self.assertNotIn("hide_battle", self.g)
        self.assertEqual(self.g["tower"], 1)

    def test_chibi_overrides_hidden_for_one_session(self):
        self.g.update(hide_battle=True, compact=True)
        self.assertIn("Quái", self.run_keys(["q"], ["--chibi"]))
        self.assertTrue(self.g["hide_battle"])
        self.assertTrue(self.g["compact"])

    def test_toggle_in_menu(self):
        text = self.run_keys(["m", "j", "right", "\r", "\x1b", "\x1b", "q"])
        self.assertIn("Cân bằng", text)
        self.assertIn("Hiện trận", text)
        self.assertTrue(self.g["hide_battle"])
        text = self.run_keys(["j", "q"])
        self.assertIn("Quái", text)
        self.assertFalse(self.g["hide_battle"])

    def test_chest_feedback_and_pages(self):
        text = self.run_keys(["i", "3", "e", "q"])
        self.assertGreater(len(self.g["album"]), 0)
        self.assertIn("Mở 5 món", text)
        lines = pg.panel(self.g, "album", 0, 0, 5, 40, 0)
        self.assertNotEqual(lines, pg.panel(self.g, "album", 0, 0, 5, 40, 1))

    def test_hard_ruins(self):
        g = self.g
        g["level"] = [200] * len(e.HERO)
        battles = []
        for j in [1, 0, 0, 0, 1, 0]:
            pg.act(g, "ruins", j, 0, battles)
        self.assertEqual([x[2] for x in battles], [False, False, False, True, True])
        self.assertEqual(g["chests"]["9:4:1"], 1)
        self.assertIsNone(g["dungeon"])
