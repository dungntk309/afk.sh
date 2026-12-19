//! Gear actions: forge.apply (lock, enhance, stars, ascend, reroll, engrave,
//! refine and the rune sockets), forge.ascend, and the rune bag
//! (runes.enhance, put_in, take_out, auto, salvage_low and a dungeon sweep).
//!
//! Items are named by where they sit: ["gear", hero, slot] or ["bag", n]. A
//! rune is ["rune_bag", n] or an item spot followed by its socket. Every value
//! the reference would read in a way this file does not follow (a short item
//! Python fills in a throwaway dict, a negative index Python counts from the
//! end, a float where Python keeps an int) is an error, so the host runs the
//! reference instead. A dungeon floor not cleared yet needs a fight: that run
//! stays in Python.
use super::{commas, item_value, need, party, protected, Game, Step};
use crate::arena::round_tenth;
use crate::random::Random;
use serde::Deserialize;
use serde_json::{json, Map, Value};

/// forge.py and runes.py constants, sent by native.gear_tables.
#[derive(Deserialize)]
pub struct Tables {
    pub(super) stones: Vec<String>,
    pub(super) ascend: Vec<i64>,
    pub(super) pity: i64,
    pub(super) reroll_dust: i64,
    /// runes.KINDS: (kind, name, value at ★6 +0), in order
    pub(super) kinds: Vec<(String, String, f64)>,
    /// runes.STAT_NAME
    pub(super) stat: Map<String, Value>,
    pub(super) grade: Vec<f64>,
    pub(super) sockets: Vec<i64>,
    pub(super) max_level: i64,
    pub(super) tickets: i64,
    pub(super) floors: i64,
    pub(super) skill: String,
    pub(super) seals: Vec<String>,
    pub(super) marks: Vec<String>,
}

impl Tables {
    pub(super) fn kind(&self, k: &str) -> Step<(&str, f64)> {
        let (_, name, v) = need(self.kinds.iter().find(|(x, _, _)| x == k), "rune")?;
        Ok((name, *v))
    }
    pub(super) fn stat(&self, k: &str) -> Step<&str> {
        need(self.stat.get(k).and_then(Value::as_str), "rune")
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Spot {
    Gear(usize, usize),
    Bag(usize),
}

pub(super) fn index(v: Option<&Value>) -> Step<usize> {
    need(v.and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()), "spot")
}

impl Tables {
    pub(super) fn stone_name(&self, k: usize) -> Step<String> {
        need(self.stones.get(k), "stones").cloned()
    }
}

impl Spot {
    pub(super) fn parse(v: &Value) -> Step<Spot> {
        let a = need(v.as_array(), "spot")?;
        Ok(match a.first().and_then(Value::as_str) {
            Some("gear") if a.len() == 3 => Spot::Gear(index(a.get(1))?, index(a.get(2))?),
            Some("bag") if a.len() == 2 => Spot::Bag(index(a.get(1))?),
            _ => return Err("spot"),
        })
    }
    pub(super) fn value(self) -> Value {
        match self {
            Spot::Gear(h, s) => json!(["gear", h, s]),
            Spot::Bag(n) => json!(["bag", n]),
        }
    }
}

/// Where a rune sits: the rune bag, or a socket of an item.
pub(super) enum RuneSpot {
    Bag(usize),
    Socket(Spot, usize),
}

impl RuneSpot {
    pub(super) fn parse(v: &Value) -> Step<RuneSpot> {
        let a = need(v.as_array(), "spot")?;
        match a.first().and_then(Value::as_str) {
            Some("rune_bag") if a.len() == 2 => Ok(RuneSpot::Bag(index(a.get(1))?)),
            Some(_) if a.len() >= 3 => {
                let item = Spot::parse(&Value::Array(a[..a.len() - 1].to_vec()))?;
                Ok(RuneSpot::Socket(item, index(a.last())?))
            }
            _ => Err("spot"),
        }
    }
}

pub(super) fn int(v: Option<&Value>) -> Step<i64> {
    need(v.and_then(Value::as_i64), "number")
}
pub(super) fn add(a: i64, b: i64) -> Step<i64> {
    need(a.checked_add(b), "overflow")
}
pub(super) fn sub(a: i64, b: i64) -> Step<i64> {
    need(a.checked_sub(b), "overflow")
}
pub(super) fn mul(a: i64, b: i64) -> Step<i64> {
    need(a.checked_mul(b), "overflow")
}
pub(super) fn tenth(x: f64) -> Step<f64> {
    need(round_tenth(x), "number")
}

/// Python's round(x) of a float.
pub(super) fn round(x: f64) -> Step<i64> {
    crate::items::round_value(x)
}

/// f"{x:g}" for the values a rune holds; anything else goes to Python.
pub(super) fn fmt_g(x: f64) -> Step<String> {
    if x == 0. {
        return Ok(if x.is_sign_negative() { "-0" } else { "0" }.into());
    }
    if !(1e-4..1e5).contains(&x.abs()) {
        return Err("format");
    }
    let s = format!("{x}");
    let digits = s.trim_start_matches('-').replace('.', "");
    if digits.trim_start_matches('0').len() > 6 {
        return Err("format");
    }
    Ok(s)
}

/// sum() of floats: compensated from Python 3.12.
pub(super) fn fsum(values: &[f64], compensated: bool) -> f64 {
    let (mut total, mut error) = (0f64, 0f64);
    for &x in values {
        let next = total + x;
        if compensated {
            error += if total.abs() >= x.abs() { (total - next) + x } else { (x - next) + total };
        }
        total = next;
    }
    if compensated && error != 0. && error.is_finite() {
        total + error
    } else {
        total
    }
}

/// random.shuffle
pub(super) fn shuffle<T>(rng: &mut Random, x: &mut [T]) {
    for i in (1..x.len()).rev() {
        let j = rng.range(i + 1);
        x.swap(i, j);
    }
}

/// random.choices(range(len(weights)), weights)[0] with float weights.
pub(super) fn choices(rng: &mut Random, weights: &[f64]) -> Step<usize> {
    let mut cum = Vec::with_capacity(weights.len());
    let mut t = 0f64;
    for w in weights {
        t += w;
        cum.push(t);
    }
    let total = need(cum.last().copied(), "weights")? + 0.;
    if total <= 0. || !total.is_finite() {
        return Err("weights");
    }
    let x = rng.random() * total;
    let hi = weights.len() - 1;
    Ok(cum[..hi].partition_point(|&c| c <= x))
}

pub(super) fn rune_obj(r: &Value) -> Step<&Map<String, Value>> {
    need(r.as_object(), "rune")
}

impl Tables {
    /// runes.main_value
    pub(super) fn main_value(&self, r: &Value) -> Step<f64> {
        let r = rune_obj(r)?;
        let main = match r.get("main") {
            None => 0.,
            Some(v) => need(v.as_f64(), "rune")?,
        };
        tenth(main * (1. + 0.08 * int(r.get("level"))? as f64))
    }

