"""Large animated portraits for the wardrobe and pet pages.

Battle sprites stay 4 rows tall so a whole party fits on screen. These pages
have room to spare, so each skin and pet gets a bigger drawing that breathes,
blinks and glows. Every frame is a pure function of the clock: the page
redraws on each loop tick and nothing here keeps state.
"""

import math
import time

from afk_sh import colors as c
from afk_sh import config
from afk_sh import engine as e

W, H = 24, 12  # stage canvas inside the frame
CX = 11
SKIN_TONE = 223
EYE = (231, True)
RARITY_TINT = [250, 75, 213]  # Thường, Hiếm, Siêu hiếm

# ---------------------------------------------------------------- heroes
# A figure is a hat (2 rows, 7 wide), a face, a chin, a body (5 rows, 9 wide),
# a weapon held on the right and an optional off-hand item on the left.
# Spaces are transparent. Weapons and off-hands are 3 wide.

BODY = {
    "armor": [
        "▄█▀▀▀▀▀█▄",
        "█ ▐▓▓▓▌ █",
        "▀ ▐═◆═▌ ▀",
        "  ▐▀ ▀▌  ",
        "  ▀▀ ▀▀  ",
    ],
    "robe": [
        " ▄▀▀▀▀▀▄ ",
        "▐ ▐░░░▌ ▌",
        "  ▐═◆═▌  ",
        " ▐░░░░░▌ ",
        " ▀▀▀▀▀▀▀ ",
    ],
    "fur": [
        "▄▓▒▀▀▀▒▓▄",
        "█ ▐▓▓▓▌ █",
        "▀ ▐═◆═▌ ▀",
        "  ▐▀ ▀▌  ",
        "  ▀▀ ▀▀  ",
    ],
    "light": [
        " ▄▀▀▀▀▀▄ ",
        "▐ ▐▒▒▒▌ ▌",
        "  ▐▒▒▒▌  ",
        "  ▐▌ ▐▌  ",
        "  ▀▀ ▀▀  ",
    ],
}

WEAPON = {
    "sword": [" ▲ ", " █ ", " █ ", " █ ", "═╪═", " ▓ "],
    "silver": [" ◆ ", " ║ ", " ║ ", " ║ ", "═╪═", " ▓ "],
    "great": ["▄◆▄", "▐█▌", "▐█▌", "▐█▌", "╞╬╡", " █ "],
    "bow": ["╮  ", "│╲ ", "│ )", "│ )", "│╱ ", "╯  "],
    "moonbow": ["☾  ", "│╲ ", "│ }", "│ }", "│╱ ", "☽  "],
    "staff": [" * ", "╲┃╱", " ┃ ", " ┃ ", " ┃ ", " ┃ "],
    "fire": [" ✹ ", "╲▲╱", " ¦ ", " ¦ ", " ¦ ", " ¦ "],
    "star": [" ✧ ", "╲║╱", " ║ ", " ║ ", " ║ ", " ║ "],
    "scepter": [" ✚ ", " │ ", " │ ", " │ ", " │ "],
    "holy": [" ✚ ", "─╋─", " ║ ", " ║ ", " ║ "],
    "dagger": ["   ", "   ", " ▲ ", " ║ ", "─╨─"],
    "redblade": ["   ", " ◢ ", " █ ", " ║ ", "═╩═"],
    "orb": ["   ", "╭─╮", "│o│", "╰─╯", " ˙ "],
    "abyss": ["   ", "╭─╮", "│◉│", "╰─╯", " ˙ "],
    "axe": ["▄█▄", "▀█▀", " ┃ ", " ┃ ", " ┃ "],
    "iceaxe": ["◢≡◣", "◥≡◤", " ┃ ", " ┃ ", " ┃ "],
    "dragonaxe": ["╪█╪", "▀█▀", " ┃ ", " ┃ ", " ┃ "],
    "wand": [" ✿ ", " │ ", " │ ", " │ "],
    "vine": [" ❦ ", "╭┤ ", " │ ", " │╮", " │ "],
    "spear": [" ▲ ", " ┃ ", " ┃ ", " ┃ ", " ┃ ", " ┃ ", " ┃ "],
    "goldspear": [" ↟ ", " ┃ ", "─╂─", " ┃ ", " ┃ ", " ┃ ", " ┃ "],
    "trident": ["┃ ┃", "╰┳╯", " ┃ ", " ┃ ", " ┃ ", " ┃ ", " ┃ "],
}

