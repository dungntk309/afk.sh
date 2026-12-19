"""Quests that unlock heroes, the event wheel paid with rare coins, skins and titles."""

import datetime
import random

from afk_sh import config, forge
from afk_sh import engine as e
from afk_sh.ascend import OMNI_DAILY, OMNI_DUST, omni_left

PAGES = {
    "stars": "Tăng sao",
    "quest": "Thành tựu",
    "wheel": "Vòng quay",
    "shop": "Cửa hàng xu",
    "wardrobe": "Tủ đồ",
    "feats": "Mốc danh hiệu",
}
FRAMES = config.cosmetics["frames"]
SHARDS = 10  # shards per hero star
MAX_STARS = 5
SKINS = config.cosmetics["skins"]
TITLES = config.cosmetics["titles"]
SKIN_RARITY = ["Thường", "Hiếm", "Siêu hiếm"]
STAT = {
    "force": "ATK",
    "life": "HP",
    "speed": "tốc đánh",
    "crit": "chí mạng",
    "bonus": "ST chí mạng",
    "boss": "ST boss",
    "drain": "hút máu",
    "guard": "giảm ST",
    "evade": "né",
    "haste": "giảm hồi chiêu",
}

# One quest at a time; progress counts from the moment a quest becomes active.
QUESTS = [
    ("Sora", "kills", 300, "Hạ 300 quái"),
    ("Elin", "bosses", 3, "Thắng 3 boss"),
    ("Kael", "chests", 40, "Mở 40 rương"),
    ("Nox", "forges", 10, "Cường hóa đồ 10 lần (U)"),
    ("Runa", "bosses", 12, "Thắng 12 boss"),
    ("Mira", "kills", 20000, "Hạ 20.000 quái"),
]
RARE = [e.HERO.index(h["name"]) for h in config.heroes if h.get("rare")]
PITY = 60  # spins without a rare hero before one is guaranteed


def bonus(stat, value):
    return f"+{value}% {STAT[stat]}"


def quest(g):
    """(hero index, label, done, goal) for the active quest, or None when all are done."""
    step = g["quest"]["step"]
    while step < len(QUESTS) and e.HERO.index(QUESTS[step][0]) in g["owned"]:
        step += 1
    if step >= len(QUESTS):
        return None
    name, key, goal, text = QUESTS[step]
    done = g["tally"][key] - g["quest"]["base"].get(key, 0)
    return e.HERO.index(name), text, min(goal, done), goal


def _dispatch(name, reference, g, *args, rng=None):
    if e.arena.BACKEND == "python":
        return reference(g, *args)
    from afk_sh import native

    return native.dispatch(name, reference, g, *args, **({} if rng is None else {"rng": rng}))


def finish_quest(g):
    return _dispatch("finish_quest", reference_finish_quest, g)


def reference_finish_quest(g):
    q = quest(g)
    if not q:
        return "Đã nhận mọi thành tựu mở tướng"
    h, text, done, goal = q
    if done < goal:
        return f"Chưa xong • {done:,}/{goal:,}"
    unlock(g, h)
    g["quest"] = dict(step=g["quest"]["step"] + 1, base=dict(g["tally"]))
    return f"Mở tướng {e.HERO[h]}!"


def unlock(g, h):
    if h in g["owned"]:
        return
    g["owned"].append(h)
    if e.EMPTY in g["team"]:
        g["team"][g["team"].index(e.EMPTY)] = h
        e.changed(g)
    e.log(g, "Mở tướng " + e.HERO[h])


def week(today=None):
    """(label, featured skin ids, weekly title) for the current ISO week."""
    day = today or datetime.date.today()
    year, number, _ = day.isocalendar()
    rng = random.Random(f"week/{year}/{number}")
    featured = rng.sample([s["id"] for s in SKINS], 3)
    titles = config.cosmetics["weekly_titles"]
    return f"Tuần {number}", featured, titles[(year * 53 + number) % len(titles)]


def add_shards(g, h, n):
    g["shards"][h] += n
    return f"+{n} mảnh {e.HERO[h]}"


def can_star(g, h):
    return h in g["owned"] and g["stars"][h] < MAX_STARS and g["shards"][h] >= SHARDS


def star_status(g, h):
    n = g["stars"][h]
    shards = g["shards"][h]
    return (
        "Tối đa"
        if n >= MAX_STARS
        else f"{shards}/{SHARDS} mảnh" + ("  ●" if shards >= SHARDS else "")
    )