    /// runes.name
    pub(super) fn rune_name(&self, rune: &Value) -> Step<String> {
        let r = rune_obj(rune)?;
        let stars = "★".repeat(usize::try_from(int(r.get("grade"))?).unwrap_or(0));
        let level = int(r.get("level"))?;
        let plus = if level != 0 { format!(" +{level}") } else { String::new() };
        let kind = need(r.get("kind").and_then(Value::as_str), "rune")?;
        if kind == self.skill {
            let slot = add(int(r.get("slot"))?, 1)?;
            return Ok(format!("Ngộ Đạo {stars}{plus} · chiêu ô {slot} +{} cấp", int(r.get("plus"))?));
        }
        let (label, _) = self.kind(kind)?;
        let mut text = format!(
            "{label} {stars}{plus} · +{}% {}",
            fmt_g(self.main_value(rune)?)?,
            self.stat(kind)?
        );
        let subs = need(r.get("subs").and_then(Value::as_object), "rune")?;
        if !subs.is_empty() {
            let mut parts = vec![];
            for (k, v) in subs {
                parts.push(format!("{} +{}", self.stat(k)?, fmt_g(need(v.as_f64(), "rune")?)?));
            }
            text += &format!(" · {}", parts.join(", "));
        }
        Ok(text)
    }

    /// runes.score
    pub(super) fn score(&self, rune: &Value, compensated: bool) -> Step<f64> {
        let r = rune_obj(rune)?;
        let kind = need(r.get("kind").and_then(Value::as_str), "rune")?;
        if kind == self.skill {
            return Ok(mul(100, int(r.get("plus"))?)? as f64);
        }
        let main = self.main_value(rune)? / self.kind(kind)?.1;
        let mut parts = vec![];
        for (k, v) in need(r.get("subs").and_then(Value::as_object), "rune")? {
            parts.push(need(v.as_f64(), "rune")? / self.kind(k)?.1);
        }
        let subs = fsum(&parts, compensated);
        let weight = if ["force", "life", "crit", "bonus", "speed"].contains(&kind) { 1.3 } else { 1.0 };
        tenth(100. * (main * weight + subs * 0.5) * int(r.get("grade"))? as f64 / 6.)
    }