OFF = {
    "shield": ["╭─╮", "│◘│", "╰┬╯"],
    "goldshield": ["╔═╗", "║▣║", "╚╦╝"],
    "kite": ["╭─╮", "│◇│", "╰─╯"],
    "goldkite": ["╭─╮", "│◈│", "╰─╯"],
    "dagger": ["   ", " ▲ ", " ║ ", "─╨─"],
    "redblade": [" ◣ ", " █ ", " ║ ", "═╩═"],
    "axe": ["▄█▄", "▀█▀", " ┃ ", " ┃ "],
    "iceaxe": ["◢≡◣", "◥≡◤", " ┃ ", " ┃ "],
    "dragonaxe": ["╪█╪", "▀█▀", " ┃ ", " ┃ "],
    "cross": ["   ", " ✚ "],
    "spark": [" * ", "   ", " ˙ "],
}

# Wings are drawn behind the body, one per side, and flap with the idle cycle.
WING = [["╲╲╲ ", "╲╲╲╲", " ╲╲╲", "  ╲╲"], ["▁▁▁ ", "╲╲╲╲", "╲╲╲╲", " ╲╲ "]]

# Hero defaults, in heroes.json order.
# accent colours the trim; cape, scarf, quiver and halo are extra layers;
# motes are the slow sparks every default look gets.
HERO = [
    dict(
        hat=["   ▲   ", " ╭─┴─╮ "],
        eyes="ò",
        body="armor",
        weapon="sword",
        off="shield",
        accent=252,
        cape=124,
        motes="·",
    ),
    dict(
        hat=["  ╱^╲  ", " ╱   ╲ "],
        eyes="•",
        body="light",
        weapon="bow",
        accent=179,
        quiver=True,
        motes="·",
    ),
    dict(
        hat=["  ╱▲╲  ", "▁╱___╲▁"],
        eyes="•",
        body="robe",
        weapon="staff",
        off="spark",
        accent=189,
        motes="∗",
    ),
    dict(
        hat=["  ─○─  ", " ╭───╮ "],
        eyes="•",
        body="robe",
        weapon="scepter",
        off="cross",
        accent=230,
        halo=True,
        motes="˚",
    ),
    dict(
        hat=[" ▄▄▼▄▄ ", " █▀▀▀█ "],
        eyes="•",
        body="light",
        weapon="dagger",
        off="dagger",
        side="█",
        accent=245,
        scarf=203,
        motes="·",
    ),
    dict(
        hat=[" ╲ * ╱ ", " ╭╲▄╱╮ "],
        eyes="•",
        body="robe",
        weapon="orb",
        accent=183,
        motes="✶",
    ),
    dict(
        hat=[" V ▲ V ", " ╭───╮ "],
        eyes="ò",
        body="fur",
        weapon="axe",
        off="axe",
        accent=180,
        cape=94,
        motes="·",
    ),
    dict(
        hat=["   ♣   ", " ╭~~~╮ "],
        eyes="•",
        body="robe",
        weapon="wand",
        accent=151,
        motes="♣",
    ),
    dict(
        hat=[" ╲ ▲ ╱ ", " ╭═══╮ "],
        eyes="•",
        body="armor",
        weapon="spear",
        off="kite",
        accent=230,
        cape=222,
        motes="✧",
    ),
    dict(
        hat=[" ^ ▼ ^ ", " ╭▀▀▀╮ "],
        eyes="ò",
        body="armor",
        weapon="trident",
        tail=True,
        accent=141,
        cape=54,
        motes="·",
    ),
]
CAPE = [
    ["▗         ▖", "▐         ▌", "▐         ▌", "▐▖       ▗▌", "▝▀▖     ▗▀▘"],
    ["▗         ▖", "▐         ▌", "▐▌       ▐▌", "▐▙       ▟▌", " ▀▘     ▝▀ "],
]

