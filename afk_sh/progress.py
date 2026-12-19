"""Long-term progression and the activity menu."""

from afk_sh import arena, daily, forge, journey, kits, tactics, talents
from afk_sh import endgame as end
from afk_sh import engine as e
from afk_sh import events as ev

ROUTES = [("Bến sông", 5, 1, 5), ("Đồi hoang", 30, 2, 25), ("Vực sâu", 120, 3, 100)]
MODES = [
    "Kỹ năng",
    "Thú đồng hành",
    "Viễn chinh",
    "Boss ngày",
    "Tháp vô tận",
    "Bộ sưu tập",
    "Đột phá",
]
PAGES = ["skill", "pets", "trip", "daily", "tower", "book", "ascend"]

PAGES += ["tasks", "weekly"]
MODES += ["Nhiệm vụ ngày", "Nhiệm vụ tuần"]
PAGES.append("stage")
MODES.append("Chọn ải")
PAGES += ["album", "loss"]
MODES += ["Sưu tập", "Trận thua"]
PAGES += ["orders", "legacy"]
MODES += ["Chiến thuật", "Cây hồn"]
PAGES.extend(end.PAGES)
MODES.extend(end.PAGES.values())
PAGES.extend(ev.PAGES)
MODES.extend(ev.PAGES.values())
PAGES.append("apex")
MODES.append("Boss ải 100")
PAGES += ["dungeon", "runebag", "reset"]
MODES += ["Hầm ngục", "Rune", "Chơi lại từ đầu"]
RESET_ARMED = [0.0]  # time the delete was armed; a second Enter within 10 s confirms

# The activity menu shows PAGES grouped; MENU is the on-screen order.
GROUPS = [
    (
        "MẠNH LÊN",
        [
            "skill",
            "pets",
            "sets",
            "ascend",
            "runebag",
            "orders",
            "legacy",
            "stars",
        ],
    ),
    ("THỬ THÁCH", ["tower", "dungeon", "ruins", "rush", "mirror", "stage", "loss", "difficulty"]),
    ("HÔM NAY", ["tasks", "weekly", "vault", "daily", "world", "apex", "trip", "quest", "wheel"]),
    ("SỔ TAY & QUÀ", ["album", "codex", "badges", "feats", "report", "wardrobe", "shop", "reset"]),
]
MENU = [k for _, keys in GROUPS for k in keys]


def menu_of(g):
    """Activities that are open now, in menu order (more open with stage records)."""
    from afk_sh import onboard

    return onboard.menu(g, MENU)


def groups_of(g):
    """GROUPS with only the open activities; empty groups are dropped."""
    from afk_sh import onboard

    out = [(name, [k for k in keys if onboard.available(g, k)]) for name, keys in GROUPS]
    return [(name, keys) for name, keys in out if keys]
assert sorted(MENU + ["book", "filter"]) == sorted(PAGES)  # filter opens from Kho (A)

HINTS = {
    "tasks": "Mỗi nhiệm vụ +20 điểm · nhận quà mốc trước nửa đêm",
    "weekly": "Tích lũy cả tuần · làm mới lúc 0 giờ thứ Hai",
    "stars": "10 mảnh cùng tướng tăng 1 sao, cộng 5% ATK và HP",
    "apex": "Mỗi ngày đánh lại boss ải 100 · Hồn Tinh để trùng sinh",
    "dungeon": "Hầm Rune và Đền Huy hiệu · 10 tầng · 10 vé mỗi ngày",
    "reset": "Xóa nhân vật và chơi lại từ đầu",
    "runebag": "Rune đính vào đồ · nâng cấp, tự khảm, phân giải",
    "orders": "Xếp hàng trước, hàng sau và ưu tiên chiêu",
    "legacy": "Dùng điểm hồn (từ trùng sinh) mở nội tại",
    "tower": "Đấu boss từng tầng · 5 tầng nhận 1 rương Cổ",
    "ruins": "Chọn 5 phòng hoặc thám hiểm giữ HP",
    "vault": "Chọn 1 gói rương mỗi ngày theo độ khó",
    "daily": "Thắng 3 tầng, mở rương kỹ năng mỗi ngày",
    "world": "Hạ boss tuần để lấy 2 rương Thiên",
    "album": "Mốc toàn đội và đồ đặc trưng tăng vàng",
    "quest": "Đạt mốc thành tựu để mở thêm tướng",
    "skill": "Học và lắp chiêu cho từng tướng",
    "mirror": "Đấu với bản sao để lấy 40 bụi",
    "rush": "Thắng liên tiếp 5 boss lấy rương Cổ",
    "codex": "100 mạng tăng EXP · 500 mạng tính Album",
    "stage": "Chọn ải kiếm đồ, chìa và đá",
    "loss": "Xem nguyên nhân thua boss chiến dịch",
    "difficulty": "Qua 100 ải để mở độ khó kế tiếp",
    "pets": "Chọn và nâng thú hỗ trợ cả đội",
    "sets": "Lưu đội riêng cho từng hoạt động",
    "filter": "Đặt ngưỡng phân giải đồ yếu",
    "ascend": "Đột phá mỗi 10 cấp · trùng sinh ở Lv200",
    "trip": "Cử tướng dự bị đi tìm tài nguyên",
    "wheel": "Dùng xu quay tướng và trang phục",
    "badges": "Chọn danh hiệu đã mở",
    "feats": "Nhận thưởng cho các mốc dài hạn",
    "report": "Xem hiệu suất AFK trong 30 phút",
    "wardrobe": "Đổi trang phục và nâng sao",
    "shop": "Đổi xu lấy vật phẩm",
}

STAT = {
    "force": "ATK",
    "life": "HP",
    "crit": "chí mạng",
    "bonus": "ST chí mạng",
    "pierce": "xuyên giáp",
    "boss": "ST boss",
    "guard": "giảm ST",
    "evade": "né",
    "regen": "hồi HP",
    "block": "chặn đòn",
    "speed": "tốc đánh",
    "haste": "giảm hồi chiêu",
    "drain": "hút máu",
    "elem": "ST nguyên tố",
    "resist": "kháng",
}


def label(k):
    return MODES[PAGES.index(k)]


def badge(g, k):
    from afk_sh import onboard

    if onboard.fresh(g, k):
        return "✦ "
    if end.claimed(g, k) or k == "daily" and daily.done(g) >= len(daily.TIERS):
        return "✓ "
    if (
        (k == "legacy" and not g["souls"])
        or (k == "trip" and not g["mission"] and all(i in g["team"] for i in g["owned"]))
    ):
        return "× "
    if k == "ruins" and g["dungeon"]:
        return "▶ "
    if k == "legacy" and g["souls"] > sum(g["legacy"]) and min(g["legacy"]) < 4:
        return "● "
    return "● " if ready(g, k) else "  "


def ready(g, k):
    """A dot in the menu when an activity has something waiting."""
    if k in ("tasks", "weekly"):
        return any(ok for _, ok in daily.task_rows(g, k))
    if k in ("vault", "world", "mirror"):
        return not end.claimed(g, k)
    if k == "skill":
        return any(h >= 0 and kits.free(g, h) > 0 for h in g["team"])
    if k == "trip":
        return bool(g["mission"]) and g["mission"][1] <= 0
    if k == "daily":
        return daily.done(g) < len(daily.TIERS)
    if k == "quest":
        q = ev.quest(g)
        return bool(q) and q[2] >= q[3]
    if k == "wheel":
        return g["coins"] > 0
    if k == "feats":
        return any(t not in g["claimed"] and m(g) >= goal for _, m, goal, t in ev.FEATS)
    if k == "stars":
        return any(ev.can_star(g, h) for h in g["owned"])
    if k == "apex":
        from afk_sh import ascend as asc

        return asc.apex_open(g) and not asc.apex_done(g)
    if k == "dungeon":
        from afk_sh import runes

        return runes.tickets_left(g) > 0
    if k == "ascend":
        from afk_sh import ascend as asc

        return any(asc.waiting(g, h) and not asc.missing(g, h) for h in e.owned(g))
    return False


def stages(g):
    return list(range(g["frontier"], 0, -1))


def route_bar(route, seconds):
    total = ROUTES[route][1] * 60
    done = max(0, min(24, int(24 * (total - seconds) / total)))
    return "Trại  " + "━" * done + "◆" + "┄" * (24 - done) + "  " + ROUTES[route][0]


