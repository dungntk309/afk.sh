"""Item evolution. Metadata is optional for items obtained before 1.0."""

import random
from datetime import date

from afk_sh.config import items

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
    return any(m.get(k) for k in ["locked", "unique", "level", "stars", "gems", "rerolled"])


def value(i):
    if not i:
        return 0
    m = meta(i)
    return round(i[3] * (1 + 0.08 * m.get("level", 0) + 0.25 * m.get("stars", 0)))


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
    ]


def options(i):
    m = meta(i)
    return [
        ("Mở khóa" if m.get("locked") else "Khóa món này"),
        f"Cường hóa +{m.get('level', 0)}/30   {2 * (m.get('level', 0) + 1)} bụi",
        "Thêm sao • dùng 1 bản trùng trong túi",
        *[f"Khảm {name} • 15 bụi" for name in GEMS],
        *[f"Đổi {items['affixes'][k][0]} +{v}% • 8 bụi" for k, v in i[5].items()],
    ]


def apply(g, i, j):
    attach(i)
    m = meta(i)
    if j == 0:
        m["locked"] = not m["locked"]
        return "Đã khóa" if m["locked"] else "Đã mở khóa"
    if m["locked"]:
        return "Hãy mở khóa trước"
    cost = 2 * (m["level"] + 1) if j == 1 else 0 if j == 2 else 15 if j < 6 else 8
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
            return "Cần bản trùng cùng phẩm, yếu hơn hoặc ngang, chưa nâng"
        g["bag"].pop(min(candidates, key=lambda p: value(p[1]))[0])
        m["stars"] += 1
    elif j < 6:
        if len(m["gems"]) >= 3:
            return "Đã đầy 3 ô ngọc"
        m["gems"].append(list(GEMS)[j - 3])
    else:
        if not 0 <= j - 6 < len(i[5]):
            return "Chọn dòng khác"
        old = list(i[5])[j - 6]
        key = random.choice([k for k in items["affixes"] if k not in i[5]])
        del i[5][old]
        _, lo, hi = items["affixes"][key]
        i[5][key] = random.randint(lo, hi)
        m["rerolled"] = True
    g["dust"] -= cost
    return f"Đã nâng • -{cost} bụi"