# Skin overrides by skin id: parts, two colours and the glyph of their aura.
SKIN = {
    0: dict(hat=["   ♦   ", " ╭═╧═╮ "], weapon="silver", main=252, accent=153, aura="·"),
    1: dict(
        hat=[" ♛ ♛ ♛ ", " ╔═══╗ "],
        weapon="great",
        off="goldshield",
        main=221,
        accent=214,
        aura="♛",
    ),
    2: dict(hat=["  ╱♣╲  ", " ╱   ╲ "], main=71, accent=114, aura="♣"),
    3: dict(hat=["  ╱☾╲  ", " ╱   ╲ "], weapon="moonbow", main=153, accent=189, aura="☾"),
    4: dict(weapon="fire", off=None, main=203, accent=208, aura="*"),
    5: dict(hat=["  ╱✦╲  ", "▁╱_★_╲▁"], weapon="star", off=None, main=105, accent=189, aura="✦"),
    6: dict(hat=["  ─◌─  ", " ╭───╮ "], main=255, accent=252, aura="˚"),
    7: dict(
        hat=[" ˚ ○ ˚ ", " ╭───╮ "], weapon="holy", off=None, wings=True, main=230, accent=222
    ),
    8: dict(eyes="-", main=103, accent=60, aura="·"),
    9: dict(
        hat=[" ╲▄▼▄╱ ", " █▀▀▀█ "],
        weapon="redblade",
        off="redblade",
        main=160,
        accent=203,
        aura="≻",
    ),
    10: dict(eyes="-", main=141, accent=183, aura="*"),
    11: dict(hat=[" ╲ ♆ ╱ ", " ╭╲▄╱╮ "], eyes="◉", weapon="abyss", main=97, accent=129, aura="◉"),
    12: dict(weapon="iceaxe", off="iceaxe", main=153, accent=117, aura="✲"),
    13: dict(
        hat=[" Ψ ▲ Ψ ", " ╭───╮ "], weapon="dragonaxe", off="dragonaxe", main=166, accent=202
    ),
    14: dict(hat=["   ✿   ", " ╭~~~╮ "], main=218, accent=211, aura="✿"),
    15: dict(hat=["  ♣♣♣  ", " ╭~~~╮ "], weapon="vine", main=71, accent=114, aura="❦"),
    16: dict(
        hat=["╲  ♛  ╱", " ╭═══╮ "],
        weapon="goldspear",
        off="goldkite",
        main=221,
        accent=230,
        aura="♛",
    ),
    17: dict(eyes="◉", main=99, accent=141, aura="~"),
}
for _k, _s in enumerate(config.cosmetics["skins"]):
    SKIN.setdefault(_k, {})
    if _s["rarity"] == 2:
        SKIN[_k].setdefault("aura", (_s["weapon"] or "✦")[-1])


class Canvas:
    def __init__(self, w=W, h=H):
        self.w, self.h = w, h
        self.ch = [[" "] * w for _ in range(h)]
        self.tint = [[None] * w for _ in range(h)]

    def put(self, y, x, text, tint, under=False):
        """Draw text; spaces are transparent. under=True only fills blank cells."""
        for i, ch in enumerate(text):
            if ch == " " or not (0 <= y < self.h and 0 <= x + i < self.w):
                continue
            if under and self.ch[y][x + i] != " ":
                continue
            self.ch[y][x + i] = ch
            self.tint[y][x + i] = tint(ch) if callable(tint) else tint

    def rows(self):
        return [("".join(r), list(t)) for r, t in zip(self.ch, self.tint)]


def blinking(t, period=3.4, offset=0.0):
    return (t + offset) % period < 0.16


def aura(cv, t, glyph, tint, count, rare):
    """Orbiting glyphs for very rare looks, slow rising motes for common ones."""
    if not glyph:
        return
    if rare:
        for i in range(count):
            a = t * 1.3 + i * math.tau / count
            x = CX + round(10 * math.cos(a))
            y = 5 + round(5 * math.sin(a))
            near = (i + int(t * 3)) % count == 0
            cv.put(y, x, glyph, (tint, near) if near else tint, under=True)
            # a faint trail one step behind
            a -= 0.35
            cv.put(5 + round(5 * math.sin(a)), CX + round(10 * math.cos(a)), "·", c.DIM, under=True)
    else:
        for i in range(count):
            span = H - 2
            y = H - 2 - int((t * 1.6 + i * span / count) % span)
            x = [2, 20, 5, 17][i % 4]
            cv.put(y, x, glyph, tint, under=True)


def hero_parts(h, skin):
    spec = dict(HERO[h])
    spec.update(main=c.HERO[h], aura=spec.get("motes"))
    if skin is not None:
        spec.update(SKIN.get(skin, {}))
    return spec


def sprite_gear(g, h):
    """The four visible slots. Keep the ANSI tint map compatible with older callers."""
    gear = gear_tints(g, h)
    if h in (0, 1) and gear:
        from afk_sh import forge

        worn = g["gear"][h]
        gear["sets"] = {
            key: forge.meta(worn[index]).get("set", (worn[index][4] - 1) % 3)
            for key, index in (("weapon", 0), ("armor", 1), ("helm", 3), ("off", 7))
            if key in gear
        }
    return gear


