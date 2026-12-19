import os
import select
import shutil
import signal
import sys
from collections import deque

from afk_sh import ascend, catalog, colors, config, daily, forge

if os.name != "nt":
    import termios
    import tty
import time
import unicodedata

from afk_sh import engine as e
from afk_sh import events as ev
from afk_sh import forms, kits, studio, wheel
from afk_sh import progress as pg
from afk_sh.replay import Replay

ESC = "\033["
RESET = ESC + "0m"
N = len(e.SLOT)  # equipment slots per hero
PAGES = {
    "c": "Chiến lợi phẩm",
    "h": "Đội hình",
    "i": "Kho rương",
    "g": "Trang bị",
    "r": "Phù văn",
    "f": "Chọn nơi farm",
    "?": "AFK.sh · Phím tắt",
    "l": "Nhật ký",
    "o": "Mở rương",
}


def number(n):
    for v, s in [(1e9, "B"), (1e6, "M"), (1e3, "k")]:
        if n >= v:
            return f"{n / v:.1f}{s}"
    return str(int(n))


def duration(t):
    t = int(t)
    return f"{t // 3600:02}:{t // 60 % 60:02}:{t % 60:02}"


def bar(percent, n=15):
    k = max(0, min(n, round(n * percent)))
    return "━" * k + "·" * (n - k)


def short(s, w):
    line = ""
    for c in s:
        w -= 2 if unicodedata.east_asian_width(c) in "WF" else 1
        if w < 0:
            break
        line += c
    return line


def key(timeout=0.12):
    if os.name == "nt":
        import msvcrt

        if not msvcrt.kbhit():
            time.sleep(min(timeout, 0.16))
            return ""
        char = msvcrt.getwch()
        if char in ("\x00", "\xe0"):
            return {"?": "f5", "H": "up", "P": "down", "K": "left", "M": "right"}.get(msvcrt.getwch(), "")
        return char.lower()
    if not select.select([sys.stdin], [], [], timeout)[0]:
        return ""
    b = os.read(0, 1)
    if not b:
        return "q"
    if b == b"\x1b" and select.select([sys.stdin], [], [], 0.03)[0]:
        if os.read(0, 1) in (b"[", b"O") and select.select([sys.stdin], [], [], 0.03)[0]:
            c = os.read(0, 1)
            if c in (b"1", b"["):
                # xterm/Windows Terminal CSI 15~ and Linux console CSI [E.
                expected = b"5~" if c == b"1" else b"E"
                for byte in expected:
                    if not select.select([sys.stdin], [], [], 0.05)[0]:
                        return ""
                    if os.read(0, 1) != bytes([byte]):
                        return ""
                return "f5"
            if c == b"<":  # SGR mouse: ESC [ < b ; x ; y M|m
                seq = b""
                while seq[-1:] not in (b"M", b"m") and select.select([sys.stdin], [], [], 0.03)[0]:
                    seq += os.read(0, 1)
                return mouse(seq.decode("ascii", "ignore"))
            return {b"A": "up", b"B": "down", b"C": "right", b"D": "left", b"Z": "backtab"}.get(
                c, ""
            )
    return b.decode("ascii", "ignore").lower()


def write_picture(picture, keys):
    """Drain input during PTY backpressure, keeping each graphics packet intact."""
    fd = sys.stdout.fileno()
    data = memoryview(picture.encode("ascii"))
    blocking = os.get_blocking(fd)
    os.set_blocking(fd, False)
    try:
        while data:
            try:
                size = os.write(fd, data)
            except BlockingIOError:
                ready, _, _ = select.select([sys.stdin], [fd], [])
                if ready:
                    pressed = key(0)
                    if pressed:
                        keys.append(pressed)
                continue
            if not size:
                raise BrokenPipeError
            data = data[size:]
    finally:
        os.set_blocking(fd, blocking)


def mouse(seq):
    try:
        b, x, y = (int(v) for v in seq[:-1].split(";"))
    except ValueError:
        return ""
    # Ignore Shift, Alt and Ctrl on SGR wheel events.
    if b & ~28 == 64:
        return "up"
    if b & ~28 == 65:
        return "down"
    if b == 0 and seq.endswith("M"):
        return f"click:{x}:{y}"
    return ""


KEYS = {"Enter": "\r", "Esc": "\x1b"}


def buttons(lines):
    """Clickable buttons on screen: [X] Label, or footer-style 'X Label' segments.
    Returns (row, start column, end column, key) with 0-based display columns."""
    import re

    found = []
    for row, line in enumerate(lines):
        line = str(line)
        boxed, bare = [], []
        for m in re.finditer(r"\S+(?: \S+)*", line):
            seg = m.group()
            head = seg.split(" ", 1)[0]
            start = cells(line[: m.start()])
            span = (row, start, start + cells(seg))
            if re.fullmatch(r"\[[A-Z0-9?]\]", head):
                boxed.append((*span, head[1].lower()))
            elif seg in KEYS or (" " in seg and (head in KEYS or re.fullmatch(r"[A-Z?]", head))):
                bare.append((*span, KEYS.get(head, head.lower())))
        # Bare "X Label" pairs only count on key-hint lines (two or more of them).
        found += boxed + (bare if len(bare) >= 2 else [])
    return found