def star_details(g, h):
    n = g["stars"][h]
    if n >= MAX_STARS:
        return [f"{e.HERO[h]} đã đạt {MAX_STARS}★   ·   +{n * 5}% ATK và HP"]
    preview = dict(g, stars=g["stars"].copy())
    preview.pop("_catalog", None)
    preview["stars"][h] += 1
    a, b = e.profile(g, h), e.profile(preview, h)
    missing = SHARDS - g["shards"][h]
    return [
        f"{e.HERO[h]}    {n}★ → {n + 1}★    "
        + (f"Thiếu {missing} mảnh" if missing > 0 else f"Dùng {SHARDS} mảnh"),
        f"ATK {a.atk:,} → {b.atk:,}     HP {a.hp:,} → {b.hp:,}",
        f"Mỗi sao cộng 5% ATK và HP cho riêng tướng này. Tối đa {MAX_STARS} sao, giữ khi chuyển sinh.",
        "Mảnh riêng: Viễn chinh, Vòng quay, Cửa hàng xu. Mảnh vạn năng cho đột phá:"
        " Boss ngày, Tháp mỗi 10 tầng, boss mốc 10, Boss tuần, đổi bụi.",
        f"Đang có {g['omni']} mảnh vạn năng · không dùng để tăng sao.",
    ]


def star_up(g, h):
    return _dispatch("star_up", reference_star_up, g, h)


def reference_star_up(g, h):
    if h not in g["owned"]:
        return "Chưa mở tướng này"
    if g["stars"][h] >= MAX_STARS:
        return "Đã đủ 5 sao"
    if not can_star(g, h):
        return f"Cần {SHARDS} mảnh riêng • có {g['shards'][h]}"
    g["shards"][h] -= SHARDS
    g["stars"][h] += 1
    e.changed(g)
    return f"{e.HERO[h]} lên {g['stars'][h]}★ • +5% ATK và HP"


# One draw in basis points. The guarantee overrides the normal roll.
PRIZES = [
    (3000, "shard"),
    (2500, "books"),
    (2400, "chest3"),
    (1200, "chest4"),
    (400, "skin"),
    (200, "pet"),
    (120, "title"),
    (100, "relic"),
    (50, "superskin"),
    (30, "hero"),
]
LABELS = {
    "shard": "Mảnh",
    "books": "Sách",
    "chest3": "Rương Cổ",
    "chest4": "Rương Thiên",
    "skin": "Skin",
    "pet": "Thú",
    "title": "Danh hiệu",
    "relic": "Thần khí",
    "superskin": "Skin siêu hiếm",
    "hero": "Tướng siêu hiếm",
}


def odds(wide=True):
    parts = [f"{LABELS[k]} {w / 100:g}%".replace(".", ",") for w, k in PRIZES]
    if not wide:
        return parts
    return [f"{parts[i]:<23}   {parts[i + 1]}" for i in range(0, len(parts), 2)]


def spin(g, rng=random):
    """Spend one coin. Returns a short description of the prize."""
    if e.arena.BACKEND == "python":
        return reference_spin(g, rng)
    from functools import partial

    return _dispatch("spin", partial(reference_spin, rng=rng), g, rng=rng)