def gear_tints(g, h):
    """Colours of the worn weapon, armour, helmet and off-hand, by rarity (Legendary and
    Mythic shimmer). Missing slots keep the hero's own colours."""
    out = {}
    worn = g["gear"][h] if h < len(g.get("gear", [])) else []
    for key, slot in (("weapon", 0), ("armor", 1), ("helm", 3), ("off", 7)):
        item = worn[slot] if slot < len(worn) else None
        if item:
            out[key] = item[2]
    return out


UNIFORMS = {1: (81, 153, "❄"), 2: (177, 222, "✦")}


def hero(h, skin=None, t=None, rarity=-1, bare=False, reborn=0, gear=None, uniform=0):
    """A 24×12 portrait of a hero, as (text, colours) rows. bare drops aura and pedestal.

    gear maps weapon/armor/helm/off to the rarity of the worn item, which then colours
    that part of the drawing."""
    t = time.monotonic() if t is None else t
    s = hero_parts(h, skin)
    main, accent = s["main"], s["accent"]
    gear = gear or {}
    if uniform in UNIFORMS:
        main, accent, s["aura"] = UNIFORMS[uniform]

    def worn(part, fallback, i=0, n=1):
        if part not in gear:
            return fallback
        tint = c.shine(gear[part], i, n, t)
        return tint if isinstance(tint, tuple) else (tint, True)

    swing = (t % 4.5) < 0.6  # every few seconds the hero swings or casts
    cv = Canvas()
    bob = int(t * 1.4) % 2  # weapon and wings rise and fall
    x0 = CX - 3
    # wings first so the body covers them
    if s.get("wings"):
        wing = WING[bob]
        for y, row in enumerate(wing):
            cv.put(4 + y, x0 - 4, row, accent)
            cv.put(4 + y, x0 + 7, row[::-1].translate(str.maketrans("╲", "╱")), accent)
    if s.get("cape"):
        for y, row in enumerate(CAPE[bob]):
            cv.put(5 + y, x0 - 2, row, s["cape"])
    if s.get("quiver"):
        cv.put(4, x0 - 2, "⇡⇡", accent)
        cv.put(5, x0 - 1, "▐", 94)
    if s.get("scarf"):
        cv.put(5, x0 - 4, "≈≈~" if bob else "~≈≈", s["scarf"])
    if s.get("tail"):
        cv.put(9, x0 - 3, "~≈" if bob else "≈~", accent)
    hat = s["hat"]
    cv.put(1, x0, hat[0], worn("helm", (c.shade(accent, 1), True)))
    if s.get("halo"):
        glow = (229, True) if int(t * 3) % 3 else (231, True)
        cv.put(0, x0 + 1, "˙  ˙" if bob else " ˙ ˙", 229)
        cv.put(1, x0 + 3, "○" if "○" in hat[0] else hat[0][3], glow)
    cv.put(2, x0, hat[1], worn("helm", c.shade(main, 1)))
    eye = "─" if blinking(t, offset=h * 0.7) else s["eyes"]
    side = s.get("side", "│")
    cv.put(3, x0, f"{side} {eye} {eye} {side}", lambda ch: EYE if ch == eye else main)
    cv.put(4, x0, " ╰─┬─╯ ", main)
    for y, row in enumerate(BODY[s["body"]]):
        body = c.gradient(main, y, 5)
        trim = worn("armor", accent, y, 5)
        cv.put(5 + y, x0 - 1, row, lambda ch, body=body, trim=trim: trim if ch in "▓░▒═◆" else body)
    weapon = WEAPON[s["weapon"]]
    glint = int(t * 4) % (len(weapon) + 8)  # a sparkle runs up the weapon now and then
    top = 1 + (len(weapon) < 6) + bob - swing
    for y, row in enumerate(weapon):
        own = (c.shade(accent, 1), True) if y < 2 else c.gradient(main, y, len(weapon))
        cv.put(top + y, CX + 5 + swing, row, worn("weapon", own, y, len(weapon)))
        if glint == len(weapon) - 1 - y and row.strip():
            k = len(row) - len(row.lstrip()) + len(row.strip()) // 2
            cv.put(top + y, CX + 5 + k, "✦", (231, True))
    if swing:  # a bright arc where the weapon passes
        for dy, dx, ch in ((1, 9, "·"), (2, 10, "╲"), (3, 11, "│"), (4, 10, "╱"), (5, 9, "·")):
            cv.put(dy, CX + dx, ch, (231, True) if dy in (2, 3, 4) else (c.shade(accent, 1), True))
    if s.get("off"):
        for y, row in enumerate(OFF[s["off"]]):
            cv.put(5 + y - bob * (s["off"] in ("spark", "cross")), x0 - 4, row, worn("off", accent))
    # ground and pedestal
    if reborn:  # rebirth halo: a ring of stars that grows with each rebirth
        aura(cv, t, "✧", 229, 3 + reborn, True)
    if uniform in UNIFORMS:
        cv.put(6, CX, s["aura"], (accent, True))
        cv.put(2 + bob, CX - 5, s["aura"], accent)
    if rarity == 2:
        phase = (t * 2 + h) % 6
        cv.put(8 - int(phase), CX - 6 + int(math.sin(phase)), "✦" if phase < 3 else "·", accent)
    if bare:
        return cv.rows()
    shade = "░▒▓▒░" if rarity == 2 else "─────"
    floor = RARITY_TINT[rarity] if rarity >= 0 else main
    cv.put(10, CX - 6, "  " + shade + "▁▁▁" + shade[::-1], floor)
    aura(cv, t, s.get("aura"), accent, 6 if rarity == 2 else 3, rarity == 2)
    return cv.rows()


