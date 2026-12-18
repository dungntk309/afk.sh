"""Sample attack poses from the simulation clock without changing combat timing."""

from functools import lru_cache
from typing import NamedTuple

from afk_sh import engine as e
from afk_sh import forms, motion, pixel

MELEE = {0, 4, 6, 8, 9}
INK = (117, 121, 215, 218, 203, 141, 81, 119, 228, 208)
MARK = ("✦│✦", "↘↘↘", "✹", "❀", "╲✦╱", "◎", "▲▲▲", "❋", "✧┃✧", "══»")


class Action(NamedTuple):
    hero: int
    target: int
    ms: int
    skill: bool
    landed: bool = True


def actions(g, fight, recent):
    if g.get("_classic") or g.get("_still") or g.get("effects") == "low":
        return {}
    t = g["elapsed"]
    found = {}
    frames = fight["frames"]
    first = len(recent)
    while first and t - frames[first - 1].at <= 0.49:
        first -= 1
    for event in frames[first:]:
        ms = round((t - event.at) * 1000)
        if ms < -540:
            break
        i = event.actor
        if not 0 <= i < 3 or e.is_blank(fight["team"][i]):
            continue
        hero = fight["team"][i].hero
        skill = bool(event.skill) and event.skill not in {
            "Tê cóng",
            "Sốc nhiệt",
            "Phá giáp",
            "Vỡ băng",
        }
        if hero >= len(INK) or not (-540 <= ms < 490 if skill else -210 <= ms < 200):
            continue
        target = next((j for j, n, _ in event.hits if j >= 3 and n <= 0), i)
        if target == i and not skill:
            continue
        if i not in found or abs(ms) < abs(found[i].ms):
            found[i] = Action(
                hero, target, ms, skill, any(j == target and n < 0 for j, n, _ in event.hits)
            )
    return found


def ease(t):
    p = max(0, min(1, t))
    return p * p * (3 - 2 * p)


def position(action, home, target, scale):
    h, _, ms, skill, _ = action
    if not skill:
        return home + round(scale * 3 * ease((ms + 180) / 170) * (1 - ease(ms / 190))), 0
    start = (-215, -440, -440, -510, -450, -300, -370, -355, -500, -135)[h]
    p = ease((ms - start) / -start)
    back = ease((ms - 145) / 345)
    lift = (0, 4, 1, 3, 5, 2, 4, 1, 5, 0)[h] * 4 * p * (1 - p)
    if h in (3, 5, 8):
        lift = (
            (3 if h == 3 else 2 if h == 5 else 5)
            * ease((ms - start) / 190)
            * (1 - ease((ms + 150) / 150))
        )
    if h in MELEE and target > home:
        reach = (24, 0, 0, 0, 15, 0, 14, 0, 16, 23)[h]
        dash = max(0, target - home - round(scale * reach))
        x = dash * p
        if h == 4:
            x += scale * 12 * ease(ms / 115)
            lift += 3 * 4 * back * (1 - back)
        if h in (0, 9):
            x -= scale * 3 * ease((ms + 480) / 220) * (1 - p)
    else:
        x = scale * (-4 if h == 1 else 2) * p
    return round(home + x * (1 - back)), round(lift * scale)


