"""Immutable combat timelines, replayed identically online and offline."""

from functools import lru_cache
from random import Random
from typing import NamedTuple

from afk_sh import config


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
    path: int = 0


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


SKILLS = config.skills["names"]


def kit(u):
    return config.heroes[u.hero]["kit"]


@lru_cache(1024)
def fight(team, stage, boss, variant):
    rng = Random(stage * 337 + variant)
    scale = 1.071 ** (min(stage, 100) - 1) * (1 + max(0, stage - 100) * 0.12) ** 2
    difficulty = min(4, (stage - 1) // 100)
    if boss:
        scale *= config.monsters[((stage - 1) // 10) % 10]["boss"]
    elite = 1.24 if stage % 10 == 0 else 1.12 if stage % 5 == 0 else 1
    count = 1 if boss else 3 + (stage - 1 + variant) % 6
    health = [u.hp for u in team]
    mobs = (
        [round(scale * 460 * elite)]
        if boss
        else [max(1, round(146 * scale / count * rng.uniform(0.84, 1.16))) for _ in range(count)]
    )
    mana = [0] * 3
    phase = 1

    def frame(t, actor=-1, hits=(), skill=""):
        return Frame(
            t,
            tuple(health),
            tuple(mobs),
            tuple(mana),
            actor,
            tuple(hits),
            skill,
            phase,
            tuple(frozen),
        )

    frozen = [0] * count
    dots = {}
    revived = False
    shield = 0
    frames = [frame(0)]
    clock = [5, 7, 9] + [14 + 3 * j for j in range(count)]
    cooldown = [0] * 3
    attacks = [0] * 3
    limit = 300 if boss else 180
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
                if boss and mobs[0] * 2 <= frames[0].mobs[0]:
                    phase = 2
                frames.append(frame(tick / 10, i, [(j + 3, -dmg, "")], tag))
            continue
        source = clock.index(tick)
        hits = []
        skill = ""
        if source < 3:
            u = team[source]
            h = kit(u)
            path = u.path
            clock[source] += max(3, round(10 / u.speed))
            attacks[source] += 1
            mana[source] = min(100, mana[source] + [34, 25, 34, 50, 25, 34, 34, 34][h])
            cast = mana[source] >= 100 and tick >= cooldown[source]
            if cast:
                mana[source] = 0
                cooldown[source] = tick + round(38 * (1 - u.haste / 100))
                skill = SKILLS[h] if not path else config.skills["paths"][h][path - 1]
                if h == 0 and path == 3:
                    shield = tick + 25
                if h == 3 and path == 1 and not revived and 0 in health:
                    k = health.index(0)
                    health[k] = max(1, team[k].hp // 3)
                    clock[k] = tick + 5
                    hits.append((k, health[k], "+"))
                    revived = True

            def heal(j, n, hits=hits):
                change = min(team[j].hp - health[j], round(n * 0.8) if difficulty >= 2 else n)
                if change > 0:
                    health[j] += change
                    hits.append((j, change, "+"))

            if h == 3 or (h == 7 and cast):
                friends = [j for j, v in enumerate(health) if v]
                for j in friends if cast else [min(friends, key=lambda i: health[i] / team[i].hp)]:
                    heal(
                        j,
                        round(u.atk * (2 if cast else 1.4) * (1.5 if h == 7 and path == 2 else 1)),
                    )
                    if path == 2 and h == 3:
                        mana[j] = min(100, mana[j] + 16)
            living = [j for j, v in enumerate(mobs) if v]
            targets = living if cast and h in (0, 2, 5, 6) else living[:2] if h == 2 else living[:1]
            if cast and h == 1:
                targets = [living[j % len(living)] for j in range(3)]
            if h == 1 and path == 2 and cast:
                targets.append(living[0])
            if h == 2 and path == 3 and not cast:
                targets = living[:3]
            if h == 4 and path == 3 and cast:
                targets.append(living[0])
            if h == 5 and path == 1 and attacks[source] % 2 == 0:
                targets.append(living[-1])
            if u.echo and attacks[source] % 4 == 0:
                targets = targets + [living[0]]
                skill += " ✦"
            for j in targets:
                if not mobs[j]:
                    if not any(mobs):
                        break
                    j = next(k for k, v in enumerate(mobs) if v)
                critical = rng.randrange(100) < u.crit
                amount = u.atk
                if h == 1 and boss:
                    amount *= 1.55
                if path == 1 and h == 1:
                    critical = critical or attacks[source] % 3 == 0
                if difficulty >= 3 and not critical:
                    amount *= 0.82
                if boss:
                    amount *= 1 + u.boss / 100
                if h == 1 and path == 3 and boss:
                    amount *= 1.35
                if h == 3 and path == 3 or h == 7 and path == 1:
                    amount *= 1.45
                if h == 6 and path == 1:
                    amount *= 1.25
                if h == 4 and path == 2 and mobs[j] * 2 <= frames[0].mobs[j]:
                    amount *= 1.6
                if frozen[j] > tick and h in (0, 1, 4, 6):
                    amount *= 2.5
                    frozen[j] = 0
                    skill = "Vỡ băng"
                if cast and (h, path) in [(2, 2), (7, 3), (0, 1), (5, 2)]:
                    clock[j + 3] += 12
                    if h == 2:
                        frozen[j] = tick + 18
                if (h, path) in [(2, 1), (4, 1), (6, 2)]:
                    tag = {2: "Cháy", 4: "Độc", 6: "Chảy máu"}[h]
                    key = (source, j, tag)
                    due, old, _ = dots.get(key, (tick + 10, 0, 0))
                    dots[key] = (
                        due,
                        max(1, min(u.atk, round(u.atk * 0.32) + (old if h == 4 else 0))),
                        3,
                    )
                if h == 4 and mobs[j] * 100 <= frames[0].mobs[j] * 35:
                    amount *= 2
                if h == 6:
                    amount *= 2 - health[source] / u.hp
                if cast:
                    amount *= config.skills["damage"][h]
                if critical:
                    amount *= 1.5 + u.bonus / 100
                if u.rage and health[source] * 2 < u.hp:
                    amount *= 1.4
                dmg = min(mobs[j], max(1, round(amount)))
                mobs[j] -= dmg
                hits.append((3 + j, -dmg, "!" if critical else ""))
                if not mobs[j]:
                    clock[3 + j] = 999
                drain = u.drain + ((35 if path == 3 else 15) if h == 5 else 0)
                if drain:
                    heal(source, round(dmg * drain / 100))
            if boss and phase == 1 and mobs[0] * 2 <= frames[0].mobs[0]:
                phase = 2
                clock[3] = min(clock[3], tick + 6)
        else:
            active = [i for i, hp in enumerate(health) if hp]
            tank = next((i for i in active if kit(team[i]) == 0), None)
            delay = (9 if phase == 2 else 12) if boss else 16
            clock[source] += delay
            target = tank if tank is not None else active[0]
            if difficulty and source % 2 == 0:
                target = active[-1]
            if difficulty == 4 and boss:
                delay = 7
                clock[source] = tick + delay
            burst = boss and phase == 2 and len([f for f in frames if f.actor == 3]) % 3 == 0
            if burst:
                skill = "Sóng đêm"
            for i in active if burst else [target]:
                u = team[i]
                if rng.randrange(100) < u.evade:
                    hits.append((i, 0, "MISS"))
                    continue
                base = scale * (21 * elite * 1.2 if boss else 17 / count)
                if tank is not None:
                    base *= 0.75
                if burst:
                    base *= 0.6
                if shield > tick:
                    base *= 0.6
                if kit(u) == 6 and u.path == 3 and health[i] * 3 < u.hp:
                    base *= 0.35
                if u.ward and health[i] * 2 < u.hp:
                    base *= 0.65
                dmg = min(health[i], max(1, round(base * (1 - u.guard / 100))))
                health[i] -= dmg
                hits.append((i, -dmg, ""))
                if not health[i]:
                    clock[i] = 999
                if kit(u) == 0 and u.path == 2:
                    j = source - 3
                    reflected = min(mobs[j], max(1, round(dmg * 0.45)))
                    mobs[j] -= reflected
                    hits.append((source, -reflected, ""))
                    if not mobs[j]:
                        clock[source] = 999
                    skill = "Phản đòn"
        frames.append(frame(tick / 10, source, hits, skill))
    won = not any(mobs)
    duration = frames[-1].at + 0.6 if won or not any(health) else limit / 10
    return dict(
        frames=frames,
        duration=max(2, duration),
        win=won,
        reason="" if won else "Hết HP" if not any(health) else "Hết giờ",
        hp=sum(frames[0].hp),
        enemy=sum(frames[0].mobs),
        atk=round((sum(frames[0].mobs) - sum(mobs)) / max(0.1, frames[-1].at)),
        team=team,
    )
