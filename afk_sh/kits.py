"""Per-hero skill sets: six actives and eight passives each, freely mixed.

Points: 1 to start, 1 per 2 levels, 3 per breakthrough and the daily boss chest. Actives
also need skill books. Each active has upgrade choices at levels 5, 10 and 15.
"""

from afk_sh import config

KITS = config.read("kits")
A_MAX = 20
P_MAX = 10
TIERS = [5, 10, 15, 20]  # active level that opens each upgrade choice; the 4th needs a rebirth
# Skills open at breakthrough milestones, so every stretch of levels unlocks something.
A_UNLOCK = [1, 1, 20, 50, 100, 150]
P_UNLOCK = [1, 1, 1, 20, 40, 70, 120, 180]
AWAKEN = [
    {"name": "Thức tỉnh · Bạo", "desc": "+60% ST", "mult": 0.6},
    {"name": "Thức tỉnh · Tốc", "desc": "Hồi chiêu −25%, +1 đòn", "cd": -0.25, "hits": 1},
]
for _kit in KITS:
    for _n, _s in enumerate(_kit["actives"]):
        _s["unlock"] = A_UNLOCK[min(_n, len(A_UNLOCK) - 1)]
        if len(_s["mods"]) == 3:
            _s["mods"].append(AWAKEN)
    for _n, _s in enumerate(_kit["passives"]):
        _s["unlock"] = P_UNLOCK[min(_n, len(P_UNLOCK) - 1)]
RESET = 60  # dust to refund every point of a hero
REMOD = 1  # skill gems to change an upgrade already chosen
TARGETS = {
    "one": "1 mục tiêu",
    "two": "2 mục tiêu",
    "all": "cả đàn",
    "rand3": "3 đòn ngẫu nhiên",
    "rand5": "5 đòn ngẫu nhiên",
}
FX = {
    "stun": "choáng",
    "freeze": "đóng băng",
    "burn": "cháy",
    "poison": "độc",
    "bleed": "chảy máu",
    "heal": "hồi máu",
    "shield": "khiên",
    "revive": "hồi sinh",
    "buff": "+ATK đội",
    "mark": "đánh dấu",
    "execute": "kết liễu",
    "drain": "hút máu",
    "lowhp": "mất máu càng đau",
    "summon": "triệu hồi",
    "taunt": "khiêu khích",
    "mana": "năng lượng",
    "pierce": "xuyên giáp",
}
SPECIAL = {
    "thorns": "phản {}% ST nhận",
    "guardian": "đồng đội -{}% ST nhận",
    "undying": "1 lần/trận sống lại với {}% HP",
    "onkill": "hạ quái hồi {}% HP",
    "double": "{}% đánh thêm 1 đòn",
    "venom": "đòn thường gây cháy {}% ATK",
    "execute": "+{}% ST lên địch dưới 30% HP",
    "focus": "+{}% hồi năng lượng",
    "fury": "+{}% ST theo máu đã mất",
}


STAT = {
    "force": "ATK",
    "life": "HP",
    "crit": "chí mạng",
    "bonus": "ST chí mạng",
    "pierce": "xuyên giáp",
    "boss": "ST boss",
    "guard": "giảm ST",
    "evade": "né",
    "regen": "hồi HP",
    "block": "chặn đòn",
    "speed": "tốc đánh",
    "haste": "giảm hồi chiêu",
    "drain": "hút máu",
    "elem": "ST nguyên tố",
    "resist": "kháng",
}


def kit_of(h):
    return KITS[h] if h < len(KITS) else KITS[config.heroes[h]["kit"]]


def blank():
    return dict(lv={}, act=[], pas=[], mods={})


def state(g, h):
    g.setdefault("kit", [])
    while len(g["kit"]) < len(config.heroes):
        g["kit"].append(blank())
    return g["kit"][h]


def skill(h, sid):
    k = kit_of(h)
    return (k["actives"] if sid[0] == "a" else k["passives"])[int(sid[1:])]


def ids(h):
    k = kit_of(h)
    return [f"a{n}" for n in range(len(k["actives"]))] + [
        f"p{n}" for n in range(len(k["passives"]))
    ]


def rune_levels(g, h, sid):
    """Levels a Ngộ Đạo rune adds to the active in its slot; may pass the cap."""
    if "rune_bag" not in g or sid not in state(g, h)["act"]:
        return 0
    from afk_sh import runes

    return runes.skill_bonus(g, h).get(state(g, h)["act"].index(sid), 0)


def reborn(g, h):
    r = g.get("reborn", [])
    return r[h] if h < len(r) else 0


def slots(g, h):
    lv = g["level"][h]
    return 2 + (lv >= 100) + (reborn(g, h) >= 2), 3 + (lv >= 60) + (lv >= 150)


