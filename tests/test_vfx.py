import unittest

from afk_sh import bigscene, config, kits, vfx


class Effects(unittest.TestCase):
    def test_every_active_skill_has_its_own_recipe(self):
        names = [kits.skill(h, f"a{n}")["name"] for h in range(len(config.heroes)) for n in range(6)]
        self.assertEqual([n for n in names if n not in vfx.SKILLS], [])
        recipes = [repr(vfx.SKILLS[n]) for n in names]
        self.assertEqual(len(set(recipes)), len(recipes))  # no two skills look the same

    def test_every_recipe_draws(self):
        everything = [
            *vfx.SKILLS.values(),
            *vfx.BASIC,
            *vfx.BEAST,
            *vfx.BOSS.values(),
            *vfx.FOES.values(),
        ]
        for steps in everything:
            for p in (0.0, 0.2, 0.45, 0.7, 0.95):
                st = bigscene.Stage(120)
                ctx = vfx.Ctx(st, p, (9, 5), [(70, 6), (86, 6)], [(9, 5), (25, 5), (41, 5)], (55, 118), 3)
                for name, params in steps:
                    vfx.P[name](ctx, **params)
                self.assertEqual(len(st.lines()), bigscene.ROWS)


class GearLevel(unittest.TestCase):
    def test_item_level_follows_breakthrough_pace(self):
        from afk_sh import engine as e

        tiers = [e.need_level(s) for s in range(1, 101)]
        self.assertEqual(sorted(set(tiers)), [0, 10, 25, 50, 75, 100, 125, 150, 175])
        self.assertEqual(e.need_level(1), 0)
        self.assertEqual(e.need_level(6), 10)
        self.assertEqual(e.need_level(30), 50)  # a stage-30 hero is about Lv60
        self.assertEqual(e.need_level(150), 225)
        self.assertEqual(e.roll(25, 2, target=(0, 0))[4], 25)


class GallerySkills(unittest.TestCase):
    def test_gallery_shows_skill_effects(self):
        import re

        from afk_sh import gallery

        text = re.sub(r"\x1b\[[0-9;]*m", "", "\n".join(gallery.render(130)))
        self.assertIn("HIỆU ỨNG CHIÊU", text)
        self.assertIn("Sora · Thiên thạch", text)


if __name__ == "__main__":
    unittest.main()
