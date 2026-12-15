"""Discrete encounters shared by the live game and offline catch-up."""

import json
import os
import random
import shutil
import time
from pathlib import Path

from afk_sh import arena, loot

HOME = Path(
    os.environ.get("AFK_HOME")
    or os.environ.get("TERMINUS_HOME")
    or os.environ.get("SHELLBOUND_HOME")
    or os.environ.get("ECLIPSE_HOME")
    or Path.home() / ".eclipse-idle"
)
from afk_sh import config, forge

if config.mod and not os.environ.get("AFK_HOME"):
    import hashlib

    HOME = HOME / "mods" / hashlib.sha256(Path(config.mod).read_bytes()).hexdigest()[:12]
SAVE = HOME / "party.json"

HERO = [h["name"] for h in config.heroes]
ROLE = [h["role"] for h in config.heroes]
BASE = [h["base"] for h in config.heroes]
TRAIT = [h["trait"] for h in config.heroes]
SLOT = ["Vũ khí", "Áo", "Nhẫn"]
NAMES = list(zip(*(h["items"] for h in config.heroes)))
RARITY = config.items["rarities"]
CHEST = config.items["chests"]
ZONE = [m["zone"] for m in config.monsters]
MONSTER = [m["name"] for m in config.monsters]
UNLOCK = [h["unlock"] for h in config.heroes]
DIFFICULTY = ["Normal", "Hard", "Nightmare", "Hell", "Abyss"]
RUNES = ["Vàng", "EXP", "Rương", "Giới hạn AFK", "Sức mạnh"]
PRIORITY = ["Cân bằng", "Vàng", "EXP", "Rương", "Ải cao nhất"]
CAP = 100


def additions():
    return dict(
        paths=[0] * len(HERO),
        presets=[None] * 4,
        auto_sets=False,
        difficulty=0,
        unlocked=0,
        depth=0,
        filter=3,
        records={},
        analytics=[],
        minutes=0.0,
        codex={},
        weekly="",
        dungeon=None,
        achievements=[],
        title="",
        vault="",
        rush=0,
        mirror="",
        hardcore=False,
        fallen=False,
        party_mode="manual",
        modheroes=HERO.copy(),
    )


def effective(g, s):
    return s + g["difficulty"] * 100 + g["depth"] * 100


def group(g, mode):
    if mode == 0 and g["priority"] == 1:
        mode = 2
    preset = g["presets"][mode] if g["auto_sets"] else None
    if preset and not (g["mission"] and g["mission"][0] in preset["team"]):
        return dict(g, **preset)
    return g


def activity_team(g, mode):
    return lineup(group(g, mode))


def extras():
    return dict(
        skills=[[0, 0] for _ in HERO],
        pets=[0, 0, 0],
        pet=-1,
        mission=None,
        book=[],
        tower=0,
        daily="",
        souls=0,
        record=0,
        cycles=0,
    )


def roster(g):
    return sum(max(g["record"], g["best"]) >= v for v in UNLOCK)


def cp(u):
    return round(10 * loot.rating(u))


def team_cp(g):
    return sum(cp(u) for u in lineup(g))


def discover(g, items):
    found = set(g["book"])
    for item in items:
        if item:
            found.add(item[0] * 3 + item[1])
    g["book"] = sorted(found)


def new():
    return dict(
        **extras(),
        **additions(),
        version=5,
        personal=[0] * len(HERO),
        peak=[1] * len(HERO),
        stamp=time.time(),
        gold=160,
        xp=90,
        dust=0,
        level=[1] * len(HERO),
        team=[0, 1, 2],
        gear=[[None] * 3 for _ in HERO],
        bag=[],
        chests={"1:0": 4, "1:1": 1},
        pending=empty(),
        runes=[0] * 5,
        frontier=1,
        stage=1,
        boss=False,
        auto=True,
        priority=0,
        waves=0,
        elapsed=0.0,
        kills=0,
        best=0,
        compact=False,
        recycle=False,
        gate=False,
        log=["Quà đầu game • 5 rương trong kho [I]"],
        seed=random.randrange(2**32),
        count=0,
    )


def empty():
    return dict(gold=0, xp=0, kills=0, chests={}, seconds=0)


