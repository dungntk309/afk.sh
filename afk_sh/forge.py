"""Item evolution. Metadata is optional for items obtained before 1.0."""

import random
from datetime import date
from functools import partial

from afk_sh.config import items

STONES = ["Đá đổi dòng", "Đá khóa dòng", "Đá thăng phẩm", "Đá tinh luyện"]
STONE_ICON = ["◆", "◈", "⬙", "✧"]
ASCEND = [90, 70, 50, 30, 15]  # % success from each rarity to the next
PITY = 5  # each failure adds this many % until the next success
REROLL_DUST = 25  # a line can still be changed with dust when out of stones


def stones(g):
    g.setdefault("stones", [0, 0, 0, 0])
    return g["stones"]


def ascend_chance(i):
    if i[2] >= len(ASCEND):
        return 0
    return min(100, ASCEND[i[2]] + meta(i).get("pity", 0))


SETS = ["Sao băng", "Rễ cổ", "Gió lốc"]
GEMS = {"Ruby": ("force", 6), "Onyx": ("guard", 4), "Opal": ("crit", 5)}


def meta(item):
    return item[7] if item and len(item) > 7 else {}


def attach(i, source="Di sản"):
    if not i:
        return
    if len(i) == 5:
        i.extend([{}, ""])
    if len(i) == 7:
        i.append(
            dict(
                level=0,
                stars=0,
                locked=False,
                gems=[],
                origin=source,
                day=date.today().isoformat() if source != "Di sản" else "—",
                set=(i[4] - 1) % 3,
            )
        )


def protected(i):
    m = meta(i)
    keys = ["locked", "unique", "level", "stars", "gems", "rerolled", "ascended"]
    return "legend" in m or any(m.get(k) for k in keys)


def value(i):
    if not i:
        return 0
    m = meta(i)
    from afk_sh.loot import main_kind

    raw = i[3] * (1 + 0.06 * m.get("level", 0) + 0.18 * m.get("stars", 0))
    kind = main_kind(i)
    if kind.endswith("%"):
        # Keep small rolls intact and compress extreme percentages on existing gear too.
        knee = 12 if kind in ("atk%", "hp%", "bonus%", "boss%") else 6
        if raw > knee:
            raw = knee + 2 * knee * (raw - knee) / (raw + knee)
    return round(raw)


def tier(k, v):
    _, lo, hi = items["affixes"][k]
    return min(7, 1 + round(5 * (v - lo) / (hi - lo))) if v <= hi else 7


def summary(i):
    if not i:
        return []
    m = meta(i)
    scores = [v / items["affixes"][k][2] for k, v in i[5].items()]
    q = f"{100 * sum(scores) / len(scores):.0f}%" if scores else "—"
    return [
        f"+{m.get('level', 0)}  ★{m.get('stars', 0)}  {SETS[m.get('set', 0)]}  •  Roll {q}  "
        + ("KHÓA" if m.get("locked") else ""),
        f"{m.get('origin', 'Di sản')}   {m.get('day', '')}   " + " ".join(m.get("gems", [])),
        *(["Độc bản • +20% sát thương boss"] if m.get("unique") else []),
        *([legend_text(m)] if "legend" in m else []),
    ]


def legend_text(m):
    from afk_sh import loot

    name, text, _, _ = loot.LEGEND[m["legend"] % len(loot.LEGEND)]
    return f"† {name}: {text}"


def options(i):
    m = meta(i)
    pity = f" +{m['pity']} bảo hiểm" if m.get("pity") else ""
    up = (
        f"Thăng phẩm → {items['rarities'][i[2] + 1]} ({ascend_chance(i)}%{pity}) • 1 đá thăng"
        if i[2] < len(ASCEND)
        else "Thăng phẩm (phẩm cao nhất) • —"
    )
    return [
        ("Mở khóa" if m.get("locked") else "Khóa món này"),
        f"Cường hóa +{m.get('level', 0)}/30   {2 * (m.get('level', 0) + 1)} bụi",
        "Thêm sao • dùng 1 bản trùng trong túi",
        up,
        *[
            f"Đổi {items['affixes'][k][0]} +{v}% • 1 đá đổi/{REROLL_DUST} bụi"
            for k, v in i[5].items()
        ],
        *[
            f"Khắc {items['affixes'][k][0]} +{v}% (giữ, đổi dòng khác) • 1 đá khóa"
            for k, v in i[5].items()
        ],
        *[f"Tinh luyện {items['affixes'][k][0]} +{v}% • 1 đá tinh" for k, v in i[5].items()],
        *rune_rows(i),
    ]


def rune_rows(i):
    from afk_sh import runes

    have = runes.socketed(i)
    rows = []
    for k in range(runes.sockets(i)):
        rows.append(
            f"Rune ô {k + 1}: " + (runes.name(have[k]) + " · Enter tháo" if k < len(have) else "trống · Enter khảm rune tốt nhất")
        )
    return rows


def _dispatch(name, reference, g, i, *args, rng=None):
    """Gear work goes to afk-core when the item sits in the save; the core is told
    where it sits and the item stays the same object."""
    from afk_sh import arena

    if arena.BACKEND == "python":
        return reference(g, i, *args)
    from afk_sh import native

    at = native.locate(g, i)
    if at is None:
        native._stop("action-unplaced:" + name)
        return reference(g, i, *args)
    return native.dispatch(name, reference, g, i, *args, wire=(at, *args), rng=rng, pin=(i, at))


def apply(g, i, j):
    return _dispatch("forge", reference_apply, g, i, j, rng=random)


