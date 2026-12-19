//! Resolve equipped skills from the same data pack as the UI.
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub type Stats = BTreeMap<String, f64>;
#[derive(Deserialize)]
pub struct Loadout {
    lv: BTreeMap<String, i64>,
    act: Vec<String>,
    pas: Vec<String>,
    mods: BTreeMap<String, Option<Vec<Option<usize>>>>,
}
#[derive(Deserialize)]
pub struct Rune {
    kind: String,
    #[serde(default)]
    level: i64,
    #[serde(default)]
    main: f64,
    #[serde(default)]
    subs: Stats,
    #[serde(default)]
    slot: usize,
    #[serde(default)]
    plus: i64,
}

#[derive(Default)]
pub struct Resolved {
    pub acts: Vec<Value>,
    pub passive: Stats,
    pub special: Stats,
    pub sockets: Stats,
    pub policy: Stats,
}

pub(crate) fn data(hero: usize, kit: usize) -> Option<&'static Value> {
    if let Some(pack) = crate::host::pack() {
        let kits = &pack["pages"]["kits"]["kits"];
        return kits.get(hero).or_else(|| kits.get(kit));
    }
    static DATA: OnceLock<Vec<Value>> = OnceLock::new();
    let kits = DATA.get_or_init(|| {
        let mut kits: Vec<Value> =
            serde_json::from_str(include_str!("../../afk_sh/data/kits.json"))
                .expect("bundled kits");
        for k in &mut kits {
            for active in k["actives"].as_array_mut().unwrap() {
                let mods = active["mods"].as_array_mut().unwrap();
                if mods.len() == 3 {
                    mods.push(json!([
                        {"name": "Thức tỉnh · Bạo", "desc": "+60% ST", "mult": 0.6},
                        {"name": "Thức tỉnh · Tốc", "desc": "Hồi chiêu −25%, +1 đòn", "cd": -0.25, "hits": 1},
                    ]));
                }
            }
        }
        kits
    });
    kits.get(hero).or_else(|| kits.get(kit))
}

// Decimal rounding uses the exact binary value, including halfway cases.
// Multiplying by 1000 first would double-round some Python skill multipliers.
fn decimal(x: f64, digits: usize) -> f64 {
    format!("{x:.digits$}").parse().unwrap()
}

/// kits.active for skill data s at level lv with upgrade picks.
pub(crate) fn active_of(s: &Value, lv: i64, choices: &[Option<usize>]) -> Option<Value> {
    active(s, lv, choices)
}

fn active(s: &Value, lv: i64, choices: &[Option<usize>]) -> Option<Value> {
    let mut cd = s["cd"].as_f64()?;
    let mut mult = s["mult"].as_f64()?;
    let mut target = s["target"].as_str()?;
    let mut elem = s["elem"].as_i64().unwrap_or(0);
    let mut hits = s["hits"].as_i64()?;
    let mut fx: Stats = serde_json::from_value(s["fx"].clone()).ok()?;
    for (tier, pick) in choices.iter().enumerate() {
        let Some(index) = pick else {
            continue;
        };
        for (k, v) in s["mods"][tier][*index].as_object()? {
            match k.as_str() {
                "name" | "desc" => {}
                "cd" => cd *= 1. + v.as_f64()?,
                "mult" => mult *= 1. + v.as_f64()?,
                "hits" => hits += v.as_i64()?,
                "elem" => elem = v.as_i64()?,
                "target" => target = v.as_str()?,
                "power" => {
                    for value in fx.values_mut() {
                        *value *= 1. + v.as_f64()?;
                    }
                }
                _ => *fx.entry(k.clone()).or_default() += v.as_f64()?,
            }
        }
    }
    let steps = (lv - 1) as f64;
    let effects = fx
        .into_iter()
        .map(|(key, v)| {
            let value = if matches!(key.as_str(), "stun" | "freeze" | "taunt") {
                super::build::number(decimal(v, 3))
            } else {
                json!(decimal(v * (1. + 0.05 * steps), 3))
            };
            (key, value)
        })
        .collect::<Vec<_>>();
    Some(json!([
        s["name"],
        ((cd * (1. - 0.015 * steps)).round_ties_even() as i64).max(12),
        decimal(mult * (1. + 0.08 * steps), 3),
        target,
        hits,
        elem,
        effects
    ]))
}

