"""Animated event wheel: a ring of prizes, a pointer that slows down, a reveal card."""

import math

from afk_sh import colors as c

SPIN = 2.6  # seconds before the result card shows
# (icon, label, colour, words in a prize message that land here)
SEGMENTS = [
    ("❖", "Mảnh", 117, ("mảnh",)),
    ("♛", "Tướng", 213, ("TƯỚNG",)),
    ("▣", "Rương Cổ", 180, ("rương Cổ",)),
    ("◈", "Skin", 141, ("Skin Thường", "Skin Hiếm")),
    ("†", "Thần khí", 203, ("Thần khí",)),
    ("✧", "Sách", 117, ("sách",)),
    ("❦", "Danh hiệu", 222, ("Danh hiệu",)),
    ("▣", "Rương Thiên", 195, ("rương Thiên",)),
    ("ᘛ", "Thú", 114, ("THÚ", "TIẾN HÓA", " lên Lv")),
    ("◈", "Skin hiếm+", 213, ("Skin Siêu hiếm",)),
]
RANK = ["TƯỚNG", "THÚ", "TIẾN HÓA", "Thần khí", "Siêu hiếm", "Danh hiệu", "Skin", "skin"]


def best(prizes, rank=None):
    """The prize the pointer lands on when several were won at once."""
    for word in rank or RANK:
        for p in prizes:
            if word in p:
                return p
    return prizes[0]


def target(prize, segments=None):
    for k, (_, _, _, words) in enumerate(segments or SEGMENTS):
        if any(word in prize for word in words):
            return k
    return 0


def ease(x):
    return 1 - (1 - min(1.0, x)) ** 3