def pick(lines, x, y, j, m="", g=None):
    """Map a click on a list row to a list position. Returns (position, same row?) or None."""
    if m in ("skill", "wardrobe", "pets") and any(hasattr(v, "choice") for v in lines):
        if 0 <= y < len(lines):
            n, edge = getattr(lines[y], "choice", (None, 0))
            if n is not None and 0 <= x < edge:
                return n, False
        return None
    lines = [str(v) for v in lines]
    if m == "m":
        shown = pg.menu_of(g) if g is not None else pg.MENU
        groups = pg.groups_of(g) if g is not None else pg.GROUPS
        head = next((n for n, v in enumerate(lines) if groups[0][0] in v), None)
        if head is None or len(groups) < 2 or groups[1][0] not in lines[head]:
            if 0 < y < len(lines) - 2:
                for k, key_ in enumerate(shown):
                    if lines[y].strip(" ›●×✓▶") == pg.label(key_):
                        return k, k == j
            return None
        if y <= head:
            return None
        col = max(1, lines[head].index(groups[1][0]) - 3)
        group, row = min(len(groups) - 1, x // col), y - head - 1
        keys = groups[group][1]
        if row >= len(keys):
            return None
        k = shown.index(keys[row])
        return k, k == j
    top = next((n for n, v in enumerate(lines) if "›" in v[:5]), None)
    if top is None or not 0 <= y < len(lines):
        return None
    c = lines[top].index("›")

    def row(v):
        body = v[c + 1 :].strip()
        return v[: c + 1].strip() == "" and body and body[0] not in "─━"

    step = 1 if y > top else -1
    for n in range(top + step, y + step, step) if y != top else []:
        if not row(lines[n]):
            return None
    return j + (y - top), y == top and m not in ("skill", "pets", "wardrobe")


def cells(s):
    return sum(2 if unicodedata.east_asian_width(c) in "WF" else 1 for c in s)


def highlight(line, start, end):
    """Mark display columns [start, end) of a line as the focused button."""
    tint = list(getattr(line, "colors", [None] * len(line)))
    col = 0
    for i, ch in enumerate(line):
        if start <= col < end:
            tint[i] = "focus"
        col += cells(ch)
    return colors.Painted(str(line), tint)


def status(g):
    if g["boss"]:
        return "BOSS"
    if g["best"] == e.CAP:
        return "CLEAR"
    if g["gate"] or not g["auto"]:
        return "FARM"
    return wave_label(g)


def compact(g):
    p = g["pending"]
    return f"Ải {g['stage']:02} · LC {number(e.team_cp(g))} · {number(g['gold'])}G · {e.loot_count(p)} rương chờ"


from afk_sh.battle_view import combat, dashboard, wave_label


def menu(g, m, j, results, window=20):
    rows = []
    footer = "↑↓ chọn   Enter xác nhận   Esc trở lại"
    p = g["pending"]
    if m == "c":
        rows = [
            f"Thời gian   {duration(p['seconds'])}    •    {p['kills']} quái",
            f"Rương       +{e.loot_count(p)}",
            "",
            "Vàng và EXP đã tự vào ví.",
            "Enter nhận rương → Kho",
        ]
        footer = f"Offline tối đa {12 + g['runes'][3]}h   Esc quay lại"
    elif m == "h":
        for i in e.owned(g):
            name = e.HERO[i]
            a, b = e.stats(g, i)
            mark = str(g["team"].index(i) + 1) if i in g["team"] else "·"
            rows.append(
                f"{mark} {name:5} LC {e.cp(e.profile(g, i)):5}  Lv{g['level'][i]:3}  {e.ROLE[i]:8} {a} ATK  {b} HP"
            )
        sel = e.owned(g)[j]
        x, y = e.cost(g, sel)
        rows += ["", e.TRAIT[sel], f"Nâng 1 cấp   {x}G   {y} EXP"]
        for n, i in enumerate(g["gear"][sel]):
            rows.append(e.label(i) if i else e.SLOT[n] + "   —")
        rows += ["Chọn tướng, bấm 1/2/3 để đổi vào vị trí đó."]
        footer = "K kỹ năng   D xem đồ   ↑↓ tướng   Enter +1   X tối đa   1–3 đổi"
    elif m == "i":
        counts = [0] * 5
        for k, n in g["chests"].items():
            counts[int(k.split(":")[1])] += n
        rows = [f"Rương {name:<10}  ×{n}" for name, n in zip(e.CHEST, counts)]
        rows += [
            "",
            f"Túi  {len(g['bag'])} món   •   {g['dust']} bụi",
            "Mở rương hiếm trước. C nhận rương AFK.",
            "1 mở một   2 mở mười   3 mở hết",
            "G xem đồ   E mặc tốt nhất   S phân giải",
        ]
        footer = "Enter mở 10   G trang bị   Esc trở lại"
    elif m in ("g", "o"):
        bag = g["bag"] if m == "g" else results
        start = max(0, j - window)
        rows = [
            ("↑ " if e.better(g, i) else "  ") + e.label(i) for i in bag[start : j + window + 1]
        ] or ["Túi trống • I mở rương"]
        footer = (
            "Enter mặc   " if m == "g" else "G xem túi   "
        ) + "E mặc tốt nhất   S phân giải   Esc"
    elif m == "r":
        rows = []
        cap = len(e.RUNE_STAGES)
        for name, n in zip(e.RUNES, g["runes"]):
            cost = "MAX"
            if n < cap:
                cost = f"{e.rune_price(n):,} bụi"
                if gate := e.rune_gate(g, n):
                    cost += f" · cần qua ải {gate}"
            rows.append(f"{name:<15} {n:2}/{cap}   {cost}")
        rows += [
            "",
            "Mỗi cấp tăng "
            + ["12% vàng", "12% EXP", "10% xác suất rương", "1 giờ offline", "6% ATK và HP"][j],
            f"Kho bụi   {g['dust']}",
            "Cộng chung cho cả đội và giữ mãi, mua bằng bụi. Không gắn với tướng nào.",
        ]
        footer = "↑↓ chọn   Enter nâng   Esc"
    elif m == "f":
        rows = [("◆ " if g["priority"] == i else "  ") + x for i, x in enumerate(e.PRIORITY)]
        rows += ["", "Ải     Vàng/phút   EXP/phút   Rương/phút"]
        for s in sorted(range(1, g["frontier"] + 1), key=lambda s: abs(s - g["stage"]))[:6]:
            a, b, c = e.rates(g, s)
            rows.append(
                f"{s:3}   {a:9.0f}   {b:8.0f}   {c:8.2f}" + ("   ←" if s == g["stage"] else "")
            )
        footer = "Enter áp dụng sau boss   A tự vượt   Esc"
    elif m == "l":
        rows = [
            text + (f" ×{count}" if count > 1 else "") for text, count in reversed(g["history"][-10:])
        ] or list(reversed(g["log"][-10:]))
        rows.append(f"Tổng quái   {g['kills']:,}")
        footer = "↑↓ lịch sử gần nhất  Esc"
    elif m == "?":
        rows = [
            "BẮT ĐẦU",
            "  I → 3 → E   mở hết rương rồi tự mặc đồ tốt nhất",
            "  C           nhận rương tích được khi vắng (vàng, EXP tự vào ví)",
            "  H → P       đột phá khi tướng dừng ở Lv10, 20, 30 …",
            "  M           mọi hoạt động · ● có việc  ✓ xong  × khóa",
            "  K → P xem chiêu · K → T phòng tập · Y đổi hiệu ứng",
            "  Tủ đồ: P thử, X đổi dáng, T bộ đội · Thú: P xem tiến hóa",
            "TRẬN ĐẤU",
            "  J ẩn/hiện trận, giữ menu · V một dòng · B đánh boss ngay",
            "  A bật/tắt tự vượt ải · F chọn ải farm",
            "  Boss cần ⚷ chìa: rơi từ quái thường ở chính ải boss",
            "  Thua boss: tự farm, M → Trận thua xem lý do",
            "  Thử thách: Enter bỏ qua · F tua · R xem lại",
            "KHO & TRANG BỊ (I hoặc G)",
            "  1 / 2 / 3 mở 1 / 10 / hết rương · E tự mặc · S phân giải",
            "  A cài tự phân giải · T lọc · F ghép 3 món · K ghép chìa",
            "  Enter xem so sánh · U rèn: cường hóa, sao, ngọc, thăng phẩm,",
            "    đổi / khắc / tinh luyện dòng, khảm Rune",
            "  Cấp đồ theo bậc 0, 10, 25, 50, 75 … · Thần thoại chỉ từ thăng/ghép",
            "ĐỘI (H)",
            "  ↑↓ chọn · Enter +1 cấp · X tối đa · 1–3 xếp đội",
            "  P đột phá · S tăng sao · D đồ đang mặc · K kỹ năng · R phù văn",
            "  Kỹ năng: Enter học/nâng · L lắp/tháo · 1–4 chọn nhánh",
            "MẠNH LÊN (M)",
            "  Đột phá: vàng, Huy hiệu (đúng sao độ khó), Tinh chất và mảnh ở Lv50/100/150",
            "  Lv200: phá ải 100 rồi trùng sinh bằng Hồn Tinh (M → Boss ải 100)",
            "  Rune: khảm vào lỗ đồ (0–4 lỗ theo phẩm), cường hóa tới +10",
            "  Hầm ngục: Hầm Rune và Đền Huy hiệu, 10 tầng, 10 vé mỗi ngày, ←→ đổi hầm",
            "HÔM NAY & SỔ TAY (M)",
            "  Boss ngày theo thứ cho Tinh chất · Tháp theo mùa 14 ngày",
            "  Thành tựu mở tướng · Vòng quay và Cửa hàng xu: skin, thú, Lyra/Vex",
            "  Tủ đồ, Thú, Danh hiệu, Thành tựu, Sưu tập · afk gallery xem hình",
            "KHÁC",
            "  F5 lưu ngay và đồng bộ nếu bật cloud · Q lưu và thoát",
            "  L nhật ký · chuột hoặc Tab chọn nút rồi Enter",
            "  Đóng game vẫn tích thưởng, tối đa " + f"{12 + g['runes'][3]}h kể từ lần lưu cuối.",
            "  LC = lực chiến · ↑ mạnh hơn · × chưa đủ cấp",
        ]
        footer = "↑↓ cuộn  Esc trở lại"
    return rows, footer


from afk_sh import panels


def panel(g, m, j, results, w, h, detail=False, scroll=0):
    if m == "h":
        return panels.team(g, j, w, h)
    if m == "i":
        return panels.chests(g, w, h, j)
    if m == "worn":
        return panels.card(g, j, w, h, scroll)
    if m in ("g", "o") and (g["bag"] if m == "g" else results):
        return panels.gear(g, m, j, results, w, h, detail, scroll)
    rows, footer = menu(g, m, j, results, h)
    if m in ("o", "g"):
        j = min(j, h)
    title = PAGES[m]
    if m == "h":
        title += f" • LC {e.team_cp(g):,}"
    if m == "o":
        title += f" ×{len(results)}"
    if m == "g":
        title += f" ×{len(g['bag'])}"
    header = f" {title}   {number(g['gold'])}G   {number(g['xp'])} EXP   {number(g['dust'])} bụi"
    size = h - 3
    start = min(max(0, j - size // 2), max(0, len(rows) - size))
    if m == "c" and size < len(rows):
        p = g["pending"]
        rows = [
            f"+{e.loot_count(p)} rương",
            "Enter nhận vào Kho",
        ]
    if m == "i" and size < len(rows):
        rows = [
            f"{e.loot_count(g)} rương   {len(g['bag'])} món",
            "1 mở 1   2 mở 10   3 mở hết",
            "G túi   E mặc   S phân giải",
        ]
    if m == "f" and size < 5:
        rows = [rows[j]]
        j = 0
        start = 0
    if m in ("h", "r") and size < len(rows):
        cutoff = e.roster(g) if m == "h" else 5
        rows = [rows[j]] + (
            [rows[cutoff + 2], rows[cutoff + 1]] + rows[cutoff + 3 :]
            if m == "h"
            else rows[cutoff + 1 :]
        )
        j = 0
        start = 0
    return (
        [header]
        + [
            (" › " if i == j and m in ("h", "g", "o", "r", "f") else "   ") + line
            for i, line in enumerate(rows)
            if start <= i < start + size
        ]
        + [" " + footer]
    )


def rank(g, i):
    """Upgrades first, then wearable items, then items the hero cannot wear yet."""
    if i[0] not in g["owned"]:
        return 3
    if not e.can_wear(g, i):
        return 2
    return 0 if e.better(g, i) else 1


def sort_bag(g):
    g["bag"].sort(key=lambda i: rank(g, i))


def swap(g, j, slot):
    if g["mission"] and g["mission"][0] == j:
        return "Tướng đang viễn chinh"
    if j in g["team"]:
        old = g["team"].index(j)
        g["team"][old] = g["team"][slot]
    g["team"][slot] = j
    e.changed(g)
    return f"{e.HERO[j]} → vị trí {slot + 1}"


def style(lines, args, w):
    palette = config.themes[args.theme]
    out = []
    for n, line in enumerate(lines):
        if args.ascii:
            import unicodedata

            line = line.translate(
                str.maketrans(
                    {
                        "━": "#",
                        "─": "-",
                        "·": ".",
                        "›": ">",
                        "←": "<",
                        "→": ">",
                        "↑": "^",
                        "↓": "v",
                        "đ": "d",
                        "Đ": "D",
                        "×": "x",
                        "★": "*",
                        "◆": "*",
                        "●": "*",
                        "✓": "+",
                        "↔": "=",
                        "✧": "*",
                        "✦": "*",
                        "•": ".",
                    }
                )
            )
            line = (
                "".join(
                    c for c in unicodedata.normalize("NFD", line) if not unicodedata.combining(c)
                )
                .encode("ascii", "replace")
                .decode()
            )
        cut = short(line, w - 1)
        if isinstance(line, colors.Painted) and not args.ascii:
            cut = colors.Painted(cut, line.colors[: len(cut)])
        line = cut
        if args.theme == "color" and not args.ascii:
            out.append(colors.rich(line, n, n == len(lines) - 1))
            continue
        if not palette and (
            line.startswith(" ›") or any(t in line for t in ("TRANG BỊ", "DÒNG PHỤ", "HIỆU QUẢ"))
        ):
            line = ESC + "1m" + line + RESET
        if palette:
            line = (
                ESC
                + f"38;5;{palette[0 if n == 0 else 2 if n == len(lines) - 1 or line.startswith(' ›') else 1]}m"
                + line
                + RESET
            )
        out.append(line)
    return out


def loop(g, args):
    previous = colors.STILL
    colors.STILL = args.no_animation
    try:
        from afk_sh import dots

        canvas = dots.Canvas()
        try:
            play(g, args, canvas)
        finally:
            canvas.close()
    finally:
        colors.STILL = previous


def play(g, args, canvas):
    m = ""
    j = 0
    results = []
    focus = None
    scroll = 0
    detail = False
    spare = 0  # cursor in the hero card's spare-gear list
    spun = [[], 0.0, 0, "wheel"]  # animation: prizes, start, 1 or 10 spins, wheel or daily
    forced = args.compact or args.minimal
    chibi = getattr(args, "chibi", False)
    hidden = args.hide_battle or (g.get("hide_battle", False) and not chibi)
    collapsed = g["compact"] and not (args.hide_battle or chibi)
    hero = 0
    cache = catalog.Catalog()
    grid_rarity = 0
    guide = False
    activities = ["m", "confirm"] + pg.PAGES
    replay = None
    auto_floors = False
    dialog = None
    reveal = None
    preview_form = None
    effects = getattr(args, "effects", None) or g.get("effects", "normal")
    menu_index = 0
    info_page = 0
    back = []
    last_enter = -1.0
    old = []
    dims = None
    pages = ["", "i", "g", "h", "r", "f", "l", "?"]
    note = ""
    until = 0
    tab = None  # index into the on-screen buttons, moved with Tab
    shown = []
    plain = []
    saved = time.monotonic()
    previous = time.time() - g["stamp"]
    summary = g.pop("_away", "")
    welcome = []
    if isinstance(summary, tuple):
        summary, before = summary
        welcome = studio.welcome(g, before)
    if summary:
        note, until = " " + summary, saved + 15
    elif previous > 60:
        note = " Đã tính AFK • vàng, EXP vào ví • C nhận rương"
        until = saved + 5
    save_message = ""
    save_until = 0
    keys = deque()
    session = getattr(args, "session", None)
    while True:
        now = time.monotonic()
        if session:
            if session.frame(g):
                # Another client may have spent a ticket or changed dungeons.
                if m == "replay":
                    replay.auto = False
                    replay.next_floor = 0
                cache.reset()
                dialog = None
            if session.notice:
                note, until = session.notice, now + 3
        else:
            e.sync(g, time.time())
        w, h = shutil.get_terminal_size()
        colors.LIVE[0] = m in ("wardrobe", "pets") and w >= 72 and h >= 19
        if g["fallen"]:
            return
        if now - saved >= 10:
            e.save(g)
            saved = now
        w, h = shutil.get_terminal_size()
        if dims != (w, h):
            old = []
            dims = (w, h)
            sys.stdout.write(ESC + "2J")
        view = cache.view(g)
        view.update(
            effects=effects, _still=args.no_animation, _classic=args.ascii or args.theme != "color"
        )
        view["_hd"] = (
            not canvas.failed
            and not view["_classic"]
            and not args.no_animation
            and not os.getenv("AFK_NO_DOTS")
            and w >= 72
            and h >= 20
            and sys.stdout.isatty()
        )
        if m != "wardrobe" or (preview_form and preview_form[0] != hero):
            preview_form = None
        if preview_form:
            view["_preview_form"] = preview_form[1]
        comparison = m == "g" and bool(back) and back[-1][0] == "i"
        order = cache.order(view) if m == "i" or comparison else []
        if comparison:
            if not order:
                m, j, hero = back.pop()
                continue
            # Keep comparison and scrolling in the same filtered order as Kho.
            view["bag"] = [g["bag"][idx] for idx in order]
        limit = {
            "worn": N * e.roster(g),
            "i": max(1, len(order)),
            "grid": N,
            "filters": len(catalog.FILTERS),
            "g": len(view["bag"]),
            "o": len(results),
            "h": e.roster(g),
            "r": 5,
            "f": 5,
            "?": len(menu(g, "?", 0, [], h)[0]) if m == "?" else 1,
            "l": min(10, len(g["history"] or g["log"])) + 1,
        }.get(m, 1)
        if m == "forge" and not any(item is focus for item in g["bag"]) and not any(
            item is focus for row in g["gear"] for item in row
        ):
            m, focus = "", None
            note, until = "Trang bị đã đổi • chọn lại món cần rèn", now + 3
        if m == "forge":
            limit = len(forge.options(focus))
        if m in activities:
            ev.CURSOR["j"] = j
            data = pg.rows(view, m, hero)
            limit = len(data[1])
        if m != "replay":  # keep the selected dungeon floor or tower stance
            j = max(0, min(j, limit - 1))
        if w < 40 or h < 5:
            lines = [compact(g)] if not m else ["Cần 40 cột × 5 dòng • Esc quay lại"]
        elif dialog:
            if isinstance(dialog, studio.Practice):
                lines = dialog.render(view, w, h, now)
            else:
                lines = dialog.render(view, w, h, 0.86 if args.no_animation else now % 1.6)
            colors.LIVE[0] = not args.no_animation
        elif m == "worn" and guide:
            lines = panels.stat_sheet(view, j, w, h, info_page)
        elif m == "replay":
            lines = replay.render(now, w, h)
            if args.no_animation or hidden:
                lines[-1] = lines[-1].replace("R xem lại  ", "")
        elif m == "forge":
            lines = panels.forge_view(g, focus, forge.options(focus), j, w, h)
        elif m == "spin":
            if spun[3] == "daily":
                lines = wheel.render(
                    spun[0],
                    wheel.SPIN + 1 if args.no_animation else now - spun[1],
                    g["coins"],
                    w,
                    h,
                    daily.SEGMENTS,
                    daily.RANK,
                    f"  RƯƠNG BOSS NGÀY   ·   {len(spun[0])} quà   ·   {daily.done(g)}/3 tầng",
                    "  Enter đánh tầng tiếp   Esc về boss ngày"
                    if daily.done(g) < len(daily.TIERS)
                    else "  Đã hạ cả 3 tầng · Esc trở về",
                    show_all=True,
                )
            else:
                lines = wheel.render(
                    spun[0],
                    wheel.SPIN + 1 if args.no_animation else now - spun[1],
                    g["coins"],
                    w,
                    h,
                    game=view,
                )
        elif m == "grid":
            lines = catalog.grid(g, j, grid_rarity, w, h)
        elif m == "filters":
            lines = cache.panel(view, j, h)
        elif m in activities:
            lines = pg.panel(view, m, j, hero, h, w, info_page, data)
            if m in pg.PAGES:
                if guide:
                    lines = pg.guide(view, m, hero, j, w, h, data)
                if m not in g["guides"] and not guide and now >= until:
                    g["guides"].append(m)
                    note = "? " + pg.HINTS.get(m, "Đồ đặc trưng tăng vàng cho cả đội")
                    until = now + 5
        elif m:
            lines = panel(view, m, j, results, w, h, detail, spare if m == "worn" else scroll)
        elif forced or collapsed:
            lines = [
                f"{g['stage']:02}  {number(g['gold'])}G  [{e.loot_count(g['pending'])}]"
                if args.minimal
                else compact(g)
            ]
        elif hidden:
            lines = dashboard(view, w, h)
        else:
            lines = combat(view, w, h, args.speed, args.no_animation)
        from afk_sh import onboard

        done = "" if dialog else onboard.check(g, m)
        if done:  # keep the game's own message and add the tutorial's
            note = (note.rstrip() + " · " if now < until and note.strip() else " ") + done
            until = now + 4
        if welcome and now >= until:
            welcome = []
        if welcome and not m and not (forced or collapsed) and now < until and h >= 10:
            lines = welcome[: h - 2] + [" C nhận rương  I kho  Esc đóng"]
            note = ""
        card = False
        if reveal and not dialog and m == reveal.page and now < reveal.end:
            card = reveal.page == "ascend" or (
                reveal.page in ("o", "i", "forge") and reveal.rare and h >= 10 and w >= 48
            )
            reveal.draw(lines, w, h, now, args.no_animation)
            colors.LIVE[0] = not args.no_animation
        if not dialog and note and now < until and (m or not (forced or collapsed)):
            if h > len(lines):
                lines.append(" " + note)
            elif (
                len(lines) >= 3
                and not card
                and not welcome
                and (m in ("album", "book", "skill", "pets", "wardrobe") or "LC " in note)
            ):
                lines[-2] = " " + note
        guide_line = (
            onboard.banner(g, w) if not dialog and not (forced or collapsed) and h >= 8 else ""
        )
        if guide_line and not welcome and not card:
            painted = colors.Painted(guide_line, [(colors.TITLE, True)] * len(guide_line))
            if h > len(lines):
                lines.append(painted)
            elif len(lines) >= 3:
                lines[-3] = painted  # keep the key row and any message, give up a content row
        lines = lines[:h]
        if now < save_until and h > 0:
            # Dedicated status line, also visible over dialogs and compact mode.
            if len(lines) < h:
                lines.append(save_message)
            else:
                lines[-1] = save_message
        plain = list(lines)
        shown = buttons(lines)
        if tab is not None and shown:
            tab %= len(shown)
            row, a, b, _ = shown[tab]
            lines[row] = highlight(lines[row], a, b)
        picture = ""
        if view["_hd"]:
            for idx, line in enumerate(lines):
                if hasattr(line, "dots_state"):
                    end = idx + 1
                    while end < len(lines) and getattr(lines[end], "dots_area", False):
                        end += 1
                    if keys:
                        picture = None
                    else:
                        picture = canvas.frame(line.dots_state, w, end - idx, idx + 1, live=True)
                    if canvas.failed:
                        lines[idx] = "  Chibi cần Ghostty/Kitty và afk-render (Rust)"
                    elif picture != "":
                        colors.LIVE[0] = True
                        left = line.dots_state.get("wardrobeLeft", 0)
                        if left:
                            lines[idx:end] = [
                                colors.Painted(row[:left], row.colors[:left])
                                for row in lines[idx:end]
                            ]
                        else:
                            lines[idx:end] = [""] * (end - idx)
                        if picture is None and not canvas.visible and not left:
                            lines[idx] = "  Đang tải trận chibi…"
                    break
        if picture == "":
            canvas.clear()
        lines = style(lines, args, w)
        out = []
        for n in range(max(len(old), len(lines))):
            line = lines[n] if n < len(lines) else ""
            if n >= len(old) or line != old[n]:
                out.append(f"{ESC}{n + 1};1H" + line + ESC + "K")
        if out:
            sys.stdout.write("".join(out))
            sys.stdout.flush()
        if picture:
            write_picture(picture, keys)
        old = lines
        animated_fight = (
            (not m and not hidden and not collapsed and not forced)
            or m == "replay"
            or isinstance(dialog, studio.Practice)
            or isinstance(dialog, studio.Dialog)
            and dialog.mode in ("skin", "skill")
        )
        fast = animated_fight and not view.get("_classic") and effects != "low"
        interval = (1 / 30 if picture != "" else 0.05) if fast else 0.12
        k = keys.popleft() if keys else key(
            max(0.001, interval - (time.monotonic() - now))
            if not args.no_animation and (m == "spin" or colors.LIVE[0] or animated_fight)
            else 0.55
        )
        if not k and m == "replay" and replay.done and replay.auto and replay.deadline:
            if time.monotonic() >= replay.deadline:
                k = "n"
        if not k:
            continue
        if k == "f5":
            if session:
                save_message = session.save_now()
            else:
                e.sync(g, time.time())
                e.save(g)
                save_message = "✓ Đã lưu Local"
            save_message += time.strftime(" • %H:%M:%S")
            save_until = time.monotonic() + 4
            continue
        if session and k in ("q", "z", "\x03"):
            break
        # Navigation only touches the local cursor. Avoid two full save transfers per wheel tick.
        if m in ("i", "o", "g") and not dialog and not guide and k in ("up", "down"):
            tab = None
            until = 0
            # A trackpad sends bursts of SGR wheel events. Draw once per burst,
            # preserving the next non-navigation key for the normal dispatcher.
            for tick in range(32):
                j = max(0, min(limit - 1, j + (1 if k == "down" else -1)))
                if tick == 31 or keys or os.name == "nt" or not sys.stdin.isatty():
                    break
                if not select.select([sys.stdin], [], [], 0)[0]:
                    break
                k = key(0)
                if k not in ("up", "down"):
                    if k:
                        keys.append(k)
                    break
            reveal = None
            scroll = 0
            continue
        if k == "j" and not hidden and not dialog and not guide:
            canvas.clear()  # remove graphics before waiting for the save lock
        if session and session.frame(g, "begin"):
            auto_floors = False
            if replay:
                replay.auto = False
                replay.next_floor = 0
            cache.reset()
            dialog = None
            note, until = session.notice, now + 3
            continue
        reveal = None
        if card and k in (" ", "\x1b"):
            tab = None
            continue
        if welcome:
            welcome = []
            until = 0
        if k != "d" and not k.startswith("click:"):
            info_page = 0
        if k.startswith("click:"):
            _, x, y = k.split(":")
            x, y = int(x) - 1, int(y) - 1
            k = next((b[3] for b in shown if b[0] == y and b[1] <= x < b[2]), "")
            tab = None
            if not 0 <= y < len(plain):
                continue
            if dialog and not k:
                continue
            if not k and m == "grid" and 0 < y < len(plain) - 2:
                selected = next((n for n, line in enumerate(plain) if line.startswith(" › ")), None)
                if selected is not None and 14 <= x < 32:
                    j += y - selected
                    grid_rarity = (x - 14) // 3
                continue
            if not k and m == "worn" and any(ch in str(plain[y]) for ch in "┏┌┗└"):
                top = next(n for n, line in enumerate(plain) if "┏" in line or "┌" in line)
                s = panels.slot_at(w, x, y - top)
                if s is not None:
                    j, spare = j // N * N + s, 0
                continue
            if not k and m == "worn" and y == 0:
                hit = next((n for a, b, n in panels.LIST.get("tabs", []) if a <= x < b), None)
                if hit is not None:
                    j, spare = hit * N + j % N, 0
                continue
            if (
                not k
                and m == "worn"
                and y >= panels.LIST.get("row", 99)
                and x >= panels.LIST["col"]
            ):
                n = panels.LIST["first"] + y - panels.LIST["row"]
                if n == spare:
                    k = "\r"
                else:
                    spare = n
                    continue
            if not k:
                hit = pick(plain, x, y, j, m, g)
                if not hit:
                    continue
                if not hit[1]:
                    info_page = 0
                    j = max(0, min(hit[0], limit - 1))
                    continue
                k = "\r"
        elif k in ("\t", "backtab"):
            if shown:
                step = 1 if k == "\t" else -1
                tab = (0 if step > 0 else -1) if tab is None else tab + step
                tab %= len(shown)
            continue
        elif tab is not None:
            if k in ("\r", "\n") and shown:
                k = shown[tab % len(shown)][3]
            tab = None
        if not session:
            e.sync(g, time.time())
        if k in ("q", "z", "\x03"):
            break
        enter = k in ("\r", "\n", " ")
        if dialog:
            if w < 40 or h < 5:
                if k == "\x1b":
                    dialog = None
                continue
            response = (
                dialog.handle(k, time.monotonic(), args.no_animation or hidden)
                if isinstance(dialog, studio.Practice)
                else dialog.handle(k, g)
            )
            if response is not None:
                dialog, tab = None, None
                note, until = response, now + 4 if response else 0
                if response:
                    cache.reset()
                    e.save(g)
            continue
        if enter and (m in ("replay", "spin") or m in pg.BATTLES):
            at = time.monotonic()
            gap, last_enter = at - last_enter, at
            if gap < 0.22:
                continue
        if guide:
            if m == "worn" and k == "d":
                info_page += 1
                continue
            guide = False
            until = 0
            continue
        if not m and k == "y":
            modes = ("low", "normal", "ultra")
            effects = modes[(modes.index(effects) + 1) % 3]
            g["effects"] = effects
            note, until = "Hiệu ứng · " + effects.upper() + " · Y đổi", now + 3
            e.save(g)
            continue
        if m in ("skill", "pets", "wardrobe") and w >= 40 and h >= 5:
            if m == "skill":
                ids = kits.ids(hero)
                if k == "t":
                    dialog = studio.Practice(view)
                elif k == "p" and j < len(ids):
                    dialog = studio.Dialog("skill", hero, j)
                elif enter and j == len(ids) + 1:
                    dialog = studio.Dialog("reset", hero)
                elif k in ("1", "2", "3", "4") and j < len(ids) and ids[j].startswith("a"):
                    tier = int(k) - 1
                    sid = ids[j]
                    if kits.level(g, hero, sid) >= kits.TIERS[tier] and (
                        tier != 3 or kits.reborn(g, hero)
                    ):
                        old_pick = pg.picks_of(g, hero, sid)[tier]
                        dialog = studio.Dialog("branch", hero, j, tier, old_pick or 0)
            elif m == "wardrobe" and hero < len(forms.NAMES) and k in ("[", "]", "g"):
                index = forms.current(view, hero)
                if k == "g":
                    note, until = forms.pin(g, hero, index), now + 3
                    preview_form = None
                    e.save(g)
                else:
                    index = (index + (1 if k == "]" else -1)) % len(forms.LEVELS)
                    preview_form = (hero, index)
                    note, until = forms.NAMES[hero][index], now + 2 if w < 72 or h < 19 else 0
                continue
            elif k == "p":
                dialog = studio.Dialog("pet" if m == "pets" else "skin", hero, j)
            elif m == "wardrobe" and k == "t":
                dialog = studio.Dialog("theme")
            elif m == "wardrobe" and k == "x":
                note, until = studio.outfit(g, hero, j), now + 3
                e.save(g)
                continue
            if dialog:
                tab, until = None, 0
                continue
        if k == "?" and (m in pg.PAGES or m == "worn"):
            guide = True
            until = 0
            continue
        if m == "filters":
            if k in ("up", "down"):
                j = (j + (1 if k == "down" else -1)) % len(catalog.FILTERS)
            elif k in ("left", "right"):
                cache.cycle(j, 1 if k == "right" else -1)
            elif k == "0":
                cache.filters[:] = [-1] * len(catalog.FILTERS)
            elif enter or k in ("t", "\x1b"):
                m, j = "i", 0
            continue
        if m == "grid":
            if k in ("left", "right"):
                grid_rarity = (grid_rarity + (1 if k == "right" else -1)) % len(e.RARITY)
                continue
            if enter:
                back.append((m, j, hero))
                m, j = "i", 0
                until = 0
                continue
        if m == "album" and j == 0 and k == "g":
            back.append((m, j, hero))
            m = "grid"
            j, grid_rarity = next(iter(pg.missing(g)), (0, 0))
            until = 0
            continue
        if m == "i" and k == "t":
            m, j = "filters", 0
            until = 0
            continue
        if k == "j":
            hidden = not hidden if not (forced or collapsed) else True
            if forced or collapsed:
                forced = collapsed = g["compact"] = False
            g["hide_battle"] = hidden
            if hidden:
                canvas.clear()
            if m == "replay" and hidden:
                replay.done = True
            note = "Đã ẩn trận · J hiện lại" if hidden else "Đã bật cảnh chiến đấu · J để ẩn"
            until = time.monotonic() + 3
            e.save(g)
            continue
        if m == "replay":
            if k == "a" and replay.next_floor:
                replay.auto = not replay.auto
                replay.deadline = 0
                continue
            if not replay.done:
                if k == "f":
                    at = time.monotonic()
                    speed = min(32, replay.speed * 2)
                    replay.start = at - (at - replay.start) * replay.speed / speed
                    replay.speed = speed
                elif enter or k == "\x1b":
                    replay.done = True
                continue
            if k == "n" and replay.next_floor:
                if pg.next_floor(g, replay.source, j, True) != replay.next_floor:
                    m = replay.source
                    continue
                m, auto_floors, k = replay.source, replay.auto, "\r"
                if m == "dungeon":
                    j = pg.dungeon_cursor(g)
            elif k == "r" and not args.no_animation and not hidden:
                replay.auto = False
                replay.speed = args.speed
                replay.restart(time.monotonic())
            elif enter and replay.prizes:
                spun = [replay.prizes, time.monotonic(), j, "daily"]
                m = "spin"
            elif k in ("h", "i"):
                back.append((replay.source, j, hero))
                m, j = k, 0
            elif enter or k == "\x1b":
                m = replay.source
                if m == "dungeon":
                    j = pg.dungeon_cursor(g)
                continue
            if m in ("replay", "spin", "h", "i"):
                continue
        if k == "d" and m in pg.PAGES:
            info_page += 1
            until = 0
            continue
        if m == "spin" and k:
            if not args.no_animation and time.monotonic() - spun[1] < wheel.SPIN:
                spun[1] -= wheel.SPIN  # skip to the result
                continue
            source = spun[3]
            if k == "l":
                back.append((source, j, hero))
                m, j = "l", 0
                continue
            if source == "daily":
                m, j = "daily", min(daily.done(g), len(daily.TIERS) - 1)
                if not enter or daily.done(g) >= len(daily.TIERS):
                    continue
            elif k in ("\r", "\n", " "):
                msg = pg.act(g, source, spun[2], hero)
                cache.reset()
                last = daily.LAST if source == "daily" else ev.LAST
                if last:
                    spun = [list(last), time.monotonic(), spun[2], source]
                    last.clear()
                    e.save(g)
                    continue
                note, until, m = msg, time.monotonic() + 3, source
                continue
            else:
                m = source
                continue
        if k == "\x1b":
            if m == "forge":
                bag_index = next((n for n, x in enumerate(g["bag"]) if x is focus), None)
                if bag_index is None:
                    m = "worn"
                    j = e.owned(g).index(focus[0]) * N + focus[1] if focus[0] in g["owned"] else 0
                else:
                    m = "g"
                    if back and back[-1][0] == "i":
                        current = cache.order(view)
                        if bag_index not in current:
                            m, j, hero = back.pop()
                            continue
                        j = current.index(bag_index)
                    else:
                        j = bag_index
            elif back:
                previous_j = j
                m, j, hero = back.pop()
                if comparison:
                    j = previous_j
            elif m in activities and m != "m":
                m, j = "m", menu_index
            else:
                m = ""
            until = 0
            continue
        msg = ""
        enter = k in ("\r", "\n", " ")
        if m in ("album", "book") and k in ("left", "right"):
            m, j = ("book" if m == "album" else "album"), 0
            until = 0
            continue
        if m == "m" and k in ("left", "right"):
            groups = pg.groups_of(g)
            shown = pg.menu_of(g)
            starts = [shown.index(keys[0]) for _, keys in groups]
            group = max(n for n, a in enumerate(starts) if a <= j)
            row = j - starts[group]
            group = (group + (1 if k == "right" else -1)) % len(starts)
            size = len(groups[group][1])
            j = starts[group] + min(row, size - 1)
            continue
        if m in ("o", "g") and k in ("left", "right"):
            scroll += 1 if k == "right" else -1
            until = 0
            continue
        scroll = 0
        if k == "v":
            if forced:
                forced = False
                g["compact"] = False
            else:
                g["compact"] = not collapsed
            collapsed = g["compact"]
            if collapsed:
                canvas.clear()
            m = ""
            back.clear()
        elif w < 40 or h < 5:
            continue
        elif k == "d" and m in ("o", "g"):
            detail = not detail
            until = 0
            continue
        elif k == "g" and m == "o" and results:
            item = results[j]
            pos = next((n for n, x in enumerate(g["bag"]) if x is item), None)
            if pos is not None:
                m = "g"
                j = pos
                detail = False
                until = 0
                continue
            if g["gear"][item[0]][item[1]] is item and item[0] in g["owned"]:
                m = "worn"
                j = e.owned(g).index(item[0]) * N + item[1]
                continue
            msg = "Món này đã được phân giải"
        elif k == "u" and m in ("g", "worn"):
            focus = (
                (g["bag"][order[j] if comparison else j] if g["bag"] else None)
                if m == "g"
                else g["gear"][e.owned(g)[j // N]][j % N]
            )
            if focus:
                forge.attach(focus)
                m = "forge"
                j = 0
                until = 0
                continue
            msg = "Ô trống"
        elif m == "forge" and enter:
            prev_rarity = focus[2]
            msg = forge.apply(g, focus, j)
            if focus[2] > prev_rarity and focus[2] >= 4:
                reveal = studio.loot_card([focus], now)
                reveal.page = "forge"
            e.changed(g)
        elif m in ("stars", "ascend") and k == "u":
            msg = ascend.toggle_omni(g)
        elif m == "skill" and k in ("l", "1", "2", "3", "4"):
            if j >= len(kits.ids(hero)):
                continue
            msg = pg.skill_act(g, hero, j, k)
            if k == "l":
                e.changed(g)
        elif k == "k" and m == "i":
            msg = e.fuse_keys(g)
        elif k in ("m", "k"):
            if m in ("h", "worn"):
                hero = e.owned(g)[j if m == "h" else j // N]
            if k == "k" and m != "skill":
                back.append((m, j, hero))
            elif k == "m":
                back.clear()
            m = "m" if k == "m" else "skill"
            j = menu_index if m == "m" else 0
            until = 0
            continue
        elif k in ("left", "right") and m == "dungeon":
            g["dungeon_tab"] = 1 - g["dungeon_tab"]
            j = pg.dungeon_cursor(g)
            until = 0
            continue
        elif k in ("left", "right") and m == "daily" and ascend.today_mark(g)[1]:
            current = ascend.today_mark(g)[0]
            g["mark_pick"] = (current + (1 if k == "right" else -1)) % len(ascend.MARKS)
            until = 0
            continue
        elif k in ("left", "right") and m in (
            "skill",
            "orders",
            "trip",
            "wardrobe",
            "shop",
        ):
            team = e.owned(g)
            at = team.index(hero) if hero in team else 0
            hero = team[(at + (1 if k == "right" else -1)) % len(team)]
            until = 0
            continue
        elif m == "worn" and k in ("left", "right", "up", "down", "w", "[", "]", "t"):
            if k in ("left", "right"):
                at = e.ORDER.index(j % N) + (1 if k == "right" else -1)
                j, spare = j // N * N + e.ORDER[at % N], 0
            elif k in ("[", "]", "t"):
                n = e.roster(g)
                j, spare = ((j // N + (-1 if k == "[" else 1)) % n) * N + j % N, 0
            else:
                count = len(panels.spares(g, e.owned(g)[j // N], j % N))
                spare = max(0, min(count - 1, spare + (1 if k == "down" else -1)))
            continue
        elif k in ("up", "down", "w", "left", "right"):
            j = (j + (-1 if k in ("up", "w", "left") else 1)) % max(1, limit)
            continue
        elif k == "c" and m != "forge":
            p = g["pending"]
            if e.loot_count(p) or p.get("coins"):
                msg = e.claim(g) + " • 3 mở hết"
                m = "i"
                j = 0
            else:
                msg = "Chưa có rương chờ nhận · vàng và EXP tự vào ví"
        elif k == "e" and m in ("", "h", "worn"):
            power = e.team_cp(g)
            msg = (
                e.equip_best(g) + f" · LC {power:,} → {e.team_cp(g):,} ({e.team_cp(g) - power:+,})"
            )
        elif k == "\t" or (k in pages and not (m == "i" and k == "f")):
            if m in activities and k in ("h", "i"):
                back.append((m, j, hero))
            m = (
                pages[(pages.index(m) + 1) % len(pages)]
                if k == "\t" and m in pages
                else "i"
                if k == "\t"
                else k
            )
            detail = False
            j = g["priority"] if m == "f" else 0
            if m == "g" and h >= 12:
                m = "i"  # one inventory: Kho lists the gear, Enter opens the comparison
            if m == "g":
                sort_bag(g)
                cache.reset()
            until = 0
            continue
        elif m in activities and (enter or (k == "a" and m in ("tower", "dungeon"))):
            if k == "a":
                auto_floors = True
                if m == "dungeon":
                    j = pg.dungeon_cursor(g)
                    if j < g["dungeon_best"][g["dungeon_tab"]]:
                        auto_floors = False
                        note, until = "Đã hoàn thành mọi tầng", now + 3
                        continue
                elif j >= 3:
                    j = 0
            if m == "m":
                menu_index = j
                m = pg.menu_of(g)[min(j, len(pg.menu_of(g)) - 1)]
                from afk_sh import onboard

                until = 0
                if onboard.fresh(g, m):
                    onboard.seen(g, m)
                    note, until = (
                        " ✦ " + onboard.TIPS.get(m, pg.HINTS.get(m, "")),
                        time.monotonic() + 8,
                    )
                if m == "trip":
                    hero = next((i for i in e.owned(g) if i not in g["team"]), hero)
                j = min(2, daily.done(g)) if m == "daily" else pg.dungeon_cursor(g) if m == "dungeon" else 0
                continue
            if m in ("album", "book"):
                target = pg.destination(g, m, j, hero)
                if target and not onboard.available(g, target[0]):
                    need = onboard.OPEN_AT.get(target[0])
                    note = f"Qua ải {need} để mở {pg.label(target[0])}"
                    until = now + 3
                    continue
                if target:
                    back.append((m, j, hero))
                    m, j, hero = target
                    until = 0
                continue
            battles = []
            if m == "daily":
                daily.LAST.clear()
            previous_pets, previous_skins = list(g["pets"]), len(g["skins"])
            if m == "ascend":
                who = e.owned(g)[min(j, len(e.owned(g)) - 1)]
                previous_form = forms.unlocked(g, who)
            msg = pg.act(g, m, j, hero, battles)
            reveal = studio.acquired(g, m, previous_pets, previous_skins, now)
            if m == "ascend" and who < len(forms.NAMES) and forms.unlocked(g, who) > previous_form:
                reveal = studio.Transformation(view, who, now)
                msg += " · " + forms.NAMES[who][forms.unlocked(g, who)]
            cache.reset()
            if battles:
                prizes = list(daily.LAST) if m == "daily" else []
                if prizes:
                    daily.LAST.clear()
                    j = min(daily.done(g), 2)
                if m == "ruins":
                    j = 0
                e.log(g, msg)
                e.save(g)
                replay = Replay(
                    battles,
                    msg,
                    m,
                    e.group(view, 3 if m == "tower" else 1),
                    time.monotonic(),
                    args.speed,
                    prizes,
                    args.no_animation or hidden,
                )
                replay.next_floor = pg.next_floor(g, m, j, battles[-1][3]["win"])
                replay.auto = bool(auto_floors and replay.next_floor)
                auto_floors = False
                m, until = "replay", 0
                continue
            auto_floors = False
            last = ev.LAST if m == "wheel" else []
            if last:
                spun = [list(last), time.monotonic(), j, m]
                last.clear()
                m, msg = "spin", ""
                e.save(g)
                continue
            if m in ("trip", "ruins"):
                j = 0
            if msg:
                e.log(g, msg)
        elif k == "b" and m == "stage" and j > 0:
            msg = e.challenge(g, pg.stages(g)[j - 1])
            m = ""
        elif k == "b":
            msg = e.challenge(g)
            m = ""
        elif k == "a" and m == "i":
            back.append((m, j, hero))
            m, j, until = "filter", g["filter"], 0
            continue
        elif k == "a":
            g["auto"] = not g["auto"]
            g["gate"] = False
            msg = "Tự vượt " + ("bật" if g["auto"] else "tắt")
        elif m == "c" and enter:
            msg = e.claim(g)
            m = "i"
        elif m == "i" and enter and not order and any(v >= 0 for v in cache.filters):
            msg = "Không có món phù hợp · T đổi lọc"
        elif m == "i" and enter and order:
            back.append((m, j, hero))
            m = "g"
            detail = True
            continue
        elif m == "i" and (enter or k in "123"):
            if not e.loot_count(g) and e.loot_count(g["pending"]):
                e.claim(g)
            before = len(g["album"]), len(g["book"])
            bag_before, dust_before = len(g["bag"]), g["dust"]
            count = e.loot_count(g) if k == "3" else 1 if k == "1" else 10
            results = e.open_boxes(g, count, ranked=True)
            if results:
                j = 0
                m = "o"
                detail = False
                reveal = studio.loot_card(results, now)
                msg = f"Mở {len(results)} món · E tự mặc"
                recycled = len(results) - (len(g["bag"]) - bag_before)
                if recycled:
                    msg += f" · Tách {recycled} (+{g['dust'] - dust_before} bụi)"
                if len(g["album"]) > before[0]:
                    msg += f" · Album +{len(g['album']) - before[0]}"
                if len(g["book"]) > before[1]:
                    msg += f" · Đồ đặc trưng +{len(g['book']) - before[1]}"
            else:
                msg = "Không còn rương • đợi thêm hoặc đánh boss"
        elif m in ("g", "o", "i") and k == "e":
            power = e.team_cp(g)
            msg = (
                e.equip_best(g) + f" · LC {power:,} → {e.team_cp(g):,} ({e.team_cp(g) - power:+,})"
            )
        elif m == "i" and k == "f":
            old_count = len(g["bag"])
            msg = (
                e.fuse_items(g, order[min(j, len(order) - 1)], set(order))
                if order
                else "Không có món phù hợp · T đổi lọc"
            )
            if len(g["bag"]) < old_count and g["bag"][0][2] >= 4:
                reveal = studio.loot_card([g["bag"][0]], now)
                reveal.page = "i"
        elif m in ("g", "o", "i") and k == "s":
            msg = e.salvage(g, set(order) if m == "i" else None)
            m = "i" if m == "o" else m  # stay on the screen the player was on
            j = 0
        elif m == "g" and enter and g["bag"]:
            power = e.team_cp(g)
            msg = e.equip(g, order[j] if comparison else j) + f" · LC {e.team_cp(g):,} ({e.team_cp(g) - power:+,})"
        elif m == "h" and k == "s":
            back.append((m, j, hero))
            m, until = "stars", 0
            continue
        elif m == "h" and k == "p":
            back.append((m, j, hero))
            m, until = "ascend", 0
            continue
        elif m == "h" and k == "d":
            m = "worn"
            j *= N
            spare = 0
            continue
        elif m == "worn" and k == "d":
            m = "h"
            j //= N
            continue
        elif m in ("wardrobe", "worn") and k == "s":
            who = hero if m == "wardrobe" else e.owned(g)[j // N]
            back.append((m, j, hero))
            m, j, until = "stars", e.owned(g).index(who), 0
            continue
        elif m == "worn" and enter:
            found = panels.spares(g, e.owned(g)[j // N], j % N)
            if found:
                power = e.team_cp(g)
                msg = (
                    e.equip(g, found[min(spare, len(found) - 1)][0])
                    + f" · LC {e.team_cp(g):,} ({e.team_cp(g) - power:+,})"
                )
                spare = 0
            else:
                msg = "Túi không có món nào cho ô này"
        elif m == "h" and (enter or k == "x"):
            msg = e.upgrade(g, e.owned(g)[j], k == "x")
        elif m == "h" and k in "123":
            msg = swap(g, e.owned(g)[j], int(k) - 1)
        elif m == "r" and enter:
            msg = e.rune(g, j)
        elif m == "f" and enter:
            g["priority"] = j
            if not g["boss"]:
                e.reset(g)
            msg = "Ưu tiên " + e.PRIORITY[j]
        else:
            continue
        cache.reset()
        if msg and m not in activities and (not g["log"] or msg != g["log"][-1]):
            e.log(g, msg)
        note = msg
        until = time.monotonic() + 3 if msg else 0
        e.save(g)


def main(g, args):
    if not sys.stdin.isatty() or not sys.stdout.isatty():
        sys.exit("Chạy afk trong Terminal.")
    fd = sys.stdin.fileno()
    if os.name != "nt":
        attr = termios.tcgetattr(fd)
    else:
        import ctypes

        kernel = ctypes.windll.kernel32
        handle = kernel.GetStdHandle(-11)
        flags = ctypes.c_ulong()
        kernel.GetConsoleMode(handle, ctypes.byref(flags))
        kernel.SetConsoleMode(handle, flags.value | 4)

    def stop(*_):
        raise SystemExit

    for sig in [signal.SIGTERM] + ([signal.SIGHUP] if os.name != "nt" else []):
        signal.signal(sig, stop)
    previous = g["compact"]
    try:
        if os.name != "nt":
            tty.setcbreak(fd)
        sys.stdout.write(
            ESC + "?1049h" + ESC + "?25l" + ESC + "?7l" + ESC + "?1000h" + ESC + "?1006h"
        )
        loop(g, args)
    except KeyboardInterrupt:
        pass
    finally:
        if args.compact or args.minimal:
            g["compact"] = previous
        try:
            e.save(g)
        finally:
            sys.stdout.write(
                RESET
                + ESC
                + "?1006l"
                + ESC
                + "?1000l"
                + ESC
                + "?7h"
                + ESC
                + "?25h"
                + ESC
                + "?1049l"
            )
            sys.stdout.flush()
            if os.name != "nt":
                termios.tcsetattr(fd, termios.TCSADRAIN, attr)
            else:
                kernel.SetConsoleMode(handle, flags.value)
