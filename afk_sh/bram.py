"""Bram, Northern Star. Layered pixel art on the shared 48 x 72 rig."""

import math

NAVY, FOLD, RED, RUBY = 17, 60, 88, 161
GOLD, SUN, ICE, WHITE, DARK = 179, 229, 51, 231, 234


def mantle(g, phase, cast, cloth):
    # Each strip trails its neighbour. The collar stays on the shoulders.
    extra = min(12, max(0, g.w / g.scale - 48) / 2)
    t = phase * math.pi / 4
    for i in range(3):
        top = 23 + i * 3
        edge = 58 + i * 4

        def seam(k):
            u = k / 12
            wave = math.sin(t - 5 * u + i)
            return (
                20
                + i * 3
                - (16 - i + extra) * u
                - (3 + extra * 0.4) * math.sin(math.pi * u)
                + u * (wave * 2 - max(cast, 0)),
                top + (edge - top) * u + u * (3 * math.cos(t - 4 * u + i) - max(cast, 0)),
            )

        spine = [seam(k) for k in range(13)]

        def strip(a, b, color):
            g.fill(
                color,
                *[(x + a, y) for x, y in spine],
                *[(x + b, y - 6 * k / 12) for k, (x, y) in reversed(list(enumerate(spine)))],
            )

        strip(0, 12, RED)
        strip(0, 9, cloth if i == 1 else NAVY)
        strip(2, 4, FOLD if i != 1 else RUBY)
        if g.scale >= 1:
            g.line(GOLD, *[(x + 1, y) for x, y in spine[5:11]])
            x, y = spine[10]
            g.gem(SUN, x + 2, y, 1)
    g.arc(GOLD, 25, 22, 17, 184, 357)
    for i in range(7):
        a = math.radians(198 + 24 * i + 3 * math.sin(t))
        r = 18 + math.cos(t + i) * 1.2
        x, y = 25 + r * math.cos(a), 22 + r * math.sin(a)
        size = 3 if i == 3 else 2
        g.gem(GOLD, x, y, size)
        g.gem(WHITE if (phase + i) % 8 == 0 or cast == 3 else ICE, x, y, size - 1)
    for i in range(4):
        x = 5 if i < 2 else 43
        y = 14 + 10 * (i % 2) + 2 * math.sin(t + i)
        g.gem(117, x, y, 2)
        g.dot(WHITE, *g.point(x, y))


def helm(g, metal, phase, cast):
    f, line = g.fill, g.line
    f(FOLD, (19, 20), (28, 20), (28, 27), (23, 29), (17, 25))
    line(RUBY, (16, 24), (23, 27), (28, 26))
    line(GOLD, (17, 25), (23, 28), (28, 27))
    f(DARK, (17, 16), (20, 12), (26, 11), (32, 15), (32, 23), (29, 26), (19, 23))
    f(103, (18, 16), (21, 13), (26, 12), (31, 15), (28, 21), (18, 20))
    f(metal, (19, 16), (23, 13), (26, 12), (31, 15), (25, 14))
    f(WHITE, (23, 13), (26, 12), (29, 14))
    f(DARK, (20, 18), (26, 15), (32, 16), (31, 21), (25, 21))
    f(metal, (21, 19), (30, 20), (31, 24), (28, 25), (22, 23))
    line(GOLD, (18, 18), (26, 15), (31, 16))
    if g.scale >= 1:
        for x in (24, 26, 28, 30):
            line(NAVY, (x, 21), (x, 22 + (x >= 26)))
        line(WHITE, (23, 19), (30, 20), (31, 23))
        g.gem(GOLD, 20, 19, 2)
    if g.h == 40:
        for x in (25, 29):
            line(NAVY, (x, 21), (x, 23))
    line(WHITE if cast == 3 or phase == 2 else ICE, (24, 18), (28, 17), (31, 18))


