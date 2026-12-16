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