def reference_apply(g, i, j):
    attach(i)
    m = meta(i)
    if j == 0:
        m["locked"] = not m["locked"]
        return "Đã khóa" if m["locked"] else "Đã mở khóa"
    if j >= 4 + 3 * len(i[5]):  # rune sockets work on locked items too
        from afk_sh import runes

        return runes.reference_take_out(g, i, j - 4 - 3 * len(i[5]))
    if m["locked"]:
        return "Hãy mở khóa trước"
    if j == 3:
        return reference_ascend(g, i)
    if j > 3:
        return reference_line_work(g, i, j - 4)
    cost = 2 * (m["level"] + 1) if j == 1 else 0
    if g["dust"] < cost:
        return "Chưa đủ bụi"
    if j == 1:
        if m["level"] >= 30:
            return "Đã đạt +30"
        m["level"] += 1
    elif j == 2:
        if m["stars"] >= 5:
            return "Đã đủ 5 sao"
        candidates = [
            (n, x)
            for n, x in enumerate(g["bag"])
            if x is not i and x[:3] == i[:3] and not protected(x) and value(x) <= value(i)
        ]
        if not candidates:
            stronger = [
                x
                for x in g["bag"]
                if x is not i and x[:3] == i[:3] and not protected(x) and value(x) > value(i)
            ]
            if stronger:
                return "Bản trùng mạnh hơn món này · nâng sao ở món mạnh hơn (U trên món đó)"
            return "Cần 1 bản trùng cùng tướng, ô, phẩm, chưa nâng và không mạnh hơn"
        g["bag"].pop(min(candidates, key=lambda p: value(p[1]))[0])
        m["stars"] += 1
    g["dust"] -= cost
    from afk_sh import daily

    daily.record_task(g, "forges", 1)
    g.setdefault("tally", {}).setdefault("forges", 0)
    g["tally"]["forges"] += 1  # counts towards Nox's quest
    if j == 1:
        return f"Cường hóa +{m['level']}/30 · -{cost} bụi"
    if j == 2:
        return f"Lên ★{m['stars']} · dùng 1 bản trùng"
    return ""


def ascend(g, i, rng=random):
    return _dispatch("forge_ascend", partial(reference_ascend, rng=rng), g, i, rng=rng)


def reference_ascend(g, i, rng=random):
    """Raise the rarity: main stat grows, one new line, old lines stay. Failure keeps
    the item and adds pity."""
    from afk_sh import loot

    m = meta(i)
    if i[2] >= len(ASCEND):
        return "Đã là phẩm cao nhất"
    have = stones(g)
    if not have[2]:
        return f"Cần 1 {STONES[2]} • rơi từ ải 50 trở lên và boss"
    have[2] -= 1
    chance = ascend_chance(i)
    if rng.randrange(100) >= chance:
        m["pity"] = m.get("pity", 0) + PITY
        return f"Thất bại ({chance}%) • giữ món • lần sau +{PITY}%"
    old = i[2]
    i[2] += 1
    i[3] = max(i[3] + 1, round(i[3] * (2 + i[2] * 2) / (2 + old * 2)))
    loot.add_line(i[5], i[1], i[2], rng)
    if i[2] >= 4 and not i[6]:
        i[6] = rng.choice(list(loot.PASSIVE))
    m["pity"] = 0
    m["ascended"] = m.get("ascended", 0) + 1
    from afk_sh import engine

    engine.discover(g, [i])
    return f"Thăng phẩm thành công → {items['rarities'][i[2]]}! +1 dòng"


def reference_line_work(g, i, j, rng=random):
    """j counts over three groups of the item's lines: change, engrave, refine."""
    n = len(i[5])
    if not 0 <= j < 3 * n:
        return "Chọn dòng khác"
    group, k = divmod(j, n)
    key = list(i[5])[k]
    name = items["affixes"][key][0]
    have = stones(g)
    m = meta(i)
    if group == 0:
        if have[0]:
            have[0] -= 1
            paid = f"-1 {STONES[0]}"
        elif g["dust"] >= REROLL_DUST:
            g["dust"] -= REROLL_DUST
            paid = f"-{REROLL_DUST} bụi"
        else:
            return f"Cần 1 {STONES[0]} hoặc {REROLL_DUST} bụi"
        new = rng.choice([x for x in items["affixes"] if x not in i[5]])
        lines = list(i[5].items())
        _, lo, hi = items["affixes"][new]
        lines[k] = (new, rng.randint(lo, hi))
        i[5].clear()
        i[5].update(lines)
        m["rerolled"] = True
        return f"{name} → {items['affixes'][new][0]} +{i[5][new]}% • {paid}"
    if group == 1:
        if not have[1]:
            return f"Cần 1 {STONES[1]} • rơi từ ải 30 trở lên và boss"
        have[1] -= 1
        kept = {key: i[5][key]}
        pool = [x for x in items["affixes"] if x != key]
        rng.shuffle(pool)
        for other in pool[: n - 1]:
            _, lo, hi = items["affixes"][other]
            kept[other] = rng.randint(lo, hi)
        i[5].clear()
        i[5].update(kept)
        m["rerolled"] = True
        return f"Khắc {name} • đổi {n - 1} dòng còn lại • -1 {STONES[1]}"
    if not have[3]:
        return f"Cần 1 {STONES[3]} • rơi từ boss ải chẵn chục và boss ngày"
    _, lo, hi = items["affixes"][key]
    if i[5][key] >= round(hi * 1.5):
        return f"{name} đã ở mức cao nhất"
    have[3] -= 1
    i[5][key] = min(
        round(hi * 1.5), max(i[5][key] + 1, rng.randint(i[5][key], hi + (hi - lo) // 2))
    )
    m["rerolled"] = True
    return f"Tinh luyện {name} → +{i[5][key]}% (T{tier(key, i[5][key])}) • -1 {STONES[3]}"


line_work = reference_line_work  # no core path of its own: forge.apply covers it
