"""Indexed pixel sprites. Draw on a 48 x 72 design grid at the target resolution."""

import math
from functools import lru_cache

from afk_sh import colors as c
from afk_sh import config

# Armour, cloth, magic
DYES = [
    (153, 160, 51),
    (71, 29, 192),
    (105, 54, 215),
    (255, 80, 229),
    (61, 160, 203),
    (97, 23, 121),
    (110, 24, 159),
    (107, 211, 217),
    (222, 172, 230),
    (60, 88, 209),
]
INK = 234
GOLD = 221


class Grid:
    def __init__(self, w, h, headroom=0):
        self.slim = bool(headroom)
        self.turn = None
        self.tuck = 0
        self.headroom = headroom
        self.data = [[None] * w for _ in range(h + headroom)]
        self.scale = h / 72
        self.w, self.h = w, h + headroom
        self.dx = self.dy = 0

    def point(self, x, y):
        x, y = x + self.dx - 24, y + self.dy
        if self.turn:
            # Transform the joint and contour coordinates before rasterisation.
            co, si = self.turn
            x, y = x * co - (y - 37) * si, 37 + x * si + (y - 37) * co - 9 * (1 - co)
        return round(x * self.scale + (self.w - 1) / 2), round(y * self.scale + self.headroom)

    def dot(self, color, x, y):
        if 0 <= x < self.w and 0 <= y < self.h:
            self.data[y][x] = color

    def line(self, color, *points):
        x, y = self.point(*points[0])
        for p in points[1:]:
            u, v = self.point(*p)
            n = max(abs(u - x), abs(v - y), 1)
            for i in range(n + 1):
                self.dot(color, round(x + (u - x) * i / n), round(y + (v - y) * i / n))
            x, y = u, v

    def fill(self, color, *points):
        pts = [self.point(*p) for p in points]
        edges = list(zip(pts, pts[1:] + pts[:1]))
        for y in range(min(p[1] for p in pts), max(p[1] for p in pts)):
            cuts = sorted(
                round(x + (y - j) * (u - x) / (v - j))
                for (x, j), (u, v) in edges
                if min(j, v) <= y < max(j, v)
            )
            for a, b in zip(cuts[::2], cuts[1::2]):
                for x in range(a, b + 1):
                    self.dot(color, x, y)
        self.line(color, *points, points[0])

    def gem(self, color, x, y, r):
        self.fill(color, (x, y - r), (x + r * 0.75, y), (x, y + r), (x - r * 0.75, y))
        if r >= 3 and self.scale >= 1:
            self.line(c.shade(color, 1), (x, y - r + 1), (x - r * 0.6, y), (x, y))
            self.line(231, (x - 1, y), (x + 1, y))

    def disk(self, color, x, y, r):
        self.fill(color, *[(x + r * math.cos(a / 8), y + r * math.sin(a / 8)) for a in range(51)])

    def arc(self, color, x, y, r, a=0, b=360):
        self.line(
            color,
            *[
                (x + r * math.cos(math.radians(i)), y + r * math.sin(math.radians(i)))
                for i in range(a, b + 1, 6)
            ],
        )


def field_crest(g, h, helm, cloth, light, d):
    """Distinct field gear for the second breakthrough. Keep it above the shoulders."""
    fill, line, gem = g.fill, g.line, g.gem
    if h == 1:
        # A quiver seen over the left shoulder and a long feather in the hood.
        for x in (4, 10):
            line(180, (x, 9), (x + 9, 31))
            fill(114, (x, 6), (x + 5, 10), (x + 5, 17), (x, 13))
        fill(helm, (19, 15), (10, 3), (18, 6), (24, 13))
        line(light, (11, 4), (21, 14))
    elif h == 2:
        # The mage trades the apprentice's cap for a broad, tilted brim.
        fill(helm, (2, 16), (14, 8), (24, 10), (35, 9), (45, 13), (28, 15), (12, 20))
        fill(99, (10, 13), (20, 4), (30, 5), (24, 14))
        line(229, (2, 16), (13, 18), (26, 14), (45, 13))
        gem(light, 12, 13, 3)
    elif h == 3:
        for x in (6, 13):
            fill(153, (x, 6), (x + 5, 17), (x + 3, 31), (x - 3, 24))
            line(231, (x, 6), (x + 3, 18), (x + 1, 26))
        gem(225, 10, 19, 5)
    elif h == 4:
        fill(cloth, (21, 14), (12, 4), (2, 5 + d), (9, 9), (4, 16 + d), (13, 11))
        line(203, (21, 14), (12, 5), (3, 5 + d))
        fill(helm, (15, 17), (17, 3), (22, 12), (33, 5), (31, 17), (25, 13))
    elif h == 5:
        fill(54, (16, 13), (17, 4), (23, 9), (29, 3), (31, 14), (24, 10))
        gem(light, 23, 9, 3)
        for side in (-1, 1):
            x = 24 + side * 19
            fill(54, (24 + side * 6, 22), (x, 5), (x, 15), (24 + side * 10, 28))
            line(141, (x, 5), (x, 16), (24 + side * 10, 28))
            gem(light, x, 12, 2)
    elif h == 6:
        # Wolf pelt with two tall ears, snout and a single visible eye.
        fill(67, (10, 24), (9, 3), (19, 10), (31, 9), (37, 14), (32, 17), (20, 16), (16, 27))
        fill(153, (11, 6), (18, 13), (13, 18))
        line(231, (15, 20), (19, 14), (31, 16), (36, 14))
        gem(51, 26, 12, 2)
    elif h == 7:
        for x, y in ((7, 15), (14, 7), (25, 5), (32, 9)):
            gem(65, x, y, 6)
            gem(211, x, y, 4)
            gem(229, x, y, 1)
            line(107, (x, y + 4), (20, 17))
    elif h == 8:
        fill(178, (19, 17), (13, 3), (23, 9), (28, 2), (30, 14))
        line(230, (15, 6), (23, 12), (28, 4))
    elif h == 9:
        fill(130, (18, 24), (3, 18), (7, 16), (2, 9), (18, 15))
        line(208, (3, 10), (12, 17), (4, 18), (17, 23))


