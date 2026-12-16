"""The large battle scene for tall terminals (≥ 100 × 32).

Heroes use the wardrobe portraits, cropped to their body; every zone has a large monster
drawn here with two idle frames. Up to three foes are drawn large, bigger waves fall back
to the medium sprites in two rows. Everything is a pure function of the fight frame and
the clock, like the small scene.
"""

import time

from afk_sh import arena, scenery, showcase
from afk_sh import colors as c
from afk_sh import engine as e

ROWS = 14
HERO_W = 16  # cropped portrait width
# Two idle frames per zone, facing left (towards the heroes). 'e' marks the eyes.
BEAST = [
    (  # Sói
        [
            "  ▲▲            ",
            " ▟██▙▄          ",
            "▐e ██████▄▄  ╱  ",
            "▀▼▄▀███████▄╱   ",
            "   ▐██████████  ",
            "   ▐▌ ▐▌  ▐▌ ▐▌ ",
            "   ▀▘ ▀▘  ▀▘ ▀▘ ",
        ],
        [
            "  ▲▲            ",
            " ▟██▙▄          ",
            "▐e ██████▄▄     ",
            "▀▼▄▀███████▄▄▄  ",
            "   ▐██████████ ╲",
            "    ▐▌▐▌  ▐▌▐▌  ",
            "    ▀▘▀▘  ▀▘▀▘  ",
        ],
    ),
    (  # Bọ đá
        [
            "    ▄▄▄▄▄▄      ",
            "  ▟█▓▓▓▓▓▓█▙    ",
            " ▐█ e    e █▌   ",
            " ▐█▓▓▄▄▄▄▓▓█▌   ",
            "▟█▌▐▓▓▓▓▓▓▌▐█▙  ",
            "▀▀ ▐▓▓▓▓▓▓▌ ▀▀  ",
            "   ▐█▌  ▐█▌     ",
            "   ▀▀▘  ▝▀▀     ",
        ],
        [
            "    ▄▄▄▄▄▄      ",
            "  ▟█▓▓▓▓▓▓█▙    ",
            " ▐█ e    e █▌   ",
            "▄▐█▓▓▄▄▄▄▓▓█▌▄  ",
            "▜█▌▐▓▓▓▓▓▓▌▐█▛  ",
            "   ▐▓▓▓▓▓▓▌     ",
            "   ▐█▌  ▐█▌     ",
            "   ▀▀▘  ▝▀▀     ",
        ],
    ),
    (  # Ma cây
        [
            " ╲│╱  ╲│╱ ╲│╱   ",
            "  ╲╲▄▄██▄▄╱╱    ",
            "   ▐█e██e█▌     ",
            "   ▐██▀▀██▌     ",
            "  ╱▐██████▌╲    ",
            " ╱ ▐██████▌ ╲   ",
            "   ▐█▌  ▐█▌     ",
            "  ╱╱╲╲  ╱╱╲╲    ",
        ],
        [
            "  ╲│╱ ╲│╱  ╲│╱  ",
            "  ╲╲▄▄██▄▄╱╱    ",
            "   ▐█e██e█▌     ",
            "   ▐██▀▀██▌     ",
            "  ╲▐██████▌╱    ",
            "   ▐██████▌     ",
            "   ▐█▌  ▐█▌     ",
            "  ╱╱╲╲  ╱╱╲╲    ",
        ],
    ),
    (  # Thủy quái
        [
            "   ▄▄████▄▄     ",
            "  ██ e  e ██    ",
            "  ██▄▄▀▀▄▄██    ",
            "   ▀██████▀     ",
            "  ╱╲╱╲╱╲╱╲╱╲    ",
            " ≈╱ ╲╱ ╲╱ ╲╱≈   ",
            "≈≈≈≈≈≈≈≈≈≈≈≈≈≈  ",
        ],
        [
            "                ",
            "   ▄▄████▄▄     ",
            "  ██ e  e ██    ",
            "  ██▄▄▀▀▄▄██    ",
            "  ╲╱▀████▀╲╱    ",
            "  ╱╲╱╲╱╲╱╲╱╲≈   ",
            " ≈≈≈≈≈≈≈≈≈≈≈≈≈≈ ",
        ],
    ),
    (  # Dơi
        [
            "▄▖          ▗▄  ",
            "█▙▄   ▄▄   ▄▟█  ",
            "▜███▄▟e▙e▄███▛  ",
            " ▀████▀▀████▀   ",
            "   ▀▀ ▼▼ ▀▀     ",
        ],
        [
            "                ",
            "      ▄▄        ",
            "     ▟e▙e▖      ",
            "▄▄▄▄▟████▙▄▄▄▄  ",
            "▜████████████▛  ",
            " ▀▀▀▀ ▼▼ ▀▀▀▀   ",
        ],
    ),
    (  # Bóng đêm
        [
            "    ▄▄▄▄▄▄      ",
            "  ▄█▀    ▀█▄    ",
            " ▐█  e  e  █▌   ",
            " ▐█   ▄▄   █▌   ",
            " ▐█  ▀▀▀▀  █▌   ",
            " ▐█▄      ▄█▌   ",
            "  ▀▄▀▄▀▄▀▄▀▄▀   ",
        ],
        [
            "                ",
            "    ▄▄▄▄▄▄      ",
            "  ▄█▀    ▀█▄    ",
            " ▐█  e  e  █▌   ",
            " ▐█   ▄▄   █▌   ",
            " ▐█▄ ▀▀▀▀ ▄█▌   ",
            "  ▄▀▄▀▄▀▄▀▄▀    ",
        ],
    ),
    (  # Gấu
        [
            " ▄▄    ▄▄       ",
            "▐██▙▄▄▟██▌      ",
            "▐█ e  e ██▄▄▄▄  ",
            "▐█▄▄▼▄▄████████▌",
            " ▀█████████████▌",
            "  ▐██▌ ▐██▌ ▐██▌",
            "  ▀▀▀  ▀▀▀  ▀▀▀ ",
        ],
        [
            " ▄▄    ▄▄       ",
            "▐██▙▄▄▟██▌      ",
            "▐█ e  e ██▄▄▄▄  ",
            "▐█▄▄▼▄▄████████▌",
            " ▀█████████████▌",
            "   ▐██▌▐██▌ ▐██▌",
            "   ▀▀▀ ▀▀▀  ▀▀▀ ",
        ],
    ),
    (  # Ưng
        [
            "╲╲╲             ",
            " ╲╲╲▄▄▄         ",
            "  ▄▟e██▙◣       ",
            " ◥████████▄▄    ",
            "   ▀▀██████▀    ",
            "  ╱╱╱ ▐▌▐▌      ",
            "      ▀▘▀▘      ",
        ],
        [
            "                ",
            "    ▄▄▄         ",
            "  ▄▟e██▙◣       ",
            "◢◥████████▄▄    ",
            "╱╱╱ ▀██████▀    ",
            "╱╱    ▐▌▐▌      ",
            "      ▀▘▀▘      ",
        ],
    ),
    (  # Kỵ sĩ
        [
            "    ▄█▄         ",
            "   ▟▀▀▀▙        ",
            "   █e═e█   ▲    ",
            "   ▜▄▄▄▛   █    ",
            " ▄▟█▓▓▓█▙▄═╪═   ",
            " █▌▐▓▓▓▌▐█ ▓    ",
            "   ▐█▌▐█▌       ",
            "   ▀▀▘▝▀▀       ",
        ],
        [
            "    ▄█▄         ",
            "   ▟▀▀▀▙   ▲    ",
            "   █e═e█   █    ",
            "   ▜▄▄▄▛   █    ",
            " ▄▟█▓▓▓█▙▄═╪═   ",
            " █▌▐▓▓▓▌▐█ ▓    ",
            "   ▐█▌▐█▌       ",
            "   ▀▀▘▝▀▀       ",
        ],
    ),
    (  # Rồng
        [
            "  ▲ ▲     ╱╲╱╲  ",
            " ▟███▙   ╱    ╲ ",
            "▐e  ███▄▏ ▁▁▁▁╱ ",
            "◥▼▼▄████▙       ",
            "   ▜█████████▄▄ ",
            "   ▐█▌ ▐█▌  ▀▀█▄",
            "   ▀▀  ▀▀      ▀",
        ],
        [
            "  ▲ ▲           ",
            " ▟███▙   ▁▁▁▁▁▁ ",
            "▐e  ███▄╲     ╱ ",
            "◥▼▼▄████▙╲╱╲╱╲╱ ",
            "   ▜█████████▄▄ ",
            "   ▐█▌ ▐█▌  ▀▀█▄",
            "   ▀▀  ▀▀      ▀",
        ],
    ),
]
BEAST_W = 16


