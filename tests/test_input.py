import re
import unittest

from afk_sh import colors, ui
from afk_sh import engine as e
from afk_sh.battle_view import combat


def visible(text):
    return re.sub(r"\x1b\[[0-9;]*m", "", text)


class Input(unittest.TestCase):
    def test_mouse_sequences(self):
        self.assertEqual(ui.mouse("0;12;24M"), "click:12:24")
        self.assertEqual(ui.mouse("0;12;24m"), "")
        self.assertEqual(ui.mouse("64;1;1M"), "up")
        self.assertEqual(ui.mouse("65;1;1M"), "down")
        self.assertEqual(ui.mouse("junk"), "")

    def test_buttons(self):
        lines = [
            "  Chờ nhận    +13,048 G       +5,640 EXP        2 rương",
            "  [C] Nhận  [I] Kho  [?] Phím",
            "  ↑↓ Chọn   D Chi tiết   Enter Mặc   Esc",
            "  Bram  Lv5   Gai Đêm",
        ]
        found = ui.buttons(lines)
        self.assertEqual([b[3] for b in found], ["c", "i", "?", "d", "\r", "\x1b"])
        row, start, end, _ = found[1]
        self.assertEqual(lines[row][start:end], "[I] Kho")

    def test_main_screen_buttons_and_colour(self):
        g = e.new()
        e.advance(g, 12.5)
        lines = combat(g, 96, 24)
        self.assertEqual([b[3] for b in ui.buttons(lines)], list("cihebm?q"))
        for line in lines:
            out = colors.rich(line, 0, False)
            self.assertEqual(visible(out), str(line))

    def test_focus_highlight(self):
        line = ui.highlight("  [C] Nhận  [I] Kho", 12, 19)
        self.assertIn("\x1b[0m\x1b[7;1m[I] Kho", colors.paint(line, line.colors))

    def test_row_clicks(self):
        lines = [" Vòng quay", " › Quay 1 lần", "   Quay 10 lần", " Phần thưởng", " ↑↓ chọn   Esc"]
        self.assertEqual(ui.pick(lines, 5, 2, 0), (1, False))
        self.assertEqual(ui.pick(lines, 5, 1, 0), (0, True))
        self.assertIsNone(ui.pick(lines, 5, 3, 0))
        g = e.new()
        g["record"] = 30  # the wheel opens at stage 10
        menu = ui.pg.panel(g, "m", 0, 0, 24, 96)
        row = next(n for n, v in enumerate(menu) if "Vòng quay" in v)
        col = menu[row].index("Vòng quay")
        k, _ = ui.pick(menu, col, row, 0, "m", g)
        self.assertEqual(ui.pg.menu_of(g)[k], "wheel")


class Clicks(unittest.TestCase):
    def test_clicking_in_the_loop_does_not_crash(self):
        import io
        from unittest.mock import patch

        from afk_sh import cli

        g = e.new()
        args = cli.parse(["--theme", "monochrome"])
        keys = ["m", "click:20:6", "k", "click:50:8", "click:5:12", "\x1b", "q"]
        with (
            patch.object(ui, "key", side_effect=keys),
            patch.object(ui.sys, "stdout", io.StringIO()),
            patch.object(ui.shutil, "get_terminal_size", return_value=(110, 30)),
            patch.object(e, "save"),
        ):
            ui.loop(g, args)