def reference_spin(g, rng=random):
    if g["coins"] <= 0:
        return "Cần Xu Thiên"
    g["coins"] -= 1
    g["spins"] += 1
    g["pity"] += 1
    kind = (
        "hero"
        if g["pity"] >= PITY
        else rng.choices([k for _, k in PRIZES], [w for w, _ in PRIZES])[0]
    )
    if kind == "hero":
        g["pity"] = 0
        missing = [h for h in RARE if h not in g["owned"]]
        h = rng.choice(missing or RARE)
        if h in g["owned"]:
            return "★ Trùng tướng siêu hiếm • " + add_shards(g, h, SHARDS)
        unlock(g, h)
        return f"★ TƯỚNG SIÊU HIẾM {e.HERO[h]}! +10% ATK và HP cơ bản"
    level = e.item_level(g, max(1, g["best"]))
    if kind == "shard":
        return add_shards(g, rng.choice(e.owned(g)), rng.randint(1, 3))
    if kind in ("chest3", "chest4"):
        tier = 3 if kind == "chest3" else 4
        n = 2 if tier == 3 else 1
        e.chest(g, level, tier, n, boss=True)
        return f"+{n} rương {e.CHEST[tier]} (kho)"
    if kind in ("skin", "superskin"):
        pool = [
            s
            for s in SKINS
            if s["id"] not in g["skins"]
            and e.HERO.index(s["hero"]) in g["owned"]
            and (s["rarity"] == 2) == (kind == "superskin")
        ]
        if not pool:
            return "Trùng skin • " + add_shards(g, rng.choice(e.owned(g)), 2)
        _, featured, _ = week()
        hot = [s for s in pool if s["id"] in featured]
        s = rng.choice(hot if hot and rng.random() < 0.5 else pool)
        g["skins"].append(s["id"])
        return f"Skin {SKIN_RARITY[s['rarity']]}: {s['name']} ({s['hero']})"
    if kind == "books":
        g["books"] = g.get("books", 0) + 3
        return "+3 sách kỹ năng"
    if kind == "pet":
        missing = [k for k in e.PET_WHEEL if not g["pets"][k]]
        available = [k for k in e.PET_WHEEL if g["pets"][k] < 10]
        if not available:
            return "Thú đã tối đa • " + add_shards(g, rng.choice(e.owned(g)), 3)
        k = rng.choice(missing or available)
        g["pets"][k] += 1
        if g["pets"][k] == 1:
            return f"✦ THÚ HIẾM {e.PET_ART[k]} {e.PETS[k]}! • M → Thú đồng hành"
        if g["pets"][k] == 10:
            return f"✦ {e.PETS[k]} TIẾN HÓA thành {e.EVOLVED[k]}!"
        return f"{e.PETS[k]} lên Lv{g['pets'][k]}"
    if kind == "relic":
        h = rng.choice(e.owned(g))
        i = e.roll(level + 5, 4, target=(h, 0), rng=rng)
        i[2] = 5
        i[3] = round(i[3] * 1.6) + 4
        forge.meta(i).update(unique=True, origin="Thần khí • Vòng quay")
        g["bag"].append(i)
        e.discover(g, [i])
        return f"Thần khí: {e.NAMES[0][h]} cho {e.HERO[h]}!"
    _, _, weekly = week()
    new = [t for t in config.cosmetics["wheel_titles"] if t not in g["titles"]]
    if weekly not in g["titles"] and (not new or rng.random() < 0.5):
        g["titles"].append(weekly)
        return f"Danh hiệu tuần: {weekly} ({bonus(*TITLES[weekly])})"
    if not new:
        return "Đã đủ danh hiệu • " + add_shards(g, rng.choice(e.owned(g)), 3)
    t = rng.choice(new)
    g["titles"].append(t)
    return f"Danh hiệu: {t} ({bonus(*TITLES[t])})"


def spins(g, n):
    if e.arena.BACKEND == "python":
        return reference_spins(g, n)
    from afk_sh import native

    LAST.clear()
    msg, prizes = native.dispatch("spins", _spins_pair, g, n, rng=random)
    LAST[:] = prizes
    return msg


def _spins_pair(g, n):
    msg = reference_spins(g, n)
    return [msg, list(LAST)]


def reference_spins(g, n):
    LAST.clear()
    n = min(n, g["coins"])
    if n <= 0:
        return "Cần Xu Thiên • rơi 0.01% mỗi quái hạ được"
    prizes = [reference_spin(g) for _ in range(n)]
    LAST[:] = prizes
    for p in prizes:
        e.log(g, "Vòng quay • " + p)
    return " • ".join(prizes[-3:]) + (f" (+{n - 3} khác)" if n > 3 else "")


def shop(g):
    """(label, price, action): skins on demand, the weekly title, chests, shards."""
    _, featured, weekly = week()
    goods = []
    for s in SKINS:
        if s["id"] in g["skins"] or e.HERO.index(s["hero"]) not in g["owned"]:
            continue
        price = [3, 6, 12][s["rarity"]] - (1 if s["id"] in featured else 0)
        hot = " 🔥" if s["id"] in featured else ""
        label = f"Skin {s['name']} ({s['hero']}) {bonus(s['stat'], s['value'])}{hot}"
        goods.append((label, price, ("skin", s["id"])))
    if weekly not in g["titles"]:
        goods.append((f"Danh hiệu tuần {weekly} {bonus(*TITLES[weekly])}", 8, ("title", weekly)))
    goods.append(("Rương Thiên ×1", 2, ("chest", 4)))
    goods.append(("5 sách kỹ năng", 2, ("books", 5)))
    goods.append(("5 mảnh cho tướng đang chọn (← →)", 3, ("shards", 5)))
    return goods


def buy(g, j, h):
    return _dispatch("buy", reference_buy, g, j, h)


def reference_buy(g, j, h):
    goods = shop(g)
    if j >= len(goods):
        return ""
    label, price, (kind, what) = goods[j]
    if g["coins"] < price:
        return f"Cần {price} xu • đang có {g['coins']}"
    g["coins"] -= price
    if kind == "skin":
        g["skins"].append(what)
    elif kind == "title":
        g["titles"].append(what)
    elif kind == "books":
        g["books"] = g.get("books", 0) + what
    elif kind == "chest":
        e.chest(g, e.item_level(g, max(1, g["best"])), what, 1, boss=True)
    else:
        return add_shards(g, h, what) + f" • -{price} xu"
    return f"Đã mua {label.split(' (')[0]} • -{price} xu"


