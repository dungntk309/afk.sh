"""Costume and portrait layers drawn in the same joint space as the battle rig."""

import math

INK, GOLD, WHITE = 234, 221, 231
# Shadow, middle and rim tones. The face stays readable against the spell palette.
HAIR = (
    (24, 67, 153),
    (130, 215, 229),
    (53, 98, 147),
    (103, 189, 231),
    (17, 60, 141),
    (53, 97, 183),
    (60, 110, 195),
    (125, 211, 224),
    (136, 222, 230),
    (52, 160, 209),
)
GLOW = (51, 121, 215, 219, 203, 141, 159, 217, 229, 208)


def ribbons(g, h, n, cloth, d, cast):
    """Long secondary motion behind shoulders, moving out of phase with the torso."""
    f, line = g.fill, g.line
    dark, mid, lit = HAIR[h]
    length = (16, 23, 27, 32, 37)[n]
    if h in (0, 4, 6, 9):
        shade, base, rim = (52, 160, 203) if h != 6 else (24, 39, 159)
        for k in range(2):
            x = 19 - length + 7 * k
            y = 34 + 8 * k + (d if k else -d) * 1.7 - 4 * (cast == 3)
            f(
                shade,
                (20, 24),
                (9, 27),
                (x + 5, y - 4),
                (x - 3, y + 2),
                (x + 9, y),
                (x + 4, y + 5),
                (12, 32),
                (21, 30),
            )
            f(base, (18, 25), (8, 28), (x + 1, y), (x + 8, y - 1), (13, 30))
            line(rim, (18, 25), (10, 27), (x + 4, y - 3))
    elif h in (1, 3, 7, 8):
        for k in range(3):
            x = 13 - length * 0.48 - k * 2 + d
            y = 38 + 5 * k + n * 2 - 7 * (cast == 3)
            f(
                dark,
                (21, 12),
                (12, 17),
                (10, 28),
                (x, y - 6),
                (x - 4, y),
                (x + 5, y - 2),
                (18, 32),
                (22, 24),
            )
            f(mid, (18, 14), (13, 19), (12, 28), (x, y - 3), (x + 7, y - 8), (17, 29))
            line(lit, (15, 18), (12, 26), (x + 2, y - 6))
    else:
        for k in range(2 + n):
            x = 7 - 2 * k + 2 * math.cos(k + d)
            y = 23 + 6 * k + 3 * math.sin(k + d)
            g.gem(98, x, y, 3)
            g.gem(GLOW[h], x, y, 1.6)


