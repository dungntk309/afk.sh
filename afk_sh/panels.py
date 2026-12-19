"""Responsive plain text panels. Layouts reserve one terminal cell for wrapping."""

from textwrap import wrap

from afk_sh import catalog, config, forge, loot
from afk_sh import engine as e


def fit(s, n):
    return s if len(s) <= n else s[: max(0, n - 1)] + "…"


def window(total, j, n):
    start = max(0, min(total - n, j - n // 2))
    return range(start, min(total, start + n))


def main_stat(i):
    if not i:
        return "—"
    return e.main_text(i)


def item_line(g, i, n):
    h, slot, r, _, lv = i[:5]
    sym = (
        "–"
        if h not in g["owned"]
        else "×"
        if not e.can_wear(g, i)
        else "↑"
        if e.better(g, i)
        else " "
    )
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
    n = min(18, (width - 17) // 2)

    def pair(name, v, u):
        return f"{fit(name, 16):16}{fit(str(v), n):>{n}} {fit(str(u), n):>{n}}"

    title = f"{e.HERO[h]} Lv{g['level'][h]}  /  {e.NAMES[slot][h]}"
    state = (
        "Chưa mở tướng"
        if h not in g["owned"]
        else f"Cần Lv{lv}"
        if not e.can_wear(g, i)
        else "Đang mặc"
        if current is i
        else "Dự bị"
        if h not in g["team"]
        else "Ra trận"
    )
    lines = [fit(title, width - len(state) - 4) + "  ·  " + state]
    lines.append(
        f"Ô [{ICON[slot]} {e.SLOT[slot]}]   chính {e.main_text(i)}   {len(i[5]) if len(i) > 5 else 0} dòng phụ"
    )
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
        team = [e.profile(g, x) if x >= 0 else e.blank() for x in g["team"]]

        def trial():
            return e.arena.fight(e.synergy(tuple(team)), e.effective(g, g["frontier"]), True, 0)[
                "atk"
            ]

        prev = trial()
        team[g["team"].index(h)] = after
        lines.append(pair("DPS đội/boss", prev, change(prev, trial())))
    else:
        lines.append(pair("DPS cơ bản", round(loot.dps(before)), round(loot.dps(after))))

    def durability(u):
        return round(u.hp / ((1 - u.guard / 100) * (1 - u.evade / 100) * (1 - u.block / 200)))

    lines.append(
        pair("HP hiệu dụng", durability(before), change(durability(before), durability(after)))
    )
    if len(keys) > 2:
        lines += ["", pair("DÒNG PHỤ", "Đang mặc", "Món chọn")]
        for k in keys[2:]:
            lines.append(pair(k, old.get(k, "—"), new.get(k, "—")))
    return lines


def gear(g, m, j, results, w, h, detail=False, scroll=0):
    items = g["bag"] if m == "g" else results
    i = items[j]
    title = (
        "TRANG BỊ" if m == "g" else "ĐÃ MỞ"
    ) + f"    {j + 1}/{len(items)}    ·    {g['dust']} bụi"
    foot = (
        "↑↓ Chọn   D Chi tiết   "
        + ("Enter Mặc   U Rèn" if m == "g" else "G Tới món")
        + "   E Tự mặc   S Phân giải"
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
        a += ["  ↑ mạnh hơn  × chưa đủ cấp  – chưa mở", "  " + "─" * (left - 3)]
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
    owned = e.owned(g)
    j = owned[j % len(owned)]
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
        from afk_sh import ascend

        if ascend.waiting(g, i):
            meter = "đột phá Lv" + str(ascend.gate(g, i))
            meter = meter.ljust(size)[:size]
            line = (
                f"{mark} {e.HERO[i]:6} {g['level'][i]:4}   {meter} ●   {e.cp(e.profile(g, i)):>7}"
            )
        else:
            line = f"{mark} {e.HERO[i]:6} {g['level'][i]:4}   {meter} {int(100 * e.xp_progress(g, i)):2}%  {e.cp(e.profile(g, i)):>7}"
        if w >= 64:
            line += f"   {a:>6} {b:>7}"
        return (" › " if i == j else "   ") + line

    top = f"  ĐỘI    LC {e.team_cp(g):,}     {g['gold']:,}G   {g['xp']:,} EXP chung"
    from afk_sh import events

    foot = (
        "  P Đột phá  S Sao  Enter +1  X Max  1–3 Xếp đội  K Kỹ năng  D Trang bị"
        if w >= 74
        else " P Đột phá  S Sao  Enter +1  X Max  D Đồ"
    )
    from afk_sh import ascend

    x, y = e.cost(g, j)
    from afk_sh import arena

    bonds = e.bonds(e.lineup(g))
    details = [
        f"  {hero} Lv{lv} · hệ {arena.ELEMENTS[config.heroes[j].get('element', 0)]}"
        f"    EXP {xp:g} / {limit:,}",
        f"  S Tăng sao    {g['stars'][j]}★    {events.star_status(g, j)}",
        f"  Nâng thủ công   {x:,}G   {y:,} EXP chung   ·   tối đa Lv{ascend.gate(g, j)}",
        "  " + e.TRAIT[j],
        "  Phối hợp đội: " + (" · ".join(t for t, *_ in bonds) if bonds else "chưa có"),
    ]
    if h < 11:
        return [top, row(j), *details[: h - 3], foot]
    header = (
        "     TƯỚNG    LV   "
        + "EXP".ljust(size + 6)
        + "     LC"
        + ("      ATK      HP" if w >= 64 else "")
    )
    lines = [top, "", header] + [row(owned[k]) for k in window(len(owned), owned.index(j), h - 10)]
    lines += ["  " + "─" * min(68, w - 5), *details]
    if len(lines) + 3 < h:
        from afk_sh import tactics

        row_name = tactics.ROWS[tactics.orders(g, j).get("row", 0)]
        lines += [f"  Vị trí · {row_name}   M → Chiến thuật để đổi hàng và ưu tiên chiêu", ""]
    lines += ["  " + e.label(k) for k in g["gear"][j] if k][: max(0, h - len(lines) - 2)]
    return lines + [foot]


def stash(g):
    """Bag indices in Kho order: owned heroes first, then slot on the paper doll, best first."""
    return (g.get("_catalog") or catalog.Catalog()).order(g)


def lock(g, i):
    """Why an item cannot be worn yet, or '' when it can."""
    if i[0] not in g["owned"]:
        return f"Khóa · mở {e.HERO[i[0]]} ở Thành tựu"
    if not e.can_wear(g, i):
        return f"Khóa · cần Lv{i[4]} (còn {i[4] - g['level'][i[0]]} cấp)"
    return ""


def chests(g, w, h, j=0):
    """Kho: currencies, chests and every item not being worn."""
    if h < 12:
        order = stash(g)
        lines = [f" KHO   {e.loot_count(g)} rương   {len(order)} món"]
        for k in window(len(order), j, h - 3):
            item = g["bag"][order[k]]
            lines.append((" › " if k == j else "   ") + fit(e.label(item), w - 4))
        if not order:
            lines.append(" Túi trống")
        return lines + [" 1/2/3 Mở  Enter Xem  T Lọc  Esc"]
    counts = [0] * len(e.CHEST)
    for k, n in g["chests"].items():
        counts[int(k.split(":")[1])] += n
    keys = sorted(((int(s), n) for s, n in g.get("keys", {}).items() if n), reverse=True)
    waiting = e.loot_count(g["pending"])
    lines = [
        f"  KHO   Vàng {g['gold']:,}   ·   Bụi {g['dust']:,}   ·   ✦ Xu Thiên {g['coins']}"
        f"   ·   ⚷ Chìa boss {sum(n for _, n in keys)}",
        "  RƯƠNG  "
        + "   ".join(f"{name} {n}" for name, n in zip(e.CHEST, counts))
        + (f"   (+{waiting} chờ nhận)" if waiting else ""),
    ]
    tags = [
        f"⚷ Ải {s} {e.boss_name(s)} ×{n} · {'boss mới' if s > g['best'] else 'đánh lại'}"
        for s, n in keys
    ]
    if tags:
        row = "  CHÌA  "
        for t in tags:
            if len(row) + len(t) + 3 > w - 2 and row.strip() != "CHÌA":
                lines.append(row)
                row = "         "
            row += t + "   "
        lines.append(row)
        lines.append("         chìa mở boss đúng ải đó · M → Chọn ải → B đánh · K ghép 3 chìa cũ")
    else:
        lines.append("  CHÌA  chưa có  ·  quái thường ở mỗi ải rơi chìa của boss ải đó (0,1%)")
    lines.append(
        "  ĐÁ     "
        + "   ".join(
            f"{forge.STONE_ICON[k]} {name.removeprefix('Đá ')} {n}"
            for k, (name, n) in enumerate(zip(forge.STONES, forge.stones(g)))
        )
        + "   ·  dùng ở Rèn (U)"
    )
    from afk_sh import ascend

    seals, marks, gems = ascend.stock(g)
    owned = seals + marks + gems + ([f"vạn năng {g['omni']}"] if g.get("omni") else [])
    lines.append(
        "  HUY HIỆU " + ("   ".join(owned) if owned else "chưa có") + "   ·  dùng ở Đột phá (H → P)"
    )
    lines.append("  ─" + "─" * (w - 5))
    cache = g.get("_catalog") or catalog.Catalog()
    order = cache.order(g)
    better = len(cache.upgrades(g))
    active = " · ".join(v for v, x in zip(cache.labels(), cache.filters) if x >= 0)
    if active:
        lines[0] = "  T Lọc · " + active
    salvage = f"Tự phân giải ≤ {e.RARITY[g['filter']]}" if g["recycle"] else "Tự phân giải TẮT"
    lines.append(
        f"  T Lọc · {len(order)}/{len(g['bag'])} món"
        + (f"   ·   {j+1}/{len(order)}" if order else "")
        + (f"   ·   ↑ {better} mạnh hơn" if better else "")
        + f"   ·   A {salvage}"
    )
    lines.append(
        f"   {'TƯỚNG':6} {'Ô':10} {'TÊN':13} {'PHẨM':11} {'LV':>3}  {'CHÍNH':16} DÒNG   TRẠNG THÁI"
    )
    if len(lines) > h - 3:
        lines = lines[:2] + lines[-2:]
    room = max(1, h - len(lines) - 1)
    j = max(0, min(j, len(order) - 1))
    for k in window(len(order), j, room) if order else []:
        i = g["bag"][order[k]]
        mark = lock(g, i) or ("↑ mạnh hơn" if order[k] in cache.upgrades(g) else "")
        lines.append(
            fit(
                (" › " if k == j else "   ")
                + f"{e.HERO[i[0]]:6} {e.SHORT[i[1]]:10} {fit(e.NAMES[i[1]][i[0]], 13):13} "
                f"{e.RARITY[i[2]]:11} {i[4]:>3}  {fit(e.main_text(i), 16):16} {len(i[5]) if len(i) > 5 else 0:>3}   {mark}",
                w - 1,
            )
        )
    if not order:
        lines.append("   Không có món phù hợp · T đổi lọc" if active else "   Túi trống")
    foot = "  [1][2][3] Mở rương  Enter Xem  [E] Tự mặc  [S] Phân giải  [F] Ghép 3 món  [K] Ghép chìa  [A] Tự tách"
    if w < 90:
        foot = " F Ghép 3 món  K Ghép chìa  T Lọc  1/2/3 Mở  Enter Xem  E Mặc  S Tách  A Tự tách"
    if active:
        foot = " T Lọc  S tách/F ghép theo lọc  E mặc toàn túi"
    return lines[: h - 1] + [foot]


def spares(g, h, slot):
    """Bag items for one hero slot, best upgrade first: (bag index, item, LC change)."""
    base = e.cp(e.profile(g, h))
    found = [
        (n, i, e.cp(e.profile(g, h, i)) - base)
        for n, i in enumerate(g["bag"])
        if i[0] == h and i[1] == slot
    ]
    return sorted(found, key=lambda x: (e.can_wear(g, x[1]), x[2]), reverse=True)


ICON = ["†", "▣", "○", "⌂", "ψ", "ʟ", "◇", "◘", "✧", "ǫ"]
SLOTS = len(e.SLOT)
COLS = 5  # equipment grid: two rows of five boxes, in e.ORDER
LIST = {}  # where the spare list was drawn: row, column, first index (for clicks)


def box_width(w):
    return max(14, min(22, (w - 2 - COLS) // COLS))


def slot_box(g, hero, s, on, size):
    """One 3-line equipment box: name in the top border, item, main stat in the bottom border."""
    from afk_sh import colors

    i = g["gear"][hero][s]
    edge = (221, True) if on else colors.DIM
    tl, tr, bl, br, hz, vt = "┏┓┗┛━┃" if on else "┌┐└┘─│"
    better = sum(1 for _, x, d in spares(g, hero, s) if d > 0 and e.can_wear(g, x))
    head = f" {ICON[s]} {e.SHORT[s]} " + (f"↑{better} " if better else "")
    head = head[: size - 3]
    top = tl + hz + head + hz * max(0, size - 3 - len(head)) + tr
    top_tint = [edge, edge] + [(colors.TITLE, True)] * len(head)
    if better:
        top_tint[-len(f"↑{better} ") :] = [(colors.GOOD, True)] * len(f"↑{better} ")
    top_tint += [edge] * (len(top) - len(top_tint))
    inner = size - 4
    if i:
        level = forge.meta(i).get("level", 0)
        lv = f"+{level}" if level else ""
        name = fit(e.NAMES[s][hero], inner - len(lv) - (1 if lv else 0))
        text = name.ljust(inner - len(lv)) + lv
        tint = [colors.shine(i[2], x, len(name)) for x in range(len(name))]
        tint += [None] * (inner - len(lv) - len(name)) + [colors.DIM] * len(lv)
        foot = f" {e.main_text(i)} · {len(i[5]) if len(i) > 5 else 0} dòng "
        if len(foot) > size - 4:
            foot = f" {e.main_text(i)} "
        if len(foot) > size - 4:
            foot = " " + fit(e.main_text(i), size - 6) + " "
    else:
        text, tint, foot = "— trống —".ljust(inner), [colors.DIM] * inner, ""
    mid = vt + " " + text + " " + vt
    mid_tint = [edge, None] + tint + [None, edge]
    foot = foot[: size - 3]
    bottom = bl + hz * max(0, size - 3 - len(foot)) + foot + hz + br
    bottom_tint = [edge] * (size - 2 - len(foot)) + [252] * len(foot) + [edge, edge]
    return [(top, top_tint), (mid, mid_tint), (bottom, bottom_tint)]


def slot_bar(g, hero, slot, w):
    """Equipment grid like an RPG paper doll; the selected box has a heavy gold frame."""
    from afk_sh import colors

    size = box_width(w)
    out = []
    for row in range(0, SLOTS, COLS):
        lines = [["  ", [None, None]] for _ in range(3)]
        for s in e.ORDER[row : row + COLS]:
            for n, (text, tint) in enumerate(slot_box(g, hero, s, s == slot, size)):
                lines[n][0] += text + " "
                lines[n][1] += tint + [None]
        out += [colors.Painted(t, c) for t, c in lines]
    return out


def slot_at(w, x, y):
    """Which equipment box a click at column x on grid line y (0-5) falls on."""
    size = box_width(w)
    col = (x - 2) // (size + 1)
    if x < 2 or col >= COLS or (x - 2) % (size + 1) == size:
        return None
    k = (y // 3) * COLS + col
    return e.ORDER[k] if 0 <= y < 6 and k < SLOTS else None


def item_detail(g, i, width):
    """All lines of one item: main stat, affixes, passive, set, gems."""
    if not i:
        return ["Ô trống"]
    m = forge.meta(i)
    out = [
        fit(f"{e.RARITY[i[2]]}  Lv{i[4]}  +{m.get('level', 0)}/30  ★{m.get('stars', 0)}", width),
        fit(f"Chính   {e.main_text(i)}", width),
    ]
    out += [fit("  • " + d, width) for d in loot.details(i)]
    if "legend" in m:
        out.append(fit(forge.legend_text(m), width))
    extra = forge.SETS[m.get("set", 0)] + (
        " · Ngọc " + " ".join(m["gems"]) if m.get("gems") else ""
    )
    out.append(fit(f"Bộ {extra} · Vùng {e.ZONE[loot.zone_of(i)]}", width))
    return out


STAT_NAME = {
    "life": "HP",
    "guard": "giảm ST",
    "force": "ATK",
    "drain": "hút máu",
    "speed": "tốc đánh",
    "evade": "né",
    "crit": "chí mạng",
    "bonus": "ST chí mạng",
    "boss": "ST boss",
    "haste": "giảm hồi chiêu",
}


def stat_sheet(g, j, w, h, page=0):
    from afk_sh.ui import short

    hero = e.owned(g)[j // SLOTS % e.roster(g)]
    u = e.profile(g, hero)
    rows = []

    def stat(label, key, suffix="%", value=None):
        val = getattr(u, key) if value is None else value
        limit = loot.CAPS.get(key)
        cap = f"{limit}{suffix}" if limit else "—"
        rows.append(f"  {label:<15}  {str(val) + suffix:>9}   {cap:>5}")

    stat("ATK", "atk", "")
    stat("HP", "hp", "")
    stat("Tốc đánh", "speed", "", round(u.speed, 2))
    stat("Chí mạng", "crit")
    stat("ST chí mạng", "bonus", "%", 150 + u.bonus)
    stat("ST boss", "boss")
    stat("ST nguyên tố", "elem")
    stat("Xuyên giáp", "pierce", "")
    stat("Hút máu", "drain")
    stat("Giảm hồi chiêu", "haste")
    stat("Giảm sát thương", "guard")
    stat("Né tránh", "evade")
    stat("Chặn đòn", "block")
    stat("Kháng", "resist")
    stat("Hồi HP / lượt", "regen")
    for line in (
        "—  Không có trần tổng trên bảng tướng.",
        "Hút máu tính theo sát thương thực gây ra. Máu hồi không vượt HP tối đa.",
        "Mỗi đòn cách nhau ít nhất 0,3 giây. Xuyên giáp chỉ có tác dụng đến khi giáp địch về 0.",
    ):
        rows.extend("  " + part for part in wrap(line, w - 4))
    size = max(1, h - 3)
    pages = (len(rows) + size - 1) // size
    page %= pages
    return [
        f"  {e.HERO[hero]}    ·    CHỈ SỐ    {page + 1}/{pages}",
        "  Chỉ số              Giá trị    Trần",
        *[short(r, w - 1) for r in rows[page * size : (page + 1) * size]],
        "  D Trang tiếp    Esc Trở lại" if pages > 1 else "  Esc Trở lại",
    ]


def card(g, j, w, h, pick=0):
    """Hero card: sprite and stats, an 8-slot equipment grid, item detail and spare gear."""
    from afk_sh import battle_view, colors, events

    owned = e.owned(g)
    hero = owned[j // SLOTS % len(owned)]
    slot = j % SLOTS
    u = e.profile(g, hero)
    role = "Ra trận" if hero in g["team"] else "Dự bị"
    stars = "★" * g["stars"][hero] + "☆" * (events.MAX_STARS - g["stars"][hero])
    shard = f"Mảnh {g['shards'][hero]}/{events.SHARDS}" + (
        " · S nâng sao" if events.can_star(g, hero) else ""
    )
    tabs, spans, x = "  TƯỚNG ", [], 8
    for n, k in enumerate(owned):
        name = f"[{e.HERO[k]}]" if k == hero else f" {e.HERO[k]} "
        spans.append((x, x + len(name), n))
        tabs += name + " "
        x += len(name) + 1
    tabs += "  T đổi"
    tint = [None] * 2 + [(colors.TITLE, True)] * 5 + [None] * (len(tabs) - 7)
    for a_, b_, n in spans:
        k = owned[n]
        tint[a_:b_] = [(colors.HERO[k], True) if k == hero else colors.DIM] * (b_ - a_)
    LIST.update(tabs=spans)
    lines = [
        colors.Painted(tabs, tint),
        f"  {events.framed(g, e.HERO[hero].upper())}  ·  {e.ROLE[hero]}  ·  Lv{g['level'][hero]}"
        f"  ·  {stars}  ·  {role}  ·  {shard}",
    ]
    pct = e.xp_progress(g, hero)
    skin = e.appearance(g, hero)
    look = events.SKINS[skin]["name"] if skin is not None else "Mặc định"
    pet = e.pet_name(g, g["pet"]) if g["pet"] >= 0 else "—"
    from afk_sh import arena, kits, talents

    mastery = talents.mastery_level(g["mastery"][hero])
    from afk_sh.ui import number

    def fmt(n):
        return f"{n:,}" if n < 100000 else number(n)

    info = [
        f"ATK {fmt(u.atk)}    HP {fmt(u.hp)}    LC {fmt(e.cp(u))}    EXP {int(pct * 100)}%",
        f"Hút máu {u.drain}%    Tốc {u.speed:.2f}    Chí mạng {u.crit}%    ST boss +{u.boss}%",
        f"Giảm ST {u.guard}%    Né {u.evade}%    Chặn {u.block}%    Kháng {u.resist}%    Hồi HP {u.regen}%",
        f"{arena.ELEMENTS[u.element]} +{u.elem}%    VK Lv{mastery}/30    Đột phá {g['breaks'][hero]}/3    Điểm KN {kits.free(g, hero)}",
    ]
    if h >= 21:
        info += [
            f"Chiêu   {', '.join(a[0] for a in u.acts) or '—'}    ·    Giảm hồi chiêu {u.haste}%",
            f"Skin {look}   ·   Danh hiệu {g['title'] or '—'}   ·   Thú {pet}",
        ]
    zones = sorted(loot.zone_sets(g["gear"][hero]).items(), key=lambda x: -x[1])
    if zones and zones[0][1] >= 2 and h >= 22:
        z, n = zones[0]
        stat = STAT_NAME[loot.ZONE_STAT[z]]
        info.append(
            f"Bộ {e.ZONE[z]} {n}/8    ·    4 món +6% ATK/HP    6 món +10% {stat}    8 món +25%"
        )
    from afk_sh import chibi, forms

    if g.get("_hd"):
        from afk_sh import showcase

        left = w - 2 * len(info) - 3
        stats = [colors.Painted("  " + fit(stat, left - 3)) for stat in info]
        showcase.portrait(stats, left, g, hero, skin)
        lines.extend(stats)
    elif not g.get("_classic") and hero < len(forms.NAMES):
        size = min(14, 2 * len(info))
        rows = chibi.hero(hero, skin, 0, size, chibi.equipment(g, hero))
        for (text, tints), stat in zip(rows, info):
            line = "  " + text + "  " + fit(stat, w - size - 6)
            lines.append(
                colors.Painted(line, [None, None] + tints + [None] * (len(line) - size - 2))
            )
    else:
        art, _ = battle_view.look(g, hero)
        for k, text in enumerate(info):
            lines.append(f"  {art[k] if k < len(art) else '':7}   {fit(text, w - 14)}")
    lines += slot_bar(g, hero, slot, w)
    i = g["gear"][hero][slot]
    found = spares(g, hero, slot)
    pick = max(0, min(pick, len(found) - 1))
    col = max(22, (w - 8) * 3 // 10)
    list_w = w - 2 * col - 8
    worn = [f"ĐANG MẶC · {e.SHORT[slot].upper()}"] + item_detail(g, i, col)
    if found:
        chosen = found[pick][1]
        delta = found[pick][2]
        worn_lines = set(i[5]) if i and len(i) > 5 else set()
        detail = item_detail(g, chosen, col)
        # mark affix lines the worn item does not have
        for n, k in enumerate(chosen[5] if len(chosen) > 5 else {}):
            if k not in worn_lines and n + 2 < len(detail):
                detail[n + 2] = fit(detail[n + 2].replace("  • ", "  + ", 1), col)
        state = lock(g, chosen) or f"LC {delta:+,} nếu mặc"
        picked = [f"MÓN CHỌN · {pick + 1}/{len(found)}"] + detail + [fit(state, col)]
    else:
        picked = ["MÓN CHỌN", "Túi không có món", "cho ô này"]
    room = max(1, h - len(lines) - 2)
    shown = list(window(len(found), pick, room))
    right = [f"ĐỒ DƯ · {len(found)} món"]
    LIST.update(
        row=len(lines) + 1,
        col=2 * col + 8,
        first=shown[0] if shown else 0,
        hero=hero,
        slot=slot,
    )
    for n in shown:
        _, x, delta = found[n]
        mark = "×" if not e.can_wear(g, x) else "↑" if delta > 0 else " "
        note = f"Lv{x[4]}" if mark == "×" else f"{delta:+,}"
        right.append(
            ("›" if n == pick else " ")
            + fit(
                f"{mark} {e.RARITY[x[2]]:11} Lv{x[4]:<3} {len(x[5]) if len(x) > 5 else 0}d {note}",
                list_w,
            )
        )
    room = max(0, h - len(lines) - 1)
    for k in range(room):
        a = worn[k] if k < len(worn) else ""
        b = picked[k] if k < len(picked) else ""
        c = right[k] if k < len(right) else ""
        c = fit(c, max(1, w - 2 * col - 9))
        text = f"  {fit(a, col):{col}} │ {fit(b, col):{col}} │ {c}"
        if k == 0:
            text = colors.Painted(
                text,
                [None] * 2
                + [(colors.TITLE, True)] * col
                + [None] * 3
                + [(colors.TITLE, True)] * col
                + [None] * 3
                + [(colors.TITLE, True)] * len(c),
            )
        lines.append(text)
    foot = "  ? Chỉ số   ←→ Ô   ↑↓ Món   Enter Mặc   E Tự mặc   T Tướng   U Rèn   K Chiêu   S Sao   D Đội"
    return lines[: h - 1] + [
        fit(
            foot
            if w >= 95
            else "  ? Chỉ số   ←→ Ô   ↑↓ Món   Enter Mặc   T Tướng   U Rèn   K Kỹ năng",
            w - 1,
        )
    ]


def forge_view(g, item, options, j, w, h):
    """Forge screen: item card on top, a table of actions with cost and affordability."""
    m = forge.meta(item)
    hero, slot, rarity = item[0], item[1], item[2]
    lines = [
        f"  RÈN  ·  {e.NAMES[slot][hero]}  ·  {e.HERO[hero]}",
        f"  {e.RARITY[rarity]}  Lv{item[4]}   {main_stat(item)}   +{m.get('level', 0)}/30   "
        + f"★{m.get('stars', 0)}/5   {forge.SETS[m.get('set', 0)]}"
        + ("   KHÓA" if m.get("locked") else ""),
        "  " + " · ".join(loot.details(item)) if len(item) > 5 else "",
        f"  Ngọc: {' '.join(m.get('gems', [])) or '—'}      Bụi {g['dust']}",
        "  Đá: "
        + "   ".join(
            f"{forge.STONE_ICON[k]} {name.removeprefix('Đá ')} {n}"
            for k, (name, n) in enumerate(zip(forge.STONES, forge.stones(g)))
        ),
        "",
        f"  {'THAO TÁC':46}{'CHI PHÍ':>18}",
    ]
    rows = []
    kinds = ["đá đổi", "đá khóa", "đá thăng", "đá tinh"]
    for k, text in enumerate(options):
        name, _, cost = text.rpartition(" • ") if " • " in text else text.partition("   ")
        price = cost.strip().replace("dùng 1 bản trùng trong túi", "1 bản trùng")
        short = ""
        if any(x in price for x in kinds):
            n = next(n for n, x in enumerate(kinds) if x in price)
            if not forge.stones(g)[n] and not (n == 0 and g["dust"] >= forge.REROLL_DUST):
                short = "  (thiếu đá)"
        elif price[:1].isdigit() and int(price.split()[0]) > g["dust"]:
            short = "  (thiếu bụi)"
        rows.append(f"{name.strip():46}{price:>18}{short}")
    for k in window(len(rows), j, max(1, h - len(lines) - 1)):
        lines.append((" › " if k == j else "   ") + rows[k])
    return lines + ["  ↑↓ Chọn  Enter Làm  Esc Về  ·  Đá rơi khi đi ải và từ boss"]