def expedition(g, hero, j, width, height=16):
    from afk_sh import colors as c
    from afk_sh.battle_view import colored, section
    from afk_sh.ui import duration, short

    mission = g["mission"]
    if mission:
        hero, seconds, j, _ = mission
    else:
        seconds = ROUTES[j][1] * 60
    name, minutes, tier, dust = ROUTES[j]
    span = min(80, width - 4)
    tint = (117, 114, 177)[j]
    title = "ĐÃ VỀ TRẠI" if not seconds else "ĐANG ĐI" if mission else "CHỌN TUYẾN"
    heading = colored(("  VIỄN CHINH    ", (c.TITLE, True)), (e.HERO[hero], c.HERO[hero]),
                      (f"   ·   {title}", tint))
    routes = []
    for i, (place, mins, quality, amount) in enumerate(ROUTES):
        text = f"{place:12} {mins:3} phút    {amount:3} bụi    {e.CHEST[quality]:8}  {(1, 3, 8)[i]} mảnh"
        routes.append(colored((" › " if j == i else "   ", c.KEY),
                              (text, (tint, True) if j == i else c.DIM)))
    percent = max(0, min(100, int(100 * (1 - seconds / (minutes * 60)))))
    bar = colored(("  " + route_bar(j, seconds), tint), (f"   {percent:3}%", c.TITLE))
    if mission:
        status = f"Còn {duration(seconds)} tới {name}" if seconds else "Có thể nhận thưởng"
        footer = " Esc về" if seconds else " Enter nhận thưởng  Esc về"
    else:
        status = "Đang ra trận, hãy chọn tướng dự bị" if hero in g["team"] else "Sẵn sàng khởi hành"
        footer = " ←→ Tướng  ↑↓ Lộ trình  Enter Khởi hành  Esc"
    status = "  • " + status
    if not g.get("_classic"):
        import time

        from afk_sh import chibi

        moving = not g.get("_still") and seconds > 0
        step = int(time.monotonic() / 0.12) % 8 if moving else 0
        if hero in (0, 1, 2, 3) and moving:
            step = int(time.monotonic() * 24) % 64
        c.LIVE[0] = moving
        size = min(20, height - 8)
        span = min(128, width - 1, size * 7)
        scene = chibi.trail(hero, e.appearance(g, hero), j, step, span, size, chibi.equipment(g, hero))
        lines = [heading, *scene, *routes, bar, status, footer]
    else:
        lines = [
            heading, "", section("LỘ TRÌNH", span, tint), *routes, "", bar, "",
            section("KHI TRỞ VỀ", span, tint),
            f"  ✦ {dust} bụi   ·   1 rương {e.CHEST[tier]}   ·   {(1, 3, 8)[j]} mảnh {e.HERO[hero]}",
            status, "  • Vẫn tính thời gian khi offline.", "", footer,
        ]
    return [line if isinstance(line, c.Painted) else short(line, width - 1) for line in lines]


def rows(g, m, h):
    if m in ("tasks", "weekly"):
        title = (f"Nhiệm vụ ngày · {daily.points(g)}/{20 * len(daily.TASKS)} điểm" if m == "tasks"
                 else "Nhiệm vụ tuần · từ " + daily.monday(daily.today()))
        return title, [text for text, _ in daily.task_rows(g, m)], [HINTS[m], "Enter nhận từng phần thưởng."]
    if m == "orders":
        return tactics.options(g, h)
    if m == "legacy":
        return tactics.tree(g)
    if m == "loss":
        r = g.get("loss")
        if not r:
            return (
                "Trận thua",
                ["Chưa thua boss nào"],
                ["Báo cáo trận thua boss gần nhất hiện ở đây."],
            )
        opts = []
        for hero, dealt, taken, healed, died in r["heroes"]:
            fate = f"chết lúc {died:.1f}s" if died is not None else "sống sót"
            opts.append(
                f"{e.HERO[hero]:6} gây {dealt:>11,}  nhận {taken:>9,}  hồi {healed:>9,}  {fate}"
            )
        opts.append(f"Đánh lại {r['name']} (ải {r['stage']})")
        return (
            f"Trận thua • {r['name']} ải {r['stage']} • {r['reason']} sau {r['at']}s • "
            f"boss còn {r['left']}% HP",
            opts,
            ["Gợi ý:"] + ["• " + t for t in r["tips"]] + [r["trait"]],
        )
    if m == "album":
        opts = []
        bonus = talents.album_bonus(g)
        for (name, stat, tiers), (have, total) in zip(talents.ALBUMS, talents.album_progress(g)):
            opts.append(f"{name:9} {have:>3}/{total:<3}  +{bonus[stat]}% {STAT[stat]}")
        return "Sưu tập · Album  ↔  Đồ đặc trưng", opts, []
    if m == "stage":
        pin = g.get("pin")
        opts = [("◆ " if not pin else "  ") + f"Tự động • theo ưu tiên {e.PRIORITY[g['priority']]}"]
        for s in stages(g):
            tag = (
                f"{e.boss_trait(s).split(':')[0]:12}"
                + ("boss chưa hạ" if s > g["best"] else "")
                + (f"  ⚷×{e.keys(g, s)} → B đánh {e.boss_name(s)}" if e.keys(g, s) else "")
            )
            here = " ← đang đánh" if s == g["stage"] and not g["boss"] else ""
            odds = e.stone_odds(s)
            tag += "  " + "".join(forge.STONE_ICON[k] for k in range(4) if odds[k])
            opts.append(
                ("◆ " if pin == s else "  ")
                + f"Ải {s:<3} {e.ZONE[(s - 1) // 10 % 10]:11} {tag}{here}"
            )
        return (
            "Chọn ải farm",
            opts,
            [
                "Ải quá khó thì chọn ải thấp hơn để farm. Thua ở ải đã chọn thì đội tự lùi 1 ải.",
                "Enter chọn ải farm • B dùng chìa của ải đang chọn để đánh boss ải đó.",
                "Mỗi ải rơi chìa riêng (0,1%/quái). Thua boss không mất chìa.",
                "Đá: ◆ đổi dòng (mọi ải) ◈ khóa dòng (từ ải 30) ⬙ thăng phẩm (từ ải 50) "
                "✧ tinh luyện (boss ải chẵn chục, boss ngày) • ải cao rơi nhiều hơn",
            ],
        )
    if m in ev.PAGES:
        return ev.rows(g, m, h)
    if m in end.PAGES:
        opts, desc = end.options(g, m, h)
        return end.PAGES[m], opts, desc
    hero = e.HERO[h]
    if m == "m":
        return (
            "AFK.sh · Hoạt động",
            [badge(g, k) + label(k) for k in menu_of(g)],
            ["● có việc cần làm"],
        )
    if m == "skill":
        return skill_rows(g, h)
    if m == "pets":
        opts = []
        for i, n in enumerate(g["pets"]):
            if not n and i in e.PET_WHEEL:
                cost = "✦ chỉ ở Vòng quay"
            elif n >= 10:
                cost = "TIẾN HÓA" if g["pet"] == i else "Chọn"
            elif n and i != g["pet"]:
                cost = "Chọn"
            else:
                cost = f"{(n + 1) * 4} bụi"
            star = "✦" if n >= 10 else " "
            opts.append(
                ("◆ " if i == g["pet"] else "  ")
                + f"{star}{e.pet_name(g, i):12} Lv{n:<2} +{e.pet_gain(g, i):>2}% {e.PET_NAME[i]:11} {cost}"
            )
        at = min(ev.CURSOR.get("j", 0), len(e.PETS) - 1)
        look = e.pet_look(g, at)
        nxt = (
            "đã tiến hóa ✦ bonus ×1,5"
            if g["pets"][at] >= 10
            else f"Lv10 tiến hóa thành {e.EVOLVED[at]}"
        )
        return (
            "Thú đồng hành",
            opts,
            [
                f"      {look[0]}",
                f"      {look[1]}      {e.pet_name(g, at)} • {nxt}",
                "Sưu tầm là có chỉ số; thú đồng hành (◆) cộng ×1,5 và theo đội ra trận.",
                "Mèo vàng +vàng, Cú tuyết +EXP, Sóc kho báu +rương • Enter nhận / chọn / nâng.",
            ],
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
                [route_bar(route, seconds), "Tướng trở về khi nhận thưởng."],
            )
        return (
            "Viễn chinh • " + hero,
            [f"{icon}  {name:10}  {mins:3} phút  ✦ {d} bụi · 1 {e.CHEST[t]}"
             for icon, (name, mins, t, d) in zip(("≈", "▲", "◈"), ROUTES)],
            [
                "← → chọn tướng dự bị. Tính cả thời gian offline.",
                "Đang ra trận • hãy chọn tướng khác" if h in g["team"] else "Sẵn sàng khởi hành",
            ],
        )
    if m == "daily":
        title, options, notes = daily.rows(g, min(2, daily.done(g)))
        return title, options, [end.party_info(g, 1), *notes]
    if m == "tower":
        end.tower_season(g)
        floor = g["tower"] + 1
        variant = (floor * 31 + g["seed"]) % 3
        sweep = end.tower_sweep(g)
        from afk_sh import ascend

        mark = ascend.MARKS[end.THEME_MARK.get(end.tower_rule(floor)[1], 0)]
        return (
            f"Tháp · Tầng {floor} · {e.boss_name(floor)} · sức mạnh ải {end.tower_stage(floor)}",
            ["Cân bằng", "Phòng thủ · +25% HP, −10% ATK", "Đột kích · +20% ATK, −20% HP"]
            + [f"Tập tầng {floor - 1} · không thưởng" if floor > 1 else "Tập · chưa qua tầng nào"]
            + ([f"Quét nhanh tới tầng {sweep} · nhận thưởng, không đánh"] if sweep > g["tower"] else []),
            [
                end.MODS[variant],
                e.boss_trait(floor),
                f"Thưởng: +3 bụi · mỗi 5 tầng rương Cổ và 1 Tinh chất {mark} · mỗi 10 tầng 5 mảnh vạn năng"
                " · mỗi 25 tầng 1 Huy hiệu",
                f"Tầng N mạnh như ải N×{end.TOWER_POWER:g}. Tầng ≤ {sweep} quét nhanh được. Thua giữ tầng.",
                f"Mùa còn {end.season_left(g)} ngày · hết mùa về tầng 0, thưởng 10 bụi/tầng"
                " và 1 mảnh vạn năng/5 tầng.",
                end.party_info(g, 3),
                "Chọn chiến thuật trước trận · Đội AFK không đổi.",
            ],
        )
    if m == "book":
        n = len(g["book"])
        return (
            f"Đồ đặc trưng {n}/{len(e.HERO) * 3} · +{2 * (n // 3)}% vàng",
            [
                f"{name:6}  "
                + "  ".join(
                    ("◆" if i * 3 + k in g["book"] else "·") + e.NAMES[k][i] for k in range(3)
                )
                for i, name in enumerate(e.HERO)
            ],
            [],
        )
    if m == "ascend":
        return ascend_rows(g)
    if m == "reset":
        import time as clock

        armed = clock.monotonic() - RESET_ARMED[0] < 10
        return (
            "Chơi lại từ đầu",
            ["Hủy, quay lại", "⚠ Bấm Enter lần nữa để XÓA" if armed else "Xóa nhân vật và chơi lại"],
            [
                "Xóa toàn bộ tướng, cấp, đồ, rương, Huy hiệu, Tinh chất, Rune, vàng, bụi và tiến độ ải.",
                "Bắt đầu lại với Bram và Iris ở ải 1, có hướng dẫn từng bước.",
                "Trước khi xóa, game lưu 1 bản sao party-before-reset-….json trong thư mục save.",
                "Muốn xóa cả bản sao: thoát game rồi chạy  afk reset --yes --purge",
            ],
        )
    if m == "dungeon":
        return dungeon_rows(g)
    if m == "runebag":
        return rune_rows(g)
    if m == "apex":
        from afk_sh import ascend as asc

        if not asc.apex_open(g):
            return "Boss ải 100", ["Chưa mở"], ["Phá ải 100 Normal để mở. Boss rơi Hồn Tinh dùng để trùng sinh."]
        opts = [
            f"{e.DIFFICULTY[d]} · ải 100 · Hồn Tinh ★{d + 1}" for d in range(min(4, g["unlocked"]))
        ]
        return (
            "Boss ải 100" + (" · đã đánh hôm nay" if asc.apex_done(g) else ""),
            opts,
            [
                "Mỗi ngày một lần, chọn độ khó đã phá. Thua được đánh lại.",
                "Thưởng: 1–2 Hồn Tinh và 1 Huy hiệu Bạch kim cùng sao. Boss tuần thêm 3 Hồn Tinh.",
                end.party_info(g, 1),
            ],
        )
    raise ValueError(m)