def head(g, h, n, metal, cloth, phase, cast):
    f, line, j = g.fill, g.line, g.gem
    dark, mid, lit = HAIR[h]
    aura = GLOW[h]
    wind = math.sin(phase * math.pi / 4) * 2 - 2 * (cast == 3)
    if h in (0, 9):
        # A swept solar crest for Bram. Vex has a ridged dragon mask and hooked horns.
        if h == 0:
            f(
                52,
                (24, 15),
                (22, 6),
                (14, 4),
                (4, 10 + wind),
                (10, 10 + wind),
                (4, 17 + wind),
                (18, 12),
            )
            f(160, (23, 10), (19, 5), (14, 5), (6, 10 + wind), (13, 8 + wind), (20, 11))
            line(210, (8, 9 + wind), (15, 5), (20, 6))
        else:
            for k in range(3):
                f(
                    88,
                    (27, 17 + k * 3),
                    (15, 9 + k * 5),
                    (5 - k * 3, 5 + k * 6 + wind),
                    (14, 20 + k * 3),
                )
                line(208, (23, 15 + k * 3), (7 - k * 3, 6 + k * 6 + wind))
        base = metal if h == 0 else 60
        f(INK, (15, 15), (20, 9), (28, 9), (34, 15), (33, 24), (28, 28), (17, 24))
        f(60 if h == 0 else 52, (16, 16), (21, 10), (28, 10), (33, 15), (20, 23), (16, 21))
        f(base, (16, 16), (21, 10), (27, 10), (33, 15), (27, 14), (20, 17))
        line(WHITE, (18, 14), (22, 10), (27, 10), (30, 12))
        f(INK, (17, 18), (27, 14), (34, 16), (33, 21), (25, 23))
        f(base, (20, 20), (27, 22), (33, 20), (32, 24), (28, 27), (22, 24))
        line(GOLD, (16, 17), (27, 14), (33, 15))
        for x in (25, 27, 29, 31):
            line(INK, (x, 23), (x, 24 + (x in (27, 29))))
        line(aura, (21, 17), (26, 19), (27, 19))
        line(WHITE, (24, 18), (26, 19))
        line(aura, (30, 19), (33, 17))
        f(GOLD, (27, 14), (29, 9), (30, 15), (28, 21))
        for k in range(1 + min(n, 2)):
            x = 10 - k * 3
            f(136, (19, 19 + k), (x, 14 - k * 3), (x - 2, 7 - k * 2), (18, 14 + k))
            line(229, (19, 17 + k), (x + 1, 13 - k * 3), (x - 2, 7 - k * 2))
        if h == 9:
            for x in (21, 30):
                f(172, (x - 2, 14), (x - 6, 8), (x - 5, 1), (x + 2, 12))
                line(229, (x - 3, 10), (x - 5, 1))
            line(208, (22, 22), (28, 25), (33, 21))
        j(aura, 17, 19, 2)
    else:
        # Three-quarter portrait, brow and eye highlights separated by a dark contour.
        f(dark, (14, 23), (15, 13), (21, 8), (29, 9), (34, 14), (32, 28), (26, 24), (17, 33))
        if h in (1, 7):
            f(180, (22, 22), (11, 16), (16, 24), (22, 25))
            line(229, (13, 18), (20, 21))
        face = 17 if h == 5 else 223
        f(173 if h != 5 else 54, (19, 16), (30, 13), (33, 18), (32, 24), (27, 28), (19, 24))
        f(face, (21, 15), (30, 13), (32, 18), (32, 23), (28, 26), (23, 25), (21, 22))
        for x in (25, 31):
            line(INK, (x - 2, 19), (x, 20))
            if phase != 6 or cast:
                line(INK, (x, 20), (x, 22))
                line(aura if h in (4, 5) else dark, (x - 1, 20), (x - 1, 22))
                g.dot(WHITE, *g.point(x - 1, 20))
            else:
                line(INK, (x - 2, 21), (x, 21))
        line(173, (27, 24), (29, 24))
        f(
            mid,
            (13, 16),
            (18, 9),
            (26, 8),
            (32, 11),
            (35, 17),
            (30, 15),
            (28, 19),
            (26, 14),
            (20, 21),
            (20, 29),
            (15, 23),
        )
        f(lit, (14, 16), (19, 10), (27, 9), (31, 12), (24, 11), (18, 17), (21, 12))
        line(dark, (24, 12), (18, 21), (18, 26))
        line(lit, (20, 19), (24, 14))
        if h == 1:
            f(22, (11, 26), (14, 12), (24, 6), (31, 10), (35, 16), (27, 12), (18, 16), (14, 28))
            line(121, (13, 21), (17, 14), (26, 11), (34, 15))
            f(157, (17, 14), (9, 10 + wind), (5, 3 + wind), (14, 7))
        if h == 2:
            f(
                17,
                (7, 15),
                (16, 9),
                (15, 3),
                (7, 6 + wind),
                (13, 0),
                (24, 2),
                (33, 12),
                (40, 14),
                (36, 17),
                (21, 14),
            )
            f(55, (12, 14), (20, 4), (11, 4 + wind), (16, 1), (24, 3), (31, 12))
            line(141, (10, 14), (25, 11), (38, 15))
            line(GOLD, (15, 10), (26, 8), (30, 11))
            j(215, 24, 10, 2)
        if h == 3:
            g.arc(GOLD, 24, 7, 11, 185, 350)
            for k in range(5):
                j(229, 14 + 5 * k, 6 - 3 * math.sin(k * 0.785), 1.5)
            f(231, (17, 19), (9, 14), (7, 8), (15, 12))
            j(218, 17, 17, 3)
        if h == 4:
            f(INK, (19, 23), (27, 21), (33, 23), (30, 29), (22, 28))
            line(203, (21, 23), (27, 22), (32, 23))
            for k in range(3):
                f(60, (22, 13), (10 - 3 * k, 12 + k * 5 + wind), (18, 7 + k * 4))
                line(141, (18, 9 + k * 4), (10 - 3 * k, 12 + k * 5 + wind))
        if h == 5:
            f(54, (10, 29), (12, 13), (24, 4), (31, 10), (36, 19), (26, 13), (20, 20), (19, 30))
            line(141, (15, 27), (17, 16), (26, 11), (35, 18))
            g.arc(183, 22, 9, 6, 110, 310)
            j(121, 26, 12, 2)
        if h == 6:
            for k in range(4):
                f(103, (18, 18 + k * 3), (6, 14 + k * 4 + wind), (11, 21 + k * 4), (15, 24 + k * 3))
                line(195, (7, 15 + k * 4 + wind), (16, 18 + k * 3))
            for x in (14, 28):
                f(153, (x, 13), (x - 2, 2), (x + 7, 11))
                f(60, (x + 1, 10), (x, 5), (x + 4, 10))
            line(51, (23, 22), (24, 24))
        if h == 7:
            for k in range(5):
                a = k * 1.257
                j(211, 17 + 4 * math.cos(a), 13 + 4 * math.sin(a), 3)
            j(229, 17, 13, 2)
            f(114, (18, 11), (13, 2), (19, 5), (21, 11))
        if h == 8:
            for k in range(4):
                x = 6 + k * 2
                f(229, (17, 21), (x, 13 - k * 2), (x, 8 - k * 2), (20, 16))
                line(WHITE, (x, 8 - k * 2), (18, 17))
            line(GOLD, (17, 15), (27, 13), (32, 15))
            j(51, 27, 14, 2)
        j(GOLD, 19, 24, 1.5)
    if n >= 2:
        line(GOLD, (17, 26), (23, 29), (29, 27))
        j(aura, 23, 29, 2)
    if n >= 3:
        for k in range(3):
            j(229, 19 + 6 * k, 6 - (k == 1) * 3, 2 if n == 3 else 3)
    if n == 4:
        for k in (-1, 1):
            line(GOLD, (24 + k * 9, 6), (24 + k * 16, 0), (24 + k * 14, 7))
            j(aura, 24 + k * 16, 0, 2)
        j(WHITE, 25, 3, 1.5)


