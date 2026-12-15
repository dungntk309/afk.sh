import random

from afk_sh import config, forge
from afk_sh.arena import Unit

AFFIX = config.items["affixes"]
PASSIVE = config.items["passives"]
OFFENSE = ["speed", "crit", "bonus", "boss", "drain", "force"]
DEFENSE = ["guard", "evade", "life", "haste"]


def enrich(item, rng=random):
    if not item or len(item) > 5:
        return item
    h, slot, r, v, s = item
    n = [0, 1, 2, 3, 4, 4][r]
    pool = list(AFFIX)
    lines = {}
    for j in range(n):
        group = OFFENSE if (j + int(slot == 1)) % 2 == 0 else DEFENSE
        key = rng.choice([k for k in group if k in pool])
        pool.remove(key)
        _, lo, hi = AFFIX[key]
        big = r >= 3 and rng.random() < (0.22 if r == 5 else 0.10)
        lines[key] = round(hi * 1.5) if big else rng.randint(lo, hi)
    passive = rng.choice(list(PASSIVE)) if r >= 4 else ""
    item.extend([lines, passive])
    return item


def details(item):
    if not item or len(item) < 7:
        return []
    lines = [
        ("★" if v > AFFIX[k][2] else "") + f"{AFFIX[k][0]} +{v}% T{forge.tier(k, v)}"
        for k, v in item[5].items()
    ]
    if item[6]:
        lines.append(PASSIVE[item[6]])
    return lines


def unit(g, h, base, replace=None):
    gear = g["gear"][h].copy()
    if replace is not None:
        gear[replace[1]] = replace
    a, b, c = [forge.value(i) for i in gear]
    mods = dict.fromkeys(AFFIX, 0)
    perks = set()
    sets = [0] * 3
    for i in gear:
        m = forge.meta(i)
        if m.get("unique"):
            mods["boss"] += 20
        if m:
            sets[m["set"]] += 1
        for gem in m.get("gems", []):
            key, v = forge.GEMS[gem]
            mods[key] += v
        if i and len(i) > 5:
            for k, v in i[5].items():
                mods[k] += v
            perks.add(i[6])
    for count, k in zip(sets, ["force", "life", "speed"]):
        if count >= 2:
            mods[k] += 10 if count == 2 else 22
    kit = config.heroes[h]["kit"]
    path = g["paths"][h]
    if path:
        mods[["force", "speed", "life"][path - 1]] += 8
    mult = (1 + 0.19 * (g["level"][h] - 1)) * (1 + 0.06 * g["runes"][4])
    atk, hp = base[h]
    left, right = g["skills"][h]
    mods["force"] += left * 5
    mods["life"] += right * 7
    if left >= 3:
        mods["crit"] += 8
    if right >= 3:
        mods["guard"] += 8
    if left >= 5:
        mods["boss"] += 25
    if right >= 5:
        mods["drain"] += 12
    p = g["pet"]
    if p >= 0:
        mods[["force", "life", "speed"][p]] += g["pets"][p] * [3, 5, 2][p]
    permanent = 1 + g["souls"] * 0.05
    return Unit(
        h,
        round(permanent * (atk * mult + a) * (1 + (c + mods["force"]) / 100)),
        round(permanent * (hp * mult + b * 6) * (1 + mods["life"] / 100)),
        [1, 1.25, 0.9, 1, 1.4, 0.9, 0.95, 1.1][kit] * (1 + mods["speed"] / 100),
        5 + mods["crit"],
        mods["bonus"],
        min(75, mods["guard"]),
        mods["drain"],
        mods["boss"],
        min(75, mods["haste"]),
        min(65, mods["evade"]),
        "echo" in perks,
        "ward" in perks,
        "rage" in perks,
        path,
    )


def dps(u):
    return u.atk * u.speed * (1 + u.crit / 100 * (0.5 + u.bonus / 100)) * (1.25 if u.echo else 1)


def rating(u):
    # Estimate for general play, not an exact simulation of a particular boss.
    damage = dps(u) * (1 + u.boss / 200 + u.haste / 500 + 0.1 * u.rage)
    life = (u.hp + damage * u.drain / 10) / ((1 - u.guard / 100) * (1 - u.evade / 100))
    damage *= 1.08 if u.path else 1
    return damage ** (0.48 if u.hero == 0 else 0.68) * (life * (1 + 0.2 * u.ward)) ** (
        0.52 if u.hero == 0 else 0.32
    )
