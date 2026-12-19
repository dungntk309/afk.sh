//! engine.roll and loot.enrich: item drops from Python's global random stream.

use crate::random::Random;
use serde::Deserialize;
use serde_json::{json, Map, Value};

type Step<T> = Result<T, &'static str>;

fn need<T>(v: Option<T>, why: &'static str) -> Step<T> {
    v.ok_or(why)
}

/// Item tables from config and loot.py, sent by native.team_data.
#[derive(Deserialize, Default)]
pub struct Tables {
    /// loot.AFFIX: key -> [name, lo, hi], in config order
    pub affixes: Map<String, Value>,
    pub offense: Vec<String>,
    pub defense: Vec<String>,
    pub guardian: Vec<i64>,
    /// loot.LINES
    pub lines: Vec<i64>,
    /// list(loot.PASSIVE)
    pub passives: Vec<String>,
    /// engine.CHEST and engine.ZONE
    pub chests: Vec<String>,
    pub zones: Vec<String>,
    /// engine.POOL[slot]
    pub pool: Vec<Vec<String>>,
}

/// engine.roll's rarity weights per chest tier.
const WEIGHTS: [[i64; 6]; 5] = [
    [60, 28, 10, 2, 0, 0],
    [15, 42, 31, 10, 2, 0],
    [0, 10, 45, 35, 10, 0],
    [0, 0, 10, 50, 40, 0],
    [0, 0, 0, 20, 80, 0],
];

/// Python round() of a float to an int.
pub fn round_value(x: f64) -> Step<i64> {
    round(x)
}

fn round(x: f64) -> Step<i64> {
    let r = x.round_ties_even();
    if r.is_finite() && r.abs() < 9.0e18 {
        Ok(r as i64)
    } else {
        Err("overflow")
    }
}

/// engine.gear_tier
pub fn gear_tier(level: i64) -> i64 {
    if level < 25 {
        [0, 10, 25].into_iter().filter(|&t| t <= level.max(0)).max().unwrap_or(0)
    } else {
        25 * level.div_euclid(25)
    }
}

/// engine.need_level
pub fn need_level(s: i64) -> i64 {
    gear_tier(if s <= 100 { 2 * (s - 1) } else { s + 98 })
}

/// engine.main_value
fn main_value(kind: &str, slot: i64, value: i64) -> Step<i64> {
    let v = value as f64;
    Ok(match kind {
        "atk" if slot == 0 => value,
        "hp" if slot == 1 => value,
        "atk" | "hp" => round(v * 0.5)?.max(1),
        "atk%" => round(if slot == 2 { 3. } else { 2. } * v.powf(0.6))?.max(1),
        "hp%" => round(2. * v.powf(0.6))?.max(1),
        "speed%" => round(0.8 * v.powf(0.45))?.max(1),
        "bonus%" => round(1.5 * v.powf(0.5))?.max(1),
        _ => round(0.6 * v.powf(0.4))?.max(1),
    })
}

impl Tables {
    fn affix(&self, k: &str) -> Step<(i64, i64)> {
        let a = need(self.affixes.get(k), "affix")?;
        Ok((need(a[1].as_i64(), "affix")?, need(a[2].as_i64(), "affix")?))
    }

    /// loot.add_line
    pub(crate) fn add_line(&self, lines: &mut Map<String, Value>, slot: i64, r: i64, rng: &mut Random) -> Step<()> {
        let j = lines.len() as i64;
        let group = if (j + i64::from(self.guardian.contains(&slot))) % 2 == 0 {
            &self.offense
        } else {
            &self.defense
        };
        let mut choices: Vec<&str> =
            group.iter().map(String::as_str).filter(|k| !lines.contains_key(*k)).collect();
        if choices.is_empty() {
            choices = self.affixes.keys().map(String::as_str).filter(|k| !lines.contains_key(*k)).collect();
        }
        if choices.is_empty() {
            return Ok(());
        }
        let key = choices[rng.choice(choices.len())];
        let (lo, hi) = self.affix(key)?;
        if hi < lo {
            return Err("affix");
        }
        let big = r >= 3 && rng.random() < if r == 5 { 0.22 } else { 0.10 };
        let v = if big { round(hi as f64 * 1.5)? } else { rng.randint(lo, hi) };
        lines.insert(key.into(), v.into());
        Ok(())
    }