def save(g):
    HOME.mkdir(parents=True, exist_ok=True)
    tmp = SAVE.with_suffix(".tmp")
    tmp.write_text(json.dumps(g, ensure_ascii=False), encoding="utf8")
    tmp.replace(SAVE)


def load():
    if not SAVE.exists():
        return new()
    g = json.loads(SAVE.read_text(encoding="utf8"))
    if g["version"] in (1, 2, 3, 4):
        backup = SAVE.with_name(f"party-v{g['version']}.json")
        if not backup.exists():
            shutil.copy2(SAVE, backup)
    migrate(g)
    return g


def migrate(g):
    if g["version"] in (1, 2):
        upgrade_old(g)
    if g["version"] == 3:
        g.update(additions())
        if g.get("snapshot"):
            g["snapshot"] = None
            g["elapsed"] = 0.0
        g["version"] = 4
        if g["best"] == 100:
            g["unlocked"] = 1
    if g["version"] == 4:
        g["personal"] = [0] * len(HERO)
        g["peak"] = list(g["level"])
        # Preserve specializations learned before level requirements existed.
        for preset in [g] + [p for p in g["presets"] if p]:
            for h, path in enumerate(preset["paths"]):
                if path:
                    g["peak"][h] = max(g["peak"][h], path * 3)
        g["version"] = 5
    if g["version"] != 5:
        raise ValueError("Unsupported save version")
    if g["modheroes"] != HERO:
        raise ValueError("Use the original mod and save profile")
    while len(g["level"]) < len(HERO):
        g["level"].append(1)
        g["gear"].append([None] * 3)
        g["skills"].append([0, 0])


def upgrade_old(g):
    if g["version"] == 1:
        upgrade_v1(g)
    if g["version"] != 2:
        return
    g.update(extras())
    g["record"] = g["best"]
    while len(g["gear"]) < len(HERO):
        g["gear"].append([None] * 3)
    g["level"].extend([1] * (len(HERO) - len(g["level"])))
    for row in g["gear"] + [g["bag"]]:
        discover(g, row)
    g["version"] = 3


def upgrade_v1(g):
    if g["version"] != 1:
        return
    rng = random.Random(g["seed"])
    for row in g["gear"] + [g["bag"]]:
        for item in row:
            loot.enrich(item, rng)
    g.update(version=2, elapsed=0.0, gate=False, waves=0)
    log(g, "Đã thêm dòng phụ • trận dở bắt đầu lại")


def log(g, msg):
    g["log"] = (g["log"] + [msg])[-5:]


def loot_count(p):
    return sum(p["chests"].values())


def chest(p, s, t, n=1, boss=False):
    k = f"{s}:{t}" + (":1" if boss else "")
    p["chests"][k] = p["chests"].get(k, 0) + n


def xp_limit(n):
    # Integer tenths allow a 30% share even for a single point of EXP.
    return 10 * max(15, round(15 * n**1.4 * (1 + max(0, n - 100) / 100) ** 1.6))


def xp_progress(g, h):
    return g["personal"][h] / xp_limit(g["level"][h])


def award(g, team, amount):
    active = {u.hero for u in team}
    gained = []
    for h in range(min(roster(g), len(g["level"]))):
        g["personal"][h] += amount * (10 if h in active else 3)
        old = g["level"][h]
        limit = xp_limit(old)
        while g["personal"][h] >= limit:
            g["personal"][h] -= limit
            g["level"][h] += 1
            limit = xp_limit(g["level"][h])
        if old != g["level"][h]:
            g["peak"][h] = max(g["peak"][h], g["level"][h])
            gained.append(f"{HERO[h]} Lv{g['level'][h]}")
    if gained:
        log(g, "Lên cấp • " + ", ".join(gained))
        if g["gate"] and g["auto"] and encounter(g, g["frontier"], True)["win"]:
            g["gate"] = False


def can_wear(g, i):
    return i[4] <= g["level"][i[0]] or forge.meta(i).get("attuned", False)


def unwear(g, i):
    if i:
        if not can_wear(g, i):
            forge.attach(i)
            forge.meta(i)["attuned"] = True
        g["bag"].append(i)


def cost(g, h):
    n = g["level"][h]
    return int(32 * n**1.42), int(15 * n**1.4)


def profile(g, h, item=None):
    return loot.unit(g, h, BASE, item)