def stock(g, t):
    return sum(n for k, n in g["chests"].items() if int(k.split(":")[1]) == t)


def star_desc(g, j):
    if j < len(e.owned(g)):
        return ev.star_details(g, e.owned(g)[j])
    return [
        f"Đổi {ev.OMNI_DUST} bụi lấy 1 mảnh vạn năng · tối đa {ev.OMNI_DAILY} lần mỗi ngày.",
        f"Đang có {g['dust']} bụi · {g['omni']} mảnh vạn năng.",
        "Mảnh vạn năng chỉ dùng cho đột phá. Tăng sao cần mảnh riêng.",
    ]


def dungeon_cursor(g):
    from afk_sh import runes

    return min(g["dungeon_best"][g["dungeon_tab"]], runes.FLOORS - 1)


def next_floor(g, mode, choice, won):
    from afk_sh import runes

    if won and mode == "tower" and choice in (0, 1, 2):
        return g["tower"] + 1
    if won and mode == "dungeon" and runes.tickets_left(g):
        best = g["dungeon_best"][g["dungeon_tab"]]
        if best == choice + 1 and best < runes.FLOORS:
            return best + 1
    return 0


def dungeon_rows(g):
    from afk_sh import runes

    tab = g["dungeon_tab"]
    best = g["dungeon_best"][tab]
    opts = []
    for f in range(1, runes.FLOORS + 1):
        state = "✓ Enter quét" if f <= best else "← đánh" if f == best + 1 else "khóa"
        opts.append(f"Tầng {f:2} · sức mạnh ải {runes.floor_stage(g, f):3}   {state}")
    j = min(ev.CURSOR.get("j", 0), runes.FLOORS - 1)
    f = j + 1
    if tab == 0:
        top = min(6, 1 + f // 2)
        drop = [
            f"Mỗi lượt {30 + 3 * f}% rơi 1 rune, bậc tới ★{top}"
            + (" (★6 rất hiếm)" if top == 6 else ""),
            "Từ tầng 6 có thể rơi Ngộ Đạo: +1–3 cấp chiêu, vượt giới hạn."
            if f >= 6
            else "Ngộ Đạo (rune kỹ năng) rơi từ tầng 6.",
        ]
    else:
        from afk_sh import ascend as asc

        tier = min(3, (f - 1) // 3)
        drop = [
            f"Mỗi lượt 1–2 {asc.seal_name(tier, asc.star_now(g))}"
            f" · {25 + 4 * f}% thêm 1 Tinh chất ngẫu nhiên",
            "Tầng 1–3 Đồng · 4–6 Bạc · 7–9 Vàng · 10 Bạch kim",
        ]
    from afk_sh import foes

    foe = foes.FOES[foes.DUNGEON[tab]]
    drop.insert(0, f"Boss: {foe['name']} · {foe['title']}")
    return (
        f"{runes.DUNGEONS[tab]} · Đã qua {best}/{runes.FLOORS} tầng  ·  ←→ đổi hầm  ·  vé {runes.tickets_left(g)}/{runes.TICKETS}",
        opts,
        [
            *drop,
            "Lần đầu phải thắng tầng. Tầng đã qua được quét nhanh. Thua không mất vé.",
            end.party_info(g, 1),
        ],
    )


def rune_rows(g):
    from afk_sh import runes

    bag = g["rune_bag"]
    bag.sort(key=runes.score, reverse=True)
    opts = ["Tự khảm rune vào lỗ trống của đội", "Phân giải rune ★1–★2 ra bụi"]
    opts += [runes.name(r) for r in bag] or ["Túi rune trống · đánh Hầm Rune"]
    j = min(ev.CURSOR.get("j", 0), len(opts) - 1)
    desc = [f"{len(bag)} rune trong túi · khảm và tháo từng lỗ ở U (Rèn) của món đồ."]
    if j >= 2 and bag:
        r = bag[j - 2]
        gold, dust = runes.upgrade_cost(r)
        desc.append(
            f"Enter cường hóa +{r['level']} → +{r['level'] + 1}: {gold:,} vàng, {dust} bụi"
            if r["level"] < runes.MAX_LEVEL
            else "Đã +10"
        )
        desc.append("Mỗi cấp +8% chỉ số chính · +3/+6/+9 một dòng phụ tăng 50%.")
    desc += [
        "Lỗ theo phẩm: Thường 0 · Tốt 1 · Hiếm 1 · Sử thi 2 · Huyền thoại 3 · Thần thoại 4.",
        f"Bộ {runes.SET_SIZE} rune cùng loại trên 1 tướng: thêm chỉ số của loại đó.",
    ]
    return "Rune", opts, desc


def ascend_rows(g):
    from afk_sh import ascend as asc

    heroes = e.owned(g)
    opts = []
    for h in heroes:
        c = asc.cost(g, h)
        lack = asc.missing(g, h)
        kind = "Trùng sinh" if c["kind"] == "rebirth" else f"Lv{c['level']}"
        state = (
            "● sẵn sàng"
            if not lack
            else f"lên Lv{c['level']}"
            if g["level"][h] < c["level"]
            else f"thiếu {len(lack)} thứ"
        )
        reborn = f"TS{g['reborn'][h]}" if g["reborn"][h] else "   "
        opts.append(f"{e.HERO[h]:6} Lv{g['level'][h]:>3}  {reborn}  → {kind:11} {state}")
    j = min(ev.CURSOR.get("j", 0), len(heroes) - 1)
    return "Đột phá & Trùng sinh", opts, ascend_detail(g, heroes[j])


def unlocks_between(g, h, low, high):
    """What levels low+1 … high open for a hero, as short phrases."""
    out = []
    for sid in kits.ids(h):
        sk = kits.skill(h, sid)
        if low < sk["unlock"] <= high:
            kind = "chiêu" if sid[0] == "a" else "nội tại"
            out.append(f"Lv{sk['unlock']}: {kind} {sk['name']}")
    for level, text in ((60, "ô nội tại thứ 4"), (100, "ô chủ động thứ 3"), (150, "ô nội tại thứ 5")):
        if low < level <= high:
            out.append(f"Lv{level}: {text}")
    out.append(f"kỹ năng tối đa tới Lv{min(20 + 5 * g['reborn'][h], high // 5)}")
    return out


def ascend_page(g, j, width, height):
    """Breakthroughs in two columns: heroes on the left, the next milestone on the right."""
    from afk_sh import ascend as asc
    from afk_sh import colors as c
    from afk_sh.battle_view import colored
    from afk_sh.ui import short

    heroes = e.owned(g)
    j = min(j, len(heroes) - 1)
    h = heroes[j]
    left = 31
    rows = []
    for n, x in enumerate(heroes):
        gate = asc.gate(g, x)
        lack = asc.missing(g, x)
        level = g["level"][x]
        span = 10
        prev = gate - 10
        fill = max(0, min(span, round((level - prev) / 10 * span)))
        mark = "●" if not lack else "·"
        tint = c.GOOD if not lack else 221 if asc.waiting(g, x) else c.DIM
        rows.append(
            colored(
                (" › " if n == j else "   ", (231, True)),
                (f"{e.HERO[x]:6}", (c.HERO[x], True)),
                (f" Lv{level:>3} ", None),
                ("━" * fill + "·" * (span - fill), tint),
                (f" {gate:<3}{mark}", tint),
            )
        )
    c_ = asc.cost(g, h)
    d, need = c_["stage"]
    tier, star, count = c_["seal"]
    k = asc.element(h)
    ok_c, bad_c = (c.GOOD, True), (c.BAD, True)

    ready = asc.waiting(g, h)
    if not ready:
        bad_c = c.DIM

    def need_row(done, label, want, have, where=""):
        return colored(
            ("  ✓  " if done else "  ✗  " if ready else "  ·  ", ok_c if done else bad_c),
            (f"{label:<14}", (231, True) if not done else 252),
            (f"{want:>12}", None),
            (f"   có {have:<16}", ok_c if done else bad_c),
            (where, c.DIM),
        )

    if c_["kind"] == "rebirth":
        head = f"{e.HERO[h].upper()} · TRÙNG SINH {g['reborn'][h] + 1}"
    else:
        head = f"{e.HERO[h].upper()} · ĐỘT PHÁ Lv{c_['level']}" + ("  · mốc lớn" if asc.big(c_["level"]) else "")
    if c_["level"] == 200:
        head += " · HÓA THẦN"
    if not ready:
        head = head.replace(" · ", " · MỐC TIẾP THEO  ", 1)
    right = [colored((head, (c.TITLE, True))), colored(("─" * (width - left - 6), c.DIM))]
    if not ready:
        right.append(colored((level_progress(g, h), ok_c if g["breaks"][h] else c.KEY)))
    right.append(colored(("CẦN" if ready else "CHUẨN BỊ", (c.KEY, True))))
    if ready:
        right.append(need_row(True, "Cấp", f"Lv{c_['level']}", f"Lv{g['level'][h]}"))
    else:
        right.append(colored((f"  →  Cấp hiện tại Lv{g['level'][h]} · còn {c_['level'] - g['level'][h]} cấp", c.KEY)))
    right.append(
        need_row(
            asc.cleared(g, d) >= need,
            "Qua ải",
            f"{need} {e.DIFFICULTY[d]}",
            f"ải {asc.cleared(g, d)}",
        )
    )
    right.append(need_row(g["gold"] >= c_["gold"], "Vàng", f"{c_['gold']:,}", f"{g['gold']:,}", "đánh ải, treo máy"))
    have = g["seals"].get(f"{tier}:{star}", 0)
    right.append(
        need_row(
            have >= count,
            f"Huy hiệu {asc.SEALS[tier]} ★{star}",
            str(count),
            str(have),
            f"ải {tier * 30 + 1}–{min(100, tier * 30 + 30)} · Đền Huy hiệu",
        )
    )
    if c_["mark"]:
        right.append(
            need_row(
                g["marks"][k] >= c_["mark"],
                f"Tinh chất {asc.MARKS[k]}",
                str(c_["mark"]),
                str(g["marks"][k]),
                "Boss ngày · Tháp · Đền Huy hiệu",
            )
        )
    if c_["shards"]:
        right.append(
            need_row(
                asc.shards_of(g, h) >= c_["shards"],
                "Mảnh",
                str(c_["shards"]),
                f"{asc.shards_of(g, h)} khả dụng",
                "Viễn chinh · Boss ngày",
            )
        )
    if c_["gems"]:
        gems = g["soul_gems"].get(str(c_["star"]), 0)
        right.append(need_row(gems >= c_["gems"], f"Hồn Tinh ★{c_['star']}", str(c_["gems"]), str(gems), "Boss ải 100"))
    right.append("")
    right.append(colored(("NHẬN", (c.KEY, True))))
    if c_["kind"] == "rebirth":
        gain = ["+20% chỉ số gốc", "kỹ năng tối đa +5", "nhánh Thức tỉnh", "hồn cho Cây hồn"]
    else:
        gain = ["+10% ATK và HP, +3 điểm kỹ năng" if asc.big(c_["level"]) else "+5% ATK và HP, +1 điểm kỹ năng"]
        gain += unlocks_between(g, h, c_["level"], c_["level"] + 10)
    for text in gain:
        right.append(colored(("  ▸ ", (c.GOOD, True)), (text, 252)))
    right.append("")
    if ready:
        cap = asc.hold_cap(g, h)
        share = g["held"][h] / cap if cap else 0
        right.append(
            colored(
                ("EXP CHỜ  ", (c.KEY, True)),
                ("━" * round(share * 20) + "·" * (20 - round(share * 20)), 117),
                (f"  {share:.0%} · tối đa +1 cấp, dư vào EXP chung", c.DIM),
            )
        )
    seals, marks, gems = asc.stock(g)
    right.append(colored(("NGUYÊN LIỆU  ", (c.KEY, True)), (" · ".join(seals + marks + gems) or "chưa có", 252)))
    lines = [f" {asc.omni_label(g)}    Đột phá & Trùng sinh   ·   {g['gold']:,} vàng"]
    body = max(len(rows) + 1, len(right))
    for y in range(min(body, height - 2)):
        lt = rows[y] if y < len(rows) else ""
        rt = right[y] if y < len(right) else ""
        pad = " " * (left - len(lt))
        sep = " │ "
        text = str(lt) + pad + sep + short(str(rt), width - left - 5)
        tints = (list(lt.colors) if hasattr(lt, "colors") else [None] * len(lt)) + [None] * len(pad)
        tints += [c.DIM] * 3
        tints += list(rt.colors)[: len(text) - len(tints)] if hasattr(rt, "colors") else []
        lines.append(c.Painted(text, tints + [None] * (len(text) - len(tints))))
    action = "Trùng sinh" if c_["kind"] == "rebirth" else "Đột phá"
    hint = "Enter " + action if ready else f"Đạt Lv{c_['level']} để {action.lower()}"
    footer = f" ↑↓ Tướng   {hint}   Esc"
    return lines[: height - 1] + [footer]


def level_progress(g, h):
    prior = 10 * g["breaks"][h]
    prefix = f"✓ Đã qua mốc Lv{prior} · " if prior else ""
    return f"{prefix}EXP lên Lv{g['level'][h] + 1}  {g['personal'][h] / 10:,g}/{e.xp_limit(g['level'][h]) // 10:,}"


def ascend_detail(g, h):
    from afk_sh import ascend as asc

    c = asc.cost(g, h)
    d, need = c["stage"]
    tier, star, n = c["seal"]
    k = asc.element(h)
    def ok(v):
        return "✓" if v else "✗" if asc.waiting(g, h) else "·"

    have_seal = g["seals"].get(f"{tier}:{star}", 0)
    if c["kind"] == "rebirth":
        head = (
            f"TRÙNG SINH {g['reborn'][h] + 1} · giới hạn Lv{c['level']} → "
            f"{'∞' if g['reborn'][h] + 1 >= asc.REBIRTHS else c['level'] + 100}"
        )
        if c["level"] == 200:
            head += " · HÓA THẦN"
        gain = "+20% chỉ số gốc · kỹ năng tối đa +5 · mở nhánh Thức tỉnh · hồn cho Cây hồn"
    else:
        head = f"MỐC Lv{c['level']}" + (" · mốc lớn" if asc.big(c["level"]) else "")
        gain = (
            "+10% ATK và HP · +3 điểm kỹ năng"
            if asc.big(c["level"])
            else "+5% ATK và HP · +1 điểm kỹ năng"
        )
    out = [
        head if asc.waiting(g, h) else "Tiếp theo · " + head,
        (f"✓ Đạt Lv{c['level']}" if asc.waiting(g, h) else level_progress(g, h))
        + (f"   ·   EXP chờ {g['held'][h] / max(1, asc.hold_cap(g, h)):.0%} · tối đa +1 cấp, dư vào EXP chung" if g["held"][h] else ""),
        f"{ok(asc.cleared(g, d) >= need)} Qua ải {need} {e.DIFFICULTY[d]}"
        f"   ·   {ok(g['gold'] >= c['gold'])} {c['gold']:,} vàng",
        f"{ok(have_seal >= n)} {n} {asc.seal_name(tier, star)} (có {have_seal})"
        f" · rơi ở ải {tier * 30 + 1}–{min(100, tier * 30 + 30)} {e.DIFFICULTY[star - 1] if star <= 5 else ''}",
    ]
    if c["mark"]:
        out.append(
            f"{ok(g['marks'][k] >= c['mark'])} {c['mark']} Tinh chất {asc.MARKS[k]} (có {g['marks'][k]})"
            " · Boss ngày, Tháp"
        )
    if c["shards"]:
        have = asc.shards_of(g, h)
        out.append(
            f"{ok(have >= c['shards'])} {c['shards']} mảnh (có thể dùng {have}, riêng {g['shards'][h]})"
        )
    if c["gems"]:
        gems = g["soul_gems"].get(str(c["star"]), 0)
        out.append(
            f"{ok(gems >= c['gems'])} {c['gems']} Hồn Tinh ★{c['star']} (có {gems}) · Boss ải 100"
        )
    out.append("Thưởng: " + gain)
    seals, marks, gems = asc.stock(g)
    out.append("Nguyên liệu: " + (" · ".join(seals + marks + gems) or "chưa có"))
    return out


def act(g, m, j, h, battles=None):
    if m in ("tasks", "weekly"):
        return daily.claim_task(g, j, m)
    if m == "ascend":
        from afk_sh import ascend as asc

        return asc.advance(g, e.owned(g)[min(j, len(e.owned(g)) - 1)])
    if m == "apex":
        from afk_sh import ascend as asc

        return asc.apex(g, j, battles)
    if m == "dungeon":
        from afk_sh import runes

        return runes.run(g, g["dungeon_tab"], j + 1, battles)
    if m == "reset":
        import time as clock

        if j == 0:
            RESET_ARMED[0] = 0.0
            return "Đã hủy"
        if clock.monotonic() - RESET_ARMED[0] < 10:
            RESET_ARMED[0] = 0.0
            return e.reset_save(g)
        RESET_ARMED[0] = clock.monotonic()
        return "⚠ Bấm Enter lần nữa trong 10 giây để xóa vĩnh viễn"
    if m == "runebag":
        from afk_sh import runes

        if j == 0:
            return runes.auto(g)
        if j == 1:
            return runes.salvage_low(g)
        bag = g["rune_bag"]
        if j - 2 >= len(bag):
            return "Túi rune trống"
        return runes.name(bag[j - 2]) + " · " + runes.enhance(g, bag[j - 2])
    if m in PLAY:
        return play(g, m, j, h, battles)
    if m == "album":
        return ""
    if m in ev.PAGES:
        return ev.act(g, m, j, h)
    if m in end.PAGES:
        return end.act(g, m, j, h, battles)
    if m == "skill":
        msg = skill_act(g, h, j)
        e.changed(g)
        return msg
    if m == "daily":
        n = daily.done(g)
        if j != n:
            return "Đã nhận tầng này" if j < n else f"Hãy hạ tầng {n + 1} trước"
        msg, _prizes = daily.fight(g, battles)
        return msg
    return ""


# Pages of act that write the save and run in afk-core (core/src/actions/endgame.rs).
PLAY = ("pets", "trip", "stage", "loss", "orders", "legacy", "tower")


def play(g, m, j, h, battles=None):
    if e.arena.BACKEND == "python":
        return reference_play(g, m, j, h, battles)
    from afk_sh import native

    return native.dispatch(
        "play", reference_play, g, m, j, h, battles, wire=(m, j, h), battles=battles
    )


def reference_play(g, m, j, h, battles=None):
    if m in ("orders", "legacy"):
        msg = tactics.change(g, h, j) if m == "orders" else tactics.invest(g, j)
        e.changed(g)
        return msg
    if m == "loss":
        r = g.get("loss")
        if r and j == len(r["heroes"]):
            return e.challenge(g, r["stage"])
        return ""
    if m == "stage":
        g["pin"] = None if j == 0 else stages(g)[j - 1]
        if not g["boss"]:
            e.reset(g)
        return "Farm tự động" if j == 0 else f"Farm ải {g['pin']} • tự lùi nếu thua"
    if m == "pets":
        n = g["pets"][j]
        if not n and j in e.PET_WHEEL:
            return e.PETS[j] + " chỉ có ở Vòng quay sự kiện"
        from afk_sh import onboard

        if not onboard.available(g, "pets") and (not n or g["pet"] == j):
            return "Qua ải 10 để nhận và nâng thú"
        if not n or g["pet"] == j:
            if n >= 10:
                return f"{e.pet_name(g, j)} đã tiến hóa tối đa"
            if g["dust"] < (n + 1) * 4:
                return "Chưa đủ bụi"
            g["dust"] -= (n + 1) * 4
            g["pets"][j] += 1
        g["pet"] = j
        e.changed(g)
        return f"{e.pet_name(g, j)} Lv{g['pets'][j]} · đồng hành từ trận sau"
    if m == "trip":
        if g["mission"]:
            who, seconds, route, s = g["mission"]
            if seconds > 0:
                return "Đang viễn chinh"
            _, _, tier, dust = ROUTES[route]
            g["dust"] += dust
            e.chest(g, s, tier)
            daily.record_task(g, "trips", 1)
            g["mission"] = None
            shards = (1, 3, 8)[route]
            ev.add_shards(g, who, shards)
            return f"+{dust} bụi, 1 rương {e.CHEST[tier]} và {shards} mảnh {e.HERO[who]}"
        if h in g["team"]:
            return "Chọn tướng dự bị bằng ← →"
        g["mission"] = [h, ROUTES[j][1] * 60, j, e.item_level(g, g["frontier"])]
        return "Đã cử " + e.HERO[h]
    if m == "tower" and j == 4:
        top = end.tower_sweep(g)
        if top <= g["tower"]:
            return "Chưa có tầng để quét"
        start = g["tower"] + 1
        for floor in range(start, top + 1):
            end.tower_reward(g, floor)
        g["tower"] = top
        return f"Quét tầng {start}–{top} · nhận thưởng từng tầng"
    if m == "tower":
        practice = j == 3
        if practice and not g["tower"]:
            return "Chưa qua tầng nào"
        s = g["tower"] if practice else g["tower"] + 1
        variant = (s * 31 + g["seed"]) % 3
        team = e.activity_team(g, 3)
        team = tuple(
            u._replace(atk=round(u.atk * 1.2))
            if variant == 0
            else u._replace(speed=u.speed * 0.85)
            if variant == 1
            else u._replace(haste=u.haste - 20)
            for u in team
        )
        if j in (1, 2):
            hp, atk = (1.25, 0.9) if j == 1 else (0.8, 1.2)
            team = tuple(
                u._replace(hp=max(1, round(u.hp * hp)), atk=max(1, round(u.atk * atk)))
                if not e.is_blank(u)
                else u
                for u in team
            )
        a = arena.fight(
            team, end.tower_stage(s), True, variant, tower=s, rule=end.tower_rule(s)[1]
        )
        if battles is not None:
            battles.append((f"{'Tập' if practice else 'Tháp'} · Tầng {s}", s, True, a))
        if practice:
            return "Đấu tập · không thưởng"
        if not a["win"]:
            return f"Thua • {a['reason']} • boss còn {sum(a['frames'][-1].mobs)} HP"
        g["tower"] += 1
        return f"Qua tầng {s} · " + " · ".join(end.tower_reward(g, s))
    return ""


STORIES = [
    "Sói chạy khỏi màn sương. Dấu chân chúng cùng dẫn về một vết nứt.",
    "Dưới lớp vỏ bọ đá là tro ấm. Một khu rừng vẫn cháy ở bên kia khe.",
    "Những thân cây đen rỉ ra ánh sao. Dòng sáng chảy xuống hồ.",
    "Bóng tháp in trong hồ, nhưng bờ bên kia chỉ có đá.",
    "Khi đàn dơi im tiếng, tiếng chuông chìm dưới biển vọng lên.",
    "Trên đảo, chiếc chuông phủ băng rung theo nhịp chân gấu.",
    "Một chiếc lông ưng còn ấm nằm trong băng. Gió thổi ngược lên trời.",
    "Đàn ưng mang những mảnh gương về thành. Mỗi mảnh phản chiếu một mặt trời.",
    "Các kỵ sĩ giữ gương hướng về phía đông. Một bóng rồng che khuất ánh sáng.",
    "Rồng cuộn mình quanh mặt trời. Phía sau đôi cánh là Đồi Sương lúc bình minh.",
]


BATTLES = {"vault", "world", "mirror", "rush", "tower", "ruins", "daily"}


def missing(g):
    return [
        (slot, r)
        for r in range(len(e.RARITY))
        for slot in range(len(e.SLOT))
        if slot * 10 + r not in g["album"]
    ]


def destination(g, m, j, hero):
    """Navigate to a source without spending resources."""
    if m == "book":
        if j not in g["owned"]:
            return ("wheel" if j in ev.RARE else "quest", 0, hero)
        slot = next((k for k in range(3) if 3 * j + k not in g["book"]), None)
        return ("i", 0, j) if slot is not None else None
    if j == 0:
        gaps = missing(g)
        if not gaps:
            return None
        return ("i", 0, hero)
    if j == 1:
        idx = next((i for i in range(len(e.MONSTER)) if g["codex"].get(str(i), 0) < 500), 0)
        return ("codex", idx, hero)
    return (["stage", "pets", "wardrobe"][j - 2], 0, hero)


def collection_info(g, m, j, hero):
    target = destination(g, m, j, hero)
    action = ("Enter " + ("Kho" if target[0] == "i" else label(target[0]))) if target else "Đã đủ"
    if m == "book":
        need = 3 - len(g["book"]) % 3
        gap = next((k for k in range(3) if j * 3 + k not in g["book"]), None)
        desc = [
            "Đủ bộ " + e.HERO[j]
            if gap is None
            else "Thiếu " + e.NAMES[gap][j] + " · " + e.SLOT[gap],
            "◆ đã có   ·   Không cần mặc, phân giải vẫn giữ thưởng.",
        ]
        if len(g["book"]) < len(e.HERO) * 3:
            desc[0] += f" · Còn {need} món +2% vàng"
        if j not in g["owned"]:
            desc.insert(
                1,
                "Tướng hiếm từ Vòng quay"
                if j in ev.RARE
                else "Mở qua Thành tựu · "
                + next((q[3] for q in ev.QUESTS if q[0] == e.HERO[j]), ""),
            )
        elif gap is not None:
            desc.append("Rơi từ rương khi đi ải · Enter mở Kho.")
    else:
        have, total = talents.album_progress(g)[j]
        name, stat, tiers = talents.ALBUMS[j]
        desc = [
            next(
                (
                    f"Còn {goal - have} để đạt {goal}/{total} → +{value}% {STAT[stat]}"
                    for goal, value in zip(((total + 3) // 4, (total + 1) // 2, total), tiers)
                    if goal > have
                ),
                "Đã đủ · Mốc tối đa",
            )
        ]
        if j == 0:
            gaps = missing(g)
            if gaps:
                slot, r = gaps[0]
                desc.append(
                    f"Thiếu {e.SLOT[slot]} {e.RARITY[r]} · "
                    + (
                        "Ghép hoặc thăng phẩm"
                        if r == 5
                        else "Rương Cổ, Thiên và boss"
                        if r >= 3
                        else "Mở rương trong Kho"
                    )
                )
            desc.insert(1, "G chọn ô và phẩm trong bảng sưu tập")
            desc.append("Mỗi ô × phẩm tính một lần, gồm cả thăng phẩm.")
        else:
            desc.append(
                [
                    "",
                    "Hạ 500 con mỗi loài. Mốc 100 tăng EXP.",
                    "Tính theo kỷ lục ải chiến dịch.",
                    "Thu thập từng loài thú.",
                    "Sở hữu trang phục khác nhau.",
                ][j]
            )
        desc.append("Tự cộng toàn đội · 25/50/100% → " + " / ".join(f"+{t}%" for t in tiers))
    if m == "album":
        desc.insert(0, "Album tự tăng chỉ số cả đội. Mỗi nhóm chỉ tính mốc cao nhất.")
        desc.append(f"→ Đồ đặc trưng đang cộng {2 * (len(g['book']) // 3)}% vàng chiến dịch.")
    else:
        desc.insert(0, "Mỗi 3 món khác nhau tăng 2% vàng chiến dịch. Không cần cùng tướng.")
    return desc, f" ←→ đổi tab  {action}  Esc"


def guide(g, m, h, j, width, height, data):
    from textwrap import wrap

    from afk_sh.ui import short

    title, opts, desc = data
    if m == "stars":
        desc = star_desc(g, j)
    if m == "daily":
        desc = [desc[0], *daily.details(j, g)]
    if m in ("album", "book"):
        desc, _ = collection_info(g, m, j, h)
    lead = HINTS.get(m, "Mỗi 3 món đặc trưng tăng 2% vàng")
    if m == "ruins" and g["dungeon"] and "node" in g["dungeon"]:
        lead = "Giữ HP qua các phòng. Đổi đồng ở thương nhân hoặc để dành hồi sinh."
    lines = [lead, *desc]
    body = [part for line in lines for part in wrap(line, width - 3)]
    return [
        short(" ? " + title, width - 1),
        *[" " + x for x in body[: height - 2]],
        " Esc đóng · D đọc tiếp ở trang chính",
    ]


def panel(g, m, j, h, height, width=80, page=0, data=None):
    ev.CURSOR["j"] = j
    title, opts, desc = data or rows(g, m, h)
    if m == "stars":
        desc = star_desc(g, j)
    if m == "daily":
        desc = [desc[0], *daily.details(j, g)]
    desc = desc.copy()
    if m == "confirm" and height < 8:
        return [" Cần 8 dòng để xem đầy đủ. Esc hủy."]
    if m == "m":
        shown = menu_of(g)
        key = shown[min(j, len(shown) - 1)]
        hint = " " + HINTS[key]
        from afk_sh import onboard

        if onboard.fresh(g, key):
            hint = " ✦ MỚI · " + onboard.TIPS.get(key, HINTS[key])
        soon = onboard.next_open(g, MENU)
        if soon and width >= 80:
            hint += f"   ·   Sắp mở: {label(soon[0])} (ải {soon[1]})"
        if badge(g, key) == "✓ ":
            hint = " Đã nhận thưởng kỳ này"
        elif badge(g, key) == "× ":
            hint = {
                "legacy": " Trùng sinh tướng để có hồn",
                "trip": " Cần một tướng dự bị",
            }[key]
        elif key == "ruins" and g["dungeon"]:
            hint = " Tiếp tục lượt đang chơi"
    from afk_sh.ui import short

    if m == "m" and height >= 14 and width >= 80:
        groups = groups_of(g)
        col = min(26, (width - 4) // len(groups))
        tall = max(len(keys) for _, keys in groups)
        head = "".join(("   " + name).ljust(col) for name, _ in groups)
        lines = [
            f"  HOẠT ĐỘNG     LC {e.team_cp(g):,}    {g['dust']} bụi",
            "  " + "─" * (col * len(groups) - 2),
            head,
        ]
        for r in range(tall):
            cells = []
            for c, (_, keys) in enumerate(groups):
                k = shown.index(keys[r]) if r < len(keys) else -1
                text = "" if k < 0 else (" › " if j == k else "   ") + opts[k]
                cells.append(text.ljust(col))
            lines.append("".join(cells).rstrip())
        if height < len(lines) + 2:
            lines.pop(1)
        return lines + [
            short(hint, width - 1),
            " ↑↓ Chọn  ←→ Nhóm  Enter Mở  ● có việc  ✦ mới  ✓ xong  × khóa  ? giúp  Esc",
        ]
    if m == "m":
        # Narrow: one list with group headings.
        flat = []
        for name, keys in groups_of(g):
            flat.append((None, name))
            flat += [(shown.index(k), opts[shown.index(k)]) for k in keys]
        at = next(n for n, (k, _) in enumerate(flat) if k == j)
        count = max(1, height - 3)
        start = min(max(0, at - count // 2), max(0, len(flat) - count))
        lines = [f" Hoạt động  •  LC {e.team_cp(g):,}"]
        for k, text in flat[start : start + count]:
            lines.append(" " + text if k is None else (" › " if k == j else "   ") + text)
        return lines + [hint[: width - 1], " ↑↓ chọn  ←→ nhóm  Enter mở  Esc"]
    from textwrap import wrap

    from afk_sh.ui import short

    if m == "ascend" and width >= 90 and height >= 20:
        return ascend_page(g, j, width, height)
    if m == "skill" and width >= 90 and height >= 22:
        return skill_page(g, h, j, width, height, page)
    if m in ("wardrobe", "pets") and width >= 72 and height >= 19:
        from afk_sh import showcase

        if m == "wardrobe":
            return showcase.wardrobe(g, h, j, width, height)
        return showcase.pets(g, j, opts, width, height)
    if m == "wheel" and height >= 15:
        from afk_sh import wheel

        if page == 0:
            return wheel.preview(g, j, width, height, opts)
        page -= 1
    footer = " ↑↓ chọn  Enter dùng  M menu  Esc"
    if m in ("book", "album"):
        desc, footer = collection_info(g, m, j, h)
        if m == "album" and j == 0:
            footer = " ←→ tab  G lưới  Enter nguồn  Esc"
            if width < 55:
                desc = desc[:3]
    elif m in ("report", "codex") or (m == "badges" and not end.badges(g)):
        footer = " ↑↓ xem  M menu  Esc"
        if m == "codex":
            stage = j * 10 + 1
            desc = [
                f"{e.ZONE[j]} · Ải {stage}–{stage + 9} · Yếu hệ {arena.ELEMENTS[arena.WEAK[j]]}",
                "100 mạng +1% EXP · 500 tính Album",
                STORIES[j] if g["record"] >= stage - 1 else "Đến vùng để mở nhật ký",
            ]
            desc += [
                f"Ải {n} · {e.boss_name(n)} · {e.boss_trait(n)}"
                for n in range(stage, min(stage + 10, g["record"] + 1))
            ]
    elif m == "loss" and (not g.get("loss") or j != len(opts) - 1):
        footer = " ↑↓ xem  M menu  Esc"
    elif m in BATTLES:
        if end.claimed(g, m):
            footer = " I kho  Esc quay lại"
        elif m == "ruins":
            if g["dungeon"] and "node" in g["dungeon"]:
                n = g["dungeon"]["node"]
                title = f"Thám hiểm {n + 1}/6 · {journey.NODES[n]}"
                footer = " ↑↓ chọn  Enter tiếp  Esc để sau"
            elif g["dungeon"]:
                d = g["dungeon"]
                title = ("Khó · " if d.get("hard") else "Di tích · ") + desc.pop(0)
                buffs = g["dungeon"]["buffs"]
                before = e.activity_team(g, 1)
                after = end.boosted(before, buffs + [j])
                desc.insert(
                    0,
                    f"Chọn → ATK {sum(u.atk for u in after)} · HP {sum(u.hp for u in after)} · {sum(u.speed for u in after if not e.is_blank(u)):.1f} đòn/s",
                )
                if end.ruin_boss(d, len(buffs) + 1, j):
                    stage = d["stage"] + len(buffs) + 1
                    title = (
                        ("Khó · " if d.get("hard") else "Di tích · ")
                        + f"Phòng {len(buffs) + 1}/5 · "
                        + e.boss_name(stage)
                    )
                    desc.insert(1, f"Boss ải {stage} · {e.boss_trait(stage)}")
                footer = " ↑↓ buff  Enter chọn và đánh  Esc"
            else:
                if j == 2:
                    desc = [
                        "Giữ đội và HP qua 6 điểm · 1 rương Thiên",
                        "Cổng → Rẽ nhánh → Thương nhân → Di vật → Suối cổ → Boss",
                        end.party_info(g, 1),
                    ]
                else:
                    desc.insert(
                        0, "Khó · Boss ở phòng 4 và 5" if j else "Thường · Boss cuối ở phòng 5"
                    )
                footer = " ↑↓ độ khó  Enter bắt đầu  Esc"
        elif m == "daily" and j != daily.done(g):
            footer = " ↑↓ chọn tầng mở  Esc"
        else:
            footer = " ↑↓ chọn  Enter đánh  H đội  Esc"
            if m == "vault" and j in (1, 2):
                s = end.vault_choices(max(1, g["record"]))[j][0]
                desc.insert(0, e.boss_name(s) + " · " + e.boss_trait(s))
            if m == "tower" and j == 3:
                floor = g["tower"]
                title = f"Tập · Tầng {floor} · {e.boss_name(floor)}"
                desc = [
                    end.MODS[(floor * 31 + g["seed"]) % 3],
                    e.boss_trait(floor),
                    "Không thưởng · Không đổi tầng",
                ]
            if m == "tower":
                floor = g["tower"] if j == 3 else g["tower"] + 1
                theme, _, rule = end.tower_rule(floor)
                desc.insert(1, f"{theme} · {rule}")
                if floor % 10 == 5:
                    desc.insert(0, "Địa chấn · Sau 6s, một đòn ×2 lên tuyến trước.")
                elif floor % 10 == 0:
                    desc.insert(0, "Bão lửa · Sau 10s, boss tăng 40% sát thương.")
    elif m == "orders":
        footer = " ←→ tướng  ↑↓ dòng  Enter đổi  Esc"
    elif m == "skill":
        footer = (
            (
                " Enter học  L lắp  1–4  P xem  T tập  Esc"
                if width >= 44
                else " Enter học  L lắp  P xem  T tập  Esc"
            )
            if j < len(skill_ids(h))
            else " Enter dùng  ←→ đổi  Esc"
        )
    elif m == "pets":
        from afk_sh.showcase import pet_action

        footer = " " + pet_action(g, j) + "  P xem  Esc"
    elif m == "wardrobe":
        footer = " Enter mặc X dáng [ ] mốc G ghim Esc"
    elif m == "confirm":
        footer = " Enter xác nhận lựa chọn  Esc hủy"
    if m == "stars":
        heroes = e.owned(g)
        if j >= len(heroes):
            footer = " ↑↓ Chọn   Enter Đổi bụi   Esc"
        else:
            who = heroes[j]
            if ev.can_star(g, who):
                action = "Enter Tăng sao"
            elif g["stars"][who] >= ev.MAX_STARS:
                action = "Đã tối đa"
            else:
                action = f"Thiếu {ev.SHARDS - g['shards'][who]} mảnh riêng"
            footer = f" ↑↓ Tướng   {action}   Esc"
    if m == "wheel":
        footer = (
            " ↑↓ Chọn   Enter Quay   L Nhật ký   Esc"
            if width >= 45
            else " ↑↓ Chọn   Enter Quay   L Log   Esc"
        )
        if width < 54:
            desc = ev.rows(g, m, h, wide=False)[2]
    if m == "trip":
        if width >= 64 and height >= 16:
            return expedition(g, h, j, width, height)
        if not g["mission"]:
            desc.insert(0, route_bar(j, ROUTES[j][1] * 60))
            desc.append(f"Thưởng thêm mảnh {e.HERO[h]} khi trở về.")
            footer = (
                " ←→ Tướng  ↑↓ Lộ trình  Enter Khởi hành  Esc"
                if width >= 45
                else " ←→ Tướng  ↑↓ Tuyến  Enter Đi  Esc"
            )
        else:
            footer = " Enter nhận thưởng  Esc"
    if m in ("tower", "dungeon") and (m == "dungeon" or j < 3):
        footer = " Enter đánh  [A] Tự đánh  Esc về"
        if m == "dungeon" and width >= 46:
            footer += "  ←→ đổi hầm"
    if m in ("ascend", "stars"):
        from afk_sh import ascend

        title = ascend.omni_label(g) + "   " + title
        if m == "stars":
            desc.insert(0, "Chỉ tự bù khi đột phá hoặc trùng sinh. Tăng sao cần mảnh riêng.")
    room = width - 3
    flowing = []
    for row in desc:
        text = row.strip()
        if text:
            prefix = "" if text.startswith(("•", "✦", "★")) else "• "
            flowing.extend(wrap(prefix + text, room, subsequent_indent="  "))
    reserve = min(len(flowing), max(1, min(7, height // 3)))
    count = min(len(opts), max(1, height - 3 - reserve))
    start = min(max(0, j - count // 2), len(opts) - count)
    if width >= 80 and m not in BATTLES and m != "wheel":
        title += f"   ·   LC {e.team_cp(g):,}   {g['dust']} bụi"
    lines = [" " + title]
    for n in range(start, start + count):
        text = opts[n]
        if m == "book" and width < 58:
            text = f"{e.HERO[n]:6}  " + "  ".join(
                ("◆" if 3 * n + i in g["book"] else "·") + e.SHORT[i] for i in range(3)
            )
        lines.append((" › " if n == j else "   ") + text)
    if height >= len(lines) + len(flowing) + 4:
        lines.append("  " + "─" * min(width - 5, 70))
    space = max(1, height - len(lines) - 2)
    if len(flowing) > space:
        pages = (len(flowing) + space - 1) // space
        page %= pages
        marker = f"D {page + 1}/{pages}"
        if len(footer) + len(marker) + 2 < width:
            footer += "  " + marker
        else:
            lines[0] = short(lines[0], width - len(marker) - 3) + "  " + marker
        flowing = flowing[space * page :]
    lines.extend(" " + r for r in flowing[:space])
    lines.append(footer)
    return [short(line, width - 1) for line in lines]


def skill_ids(h):
    return kits.ids(h)


def skill_state(g, h, sid):
    """Short status of one skill for lists."""
    s = kits.skill(h, sid)
    lv = kits.level(g, h, sid)
    if g["level"][h] < s["unlock"]:
        return f"Lv{s['unlock']} mở"
    if not lv:
        return "chưa học"
    return f"{lv}/{kits.cap(sid, g, h)}"


def picks_of(g, h, sid):
    picks = list(kits.state(g, h)["mods"].get(sid, []))
    return picks + [None] * (len(kits.TIERS) - len(picks))


def skill_rows(g, h):
    st = kits.state(g, h)
    room = kits.slots(g, h)
    opts = []
    for sid in kits.ids(h):
        s = kits.skill(h, sid)
        worn = sid in st["act"] or sid in st["pas"]
        mark = "◆" if worn else "·" if kits.level(g, h, sid) else " "
        kind = "CHỦ ĐỘNG" if sid[0] == "a" else "NỘI TẠI "
        picks = picks_of(g, h, sid) if sid[0] == "a" else []
        extra = "".join("①②③④"[t] for t, x in enumerate(picks) if x is not None)
        opts.append(f"{mark} {kind} {s['name']:17} {skill_state(g, h, sid):10} {extra}")
    opts.append("  Tự cộng điểm khi lên cấp   " + ("BẬT" if g.get("kit_auto", True) else "TẮT"))
    opts.append(f"  Hoàn toàn bộ điểm • {kits.RESET} bụi")
    j = min(ev.CURSOR.get("j", 0), len(opts) - 1)
    desc = [
        f"Chủ động {len(st['act'])}/{room[0]} ô • nội tại {len(st['pas'])}/{room[1]} ô • "
        f"sách {g.get('books', 0)} • ngọc kỹ năng {g.get('prisms', 0)}",
    ]
    ids = kits.ids(h)
    if j < len(ids):
        sid = ids[j]
        desc += skill_detail(g, h, sid)
    desc.append("Enter nâng  L lắp  1–4 nhánh  P xem  T tập  ←→ tướng")
    return (
        f"Kỹ năng • {e.HERO[h]} Lv{g['level'][h]} • {kits.free(g, h)} điểm trống "
        f"/ {kits.points(g, h)}",
        opts,
        desc,
    )


def skill_preview(g, h, sid):
    """describe() one level higher, without keeping the change."""
    lv_map = kits.state(g, h)["lv"]
    old = lv_map.get(sid, 0)
    lv_map[sid] = old + 1
    try:
        return kits.describe(g, h, sid)
    finally:
        if old:
            lv_map[sid] = old
        else:
            lv_map.pop(sid)


def skill_detail(g, h, sid):
    """Lines of the selected skill: state, tree of upgrade choices, next level."""
    s = kits.skill(h, sid)
    lv = kits.level(g, h, sid)
    top = kits.cap(sid, g, h)
    full = kits.cap(sid) + (5 * kits.reborn(g, h) if sid.startswith("a") else 0)
    st = kits.state(g, h)
    slot = (
        f"ô {st['act'].index(sid) + 1}"
        if sid in st["act"]
        else f"ô {st['pas'].index(sid) + 1}"
        if sid in st["pas"]
        else "chưa lắp"
    )
    out = [
        f"{s['name'].upper()}   Lv{lv}/{top}" + (f" (tối đa {full})" if top < full else "")
        + f"   ·   {slot}",
        f"{s['desc']}",
    ]
    if g["level"][h] < s["unlock"]:
        out.append(f"Mở khi {e.HERO[h]} đạt Lv{s['unlock']} (mốc đột phá)")
        return out
    out += [
        "",
        "HIỆU ỨNG HIỆN TẠI" if lv else "HIỆU ỨNG KHI HỌC",
        "• " + (kits.describe(g, h, sid) if lv else skill_preview(g, h, sid)),
        "",
        "NÂNG CẤP" if lv else "CÁCH HỌC",
    ]
    if lv < top:
        books = kits.books_for(sid, lv)
        cost = "1 điểm" + (f" + {books} sách" if books else "")
        if lv:
            out.append(f"• Lv{lv} → {lv + 1}  {skill_preview(g, h, sid)}")
        out.append(f"• Enter dùng {cost}")
        if not kits.free(g, h):
            out.append("• Hết điểm. Lên 2 cấp tướng để có thêm 1 điểm.")
        if books > g.get("books", 0):
            out.append(f"• Thiếu {books - g.get('books', 0)} sách. Hạ boss để nhận.")
    elif lv:
        out.append(f"• {e.HERO[h]} Lv{(top + 1) * 5} → chiêu tối đa Lv{top + 1}"
                   if top < full else "• Đã đạt cấp tối đa")
    if lv:
        out.append("• L để tháo khỏi bộ chiêu" if slot != "chưa lắp" else "• L để lắp vào ô trống")
    if sid[0] == "a":
        out += ["", "NHÁNH KỸ NĂNG   ·   Chọn một hiệu ứng mỗi mốc"]
        picks = picks_of(g, h, sid)
        for t, options in enumerate(s["mods"]):
            need = kits.TIERS[t]
            locked = lv < need or (t == 3 and not kits.reborn(g, h))
            pick = picks[t]
            if locked:
                condition = " và trùng sinh 1 · Thức tỉnh" if t == 3 else ""
                out.append(f"  {t+1}  Mở ở cấp chiêu {need}{condition}")
            elif pick is not None and 0 <= pick < len(options):
                o = options[pick]
                out.append(f" [{t+1}] ✓ {o['name']} · {o['desc']}")
            else:
                out.append(f" [{t+1}] Chọn miễn phí · " + " / ".join(o["name"] for o in options))
        out.append("• Bấm 1–4 để xem. Đổi nhánh đã chọn tốn 1 ngọc.")
    else:
        out.append("• Nội tại có hiệu lực khi lắp, không cần kích hoạt.")
    return out


def skill_page(g, h, j, width, height, page=0):
    """Two columns: the list on the left, the selected skill's tree on the right."""
    from afk_sh import colors
    from afk_sh.ui import short

    title, opts, _ = skill_rows(g, h)
    st = kits.state(g, h)
    room = kits.slots(g, h)
    ids = kits.ids(h)
    left = 34
    rows = []  # (text, option index or None)
    rows.append((f" CHỦ ĐỘNG   [{len(st['act'])}/{room[0]} ô]", None))
    for n, sid in enumerate(ids):
        if sid == "p0":
            rows.append((f" NỘI TẠI    [{len(st['pas'])}/{room[1]} ô]", None))
        worn = sid in st["act"] or sid in st["pas"]
        mark = "◆" if worn else " "
        rows.append((f"{mark} {kits.skill(h, sid)['name']:17} {skill_state(g, h, sid):>9}", n))
    rows.append(("", None))
    for n in range(len(ids), len(opts)):
        rows.append((opts[n].strip(), n))
    right = skill_detail(g, h, ids[j]) if j < len(ids) else [
        "Tự cộng: khi lên cấp, điểm trống vào chiêu đang lắp.",
        f"Hoàn điểm: trả lại mọi điểm của {e.HERO[h]}, tốn {kits.RESET} bụi.",
    ]
    rwidth = width - left - 4
    from textwrap import wrap

    right = [part for x in right for part in (wrap(x, rwidth, subsequent_indent="    ") or [""])]
    room = height - 2
    pages = max(1, (len(right) + room - 1) // room)
    page %= pages
    right = right[page * room : (page + 1) * room]
    lines = [" " + title + f"   ·   sách {g.get('books', 0)}   ngọc {g.get('prisms', 0)}"]
    body = max(len(rows), len(right))
    for y in range(min(body, height - 2)):
        text, n = rows[y] if y < len(rows) else ("", None)
        text = ((" › " if n == j else "   ") + text) if n is not None else text
        r = right[y] if y < len(right) else ""
        line = colors.Painted(short(text, left).ljust(left) + " │ " + r)
        line.choice = (n, left)
        line.colors[:left] = [
            (colors.KEY, True) if n == j else colors.TITLE if n is None else None
        ] * left
        if r.startswith(("NÂNG", "NHÁNH", "ĐANG", "CÁCH", "HIỆU")):
            line.colors[left + 3:] = [(colors.TITLE, True)] * len(r)
        lines.append(line)
    footer = " Enter nâng  1–4 nhánh  L lắp/tháo  P xem chiêu  T tập  ←→ tướng  Esc"
    if j >= len(ids):
        footer = (
            " Enter " + ("đổi tự cộng" if j == len(ids) else "xem phí hoàn điểm") + "   T tập   Esc"
        )
    if pages > 1:
        footer += f"  D {page + 1}/{pages}"
    return lines[: height - 1] + [footer]


def skill_act(g, h, j, key="\r"):
    ids = kits.ids(h)
    if j < len(ids):
        sid = ids[j]
        if key == "l":
            return kits.place(g, h, sid)
        if key in ("1", "2", "3", "4"):
            tier = int(key) - 1
            s = kits.skill(h, sid)
            if sid[0] != "a":
                return "Nội tại không có nhánh"
            if kits.level(g, h, sid) < kits.TIERS[tier]:
                return f"Mở ở Lv{kits.TIERS[tier]} của {s['name']}"
            if tier == 3 and not kits.reborn(g, h):
                return "Thức tỉnh cần trùng sinh 1"
            return "Chọn nhánh rồi Enter xác nhận"
        return kits.learn(g, h, sid)
    if key not in ("\r", "\n", " "):
        return ""
    rest = j - len(ids)
    if rest == 0:
        g["kit_auto"] = not g.get("kit_auto", True)
        if g["kit_auto"]:
            kits.auto(g, h)
        return "Tự cộng điểm " + ("BẬT" if g["kit_auto"] else "TẮT")
    return "Enter để xem phí hoàn điểm"


def todo(g):
    """The few most useful things to do now, for the main screen."""
    out = []
    p = g["pending"]
    if g.get("gate"):
        out.append(f"M → Trận thua: cách qua boss ải {g['frontier']}")
    elif e.keys(g) and not g["boss"] and g["best"] < e.CAP:
        out.append(f"B đánh boss ải {g['frontier']}")
    from afk_sh import onboard

    if not g["tally"]["chests"] and e.loot_count(g) and not onboard.step(g):
        out.append("I mở kho → 3 mở hết → E tự mặc")
    q = ev.quest(g)
    if q and q[2] < q[3] and q[0] == e.HERO.index("Sora"):
        out.append(f"M → Thành tựu · {e.HERO[q[0]]} {q[2]}/{q[3]} quái")
    from afk_sh import ascend as asc

    stuck = [h for h in g["team"] if h >= 0 and asc.waiting(g, h)]
    if stuck:
        h = stuck[0]
        lack = asc.missing(g, h)
        out.insert(
            0,
            f"● {e.HERO[h]} chờ đột phá Lv{asc.gate(g, h)} · H → P"
            + (f" · thiếu {lack[0]}" if lack else " · đủ nguyên liệu"),
        )
    if e.loot_count(p):
        out.append(f"C nhận {e.loot_count(p)} rương")
    if g["tally"]["chests"] and e.loot_count(g):
        out.append(f"I mở {sum(g['chests'].values())} rương")
    from afk_sh.catalog import Catalog

    up = len((g.get("_catalog") or Catalog()).upgrades(g)) if g["bag"] else 0
    if up:
        out.append(f"E mặc {up} món tốt hơn")
    if any(h >= 0 and kits.free(g, h) > 0 for h in g["team"]) and not g.get("kit_auto", True):
        out.append("K cộng điểm kỹ năng")
    if daily.done(g) < len(daily.TIERS):
        out.append(f"Boss ngày {daily.done(g)}/3")
    if forge.stones(g)[2]:
        out.append("U thăng phẩm đồ")
    if g["coins"]:
        out.append(f"Vòng quay ({g['coins']} xu)")
    if ready(g, "quest"):
        out.insert(0, "M → Thành tựu · Nhận tướng")
    return out
