"""Key poses for terminal combat and the dot viewer. Coordinates are relative to the torso."""

import math
from typing import NamedTuple


class Pose(NamedTuple):
    lean: float
    drop: float
    left: tuple
    right: tuple
    angle: float
    draw: float
    tuck: float = 0
    turn: float = 0


# milliseconds from contact, torso x/y, left and right grip, angle, string tension
KEYS = (
    (
        (-340, 0, 0, 10, 42, 41, 38, 2.42, 0),
        (-250, -1, 1, 12, 39, 42, 35, 2.68, 0),
        (-180, -3, 3, 13, 37, 39, 31, 3.18, 0),
        (-140, -1, 1, 10, 38, 41, 30, 3.02, 0),
        (-95, 2, 0, 8, 40, 45, 29, 2.43, 0),
        (-55, 4, 2, 7, 41, 46, 32, 1.84, 0),
        (-10, 5, 3, 7, 42, 45, 37, 1.12, 0),
        (45, 3, 2, 8, 42, 43, 40, 0.98, 0),
        (105, 1, 1, 9, 42, 43, 40, 1.59, 0),
        (185, 0, 0, 10, 42, 41, 38, 2.42, 0),
    ),
    (
        (-340, 0, 0, 15, 39, 37, 38, 0, 0),
        (-270, 0, 1, 23, 32, 41, 31, 0, 0.35),
        (-185, -2, 1, 14, 29, 46, 29, 0, 1),
        (-150, -2, 1, 14, 29, 46, 29, 0, 1),
        (-110, 1, 0, 9, 30, 46, 29, 0, 0),
        (-35, 2, 0, 8, 32, 44, 30, 0, 0),
        (145, 0, 0, 15, 39, 37, 38, 0, 0),
    ),
    (
        (-340, 0, 0, 8, 43, 37, 42, 0, 0),
        (-245, -2, 2, 19, 34, 36, 35, -0.12, 0),
        (-175, -2, 0, 14, 31, 39, 27, 0.06, 0),
        (-115, 2, -1, 6, 35, 44, 29, 0.65, 0),
        (-55, 3, 0, 4, 38, 45, 33, 0.98, 0),
        (25, 2, 1, 7, 39, 43, 36, 0.79, 0),
        (165, 0, 0, 8, 43, 37, 42, 0, 0),
    ),
    # Elin raises the lotus, then opens the left palm.
    (
        (-340, 0, 0, 9, 39, 42, 39, 0.68, 0),
        (-250, -1, 2, 20, 34, 38, 36, 0.03, 0),
        (-170, 0, 0, 19, 27, 39, 26, 0.06, 0),
        (-90, 1, -1, 9, 22, 42, 25, 0.37, 0),
        (10, 2, 0, 6, 31, 42, 31, 0.48, 0),
        (160, 0, 0, 9, 39, 42, 39, 0.68, 0),
    ),
    # Kael crosses both arms and springs forward.
    (
        (-340, 0, 0, 11, 40, 40, 38, 1.13, 0),
        (-240, -2, 4, 24, 33, 23, 37, 2.2, 0),
        (-150, 0, 5, 26, 33, 24, 31, 2.48, 0),
        (-80, 5, 2, 9, 34, 46, 27, 1.74, 0),
        (5, 6, 4, 2, 38, 46, 35, 0.92, 0),
        (165, 0, 0, 11, 40, 40, 38, 1.13, 0),
    ),
    # Nox draws the orb inward before sending it forward.
    (
        (-340, 0, 0, 8, 41, 38, 36, 0.18, 0),
        (-230, -2, 2, 18, 37, 30, 36, -0.2, 0),
        (-150, -2, -1, 21, 30, 36, 29, 0.05, 0),
        (-80, 2, -2, 9, 28, 44, 28, 0.54, 0),
        (5, 3, -1, 6, 38, 46, 33, 0.86, 0),
        (175, 0, 0, 8, 41, 38, 36, 0.18, 0),
    ),
    # Runa alternates the lead arm.
    (
        (-340, 0, 0, 10, 42, 40, 41, 0.4, 0),
        (-250, -2, 3, 8, 33, 38, 32, -0.14, 0),
        (-165, -2, 1, 12, 25, 36, 20, -0.21, 0),
        (-100, 2, 1, 25, 30, 41, 24, 0.48, 0),
        (-20, 5, 5, 9, 42, 45, 39, 1.91, 0),
        (60, 3, 4, 6, 42, 43, 42, 1.74, 0),
        (175, 0, 0, 10, 42, 40, 41, 0.4, 0),
    ),
    # Mira sweeps the blossom outward.
    (
        (-340, 0, 0, 9, 42, 41, 40, 0.59, 0),
        (-220, -2, 1, 15, 38, 34, 39, 0.86, 0),
        (-145, -1, 2, 18, 31, 40, 36, 1.04, 0),
        (-65, 2, -1, 10, 25, 44, 25, 0.32, 0),
        (15, 1, 0, 5, 30, 40, 27, 0.08, 0),
        (170, 0, 0, 9, 42, 41, 40, 0.59, 0),
    ),
    # Lyra rises and descends in an arc.
    (
        (-340, 0, 0, 10, 40, 42, 38, 0.73, 0),
        (-235, -2, 4, 15, 38, 38, 33, 0.08, 0),
        (-150, -1, -1, 8, 32, 40, 26, 0.36, 0),
        (-90, 2, -2, 4, 30, 44, 27, 1.04, 0),
        (-15, 4, 2, 8, 40, 45, 34, 1.9, 0),
        (55, 2, 3, 8, 42, 43, 39, 1.42, 0),
        (175, 0, 0, 10, 40, 42, 38, 0.73, 0),
    ),
    # Vex plants the front foot and extends horizontally.
    (
        (-340, 0, 0, 10, 41, 40, 39, 0.65, 0),
        (-225, -3, 3, 14, 36, 33, 36, 1.17, 0),
        (-145, -2, 4, 17, 34, 32, 33, 1.42, 0),
        (-65, 5, 2, 3, 38, 46, 31, 1.51, 0),
        (5, 6, 3, 4, 38, 46, 32, 1.6, 0),
        (80, 2, 3, 9, 39, 40, 35, 1.29, 0),
        (185, 0, 0, 10, 41, 40, 39, 0.65, 0),
    ),
)