    /// runes.roll
    pub(super) fn roll(&self, grade: i64, rng: &mut Random, kind: Option<&str>) -> Step<Value> {
        let kind = match kind {
            Some(k) => k.to_string(),
            None => self.kinds[rng.choice(self.kinds.len())].0.clone(),
        };
        let mut rune = Map::new();
        rune.insert("kind".into(), json!(kind));
        rune.insert("grade".into(), json!(grade));
        rune.insert("level".into(), json!(0));
        if kind == self.skill {
            rune.insert("subs".into(), json!({}));
            rune.insert("slot".into(), json!(rng.range(3)));
            rune.insert("plus".into(), json!(sub(grade, 3)?));
            return Ok(Value::Object(rune));
        }
        let g = *need(usize::try_from(grade - 1).ok().and_then(|n| self.grade.get(n)), "grade")?;
        let main = tenth(self.kind(&kind)?.1 * g * rng.uniform(0.7, 1.0))?;
        let mut subs = Map::new();
        for _ in 0..(grade - 3).max(0) {
            let pool: Vec<&str> = self
                .kinds
                .iter()
                .map(|(k, _, _)| k.as_str())
                .filter(|k| *k != kind && !subs.contains_key(*k))
                .collect();
            if pool.is_empty() {
                return Err("rune");
            }
            let stat = pool[rng.choice(pool.len())];
            let v = tenth(self.kind(stat)?.1 * 0.3 * g * rng.uniform(0.5, 1.0))?;
            subs.insert(stat.into(), json!(v));
        }
        rune.insert("subs".into(), Value::Object(subs));
        rune.insert("main".into(), json!(main));
        Ok(Value::Object(rune))
    }

    /// runes.rune_drop
    pub(super) fn rune_drop(&self, floor: i64, rng: &mut Random) -> Step<Vec<Value>> {
        let mut out = vec![];
        if rng.random() < 0.3 + 0.03 * floor as f64 {
            let top = (1 + floor.div_euclid(2)).min(6);
            let weights: Vec<f64> =
                (1..=top).map(|k| 0f64.max(1. - (k - (top - 1)).abs() as f64 * 0.45)).collect();
            let mut grade = choices(rng, &weights)? as i64 + 1;
            if grade == 6 && rng.random() > 0.15 {
                grade = 5;
            }
            out.push(self.roll(grade, rng, None)?);
        }
        if floor >= 6 && rng.random() < 0.004 * (floor - 5) as f64 {
            let top = floor >= 10 && rng.random() < 0.3;
            let grade = (4 + i64::from(floor >= 9) + i64::from(top)).min(6);
            out.push(self.roll(grade, rng, Some(&self.skill.clone()))?);
        }
        Ok(out)
    }
}

impl Game<'_> {
    pub(super) fn item(&self, at: Spot) -> Step<&Value> {
        let v = match at {
            Spot::Gear(h, s) => self.g.get("gear").and_then(|r| r.get(h)).and_then(|r| r.get(s)),
            Spot::Bag(n) => self.g.get("bag").and_then(|b| b.get(n)),
        };
        let v = need(v, "spot")?;
        if !v.is_array() {
            return Err("spot");
        }
        Ok(v)
    }
    pub(super) fn item_mut(&mut self, at: Spot) -> Step<&mut Vec<Value>> {
        let v = match at {
            Spot::Gear(h, s) => self.g.get_mut("gear").and_then(|r| r.get_mut(h)).and_then(|r| r.get_mut(s)),
            Spot::Bag(n) => self.g.get_mut("bag").and_then(|b| b.get_mut(n)),
        };
        need(v.and_then(Value::as_array_mut), "spot")
    }
    /// forge.meta on an attached item; a missing meta is Python's throwaway dict.
    pub(super) fn meta_mut(&mut self, at: Spot) -> Step<&mut Map<String, Value>> {
        need(self.item_mut(at)?.get_mut(7).and_then(Value::as_object_mut), "meta")
    }
    pub(super) fn meta(&self, at: Spot) -> Step<&Map<String, Value>> {
        need(self.item(at)?.get(7).and_then(Value::as_object), "meta")
    }
    pub(super) fn lines(&self, at: Spot) -> Step<&Map<String, Value>> {
        need(self.item(at)?.get(5).and_then(Value::as_object), "item")
    }
    pub(super) fn lines_mut(&mut self, at: Spot) -> Step<&mut Map<String, Value>> {
        need(self.item_mut(at)?.get_mut(5).and_then(Value::as_object_mut), "item")
    }
    pub(super) fn rarity(&self, at: Spot) -> Step<i64> {
        int(self.item(at)?.get(2)).and_then(|r| if r < 0 { Err("item") } else { Ok(r) })
    }