def cuirass(g, h, n, armor, trim, cloth):
    f, line, j = g.fill, g.line, g.gem
    gem = GLOW[h]
    broad = h in (0, 6, 9)
    f(INK, (16, 30), (31, 30), (28, 40), (22, 43), (18, 38))
    for k in range(3):
        y = 30 + k * 3
        w = (8 if broad else 6) - k
        f(
            armor if k != 1 else cloth,
            (24 - w, y),
            (24, y + 2),
            (24 + w, y),
            (24 + w - 1, y + 3),
            (24, y + 5),
            (25 - w, y + 3),
        )
        line(trim, (24 - w, y), (24, y + 3), (24 + w, y))
    if h in (1, 4, 6):
        f(94, (14, 27), (17, 27), (30, 40), (28, 41))
        line(180, (16, 28), (29, 41))
    if h in (2, 3, 5, 7):
        for k in range(3):
            j(gem, 24, 33 + 3 * k, 1.3)
        line(GOLD, (18, 38), (23, 41), (29, 38))
    if h in (8, 9):
        for k in (-1, 1):
            f(trim, (24, 34), (24 + 10 * k, 27), (24 + 7 * k, 34), (24, 38))
    for s in (-1, 1):
        x = 24 + s * 9
        w = 4 + n * 0.6 + int(broad)
        f(INK, (x - s * 4, 31), (x, 25), (x + s * w, 28), (x + s * w, 33), (x, 35))
        f(armor, (x - s * 3, 31), (x, 26), (x + s * w, 28), (x + s * (w - 1), 31), (x, 34))
        line(WHITE, (x - s * 2, 29), (x, 26), (x + s * (w - 1), 28))
        line(trim, (x, 34), (x + s * (w - 1), 31))
        if n >= 1:
            j(gem, x + s * 2, 30, 1.8)
    j(INK, 24, 32, 3.4)
    j(gem, 24, 32, 2.3)
    j(WHITE, 24, 31, 1)