def render(
    prizes, t, coins, w, h, segments=None, rank=None, title=None, again=None, *, show_all=False, game=None
):
    segments = segments or SEGMENTS
    n = len(segments)
    land = target(best(prizes, rank), segments)
    steps = 3 * n + land
    at = round(ease(t / SPIN) * steps) % n
    done = t >= SPIN
    width = min(w - 2, 72)
    title = title or f"  VÒNG QUAY    ·    {len(prizes)} lượt    ·    Còn {coins} xu"
    again = again or (
        "  Enter quay tiếp    L nhật ký    Esc về" if coins else "  Hết xu    L nhật ký    Esc về"
    )
    if w < 50 and not show_all:
        title = f"  VÒNG QUAY   {len(prizes)} lượt   {coins} xu"
        again = "  Enter quay   L nhật ký   Esc" if coins else "  Hết xu   L nhật ký   Esc"
    if done:
        # Keep repeated drops and reserve space for the actions on short terminals.
        summary = [
            f"  {p}" + (f" ×{prizes.count(p)}" if prizes.count(p) > 1 else "")
            for p in dict.fromkeys(prizes)
        ]
        if not show_all:
            top = best(prizes, rank)
            keys = list(dict.fromkeys(prizes))
            line = summary.pop(keys.index(top))
            summary.insert(0, "  ★  " + line.strip())
        if len(summary) + 4 <= h:
            summary = ["", *summary, ""]
        if len(summary) > h - 2:
            summary = summary[: max(0, h - 3)] + ["  L xem đủ quà trong nhật ký"]
        if not show_all and w >= 48 and h >= len(summary) + 16:
            from afk_sh import engine as e
            from afk_sh import events, showcase

            skin = next(
                (s for s in events.SKINS if top.startswith("Skin ") and s["name"] in top), None
            )
            pet = next(
                (
                    i
                    for i, name in enumerate(e.PETS)
                    if name in top and ("THÚ" in top or "TIẾN HÓA" in top)
                ),
                None,
            )
            art = None
            hero = e.HERO.index(skin["hero"]) if skin else next(
                (i for i in events.RARE if "TƯỚNG SIÊU HIẾM" in top and e.HERO[i] in top), None
            )
            if game and game.get("_hd") and (hero is not None or pet is not None):
                panel = [c.Painted("  ") for _ in range(min(18, h - len(summary) - 2))]
                showcase.portrait(panel, 2, game, hero, skin["id"] if skin else None,
                                  pet, "TIẾN HÓA" in top)
                return [title, *panel, *summary, again]
            from afk_sh import chibi

            size = min(32, 2 * (h - len(summary) - 4))
            if hero is not None:
                art = chibi.hero(hero, skin["id"] if skin else None, t, size, chibi.equipment(game, hero))
            elif pet is not None:
                art = chibi.pet(pet, "TIẾN HÓA" in top, t, size)
            if art:
                for text, colors in reversed(showcase.framed(art, c.TITLE)):
                    summary.insert(0, c.Painted("  " + text, [None, None] + colors))
        return [title, *summary, again][:h]
    if h < 17 or w < 70:
        visible = min(n, (h - 3) // 2 * 2)
        items = [segments[(at + i) % n] for i in range(visible)]
        lines = [title, ""]
        for i in range(0, visible, 2):
            a, b = items[i : i + 2]
            lines.append(("  › " if not i else "    ") + f"{a[0]} {a[1]:<14}    {b[0]} {b[1]}")
        return lines + ["  Đang quay…    Enter xem quà"]
    rows = min(15, h - 4)
    cx, cy = width // 2, rows // 2
    rx, ry = min(26, width // 2 - 8), max(4, rows // 2 - 1)
    canvas = [[" "] * width for _ in range(rows)]
    paint = [[None] * width for _ in range(rows)]

    def put(y, x, text, tint=None):
        for i, ch in enumerate(text):
            if 0 <= y < rows and 0 <= x + i < width:
                canvas[y][x + i] = ch
                paint[y][x + i] = tint

    for k, (icon, label, tint, _) in enumerate(segments):
        angle = 2 * math.pi * k / n - math.pi / 2
        x = cx + round(rx * math.cos(angle))
        y = cy + round(ry * math.sin(angle))
        lit = k == at
        text = f"[{icon} {label}]" if lit else f" {icon} {label} "
        style = (tint, True) if lit else c.DIM
        put(y, x - len(text) // 2, text, style)
    # hub and pointer
    angle = 2 * math.pi * at / n - math.pi / 2
    for r in (0.35, 0.55, 0.75):
        x = cx + round(rx * r * math.cos(angle))
        y = cy + round(ry * r * math.sin(angle))
        put(y, x, "•" if r < 0.7 else "◆", (221, True))
    put(cy, cx - 4, "✦ QUAY ✦", (222, True))
    out = [c.Painted(title, [None] * 2 + [(c.TITLE, True)] * (len(title) - 2)), ""]
    for row, tint in zip(canvas, paint):
        text = "".join(row).rstrip()
        out.append(c.Painted("  " + text, [None, None] + tint[: len(text)]))
    return out + ["", "  Đang quay…    Enter xem quà"]


def preview(g, j, w, h, options):
    """Show the wheel before spending a coin. This view never samples a reward."""
    from afk_sh import events
    from afk_sh.ui import short

    wide = w >= 76
    width = min(63, w - 32 if wide else w - 4)
    height = min(15 if h >= 22 else 11, h - 6)
    if height % 2 == 0:
        height -= 1
    cx, cy = width // 2, height // 2
    canvas = [[" "] * width for _ in range(height)]
    tints = [[None] * width for _ in range(height)]

    def put(x, y, text, tint):
        start = x - len(text) // 2
        if 0 <= start and start + len(text) <= width:
            canvas[y][start : start + len(text)] = text
            tints[y][start : start + len(text)] = [tint] * len(text)

    rx, ry = cx - 7, cy
    for k in range(360):
        a = k * math.tau / 360
        put(cx + round((rx - 3) * math.cos(a)), cy + round((ry - 1) * math.sin(a)), "·", c.DIM)
    for k, (icon, label, color, _) in enumerate(SEGMENTS):
        a = k * math.tau / len(SEGMENTS) - math.pi / 2
        x, y = cx + round(rx * math.cos(a)), cy + round(ry * math.sin(a))
        text = icon + " " + label if width >= 44 and height >= 11 else icon
        # A blank on each side keeps the label clear of the ring dots.
        put(x, y, " " + text + " ", (color, True))
    put(cx, cy - 1, "▼", c.TITLE)
    put(cx, cy, "✦  QUAY  ✦", (c.TITLE, True))
    put(cx, cy + 1, "×10" if j else "×1", c.KEY)
    odds = events.odds(False)
    lines = [f"  Vòng quay    ·    {g['coins']} Xu Thiên"]
    lines.extend((" › " if k == j else "   ") + text for k, text in enumerate(options))
    lines.append("  " + "─" * (w - 5))
    for i, (row, tint) in enumerate(zip(canvas, tints)):
        text = "  " + "".join(row)
        paint = [None, None] + tint
        if wide:
            legend = ["TỶ LỆ MỖI LƯỢT", *odds] if height >= 11 else []
            at = i - (height - len(legend)) // 2
            entry = legend[at] if 0 <= at < len(legend) else ""
            text += "  │   " + entry
            paint += [c.DIM] * 6 + [(c.KEY, True) if at == 0 else 252] * len(entry)
        lines.append(c.Painted(text, paint))
    left = events.PITY - g["pity"]
    lines.append(short(f"  Tướng hiếm trong {left} lượt   ·   0,3%   ·   +10% ATK và HP cơ bản", w - 1))
    lines.append(
        " ↑↓ Chọn   Enter Quay   D Chi tiết   Esc"
        if w >= 45
        else " ↑↓ Chọn  Enter Quay  D Tỷ lệ  Esc"
    )
    return lines
