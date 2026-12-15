"""Monochrome terminal renderer driven by the engine's event log."""

from afk_sh import arena, config
from afk_sh import engine as e


def bar(v, total, size):
    n = max(0, min(size, round(v / total * size)))
    return "━" * n + "·" * (size - n)


def advice(g):
    s = g["frontier"]
    a = e.encounter(g, s, True)
    if a["win"]:
        return f"Boss {s} • dự kiến thắng sau {a['duration']:.1f}s • B thử lại"
    hint = "nâng Iris" if a["reason"] == "Hết giờ" else "thử Elin hoặc nâng giáp"
    return f"Boss {s} còn {sum(a['frames'][-1].mobs)} HP • {a['reason']} • {hint}"


HEROES = [h["sprite"] for h in config.heroes]
BEASTS = [m["sprite"] for m in config.monsters]
BOSS = [
    ("   /\\_/\\   ", "  / o o \\  ", " <|  V  |> ", "  /|___|\\  ", "  /     \\  "),
    (" \\ /V V\\ / ", "  < ! ! >  ", " /|  W  |\\ ", "< |_____| >", " / /   \\ \\ "),
]


def state(g):
    a = e.encounter(g)
    t = g["elapsed"]
    frames = a["frames"]
    recent = [f for f in frames if f.at <= t + 1e-8]
    return a, recent[-1], recent


def effect(f):
    if f.actor < 0:
        return "Tiếp cận"
    totals = {}
    for i, n, mark in f.hits:
        totals[i] = (totals.get(i, (0, ""))[0] + n, mark)
    return " ".join(
        str(n) + mark if n < 0 else f"+{n}" if n else "MISS" for n, mark in totals.values()
    )


