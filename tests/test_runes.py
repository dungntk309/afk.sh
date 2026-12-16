import datetime
import random
import unittest

from afk_sh import arena, kits, runes
from afk_sh import endgame as end
from afk_sh import engine as e
from afk_sh import progress as pg


class Runes(unittest.TestCase):
    def setUp(self):
        self.g = e.new()
        self.rng = random.Random(4)

    def test_roll_by_grade(self):
        low = runes.roll(1, self.rng, "force")
        top = runes.roll(6, self.rng, "force")
        self.assertLess(low["main"], top["main"])
        self.assertLessEqual(top["main"], 12)
        self.assertEqual(len(top["subs"]), 3)
        self.assertEqual(low["subs"], {})

    def test_sockets_follow_rarity_and_stats_apply(self):
        g = self.g
        item = e.roll(5, 2, target=(0, 0))
        item[2] = 3  # Sử thi: 2 sockets
        g["gear"][0][0] = item
        before = e.profile(g, 0).atk
        g["rune_bag"] = [runes.roll(6, self.rng, "force") for _ in range(3)]
        self.assertEqual(runes.auto(g)[:6], "Khảm 2")
        self.assertEqual(len(g["rune_bag"]), 1)
        self.assertGreater(e.profile(g, 0).atk, before)
        self.assertIn("Tháo", runes.take_out(g, item, 0))
        self.assertEqual(len(g["rune_bag"]), 2)

    def test_skill_rune_passes_the_cap(self):
        g = self.g
        g["gear"][0][0] = e.roll(5, 2, target=(0, 0))
        g["gear"][0][0][2] = 4
        rune = runes.roll(6, self.rng, runes.SKILL)
        rune["slot"] = 0
        runes.socketed(g["gear"][0][0]).append(rune)
        sid = kits.state(g, 0)["act"][0]
        self.assertEqual(kits.rune_levels(g, 0, sid), 3)
        plain = kits.level(g, 0, sid)
        self.assertGreater(kits.active(g, 0, sid)[2], kits.active(e.new(), 0, sid)[2])
        self.assertEqual(kits.level(g, 0, sid), plain)  # stored level unchanged

    def test_enhance_costs_and_set_bonus(self):
        g = self.g
        g.update(gold=10**7, dust=10**5)
        rune = runes.roll(5, self.rng, "crit")
        v = runes.main_value(rune)
        for _ in range(10):
            runes.enhance(g, rune, self.rng)
        self.assertEqual(rune["level"], 10)
        self.assertAlmostEqual(runes.main_value(rune), round(v / 1 * 1.8, 1), delta=0.2)
        self.assertEqual(runes.enhance(g, rune), "Đã +10")
        for slot in range(4):
            g["gear"][0][slot] = e.roll(5, 2, target=(0, slot))
            runes.socketed(g["gear"][0][slot]).append(runes.roll(4, self.rng, "crit"))
        total = runes.mods(g, 0)["crit"]
        mains = sum(runes.main_value(r) for r in runes.hero_runes(g, 0))
        self.assertGreaterEqual(total, mains + runes.KINDS["crit"][1])

    def test_dungeon_run_and_sweep(self):
        g = self.g
        g["level"] = [10**6] * len(e.HERO)
        self.assertIn("qua tầng 1", runes.run(g, 0, 2).lower())
        msg = runes.run(g, 0, 1, rng=self.rng)
        self.assertIn("Qua tầng 1", msg)
        self.assertEqual(g["dungeon_best"][0], 1)
        self.assertIn("Quét tầng 1", runes.run(g, 0, 1, rng=self.rng))
        runes.run(g, 1, 1, rng=self.rng)
        self.assertEqual(sum(g["seals"].values()) > 0, True)
        while runes.tickets_left(g):
            runes.run(g, 0, 1, rng=self.rng)
        self.assertIn("Hết vé", runes.run(g, 0, 1))
        lines = pg.panel(g, "dungeon", 0, 0, 24, 96)
        self.assertIn("Hầm Rune", lines[0])

    def test_rune_drops_are_rare(self):
        rng = random.Random(1)
        got = [r for _ in range(1000) for r in runes.rune_drop(10, rng)]
        self.assertLess(len(got), 800)
        self.assertLess(sum(r["kind"] == runes.SKILL for r in got), 60)
        self.assertLess(sum(r["grade"] == 6 for r in got), 120)


class Retired(unittest.TestCase):
    def test_old_gems_become_runes(self):
        from afk_sh import forge

        g = e.new()
        item = e.roll(5, 2, target=(0, 0))
        forge.meta(item)["gems"] = ["Ruby", "Opal"]
        g["bag"] = [item]
        g["rune_bag"] = []
        runes.normalise(g)
        self.assertEqual(forge.meta(item)["gems"], [])
        self.assertEqual(sorted(r["kind"] for r in g["rune_bag"]), ["crit", "force"])

    def test_reset_starts_over_with_a_backup(self):
        import tempfile
        from pathlib import Path
        from unittest.mock import patch

        g = e.new()
        g.update(record=40, gold=999)
        with tempfile.TemporaryDirectory() as d, patch.object(e, "HOME", Path(d)), patch.object(
            e, "SAVE", Path(d) / "party.json"
        ):
            msg = e.reset_save(g)
            self.assertIn("bản sao lưu", msg)
            self.assertEqual(g["record"], 0)
            self.assertEqual(len(list(Path(d).glob("party-before-reset-*.json"))), 1)
            e.reset_save(g, purge=True)
            self.assertEqual(sorted(p.name for p in Path(d).glob("*.json")), ["party.json"])


class Balance(unittest.TestCase):
    def test_new_team_clears_first_stages_but_not_much_more(self):
        team = e.lineup(e.new())
        self.assertTrue(arena.fight(team, 1, False, 0)["win"])
        self.assertFalse(arena.fight(team, 25, True, 0)["win"])

    def test_bosses_cannot_be_locked_by_crowd_control(self):
        hp, atk = arena.toughness(20)
        self.assertGreater(hp, 10)
        self.assertLess(arena.toughness(1)[0], 1.5)

    def test_tower_season(self):
        g = e.new()
        today = datetime.date(2027, 1, 1)
        end.tower_season(g, today)
        g["tower"] = 20
        self.assertEqual(end.tower_season(g, today + datetime.timedelta(days=13)), "")
        msg = end.tower_season(g, today + datetime.timedelta(days=15))
        self.assertIn("tầng 20", msg)
        self.assertEqual(g["tower"], 0)
        self.assertEqual(end.season_left(g, today + datetime.timedelta(days=15)), 13)


if __name__ == "__main__":
    unittest.main()
