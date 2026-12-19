"""Runes socketed into gear, and the two dungeons that drop runes and seals.

Each stat has its own rune kind. A rune has a grade (★1–★6), a main value rolled within
70–100% of its grade, random sub-lines from ★3 and can be enhanced to +10 with gold and
dust. Four runes of one kind on a hero add a set bonus. The rare "Ngộ Đạo" rune raises
the level of the active skill in one slot, past the usual cap.

Items have rune sockets by rarity; runes go in and out of an item freely (U in the bag).
"""

import datetime
import random
from functools import partial

from afk_sh import engine as e

# kind: (name, stat, value at ★6 +0)
KINDS = {
    "force": ("Sát", 12),
    "life": ("Thọ", 12),
    "speed": ("Tốc", 6),
    "crit": ("Bạo", 5),
    "bonus": ("Nộ", 12),
    "guard": ("Hộ", 5),
    "evade": ("Ảnh", 4),
    "drain": ("Huyết", 5),
    "boss": ("Diệt", 12),
    "pierce": ("Xuyên", 6),
    "elem": ("Linh", 10),
    "haste": ("Thời", 5),
}
STAT_NAME = {
    "force": "ATK",
    "life": "HP",
    "speed": "tốc đánh",
    "crit": "chí mạng",
    "bonus": "ST chí mạng",
    "guard": "giảm ST",
    "evade": "né",
    "drain": "hút máu",
    "boss": "ST boss",
    "pierce": "xuyên giáp",
    "elem": "ST nguyên tố",
    "haste": "giảm hồi chiêu",
}
SKILL = "skill"  # the special rune
GRADE = [0.25, 0.4, 0.55, 0.7, 0.85, 1.0]
SOCKETS = [0, 1, 1, 2, 3, 4]  # by item rarity: Thường … Thần thoại
MAX_LEVEL = 10
SET_SIZE = 4
TICKETS = 10  # dungeon runs a day, shared by both dungeons
FLOORS = 10
DUNGEONS = ["Hầm Rune", "Đền Huy hiệu"]


# ------------------------------------------------------------------ runes
def roll(grade, rng, kind=None):
    """A fresh rune of a grade."""
    kind = kind or rng.choice(list(KINDS))
    rune = dict(kind=kind, grade=grade, level=0, subs={})
    if kind == SKILL:
        rune.update(slot=rng.randrange(3), plus=grade - 3)  # ★4 +1 … ★6 +3
        return rune
    rune["main"] = round(KINDS[kind][1] * GRADE[grade - 1] * rng.uniform(0.7, 1.0), 1)
    for _ in range(max(0, grade - 3)):  # ★4: 1 line, ★5: 2, ★6: 3
        stat = rng.choice([k for k in KINDS if k != kind and k not in rune["subs"]])
        rune["subs"][stat] = round(KINDS[stat][1] * 0.3 * GRADE[grade - 1] * rng.uniform(0.5, 1.0), 1)
    return rune


def main_value(rune):
    return round(rune.get("main", 0) * (1 + 0.08 * rune["level"]), 1)


def name(rune):
    stars = "★" * rune["grade"]
    plus = f" +{rune['level']}" if rune["level"] else ""
    if rune["kind"] == SKILL:
        return f"Ngộ Đạo {stars}{plus} · chiêu ô {rune['slot'] + 1} +{rune['plus']} cấp"
    label, _ = KINDS[rune["kind"]]
    text = f"{label} {stars}{plus} · +{main_value(rune):g}% {STAT_NAME[rune['kind']]}"
    if rune["subs"]:
        text += " · " + ", ".join(f"{STAT_NAME[k]} +{v:g}" for k, v in rune["subs"].items())
    return text


def score(rune):
    """Rough worth for sorting and auto-socketing."""
    if rune["kind"] == SKILL:
        return 100 * rune["plus"]
    main = main_value(rune) / KINDS[rune["kind"]][1]
    subs = sum(v / KINDS[k][1] for k, v in rune["subs"].items())
    weight = 1.3 if rune["kind"] in ("force", "life", "crit", "bonus", "speed") else 1.0
    return round(100 * (main * weight + subs * 0.5) * rune["grade"] / 6, 1)


def upgrade_cost(rune):
    n = rune["level"] + 1
    return 1500 * rune["grade"] * n, 5 * rune["grade"] * n  # gold, dust


def _dispatch(name, reference, g, *args, wire=None, rng=None, pin=None, battles=None):
    from afk_sh import arena

    if arena.BACKEND == "python":
        return reference(g, *args)
    from afk_sh import native

    return native.dispatch(
        name, reference, g, *args, wire=wire, rng=rng, pin=pin, battles=battles
    )


