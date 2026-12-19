"""Daily boss: three tiers a day, each won tier opens a boss chest spun like the wheel.

Boss chests are the only source of skill points beyond levels, and the main source of
skill gems, refining stones and legendary lines.
"""

import datetime
import random
from functools import lru_cache, partial

from afk_sh import arena, forge, loot
from afk_sh import engine as e

TIERS = [0, 5, 10]  # stages above the record for tiers 1, 2 and 3
ROLLS = [1, 2, 3]  # guaranteed rolls
BONUS = [(45, 10), (55, 15), (65, 20)]  # independent additional rolls
TITLE = "Thợ săn bình minh"
# (icon, label, colour, words in a prize message) for the chest wheel
SEGMENTS = [
    ("📕", "Sách", 117, ("sách",)),
    ("✧", "Đá tinh", 222, ("Đá tinh",)),
    ("◆", "Điểm KN", 213, ("điểm kỹ năng",)),
    ("◈", "Ngọc KN", 141, ("ngọc",)),
    ("⬙", "Đá thăng", 203, ("Đá thăng",)),
    ("❖", "Mảnh", 117, ("mảnh",)),
    ("✦", "Xu", 221, ("Xu",)),
    ("†", "Huyền thoại", 203, ("HUYỀN THOẠI",)),
    ("ᘛ", "Thú", 114, ("THÚ", " lên Lv")),
    ("❦", "Danh hiệu", 222, ("Danh hiệu",)),
]
RANK = ["HUYỀN THOẠI", "THÚ", "Danh hiệu", "điểm kỹ năng", "Đá thăng", "ngọc", "Đá tinh"]
PRIZES = [
    (28, "books"),
    (18, "refine"),
    (12, "point"),
    (15, "prism"),
    (9, "ascend"),
    (8, "shard"),
    (5, "coin"),
    (2, "legend"),
    (2, "pet"),
    (1, "title"),
]
LAST = []  # prizes of the last chest, for the animation


def today():
    return datetime.date.today().isoformat()


def done(g):
    """Tiers won today."""
    return g.get("daily_tier", 0) if g.get("daily") == today() else 0


def stage(g, tier):
    base = g["best"] if e.effective(g, 1) > 1 else g["record"]
    return e.effective(g, max(1, base)) + TIERS[tier]


def prize(g, rng):
    kind = rng.choices([k for _, k in PRIZES], [w for w, _ in PRIZES])[0]
    hero = rng.choice(e.owned(g))
    if kind == "books":
        n = rng.randint(2, 5)
        g["books"] = g.get("books", 0) + n
        return f"+{n} sách kỹ năng"
    if kind == "refine":
        forge.stones(g)[3] += 1
        return f"+1 {forge.STONES[3]}"
    if kind == "ascend":
        forge.stones(g)[2] += 1
        return f"+1 {forge.STONES[2]}"
    if kind == "point":
        g["sp_bonus"][hero] += 1
        return f"+1 điểm kỹ năng cho {e.HERO[hero]}"
    if kind == "prism":
        g["prisms"] = g.get("prisms", 0) + 1
        return "+1 ngọc kỹ năng (đổi nâng cấp phụ)"
    if kind == "shard":
        from afk_sh import events

        return events.add_shards(g, hero, rng.randint(1, 3))
    if kind == "coin":
        g["coins"] += 1
        return "+1 Xu Thiên"
    if kind == "pet":
        k = rng.choice(e.PET_WHEEL)
        if g["pets"][k] >= 10:
            g["dust"] += 120
            return f"{e.PETS[k]} đã tối đa • +120 bụi"
        g["pets"][k] += 1
        if g["pets"][k] == 1:
            return f"✦ THÚ HIẾM {e.PETS[k]}!"
        return f"{e.PETS[k]} lên Lv{g['pets'][k]}"
    if kind == "title" and TITLE not in g["titles"]:
        g["titles"].append(TITLE)
        return f"Danh hiệu: {TITLE} (+8% ST boss)"
    item = legendary(g, hero, rng)
    return (
        f"† ĐỒ HUYỀN THOẠI: {e.NAMES[item[1]][hero]} • {loot.LEGEND[forge.meta(item)['legend']][0]}"
    )


