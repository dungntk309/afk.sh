import json
import random
import unittest

from afk_sh import arena, events, panels, progress
from afk_sh import engine as e


class Events(unittest.TestCase):
    def test_start_roster_and_empty_slot(self):
        g = e.new()
        self.assertEqual(e.owned(g), [0, 1])
        self.assertEqual(g["team"], [0, 1, e.EMPTY])
        a = e.encounter(g)
        self.assertTrue(e.is_blank(a["team"][2]))
        self.assertFalse(any(f.actor == 2 for f in a["frames"]))
        e.advance(g, 600)
        self.assertGreater(g["kills"], 0)

    def test_quests_unlock_in_order(self):
        g = e.new()
        self.assertEqual(events.quest(g)[0], e.HERO.index("Sora"))
        self.assertIn("Chưa xong", events.finish_quest(g))
        g["tally"]["kills"] += 300
        self.assertIn("Sora", events.finish_quest(g))
        self.assertIn(e.HERO.index("Sora"), g["owned"])
        self.assertEqual(g["team"], [0, 1, e.HERO.index("Sora")])
        self.assertEqual(events.quest(g)[:2], (e.HERO.index("Elin"), "Thắng 3 boss"))
        self.assertEqual(events.quest(g)[2], 0)

    def test_coins_are_rare_and_deterministic(self):
        g = e.new()
        g["seed"] = 7
        e.coins(g, 200000)
        self.assertTrue(5 <= g["pending"]["coins"] <= 40)
        h = e.new()
        h["seed"] = 7
        e.coins(h, 200000)
        self.assertEqual(g["pending"], h["pending"])
        e.claim(g)
        self.assertEqual(g["coins"], h["pending"]["coins"])

    def test_wheel_pity_and_prizes(self):
        g = e.new()
        g.update(coins=60, best=30)
        rng = random.Random(1)
        for _ in range(60):
            events.spin(g, rng)
        self.assertTrue(any(h in g["owned"] for h in events.RARE))
        self.assertEqual(g["coins"], 0)
        self.assertIn("Cần Xu", events.spins(g, 1))

    def test_skin_and_title_add_stats(self):
        g = e.new()
        base = e.profile(g, 0).hp
        skin = next(s for s in events.SKINS if s["hero"] == "Bram" and s["stat"] == "life")
        g["skins"].append(skin["id"])
        events.act(g, "wardrobe", 1, 0)
        self.assertEqual(g["skin"][0], skin["id"])
        self.assertGreater(e.profile(g, 0).hp, base)
        g["title"] = "Thiên mệnh"
        self.assertGreater(e.profile(g, 0).hp, e.profile(dict(g, title=""), 0).hp)

    def test_v5_save_locks_heroes_but_keeps_progress(self):
        g = e.new()
        old = json.loads(json.dumps(g))
        for k in ("owned", "quest", "tally", "coins", "pity", "spins", "skins", "skin", "titles"):
            del old[k]
        old.update(version=5, team=[2, 0, 1], modheroes=e.HERO[:8])
        old.update(paths=[0] * 10, skills=[[0, 0] for _ in range(10)])
        for k in ("level", "personal", "peak", "paths", "gear", "skills"):
            old[k] = old[k][:8]
        old["level"][2] = 40
        e.migrate(old)
        self.assertEqual(old["version"], 8)
        self.assertEqual(old["team"], [e.EMPTY, 0, 1])
        self.assertEqual(old["level"][2], 40)
        self.assertEqual(len(old["level"]), len(e.HERO))

    def test_card_lists_spare_gear(self):
        g = e.new()
        g["bag"].append(e.roll(1, 4, target=(0, 0), rng=random.Random(3)))
        lines = panels.card(g, 0, 96, 24)
        self.assertTrue(any("ĐỒ DƯ · 1 món" in v for v in lines))
        self.assertLessEqual(len(lines), 24)

    def test_shards_stars_and_duplicates(self):
        g = e.new()
        for h in events.RARE:
            events.unlock(g, h)
        g.update(coins=1, pity=events.PITY)
        self.assertIn("mảnh", events.spin(g, random.Random(2)))
        h = next(h for h in events.RARE if g["shards"][h])
        self.assertEqual(g["shards"][h], events.SHARDS)
        before = e.profile(g, h).atk
        self.assertIn("1★", events.star_up(g, h))
        self.assertGreater(e.profile(g, h).atk, before)
        self.assertIn("Cần", events.star_up(g, h))

    def test_shop_and_week(self):
        label, featured, weekly = events.week()
        self.assertEqual(len(featured), 3)
        self.assertIn(weekly, events.TITLES)
        g = e.new()
        goods = events.shop(g)
        self.assertTrue(
            all(
                s[2][0] != "skin" or events.SKINS[s[2][1]]["hero"] in ("Bram", "Iris")
                for s in goods
            )
        )
        self.assertIn("Cần", events.buy(g, 0, 0))
        g["coins"] = 20
        self.assertIn("Đã mua", events.buy(g, 0, 0))
        self.assertLess(g["coins"], 20)

    def test_feats_give_title_and_frame(self):
        g = e.new()
        self.assertIn("Chưa xong", events.feat(g, 5))
        g["tally"]["bosses"] = 100
        self.assertIn("Diệt boss", events.feat(g, 5))
        self.assertEqual(g["frame"], "Diệt boss")
        self.assertEqual(events.framed(g, "Bram"), "⟦Bram⟧")
        self.assertIn("Bỏ khung", events.feat(g, 5))

    def test_weekend_doubles_coin_chance(self):
        import datetime

        sat = datetime.datetime(2026, 12, 19, 12).timestamp()
        mon = datetime.datetime(2026, 12, 21, 12).timestamp()
        found = []
        for when in (mon, sat):
            g = e.new()
            g.update(seed=11, _when=when)
            e.coins(g, 400000)
            found.append(g["pending"]["coins"])
        self.assertGreater(found[1], found[0] * 1.5)

    def test_slot_bar(self):
        g = e.new()
        bar = panels.slot_bar(g, 0, 1, 96)
        self.assertEqual(len(bar), 6)
        self.assertIn("┏", bar[0])
        self.assertIn("Dây chuyền", bar[3])
        self.assertIn("VK phụ", bar[0])
        self.assertLessEqual(max(len(r) for r in bar), 96)
        self.assertEqual(panels.slot_at(96, 3, 1), 0)
        self.assertEqual(panels.slot_at(96, 25, 1), 7)
        self.assertEqual(panels.slot_at(96, 25, 4), 6)
        self.assertIsNone(panels.slot_at(96, 30, 6))

    def test_eight_slots_and_more_lines(self):
        import random

        from afk_sh import loot

        rng = random.Random(4)
        slots = {e.roll(60, 3, [0], rng=rng)[1] for _ in range(300)}
        self.assertEqual(slots, set(range(len(e.SLOT))))
        g = e.new()
        before = e.profile(g, 0)
        g["gear"][0][5] = loot.enrich([0, 5, 3, 10, 1], rng)
        g["gear"][0][9] = loot.enrich([0, 9, 3, 5, 1], rng)
        after = e.profile(g, 0)
        self.assertGreater(after.speed, before.speed)
        self.assertGreater(after.crit, before.crit)
        self.assertEqual(len(g["gear"][0][5][5]), 5)
        old = [0, 0, 3, 50, 10, {"force": 5}, ""]
        loot.top_up(old)
        self.assertEqual(len(old[5]), 5)
        kinds = {e.main_kind(e.roll(60, 3, [0], target=(0, 4), rng=rng)) for _ in range(80)}
        self.assertEqual(kinds, set(e.POOL[4]))

    def test_wheel_pets(self):
        g = e.new()
        for k in e.PET_WHEEL:
            self.assertIn("Vòng quay", progress.act(g, "pets", k, 0))
        rng = random.Random(1)
        while not any(g["pets"][k] for k in e.PET_WHEEL):
            g["coins"] = 1
            events.spin(g, rng)
        k = next((k for k in e.PET_WHEEL if g["pets"][k] and k != 8), None)
        if k is None:
            return
        before = e.profile(g, 0)
        progress.act(g, "pets", k, 0)
        self.assertEqual(g["pet"], k)
        self.assertNotEqual(e.profile(g, 0), before)

    def test_boss_needs_key(self):
        g = e.new()
        self.assertIn("Cần", e.challenge(g))
        self.assertFalse(g["boss"])
        g["keys"][str(g["frontier"])] = 1
        self.assertIn("Đấu Sói Non", e.challenge(g))
        self.assertTrue(g["boss"])
        self.assertEqual(e.keys(g), 1)  # kept until the boss falls
        g["level"] = [100000] * len(e.HERO)
        e.advance(g, 120)
        self.assertGreaterEqual(g["best"], 1)
        self.assertEqual(e.keys(g, 1), 0)

    def test_losing_boss_keeps_key(self):
        g = e.new()
        g.update(frontier=60, best=59, keys={"60": 1})
        e.challenge(g)
        e.advance(g, 120)
        self.assertTrue(g["gate"])
        self.assertEqual(e.keys(g, 60), 1)

    def test_stage_pin(self):
        g = e.new()
        g.update(frontier=8, best=7, keys={"8": 1})
        g["pin"] = 3
        e.reset(g)
        self.assertEqual(g["stage"], 3)
        g["pin"] = None
        e.reset(g)
        self.assertEqual(g["stage"], e.best_stage(g))

    def test_pets_collection(self):
        g = e.new()
        base = e.profile(g, 0).atk
        gold = e.reward(g, 5)[0]
        g["pets"][0] = 5
        g["pets"][6] = 5
        self.assertGreater(e.profile(g, 0).atk, base)  # owned, not even selected
        self.assertGreater(e.reward(g, 5)[0], gold)
        g["pet"] = 0
        self.assertGreater(e.profile(g, 0).atk, round(base * 1.15))

    def test_keys_drop_on_boss_stage(self):
        g = e.new()
        g.update(seed=5)
        for _ in range(40):
            e.find_keys(g, 1000, g["frontier"])
            g["kills"] += 1000
        # one key at most, then 1500 kills before the next can drop
        self.assertTrue(5 <= e.keys(g) <= 40 * 1000 // e.key_gap(g["frontier"]) + 1)
        g["key_gap"] = 0
        e.find_keys(g, 100000, 4)
        self.assertEqual(e.keys(g, 1), e.keys(g, g["frontier"]))  # stage 1 count unchanged
        self.assertGreater(e.keys(g, 4), 0)  # each stage drops its own key

    def test_replay_old_boss_with_its_key(self):
        g = e.new()
        g.update(frontier=6, best=5, keys={"3": 1}, auto=False)
        g["level"] = [100000] * len(e.HERO)
        self.assertIn("Cần", e.challenge(g, 4))
        self.assertIn("Đánh lại", e.challenge(g, 3))
        e.advance(g, 60)
        self.assertEqual((g["best"], g["frontier"]), (5, 6))
        self.assertEqual(e.keys(g, 3), 0)

    def test_kho_lists_unworn_gear(self):
        g = e.new()
        g["bag"] = [e.roll(5, 1, [0, 1]) for _ in range(30)]
        g["coins"] = 4
        g["keys"] = {"2": 1}
        lines = [str(v) for v in panels.chests(g, 100, 30, 3)]
        self.assertIn("Xu Thiên 4", lines[0])
        self.assertTrue(any("⚷ Ải 2 Sói Gai ×1 · boss mới" in v for v in lines))
        self.assertTrue(any("30 món" in v for v in lines))
        self.assertTrue(any(v.startswith(" › ") for v in lines))
        self.assertLessEqual(len(lines), 30)

    def test_fuse_keys(self):
        g = e.new()
        g.update(frontier=20, best=19, keys={"3": 2, "7": 1})
        self.assertIn("Cần 3", e.fuse_keys({**g, "keys": {"3": 2}}))
        self.assertIn("ải 20", e.fuse_keys(g))
        self.assertEqual(g["keys"], {"20": 1})

    def test_boss_traits_change_fights(self):
        from afk_sh import arena

        team = tuple(e.profile(e.new(), h) for h in (0, 1)) + (e.blank(),)
        plain = arena.fight(team, 11, True, 0)
        tough = arena.fight(team, 17, True, 0)  # Cổ đại
        self.assertEqual(len(arena.TRAITS), 10)
        self.assertNotEqual(plain["enemy"], 0)
        self.assertIn("Cổ đại", e.boss_trait(17))
        self.assertGreater(tough["enemy"], 0)

    def test_engrave_keeps_one_line(self):
        from afk_sh import forge

        g = e.new()
        g["dust"] = 100
        item = e.roll(30, 3, [0], target=(0, 0))
        first = list(item[5])[0]
        value = item[5][first]
        n = len(item[5])
        self.assertIn("Cần 1 Đá khóa", forge.apply(g, item, 4 + n))
        g["stones"] = [1, 1, 1, 1]
        msg = forge.apply(g, item, 4 + n)
        self.assertIn("Khắc", msg)
        self.assertEqual(item[5][first], value)
        self.assertEqual(len(item[5]), n)
        self.assertEqual(g["stones"], [1, 0, 1, 1])
        # reroll uses a stone first, then dust
        forge.apply(g, item, 4)
        self.assertEqual(g["stones"][0], 0)
        forge.apply(g, item, 4)
        self.assertEqual(g["dust"], 100 - forge.REROLL_DUST)
        # refine raises one line
        second = list(item[5])[1]
        before = item[5][second]
        forge.apply(g, item, 4 + 2 * n + 1)
        self.assertGreater(item[5][second], before)

    def test_ascend_with_pity(self):
        import random

        from afk_sh import forge

        g = e.new()
        item = e.roll(60, 2, [0], target=(0, 0))
        item[2] = 3
        lines = len(item[5])
        self.assertIn("Cần 1", forge.apply(g, item, 3))
        g["stones"] = [0, 0, 50, 0]
        rng = random.Random(3)
        while item[2] == 3:
            msg = forge.ascend(g, item, rng)
        self.assertIn("thành công", msg)
        self.assertEqual(len(item[5]), lines + 1)
        self.assertEqual(forge.meta(item).get("pity"), 0)
        self.assertTrue(item[6])  # Huyền thoại gets a passive

    def test_stones_drop_by_stage(self):
        self.assertEqual(e.stone_odds(10)[1:], [0, 0, 0])
        self.assertGreater(e.stone_odds(80)[2], 0)
        g = e.new()
        g["seed"] = 1
        for n in range(3000):
            g["count"] = n
            e.find_stones(g, 80)
        self.assertGreater(g["stones"][0], g["stones"][1])
        self.assertGreater(g["stones"][2], 0)
        e.find_stones(g, 90, boss=True)
        self.assertGreaterEqual(g["stones"][3], 1)

    def test_v7_save_with_six_pets_loads(self):
        g = e.new()
        g["pets"] = g["pets"][:6]
        g["pet"] = 2
        e.migrate(g)
        self.assertEqual(len(g["pets"]), len(e.PETS))
        e.reward(g, 5)

    def test_skills_mastery_album(self):
        from afk_sh import kits, talents

        g = e.new()
        self.assertEqual(kits.level(g, 0, "a0"), 1)  # starting skill
        g["level"][0] = 60
        base = e.profile(g, 0)
        g["kit_auto"] = False
        self.assertIn("Lv1", kits.learn(g, 0, "p1"))  # Bền bỉ, passive HP
        self.assertGreater(e.profile(g, 0).hp, base.hp)
        self.assertIn("sách", kits.learn(g, 0, "a0"))  # actives need books past Lv1
        g.update(books=5, gold=10**6, dust=1000)
        self.assertIn("Lv2", kits.learn(g, 0, "a0"))
        self.assertGreater(e.profile(g, 0).acts[0][2], base.acts[0][2])
        self.assertIn("Đột phá 1", talents.breakthrough(g, 0))
        g["mastery"][0] = 40 * 100
        self.assertEqual(talents.mastery_level(g["mastery"][0]), 10)
        self.assertGreater(e.profile(g, 0).crit, base.crit)
        g["album"] = list(range(60))
        self.assertEqual(talents.album_bonus(g)["force"], 8)

    def test_skill_slots_mix_and_upgrades(self):
        from afk_sh import kits

        g = e.new()
        g["level"][2] = 100
        g["owned"].append(2)
        g.update(books=500, kit_auto=False)
        for sid in ("a1", "a2", "a4"):
            kits.learn(g, 2, sid)
        self.assertEqual(kits.state(g, 2)["act"], ["a1", "a2", "a4"])  # 3 slots at Lv100
        kits.learn(g, 2, "a3")  # a5 opens at Lv150 now
        self.assertIn("Đủ 3 ô", kits.place(g, 2, "a3"))
        kits.place(g, 2, "a1")
        self.assertIn("Lắp", kits.place(g, 2, "a3"))
        while kits.level(g, 2, "a2") < 5:
            kits.learn(g, 2, "a2")
        before = kits.active(g, 2, "a2")
        self.assertIn("Nhanh tay", kits.choose(g, 2, "a2", 0, 1))
        self.assertLess(kits.active(g, 2, "a2")[1], before[1])
        self.assertIn("ngọc", kits.choose(g, 2, "a2", 0, 0))
        g["prisms"] = 1
        self.assertIn("Sắc bén", kits.choose(g, 2, "a2", 0, 0))
        self.assertIn("Mở ở Lv10", kits.choose(g, 2, "a2", 1, 0))
        u = e.profile(g, 2)
        self.assertEqual([a[0] for a in u.acts], ["Băng ngục", "Thiên thạch", "Sét lan"])
        self.assertTrue(arena.fight((u, e.blank(), e.blank()), 5, False, 0)["win"])

    def test_v7_save_converts_to_skill_sets(self):
        g = e.new()
        g.update(version=7, skill_lv=[[4, 2] for _ in e.HERO], skills=[[3, 2] for _ in e.HERO])
        g["talents"] = [[0] * 15 for _ in e.HERO]
        g["paths"] = [1] * len(e.HERO)
        g["level"][0] = 40
        del g["kit"]
        e.migrate(g)
        self.assertEqual(g["version"], 8)
        self.assertNotIn("talents", g)
        from afk_sh import kits

        self.assertEqual(kits.level(g, 0, "a0"), 4)
        self.assertEqual(kits.free(g, 0), 0)  # auto-spent on passives
        self.assertTrue(kits.state(g, 0)["pas"])

    def test_build_restores_gear(self):
        from afk_sh import endgame

        g = e.new()
        item = e.roll(1, 4, target=(0, 0), rng=random.Random(5))
        other = e.roll(1, 4, target=(0, 0), rng=random.Random(6))
        g["gear"][0][0] = item
        g["bag"] = [other]
        endgame.act(g, "sets", 4, 0)  # save to Farm
        g["gear"][0][0], g["bag"] = other, [item]
        msg = endgame.act(g, "sets", 0, 0)
        self.assertIn("đổi 1 món", msg)
        self.assertIs(g["gear"][0][0], item)

    def test_fuse_three_items(self):
        g = e.new()
        g["seed"] = 3
        item = e.roll(20, 0, target=(0, 0), rng=random.Random(1))
        item[2] = 1
        g["bag"] = [json.loads(json.dumps(item)) for _ in range(3)]
        msg = e.fuse_items(g, 0)
        self.assertIn("Ghép 3", msg)
        self.assertEqual(len(g["bag"]), 1)
        self.assertEqual(g["bag"][0][2], 2)

    def test_daily_chest_and_legend(self):
        from afk_sh import daily, forge, loot

        g = e.new()
        g["record"] = 20
        rng = random.Random(4)
        prizes = [daily.prize(g, rng) for _ in range(300)]
        self.assertTrue(any("sách" in p for p in prizes))
        self.assertTrue(any("điểm kỹ năng" in p for p in prizes))
        item = daily.legendary(g, 0, random.Random(1))
        self.assertGreaterEqual(item[2], 4)
        self.assertTrue(forge.protected(item))
        g["gear"][0][item[1]] = item
        key = loot.LEGEND[forge.meta(item)["legend"]][2]
        self.assertIn(key, dict(e.profile(g, 0).spec))