# ------------------------------------------------------------------ pets
# Two frames per pet (tail or wings). 'e' marks the eyes. Spaces are transparent.
PET = [
    (  # Cáo lửa
        [
            "  ▲       ▲      ",
            " ▐█▙▄▄▄▄▄▟█▌     ",
            " ▐█ e   e █▌  ▄▄ ",
            "  ▜▙  ▼  ▟▛ ▄██▀ ",
            "   ▀▜███▛▀▄██▀   ",
            "    ▘▘ ▝▝▀▀      ",
        ],
        [
            "  ▲       ▲   ▄  ",
            " ▐█▙▄▄▄▄▄▟█▌ ▐█▌ ",
            " ▐█ e   e █▌ ▐█▌ ",
            "  ▜▙  ▼  ▟▛ ▄█▛  ",
            "   ▀▜███▛▀▄█▀    ",
            "    ▘▘ ▝▝▀▀      ",
        ],
    ),
    (  # Gấu trăng
        [
            " ▄▄         ▄▄ ",
            "▐██▙▄▄▄▄▄▄▄▟██▌",
            " ▐▛  e   e  ▜▌ ",
            " ▐▌   ▄▄▄   ▐▌ ",
            "  ▜▄  ▀▼▀  ▄▛  ",
            " ▐██▀▀▀▀▀▀▀██▌ ",
        ],
        [
            " ▄▖         ▗▄ ",
            "▐██▙▄▄▄▄▄▄▄▟██▌",
            " ▐▛  e   e  ▜▌ ",
            " ▐▌   ▄▄▄   ▐▌ ",
            "  ▜▄  ▀▼▀  ▄▛  ",
            "▗██▀▀▀▀▀▀▀▀▀██▖",
        ],
    ),
    (  # Chim gió
        [
            "╲╲           ",
            " ╲╲╲    ▄▄▄  ",
            "  ╲╲██▄█e██▶ ",
            "    ▀██████▌ ",
            "      ▀█▀▀   ",
            "       ╨╨    ",
        ],
        [
            "             ",
            "        ▄▄▄  ",
            "   ▄▄██▄█e██▶",
            " ╱╱╱▀██████▌ ",
            "╱╱     ▀█▀▀  ",
            "        ╨╨   ",
        ],
    ),
    (  # Rồng con
        [
            "  ▲  ▲    ╱╲╱╲   ",
            " ▐█▙▟█▌  ╱    ╲  ",
            "▄█ e  ▀█▄▏ ▁▁▁╱  ",
            "▀▀▄▄   ███▙      ",
            "   ▀▜██████▛▁╲   ",
            "    ▐▌  ▐▌   ▀▀  ",
        ],
        [
            "  ▲  ▲           ",
            " ▐█▙▟█▌  ▁▁▁▁▁▁  ",
            "▄█ e  ▀█▄╲    ╱  ",
            "▀▀▄▄   ███▙╲╱╲╱  ",
            "   ▀▜██████▛▁╲   ",
            "    ▐▌  ▐▌   ▀▀  ",
        ],
    ),
    (  # Phượng hoàng
        [
            "      ▲▲▲      ",
            " ╲╲╲  ▟e▙  ╱╱╱ ",
            "  ╲╲╲▐███▌╱╱╱  ",
            "    ╲▐███▌╱    ",
            "      ▐█▌      ",
            "     ╱╱ ╲╲     ",
        ],
        [
            "      ▲▲▲      ",
            "      ▟e▙      ",
            " ▁▁▁▁▐███▌▁▁▁▁ ",
            "╱╱╱╱ ▐███▌ ╲╲╲╲",
            "      ▐█▌      ",
            "     ╱╱ ╲╲     ",
        ],
    ),
    (  # Kỳ lân
        [
            "  ╱              ",
            " ╱▄▄             ",
            "▟█e█▙▄▄▄▄▄▄▄▄    ",
            "▀▀ ▐█████████▌≈  ",
            "    █▌ ▐▌ ▐▌█▌   ",
            "    ▀  ▝▘ ▝▘ ▀   ",
        ],
        [
            "  ╱              ",
            " ╱▄▄             ",
            "▟█e█▙▄▄▄▄▄▄▄▄  ≈ ",
            "▀▀ ▐█████████▌╯  ",
            "    ▐█ █▌ ▐▌ █▌  ",
            "    ▝▘ ▀  ▝▘ ▀   ",
        ],
    ),
    (  # Mèo vàng
        [
            " ▄▖     ▗▄    ",
            " ▐█▙▄▄▄▟█▌    ",
            " ▐ e   e ▌    ",
            "  ▚  ᴥ  ▞  ▗▖ ",
            "  ▐█▀▀▀█▌▄▄▘  ",
            "  ▝▘   ▝▘     ",
        ],
        [
            " ▄▖     ▗▄  ▗ ",
            " ▐█▙▄▄▄▟█▌  ▐ ",
            " ▐ e   e ▌  ▐ ",
            "  ▚  ᴥ  ▞  ▐▘ ",
            "  ▐█▀▀▀█▌▄▄▘  ",
            "  ▝▘   ▝▘     ",
        ],
    ),
    (  # Cú tuyết
        [
            " ▄▄▖     ▗▄▄ ",
            " ▐▛▀▀▀▀▀▀▀▜▌ ",
            "▐ (e)   (e) ▌",
            "▐     ▾     ▌",
            " ▐▒▒▒▒▒▒▒▒▒▌ ",
            "   ▘▘   ▝▝   ",
        ],
        [
            " ▄▄▖     ▗▄▄ ",
            " ▐▛▀▀▀▀▀▀▀▜▌ ",
            "▐ (e)   (e) ▌",
            "▐     ▾     ▌",
            "╱▐▒▒▒▒▒▒▒▒▒▌╲",
            "   ▘▘   ▝▝   ",
        ],
    ),
    (  # Sóc kho báu
        [
            "  ▄▖      ▄▄▄  ",
            " ▟█▙▄    ▟███▙ ",
            "▐ e ▌▖  ▐█▛▀▀  ",
            " ▀▄▄█▙▄▄▟▛     ",
            "   ▐████▌ ◎    ",
            "   ▝▘  ▝▘      ",
        ],
        [
            "  ▄▖     ▄▄▄   ",
            " ▟█▙▄   ▟███▙  ",
            "▐ e ▌▖ ▐█▛▀▀▘  ",
            " ▀▄▄█▙▄▟▛      ",
            "   ▐████▌  ◎   ",
            "   ▝▘  ▝▘      ",
        ],
    ),
]
PET_TINT = [208, 153, 117, 197, 214, 219, 221, 255, 180]
EVO_TINT = [202, 189, 123, 213, 220, 225, 220, 195, 222]
PET_AURA = ["✹", "☾", "≫", "♛", "✹", "✦", "$", "✧", "◎"]
CROWN = ["♦", "☾", "✦", "♛", "✹", "✦", "$", "✧", "◎"]