    /// forge.stones: the list, added to the save when missing.
    pub(super) fn stones(&mut self) -> Step<&mut Vec<Value>> {
        let have = self.g.entry("stones").or_insert_with(|| json!([0, 0, 0, 0]));
        let have = need(have.as_array_mut(), "stones")?;
        if have.len() < 4 || have.iter().any(|v| v.as_i64().is_none()) {
            return Err("stones");
        }
        Ok(have)
    }
    pub(super) fn stone(&mut self, k: usize) -> Step<i64> {
        int(self.stones()?.get(k))
    }
    pub(super) fn spend_stone(&mut self, k: usize) -> Step<()> {
        let n = sub(self.stone(k)?, 1)?;
        self.stones()?[k] = json!(n);
        Ok(())
    }
    pub(super) fn affix(&self, k: &str) -> Step<(String, i64, i64)> {
        let a = need(self.data.tables.affixes.get(k).and_then(Value::as_array), "affix")?;
        Ok((
            need(a.first().and_then(Value::as_str), "affix")?.to_string(),
            int(a.get(1))?,
            int(a.get(2))?,
        ))
    }
    pub(super) fn rarity_name(&self, r: i64) -> Step<&str> {
        Ok(need(usize::try_from(r).ok().and_then(|r| self.data.rarity.get(r)), "rarity")?.as_str())
    }

    /// forge.attach with the default source: no date is written.
    pub(super) fn attach(&mut self, at: Spot) -> Step<()> {
        let i = self.item_mut(at)?;
        if i.is_empty() {
            return Ok(());
        }
        if i.len() == 5 {
            i.extend([json!({}), json!("")]);
        }
        if i.len() == 7 {
            let set = int(i.get(4))?.checked_sub(1).map(|n| n.rem_euclid(3));
            i.push(json!({
                "level": 0, "stars": 0, "locked": false, "gems": [], "origin": "Di sản",
                "day": "—", "set": need(set, "overflow")?,
            }));
        }
        Ok(())
    }

    /// forge.apply
    pub(super) fn forge(&mut self, mut at: Spot, j: i64, rng: &mut Random, today: &str, monday: &str) -> Step<(String, Spot)> {
        self.attach(at)?;
        self.meta(at)?;
        if j == 0 {
            let m = self.meta_mut(at)?;
            let locked = !party::truthy(Some(need(m.get("locked"), "meta")?));
            m.insert("locked".into(), json!(locked));
            return Ok((if locked { "Đã khóa" } else { "Đã mở khóa" }.into(), at));
        }
        let n = self.lines(at)?.len() as i64;
        if j >= 4 + 3 * n {
            return Ok((self.take_out(at, j - 4 - 3 * n)?, at));
        }
        if party::truthy(Some(need(self.meta(at)?.get("locked"), "meta")?)) {
            return Ok(("Hãy mở khóa trước".into(), at));
        }
        if j == 3 {
            return Ok((self.ascend_item(at, rng)?, at));
        }
        if j > 3 {
            return Ok((self.line_work(at, j - 4, rng)?, at));
        }
        let cost = if j == 1 { mul(2, add(int(self.meta(at)?.get("level"))?, 1)?)? } else { 0 };
        let dust = self.int("dust")?;
        if dust < cost {
            return Ok(("Chưa đủ bụi".into(), at));
        }
        if j == 1 {
            let level = int(self.meta(at)?.get("level"))?;
            if level >= 30 {
                return Ok(("Đã đạt +30".into(), at));
            }
            self.meta_mut(at)?.insert("level".into(), json!(level + 1));
        } else if j == 2 {
            let stars = int(self.meta(at)?.get("stars"))?;
            if stars >= 5 {
                return Ok(("Đã đủ 5 sao".into(), at));
            }
            let me = self.item(at)?.clone();
            let mine_list = need(me.as_array(), "item")?;
            let head = &mine_list[..mine_list.len().min(3)];
            let mine = item_value(&me)?;
            let bag = need(self.g.get("bag").and_then(Value::as_array), "bag")?;
            let (mut best, mut stronger) = (None::<(usize, i64)>, false);
            for (k, x) in bag.iter().enumerate() {
                if at == Spot::Bag(k) {
                    continue;
                }
                let xs = need(x.as_array(), "item")?;
                if xs[..xs.len().min(3)] != *head || protected(x) {
                    continue;
                }
                let v = item_value(x)?;
                if v <= mine {
                    if best.is_none_or(|b| v < b.1) {
                        best = Some((k, v));
                    }
                } else {
                    stronger = true;
                }
            }
            let Some((k, _)) = best else {
                return Ok((
                    if stronger {
                        "Bản trùng mạnh hơn món này · nâng sao ở món mạnh hơn (U trên món đó)"
                    } else {
                        "Cần 1 bản trùng cùng tướng, ô, phẩm, chưa nâng và không mạnh hơn"
                    }
                    .into(),
                    at,
                ));
            };
            need(self.g.get_mut("bag").and_then(Value::as_array_mut), "bag")?.remove(k);
            if let Spot::Bag(p) = at {
                if k < p {
                    at = Spot::Bag(p - 1);
                }
            }
            self.meta_mut(at)?.insert("stars".into(), json!(stars + 1));
        }
        if today.is_empty() {
            return Err("day");
        }
        self.set("dust", dust - cost);
        crate::advance::record_task(&mut crate::advance::Save(&mut self.g), "forges", 1, today, monday)?;
        let tally = self.g.entry("tally").or_insert_with(|| json!({}));
        let tally = need(tally.as_object_mut(), "tally")?;
        let forges = add(int(Some(&*tally.entry("forges").or_insert(json!(0))))?, 1)?;
        tally.insert("forges".into(), json!(forges));
        let m = self.meta(at)?;
        Ok((
            match j {
                1 => format!("Cường hóa +{}/30 · -{cost} bụi", int(m.get("level"))?),
                2 => format!("Lên ★{} · dùng 1 bản trùng", int(m.get("stars"))?),
                _ => String::new(),
            },
            at,
        ))
    }

