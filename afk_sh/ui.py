import os
import select
import shutil
import signal
import sys

from afk_sh import config, forge

if os.name != "nt":
    import termios
    import tty
import time
import unicodedata

from afk_sh import engine as e
from afk_sh import progress as pg

ESC = "\033["
RESET = ESC + "0m"
PAGES = {
    "c": "Chiến lợi phẩm",
    "h": "Đội hình",
    "i": "Kho rương",
    "g": "Trang bị",
    "r": "Rune",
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


def key():
    if os.name == "nt":
        import msvcrt

        if not msvcrt.kbhit():
            time.sleep(0.08)
            return ""
        char = msvcrt.getwch()
        if char in ("\x00", "\xe0"):
            return {"H": "up", "P": "down", "K": "left", "M": "right"}.get(msvcrt.getwch(), "")
        return char.lower()
    if not select.select([sys.stdin], [], [], 0.12)[0]:
        return ""
    b = os.read(0, 1)
    if not b:
        return "q"
    if b == b"\x1b" and select.select([sys.stdin], [], [], 0.03)[0]:
        if os.read(0, 1) in (b"[", b"O") and select.select([sys.stdin], [], [], 0.03)[0]:
            return {b"A": "up", b"B": "down", b"C": "right", b"D": "left"}.get(os.read(0, 1), "")
    return b.decode("ascii", "ignore").lower()


def status(g):
    if g["boss"]:
        return "BOSS"
    if g["best"] == e.CAP:
        return "CLEAR"
    if g["gate"] or not g["auto"]:
        return "FARM"
    return f"{min(5, g['waves'])}/5"


def compact(g):
    p = g["pending"]
    return f"{g['stage']:02}  {status(g)} LC{number(e.team_cp(g))} +{number(p['gold'])}  [{e.loot_count(p)}]  {duration(p['seconds'])}"


from afk_sh import loot
from afk_sh.battle_view import combat


def menu(g, m, j, results, window=20):
    rows = []
    footer = "↑↓ chọn   Enter xác nhận   Esc trở lại"
    p = g["pending"]
    if m == "c":
        rows = [
            f"Thời gian   {duration(p['seconds'])}    •    {p['kills']} quái",
            f"Vàng        +{p['gold']:,}",
            f"EXP         +{p['xp']:,}",
            f"Rương       +{e.loot_count(p)}",
            "",
            "Enter nhận tất cả → kho rương",
        ]
        footer = f"Offline tối đa {12 + g['runes'][3]}h   Esc quay lại"
    elif m == "h":
        for i, name in enumerate(e.HERO[: e.roster(g)]):
            a, b = e.stats(g, i)
            mark = str(g["team"].index(i) + 1) if i in g["team"] else "·"
            rows.append(
                f"{mark} {name:5} LC {e.cp(e.profile(g, i)):5}  Lv{g['level'][i]:3}  {e.ROLE[i]:8} {a} ATK  {b} HP"
            )
        x, y = e.cost(g, j)
        rows += ["", e.TRAIT[j], f"Nâng 1 cấp   {x}G   {y} EXP"]
        for n, i in enumerate(g["gear"][j]):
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
            "Mở rương hiếm trước. C để nhận đồ AFK.",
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
        rows = [
            f"{name:<15} {n:2}/12   " + (f"{6 * (n + 1)} bụi" if n < 12 else "MAX")
            for name, n in zip(e.RUNES, g["runes"])
        ]
        rows += [
            "",
            "Mỗi cấp tăng "
            + ["12% vàng", "12% EXP", "10% xác suất rương", "1 giờ offline", "6% ATK và HP"][j],
            f"Kho bụi   {g['dust']}",
            "Tự phân giải đồ yếu khi mở rương   " + ("BẬT" if g["recycle"] else "TẮT"),
        ]
        footer = "↑↓ chọn   Enter nâng   D tự phân giải   Esc"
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
        rows = g["log"] + [f"Tổng quái   {g['kills']:,}"]
    elif m == "?":
        rows = [
            "M hoạt động • K kỹ năng • LC là lực chiến",
            "C → Enter nhận vàng, EXP và rương",
            "I → 3 mở hết, E mặc tốt nhất cho đội",
            "G xem đồ, S lọc đồ yếu để lấy bụi",
            "H ↑↓ chọn tướng, Enter nâng, D xem đồ đang mặc",
            "1/2/3 thay tướng dự bị vào đội trong H",
            "R nâng rune • F chọn ưu tiên farm",
            "A bật/tắt tự vượt sau 5 đợt • B đánh boss",
            "Thua boss → farm đến khi nâng cấp hoặc B.",
            "L nhật ký • V một dòng • Tab đổi màn hình",
            "Q / Z lưu thoát • đóng game vẫn có thưởng",
            "HP riêng • đổi đồ có hiệu lực trận sau.",
            "Rương gắn với ải rơi đồ, mở sau vẫn giữ cấp.",
            "U trong G hoặc đồ đang mặc để nâng, khóa và khảm.",
        ]
    return rows, footer


from afk_sh import panels


def panel(g, m, j, results, w, h, detail=False, scroll=0):
    if m == "h":
        return panels.team(g, j, w, h)
    if m == "i" and h >= 12:
        return panels.chests(g, w, h)
    if m == "worn":
        hero, slot = divmod(j, 3)
        u = e.profile(g, hero)
        item = g["gear"][hero][slot]
        lines = [
            f" {e.HERO[hero]}  •  {e.SLOT[slot]}   {slot + 1}/3   "
            + ("Dự bị" if hero not in g["team"] else "Ra trận"),
            " " + (e.label(item) if item else "Ô trống"),
        ]
        lines += ["   " + v for v in loot.details(item) + forge.summary(item)]
        lines += [
            "",
            f" ATK {u.atk}    HP {u.hp}   {u.speed:.2f} đòn/s   Crit {u.crit}%",
            f" ST boss +{u.boss}%   Hút máu {u.drain}%   Né {u.evade}%",
            f" Giảm ST {u.guard}%   Giảm hồi chiêu {u.haste}%",
            " Nội tại trùng tên chỉ tính một lần.",
        ]
        return lines[: h - 1] + [" U nâng đồ   ← → đổi món / tướng   D về đội"]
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
            f"+{number(p['gold'])}G  +{number(p['xp'])} EXP  +{e.loot_count(p)} rương",
            "Enter nhận tất cả",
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
        line = short(line, w - 1)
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
    m = ""
    j = 0
    results = []
    focus = None
    scroll = 0
    detail = False
    forced = args.compact or args.minimal
    hero = 0
    activities = ["m", "confirm"] + pg.PAGES
    old = []
    dims = None
    pages = ["", "c", "i", "g", "h", "r", "f", "l", "?"]
    note = ""
    until = 0
    saved = time.monotonic()
    previous = time.time() - g["stamp"]
    if previous > 60:
        note = " Đã tính AFK • C nhận thưởng"
        until = saved + 5
    while True:
        now = time.monotonic()
        e.sync(g, time.time())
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
        limit = {
            "worn": 3 * e.roster(g),
            "g": len(g["bag"]),
            "o": len(results),
            "h": e.roster(g),
            "r": 5,
            "f": 5,
            "?": 14,
            "l": 6,
        }.get(m, 1)
        if m == "forge":
            limit = len(forge.options(focus))
        if m in activities:
            limit = len(pg.rows(g, m, hero)[1])
        j = max(0, min(j, limit - 1))
        if w < 40 or h < 5:
            lines = [compact(g)] if not m else ["Cần 40 cột × 5 dòng • Esc quay lại"]
        elif m == "forge":
            options = forge.options(focus)
            lines = [
                "  RÈN   " + e.label(focus),
                f"  {g['dust']} bụi    •    " + forge.summary(focus)[0],
            ]
            if h >= 16:
                lines += ["", "  " + "─" * min(w - 5, 60)]
            for k in panels.window(len(options), j, h - len(lines) - 2):
                lines.append((" › " if k == j else "   ") + options[k])
            lines += ["  ↑↓ Chọn   Enter Thực hiện   Esc Về"]
        elif m in activities:
            lines = pg.panel(g, m, j, hero, h, w)
        elif m:
            lines = panel(g, m, j, results, w, h, detail, scroll)
        elif forced or g["compact"]:
            lines = [
                f"{g['stage']:02}  +{g['pending']['gold']}  [{e.loot_count(g['pending'])}]"
                if args.minimal
                else compact(g)
            ]
        else:
            lines = combat(g, w, h, args.speed, args.no_animation)
        if now < until and h > len(lines) and (m or not g["compact"]):
            lines.append(" " + note)
        lines = style(lines[:h], args, w)
        out = []
        for n in range(max(len(old), len(lines))):
            line = lines[n] if n < len(lines) else ""
            if n >= len(old) or line != old[n]:
                out.append(f"{ESC}{n + 1};1H" + line + ESC + "K")
        if out:
            sys.stdout.write("".join(out))
            sys.stdout.flush()
        old = lines
        k = key()
        if not k:
            continue
        e.sync(g, time.time())
        if k in ("q", "z", "\x03"):
            break
        if k == "\x1b":
            if m == "forge":
                bag_index = next((n for n, x in enumerate(g["bag"]) if x is focus), None)
                if bag_index is None:
                    m = "worn"
                    j = focus[0] * 3 + focus[1]
                else:
                    m = "g"
                    j = bag_index
            else:
                m = ""
            until = 0
            continue
        msg = ""
        enter = k in ("\r", "\n", " ")
        if m == "m" and h >= 17 and w >= 64 and k in ("left", "right"):
            step = (limit + 1) // 2
            j = j - step if j >= step else min(j + step, limit - 1)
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
                g["compact"] = not g["compact"]
            m = ""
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
            if g["gear"][item[0]][item[1]] is item:
                m = "worn"
                j = item[0] * 3 + item[1]
                continue
            msg = "Món này đã được phân giải"
        elif k == "u" and m in ("g", "worn"):
            focus = (g["bag"][j] if g["bag"] else None) if m == "g" else g["gear"][j // 3][j % 3]
            if focus:
                forge.attach(focus)
                m = "forge"
                j = 0
                until = 0
                continue
            msg = "Ô trống"
        elif m == "forge" and enter:
            msg = forge.apply(g, focus, j)
            e.changed(g)
        elif k in ("m", "k"):
            if m == "h":
                hero = j
            m = "m" if k == "m" else "skill"
            j = 0
            until = 0
            continue
        elif k in ("left", "right") and m in ("skill", "smith", "trip", "spec"):
            hero = (hero + (1 if k == "right" else -1)) % e.roster(g)
            until = 0
            continue
        elif k in ("up", "down", "w", "left", "right"):
            j = (j + (-1 if k in ("up", "w", "left") else 1)) % max(1, limit)
            continue
        elif k == "\t" or k in pages:
            m = (
                pages[(pages.index(m) + 1) % len(pages)]
                if k == "\t" and m in pages
                else "i"
                if k == "\t"
                else k
            )
            detail = False
            j = g["priority"] if m == "f" else 0
            until = 0
            continue
        elif m in activities and enter:
            if m == "m":
                m = pg.PAGES[j]
                if m == "trip":
                    hero = next(i for i in range(e.roster(g)) if i not in g["team"])
                j = 0
                until = 0
                continue
            if m == "rebirth":
                if not pg.gains(g) or g["mission"]:
                    msg = "Cần qua ải 20 và kết thúc viễn chinh"
                elif h < 8:
                    msg = "Cần cửa sổ ít nhất 8 dòng"
                else:
                    m = "confirm"
                    j = 0
                    until = 0
                    continue
            elif m == "confirm":
                if j == 1 and h >= 8 and k in ("\r", "\n"):
                    msg = pg.rebirth(g)
                m = "m"
                j = 0
            else:
                msg = pg.act(g, m, j, hero)
                if m in ("trip", "ruins"):
                    j = 0
                if msg:
                    e.log(g, msg)
        elif k == "b":
            msg = e.challenge(g)
            m = ""
        elif k == "a":
            g["auto"] = not g["auto"]
            g["gate"] = False
            msg = "Tự vượt " + ("bật" if g["auto"] else "tắt")
        elif m == "c" and enter:
            msg = e.claim(g)
            m = "i"
        elif m == "i" and (enter or k in "123"):
            results = e.open_boxes(g, e.loot_count(g) if k == "3" else 1 if k == "1" else 10)
            if results:
                j = 0
                m = "o"
                detail = False
                msg = "↑ Tăng lực chiến    × Chưa đủ cấp"
            else:
                msg = "Kho trống • C để nhận thêm"
        elif m in ("g", "o", "i") and k == "e":
            msg = e.equip_best(g)
        elif m in ("g", "o", "i") and k == "s":
            msg = e.salvage(g)
            m = "g"
            j = 0
        elif m == "g" and enter and g["bag"]:
            msg = e.equip(g, j)
        elif m == "h" and k == "d":
            m = "worn"
            j *= 3
            continue
        elif m == "worn" and k == "d":
            m = "h"
            j //= 3
            continue
        elif m == "h" and (enter or k == "x"):
            msg = e.upgrade(g, j, k == "x")
        elif m == "h" and k in "123":
            msg = swap(g, j, int(k) - 1)
        elif m == "r" and enter:
            msg = e.rune(g, j)
        elif m == "r" and k == "d":
            g["recycle"] = not g["recycle"]
        elif m == "f" and enter:
            g["priority"] = j
            if not g["boss"]:
                e.reset(g)
            msg = "Ưu tiên " + e.PRIORITY[j]
        else:
            continue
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
        sys.stdout.write(ESC + "?1049h" + ESC + "?25l" + ESC + "?7l")
        loop(g, args)
    except KeyboardInterrupt:
        pass
    finally:
        if args.compact or args.minimal:
            g["compact"] = previous
        try:
            e.save(g)
        finally:
            sys.stdout.write(RESET + ESC + "?7h" + ESC + "?25h" + ESC + "?1049l")
            sys.stdout.flush()
            if os.name != "nt":
                termios.tcsetattr(fd, termios.TCSADRAIN, attr)
            else:
                kernel.SetConsoleMode(handle, flags.value)