def _item_dispatch(name, reference, g, item, index):
    from afk_sh import arena

    if arena.BACKEND == "python":
        return reference(g, item, index)
    from afk_sh import native

    at = native.locate(g, item)
    if at is None:
        native._stop("action-unplaced:" + name)
        return reference(g, item, index)
    return native.dispatch(name, reference, g, item, index, wire=(at, index), pin=(item, at))


def enhance(g, rune, rng=None):
    rng = rng or random.Random()
    from afk_sh import arena

    if arena.BACKEND == "python":
        return reference_enhance(g, rune, rng)
    from afk_sh import native

    found = native.locate_rune(g, rune)
    if found is None:
        native._stop("action-unplaced:rune_enhance")
        return reference_enhance(g, rune, rng)
    path, owner = found
    pin = None
    if owner is not None:
        item = g["gear"][owner[1]][owner[2]] if owner[0] == "gear" else g["bag"][owner[1]]
        pin = (item, owner)
    return native.dispatch(
        "rune_enhance", partial(reference_enhance, rng=rng), g, rune, wire=(path,), rng=rng, pin=pin
    )


def reference_enhance(g, rune, rng=None):
    rng = rng or random.Random()
    if rune["level"] >= MAX_LEVEL:
        return "Đã +10"
    gold, dust = upgrade_cost(rune)
    if g["gold"] < gold or g["dust"] < dust:
        return f"Cần {gold:,} vàng và {dust} bụi"
    g["gold"] -= gold
    g["dust"] -= dust
    rune["level"] += 1
    if rune["level"] % 3 == 0 and rune["subs"]:
        stat = rng.choice(list(rune["subs"]))
        rune["subs"][stat] = round(rune["subs"][stat] * 1.5, 1)
        return f"+{rune['level']} · {STAT_NAME[stat]} tăng mạnh"
    return f"+{rune['level']}"


def salvage_value(rune):
    return 4 * rune["grade"] ** 2 + 3 * rune["level"]


# ------------------------------------------------------------------ sockets
def sockets(item):
    return SOCKETS[min(item[2], len(SOCKETS) - 1)]


def socketed(item):
    from afk_sh import forge

    return forge.meta(item).setdefault("runes", []) if item else []


def put_in(g, item, index):
    return _item_dispatch("rune_put_in", reference_put_in, g, item, index)


def reference_put_in(g, item, index):
    """Socket the best fitting rune from the bag into an empty socket."""
    holes = sockets(item)
    have = socketed(item)
    if len(have) >= holes:
        return f"Món này chỉ có {holes} lỗ rune" if holes else "Đồ Thường không có lỗ rune"
    if not g["rune_bag"]:
        return "Túi rune trống · đánh Hầm Rune (M → Hầm ngục)"
    best = max(range(len(g["rune_bag"])), key=lambda n: score(g["rune_bag"][n]))
    rune = g["rune_bag"].pop(best)
    have.append(rune)
    e.changed(g)
    return "Khảm " + name(rune)


def take_out(g, item, index):
    return _item_dispatch("rune_take_out", reference_take_out, g, item, index)


def reference_take_out(g, item, index):
    have = socketed(item)
    if not 0 <= index < len(have):
        return reference_put_in(g, item, index)
    rune = have.pop(index)
    g["rune_bag"].append(rune)
    e.changed(g)
    return "Tháo " + name(rune)


def hero_runes(g, h):
    return [r for i in g["gear"][h] if i for r in socketed(i)]


def mods(g, h):
    """Stat bonuses from runes on a hero, including four-of-a-kind sets."""
    out = {}
    count = {}
    for rune in hero_runes(g, h):
        if rune["kind"] == SKILL:
            continue
        out[rune["kind"]] = out.get(rune["kind"], 0) + main_value(rune)
        count[rune["kind"]] = count.get(rune["kind"], 0) + 1
        for k, v in rune["subs"].items():
            out[k] = out.get(k, 0) + v
    for kind, n in count.items():
        if n >= SET_SIZE:
            out[kind] = out.get(kind, 0) + KINDS[kind][1]
    return out


def skill_bonus(g, h):
    """Extra levels per active slot from Ngộ Đạo runes: {slot: levels}."""
    out = {}
    for rune in hero_runes(g, h):
        if rune["kind"] == SKILL:
            out[rune["slot"]] = out.get(rune["slot"], 0) + rune["plus"]
    return out


def auto(g):
    """Fill every empty socket of the team, best runes first."""
    return _dispatch("rune_auto", reference_auto, g)


def reference_auto(g):
    n = 0
    for h in [x for x in g["team"] if x >= 0]:
        for item in g["gear"][h]:
            while item and len(socketed(item)) < sockets(item) and g["rune_bag"]:
                reference_put_in(g, item, 0)
                n += 1
    return f"Khảm {n} rune cho đội" if n else "Không còn lỗ trống hoặc hết rune"


