"""The large battle scene for tall terminals (≥ 100 × 32).

Heroes use a responsive pixel grid or a cropped classic portrait. Every zone has a large monster
drawn here with two idle frames. Up to three foes are drawn large, bigger waves fall back
to the medium sprites in two rows. Everything is a pure function of the fight frame and
the clock, like the small scene.
"""

import time

from afk_sh import arena, choreography, scenery, showcase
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
    def __init__(self, width, extra=0):
        self.extra = extra
        self.effects = False
        self.w = width
        self.ch = [[" "] * width for _ in range(ROWS + extra)]
        self.tint = [[None] * width for _ in range(ROWS + extra)]

    def put(self, y, x, text, tint):
        y += self.extra
        for i, ch in enumerate(text):
            if ch != " " and 0 <= y < len(self.ch) and 0 <= x + i < self.w:
                if self.effects and self.ch[y][x + i] in "▀▄█":
                    # Leave both halves intact when a text effect crosses a sprite.
                    old = self.tint[y][x + i]
                    bg = old[2] if isinstance(old, tuple) and len(old) == 3 else old
                    if bg not in (233, 235, 236, 237, 238) and ch not in "✦✸✹":
                        continue
                    color = tint(ch) if callable(tint) else tint
                    self.ch[y][x + i] = ch
                    self.tint[y][x + i] = (
                        color[0] if isinstance(color, tuple) else color,
                        False,
                        bg,
                    )
                    continue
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


def hero_rows(g, h, t, cast=0, large=False):
    """A colour portrait with two vertical pixels per cell in colour mode."""
    from afk_sh import battle_view

    skin = e.appearance(g, h)
    from afk_sh import forms, pixel

    if h < len(forms.NAMES) and not g.get("_classic"):
        if large:
            from afk_sh import field_art

            phase = 0 if g.get("_still") else int(t / 0.16) % 8
            uniform = g.get("uniform", {}).get(str(h), 0)
            return pixel.blocks(
                field_art.hero(
                    h, forms.current(g, h), skin, uniform, phase, 0 if g.get("_still") else cast
                )
            )
        return pixel.rows(g, h, forms.current(g, h), skin, t, (16, 18), cast)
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


