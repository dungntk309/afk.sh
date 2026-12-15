"""Responsive plain text panels. Layouts reserve one terminal cell for wrapping."""

from textwrap import wrap

from afk_sh import engine as e
from afk_sh import forge, loot


def fit(s, n):
    return s if len(s) <= n else s[: max(0, n - 1)] + "…"


def window(total, j, n):
    start = max(0, min(total - n, j - n // 2))
    return range(start, min(total, start + n))


def main_stat(i):
    if not i:
        return "—"
    v = forge.value(i)
    return [f"+{v} ATK", f"+{v * 6} HP", f"+{v}% ATK"][i[1]]


def item_line(g, i, n):
    h, slot, r, _, lv = i[:5]
    sym = "×" if not e.can_wear(g, i) else "↑" if e.better(g, i) else " "
    if n < 36:
        return f"{sym} {e.HERO[h]:5} {e.NAMES[slot][h]:12} Lv{lv}"
    return fit(f"{sym} {e.HERO[h]:5} {e.NAMES[slot][h]:12} {e.RARITY[r]:11} {lv:>3}", n)


def info(i):
    if not i:
        return {}
    out = {"Cấp đồ": str(i[4]), "Chính": main_stat(i)}
    for k, v in (i[5] if len(i) > 5 else {}).items():
        out[loot.AFFIX[k][0]] = f"{v}% T{forge.tier(k, v)}"
    return out


def compare(g, i, width, detail=False):
    h, slot, r, _, lv = i[:5]
    current = g["gear"][h][slot]
    before = e.profile(g, h)
    after = e.profile(g, h, i)
    n = min(18, (width - 14) // 2)

    def pair(name, v, u):
        return f"{fit(name, 13):13}{fit(str(v), n):>{n}} {fit(str(u), n):>{n}}"

    title = f"{e.HERO[h]} Lv{g['level'][h]}  /  {e.NAMES[slot][h]}"
    state = (
        f"Cần Lv{lv}"
        if not e.can_wear(g, i)
        else "Đang mặc"
        if current is i
        else "Dự bị"
        if h not in g["team"]
        else "Ra trận"
    )
    lines = [fit(title, width - len(state) - 4) + "  ·  " + state]
    if detail:
        for label, item in [("MÓN CHỌN", i), ("ĐANG MẶC", current)]:
            if not item:
                continue
            lines += [
                "",
                label + "    " + e.RARITY[item[2]] + "  Lv" + str(item[4]),
                *forge.summary(item),
            ]
            if len(item) > 6 and item[6]:
                lines += wrap(loot.PASSIVE[item[6]], width=width)
        return [part for line in lines for part in (wrap(line, width=width) or [""])]

    def change(a, b):
        return str(b) if a == b else f"{b} ({b - a:+})"

    delta = e.cp(after) - e.cp(before)
    lines += [
        "",
        pair("TRANG BỊ", "Đang mặc", "Món chọn"),
        pair("Phẩm", e.RARITY[current[2]] if current else "—", e.RARITY[r]),
    ]
    old, new = info(current), info(i)
    keys = list(dict.fromkeys([*old, *new]))
    for k in keys[:2]:
        lines.append(pair(k, old.get(k, "—"), new.get(k, "—")))
    lines += [
        "",
        pair("HIỆU QUẢ", "Hiện tại", "Nếu mặc"),
        pair("Lực chiến", e.cp(before), f"{e.cp(after)} ({delta:+})"),
        pair("ATK", before.atk, change(before.atk, after.atk)),
        pair("HP", before.hp, change(before.hp, after.hp)),
    ]
    if h in g["team"]:
        team = list(e.lineup(g))

        def trial():
            return e.arena.fight(tuple(team), e.effective(g, g["frontier"]), True, 0)["atk"]

        prev = trial()
        team[g["team"].index(h)] = after
        lines.append(pair("DPS đội/boss", prev, change(prev, trial())))
    else:
        lines.append(pair("DPS cơ bản", round(loot.dps(before)), round(loot.dps(after))))
    if len(keys) > 2:
        lines += ["", pair("DÒNG PHỤ", "Đang mặc", "Món chọn")]
        for k in keys[2:]:
            lines.append(pair(k, old.get(k, "—"), new.get(k, "—")))
    return lines


def gear(g, m, j, results, w, h, detail=False, scroll=0):
    items = g["bag"] if m == "g" else results
    i = items[j]
    title = ("KHO" if m == "g" else "ĐÃ MỞ") + f"    {j + 1}/{len(items)}    ·    {g['dust']} bụi"
    foot = (
        "↑↓ Chọn   D Chi tiết   "
        + ("Enter Mặc   U Rèn" if m == "g" else "G Tới món")
        + "   E Tự mặc   S Lọc"
    )
    if detail:
        foot = foot.replace("D Chi tiết", "D So sánh")
    if w < 72:
        foot = "↑↓ Chọn  D Xem  " + ("Enter Mặc  U Rèn" if m == "g" else "G Tới món") + "  E"
    if h < 12:
        return [
            " " + title,
            " " + fit(e.label(i), w - 3),
            " "
            + (f"Cần Lv{i[4]}" if not e.can_wear(g, i) else "Có thể mặc")
            + f"  LC {e.cp(e.profile(g, i[0]))} → {e.cp(e.profile(g, i[0], i))}",
            *[" " + v for v in (forge.summary(i) if detail else loot.details(i))[: h - 5]],
            " " + foot,
        ]
    width = min(w - 3, 108)
    split = w >= 82
    left = 38 if w >= 91 else 33
    right = min(52, width - left - 3) if split else min(width, 54)
    table = compare(g, i, right, detail)
    count = h - 5
    while len(table) > count and "" in table:
        table.remove("")
    pages = (len(table) + count - 1) // count
    page = scroll % pages
    if pages > 1:
        title += f"  ←→ {page + 1}/{pages}"
        first = page * count
        table = table[first : first + count]
    if split:
        r = [
            "  " + title.ljust(left) + "   " + ("CHI TIẾT" if detail else "SO SÁNH"),
            "  " + "─" * left + "   " + "─" * right,
        ]
        view = window(len(items), j, min(5, count))
        a = []
        for k in view:
            a.append(("› " if k == j else "  ") + item_line(g, items[k], left - 2))
        a += ["", "  " + "─" * (left - 3)]
        if not detail:
            a += ["", "  MÓN CHỌN    " + e.NAMES[i[1]][i[0]], ""]
            a += ["  " + v for v in forge.summary(i)]
            if len(i) > 6 and i[6]:
                parts = loot.PASSIVE[i[6]].split(" · ")
                a += ["", "  " + parts[0]] + ["  " + v for v in wrap(parts[-1], left - 2)]
        for y in range(min(count, max(len(table), len(a)))):
            txt = fit(a[y], left) if y < len(a) else ""
            r.append(
                " " + txt.ljust(left + 1) + "   " + fit(table[y] if y < len(table) else "", right)
            )
        return r + ["  " + "─" * (left + right + 3), "  " + foot]
    return [" " + title, " " + "─" * right, *[" " + fit(v, right) for v in table], " " + foot]


def team(g, j, w, h):
    hero = e.HERO[j]
    lv = g["level"][j]
    xp = g["personal"][j] / 10
    limit = e.xp_limit(lv) // 10
    size = 12 if w >= 74 else 7

    def row(i):
        a, b = e.stats(g, i)
        n = int(size * e.xp_progress(g, i))
        meter = "━" * n + "·" * (size - n)
        mark = str(g["team"].index(i) + 1) if i in g["team"] else "·"
        line = f"{mark} {e.HERO[i]:6} {g['level'][i]:4}   {meter} {int(100 * e.xp_progress(g, i)):2}%  {e.cp(e.profile(g, i)):>7}"
        if w >= 64:
            line += f"   {a:>6} {b:>7}"
        return (" › " if i == j else "   ") + line

    top = f"  ĐỘI    LC {e.team_cp(g):,}     {g['gold']:,}G   {g['xp']:,} EXP chung"
    foot = "  ↑↓ Chọn   Enter +1   X Max   1–3 Đổi   K Kỹ năng   D Đồ"
    x, y = e.cost(g, j)
    details = [
        f"  {hero} Lv{lv}    EXP {xp:g} / {limit:,}",
        f"  Nâng thủ công   {x:,}G   {y:,} EXP chung",
        "  " + e.TRAIT[j],
    ]
    if h < 10:
        return [top, row(j), *details[: h - 4], foot]
    header = (
        "     TƯỚNG    LV   "
        + "EXP".ljust(size + 6)
        + "     LC"
        + ("      ATK      HP" if w >= 64 else "")
    )
    lines = [top, "", header] + [row(i) for i in window(e.roster(g), j, h - 9)]
    lines += ["  " + "─" * min(68, w - 5), *details]
    next_lv = next((lv for lv in (3, 6, 9) if g["peak"][j] < lv), None)
    if len(lines) + 3 < h:
        lines += [
            "  "
            + (f"Mở chuyên môn tiếp theo ở Lv{next_lv}" if next_lv else "Đã mở 3 chuyên môn")
            + "    •    M → Chuyên môn",
            "",
        ]
    lines += ["  " + e.label(k) for k in g["gear"][j] if k][: max(0, h - len(lines) - 2)]
    return lines + [foot]


def chests(g, w, h):
    rows = []
    for t, name in enumerate(e.CHEST):
        drops = [
            (int(k.split(":")[0]), n) for k, n in g["chests"].items() if int(k.split(":")[1]) == t
        ]
        levels = [s for s, n in drops]
        span = (
            "—"
            if not levels
            else str(min(levels))
            if min(levels) == max(levels)
            else f"{min(levels)}–{max(levels)}"
        )
        rows.append(f"  {name:12}{sum(n for s, n in drops):7}      {span}")
    return [
        f"  RƯƠNG   {e.loot_count(g)}     •     Túi {len(g['bag'])}     •     {g['dust']} bụi",
        "",
        "  LOẠI           SL      CẤP GỐC",
        *rows,
        "",
        "  Đồ ±3 cấp   •   Rương boss có thể +5",
        "  1 Mở 1   2 Mở 10   3 Mở hết   G Túi"
        if w < 62
        else "  [1] Mở 1    [2] Mở 10    [3] Mở hết    G Túi    C Nhận",
    ]
