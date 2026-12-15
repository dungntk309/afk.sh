"""Render a real battle to a GIF using a synthetic save. Dev dependency: Pillow."""

import os

from PIL import Image, ImageDraw, ImageFont

from afk_sh import engine as e
from afk_sh.battle_view import combat

font = ImageFont.truetype(os.environ.get("AFK_FONT", "/System/Library/Fonts/Menlo.ttc"), 16)
fallback = ImageFont.truetype(
    os.environ.get("AFK_FALLBACK", "/System/Library/Fonts/SFNSMono.ttf"), 16
)
missing = bytes(font.getmask(chr(0x10FFFF)))
g = e.new()
g.update(stage=21, frontier=21, best=20, level=[6, 6, 6, 6, 1, 1, 1, 1], seed=13, count=1)
g["paths"][:3] = [3, 2, 1]
g["log"] = ["Đội đã đến Rừng Tro"]
frames = []
for tick in range(90):
    if tick == 40:
        e.challenge(g)
    e.advance(g, 0.12)
    im = Image.new("RGB", (950, 560), "#121820")
    d = ImageDraw.Draw(im)
    d.rounded_rectangle((14, 12, 936, 548), radius=12, fill="#1a2330")
    d.text((35, 24), "AFK.sh    /    01    CAMPAIGN", font=font, fill="#96b4cd")
    for i, line in enumerate(combat(g, 91, 24)):
        color = "#94d5c1" if i in [0, 2, 12, 16] else "#d5dfe8"
        for col, c in enumerate(line):
            if c == " ":
                continue
            face = fallback if bytes(font.getmask(c)) == missing else font
            d.text((24 + col * 10, 55 + i * 21), c, fill=color, font=face)
    frames.append(im.quantize(colors=64))
frames[0].save("docs/gameplay.gif", save_all=True, append_images=frames[1:], duration=120, loop=0)
