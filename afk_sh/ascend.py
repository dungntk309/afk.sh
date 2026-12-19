"""Breakthroughs every 10 levels, seals, rebirths and universal shards.

A hero levels on its own up to the next multiple of 10, then stops. Further EXP waits in
a held pool. At breakthrough at most one level is paid from it. Excess becomes shared EXP. The player breaks
through by hand: gold, region seals and, at the big milestones, element seals and
shards. Level 200 is the cap of Normal; past it a hero must be reborn, once per
difficulty, with soul gems from the stage 100 boss.

Region seals carry a star: the difficulty they dropped in. Stars must match the
milestone, so seals from easy stages never pay for hard milestones.
"""

import datetime

from afk_sh import engine as e

SEALS = ["Đồng", "Bạc", "Vàng", "Bạch kim"]
MARKS = ["Thánh", "Lửa", "Băng", "Sét"]  # by hero element: none, fire, ice, lightning
DAY_MARK = [1, 2, 3, 0, None, None, None]  # Monday..Sunday; None = player's choice
OMNI_DAILY = 5  # dust-for-shard trades a day
OMNI_DUST = 100

# Normal milestones; harder bands reuse the row at twice their offset.
GOLD = {
    10: 1_000, 20: 3_000, 30: 6_000, 40: 10_000, 50: 50_000,
    60: 60_000, 70: 85_000, 80: 115_000, 90: 150_000, 100: 300_000,
    110: 1_600_000, 120: 2_000_000, 130: 2_500_000, 140: 3_000_000, 150: 3_700_000,
    160: 4_400_000, 170: 5_000_000, 180: 5_600_000, 190: 6_000_000,
}  # fmt: skip
SEAL = {
    10: (0, 2), 20: (0, 3), 30: (0, 4), 40: (0, 5), 50: (0, 8), 60: (0, 6),
    70: (1, 3), 80: (1, 4), 90: (1, 5), 100: (1, 6), 110: (1, 7), 120: (1, 8),
    130: (2, 3), 140: (2, 4), 150: (2, 6), 160: (2, 7), 170: (2, 8), 180: (2, 9),
    190: (3, 5),
}  # fmt: skip
BIG = {50: (3, 10), 100: (5, 15), 150: (8, 20)}  # element seals, shards
# Rebirth r+1: gold, platinum seals, soul gems, element seals, shards
REBIRTH = [
    (15_000_000, 10, 20, 12, 50),
    (50_000_000, 20, 40, 16, 80),
    (150_000_000, 40, 80, 20, 120),
    (500_000_000, 80, 160, 24, 200),
]
REBIRTHS = len(REBIRTH)


def defaults():
    n = len(e.HERO)
    return dict(
        reborn=[0] * n,
        held=[0] * n,
        xp_tenths=0,
        seals={},
        marks=[0, 0, 0, 0],
        soul_gems={},
        omni=0,
        auto_omni=True,
        omni_day=["", 0],
        mark_pick=None,
        apex="",
    )


