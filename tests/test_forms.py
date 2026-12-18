import io
import json
import unittest
from copy import deepcopy
from unittest.mock import patch

from afk_sh import (
    ascend,
    battle_view,
    cli,
    colors,
    events,
    forms,
    gallery,
    pixel,
    progress,
    showcase,
    studio,
    ui,
)
from afk_sh import engine as e


class Forms(unittest.TestCase):
    def setUp(self):
        self.g = e.new()
        self.g.update(record=10, tutorial=7)

    def play(self, page, keys):
        options = cli.parse([])
        frames = []

        def capture(lines, options, w):
            frames.append("\n".join(lines))
            return list(lines)

        with (
            patch.object(
                ui,
                "key",
                side_effect=["m"]
                + ["down"] * progress.menu_of(self.g).index(page)
                + ["\r"]
                + keys
                + ["q"],
            ),
            patch.object(ui, "style", capture),
            patch.object(ui.sys, "stdout", io.StringIO()),
            patch.object(ui.shutil, "get_terminal_size", return_value=(96, 24)),
            patch.object(e, "save"),
            patch.object(e, "sync"),
        ):
            ui.loop(self.g, options)
        return frames

    def test_gates_and_rebirth(self):
        g = self.g
        for idx, lv in enumerate(forms.LEVELS[1:], 1):
            g["level"][0] = lv
            g["breaks"][0] = lv // 10 - 1
            self.assertEqual(forms.current(g, 0), idx - 1)
            if idx < 4:
                g["breaks"][0] += 1
                self.assertEqual(forms.current(g, 0), idx)
        self.assertIn("Thiếu", ascend.advance(g, 0))
        self.assertEqual(forms.current(g, 0), 3)
        g.update(unlocked=1, gold=10**8, omni=50)
        ascend.add_seal(g, 3, 1, 10)
        ascend.add_gems(g, 1, 20)
        g["marks"][ascend.element(0)] = 12
        frames = self.play("ascend", ["\r", "\x1b"])
        self.assertIn("HÓA THẦN · Tinh Quân Bắc Đẩu", frames[-2])
        self.assertEqual(forms.current(g, 0), 4)
        self.assertEqual(g["reborn"][0], 1)
        self.assertIn(forms.SIGILS[0], battle_view.look(g, 0)[0][0])

    def test_pins_persist_and_preview_is_free(self):
        g = self.g
        g["breaks"][0] = 5
        before = e.profile(g, 0)
        frames = self.play("wardrobe", ["[", "g", "[", "[", "p", "\x1b", "g"])
        self.assertIn("Vệ binh", frames[-1])
        self.assertIn("Tinh Quân Bắc Đẩu", "\n".join(frames))
        self.assertEqual(e.profile(g, 0), before)
        self.assertEqual(forms.current(g, 0), 0)
        restored = json.loads(json.dumps(g))
        e.migrate(restored)
        self.assertEqual(forms.current(restored, 0), 0)
        forms.pin(restored, 0, 0)
        self.assertEqual(forms.current(restored, 0), 1)
        before = deepcopy(restored)
        forms.pin(restored, 0, 4)
        self.assertEqual(restored, before)

    def test_every_size_and_skin(self):
        for width, height in ((16, 18), (24, 24), (48, 72), (96, 144)):
            poses = set()
            for h in range(10):
                for n in range(5):
                    grid = pixel.sprite(h, n, width, height, None, 0, (None,) * 4, 0, 0)
                    self.assertEqual(len(grid), height)
                    self.assertTrue(all(len(row) == width for row in grid))
                    poses.add(tuple(map(tuple, grid)))
            self.assertEqual(len(poses), 50)
        for h in range(10):
            for s in events.every_skin(h):
                for n in range(5):
                    rows = pixel.rows(self.g, h, n, s["id"], 0.44, (16, 18), cast=2)
                    self.assertEqual(len(rows), 9)
                    self.assertTrue(all(len(text) == len(tints) == 16 for text, tints in rows))

    def test_adjacent_forms_have_distinct_silhouettes(self):
        for h in range(len(forms.NAMES)):
            heads = {battle_view.look(dict(self.g, _preview_form=n), h)[0][0] for n in range(5)}
            self.assertEqual(len(heads), 5)
            for width, height in ((16, 18), (24, 24), (48, 72), (96, 144)):
                previous = set()
                for n in range(5):
                    grid = pixel.sprite(h, n, width, height, None, 0, (None,) * 4, 0, 0)
                    mask = {
                        (x, y)
                        for y, row in enumerate(grid)
                        for x, v in enumerate(row)
                        if v is not None
                    }
                    if previous:
                        # Compare occupied pixels only. A palette swap must never pass.
                        self.assertGreater(
                            len(previous ^ mask) / len(previous | mask), 0.15, (h, n, width)
                        )
                    previous = mask

    def test_articulated_motion(self):
        for h in range(10):
            poses = [pixel.preview_pose(i * 0.16, h) for i in range(len(pixel.ACTION))]
            self.assertEqual(poses[0], pixel.preview_pose(2.56, h))
            self.assertIn(-1, [cast for _, cast in poses])
            casts = [cast for _, cast in poses]
            start = next(i for i, value in enumerate(casts) if value == 3 and casts[i - 1] == 2)
            self.assertEqual(
                [casts[(start + i) % len(casts)] for i in range(-2, 4)], [-1, 2, 3, 3, 2, 1]
            )
            for n in range(5):
                idle, strike = [
                    pixel.sprite(h, n, 48, 72, None, 0, (None,) * 4, 0, cast) for cast in (0, 3)
                ]
                for start, end in ((10, 25), (30, 45), (52, 69)):
                    self.assertNotEqual(idle[start:end], strike[start:end], (h, n, start))
            still = dict(self.g, _still=True, _motion_preview=True)
            self.assertEqual(
                pixel.rows(still, h, 3, None, 0), pixel.rows(still, h, 3, None, 1.6, cast=3)
            )
        # A planted foot does not slide as the head and shoulders breathe.
        frames = [pixel.sprite(0, 0, 96, 144, None, 0, (None,) * 4, k, 0) for k in range(8)]
        self.assertTrue(all(frame[127:] == frames[0][127:] for frame in frames))
        self.assertNotEqual(frames[0][24:52], frames[2][24:52])

    def test_bram_northern_star(self):
        from afk_sh import bigscene

        g = deepcopy(self.g)
        g["reborn"][0] = 1
        self.assertEqual(forms.current(g, 0), 4)
        for width in (96, 120):
            lines = showcase.wardrobe(g, 0, 0, width, 44)
            self.assertTrue(any("đang mặc" in line for line in lines))
        self.assertNotEqual(bigscene.hero_rows(g, 0, 0), bigscene.hero_rows(g, 0, 0, 3))
        still = dict(g, _still=True)
        self.assertEqual(bigscene.hero_rows(still, 0, 0), bigscene.hero_rows(still, 0, 1, 3))
        frames = [pixel.sprite(0, 4, 68, 72, None, 0, (None,) * 4, i, 0) for i in range(8)]
        self.assertGreater(
            len({tuple(tuple(row[:10]) for row in frame[36:]) for frame in frames}), 4
        )
        self.assertTrue(all(frame[66][40:46] == frames[0][66][40:46] for frame in frames))

    def test_still_and_wardrobe_bounds(self):
        for h in range(10):
            view = dict(self.g, _still=True, _preview_form=4)
            for w, r in ((72, 19), (88, 44), (96, 24), (120, 50)):
                lines = showcase.wardrobe(view, h, 0, w, r)
                self.assertLessEqual(len(lines), r)
                self.assertTrue(all(len(line) < w for line in lines))
            self.assertEqual(pixel.rows(view, h, 4, None, 0.1), pixel.rows(view, h, 4, None, 0.9))
            preview = studio.preview(view, h, None, 0.8, 100, True, f"a{forms.SIGNATURE[h]}")
            self.assertTrue(all(len(line) < 100 for line in preview))
            self.assertNotEqual(
                preview,
                studio.preview(
                    dict(view, _preview_form=3), h, None, 0.8, 100, True, f"a{forms.SIGNATURE[h]}"
                ),
            )

    def test_background_is_reset(self):
        line = colors.paint("▀x", [(51, False, 196), 222])
        self.assertIn("\033[49m", line)
        html = gallery.to_html([line])
        self.assertEqual(
            gallery.ansi_style("38;5;48;48;5;49", None, None),
            (gallery.xterm(48), False, gallery.xterm(49)),
        )
        self.assertEqual(html.count("background-color:#ff0000"), 1)
        self.assertNotIn("\033", html)