def legend(g, h, light, d):
    """Class-specific silhouettes for the legendary tier, behind the head and shoulders."""
    fill, line, gem = g.fill, g.line, g.gem
    if h == 0:
        # A high pair of silver pinions instead of the captain's low horns.
        for side in (-1, 1):
            for i in range(3):
                x = 24 + side * (16 + i * 3)
                y = 2 + i * 7
                fill(153, (24 + side * 7, 28), (x, y), (x - side * 2, y + 10), (24 + side * 10, 32))
                line(231, (24 + side * 7, 28), (x, y))
                line(GOLD, (x - side * 2, y + 10), (24 + side * 10, 32))
    elif h == 1:
        fill(189, (20, 2), (9, 11), (7, 23), (13, 34), (21, 40), (9, 35), (2, 25), (2, 13), (10, 5))
        line(231, (20, 2), (8, 7), (2, 15), (2, 25), (9, 35))
        gem(229, 12, 18 + d, 4)
    elif h == 2:
        for x, y in ((6, 18), (16, 7), (31, 6), (42, 13)):
            line(105, (23, 24), (x, y))
            gem(147, x, y + d, 5)
            gem(231, x, y + d, 2)
    elif h == 3:
        for side in (-1, 1):
            x = 24 + side * 19
            fill(225, (22, 36), (x, 8), (x - side * 2, 23), (x + side * 3, 20), (x, 38))
            line(231, (x, 8), (x - side * 2, 23), (x + side * 3, 20))
    elif h == 4:
        for i in range(4):
            fill(
                61 if i % 2 else 98,
                (22, 34),
                (2 + i * 4, 6 + i * 3 + d),
                (5 + i * 4, 25),
                (1 + i * 4, 23),
                (8 + i * 4, 38),
            )
            line(141, (2 + i * 4, 6 + i * 3 + d), (8 + i * 4, 29))
    elif h == 5:
        for x, y in ((6, 19), (13, 7), (32, 7), (41, 16)):
            line(141, (x, y), (24, 32))
            gem(54, x, y + d, 6)
            gem(light, x, y + d, 3)
    elif h == 6:
        for x, y in ((4, 15), (10, 4), (17, 10), (34, 6), (41, 13)):
            fill(75, (x, y), (x + 6, 28), (min(45, x + 10), 40), (x, 34))
            line(195, (x, y), (x, 34))
    elif h == 7:
        for side in (-1, 1):
            x = 24 + side * 18
            fill(29, (24, 38), (x, 7), (x - side * 2, 20), (x + side * 3, 19), (x, 35))
            line(113, (x, 7), (24, 38))
            for i in range(3):
                gem(218, x - side * i * 4, 12 + i * 5 + d, 4)
    elif h == 9:
        for side in (-1, 1):
            x = 24 + side * 21
            fill(88, (24, 33), (x - side * 3, 6), (x, 30), (x - side * 6, 24), (x - side * 5, 35))
            line(208, (24, 33), (x - side * 3, 6), (x, 30))


