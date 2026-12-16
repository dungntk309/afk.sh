import random
import unittest
from unittest.mock import Mock, patch

from afk_sh import arena, daily, events, forge, panels, progress, ui, wheel
from afk_sh import engine as e


class Balance(unittest.TestCase):
    def setUp(self):
        self.g = e.new()
        self.addCleanup(daily.LAST.clear)

    def test_daily_extra_rolls_independent(self):
        self.assertEqual(sum(w for w, _ in daily.PRIZES), 100)
        for tier, (first, second) in enumerate(daily.BONUS):
            for x, y, extra in [
                (first, second, 0),
                (first - 1, second, 1),
                (first, second - 1, 1),
                (first - 1, second - 1, 2),
            ]:
                rng = Mock()
                rng.randrange.side_effect = [x, y]
                with patch.object(daily, "prize", return_value="sách") as prize:
                    prizes = daily.open_chest(self.g, tier, rng)
                    self.assertEqual(len(prizes), tier + 1 + extra)
                    self.assertEqual(prize.call_count, len(prizes))

    def test_daily_card_and_odds(self):
        lines = wheel.render(["a", "b", "a", "c", "d"], 3, 0, 80, 9, daily.SEGMENTS, show_all=True)
        self.assertIn("a ×2", " ".join(lines))
        self.assertIn("d", " ".join(lines))
        text = " ".join(progress.panel(self.g, "daily", 2, 0, 30, 96))
        for word in ["HP ×10", "65%", "20%", "Huyền thoại 2%", "Danh hiệu 1%"]:
            self.assertIn(word, text)

    def test_daily_difficulty_and_retry(self):
        g = self.g
        g.update(record=1)
        team = e.activity_team(g, 1)
        ordinary = arena.fight(team, 1, True, 0)
        self.assertTrue(ordinary["win"])
        for n in range(1, 4):
            special = arena.fight(team, 1, True, 0, daily_tier=n)
            self.assertAlmostEqual(
                special["enemy"] / ordinary["enemy"], arena.DAILY[n - 1][0], delta=0.02
            )
            self.assertEqual(special["warning"], (15, "Cuồng nộ"))
        dust = g["dust"]
        for _ in range(2):
            battles = []
            self.assertEqual(daily.fight(g, battles)[1], [])
            self.assertEqual(battles[0][3]["enemy"], ordinary["enemy"] * 3)
            self.assertEqual(daily.done(g), 0)
            self.assertEqual(g["dust"], dust)
        g.update(difficulty=1, best=3, record=100)
        self.assertEqual([daily.stage(g, n) for n in range(3)], [103, 108, 113])

    def test_enrage_only_after_15s(self):
        team = tuple(u._replace(hp=100000, atk=1) if u.hp else u for u in e.lineup(self.g))
        fight = arena.fight(team, 1, True, 0, daily_tier=3)
        attacks = [f for f in fight["frames"] if f.actor == 3]
        self.assertTrue(any("Cuồng nộ" in f.skill for f in attacks))
        self.assertTrue(all(f.at >= 15 for f in attacks if "Cuồng nộ" in f.skill))
        self.assertFalse(arena.fight(team, 1, True, 0)["warning"])

    def test_elite_accounting(self):
        g = self.g
        g.update(stage=10, level=[25] * 10, count=0, breaks=[2] * 10)  # gate at Lv30
        a = e.encounter(g)
        self.assertGreaterEqual(a["elite"], 0)
        xp = e.reward(g, 10)[1] * 2
        wallet = g["xp"]
        e.advance(g, a["duration"])
        self.assertEqual(g["personal"][0], xp * 10)
        self.assertEqual(g["xp"] - wallet, xp)
        self.assertEqual(g["pending"]["xp"], 0)
        self.assertEqual(g["analytics"][-1]["xp"], xp)

    def test_level_cost_and_reward_growth(self):
        g = self.g
        for lv in [1, 10, 50, 100, 101, 200, 1000]:
            g["level"][0] = lv
            self.assertEqual(e.cost(g, 0)[1] * 10, e.xp_limit(lv))
        for difficulty in range(1, 5):
            previous = e.reward(g, 100)
            g["difficulty"] = difficulty
            current = e.reward(g, 1)
            for before, after in zip(previous[:2], current[:2]):
                self.assertLessEqual(before, after)
                self.assertLess(after, before * 1.03)

    def test_gear_soft_caps_and_drop_table(self):
        rng = random.Random(44)
        i = e.roll(200, 4, target=(0, 0), rng=rng)
        forge.meta(i).update(main="atk%", level=30, stars=5)
        i[3] = 10000
        self.assertLessEqual(e.shown(i), 36)
        forge.meta(i)["main"] = "crit%"
        self.assertLessEqual(e.shown(i), 18)
        forge.meta(i)["main"] = "atk"
        self.assertEqual(e.shown(i), 37000)
        self.assertEqual(i[3], 10000)
        for tier in range(5):
            self.assertLess(max(e.roll(50, tier, rng=rng)[2] for _ in range(500)), 5)

    def test_lifesteal_above_100_uses_real_damage(self):
        g = self.g
        g["gear"][0] = [[0, k, 1, 1, 1, {"drain": 12}, ""] for k in range(10)]
        team = e.lineup(g)
        self.assertEqual(team[0].drain, 120)
        battle = arena.fight(team, 1, True, 0, start_hp=(60, 78, 0))
        turn = next(f for f in battle["frames"] if f.actor == 0)
        dealt = -sum(n for i, n, _ in turn.hits if i >= 3)
        healed = sum(n for i, n, _ in turn.hits if i == 0)
        self.assertEqual(healed, round(dealt * 1.2))
        self.assertGreater(healed, dealt)
        self.assertTrue(all(f.hp[0] <= team[0].hp for f in battle["frames"]))

    def test_stat_spacing_and_paging(self):
        for w, h in ((40, 5), (72, 20), (96, 24)):
            rows = panels.stat_sheet(self.g, 0, w, h)
            self.assertLessEqual(len(rows), h)
            self.assertTrue(all(ui.cells(s) < w for s in rows))
            self.assertIn("Esc", rows[-1])
        self.assertIn("Hút máu", " ".join(panels.stat_sheet(self.g, 0, 96, 24)))
        header = ui.combat(self.g, 72, 20)[0]
        self.assertIn("   LC ", header)
        self.assertLess(len(header), 72)

    def test_wheel_no_dust_even_with_everything_unlocked(self):
        g = self.g
        g.update(
            coins=100,
            skins=[s["id"] for s in events.SKINS],
            titles=list(events.TITLES),
            pets=[10] * len(g["pets"]),
        )
        rng = random.Random(5)
        self.assertEqual(sum(w for w, k in events.PRIZES), 10000)
        before = g["dust"]
        for kind in ("pet", "skin", "superskin", "title"):
            with patch.object(rng, "choices", return_value=[kind]):
                prize = events.spin(g, rng)
                self.assertIn("mảnh", prize)
        for _ in range(96):
            self.assertNotIn("bụi", events.spin(g, rng))
        self.assertEqual(g["dust"], before)
        self.assertEqual(g["coins"], 0)
        self.assertEqual(g["spins"], 100)
        self.assertIn("Cần Xu", events.spin(g, rng))
        self.assertEqual(g["coins"], 0)

    def test_wheel_render_and_duplicate_results(self):
        prizes = ["+3 sách kỹ năng"] * 10
        self.assertEqual(wheel.SEGMENTS[wheel.target(prizes[0])][1], "Sách")
        for w, h in [(40, 5), (54, 12), (96, 24)]:
            for t in [0, 1, 3]:
                rows = wheel.render(prizes, t, 2, w, h)
                self.assertLessEqual(len(rows), h)
                self.assertNotIn("bụi", " ".join(rows).lower())
                if t == 3:
                    self.assertIn("×10", " ".join(rows))
        info = " ".join(progress.panel(self.g, "wheel", 0, 0, 24, 96))
        self.assertIn("0,3%", info)
        self.assertNotIn("bụi", info.lower())
