"""Immutable combat timelines, replayed identically online and offline."""

import math
import os
import sys
from functools import lru_cache
from pathlib import Path
from random import Random
from typing import NamedTuple

from afk_sh import config, tactics


class Unit(NamedTuple):
    hero: int
    atk: int
    hp: int
    speed: float
    crit: int
    bonus: int
    guard: int
    drain: int
    boss: int
    haste: int
    evade: int
    echo: bool
    ward: bool
    rage: bool
    path: int = 0  # unused since save version 8; kept so old snapshots still load
    pierce: int = 0  # ignores enemy armour
    block: int = 0  # chance to halve a hit
    regen: int = 0  # % max HP healed on each own action
    resist: int = 0  # cuts burn, thorns and frost
    elem: int = 0  # % elemental damage
    element: int = 0  # 0 none, 1 fire, 2 ice, 3 lightning
    skill: int = 1  # unused since save version 8
    acts: tuple = ()  # equipped actives: (name, cd, mult, target, hits, elem, fx pairs)
    spec: tuple = ()  # passive specials: (key, value) pairs


def frozen(x):
    """JSON turns tuples into lists; units must be hashable again for the fight cache."""
    return tuple(frozen(v) for v in x) if isinstance(x, list) else x


def revive_unit(values):
    return Unit(*[frozen(v) for v in values])


class Frame(NamedTuple):
    at: float
    hp: tuple
    mobs: tuple
    mana: tuple
    actor: int
    hits: tuple
    skill: str
    phase: int
    effects: tuple = ()
    triggers: tuple = ()  # (kind, owner slot, affected slot), render only


ELEMENTS = ["—", "Lửa", "Băng", "Sét"]
WEAK = [1, 3, 2, 3, 1, 3, 1, 2, 2, 2]  # element each zone is weak to
RESIST = [2, 1, 3, 2, 3, 1, 2, 3, 1, 3]  # element each zone's boss resists
ELITES = ["Giáp dày", "Gai", "Nhanh", "Tái sinh", "Thợ săn", "Cuồng huyết", "Kháng phép"]


# Boss HP and attack multipliers, relative to the campaign at the same stage.
DAILY = ((3.0, 1.6), (6.0, 2.2), (10.0, 3.0))


def hardness(stage):
    """Ramp up from the second zone, then again after stage 60."""
    return 1.018 ** max(0, min(stage, 45) - 15) * 1.036 ** max(0, min(stage, 100) - 60)


HP_MULT = ATK_MULT = None  # overrides for calibration tools


def toughness(stage, boss=True):
    """(HP, attack) multipliers of enemies at a stage.

    Measured so that a party at Lv = 2 × stage in Rare/Epic gear of that stage needs about
    20 s for the boss. Heroes outgrow enemies most in the early and middle game, so the
    multiplier is largest there and fades towards stage 100. Waves get the square root,
    so farming stays brisk while bosses become real walls.
    """
    if HP_MULT is not None:
        return HP_MULT, ATK_MULT
    s = min(stage, 100)
    # New players have no gear: start at 1 and ramp up to 48 by stage 25.
    ramp = 1 + 47 * min(1.0, (s - 1) / 24) ** 1.5
    mult = ramp * math.exp(-0.026 * max(0, s - 30))
    if not boss:
        mult = mult**0.5
    return mult, mult * 0.8


def elite_of(stage, variant):
    """Every fifth normal wave has one elite: 3× HP and an affix. -1 means none."""
    if stage < 10 or (stage + variant) % 5:
        return -1
    return Random(stage * 1301 + variant).randrange(len(ELITES))


# Each stage boss has a trait chosen by its place in the zone: (stage - 1) % 10.
TRAITS = [
    "Không đặc tính",
    "Gai: phản 8% sát thương nhận",
    "Hung tợn: đòn đánh +25%",
    "Thiêu đốt: mỗi đòn đốt cả đội 3% HP",
    "Thủ lĩnh: +20% HP, đánh nhanh hơn",
    "Bóng ma: né 18% đòn đánh",
    "Cổ đại: giảm 20% sát thương nhận",
    "Huyết nguyệt: hút 40% sát thương gây ra",
    "Băng giá: làm chậm đội 15%",
    "Chúa tể: nổi giận ở 70% HP, đòn +15%",
]


def kit(u):
    return config.heroes[u.hero]["kit"]