def scene(g, a, f, recent, w, speed=1):
    t = g["elapsed"]
    team = a["team"]
    boss = g["boss"]
    zone = (g["stage"] - 1) // 10
    count = len(f.mobs)
    width = min(w - 2, 118)
    canvas = [[" "] * width for _ in range(7)]

    def put(y, x, text):
        for i, c in enumerate(text):
            if 0 <= x + i < width:
                canvas[y][x + i] = c

    # Give the front line to the tank. Use a compact row on narrow terminals.
    order = sorted(range(3), key=lambda j: arena.kit(team[j]) == 0)
    step = 9 if width >= 80 else 7 if width >= 60 else 6
    hero_x = [3 + order.index(i) * step for i in range(3)]
    spacing = min(10, (width - 6 - step * 3) // count) if not boss else 11
    march = max(0, int((1 - min(1, t / 1.35)) * 4))
    start = (
        min(width, 90) - spacing * count - 5 + march
        if count <= 5
        else width - spacing * count - 5 + march
    )
    mob_x = [start + j * spacing + spacing // 2 for j in range(count)]
    coords = hero_x + mob_x
    hits = {}
    for event in recent:
        if t - event.at > 0.48:
            continue
        for j, n, mark in event.hits:
            prev, at = hits.get(j, ("", -1))
            if at == event.at and n < 0 and prev.startswith("-"):
                n += int(prev.rstrip("!"))
                if "!" in prev:
                    mark = "!"
            hits[j] = (str(n) + mark if n < 0 else f"+{n}" if n else "MISS", event.at)
    for j, (text, at) in hits.items():
        if j >= 3 and not boss and t - at < 0.2 and not text.startswith("+"):
            mob_x[j - 3] += 1
    for i, u in enumerate(team):
        x = hero_x[i]
        if not f.hp[i]:
            put(4, x - 1, "─×─")
            continue
        active = any(r.actor == i and t - r.at < 0.23 for r in recent)
        for y, row in enumerate(HEROES[u.hero]):
            put(1 + y, x - 2 + int(active), row)
        put(5, x - 2, bar(f.hp[i], u.hp, 5))
        put(6, x - 2, e.HERO[u.hero].center(5))
    for j, hp in enumerate(f.mobs):
        x = mob_x[j]
        if not hp:
            if j + 3 in hits:
                put(3, x - 1, "·✧·")
            if not any(f.mobs) and t - f.at > 0.25 and j == 0:
                put(4, x - 1, "[¤]")

            continue
        if boss and t < 0.38:
            put(3, x - 5, "« BOSS »")
            continue
        if boss:
            for y, row in enumerate(BOSS[f.phase - 1]):
                put(y + 1, x - 5, row)
            put(6, x - 5, bar(hp, a["enemy"], 11))
        else:
            if spacing >= 5:
                for y, row in enumerate(BEASTS[(zone + j % 3) % 10]):
                    put(2 + y, x - 2, row)
            else:
                put(4, x - 1, "ø" if spacing < 3 else "(o)")
            n = max(1, spacing - 1)
            put(5, x - n // 2, bar(hp, a["frames"][0].mobs[j], n))
    for event in a["frames"][len(recent) :]:
        gap = event.at - t
        if gap > 0.4 / speed:
            break
        i = event.actor
        if i < 0:
            continue
        for j, n, mark in event.hits:
            if n > 0 or not (f.hp + f.mobs)[i] or not (f.hp + f.mobs)[j]:
                continue
            x = round(coords[i] + (coords[j] - coords[i]) * (1 - gap * speed / 0.4))
            symbol = ["╱", "─›", "✧", "+", "»", "°", "×", "*"][arena.kit(team[i])] if i < 3 else "‹"
            if step * 3 <= x < mob_x[0] - 1:
                if event.skill and i < 3:
                    kit = arena.kit(team[i])
                    if kit == 2:
                        put(
                            max(0, round(3 - gap * speed * 8)),
                            coords[j],
                            ["✧", "*", "❄", "ϟ"][team[i].path],
                        )
                    elif kit == 4:
                        put(3, x - 1, "<·>")
                    else:
                        put(2 + j % 2, x - 1, ["▣›", "══›", "*", "✚", "·", "◎", "╳", "❋"][kit])
                else:
                    put(2 + j % 2, x, symbol)
    for j, until in enumerate(f.effects):
        if until > t * 10:
            put(1, mob_x[j], "❄")
    for event in recent[-4:]:
        if t - event.at > 0.32 / speed:
            continue
        for j, amt, _ in event.hits:
            if amt > 0:
                put(1, hero_x[j], "+")
    for j, (text, at) in hits.items():
        x = coords[j]
        if j >= 3 and not boss and spacing < 4:
            text = "!" if "!" in text else "*"
        put(0, x - len(text) // 2, text)
        if j >= 3 and not (f.hp + f.mobs)[j]:
            continue
        if t - at < 0.18:
            put(2, x, "✦")
    return [" " + "".join(row).rstrip() for row in canvas]


def combat(g, w, h, speed=1, still=False):
    a, f, recent = state(g)
    s = g["stage"]
    enemy = e.MONSTER[(s - 1) // 10]
    alive = sum(v > 0 for v in f.mobs)
    label = f"Boss {enemy} • P{f.phase}" if g["boss"] else f"Quái {alive}/{len(f.mobs)}"
    status = (
        "CLEAR"
        if g["best"] == 100
        else "FARM"
        if g["gate"] or not g["auto"]
        else "BOSS"
        if g["boss"]
        else f"{min(5, g['waves'])}/5"
    )
    lines = [
        f" LC {e.team_cp(g):,}   {s:02} {e.ZONE[(s - 1) // 10]}  {status}   {label}   Đã qua {g['best']}/100",
        f" {bar(sum(f.hp), a['hp'], 9)} {sum(f.hp):5}   {bar(sum(f.mobs), a['enemy'], 9)} {sum(f.mobs)}",
    ]
    roomy = w >= 72 and h >= 20
    if roomy:
        head = f"  {s:02}  {e.ZONE[(s - 1) // 10]}    {status}    {label}"
        tail = f"{e.DIFFICULTY[g['difficulty']]}   LC {sum(e.cp(u) for u in a['team']):,}    Đã qua {g['best']}/100"
        span = min(w - 3, 94)
        lines = [
            head.ljust(span - len(tail)) + tail,
            "",
            f"  Đội   {bar(sum(f.hp), a['hp'], 14)}  {sum(f.hp):,}      Địch   {bar(sum(f.mobs), a['enemy'], 14)}  {sum(f.mobs):,}",
        ]
    who = (
        e.HERO[a["team"][f.actor].hero]
        if 0 <= f.actor < 3
        else e.MONSTER[((s - 1) // 10 + (f.actor - 3) % 3) % 10]
        if f.actor >= 3
        else ""
    )
    event = f" {who}  {f.skill}  {effect(f)}"
    if still:
        event = " " + g["title"] + "   " + e.DIFFICULTY[g["difficulty"]]
    if not any(f.mobs) and g["elapsed"] - f.at > 0.28:
        event = f" ✧ Hạ {len(f.mobs)} mục tiêu  •  +{e.reward(g, s)[0] * (6 if g['boss'] else 1)}G"
    if h >= 12 and not still:
        lines += scene(g, a, f, recent, w, speed)
    elif h >= 6:
        lines.append(
            " "
            + " ".join(e.HERO[u.hero] if f.hp[j] else "×" for j, u in enumerate(a["team"]))
            + "  ›  "
            + "".join("ø " if hp else "· " for hp in f.mobs)
        )
    if roomy:
        lines += ["  " + event.strip(), "  " + "─" * (span - 2)]
    elif h >= 7:
        lines.append(event)
    p = g["pending"]
    lines.append(
        f" +{p['gold']:,}G   +{p['xp']:,} EXP   [{e.loot_count(p)}]   {int(p['seconds'] // 3600):02}:{int(p['seconds'] // 60) % 60:02}:{int(p['seconds'] % 60):02}"
    )
    if roomy:
        gold, xp, boxes = e.rates(g, s)
        clock = lines[-1].split()[-1]
        lines[-1] = (
            f"  Chờ nhận  {'+' + format(p['gold'], ','):>9} G    {'+' + format(p['xp'], ','):>9} EXP    {e.loot_count(p):5} rương    {clock}"
        )
        lines.append(f"  Mỗi phút  {gold:9.0f} G    {xp:9.0f} EXP    {boxes:5.1f} rương")
        lines.append("  " + (advice(g) if g["gate"] else g["log"][-1]))
        lines += [
            "",
            f"  {'TƯỚNG':<8}{'HP':>11}    {'MANA':<10}{'ATK':>7}{'ĐÒN/s':>9}{'CRIT':>8}{'LC':>10}",
        ]
        for i, u in enumerate(a["team"]):
            life = f"{f.hp[i]}/{u.hp}"
            lines.append(
                f"  {e.HERO[u.hero]:<8}{life:>11}    {bar(f.mana[i], 100, 10)}{u.atk:>7}{u.speed:>9.2f}{str(u.crit) + '%':>8}{e.cp(u):>10,}"
            )
        if w >= 91:
            lines[-4] += "   LV   EXP"
            for k, u in enumerate(a["team"]):
                lines[-3 + k] += (
                    f" {g['level'][u.hero]:4}  {int(100 * e.xp_progress(g, u.hero)):2}%"
                )
        if h <= 20:
            lines.pop(1)
        if h >= 22:
            lines.append("  " + g["title"])
        lines.append(
            "  [C] Nhận    [I] Kho    [H] Đội    [M] Hoạt động    [?] Phím    [Q] Thoát"
            if w >= 78
            else "  [C] Nhận    [I] Kho    [H] Đội    [M] Hoạt động    [?] Phím"
        )
        return lines
    if len(lines) + 2 <= h:
        lines.append(" " + (advice(g) if g["gate"] else g["log"][-1]))
    if len(lines) + 2 <= h:
        gold, xp, boxes = e.rates(g, s)
        lines.append(f" Farm / phút   {gold:.0f}G   {xp:.0f} EXP   {boxes:.1f} rương")
    if len(lines) + 5 <= h:
        lines.append(" TƯỚNG    HP         MANA       ATK    ĐÒN/s    CRIT   LC")
        for i, u in enumerate(a["team"]):
            lines.append(
                f" {e.HERO[u.hero]:6} {f.hp[i]:4}/{u.hp:<5} {bar(f.mana[i], 100, 8)} {u.atk:5}    {u.speed:.2f}     {u.crit}%   {e.cp(u):,}"
            )
    if len(lines) + 2 <= h:
        lines.append(" M hoạt động   K kỹ năng   V gọn   A tự vượt   ?")
    lines.append(" C Nhận   I Kho   H Đội   M Menu   ?")
    return lines
