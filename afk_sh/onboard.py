"""Guidance for new players: features that open with stage records, a step-by-step
tutorial that waits for each action, and the journey log shown on the home screen."""

from afk_sh import engine as e

# Campaign record needed before an activity appears in the menu. Pages not listed here
# have their own condition in available().
OPEN_AT = {
    "skill": 0, "ascend": 0, "stage": 0, "quest": 0, "album": 0, "wardrobe": 0, "reset": 0,
    "tower": 5, "daily": 5, "stars": 5,
    "pets": 10, "wheel": 10, "shop": 10,
    "dungeon": 20, "runebag": 20, "trip": 20, "vault": 20,
    "codex": 30, "feats": 30, "badges": 30, "report": 30,
    "ruins": 45, "world": 45,
    "rush": 60, "mirror": 60, "orders": 60, "sets": 60,
}  # fmt: skip

# One short guide per feature, shown when it opens.
TIPS = {
    "tower": "Tháp vô tận: mỗi tầng một boss, chọn thế đánh rồi Enter. 5 tầng 1 rương Cổ, có Tinh chất.",
    "daily": "Boss ngày: 3 tầng mỗi ngày, mỗi tầng một rương quà và Tinh chất theo thứ trong tuần.",
    "pets": "Thú đồng hành: dùng bụi nhận và nâng thú, thú ◆ cộng gấp rưỡi và theo đội ra trận.",
    "stars": "Tăng sao: 10 mảnh cùng tướng lên 1 sao, +5% ATK và HP. Chỉ dùng mảnh riêng khi tăng sao.",
    "wheel": "Vòng quay: mỗi Xu Thiên quay 1 lượt ra mảnh, sách, rương, skin, thú, tướng hiếm.",
    "shop": "Cửa hàng xu: đổi Xu Thiên lấy skin, rương Thiên, sách kỹ năng, mảnh tướng.",
    "report": "Thống kê: sát thương, hồi máu, vàng và rương mỗi giờ của 30 phút gần nhất.",
    "dungeon": "Hầm ngục: Hầm Rune rơi Rune, Đền Huy hiệu rơi Huy hiệu và Tinh chất. 10 vé mỗi ngày, tầng đã qua quét nhanh.",
    "vault": "Săn kho báu: mỗi ngày một gói rương, chọn Thường, Khó hoặc Hiểm.",
    "trip": "Viễn chinh: cử tướng dự bị đi 5–120 phút, về mang bụi, rương và mảnh của chính nó.",
    "orders": "Chiến thuật: đặt hàng trước/sau và điều kiện dùng chiêu cho từng tướng.",
    "feats": "Thành tựu: đạt mốc để nhận danh hiệu có chỉ số và khung tên.",
    "badges": "Danh hiệu: chọn danh hiệu đang mang, mỗi cái cộng một chỉ số.",
    "codex": "Sổ quái: hạ đủ 100 con mỗi loài +1% EXP, đủ 500 tính vào Album.",
    "ruins": "Di tích cổ: 5 phòng, chọn buff trước mỗi phòng, phá hết nhận rương Thiên và Huy hiệu.",
    "runebag": "Rune: khảm vào lỗ trang bị ở U. Tự khảm, cường hóa và phân giải ở đây.",
    "world": "Boss tuần: một boss mỗi tuần, thắng nhận 2 rương Thiên và mảnh vạn năng.",
    "rush": "Boss Rush: đánh liền 5 boss, thắng cả chuỗi nhận rương Cổ.",
    "mirror": "Đấu gương: đấu với bản sao đội mình, thắng nhận bụi mỗi ngày.",
    "sets": "Đội hình lưu: lưu đội, kỹ năng và đồ để đổi nhanh giữa farm và đánh boss.",
    "difficulty": "Độ khó: phá ải 100 mở Hard, quái mạnh hơn và thưởng nhiều hơn.",
    "apex": "Boss ải 100: mỗi ngày đánh lại để lấy Hồn Tinh, dùng để trùng sinh tướng.",
    "legacy": "Cây hồn: dùng hồn từ trùng sinh để mở 3 nhánh cộng chỉ số cho cả đội.",
    "loss": "Trận thua: xem vì sao thua boss và nên đổi gì.",
}


def available(g, page):
    if page in ("difficulty", "apex"):
        return g["unlocked"] >= 1
    if page == "legacy":
        return bool(g["souls"])
    if page == "loss":
        return bool(g.get("loss"))
    return g["record"] >= OPEN_AT.get(page, 0)


def menu(g, pages):
    """The activities a player can see now, in menu order."""
    return [p for p in pages if available(g, p)]


def next_open(g, pages):
    """(page, stage) of the next activity to open, or None."""
    later = [(OPEN_AT[p], p) for p in pages if p in OPEN_AT and g["record"] < OPEN_AT[p]]
    if not later:
        return None
    stage, page = min(later)
    return page, stage


def newly_open(g, before, after):
    """Pages a record change from before to after opens."""
    return [p for p, need in OPEN_AT.items() if before < need <= after]


def announce(g, before, after):
    """Log the features a new record opens, with their guides."""
    from afk_sh import progress

    pages = newly_open(g, before, after)
    if not pages:
        return
    g.setdefault("fresh", []).extend(pages)
    names = ", ".join(progress.label(p) for p in pages)
    e.log(g, f"✦ Mở tính năng: {names} · M → mục có dấu ✦ để xem hướng dẫn")


def fresh(g, page):
    return page in g.get("fresh", [])