def pet(k, evolved=False, t=None, owned=True):
    t = time.monotonic() if t is None else t
    frame = PET[k][int(t * 2.5) % 2]
    hop = int(t * 2.5 + 0.5) % 2
    body = EVO_TINT[k] if evolved else PET_TINT[k]
    if not owned:
        body = c.DIM
    eye = "─" if blinking(t, 3.0, k * 0.4) else "◕" if evolved else "•"
    cv = Canvas()
    width = max(len(r) for r in frame)
    x0 = CX + 1 - width // 2
    y0 = H - 2 - len(frame) - hop
    for y, row in enumerate(frame):
        tone = c.gradient(body, y, len(frame)) if owned else body
        cv.put(
            y0 + y,
            x0,
            row.replace("e", eye),
            lambda ch, tone=tone: EYE if ch == eye and owned else tone,
        )
    if evolved and owned:
        cv.put(y0 - 1, CX + 1, CROWN[k], (231, True) if int(t * 2) % 2 else (EVO_TINT[k], True))
        aura(cv, t, PET_AURA[k], EVO_TINT[k], 5, True)
    elif owned:
        aura(cv, t, "·", body, 2, False)
    shade = "░▒▓▒░" if evolved else "─────"
    cv.put(10, CX - 6, "  " + shade + "▁▁▁" + shade[::-1], body if owned else c.DIM)
    if not owned:
        cv.put(y0 - 1, CX + 1, "?", (c.TITLE, True))
    return cv.rows()


