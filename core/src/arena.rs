//! Discrete timeline. Time is in tenths of a second until a frame is emitted.
//! Keep order of factors, RNG draws and insertion order of periodic effects.
use crate::random::Random;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Deserialize, Default)]
struct Modifiers(Vec<(String, f64)>);
impl Modifiers {
    fn get(&self, key: &str) -> f64 {
        self.find(key).unwrap_or(0.)
    }
    fn find(&self, key: &str) -> Option<f64> {
        self.0.iter().rev().find(|(k, _)| k == key).map(|v| v.1)
    }
}
#[derive(Deserialize)]
struct Action {
    name: String,
    cooldown: f64,
    mult: f64,
    target: String,
    hits: usize,
    element: i64,
    fx: Modifiers,
}
#[derive(Deserialize)]
struct Unit {
    _hero: i64,
    atk: i64,
    hp: i64,
    speed: f64,
    crit: f64,
    bonus: f64,
    guard: f64,
    drain: f64,
    boss: f64,
    haste: f64,
    evade: f64,
    echo: bool,
    ward: bool,
    rage: bool,
    _path: i64,
    pierce: f64,
    block: f64,
    regen: f64,
    resist: f64,
    elem: f64,
    element: i64,
    _skill: i64,
    acts: Vec<Action>,
    spec: Modifiers,
}
#[derive(Deserialize)]
pub struct Battle {
    team: [Unit; 3],
    kits: [usize; 3],
    stage: i64,
    boss: bool,
    variant: i64,
    floor: i64,
    rule: String,
    daily: usize,
    start: Option<[i64; 3]>,
    boss_scale: f64,
    override_stats: Option<(f64, f64)>,
}
type Hit = (usize, i64, &'static str);
#[derive(Serialize)]
struct Frame(
    f64,
    [i64; 3],
    Vec<i64>,
    [i64; 3],
    i64,
    Vec<Hit>,
    String,
    i64,
    Vec<i64>,
    Vec<(&'static str, usize, usize)>,
);
#[derive(Serialize)]
pub struct ResultLog {
    warning: Option<(i64, &'static str)>,
    frames: Vec<Frame>,
    casts: BTreeMap<usize, (String, i64)>,
    duration: f64,
    win: bool,
    reason: &'static str,
    elite: i64,
    resist: i64,
    hp: i64,
    enemy: i64,
    atk: i64,
}
fn round(x: f64) -> i64 {
    x.round_ties_even() as i64
}
fn alive(v: &[i64]) -> Vec<usize> {
    (0..v.len()).filter(|&i| v[i] != 0).collect()
}
fn any(v: &[i64]) -> bool {
    v.iter().any(|&x| x != 0)
}
fn weakest(ids: &[usize], hp: &[i64; 3], team: &[Unit; 3]) -> usize {
    *ids.iter()
        .min_by(|&&i, &&j| {
            let ratio = |k: usize| hp[k] as f64 / team[k].hp as f64;
            ratio(i).total_cmp(&ratio(j))
        })
        .unwrap()
}
struct Dot {
    key: (usize, usize, &'static str),
    when: i64,
    damage: i64,
    left: i64,
}
fn upsert(dots: &mut Vec<Dot>, dot: Dot) {
    if let Some(slot) = dots.iter_mut().find(|v| v.key == dot.key) {
        *slot = dot;
    } else {
        dots.push(dot);
    }
}

impl Battle {
    fn pick(
        &self,
        i: usize,
        ready: &[i64],
        rotation: usize,
        tick: i64,
        hp: &[i64; 3],
        enemies: (&[i64], &[i64]),
    ) -> Option<usize> {
        let (mobs, initial) = enemies;
        let policy = &self.team[i].spec;
        let rule = |k| policy.get(&format!("rule{k}"));
        for (k, &when) in ready.iter().enumerate() {
            if when > tick {
                continue;
            }
            let ok = match rule(k) {
                1. => true,
                2. => hp
                    .iter()
                    .zip(&self.team)
                    .any(|(&v, u)| v > 0 && v as f64 <= u.hp as f64 * 0.5),
                3. => mobs
                    .iter()
                    .zip(initial)
                    .any(|(&v, &cap)| v > 0 && v as f64 <= cap as f64 * 0.4),
                4. => self.boss,
                _ => false,
            };
            if ok {
                return Some(k);
            }
        }
        (0..ready.len())
            .map(|n| (rotation + n) % ready.len())
            .find(|&k| rule(k) == 0. && ready[k] <= tick)
    }

    pub fn run(&self) -> Option<ResultLog> {
        let team = &self.team;
        let (stage, boss, variant, floor, rule, daily) = (
            self.stage,
            self.boss,
            self.variant,
            self.floor,
            self.rule.as_str(),
            self.daily,
        );
        if stage < 1 || daily > 3 || self.kits.iter().any(|&k| k >= 8) {
            return None;
        }
        let mut rng = Random::new((stage * 337 + variant).unsigned_abs());
        let hardness = 1.018_f64.powf((stage.min(45) - 15).max(0) as f64)
            * 1.036_f64.powf((stage.min(100) - 60).max(0) as f64);
        let mut scale = 1.071_f64.powf((stage.min(100) - 1) as f64)
            * (1. + (stage - 100).max(0) as f64 * 0.12).powf(2.);
        scale *= hardness;
        let difficulty = ((stage - 1) / 100).min(4);
        if boss {
            scale *= self.boss_scale;
        }
        let elite = if stage % 10 == 0 {
            1.24
        } else if stage % 5 == 0 {
            1.12
        } else {
            1.
        };
        let count = if boss {
            1
        } else {
            3 + (stage - 1 + variant).rem_euclid(6) as usize
        };
        let kind = if boss { (stage - 1) % 10 } else { 0 };
        let (daily_hp, daily_atk) = [(1., 1.), (3., 1.6), (6., 2.2), (10., 3.)][daily];
        let mut hp = self.start.unwrap_or_else(|| team.each_ref().map(|u| u.hp));
        if rule == "thép" {
            scale *= 1.18;
        }
        let (tough_hp, tough_atk) = self.override_stats.unwrap_or_else(|| {
            let s = stage.min(100);
            let ramp = 1. + 47. * (((s - 1) as f64 / 24.).min(1.)).powf(1.5);
            let mut mult = ramp * (-0.026 * (s - 30).max(0) as f64).exp();
            if !boss {
                mult = mult.powf(0.5);
            }
            (mult, mult * 0.8)
        });
        let scale_hp = if kind == 4 { 1.2 } else { 1. } * daily_hp * tough_hp;
        let mut mobs = if boss {
            vec![round(scale * 460. * elite * scale_hp)]
        } else {
            (0..count)
                .map(|_| {
                    round(146. * scale * tough_hp / count as f64 * rng.uniform(0.84, 1.16)).max(1)
                })
                .collect()
        };
        let champion = if boss || stage < 10 || (stage + variant) % 5 != 0 {
            -1
        } else {
            Random::new((stage * 1301 + variant).unsigned_abs()).range(7) as i64
        };
        if champion >= 0 {
            mobs[0] *= 3;
        }
        let initial = mobs.clone();
        let zone = ((stage - 1) / 10 % 10) as usize;
        let resist = if boss && stage >= 20 {
            [2, 1, 3, 2, 3, 1, 2, 3, 1, 3][zone]
        } else {
            0
        };
        let weak = [1, 3, 2, 3, 1, 3, 1, 2, 2, 2][zone];
        let mut mana = [0; 3];
        let mut phase = 1;
        let mut ice = vec![0; count];
        let rage = if kind == 9 { 0.7 } else { 0.5 };
        let armour = (if boss { 10. } else { 0. })
            + (if kind == 6 { 20. } else { 0. })
            + (if champion == 0 { 30. } else { 0. });
        let mut aura = vec![(0, 0); count];
        let mut dots: Vec<Dot> = vec![];
        let mut shield = 0;
        let mut buff = (0, 0_f64);
        let mut marks = vec![(0, 0_f64); count];
        let mut taunt = (0, 0);
        let mut undying = team.each_ref().map(|u| u.spec.get("undying") != 0.);
        let mut revived = Vec::new();
        let mut pet = team.iter().any(|u| u.spec.get("pet_aid") != 0.);
        let mut frames = vec![Frame(
            0.,
            hp,
            initial.clone(),
            mana,
            -1,
            vec![],
            String::new(),
            phase,
            ice.clone(),
            vec![],
        )];
        let mut casts = BTreeMap::new();
        let mut clock = vec![5, 7, 9];
        clock.extend((0..count).map(|j| 14 + 3 * j as i64));
        for i in 0..3 {
            if hp[i] == 0 {
                clock[i] = 999;
            }
        }
        let mut ready = team.each_ref().map(|u| vec![0; u.acts.len()]);
        let mut turn = [0; 3];
        let mut attacks = [0; 3];
        let limit = if rule == "đua" {
            200
        } else if boss {
            300
        } else {
            180
        };
        let milestone = floor != 0 && boss && floor % 5 == 0;
        let mut charged = false;
        let mut enemy_turns = 0;
        while any(&hp) && any(&mobs) {
            let tick = clock
                .iter()
                .copied()
                .chain(dots.iter().map(|v| v.when))
                .min()?;
            if tick > limit {
                break;
            }
            if let Some(k) = dots.iter().position(|v| v.when == tick) {
                let mut dot = dots.remove(k);
                let (i, j, name) = dot.key;
                if mobs[j] > 0 {
                    let dmg = mobs[j].min(dot.damage);
                    mobs[j] -= dmg;
                    if mobs[j] == 0 {
                        clock[j + 3] = 999;
                    } else if dot.left > 1 {
                        dot.when += 10;
                        dot.left -= 1;
                        dots.push(dot);
                    }
                    if boss && mobs[0] as f64 <= initial[0] as f64 * rage {
                        phase = 2;
                    }
                    frames.push(Frame(
                        tick as f64 / 10.,
                        hp,
                        mobs.clone(),
                        mana,
                        i as i64,
                        vec![(j + 3, -dmg, "")],
                        name.into(),
                        phase,
                        ice.clone(),
                        vec![],
                    ));
                }
                continue;
            }
            let src = clock.iter().position(|&t| t == tick)?;
            let mut triggers = vec![];
            let mut hits = vec![];
            let mut skill = String::new();
            if src < 3 {
                let u = &team[src];
                let atk = u.atk as f64;
                let h = self.kits[src];
                let mine = &u.spec;
                if kind == 8 && u.resist != 0. {
                    triggers.push(("resist", src, src));
                }
                let slow = if kind == 8 {
                    1. + 0.15 * (1. - u.resist / 100.)
                } else {
                    1.
                };
                let speed = if rule == "sương" {
                    u.speed * 0.85
                } else {
                    u.speed
                };
                clock[src] += round(10. / speed * slow).max(3);
                attacks[src] += 1;
                let gain =
                    [34., 25., 34., 50., 25., 34., 34., 34.][h] * (1. + mine.get("focus") / 100.);
                mana[src] = (mana[src] + round(gain)).min(100);
                let mut act = None;
                let mut element = u.element;
                if mana[src] >= 100 && !u.acts.is_empty() {
                    if let Some(k) =
                        self.pick(src, &ready[src], turn[src], tick, &hp, (&mobs, &initial))
                    {
                        let a = &u.acts[k];
                        act = Some(a);
                        turn[src] = k + 1;
                        mana[src] = 0;
                        ready[src][k] = tick + round(a.cooldown * (1. - u.haste / 100.));
                        skill = a.name.clone();
                        if a.element != 0 {
                            element = a.element;
                        }
                        casts.insert(frames.len(), (skill.clone(), element));
                    }
                }
                let fx = |key: &str| act.map_or(0., |a| a.fx.get(key));
                let heal = |hp: &mut [i64; 3], hits: &mut Vec<Hit>, j: usize, n: i64| {
                    let change = (team[j].hp - hp[j]).min(if difficulty >= 2 {
                        round(n as f64 * 0.8)
                    } else {
                        n
                    });
                    if change > 0 {
                        hp[j] += change;
                        hits.push((j, change, "+"));
                    }
                };
                let friends = alive(&hp);
                if u.regen != 0. && hp[src] < u.hp {
                    heal(&mut hp, &mut hits, src, round(u.hp as f64 * u.regen / 100.));
                }
                if h == 3 && act.is_none() {
                    let j = weakest(&friends, &hp, team);
                    heal(&mut hp, &mut hits, j, round(atk * 1.4));
                }
                if let Some(a) = act {
                    if fx("shield") != 0. {
                        shield = shield.max(tick + round(fx("shield")));
                    }
                    if fx("buff") != 0. {
                        buff = (
                            tick + 30,
                            fx("buff").max(if buff.0 > tick { buff.1 } else { 0. }),
                        );
                    }
                    if fx("taunt") != 0. {
                        taunt = (src, tick + round(fx("taunt")));
                    }
                    if fx("mana") != 0. {
                        for j in friends {
                            if j != src {
                                mana[j] = (mana[j] + round(fx("mana"))).min(100);
                            }
                        }
                    }
                    if fx("revive") != 0. && !revived.contains(&&a.name) {
                        if let Some(k) = (0..3).find(|&k| team[k].hp != 0 && hp[k] == 0) {
                            hp[k] = round(team[k].hp as f64 * fx("revive").min(1.)).max(1);
                            clock[k] = tick + 5;
                            hits.push((k, hp[k], "+"));
                            revived.push(&a.name);
                        }
                    }
                    if fx("heal") != 0. {
                        for j in alive(&hp) {
                            heal(&mut hp, &mut hits, j, round(atk * fx("heal")));
                        }
                    }
                    if fx("summon") != 0. {
                        upsert(
                            &mut dots,
                            Dot {
                                key: (src, 0, "Linh hồn"),
                                when: tick + 6,
                                damage: round(atk * 0.6).max(1),
                                left: round(fx("summon")),
                            },
                        );
                    }
                }
                let living = alive(&mobs);
                let mut targets = if let Some(a) = act {
                    if a.mult == 0. {
                        vec![]
                    } else {
                        let ids = match a.target.as_str() {
                            "all" => living.clone(),
                            "two" => living[..living.len().min(2)].to_vec(),
                            s if s.starts_with("rand") => {
                                let n = s[4..].parse::<usize>().ok()?;
                                (0..n).map(|_| living[rng.range(living.len())]).collect()
                            }
                            _ => vec![living[0]],
                        };
                        ids.repeat(a.hits.max(1))
                    }
                } else {
                    let mut ids = living[..living.len().min(if h == 2 { 2 } else { 1 })].to_vec();
                    if mine.get("double") != 0. && rng.roll(mine.get("double")) {
                        ids.push(living[0]);
                        if u._hero == 1 {
                            triggers.push(("iris-double", src, src));
                        }
                    }
                    ids
                };
                if u.echo && attacks[src] % 4 == 0 {
                    targets.push(living[0]);
                    skill.push_str(" ✦");
                }
                for mut j in targets {
                    if mobs[j] == 0 {
                        let Some(next) = mobs.iter().position(|&x| x != 0) else {
                            break;
                        };
                        j = next;
                    }
                    if kind == 5 && rng.roll(18.) {
                        hits.push((3 + j, 0, "MISS"));
                        continue;
                    }
                    let critical = rng.roll(u.crit);
                    let mut amount = atk;
                    if buff.0 > tick {
                        amount *= 1. + buff.1 / 100.;
                    }
                    let mut gap = (armour - u.pierce - fx("pierce")).max(0.);
                    let (previous, until) = aura[j];
                    if element != 0 && previous != 0 && previous != element && tick <= until {
                        skill = match previous + element {
                            3 => {
                                amount *= 1.35;
                                if u._hero == 1 {
                                    triggers.push(("iris-thermal", src, j + 3));
                                }
                                "Sốc nhiệt"
                            }
                            4 => {
                                gap = (gap - 20.).max(0.);
                                if u._hero == 1 {
                                    triggers.push(("iris-break", src, j + 3));
                                }
                                "Phá giáp"
                            }
                            _ => {
                                clock[j + 3] += 4;
                                if u._hero == 1 {
                                    triggers.push(("iris-chill", src, j + 3));
                                }
                                "Tê cóng"
                            }
                        }
                        .into();
                        aura[j] = (0, 0);
                    } else if element != 0 {
                        aura[j] = (element, tick + 20);
                    }
                    amount *= 1. - gap / 100.;
                    if champion == 6 && j == 0 && element != 0 {
                        amount *= 0.6;
                    }
                    if element != 0 {
                        amount *= if element == weak { 1.25 } else { 1. } * (1. + u.elem / 100.);
                        if element == resist {
                            amount *= 0.6;
                        }
                    } else if u.elem != 0. {
                        amount *= 1. + u.elem / 200.;
                    }
                    if h == 1 && boss {
                        amount *= 1.55;
                    }
                    if difficulty >= 3 && !critical {
                        amount *= 0.82;
                    }
                    if boss {
                        amount *= 1. + u.boss / 100.;
                    }
                    if marks[j].0 > tick {
                        amount *= 1. + marks[j].1 / 100.;
                    }
                    if ice[j] > tick && matches!(h, 0 | 1 | 4 | 6) {
                        amount *= 2.5;
                        ice[j] = 0;
                        if u._hero == 1 {
                            triggers.push(("iris-shatter", src, j + 3));
                        }
                        skill = "Vỡ băng".into();
                    }
                    if h == 4 && mobs[j] * 100 <= initial[j] * 35 {
                        amount *= 2.;
                    }
                    if mine.get("execute") != 0. && mobs[j] * 100 <= initial[j] * 30 {
                        amount *= 1. + mine.get("execute") / 100.;
                        if u._hero == 1 {
                            triggers.push(("iris-execute", src, j + 3));
                        }
                    }
                    if h == 6 {
                        amount *= 2. - hp[src] as f64 / u.hp as f64;
                    }
                    let missing = 1. - hp[src] as f64 / u.hp as f64;
                    if mine.get("fury") != 0. {
                        amount *= 1. + mine.get("fury") / 100. * missing * 2.;
                    }
                    if let Some(a) = act {
                        amount *= a.mult;
                        if fx("lowhp") != 0. {
                            amount *= 1. + fx("lowhp") * missing;
                        }
                        if fx("execute") != 0.
                            && (mobs[j] * 100) as f64 <= initial[j] as f64 * fx("execute")
                        {
                            amount *= 2.;
                            if u._hero == 1 {
                                triggers.push(("iris-fatal", src, j + 3));
                            }
                        }
                        let turn_before = clock[j + 3];
                        let mut stall = |ticks: f64| {
                            let t = &mut clock[j + 3];
                            if boss {
                                *t = (*t).max((*t + round(ticks * 0.35)).min(tick + 15));
                            } else {
                                *t += round(ticks);
                            }
                        };
                        if fx("stun") != 0. {
                            stall(fx("stun"));
                        }
                        if fx("freeze") != 0. {
                            stall(fx("freeze") / 2.);
                            ice[j] = tick + round(fx("freeze"));
                        }
                        if u._hero == 1 && (fx("stun") != 0. || fx("freeze") != 0.) {
                            let delay = clock[j + 3] - turn_before;
                            if boss {
                                triggers.push(("iris-resist", src, j + 3));
                            }
                            // A tick here is the actual delay after boss resistance.
                            for _ in 0..delay.min(32) {
                                triggers.push(("iris-delay", src, j + 3));
                            }
                        }
                        if fx("mark") != 0. {
                            marks[j] = (tick + 30, marks[j].1.max(fx("mark")));
                        }
                    }
                    for (tag, name) in [("burn", "Cháy"), ("poison", "Độc"), ("bleed", "Chảy máu")]
                    {
                        let share = if act.is_none() && tag == "burn" {
                            mine.get("venom") / 100.
                        } else {
                            fx(tag)
                        };
                        if share != 0. {
                            let key = (src, j, name);
                            let old = dots.iter().find(|v| v.key == key);
                            let when = old.map_or(tick + 10, |v| v.when);
                            let stack = if tag == "poison" {
                                old.map_or(0, |v| v.damage)
                            } else {
                                0
                            };
                            let damage = (round(atk * share) + stack).min(u.atk * 3).max(1);
                            upsert(
                                &mut dots,
                                Dot {
                                    key,
                                    when,
                                    damage,
                                    left: 3,
                                },
                            );
                        }
                    }
                    if critical {
                        amount *= 1.5 + u.bonus / 100.;
                    }
                    if u.rage && hp[src] * 2 < u.hp {
                        amount *= 1.4;
                    }
                    let dmg = mobs[j].min(round(amount).max(1));
                    mobs[j] -= dmg;
                    hits.push((3 + j, -dmg, if critical { "!" } else { "" }));
                    if mobs[j] == 0 {
                        clock[3 + j] = 999;
                        if mine.get("onkill") != 0. {
                            let before = hp[src];
                            heal(
                                &mut hp,
                                &mut hits,
                                src,
                                round(u.hp as f64 * mine.get("onkill") / 100.),
                            );
                            if hp[src] > before {
                                triggers.push(("onkill", src, src));
                            }
                        }
                    }
                    if (kind == 1 || champion == 1 && j == 0) && hp[src] > 1 {
                        if u.resist != 0. {
                            triggers.push(("resist", src, src));
                        }
                        let thorn = (hp[src] - 1)
                            .min(round(dmg as f64 * 0.08 * (1. - u.resist / 100.)).max(1));
                        hp[src] -= thorn;
                        hits.push((src, -thorn, ""));
                    }
                    let drain = u.drain + if h == 5 { 15. } else { 0. } + fx("drain");
                    if drain != 0. {
                        heal(&mut hp, &mut hits, src, round(dmg as f64 * drain / 100.));
                    }
                }
                if boss && phase == 1 && mobs[0] as f64 <= initial[0] as f64 * rage {
                    phase = 2;
                    clock[3] = clock[3].min(tick + 6);
                }
                if boss && phase == 2 && stage >= 30 && mobs[0] * 4 <= initial[0] {
                    phase = 3;
                    if skill.is_empty() {
                        skill = "Cuồng bạo".into();
                    }
                }
            } else {
                let active = alive(&hp);
                let forced = taunt.1 > tick && hp[taunt.0] != 0;
                let tank = if forced {
                    Some(taunt.0)
                } else {
                    active.iter().copied().find(|&i| self.kits[i] == 0)
                };
                let mut delay = if boss {
                    [12, 9, 7][phase as usize - 1] - if kind == 4 { 2 } else { 0 }
                } else {
                    16
                };
                if champion == 2 && src == 3 {
                    delay = 10;
                }
                if champion == 3 && src == 3 && mobs[0] != 0 {
                    mobs[0] = initial[0].min(mobs[0] + round(initial[0] as f64 * 0.03));
                }
                clock[src] += delay;
                let mut target = if forced {
                    taunt.0
                } else {
                    *active.iter().min_by_key(|&&i| {
                        let other = Some(i) != tank;
                        (
                            team[i]
                                .spec
                                .find("row")
                                .unwrap_or(if other { 2. } else { 1. })
                                as i64,
                            other,
                            i,
                        )
                    })?
                };
                if (difficulty != 0 && src % 2 == 0) || (champion == 4 && src == 3) {
                    target = *active
                        .iter()
                        .rev()
                        .find(|&&i| team[i].spec.get("row") == 2.)
                        .unwrap_or(active.last()?);
                }
                if difficulty == 4 && boss {
                    clock[src] = tick + 7;
                }
                let smash = milestone && stage % 10 == 5 && tick >= 60 && !charged;
                let frenzy = milestone && stage % 10 == 0 && tick >= 100;
                let burst = boss && phase >= 2 && enemy_turns % 3 == 0 && !smash;
                if src == 3 {
                    enemy_turns += 1;
                }
                if smash {
                    charged = true;
                    skill = "Địa chấn".into();
                } else if frenzy {
                    skill = "Bão lửa".into();
                } else if burst {
                    skill = "Sóng đêm".into();
                }
                let enraged = daily != 0 && tick >= 150;
                if enraged {
                    skill = format!(
                        "Cuồng nộ · {}",
                        if skill.is_empty() { "Đánh" } else { &skill }
                    );
                }
                let guard: f64 = active.iter().map(|&i| team[i].spec.get("guardian")).sum();
                for i in if burst { active.clone() } else { vec![target] } {
                    let u = &team[i];
                    if rng.roll(u.evade) {
                        hits.push((i, 0, "MISS"));
                        continue;
                    }
                    let mut base = scale / hardness.powf(0.4)
                        * tough_atk
                        * if boss {
                            21. * elite * 1.2
                        } else {
                            17. / count as f64
                        };
                    if daily != 0 {
                        base *= daily_atk * if enraged { 1.5 } else { 1. };
                    }
                    if champion == 5 && src == 3 && mobs[0] * 2 < initial[0] {
                        base *= 1.7;
                    }
                    if rule == "lửa" {
                        base *= 1.2;
                    }
                    if smash {
                        base *= 2.;
                    }
                    if frenzy {
                        base *= 1.4;
                    }
                    if tank.is_some() {
                        base *= 0.75;
                    }
                    if burst {
                        base *= 0.6;
                    }
                    if kind == 2 {
                        base *= 1.25;
                    }
                    if kind == 9 {
                        base *= 1.15;
                    }
                    if phase == 3 {
                        base *= 1.2;
                    }
                    if shield > tick {
                        base *= 0.6;
                    }
                    if guard != 0. && u.spec.get("guardian") < guard {
                        base *= 1. - guard.min(40.) / 100.;
                        for &k in &active {
                            if k != i && team[k].spec.get("guardian") != 0. {
                                triggers.push(("guardian", k, i));
                            }
                        }
                    }
                    if u.ward && hp[i] * 2 < u.hp {
                        base *= 0.65;
                    }
                    if u.block != 0. && rng.roll(u.block) {
                        triggers.push(("block", i, i));
                        base *= 0.5;
                    }
                    let mut dmg = round(base * (1. - u.guard / 100.)).max(1);
                    if dmg >= hp[i] && undying[i] {
                        triggers.push(("undying", i, i));
                        undying[i] = false;
                        dmg = hp[i] - 1;
                        let back = round(u.hp as f64 * u.spec.get("undying").min(60.) / 100.);
                        hp[i] -= dmg;
                        hits.push((i, -dmg, ""));
                        hp[i] = u.hp.min(hp[i] + back);
                        hits.push((i, back, "+"));
                        skill = "Bất tử".into();
                    } else {
                        dmg = dmg.min(hp[i]);
                        hp[i] -= dmg;
                        hits.push((i, -dmg, ""));
                    }
                    if hp[i] == 0 {
                        clock[i] = 999;
                    }
                    let j = src - 3;
                    if u.spec.get("thorns") != 0. && mobs[j] != 0 {
                        triggers.push(("thorns", i, src));
                        let back =
                            mobs[j].min(round(dmg as f64 * u.spec.get("thorns") / 100.).max(1));
                        mobs[j] -= back;
                        hits.push((src, -back, ""));
                        if mobs[j] == 0 {
                            clock[src] = 999;
                        }
                    }
                    if kind == 7 && boss {
                        let gain = (initial[0] - mobs[0]).min(round(dmg as f64 * 0.4));
                        if gain > 0 {
                            mobs[0] += gain;
                            hits.push((3, gain, "+"));
                        }
                    }
                }
                if kind == 3 {
                    if skill.is_empty() {
                        skill = "Thiêu đốt".into();
                    }
                    for i in alive(&hp) {
                        if team[i].resist != 0. {
                            triggers.push(("resist", i, i));
                        }
                        let burn = hp[i].min(
                            round(team[i].hp as f64 * 0.03 * (1. - team[i].resist / 100.)).max(1),
                        );
                        hp[i] -= burn;
                        hits.push((i, -burn, ""));
                        if hp[i] == 0 {
                            clock[i] = 999;
                        }
                    }
                }
                if pet {
                    let hurt: Vec<_> = hits
                        .iter()
                        .filter_map(|&(i, n, _)| {
                            (i < 3 && n < 0 && hp[i] > 0 && hp[i] * 2 <= team[i].hp).then_some(i)
                        })
                        .collect();
                    if !hurt.is_empty() {
                        let i = weakest(&hurt, &hp, team);
                        let amount =
                            (team[i].hp - hp[i]).min(round(team[i].hp as f64 * 0.05).max(1));
                        hp[i] += amount;
                        hits.push((i, amount, "♥"));
                        pet = false;
                    }
                }
            }
            frames.push(Frame(
                tick as f64 / 10.,
                hp,
                mobs.clone(),
                mana,
                src as i64,
                hits,
                skill,
                phase,
                ice.clone(),
                triggers,
            ));
        }
        let lost = floor != 0
            && floor % 10 == 0
            && rule == "thép"
            && !any(&mobs)
            && (0..3).any(|i| team[i].hp != 0 && hp[i] == 0);
        let win = !any(&mobs) && !lost;
        let at = frames.last()?.0;
        let duration = if !any(&mobs) || !any(&hp) {
            at + 0.6
        } else {
            limit as f64 / 10.
        };
        let enemy = initial.iter().sum::<i64>();
        let warning = if daily != 0 {
            Some((15, "Cuồng nộ"))
        } else if milestone && stage % 10 == 5 {
            Some((6, "Địa chấn"))
        } else if milestone {
            Some((10, "Bão lửa"))
        } else {
            None
        };
        Some(ResultLog {
            warning,
            casts,
            duration: duration.max(2.),
            win,
            reason: if lost {
                "Cần cả đội sống sót"
            } else if win {
                ""
            } else if !any(&hp) {
                "Hết HP"
            } else {
                "Hết giờ"
            },
            elite: champion,
            resist,
            hp: frames[0].1.iter().sum(),
            enemy,
            atk: round((enemy - mobs.iter().sum::<i64>()) as f64 / at.max(0.1)),
            frames,
        })
    }
}

impl Battle {
    pub(crate) fn trial(&mut self, stage: i64, variant: i64) -> Option<(bool, f64, i64)> {
        self.stage = stage;
        self.variant = variant;
        let log = self.run()?;
        Some((log.win, log.duration, log.elite))
    }
}

/// What reports.record and the wave loop read from one fight.
pub(crate) struct Outcome {
    pub duration: f64,
    pub win: bool,
    pub elite: i64,
    pub killed: i64,
    pub damage: Vec<(i64, i64)>,
    pub taken: Vec<(i64, i64)>,
    pub healing: Vec<(i64, i64)>,
    pub heal: i64,
    pub crit: i64,
    pub hits: i64,
    pub heroes: [i64; 3],
    pub blank: [bool; 3],
}

fn tally(rows: &mut Vec<(i64, i64)>, hero: i64, amount: i64) -> Option<()> {
    match rows.iter_mut().find(|r| r.0 == hero) {
        Some(row) => row.1 = row.1.checked_add(amount)?,
        None => rows.push((hero, amount)),
    }
    Some(())
}

impl Battle {
    pub(crate) fn heroes(&self) -> [i64; 3] {
        std::array::from_fn(|i| self.team[i]._hero)
    }

    /// Run at stage and variant, then fold the timeline the way reports.record does.
    pub(crate) fn outcome(&mut self, stage: i64, variant: i64) -> Option<Outcome> {
        self.stage = stage;
        self.variant = variant;
        let log = self.run()?;
        let heroes = self.heroes();
        let mut out = Outcome {
            duration: log.duration,
            win: log.win,
            elite: log.elite,
            killed: log.frames.first()?.2.len() as i64,
            damage: vec![],
            taken: vec![],
            healing: vec![],
            heal: 0,
            crit: 0,
            hits: 0,
            heroes,
            blank: std::array::from_fn(|i| self.team[i].hp == 0 && self.team[i].atk == 0),
        };
        for f in &log.frames {
            let actor = f.4;
            let mut reflected_by: Option<usize> = None;
            for &(idx, v, mark) in &f.5 {
                if idx < 3 && v < 0 {
                    reflected_by = Some(idx);
                    tally(&mut out.taken, heroes[idx], v.checked_neg()?)?;
                }
                if idx >= 3 && v < 0 {
                    let who = if (0..3).contains(&actor) {
                        Some(actor as usize)
                    } else {
                        reflected_by
                    };
                    let Some(who) = who else { continue };
                    tally(&mut out.damage, heroes[who], v.checked_neg()?)?;
                    out.hits += 1;
                    out.crit += i64::from(mark == "!");
                }
                if v > 0 && idx < 3 {
                    out.heal = out.heal.checked_add(v)?;
                    let source = if (0..3).contains(&actor) { actor as usize } else { idx };
                    tally(&mut out.healing, heroes[source], v)?;
                }
            }
        }
        Some(out)
    }
}

/// reports.defeat without the stage, name and trait the caller already has.
pub(crate) struct Defeat {
    pub reason: &'static str,
    pub left: i64,
    pub at: serde_json::Value,
    pub heroes: Vec<serde_json::Value>,
    pub tips: Vec<String>,
}

/// Python's round(x, 1): half to even on the exact binary value.
pub(crate) fn round_tenth(x: f64) -> Option<f64> {
    if !x.is_finite() || x.abs() >= 1e15 {
        return None;
    }
    let exact = format!("{:.80}", x.abs());
    let (whole, frac) = exact.split_once('.')?;
    let (first, rest) = frac.split_at(1);
    let rest = rest.trim_end_matches('0');
    let mut tenths: i64 = whole.parse::<i64>().ok()? * 10 + first.parse::<i64>().ok()?;
    let half = "5";
    let up = match rest.cmp(half) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => tenths % 2 == 1,
    };
    tenths += i64::from(up);
    let v: f64 = format!("{}.{}", tenths / 10, tenths % 10).parse().ok()?;
    Some(if x < 0. { -v } else { v })
}

impl Battle {
    /// The lost fight at `stage` (variant 0) read the way reports.defeat reads it.
    pub(crate) fn defeat(&mut self, stage: i64, boss_trait: &str, elements: &[String]) -> Option<Defeat> {
        use serde_json::{json, Value};
        self.stage = stage;
        self.variant = 0;
        let log = self.run()?;
        // Python indexes dealt[f.actor] for any actor below 3, negative ones from the end
        let slot = |a: i64| usize::try_from(if a < 0 { a + 3 } else { a }).ok().filter(|&i| i < 3);
        let (mut dealt, mut taken, mut healed) = ([0i64; 3], [0i64; 3], [0i64; 3]);
        let mut died: [Option<Value>; 3] = [None, None, None];
        let mut died_at = [0f64; 3];
        let mut trait_damage: i64 = 0;
        for f in log.frames.iter().skip(1) {
            let actor = f.4;
            for &(idx, v, _) in &f.5 {
                if idx >= 3 && v < 0 && actor < 3 {
                    let i = slot(actor)?;
                    dealt[i] = dealt[i].checked_sub(v)?;
                } else if idx < 3 && v < 0 {
                    taken[idx] = taken[idx].checked_sub(v)?;
                    if f.6 == "Thiêu đốt" || actor < 3 {
                        trait_damage = trait_damage.checked_sub(v)?;
                    }
                } else if idx < 3 && v > 0 {
                    healed[idx] = healed[idx].checked_add(v)?;
                }
            }
            for i in 0..3 {
                if self.team[i].hp != 0 && died[i].is_none() && f.1[i] == 0 {
                    let (at, t) = if actor == -1 { (json!(0), 0.) } else { (json!(f.0), f.0) };
                    died[i] = Some(at);
                    died_at[i] = t;
                }
            }
        }
        let first: i64 = log.frames.first()?.2.iter().sum();
        let last: i64 = log.frames.last()?.2.iter().sum();
        let left = last as f64 / first.max(1) as f64;
        let total: i64 = self.team.iter().map(|u| u.hp).sum();
        if trait_damage.abs() >= 1 << 53 || total.abs() >= 1 << 53 {
            return None;
        }
        let mut tips = vec![];
        if log.reason == "Hết giờ" || left > 0.5 {
            tips.push("Thiếu sát thương: tăng ATK, chí mạng, ST boss, xuyên giáp".to_string());
        }
        if (0..3).any(|i| died[i].is_some() && died_at[i] < log.duration / 2.) {
            tips.push("Chết sớm: tăng HP, giảm ST, né, chặn đòn; xếp tank (Bram) vào đội".to_string());
        }
        if trait_damage as f64 > total as f64 * 0.3 {
            tips.push("Đặc tính boss gây nhiều ST: tăng kháng hiệu ứng".to_string());
        }
        for (mark, tip) in [
            ("Cổ đại", "Boss Cổ đại có giáp dày: tăng xuyên giáp"),
            ("Huyết nguyệt", "Boss hút máu: dồn ST nhanh (chí mạng, chiêu)"),
            ("Bóng ma", "Boss né đòn: tướng đánh nhanh, nhiều đòn"),
        ] {
            if boss_trait.contains(mark) {
                tips.push(tip.to_string());
            }
        }
        let resisted = log.resist;
        let clash = (0..3).any(|i| self.team[i].hp != 0 && self.team[i].element == resisted);
        if resisted != 0 && clash {
            let name = elements.get(usize::try_from(resisted).ok()?)?;
            tips.push(format!("Boss kháng hệ {name}: đổi tướng khác hệ"));
        }
        if tips.is_empty() {
            tips.push("Suýt thắng: nâng cấp thêm một chút".to_string());
        }
        let at = if log.duration == 2. { json!(2) } else { json!(round_tenth(log.duration)?) };
        let heroes = (0..3)
            .filter(|&i| self.team[i].hp != 0)
            .map(|i| json!([self.team[i]._hero, dealt[i], taken[i], healed[i], died[i].clone()]))
            .collect();
        Some(Defeat {
            reason: log.reason,
            left: round(left * 100.),
            at,
            heroes,
            tips,
        })
    }
}

#[test]
fn python_round_tenth() {
    for (x, want) in [(0.25, 0.2), (0.35, 0.3), (0.75, 0.8), (12.25, 12.2), (12.35, 12.3), (2.05, 2.0), (7.0, 7.0), (19.96, 20.0)] {
        assert_eq!(round_tenth(x), Some(want), "{x}");
    }
}
