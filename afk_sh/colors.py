"""Shared 256-colour palette for the game screen and the tmux bar."""

import re
import time

from afk_sh import config

# Gỗ, Bạc, Vàng, Cổ, Thiên (Thiên is a pastel white-blue).
TIER = [180, 252, 221, 176, 195]
# Thường, Tốt, Hiếm, Sử thi, Huyền thoại, Thần thoại.
RARITY = [250, 114, 75, 141, 214, 210]
HERO = [h.get("color", 252) for h in config.heroes]
TITLE = 222
KEY = 117
GOOD = 114
BAD = 203
DIM = 244

# Set while a frame with moving parts is drawn, so the loop redraws it faster.
LIVE = [False]
STILL = False
MYTHIC = [210, 211, 212, 213, 177, 141, 111, 117, 123, 159, 158, 222, 216]


def shade(n, k):
    """A lighter (k > 0) or darker (k < 0) neighbour of a 256-colour index."""
    if isinstance(n, tuple):
        return (shade(n[0], k), *n[1:])
    if not isinstance(n, int) or not k:
        return n
    if 16 <= n < 232:
        v = n - 16
        r, g, b = v // 36, v // 6 % 6, v % 6

        def step(x):
            return max(0, min(5, x + k))

        return 16 + 36 * step(r) + 6 * step(g) + step(b)
    if 232 <= n < 256:
        return max(232, min(255, n + 3 * k))
    return n


def gradient(tint, y, rows):
    """Light from above: top rows lighter, bottom rows darker."""
    share = y / max(1, rows - 1)
    return shade(tint, 1 if share < 0.3 else -1 if share > 0.75 else 0)


def shine(r, i=0, n=1, t=None):
    """Colour of character i of an n-long label of rarity r.

    Huyền thoại gets a white glint sweeping across, Thần thoại a flowing
    rainbow. Lower rarities keep their plain colour.
    """
    if r < 4 or STILL:
        return RARITY[r]
    LIVE[0] = True
    t = time.monotonic() if t is None else t
    if r == 4:
        d = i - int(t * 10) % (n + 12)
        return (231, True) if d == 0 else (229, True) if d in (-1, 1) else (214, True)
    return (MYTHIC[(i - int(t * 6)) % len(MYTHIC)], True)


ESC = "\033["
RESET = ESC + "0m"


def fg(n, bold=False, background=None):
    if background is not None:
        return f"{ESC}38;5;{n};48;5;{background}m"
    return f"{ESC}{'1;' if bold else ''}38;5;{n}m"


class Painted(str):
    """A line of text with one optional colour per character (None = default)."""

    def __new__(cls, text, colors=None):
        line = super().__new__(cls, text)
        line.colors = list(colors or [None] * len(text))
        return line


def paint(text, colors):
    out = []
    current = None
    for c, k in zip(text, colors + [None] * (len(text) - len(colors))):
        if k != current:
            if isinstance(current, tuple) and len(current) == 3 and k is not None:
                out.append(ESC + "49m")
            out.append(
                RESET
                if k is None
                else RESET + ESC + "7;1m"
                if k == "focus"
                else fg(*k)
                if isinstance(k, tuple)
                else fg(k)
            )
            current = k
        out.append(c)
    if current is not None:
        out.append(RESET)
    return "".join(out)


def _words(names):
    return re.compile(r"(?<![\w])(" + "|".join(map(re.escape, names)) + r")(?![\w])")


HERO_RE = _words([h["name"] for h in config.heroes])
RARITY_NAMES = ["Huyền thoại", "Thần thoại", "Sử thi", "Thường", "Hiếm", "Tốt"]
RARITY_RE = _words(RARITY_NAMES)
KEY_RE = re.compile(
    r"\[[^\]\s]{1,5}\]|(?<=\s)(?:Enter|Esc|Tab|↑↓|←→|[A-Z?](?:/[A-Z])?|[1-3](?:–3)?)(?=\s)"
)
UPPER_RE = re.compile(r"[^\W\d_]{2,}(?:(?: & | )[^\W\d_]{2,})*")
PLAIN = {"LC", "EXP", "ATK", "HP", "ST", "DPS", "MAX", "AFK", "CRIT", "LV", "MANA", "BOSS"}


def heading(word):
    return word.isupper() and not set(word.split()) <= PLAIN


TITLES = tuple(config.cosmetics["titles"])
TITLE_RE = _words(sorted(TITLES, key=len, reverse=True))
# Each title has a distinct ramp, with the highlight travelling along the lettering.
TITLE_RAMPS = (
    (65, 114, 157), (166, 209, 222), (62, 111, 159), (91, 171, 225),
    (137, 180, 229), (160, 203, 219), (54, 99, 141), (30, 80, 159),
    (99, 147, 195), (172, 220, 230), (208, 222, 229), (27, 75, 123),
    (67, 153, 195), (130, 173, 216), (135, 213, 225), (61, 104, 147),
    (124, 196, 209), (100, 184, 228), (166, 214, 223), (171, 212, 222),
    (25, 81, 195), (161, 204, 216), (202, 215, 228),
)


def title_glow(line, colors):
    for match in TITLE_RE.finditer(line):
        style = TITLES.index(match.group())
        LIVE[0] |= not STILL
        tick = 0 if STILL else int(time.monotonic() * (4 + style % 4))
        for i in range(*match.span()):
            phase = i - match.start() + tick * (-1 if style % 2 else 1)
            low, mid, high = TITLE_RAMPS[style % len(TITLE_RAMPS)]
            ramp = (231, high, mid, low, mid, high, mid, low)
            colors[i] = (ramp[(phase + style) % len(ramp)], True)
    return paint(line, colors)


def rich(line, n, last):
    """Colour a plain UI line: title, headings, keys, hero and rarity names."""
    if isinstance(line, Painted):
        return title_glow(line, line.colors.copy())
    colors = [None] * len(line)

    def span(m, k, group=0):
        for x in range(m.start(group), m.end(group)):
            colors[x] = k

    words = [w for w in re.findall(r"[^\W\d_]+", line) if len(w) > 1]
    if n == 0:
        colors = [(TITLE, True)] * len(line)
    elif words and sum(w.isupper() for w in words) >= max(2, len(words) * 0.8):
        colors = [(TITLE, True)] * len(line)  # table header
    else:
        for m in UPPER_RE.finditer(line):
            if heading(m.group()):
                span(m, (TITLE, True))
    for m in HERO_RE.finditer(line):
        span(m, HERO[[h["name"] for h in config.heroes].index(m.group())])
    for m in RARITY_RE.finditer(line):
        r = ["Thường", "Tốt", "Hiếm", "Sử thi", "Huyền thoại", "Thần thoại"].index(m.group())
        n = m.end() - m.start()
        for x in range(m.start(), m.end()):
            colors[x] = shine(r, x - m.start(), n)
    for m in re.finditer(r"(?<=\s)[↑×](?=\s)", line):
        span(m, GOOD if m.group() == "↑" else BAD)
    if last or line.lstrip().startswith("["):
        for m in KEY_RE.finditer(line):
            span(m, (KEY, True))
    if line.startswith(" ›"):
        colors = [
            (c[0], True) if isinstance(c, tuple) else (c, True) if c else (231, True)
            for c in colors
        ]
    return title_glow(line, colors)
