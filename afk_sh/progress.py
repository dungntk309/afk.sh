"""Long-term progression and the activity menu."""

import datetime

from afk_sh import arena
from afk_sh import endgame as end
from afk_sh import engine as e

PETS = ["Cáo lửa", "Gấu trăng", "Chim gió"]
ROUTES = [("Bến sông", 5, 1, 5), ("Đồi hoang", 30, 2, 25), ("Vực sâu", 120, 3, 100)]
MODES = [
    "Kỹ năng",
    "Rèn đồ",
    "Giả kim",
    "Thú đồng hành",
    "Viễn chinh",
    "Boss ngày",
    "Tháp vô tận",
    "Bộ sưu tập",
    "Chuyển sinh",
]
PAGES = ["skill", "smith", "alchemy", "pets", "trip", "daily", "tower", "book", "rebirth"]

PAGES.extend(end.PAGES)
MODES.extend(end.PAGES.values())


def points(g, h):
    return min(8, 1 + g["level"][h] // 3) - sum(g["skills"][h])


def today():
    return datetime.date.today().isoformat()


def gains(g):
    return g["best"] // 20


def rows(g, m, h):
    if m in end.PAGES:
        opts, desc = end.options(g, m, h)
        return end.PAGES[m], opts, desc
    hero = e.HERO[h]
    if m == "m":
        return "AFK.sh · Hoạt động", MODES, ["Chọn hoạt động bằng ↑↓ rồi Enter."]
    if m == "skill":
        a, b = g["skills"][h]
        return (
            f"{hero}  •  {points(g, h)} điểm",
            [
                f"Nhánh công  {a}/5   +{a * 5}% ATK",
                f"Nhánh thủ   {b}/5   +{b * 7}% HP",
                "Hoàn điểm miễn phí",
            ],
            [
                "Công 3  +8% chí mạng   /   5  +25% ST boss",
                "Thủ 3   +8% giảm ST    /   5  +12% hút máu",
                "Mỗi 3 cấp +1 • M → Chuyên môn để chọn hệ.",
                "← → chọn tướng    ↑↓ chọn nhánh",
            ],
        )
    if m == "smith":
        return (
            f"Rèn • {hero} • cấp đồ {g['frontier']}",
            [name + "   30 bụi" for name in e.SLOT],
            ["← → chọn tướng   ↑↓ chọn loại", "Chỉ số ngẫu nhiên, từ Sử thi. Xem ở đầu túi G."],
        )
    if m == "alchemy":
        return (
            "Giả kim",
            [
                "5 rương Gỗ → 1 Bạc",
                "5 rương Bạc → 1 Vàng",
                "5 rương Vàng → 1 Cổ",
                "5 rương Cổ → 1 Thiên",
            ],
            [
                "Dùng rương cấp thấp trước, cấp mới bằng trung bình làm tròn xuống.",
                "Đang có   "
                + "   ".join(name + " " + str(stock(g, t)) for t, name in enumerate(e.CHEST)),
            ],
        )
    if m == "pets":
        opts = []
        for i, n in enumerate(g["pets"]):
            stat = ["ATK", "HP", "tốc đánh"][i]
            cost = "MAX" if n == 10 else f"{(n + 1) * 4} bụi"
            if n and i != g["pet"]:
                cost = "Chọn"
            opts.append(
                ("◆ " if i == g["pet"] else "  ")
                + f"{PETS[i]} Lv{n} +{n * [3, 5, 2][i]}% {stat}  {cost}"
            )
        return (
            "Thú đồng hành",
            opts,
            ["Enter nhận / chọn / nâng thú đang dùng.", "Chỉ một thú hỗ trợ cả đội."],
        )
    if m == "trip":
        if g["mission"]:
            who, seconds, route, s = g["mission"]
            return (
                "Viễn chinh",
                [
                    f"{e.HERO[who]}  •  {ROUTES[route][0]}  •  "
                    + (f"còn {int(seconds) + 1}s" if seconds else "Enter nhận")
                ],
                ["Tướng trở về khi nhận thưởng."],
            )
        return (
            "Viễn chinh • " + hero,
            [f"{name}  {mins} phút  +{d} bụi & 1 {e.CHEST[t]}" for name, mins, t, d in ROUTES],
            [
                "← → chọn tướng dự bị. Tính cả thời gian offline.",
                "Đang ra trận • hãy chọn tướng khác" if h in g["team"] else "Sẵn sàng khởi hành",
            ],
        )
    if m == "daily":
        return (
            "Boss ngày • " + today(),
            ["Đã nhận hôm nay" if g["daily"] == today() else f"Đấu boss cấp {max(1, g['record'])}"],
            [
                "Thắng nhận 1 rương Cổ và 25 bụi mỗi ngày.",
                "Đánh nhanh theo đội đang chọn. Thua được thử lại.",
            ],
        )
    if m == "tower":
        return (
            "Tháp vô tận",
            [f"Thách đấu tầng {g['tower'] + 1}"],
            [
                end.MODS[((g["tower"] + 1) * 31 + g["seed"]) % 3],
                "Đánh nhanh • mỗi tầng +3 bụi, mỗi 5 tầng +1 rương Cổ.",
                "Sau tầng 100 độ khó tiếp tục tăng. Thua không mất lượt.",
            ],
        )
    if m == "book":
        return (
            f"Bộ sưu tập {len(g['book'])}/{len(e.HERO) * 3}   +{2 * (len(g['book']) // 3)}% vàng",
            [
                f"{name:6}  "
                + "  ".join(
                    ("◆" if i * 3 + j in g["book"] else "·") + e.NAMES[j][i] for j in range(3)
                )
                for i, name in enumerate(e.HERO)
            ],
            ["Mỗi 3 món khác tên +2% vàng vĩnh viễn.", "Mở tướng mới ở ải 5, 15, 30 và 50."],
        )
    if m == "rebirth":
        return (
            f"Chuyển sinh {g['cycles']} • {g['souls']} hồn",
            [f"Qua ải {g['best']}   →  +{gains(g)} hồn"],
            [
                "Từ ải 20. Mỗi hồn +5% ATK, HP, vàng vĩnh viễn.",
                "Đặt lại ải, cấp, kỹ năng, vàng và EXP.",
                "Giữ tướng, đồ, bụi, rune, thú, tháp, rương, bộ sưu tập.",
                "Nhận hết thưởng và kết thúc viễn chinh trước.",
            ],
        )
    if m == "confirm":
        return (
            "Xác nhận chuyển sinh",
            ["Hủy", "Xác nhận đặt lại"],
            [
                "Mất cấp, kỹ năng, ải, vàng, EXP và vàng/EXP chờ nhận.",
                "Rương chờ nhận được giữ. Ghi bản sao trước khi đặt lại.",
            ],
        )
    raise ValueError(m)


def stock(g, t):
    return sum(n for k, n in g["chests"].items() if int(k.split(":")[1]) == t)


def fuse(g, t):
    if stock(g, t) < 5:
        return "Thiếu rương trong kho"
    need = 5
    total = 0
    for key in sorted(list(g["chests"]), key=lambda k: int(k.split(":")[0])):
        s, kind, *_ = map(int, key.split(":"))
        if kind != t:
            continue
        take = min(need, g["chests"][key])
        need -= take
        total += s * take
        g["chests"][key] -= take
        if not g["chests"][key]:
            del g["chests"][key]
        if not need:
            break
    e.chest(g, total // 5, t + 1)
    return "+1 rương " + e.CHEST[t + 1]


def rebirth(g):
    if not gains(g) or g["mission"]:
        return "Cần qua ải 20 và kết thúc viễn chinh"
    e.HOME.mkdir(parents=True, exist_ok=True)
    path = e.HOME / f"before-rebirth-{g['cycles'] + 1}.json"
    path.write_text(e.json.dumps(g, ensure_ascii=False))
    e.claim(g)
    g["souls"] += gains(g)
    g["cycles"] += 1
    g.update(
        difficulty=0,
        depth=0,
        records={},
        presets=[None] * 4,
        auto_sets=False,
        level=[1] * len(e.HERO),
        personal=[0] * len(e.HERO),
        skills=[[0, 0] for _ in e.HERO],
        gold=160,
        xp=90,
        best=0,
        frontier=1,
        gate=False,
    )
    e.reset(g)
    return f"Chuyển sinh • tổng {g['souls']} hồn"


def act(g, m, j, h):
    if m in end.PAGES:
        return end.act(g, m, j, h)
    if m == "skill":
        if j == 2:
            g["skills"][h] = [0, 0]
        elif points(g, h) <= 0 or g["skills"][h][j] >= 5:
            return "Hết điểm hoặc đã tối đa"
        else:
            g["skills"][h][j] += 1
        e.changed(g)
        return "Đã cập nhật kỹ năng • hiệu lực trận sau"
    if m == "smith":
        if g["dust"] < 30:
            return "Cần 30 bụi"
        item = e.roll(e.item_level(g, g["frontier"]), 3, target=(h, j))
        while item[2] < 3:
            item = e.roll(e.item_level(g, g["frontier"]), 3, target=(h, j))
        g["dust"] -= 30
        g["bag"].insert(0, item)
        e.discover(g, [item])
        return "+ " + e.label(item)
    if m == "alchemy":
        return fuse(g, j)
    if m == "pets":
        n = g["pets"][j]
        if not n or g["pet"] == j:
            if n >= 10:
                return "Đã tối đa"
            if g["dust"] < (n + 1) * 4:
                return "Chưa đủ bụi"
            g["dust"] -= (n + 1) * 4
            g["pets"][j] += 1
        g["pet"] = j
        e.changed(g)
        return PETS[j] + " đồng hành từ trận sau"
    if m == "trip":
        if g["mission"]:
            who, seconds, route, s = g["mission"]
            if seconds > 0:
                return "Đang viễn chinh"
            _, _, tier, dust = ROUTES[route]
            g["dust"] += dust
            e.chest(g, s, tier)
            g["mission"] = None
            return f"+{dust} bụi và 1 rương " + e.CHEST[tier]
        if h in g["team"]:
            return "Chọn tướng dự bị bằng ← →"
        g["mission"] = [h, ROUTES[j][1] * 60, j, e.item_level(g, g["frontier"])]
        return "Đã cử " + e.HERO[h]
    if m in ("daily", "tower"):
        daily = m == "daily"
        if daily and g["daily"] == today():
            return "Đã nhận thưởng hôm nay"
        s = max(1, g["record"]) if daily else g["tower"] + 1
        variant = datetime.date.fromisoformat(today()).toordinal() if daily else 0
        team = e.activity_team(g, 1 if daily else 3)
        if not daily:
            variant = (s * 31 + g["seed"]) % 3
            team = tuple(
                u._replace(atk=round(u.atk * 1.2))
                if variant == 0
                else u._replace(speed=u.speed * 0.85)
                if variant == 1
                else u._replace(haste=u.haste - 20)
                for u in team
            )
        a = arena.fight(team, s, True, variant)
        if not a["win"]:
            return f"Thua • {a['reason']} • boss còn {sum(a['frames'][-1].mobs)} HP"
        if daily:
            g["daily"] = today()
        else:
            g["tower"] += 1
        g["dust"] += 25 if daily else 3
        bonus = daily or s % 5 == 0
        if bonus:
            e.chest(g, min(s, 100), 3, boss=True)
        return f"Thắng {a['duration']:.1f}s • +{25 if daily else 3} bụi" + (
            " và 1 rương Cổ" if bonus else ""
        )
    return ""


def panel(g, m, j, h, height, width=80):
    title, opts, desc = rows(g, m, h)
    if m == "confirm" and height < 8:
        return [" Cần 8 dòng để xem đầy đủ. Esc hủy."]
    if m == "m" and height >= 17 and width >= 64:
        size = (len(opts) + 1) // 2
        col = min(36, (width - 4) // 2)

        def label(k):
            if k >= len(opts):
                return ""
            return (" › " if j == k else "   ") + f"{k + 1:02}   " + opts[k]

        return [
            f"  AFK.sh    HOẠT ĐỘNG     LC {e.team_cp(g):,}    {g['dust']} bụi",
            "  " + "─" * (col * 2 - 2),
            *[label(k).ljust(col) + label(k + size) for k in range(size)],
            "",
            "  ↑↓ Chọn   Enter Mở   Esc Trở về",
        ]
    count = min(len(opts), height - 3)
    start = min(max(0, j - count // 2), len(opts) - count)
    lines = [f" {title}   •   LC {e.team_cp(g):,}   {g['dust']} bụi"]
    lines.extend((" › " if n == j else "   ") + opts[n] for n in range(start, start + count))
    lines.extend(" " + r for r in desc[: max(0, height - len(lines) - 2)])
    lines.append(" ↑↓ chọn   Enter   M danh mục   Esc")
    return lines