def sample(hero, ms):
    keys = KEYS[hero]
    ms = max(keys[0][0], min(ms, keys[-1][0]))
    for a, b in zip(keys, keys[1:]):
        if ms <= b[0]:
            t = (ms - a[0]) / (b[0] - a[0])
            t = t * t * (3 - 2 * t)
            x, y, lx, ly, rx, ry, angle, draw = [u + (v - u) * t for u, v in zip(a[1:], b[1:])]
            return Pose(x, y, (lx, ly), (rx, ry), angle, draw)


def starblade(g, pose, phase, cast, n):
    """Draw Bram's sword and closed gauntlet in a single rotating local frame."""
    sn, cs = math.sin(pose.angle), math.cos(pose.angle)

    def point(u, v):
        if v > 10:
            v = 10 + (v - 10) * (0.6 + 0.1 * n)
        return 37 + u * cs + v * sn, 42 - u * sn + v * cs

    def fill(color, *pts):
        g.fill(color, *(point(*p) for p in pts))

    def line(color, *pts):
        g.line(color, *(point(*p) for p in pts))

    # Faceted silver with a dark indigo plane and a narrow luminous centre.
    fill(17, (-3, 6), (-3.5, 11), (-2, 33), (0, 42), (2, 33), (3.5, 11), (3, 6))
    fill(67, (-3, 10), (-2, 32), (0, 41), (0, 7))
    fill(189, (0, 7), (3, 10), (2, 32), (0, 41))
    line(231, (3, 10), (2, 32), (0, 42))
    line(153, (-3, 10), (-2, 32), (0, 42))
    line(24, (0, 10), (0, 36))
    line(51 if cast else 117, (0, 12), (0, 30))
    fill(231, (0, 12), (1, 19), (0, 26), (-1, 19))
    # The two gold wings echo the shield's star.
    fill(17, (-1, -7), (-1, 6), (1, 6), (1, -7))
    line(179, (1, -6), (1, 4))
    g.gem(221, *point(0, -6), 2)
    g.dot(51, *g.point(*point(0, -6)))
    for side in (-1, 1) if n >= 2 else ():
        fill(94, (0, 4), (6 * side, 5), (8 * side, 10), (3 * side, 8), (0, 12))
        fill(221, (0, 5), (6 * side, 6), (8 * side, 10), (4 * side, 7), (0, 11))
        line(229, (0, 5), (6 * side, 5), (8 * side, 9))
        line(221, (3 * side, 8), (0, 13))
    fill(17, (0, 4), (3, 7), (0, 11), (-3, 7))
    fill((103, 153, 117, 221, 51)[n], (0, 5), (2, 7), (0, 10), (-2, 7))
    line(231, (-1, 7), (1, 7))
    # Knuckles wrap across the blue handle. Thumb stays on the blade side.
    fill(234, (-3, -3), (2, -3), (3, -1), (3, 2), (1, 3), (-3, 2))
    fill(67, (-2, -2), (2, -2), (2, 2), (-2, 2))
    for y in (-1.7, 0, 1.7):
        line(153, (-2, y), (1, y))
        line(231, (-2, y), (-1, y))
    line(17, (2, -1), (2, 2), (0, 2))
    line(189, (2, -1), (2, 1), (1, 2))
    if not cast and phase in (2, 3):
        g.gem(231, *point(2, 21 if phase == 2 else 30), 1.4)