def forged(g):
    items = [i for gear in g["gear"] for i in gear if i] + g["bag"]
    return max((forge.meta(i).get("level", 0) for i in items), default=0)


FEATS = [
    ("Hạ 100.000 quái", lambda g: g["kills"], 100000, "Đồ tể"),
    ("Mở 1.000 rương", lambda g: g["tally"]["chests"], 1000, "Kẻ săn kho báu"),
    ("Rèn một món lên +30", forged, 30, "Thợ rèn huyền thoại"),
    ("Quay 100 lượt", lambda g: g["spins"], 100, "Con cưng vòng quay"),
    (
        "Mở đủ 8 tướng thường",
        lambda g: len([h for h in g["owned"] if h not in RARE]),
        8,
        "Thủ lĩnh",
    ),
    ("Thắng 100 boss", lambda g: g["tally"]["bosses"], 100, "Diệt boss"),
]
MEASURES = tuple(m for _, m, _, _ in FEATS)  # afk-core follows these six only


def feat(g, j):
    return _dispatch("feat", reference_feat, g, j)


def reference_feat(g, j):
    text, measure, goal, title = FEATS[j]
    done = min(goal, measure(g))
    if title in g["claimed"]:
        if g["frame"] == title:
            g["frame"] = ""
            return "Bỏ khung tên"
        g["frame"] = title
        return f"Dùng khung {framed(g, title)}"
    if done < goal:
        return f"Chưa xong • {done:,}/{goal:,}"
    g["claimed"].append(title)
    g["titles"].append(title)
    g["frame"] = g["frame"] or title
    return f"Thành tựu! Danh hiệu {title} ({bonus(*TITLES[title])}) và khung tên"


def framed(g, text):
    left, right = FRAMES.get(g.get("frame", ""), ("", ""))
    return f"{left}{text}{right}"


CURSOR = {}
LAST = []  # prizes of the last spin, for the wheel animation  # the activity panel's selected row, for previews


def every_skin(h):
    return [s for s in SKINS if s["hero"] == e.HERO[h]]


def skins_for(g, h):
    return [s for s in SKINS if s["hero"] == e.HERO[h] and s["id"] in g["skins"]]


