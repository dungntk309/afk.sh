import unittest

from afk_sh import config, showcase
from afk_sh import engine as e
from afk_sh import progress as pg


class Showcase(unittest.TestCase):
    def check(self, rows):
        self.assertEqual(len(rows), showcase.H)
        for text, tints in rows:
            self.assertEqual(len(text), showcase.W)
            self.assertEqual(len(tints), showcase.W)

    def test_every_hero_skin_and_pet_fits_the_stage(self):
        for t in (0.0, 0.4, 1.1, 2.7, 3.39):
            for h in range(len(config.heroes)):
                self.check(showcase.hero(h, None, t))
            for k, skin in enumerate(config.cosmetics["skins"]):
                h = [x["name"] for x in config.heroes].index(skin["hero"])
                self.check(showcase.hero(h, k, t, skin["rarity"]))
            for k in range(len(e.PETS)):
                for evolved in (False, True):
                    self.check(showcase.pet(k, evolved, t))
                self.check(showcase.pet(k, False, t, owned=False))

    def test_portraits_animate(self):
        self.assertNotEqual(showcase.hero(0, 1, 0.1, 2), showcase.hero(0, 1, 0.9, 2))
        self.assertNotEqual(showcase.pet(0, True, 0.1), showcase.pet(0, True, 0.5))

    def test_pages_use_the_showcase_when_there_is_room(self):
        g = e.new()
        g["pets"][1] = 12
        for m in ("wardrobe", "pets"):
            for j in range(4):
                lines = pg.panel(g, m, j, 0, 24, 96)
                self.assertLessEqual(len(lines), 24)
                self.assertTrue(any("╭─" in line for line in lines), m)
                self.assertTrue(all(len(line) < 96 for line in lines))
            small = pg.panel(g, m, 0, 0, 16, 60)
            self.assertFalse(any("╭─" in line for line in small))




class Shine(unittest.TestCase):
    def test_legendary_and_mythic_labels_move(self):
        from afk_sh import colors

        colors.LIVE[0] = False
        self.assertEqual(colors.shine(2, 0, 5, 0.0), colors.RARITY[2])
        self.assertFalse(colors.LIVE[0])
        a = [colors.shine(4, i, 11, 0.0) for i in range(11)]
        b = [colors.shine(4, i, 11, 0.5) for i in range(11)]
        self.assertNotEqual(a, b)
        self.assertNotEqual(colors.shine(5, 0, 10, 0.0), colors.shine(5, 0, 10, 0.5))
        self.assertTrue(colors.LIVE[0])




class Cleanup(unittest.TestCase):
    def test_home_shows_wallet_after_claim(self):
        from afk_sh import ui

        g = e.new()
        g["pending"]["gold"] = 12345
        g["pending"]["xp"] = 678
        e.claim(g)
        text = "\n".join(ui.dashboard(g, 96, 24))
        self.assertIn("Đang có", text)
        self.assertIn("12.5k", text)

    def test_smithing_is_gone_and_salvage_lives_in_kho(self):
        g = e.new()
        self.assertNotIn("smith", pg.MENU)
        self.assertNotIn("filter", pg.MENU)
        self.assertTrue(g["recycle"])
        self.assertEqual(pg.destination(g, "album", 0, 0)[0], "i")




class Gallery(unittest.TestCase):
    def test_gallery_lists_bosses_skins_and_pets(self):
        import re

        from afk_sh import gallery

        text = re.sub(r"\x1b\[[0-9;]*m", "", "\n".join(gallery.render(110)))
        for word in ("Chúa Tể Rồng", "Kim Long Hoàng Đế", "Hắc Long Đế Quân", "Hỏa Hồ", "Huyết Nguyệt"):
            self.assertIn(word, text)
        self.assertTrue(all(len(line) <= 110 for line in text.split("\n")))




class GalleryHtml(unittest.TestCase):
    def test_html_keeps_colours(self):
        from afk_sh import gallery

        page = gallery.html(gallery.render(130))
        self.assertIn("<pre class=\"f\">", page)
        self.assertIn("color:#", page)
        self.assertNotIn("\x1b", page)
        self.assertEqual(gallery.xterm(196), "ff0000")
        self.assertEqual(gallery.xterm(244), "808080")


if __name__ == "__main__":
    unittest.main()
