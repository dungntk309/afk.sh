import datetime
import unittest
from unittest.mock import patch

from afk_sh import ascend, daily, kits
from afk_sh import endgame as end
from afk_sh import engine as e
from afk_sh import progress as pg


class Gates(unittest.TestCase):
    def setUp(self):
        self.g = e.new()

    def test_hero_stops_at_gate_and_holds_exp(self):
        g = self.g
        g["personal"][0] = 10**9
        ascend.climb(g, 0)
        self.assertEqual(g["level"][0], 10)
        self.assertEqual(g["held"][0], ascend.hold_cap(g, 0))
        self.assertGreater(g["xp"], 90)  # the rest spilled into shared EXP
        self.assertTrue(ascend.waiting(g, 0))
        self.assertIn("đột phá", e.upgrade(g, 0))

    def test_breakthrough_needs_stage_gold_and_seals(self):
        g = self.g
        g["level"][0] = 10
        lack = ascend.missing(g, 0)
        self.assertTrue(any("qua ải 5" in x for x in lack))
        self.assertTrue(any("Huy hiệu Đồng ★1" in x for x in lack))
        g.update(best=5, record=5, gold=10_000)
        ascend.add_seal(g, 0, 2, 5)  # wrong star: Hard seals do not pay Normal milestones
        self.assertTrue(any("Huy hiệu Đồng ★1" in x for x in ascend.missing(g, 0)))
        ascend.add_seal(g, 0, 1, 2)
        g["held"][0] = ascend.hold_cap(g, 0)
        xp = g["xp"]
        extra = (g["held"][0] - e.xp_limit(10)) // 10
        self.assertIn("đột phá Lv10", ascend.advance(g, 0))
        self.assertEqual(g["gold"], 9_000)
        self.assertEqual(g["seals"]["0:1"], 0)
        self.assertEqual(g["level"][0], 11)
        self.assertEqual(g["peak"][0], 11)
        self.assertEqual(g["xp"], xp + extra)
        self.assertEqual((g["personal"][0], g["held"][0]), (0, 0))
        self.assertIn("đã qua mốc Lv10", ascend.advance(g, 0))
        self.assertEqual(g["xp"], xp + extra)
        self.assertEqual(ascend.gate(g, 0), 20)

    def test_bank_thresholds_and_tenths(self):
        need = e.xp_limit(10)
        for saved in (0, need - 1, need, need + 7, need * 4 + 3):
            g = e.new()
            g.update(record=5, best=5, gold=10000, xp=50, xp_tenths=3)
            g["level"][0] = 10
            g["held"][0] = saved
            ascend.add_seal(g, 0, 1, 2)
            ascend.advance(g, 0)
            self.assertEqual(g["level"][0], 10 + int(saved >= need))
            self.assertEqual(g["personal"][0], saved if saved < need else 0)
            self.assertEqual(g["held"][0], 0)
            self.assertEqual(g["xp"] * 10 + g["xp_tenths"], 503 + max(0, saved - need))

    def test_big_milestone_asks_marks_and_shards(self):
        g = self.g
        g["breaks"][0] = 4
        c = ascend.cost(g, 0)
        self.assertEqual((c["level"], c["mark"], c["shards"]), (50, 3, 10))
        self.assertEqual(c["seal"], (0, 1, 8))
        g["omni"] = 10
        g["shards"][0] = 4
        ascend.spend_shards(g, 0, 10)
        self.assertEqual((g["shards"][0], g["omni"]), (0, 4))

    def test_rebirth_at_cap(self):
        g = self.g
        g["breaks"][0] = 19
        g["level"][0] = 200
        c = ascend.cost(g, 0)
        self.assertEqual(c["kind"], "rebirth")
        self.assertIn("qua ải 100 Normal", " ".join(ascend.missing(g, 0)))
        g.update(unlocked=1, gold=10**8)
        ascend.add_seal(g, 3, 1, 10)
        ascend.add_gems(g, 1, 20)
        g["marks"][ascend.element(0)] = 12
        g["omni"] = 50
        g["held"][0] = ascend.hold_cap(g, 0)
        self.assertIn("TRÙNG SINH 1", ascend.advance(g, 0))
        self.assertEqual(g["level"][0], 201)
        self.assertEqual(ascend.limit(g, 0), 300)
        self.assertEqual(ascend.gate(g, 0), 210)
        self.assertEqual(ascend.cost(g, 0)["seal"][1], 2)  # Hard milestones want ★2 seals
        self.assertEqual(ascend.need_stage(210), (1, 10))
        self.assertGreater(g["souls"], 0)

    def test_old_saves_keep_levels(self):
        g = self.g
        for key in ascend.defaults():
            g.pop(key)
        g["level"][0] = 57
        g["level"][1] = 250
        ascend.normalise(g)
        self.assertEqual(ascend.gate(g, 0), 60)
        self.assertEqual(g["reborn"][1], 1)
        self.assertEqual(ascend.gate(g, 1), 250)

    def test_stats_grow_with_milestones(self):
        g = self.g
        base = ascend.bonus(g, 0)
        g["breaks"][0] = 5  # Lv10–50, one big milestone
        self.assertAlmostEqual(ascend.bonus(g, 0) - base, 0.3)
        self.assertEqual(ascend.skill_points(g, 0), 7)