def legendary(g, hero, rng):
    """A Huyền thoại item with one legendary line that changes how its hero fights."""
    slot = rng.randrange(len(e.SLOT))
    i = e.roll(stage(g, 0), 4, target=(hero, slot), rng=rng)
    while i[2] < 4:
        forge.attach(i)
        forge.meta(i)["pity"] = 100
        forge.stones(g)[2] += 1
        forge.ascend(g, i, rng)
    m = forge.meta(i)
    m.update(legend=rng.randrange(len(loot.LEGEND)), origin="Rương boss ngày", pity=0)
    g["bag"].insert(0, i)
    e.discover(g, [i])
    return i


def open_chest(g, tier, rng=None):
    rng = rng or random.Random()
    count = ROLLS[tier] + sum(rng.randrange(100) < chance for chance in BONUS[tier])
    return [prize(g, rng) for _ in range(count)]


def fight(g, battles=None):
    """Fight the next tier. Returns (message, prizes)."""
    rng = random.Random()
    if e.arena.BACKEND == "python":
        return reference_fight(g, battles, rng)
    from afk_sh import native

    out = native.dispatch(
        "daily_fight", partial(reference_fight, rng=rng), g, battles,
        wire=(), rng=rng, battles=battles,
    )
    LAST[:] = out[1]
    return out


def reference_fight(g, battles=None, rng=None):
    LAST.clear()
    n = done(g)
    if n >= len(TIERS):
        return "Đã hạ cả 3 tầng hôm nay • quay lại ngày mai", []
    s = stage(g, n)
    variant = sum(map(ord, today()))
    from afk_sh import foes

    key = foes.daily_key(g)
    a = arena.fight(e.activity_team(g, 1), s, True, variant, daily_tier=n + 1)
    if battles is not None:
        battles.append((f"Boss ngày · Tầng {n + 1}", s, True, a, key))
    if not a["win"]:
        left = sum(a["frames"][-1].mobs) / max(1, a["enemy"])
        return f"Thua tầng {n + 1} (ải {s}) • {a['reason']} • boss còn {left:.0%} HP", []
    record_task(g, "hunts", 1)
    g["daily"] = today()
    g["daily_tier"] = n + 1
    g["dust"] += 25 * (n + 1)
    from afk_sh import ascend

    k, _ = ascend.today_mark(g)
    prizes = [ascend.add_mark(g, k, n + 1), ascend.add_omni(g, 3)]
    prizes += open_chest(g, n, rng)
    LAST[:] = prizes
    for p in prizes:
        e.log(g, f"Boss ngày T{n + 1} • " + p)
    return f"Hạ tầng {n + 1} • +{25 * (n + 1)} bụi • {len(prizes)} quà", prizes


def rows(g, selected=0):
    n = done(g)
    opts = []
    for t in range(len(TIERS)):
        state = "✓ đã hạ" if t < n else "← đánh" if t == n else "🔒 hạ tầng trước"
        opts.append(f"Tầng {t + 1} • ải {stage(g, t)} • {ROLLS[t]}–{ROLLS[t] + 2} quà   {state}")
    from afk_sh import foes

    foe = foes.FOES[foes.daily_key(g)]
    return (
        f"Boss ngày · {foe['name']} · {n}/3 tầng",
        opts,
        details(selected, g),
    )


def details(selected, g=None):
    hp, atk = arena.DAILY[selected]
    from afk_sh import ascend

    mark = ""
    if g is not None:
        k, free = ascend.today_mark(g)
        mark = (
            f"Tinh chất {ascend.MARKS[k]} ×{selected + 1} + 3 mảnh vạn năng"
            + ("   ·   ←→ đổi hệ (hôm nay tự chọn)" if free else "")
        )
    lines = [mark] if mark else []
    if g is not None:
        from afk_sh import foes

        foe = foes.FOES[foes.daily_key(g)]
        lines.insert(0, f"{foe['name']} · {foe['title']}")
    return lines + [
        f"Tầng {selected + 1} · HP ×{hp:g} · Đòn đánh ×{atk:g} so với boss cùng ải.",
        "Sau 15 giây đòn đánh mạnh thêm 50%. Ưu tiên sát thương boss.",
        f"{25 * (selected + 1)} bụi + {ROLLS[selected]} quà chắc chắn. Hai lượt thêm độc lập {BONUS[selected][0]}% và {BONUS[selected][1]}%.",
        "Mỗi lượt chọn một quà, có thể trùng. Thua được thử lại.",
        *[
            " · ".join(
                f"{seg[1]} {weight}%"
                for seg, (weight, _) in zip(SEGMENTS[i : i + 3], PRIZES[i : i + 3])
            )
            for i in range(0, len(PRIZES), 3)
        ],
        "Trùng danh hiệu đổi thành đồ Huyền thoại. Thú tối đa đổi 120 bụi. L xem lịch sử.",
        "Tinh chất: T2 Lửa · T3 Băng · T4 Sét · T5 Thánh · T6, T7, CN tự chọn.",
    ]