# Prefer a bundled library, then a source build.
_CORE = Path(__file__).resolve().parents[1] / "core"
CORE_LIB = _CORE / "target/release" / {
    "darwin": "libafk_core.dylib",
    "win32": "afk_core.dll",
}.get(sys.platform, "libafk_core.so")
_BUNDLED = Path(__file__).resolve().parent / "bin" / CORE_LIB.name
if _BUNDLED.is_file():
    CORE_LIB = _BUNDLED
BACKEND = os.getenv("AFK_CORE") or (
    "rust" if CORE_LIB.is_file() and (CORE_LIB == _BUNDLED or (_CORE / "Cargo.toml").is_file()) else "python"
)


@lru_cache(1024)
def fight(team, stage, boss, variant, *, tower=False, start_hp=(), rule="", daily_tier=0):
    args = (team, stage, boss, variant)
    options = dict(tower=tower, start_hp=start_hp, rule=rule, daily_tier=daily_tier)
    if BACKEND in ("rust", "verify"):
        from afk_sh import native

        result = native.fight(*args, **options)
        if BACKEND == "verify":
            expected = reference_fight(*args, **options)
            if result != expected:
                keys = [k for k in expected if result.get(k) != expected[k]]
                raise AssertionError(f"afk-core mismatch at stage {stage}, variant {variant}: {keys}")
        return result
    return reference_fight(*args, **options)