def seen(g, page):
    if e.arena.BACKEND == "python" or page not in g.get("fresh", ()):
        return reference_seen(g, page)  # nothing to write: no trip to afk-core
    from afk_sh import native

    return native.dispatch("onboard_seen", reference_seen, g, page)


def reference_seen(g, page):
    if page in g.get("fresh", []):
        g["fresh"].remove(page)


# ------------------------------------------------------------------ tutorial
# (instruction, why it matters, done check). Steps wait for the action.
STEPS = [
    (
        "Bấm I để mở Kho",
        "Kho cất rương nhặt được và trang bị của cả đội.",
        lambda g, m: m == "i",
    ),
    (
        "Bấm 3 để mở hết rương",
        "Mỗi rương ra trang bị ngẫu nhiên: 1 mở 1 rương, 2 mở 10, 3 mở hết.",
        lambda g, m: g["tally"]["chests"] > 0,
    ),
    (
        "Bấm E để tự mặc đồ",
        "E so từng món và mặc món mạnh nhất cho mọi tướng.",
        lambda g, m: any(i for row in g["gear"] for i in row),
    ),
    (
        "Bấm Esc về màn chính",
        "Đội tự đánh quái. Vàng và EXP tự vào ví, rương chờ C để nhận.",
        lambda g, m: m == "",
    ),
    (
        "Bấm H để xem đội",
        "Đội: cấp, máu, sức mạnh từng tướng. Enter nâng 1 cấp bằng vàng và EXP.",
        lambda g, m: m == "h",
    ),
    (
        "Bấm K để xem kỹ năng",
        "Mỗi tướng có chiêu chủ động và nội tại. Điểm kỹ năng tự cộng khi lên cấp.",
        lambda g, m: m == "skill",
    ),
    (
        "Bấm M để mở menu hoạt động",
        "Thành tựu mở thêm tướng. Hoạt động mở dần khi qua ải 5, 10, 20, 30, 45, 60.",
        lambda g, m: m == "m",
    ),
]


# The done checks afk-core runs itself (core/src/actions/onboard.rs).
CHECKS = tuple(s[2] for s in STEPS)


def step(g):
    n = g.get("tutorial", 0)
    return STEPS[n] if n < len(STEPS) else None


def check(g, m):
    """Advance the tutorial when the current step is done. Returns a message or ''."""
    if e.arena.BACKEND == "python" or not step(g):
        return reference_check(g, m)  # the tutorial is over: nothing to write
    from afk_sh import native

    if len(STEPS) != len(CHECKS) or any(s[2] is not c for s, c in zip(STEPS, CHECKS)):
        native._stop("action-steps:onboard_check")
        return reference_check(g, m)  # a mod changed what a step waits for
    wire = (m, [s[0] for s in STEPS])
    return native.dispatch("onboard_check", reference_check, g, m, wire=wire)


def reference_check(g, m):
    current = step(g)
    if not current or not current[2](g, m):
        return ""
    g["tutorial"] = g.get("tutorial", 0) + 1
    if g["tutorial"] >= len(STEPS):
        e.log(g, "✦ Xong hướng dẫn · ? xem toàn bộ phím")
        return "Xong hướng dẫn! Bấm ? bất cứ lúc nào để xem phím."
    return f"✓ Xong: {current[0]}"


def banner(g, width):
    """One line for the bottom of every screen while the tutorial runs."""
    current = step(g)
    if not current:
        return ""
    n = g.get("tutorial", 0) + 1
    text = f" HƯỚNG DẪN {n}/{len(STEPS)} ▸ {current[0]} · {current[1]}"
    return text[: width - 1]


def normalise(g, new=False):
    """New saves start the tutorial; existing ones that have played skip it."""
    if "tutorial" not in g:
        g["tutorial"] = 0 if new or (g["record"] < 3 and not g["tally"]["chests"]) else len(STEPS)
    g.setdefault("fresh", [])


# ------------------------------------------------------------------ journey
ICONS = [
    ("✦", 213, ("Mở tính năng", "Xong hướng dẫn", "TRÙNG SINH")),
    ("★", 221, ("đột phá", "Đột phá")),
    ("⚔", 203, ("Thắng", "Hạ ")),
    ("✖", 244, ("Hết HP", "Hết giờ", "Thua")),
    ("↑", 114, ("Lên cấp",)),
    ("▣", 177, ("rương", "Rương")),
    ("⚷", 222, ("chìa",)),
    ("◈", 117, ("Huy hiệu", "Tinh chất")),
    ("†", 214, ("HUYỀN THOẠI", "Huyền thoại", "Thần khí")),
    ("✧", 195, ("Xu", "xu", "Vòng quay", "Skin", "THÚ", "TƯỚNG")),
]


def icon(msg):
    for glyph, tint, words in ICONS:
        if any(w in msg for w in words):
            return glyph, tint
    return "·", 250


def recent(g, n):
    """The n newest log entries, newest first, repeats folded into ×count."""
    history = g.get("history") or [[m, 1] for m in g.get("log", [])]
    out = []
    for msg, count in reversed(history[-n:]):
        text = msg.lstrip("◈⚷✦★✧†▣↑⚔✖· ")  # the icon column already shows the kind
        out.append((text + (f"  ×{count}" if count > 1 else ""),) + icon(msg))
    return out


def recap(g):
    """A one-line summary of the last half hour."""
    from afk_sh import reports

    r = reports.summary(g)
    if not r["seconds"]:
        return ""
    minutes = max(1, round(r["seconds"] / 60))
    return (
        f"{minutes} phút qua: {r['wins']} đợt thắng · +{r['gold']:,} vàng · "
        f"+{r['xp']:,} EXP · {r['boxes']} rương"
    )