class Stage:
    def __init__(self, width):
        self.w = width
        self.ch = [[" "] * width for _ in range(ROWS)]
        self.tint = [[None] * width for _ in range(ROWS)]

    def put(self, y, x, text, tint):
        for i, ch in enumerate(text):
            if ch != " " and 0 <= y < ROWS and 0 <= x + i < self.w:
                self.ch[y][x + i] = ch
                self.tint[y][x + i] = tint(ch) if callable(tint) else tint

    def blit(self, y, x, rows, flash=None):
        """Paste (text, colours) rows; flash recolours every drawn cell."""
        for dy, (text, tints) in enumerate(rows):
            for dx, ch in enumerate(text):
                if ch != " ":
                    self.put(y + dy, x + dx, ch, flash or tints[dx])

    def lines(self):
        out = []
        for row, tint in zip(self.ch, self.tint):
            text = "".join(row).rstrip()
            out.append(c.Painted(" " + text, [None] + tint[: len(text)]))
        return out


def hero_rows(g, h, t):
    """A hero's portrait cropped to the body: 9 rows × 16 columns."""
    from afk_sh import battle_view

    skin = e.appearance(g, h)
    rarity = battle_view.SKINS[skin]["rarity"] if skin is not None else -1
    reborn = g.get("reborn", [0] * (h + 1))[h]
    gear = showcase.gear_tints(g, h)
    uniform = g.get("uniform", {}).get(str(h), 0)
    rows = showcase.hero(h, skin, t, rarity, bare=True, reborn=reborn, gear=gear, uniform=uniform)[
        1:10
    ]
    return [(text[4:20], tints[4:20]) for text, tints in rows]


