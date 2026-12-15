"""Optional encounters are resolved separately from the active AFK battle."""

from copy import deepcopy
from datetime import date

from afk_sh import arena, config, reports
from afk_sh import engine as e

PAGES = {
    "spec": "Chuyên môn",
    "sets": "Đội hình lưu",
    "filter": "Lọc trang bị",
    "report": "Thống kê 30 phút",
    "difficulty": "Độ khó",
    "rush": "Boss Rush",
    "ruins": "Di tích cổ",
    "world": "Boss tuần",
    "vault": "Kho báu",
    "mirror": "Đấu gương",
    "codex": "Sổ quái",
    "badges": "Danh hiệu",
}
SETS = ["Farm", "Boss", "Vàng", "Tháp"]
BUFFS = ["+30% ATK", "+35% HP", "+20% tốc đánh"]
MODS = ["Cuồng nộ +20% ATK", "Sương mù −15% tốc đánh", "Câm lặng −20% hồi chiêu"]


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
    return [name for ok, name in candidates if ok]


def options(g, m, h):
    if m == "spec":
        kit = config.heroes[h]["kit"]
        return [
            f"{e.HERO[h]} Lv{g['level'][h]}   "
            + ("◆ " if g["paths"][h] == i + 1 else "  ")
            + name
            + (f"   [Lv{3 * (i + 1)}]" if g["peak"][h] < 3 * (i + 1) else "")
            for i, name in enumerate(config.skills["paths"][kit])
        ], [
            "← → tướng   •   Enter chọn, đổi miễn phí",
            "1 +8% ATK   2 +8% tốc   3 +8% HP",
            *config.skills["descriptions"][kit],
        ]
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
            "Lưu tướng, điểm kỹ năng, chuyên môn và thú.",
            "Dùng đồ đang mặc. Đội vàng theo ưu tiên F.",
            "Nếu tướng bận viễn chinh thì dùng đội hiện tại.",
        ]
    if m == "filter":
        return [
            ("◆ " if g["filter"] == i else "  ") + "Phân giải đến " + name
            for i, name in enumerate(e.RARITY)
        ] + ["Tự phân giải   " + ("BẬT" if g["recycle"] else "TẮT")], [
            "Giữ đồ mạnh, đồ khóa, đã nâng và đồ độc bản.",
            "Áp dụng cho rương mới và phím S trong túi.",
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
        return (BUFFS if d else ["Bắt đầu 5 phòng"]), [
            f"Phòng {len(d['buffs']) + 1}/5"
            if d
            else "Chọn một buff mỗi phòng, cộng dồn đến khi kết thúc.",
            "Thua mất buff. Hoàn thành nhận rương Thiên.",
        ]
    if m == "codex":
        return [f"{n:14} {g['codex'].get(str(i), 0)} lần hạ" for i, n in enumerate(e.MONSTER)], [
            "Mỗi vùng đủ 100 quái +1% EXP."
        ]
    if m == "badges":
        return badges(g) or ["Chưa mở • hạ 100 quái"], ["Enter chọn danh hiệu."]
    info = {
        "rush": f"5 boss liên tiếp • kỷ lục {g['rush']}/5 • thắng cả chuỗi nhận rương Cổ",
        "world": "Mỗi tuần một boss • 2 rương Thiên",
        "vault": "Một lần mỗi ngày • 5 rương Vàng",
        "mirror": "Đấu với bản sao đội hiện tại • 40 bụi mỗi ngày",
    }
    return ["Thử sức"], [info[m], "Giải nhanh. Không ngắt trận AFK."]


def mirror(team, seed):
    """Symmetric arena: mirrored team, with independent crit rolls."""
    import random

    rng = random.Random(seed)
    hp = [[u.hp for u in team] for _ in range(2)]
    clocks = [[0, 0, 0] for _ in range(2)]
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
                if rng.randrange(100) < team[k].evade:
                    continue
                amt = u.atk * (1.5 + u.bonus / 100 if rng.randrange(100) < u.crit else 1)
                enemy[k] -= max(1, round(amt * (1 - team[k].guard / 100)))
                if not any(v > 0 for v in enemy):
                    return side == 0
    return False


def act(g, m, j, h):
    if m == "spec":
        if g["peak"][h] < 3 * (j + 1):
            return f"Cần {e.HERO[h]} Lv{3 * (j + 1)}"
        g["paths"][h] = j + 1
        e.changed(g)
        return "Đã đổi chuyên môn • hiệu lực trận sau"
    if m == "sets":
        if j == 8:
            g["auto_sets"] = not g["auto_sets"]
        elif j >= 4:
            g["presets"][j - 4] = deepcopy(
                {key: g[key] for key in ("team", "skills", "paths", "pet")}
            )
        else:
            slot = g["presets"][j]
            if not slot:
                return "Ô trống"
            if g["mission"] and g["mission"][0] in slot["team"]:
                return "Tướng đang đi xa"
            g.update(deepcopy(slot))
            g["auto_sets"] = False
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
    day = date.today()
    key = day.isoformat() if m != "world" else str(day.isocalendar()[:2])
    flag = "weekly" if m == "world" else m
    if g.get(flag) == key:
        return "Đã nhận kỳ này"
    party = e.activity_team(g, 1)
    s = max(1, g["record"])
    if m == "ruins":
        if not g["dungeon"]:
            g["dungeon"] = dict(buffs=[], stage=s)
            return "Chọn buff đầu tiên"
        d = g["dungeon"]
        s = d["stage"]
        d["buffs"].append(j)
        for benefit in d["buffs"]:
            party = tuple(
                u._replace(atk=round(u.atk * 1.3))
                if benefit == 0
                else u._replace(hp=round(u.hp * 1.35))
                if benefit == 1
                else u._replace(speed=u.speed * 1.2)
                for u in party
            )
        level = len(d["buffs"])
        if not arena.fight(party, s + level, level == 5, level)["win"]:
            g["dungeon"] = None
            return "Thua phòng " + str(level)
        if level < 5:
            return f"Qua phòng {level} • chọn buff tiếp"
        g["dungeon"] = None
        e.chest(g, s, 4, boss=True)
        return "+1 rương Thiên"
    if m == "rush":
        n = 0
        for stage in range(max(1, s - 4), max(1, s - 4) + 5):
            if not arena.fight(party, stage, True, 0)["win"]:
                break
            n += 1
        g["rush"] = max(n, g["rush"])
        if n == 5:
            e.chest(g, s, 3, boss=True)
        return f"Boss Rush {n}/5" + (" • +1 rương Cổ" if n == 5 else "")
    if m == "mirror":
        if not mirror(party, key + str(g["count"])):
            return "Thua trong đấu gương"
        g["dust"] += 40
        msg = "+40 bụi"
    else:
        world = m == "world"
        if not arena.fight(party, s + 2 if world else s, world, sum(map(ord, key)))["win"]:
            return "Chưa thắng"
        e.chest(g, s, 4 if world else 2, 2 if world else 5, boss=world)
        msg = "+2 rương Thiên" if world else "+5 rương Vàng"
    g[flag] = key
    return msg
