"""Optional encounters are resolved separately from the active AFK battle."""

from copy import deepcopy
from datetime import date, timedelta

from afk_sh import arena, journey, reports
from afk_sh import engine as e

PAGES = {
    "sets": "Đội hình lưu",
    "filter": "Tự phân giải",
    "report": "Thống kê 30 phút",
    "difficulty": "Độ khó",
    "rush": "Boss Rush",
    "ruins": "Di tích cổ",
    "world": "Boss tuần",
    "vault": "Săn kho báu",
    "mirror": "Đấu gương",
    "codex": "Sổ quái",
    "badges": "Danh hiệu",
}
SETS = ["Farm", "Boss", "Vàng", "Tháp"]
BUFFS = ["+30% ATK", "+35% HP", "+20% tốc đánh"]
MODS = ["Cuồng nộ +20% ATK", "Sương mù −15% tốc đánh", "Câm lặng · mất 20 điểm giảm hồi chiêu"]


def period(m):
    day = date.today()
    if m == "world":
        return "weekly", str(day.isocalendar()[:2])
    return m, day.isoformat()


def claimed(g, m):
    flag, key = period(m)
    return m in ("world", "vault", "mirror") and g.get(flag) == key


RUIN_OFFSET = 8
NORMAL_OFFSET = 4
RULES = [
    ("Sương mù", "sương", "Đội giảm 15% tốc đánh"),
    ("Thành thép", "thép", "Địch thêm 18% HP"),
    ("Nước rút", "đua", "Phải thắng trong 20 giây"),
    ("Biển lửa", "lửa", "Địch gây thêm 20% sát thương"),
]


