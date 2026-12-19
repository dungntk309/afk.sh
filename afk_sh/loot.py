import random

from afk_sh import arena, config, forge, kits, tactics, talents
from afk_sh.arena import Unit

AFFIX = config.items["affixes"]
PASSIVE = config.items["passives"]
OFFENSE = ["speed", "crit", "bonus", "boss", "drain", "force", "pierce", "elem"]
DEFENSE = ["guard", "evade", "life", "haste", "block", "regen", "resist"]
# Legendary lines change how a hero fights. (name, text, special, value)
LEGEND = [
    ("Lửa vĩnh cửu", "đòn thường gây cháy 15% ATK", "venom", 15),
    ("Bất diệt", "1 lần mỗi trận sống lại với 30% HP", "undying", 30),
    ("Phản kích", "phản 15% ST nhận", "thorns", 15),
    ("Song kích", "10% đánh thêm 1 đòn", "double", 10),
    ("Đao phủ", "+40% ST lên địch dưới 30% HP", "execute", 40),
    ("Hộ thể", "đồng đội nhận ít hơn 8% ST", "guardian", 8),
    ("Tâm tĩnh", "+25% hồi năng lượng", "focus", 25),
    ("Huyết chiến", "+15% ST theo máu đã mất", "fury", 15),
]
LINES = [2, 3, 4, 5, 6, 7]  # affix lines per rarity: Thường … Thần thoại
GUARDIAN = (1, 3, 5, 7)  # armour, helmet, boots and off-hand roll a defensive line first
LEGACY = ["atk", "hp", "atk%", "hp", "atk", "speed%", "hp%", "crit%", "hp%", "crit%"]
# main stat kind -> affix key it adds to (flat ATK/HP and % ATK are handled apart)
TO_MOD = {
    "hp%": "life",
    "speed%": "speed",
    "crit%": "crit",
    "bonus%": "bonus",
    "guard%": "guard",
    "evade%": "evade",
    "drain%": "drain",
    "boss%": "boss",
}


# Zone sets: items remember the zone they dropped in. 4 / 6 / 8 pieces of one zone.
ZONE_STAT = ["life", "guard", "force", "drain", "speed", "evade", "guard", "crit", "bonus", "boss"]
ZONE_TIERS = [(4, 6), (6, 10), (8, 25)]  # pieces, % to the zone stat (4 pieces: ATK and HP)


def zone_of(i):
    m = forge.meta(i)
    if "zone" in m:
        return m["zone"]
    return ((m.get("source_level") or i[4]) - 1) // 10 % 10


def zone_sets(gear):
    """{zone: pieces} for the worn items."""
    count = {}
    for i in gear:
        if i:
            z = zone_of(i)
            count[z] = count.get(z, 0) + 1
    return count


def main_kind(i):
    return forge.meta(i).get("main") or LEGACY[i[1]]


def add_line(lines, slot, r, rng):
    j = len(lines)
    group = OFFENSE if (j + int(slot in GUARDIAN)) % 2 == 0 else DEFENSE
    choices = [k for k in group if k not in lines] or [k for k in AFFIX if k not in lines]
    if not choices:
        return
    key = rng.choice(choices)
    _, lo, hi = AFFIX[key]
    big = r >= 3 and rng.random() < (0.22 if r == 5 else 0.10)
    lines[key] = round(hi * 1.5) if big else rng.randint(lo, hi)


def enrich(item, rng=random):
    if not item or len(item) > 5:
        return item
    h, slot, r, v, s = item
    lines = {}
    for _ in range(LINES[r]):
        add_line(lines, slot, r, rng)
    passive = rng.choice(list(PASSIVE)) if r >= 4 else ""
    item.extend([lines, passive])
    return item


def top_up(item):
    """Give an older item the number of affix lines its rarity has now."""
    if not item or len(item) < 7:
        return
    rng = random.Random(f"topup/{item[:5]}")
    while len(item[5]) < LINES[item[2]]:
        add_line(item[5], item[1], item[2], rng)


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


CAPS = {
    "crit": 100,
    "guard": 75,
    "haste": 75,
    "evade": 65,
    "pierce": 60,
    "block": 50,
    "regen": 10,
    "resist": 75,
}


def unit(g, h, base, replace=None, at=None):
    if arena.BACKEND in ("rust", "verify"):
        from afk_sh import native

        result = native.unit(g, h, base, replace, at)
        if arena.BACKEND == "verify":
            expected = reference_unit(g, h, base, replace, at)
            if result != expected:
                changes = {k: (a, b) for k, a, b in zip(Unit._fields, result, expected) if a != b}
                raise AssertionError(f"afk-core hero {h} mismatch {changes}")
        return result
    return reference_unit(g, h, base, replace, at)


