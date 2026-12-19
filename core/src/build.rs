//! Resolve a hero's pre-synergy stats. The candidate item is applied to gear
//! only. Socket bonuses still come from the equipped gear, as in the game.
use crate::skills::{Loadout, Rune, Stats};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashSet;

#[derive(Deserialize)]
pub struct Build {
    hero: usize,
    base: [f64; 2],
    kit: usize,
    element: i64,
    level: i64,
    rune: f64,
    souls: i64,
    gear: Vec<Option<Vec<Value>>>,
    sockets: Vec<Rune>,
    loadout: Loadout,
    training: crate::progress::Training,

    stars: i64,
    skin: Option<(String, f64)>,
    title: Option<(String, f64)>,
    pets: Vec<i64>,
    pet: i64,
    legacy: Vec<i64>,
    orders: Stats,
}

const LEGACY: [&str; 10] = [
    "atk", "hp", "atk%", "hp", "atk", "speed%", "hp%", "crit%", "hp%", "crit%",
];
const ZONES: [&str; 10] = [
    "life", "guard", "force", "drain", "speed", "evade", "guard", "crit", "bonus", "boss",
];
const LEGENDS: [(&str, f64); 8] = [
    ("venom", 15.),
    ("undying", 30.),
    ("thorns", 15.),
    ("double", 10.),
    ("execute", 40.),
    ("guardian", 8.),
    ("focus", 25.),
    ("fury", 15.),
];

fn add(map: &mut Stats, key: &str, v: f64) {
    *map.entry(key.to_owned()).or_default() += v;
}
fn merge(map: &mut Stats, other: &Stats) {
    for (k, v) in other {
        add(map, k, *v);
    }
}
pub(crate) fn number(v: f64) -> Value {
    if v.fract() == 0. {
        json!(v as i64)
    } else {
        json!(v)
    }
}
fn main_value(raw: f64, kind: &str, meta: &Value) -> f64 {
    let value = raw
        * (1.
            + 0.06 * meta["level"].as_f64().unwrap_or_default()
            + 0.18 * meta["stars"].as_f64().unwrap_or_default());
    let knee = if matches!(kind, "atk%" | "hp%" | "bonus%" | "boss%") {
        12.
    } else {
        6.
    };
    let value = if kind.ends_with('%') && value > knee {
        knee + 2. * knee * (value - knee) / (value + knee)
    } else {
        value
    };
    value.round_ties_even()
}

