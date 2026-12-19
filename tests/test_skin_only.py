"""Changing gear must never change a rendered hero's appearance."""
import unittest

from afk_sh import chibi, engine, events, pixel, showcase


class SkinOnly(unittest.TestCase):
    def test_all_heroes_and_skins(self):
        for h, name in enumerate(engine.HERO):
            skins = [None] + [s["id"] for s in events.SKINS if s["hero"] == name]
            for skin in skins:
                with self.subTest(hero=name, skin=skin):
                    original = showcase.hero(h, skin, 0.42)
                    pixels = pixel.portrait(h, 0, 24, 24, skin, 0, (None,) * 4, 1, 0)
                    face = chibi.hero(h, skin, 0.42)
                    for rank in range(6):
                        gear = dict.fromkeys(("weapon", "armor", "helm", "off"), rank)
                        self.assertEqual(original, showcase.hero(h, skin, 0.42, gear=gear))
                        self.assertEqual(pixels, pixel.portrait(h, 0, 24, 24, skin, 0, (rank,) * 4, 1, 0))
                        self.assertEqual(face, chibi.hero(h, skin, 0.42, gear=(rank * 3,) * 4))