def weekly_rule():
    return RULES[((date.today().toordinal() - 1) // 7) % len(RULES)]


def tower_rule(floor):
    if floor <= 10:
        return "Đồi Sương", "", "Trụ qua đòn mạnh ở tầng 5, dồn sát thương ở tầng 10."
    chapter = ((floor - 1) // 10 - 1) % len(RULES)
    title, rule, details = RULES[chapter]
    if floor % 10 == 0:
        title = ("Nữ vương sương", "Người gác thép", "Kẻ giữ giờ", "Chúa lò than")[chapter]
        if rule == "thép":
            details += " · Thắng khi mọi tướng sống sót"
    return title, rule, details


TOWER_POWER = 1.2  # floor N fights like stage N × 1.2
THEME_MARK = {"": 0, "sương": 2, "thép": 0, "đua": 3, "lửa": 1}  # floor rule → element seal


SEASON = 14  # days per tower season


def tower_season(g, today=None):
    """Start a new season when the old one ran out: pay for the best floor, reset to 0."""
    if today is not None or e.arena.BACKEND == "python":
        return reference_tower_season(g, today)
    from afk_sh import native

    return native.dispatch("play", reference_tower_season, g, wire=("tower_season", 0, 0))


def reference_tower_season(g, today=None):
    today = today or date.today()
    start = g.get("tower_season")
    if not start:
        g["tower_season"] = today.isoformat()
        return ""
    days = (today - date.fromisoformat(start)).days
    if days < SEASON:
        return ""
    from afk_sh import ascend

    best = g["tower"]
    g["dust"] += 10 * best
    ascend.add_omni(g, best // 5)
    g["tower"] = 0
    g["tower_season"] = (today - timedelta(days=days % SEASON)).isoformat()
    msg = f"Mùa Tháp mới · mùa trước tầng {best}: +{10 * best} bụi, +{best // 5} mảnh vạn năng"
    e.log(g, msg)
    return msg


def season_left(g, today=None):
    today = today or date.today()
    start = date.fromisoformat(g.get("tower_season") or today.isoformat())
    return max(0, SEASON - (today - start).days)


def tower_stage(floor):
    return max(1, round(floor * TOWER_POWER))


def tower_sweep(g):
    """Highest floor that can be cleared without a fight (70% of the campaign record)."""
    top = e.effective(g, max(1, g["record"]))
    return int(0.7 * top / TOWER_POWER)


def tower_reward(g, floor):
    """Rewards of one floor; returns the parts for the message."""
    from afk_sh import ascend, daily

    daily.record_task(g, "tower", 1)
    g["dust"] += 3
    parts = ["+3 bụi"]
    if floor % 5 == 0:
        e.chest(g, min(floor, 100), 3, boss=True)
        parts.append("+1 rương Cổ")
        parts.append(ascend.add_mark(g, THEME_MARK.get(tower_rule(floor)[1], 0)))
    if floor % 10 == 0:
        parts.append(ascend.add_omni(g, 5))
    if floor % 25 == 0:
        parts.append(ascend.add_seal(g, ascend.region(g["record"]), ascend.star_now(g)))
    return parts


def vault_choices(stage):
    return [(stage, 2, 5), (stage + 4, 3, 2), (stage + 9, 4, 1)]


def ruin_base(g, hard):
    return max(1, g["record"]) + (RUIN_OFFSET if hard else NORMAL_OFFSET)


def ruin_boss(d, room, choice):
    return room == 5 or (room == 4 and d.get("hard", False)) or (room == 2 and choice == 3)


def ruin_choices(d):
    level = len(d["buffs"]) + 1
    choices = BUFFS.copy()
    if level == 2:
        choices.append("Đường hiểm · đấu boss lấy +35% ATK")
    elif level >= 3:
        choices.append(f"Cộng hưởng · +{14 * len(set(d['buffs']))}% ATK theo số loại buff")
    return choices


def boosted(team, buffs):
    for n, benefit in enumerate(buffs):
        if benefit == 1:
            team = tuple(u._replace(hp=round(u.hp * 1.35)) for u in team)
        elif benefit == 2:
            team = tuple(u._replace(speed=u.speed * 1.2) for u in team)
        else:
            scale = 1.3 if benefit == 0 else 1.35 if n == 1 else 1 + 0.14 * len(set(buffs[:n]))
            team = tuple(u._replace(atk=round(u.atk * scale)) for u in team)
    return team


def party_info(g, mode):
    view = e.group(g, mode)
    source = SETS[mode] if view is not g else "chính"
    if view is g and g["auto_sets"] and g["presets"][mode]:
        source += " (tướng lưu đang đi xa)"
    names = " · ".join(e.HERO[h] for h in view["team"] if h >= 0)
    return f"Đội {source} · {names} · LC {e.team_cp(view):,}"


def badges(g):
    candidates = [
        (g["kills"] >= 100, "Thợ săn"),
        (g["record"] >= 10, "Kẻ phá cổng"),
        (g["tower"] >= 25, "Người giữ tháp"),
        (g["cycles"] > 0, "Bất diệt"),
        (len(g["book"]) >= 24, "Nhà sưu tầm"),
        (g["rush"] >= 5, "Diệt thần"),
        (g["unlocked"] >= 4, "Chúa vực sâu"),
    ]
    names = [name for ok, name in candidates if ok]
    return names + [t for t in g.get("titles", []) if t not in names]


def options(g, m, h):
    if m == "sets":
        return [
            action
            + " "
            + name
            + " • "
            + (" / ".join(e.HERO[x] for x in preset["team"]) if preset else "Trống")
            for action in ("Dùng", "Lưu vào")
            for name, preset in zip(SETS, g["presets"])
        ] + ["Tự đổi   " + ("BẬT" if g["auto_sets"] else "TẮT")], [
            "Lưu đội, kỹ năng (ô lắp, cấp, nâng cấp), trang bị đang mặc và thú.",
            "Dùng bộ: mặc lại đúng món đã lưu nếu còn trong túi. Đội vàng theo ưu tiên F.",
            "Nếu tướng bận viễn chinh thì dùng đội hiện tại.",
        ]
    if m == "filter":
        return [
            ("◆ " if g["filter"] == i else "  ") + "Phân giải đến " + name
            for i, name in enumerate(e.RARITY)
        ] + ["Tự phân giải   " + ("BẬT" if g["recycle"] else "TẮT")], [
            "Giữ đồ mạnh, đồ khóa, đã nâng và đồ độc bản.",
            "Áp dụng khi mở rương và phím S trong Kho. Esc về Kho.",
        ]
    if m == "report":
        return reports.lines(g, e.HERO) + [f"Ải đề xuất {e.best_stage(g)}"], []
    if m == "difficulty":
        return [
            ("◆ " if i == g["difficulty"] else "  ") + n + ("  • khóa" if i > g["unlocked"] else "")
            for i, n in enumerate(e.DIFFICULTY)
        ], [
            "Mỗi lần qua 100 ải mở độ khó kế tiếp.",
            "Đổi chế độ lưu mốc đã qua. Vực sâu lặp vô tận.",
        ]
    if m == "ruins":
        d = g["dungeon"]
        if not d:
            return [
                f"{name} · Ải {n + 1}–{n + 5} · Rương Thiên {n}"
                for name, n in (("Thường", ruin_base(g, False)), ("Khó", ruin_base(g, True)))
            ] + ["Thám hiểm · 6 điểm · Giữ HP"], [
                "Thường và Khó hồi đầy sau mỗi phòng. Thua mất buff.",
                "Phòng 2 có đường hiểm. Phòng 5 đấu boss.",
                party_info(g, 1),
            ]
        if "node" in d:
            return journey.options(d)
        buffs = d["buffs"]
        room = len(buffs) + 1
        summary = " · ".join(
            f"{x} ×{buffs.count(i)}"
            for i, x in enumerate(["ATK", "HP", "Tốc", "Đặc biệt"])
            if i in buffs
        )
        return ruin_choices(d), [
            f"Phòng {room}/5 · "
            + (e.boss_name(d["stage"] + room) if ruin_boss(d, room, 0) else "Bầy quái"),
            "Đang có · " + (summary or "Chưa có buff"),
            "✓ " * len(buffs) + "◆ " + "· " * (5 - room) + " → Rương Thiên",
            "ESC để sau · Thua bắt đầu lại",
            party_info(g, 1),
        ]
    if m == "codex":
        return [f"{n:14} {g['codex'].get(str(i), 0)} lần hạ" for i, n in enumerate(e.MONSTER)], [
            "Mỗi vùng đủ 100 quái +1% EXP."
        ]
    if m == "badges":
        from afk_sh import events

        shown = [
            f"{t}  {events.bonus(*events.TITLES[t])}" if t in events.TITLES else t
            for t in badges(g)
        ]
        return shown or ["Chưa mở • hạ 100 quái"], [
            "Enter chọn danh hiệu • cộng chỉ số cho cả đội."
        ]
    info = {
        "rush": f"5 boss liên tiếp • kỷ lục {g['rush']}/5 • thắng cả chuỗi nhận rương Cổ",
        "world": "Mỗi tuần một boss • 2 rương Thiên",
        "vault": "Một lần mỗi ngày • 5 rương Vàng",
        "mirror": "Đấu với bản sao đội hiện tại • 40 bụi mỗi ngày",
    }
    if claimed(g, m):
        return ["Đã nhận tuần này" if m == "world" else "Đã nhận hôm nay"], [
            "Đặt lại vào thứ Hai" if m == "world" else "Đặt lại lúc 0 giờ",
            "I mở kho rương" if m != "mirror" else "Dùng bụi để cường hóa đồ (U)",
        ]
    stage = max(1, g["record"])
    if m == "vault":
        return [
            f"{mode} · Ải {n} · {count} rương {e.CHEST[tier]}"
            for mode, (n, tier, count) in zip(("Thường", "Khó", "Hiểm"), vault_choices(stage))
        ], ["Khó và Hiểm đấu boss. Mỗi ngày nhận một gói, thua được đổi độ khó.", party_info(g, 1)]
    if m == "world":
        name, _, effect = weekly_rule()
        return ["Đánh " + e.boss_name(stage + 2)], [
            f"Tuần {date.today().isocalendar().week} · {name} · {effect}",
            e.boss_trait(stage + 2),
            info[m],
            party_info(g, 1),
        ]
    actions = {
        "vault": f"Săn quái ải {stage} · 5 rương Vàng",
        "world": "Đánh " + e.boss_name(stage + 2),
        "rush": "Bắt đầu chuỗi 5 boss",
        "mirror": "Đấu với bản sao",
    }
    return [actions[m]], [info[m], party_info(g, 1), "Trận AFK vẫn tiếp diễn."]


def mirror(team, seed, battles=None):
    """Symmetric arena: mirrored team, with independent crit rolls."""
    import random

    rng = random.Random(seed)
    hp = [[u.hp for u in team] for _ in range(2)]
    clocks = [[0, 0, 0] for _ in range(2)]
    frames = [arena.Frame(0, tuple(hp[0]), tuple(hp[1]), (), -1, (), "", 1)]

    def finish(win, duration, reason):
        if battles is not None:
            total = sum(frames[0].hp)
            a = dict(
                team=team,
                hp=total,
                enemy=total,
                frames=frames,
                win=win,
                duration=duration,
                reason=reason,
            )
            battles.append(("Đấu gương", 1, False, a))
        return win

    for t in range(600):
        sides = [0, 1]
        rng.shuffle(sides)
        for side in sides:
            for j, u in enumerate(team):
                if hp[side][j] <= 0 or clocks[side][j] > t:
                    continue
                clocks[side][j] = t + max(3, round(10 / u.speed))
                enemy = hp[1 - side]
                k = next(i for i, v in enumerate(enemy) if v > 0)
                damage = 0
                if rng.randrange(100) >= team[k].evade:
                    amt = u.atk * (1.5 + u.bonus / 100 if rng.randrange(100) < u.crit else 1)
                    damage = min(enemy[k], max(1, round(amt * (1 - team[k].guard / 100))))
                    enemy[k] -= damage
                frames.append(
                    arena.Frame(
                        t / 10,
                        tuple(hp[0]),
                        tuple(hp[1]),
                        (),
                        side * 3 + j,
                        ((k + (1 - side) * 3, -damage, ""),),
                        "",
                        1,
                    )
                )
                if not any(v > 0 for v in enemy):
                    return finish(side == 0, t / 10 + 0.6, "" if side == 0 else "Hết HP")
    return finish(False, 60, "Hết giờ")


# Pages afk-core runs (core/src/actions/endgame.rs); others stay in Python.
NATIVE = {"sets", "filter", "badges", "report", "codex", "difficulty", "ruins", "rush", "vault",
          "mirror", "world"}


def act(g, m, j, h, battles=None):
    if e.arena.BACKEND == "python" or m not in NATIVE:
        return reference_act(g, m, j, h, battles)
    from afk_sh import native

    return native.dispatch(
        "endgame", reference_act, g, m, j, h, battles, wire=(m, j), battles=battles
    )


def reference_act(g, m, j, h, battles=None):
    if m == "sets":
        if j == 8:
            g["auto_sets"] = not g["auto_sets"]
        elif j >= 4:
            g["presets"][j - 4] = dict(
                deepcopy({key: g[key] for key in ("team", "kit", "pet", "orders")}),
                gear=e.gear_ids(g),
            )
        else:
            slot = g["presets"][j]
            if not slot:
                return "Ô trống"
            if g["mission"] and g["mission"][0] in slot["team"]:
                return "Tướng đang đi xa"
            g.update(deepcopy({k: v for k, v in slot.items() if k != "gear"}))
            moved = e.wear_ids(g, slot.get("gear", {}))
            g["auto_sets"] = False
            e.changed(g)
            return f"Đã dùng bộ {SETS[j]}" + (f" • đổi {moved} món đồ" if moved else "")
        e.changed(g)
        return "Đã cập nhật đội"
    if m == "filter":
        if j == 6:
            g["recycle"] = not g["recycle"]
        else:
            g["filter"] = j
        return "Đã cập nhật bộ lọc"
    if m == "badges" and badges(g):
        g["title"] = badges(g)[j]
        return g["title"]
    if m in ("report", "codex", "badges"):
        return ""
    if m == "difficulty":
        if j > g["unlocked"]:
            return "Hoàn thành chế độ trước"
        if g["difficulty"] == j:
            return "Đang chơi chế độ này"
        g["records"][str(g["difficulty"])] = [g["best"], g["depth"]]
        best, depth = g["records"].get(str(j), [0, 0])
        g.update(difficulty=j, best=best, depth=depth, frontier=min(100, best + 1), gate=False)
        e.reset(g)
        return e.DIFFICULTY[j]
    flag, key = period(m)
    if claimed(g, m):
        return "Đã nhận kỳ này"

    def fight(stage, boss, variant, name):
        a = arena.fight(party, stage, boss, variant, rule=weekly_rule()[1] if m == "world" else "")
        if battles is not None:
            battles.append((name, stage, boss, a))
        return a["win"]

    party = e.activity_team(g, 1)
    s = max(1, g["record"])
    if m == "ruins":
        if not g["dungeon"]:
            if j == 2:
                return journey.start(g, party)
            g["dungeon"] = dict(buffs=[], stage=ruin_base(g, j == 1))
            if j == 1:
                g["dungeon"]["hard"] = True
            return "Chọn buff đầu tiên"
        d = g["dungeon"]
        if "node" in d:
            return journey.act(g, j, battles)
        s = d["stage"]
        if j not in range(len(ruin_choices(d))):
            return "Chọn lại hiệu ứng"
        d["buffs"].append(j)
        party = boosted(party, d["buffs"])
        level = len(d["buffs"])
        boss = ruin_boss(d, level, j)
        if not fight(s + level, boss, level, f"Di tích · Phòng {level}/5"):
            g["dungeon"] = None
            return "Thua phòng " + str(level)
        if level < 5:
            return f"Qua phòng {level} • chọn buff tiếp"
        g["dungeon"] = None
        e.chest(g, s, 4, boss=True)
        from afk_sh import ascend

        seal = ascend.add_seal(g, ascend.region(s), ascend.star_now(g), 2)
        return f"+1 rương Thiên cấp {s} · {seal} · I mở kho"
    if m == "rush":
        n = 0
        for stage in range(max(1, s - 4), max(1, s - 4) + 5):
            if not fight(stage, True, 0, f"Boss Rush · {n + 1}/5"):
                break
            n += 1
        g["rush"] = max(n, g["rush"])
        if n == 5:
            e.chest(g, s, 3, boss=True)
        return f"Boss Rush {n}/5" + (" • +1 rương Cổ" if n == 5 else "")
    if m == "vault":
        if j not in range(3):
            return "Chọn gói rương"
        stage, tier, count = vault_choices(s)[j]
        if not fight(stage, j > 0, sum(map(ord, key)), PAGES[m]):
            return "Chưa thắng"
        e.chest(g, stage, tier, count)
        msg = f"+{count} rương {e.CHEST[tier]} · I mở kho"
    elif m == "mirror":
        if not mirror(party, key + str(g["count"]), battles):
            return "Thua trong đấu gương"
        g["dust"] += 40
        msg = "+40 bụi"
    else:
        if not fight(s + 2, True, sum(map(ord, key)), PAGES[m]):
            return "Chưa thắng"
        e.chest(g, s, 4, 2, boss=True)
        from afk_sh import ascend

        msg = "+2 rương Thiên · " + ascend.add_omni(g, 15)
        if g["unlocked"]:
            msg += " · " + ascend.add_gems(g, min(4, g["unlocked"]), 3)
    g[flag] = key
    return msg
