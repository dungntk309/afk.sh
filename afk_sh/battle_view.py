"""Monochrome terminal renderer driven by the engine's event log."""

from afk_sh import arena, config
from afk_sh import colors as c
from afk_sh import engine as e


def bar(v, total, size):
    n = max(0, min(size, round(v / total * size)))
    return "━" * n + "·" * (size - n)


def advice(g):
    s = g["frontier"]
    a = e.encounter(g, s, True)
    if a["win"]:
        return f"Boss {s} • dự kiến thắng sau {a['duration']:.1f}s • B thử lại"
    loss = g.get("loss")
    if loss and loss["stage"] == s:
        hint = loss["tips"][0].split(":")[0] + " (M → Trận thua)"
    else:
        hint = "cần thêm sát thương" if a["reason"] == "Hết giờ" else "cần thêm HP hoặc giảm ST"
    trait = e.boss_trait(s).split(":")[0]
    return f"{e.boss_name(s)} ({trait}) còn {sum(a['frames'][-1].mobs)} HP • {a['reason']} • {hint}"


HEROES = [h["sprite"] for h in config.heroes]
BEASTS = [m["sprite"] for m in config.monsters]
PACKS = [[m["sprite"], *m.get("minions", [])] for m in config.monsters]
TINT = [m.get("color", 180) for m in config.monsters]
SKINS = config.cosmetics["skins"]


def look(g, h):
    """Sprite rows and weapon glyphs of a hero, with the equipped skin."""
    skin = e.appearance(g, h)
    from afk_sh import forms

    spec = SKINS[skin] if skin is not None else config.heroes[h]
    art = spec["sprite"]
    if h < len(forms.NAMES):
        n = forms.current(g, h)
        if n:
            left, right = ("", "╱", "V", "◢", forms.SIGILS[h])[n], "  V◣✧"[n]
            art = [left + art[0][1:4] + right, *art[1:]]
    return art, spec.get("weapon", "")


def beast(zone, stage, j):
    """Each zone has a pack of monsters; the mix changes from stage to stage."""
    pack = PACKS[zone % len(PACKS)]
    return pack[(stage + j * (1 + stage % 2)) % len(pack)]


BOSS = [
    ("   /\\_/\\   ", "  / o o \\  ", " <|  V  |> ", "  /|___|\\  ", "  /     \\  "),
    (" \\ /V V\\ / ", "  < ! ! >  ", " /|  W  |\\ ", "< |_____| >", " / /   \\ \\ "),
]


BOSS_ART = [m.get("boss_sprite", list(BOSS[0])) for m in config.monsters]