def reference_fight(team, stage, boss, variant, *, tower=False, start_hp=(), rule="", daily_tier=0):
    rng = Random(stage * 337 + variant)
    scale = 1.071 ** (min(stage, 100) - 1) * (1 + max(0, stage - 100) * 0.12) ** 2
    scale *= hardness(stage)
    difficulty = min(4, (stage - 1) // 100)
    if boss:
        scale *= config.monsters[((stage - 1) // 10) % 10]["boss"]
    elite = 1.24 if stage % 10 == 0 else 1.12 if stage % 5 == 0 else 1
    count = 1 if boss else 3 + (stage - 1 + variant) % 6
    trait = (stage - 1) % 10 if boss else 0
    scale_hp = 1.2 if trait == 4 else 1.0
    daily_attack = 1
    if daily_tier:
        daily_hp, daily_attack = DAILY[daily_tier - 1]
        scale_hp *= daily_hp
    health = list(start_hp) if start_hp else [u.hp for u in team]
    if rule == "sương":
        team = tuple(u._replace(speed=u.speed * 0.85) for u in team)
    if rule == "thép":
        scale *= 1.18
    tough_hp, tough_atk = toughness(stage, boss)
    scale_hp *= tough_hp
    mobs = (
        [round(scale * 460 * elite * scale_hp)]
        if boss
        else [
            max(1, round(146 * scale * tough_hp / count * rng.uniform(0.84, 1.16)))
            for _ in range(count)
        ]
    )
    champion = -1 if boss else elite_of(stage, variant)
    if champion >= 0:
        mobs[0] *= 3
    resist = RESIST[((stage - 1) // 10) % 10] if boss and stage >= 20 else 0
    mana = [0] * 3
    phase = 1
    spec = [dict(u.spec) for u in team]

    def frame(t, actor=-1, hits=(), skill="", triggers=()):
        return Frame(
            t,
            tuple(health),
            tuple(mobs),
            tuple(mana),
            actor,
            tuple(hits),
            skill,
            phase,
            tuple(ice),
            tuple(triggers),
        )

    ice = [0] * count
    rage = 0.7 if trait == 9 else 0.5

    def stall(j, ticks):
        """Stun and freeze push an enemy's next turn back. Bosses resist: a third of the
        delay, and never more than 1.5 s past now, so a party cannot lock them."""
        if boss:
            pushed = clock[j + 3] + round(ticks * 0.35)
            clock[j + 3] = max(clock[j + 3], min(pushed, tick + 15))
        else:
            clock[j + 3] += round(ticks)
    weak = WEAK[((stage - 1) // 10) % 10]
    armour = (10 if boss else 0) + (20 if trait == 6 else 0) + (30 if champion == 0 else 0)
    aura = [(0, 0)] * count
    dots = {}
    shield = 0
    buff = [0, 0]  # until tick, % ATK
    marked = [0] * count
    mark_amount = [0] * count
    taunt = [-1, 0]  # hero, until tick
    undying = [bool(s.get("undying")) for s in spec]
    used_revive = set()
    pet_ready = any(s.get("pet_aid") for s in spec)
    frames = [frame(0)]
    # Reaction labels can replace Frame.skill. Preserve the original cast for visuals.
    casts = {}
    clock = [5, 7, 9] + [14 + 3 * j for j in range(count)]
    for i in range(3):
        if not health[i]:  # empty team slot
            clock[i] = 999
    ready = [[0] * len(u.acts) for u in team]
    turn = [0] * 3
    attacks = [0] * 3
    limit = 200 if rule == "đua" else 300 if boss else 180
    # Only tower milestones change the attack pattern. The normal campaign stays identical.
    # tower is True or the floor number, which can differ from the stage it fights like.
    floor = stage if tower is True else tower
    milestone = tower and boss and floor % 5 == 0
    charged = False
    while any(health) and any(mobs):
        tick = min(min(clock), min((entry[0] for entry in dots.values()), default=999))
        if tick > limit:
            break
        due = next((key for key, entry in dots.items() if entry[0] == tick), None)
        if due:
            i, j, tag = due
            _, damage, remaining = dots.pop(due)
            if mobs[j]:
                dmg = min(mobs[j], damage)
                mobs[j] -= dmg
                if not mobs[j]:
                    clock[3 + j] = 999
                elif remaining > 1:
                    dots[due] = (tick + 10, damage, remaining - 1)
                if boss and mobs[0] <= frames[0].mobs[0] * rage:
                    phase = 2
                frames.append(frame(tick / 10, i, [(j + 3, -dmg, "")], tag))
            continue
        triggers = []
        source = clock.index(tick)
        hits = []
        skill = ""
        if source < 3:
            u = team[source]
            h = kit(u)
            mine = spec[source]
            if trait == 8 and u.resist:
                triggers.append(("resist", source, source))
            slow = 1 + 0.15 * (1 - u.resist / 100) if trait == 8 else 1
            clock[source] += max(3, round(10 / u.speed * slow))
            attacks[source] += 1
            gain = [34, 25, 34, 50, 25, 34, 34, 34][h] * (1 + mine.get("focus", 0) / 100)
            mana[source] = min(100, mana[source] + round(gain))
            act = None
            if mana[source] >= 100 and u.acts:
                pick = tactics.skill_pick(
                    u,
                    mine,
                    turn[source],
                    ready[source],
                    tick,
                    health,
                    team,
                    mobs,
                    frames[0].mobs,
                    boss,
                )
                if pick is not None:
                    act = u.acts[pick]
                    turn[source] = pick + 1
                    mana[source] = 0
                    ready[source][pick] = tick + round(act[1] * (1 - u.haste / 100))
                    skill = act[0]
                    casts[len(frames)] = (skill, act[5] or u.element)
            cast = act is not None
            fx = dict(act[6]) if cast else {}

            def heal(j, n, hits=hits):
                change = min(team[j].hp - health[j], round(n * 0.8) if difficulty >= 2 else n)
                if change > 0:
                    health[j] += change
                    hits.append((j, change, "+"))

            friends = [j for j, v in enumerate(health) if v]
            if u.regen and health[source] < u.hp:
                heal(source, round(u.hp * u.regen / 100))
            if h == 3 and not cast:  # the priest's attack heals the weakest friend
                heal(min(friends, key=lambda i: health[i] / team[i].hp), round(u.atk * 1.4))
            if cast:
                if fx.get("shield"):
                    shield = max(shield, tick + round(fx["shield"]))
                if fx.get("buff"):
                    buff = [tick + 30, max(buff[1] if buff[0] > tick else 0, fx["buff"])]
                if fx.get("taunt"):
                    taunt = [source, tick + round(fx["taunt"])]
                if fx.get("mana"):
                    for j in friends:
                        if j != source:
                            mana[j] = min(100, mana[j] + round(fx["mana"]))
                if fx.get("revive") and act[0] not in used_revive and 0 in health[: len(team)]:
                    dead = [k for k in range(3) if team[k].hp and not health[k]]
                    if dead:
                        k = dead[0]
                        health[k] = max(1, round(team[k].hp * min(1, fx["revive"])))
                        clock[k] = tick + 5
                        hits.append((k, health[k], "+"))
                        used_revive.add(act[0])
                if fx.get("heal"):
                    for j in [j for j, v in enumerate(health) if v]:
                        heal(j, round(u.atk * fx["heal"]))
                if fx.get("summon"):
                    key = (source, 0, "Linh hồn")
                    dots[key] = (tick + 6, max(1, round(u.atk * 0.6)), round(fx["summon"]))
            living = [j for j, v in enumerate(mobs) if v]
            if cast and not act[2]:
                targets = []
            elif cast:
                shape = act[3]
                if shape == "all":
                    targets = list(living)
                elif shape == "two":
                    targets = living[:2]
                elif shape.startswith("rand"):
                    n = int(shape[4:])
                    targets = [living[rng.randrange(len(living))] for _ in range(n)]
                else:
                    targets = living[:1]
                targets = targets * max(1, act[4])
            else:
                targets = living[:2] if h == 2 else living[:1]
                if mine.get("double") and rng.randrange(100) < mine["double"]:
                    targets = targets + living[:1]
                    if u.hero == 1:
                        triggers.append(("iris-double", source, source))
            if u.echo and attacks[source] % 4 == 0 and living:
                targets = targets + [living[0]]
                skill += " ✦"
            element = (act[5] or u.element) if cast else u.element
            for j in targets:
                if not mobs[j]:
                    if not any(mobs):
                        break
                    j = next(k for k, v in enumerate(mobs) if v)
                if trait == 5 and rng.randrange(100) < 18:
                    hits.append((3 + j, 0, "MISS"))
                    continue
                critical = rng.randrange(100) < u.crit
                amount = u.atk
                if buff[0] > tick:
                    amount *= 1 + buff[1] / 100
                gap = max(0, armour - u.pierce - (fx.get("pierce", 0) if cast else 0))
                previous, until = aura[j]
                if element and previous and previous != element and tick <= until:
                    pair = previous + element
                    if pair == 3:
                        amount *= 1.35
                        skill = "Sốc nhiệt"
                        if u.hero == 1:
                            triggers.append(("iris-thermal", source, j + 3))
                    elif pair == 4:
                        gap = max(0, gap - 20)
                        skill = "Phá giáp"
                        if u.hero == 1:
                            triggers.append(("iris-break", source, j + 3))
                    else:
                        clock[j + 3] += 4
                        skill = "Tê cóng"
                        if u.hero == 1:
                            triggers.append(("iris-chill", source, j + 3))
                    aura[j] = (0, 0)
                elif element:
                    aura[j] = (element, tick + 20)
                amount *= 1 - gap / 100
                if champion == 6 and not j and element:
                    amount *= 0.6
                if element:
                    amount *= (1.25 if element == weak else 1) * (1 + u.elem / 100)
                    if element == resist:
                        amount *= 0.6
                elif u.elem:
                    amount *= 1 + u.elem / 200
                if h == 1 and boss:
                    amount *= 1.55
                if difficulty >= 3 and not critical:
                    amount *= 0.82
                if boss:
                    amount *= 1 + u.boss / 100
                if marked[j] > tick:
                    amount *= 1 + mark_amount[j] / 100
                if ice[j] > tick and h in (0, 1, 4, 6):
                    amount *= 2.5
                    ice[j] = 0
                    skill = "Vỡ băng"
                    if u.hero == 1:
                        triggers.append(("iris-shatter", source, j + 3))
                low = mobs[j] * 100 <= frames[0].mobs[j] * 35
                if h == 4 and low:
                    amount *= 2
                if mine.get("execute") and mobs[j] * 100 <= frames[0].mobs[j] * 30:
                    amount *= 1 + mine["execute"] / 100
                    if u.hero == 1:
                        triggers.append(("iris-execute", source, j + 3))
                if h == 6:
                    amount *= 2 - health[source] / u.hp
                missing = 1 - health[source] / u.hp
                if mine.get("fury"):
                    amount *= 1 + mine["fury"] / 100 * missing * 2
                if cast:
                    amount *= act[2]
                    if fx.get("lowhp"):
                        amount *= 1 + fx["lowhp"] * missing
                    if fx.get("execute") and mobs[j] * 100 <= frames[0].mobs[j] * fx["execute"]:
                        amount *= 2
                        if u.hero == 1:
                            triggers.append(("iris-fatal", source, j + 3))
                    turn_before = clock[j + 3]
                    if fx.get("stun"):
                        stall(j, fx["stun"])
                    if fx.get("freeze"):
                        stall(j, fx["freeze"] / 2)
                        ice[j] = tick + round(fx["freeze"])
                    if u.hero == 1 and (fx.get("stun") or fx.get("freeze")):
                        # Keep the actual delay after the boss cap, even when zero.
                        delay = clock[j + 3] - turn_before
                        if boss:
                            triggers.append(("iris-resist", source, j + 3))
                        triggers.extend(("iris-delay", source, j + 3) for _ in range(min(delay, 32)))
                    if fx.get("mark"):
                        marked[j] = tick + 30
                        mark_amount[j] = max(mark_amount[j], fx["mark"])
                for tag, name in (("burn", "Cháy"), ("poison", "Độc"), ("bleed", "Chảy máu")):
                    share = fx.get(tag, 0) if cast else 0
                    if not cast and mine.get("venom"):
                        share, name = mine["venom"] / 100, "Cháy" if element == 1 else name
                        if tag != "burn":
                            continue
                    if share:
                        key = (source, j, name)
                        when, old, _ = dots.get(key, (tick + 10, 0, 0))
                        stack = old if tag == "poison" else 0
                        dots[key] = (when, max(1, min(u.atk * 3, round(u.atk * share) + stack)), 3)
                if critical:
                    amount *= 1.5 + u.bonus / 100
                if u.rage and health[source] * 2 < u.hp:
                    amount *= 1.4
                dmg = min(mobs[j], max(1, round(amount)))
                mobs[j] -= dmg
                hits.append((3 + j, -dmg, "!" if critical else ""))
                if not mobs[j]:
                    clock[3 + j] = 999
                    if mine.get("onkill"):
                        before = health[source]
                        heal(source, round(u.hp * mine["onkill"] / 100))
                        if health[source] > before:
                            triggers.append(("onkill", source, source))
                if (trait == 1 or champion == 1 and j == 0) and health[source] > 1:
                    if u.resist:
                        triggers.append(("resist", source, source))
                    thorn = min(
                        health[source] - 1, max(1, round(dmg * 0.08 * (1 - u.resist / 100)))
                    )
                    health[source] -= thorn
                    hits.append((source, -thorn, ""))
                drain = u.drain + (15 if h == 5 else 0) + (fx.get("drain", 0) if cast else 0)
                if drain:
                    heal(source, round(dmg * drain / 100))
            if boss and phase == 1 and mobs[0] <= frames[0].mobs[0] * rage:
                phase = 2
                clock[3] = min(clock[3], tick + 6)
            if boss and phase == 2 and stage >= 30 and mobs[0] * 4 <= frames[0].mobs[0]:
                phase = 3
                skill = skill or "Cuồng bạo"
        else:
            active = [i for i, hp in enumerate(health) if hp]
            tank = next((i for i in active if kit(team[i]) == 0), None)
            if taunt[1] > tick and health[taunt[0]]:
                tank = taunt[0]
            delay = ((12, 9, 7)[phase - 1] - (2 if trait == 4 else 0)) if boss else 16
            if champion == 2 and source == 3:
                delay = 10
            if champion == 3 and source == 3 and mobs[0]:
                mobs[0] = min(frames[0].mobs[0], mobs[0] + round(frames[0].mobs[0] * 0.03))
            clock[source] += delay
            target = tank if tank is not None else active[0]
            if not (taunt[1] > tick and health[taunt[0]]):
                target = min(
                    active, key=lambda i: (spec[i].get("row", 1 if i == tank else 2), i != tank, i)
                )
            if (difficulty and source % 2 == 0) or (champion == 4 and source == 3):
                target = next((i for i in reversed(active) if spec[i].get("row") == 2), active[-1])
            if difficulty == 4 and boss:
                delay = 7
                clock[source] = tick + delay
            burst = boss and phase >= 2 and len([f for f in frames if f.actor == 3]) % 3 == 0
            smash = milestone and stage % 10 == 5 and tick >= 60 and not charged
            frenzy = milestone and stage % 10 == 0 and tick >= 100
            if smash:
                charged = True
                burst = False
                skill = "Địa chấn"
            elif frenzy:
                skill = "Bão lửa"
            elif burst:
                skill = "Sóng đêm"
            enraged = daily_tier and tick >= 150
            if enraged:
                skill = "Cuồng nộ · " + (skill or "Đánh")
            guard_aura = sum(spec[k].get("guardian", 0) for k in active)
            for i in active if burst else [target]:
                u = team[i]
                if rng.randrange(100) < u.evade:
                    hits.append((i, 0, "MISS"))
                    continue
                # enemy damage grows slower than enemy HP in the late game: no one-shots
                base = (
                    scale
                    / hardness(stage) ** 0.4
                    * tough_atk
                    * (21 * elite * 1.2 if boss else 17 / count)
                )
                if daily_tier:
                    base *= daily_attack * (1.5 if enraged else 1)
                if champion == 5 and source == 3 and mobs[0] * 2 < frames[0].mobs[0]:
                    base *= 1.7
                if rule == "lửa":
                    base *= 1.2
                if smash:
                    base *= 2
                if frenzy:
                    base *= 1.4
                if tank is not None:
                    base *= 0.75
                if burst:
                    base *= 0.6
                if trait == 2:
                    base *= 1.25
                if trait == 9:
                    base *= 1.15
                if phase == 3:
                    base *= 1.2
                if shield > tick:
                    base *= 0.6
                if guard_aura and spec[i].get("guardian", 0) < guard_aura:
                    base *= 1 - min(40, guard_aura) / 100
                    triggers.extend(("guardian", k, i) for k in active if k != i and spec[k].get("guardian"))
                if u.ward and health[i] * 2 < u.hp:
                    base *= 0.65
                if u.block and rng.randrange(100) < u.block:
                    triggers.append(("block", i, i))
                    base *= 0.5
                dmg = max(1, round(base * (1 - u.guard / 100)))
                if dmg >= health[i] and undying[i]:
                    triggers.append(("undying", i, i))
                    undying[i] = False
                    dmg = health[i] - 1
                    heal_back = round(u.hp * min(60, spec[i]["undying"]) / 100)
                    health[i] -= dmg
                    hits.append((i, -dmg, ""))
                    health[i] = min(u.hp, health[i] + heal_back)
                    hits.append((i, heal_back, "+"))
                    skill = "Bất tử"
                else:
                    dmg = min(health[i], dmg)
                    health[i] -= dmg
                    hits.append((i, -dmg, ""))
                if not health[i]:
                    clock[i] = 999
                if spec[i].get("thorns") and mobs[source - 3]:
                    triggers.append(("thorns", i, source))
                    j = source - 3
                    back = min(mobs[j], max(1, round(dmg * spec[i]["thorns"] / 100)))
                    mobs[j] -= back
                    hits.append((source, -back, ""))
                    if not mobs[j]:
                        clock[source] = 999
                if trait == 7 and boss:
                    gain = min(frames[0].mobs[0] - mobs[0], round(dmg * 0.4))
                    if gain > 0:
                        mobs[0] += gain
                        hits.append((3, gain, "+"))
            if trait == 3:
                skill = skill or "Thiêu đốt"
                for i in [k for k, hp in enumerate(health) if hp]:
                    if team[i].resist:
                        triggers.append(("resist", i, i))
                    burn = min(
                        health[i], max(1, round(team[i].hp * 0.03 * (1 - team[i].resist / 100)))
                    )
                    health[i] -= burn
                    hits.append((i, -burn, ""))
                    if not health[i]:
                        clock[i] = 999
        if pet_ready and source >= 3:
            # One rescue per fight, never revive a fallen ally.
            hurt = [i for i, n, _ in hits if i < 3 and n < 0 and 0 < health[i] * 2 <= team[i].hp]
            if hurt:
                i = min(hurt, key=lambda j: health[j] / team[j].hp)
                amount = min(team[i].hp - health[i], max(1, round(team[i].hp * 0.05)))
                health[i] += amount
                hits.append((i, amount, "♥"))
                pet_ready = False
        frames.append(frame(tick / 10, source, hits, skill, triggers))
    lost_guard = (
        tower
        and floor % 10 == 0
        and rule == "thép"
        and not any(mobs)
        and any(u.hp and not health[i] for i, u in enumerate(team))
    )
    won = not any(mobs) and not lost_guard
    duration = frames[-1].at + 0.6 if not any(mobs) or not any(health) else limit / 10
    return dict(
        warning=(15, "Cuồng nộ")
        if daily_tier
        else (6, "Địa chấn")
        if milestone and stage % 10 == 5
        else (10, "Bão lửa")
        if milestone
        else None,
        frames=frames,
        casts=casts,
        duration=max(2, duration),
        win=won,
        reason="Cần cả đội sống sót"
        if lost_guard
        else ""
        if won
        else "Hết HP"
        if not any(health)
        else "Hết giờ",
        elite=champion,
        resist=resist,
        hp=sum(frames[0].hp),
        enemy=sum(frames[0].mobs),
        atk=round((sum(frames[0].mobs) - sum(mobs)) / max(0.1, frames[-1].at)),
        team=team,
    )