def points(g, h):
    bonus = g.get("sp_bonus", [])
    extra = bonus[h] if h < len(bonus) else 0
    from afk_sh import ascend

    earned = ascend.skill_points(g, h) if "reborn" in g else 0
    return 1 + g["level"][h] // 2 + earned + extra


def spent(g, h):
    return sum(state(g, h)["lv"].values())


def free(g, h):
    return max(0, points(g, h) - spent(g, h))


def level(g, h, sid):
    return state(g, h)["lv"].get(sid, 0)


def cap(sid, g=None, h=None):
    """Max skill level: 20 for actives (+5 per rebirth), 10 for passives, and never above
    the hero's level / 5."""
    if sid[0] == "p":
        top = P_MAX
    else:
        top = A_MAX + (5 * reborn(g, h) if g is not None else 0)
    if g is None:
        return top
    return min(top, max(1, g["level"][h] // 5))


def books_for(sid, lv):
    """Books to go from lv to lv + 1. Learning is free; passives never need books."""
    return 0 if sid[0] == "p" or lv == 0 else lv // 2 + 1


def _dispatch(name, reference, g, *args):
    from afk_sh import arena

    if arena.BACKEND == "python":
        return reference(g, *args)
    from afk_sh import native

    return native.dispatch(name, reference, g, *args)


def learn(g, h, sid):
    return _dispatch("learn", reference_learn, g, h, sid)


def reference_learn(g, h, sid):
    s = skill(h, sid)
    lv = level(g, h, sid)
    if g["level"][h] < s["unlock"]:
        return f"{s['name']} mở ở Lv{s['unlock']}"
    if lv >= cap(sid, g, h):
        if cap(sid, g, h) < cap(sid):
            return f"{s['name']} tối đa Lv{cap(sid, g, h)} lúc này · cấp tướng ÷ 5"
        return f"{s['name']} đã tối đa Lv{cap(sid, g, h)}"
    if free(g, h) <= 0:
        return "Hết điểm kỹ năng • lên cấp (2 cấp +1), đột phá, boss ngày"
    books = books_for(sid, lv)
    if g.get("books", 0) < books:
        return f"Cần {books} sách kỹ năng • rơi từ boss, rương boss ngày, vòng quay"
    g["books"] = g.get("books", 0) - books
    state(g, h)["lv"][sid] = lv + 1
    if lv == 0:
        reference_place(g, h, sid, quiet=True)
    return f"{s['name']} Lv{lv + 1}" + (f" • -{books} sách" if books else "")


def place(g, h, sid, quiet=False):
    """Equip or unequip a learned skill."""
    return _dispatch("place", reference_place, g, h, sid, bool(quiet))


def reference_place(g, h, sid, quiet=False):
    st = state(g, h)
    group = "act" if sid[0] == "a" else "pas"
    room = slots(g, h)[0 if group == "act" else 1]
    name = skill(h, sid)["name"]
    if sid in st[group]:
        if quiet:
            return ""
        st[group].remove(sid)
        return f"Tháo {name}"
    if not level(g, h, sid):
        return f"Học {name} trước (Enter)"
    if len(st[group]) >= room:
        if quiet:
            return ""
        return f"Đủ {room} ô {'chủ động' if group == 'act' else 'nội tại'} • tháo bớt trước"
    st[group].append(sid)
    return f"Lắp {name}"


def choose(g, h, sid, tier, option):
    return _dispatch("choose", reference_choose, g, h, sid, tier, option)


def reference_choose(g, h, sid, tier, option):
    s = skill(h, sid)
    if sid[0] != "a" or not 0 <= tier < len(TIERS):
        return ""
    need = TIERS[tier]
    if level(g, h, sid) < need:
        return f"Mở ở Lv{need} của {s['name']}"
    if tier == 3 and reborn(g, h) < 1:
        return "Thức tỉnh cần trùng sinh 1"
    options = s["mods"][tier]
    if not 0 <= option < len(options):
        return ""
    picks = state(g, h)["mods"].setdefault(sid, [None] * len(TIERS))
    picks.extend([None] * (len(TIERS) - len(picks)))
    if picks[tier] == option:
        return "Đang dùng"
    if picks[tier] is not None:
        if g.get("prisms", 0) < REMOD:
            return "Đổi nâng cấp cần 1 ngọc kỹ năng • rơi từ rương boss ngày"
        g["prisms"] -= REMOD
    picks[tier] = option
    return f"{s['name']} • {options[option]['name']}"


def reset(g, h):
    return _dispatch("reset_kit", reference_reset, g, h)


def reference_reset(g, h):
    if g["dust"] < RESET:
        return f"Cần {RESET} bụi"
    g["dust"] -= RESET
    g["kit"][h] = blank()
    return "Đã hoàn toàn bộ điểm kỹ năng"


def auto(g, h):
    """Spend free points for idle players: fill empty slots, then level what is worn."""
    from afk_sh import arena

    if not g.get("kit_auto", True):
        return 0
    if arena.BACKEND in ("rust", "verify"):
        from afk_sh import native

        return native.auto(g, h, state(g, h))
    return reference_auto(g, h)


def reference_auto(g, h):
    if not g.get("kit_auto", True):
        return 0
    st = state(g, h)
    n = 0
    for group, prefix in (("act", "a"), ("pas", "p")):
        room = slots(g, h)[0 if group == "act" else 1]
        for sid in [x for x in ids(h) if x[0] == prefix]:
            if len(st[group]) >= room:
                break
            if sid in st[group] or g["level"][h] < skill(h, sid)["unlock"] or free(g, h) <= 0:
                continue
            if not level(g, h, sid):
                reference_learn(g, h, sid)
                n += 1
            reference_place(g, h, sid, quiet=True)
    while free(g, h) > 0:
        worn = [x for x in st["act"] + st["pas"] if level(g, h, x) < cap(x, g, h)]
        worn = [x for x in worn if g.get("books", 0) >= books_for(x, level(g, h, x))]
        if not worn:
            break
        reference_learn(g, h, min(worn, key=lambda x: (level(g, h, x) / cap(x, g, h), x)))
        n += 1
    return n


def merged(h, sid, picks):
    """Active data with chosen upgrades applied."""
    s = skill(h, sid)
    out = dict(s, fx=dict(s["fx"]))
    for tier, option in enumerate(picks or []):
        if option is None:
            continue
        mod = s["mods"][tier][option]
        for k, v in mod.items():
            if k in ("name", "desc"):
                continue
            if k == "mult":
                out["mult"] = out["mult"] * (1 + v)
            elif k == "cd":
                out["cd"] = out["cd"] * (1 + v)
            elif k == "hits":
                out["hits"] += v
            elif k == "target":
                out["target"] = v
            elif k == "elem":
                out["elem"] = v
            elif k == "power":
                for key in out["fx"]:
                    out["fx"][key] *= 1 + v
            else:
                out["fx"][k] = out["fx"].get(k, 0) + v
    return out


def active(g, h, sid):
    """(name, cd, mult, target, hits, elem, fx pairs) for the fight."""
    lv = max(1, level(g, h, sid)) + rune_levels(g, h, sid)
    s = merged(h, sid, state(g, h)["mods"].get(sid))
    grow = 1 + 0.05 * (lv - 1)
    fx = tuple(
        sorted(
            (k, round(v * (grow if k not in ("stun", "freeze", "taunt") else 1), 3))
            for k, v in s["fx"].items()
        )
    )
    return (
        s["name"],
        max(12, round(s["cd"] * (1 - 0.015 * (lv - 1)))),
        round(s["mult"] * (1 + 0.08 * (lv - 1)), 3),
        s["target"],
        s["hits"],
        s["elem"] or 0,
        fx,
    )


def resolve(g, h):
    """Actives for the fight, passive specials, and passive stat bonuses."""
    st = state(g, h)
    acts = tuple(active(g, h, sid) for sid in st["act"] if level(g, h, sid))
    stats = {}
    special = {}
    for sid in st["pas"]:
        lv = level(g, h, sid)
        if not lv:
            continue
        s = skill(h, sid)
        for k, v in s["stat"].items():
            stats[k] = stats.get(k, 0) + v * lv
        for k, v in s["special"].items():
            special[k] = special.get(k, 0) + v * lv
    return acts, tuple(sorted(special.items())), stats


def describe(g, h, sid):
    """One line for the skill list."""
    s = skill(h, sid)
    lv = level(g, h, sid)
    if sid[0] == "p":
        n = max(1, lv)
        parts = [f"+{v * n}% {STAT.get(k, k)}" for k, v in s["stat"].items()]
        parts += [SPECIAL[k].format(v * n) for k, v in s["special"].items()]
        return f"{s['desc']}: " + ", ".join(parts)
    name, cd, mult, target, hits, elem, fx = active(g, h, sid)
    parts = []
    if mult:
        parts.append(f"{mult * 100:.0f}% ST" + (f" ×{hits}" if hits > 1 else ""))
        parts.append(TARGETS.get(target, target))
    parts += [FX.get(k, k) for k, _ in fx]
    if elem:
        parts.append(["", "Lửa", "Băng", "Sét"][elem])
    parts.append(f"hồi {cd / 10:.1f}s")
    return " · ".join(parts)