@lru_cache(maxsize=256)
def pose(h, rank, skin, uniform, large, ms, skill):
    height = 36 if large else 16
    width = 80 if large else 38
    contact = (-25, -100, -25, -90, 0, -65, -20, -65, -10, -60)[h]
    if skill:
        # Keep the contact pose readable through the first few refreshes.
        raw = (
            (ms + 540) * (540 + contact) / 540 - 540
            if ms < 0
            else contact + (100 - contact) * ease((ms - 80) / 260)
        )
        rig = motion.special(h, raw)[0]
    else:
        rig = motion.sample(h, contact + (ms if ms < 0 else max(0, ms - 55)))
    cast = -1 if ms < -150 else 3 if ms < 80 else 1
    grid = pixel.sprite(
        h,
        rank,
        width,
        height,
        skin,
        uniform,
        (None,) * 4,
        (ms // 80) % 8,
        cast,
        pose=rig,
        prop=motion.prop,
    )
    # The rig reserves transparent margins above the head and below the feet.
    rows = pixel.blocks(grid[: 48 + height])
    while rows and not rows[0][0].strip():
        rows.pop(0)
    # Reserve the first line for the skill caption, even during a somersault.
    limit = 21 if large else 9
    if len(rows) > limit:
        rows = [rows[round(i * (len(rows) - 1) / (limit - 1))] for i in range(limit)]
    return rows


def actor(st, g, action, home, target, large):
    h, _, ms, skill, _ = action
    x, jump = position(action, home, target, 1 if large else 0.48)
    rows = pose(
        h,
        forms.current(g, h),
        e.appearance(g, h),
        g.get("uniform", {}).get(str(h), 0),
        large,
        round(ms / 40) * 40,
        skill,
    )
    floor = max(10 - jump, len(rows) - st.extra + 1)
    left = min(len(text) - len(text.lstrip()) for text, _ in rows)
    right = max(len(text.rstrip()) for text, _ in rows)
    mid = len(rows[0][0]) // 2
    x = min(st.w - right + mid, max(mid - left, x))
    if skill and h in MELEE and -190 < ms < 120:
        for k in range(3):
            st.put(floor - 3 - k * 2, x - (15 if large else 9) - k, "··──", INK[h])
    for y, (text, colors) in enumerate(rows, floor - len(rows)):
        if -st.extra <= y < 10:
            st.blit(y, x - len(text) // 2, [(text, colors)])
    return x


def effect(put, action, x, target, y, compact=False):
    h, _, ms, skill, landed = action
    if not skill:
        return
    color = (INK[h], True)
    if not compact and h == 9 and -110 < ms < 125:
        for k in range(3):
            put(y + k, x - 17 + k * 2, "▄▄▄▄▄▄▄▄", (196, 208, 220)[k])
    if ms < 0 and h not in MELEE:
        p = ease((ms + 400) / 400)
        high = 1 if compact else 4
        u = round(x + (target - x) * p)
        if h == 1:
            for k in range(3):
                put(
                    y - round(4 * p * (1 - p) * high) + k - 1,
                    u - k,
                    "↘" if compact else "▀▀▄›",
                    color,
                )
        elif h == 2:
            col = target - round((1 - p) * (10 if compact else 22))
            row = y - round((1 - p * p) * high)
            if not compact:
                for k in range(1, 5):
                    put(row - k, col - 2 * k, "▀▄█▄", 202 if k > 2 else 220)
            put(row, col, "╲✹", color)
        elif h == 5:
            r = round(1 + (1 - p) * 6)
            put(y, target - r, "›", color)
            put(y, target + r, "‹", color)
        else:
            put(y, u, MARK[h], color)
    if landed and 0 <= ms < 260:
        put(y, target - len(MARK[h]) // 2, MARK[h], color)
        if compact:
            return
        r = 1 + int(ms / 70)
        for side in (-1, 1):
            if h == 4:
                for k in range(1, r + 2):
                    if 0 <= y - k and y + k <= 9:
                        put(y - k, target + side * 2 * k, "▀▄" if side < 0 else "▄▀", color)
                        put(y + k, target + side * 2 * k, "▄▀" if side < 0 else "▀▄", color)
            elif h == 0:
                put(y - 1, target + side * r, "✦", color)
                put(y + 1, target + side * r, "✦", color)
            elif h in (6, 7):
                for k in range(r):
                    col = target + side * r * 2
                    if h == 6:
                        put(9 - k, col, "▲" if k == r - 1 else "█▌", color)
                    else:
                        put(9 - k, col + k % 2, "❋" if k == r - 1 else "╱", color)
            elif h == 8:
                for k in range(1, r + 1):
                    put(y - k, target, "█", color)
                put(9, target + side * r * 2, "✦", color)
            else:
                put(y - 1, target + side * 2 * r, "✧", color)