def beast_rows(zone, t, j, tint, boss=False, phase=1):
    frames = BEAST[zone % len(BEAST)]
    frame = frames[(int(t * 2.2) + j) % 2]
    blink = (t + j * 0.7) % 3.1 < 0.15
    eye = "─" if blink else "✹" if phase >= 2 else "◉" if boss else "●"
    return shaded(frame, eye, tint, BEAST_W, t, boss)


BRIGHT = "▲^╱╲ψΨ◢◣◥◤"  # horns, spikes and wing edges catch the light
DARK = "▘▝▀≈"  # feet and water sit in shadow


def shaded(frame, eye, tint, width, t, glow=False):
    """Colour a drawing: light from above, bright spikes, dark feet, eyes that glow."""
    out = []
    pulse = (231, True) if not glow or int(t * 3) % 2 else (226, True)
    for y, row in enumerate(frame):
        row = row.ljust(width)[:width].replace("e", eye)
        base = c.gradient(tint, y, len(frame))
        tints = []
        for ch in row:
            if ch == eye:
                tints.append(pulse)
            elif ch == "✹":
                tints.append((c.BAD, True))
            elif ch in BRIGHT:
                tints.append(c.shade(base, 2))
            elif ch in DARK and y >= len(frame) - 2:
                tints.append(c.shade(base, -1))
            else:
                tints.append(base)
        out.append((row, tints))
    return out


def medium_rows(zone, j, t, tint):
    from afk_sh import battle_view

    art = battle_view.BOSS_ART[zone % len(battle_view.BOSS_ART)]
    return [(r.center(11), [tint] * 11) for r in art]


def foe_name(key):
    from afk_sh import foes

    return foes.FOES[key]["name"]


def bar(v, total, size):
    n = max(0, min(size, round(v / total * size))) if total else 0
    return "━" * n + "·" * (size - n)