def shield(g, metal, cast, phase):
    # Local origin follows the left wrist.
    x, y = 11, 41
    g.fill(metal, (2, 35), (12, 29), (21, 34), (18, 47), (10, 56), (3, 46))
    g.fill(NAVY, (4, 36), (12, 31), (19, 35), (16, 46), (10, 53), (5, 45))
    g.fill(24, (5, 36), (12, 32), (10, 51), (6, 45))
    if g.scale >= 1:
        g.line(SUN, (2, 35), (12, 29), (21, 34))
        g.line(GOLD, (5, 37), (9, 35), (11, 36), (15, 34), (18, 36))
        g.line(GOLD, (6, 44), (9, 46), (10, 50), (12, 46), (16, 43))
    r = 5 + max(0, cast) // 2
    g.gem(ICE, x, y, r)
    g.line(WHITE, (x - r, y), (x + r, y))
    g.line(WHITE, (x, y - r), (x, y + r))
    g.gem(WHITE if phase == 3 else ICE, 12, 31, 1.5)


def blade(g, metal, cast, phase, angle=None):
    # Rotate about the palm. The point rests on the ground between casts.
    if angle is None:
        angle = (0, 0.10, 0.19, 0.25, -0.25)[cast]
    c, s = math.cos(angle), math.sin(angle)

    def p(u, v):
        return 37 + u * c + v * s, 42 + v * c - u * s

    def shape(color, *pts):
        g.fill(color, *[p(*pt) for pt in pts])

    shape(103, (-2, 5), (2, 5), (2, 21), (0, 27), (-2, 21))
    shape(WHITE, (0, 6), (2, 6), (1, 21), (0, 26))
    g.line(ICE if cast else 153, p(0, 7), p(0, 23))
    g.line(metal, p(0, -2), p(0, 6))
    shape(metal, (-5, 7), (-4, 5), (0, 4), (4, 5), (5, 7), (0, 6))
    g.gem(ICE, *p(0, 5), 1.5)
    if cast == 3:
        g.arc(117, 37, 42, 7, 22, 76)
        g.arc(WHITE, 37, 42, 6, 30, 65)
    elif not cast:
        g.gem(WHITE, *p(-1, 8 + phase * 2), 1)


def enemy_effects(fight, now=None):
    """Timed battle overlays. Slot -1 denotes a party-wide Elin buff."""
    from afk_sh import arena

    frames, team = fight["frames"], fight["team"]
    for index, (name, element) in fight.get("casts", {}).items():
        if index >= len(frames) or frames[index].actor not in range(3):
            continue
        frame = frames[index]
        start = round(frame.at * 1000)
        if now is not None and now < start:
            continue
        unit = team[frame.actor]
        if unit.hero not in (0, 2, 3):
            continue
        act = next((a for a in unit.acts if a[0] == name), None)
        if not act:
            continue
        fx = dict(act[6])
        if unit.hero == 3 and (fx.get("buff") or fx.get("shield")):
            end = start + round(fx.get("shield", 30)) * 100
            if now is None or now < end:
                yield -1, 5 if fx.get("shield") else 2, start, end, []
        if not element or not act[2] or (now is not None and now >= start + 3140):
            continue
        # Practice can override just the element. Give it a short visual tail
        # without implying extra damage or changing enemy turn order.
        length = 650
        if element == 1 and fx.get("burn"):
            length = 3000
        elif element == 2 and fx.get("freeze"):
            length = round(fx["freeze"]) * 100
        elif element == 3:
            length = max(650, round(fx.get("stun", 0)) * 100)
        for target in dict.fromkeys(j for j, n, _ in frame.hits if j >= 3 and n < 0):
            if fx.get("mark") and (now is None or now < start + 3000):
                yield target, 4, start, start + 3000, []
            if unit.hero != 0 and not fx.get(("", "burn", "freeze", "stun")[element]):
                continue
            end = start + length
            pulses = []
            for k in range(index + 1, len(frames)):
                event = frames[k]
                at = round(event.at * 1000)
                if at > end:
                    break
                if not any(j == target and n < 0 for j, n, _ in event.hits):
                    continue
                if element == 1 and event.actor == frame.actor and event.skill == "Cháy":
                    pulses.append(at)
                    if len(pulses) == 3:
                        end = at + 140
                        break
                if (element == 2 and event.actor in range(3)
                        and event.skill not in ("Cháy", "Độc", "Chảy máu")
                        and arena.kit(team[event.actor]) in (0, 1, 4, 6)):
                    end = at
                    break
            if now is None or now < end:
                yield target, element, start, end, pulses