impl Build {
    pub fn resolve(&self) -> Option<Value> {
        let mut mods = Stats::new();
        let mut perks = HashSet::new();
        let skills = self
            .loadout
            .resolve(self.hero, self.kit, &self.sockets, &self.orders)?;
        let mut special = skills.special;
        let mut legend = skills.policy;
        let mut sets = [0; 3];
        let mut zones = [0; 10];
        let (mut flat_atk, mut flat_hp, mut force) = (0., 0., 0.);
        for item in self.gear.iter().flatten() {
            let meta = item.get(7).unwrap_or(&Value::Null);
            let kind = meta["main"]
                .as_str()
                .filter(|v| !v.is_empty())
                .unwrap_or(*LEGACY.get(item.get(1)?.as_u64()? as usize)?);
            let v = main_value(item.get(3)?.as_f64()?, kind, meta);
            match kind {
                "atk" => flat_atk += v,
                "hp" => flat_hp += v,
                "atk%" => force += v,
                "hp%" => add(&mut mods, "life", v),
                k => add(&mut mods, k.strip_suffix('%')?, v),
            }
            let source = meta["source_level"]
                .as_i64()
                .filter(|v| *v != 0)
                .unwrap_or(item.get(4)?.as_i64()?);
            let zone = meta["zone"]
                .as_i64()
                .unwrap_or((source - 1).div_euclid(10).rem_euclid(10));
            *zones.get_mut(zone as usize)? += 1;
        }
        for item in self.gear.iter().flatten() {
            let meta = item.get(7).unwrap_or(&Value::Null);
            if let Some(i) = meta["legend"].as_i64() {
                let (k, v) = LEGENDS[i.rem_euclid(8) as usize];
                add(&mut legend, k, v);
            }
            if meta["unique"]
                .as_bool()
                .unwrap_or_else(|| meta["unique"].as_i64().unwrap_or_default() != 0)
            {
                add(&mut mods, "boss", 20.);
            }
            if let Some(set) = meta["set"].as_u64() {
                *sets.get_mut(set as usize)? += 1;
            }
            if let Some(gems) = meta["gems"].as_array() {
                for gem in gems {
                    let (k, v) = match gem.as_str()? {
                        "Ruby" => ("force", 6.),
                        "Onyx" => ("guard", 4.),
                        "Opal" => ("crit", 5.),
                        _ => return None,
                    };
                    add(&mut mods, k, v);
                }
            }
            if let Some(lines) = item.get(5) {
                for (k, v) in lines.as_object()? {
                    add(&mut mods, k, v.as_f64()?);
                }
                perks.insert(item.get(6)?.as_str()?);
            }
        }
        merge(&mut mods, &skills.sockets);
        for (n, k) in zones.into_iter().zip(ZONES) {
            if n >= 4 {
                add(&mut mods, "force", 6.);
                add(&mut mods, "life", 6.);
            }
            if n >= 6 {
                add(&mut mods, k, 10.);
            }
            if n >= 8 {
                add(&mut mods, k, 25.);
            }
        }
        for (n, k) in sets.into_iter().zip(["force", "life", "speed"]) {
            if n >= 2 {
                add(&mut mods, k, if n == 2 { 10. } else { 22. });
            }
        }
        merge(&mut mods, &skills.passive);
        if let Some((k, v)) = &self.skin {
            add(&mut mods, k, *v);
        }
        for key in ["force", "life"] {
            add(&mut mods, key, 5. * self.stars as f64);
        }
        if let Some((k, v)) = &self.title {
            add(&mut mods, k, *v);
        }
        for (i, (&n, k)) in self
            .pets
            .iter()
            .zip(["force", "life", "speed", "crit", "drain", "boss"])
            .enumerate()
        {
            let v = n as f64
                * [3., 5., 2., 1., 1., 3.][i]
                * if self.pet == i as i64 { 1.5 } else { 1. }
                * if n >= 10 { 1.5 } else { 1. };
            add(&mut mods, k, v.round_ties_even());
        }
        let mut training = Stats::new();
        let break_bonus = self.training.apply(&mut training);
        merge(&mut mods, &training);
        for (&n, (k, v, perk, p)) in self.legacy.iter().zip([
            ("boss", 5., "execute", 20.),
            ("guard", 2., "undying", 25.),
            ("speed", 3., "focus", 20.),
        ]) {
            add(&mut mods, k, v * n.min(3) as f64);
            if n >= 4 {
                add(&mut legend, perk, p);
            }
        }
        for (n, (k, v)) in
            sets.into_iter()
                .zip([("execute", 25.), ("guardian", 10.), ("focus", 25.)])
        {
            if n >= 4 {
                add(&mut legend, k, v);
            }
        }
        if self.pet >= 0 && *self.pets.get(self.pet as usize)? >= 10 {
            special.insert("pet_aid".into(), 1.);
        }
        merge(&mut special, &legend);
        let mult = (1. + 0.15 * (self.level - 1) as f64) * (1. + 0.06 * self.rune) * break_bonus;
        let perm = 1. + self.souls as f64 * 0.05;
        let stat = |k: &str| mods.get(k).copied().unwrap_or_default();
        let atk = (perm * (self.base[0] * mult + flat_atk) * (1. + (force + stat("force")) / 100.))
            .round_ties_even();
        let hp = (perm * (self.base[1] * mult + flat_hp * 6.) * (1. + stat("life") / 100.))
            .round_ties_even();
        if atk.abs() > 1e15 || hp.abs() > 1e15 {
            return None;
        }
        let speed =
            [1., 1.25, 0.9, 1., 1.4, 0.9, 0.95, 1.1].get(self.kit)? * (1. + stat("speed") / 100.);
        let spec = special
            .into_iter()
            .map(|(k, v)| (k, number(v)))
            .collect::<Vec<_>>();
        let mut unit = json!([
            self.hero,
            number(atk),
            number(hp),
            speed,
            number((5. + stat("crit")).min(100.)),
            number(stat("bonus")),
            number(stat("guard").min(75.)),
            number(stat("drain")),
            number(stat("boss")),
            number(stat("haste").min(75.)),
            number(stat("evade").min(65.)),
            perks.contains("echo"),
            perks.contains("ward"),
            perks.contains("rage"),
            0,
            number(stat("pierce").min(60.)),
            number(stat("block").min(50.)),
            number(stat("regen").min(10.)),
            number(stat("resist").min(75.)),
            number(stat("elem")),
            self.element,
            1,
            skills.acts,
            spec
        ]);
        // Rune percentages stay floats unless the integer cap wins the min.
        for (k, i, cap) in [
            ("crit", 4, 100.),
            ("bonus", 5, f64::INFINITY),
            ("guard", 6, 75.),
            ("drain", 7, f64::INFINITY),
            ("boss", 8, f64::INFINITY),
            ("haste", 9, 75.),
            ("evade", 10, 65.),
            ("pierce", 15, 60.),
            ("elem", 19, f64::INFINITY),
        ] {
            if skills.sockets.contains_key(k) && unit[i].as_f64()? < cap {
                unit[i] = json!(unit[i].as_f64()?);
            }
        }
        Some(unit)
    }
}