def stats(g, h):
    u = profile(g, h)
    return u.atk, u.hp


def power(item):
    return item[3] if item else 0


def lineup(g):
    return tuple(profile(g, h) for h in g["team"])


def encounter(g, s=None, boss=None):
    active = s is None and boss is None
    s = g["stage"] if s is None else s
    boss = g["boss"] if boss is None else boss
    if active and g.get("snapshot"):
        team = tuple(arena.Unit(*u) for u in g["snapshot"])
    else:
        team = activity_team(g, 1 if boss else 0)
    return arena.fight(team, effective(g, s), boss, 0 if boss else g["count"] % 6)


def item_level(g, s):
    return effective(g, s)


def reward(g, s):
    a, b, c = g["runes"][:3]
    tier = g["difficulty"] + g["depth"]
    boost = 1 if not tier else 1.085 ** (100 - s) * (1 + (tier - 1) * 100 + s) ** 1.7
    return (
        round(
            7
            * boost
            * 1.085 ** (s - 1)
            * (1 + 0.12 * a + 0.05 * g["souls"] + 0.02 * (len(g["book"]) // 3))
        ),
        round(
            4
            * boost
            * 1.082 ** (s - 1)
            * (1 + 0.12 * b + 0.01 * sum(n >= 100 for n in g["codex"].values()))
        ),
        min(0.65, (0.085 + 0.003 * s) * (1 + 0.10 * c)),
    )


def rates(g, s):
    team = activity_team(g, 0)
    trials = [arena.fight(team, effective(g, s), False, k) for k in range(6)]
    if not all(t["win"] for t in trials):
        return [0, 0, 0]
    gold, xp, chance = reward(g, s)
    return [v * 360 / sum(t["duration"] for t in trials) for v in (gold, xp, chance * 0.95 + 0.05)]


def best_stage(g):
    top = g["frontier"]
    p = g["priority"]

    def score(s):
        a, b, c = rates(g, s)
        if not a:
            return (-1, s)
        return [(a * b * c) ** (1 / 3), a, b, c, s][p], s

    return max(range(1, top + 1), key=score)


def reset(g):
    g.pop("next_stage", None)
    g.update(snapshot=None, elapsed=0.0, waves=0, boss=False, stage=best_stage(g))


def challenge(g):
    if g["best"] == CAP:
        return "Đã chinh phục 100 ải!"
    if g["boss"]:
        return "Đang đấu boss"
    g.pop("next_stage", None)
    g.update(snapshot=None, stage=g["frontier"], boss=True, elapsed=0.0, waves=0, gate=False)
    return "Bắt đầu đấu boss"


def advance(g, seconds):
    if seconds <= 0 or g["fallen"]:
        return
    p = g["pending"]
    p["seconds"] += seconds
    if g["mission"]:
        g["mission"][1] = max(0, g["mission"][1] - seconds)
    g["elapsed"] += seconds
    e = encounter(g)
    while g["elapsed"] + 1e-7 >= e["duration"]:
        left = max(0.0, g["elapsed"] - e["duration"])
        g["snapshot"] = None
        s = g["stage"]
        from afk_sh import reports

        reports.record(g, e, s)
        if e["win"]:
            stat = g["analytics"][-1]
            multiplier = 6 if g["boss"] else 1
            gain = reward(g, s)
            stat["gold"] += gain[0] * multiplier
            stat["xp"] += gain[1] * multiplier
            stat["boxes"] += int(g["boss"])
            award(g, e["team"], gain[1] * multiplier)
        if not e["win"] and g["hardcore"]:
            g.update(fallen=True, elapsed=0.0)
            log(g, "Hardcore • Đội đã ngã xuống")
            return
        if g["boss"]:
            if e["win"]:
                if s == CAP:
                    g["unlocked"] = max(g["unlocked"], min(4, g["difficulty"] + 1))
                if s % 10 == 0:
                    prize = roll(
                        item_level(g, s),
                        4,
                        roster(g),
                        boss=True,
                        rng=random.Random(
                            f"{g['seed']}/{g['count']}/{g['cycles']}/{item_level(g, s)}"
                        ),
                    )
                    forge.meta(prize).update(unique=True, origin="Boss " + MONSTER[(s - 1) // 10])
                    g["bag"].append(prize)
                    discover(g, [prize])
                g["best"] = s
                g["record"] = max(s, g["record"])
                if s in UNLOCK:
                    log(g, "Mở tướng " + HERO[UNLOCK.index(s)])
                g["frontier"] = min(CAP, s + 1)
                chest(p, item_level(g, s), 4 if s % 10 == 0 else 3 if s % 5 == 0 else 1, boss=True)
                p["gold"] += gain[0] * 6
                p["xp"] += gain[1] * 6
                p["kills"] += 1
                g["kills"] += 1
                log(g, f"Thắng boss {s} • +1 rương" + (" • Phá đảo!" if s == CAP else ""))
            else:
                g["gate"] = True
                log(g, f"Boss {s} • {e['reason']} • farm lại, nâng đội để thử tiếp")
            if g["best"] == CAP and g["difficulty"] == 4:
                g.update(depth=g["depth"] + 1, best=0, frontier=1)
            reset(g)
            e = encounter(g)
        elif e["win"]:
            a, b, c = reward(g, s)
            p["gold"] += a
            p["xp"] += b
            killed = len(e["frames"][0].mobs)
            p["kills"] += killed
            g["kills"] += killed
            g["waves"] += 1
            g["count"] += 1
            rng = random.Random(g["seed"] + g["count"])
            if rng.random() < c or g["count"] % 20 == 0:
                tier = rng.choices(range(5), [740, 210, 43, 6, 1])[0]
                chest(p, item_level(g, s), tier)
                stat["boxes"] += 1
                if tier >= 2:
                    log(g, f"Nhặt rương {CHEST[tier]} ở ải {s}")
            g["stage"] = g.pop("next_stage", s)
            if g["auto"] and not g["gate"] and g["best"] < CAP and g["waves"] >= 5:
                challenge(g)
            e = encounter(g)
        else:
            g.update(stage=g.pop("next_stage", max(1, s - 1)), waves=0)
            e = encounter(g)
        g["elapsed"] = left
    if g["elapsed"] > 0:
        g["snapshot"] = e["team"]


def sync(g, now):
    dt = max(0, now - g["stamp"])
    advance(g, min(dt, 3600 * (12 + g["runes"][3])))
    g["stamp"] = max(g["stamp"], now)


def claim(g):
    p = g["pending"]
    g["gold"] += p["gold"]
    g["xp"] += p["xp"]
    for k, n in p["chests"].items():
        g["chests"][k] = g["chests"].get(k, 0) + n
    g["pending"] = empty()
    return f"+{p['gold']}G   +{p['xp']} EXP   +{loot_count(p)} rương"


def changed(g):
    g["gate"] = False
    if not g["boss"]:
        selected = best_stage(g)
        if selected != g["stage"]:
            if g["elapsed"] > 0:
                g["next_stage"] = selected
            else:
                reset(g)
        else:
            g.pop("next_stage", None)


def upgrade(g, h, many=False):
    n = 0
    while True:
        a, b = cost(g, h)
        if g["gold"] < a or g["xp"] < b:
            break
        g["gold"] -= a
        g["xp"] -= b
        g["level"][h] += 1
        n += 1
        if not many:
            break
    if n:
        g["peak"][h] = max(g["peak"][h], g["level"][h])
        changed(g)
    return f"{HERO[h]} +{n} cấp" if n else "Thiếu vàng hoặc EXP • C để nhận"


def rune(g, i):
    price = 6 * (g["runes"][i] + 1)
    if g["runes"][i] >= 12:
        return "Đã tối đa"
    if g["dust"] < price:
        return "Thiếu bụi • S trong túi để phân giải đồ yếu"
    g["dust"] -= price
    g["runes"][i] += 1
    changed(g)
    return RUNES[i] + " +1"


def drop_level(s, boss=False, rng=random):
    if boss and rng.random() < 0.2:
        return s + 5
    if s == 1 and not boss:
        return 1
    return rng.randint(max(1, s - 3), s + 3)


def roll(s, t, heroes=4, target=None, boss=False, rng=random):
    source = s
    if target is None:
        s = drop_level(s, boss, rng)
    h, slot = target if target is not None else (rng.randrange(heroes), rng.randrange(3))
    rarity = rng.choices(
        range(6),
        [
            [60, 28, 10, 2, 0, 0],
            [15, 42, 31, 10, 2, 0],
            [0, 10, 45, 35, 9, 1],
            [0, 0, 10, 50, 36, 4],
            [0, 0, 0, 15, 65, 20],
        ][t],
    )[0]
    scale = 1.062 ** (min(s, 100) - 1) * (1 + max(0, s - 100) * 0.11) ** 1.3
    value = max(1, round((2 + rarity * 2) * scale * rng.uniform(0.8, 1.2)))
    if slot == 2:
        value = round(3 * value**0.6)
    i = loot.enrich([h, slot, rarity, value, s], rng)
    forge.attach(i, CHEST[t] + " • " + ZONE[((source - 1) // 10) % 10])
    forge.meta(i)["source_level"] = source
    if boss:
        forge.meta(i)["origin"] = "Boss " + forge.meta(i)["origin"]
    return i


def label(i):
    h, slot, r, v, s = i[:5]
    v = forge.value(i)
    return (
        ("◇" if forge.protected(i) else "")
        + f"{HERO[h]:5} Lv{s:<3} {NAMES[slot][h]:13} {RARITY[r]:12} +{v * (6 if slot == 1 else 1)}"
        + [" ATK", " HP", "% ATK"][slot]
    )


def open_boxes(g, n):
    result = []
    for k in sorted(
        list(g["chests"]),
        key=lambda k: (int(k.split(":")[1]), int(k.split(":")[0]), len(k)),
        reverse=True,
    ):
        s, t, *boss = map(int, k.split(":"))
        count = min(g["chests"][k], n)
        for _ in range(count):
            result.append(roll(s, t, roster(g), boss=bool(boss)))
        g["chests"][k] -= count
        if not g["chests"][k]:
            del g["chests"][k]
        n -= count
        if not n:
            break
    discover(g, result)
    if g["recycle"]:
        keep = []
        for i in result:
            if keep_item(g, i):
                keep.append(i)
            else:
                g["dust"] += 1 + i[2] * 2
        g["bag"].extend(keep)
    else:
        g["bag"].extend(result)
    g["bag"].sort(key=lambda i: (i[2], power(i)), reverse=True)
    return sorted(result, key=lambda i: i[2], reverse=True)


def keep_item(g, i):
    return not can_wear(g, i) or forge.protected(i) or i[2] > g["filter"] or better(g, i)


def better(g, i):
    return (
        can_wear(g, i) and loot.rating(profile(g, i[0], i)) > loot.rating(profile(g, i[0])) + 1e-9
    )


def equip(g, index):
    i = g["bag"][index]
    if not can_wear(g, i):
        return f"{HERO[i[0]]} cần Lv{i[4]} • hiện Lv{g['level'][i[0]]}"
    g["bag"].pop(index)
    h, s = i[:2]
    old = g["gear"][h][s]
    unwear(g, old)
    g["gear"][h][s] = i
    changed(g)
    return label(i) + " • áp dụng trận sau"


def equip_best(g):
    keep = []
    n = 0
    # Select once per slot. Passive effects of identical types do not stack.
    choices = {}
    best = {}
    for i in g["bag"]:
        h, s = i[:2]
        if not can_wear(g, i):
            continue
        value = loot.rating(profile(g, h, i))
        if value > best.get((h, s), 0):
            best[h, s] = value
            choices[h, s] = i
    for i in g["bag"]:
        if choices.get(tuple(i[:2])) is not i:
            keep.append(i)
            continue
        h, s = i[:2]
        if better(g, i):
            old = g["gear"][h][s]
            if old:
                if not can_wear(g, old):
                    forge.attach(old)
                    forge.meta(old)["attuned"] = True
                keep.append(old)
            g["gear"][h][s] = i
            n += 1
        else:
            keep.append(i)
    g["bag"] = keep
    if n:
        changed(g)
    return f"Đã thay {n} món • áp dụng trận sau"


def salvage(g):
    keep = []
    dust = 0
    for i in g["bag"]:
        if keep_item(g, i):
            keep.append(i)
        else:
            dust += 1 + i[2] * 2
    g["bag"] = keep
    g["dust"] += dust
    return f"+{dust} bụi • giữ đồ mạnh, đồ bảo vệ và đồ ngoài bộ lọc"