def rows(g, m, h, *, wide=True):
    if m == "stars":
        return (
            "Tăng sao tướng",
            [
                f"{e.HERO[i]:6}  {'★' * g['stars'][i]}{'☆' * (MAX_STARS - g['stars'][i])}   {star_status(g, i)}"
                for i in e.owned(g)
            ]
            + [
                f"Đổi {OMNI_DUST} bụi → 1 mảnh vạn năng   (còn {omni_left(g)}/{OMNI_DAILY} lượt hôm nay)"
            ],
            [],
        )
    if m == "quest":
        q = quest(g)
        if not q:
            return "Thành tựu", ["Đã mở mọi tướng thường"], ["Tướng siêu hiếm chỉ có ở Vòng quay."]
        hero, text, done, goal = q
        size = 20
        fill = round(size * done / goal)
        state = "Enter nhận thưởng" if done >= goal else f"{done:,}/{goal:,}"
        later = [f"   {n} • {t}" for n, _, _, t in QUESTS[g["quest"]["step"] + 1 :]]
        return (
            "Thành tựu mở tướng",
            [f"Mở {e.HERO[hero]} ({e.ROLE[hero]}) • {text}"],
            [
                "━" * fill + "·" * (size - fill) + f"  {state}",
                "",
                "Tiếp theo:",
                *later,
                "Tướng siêu hiếm: Vòng quay.",
            ],
        )
    if m == "wheel":
        left = PITY - g["pity"]
        rare = ", ".join(e.HERO[r] for r in RARE if r not in g["owned"]) or "trùng → 10 mảnh"
        label, featured, weekly = week()
        names = ", ".join(SKINS[k]["name"] for k in featured)
        now = datetime.datetime.now().timestamp()
        double = "ĐANG x2 XU (cuối tuần)" if e.weekend(now) else "Cuối tuần x2 xu"
        return (
            f"Vòng quay • {g['coins']} Xu Thiên",
            ["Quay 1 lần • 1 xu", "Quay 10 lần • 10 xu"],
            [
                f"Bảo đảm tướng siêu hiếm trong {left} lượt nữa  ·  {rare}",
                "TỶ LỆ MỖI LƯỢT",
                *odds(wide),
                "Hết skin hợp lệ → 2 mảnh. Đủ thú hoặc danh hiệu → 3 mảnh.",
                f"{label.upper()}   ·   Skin nổi bật   {names}",
                f"Danh hiệu tuần   {weekly} ({bonus(*TITLES[weekly])})   ·   {double}",
                "Xu Thiên rơi 0.01% mỗi quái hạ được.",
            ],
        )
    if m == "shop":
        goods = shop(g)
        return (
            f"Cửa hàng xu • {g['coins']} Xu Thiên",
            [f"{label}  ·  {price} xu" for label, price, _ in goods],
            ["🔥 skin nổi bật tuần này giảm 1 xu.", "Tướng siêu hiếm chỉ có ở Vòng quay."],
        )
    if m == "feats":
        opts = []
        for text, measure, goal, title in FEATS:
            done = min(goal, measure(g))
            if title in g["claimed"]:
                state = "✓ khung đang dùng" if g["frame"] == title else "✓ Enter dùng khung"
            else:
                state = "Enter nhận" if done >= goal else f"{done:,}/{goal:,}"
            opts.append(f"{text:22} {title:19} {state}")
        return (
            "Thành tựu",
            opts,
            ["Thưởng: danh hiệu có chỉ số và khung tên ở màn chính, thẻ nhân vật."],
        )
    if m == "wardrobe":
        looks = every_skin(h)
        worn = e.appearance(g, h)
        opts = ["Mặc định" + ("  ✓ đang mặc" if worn is None else "")]
        for s in looks:
            if s["id"] not in g["skins"]:
                price = next((v for _, v, action in shop(g) if action == ("skin", s["id"])), None)
                where = "Vòng quay" if price is None else f"Cửa hàng {price} xu / Vòng quay"
                state = f"  🔒 {where}"
            else:
                state = "  ✓ đang mặc" if worn == s["id"] else ""
            opts.append(
                f"{s['name']:22} {SKIN_RARITY[s['rarity']]:9} {bonus(s['stat'], s['value']):14}{state}"
            )
        from afk_sh import battle_view

        at = CURSOR.get("j", 0)
        from afk_sh import chibi, forms

        if not g.get("_classic") and h < len(forms.NAMES):
            skin = looks[at - 1]["id"] if 0 < at <= len(looks) else None
            art = [row for row, _ in chibi.hero(h, skin, 0, 8)]
        else:
            art = battle_view.HEROES[h] if at == 0 or at > len(looks) else looks[at - 1]["sprite"]
        titles = [t for t in TITLES if t in available_titles(g)]
        return (
            f"Tủ đồ • {e.HERO[h]}",
            opts,
            [
                *[f"      {row}" for row in art],
                "Enter mặc cả hai · X chỉ đổi dáng · P xem · S sao · T bộ",
                f"Sao {'★' * g['stars'][h]}{'☆' * (MAX_STARS - g['stars'][h])}   "
                f"Mảnh {g['shards'][h]}/{SHARDS}   (+5% ATK và HP mỗi sao)",
                "Danh hiệu: "
                + (f"{g['title']} ({bonus(*TITLES[g['title']])})" if g["title"] in TITLES else "—"),
                f"Có {len(titles)} danh hiệu • M → Danh hiệu để đổi.",
            ],
        )
    raise KeyError(m)


def available_titles(g):
    from afk_sh import endgame

    return endgame.badges(g) + [t for t in g["titles"] if t not in endgame.badges(g)]


def act(g, m, j, h):
    if m == "stars":
        if j < 0 or j > len(e.owned(g)):
            return "Chọn tướng"
        if j == len(e.owned(g)):
            from afk_sh import ascend

            return ascend.trade_dust(g)
        return star_up(g, e.owned(g)[j])
    if m == "quest":
        return finish_quest(g)
    if m == "wheel":
        return spins(g, 1 if j == 0 else 10)
    if m == "shop":
        return buy(g, j, h)
    if m == "feats":
        return feat(g, j)
    if m == "wardrobe":
        return _dispatch("wardrobe", reference_wardrobe, g, j, h)
    raise KeyError(m)


def reference_wardrobe(g, j, h):
    looks = every_skin(h)
    if j and looks[j - 1]["id"] not in g["skins"]:
        return "Chưa có skin này • mua ở Cửa hàng xu hoặc quay Vòng quay"
    g.setdefault("appearance", {}).pop(str(h), None)
    g.get("uniform", {}).pop(str(h), None)
    g["skin"][h] = None if j == 0 else looks[j - 1]["id"]
    e.changed(g)
    return "Đã đổi skin • hiệu lực trận sau"