def boss_art(s, phase=1):
    """The stage's boss: zone sprite, a crown for its title, enraged eyes in phase 2."""
    rows = [r.center(11) for r in BOSS_ART[(s - 1) // 10 % len(BOSS_ART)]]
    crown = e.BOSS_CROWN[(s - 1) % 10]
    if crown:
        top = list(rows[0])
        top[5] = crown
        rows[0] = "".join(top)
    if phase >= 2:
        rows = [r.replace("◉", "✹").replace("◣", "▲").replace("◢", "▲") for r in rows]
        rows = ["≋" + r[1:-1] + "≋" if n in (1, 3) else r for n, r in enumerate(rows)]
    return rows


def boss_tint(s):
    k = (s - 1) % 10
    return e.BOSS_TINT[k] or TINT[(s - 1) // 10 % len(TINT)]


def gear_tint(g, h, slot):
    i = g["gear"][h][slot] if h < len(g["gear"]) else None
    if not i:
        return None
    tint = c.shine(i[2])
    return tint if isinstance(tint, tuple) else (tint, True)


def wave_position(g):
    """One-based display for the current streak; a boss is not a sixth turn."""
    if g["boss"]:
        return None
    cycle, turn = divmod(g["waves"], 5)
    return cycle + 1, turn + 1


def wave_label(g):
    position = wave_position(g)
    if position is None:
        return "BOSS"
    cycle, turn = position
    return f"Vòng {cycle} · Lượt {turn}/5"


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
    aid = sum(n for _, n, mark in f.hits if mark == "♥")
    for i, n, mark in f.hits:
        if mark == "♥":
            continue
        totals[i] = (totals.get(i, (0, ""))[0] + n, mark)
    return " ".join(
        str(n) + mark if n < 0 else f"+{n}" if n else "MISS" for n, mark in totals.values()
    ) + (f" · ♥ Hộ chủ +{aid}" if aid else "")


def scene(g, a, f, recent, w, speed=1):
    t = g["elapsed"]
    team = a["team"]
    boss = g["boss"]
    zone = (g["stage"] - 1) // 10
    count = len(f.mobs)
    width = min(w - 2, 118)
    canvas = [[" "] * width for _ in range(7)]
    paint = [[None] * width for _ in range(7)]

    def put(y, x, text, color=None):
        for i, ch in enumerate(text):
            if 0 <= x + i < width:
                canvas[y][x + i] = ch
                paint[y][x + i] = color

    from afk_sh import choreography, scenery

    scenery.ground(put, width, zone, t, g.get("effects", "normal"), 4)

    def life(v, total):
        share = v / total if total else 0
        return c.BAD if share <= 0.3 else 221 if share <= 0.6 else c.GOOD

    # Give the front line to the tank. Use a compact row on narrow terminals.
    order = sorted(
        range(3),
        key=lambda j: (
            e.is_blank(team[j]),
            -dict(team[j].spec).get("row", 1 if arena.kit(team[j]) == 0 else 2),
        ),
    )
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
    actions = choreography.actions(g, a, recent)
    if g.get("effects") == "ultra" and mob_x[0] - 3 * step > 23:
        scenery.landmark(put, (3 * step + mob_x[0]) // 2 - 3, zone, t, floor=4)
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
        if e.is_blank(u):
            continue
        if not f.hp[i]:
            put(4, x - 1, "─×─", c.DIM)
            continue
        active = any(r.actor == i and t - r.at < 0.23 for r in recent)
        dx_move, jump = int(active), 0
        if i in actions:
            action = actions[i]
            dest, jump = choreography.position(action, x, coords[action.target], 0.25)
            dx_move = max(2, min(dest, mob_x[0] - 8)) - x
            jump = min(1, jump)
        if not g.get("_classic") and u.hero < len(choreography.INK):
            from afk_sh import forms, pixel

            size = min(9, step)
            phase = 0 if g.get("_still") else t
            rows = pixel.rows(
                g,
                u.hero,
                forms.current(g, u.hero),
                e.appearance(g, u.hero),
                phase,
                (size, 8),
                3 if active else 0,
            )
            for y, (row, tints) in enumerate(rows):
                for dx, ch in enumerate(row):
                    if ch != " ":
                        put(1 + y - jump, max(0, x + dx_move - size // 2) + dx, ch, tints[dx])
        else:
            art, weapon = look(g, u.hero)
            blade = gear_tint(g, u.hero, 0) or (c.HERO[u.hero], True)
            helm = gear_tint(g, u.hero, 3)
            from afk_sh.showcase import UNIFORMS

            uniform = UNIFORMS.get(g.get("uniform", {}).get(str(u.hero)))
            for y, row in enumerate(art):
                for dx, ch in enumerate(row):
                    if ch != " ":
                        tint = (
                            blade
                            if ch in weapon
                            else helm
                            if y == 0 and helm
                            else (231 if active else 252)
                        )
                        if uniform and ch not in weapon:
                            tint = (uniform[y % 2], True)
                        put(1 + y - jump, x - 2 + dx_move + dx, ch, tint)
        put(5, x - 2, bar(f.hp[i], u.hp, 5), life(f.hp[i], u.hp))
        put(6, x - 2, e.HERO[u.hero].center(5), (c.HERO[u.hero], True))
    pet = g.get("pet", -1)
    if 0 <= pet < len(e.PET_ART) and g["pets"][pet]:
        shown_heroes = sum(not e.is_blank(u) for u in team)
        px = 3 + shown_heroes * step - 2
        if px + 9 >= mob_x[0] - spacing // 2:
            # Keep the full body for normal screens. Narrow encounters use a face.
            px = max(0, px - 1)
        if px + 9 >= mob_x[0] - spacing // 2:
            put(0, px - 2, e.pet_look(g, pet)[1], c.KEY)
        else:
            scenery.companion(put, g, recent, px, 4, t)
    for j, hp in enumerate(f.mobs):
        x = mob_x[j]
        if not hp:
            if j + 3 in hits:
                scenery.dissolve(put, 3, x, t - hits[j + 3][1])
            if not any(f.mobs) and t - f.at > 0.25 and j == 0:
                put(4, x - 1, "[¤]", (221, True))

            continue
        if boss and t < 0.38:
            put(3, x - 5, "« BOSS »", (c.BAD, True))
            continue
        if boss:
            tint = boss_tint(g["stage"])
            art = boss_art(g["stage"], f.phase)
            if g.get("_foe"):
                from afk_sh import foes

                art = foes.small(g["_foe"])
                tint = foes.FOES[g["_foe"]]["tint"]
            for y, row in enumerate(art):
                for dx, ch in enumerate(row):
                    if ch != " ":
                        hot = ch in "✹≋" or (j + 3 in hits and ch in "◉◣◢")
                        put(y + 1, x - 5 + dx, ch, (c.BAD, True) if hot else (tint, f.phase >= 2))
            put(6, x - 5, bar(hp, a["enemy"], 11), c.BAD)
        else:
            if spacing >= 5:
                for y, row in enumerate(beast(zone, g["stage"], j)):
                    put(
                        2 + y,
                        x - 2,
                        row,
                        (c.BAD, True) if j + 3 in hits else TINT[zone % len(TINT)],
                    )
            else:
                put(4, x - 1, "ø" if spacing < 3 else "(o)", TINT[zone % len(TINT)])
            n = max(1, spacing - 1)
            put(5, x - n // 2, bar(hp, a["frames"][0].mobs[j], n), life(hp, a["frames"][0].mobs[j]))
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
                            ["✧", "*", "❄", "ϟ"][team[i].element],
                            (c.HERO[team[i].hero], True),
                        )
                    elif kit == 4:
                        put(3, x - 1, "<·>", 221)
                    else:
                        put(
                            2 + j % 2,
                            x - 1,
                            ["▣›", "══›", "*", "✚", "·", "◎", "╳", "❋"][kit],
                            (221, True),
                        )
                else:
                    put(2 + j % 2, x, symbol, 221 if i < 3 else c.BAD)
    for i, action in actions.items():
        if f.hp[i]:
            choreography.effect(put, action, hero_x[i], coords[action.target], 3, compact=True)
    for j, until in enumerate(f.effects):
        if until > t * 10:
            put(1, mob_x[j], "❄", 153)
    for event in recent[-4:]:
        if t - event.at > 0.32 / speed:
            continue
        for j, amt, _ in event.hits:
            if amt > 0 and j < 3:
                put(1, hero_x[j], "+", c.GOOD)
            elif amt > 0 and boss:
                put(1, mob_x[0], "♥", c.BAD)
    caption, ink = scenery.cue(g, a, recent)
    if caption and width >= 65:
        put(0, (width - len(caption)) // 2, caption, (ink, True))
    for j, (text, at) in hits.items():
        x = coords[j]
        if j >= 3 and not boss and spacing < 4:
            text = "!" if "!" in text else "*"
        put(
            0,
            x - len(text) // 2,
            text,
            c.GOOD
            if text.startswith("+")
            else c.DIM
            if text == "MISS"
            else (214, True)
            if "!" in text
            else (c.BAD, True),
        )
        if j >= 3 and not (f.hp + f.mobs)[j]:
            continue
        if t - at < 0.18:
            put(2, x, "✦", 231)
    out = []
    for row, tint in zip(canvas, paint):
        text = "".join(row).rstrip()
        out.append(c.Painted(" " + text, [None] + tint[: len(text)]))
    return out


def colored(*parts):
    return c.Painted("".join(t for t, _ in parts), [color for text, color in parts for _ in text])


def section(label, width, color=c.KEY):
    return colored(
        ("  " + label + "  ", (color, True)), ("─" * max(0, width - len(label) - 4), c.DIM)
    )


def home_stats(g, w, team, frame=None):
    """Three formation rows next to the wallet, pending income and per-minute estimates."""
    from afk_sh.ui import number

    def fmt(n):
        return f"{n:,}" if n < 10000 else number(n) if n < 1e12 else f"{n:.0e}"

    span = min(w - 3, 104)
    split = span - 32 if span < 84 else span - 38
    wide = split >= 46
    p = g["pending"]
    gold, xp, chests = e.rates(g, g["stage"])
    waiting = e.loot_count(p)
    income = [
        ("Vàng", fmt(g["gold"]), "", fmt(round(gold)), 221),
        ("EXP", fmt(g["xp"]), "", fmt(round(xp)), 117),
        (
            "Rương",
            fmt(e.loot_count(g)),
            f"+{fmt(waiting)} C" if waiting else "",
            f"{chests:.1f}",
            177,
        ),
    ]
    title = section("ĐỘI HÌNH", split - 2)
    right = section("TÀI NGUYÊN", span - split, c.TITLE)
    result = [colored((str(title), None), ("  ", None), (str(right), None))]
    result[0].colors = title.colors + [None] * 2 + right.colors
    head = "  Tướng      Cấp      HP" if frame else "  Tướng      Cấp    Sao     LC"
    if wide:
        head = head.ljust(31) + ("Năng lượng" if frame else "   EXP")
    columns = "         Đang có  Mỗi phút"
    result.append(colored((head.ljust(split), 252), (columns, 252)))
    for i, u in enumerate(team):
        if e.is_blank(u):
            parts = [("  Trống   ·   M → Thành tựu", c.DIM)]
        else:
            hero = u.hero
            parts = [
                (f"  {e.HERO[hero]:<7} ", (c.HERO[hero], True)),
                (f"{fmt(g['level'][hero]):>6}   ", None),
            ]
            if frame:
                life = frame.hp[i]
                parts.append((f"{fmt(life)}/{fmt(u.hp)}", c.BAD if 3 * life < u.hp else c.GOOD))
                if wide:
                    parts += [
                        (" " * max(2, 31 - sum(len(t) for t, _ in parts)), None),
                        (bar(frame.mana[i], 100, 9), 75),
                    ]
            else:
                parts += [(f" {g['stars'][hero]}★   ", 221), (f"{fmt(e.cp(u)):>6}", None)]
                if wide:
                    parts.append((f"   {e.xp_progress(g, hero):.0%}", 117))
        label, have, pending, rate, color = income[i]
        parts += [
            (" " * max(2, split - sum(len(t) for t, _ in parts)), None),
            (f"{label:<6}  {have:>7}", (color, True)),
            (f"  {rate:>8}", c.DIM),
        ]
        if pending:
            parts.append((f"  {pending}", (color, True)))
        result.append(colored(*parts))
    return result


def dashboard(g, w, h):
    """Keep all controls available without drawing combat or moving health bars."""
    from afk_sh import progress
    from afk_sh.ui import short

    p = g["pending"]
    stage = g["stage"]
    lines = [
        f" AFK · Ải {stage} · {e.ZONE[(stage - 1) // 10]} · LC {e.team_cp(g):,}",
        f" {g['gold']:,} G · {g['xp']:,} EXP · {e.loot_count(p)} rương chờ",
    ]
    controls = (
        " [C] Nhận  [I] Kho  [H] Đội  [E] Tự mặc  [B] Boss  [M] Hoạt động  [?] Phím  [Q] Thoát"
        if w >= 86
        else " [C] Nhận  [I] Kho  [H] Đội  [E] Mặc  [B] Boss  [M] Menu  [?]  [Q]"
        if w >= 70
        else " [C]  [I]  [H]  [E]  [B]  [M]  [?]  [Q]"
    )
    if w >= 72 and h >= 17:
        from afk_sh.ui import duration

        span = min(w - 3, 104)
        lines = [
            lines[0] + "    ·    " + duration(p["seconds"]),
            "",
            *home_stats(g, w, e.lineup(g)),
            "",
            section("GỢI Ý", span, 177),
        ]
        lines.extend("  ▸  " + short(t, w - 6) for t in progress.todo(g)[:3])
        from afk_sh import onboard

        room = h - len(lines) - 6  # blank, heading, then the control block
        if room >= 2:
            lines += ["", section("NHẬT KÝ", span, 117)]
            recap = onboard.recap(g)
            if recap:
                lines.append(colored(("  ⌛ ", (c.KEY, True)), (short(recap, span - 6), c.DIM)))
            for text, glyph, tint in onboard.recent(g, min(10, room - 1)):
                lines.append(colored((f"  {glyph} ", (tint, True)), (short(text, span - 6), 252)))
        lines += ["", section("ĐIỀU KHIỂN", span)]
    elif h >= 7:
        gold, xp, boxes = e.rates(g, stage)
        lines.append(f" Mỗi phút · {gold:.0f} G · {xp:.0f} EXP · {boxes:.1f} rương")
        lines.append(
            " Đội · " + " · ".join(f"{e.HERO[i]} Lv{g['level'][i]}" for i in g["team"] if i >= 0)
        )
    if h >= 9 and (w < 72 or h < 17):
        lines.extend(" › " + task for task in progress.todo(g)[: min(3, h - 7)])
    if len(lines) + 3 <= h and (w < 72 or h < 17):
        lines.append("")
    lines += [
        " [J] Hiện trận  [V] Một dòng"
        if w < 86
        else " [J] Hiện trận  [K] Kỹ năng  [R] Phù văn  [L] Nhật ký  [V] Một dòng",
        controls,
    ]
    return [line if isinstance(line, c.Painted) else short(line, w - 1) for line in lines]


def combat(g, w, h, speed=1, still=False):
    a, f, recent = state(g)
    s = g["stage"]
    alive = sum(v > 0 for v in f.mobs)
    label = f"{e.boss_name(s)} • P{f.phase}" if g["boss"] else f"Quái {alive}/{len(f.mobs)}"
    status = wave_label(g)
    lines = [
        f" LC {e.team_cp(g):,}   {s:02} {e.ZONE[(s - 1) // 10]}  {status}   {label}   Đã qua {g['best']}/100",
        f" {bar(sum(f.hp), a['hp'], 9)} {sum(f.hp):5}   {bar(sum(f.mobs), a['enemy'], 9)} {sum(f.mobs)}",
    ]
    roomy = w >= 72 and h >= 20
    hd = roomy and g.get("_hd") and not still
    if roomy:
        # Every number in the header carries its own label.
        phase = (
            "Đã phá đảo"
            if g["best"] == 100
            else f"Đánh boss • P{f.phase}"
            if g["boss"]
            else "Thua boss • đang farm"
            if g["gate"]
            else "Tự vượt ải: tắt"
            if not g["auto"]
            else f"Săn ⚷ chìa ải {g['frontier']}"
            if not e.keys(g)
            else "Đủ lượt · có chìa boss"
            if g["waves"] >= 5
            else f"⚷{e.keys(g)} • Boss sau {5 - g['waves']} lượt thắng"
        )
        mobs = e.boss_name(s) if g["boss"] else f"Quái {alive}/{len(f.mobs)}"
        mode = "" if g["difficulty"] == 0 else e.DIFFICULTY[g["difficulty"]] + "   "
        head = f"  Ải {s} · {e.ZONE[(s - 1) // 10]}    {phase}    {mobs}"
        tail = f"{mode}LC {sum(e.cp(u) for u in a['team']):,}    Kỷ lục {g['best']}/100"
        span = min(w - 3, 94)
        if len(head) + len(tail) + 3 > span:
            tail = tail.split("    Kỷ lục")[0]
        if len(head) + len(tail) + 3 > span:
            head = f"  Ải {s}   ·   {phase}   ·   {mobs}"
        if hd:
            # The picture already carries the stage, wave and enemy meters.
            head = f"  {phase}"
        elif not g["boss"]:
            head = f"  Ải {s} · {status} · {phase} · {mobs}"
        lines = [
            head.ljust(span - len(tail)) + tail if len(head) + len(tail) + 3 <= span else head,
            "",
        ]
        if h < 12 or still:
            lines.append(
                f"  Đội   {bar(sum(f.hp), a['hp'], 14)}  {sum(f.hp):,}      Địch   {bar(sum(f.mobs), a['enemy'], 14)}  {sum(f.mobs):,}"
            )
    who = (
        e.HERO[a["team"][f.actor].hero]
        if 0 <= f.actor < 3
        else e.MONSTER[((s - 1) // 10 + (f.actor - 3) % 3) % 10]
        if f.actor >= 3
        else ""
    )
    event = f" {who}  {f.skill}  {effect(f)}"
    if a.get("elite", -1) >= 0:
        event += "   ◆ " + arena.ELITES[a["elite"]]
    if g["boss"]:
        event += " · " + e.boss_trait(s)
    if still:
        event = " Danh hiệu: " + g["title"] + "   " + e.DIFFICULTY[g["difficulty"]]
    if not any(f.mobs) and g["elapsed"] - f.at > 0.28:
        event = f" ✧ Hạ {len(f.mobs)} mục tiêu  •  +{e.reward(g, s)[0] * (6 if g['boss'] else 1)}G"
    # Reuse the full colour stage on standard terminals. Keep the team table
    # and shortcuts by dropping duplicate information under the sprites.
    fitted = not still and not g.get("_classic") and h >= 24 and w >= 80 and (h < 32 or w < 100)
    if hd or (h >= 32 and w >= 100 or fitted) and not still:
        from afk_sh import bigscene

        stage = bigscene.scene(g, a, f, recent, w, speed, height=h)
        if hd and h < 30:
            stage = stage[:min(12, h - 12)]
        elif fitted and h < 30:
            stage = stage[:10] + [stage[11], stage[12]]
        lines += stage
    elif h >= 12 and not still:
        lines += scene(g, a, f, recent, w, speed)
    elif h >= 6:
        lines.append(
            " "
            + " ".join(
                e.HERO[u.hero] if f.hp[j] else "×"
                for j, u in enumerate(a["team"])
                if not e.is_blank(u)
            )
            + "  ›  "
            + "".join("ø " if hp else "· " for hp in f.mobs)
        )
    if roomy:
        from afk_sh import progress
        from afk_sh.ui import duration, short

        lines.append("  " + short(event.strip(), span - 2))
        if h >= 22:
            lines.append("")
        lines += home_stats(g, w, a["team"], f)
        if h >= 22:
            lines.append("")
        if h >= 21:
            lines.append(section("HÀNH TRÌNH", span, 177))
        if not g["boss"] and s % 10 == 1 and g["best"] < s and not g["waves"] and not g["gate"]:
            story = progress.STORIES[(s - 1) // 10]
        else:
            story = advice(g) if g["gate"] else g["log"][-1]
        lines.append("  " + short(story, span - 2))
        from afk_sh import onboard

        # Taller windows show the last half hour and the newest events, newest first.
        room = h - len(lines) - 1 - (h >= 23) - (h >= 24) - 1
        if room >= 2:
            recap = onboard.recap(g)
            if recap:
                lines.append(colored(("  ⌛ ", (c.KEY, True)), (short(recap, span - 6), c.DIM)))
                room -= 1
            for text, glyph, tint in onboard.recent(g, min(10, room))[1:]:
                lines.append(colored((f"  {glyph} ", (tint, True)), (short(text, span - 6), 252)))
        tasks = progress.todo(g)
        if tasks:
            lines.append(colored(("  Gợi ý    ", (177, True)), (short(tasks[0], span - 12), None)))
        if h >= 23:
            lines.append("")
        if h >= 24:
            lines.append(
                colored(
                    ("  J Ẩn trận    ", c.KEY),
                    ("AFK " + duration(g["pending"]["seconds"]), c.DIM),
                    ("     Danh hiệu   " + (g["title"] or "—"), c.TITLE),
                )
            )
        if hd:
            lines.pop(1)
        if fitted or hd:
            # Leave any empty battlefield rows in place.
            while len(lines) >= h and "" in lines[1 + len(stage) :]:
                lines.pop(lines.index("", 1 + len(stage)))
        if len(lines) >= h:
            if hd:
                del lines[h - 1:]
            else:
                lines.pop(1)
        if h >= 24 and len(lines) <= h - 2:
            lines.append("")
        elif h >= 24 and len(lines) == h - 1 and lines[-2] == "":
            lines[-2], lines[-1] = lines[-1], ""
        lines.append(
            "  [C] Nhận  [I] Kho  [H] Đội  [E] Tự mặc  [B] Boss  [M] Hoạt động  [?] Phím  [Q] Thoát"
            if w >= 90
            else "  [C] Nhận  [I] Kho  [H] Đội  [E] Tự mặc  [B] Boss  [M] Menu  [?]"
            if w >= 72
            else "  [C] Nhận    [I] Kho    [H] Đội    [M] Hoạt động    [?] Phím"
        )
        return lines
    if h >= 7:
        lines.append(event)
    p = g["pending"]
    from afk_sh.ui import duration

    lines.append(
        f" {g['gold']:,}G   {g['xp']:,} EXP   [{e.loot_count(p)} rương chờ]   {duration(p['seconds'])}"
    )
    if len(lines) + 2 <= h:
        lines.append(" " + (advice(g) if g["gate"] else g["log"][-1]))
    if len(lines) + 2 <= h:
        gold, xp, boxes = e.rates(g, s)
        lines.append(f" Farm / phút   {gold:.0f}G   {xp:.0f} EXP   {boxes:.1f} rương")
    if len(lines) + 5 <= h:
        lines.append(" TƯỚNG    HP         MANA       ATK    ĐÒN/s    CRIT   LC")
        for i, u in enumerate(a["team"]):
            if e.is_blank(u):
                lines.append(" Trống")
                continue
            lines.append(
                f" {e.HERO[u.hero]:6} {f.hp[i]:4}/{u.hp:<5} {bar(f.mana[i], 100, 8)} {u.atk:5}    {u.speed:.2f}     {u.crit}%   {e.cp(u):,}"
            )
    if len(lines) + 2 <= h:
        lines.append(" M hoạt động   K kỹ năng   V gọn   A tự vượt   ?")
    lines.append(" C Nhận   I Kho   H Đội   M Menu   ?")
    return lines