# Stable keys preserve already claimed objectives in existing saves.
TASKS = (
    ("kills", "Hạ 30 quái", 30, 30),
    ("chests", "Mở 3 rương", 3, 35),
    ("bosses", "Hạ 1 boss chiến dịch", 1, 45),
    ("forges", "Rèn 1 lần", 1, 30),
    ("hunts", "Thắng 1 tầng Boss ngày", 1, 50),
    ("tower", "Qua 2 tầng Tháp", 2, 50),
    ("trips", "Nhận quà viễn chinh", 1, 40),
)
WEEKLY = (
    ("kills", "Hạ 2.000 quái", 2000, 150),
    ("chests", "Mở 40 rương", 40, 150),
    ("bosses", "Hạ 10 boss chiến dịch", 10, 200),
    ("forges", "Rèn 10 lần", 10, 150),
    ("hunts", "Thắng 7 tầng Boss ngày", 7, 200),
    ("tower", "Qua 10 tầng Tháp", 10, 200),
    ("trips", "Nhận 7 quà viễn chinh", 7, 150),
)
# (points, reward field, quantity, display name)
MILESTONES = (
    (40, "books", 3, "sách kỹ năng"),
    (80, "omni", 3, "mảnh vạn năng"),
    (100, "coins", 1, "Xu Thiên"),
    (140, "heaven", 1, "rương Thiên"),
)


@lru_cache(32)
def monday(day):
    date = datetime.date.fromisoformat(day)
    return (date - datetime.timedelta(days=date.weekday())).isoformat()


def record_task(g, key, amount, when=None, *, day=None):
    if amount <= 0:
        return
    if day is None:
        day = datetime.date.fromtimestamp(when).isoformat() if when is not None else today()
    if day < g.get("tasks", {}).get("day", ""):
        return
    for name, start in (("tasks", day), ("week_tasks", monday(day))):
        state = g.get(name, {})
        if start < state.get("day", ""):
            continue
        if state.get("day") != start:
            state = g[name] = dict(day=start, claimed=[])
        state[key] = state.get(key, 0) + amount


def current(g, page):
    weekly = page == "weekly"
    state = g.get("week_tasks" if weekly else "tasks", {})
    day = today()
    return state if state.get("day") == (monday(day) if weekly else day) else {}


def score(state):
    return 20 * sum(state.get(key, 0) >= goal for key, _, goal, _ in TASKS)


def points(g):
    return score(current(g, "tasks"))


def objectives(state, page):
    for key, label, goal, dust in WEEKLY if page == "weekly" else TASKS:
        yield key, label, state.get(key, 0), goal, "dust", dust, "bụi"
    if page == "tasks":
        total = score(state)
        for goal, field, qty, name in MILESTONES:
            yield f"bonus{goal}", f"★ Mốc {goal} điểm", total, goal, field, qty, name


def task_rows(g, page):
    state = current(g, page)
    for key, label, count, goal, _, qty, name in objectives(state, page):
        claimed = key in state.get("claimed", [])
        mark = "✓ Đã nhận" if claimed else "● Nhận" if count >= goal else f"{count}/{goal}"
        yield f"{label} · {mark} · {qty} {name}", count >= goal and not claimed


def claim_task(g, index, page="tasks"):
    if e.arena.BACKEND == "python":
        return reference_claim_task(g, index, page)
    from afk_sh import native

    return native.dispatch("claim_task", reference_claim_task, g, index, page)


def reference_claim_task(g, index, page="tasks"):
    state = current(g, page)
    rows = list(objectives(state, page))
    if not 0 <= index < len(rows):
        return "Không có nhiệm vụ này"
    key, label, count, goal, field, qty, name = rows[index]
    if count < goal or key in state.get("claimed", []):
        return "Chưa hoàn thành hoặc đã nhận"
    if field == "heaven":
        e.chest(g, e.item_level(g, g["frontier"]), 4, qty)
    else:
        g[field] = g.get(field, 0) + qty
    state["claimed"].append(key)
    return f"{label} · +{qty} {name}"