    /// loot.enrich: affix lines and the passive of a fresh item.
    pub fn enrich(&self, slot: i64, rarity: i64, rng: &mut Random) -> Step<(Map<String, Value>, String)> {
        let mut lines = Map::new();
        for _ in 0..*need(usize::try_from(rarity).ok().and_then(|r| self.lines.get(r)), "lines")? {
            self.add_line(&mut lines, slot, rarity, rng)?;
        }
        let passive = if rarity >= 4 && !self.passives.is_empty() {
            self.passives[rng.choice(self.passives.len())].clone()
        } else if rarity >= 4 {
            return Err("passives");
        } else {
            String::new()
        };
        Ok((lines, passive))
    }

    /// engine.roll(s, t, heroes, boss=boss) with no target.
    pub fn roll(&self, rng: &mut Random, source: i64, t: i64, heroes: &[i64], boss: bool, today: &str) -> Step<Value> {
        self.roll_full(rng, source, t, Some(heroes), None, boss, today)
    }

    /// engine.roll(s, t, target=(h, slot), rng=rng): heroes stays the default 4.
    pub fn roll_at(&self, rng: &mut Random, source: i64, t: i64, target: (i64, i64), today: &str) -> Step<Value> {
        self.roll_full(rng, source, t, None, Some(target), false, today)
    }

    #[allow(clippy::too_many_arguments)]
    fn roll_full(
        &self,
        rng: &mut Random,
        source: i64,
        t: i64,
        heroes: Option<&[i64]>,
        target: Option<(i64, i64)>,
        boss: bool,
        today: &str,
    ) -> Step<Value> {
        let s = if target.is_some() {
            source
        } else if boss && rng.random() < 0.2 {
            source + 5
        } else if source == 1 && !boss {
            1
        } else if source + 3 >= 1 {
            rng.randint((source - 3).max(1), source + 3)
        } else {
            return Err("stage");
        };
        let pick = match heroes {
            Some([]) => return Err("heroes"),
            Some(list) => list[rng.choice(list.len())],
            None => rng.range(4) as i64,
        };
        let (h, slot) = match target {
            Some(t) => t,
            None => (pick, rng.range(10) as i64),
        };
        if !(0..10).contains(&slot) {
            return Err("slot");
        }
        let weights = need(usize::try_from(t).ok().and_then(|t| WEIGHTS.get(t)), "tier")?;
        let rarity = rng.choices(weights) as i64;
        let scale = 1.062f64.powf((s.min(100) - 1) as f64)
            * (1. + (s - 100).max(0) as f64 * 0.11).powf(1.3);
        let value = round((2 + rarity * 2) as f64 * scale * rng.uniform(0.8, 1.2))?.max(1);
        let pool = need(self.pool.get(slot as usize).filter(|p| !p.is_empty()), "pool")?;
        let kind = need(pool.get(rng.choice(pool.len())), "pool")?.clone();
        let value = main_value(&kind, slot, value)?;
        let need_lv = need_level(s);
        let (lines, passive) = self.enrich(slot, rarity, rng)?;
        let zone = (source - 1).div_euclid(10).rem_euclid(10);
        let origin = format!(
            "{}{} • {}",
            if boss { "Boss " } else { "" },
            need(self.chests.get(t as usize), "chest")?,
            need(self.zones.get(zone as usize), "zone")?
        );
        Ok(json!([h, slot, rarity, value, need_lv, lines, passive, {
            "level": 0, "stars": 0, "locked": false, "gems": [], "origin": origin,
            "day": today, "set": (need_lv - 1).rem_euclid(3), "main": kind,
            "source_level": source, "zone": zone,
        }]))
    }
}

#[test]
fn tiers() {
    assert_eq!([need_level(1), need_level(6), need_level(14), need_level(40), need_level(130)], [0, 10, 25, 75, 225]);
}