def normalise(g):
    """New fields, and old breakthroughs (Lv50/100/150) become 10-level milestones."""
    first = "reborn" not in g
    for key, value in defaults().items():
        g.setdefault(key, value)
    n = len(e.HERO)
    for key in ("reborn", "held"):
        g[key].extend([0] * (n - len(g[key])))
    if first:
        for h in range(n):
            level = g["level"][h]
            # Keep every level: grant the rebirths and milestones a hero is already past.
            g["reborn"][h] = min(REBIRTHS, max(0, (level - 1) // 100 - 1))
            g["breaks"][h] = max(0, (level - 1) // 10)


# ------------------------------------------------------------------ milestones
def gate(g, h):
    """The level a hero stops at until the next breakthrough."""
    return 10 * (g["breaks"][h] + 1)


def limit(g, h):
    r = g["reborn"][h]
    return None if r >= REBIRTHS else 200 + 100 * r


def band(m):
    """(star, offset) of milestone level m. Star 1 is Normal, 5 is Abyss."""
    if m <= 200:
        return 1, m
    star = min(5, (m - 1) // 100)
    offset = (m - 1) % 100 + 1
    return star, offset


def row(m):
    """Normal-equivalent milestone that sets the price."""
    star, offset = band(m)
    return m if star == 1 else min(190, 2 * offset)


def cleared(g, d):
    """Highest stage cleared at difficulty d."""
    if g["unlocked"] > d:
        return 100
    if g["difficulty"] == d:
        return g["best"] + (g["depth"] * 100 if d == 4 else 0)
    best, depth = g["records"].get(str(d), [0, 0])
    return best + (depth * 100 if d == 4 else 0)


def need_stage(m):
    """(difficulty, stage) that milestone m asks for."""
    star, offset = band(m)
    if star == 1:
        return 0, m // 2
    if star == 5:
        return 4, m - 500
    return star - 1, offset


def is_rebirth(g, h):
    cap = limit(g, h)
    return cap is not None and gate(g, h) >= cap


def big(m):
    if band(m)[0] == 5:
        return m % 50 == 0
    return row(m) in BIG


def seal_name(tier, star):
    return f"Huy hiệu {SEALS[tier]} ★{star}"


def element(h):
    from afk_sh import config

    return config.heroes[h].get("element", 0)


def cost(g, h):
    """What the next milestone of hero h asks for."""
    if e.arena.BACKEND in ("rust", "verify"):
        from afk_sh import native

        price = native.milestone(g["breaks"][h], g["reborn"][h])
        if price is not None:
            if e.arena.BACKEND == "verify" and price != reference_cost(g, h):
                raise AssertionError(f"afk-core breakthrough mismatch for hero {h}")
            return price.copy()
    return reference_cost(g, h)


def reference_cost(g, h):
    m = gate(g, h)
    star, _ = band(m)
    out = dict(level=m, star=star, kind="break", shards=0, mark=0, gems=0)
    if is_rebirth(g, h):
        r = g["reborn"][h]
        gold, plat, gems, marks, shards = REBIRTH[r]
        out.update(kind="rebirth", gold=gold, seal=(3, star, plat), gems=gems)
        out.update(mark=marks, shards=shards, stage=(r, 100))
        return out
    n = row(m)
    tier, count = SEAL[n]
    scale = 4 ** (star - 1)
    out.update(gold=GOLD[n] * scale, seal=(tier, star, count), stage=need_stage(m))
    if big(m):
        marks, shards = BIG.get(n, (8, 30))
        out.update(mark=marks, shards=shards)
    return out


def omni_label(g):
    mode = "BẬT" if g.get("auto_omni", True) else "TẮT"
    return f"Vạn năng {g['omni']}  [U] Tự bù {mode}"


def toggle_omni(g):
    return _dispatch("toggle_omni", reference_toggle_omni, g)


def reference_toggle_omni(g):
    g["auto_omni"] = not g.get("auto_omni", True)
    return omni_label(g) + " · chỉ khi đột phá hoặc trùng sinh"


def shards_of(g, h):
    return g["shards"][h] + (g["omni"] if g.get("auto_omni", True) else 0)


def missing(g, h):
    """Readable list of what is still short for the next milestone."""
    c = cost(g, h)
    out = []
    if g["level"][h] < c["level"]:
        out.append(f"đạt Lv{c['level']}")
    d, s = c["stage"]
    if cleared(g, d) < s:
        out.append(f"qua ải {s} {e.DIFFICULTY[d]}")
    if g["gold"] < c["gold"]:
        out.append(f"{c['gold'] - g['gold']:,} vàng")
    tier, star, n = c["seal"]
    have = g["seals"].get(f"{tier}:{star}", 0)
    if have < n:
        out.append(f"{n - have} {seal_name(tier, star)}")
    if c["mark"]:
        k = element(h)
        if g["marks"][k] < c["mark"]:
            out.append(f"{c['mark'] - g['marks'][k]} Tinh chất {MARKS[k]}")
    if c["shards"] and shards_of(g, h) < c["shards"]:
        out.append(f"{c['shards'] - shards_of(g, h)} mảnh")
    if c["gems"]:
        have = g["soul_gems"].get(str(c["star"]), 0)
        if have < c["gems"]:
            out.append(f"{c['gems'] - have} Hồn Tinh ★{c['star']}")
    return out


def spend_shards(g, h, n):
    if not 0 <= n <= shards_of(g, h):
        raise ValueError("Không đủ mảnh được phép sử dụng")
    own = min(n, g["shards"][h])
    g["shards"][h] -= own
    g["omni"] -= n - own


def _dispatch(name, reference, g, *args):
    if e.arena.BACKEND == "python":
        return reference(g, *args)
    from afk_sh import native

    return native.dispatch(name, reference, g, *args)


def advance(g, h):
    """Break through (or be reborn) if everything is there."""
    return _dispatch("ascend", reference_advance, g, h)


def reference_advance(g, h):
    if h not in g["owned"]:
        return "Chưa mở tướng này"
    lack = missing(g, h)
    if lack and g["breaks"][h] and not waiting(g, h):
        return f"{e.HERO[h]} đã qua mốc Lv{gate(g, h) - 10} · Tích EXP lên Lv{g['level'][h] + 1} · Mốc tiếp theo Lv{gate(g, h)}"
    if lack:
        return "Thiếu: " + ", ".join(lack)
    c = cost(g, h)
    tier, star, n = c["seal"]
    g["gold"] -= c["gold"]
    g["seals"][f"{tier}:{star}"] -= n
    if c["mark"]:
        g["marks"][element(h)] -= c["mark"]
    if c["shards"]:
        spend_shards(g, h, c["shards"])
    if c["gems"]:
        g["soul_gems"][str(c["star"])] -= c["gems"]
    g["breaks"][h] += 1
    if c["kind"] == "rebirth":
        g["reborn"][h] += 1
        g["souls"] += 2 * g["reborn"][h]
        msg = f"✦ {e.HERO[h]} TRÙNG SINH {g['reborn'][h]} · giới hạn Lv{limit(g, h) or '∞'}"
    else:
        msg = f"{e.HERO[h]} đột phá Lv{c['level']}"
    old = g["level"][h]
    shared = release(g, h)
    if g["level"][h] != old:
        msg += f" → Lv{g['level'][h]}"
    else:
        msg += f" · đã mở tới Lv{gate(g, h)} · EXP lên Lv{old + 1} {100 * g['personal'][h] // e.xp_limit(old)}%"
    if shared:
        msg += f" · +{shared:,} EXP chung"
    from afk_sh import kits

    kits.auto(g, h)
    e.changed(g)
    e.log(g, msg)
    return msg


# ------------------------------------------------------------------ EXP
def hold_cap(g, h):
    level = g["level"][h]
    return sum(e.xp_limit(n) for n in range(level, level + 10))


def climb(g, h):
    """Turn personal EXP into levels up to the gate. Returns levels gained."""
    if e.arena.BACKEND in ("rust", "verify"):
        from afk_sh import native

        return native.climb(g, h, reference_climb)
    return reference_climb(g, h)


def reference_climb(g, h):
    stop = gate(g, h)
    old = g["level"][h]
    need = e.xp_limit(g["level"][h])
    while g["personal"][h] >= need and g["level"][h] < stop:
        g["personal"][h] -= need
        g["level"][h] += 1
        need = e.xp_limit(g["level"][h])
    if g["level"][h] >= stop and g["personal"][h]:
        room = max(0, hold_cap(g, h) - g["held"][h])
        keep = min(room, g["personal"][h])
        g["held"][h] += keep
        share_exp(g, g["personal"][h] - keep)
        g["personal"][h] = 0
    return g["level"][h] - old


def share_exp(g, tenths):
    """Keep fractional reserve-hero rewards across conversions and save reloads."""
    whole, g["xp_tenths"] = divmod(tenths + g.get("xp_tenths", 0), 10)
    g["xp"] += whole
    return whole


def release(g, h):
    """Use at most one level of banked EXP, including banks from older saves."""
    available = g["personal"][h] + g["held"][h]
    need = e.xp_limit(g["level"][h])
    g["held"][h] = 0
    g["personal"][h] = min(need, available)
    if climb(g, h):
        g["peak"][h] = max(g["peak"][h], g["level"][h])
    return share_exp(g, max(0, available - need))


def waiting(g, h):
    """True when a hero sits at its gate."""
    return g["level"][h] >= gate(g, h)


def bonus(g, h):
    """Stat multiplier from milestones and rebirths."""
    n = g["breaks"][h]
    bigs = sum(1 for k in range(1, n + 1) if big(10 * k))
    return 1 + 0.05 * n + 0.05 * bigs + 0.2 * g["reborn"][h]


def skill_points(g, h):
    n = g["breaks"][h]
    return n + 2 * sum(1 for k in range(1, n + 1) if big(10 * k))


# ------------------------------------------------------------------ drops
def region(stage):
    return min(3, (max(1, stage) - 1) // 30)


def star_now(g):
    return min(5, g["difficulty"] + 1)


def add_seal(g, tier, star, n=1):
    key = f"{tier}:{star}"
    g["seals"][key] = g["seals"].get(key, 0) + n
    return f"+{n} {seal_name(tier, star)}"


def add_mark(g, k, n=1):
    g["marks"][k] += n
    return f"+{n} Tinh chất {MARKS[k]}"


def add_omni(g, n):
    g["omni"] += n
    return f"+{n} mảnh vạn năng"


def add_gems(g, star, n):
    g["soul_gems"][str(star)] = g["soul_gems"].get(str(star), 0) + n
    return f"+{n} Hồn Tinh ★{star}"


def wave_chance(stage):
    """Region seal chance per cleared wave, higher deeper into the region."""
    pos = (max(1, stage) - 1) % 30
    return 0.002 * (1 + pos / 10)


def on_wave(g, stage, rng):
    if rng.random() < wave_chance(stage):
        award_wave_seal(g, stage)


def award_wave_seal(g, stage):
    e.log(g, f"◈ Nhặt {add_seal(g, region(stage), star_now(g))[1:]} ở ải {stage}")


def on_boss(g, stage):
    got = add_seal(g, region(stage), star_now(g), 2 if stage % 10 == 0 else 1)
    if stage % 10 == 0:
        got += " · " + add_omni(g, 3)
    e.log(g, f"◈ Boss ải {stage}: {got}")


def today_mark(g, day=None):
    """Element seal of the daily boss today, or the player's pick on free days."""
    day = day or datetime.date.today()
    k = DAY_MARK[day.weekday()]
    if k is not None:
        return k, False
    pick = g.get("mark_pick")
    if pick is None:
        team = [h for h in g["team"] if h >= 0]
        pick = element(team[0]) if team else 0
    return pick, True


def omni_left(g):
    day = datetime.date.today().isoformat()
    used = g["omni_day"][1] if g["omni_day"][0] == day else 0
    return OMNI_DAILY - used


def trade_dust(g):
    return _dispatch("trade_dust", reference_trade_dust, g)


def reference_trade_dust(g):
    if omni_left(g) <= 0:
        return f"Hết lượt đổi hôm nay ({OMNI_DAILY}/{OMNI_DAILY})"
    if g["dust"] < OMNI_DUST:
        return f"Cần {OMNI_DUST} bụi"
    day = datetime.date.today().isoformat()
    used = g["omni_day"][1] if g["omni_day"][0] == day else 0
    g["omni_day"] = [day, used + 1]
    g["dust"] -= OMNI_DUST
    return add_omni(g, 1) + f" · còn {omni_left(g)} lượt"


def stock(g):
    """One line of everything breakthrough-related the player owns."""
    seals = [
        f"{SEALS[int(k[0])]}★{k[2]} {v}"
        for k, v in sorted(g["seals"].items(), key=lambda x: (x[0][2], x[0][0]))
        if v
    ]
    marks = [f"{MARKS[k]} {v}" for k, v in enumerate(g["marks"]) if v]
    gems = [f"Hồn Tinh★{k} {v}" for k, v in sorted(g["soul_gems"].items()) if v]
    return seals, marks, gems


# ------------------------------------------------------------------ apex boss
def apex_open(g):
    return g["unlocked"] >= 1


def apex_done(g):
    return g.get("apex") == datetime.date.today().isoformat()


def apex(g, j, battles=None):
    """Daily fight with the stage 100 boss of a cleared difficulty: soul gems."""
    if e.arena.BACKEND == "python":
        return reference_apex(g, j, battles)
    from afk_sh import native

    return native.dispatch("apex", reference_apex, g, j, battles, wire=(j,), battles=battles)


def reference_apex(g, j, battles=None):
    from afk_sh import arena

    if not apex_open(g):
        return "Mở khi phá ải 100 Normal"
    if apex_done(g):
        return "Đã đánh hôm nay · quay lại ngày mai"
    d = min(j, g["unlocked"] - 1)
    s = 100 + d * 100
    day = datetime.date.today().toordinal()
    a = arena.fight(e.activity_team(g, 1), s, True, day)
    if battles is not None:
        battles.append((f"Boss ải 100 · {e.DIFFICULTY[d]}", s, True, a))
    if not a["win"]:
        return f"Thua · {a['reason']} · thử lại được"
    g["apex"] = datetime.date.today().isoformat()
    n = 1 + (g["count"] % 2)
    parts = [add_gems(g, d + 1, n), add_seal(g, 3, d + 1)]
    return "Hạ boss ải 100 · " + " · ".join(parts)