class Page(unittest.TestCase):
    def test_sora_after_breakthrough_without_full_exp(self):
        g = e.new()
        g.update(owned=[0, 1, 2], best=16, gold=55975)
        g["level"][2] = 20
        g["breaks"][2] = 1
        g["held"][2] = 4810
        ascend.add_seal(g, 0, 1, 48)
        self.assertIn("đột phá Lv20", pg.act(g, "ascend", 2, 2))
        self.assertEqual((g["level"][2], g["personal"][2], ascend.gate(g, 2)), (20, 4810, 30))
        self.assertEqual((g["gold"], g["seals"]["0:1"]), (52975, 45))
        g["gold"] = 0
        g["seals"]["0:1"] = 0
        for lines in (pg.ascend_page(g, 2, 117, 24), pg.ascend_detail(g, 2)):
            text = "\n".join(lines)
            self.assertIn("Đã qua mốc Lv20", text)
            self.assertIn("EXP lên Lv21", text)
            self.assertNotIn("✗", text)
        self.assertIn("đã qua mốc Lv20", pg.act(g, "ascend", 2, 2))
        self.assertEqual((g["gold"], g["seals"]["0:1"], g["breaks"][2]), (0, 0, 2))
        g["level"][2] = 30
        for lines in (pg.ascend_page(g, 2, 117, 24), pg.ascend_detail(g, 2)):
            self.assertIn("✗", "\n".join(lines))

    def test_breakthrough_page_columns(self):
        g = e.new()
        g["level"][0] = 50
        g["breaks"][0] = 4
        lines = pg.panel(g, "ascend", 0, 0, 26, 110)
        text = "\n".join(lines)
        for word in ("CẦN", "NHẬN", "EXP CHỜ", "NGUYÊN LIỆU", "Lv60: ô nội tại thứ 4"):
            self.assertIn(word, text)
        self.assertTrue(all(len(x) < 110 for x in lines))


class Skills(unittest.TestCase):
    def test_cap_follows_level_and_awakening_needs_rebirth(self):
        g = e.new()
        g.update(books=10**4)
        g["level"][0] = 20
        g["breaks"][0] = 1
        g["sp_bonus"][0] = 50
        while "tối đa" not in kits.learn(g, 0, "a0"):
            pass
        self.assertEqual(kits.level(g, 0, "a0"), 4)  # Lv20 / 5
        g["level"][0] = 200
        while "tối đa" not in kits.learn(g, 0, "a0"):
            pass
        self.assertEqual(kits.level(g, 0, "a0"), 20)
        self.assertIn("trùng sinh", kits.choose(g, 0, "a0", 3, 0))
        g["reborn"][0] = 1
        self.assertIn("Thức tỉnh", kits.choose(g, 0, "a0", 3, 0))
        self.assertEqual(kits.cap("a0", g, 0), 25)

    def test_unlocks_and_slots_follow_milestones(self):
        g = e.new()
        self.assertEqual(kits.skill(0, "a5")["unlock"], 150)
        self.assertEqual(kits.skill(0, "p7")["unlock"], 180)
        g["level"][0] = 150
        self.assertEqual(kits.slots(g, 0), (3, 5))
        g["reborn"][0] = 2
        self.assertEqual(kits.slots(g, 0), (4, 5))

    def test_tree_page_fits(self):
        g = e.new()
        g["level"][0] = 60
        for w, h in ((96, 24), (120, 30)):
            lines = pg.panel(g, "skill", 0, 0, h, w)
            self.assertLessEqual(len(lines), h)
            self.assertTrue(all(len(x) < w for x in lines))
            self.assertIn("Thức tỉnh", "\n".join(lines))