    /// forge.ascend_chance
    pub(super) fn ascend_chance(&self, at: Spot, tables: &Tables) -> Step<i64> {
        let r = self.rarity(at)? as usize;
        let Some(base) = tables.ascend.get(r) else { return Ok(0) };
        let pity = match self.meta(at)?.get("pity") {
            None => 0,
            v => int(v)?,
        };
        Ok(add(*base, pity)?.min(100))
    }

    /// forge.ascend
    pub(super) fn ascend_item(&mut self, at: Spot, rng: &mut Random) -> Step<String> {
        let tables = need(self.gear, "gear")?;
        let old = self.rarity(at)?;
        if old >= tables.ascend.len() as i64 {
            return Ok("Đã là phẩm cao nhất".into());
        }
        self.meta(at)?;
        if self.stone(2)? == 0 {
            return Ok(format!("Cần 1 {} • rơi từ ải 50 trở lên và boss", tables.stones[2]));
        }
        self.spend_stone(2)?;
        let chance = self.ascend_chance(at, tables)?;
        if (rng.range(100) as i64) >= chance {
            let m = self.meta_mut(at)?;
            let pity = match m.get("pity") {
                None => 0,
                v => int(v)?,
            };
            m.insert("pity".into(), json!(add(pity, tables.pity)?));
            return Ok(format!("Thất bại ({chance}%) • giữ món • lần sau +{}%", tables.pity));
        }
        let new = old + 1;
        let i = self.item_mut(at)?;
        let v = int(i.get(3))?;
        let scaled = mul(v, 2 + new * 2)?;
        if scaled.abs() >= 1 << 53 {
            return Err("overflow");
        }
        let value = add(v, 1)?.max(round(scaled as f64 / (2 + old * 2) as f64)?);
        i[2] = json!(new);
        i[3] = json!(value);
        let slot = int(i.get(1))?;
        let mut lines = need(i.get(5).and_then(Value::as_object), "item")?.clone();
        self.data.tables.add_line(&mut lines, slot, new, rng)?;
        let i = self.item_mut(at)?;
        i[5] = Value::Object(lines);
        if new >= 4 && !party::truthy(i.get(6)) {
            let passives = &self.data.tables.passives;
            if passives.is_empty() {
                return Err("passives");
            }
            let p = passives[rng.choice(passives.len())].clone();
            *need(self.item_mut(at)?.get_mut(6), "item")? = json!(p);
        }
        let m = self.meta_mut(at)?;
        m.insert("pity".into(), json!(0));
        let ascended = match m.get("ascended") {
            None => 0,
            v => int(v)?,
        };
        m.insert("ascended".into(), json!(add(ascended, 1)?));
        let item = self.item(at)?.clone();
        self.discover(std::slice::from_ref(&item))?;
        Ok(format!("Thăng phẩm thành công → {}! +1 dòng", self.rarity_name(new)?))
    }