def life(v, total):
    share = v / total if total else 0
    return c.BAD if share <= 0.3 else 221 if share <= 0.6 else c.GOOD


def scene(g, a, f, recent, w, speed=1, now=None):
    """The battle as ROWS painted lines."""
    from afk_sh import battle_view

    now = time.monotonic() if now is None else now
    t = g["elapsed"]
    team = a["team"]
    boss = g["boss"]
    zone = (g["stage"] - 1) // 10
    width = min(w - 2, 150)
    st = Stage(width)
    quality = g.get("effects", "normal")
    scenery.ground(st.put, width, zone, t, quality, 10)
    tint = battle_view.TINT[zone % len(battle_view.TINT)]
    # recent hits: target -> (text, time)
    hits = {}
    for event in recent:
        if t - event.at > 0.5:
            continue
        for j, n, mark in event.hits:
            text = str(n) + mark if n < 0 else f"+{n}" if n else "MISS"
            hits[j] = (text, event.at)
    # heroes
    shown = [i for i in range(3) if not e.is_blank(team[i])]
    hero_x = {}
    pet = g.get("pet", -1)
    companion = pet >= 0 and g["pets"][pet]
    stride = 16 if boss or width >= 106 else 14
    for k, i in enumerate(shown):
        x = 9 + k * stride if companion else 1 + k * HERO_W
        hero_x[i] = x + HERO_W // 2
        u = team[i]
        if not f.hp[i]:
            st.put(8, x + 5, "─ × ─", c.DIM)
            st.put(12, x + 1, e.HERO[u.hero].center(HERO_W - 2), c.DIM)
            continue
        active = any(r.actor == i and t - r.at < 0.25 for r in recent)
        hurt = i in hits and hits[i][0].startswith("-") and t - hits[i][1] < 0.15
        rows = hero_rows(g, u.hero, now)
        windup = any(
            r.actor == i and 0 < r.at - t < 0.22 for r in a["frames"][len(recent) : len(recent) + 3]
        )
        shift = 2 if active else -1 if windup else 0
        st.blit(1, x + shift, rows, (c.BAD, True) if hurt else None)
        st.put(10, x + 4, "▁▂▂▂▂▂▁", 240)
        if active and quality != "low":
            st.put(9, x, "˙ˎ·", 246)
        st.put(11, x + 2, bar(f.hp[i], u.hp, 12), life(f.hp[i], u.hp))
        st.put(12, x + 1, e.HERO[u.hero].center(HERO_W - 2), (c.HERO[u.hero], True))
        st.put(13, x + 2, bar(f.mana[i], 100, 12), 75)
    scenery.companion(st.put, g, recent, 0, 9, now)
    # foes
    start = max(52, 10 + len(shown) * stride if companion else 52)
    room = width - start - 1
    count = len(f.mobs)
    mob_x = {}
    mob_y = {}
    first = a["frames"][0].mobs
    foe = g.get("_foe")
    if boss:
        x = start + max(0, (room - BEAST_W) // 2)
        if quality != "low" and t < 0.42:
            x += round(9 * (1 - t / 0.42) ** 2)
        if quality != "low" and x - start > 9:
            scenery.landmark(st.put, start + (x - start - 9) // 2, zone, t)
        mob_x[3] = x + BEAST_W // 2
        hp = f.mobs[0]
        if hp:
            crown = e.BOSS_CROWN[(g["stage"] - 1) % 10] or "♛"
            boss_tint = battle_view.boss_tint(g["stage"])
            hurt = 3 in hits and t - hits[3][1] < 0.15
            if foe:
                from afk_sh import foes

                rows = foes.big(foe, now, f.phase)
                st.blit(1, x - 1, rows, (c.BAD, True) if hurt else None)
            else:
                rows = beast_rows(zone, now, 0, (boss_tint, f.phase >= 2), True, f.phase)
                st.blit(2, x, rows, (c.BAD, True) if hurt else None)
                st.put(1, x + 3, crown * 3, (221, True))
            if f.phase >= 3:
                for k in range(6):
                    ang = (now * 3 + k) % 6
                    st.put(2 + int(ang), x - 1 if k % 2 else x + BEAST_W, "≋", (c.BAD, True))
            st.put(11, x, bar(hp, first[0], BEAST_W), c.BAD)
            title = foe_name(foe) if foe else e.boss_name(g["stage"])
            st.put(12, x - 1, title[: BEAST_W + 2].center(BEAST_W + 2), (c.BAD, True))
        else:
            scenery.dissolve(st.put, 6, x + 7, t - f.at)
    elif count <= 3 and room >= count * BEAST_W:
        gap = max(BEAST_W, room // max(1, count))
        for j, hp in enumerate(f.mobs):
            x = start + j * gap
            mob_x[j + 3] = x + BEAST_W // 2
            if not hp:
                if j + 3 in hits:
                    scenery.dissolve(st.put, 5, x + 6, t - hits[j + 3][1])
                continue
            hurt = j + 3 in hits and t - hits[j + 3][1] < 0.15
            st.blit(3, x, beast_rows(zone, now, j, tint), (c.BAD, True) if hurt else None)
            st.put(11, x + 2, bar(hp, first[j], 12), life(hp, first[j]))
    else:
        per = min(4, max((count + 1) // 2, min(count, room // 12)))
        cell = min(12, room // per)
        for j, hp in enumerate(f.mobs):
            row, col = divmod(j, per)
            x = start + col * cell
            y = row * 6
            mob_x[j + 3] = x + cell // 2
            mob_y[j + 3] = y + 2
            if y + 5 >= ROWS:
                break
            if not hp:
                if j + 3 in hits:
                    scenery.dissolve(st.put, y + 2, x + 5, t - hits[j + 3][1])
                continue
            hurt = j + 3 in hits and t - hits[j + 3][1] < 0.15
            bob = (int(now * 2) + j) % 2 if not hurt else 0
            if cell >= 11:
                rows = medium_rows(zone, j, now, tint)
            else:
                rows = [
                    (row.center(cell), [tint] * cell)
                    for row in battle_view.beast(zone, g["stage"], j)
                ]
            st.blit(y - bob + 1, x, rows, (c.BAD, True) if hurt else None)
            st.put(y + 5, x + 1, bar(hp, first[j], min(9, cell - 2)), life(hp, first[j]))
    # projectiles flying towards their target
    coords = {**hero_x, **mob_x}
    for event in a["frames"][len(recent) :]:
        gap = event.at - t
        if gap > 0.4 / speed:
            break
        i = event.actor
        if i < 0 or i not in coords:
            continue
        for j, n, _ in event.hits:
            if n > 0 or j not in coords:
                continue
            share = 1 - gap * speed / 0.4
            x = round(coords[i] + (coords[j] - coords[i]) * share)
            if i < 3:
                kit = arena.kit(team[i])
                glyph = ["▣›", "══›", "✦", "✚", "»", "◎", "╳", "❋"][kit] if event.skill else "›"
                st.put(5 + j % 3, x, glyph, (221, True) if event.skill else 252)
            else:
                st.put(6, x, "‹", c.BAD)
    from afk_sh import vfx

    spots = {i: (x, 5) for i, x in hero_x.items()}
    spots.update({j: (x, mob_y.get(j, 6)) for j, x in mob_x.items()})
    if quality != "low":
        vfx.draw(st, a, recent, t, team, spots, (start, width - 2), zone, boss, foe, g)
    caption, ink = scenery.cue(g, a, recent)
    if caption:
        st.put(0, (width - len(caption)) // 2, caption, (ink, True))
    # floating numbers
    for j, (text, at) in hits.items():
        if j not in coords:
            continue
        lift = min(1, int((t - at) * 4))
        color = (
            c.GOOD
            if text.startswith("+")
            else c.DIM
            if text == "MISS"
            else (214, True)
            if "!" in text
            else (c.BAD, True)
        )
        if "!" in text:
            text = "✦ " + text + " ✦" if t - at < 0.28 else "✦" + text + "✦"
        st.put(
            max(0, mob_y.get(j, 2) - 1 - lift),
            min(width - len(text), coords[j] - len(text) // 2),
            text,
            color,
        )
    return st.lines()