class Sources(unittest.TestCase):
    def test_daily_boss_gives_marks_and_omni(self):
        g = e.new()
        g["level"] = [99999] * len(e.HERO)
        monday = datetime.date(2026, 12, 14)
        self.assertEqual(ascend.today_mark(g, monday), (1, False))
        self.assertTrue(ascend.today_mark(g, monday + datetime.timedelta(days=5))[1])
        with patch.object(ascend, "today_mark", return_value=(1, False)):
            daily.fight(g)
        self.assertEqual(g["marks"][1], 1)
        self.assertEqual(g["omni"], 3)

    def test_tower_sweep_and_rewards(self):
        g = e.new()
        g.update(record=60, best=60)
        top = end.tower_sweep(g)
        self.assertEqual(top, 35)
        dust = g["dust"]
        pg.act(g, "tower", 4, 0)
        self.assertEqual(g["tower"], top)
        self.assertEqual(g["dust"], dust + 3 * top)
        self.assertEqual(g["omni"], 15)  # floors 10, 20, 30
        self.assertEqual(sum(g["marks"]), top // 5)
        self.assertEqual(sum(g["seals"].values()), 1)  # floor 25

    def test_trip_gives_own_shards(self):
        g = e.new()
        g["owned"].append(2)
        g["mission"] = [2, 0, 1, 5]
        pg.act(g, "trip", 0, 2)
        self.assertEqual(g["shards"][2], 3)

    def test_dust_trade_limit(self):
        g = e.new()
        g["dust"] = 10_000
        for _ in range(ascend.OMNI_DAILY):
            self.assertIn("vạn năng", ascend.trade_dust(g))
        self.assertIn("Hết lượt", ascend.trade_dust(g))
        self.assertEqual(g["omni"], ascend.OMNI_DAILY)

    def test_seals_drop_by_region(self):
        g = e.new()
        ascend.on_boss(g, 40)
        self.assertEqual(g["seals"], {"1:1": 2})
        self.assertEqual(g["omni"], 3)
        g["difficulty"] = 1
        ascend.on_boss(g, 7)
        self.assertEqual(g["seals"]["0:2"], 1)


if __name__ == "__main__":
    unittest.main()


class Onboarding(unittest.TestCase):
    def test_menu_opens_with_records_and_announces(self):
        from afk_sh import onboard

        g = e.new()
        self.assertNotIn("dungeon", pg.menu_of(g))
        self.assertIn("skill", pg.menu_of(g))
        onboard.announce(g, 19, 20)
        g["record"] = 20
        self.assertIn("dungeon", pg.menu_of(g))
        self.assertEqual(pg.badge(g, "dungeon"), "✦ ")
        self.assertTrue(any("Mở tính năng: Hầm ngục" in m for m in g["log"]))
        self.assertEqual(onboard.next_open(g, pg.MENU)[1], 30)

    def test_tutorial_waits_for_each_action(self):
        from afk_sh import onboard

        g = e.new()
        self.assertEqual(g["tutorial"], 0)
        self.assertEqual(onboard.check(g, ""), "")  # not in the store yet
        self.assertIn("Xong", onboard.check(g, "i"))
        self.assertIn("Bấm 3", onboard.banner(g, 120))
        e.open_boxes(g, 99)
        onboard.check(g, "i")
        self.assertIn("Bấm E", onboard.banner(g, 120))

    def test_journey_lists_newest_first_without_double_icons(self):
        from afk_sh import onboard

        g = e.new()
        e.log(g, "⚷ Nhặt chìa Sói Non (ải 1)!")
        e.log(g, "Lên cấp • Bram Lv2")
        newest = onboard.recent(g, 2)
        self.assertEqual(newest[0][1], "↑")
        self.assertTrue(newest[1][0].startswith("Nhặt chìa"))