def reference_unit(g, h, base, replace=None, at=None):
    gear = g["gear"][h].copy()
    if replace is not None:
        gear[replace[1] if at is None else at] = replace
    mods = dict.fromkeys(AFFIX, 0)
    a = b = c = 0
    for i in gear:
        if not i:
            continue
        kind, v = main_kind(i), forge.value(i)
        if kind == "atk":
            a += v
        elif kind == "hp":
            b += v
        elif kind == "atk%":
            c += v
        else:
            mods[TO_MOD[kind]] += v
    perks = set()
    sets = [0] * 3
    legend = {}
    for i in gear:
        m = forge.meta(i)
        if "legend" in m:
            _, _, key, value = LEGEND[m["legend"] % len(LEGEND)]
            legend[key] = legend.get(key, 0) + value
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
    if "rune_bag" in g:
        from afk_sh import runes

        for k, v in runes.mods(g, h).items():
            mods[k] = mods.get(k, 0) + v
    for z, n in zone_sets(gear).items():
        if n >= 4:
            mods["force"] += 6
            mods["life"] += 6
        if n >= 6:
            mods[ZONE_STAT[z]] += 10
        if n >= 8:
            mods[ZONE_STAT[z]] += 25
    for count, k in zip(sets, ["force", "life", "speed"]):
        if count >= 2:
            mods[k] += 10 if count == 2 else 22
    kit = config.heroes[h]["kit"]
    mult = (1 + 0.15 * (g["level"][h] - 1)) * (1 + 0.06 * g["runes"][4])
    atk, hp = base[h]
    acts, special, passive = kits.resolve(g, h)
    for stat, value in passive.items():
        mods[stat] = mods.get(stat, 0) + value
    skin = g.get("skin", [])[h] if h < len(g.get("skin", [])) else None
    if skin is not None:
        look = config.cosmetics["skins"][skin]
        mods[look["stat"]] += look["value"]
    stars = g.get("stars", [])[h] if h < len(g.get("stars", [])) else 0
    mods["force"] += 5 * stars
    mods["life"] += 5 * stars
    title = config.cosmetics["titles"].get(g.get("title", ""))
    if title:
        mods[title[0]] += title[1]
    pets = g["pets"]
    for k, n in enumerate(pets[:9]):
        stat = ["force", "life", "speed", "crit", "drain", "boss", "gold", "xp", "chest"][k]
        if n and stat in mods:
            step = [3, 5, 2, 1, 1, 3, 4, 4, 3][k]
            mods[stat] += round(n * step * (1.5 if g["pet"] == k else 1) * (1.5 if n >= 10 else 1))
    extra, breaks = talents.mods(g, h)
    for stat, value in extra.items():
        mods[stat] = mods.get(stat, 0) + value
    tactics.apply(g, h, sets, mods, legend)
    mult *= breaks
    permanent = 1 + g["souls"] * 0.05
    return Unit(
        h,
        round(permanent * (atk * mult + a) * (1 + (c + mods["force"]) / 100)),
        round(permanent * (hp * mult + b * 6) * (1 + mods["life"] / 100)),
        [1, 1.25, 0.9, 1, 1.4, 0.9, 0.95, 1.1][kit] * (1 + mods["speed"] / 100),
        min(CAPS["crit"], 5 + mods["crit"]),
        mods["bonus"],
        min(CAPS["guard"], mods["guard"]),
        mods["drain"],
        mods["boss"],
        min(CAPS["haste"], mods["haste"]),
        min(CAPS["evade"], mods["evade"]),
        "echo" in perks,
        "ward" in perks,
        "rage" in perks,
        0,
        pierce=min(CAPS["pierce"], mods.get("pierce", 0)),
        block=min(CAPS["block"], mods.get("block", 0)),
        regen=min(CAPS["regen"], mods.get("regen", 0)),
        resist=min(CAPS["resist"], mods.get("resist", 0)),
        elem=mods.get("elem", 0),
        element=config.heroes[h].get("element", 0),
        acts=acts,
        spec=tuple(
            sorted(
                {
                    **dict(special),
                    **({"pet_aid": 1} if g["pet"] >= 0 and pets[g["pet"]] >= 10 else {}),
                    **{k: dict(special).get(k, 0) + v for k, v in legend.items()},
                }.items()
            )
        ),
    )


def dps(u):
    return u.atk * u.speed * (1 + u.crit / 100 * (0.5 + u.bonus / 100)) * (1.25 if u.echo else 1)


def rating(u):
    # Estimate for general play, not an exact simulation of a particular boss.
    damage = dps(u) * (1 + u.boss / 200 + u.haste / 500 + 0.1 * u.rage)
    damage *= (1 + u.pierce / 300) * (1 + u.elem / 150)
    for act in u.acts:  # each worn active adds its damage share per cooldown
        damage *= (
            1 + act[2] * max(1, act[4]) * (2 if act[3] in ("all", "rand5") else 1) / act[1] * 2
        )
    special = dict(u.spec)
    damage *= (
        1
        + (special.get("double", 0) + special.get("execute", 0) / 3 + special.get("fury", 0) / 2)
        / 100
    )
    # Damage cut and dodge count less than at face value: bosses pierce them with bursts,
    # burns and phase three. This keeps tanks from scoring far above damage dealers.
    life = (u.hp + damage * u.drain / 40) / ((1 - 0.6 * u.guard / 100) * (1 - 0.5 * u.evade / 100))
    life *= (1 + u.block / 200) * (1 + u.regen / 25) * (1 + u.resist / 400)
    life *= (
        1
        + (special.get("undying", 0) + special.get("guardian", 0) * 2 + special.get("thorns", 0))
        / 100
    )
    return damage ** (0.48 if u.hero == 0 else 0.68) * (life * (1 + 0.2 * u.ward)) ** (
        0.52 if u.hero == 0 else 0.32
    )
