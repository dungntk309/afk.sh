import io
import json
import unittest
from copy import deepcopy
from unittest.mock import patch

from afk_sh import arena, cli, colors, events, kits, progress, studio, ui, wheel
from afk_sh import engine as e


class Upgrade(unittest.TestCase):
    def setUp(self):
        self.g = e.new()
        self.g.update(record=10, tutorial=7, dust=120, seed=17)

    def play(self, keys, size=(96, 24), args=()):
        frames = []
        options = cli.parse(list(args))
        render = ui.style

        def capture(lines, options, w):
            frames.append("\n".join(lines))
            return render(lines, options, w)

        with (
            patch.object(ui, "key", side_effect=keys + ["q"]),
            patch.object(ui, "style", capture),
            patch.object(ui.sys, "stdout", io.StringIO()),
            patch.object(ui.shutil, "get_terminal_size", return_value=size),
            patch.object(e, "save"),
            patch.object(e, "sync"),
        ):
            ui.loop(self.g, options)
        return frames

    def menu(self, page):
        return ["m"] + ["down"] * progress.menu_of(self.g).index(page) + ["\r"]

    def test_reset_requires_confirmation(self):
        before = deepcopy(self.g["kit"])
        page = ["k", "up"]
        self.play(page + ["l", "1", "2", "3", "4", "\r", "\x1b"])
        self.assertEqual(self.g["dust"], 120)
        self.assertEqual(before, self.g["kit"])
        self.play(page + ["\r", "\r"])
        self.assertEqual(self.g["dust"], 60)
        self.assertEqual(self.g["kit"][0], kits.blank())

    def test_branch_free_choice_and_change(self):
        g = self.g
        g["level"][0] = 50
        g["kit"][0]["lv"]["a0"] = 10
        g["prisms"] = 1
        self.play(["k", "2", "right", "right", "\r"])
        self.assertEqual(progress.picks_of(g, 0, "a0")[1], 2)
        self.assertEqual(g["prisms"], 1)
        frames = self.play(["k", "2", "left", "\x1b"])
        self.assertIn("1 ngọc", frames[-2])
        self.assertEqual(g["prisms"], 1)
        self.play(["k", "2", "left", "\r"])
        self.assertEqual(progress.picks_of(g, 0, "a0")[1], 1)
        self.assertEqual(g["prisms"], 0)

    def test_mouse_and_navigation(self):
        frames = self.play(["k", "click:8:10", "1"])
        self.assertIn("Nội tại không có nhánh", frames[-1])
        self.assertIn("Bram Lv10", frames[1])
        self.play(self.menu("pets") + ["click:55:3", "click:9:3"])
        self.assertEqual(self.g["dust"], 120)
        self.g["record"] = 0
        frames = self.play(self.menu("album") + ["down"] * 3 + ["\r", "\r"])
        self.assertIn("ải 10", frames[-1])
        self.assertEqual(self.g["dust"], 120)

    def test_pet_growth_and_render(self):
        g = self.g
        page = self.menu("pets")
        frames = self.play(page + ["\r", "p"], (72, 19))
        self.assertIn("4 bụi", frames[-3])
        self.assertIn("Hộ chủ", frames[-1])
        g["pets"][0] = 9
        frames = self.play(page + ["\r"], (72, 19))
        self.assertIn("TIẾN HÓA", frames[-1])
        self.assertEqual(g["dust"], 76)
        g["team"] = [0, 1, 2]
        g["owned"] = [0, 1, 2]
        for w, h in [(96, 24), (100, 32), (112, 34)]:
            text = "\n".join(ui.combat(g, w, h))
            self.assertIn(e.PET_EVOLVED[0][0].strip(), text)
            self.assertIn("Sora", text)

    def test_support_uses_one_heal_and_no_revive(self):
        g = self.g
        g["pets"][0] = 10
        g["pet"] = 0
        for stage, count in [(3, 1), (100, 0)]:
            a = e.encounter(g, stage, True)
            self.assertEqual(a, arena.fight(a["team"], stage, True, 0))
            heals = []
            hp = list(a["frames"][0].hp)
            for f in a["frames"]:
                for i, n, mark in f.hits:
                    if i >= 3:
                        continue
                    if mark == "♥":
                        self.assertGreater(hp[i], 0)
                        heals.append(n)
                    hp[i] += n
                self.assertEqual(tuple(hp), f.hp)
            self.assertEqual(len(heals), count)
        g["pets"][0] = 9
        self.assertFalse(
            any(mark == "♥" for f in e.encounter(g, 3, True)["frames"] for _, _, mark in f.hits)
        )

    def test_practice_never_commits(self):
        g = self.g
        before = deepcopy(g)
        d = studio.Practice(g)
        for key in ["e", "down", "e", "e", "k", "]", "\r"]:
            d.handle(key, 0, False)
        self.assertIn("Sốc nhiệt", d.result)
        for now in (0, 0.7, 20, 60):
            for w, h in ((40, 5), (96, 24), (112, 34)):
                self.assertLessEqual(len(d.render(g, w, h, now)), h)
        self.assertEqual(g, before)
        frames = self.play(["k", "t", "k", "e", "\r", "\r", "\r", "\x1b"])
        self.assertIn("PHÒNG TẬP", frames[-2])
        self.assertEqual(g["kit"], before["kit"])

    def test_appearance_and_migration(self):
        g = self.g
        del g["appearance"]
        g["skins"] = [0, 1, 2]
        events.act(g, "wardrobe", 2, 0)
        g.pop("appearance")
        e.migrate(g)
        self.assertEqual(e.appearance(g, 0), 1)
        before = e.profile(g, 0)
        self.play(self.menu("wardrobe") + ["down", "x", "p", "right", "\x1b", "t", "right", "\r"])
        self.assertEqual(e.appearance(g, 0), 0)
        self.assertEqual(e.appearance(g, 1), 2)
        self.assertEqual(e.profile(g, 0), before)
        restored = json.loads(json.dumps(g))
        e.migrate(restored)
        self.assertEqual(e.appearance(restored, 0), 0)
        events.act(g, "wardrobe", 2, 0)
        self.assertEqual(e.appearance(g, 0), 1)

    def test_rare_card_and_fallback(self):
        for r in (4, 5):
            item = e.roll(10, 4, target=(0, 0))
            item[2] = r
            with patch.object(e, "open_boxes", return_value=[item]):
                frames = self.play(["i", "3", "\r"])
                self.assertIn(e.RARITY[r].upper(), frames[-2])
                self.assertIn("ĐÃ MỞ", frames[-1])
        frames = self.play(self.menu("pets") + ["p"], (40, 5))
        self.assertIn("Esc", frames[-1])

    def test_eight_mobs_two_rows(self):
        from afk_sh import bigscene

        g = self.g
        g.update(pet=0, team=[0, 1, 2], owned=[0, 1, 2], stage=6)
        g["pets"][0] = 1
        a = e.encounter(g)
        self.assertEqual(len(a["frames"][0].mobs), 8)
        f = a["frames"][0]
        for width in (100, 105, 106, 112):
            rows = bigscene.scene(g, a, f, [f], width)
            self.assertEqual(sum(row.count("━━━") >= 1 for row in rows), 2)
            self.assertTrue(all(len(row) < width for row in rows))

    def test_preview_all(self):
        g = self.g
        before = deepcopy(g)
        for h in range(len(e.HERO)):
            for j in range(len(kits.ids(h))):
                studio.Dialog("skill", h, j).render(g, 96, 24, 0.6)
            for j in range(len(events.every_skin(h)) + 1):
                d = studio.Dialog("skin", h, j)
                for w in (64, 96):
                    d.render(g, w, 24, 0.89)
        self.assertEqual(g, before)

    def test_still_and_quality(self):
        frames = self.play(["y", "k", "p", ""], args=["--effects", "normal", "--no-animation"])
        self.assertEqual(self.g["effects"], "ultra")
        self.assertEqual(frames[-1], frames[-2])
        self.assertFalse(colors.STILL)
        for level in ("low", "normal", "ultra"):
            self.play(["k", "t", "\r"], (100, 32), ["--effects", level])

    def test_welcome_and_reveal(self):
        g = self.g
        before = e.snapshot(g)
        g["stamp"] += 600
        e.chest(g["pending"], 5, 4, 2)
        g["_away"] = (e.away(before, g), before)
        frames = self.play(["i", "3", "e"])
        self.assertIn("Rương Thiên ×2", frames[0])
        self.assertIn("LC", frames[-1])
        for level in [0, 3, 4, 5]:
            self.assertEqual(studio.loot_card([[0, 0, level]], 0).rare, level >= 4)
        card = wheel.render(["Skin Siêu hiếm: Kim Long Hoàng Đế (Bram)"], 3, 0, 96, 24)
        self.assertTrue(any("╭" in row for row in card))

    def test_continue_after_second_floor_and_restore(self):
        g = self.g
        g.update(record=30, level=[10**6] * len(e.HERO), dungeon_best=[1, 0])
        frames = self.play(self.menu("dungeon") + ["a", "n", "n"], args=["--hide-battle"])
        self.assertIn("[N] Đi tiếp 3", frames[-3])
        self.assertIn("[A] Dừng", frames[-3])
        self.assertEqual(g["dungeon_best"], [4, 0])
        restored = json.loads(json.dumps(g))
        e.migrate(restored)
        self.assertEqual(progress.dungeon_cursor(restored), 4)
        restored["dungeon_tab"] = 1
        self.assertEqual(progress.dungeon_cursor(restored), 0)

    def test_auto_tower_keeps_stance_and_stops(self):
        self.g["level"] = [10**6] * len(e.HERO)
        with patch.object(progress, "act", wraps=progress.act) as act:
            frames = self.play(self.menu("tower") + ["down", "a", "n", "a"], args=["--hide-battle"])
        self.assertEqual(self.g["tower"], 2)
        self.assertEqual([c.args[2] for c in act.call_args_list], [1, 1])
        self.assertIn("[A] Tự đánh", frames[-1])

    def test_shards_and_stars(self):
        g = self.g
        g["omni"] = 99
        g["shards"][:2] = [10, 9]
        keys = ["h", "down", "s", "\r"]
        frames = self.play(keys)
        self.assertIn("Thiếu 1 mảnh riêng", frames[-1])
        self.assertEqual(g["stars"][:2], [0, 0])
        g["shards"][1] += 1
        self.play(keys + ["\r"])
        self.assertEqual(g["stars"][:2], [0, 1])
        self.assertEqual(g["shards"][:2], [10, 0])
        self.assertEqual(g["omni"], 99)

    def test_bag_scroll_keeps_selection(self):
        g = self.g
        g["bag"] = [e.roll(1, 0, target=(0, 1)) for _ in range(30)]
        for size in [(96, 24), (50, 8)]:
            frames = self.play(["i"] + ["down"] * 32 + ["\r", "\x1b"], size)
            self.assertIn("30/30", frames[-2])
            self.assertIn(" › ", frames[-1])

    def test_history_and_hidden_menu(self):
        for i in range(20):
            e.log(self.g, f"Sự kiện {i:02}")
        rows, _ = ui.menu(self.g, "l", 0, [])
        self.assertEqual(rows[:-1], [f"Sự kiện {i}" for i in range(19, 9, -1)])
        for w, h in [(40, 5), (80, 13), (96, 24), (120, 45)]:
            lines = ui.dashboard(self.g, w, h)
            at = next(i for i, line in enumerate(lines) if "ĐIỀU KHIỂN" in line or "[J]" in line)
            self.assertEqual(lines[at - 1], "")
            self.assertLessEqual(len(lines), h)

    def test_toggle_omni(self):
        from afk_sh import ascend

        g = self.g
        g.update(omni=10, gold=10**7, record=50, best=50)
        g["shards"][0] = 4
        g["breaks"][0], g["level"][0] = 4, 50
        ascend.add_seal(g, 0, 1, 8)
        g["marks"][ascend.element(0)] = 3
        frames = self.play(self.menu("ascend") + ["u"])
        self.assertIn("Vạn năng 10  [U] Tự bù TẮT", frames[-1])
        self.assertEqual(ascend.shards_of(g, 0), 4)
        before = deepcopy(g)
        self.assertIn("6 mảnh", ascend.advance(g, 0))
        self.assertEqual(g, before)
        self.play(self.menu("stars") + ["u"])
        self.assertEqual(ascend.shards_of(g, 0), 14)
        ascend.advance(g, 0)
        self.assertEqual((g["omni"], g["shards"][0]), (4, 0))

    def test_week_and_bonus_claims(self):
        from afk_sh import daily

        g = self.g
        g.update(weekly="world boss", coins=0, omni=0, books=0)
        dust = g["dust"]
        with patch.object(daily, "today", return_value="2026-12-19"):
            daily.record_task(g, "kills", 1999)
            self.assertEqual(daily.points(g), 20)
            progress.act(g, "tasks", 7, 0)
            self.assertEqual(g["books"], 0)
            for key, _, goal, _ in daily.WEEKLY[1:]:
                daily.record_task(g, key, goal)
            self.assertEqual(daily.points(g), 140)
            for j in range(7, 11):
                for _ in range(2):
                    progress.act(g, "tasks", j, 0)
            self.assertEqual((g["books"], g["omni"], g["coins"]), (3, 3, 1))
            self.assertEqual(g["chests"]["1:4"], 1)
        with patch.object(daily, "today", return_value="2026-12-20"):
            self.assertEqual(daily.points(g), 0)
            daily.record_task(g, "kills", 1)
            self.assertTrue(progress.ready(g, "weekly"))
            for j in range(7):
                for _ in range(2):
                    progress.act(g, "weekly", j, 0)
            self.assertEqual(g["dust"], dust + 1200)
            self.assertFalse(progress.ready(g, "weekly"))
        with patch.object(daily, "today", return_value="2026-12-21"):
            self.assertFalse(progress.ready(g, "weekly"))
            daily.record_task(g, "kills", 1)
            self.assertEqual(g["week_tasks"]["kills"], 1)
            self.assertEqual(g["weekly"], "world boss")

    def test_trail_selection_and_running_mission(self):
        from afk_sh import chibi

        g = self.g
        g.update(owned=[0, 1, 2, 3], team=[0, 1, 2], record=30, _still=True)
        for w, h in ((64, 16), (80, 24), (132, 40)):
            first = progress.panel(g, "trip", 0, 2, h, w)
            other = progress.panel(g, "trip", 0, 3, h, w)
            self.assertLessEqual(len(other), h)
            self.assertLess(max(map(len, other)), w)
            self.assertNotEqual([x.colors for x in first[1:-6]], [x.colors for x in other[1:-6]])
        progress.act(g, "trip", 2, 3)
        live = progress.panel(g, "trip", 0, 0, 28, 130)
        self.assertIn("Elin", live[0])
        self.assertEqual(live[1].colors, chibi.trail(3, None, 2, 0, 128, 20)[0].colors)
        g["mission"][1] = 0
        progress.act(g, "trip", 0, 0)
        self.assertEqual(g["week_tasks"]["trips"], 1)

    def test_daily_is_claimable_once_per_day(self):
        from afk_sh import daily

        g = self.g
        with patch.object(daily, "today", return_value="2026-12-19"):
            before = g["dust"]
            for i, (key, _, goal, _) in enumerate(daily.TASKS):
                daily.record_task(g, key, goal)
                self.assertTrue(list(daily.task_rows(g, "tasks"))[i][1])
                progress.act(g, "tasks", i, 0)
                progress.act(g, "tasks", i, 0)
                self.assertFalse(list(daily.task_rows(g, "tasks"))[i][1])
            self.assertEqual(g["dust"], before + 280)
        with patch.object(daily, "today", return_value="2026-12-20"):
            daily.record_task(g, "kills", 1)
            self.assertEqual(g["tasks"], dict(day="2026-12-20", kills=1, claimed=[]))

    def test_rare_base_stats(self):
        from afk_sh import config

        self.assertEqual([e.HERO[h] for h in events.RARE], ["Lyra", "Vex"])
        for h, hero in enumerate(config.heroes):
            for value, base in zip(e.BASE[h], hero["base"]):
                self.assertAlmostEqual(value, base * (1.1 if h in events.RARE else 1))

    def test_ranked_chests_preserve_rewards(self):
        import random

        g = self.g
        e.chest(g, 20, 1, 50)
        g.update(filter=3, recycle=True)
        g["level"][0] = 50
        other = deepcopy(g)
        rng = random.getstate()
        try:
            random.seed(232)
            expected = e.open_boxes(g, 50)
            expected.sort(key=lambda i: ui.rank(g, i))
            random.seed(232)
            actual = e.open_boxes(other, 50, ranked=True)
        finally:
            random.setstate(rng)
        self.assertEqual(g, other)
        self.assertEqual(expected, actual)
