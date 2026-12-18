"""Large pixel silhouettes for the colour battle view."""

from functools import lru_cache

from afk_sh import pixel

INK = 232


def outline(grid):
    result = [row[:] for row in grid]
    for y, row in enumerate(grid):
        for x, value in enumerate(row):
            if value is None and any(
                0 <= i < len(row) and 0 <= j < len(grid) and grid[j][i] is not None
                for i, j in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1))
            ):
                result[y][x] = INK
    return result


@lru_cache(maxsize=24)
def bear(phase, strike, rage, scale=1, paw=None):
    """Ice bear facing the party. Feet stay fixed while the shoulders rise."""
    g = pixel.Grid(46 * scale, 40 * scale)
    g.scale = scale
    g.dx = 1
    f, line = g.fill, g.line
    fur, mid, lit, snow = 60, 103, 153, 195
    ice = 210 if rage else 81
    d = (0, 0, -1, -1, -1, 0, 0, 1)[phase]
    lean = -2 if strike else 0
    if paw is not None:
        lean, rise, reach, lift = paw
        d += rise
    # Far legs
    for x in (20, 38):
        f(fur, (x - 3, 21), (x + 3, 21), (x + 2, 36), (x - 6, 36), (x - 5, 34), (x - 2, 33))
        line(mid, (x - 5, 35), (x - 1, 35))
    g.dx, g.dy = lean + 1, d
    # Shaggy back, facets of ice growing along the spine
    f(
        fur,
        (10, 14),
        (17, 9),
        (27, 11),
        (38, 14),
        (43, 20),
        (42, 28),
        (37, 27),
        (32, 29),
        (19, 28),
        (11, 26),
    )
    for x, y, r in ((18, 11, 8), (24, 12, 6), (29, 13, 8), (34, 15, 6), (38, 17, 4)):
        f(ice, (x - 4, y + 2), (x + 1, y - r), (x + 2, y + 2))
        f(snow, (x - 4, y + 1), (x + 1, y - r), (x - 1, y))
    f(mid, (15, 13), (22, 10), (36, 15), (42, 19), (41, 24), (33, 21), (29, 25), (20, 22))
    line(lit, (24, 12), (36, 16), (40, 19))
    # Broad haunch and forepaw
    g.dx, g.dy = 1, 0
    for x in (36, 18):
        step = -4 if strike and x == 18 else 0
        y = 37 + step
        u = x + step
        if paw is not None and x == 18:
            u, y = x + reach, 37 - lift
        f(
            fur,
            (x - 5 + lean, 19 + d),
            (x + 5 + lean, 20 + d),
            (x + 4, 29),
            (u + 2, y),
            (u - 7, y),
            (u - 6, y - 3),
            (u - 3, y - 5),
            (x - 5, 27),
        )
        f(
            mid,
            (x - 5 + lean, 20 + d),
            (x + 3 + lean, 21 + d),
            (x + 1, 27),
            (u, y - 4),
            (u - 3, y - 4),
            (x - 4, 26),
        )
        f(lit, (x - 4 + lean, 20 + d), (x + 1 + lean, 21 + d), (x - 3, 27))
        for k in (0, 3, 6):
            line(snow, (u - 7 + k, y), (u - 6 + k, y - 2))
    g.dx, g.dy = lean + 1, d + int(strike)
    # Ruff
    f(
        lit,
        (8, 15),
        (15, 9),
        (21, 10),
        (27, 16),
        (24, 15),
        (27, 22),
        (23, 20),
        (22, 27),
        (19, 24),
        (16, 30),
        (12, 24),
        (10, 26),
        (8, 22),
    )
    f(mid, (10, 17), (20, 13), (23, 18), (20, 17), (20, 23), (17, 21), (15, 26), (12, 21))
    # Round ears, angled brow, dark nose and open mouth
    for x in (10, 19):
        g.disk(lit, x, 11, 3)
        g.disk(fur, x, 11, 2)
    f(snow, (7, 13), (12, 10), (17, 11), (20, 15), (17, 21), (9, 22), (5, 19))
    f(lit, (15, 12), (19, 15), (16, 20), (11, 21), (11, 17))
    f(INK, (6, 19), (14, 18), (11, 24), (6, 23))
    line(161, (8, 22), (11, 21))
    f(snow, (5, 17), (10, 16), (13, 18), (8, 20), (5, 19))
    f(INK, (4, 17), (8, 17), (7, 19), (5, 19))
    line(INK, (9, 16), (14, 14), (12, 16))
    line(196 if rage else 39, (10, 16), (12, 15))
    line(231, (8, 20), (8, 21), (9, 19))
    line(231, (12, 19), (12, 20))
    return outline(g.data)


@lru_cache(maxsize=256)
def hero(h, n, skin, uniform, phase, cast):
    # Keep the costume's palette at battle scale. Tiny gear highlights merge into faces.
    return pixel.portrait(h, n, 30, 40, skin, uniform, (None,) * 4, phase, cast)


@lru_cache(maxsize=8)
def valley(width):
    """A still, low contrast skyline behind the ice encounter."""
    g = pixel.Grid(width, 40)
    g.scale = 1
    g.dx = 24 - (width - 1) / 2
    for x in range(-12, width + 28, 25):
        y = 16 + (x * 7) % 11
        g.fill(235, (x - 23, 38), (x, y), (x + 21, 38))
        g.fill(236, (x - 18, 36), (x, y), (x - 3, y + 8), (x, y + 6), (x - 6, 36))
        g.line(238, (x - 5, y + 5), (x, y), (x + 4, y + 4))
    for x in range(0, width, 6):
        y = 27 + (x * 13) % 9
        for dy, r in ((0, 1), (2, 2), (4, 3)):
            g.fill(233, (x, y + dy - 2), (x - r, y + dy + 2), (x + r, y + dy + 2))
    g.line(237, (0, 38), (width - 1, 38))
    g.line(235, (0, 39), (width - 1, 39))
    return pixel.blocks(g.data)