def prop(g, h, pose, metal, phase, cast, n):
    if h == 0:
        starblade(g, pose, phase, cast, n)
        return True  # Gauntlet is already part of the pose.
    elif h == 1:
        # The string follows the drawing hand up to release, then snaps to the bow.
        x, y = 36, 38
        end = x - 8
        span = 16 + 2 * n
        draw = x - 8 + (pose.left[0] - pose.right[0] + 8) * pose.draw
        g.line(180, (end, y - span), (draw, y), (end, y + span))
        for offset, color in ((1, 94), (0, 221)):
            g.line(
                color,
                (end + offset, y - span),
                (x + offset, y - 12),
                (x + 1 + offset, y),
                (x + offset, y + 12),
                (end + offset, y + span),
            )
        if n >= 2:
            for sign in (-1, 1):
                g.gem(192, end, y + sign * span, n - 1)
                if n >= 3:
                    g.line(
                        114, (end, y + sign * span), (x + 4, y + sign * 15), (x + 2, y + sign * 7)
                    )
                if n == 4:
                    g.gem(231, x + 4, y + sign * 15, 2)
        if pose.draw > 0.1:
            g.line(230, (draw, y), (x + 8, y))
            g.gem(192, x + 8, y, 2)
    elif h in (4, 6):
        # Both silhouettes follow the animated wrists, including the off hand.
        for side in (-1, 1):
            x, y = (
                (37, 42)
                if side == 1
                else (37 + pose.left[0] - pose.right[0], 42 + pose.left[1] - pose.right[1])
            )
            a = pose.angle if side == 1 else -pose.angle * 0.72
            if side < 0 and pose.left[0] > 20:
                a = 1.1

            def q(d, u=0):
                return x + d * math.sin(a) + u * math.cos(a), y - d * math.cos(a) + u * math.sin(a)

            rim = 221 if n >= 2 else 103
            if h == 4:
                tip = 12 + 2 * n
                g.fill(103, q(3, -2), q(8, -3), q(tip), q(6, 2))
                g.line(231, q(3, 2), q(tip))
                g.line(rim, q(3, -4), q(3, 4))
                g.line(203, q(5), q(tip - 3))
            else:
                end = 12 + n
                g.line(94, q(-5), q(end))
                g.line(rim, q(-5, 1), q(end, 1))
                for sign in (-1, 1):
                    w = (5 + n) * sign
                    g.fill(67, q(end - 2), q(end - 5, w), q(end + 4, w), q(end + 2))
                    g.line(195, q(end - 5, w), q(end, w + sign), q(end + 4, w))
            if n >= 3:
                g.gem(203 if h == 4 else 51, *q(4 if h == 4 else end), 2)
    else:
        sn, cs = math.sin(pose.angle), math.cos(pose.angle)

        def p(d, u=0):
            return 37 + d * sn + u * cs, 42 - d * cs + u * sn

        tip = 16 + 2 * n
        light = {2: 215, 3: 225, 5: 141, 7: 121, 8: 229, 9: 208}[h]
        if h == 5:
            tip = 10
            g.arc(99, *p(tip), 5 + n, phase * 45, phase * 45 + 225)
            g.arc(183, *p(tip), 4 + n, phase * 45 + 180, phase * 45 + 310)
            g.gem(54, *p(tip), 4 + n)
            g.gem(light, *p(tip), 2 + n // 2)
            for i in range(n):
                a = phase * math.pi / 4 + i * math.tau / n
                x, y = p(tip)
                g.gem(231, x + 11 * math.cos(a), y + 11 * math.sin(a), 1)
            return
        for u, color in ((-1, 130), (0, 221 if n else 180)):
            g.line(color, p(-21, u), p(tip, u))
        if h in (8, 9):
            end = tip + 9 + n
            g.fill(103, p(tip - 3), p(tip + 2, 4), p(end), p(tip + 2, -4))
            g.fill(195, p(tip), p(tip + 2, 3), p(end))
            g.line(light, p(tip), p(end - 3))
            if n:
                for sign in (-1, 1):
                    if h == 8:
                        g.fill(229, p(tip - 3), p(tip + 3, sign * 7), p(tip - 2, sign * 5))
                    else:
                        g.line(208, p(tip - 5), p(tip, sign * 5), p(tip + 6, sign * 6))
            g.gem(light, *p(tip - 3), 2 + n // 2)
        else:
            if h == 3:
                for side in (-1, 1):
                    g.fill(219, p(tip - 4), p(tip + 5, side * 6), p(tip, side * 7))
                g.line(229, p(tip - 4), p(tip + 7))
            elif h == 7:
                for i in range(4 + n):
                    a = i * math.tau / (4 + n) + phase * 0.08
                    x, y = p(tip)
                    g.gem(211 if i % 2 else 157, x + 5 * math.cos(a), y + 5 * math.sin(a), 3)
            elif n:
                g.arc(221, *p(tip), 4 + n)
                if n >= 3:
                    g.arc(light, *p(tip), 7 + n, phase * 45, phase * 45 + 135)
            g.gem(light, *p(tip), 2 + n // 2 + int(cast != 0))
            g.gem(231, *p(tip), 1.5)
        if n >= 3:
            g.gem(light, *p(tip - 8), 2)
            g.line(229, p(tip - 10, -2), p(tip - 10, 2))


def trail_point(h, n, rig, phase):
    """Leading edge relative to the centreline and ground of the exported pose."""
    distance = {0: 29.2 + 3.2 * n, 4: 12 + 2 * n, 6: 12 + n, 8: 25 + 3 * n, 9: 25 + 3 * n}.get(h)
    if distance is None:
        return None
    breath = (0, -0.5, -1, -0.5, 0, 0.5, 1, 0.5)[phase]
    x = rig.lean + rig.right[0] - 24 + distance * math.sin(rig.angle)
    y = (
        rig.drop
        + breath
        + rig.right[1]
        - 72
        + distance * math.cos(rig.angle) * (1 if h == 0 else -1)
    )
    return [round(x * 4 / 3), round(y * 4 / 3)]


def special(hero, ms):
    """Coil, takeoff, airborne pose and landing. Time is relative to the hit."""
    p = max(0, min(1, (ms + 460) / 440))
    jump = 4 * p * (1 - p)
    compress = max(0, 1 - abs(ms + 480) / 80) + max(0, 1 - abs(ms - 20) / 80)
    roll = p * p * (3 - 2 * p)
    height = (4, 19, 9, 14, 25, 11, 18, 7, 27, 6)[hero]
    rig = sample(hero, ms)
    drop = rig.drop + (4 if hero in (1, 4, 6, 8) else 2) * compress
    tuck = jump * (0.2, 0.65, 0.18, 0.24, 1, 0, 0.68, 0.25, 0.76, 0.33)[hero]
    rig = rig._replace(drop=drop, tuck=tuck)
    if hero == 4 and jump:
        # Tuck first and open the arms before the feet touch down.
        fold = math.sin(math.pi * p) ** 2

        def blend(a, b):
            return tuple(x + (y - x) * fold for x, y in zip(a, b))

        rig = rig._replace(
            left=blend(rig.left, (16, 36)),
            right=blend(rig.right, (30, 36)),
            angle=rig.angle * (1 - fold) + 2.8 * fold,
            turn=math.tau * roll,
        )
    elif hero == 1:
        rig = rig._replace(lean=rig.lean - 2 * jump)
    elif hero == 6:
        rig = rig._replace(lean=rig.lean + 2 * jump)
    elif hero == 8:
        rig = rig._replace(angle=rig.angle + 0.34 * jump)
    dx = (7, -7, 0, 0, 10, -2, 6, 0, 8, 11)[hero]
    travel = dx * (roll if ms < -20 else max(0, 1 - (ms + 20) / 160))
    return rig, round(height * jump, 2), round(travel, 2)
