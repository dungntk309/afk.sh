import io
import json
import random
import unittest
from copy import deepcopy
from datetime import date
from unittest.mock import patch

from afk_sh import arena, catalog, cli, endgame, forge, journey, panels, reports, tactics, ui
from afk_sh import engine as e
from afk_sh import progress as pg


class Expansion(unittest.TestCase):
    def setUp(self):
        self.g = e.new()
        self.g["seed"] = 13

    def keys(self, *keys):
        args = cli.parse(["--theme", "monochrome"])
        out = io.StringIO()
        with (
            patch.object(ui, "key", side_effect=keys),
            patch.object(ui.sys, "stdout", out),
            patch.object(ui.shutil, "get_terminal_size", return_value=(96, 24)),
            patch.object(e, "save"),
        ):
            ui.loop(self.g, args)
        return out.getvalue()

    def test_stat_sheet_shortcut(self):
        text = self.keys("h", "d", "?", "\x1b", "q")
        self.assertIn("CHỈ SỐ", text)
        self.assertIn("Trần", text)
        self.assertIn("Hút máu", text)

    def test_old_save_and_legacy(self):
        g = self.g
        for k in ("legacy", "orders", "guides", "history", "ruin_runs"):
            del g[k]
        e.migrate(g)
        g["souls"] = 4
        team = e.lineup(g)
        for _ in range(5):
            pg.act(g, "legacy", 0, 0)
        self.assertEqual(g["legacy"], [4, 0, 0])
        pg.act(g, "legacy", 1, 0)
        self.assertEqual(g["legacy"], [4, 0, 0])
        self.assertEqual(e.lineup(g)[0].boss, team[0].boss + 15)
        self.assertEqual(dict(e.lineup(g)[0].spec)["execute"], 20)
        pg.act(g, "legacy", 3, 0)
        self.assertEqual(e.lineup(g), team)
        self.assertEqual(g["souls"], 4)

    def test_party_orders_and_saved_build(self):
        g = self.g
        pg.act(g, "orders", 0, 1)
        pg.act(g, "orders", 0, 0)
        pg.act(g, "orders", 0, 0)
        pg.act(g, "orders", 1, 0)
        pg.act(g, "sets", 4, 0)
        pg.act(g, "orders", 0, 1)
        pg.act(g, "sets", 0, 0)
        self.assertEqual(tactics.orders(g, 1)["row"], 1)
        a = arena.fight(e.lineup(g), 3, True, 0)
        first = next(f for f in a["frames"] if f.actor == 3)
        self.assertEqual(first.hits[0][0], 1)
        self.assertEqual(dict(a["team"][0].spec)["rule0"], 1)

    def test_skill_conditions(self):
        team = e.lineup(self.g)
        u = team[0]

        def choose(rule, hp=160, mob=100, boss=False):
            return tactics.skill_pick(
                u, {"rule0": rule}, 0, [0], 10, [hp, 78, 0], team, [mob], [100], boss
            )

        self.assertIsNone(choose(2))
        self.assertEqual(choose(2, hp=50), 0)
        self.assertIsNone(choose(3))
        self.assertEqual(choose(3, mob=40), 0)
        self.assertIsNone(choose(4))
        self.assertEqual(choose(4, boss=True), 0)

    def test_element_pairs_and_sets(self):
        u, v, z = e.lineup(self.g)
        for x, y, name in [(1, 2, "Sốc nhiệt"), (1, 3, "Phá giáp"), (2, 3, "Tê cóng")]:
            a = arena.fight((u._replace(element=x), v._replace(element=y), z), 1, True, 0)
            self.assertTrue(any(f.skill == name for f in a["frames"]))
        for k in range(4):
            item = e.roll(1, 1, target=(0, k))
            forge.meta(item)["set"] = 2
            self.g["gear"][0][k] = item
        self.assertGreaterEqual(dict(e.profile(self.g, 0).spec)["focus"], 25)

    def test_reflection_without_tank(self):
        _, u, z = e.lineup(self.g)
        team = (u._replace(spec=(("thorns", 50),)), z, z)
        a = arena.fight(team, 1, True, 0)
        reports.record(self.g, a, 1)
        self.assertIn("1", self.g["analytics"][-1]["damage"])

    def test_journey_save_continue_and_daily_reward(self):
        g = self.g
        g["level"] = [80] * len(e.HERO)
        g["team"] = [0, 1, -1]
        pg.act(g, "ruins", 2, 0)
        saved = journey.party(g["dungeon"])
        g["team"] = [1, 0, -1]
        for j in [0, 1, 1, 0, 0, 0]:
            g = json.loads(json.dumps(g))
            e.migrate(g)
            b = []
            hp = g["dungeon"]["hp"]
            pg.act(g, "ruins", j, 0, b)
            if b:
                self.assertEqual(b[0][3]["frames"][0].hp, tuple(hp))
                self.assertEqual(b[0][3]["team"][0].hero, saved[0].hero)
        self.assertIsNone(g["dungeon"])
        self.assertEqual(g["chests"]["7:4:1"], 1)
        self.assertEqual(g["team"], [1, 0, -1])

    def test_camp_and_merchant(self):
        g = self.g
        pg.act(g, "ruins", 2, 0)
        for j in (0, 0):
            pg.act(g, "ruins", j, 0)
        d = g["dungeon"]
        before = deepcopy(d)
        pg.act(g, "ruins", 1, 0)
        self.assertEqual(d, before)
        pg.act(g, "ruins", 2, 0)
        pg.act(g, "ruins", 1, 0)
        d["hp"][0] = 0
        pg.act(g, "ruins", 1, 0)
        self.assertEqual(d["hp"][0], journey.party(d)[0].hp)
        self.assertEqual(d["tokens"], 1)

    def test_vault_exclusive(self):
        for j, tier, count in [(0, 2, 5), (1, 3, 2), (2, 4, 1)]:
            g = e.new()
            g["level"] = [10**4] * len(e.HERO)  # gearless team
            pg.act(g, "vault", j, 0)
            self.assertEqual(pg.stock(g, tier), count)
            n = e.loot_count(g)
            pg.act(g, "vault", (j + 1) % 3, 0)
            self.assertEqual(e.loot_count(g), n)

    def test_week_boundary(self):
        g = self.g
        g["level"] = [100] * len(e.HERO)
        with patch.object(endgame, "date") as day:
            day.today.return_value = date(2026, 12, 14)
            one = endgame.weekly_rule()
            pg.act(g, "world", 0, 0)
            day.today.return_value = date(2026, 12, 20)
            self.assertEqual(endgame.weekly_rule(), one)
            self.assertTrue(endgame.claimed(g, "world"))
            day.today.return_value = date(2026, 12, 21)
            self.assertNotEqual(endgame.weekly_rule(), one)
            self.assertFalse(endgame.claimed(g, "world"))

    def test_tower_rules(self):
        team = tuple(u._replace(atk=1, hp=999999, acts=()) if u.hp else u for u in e.lineup(self.g))
        a = arena.fight(team, 40, True, 0, tower=True, rule=endgame.tower_rule(40)[1])
        self.assertEqual(a["duration"], 20)
        self.assertEqual(a["reason"], "Hết giờ")
        team = (team[0]._replace(atk=9999999), *team[1:])
        for alive in (0, 1):
            outcome = arena.fight(
                team, 30, True, 0, tower=True, rule="thép", start_hp=(99999, alive, 0)
            )
            self.assertEqual(outcome["win"], bool(alive))

    def test_filtered_fusion_shortcut(self):
        item = e.roll(1, 0, target=(0, 0), rng=random.Random(1))
        other = e.roll(1, 0, target=(1, 0))
        self.g["bag"] = [other] + [deepcopy(item) for _ in range(3)]
        e.fuse_items(self.g, 1, {1, 2})
        self.assertEqual(len(self.g["bag"]), 4)
        self.keys("i", "t", "right", "\r", "f", "q")
        self.assertEqual(len(self.g["bag"]), 2)
        self.assertEqual(self.g["bag"][0][2], item[2] + 1)
        self.assertIn(other, self.g["bag"])

    def test_bag_filters_cache_and_salvage(self):
        g = self.g
        item = e.roll(1, 0, target=(0, 0), rng=random.Random(1))
        g["bag"] = [deepcopy(item) for _ in range(310)]
        g["bag"].append(e.roll(1, 0, target=(1, 0)))
        cache = catalog.Catalog()
        view = cache.view(g)
        self.assertTrue(any("E mặc" in t for t in pg.todo(view)))
        cache.filters = [0, item[2], 0, 1]
        self.assertEqual(cache.order(view), list(range(310)))
        with patch.object(e, "profile", side_effect=AssertionError):
            self.assertEqual(len(cache.upgrades(view)), 311)
        g["gear"][0][0] = deepcopy(item)
        e.salvage(g, set(cache.order(view)))
        self.assertEqual(len(g["bag"]), 1)
        self.assertEqual(g["bag"][0][0], 1)
        self.assertNotIn("_catalog", g)
        self.assertEqual(cache.order(cache.view(g)), [])

    def test_notifications_and_small_grid(self):
        g = self.g
        for _ in range(3):
            e.log(g, "Quà")
        self.assertIn("Quà ×3", ui.menu(g, "l", 0, [])[0][0])
        for i in range(70):
            e.log(g, str(i))
        self.assertEqual(len(g["history"]), 60)
        for j in range(10):
            for r in range(6):
                lines = catalog.grid(g, j, r, 40, 5)
                self.assertEqual(len(lines), 5)
                self.assertTrue(all(ui.cells(x) < 40 for x in lines))
                self.assertTrue(any("[" in x for x in lines))
        self.assertIn("G lưới", pg.panel(g, "album", 0, 0, 5, 40)[-1])

    def test_shortcuts(self):
        before = self.g["dust"]
        text = self.keys(
            "m",
            "left",
            "\r",
            "?",
            "\x1b",
            "g",
            "right",
            "right",
            "right",
            "\r",
            "\x1b",
            "\x1b",
            "q",
        )
        self.assertIn("KHO", text)
        self.assertEqual(self.g["dust"], before)
        self.assertIn("album", self.g["guides"])
        text = self.keys("i", "t", "right", "down", "right", "\r", "q")
        self.assertIn("LỌC KHO", text)
        self.assertIn("Không có món phù hợp", text)

    def test_no_campaign_shortcuts(self):
        text = self.keys("f", "\x1b", "r", "\x1b", "\r", "q")
        self.assertIn("Chọn nơi farm", text)
        self.assertIn("Phù văn", text)
        self.assertNotIn("bỏ qua", text)

    def test_cache_stable_after_wave_changes(self):
        g = self.g
        cache = catalog.Catalog()
        for n in range(12):
            e.advance(g, 20)
            v = cache.view(g)
            self.assertEqual(e.lineup(g), e.lineup(v))
            self.assertEqual(e.rates(g, g["stage"]), e.rates(v, g["stage"]))
            self.assertEqual(panels.stash(g), cache.order(v))