# ------------------------------------------------------------------ page
def framed(rows, border, label=""):
    """Put a portrait in a box; the label sits on the top edge."""
    inner = len(rows[0][0])
    label = label if len(label) + 4 <= inner else label[: inner - 5] + "…"
    top = "╭" + ("─ " + label + " ").ljust(inner, "─") + "╮"
    out = [(top, [border] * len(top))]
    for text, tints in rows:
        out.append(("│" + text + "│", [border, *tints, border]))
    out.append(("╰" + "─" * inner + "╯", [border] * (inner + 2)))
    return out


def page(title, opts, j, art, info, footer, width, height):
    """Option list on the left, the framed portrait on the right, notes below."""
    from afk_sh.ui import short

    art_w = len(art[0][0])
    widest = max((len(o) for o in opts), default=0) + 5
    left = max(20, min(width - art_w - 4, widest))
    lines = [" " + title]
    room = max(1, len(art) - 1)
    start = min(max(0, j - room // 2), max(0, len(opts) - room))
    shown = [(n, opts[n]) for n in range(start, min(len(opts), start + room))]
    body = []
    for n, text in shown:
        body.append(short((" › " if n == j else "   ") + text, left))
    for y, (text, tints) in enumerate(art):
        lt = body[y - 1] if 1 <= y <= len(body) else ""
        pad = lt + " " * (left - len(lt)) + "  "
        line = c.Painted(pad + text, [None] * len(pad) + tints)
        line.choice = (start + y - 1 if lt else None, left)
        lines.append((line, lt))
    out = [lines[0]]
    for line, lt in lines[1:]:
        # keep the list's own colours: selected row bright, others default
        if lt.startswith(" › "):
            line.colors[: len(lt)] = [(231, True)] * len(lt)
        out.append(line)
    space = max(0, height - len(out) - 1)
    out += [short(" " + s, width - 1) for s in info][:space]
    return out + [footer]


def portrait(lines, left, g, hero=None, skin=None, pet=None, evolved=False):
    """Use the party's chibi tiles in a square to the right of the text."""
    if not lines:
        return
    look = dict(skin=skin, equipment=sprite_gear(g, hero) if hero is not None else {})
    lines[0].dots_state = dict(
        wardrobeLeft=left, clock=round(time.monotonic() * 1000),
        portrait=dict(hero=hero, pet=pet, evolved=evolved, look=look),
    )
    for row in lines:
        row.dots_area = True


def wardrobe(g, h, j, width, height):
    from afk_sh import events as ev

    looks = ev.every_skin(h)
    worn = e.appearance(g, h)
    clock = 0.0 if g.get("_still") else time.monotonic()
    opts = ["Mặc định" + ("   ✓ đang mặc" if worn is None else "")]
    for s in looks:
        state = (
            "✓ đang mặc" if worn == s["id"] else "" if s["id"] in g["skins"] else "· chưa có"
        )
        opts.append(f"{s['name']}  {ev.SKIN_RARITY[s['rarity']]}  {state}")
    j = min(j, len(opts) - 1)
    pick = looks[j - 1] if j else None
    rarity = pick["rarity"] if pick else -1
    from afk_sh import chibi, forms

    index = forms.current(g, h)
    hd = g.get("_hd") and not g.get("_classic")
    if not g.get("_classic") and h < len(forms.NAMES):
        size = min(32, 2 * (height - 8))
        gear = chibi.equipment(g, h)
        art = chibi.hero(h, pick["id"] if pick else None, clock, size, **({"gear": gear} if gear else {}))
    else:
        art = hero(
            h,
            pick["id"] if pick else None,
            rarity=rarity,
            t=clock,
            reborn=g["reborn"][h] if "reborn" in g else 0,
            gear=gear_tints(g, h),
            uniform=g.get("uniform", {}).get(str(h), 0)
            if (pick["id"] if pick else None) == worn
            else 0,
        )
    border = RARITY_TINT[rarity] if pick else c.DIM
    if rarity == 2 and int(clock * 2) % 2:
        border = 219
    label = pick["name"] if pick else e.HERO[h]
    owned = not pick or pick["id"] in g["skins"]
    if not owned and len(label) + 13 <= W:
        label += " · chưa có"
    art = framed(art, border, label)
    before = g["skin"][h]
    current = ev.SKINS[before] if before is not None else None

    def bonus(item):
        return ev.bonus(item["stat"], item["value"]) if item else "không bonus"

    info = [f"Enter · {bonus(current)} → {bonus(pick)}   X · giữ chỉ số"]
    if not owned:
        price = next((v for _, v, action in ev.shop(g) if action == ("skin", pick["id"])), None)
        source = "Vòng quay"
        if price is not None:
            source += f" / Cửa hàng {price} xu · thiếu {max(0, price - g['coins'])} xu"
        info.append("Chưa có · " + source)
    n = g["stars"][h]
    info.append(f"Sao {'★' * n}{'☆' * (ev.MAX_STARS - n)}   Mảnh {g['shards'][h]}/{ev.SHARDS}")
    title = f"Tủ đồ · {e.HERO[h]}"
    if h < len(forms.NAMES):
        level = forms.LEVELS[index]
        status = "Ghim" if g.get("form_pins", {}).get(str(h)) == index else "Mở"
        if index > forms.unlocked(g, h):
            status = "Cần trùng sinh" if index == 4 else f"Cần đột phá {level}"
        marks = "✦" * max(0, g["reborn"][h] - 1)
        title += f" · {forms.NAMES[h][index]} {marks} · {status}"
        strip = " ".join(
            f"[{v}]" if i == index else v for i, v in enumerate(("Gốc", "50", "100", "150", "200"))
        )
        info.insert(0, strip + "   [ ] đổi mốc · G ghim/bỏ")
    footer = " ↑↓ Skin ←→ Tướng Enter Mặc X Dáng P Xem T Bộ S Sao [ ] Mốc G Ghim Esc"
    lines = page(title, opts, j, art, info, footer, width, height)
    if hd:
        left = lines[1].choice[1] + 2
        # Keep the selectable terminal rows beside the square portrait.
        skin = pick["id"] if pick else None
        portrait(lines[1:1 + len(art)], left, g, h, skin)
        lines[1].dots_state.update(rank=index, bramSkin=skin if h == 0 else None)
    return lines


def pet_action(g, j):
    n = g["pets"][j]
    if not n and j in e.PET_WHEEL:
        return "Chỉ ở Vòng quay"
    if n and g["pet"] != j:
        return "Enter Chọn miễn phí"
    if n >= 10:
        return "Đã tối đa"
    return ("Enter Nâng" if n else "Enter Nhận") + f" {(n + 1) * 4} bụi"


def pets(g, j, opts, width, height):
    j = min(j, len(e.PETS) - 1)
    n = g["pets"][j]
    evolved = n >= 10
    from afk_sh import chibi

    clock = 0 if g.get("_still") else time.monotonic()
    art = (pet(j, evolved, t=clock, owned=n > 0) if g.get("_classic")
           else chibi.pet(j, evolved, clock, min(32, 2 * (height - 7))))
    border = EVO_TINT[j] if evolved else PET_TINT[j] if n else c.DIM
    label = e.pet_name(g, j) + (f" · Lv{n}" if n else " · chưa có")
    art = framed(art, border, label)
    opts = [
        f"{'◆' if g['pet'] == k else ' '} {e.pet_name(g, k):14} Lv{lv:<2} +{e.pet_gain(g, k)}% {e.PET_NAME[k]}"
        for k, lv in enumerate(g["pets"])
    ]
    info = [
        f"Lv10 · {e.EVOLVED[j]} · tiến hóa ×1,5   ◆ đồng hành ×1,5",
        "Lv10 · Hộ chủ hồi 5% HP một lần/trận · P xem trước",
    ]
    footer = f" ↑↓ Chọn  {pet_action(g, j)}  P Xem  Esc"
    lines = page(f"Thú đồng hành · {g['dust']} bụi", opts, j, art, info, footer, width, height)
    if g.get("_hd"):
        portrait(lines[1:1 + len(art)], lines[1].choice[1] + 2, g, pet=j, evolved=evolved)
    return lines
