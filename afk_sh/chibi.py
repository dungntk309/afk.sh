"""Battle portraits for colour terminals without Kitty graphics."""

import re
from functools import lru_cache

from afk_sh import config


@lru_cache(1)
def data_file():
    return config.read("chibi")


@lru_cache(1)
def atlas():
    data = data_file()
    return data["tiles"], ansi_palette(data["palette"])


def ansi_palette(colors):
    levels = (0, 95, 135, 175, 215, 255)
    palette = {}
    for n, color in enumerate(colors):
        rgb = bytes.fromhex(color[1:])
        r, g, b = [min(range(6), key=lambda i: abs(levels[i] - v)) for v in rgb]
        palette[chr(65 + n)] = 16 + 36 * r + 6 * g + b
    return palette


def equipment(g, h):
    if h not in (0, 1) or not g:
        return ()
    from afk_sh import showcase

    gear = showcase.sprite_gear(g, h)
    if not gear:
        return ()
    return tuple(
        gear[key] * 3 + gear["sets"][key] if key in gear else None
        for key in data_file()["bram"]["slots"]
    )


@lru_cache(64)
def inks(gear):
    mapping = {}
    for n, (ink, *changes) in enumerate(data_file()["bram"]["dictionary"]):
        for slot, variants in changes:
            if gear and gear[slot] is not None:
                ink = variants[gear[slot]]
        mapping[256 + n] = ink
    return mapping


@lru_cache(512)
def bram_frame(name, step, gear=()):
    data = data_file()["bram"]
    seq = data["sequences"][name]
    pixels = "".join(
        re.sub(r"(\d+)(.)", lambda m: m[2] * int(m[1]), data["lines"][index])
        for index in seq[step % len(seq)]
    )
    return pixels if name.startswith("road") else pixels.translate(inks(gear))


def hero(h, skin, t, size=32, gear=()):
    if h in (0, 1):
        return rows(f"face{'I' if h else ''}{skin if skin in (2*h, 2*h+1) else ''}", int(t * 24) % 64, size, gear)
    return rows(f"h{h}:{skin if skin is not None else ''}", int(t / 0.4) % 2, size)


@lru_cache(1)
def fire_fox():
    sheet = config.read("fire-fox")
    frames = ["".join(sheet["lines"][i] for i in frame) for frame in sheet["frames"]]
    return frames, ansi_palette(sheet["palette"]), sheet["fps"]


def pet(k, evolved, t, size=32):
    if k == 0 and not evolved:
        frames, _, fps = fire_fox()
        return rows("fox", int(t * fps) % len(frames), size)
    return rows(f"p{k}:{int(evolved)}", int(t / 0.4) % 2, size)


@lru_cache(256)
def rows(key, beat, size, gear=()):
    if key == "fox":
        frames, palette, _ = fire_fox()
        return blocks(frames[beat], palette, size, 24)
    tiles, palette = atlas()
    pixels = tiles.get(f"{key}:{beat}") or tiles.get(f"{key.split(':')[0]}::{beat}")
    if key.startswith("face"):
        pixels = bram_frame(key, beat, gear)
    if not pixels:
        pixels = tiles[f"h0::{beat}"]
    return blocks(pixels, palette, size, 32)


def blocks(pixels, palette, size, width):
    coords = [int((n + 0.5) * width / size) for n in range(size)]
    result = []
    for y in range(0, size, 2):
        chars, colors = [], []
        for x in coords:
            a = palette.get(pixels[coords[y] * width + x])
            b = palette.get(pixels[coords[y + 1] * width + x])
            chars.append("▀" if a else "▄" if b else " ")
            colors.append((a, False, b) if a and b else a or b)
        result.append(("".join(chars), colors))
    return result


@lru_cache(48)
def trail(h, skin, route, step, width, height, gear=()):
    """Crop the landscape around the same 32px runner used on the web."""
    from afk_sh.colors import Painted

    tiles, palette = atlas()
    top = 4
    if h in (0, 1):
        sprite = bram_frame(f"trail{'I' if h else ''}{skin if skin in (2*h, 2*h+1) else ''}", step, gear)
        sky = bram_frame(f"road{route}", step)
        top = 3
    else:
        sprite = tiles.get(f"r{h}:{skin if skin is not None else ''}:{step}") or tiles[f"r{h}::{step}"]
        sky = tiles[f"trail{route}"]
    glint = sky[25 * 128]
    scale = min(1, height * 2 / 38)
    xs = [min(127, max(0, int(64 + (x + 0.5 - width / 2) / scale))) for x in range(width)]

    def scan(y):
        y = int(20 + (y + 0.5 - height) / scale)
        strip = list(sky[y * 128 : (y + 1) * 128])
        if h not in (0, 1) and y == 36:
            for x in range(128):
                if (x + step * 3) % 24 < 5:
                    strip[x] = glint
        if top <= y < top + 32:
            for x, ink in enumerate(sprite[(y - top) * 32 : (y - top + 1) * 32]):
                if ink != " ":
                    strip[48 + x] = ink
        # Transparent parts of the animated road reveal the static landscape.
        return [palette[strip[x] if strip[x] != " " else tiles[f"trail{route}"][y * 128 + x]] for x in xs]

    return [
        Painted("▀" * width, [(a, False, b) for a, b in zip(scan(y), scan(y + 1))])
        for y in range(0, height * 2, 2)
    ]
