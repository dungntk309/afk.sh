"""Breakthroughs, weapon mastery and collection albums.

Everything here reads the save and returns stat bonuses; loot.unit adds them up.
Skills (actives and passives) live in kits.py.
"""

from afk_sh import config

BREAK_LEVEL = [50, 100, 150]


def hero_count():
    return len(config.heroes)


def defaults():
    n = hero_count()
    return dict(
        breaks=[0] * n,
        books=0,
        mastery=[0] * n,
        album=[],
        sp_bonus=[0] * n,
        prisms=0,
        kit_auto=True,
    )


def normalise(g):
    for key, value in defaults().items():
        g.setdefault(key, value)
    n = hero_count()
    for key in ("breaks", "mastery", "sp_bonus"):
        g[key].extend([0] * (n - len(g[key])))


def break_cost(g, h):
    n = g["breaks"][h]
    return 100000 * (n + 1) ** 2, 200 * (n + 1)


def breakthrough(g, h):
    n = g["breaks"][h]
    if n >= len(BREAK_LEVEL):
        return "Đã đột phá tối đa"
    if g["level"][h] < BREAK_LEVEL[n]:
        return f"Cần Lv{BREAK_LEVEL[n]} để đột phá lần {n + 1}"
    gold, dust = break_cost(g, h)
    if g["gold"] < gold or g["dust"] < dust:
        return f"Cần {gold:,} vàng và {dust} bụi"
    g["gold"] -= gold
    g["dust"] -= dust
    g["breaks"][h] += 1
    return f"Đột phá {n + 1}! +10% ATK và HP, +3 điểm kỹ năng"


def mastery_level(xp):
    return min(30, int((xp / 40) ** 0.5))


MASTERY = [(10, "crit", 5), (20, "pierce", 10), (30, "boss", 15)]


# Albums: (name, stat, bonus at 25/50/100%)
ALBUMS = [
    ("Trang bị", "force", (2, 4, 8)),
    ("Quái vật", "life", (2, 4, 8)),
    ("Boss", "boss", (3, 6, 12)),
    ("Thú", "crit", (1, 2, 4)),
    ("Skin", "speed", (1, 2, 4)),
]


def album_progress(g):
    """[(have, total)] for each album."""
    monsters = len(config.monsters)
    codex = g.get("codex", {})
    return [
        (len(set(g.get("album", []))), 10 * 6),
        (sum(1 for v in codex.values() if v >= 500), monsters),
        (min(100, g.get("record", 0)), 100),
        (sum(1 for n in g.get("pets", []) if n), 9),
        (len(g.get("skins", [])), len(config.cosmetics["skins"])),
    ]


def album_bonus(g):
    out = {}
    for (_name, stat, tiers), (have, total) in zip(ALBUMS, album_progress(g)):
        share = have / total if total else 0
        gain = next((t for t, cut in zip(reversed(tiers), (1, 0.5, 0.25)) if share >= cut), 0)
        out[stat] = out.get(stat, 0) + gain
    return out


def mods(g, h):
    """Stat bonuses for hero h from mastery and albums, plus the breakthrough multiplier."""
    out = {}
    lv = mastery_level(g["mastery"][h]) if h < len(g.get("mastery", [])) else 0
    out["force"] = lv
    for need, stat, value in MASTERY:
        if lv >= need:
            out[stat] = out.get(stat, 0) + value
    for stat, value in album_bonus(g).items():
        out[stat] = out.get(stat, 0) + value
    from afk_sh import ascend

    return out, ascend.bonus(g, h) if "reborn" in g else 1