    /// forge.line_work: j counts over change, engrave, refine of each line.
    pub(super) fn line_work(&mut self, at: Spot, j: i64, rng: &mut Random) -> Step<String> {
        let tables = need(self.gear, "gear")?;
        let lines = self.lines(at)?.clone();
        let n = lines.len() as i64;
        if !(0..3 * n).contains(&j) {
            return Ok("Chọn dòng khác".into());
        }
        let (group, k) = (j / n, (j % n) as usize);
        let key = lines.keys().nth(k).cloned().ok_or("item")?;
        let (name, lo, hi) = self.affix(&key)?;
        for v in lines.values() {
            int(Some(v))?;
        }
        self.stones()?;
        self.meta(at)?;
        let affixes: Vec<String> = self.data.tables.affixes.keys().cloned().collect();
        let message = match group {
            0 => {
                let paid = if self.stone(0)? != 0 {
                    self.spend_stone(0)?;
                    format!("-1 {}", tables.stones[0])
                } else if self.int("dust")? >= tables.reroll_dust {
                    let dust = self.int("dust")?;
                    self.set("dust", dust - tables.reroll_dust);
                    format!("-{} bụi", tables.reroll_dust)
                } else {
                    return Ok(format!("Cần 1 {} hoặc {} bụi", tables.stones[0], tables.reroll_dust));
                };
                let pool: Vec<&String> = affixes.iter().filter(|x| !lines.contains_key(*x)).collect();
                if pool.is_empty() {
                    return Err("affix");
                }
                let new = pool[rng.choice(pool.len())].clone();
                let (new_name, lo, hi) = self.affix(&new)?;
                if hi < lo {
                    return Err("affix");
                }
                let v = rng.randint(lo, hi);
                let out: Map<String, Value> = lines
                    .iter()
                    .enumerate()
                    .map(|(n, (x, old))| if n == k { (new.clone(), json!(v)) } else { (x.clone(), old.clone()) })
                    .collect();
                *self.lines_mut(at)? = out;
                format!("{name} → {new_name} +{v}% • {paid}")
            }
            1 => {
                if self.stone(1)? == 0 {
                    return Ok(format!("Cần 1 {} • rơi từ ải 30 trở lên và boss", tables.stones[1]));
                }
                self.spend_stone(1)?;
                let mut kept = Map::new();
                kept.insert(key.clone(), lines[&key].clone());
                let mut pool: Vec<&String> = affixes.iter().filter(|x| **x != key).collect();
                shuffle(rng, &mut pool);
                for other in pool.iter().take((n - 1) as usize) {
                    let (_, lo, hi) = self.affix(other)?;
                    if hi < lo {
                        return Err("affix");
                    }
                    kept.insert((*other).clone(), json!(rng.randint(lo, hi)));
                }
                *self.lines_mut(at)? = kept;
                format!("Khắc {name} • đổi {} dòng còn lại • -1 {}", n - 1, tables.stones[1])
            }
            _ => {
                if self.stone(3)? == 0 {
                    return Ok(format!("Cần 1 {} • rơi từ boss ải chẵn chục và boss ngày", tables.stones[3]));
                }
                let top = round(hi as f64 * 1.5)?;
                let v = int(lines.get(&key))?;
                if v >= top {
                    return Ok(format!("{name} đã ở mức cao nhất"));
                }
                let upper = add(hi, (hi - lo).div_euclid(2))?;
                if upper < v || hi == lo {
                    return Err("affix"); // randint or tier raise in Python
                }
                self.spend_stone(3)?;
                let v = top.min((v + 1).max(rng.randint(v, upper)));
                self.lines_mut(at)?.insert(key.clone(), json!(v));
                let tier = if v <= hi { 7.min(1 + round(5. * (v - lo) as f64 / (hi - lo) as f64)?) } else { 7 };
                format!("Tinh luyện {name} → +{v}% (T{tier}) • -1 {}", tables.stones[3])
            }
        };
        self.meta_mut(at)?.insert("rerolled".into(), json!(true));
        Ok(message)
    }
}