def scene(g, a, f, recent, w, speed=1, now=None, height=32):
    """The battle as ROWS painted lines."""
    from afk_sh import battle_view

    now = time.monotonic() if now is None else now
    t = g["elapsed"]
    team = a["team"]
    boss = g["boss"]
    zone = (g["stage"] - 1) // 10
    large = height >= 44 and w >= 160 and not g.get("_classic")
    extra = 12 if large else 0
    if g.get("_hd"):
        from afk_sh import dots

        result = [c.Painted(" ") for _ in range(ROWS + extra)]
        result[0].dots_state = dots.snapshot(g, a, f, recent)
        for row in result:
            row.dots_area = True
        return result
    width = min(w - 2, 178 if large else 150)
    st = Stage(width, extra)
    quality = g.get("effects", "normal")
    scenery.ground(
        st.put, width, zone, t, "normal" if large and quality == "ultra" else quality, 10
    )
    if large and zone == 6 and quality != "low":
        from afk_sh import field_art

        st.blit(-10, 0, field_art.valley(width))
    tint = battle_view.TINT[zone % len(battle_view.TINT)]
    # recent hits: target -> (text, time)
    hits = {}
    for event in recent:
        if t - event.at > 0.5:
            continue
        for j, n, mark in event.hits:
            text = str(n) + mark if n < 0 else f"+{n}" if n else "MISS"
            hits[j] = (text, event.at)
    actions = choreography.actions(g, a, recent)
    recoil = {}
    for action in actions.values():
        if action.skill and action.landed and action.target >= 3 and 0 <= action.ms < 250:
            recoil[action.target] = round((3 if large else 2) * (1 - action.ms / 250))
    # heroes
    shown = [i for i in range(3) if not e.is_blank(team[i])]
    hero_x = {}
    pet = g.get("pet", -1)
    companion = pet >= 0 and g["pets"][pet]
    stride = 16 if boss or width >= 106 else 14
    if large:
        stride = 33
    for k, i in enumerate(shown):
        x = 9 + k * stride if companion else 1 + k * HERO_W
        if large:
            x = (9 if companion else 2) + k * stride
        center = x + (15 if large else HERO_W // 2)
        hero_x[i] = center
        u = team[i]
        if not f.hp[i]:
            st.put(8, center - 3, "─ × ─", c.DIM)
            st.put(12, center - 7, e.HERO[u.hero].center(HERO_W - 2), c.DIM)
            continue
        active = any(r.actor == i and t - r.at < 0.25 for r in recent)
        hurt = i in hits and hits[i][0].startswith("-") and t - hits[i][1] < 0.15
        cast = 0
        if active and quality != "low":
            age = t - next(r.at for r in reversed(recent) if r.actor == i)
            cast = (3, 3, 3, 2, 2, 1)[min(5, int(age * 24))]
        windup = any(
            r.actor == i and 0 < r.at - t < 0.22 for r in a["frames"][len(recent) : len(recent) + 3]
        )
        if windup and not active and quality != "low":
            cast = -1
        rows = [] if i in actions else hero_rows(g, u.hero, now, cast, large)
        shift = 2 if active else -1 if windup else 0
        if stride == 14 and companion:
            shift = 0
        flash = (c.BAD if t - hits[i][1] < 0.08 else 217, True) if hurt else None
        if large and flash:
            st.put(11, center - 8, "✦", flash)
            flash = None
        st.blit(10 - len(rows), x + shift, rows, flash)
        x = center - HERO_W // 2
        st.put(10, x + 4, "▁▂▂▂▂▂▁", 240)
        if active and quality != "low":
            st.put(9, x, "˙ˎ·", 246)
        st.put(11, x + 2, bar(f.hp[i], u.hp, 12), life(f.hp[i], u.hp))
        st.put(12, x + 1, e.HERO[u.hero].center(HERO_W - 2), (c.HERO[u.hero], True))
        st.put(13, x + 2, bar(f.mana[i], 100, 12), 75)
    scenery.companion(st.put, g, recent, 0, 9, now)
    # foes
    start = max(52, 10 + len(shown) * stride if companion else 52)
    if large:
        start = 110
    room = width - start - 1
    count = len(f.mobs)
    mob_x = {}
    mob_y = {}
    first = a["frames"][0].mobs
    foe = g.get("_foe")
    if boss and zone == 6 and not foe and not g.get("_classic"):
        from afk_sh import field_art, pixel

        span = 46 if large else min(22, room)
        x = start + (room - span) // 2
        mob_x[3] = x + span // 2
        hp = f.mobs[0]
        if hp:
            strike = quality != "low" and any(r.actor == 3 and t - r.at < 0.24 for r in recent)
            bear = field_art.bear(int(now / 0.16) % 8, strike, f.phase >= 2)
            if not large:
                bear = [
                    [bear[round(y * 39 / 17)][round(k * 45 / (span - 1))] for k in range(span)]
                    for y in range(18)
                ]
            rows = pixel.blocks(bear)
            st.blit(10 - len(rows), min(width - span, x + recoil.get(3, 0)), rows)
            length = min(32, span - 2)
            st.put(11, x + (span - length) // 2, bar(hp, first[0], length), c.BAD)
            st.put(12, x, e.boss_name(g["stage"]).center(span), (c.BAD, True))
        else:
            scenery.dissolve(st.put, 6, mob_x[3], t - f.at)
    elif boss:
        x = start + max(0, (room - BEAST_W) // 2)
        if quality != "low" and t < 0.42:
            x += round(9 * (1 - t / 0.42) ** 2)
        if quality != "low" and x - start > 9:
            scenery.landmark(st.put, start + (x - start - 9) // 2, zone, t)
        mob_x[3] = x + BEAST_W // 2
        hp = f.mobs[0]
        if hp:
            x = min(width - BEAST_W, x + recoil.get(3, 0))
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
            st.blit(
                3,
                x + recoil.get(j + 3, 0),
                beast_rows(zone, now, j, tint),
                (c.BAD, True) if hurt else None,
            )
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
            st.blit(y - bob + 1, x + recoil.get(j + 3, 0), rows, (c.BAD, True) if hurt else None)
            st.put(y + 5, x + 1, bar(hp, first[j], min(9, cell - 2)), life(hp, first[j]))
    moving = {}
    for i, action in actions.items():
        if i in hero_x and f.hp[i]:
            home = hero_x[i]
            target = mob_x.get(action.target, home)
            moving[i] = choreography.actor(st, g, action, home, target, large)
    st.effects = large
    # projectiles flying towards their target
    coords = {**hero_x, **mob_x}
    for event in a["frames"][len(recent) :]:
        gap = event.at - t
        if gap > 0.4 / speed:
            break
        i = event.actor
        if i < 0 or i not in coords or (i in actions and actions[i].skill and event.skill):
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

    spots = {i: (moving.get(i, x), 5) for i, x in hero_x.items()}
    spots.update({j: (x, mob_y.get(j, 6)) for j, x in mob_x.items()})
    if quality != "low":
        vfx.draw(st, a, recent, t, team, spots, (start, width - 2), zone, boss, foe, g)
    st.effects = False
    for i, x in moving.items():
        action = actions[i]
        target = action.target
        choreography.effect(
            st.put, action, x, mob_x.get(target, x), mob_y.get(target, 3 if large else 5)
        )
    caption, ink = scenery.cue(g, a, recent)
    if caption:
        st.put(-extra, (width - len(caption)) // 2, caption, (ink, True))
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
            1 - extra if large else max(0, mob_y.get(j, 2) - 1 - lift),
            min(width - len(text), coords[j] - len(text) // 2),
            text,
            color,
        )
    return st.lines()