def mantle(g, h, n, cloth, light, d, cast, dragon):
    fill, line, gem = g.fill, g.line, g.gem
    shadow = c.shade(cloth, -1)
    if n == 1:
        if h == 1:
            fill(29, (18, 21), (3, 10 + d), (6, 20 + d), (12, 24))
            line(114, (4, 12 + d), (16, 22))
            gem(192, 8, 17 + d, 2)
        if h in (4, 5):
            fill(cloth, (20, 25), (9, 13 + d), (2, 13 + d), (6, 19), (2, 21), (14, 22))
            line(light, (3, 14 + d), (10, 15 + d), (15, 20))
        # Short, single-sided travelling mantle.
        fill(shadow, (20, 25), (10, 26), (3, 39 + d), (11, 36), (15, 43))
        fill(cloth, (20, 25), (11, 23), (4, 34 + d), (12, 31))
        line(light, (5, 34 + d), (11, 31), (15, 32))
    elif n == 2:
        # A single long, broad, windswept field cloak.
        fill(shadow, (20, 23), (32, 26), (36, 61), (19, 54), (2, 60 + d), (6, 41))
        fill(cloth, (18, 24), (19, 40), (2, 58 + d), (7, 39))
        line(c.shade(cloth, 1), (16, 28), (9, 40), (5, 51 + d))
        line(GOLD, (2, 58 + d), (18, 52), (31, 57))
    elif n == 3:
        # The two outer panels flare out and expose the legs between them.
        for side in (-1, 1):
            x = 24 + side * 21
            fill(
                shadow,
                (24, 26),
                (24 + side * 13, 32),
                (x, 53 + d),
                (x - side * 5, 50),
                (x, 63 + d),
                (24, 47),
            )
            fill(cloth, (24 + side * 10, 32), (x, 53 + d), (24 + side * 11, 44))
            line(GOLD, (24 + side * 9, 52), (x, 63 + d), (x - side * 5, 50))
            gem(light, x - side * 3, 54 + d, 2)
    elif n == 4:
        # Leave open space below the floating sacred emblems.
        for side in (-1, 1):
            x = 24 + side * 20
            fill(shadow, (24, 33), (x, 24), (x - side * 5, 36), (x, 48 + d), (24, 41))
            line(light, (24, 40), (x, 48 + d), (x - side * 5, 36))
            gem(light, x, 57 - d, 3)
    if (h == 8 and n >= 2) or (h == 3 and n == 4):
        for side in (-1, 1):
            for i in range((1, 2, 3)[n - 2]):
                x = 24 + side * (16 + 3 * (n - 2) - i)
                y = 18 - 7 * (n - 2) + i * 10 + d
                base = 24 + side * (8 if n == 4 else 2)
                fill(
                    230 if h == 8 else light,
                    (base, 33 + i * 3),
                    (x, y),
                    (x - side * 2, y + 9),
                    (base, 40 + i * 3),
                )
                line(GOLD, (base, 33 + i * 3), (x, y))
                if n == 4:
                    gem(231, x, y, 2)
    if n == 3:
        legend(g, h, light, d)
        if h in (2, 3):
            for side in (-1, 1):
                gem(light, 24 + side * 17, 5 + d, 3)
                line(229, (24 + side * 17, 6 + d), (24 + side * 20, 16))
    if h == 9 and n >= 3:
        line(130, (25, 44), (7, 60), (3, 53), (7, 45))
        for i in range(5):
            gem(208, 5 + i * 3, 57 - i * 2, 3)
    if n < 4:
        return
    if h == 0:
        for a in (0, 180):
            g.arc(GOLD, 24, 25, 21, a + 15, a + 150)
            g.arc(178, 24, 25, 19, a + 35, a + 155)
            gem(light, 5 if a else 43, 25, 3)
            if dragon:
                for i in range(4):
                    gem(214, 6 + i * 3 if a else 42 - i * 3, 19 - i * 3 if a else 31 + i * 3, 2)
    elif h == 1:
        for s in (-1, 1):
            line(229, (24, 19), (24 + s * 11, 12), (24 + s * 14, 3))
            line(GOLD, (24 + s * 12, 10), (24 + s * 18, 8), (24 + s * 20, 4))
            gem(light, 24 + s * 14, 3, 2)
    elif h == 2:
        g.arc(208, 29, 11, 10)
        g.arc(227, 29, 11, 9)
        g.disk(INK, 29, 11, 8)
        gem(231, 37, 6, 2)
    elif h == 3:
        g.arc(GOLD, 24, 22, 20)
        for x in (9, 16, 24, 32, 39):
            gem(225, x, 11 + abs(24 - x) // 2, 7)
    elif h == 4:
        fill(54, (15, 13), (21, 31), (12 + d, 49), (1, 54), (8, 32), (5, 23))
        fill(98, (2, 14), (9, 6), (15, 11), (12, 22), (5, 25))
        fill(INK, (2, 15), (11, 13), (9, 21), (3, 21))
        line(203, (3, 17), (8, 16))
        line(203, (6, 23), (10, 24))
        line(99, (15, 13), (5, 23), (8, 32), (2, 49))
    elif h == 7:
        for x in range(5, 42, 5):
            y = 9 + abs(18 - x) // 2
            line(94, (18, 35), (x, y))
            gem(29, x, y + 3, 8)
            gem(107, x, y, 6)
            gem(light, x - 2, y - 1, 3)
    elif h == 9:
        fill(54, (14, 37), (8, 27), (1, 24), (7, 16), (3, 4), (14, 15), (20, 10), (16, 29))
        line(208, (2, 23), (10, 25), (6, 27))
        gem(220, 9, 19, 2)
    for i in range(4):
        gem(light, 3 + i * 13, 10 + (i * 17 + d * 2 + cast * 3) % 48, 1 + i % 2)


def relic(g, h, n, metal, light, cast, d, left=False, draw_hand=None):
    fill, line, gem = g.fill, g.line, g.gem
    x = 38
    if n == 0:
        if h == 1:
            line(137, (31, 26), (36, 38), (31, 51), (31, 26))
        elif h in (2, 3, 5, 7, 8, 9):
            line(137, (35, 55), (39, 29))
            gem(light, 39, 28, 3)
        else:
            fill(metal, (35, 43), (39, 41), (43, 53))
            line(231, (36, 43), (43, 53))
        return
    if h == 0 and n in (2, 3, 4):
        if n == 2:
            fill(metal, (36, 43), (40, 43), (45, 65), (41, 61))
            line(231, (38, 44), (45, 65))
        else:
            fill(metal, (36, 38), (42, 37), (44, 10), (40, 17))
            line(231, (36, 38), (44, 10))
            line(light, (39, 36), (44, 15))
            if n == 4:
                for y in (17, 25, 33):
                    gem(light, 42, y + d, 2)
        line(GOLD, (34, 40), (44, 40))
        gem(light, 39, 40, 3)
        return
    if h == 1:
        if g.h == 40:
            # Keep the bowstring and upper limb clear of the face.
            line(INK, (36, 17), (42, 26), (42, 47), (36, 58))
            line(GOLD, (35, 17), (40, 25), (41, 38), (40, 49), (35, 58))
            line(180, (35, 17), draw_hand, (35, 58))
            line(137, (36, 38), (41, 38))
        else:
            line(metal, (27, 17), (35, 25), (36, 38), (35, 49), (27, 58))
            line(230, (27, 17), draw_hand, (27, 58))
        line(light, draw_hand, (44, 38))
        if n >= 3 and g.h != 40:
            g.arc(light, 16, 38, 21, -54, 54)
    elif h in (2, 3, 5, 7, 8, 9):
        line(137, (x - 3, 65), (x, 20))
        line(metal, (x - 2, 65), (x + 1, 20))
        if h in (8, 9):
            fill(metal, (x, 6), (x + 3, 18), (x, 24), (x - 3, 18))
            line(231, (x, 7), (x - 2, 18))
            if h == 9:
                line(light, (x - 5, 13), (x - 4, 22), (x, 24), (x + 4, 22), (x + 5, 13))
        else:
            g.arc(metal, x, 18 + d, 5)
            gem(light, x, 18 + d, 3 + cast)
            if h == 3:
                line(231, (x, 10), (x, 26))
            if h == 7:
                for s in (-1, 1):
                    gem(71, x + 4 * s, 24, 4)
    elif h == 6:
        a = 9 if left else x
        line(137, (a - 2, 50), (a, 27))
        fill(metal, (a - 6, 23), (a, 27), (a + 5, 23), (a + 6, 34), (a, 30), (a - 6, 34))
        line(light, (a - 6, 24), (a - 6, 34))
    else:
        a, s = (10, -1) if left else (x, 1)
        y = 59 - 5 * cast if h == 0 else 30 - 3 * cast
        fill(metal, (a - 2, 44), (a + 2, 42), (a + 6 * s, y))
        line(light if n >= 3 else 231, (a, 44), (a + 6 * s, y))
        line(GOLD, (a - 4, 45), (a + 4, 41))
        gem(light, a, 43, 2)


def crest(g, h, n, helm, cloth, light, d):
    fill, line, gem = g.fill, g.line, g.gem
    dark = c.shade(helm, -1)
    if h in (0, 8, 9):
        if h == 0 and n in (1, 3):
            fill(cloth, (24, 14), (19, 9), (8, 10 + d), (2, 15 + d), (10, 5), (21, 5), (26, 12))
            line(c.shade(cloth, 1), (5, 10 + d), (12, 6), (18, 6), (24, 10))
            if n >= 3:
                fill(cloth, (24, 11), (14, 3), (6, 5), (1, 10 + d), (10, 8), (5, 18 + d), (19, 10))
                line(c.shade(cloth, 1), (2, 10 + d), (9, 5), (15, 4), (23, 10))
                line(c.shade(cloth, -1), (6, 16 + d), (14, 9), (21, 10))
        if h == 0 and n == 2:
            fill(cloth, (20, 15), (18, 6), (24, 2), (28, 8), (26, 15))
            line(231, (21, 12), (20, 7), (24, 3))
        if n == 4:
            for x in (18, 24, 30):
                gem(GOLD, x, 8 if x != 24 else 5, 4)
                gem(light, x, 8 if x != 24 else 5, 2)
        if n == 2 or (h != 0 and n >= 3):
            for x, s in ((19, -1), (30, 1)):
                fill(helm, (x, 21), (x + 7 * s, 7), (x + 6 * s, 15), (x, 24))
                line(GOLD, (x, 20), (x + 7 * s, 7))
        fill(dark, (18, 21), (19, 14), (25, 11), (31, 15), (31, 23), (26, 27), (19, 24))
        fill(helm, (18, 19), (20, 14), (25, 12), (31, 16), (31, 18))
        line(231, (19, 17), (22, 14), (26, 13))
        fill(INK, (20, 18), (32, 18), (31, 22), (22, 21))
        line(light, (23, 19), (26, 20))
        line(light, (30, 20), (31, 19))
        line(GOLD, (27, 13), (28, 23))
        if g.scale >= 1:
            line(231, (21, 16), (25, 14), (27, 14))
            line(dark, (18, 18), (23, 17), (27, 18))
            line(light, (23, 19.5), (26, 20.5))
            line(helm, (23, 22), (28, 24), (31, 22))
            for x in (25, 27, 29):
                line(INK, (x, 23), (x, 25))
            line(231, (23, 19), (24, 19))
        if n >= 3:
            gem(light, 27, 15, 2)
        return
    hair = (180, 179, 98, 230, 60, 54, 153, 211)[h]
    fill(hair, (16, 34), (17, 17), (24, 11), (31, 15), (32, 32), (26, 26), (20, 30))
    fill(INK if h in (4, 5) else 223, (20, 17), (30, 16), (30, 23), (26, 26), (21, 23))
    fill(c.shade(hair, 1), (17, 20), (21, 13), (31, 15), (24, 20), (25, 16), (19, 25))
    line(light if h in (4, 5) else INK, (24, 21), (25, 21))
    line(light if h in (4, 5) else INK, (29, 21), (30, 21))
    if g.scale >= 1 and h not in (4, 5):
        fill(180, (21, 20), (23, 18), (22, 24), (20, 23))
        line(229, (23, 23), (25, 24), (28, 24))
        line(173, (26, 24), (27, 24))
        line(180, (23, 19), (25, 19.5))
        line(180, (28, 19.5), (30, 19))
        line(180, (22, 23), (25, 25), (27, 25))
        line(180, (27, 23), (28, 23))
        for x in (25, 30):
            line(INK, (x - 2, 20), (x, 20), (x, 22))
            line(231, (x - 1, 21), (x - 1, 22))
            line(60, (x, 21), (x, 22))
            line(INK, (x - 0.5, 20.5), (x - 0.5, 21.5))
            line(231, (x - 1, 20.5), (x - 1, 20.5))
        line(c.shade(hair, -1), (18, 29), (21, 20), (23, 18))
        line(c.shade(hair, 1), (17, 23), (18, 29))
    if h == 2 and n in (0, 2, 3, 4):
        if n == 3:
            line(GOLD, (17, 16), (24, 11), (31, 16))
            gem(light, 24, 11, 3)
    elif h == 2:
        fill(helm, (10, 18), (18, 13), (15, 3), (27, 8), (32, 15), (37, 17), (24, 16))
        line(GOLD, (11, 18), (24, 16), (35, 17))
        if n:
            gem(208, 15, 5, 4)
    elif h in (1, 4, 5):
        fill(helm, (15, 27), (19, 14), (25, 10), (32, 17), (23, 15))
        if h == 1 and n >= 2:
            fill(light, (18, 19), (9, 12), (15, 21))
        if h == 4 and n:
            fill(103, (22, 23), (31, 22), (26, 27))
        if h == 5 and n >= 2:
            fill(60, (12, 18), (20, 26), (31, 25), (36, 20), (30, 32), (16, 30))
    elif h == 3 and n >= 1:
        g.arc(GOLD, 25, 10, 6)
    elif h == 6 and n >= 1:
        for x in (18, 30):
            fill(helm, (x, 18), (x - 2, 8), (x + 4, 15))
    if n and h in (3, 7):
        gem(light, 18, 16, 4)
    if n >= 3:
        gem(GOLD, 21, 16, 2)


def regalia(g, h, n, off, cloth, light, d, cast, dragon):
    fill, line, gem = g.fill, g.line, g.gem
    if h == 0:
        x = 12 + cast
        split = 3 if n == 4 and not cast else 0
        if not n:
            g.disk(off, x, 39, 9)
            g.disk(24, x, 39, 7)
            g.arc(67, x, 39, 6, 180, 330)
            gem(off, x, 39, 3)
        elif n == 2:
            fill(off, (4, 27), (19, 29), (19, 53), (11, 59), (4, 54))
            fill(24, (6, 30), (17, 31), (17, 52), (11, 56), (6, 52))
            line(GOLD, (11, 31), (11, 53))
            line(GOLD, (6, 37), (17, 37))
            gem(231, 11, 37, 3)
        elif n == 3:
            for r, color in ((11, GOLD), (9, 25), (7, 67)):
                g.disk(color, 12, 39, r)
            for side in (-1, 1):
                fill(
                    229,
                    (12, 25),
                    (12 + side * 3, 36),
                    (23 if side == 1 else 1, 39),
                    (12 + side * 3, 42),
                    (12, 53),
                )
            gem(light, 12, 39, 4)
        else:
            for s in (-1, 1):
                a = x + s * split
                fill(off, (a, 29), (a + 8 * s, 33), (a + 7 * s, 43), (a, 52))
                fill(24, (a, 31), (a + 6 * s, 34), (a + 5 * s, 42), (a, 49))
                line(67, (a, 31), (a + 6 * s, 34), (a + 5 * s, 37))
            if dragon:
                g.arc(GOLD, x, 39, 5)
                gem(208, x, 39, 4)
            else:
                line(GOLD, (x - 5, 39), (x + 5, 39))
                line(GOLD, (x, 33), (x, 46))
                gem(light if n >= 3 else 229, x, 39, 3 + cast)
        if dragon and n in (2, 3):
            g.disk(130, x, 39, 5)
            gem(214, x, 39, 4)
    if not n:
        return
    if h in (1, 4):
        for i in range(1 + (n >= 2)):
            y = 24 + 8 * i + d
            fill(cloth, (23, 26), (11, y - 3), (1, y + 3), (10, y), (20, 29))
        if h == 4 and n >= 3:
            for x in (10, 13, 16):
                gem(60, x, 30, 4)
    if h == 2 and n >= 2:
        fill(130, (3, 32 + d), (9, 35 + d), (16, 32 + d), (14, 40 + d), (9, 42 + d), (4, 40 + d))
        line(229, (3, 32 + d), (9, 35 + d), (16, 32 + d))
        gem(light, 9, 36 + d, 2)
    if h == 3 and n >= 3:
        for x in (10, 16, 23, 30, 36):
            gem(225, x, 65 - abs(23 - x) // 3, 4)
    if h == 5:
        line(off, (12, 39), (8, 42), (8, 48))
        gem(light, 8, 49, 5)
        if n >= 3:
            for i in range(10):
                g.arc(off, 7 + 3 * i, 40 + round(10 * math.sin(i / 3)), 1)
    if h == 6:
        line(230, (20, 42), (22, 48), (24, 42))
        if n >= 2:
            for i in range(5):
                gem(153, 11 + i * 2, 30 + i % 2, 4)
        if n == 4:
            fill(110, (3, 35), (7, 26), (6, 19), (12, 24), (17, 21), (16, 32), (9, 37))
            line(231, (3, 35), (9, 32), (14, 33))
            gem(51, 9, 29, 2)
    if h == 7 and n >= 3:
        line(71, (8, 45), (4, 33), (12, 24))
        for x, y in ((6, 30), (9, 41), (11, 25)):
            gem(light, x, y, 3)
    if h == 8:
        line(GOLD, (18, 16), (15, 5), (23, 12))
    if h == 9:
        for i in range(4):
            gem(208, 18 + 3 * i, 26 + i % 2, 2)


# Eight breathing poses and a short action. The wind-up shifts weight onto
# the back foot, then the leading foot plants before the torso moves forward.
ACTION = (0, 0, 0, 0, 0, 0, 0, 0, -1, -1, 2, 3, 3, 2, 1, 0)


def preview_pose(t, h):
    tick = int(t / 0.16 + 1e-6) % len(ACTION)
    return tick % 8, ACTION[(tick + 3 * h) % len(ACTION)]


def limb(g, a, b, wide, narrow, base, edge):
    """Tapered sleeve or greave, with a dark seam and a lit outer edge."""
    x, y = a
    u, v = b
    length = max(1, math.hypot(u - x, v - y))
    nx, ny = (v - y) / length, (x - u) / length

    def rim(r):
        return (x - nx * r, y - ny * r), (u - nx * r * narrow / wide, v - ny * r * narrow / wide)

    outer, inner = rim(wide), rim(-wide)
    g.fill(INK, *outer, *reversed(inner))
    g.fill(base, *rim(wide - 0.6), *reversed(rim(0.6 - wide)))
    g.line(edge, *rim(wide - 1))


def legs(g, n, armor, trim, lift, lean, cast, kneel):
    shade = c.shade(armor, -1)
    for side in (-1, 1):
        front = side > 0
        home = 23 + side * (6, 7, 8, 7, 9)[n]
        stride = (0, 1, 3, 4, -1)[cast] if front else 0
        up = 2 if front and cast in (-1, 1) else 0
        ankle = home + stride
        floor = 68 - up
        knee = home + (2 if front else 1) + lean + max(0, lift // 2)
        y = 54 + lift // 2
        if kneel and not front:
            knee, y, ankle = 18, 64, 10
        if kneel and front:
            knee, ankle = 35, 34
        hip = (23 + side * 4 + lean, 43 + lift)
        if g.slim:
            # Keep the supporting foot grounded until takeoff.
            tuck = g.tuck
            knee += (6 if front else 1) * tuck
            y -= (12 if front else 6) * tuck
            ankle -= (6 if front else 9) * tuck
            floor -= (14 if front else 12) * tuck
            limb(g, hip, (knee, y), 3.05, 2.1, 60 if not front else 103, shade)
            limb(g, (knee, y), (ankle, floor - 3), 2.64, 1.72, shade, armor)
            g.fill(
                INK,
                (ankle - 2.6, floor - 5),
                (ankle + 1.8, floor - 5),
                (ankle + 5, floor - 2),
                (ankle + 5, floor + 1),
                (ankle - 2.6, floor + 1),
            )
            g.fill(
                shade,
                (ankle - 1.8, floor - 4),
                (ankle + 1.3, floor - 4),
                (ankle + 4.2, floor - 1),
                (ankle - 1.8, floor - 1),
            )
            g.line(armor, (ankle - 1, floor - 4), (ankle + 1, floor - 4), (ankle + 3.6, floor - 2))
            g.line(trim, (ankle - 2, floor - 5), (ankle + 1.6, floor - 5))
            g.gem(INK, knee, y, 3.15)
            g.gem(armor, knee, y, 2.4)
            g.line(231, (knee - 1.4, y), (knee, y - 1.6))
            continue
        limb(g, hip, (knee, y), 4, 3, 60 if not front else 103, shade)
        limb(g, (knee, y + 1), (ankle, floor - 4), 3.7, 2.6, shade, armor)
        g.fill(
            INK,
            (ankle - 3, floor - 5),
            (ankle + 2, floor - 5),
            (ankle + 7, floor - 2),
            (ankle + 7, floor + 1),
            (ankle - 4, floor + 1),
        )
        g.fill(
            shade,
            (ankle - 3, floor - 5),
            (ankle + 2, floor - 5),
            (ankle + 6, floor - 2),
            (ankle + 6, floor),
            (ankle - 3, floor),
        )
        g.line(armor, (ankle - 2, floor - 4), (ankle + 1, floor - 4), (ankle + 5, floor - 2))
        g.line(trim, (ankle - 3, floor - 5), (ankle + 2, floor - 5))
        if g.scale >= 1:
            # Separate the shin plate, ankle strap and toe cap.
            g.line(INK, (ankle - 3, floor - 7), (ankle + 2, floor - 7))
            g.line(trim, (ankle - 2, floor - 6), (ankle, floor - 6))
            g.line(INK, (ankle + 3, floor - 3), (ankle + 2, floor - 1))
            g.line(armor, (ankle + 3, floor - 1), (ankle + 6, floor - 1))
        g.gem(INK, knee, y, 4.7)
        g.gem(armor, knee, y, 3.6)
        if g.scale >= 1:
            g.line(231, (ankle + 3, floor - 2), (ankle + 5, floor - 2))
            g.line(INK, (ankle - 3, floor), (ankle + 6, floor))
            g.line(trim, (knee - 3, y), (knee, y + 2), (knee + 3, y))
            g.line(231, (knee - 2, y - 1), (knee, y - 3))


def arm(g, shoulder, hand, armor, trim):
    # Bend the arm between the shoulder and the grip, with two equal links.
    x, y = shoulder
    u, v = hand
    dx, dy = u - x, v - y
    dist = max(math.hypot(dx, dy), 1)
    bend = math.sqrt(max(0, 7.6**2 - dist**2 / 4))
    # Keep the elbow below the shoulder even when the leading hand rises.
    elbow = ((x + u) / 2 - dy * bend / dist, (y + v) / 2 + dx * bend / dist)
    shade = c.shade(armor, -1)
    if g.slim:
        limb(g, shoulder, elbow, 2.45, 1.85, shade, armor)
        g.disk(INK, *elbow, 2.1)
        limb(g, elbow, hand, 2.4, 1.65, armor, c.shade(armor, 1))
        g.line(trim, (u - 1.5, v - 1.7), (u + 1.5, v - 1.7))
        return
    limb(g, shoulder, elbow, 3.4, 2.6, shade, armor)
    g.disk(INK, *elbow, 2.9)
    g.disk(103, *elbow, 1.8)
    limb(g, elbow, hand, 3.3, 2.4, armor, c.shade(armor, 1))
    g.line(trim, (u - 2, v - 2), (u + 2, v - 2))


def glove(g, x, y, armor):
    if g.slim:
        g.fill(
            INK,
            (x - 2.3, y - 1.8),
            (x + 1.7, y - 2),
            (x + 2.2, y + 1.6),
            (x, y + 2.7),
            (x - 2.2, y + 1.5),
        )
        g.fill(
            c.shade(armor, -1), (x - 1.4, y - 1), (x + 1, y - 1), (x + 1, y + 1.3), (x - 1, y + 1)
        )
        g.line(armor, (x - 1, y), (x + 1, y))
        g.dot(231, *g.point(x - 1, y - 1))
        return
    g.fill(INK, (x - 3, y - 2), (x + 2, y - 2), (x + 3, y + 2), (x + 1, y + 4), (x - 2, y + 3))
    g.fill(c.shade(armor, -1), (x - 2, y - 1), (x + 1, y - 1), (x + 2, y + 2), (x - 1, y + 2))
    if g.scale >= 1:
        g.line(armor, (x - 2, y), (x + 1, y))
        g.line(armor, (x - 1, y + 1.5), (x + 1, y + 1.5))
        g.line(231, (x - 2, y - 1), (x - 1, y - 1))
        g.line(armor, (x + 2, y - 1), (x + 2, y + 1))
        if g.scale >= 2:
            for offset in (-1.5, 0, 1.5):
                g.dot(231, *g.point(x + offset, y - 0.5))
                g.dot(INK, *g.point(x + offset, y + 0.5))
            g.line(INK, (x + 1, y + 1), (x + 2, y))
            g.line(armor, (x + 1.5, y + 1.5), (x + 2.5, y + 0.5))


@lru_cache(maxsize=512)
def sprite(h, n, w, height, skin, uniform, gear, phase, cast, kneel=False, *, pose=None, prop=None):
    from afk_sh import showcase

    g = Grid(w, height, headroom=48 if pose is not None else 0)
    if pose is not None:
        # The viewer offsets this transparent margin below the feet.
        g.data.extend([[None] * w for _ in range(12)])
        g.h += 12
        g.tuck = pose.tuck
        if pose.turn:
            g.turn = math.cos(pose.turn), math.sin(pose.turn)
    fill, line, gem = g.fill, g.line, g.gem
    body, cloth, light = DYES[h]
    if n == 0:
        body = c.shade(body, -1)
    elif n == 3:
        cloth = (124, 61, 57, 183, 88, 54, 25, 29, 130, 52)[h]
    elif n == 4:
        body = (195, 157, 208, 230, 160, 99, 117, 218, 229, 130)[h]
        cloth = (24, 30, 52, 80, 53, 23, 25, 71, 94, 54)[h]
    trim = GOLD if n >= 2 else c.shade(body, 1)
    if skin is not None:
        spec = showcase.hero_parts(h, skin)
        body, trim = spec["main"], spec["accent"]
        if config.cosmetics["skins"][skin]["rarity"] == 2:
            cloth = c.shade(trim, -1)
    if uniform in showcase.UNIFORMS:
        cloth, trim, _ = showcase.UNIFORMS[uniform]
    armor, helm, weapon, off = [
        c.RARITY[r] if r is not None else base for r, base in zip(gear, (body, body, trim, trim))
    ]
    north_star = h == 0 and n == 4 and skin is None
    if north_star:
        # Silver plate stays visible beneath rarity-coloured trim and jewels.
        trim, armor, helm = armor if gear[0] is not None and not uniform else trim, 153, 189
    shade = c.shade(armor, -1)
    d = (0, 1, 2, 2, 1, 0, -1, -1)[phase]
    breath = (0, -0.5, -1, -0.5, 0, 0.5, 1, 0.5)[phase]
    # (0, recovery, settle, impact, anticipation)
    lean = (0, 0, 1, 2, -1)[cast]
    lift = 6 if kneel else breath + (0, 0, 1, 1, 2)[cast] - (h == 5 and n == 4) * 2
    if pose is not None:
        lean, lift = pose.lean, breath + pose.drop
    g.dy = lift
    if north_star:
        from afk_sh import bram

        bram.mantle(g, phase, cast, cloth if uniform else bram.NAVY)
    else:
        mantle(g, h, n, cloth, light, d, max(0, cast), skin == 1)
    if g.slim:
        from afk_sh import portraits

        portraits.ribbons(g, h, n, cloth, d, cast)
    g.dy = 0
    if h == 5 and n == 4:
        for i in range(3):
            x = 16 + 8 * i
            fill(97, (x - 5, 42), (x + 5, 42), (x + 4, 55), (x - 6 + d, 68), (x, 54))
            line(light, (x + 2, 51), (x + 1, 56), (x - 5 + d, 65))
    else:
        legs(g, n, armor, trim, lift, lean, cast, kneel)
    g.dx, g.dy = lean, lift
    robe = h in (2, 3, 5, 7)
    hem = (49, 51, 54, 52, 54)[n] if robe else (45, 46, 48, 46, 49)[n]
    if robe:
        fill(
            shade,
            (17, 39),
            (30, 39),
            (35, hem + 6),
            (28, hem - 3),
            (23, 47),
            (17, hem + 7),
            (11, hem + 5),
        )
        line(trim, (11, hem + 4), (16, hem + 5), (20, hem - 3))
    else:
        fill(shade, (17, 39), (30, 39), (33, hem), (25, hem - 3), (14, hem))
    fill(armor, (19, 41), (25, 41), (21, hem - 3), (13, hem - 1))
    fill(cloth, (22, 41), (28, 41), (29, hem + 2), (24, hem + 5), (20, hem + 1))
    line(trim, (20, hem), (24, hem + 4), (29, hem + 1))
    if height >= 72:
        fill(c.shade(cloth, -1), (23, 44), (24, hem + 3), (28, hem + 1), (27, 45))
        line(trim, (22, 44), (20, hem), (24, hem + 4), (29, hem + 1), (28, 46))
        line(trim, (13, hem - 2), (18, hem - 3))
        for i in range(3):
            line(shade, (15 + i, hem - 4), (19 + i, 44))
    if h == 7 and n >= 2:
        for x in range(14, 36, 5):
            gem(71, x, 51, 7)
    if n >= 3:
        for y in range(47, hem, 5):
            gem(light, 24, y, 2)
    fill(shade, (14, 27), (32, 26), (29, 43), (18, 43))
    fill(armor, (15, 28), (31, 27), (29, 33), (25, 36), (16, 33))
    if height >= 72:
        fill(c.shade(armor, 1), (17, 28), (24, 27), (22, 32), (19, 31))
        fill(shade, (25, 35), (29, 28), (30, 32))
        for y in (34, 38):
            fill(armor, (19, y - 1), (24, y + 2), (24, y + 4), (20, y + 2))
        line(INK, (18, 41), (30, 41))
        line(INK, (18, 43), (30, 43))
    if not n:
        fill(cloth, (15, 27), (20, 26), (30, 39), (28, 42))
        line(180, (15, 27), (28, 42))
    if n == 2:
        fill(cloth, (17, 28), (29, 28), (27, 42), (20, 42))
        line(trim, (17, 28), (25, 34), (29, 28))
    for y in (31, 35, 39) if n >= 3 else ():
        line(trim, (18, y), (25, y + 3), (30, y))
    line(94, (17, 42), (30, 42))
    gem(GOLD, 24, 42, 2)
    # Hand targets drive both the elbows and the held items.
    hands = {}
    for s in (-1, 1):
        x = 23 + s * 9
        if s > 0:
            reach = (37, 37, 38, 39, 35)[cast] - lean
            wrist = (42, 41, 38, 34, 39)[cast] + d * 0.6
            if h == 1:
                reach = (36, 36, 37, 38, 33)[cast] - lean
                wrist = (38, 37, 35, 33, 39)[cast] + d * 0.5
        else:
            reach = 10 + (0, 1, 2, 3, -1)[cast]
            wrist = (42, 42, 39, 36, 39)[cast] - d * 0.6
            if h in (2, 3, 5, 7):
                reach = (8, 8, 7, 6, 10)[cast]
                wrist = (43, 41, 37, 32, 40)[cast] - d * 0.6
            if h == 1 and n:
                reach = (12, 14, 20, 24, 10)[cast]
                wrist = (42, 41, 37, 33, 40)[cast]
        if pose is not None:
            reach, wrist = pose.right if s > 0 else pose.left
        a = reach
        hands[s] = (reach, wrist)
        arm(g, (x, 30), (reach, wrist), armor, trim)
        if n == 0:
            continue
        r = (0, 4, 6, 7, 5)[n] + (h == 6)
        if g.slim:
            r *= 0.8
        fill(armor, (x - r, 32), (x - 3, 26), (x + 2, 25), (x + r, 31), (x, 34))
        line(trim, (x - r, 32), (x, 34), (x + r, 31))
        line(c.shade(armor, 1), (x - 3, 27), (x + 1, 26))
        if height >= 72:
            fill(shade, (x - r, 31), (x + 2, 29), (x + r, 31), (x, 33))
            line(231, (x - 3, 27), (x + 1, 26))
            line(INK, (x - r, 33), (x, 35), (x + r, 32))

        if n >= 3:
            gem(light, x, 30, 2)
        if h == 3 and n >= 2:
            gem(225, a, wrist + 3, 6)
    if n >= 1:
        gem(light, 25, 31, 2 + (n >= 3))
    if height >= 72:
        fill(cloth, (17, 23), (23, 25), (31, 23), (30, 28), (25, 30), (19, 28))
        line(trim, (17, 25), (24, 29), (30, 27))
        if n >= 3:
            for side in (-1, 1):
                for i in range(5):
                    gem(GOLD, 24 + side * (4 + 2 * i), 34 - i * i / 3, 1)
    if g.slim:
        portraits.cuirass(g, h, n, armor, trim, cloth)
    # Neck, chin and brow move independently from the chest.
    fill(INK, (20, 21), (28, 21), (28, 26), (24, 28), (19, 26))
    line(trim, (20, 26), (24, 28), (28, 26))
    g.dx = lean + (0, 0.5, 0.5, 0, 0, -0.5, -0.5, 0)[phase]
    g.dy = max(
        -1, lift - 1 + (0.5, 0, -0.5, 0, 0.5, 0, -0.5, 0)[phase] + (0.5 if cast == -1 else 0)
    )
    if g.slim:
        portraits.head(g, h, n, helm, cloth, phase, cast)
    elif north_star:
        bram.helm(g, helm, phase, cast)
    else:
        crest(g, h, n, helm, cloth, light, d)
    if n == 2 and not g.slim:
        field_crest(g, h, helm, cloth, light, d)
    if not g.slim and h not in (0, 8, 9) and phase == 6 and not cast:
        face = INK if h in (4, 5) else 223
        for x in (25, 30):
            fill(face, (x - 2, 20), (x, 20), (x, 22), (x - 2, 22))
            line(103 if h in (4, 5) else 94, (x - 2, 21), (x, 21))
    # Translate equipment around the grip, so hands never drift away on a cast.
    rx, ry = hands[1]
    g.dx = lean + rx - (36 if h == 1 else 37)
    g.dy = lift + ry - (38 if h == 1 else 42)
    if prop is None and n and h in (8, 9):
        g.dy = max(-4, g.dy)
    lx, ly = hands[-1]
    draw_hand = (36 + lx - rx, 38 + ly - ry)
    hand_drawn = False
    if prop is not None:
        hand_drawn = prop(g, h, pose, weapon, phase, cast, n)
    elif north_star:
        bram.blade(g, weapon, cast, phase)
    else:
        relic(g, h, n, weapon, light, max(0, cast), d, draw_hand=draw_hand)
    g.dx, g.dy = lean, lift
    if prop is None and h in (4, 6) and n:
        g.dx += lx - 10
        g.dy += ly - 42
        relic(g, h, n, weapon, light, max(0, cast), d, left=True)
        g.dx, g.dy = lean, lift
    if h == 5:
        g.dx += lx - 8
        g.dy += ly - 42
    if h == 0:
        g.dx += lx - 10
        g.dy += ly - 42
    if north_star:
        bram.shield(g, off, cast, phase)
    else:
        regalia(g, h, n, off, cloth, light, d, int(cast > 1), skin == 1)
    g.dx, g.dy = lean, lift
    if h in (2, 3, 5, 7) and cast > 1:
        gem(light, lx, ly - 6, cast + 1)
        line(231, (lx - 2, ly - 6), (lx + 2, ly - 6))
    if not hand_drawn:
        glove(g, rx, ry, armor)
    if h != 0:
        glove(g, lx, ly, armor)
    g.dx = 0
    if skin is not None:
        gem(trim, 20, 25, 2)
        if config.cosmetics["skins"][skin]["rarity"] == 2:
            for i in range(4):
                a = (i + phase / 4) * math.pi / 2
                gem(trim, 24 + 20 * math.cos(a), 32 + 26 * math.sin(a), 1.5)
    for rarity, (x, y) in zip(gear, ((38, 38), (25, 31), (24, 15), (12, 38))):
        if rarity is not None and rarity >= 4:
            gem(
                231 if phase == 1 else c.MYTHIC[phase * 3 % len(c.MYTHIC)] if rarity == 5 else GOLD,
                x,
                y,
                1 + int(phase == 1),
            )
    if height <= 24:
        # Restore high-contrast landmarks lost when sampling a face only 3 pixels tall.
        g.dx = lean
        line(INK, (20, 25), (28, 25))
        line(light if h in (0, 4, 5, 8, 9) else INK, (24, 19), (26, 19))
        if not (h == 5 and n == 4):
            for side in (-1, 1):
                k = 23 + side * (6, 7, 8, 7, 9)[n]
                if side > 0:
                    k += (0, 1, 3, 4, -1)[cast]
                g.dx = g.dy = 0
                line(shade, (k - 2, 59), (k + 2, 59))
                line(trim, (k - 2, 63), (k + 2, 63))
            g.dx, g.dy = lean, lift
        if n >= 1:
            gem(GOLD, 24, 31, 1)
        if n >= 2:
            line(trim, (10, 31), (16, 29))
        if n >= 3:
            gem(light, 24, 42, 1)
        if n == 4:
            gem(231, 24, 5, 2)
    if height >= 72:
        # Narrow ink edge and bevels where a plate meets a different material.
        raw = g.data
        result = [row[:] for row in raw]
        shadow = {k: c.shade(k, -1) for k in (armor, helm, cloth, trim, shade)}
        for y, row in enumerate(raw[1:-1], 1):
            for x, ink in enumerate(row[1:-1], 1):
                above, below, left, right = raw[y - 1][x], raw[y + 1][x], row[x - 1], row[x + 1]
                if ink is None:
                    if any(v is not None for v in (above, below, left, right)):
                        result[y][x] = INK
                elif (
                    not g.slim
                    and ink in shadow
                    and (ink != below and ink == above or ink != right and ink == left)
                ):
                    result[y][x] = shadow[ink]
        return result
    return g.data


@lru_cache(maxsize=256)
def portrait(h, n, w, height, skin, uniform, gear, phase, cast, kneel=False):
    """Fit the battle rig and its props inside a fixed terminal panel."""
    from afk_sh import motion

    ms = {-1: -160, 0: 1000, 1: 125, 2: 65, 3: -30}[cast]
    rig = motion.sample(h, ms)
    if kneel:
        rig = rig._replace(drop=6, tuck=0.7)
    # Leave room for the raised arms, crown and angled props before framing.
    scale = {18: 16, 40: 36}.get(height, height)
    full = max(w, scale * 2 + 8)
    grid = sprite(
        h, n, full, scale, skin, uniform, gear, phase, cast, kneel, pose=rig, prop=motion.prop
    )
    end = 48 + scale
    top = next((y for y, row in enumerate(grid) if any(v is not None for v in row)), 48)
    start = min(top, end - height)
    rows = grid[start:end]
    if len(rows) > height:
        rows = [rows[round(i * (len(rows) - 1) / (height - 1))] for i in range(height)]
    cols = [x for x, col in enumerate(zip(*rows)) if any(v is not None for v in col)]
    if not cols:
        return [[None] * w for _ in range(height)]
    left, right = cols[0], cols[-1] + 1
    origin = min(left, max(right - w, (full - w) // 2))
    if right - left <= w:
        return [row[origin : origin + w] for row in rows]
    # Compress only the overhanging sides, keeping the face centred.
    mid = full // 2
    indices = [
        round(left + (mid - left) * x / (w // 2))
        if x < w // 2
        else round(mid + (right - 1 - mid) * (x - w // 2) / max(1, w - 1 - w // 2))
        for x in range(w)
    ]
    return [[row[x] for x in indices] for row in rows]


def rows(g, h, n, skin, t, size=(24, 24), cast=0, kneel=False):
    from afk_sh import showcase

    gear = showcase.gear_tints(g, h)
    parts = tuple(gear.get(k) for k in ("armor", "helm", "weapon", "off"))
    uniform = g.get("uniform", {}).get(str(h), 0)
    if g.get("_still"):
        phase, cast = 0, 0
    elif g.get("_motion_preview") and g.get("effects") != "low":
        phase, cast = preview_pose(t, h)
    else:
        phase = int(t / 0.16) % 8
    grid = portrait(h, n, *size, skin, uniform, parts, phase, cast, kneel)
    return blocks(grid)


def blocks(grid):
    """Pack two pixel rows into foreground/background terminal cells."""
    out = []
    for upper, lower in zip(grid[::2], grid[1::2]):
        chars = []
        colors = []
        for a, b in zip(upper, lower):
            if a is None or b is None or a == b:
                chars.append(
                    " "
                    if a is None and b is None
                    else "▄"
                    if a is None
                    else "▀"
                    if b is None
                    else "█"
                )
                colors.append(b if a is None else a)
            else:
                chars.append("▀")
                colors.append((a, False, b))
        out.append(("".join(chars), colors))
    return out
