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


if __name__ == "__main__":
    unittest.main()
