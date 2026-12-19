import unittest
from concurrent.futures import Future
from unittest.mock import Mock

from afk_sh import battle_view, dots, foes, showcase, studio
from afk_sh import engine as e


class ArenaArt(unittest.TestCase):
    def test_stream_drops_stale_frame_after_menu(self):
        canvas = dots.Canvas()
        canvas.proc = Mock()
        canvas.reader = Mock()
        first, second, third = Future(), Future(), Future()
        canvas.reader.submit.side_effect = [first, second, third]
        pos = (1, 2, 80, 14)
        self.assertIsNone(canvas.stream({}, pos))
        self.assertIsNone(canvas.stream({}, pos))
        self.assertEqual(canvas.proc.stdin.write.call_count, 1)
        canvas.clear()
        first.set_result(b"iVBORold\n")
        self.assertIsNone(canvas.stream({}, pos))
        second.set_result(b"iVBORnew\n")
        self.assertIn("iVBORnew", canvas.stream({}, pos))

    def test_tmux_wraps_whole_frame_once(self):
        canvas = dots.Canvas()
        canvas.pane = "%1"
        output = canvas.transfer("x" * 9000, (1, 2, 80, 14))
        self.assertEqual(output.count("\x1bPtmux;"), 1)
        self.assertEqual(output.count("m=1;"), 2)
        self.assertEqual(output.count("m=0;"), 1)
        self.assertLess(output.index("m=0;"), output.index("a=p,"))

    def test_demo_tracks(self):
        for i in range(16):
            h = (i + 4) % 10
            for n, actor, target in [(16, 0, 3), (40, 3, 0)]:
                scene = dots.shot(h, i, n)
                self.assertEqual(scene["heroes"][0], h)
                self.assertEqual(scene["kind"], i)
                self.assertEqual(scene["hits"][0][:2], (0, target))
                self.assertEqual(scene["actions"][0]["actor"], actor)
                self.assertEqual(scene["actions"][0]["age"], 0)
                self.assertTrue(scene["actions"][0]["skill"])

    def test_campaign_is_tied_to_events(self):
        g = e.new()
        g.update(stage=6, elapsed=0, _hd=True)
        a = e.encounter(g)
        for f in a["frames"][1:16]:
            g["elapsed"] = f.at
            s = dots.snapshot(g, *battle_view.state(g))
            for j, amount, mark in f.hits:
                self.assertIn((0, j, amount, f.actor, mark == "!"), s["hits"])
            self.assertEqual(len(s["mobs"]), 8)
            self.assertEqual(s["heroes"], [0, 1, -1])
            self.assertEqual(len(s["mana"]), 3)

    def test_boss_and_stage_anchor(self):
        g = e.new()
        g.update(_hd=True, boss=True)
        for k, key in enumerate(foes.FOES):
            g["_foe"] = key
            lines = battle_view.combat(g, 182, 48)
            self.assertEqual(lines[1].dots_state["kind"], 10 + k)
            self.assertEqual(sum(getattr(line, "dots_area", False) for line in lines), 26)
            self.assertEqual(lines[1].dots_state["name"], foes.FOES[key]["name"])

    def test_bram_wardrobe(self):
        g = dict(e.new(), _hd=True, _preview_form=4)
        for width, height in [(80, 24), (162, 42), (180, 48)]:
            for choice, skin in enumerate([None, 0, 1]):
                lines = showcase.wardrobe(g, 0, choice, width, height)
                state = lines[1].dots_state
                self.assertEqual(state["bramSkin"], skin)
                self.assertEqual(state["rank"], 4)
                self.assertLess(state["wardrobeLeft"], width)
                self.assertLessEqual(len(lines), height)
                trial = studio.preview(g, 0, skin, .4, width, True)[0].dots_state
                self.assertEqual(trial["bramSkin"], skin)
                self.assertEqual(trial["ranks"][0], 4)
        for hero in range(len(e.HERO)):
            state = showcase.wardrobe(g, hero, 0, 180, 48)[1].dots_state
            self.assertEqual(state["portrait"]["hero"], hero)

    def test_bram_equipped_visual(self):
        g = dict(e.new(), _hd=True, appearance={"0": 1}, uniform={"0": 2})
        state = dots.snapshot(g, *battle_view.state(g))
        self.assertEqual((state["bramSkin"], state["uniform"]), (1, 2))