// ------------------------------------------------------------------ runes
impl Game<'_> {
    pub(super) fn rune_bag(&mut self) -> Step<&mut Vec<Value>> {
        need(self.g.get_mut("rune_bag").and_then(Value::as_array_mut), "rune_bag")
    }

    /// runes.sockets
    pub(super) fn sockets(&self, at: Spot) -> Step<i64> {
        let tables = need(self.gear, "gear")?;
        let r = (self.rarity(at)? as usize).min(tables.sockets.len() - 1);
        Ok(tables.sockets[r])
    }

    /// runes.socketed: the item's rune list, added when missing.
    pub(super) fn socketed(&mut self, at: Spot) -> Step<&mut Vec<Value>> {
        let m = self.meta_mut(at)?;
        need(m.entry("runes").or_insert_with(|| json!([])).as_array_mut(), "runes")
    }

    /// runes.put_in
    pub(super) fn put_in(&mut self, at: Spot) -> Step<String> {
        let tables = need(self.gear, "gear")?;
        let holes = self.sockets(at)?;
        if self.socketed(at)?.len() as i64 >= holes {
            return Ok(if holes != 0 {
                format!("Món này chỉ có {holes} lỗ rune")
            } else {
                "Đồ Thường không có lỗ rune".into()
            });
        }
        let compensated = self.compensated;
        let bag = self.rune_bag()?;
        if bag.is_empty() {
            return Ok("Túi rune trống · đánh Hầm Rune (M → Hầm ngục)".into());
        }
        let mut best = (0, tables.score(&bag[0], compensated)?);
        for (n, r) in bag.iter().enumerate().skip(1) {
            let s = tables.score(r, compensated)?;
            if s > best.1 {
                best = (n, s);
            }
        }
        let rune = bag.remove(best.0);
        let text = tables.rune_name(&rune)?;
        self.socketed(at)?.push(rune);
        self.changed()?;
        Ok(format!("Khảm {text}"))
    }

    /// runes.take_out
    pub(super) fn take_out(&mut self, at: Spot, index: i64) -> Step<String> {
        let tables = need(self.gear, "gear")?;
        let have = self.socketed(at)?;
        let Some(k) = usize::try_from(index).ok().filter(|&k| k < have.len()) else {
            return self.put_in(at);
        };
        let rune = have.remove(k);
        let text = tables.rune_name(&rune)?;
        self.rune_bag()?.push(rune);
        self.changed()?;
        Ok(format!("Tháo {text}"))
    }

    /// runes.auto
    pub(super) fn auto_runes(&mut self) -> Step<String> {
        let team = self.ints("team")?;
        let mut n = 0;
        for h in team.into_iter().filter(|&h| h >= 0) {
            let h = h as usize;
            let len = need(self.g.get("gear").and_then(|r| r.get(h)).and_then(Value::as_array), "gear")?.len();
            for s in 0..len {
                let at = Spot::Gear(h, s);
                loop {
                    let item = need(self.g["gear"][h].get(s), "gear")?;
                    if !party::truthy(Some(item)) {
                        break;
                    }
                    if !item.is_array() {
                        return Err("gear");
                    }
                    let have = self.socketed(at)?.len() as i64;
                    if have >= self.sockets(at)? || self.rune_bag()?.is_empty() {
                        break;
                    }
                    self.put_in(at)?;
                    n += 1;
                }
            }
        }
        Ok(if n != 0 { format!("Khảm {n} rune cho đội") } else { "Không còn lỗ trống hoặc hết rune".into() })
    }

    /// runes.salvage_low
    pub(super) fn salvage_runes(&mut self, grade: i64) -> Step<String> {
        let skill = need(self.gear, "gear")?.skill.clone();
        let bag = std::mem::take(self.rune_bag()?);
        let (mut keep, mut dust) = (vec![], 0i64);
        let total = bag.len();
        for rune in bag {
            let r = rune_obj(&rune)?;
            let g = int(r.get("grade"))?;
            if g <= grade && need(r.get("kind").and_then(Value::as_str), "rune")? != skill {
                dust = add(dust, add(mul(4, mul(g, g)?)?, mul(3, int(r.get("level"))?)?)?)?;
            } else {
                keep.push(rune);
            }
        }
        let gone = total - keep.len();
        self.set("rune_bag", keep);
        let have = self.int("dust")?;
        self.set("dust", add(have, dust)?);
        Ok(format!("Phân giải {gone} rune ★1–★{grade} · +{dust} bụi"))
    }

    /// runes.enhance
    pub(super) fn enhance_rune(&mut self, at: &RuneSpot, rng: &mut Random) -> Step<String> {
        let tables = need(self.gear, "gear")?;
        let rune = match *at {
            RuneSpot::Bag(n) => need(self.rune_bag()?.get(n), "spot")?.clone(),
            RuneSpot::Socket(item, k) => {
                need(self.meta(item)?.get("runes").and_then(|r| r.get(k)), "spot")?.clone()
            }
        };
        let r = rune_obj(&rune)?;
        let level = int(r.get("level"))?;
        if level >= tables.max_level {
            return Ok(format!("Đã +{}", tables.max_level));
        }
        let (grade, n) = (int(r.get("grade"))?, add(level, 1)?);
        let (gold, dust) = (mul(mul(1500, grade)?, n)?, mul(mul(5, grade)?, n)?);
        let (have_gold, have_dust) = (self.int("gold")?, self.int("dust")?);
        if have_gold < gold || have_dust < dust {
            return Ok(format!("Cần {} vàng và {dust} bụi", commas(gold)));
        }
        let mut r = r.clone();
        self.set("gold", have_gold - gold);
        self.set("dust", have_dust - dust);
        r.insert("level".into(), json!(n));
        let subs = need(r.get("subs").and_then(Value::as_object), "rune")?.clone();
        let message = if n % 3 == 0 && !subs.is_empty() {
            let stat = subs.keys().nth(rng.choice(subs.len())).ok_or("rune")?.clone();
            let v = tenth(need(subs[&stat].as_f64(), "rune")? * 1.5)?;
            let mut subs = subs;
            subs.insert(stat.clone(), json!(v));
            r.insert("subs".into(), Value::Object(subs));
            format!("+{n} · {} tăng mạnh", tables.stat(&stat)?)
        } else {
            format!("+{n}")
        };
        let slot = match *at {
            RuneSpot::Bag(n) => need(self.rune_bag()?.get_mut(n), "spot")?,
            RuneSpot::Socket(item, k) => need(self.socketed(item)?.get_mut(k), "spot")?,
        };
        *slot = Value::Object(r);
        Ok(message)
    }

    /// runes.run on a floor already cleared (a sweep). A new floor needs a
    /// fight, which stays in Python.
    pub(super) fn dungeon(&mut self, tab: i64, floor: i64, rng: &mut Random, day: &str) -> Step<String> {
        let tables = need(self.gear, "gear")?;
        if day.is_empty() {
            return Err("day");
        }
        if !(1..=tables.floors).contains(&floor) {
            return Ok("Chọn tầng".into());
        }
        let bests = self.ints("dungeon_best")?;
        let best = *need(usize::try_from(tab).ok().and_then(|t| bests.get(t)), "tab")?;
        if floor > add(best, 1)? {
            return Ok(format!("Hãy qua tầng {} trước", best + 1));
        }
        let used = match need(self.g.get("tickets").and_then(Value::as_array), "tickets")?.as_slice() {
            [d, n, ..] if d.as_str() == Some(day) => int(Some(n))?,
            [_, _, ..] => 0,
            _ => return Err("tickets"),
        };
        if tables.tickets - used <= 0 {
            return Ok("Hết vé hôm nay · quay lại ngày mai".into());
        }
        if floor > best {
            if self.fights.is_none() {
                return Err("fight");
            }
            if let Some(lost) = self.dungeon_fight(need(usize::try_from(tab).ok(), "tab")?, floor)? {
                return Ok(lost);
            }
        }
        let used = add(used, 1)?;
        self.set("tickets", json!([day, used]));
        let parts = if tab == 0 {
            let got = tables.rune_drop(floor, rng)?;
            let mut names = vec![];
            for r in &got {
                names.push(tables.rune_name(r)?);
            }
            self.rune_bag()?.extend(got);
            if names.is_empty() {
                vec!["không rơi rune".to_string()]
            } else {
                names
            }
        } else {
            self.seal_drop(floor, rng, tables)?
        };
        let sweep = if floor <= best { "Quét" } else { "Qua" };
        Ok(format!("{sweep} tầng {floor} · {} · còn {} vé", parts.join(" · "), tables.tickets - used))
    }

    /// runes.seal_drop
    pub(super) fn seal_drop(&mut self, floor: i64, rng: &mut Random, tables: &Tables) -> Step<Vec<String>> {
        let tier = ((floor - 1).div_euclid(3)).min(3);
        let star = add(self.int("difficulty")?, 1)?.min(5);
        let n = 1 + i64::from(rng.random() < 0.1 * floor as f64);
        let key = format!("{tier}:{star}");
        let seals = need(self.g.get_mut("seals").and_then(Value::as_object_mut), "seals")?;
        let have = match seals.get(&key) {
            None => 0,
            v => int(v)?,
        };
        seals.insert(key, json!(add(have, n)?));
        let mut parts = vec![format!("+{n} Huy hiệu {} ★{star}", tables.seals[tier as usize])];
        if rng.random() < 0.25 + 0.04 * floor as f64 {
            let k = rng.range(tables.marks.len());
            let marks = need(self.g.get_mut("marks").and_then(Value::as_array_mut), "marks")?;
            let v = need(marks.get(k), "marks")?;
            marks[k] = json!(add(int(Some(v))?, 1)?);
            parts.push(format!("+1 Tinh chất {}", tables.marks[k]));
        }
        Ok(parts)
    }
}

#[test]
pub(super) fn python_format_g() {
    assert_eq!(fmt_g(7.2).unwrap(), "7.2");
    assert_eq!(fmt_g(12.0).unwrap(), "12");
    assert_eq!(fmt_g(0.5).unwrap(), "0.5");
    assert!(fmt_g(1.234567).is_err());
    assert!(fmt_g(123456.0).is_err());
}

#[test]
pub(super) fn python_shuffle() {
    // random.Random(5).shuffle(list(range(10)))
    let mut r = Random::new(5);
    let mut x: Vec<i32> = (0..10).collect();
    shuffle(&mut r, &mut x);
    assert_eq!(x, [2, 3, 1, 0, 8, 7, 6, 5, 4, 9]);
}

#[test]
pub(super) fn python_float_choices() {
    // random.Random(9).choices(range(4), [0.1, 0.55, 1.0, 0.55])
    let mut r = Random::new(9);
    let got: Vec<usize> = (0..6).map(|_| choices(&mut r, &[0.1, 0.55, 1.0, 0.55]).unwrap()).collect();
    assert_eq!(got, [2, 2, 1, 3, 0, 2]);
}
