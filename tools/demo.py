"""Render the README images from real game screens, in colour. Dev dependency: Pillow.

    python -m tools.demo      # writes docs/gameplay.gif, docs/equipment.png, docs/wardrobe.png
"""

import os
import random
import re
from unittest.mock import patch

from PIL import Image, ImageDraw, ImageFont

from afk_sh import colors, ui
from afk_sh import engine as e
from afk_sh.gallery import ansi_style

SIZE = 16
CELL_W, CELL_H = 10, 21
MENLO = os.environ.get("AFK_FONT", "/System/Library/Fonts/Menlo.ttc")
FALLBACK = os.environ.get("AFK_FALLBACK", "/System/Library/Fonts/SFNSMono.ttf")
FONTS = {
    False: ImageFont.truetype(MENLO, SIZE, index=0),
    True: ImageFont.truetype(MENLO, SIZE, index=1),
}
SPARE = ImageFont.truetype(FALLBACK, SIZE)
MISSING = {k: bytes(f.getmask(chr(0x10FFFF))) for k, f in FONTS.items()}


def face_for(ch, bold):
    """Bold Menlo lacks some Vietnamese letters: fall back to regular, then to SF Mono."""
    for b in (bold, False):
        if bytes(FONTS[b].getmask(ch)) != MISSING[b]:
            return FONTS[b]
    return SPARE
BG, PANEL, TEXT = "#0f141b", "#161d27", "#d5dfe8"
ANSI = re.compile(r"\x1b\[([0-9;]*)m")


def cells(line):
    """(char, colour, bold, background) for every character of a styled line."""
    out, colour, bold, bg = [], None, False, None
    pos = 0
    for m in ANSI.finditer(line):
        for ch in line[pos : m.start()]:
            out.append((ch, colour, bold, bg))
        colour, bold, bg = ansi_style(m.group(1), colour, bg)
        pos = m.end()
    for ch in line[pos:]:
        out.append((ch, colour, bold, bg))
    return out


def styled(lines):
    return [colors.rich(line, n, n == len(lines) - 1) for n, line in enumerate(lines)]


def picture(lines, cols, rows, title):
    im = Image.new("RGB", (cols * CELL_W + 48, rows * CELL_H + 76), BG)
    d = ImageDraw.Draw(im)
    d.rounded_rectangle((12, 10, im.width - 12, im.height - 10), radius=12, fill=PANEL)
    for x, ch in enumerate(title):
        if ch != " ":
            d.text((28 + x * CELL_W, 22), ch, font=face_for(ch, True), fill="#96b4cd")
    for y, line in enumerate(styled(lines)[:rows]):
        for x, (ch, colour, bold, bg) in enumerate(cells(line)[:cols]):
            if ch == " ":
                continue
            colour = "#" + colour if colour else TEXT
            if ch in "▀▄█":
                left, top = 24 + x * CELL_W, 54 + y * CELL_H
                bottom = top + CELL_H - 1
                if bg:
                    d.rectangle((left, top, left + CELL_W - 1, bottom), fill="#" + bg)
                if ch == "▀":
                    bottom -= CELL_H // 2
                elif ch == "▄":
                    top += CELL_H - CELL_H // 2
                d.rectangle((left, top, left + CELL_W - 1, bottom), fill=colour)
                continue
            face = face_for(ch, bold)
            d.text((24 + x * CELL_W, 54 + y * CELL_H), ch, font=face, fill=colour or TEXT)
    return im


def party():
    """A mid-game party with mixed-rarity gear on Bram, Iris and Sora."""
    random.seed(11)
    g = e.new()
    g["owned"] = [0, 1, 2]
    g["team"] = [0, 1, 2]
    for h in (0, 1, 2):
        g["level"][h] = 140
        g["breaks"][h] = 13
        for slot in range(len(e.SLOT)):
            item = e.roll(60, 3, target=(h, slot))
            item[2] = [3, 4, 5, 3, 4, 2, 4, 3, 5, 4][(slot + h) % 10]
            item[4] = 125
            g["bag"].append(item)
    e.equip_best(g)
    from afk_sh import kits

    g["books"] = 999
    for h in (0, 1, 2):
        g["sp_bonus"][h] = 80
        kits.auto(g, h)
    return g


def gameplay(path="docs/gameplay.gif"):
    g = party()
    g.update(
        frontier=65, best=64, record=64, seed=5, effects="ultra", pet=0,
        skins=[1, 3, 5], appearance={"0": 1, "1": 3, "2": 5},
    )
    g["pets"][0] = 10
    g["log"] = ["Đội đã đến Vực Băng"]
    with patch.object(e, "keys", lambda g, s=None: 1):
        e.challenge(g)
    cols, rows = 112, 34
    frames = []
    clock = 0.0
    with patch("time.monotonic", lambda: clock):
        for tick in range(120):
            clock = tick * 0.12
            e.advance(g, 0.12)
            lines = ui.combat(g, cols, rows)
            frames.append(picture(lines, cols, rows, "AFK.sh   /   Ải 65   /   BOSS").quantize(128))
    frames[0].save(path, save_all=True, append_images=frames[1:], duration=120, loop=0)


def equipment(path="docs/equipment.png"):
    g = party()
    random.seed(4)
    picks = [(1, 0, 5), (1, 3, 4), (0, 1, 3), (2, 0, 4), (0, 7, 2), (2, 6, 3)]
    for h, slot, rarity in picks:
        item = e.roll(70, 3, target=(h, slot))
        item[2], item[4] = rarity, 125
        g["bag"].append(item)
    ui.sort_bag(g)
    lines = ui.panel(g, "g", 0, [], 104, 26, False)
    picture(lines, 104, 26, "AFK.sh   /   TRANG BỊ").save(path)


def wardrobe(path="docs/wardrobe.png"):
    from afk_sh import progress

    g = party()
    g["skins"] += [1, 16]
    g["_preview_form"] = 4
    with patch("time.monotonic", return_value=0.85):
        lines = progress.panel(g, "wardrobe", 1, 0, 44, 96)
    picture(lines, 96, 44, "AFK.sh   /   TỦ ĐỒ").save(path)


def motion(path="docs/hero-motion.gif"):
    """Render the same indexed pixel poses and timing as the gallery."""
    from afk_sh import gallery, pixel

    palette = [v for i in range(256) for v in bytes.fromhex(gallery.xterm(i))]
    frames = []
    for tick in range(len(pixel.ACTION)):
        grid = [[233] * 316 for _ in range(156)]
        for h, level in enumerate((3, 2, 3)):
            pose = pixel.preview_pose(tick * 0.16, h)
            sprite = pixel.sprite(h, level, 96, 144, None, 0, (None,) * 4, *pose)
            x0 = 6 + h * 104
            for x in range(18, 82):
                grid[145][x0 + x] = 236
            for y, row in enumerate(sprite):
                for x, tint in enumerate(row):
                    if tint is not None:
                        grid[y + 6][x0 + x] = tint
        frame = Image.frombytes(
            "P",
            (948, 468),
            bytes(v for row in grid for _ in range(3) for cell in row for v in (cell,) * 3),
        )
        frame.putpalette(palette)
        frames.append(frame)
    frames[0].save(
        path, save_all=True, append_images=frames[1:], duration=160, loop=0, optimize=False
    )


if __name__ == "__main__":
    motion()
    gameplay()
    equipment()
    wardrobe()
    print("docs/hero-motion.gif, docs/gameplay.gif, docs/equipment.png, docs/wardrobe.png")