def salvage_low(g, grade=2):
    return _dispatch("rune_salvage", reference_salvage_low, g, grade)


def reference_salvage_low(g, grade=2):
    keep, dust = [], 0
    for rune in g["rune_bag"]:
        if rune["grade"] <= grade and rune["kind"] != SKILL:
            dust += salvage_value(rune)
        else:
            keep.append(rune)
    gone = len(g["rune_bag"]) - len(keep)
    g["rune_bag"] = keep
    g["dust"] += dust
    return f"Phân giải {gone} rune ★1–★{grade} · +{dust} bụi"


# ------------------------------------------------------------------ dungeons
def defaults():
    return dict(rune_bag=[], dungeon_best=[0, 0], tickets=["", 0], dungeon_tab=0)


GEM_RUNE = {"Ruby": "force", "Onyx": "guard", "Opal": "crit"}  # retired gems become runes


def normalise(g):
    for key, value in defaults().items():
        g.setdefault(key, value)
    from afk_sh import forge

    for item in [i for row in g.get("gear", []) for i in row if i] + g.get("bag", []):
        m = forge.meta(item)
        for gem in m.get("gems", []) or []:
            kind = GEM_RUNE.get(gem)
            if kind:
                g["rune_bag"].append(
                    dict(kind=kind, grade=3, level=0, subs={}, main=float(forge.GEMS[gem][1]))
                )
        if m.get("gems"):
            m["gems"] = []


def tickets_left(g):
    day = datetime.date.today().isoformat()
    used = g["tickets"][1] if g["tickets"][0] == day else 0
    return TICKETS - used


def use_ticket(g):
    day = datetime.date.today().isoformat()
    used = g["tickets"][1] if g["tickets"][0] == day else 0
    g["tickets"] = [day, used + 1]


def floor_stage(g, floor):
    """Floor f fights like stage 10 × f of the current difficulty."""
    return e.effective(g, 10 * floor)


def rune_drop(floor, rng):
    """Runes from one Hầm Rune run. Rare by design."""
    out = []
    if rng.random() < 0.3 + 0.03 * floor:
        top = min(6, 1 + floor // 2)
        weights = [max(0.0, 1 - abs(k - (top - 1)) * 0.45) for k in range(1, top + 1)]
        grade = rng.choices(range(1, top + 1), weights)[0]
        if grade == 6 and rng.random() > 0.15:
            grade = 5
        out.append(roll(grade, rng))
    if floor >= 6 and rng.random() < 0.004 * (floor - 5):
        out.append(roll(min(6, 4 + (floor >= 9) + (floor >= 10 and rng.random() < 0.3)), rng, SKILL))
    return out


def seal_drop(g, floor, rng):
    from afk_sh import ascend

    tier = min(3, (floor - 1) // 3)
    parts = [ascend.add_seal(g, tier, ascend.star_now(g), 1 + (rng.random() < 0.1 * floor))]
    if rng.random() < 0.25 + 0.04 * floor:
        parts.append(ascend.add_mark(g, rng.randrange(len(ascend.MARKS))))
    return parts


def run(g, tab, floor, battles=None, rng=None):
    """One dungeon run: fight the first time, sweep a cleared floor. afk-core
    runs both and returns the fight for the replay."""
    rng = rng or random.Random()
    return _dispatch(
        "rune_run", partial(reference_run, rng=rng), g, tab, floor, battles,
        wire=(tab, floor), rng=rng, battles=battles,
    )


def reference_run(g, tab, floor, battles=None, rng=None):
    from afk_sh import arena

    rng = rng or random.Random()
    if not 1 <= floor <= FLOORS:
        return "Chọn tầng"
    best = g["dungeon_best"][tab]
    if floor > best + 1:
        return f"Hãy qua tầng {best + 1} trước"
    if tickets_left(g) <= 0:
        return "Hết vé hôm nay · quay lại ngày mai"
    if floor > best:
        s = floor_stage(g, floor)
        a = arena.fight(e.activity_team(g, 1), s, True, floor * 97 + tab)
        if battles is not None:
            from afk_sh import foes

            battles.append((f"{DUNGEONS[tab]} · Tầng {floor}", s, True, a, foes.DUNGEON[tab]))
        if not a["win"]:
            return f"Thua tầng {floor} · {a['reason']} · không mất vé"
        g["dungeon_best"][tab] = floor
    use_ticket(g)
    if tab == 0:
        got = rune_drop(floor, rng)
        g["rune_bag"].extend(got)
        parts = [name(r) for r in got] or ["không rơi rune"]
    else:
        parts = seal_drop(g, floor, rng)
    sweep = "Quét" if floor <= best else "Qua"
    return f"{sweep} tầng {floor} · " + " · ".join(parts) + f" · còn {tickets_left(g)} vé"