impl Loadout {
    pub fn resolve(
        &self,
        hero: usize,
        kit: usize,
        runes: &[Rune],
        orders: &Stats,
    ) -> Option<Resolved> {
        let data = data(hero, kit)?;
        let mut result = Resolved::default();
        let mut bonus = BTreeMap::<usize, i64>::new();
        let mut sets = BTreeMap::<&str, i64>::new();
        for r in runes {
            if r.kind == "skill" {
                *bonus.entry(r.slot).or_default() += r.plus;
                continue;
            }
            *sets.entry(&r.kind).or_default() += 1;
            *result.sockets.entry(r.kind.clone()).or_default() +=
                decimal(r.main * (1. + 0.08 * r.level as f64), 1);
            for (k, v) in &r.subs {
                *result.sockets.entry(k.clone()).or_default() += v;
            }
        }
        for (key, n) in sets {
            if n < 4 {
                continue;
            }
            let v = match key {
                "force" | "life" | "bonus" | "boss" => 12.,
                "speed" | "pierce" => 6.,
                "crit" | "guard" | "drain" | "haste" => 5.,
                "evade" => 4.,
                "elem" => 10.,
                _ => return None,
            };
            *result.sockets.get_mut(key)? += v;
        }
        if let Some(&row) = orders.get("row").filter(|&&v| v != 0.) {
            result.policy.insert("row".into(), row);
        }
        for (slot, id) in self.act.iter().enumerate() {
            let level = self.lv.get(id).copied().unwrap_or(0);
            if level == 0 {
                continue;
            }
            let index = id.strip_prefix('a')?.parse::<usize>().ok()?;
            let picks = self
                .mods
                .get(id)
                .and_then(|v| v.as_deref())
                .unwrap_or_default();
            let lv = level.max(1) + bonus.get(&slot).copied().unwrap_or(0);
            if let Some(&v) = orders.get(id).filter(|&&v| v != 0.) {
                result
                    .policy
                    .insert(format!("rule{}", result.acts.len()), v);
            }
            result
                .acts
                .push(active(&data["actives"][index], lv, picks)?);
        }
        for id in &self.pas {
            let lv = self.lv.get(id).copied().unwrap_or(0);
            if lv == 0 {
                continue;
            }
            let index = id.strip_prefix('p')?.parse::<usize>().ok()?;
            let skill = &data["passives"][index];
            for (kind, out) in [
                ("stat", &mut result.passive),
                ("special", &mut result.special),
            ] {
                for (k, v) in skill[kind].as_object()? {
                    *out.entry(k.clone()).or_default() += v.as_f64()? * lv as f64;
                }
            }
        }
        Some(result)
    }
}

#[derive(Deserialize)]
pub struct Allocation {
    state: Loadout,
    level: i64,
    breaks: i64,
    reborn: i64,
    extra: i64,
    books: i64,
}

impl Allocation {
    pub fn auto(mut self) -> Option<Value> {
        let mut free = 1
            + self.level / 2
            + self.extra
            + self.breaks
            + 2 * crate::progress::major_count(self.breaks)
            - self.state.lv.values().sum::<i64>();
        let mut learned = Vec::new();
        let active_slots = 2 + usize::from(self.level >= 100) + usize::from(self.reborn >= 2);
        let passive_slots = 3 + usize::from(self.level >= 60) + usize::from(self.level >= 150);
        let actives = [1, 1, 20, 50, 100, 150];
        let passives = [1, 1, 1, 20, 40, 70, 120, 180];
        for (worn, prefix, room, unlocks) in [
            (&mut self.state.act, 'a', active_slots, &actives[..]),
            (&mut self.state.pas, 'p', passive_slots, &passives[..]),
        ] {
            for (idx, &unlock) in unlocks.iter().enumerate() {
                if worn.len() >= room || free <= 0 {
                    break;
                }
                let id = format!("{prefix}{idx}");
                if self.level < unlock || worn.contains(&id) {
                    continue;
                }
                let lv = self.state.lv.entry(id.clone()).or_default();
                if *lv == 0 {
                    *lv = 1;
                    free -= 1;
                    learned.push(id.clone());
                }
                worn.push(id);
            }
        }
        while free > 0 {
            let mut choices = Vec::new();
            for id in self.state.act.iter().chain(&self.state.pas) {
                let active = id.starts_with('a');
                let current = self.state.lv.get(id).copied().unwrap_or(0);
                let cap =
                    (self.level / 5)
                        .max(1)
                        .min(if active { 20 + 5 * self.reborn } else { 10 });
                let price = if active && current != 0 {
                    current / 2 + 1
                } else {
                    0
                };
                if current < cap && price <= self.books {
                    choices.push((current as f64 / cap as f64, id, price));
                }
            }
            let Some((_, id, price)) = choices
                .into_iter()
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1)))
            else {
                break;
            };
            self.books -= price;
            *self.state.lv.entry(id.clone()).or_default() += 1;
            learned.push(id.clone());
            free -= 1;
        }
        Some(json!([learned, self.state.act, self.state.pas, self.books]))
    }
}
