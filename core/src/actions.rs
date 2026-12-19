//! Player actions on the save (engine.claim, upgrade, rune, fuse_keys) and the
//! stage choice they trigger (engine.best_stage, engine.changed).
//!
//! The host sends the whole save. An action either finishes and returns the new
//! save with the message the Python engine shows, or returns an error: then the
//! host runs its reference and nothing from here is kept.
use crate::farm::Forecast;
use crate::party::{self, Data};
use crate::progress::{afk_xp_limit, Bonuses};
use serde::{Deserialize, Serialize};
use crate::items;
use crate::random::Random;
use serde_json::{json, Map, Value};

mod endgame;
mod events;
mod fights;
mod gear;
mod heroes;
mod onboard;
pub(crate) mod pages;
mod save;
mod term;

const CAP: i64 = 100;
const RUNE_STAGES: [i64; 20] = [0, 0, 0, 3, 5, 8, 10, 12, 15, 18, 21, 25, 30, 40, 50, 60, 70, 80, 90, 100];
const RUNES: [&str; 5] = ["Vàng", "EXP", "Rương", "Giới hạn AFK", "Sức mạnh"];

pub(crate) type Step<T> = Result<T, &'static str>;
fn need<T>(v: Option<T>, why: &'static str) -> Step<T> {
    v.ok_or(why)
}

#[derive(Deserialize)]
pub struct Request {
    state: Map<String, Value>,
    data: Data,
    action: String,
    #[serde(default)]
    args: Vec<Value>,
    #[serde(default)]
    overrides: Value,
    /// sys.version_info >= (3, 12): float sums are compensated
    #[serde(default)]
    compensated: bool,
    /// random.getstate() words and position, for actions that draw from it
    #[serde(default)]
    random: Option<(Vec<u32>, usize)>,
    /// daily.today(), daily.monday(today) and forge's date.today()
    #[serde(default)]
    today: String,
    #[serde(default)]
    monday: String,
    #[serde(default)]
    stamp_day: String,
    /// ascend's date.today(), for trade_dust; runes' for the dungeon tickets
    #[serde(default)]
    day: String,
    /// forge.py and runes.py constants, for the gear actions
    #[serde(default)]
    gear: Option<gear::Tables>,
    /// events.py and daily.py tables, for the activity actions
    #[serde(default)]
    events: Option<events::Tables>,
    /// daily.py, ascend.py, foes.py and runes.py tables, for the fight actions
    #[serde(default)]
    fights: Option<fights::Tables>,
    /// endgame.py, journey.py, progress.py and tactics.py tables
    #[serde(default)]
    endgame: Option<endgame::Tables>,
}

#[derive(Serialize)]
pub struct Reply {
    state: Map<String, Value>,
    message: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    random: Option<(Vec<u32>, usize)>,
    /// where the item a gear action worked on sits afterwards
    #[serde(skip_serializing_if = "Option::is_none")]
    at: Option<Value>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    battles: Vec<Value>,
}

/// A Request for a save action (migrate, new_game) on the state g.
pub fn schema_request(mut request: Value, g: Map<String, Value>) -> Option<Request> {
    request.as_object_mut()?.insert("state".into(), Value::Object(g));
    serde_json::from_value(request).ok()
}

impl Request {
    /// Work on the save with the request's tables (views that read, or write a
    /// little, like Python's progress.rows): the result and the save after.
    pub(crate) fn game<R>(mut self, f: impl FnOnce(&mut Game) -> Step<R>) -> (Step<R>, Map<String, Value>) {
        let state = std::mem::take(&mut self.state);
        self.game_with(state, f)
    }

    pub(crate) fn game_with<R>(&self, state: Map<String, Value>, f: impl FnOnce(&mut Game) -> Step<R>) -> (Step<R>, Map<String, Value>) {
        let Request { data, overrides, compensated, gear, events, fights, endgame, .. } = self;
        let mut game = Game { g: state, data, overrides, compensated: *compensated, gear: gear.as_ref(), events: events.as_ref(), fights: fights.as_ref(), endgame: endgame.as_ref(), fought: vec![] };
        let out = f(&mut game);
        (out, game.g)
    }
}

impl Reply {
    pub fn into_state(self) -> Map<String, Value> {
        self.state
    }
    /// (state, message, random state, item spot, fights for the replay)
    #[allow(clippy::type_complexity)]
    pub fn into_parts(self) -> (Map<String, Value>, Value, Option<(Vec<u32>, usize)>, Option<Value>, Vec<Value>) {
        (self.state, self.message, self.random, self.at, self.battles)
    }
}

/// Python's format(n, ",").
pub fn commas(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// engine.best_stage on a save, for engine.reset after a boss in advance.rs.
pub(crate) fn best_stage(g: Map<String, Value>, data: &Data, overrides: &Value, compensated: bool) -> Step<i64> {
    Game { g, data, overrides, compensated, gear: None, events: None, fights: None, endgame: None, fought: vec![] }.best_stage()
}

pub(crate) struct Game<'a> {
    g: Map<String, Value>,
    data: &'a Data,
    overrides: &'a Value,
    compensated: bool,
    gear: Option<&'a gear::Tables>,
    events: Option<&'a events::Tables>,
    fights: Option<&'a fights::Tables>,
    endgame: Option<&'a endgame::Tables>,
    /// fights for the host's replay: [title, stage, boss, result, team, key?]
    fought: Vec<Value>,
}

impl Game<'_> {
    fn int(&self, k: &str) -> Step<i64> {
        need(self.g.get(k).and_then(Value::as_i64), "number")
    }
    fn ints(&self, k: &str) -> Step<Vec<i64>> {
        need(self.g.get(k).and_then(Value::as_array), "missing")?
            .iter()
            .map(|v| need(v.as_i64(), "number"))
            .collect()
    }
    fn set(&mut self, k: &str, v: impl Into<Value>) {
        self.g.insert(k.into(), v.into());
    }
    fn set_at(&mut self, k: &str, i: usize, v: impl Into<Value>) -> Step<()> {
        let list = need(self.g.get_mut(k).and_then(Value::as_array_mut), "missing")?;
        *need(list.get_mut(i), "index")? = v.into();
        Ok(())
    }
    fn truthy(&self, k: &str) -> bool {
        party::truthy(self.g.get(k))
    }
    fn effective(&self, s: i64) -> Step<i64> {
        let tier = need(self.int("difficulty")?.checked_add(self.int("depth")?), "overflow")?;
        need(tier.checked_mul(100).and_then(|t| t.checked_add(s)), "overflow")
    }
    fn keys(&self, s: i64) -> Step<i64> {
        match self.g.get("keys").and_then(|k| k.get(s.to_string())) {
            None => Ok(0),
            Some(v) => need(v.as_i64(), "number"),
        }
    }

    /// native.bonuses, or an error where Python uses reference_rates.
    fn bonuses(&self) -> Step<Bonuses> {
        let runes = self.ints("runes")?;
        let pets = self.ints("pets")?;
        let (difficulty, depth, souls, pet) =
            (self.int("difficulty")?, self.int("depth")?, self.int("souls")?, self.int("pet")?);
        if runes.len() < 3 || pets.len() < 9 {
            return Err("bonuses");
        }
        let values = [difficulty, depth, souls, pet, runes[0], runes[1], runes[2], pets[6], pets[7], pets[8]];
        if values.iter().any(|v| v.abs() > 1_000_000) {
            return Err("bonuses");
        }
        let codex = need(self.g.get("codex").and_then(Value::as_object), "codex")?;
        let done = codex.values().filter(|v| v.as_f64().is_some_and(|n| n >= 100.)).count();
        Ok(Bonuses {
            tier: difficulty + depth,
            runes: [runes[0], runes[1], runes[2]],
            souls,
            books: need(self.g.get("book").and_then(Value::as_array), "book")?.len() as i64,
            codex: done as i64,
            pets: [pets[6], pets[7], pets[8]],
            companion: pet,
        })
    }

    /// engine._team_rates through native.rates for the farm team.
    fn rates(&self, team: &[Value], s: i64) -> Step<[f64; 3]> {
        let bonuses = self.bonuses()?;
        if !(1..=100).contains(&s) || !(0..100).contains(&bonuses.tier) {
            return Err("rates");
        }
        let battle = party::battle(team, self.data, s, false, self.overrides)?;
        let mut forecast: Forecast = need(
            serde_json::from_value(json!({
                "battle": battle, "bonuses": bonuses, "compensated": self.compensated,
            }))
            .ok(),
            "rates",
        )?;
        need(forecast.rates(s), "rates")
    }

    /// engine.best_stage
    fn best_stage(&self) -> Step<i64> {
        let top = self.int("frontier")?;
        let p = need(usize::try_from(self.int("priority")?).ok().filter(|&p| p < 5), "priority")?;
        if let Some(pin) = self.g.get("pin") {
            if party::truthy(Some(pin)) {
                let pin = need(pin.as_i64(), "pin")?;
                if pin <= top {
                    return Ok(pin);
                }
            }
        }
        let team = party::team(&self.g, self.data, 0)?;
        let top_rates = self.rates(&team, top)?;
        if self.int("best")? < CAP && self.keys(top)? == 0 && top_rates[0] != 0. {
            return Ok(top);
        }
        let mut best: Option<((f64, i64), i64)> = None;
        for s in 1..=top {
            let [a, b, c] = if s == top { top_rates } else { self.rates(&team, s)? };
            let key = if a == 0. {
                (-1., s)
            } else {
                ([(a * b * c).powf(1. / 3.), a, b, c, s as f64][p], s)
            };
            if best.is_none_or(|(k, _)| key.0 > k.0 || (key.0 == k.0 && key.1 > k.1)) {
                best = Some((key, s));
            }
        }
        Ok(need(best, "stage")?.1)
    }

    /// engine.changed
    fn changed(&mut self) -> Step<()> {
        self.set("gate", false);
        if self.truthy("boss") {
            return Ok(());
        }
        let selected = self.best_stage()?;
        if selected != self.int("stage")? {
            let elapsed = need(self.g.get("elapsed").and_then(Value::as_f64), "number")?;
            if elapsed > 0. {
                self.set("next_stage", selected);
            } else {
                self.g.shift_remove("next_stage");
                for (k, v) in [
                    ("snapshot", Value::Null),
                    ("elapsed", json!(0.0)),
                    ("waves", json!(0)),
                    ("boss", json!(false)),
                    ("stage", json!(selected)),
                ] {
                    self.g.insert(k.into(), v);
                }
            }
        } else {
            self.g.shift_remove("next_stage");
        }
        Ok(())
    }

    /// engine.claim
    fn claim(&mut self) -> Step<String> {
        let p = need(self.g.get("pending").and_then(Value::as_object), "pending")?.clone();
        let get = |k: &str| -> Step<i64> {
            match p.get(k) {
                None => Ok(0),
                Some(v) => need(v.as_i64(), "number"),
            }
        };
        for (k, add) in [("gold", get("gold")?), ("xp", get("xp")?), ("coins", get("coins")?)] {
            if k != "coins" && !p.contains_key(k) {
                return Err("pending");
            }
            let v = need(self.int(k)?.checked_add(add), "overflow")?;
            self.set(k, v);
        }
        let mut count: i64 = 0;
        let chests = need(p.get("chests").and_then(Value::as_object), "pending")?;
        let have = need(self.g.get_mut("chests").and_then(Value::as_object_mut), "chests")?;
        for (k, n) in chests {
            let n = need(n.as_i64(), "number")?;
            count = need(count.checked_add(n), "overflow")?;
            let old = match have.get(k) {
                None => 0,
                Some(v) => need(v.as_i64(), "number")?,
            };
            have.insert(k.clone(), need(old.checked_add(n), "overflow")?.into());
        }
        self.set(
            "pending",
            json!({"gold": 0, "xp": 0, "kills": 0, "chests": {}, "seconds": 0, "coins": 0}),
        );
        let coins = get("coins")?;
        let coin = if coins != 0 { format!("   +{coins} Xu Thiên") } else { String::new() };
        Ok(format!("+{count} rương vào Kho{coin}"))
    }

    fn gate(&self, h: usize) -> Step<i64> {
        let breaks = need(self.ints("breaks")?.get(h).copied(), "hero")?;
        need(breaks.checked_add(1).and_then(|b| b.checked_mul(10)), "overflow")
    }

    /// engine.cost: (gold, EXP) for the next level.
    fn cost(&self, h: usize) -> Step<(i64, i64)> {
        let n = need(self.ints("level")?.get(h).copied(), "hero")?;
        if !(1..=crate::progress::MAX_LEVEL).contains(&n) {
            return Err("level");
        }
        let gold = (32. * (n as f64).powf(1.42)).trunc();
        if gold >= 9e15 {
            return Err("level");
        }
        Ok((gold as i64, afk_xp_limit(n).div_euclid(10)))
    }

    /// kits.auto through skills::Allocation, as native.auto applies it.
    fn auto(&mut self, h: usize) -> Step<()> {
        match self.g.get("kit_auto") {
            None | Some(Value::Bool(true)) => {}
            Some(v) if !party::truthy(Some(v)) => return Ok(()),
            Some(_) => return Err("kit"),
        }
        let rows = need(self.g.get("kit").and_then(Value::as_array), "kit")?;
        if rows.len() < self.data.names.len() {
            return Err("kit");
        }
        let at = |k: &str| -> Step<i64> {
            match self.g.get(k).and_then(Value::as_array).and_then(|a| a.get(h)) {
                None => Ok(0),
                Some(v) => need(v.as_i64(), "number"),
            }
        };
        let reborn = self.g.contains_key("reborn");
        let books = match self.g.get("books") {
            None => 0,
            Some(v) => need(v.as_i64(), "number")?,
        };
        let payload = json!({
            "state": rows[h],
            "level": need(self.ints("level")?.get(h).copied(), "hero")?,
            "breaks": if reborn { at("breaks")? } else { 0 },
            "reborn": at("reborn")?,
            "extra": at("sp_bonus")?,
            "books": books,
        });
        let alloc: crate::skills::Allocation = need(serde_json::from_value(payload).ok(), "kit")?;
        let out = need(alloc.auto(), "kit")?;
        let learned: Vec<String> = need(serde_json::from_value(out[0].clone()).ok(), "kit")?;
        let rows = need(self.g.get_mut("kit").and_then(Value::as_array_mut), "kit")?;
        let st = need(rows[h].as_object_mut(), "kit")?;
        st.insert("act".into(), out[1].clone());
        st.insert("pas".into(), out[2].clone());
        let lv = need(st.get_mut("lv").and_then(Value::as_object_mut), "kit")?;
        for sid in &learned {
            let old = match lv.get(sid) {
                None => 0,
                Some(v) => need(v.as_i64(), "number")?,
            };
            lv.insert(sid.clone(), (old + 1).into());
        }
        if !learned.is_empty() {
            self.set("books", out[3].clone());
        }
        Ok(())
    }

    /// engine.upgrade
    fn upgrade(&mut self, h: usize, many: bool) -> Step<String> {
        let name = need(self.data.names.get(h), "hero")?.clone();
        let mut n = 0;
        loop {
            let level = need(self.ints("level")?.get(h).copied(), "hero")?;
            if level >= self.gate(h)? {
                break;
            }
            let (a, b) = self.cost(h)?;
            let (gold, xp) = (self.int("gold")?, self.int("xp")?);
            if gold < a || xp < b {
                break;
            }
            self.set("gold", gold - a);
            self.set("xp", xp - b);
            self.set_at("level", h, level + 1)?;
            n += 1;
            if !many {
                break;
            }
        }
        if n > 0 {
            let level = self.ints("level")?[h];
            let peak = need(self.ints("peak")?.get(h).copied(), "hero")?;
            self.set_at("peak", h, peak.max(level))?;
            self.auto(h)?;
            self.changed()?;
            return Ok(format!("{name} +{n} cấp"));
        }
        let gate = self.gate(h)?;
        if self.ints("level")?[h] >= gate {
            let lower = name.to_lowercase();
            return Ok(format!(
                "{name} cần đột phá Lv{gate} · H → P (hoặc afk ascend {lower})"
            ));
        }
        let (a, b) = self.cost(h)?;
        Ok(format!(
            "Thiếu: cần {}G và {} EXP chung · đang có {}G, {} EXP",
            commas(a),
            commas(b),
            commas(self.int("gold")?),
            commas(self.int("xp")?)
        ))
    }

    /// engine.rune
    fn rune(&mut self, i: usize) -> Step<String> {
        let runes = self.ints("runes")?;
        let n = *need(runes.get(i), "rune")?;
        if n >= RUNE_STAGES.len() as i64 {
            return Ok("Đã tối đa".into());
        }
        let stage = RUNE_STAGES[need(usize::try_from(n).ok(), "rune")?];
        let reach = self.int("record")?.max(self.effective(self.int("best")?)?);
        if reach < stage {
            return Ok(format!("Cần vượt ải {stage} để nâng cấp {}", n + 1));
        }
        let price = 6 * (n + 1) + 4 * n * n;
        let dust = self.int("dust")?;
        if dust < price {
            return Ok(format!(
                "Thiếu bụi • cần thêm {} • S trong túi để phân giải đồ yếu",
                commas(price - dust)
            ));
        }
        self.set("dust", dust - price);
        self.set_at("runes", i, n + 1)?;
        self.changed()?;
        Ok(format!("Phù văn {} +1", RUNES[i]))
    }

    /// engine.fuse_keys
    fn fuse_keys(&mut self) -> Step<String> {
        let frontier = self.int("frontier")?;
        let empty = Map::new();
        let keys = match self.g.get("keys") {
            None => &empty,
            Some(k) => need(k.as_object(), "keys")?,
        };
        let mut old = vec![];
        for (k, n) in keys {
            let s: i64 = need(k.parse().ok().filter(|s: &i64| s.to_string() == *k), "keys")?;
            for _ in 0..need(n.as_i64().filter(|&n| n <= 1_000_000), "keys")? {
                if s < frontier {
                    old.push(s);
                }
            }
        }
        old.sort_unstable();
        if old.len() < 3 {
            return Ok(format!("Cần 3 chìa ải cũ để ghép • đang có {}", old.len()));
        }
        let keys = need(self.g.get_mut("keys").and_then(Value::as_object_mut), "keys")?;
        for k in &old[..3] {
            let key = k.to_string();
            let left = need(keys[&key].as_i64(), "keys")? - 1;
            if left != 0 {
                keys.insert(key, left.into());
            } else {
                keys.shift_remove(&key);
            }
        }
        let have = match keys.get(&frontier.to_string()) {
            None => 0,
            Some(v) => need(v.as_i64(), "number")?,
        };
        keys.insert(frontier.to_string(), (have + 1).into());
        let used: Vec<String> = old[..3].iter().map(i64::to_string).collect();
        let boss = need(self.data.bosses.get(frontier as usize - 1), "names")?;
        Ok(format!(
            "Ghép chìa ải {} → ⚷ chìa ải {frontier} ({boss})",
            used.join(", ")
        ))
    }
}

const LEGACY: [&str; 10] = ["atk", "hp", "atk%", "hp", "atk", "speed%", "hp%", "crit%", "hp%", "crit%"];

pub(crate) fn item_meta(i: &Value) -> Option<&Map<String, Value>> {
    i.as_array()?.get(7)?.as_object()
}
pub(crate) fn meta_get<'a>(i: &'a Value, k: &str) -> Option<&'a Value> {
    item_meta(i).and_then(|m| m.get(k))
}
pub(crate) fn field(i: &Value, n: usize) -> Step<i64> {
    need(i.get(n).and_then(Value::as_i64), "item")
}
/// forge.protected
pub fn protected(i: &Value) -> bool {
    let Some(m) = item_meta(i) else { return false };
    m.contains_key("legend")
        || ["locked", "unique", "level", "stars", "gems", "rerolled", "ascended"]
            .iter()
            .any(|k| party::truthy(m.get(*k)))
}
/// loot.main_kind
pub(crate) fn main_kind(i: &Value) -> Step<String> {
    match meta_get(i, "main") {
        Some(v) if party::truthy(Some(v)) => Ok(need(v.as_str(), "item")?.to_string()),
        _ => Ok(LEGACY[need(usize::try_from(field(i, 1)?).ok().filter(|&s| s < 10), "item")?].into()),
    }
}
/// forge.value
pub(crate) fn item_value(i: &Value) -> Step<i64> {
    let num = |k: &str| -> Step<f64> {
        match meta_get(i, k) {
            None => Ok(0.),
            Some(v) => need(v.as_f64(), "item"),
        }
    };
    let mut raw = need(i[3].as_f64(), "item")? * (1. + 0.06 * num("level")? + 0.18 * num("stars")?);
    let kind = main_kind(i)?;
    if kind.ends_with('%') {
        let knee = if matches!(kind.as_str(), "atk%" | "hp%" | "bonus%" | "boss%") { 12. } else { 6. };
        if raw > knee {
            raw = knee + 2. * knee * (raw - knee) / (raw + knee);
        }
    }
    Ok(raw.round_ties_even() as i64)
}

impl Game<'_> {
    fn level_of(&self, h: i64) -> Step<i64> {
        need(self.ints("level")?.get(usize::try_from(h).map_err(|_| "item")?).copied(), "item")
    }
    /// engine.can_wear
    fn can_wear(&self, i: &Value) -> Step<bool> {
        Ok(field(i, 4)? <= self.level_of(field(i, 0)?)? || party::truthy(meta_get(i, "attuned")))
    }
    fn owns(&self, h: i64) -> Step<bool> {
        Ok(self.ints("owned")?.contains(&h))
    }
    fn rate(&self, h: usize, item: Option<&Value>) -> Step<f64> {
        party::rating(&party::profile_with(&party::plain(&self.g), self.data, h, item)?)
    }
    // Equipment stays fixed during a single inventory or chest scan.
    fn beats_equipped(&self, h: usize, item: &Value, ratings: &mut std::collections::HashMap<usize, f64>) -> Step<bool> {
        let candidate = self.rate(h, Some(item))?;
        let base = match ratings.entry(h) {
            std::collections::hash_map::Entry::Occupied(e) => *e.get(),
            std::collections::hash_map::Entry::Vacant(e) => *e.insert(self.rate(h, None)?),
        };
        Ok(candidate > base + 1e-9)
    }
    /// engine.target: an item has one slot; Python still rates it when the slot is taken.
    fn target(&self, i: &Value) -> Step<usize> {
        let (h, s) = (field(i, 0)? as usize, need(usize::try_from(field(i, 1)?).ok(), "item")?);
        let row = need(self.g.get("gear").and_then(|g| g.get(h)).and_then(Value::as_array), "gear")?;
        if party::truthy(need(row.get(s), "gear").map(Some)?) {
            self.rate(h, Some(i))?;
        }
        Ok(s)
    }
    /// forge.attach with the default source, then mark the item attuned.
    fn attune(old: &mut Value) -> Step<()> {
        let arr = need(old.as_array_mut(), "item")?;
        if arr.len() == 5 {
            arr.extend([json!({}), json!("")]);
        }
        if arr.len() == 7 {
            let level = need(arr[4].as_i64(), "item")?;
            arr.push(json!({
                "level": 0, "stars": 0, "locked": false, "gems": [], "origin": "Di sản",
                "day": "—", "set": (level - 1).rem_euclid(3),
            }));
        }
        if let Some(m) = arr.get_mut(7).and_then(Value::as_object_mut) {
            m.insert("attuned".into(), true.into());
            Ok(())
        } else if arr.len() > 7 {
            Err("item")
        } else {
            Ok(()) // forge.meta of a short item is a throwaway dict
        }
    }
    fn unwear(&mut self, old: Value) -> Step<()> {
        if !party::truthy(Some(&old)) {
            return Ok(());
        }
        let mut old = old;
        if !self.can_wear(&old)? {
            Self::attune(&mut old)?;
        }
        need(self.g.get_mut("bag").and_then(Value::as_array_mut), "bag")?.push(old);
        Ok(())
    }
    fn wear(&mut self, h: usize, s: usize, i: Value) -> Step<Value> {
        party::settle_rune_lists(&mut self.g);
        let rows = need(self.g.get_mut("gear").and_then(Value::as_array_mut), "gear")?;
        let row = need(rows.get_mut(h).and_then(Value::as_array_mut), "gear")?;
        Ok(std::mem::replace(need(row.get_mut(s), "gear")?, i))
    }

    /// engine.label
    fn label(&self, i: &Value) -> Step<String> {
        let (h, slot, r, lv) = (field(i, 0)? as usize, field(i, 1)? as usize, field(i, 2)? as usize, field(i, 4)?);
        let kind = main_kind(i)?;
        let shown = item_value(i)? * if kind == "hp" { 6 } else { 1 };
        let unit = need(self.data.units.get(&kind).and_then(Value::as_str), "item")?;
        Ok(format!(
            "{}{:5} Lv{:<3} {:13} {:12} +{shown}{unit}",
            if protected(i) { "◇" } else { "" },
            need(self.data.names.get(h), "item")?,
            lv,
            need(self.data.items.get(slot).and_then(|n| n.get(h)), "item")?,
            need(self.data.rarity.get(r), "item")?,
        ))
    }

    /// engine.equip
    fn equip(&mut self, index: usize) -> Step<String> {
        let bag = need(self.g.get("bag").and_then(Value::as_array), "bag")?;
        let i = need(bag.get(index), "bag")?.clone();
        if !self.can_wear(&i)? {
            let h = field(&i, 0)?;
            let name = need(self.data.names.get(h as usize), "item")?;
            return Ok(format!("{name} cần Lv{} • hiện Lv{}", field(&i, 4)?, self.level_of(h)?));
        }
        party::settle_rune_lists(&mut self.g);
        need(self.g.get_mut("bag").and_then(Value::as_array_mut), "bag")?.remove(index);
        let (h, s) = (field(&i, 0)? as usize, self.target(&i)?);
        let old = self.wear(h, s, i.clone())?;
        // unwear appends the old item after the new one is already taken from the bag
        self.unwear(old)?;
        self.changed()?;
        Ok(format!("{} • áp dụng trận sau", self.label(&i)?))
    }

    /// engine.equip_pass
    fn equip_pass(&mut self) -> Step<i64> {
        let bag = need(self.g.get("bag").and_then(Value::as_array), "bag")?.clone();
        let mut choices: Vec<((i64, i64), usize)> = vec![];
        let mut best: Vec<((i64, i64), f64)> = vec![];
        for (n, i) in bag.iter().enumerate() {
            let (h, s) = (field(i, 0)?, field(i, 1)?);
            if !self.can_wear(i)? || !self.owns(h)? {
                continue;
            }
            let value = self.rate(h as usize, Some(i))?;
            let top = best.iter().find(|b| b.0 == (h, s)).map_or(0., |b| b.1);
            if value > top {
                match best.iter_mut().find(|b| b.0 == (h, s)) {
                    Some(b) => b.1 = value,
                    None => best.push(((h, s), value)),
                }
                match choices.iter_mut().find(|c| c.0 == (h, s)) {
                    Some(c) => c.1 = n,
                    None => choices.push(((h, s), n)),
                }
            }
        }
        let mut keep = vec![];
        let mut count = 0;
        for (n, i) in bag.into_iter().enumerate() {
            let key = (field(&i, 0)?, field(&i, 1)?);
            if choices.iter().find(|c| c.0 == key).map(|c| c.1) != Some(n) {
                keep.push(i);
                continue;
            }
            let (h, s) = (key.0 as usize, self.target(&i)?);
            let better = self.owns(key.0)? && self.can_wear(&i)? && {
                self.rate(h, Some(&i))? > self.rate(h, None)? + 1e-9
            };
            if better {
                let mut old = self.wear(h, s, i)?;
                if party::truthy(Some(&old)) {
                    if !self.can_wear(&old)? {
                        Self::attune(&mut old)?;
                    }
                    keep.push(old);
                }
                count += 1;
            } else {
                keep.push(i);
            }
        }
        self.set("bag", keep);
        Ok(count)
    }

    /// engine.equip_best
    fn equip_best(&mut self) -> Step<String> {
        let mut total = 0;
        for _ in 0..3 {
            let n = self.equip_pass()?;
            total += n;
            if n == 0 {
                break;
            }
        }
        if total != 0 {
            self.changed()?;
        }
        Ok(format!("Đã thay {total} món • áp dụng trận sau"))
    }

    /// engine.salvage
    fn salvage(&mut self, indices: Option<Vec<usize>>) -> Step<String> {
        let bag = need(self.g.get("bag").and_then(Value::as_array), "bag")?.clone();
        let filter = self.int("filter")?;
        let mut keep = vec![];
        let mut dust = 0;
        let mut why = [0i64; 4]; // up, level, guard, rare
        let mut worn: Vec<Option<f64>> = vec![None; self.data.names.len()];
        for (n, i) in bag.iter().enumerate() {
            if indices.as_ref().is_some_and(|ids| !ids.contains(&n)) {
                keep.push(i.clone());
                continue;
            }
            let h = field(i, 0)?;
            let r = field(i, 2)?;
            let mut wins = None;
            let mut beats = |g: &Self| -> Step<bool> {
                if wins.is_none() {
                    let hu = h as usize;
                    if worn.get(hu).copied().flatten().is_none() {
                        *need(worn.get_mut(hu), "item")? = Some(g.rate(hu, None)?);
                    }
                    wins = Some(g.rate(hu, Some(i))? > worn[hu].unwrap() + 1e-9);
                }
                Ok(wins.unwrap())
            };
            let guard = protected(i);
            let keep_it = guard || r > filter || (self.owns(h)? && beats(self)?);
            if keep_it {
                keep.push(i.clone());
                let k = if guard {
                    2
                } else if self.owns(h)? && self.can_wear(i)? && beats(self)? {
                    0
                } else if self.owns(h)? && !self.can_wear(i)? && beats(self)? {
                    1
                } else {
                    3
                };
                why[k] += 1;
            } else {
                dust += 1 + r * 2;
            }
        }
        let gone = bag.len() - keep.len();
        let kept_n = keep.len();
        self.set("bag", keep);
        let d = self.int("dust")?;
        self.set("dust", need(d.checked_add(dust), "overflow")?);
        let rare = format!("phẩm trên {}", need(self.data.rarity.get(filter as usize), "item")?);
        let parts: Vec<String> = [
            (why[0], "mạnh hơn"),
            (why[1], "mạnh hơn khi đủ cấp"),
            (why[2], "đã khóa/nâng"),
            (why[3], rare.as_str()),
        ]
        .iter()
        .filter(|(n, _)| *n != 0)
        .map(|(n, l)| format!("{n} {l}"))
        .collect();
        let kept = parts.join(", ");
        Ok(format!("Phân giải {gone} món • +{dust} bụi")
            + &if kept.is_empty() { String::new() } else { format!(" • giữ {kept_n}: {kept}") })
    }
}

/// One chest key "s:t[:boss…]" as map(int, k.split(":")) reads it.
fn chest_key(k: &str) -> Step<(i64, i64, bool)> {
    let parts: Vec<i64> = k.split(':').map(|p| p.parse::<i64>().map_err(|_| "chest")).collect::<Step<_>>()?;
    match parts.as_slice() {
        [s, t, rest @ ..] => Ok((*s, *t, !rest.is_empty())),
        _ => Err("chest"),
    }
}

impl Game<'_> {
    /// engine.discover
    fn discover(&mut self, items: &[Value]) -> Step<()> {
        let mut album: Vec<i64> = match self.g.get("album") {
            None => vec![],
            Some(v) => serde_json::from_value(v.clone()).map_err(|_| "album")?,
        };
        let mut book = self.ints("book")?;
        for i in items {
            let (slot, r, h) = (field(i, 1)?, field(i, 2)?, field(i, 0)?);
            album.push(slot * 10 + r);
            if slot < 3 {
                book.push(h * 3 + slot);
            }
        }
        for v in [&mut album, &mut book] {
            v.sort_unstable();
            v.dedup();
        }
        self.set("album", album);
        self.set("book", book);
        Ok(())
    }

    /// engine.open_boxes
    fn open_boxes(&mut self, mut n: i64, ranked: bool, rng: &mut Random, today: &str, monday: &str, stamp_day: &str) -> Step<Value> {
        let mut heroes = self.ints("owned")?;
        heroes.sort_unstable();
        let chests = need(self.g.get("chests").and_then(Value::as_object), "chests")?.clone();
        let mut keys: Vec<(String, (i64, i64, bool))> = vec![];
        for k in chests.keys() {
            keys.push((k.clone(), chest_key(k)?));
        }
        keys.sort_by_key(|k| std::cmp::Reverse((k.1 .1, k.1 .0, k.0.len())));
        let mut result = vec![];
        for (k, (s, t, boss)) in keys {
            let have = need(chests[&k].as_i64(), "chests")?;
            let count = have.min(n);
            for _ in 0..count.max(0) {
                result.push(self.data.tables.roll(rng, s, t, &heroes, boss, stamp_day)?);
            }
            let left = need(have.checked_sub(count), "overflow")?;
            let store = need(self.g.get_mut("chests").and_then(Value::as_object_mut), "chests")?;
            if left == 0 {
                store.shift_remove(&k);
            } else {
                store.insert(k, left.into());
            }
            n = need(n.checked_sub(count), "overflow")?;
            if n == 0 {
                break;
            }
        }
        self.discover(&result)?;
        let found = result.len() as i64;
        crate::advance::record_task(&mut crate::advance::Save(&mut self.g), "chests", found, today, monday)?;
        let tally = need(self.g.get_mut("tally").and_then(Value::as_object_mut), "tally")?;
        let c = need(tally.get("chests").and_then(Value::as_i64), "tally")?;
        tally.insert("chests".into(), need(c.checked_add(found), "overflow")?.into());
        let recycle_on = party::truthy(self.g.get("recycle"));
        let filter = self.int("filter")?;
        let mut ranks = vec![];
        let mut ratings = std::collections::HashMap::new();
        for i in &result {
            let (h, r) = (field(i, 0)?, field(i, 2)?);
            let wearable = heroes.contains(&h) && self.can_wear(i)?;
            let recycle = recycle_on && !protected(i) && r <= filter;
            let upgrade = (recycle || (ranked && wearable)) && self.owns(h)? && {
                let hu = h as usize;
                self.beats_equipped(hu, i, &mut ratings)?
            };
            if recycle && !upgrade {
                let d = self.int("dust")?;
                self.set("dust", need(d.checked_add(1 + r * 2), "overflow")?);
            } else {
                party::settle_rune_lists(&mut self.g);
                need(self.g.get_mut("bag").and_then(Value::as_array_mut), "bag")?.push(i.clone());
            }
            ranks.push(if !heroes.contains(&h) { 3 } else if !wearable { 2 } else if upgrade { 0 } else { 1 });
        }
        party::settle_rune_lists(&mut self.g);
        let bag = need(self.g.get_mut("bag").and_then(Value::as_array_mut), "bag")?;
        let mut keyed = vec![];
        for i in bag.drain(..) {
            keyed.push(((field(&i, 2)?, item_value(&i)?), i));
        }
        keyed.sort_by_key(|k| std::cmp::Reverse(k.0));
        bag.extend(keyed.into_iter().map(|(_, i)| i));
        let mut order: Vec<(i64, i64, usize)> = vec![];
        for (n, i) in result.iter().enumerate() {
            let r = field(i, 2)?;
            order.push(if ranked { (ranks[n], -r, n) } else { (-r, 0, n) });
        }
        order.sort();
        Ok(Value::Array(order.into_iter().map(|(_, _, n)| result[n].clone()).collect()))
    }
}

impl Game<'_> {
    /// engine.fuse_items
    fn fuse_items(&mut self, index: usize, indices: Option<Vec<usize>>, today: &str) -> Step<String> {
        let bag = need(self.g.get("bag").and_then(Value::as_array), "bag")?.clone();
        let i = need(bag.get(index), "bag")?;
        let (h, slot, r) = (field(i, 0)?, field(i, 1)?, field(i, 2)?);
        if r >= 5 {
            return Ok("Đã là phẩm cao nhất".into());
        }
        if protected(i) {
            return Ok("Món này đã khóa hoặc nâng • không ghép".into());
        }
        let head = need(i.as_array(), "item")?;
        let mut same = vec![];
        for (n, x) in bag.iter().enumerate() {
            if n == index || indices.as_ref().is_some_and(|ids| !ids.contains(&n)) {
                continue;
            }
            let xs = need(x.as_array(), "item")?;
            if xs.len() >= 3 && xs[..3] == head[..3] && !protected(x) {
                same.push(n);
                if same.len() == 2 {
                    break;
                }
            }
        }
        let name = need(self.data.items.get(slot as usize).and_then(|n| n.get(h as usize)), "item")?;
        let rarity = need(self.data.rarity.get(r as usize), "item")?;
        if same.len() < 2 {
            return Ok(format!("Cần 3 món {name} {rarity} chưa khóa • đang có {}", same.len() + 1));
        }
        let parts: Vec<Value> = [index].iter().chain(&same).map(|&n| bag[n].clone()).collect();
        let mut level = i64::MIN;
        for x in &parts {
            let lv = match meta_get(x, "source_level") {
                Some(v) if party::truthy(Some(v)) => need(v.as_i64(), "item")?,
                _ => {
                    let l = field(x, 4)?;
                    if l <= 198 { l.div_euclid(2) + 1 } else { l - 98 }
                }
            };
            level = level.max(lv);
        }
        let seed = need(self.g.get("seed").and_then(Value::as_i64), "seed")?;
        let kills = need(self.g.get("kills").and_then(Value::as_i64), "kills")?;
        let mut rng = Random::text(&format!("{seed}/fuse/{kills}/{}", bag.len()));
        let tables = &self.data.tables;
        let rolled = tables.roll_at(&mut rng, level, 0, (h, slot), today)?;
        let fused = r + 1;
        let value = items::round_value(
            need(rolled[3].as_f64(), "item")? * (2 + fused * 2) as f64 / (2 + field(&rolled, 2)? * 2) as f64,
        )?
        .max(1);
        let mut meta = need(rolled[7].as_object(), "item")?.clone();
        let (lines, passive) = tables.enrich(slot, fused, &mut rng)?;
        meta.insert("origin".into(), "Ghép đồ".into());
        let new = json!([h, slot, fused, value, level, lines, passive, meta]);
        party::settle_rune_lists(&mut self.g);
        let store = need(self.g.get_mut("bag").and_then(Value::as_array_mut), "bag")?;
        for x in &parts {
            let at = need(store.iter().position(|y| y == x), "bag")?;
            store.remove(at);
        }
        store.insert(0, new.clone());
        self.discover(std::slice::from_ref(&new))?;
        let new_name = need(self.data.items.get(slot as usize).and_then(|n| n.get(h as usize)), "item")?;
        let new_rarity = need(self.data.rarity.get(fused as usize), "item")?;
        Ok(format!("Ghép 3 → {new_name} {new_rarity} Lv{level}"))
    }
}

impl Request {
    pub fn run(self) -> Option<Reply> {
        let Request { state, data, action, args, overrides, compensated, random, today, monday, stamp_day, day, gear, events, fights, endgame } = self;
        let mut rng = match &random {
            Some((words, pos)) => Some(Random::from_python(words, *pos)?),
            None => None,
        };
        let hero = |i: usize| -> Option<usize> { args.get(i)?.as_u64().map(|v| v as usize) };
        let index = hero(0);
        let mut game = Game { g: state, data: &data, overrides: &overrides, compensated, gear: gear.as_ref(), events: events.as_ref(), fights: fights.as_ref(), endgame: endgame.as_ref(), fought: vec![] };
        let mut at = None;
        party::begin_rune_lists();
        let message = match action.as_str() {
            "log" => match args.first().and_then(Value::as_str) {
                Some(msg) => game.log(msg).map(|()| String::new()),
                None => Err("args"),
            },
            "claim" => game.claim(),
            "upgrade" => match index.filter(|&h| h < data.names.len()) {
                Some(h) => game.upgrade(h, args.get(1).is_some_and(|v| party::truthy(Some(v)))),
                None => Err("args"),
            },
            "rune" => match index.filter(|&i| i < 5) {
                Some(i) => game.rune(i),
                None => Err("args"),
            },
            "fuse_keys" => game.fuse_keys(),
            "equip" => match index {
                Some(i) => game.equip(i),
                None => Err("args"),
            },
            "equip_best" => game.equip_best(),
            "salvage" => {
                let ids = match args.first() {
                    None | Some(Value::Null) => None,
                    Some(v) => serde_json::from_value::<Vec<usize>>(v.clone()).ok(),
                };
                match (args.first(), ids) {
                    (Some(v), None) if !v.is_null() => Err("args"),
                    (_, ids) => game.salvage(ids),
                }
            }
            "learn" | "place" | "choose" | "reset_kit" | "pin_form" | "ascend" => {
                let h = index.filter(|&h| h < data.names.len());
                let sid = args.get(1).and_then(Value::as_str);
                let num = |i: usize| args.get(i).and_then(Value::as_i64);
                match (action.as_str(), h, sid) {
                    ("learn", Some(h), Some(sid)) => game.learn(h, sid),
                    ("place", Some(h), Some(sid)) => match args.get(2) {
                        None | Some(Value::Bool(_)) => {
                            game.place(h, sid, args.get(2).is_some_and(|v| party::truthy(Some(v))))
                        }
                        Some(_) => Err("args"),
                    },
                    ("choose", Some(h), Some(sid)) => match (num(2), num(3)) {
                        (Some(t), Some(o)) => game.choose(h, sid, t, o),
                        _ => Err("args"),
                    },
                    ("reset_kit", Some(h), _) => game.reset_kit(h),
                    ("pin_form", Some(h), _) => match num(1) {
                        Some(i) => game.pin_form(h, i),
                        None => Err("args"),
                    },
                    ("ascend", Some(h), _) => game.ascend(h),
                    _ => Err("args"),
                }
            }
            "toggle_omni" => game.toggle_omni(),
            // progress.skill_act past the skill list: the auto-learn switch
            "kit_auto" => match index.filter(|&h| h < data.names.len()) {
                Some(h) => {
                    let on = match game.g.get("kit_auto") {
                        None => true,
                        v => party::truthy(v),
                    };
                    game.g.insert("kit_auto".into(), json!(!on));
                    if on { Ok(()) } else { game.auto(h) }
                        .map(|()| format!("Tự cộng điểm {}", if on { "TẮT" } else { "BẬT" }))
                }
                None => Err("args"),
            },
            "trade_dust" => game.trade_dust(&day),
            "best_stage" => game.best_stage().map(|s| s.to_string()),
            "changed" => game.changed().map(|_| String::new()),
            "fuse_items" => {
                let ids = match args.get(1) {
                    None | Some(Value::Null) => Some(None),
                    Some(v) => serde_json::from_value::<Vec<usize>>(v.clone()).ok().map(Some),
                };
                match (index, ids) {
                    (Some(i), Some(ids)) => game.fuse_items(i, ids, &stamp_day),
                    _ => Err("args"),
                }
            }
            "open_boxes" => match (args.first().and_then(Value::as_i64), rng.as_mut()) {
                (Some(n), Some(rng)) => {
                    let ranked = party::truthy(args.get(1));
                    match game.open_boxes(n, ranked, rng, &today, &monday, &stamp_day) {
                        Ok(items) => {
                            party::end_rune_lists(&mut game.g);
                            party::no_rune_lists();
                            let random = rng.python_state();
                            return Some(Reply { state: game.g, message: items, random: Some(random), at: None, battles: vec![] });
                        }
                        Err(e) => Err(e),
                    }
                }
                _ => Err("args"),
            },
            "forge" | "forge_ascend" | "rune_put_in" | "rune_take_out" => {
                let spot = args.first().map(gear::Spot::parse);
                let num = args.get(1).and_then(Value::as_i64);
                match (action.as_str(), spot, num, rng.as_mut()) {
                    (_, Some(Err(e)), ..) => Err(e),
                    ("forge", Some(Ok(s)), Some(j), Some(rng)) => {
                        game.forge(s, j, rng, &today, &monday).map(|(m, s)| {
                            at = Some(s.value());
                            m
                        })
                    }
                    ("forge_ascend", Some(Ok(s)), _, Some(rng)) => game.ascend_item(s, rng),
                    ("rune_put_in", Some(Ok(s)), Some(_), _) => game.put_in(s),
                    ("rune_take_out", Some(Ok(s)), Some(k), _) => game.take_out(s, k),
                    _ => Err("args"),
                }
            }
            "rune_enhance" => match (args.first().map(gear::RuneSpot::parse), rng.as_mut()) {
                (Some(Ok(s)), Some(rng)) => game.enhance_rune(&s, rng),
                _ => Err("args"),
            },
            "rune_auto" => game.auto_runes(),
            "rune_salvage" => match args.first().and_then(Value::as_i64) {
                Some(grade) => game.salvage_runes(grade),
                None => Err("args"),
            },
            "rune_run" => match (args.first().and_then(Value::as_i64), args.get(1).and_then(Value::as_i64), rng.as_mut()) {
                (Some(tab), Some(floor), Some(rng)) => game.dungeon(tab, floor, rng, &day),
                _ => Err("args"),
            },
            "star_up" => match index.filter(|&h| h < data.names.len()) {
                Some(h) => game.star_up(h),
                None => Err("args"),
            },
            "finish_quest" => game.finish_quest(),
            "spin" => match rng.as_mut() {
                Some(rng) => game.spin(rng, &stamp_day),
                None => Err("args"),
            },
            "spins" => match (args.first().and_then(Value::as_i64), rng.as_mut()) {
                (Some(n), Some(r)) => match game.spins(n, r, &stamp_day) {
                    Ok(out) => {
                        party::end_rune_lists(&mut game.g);
                        party::no_rune_lists();
                        let random = r.python_state();
                        return Some(Reply { state: game.g, message: out, random: Some(random), at: None, battles: vec![] });
                    }
                    Err(e) => Err(e),
                },
                _ => Err("args"),
            },
            "buy" => match (events::index(args.first()), events::index(args.get(1))) {
                (Ok(j), Ok(h)) => game.buy(j, h),
                _ => Err("args"),
            },
            "feat" => match events::index(args.first()) {
                Ok(j) => game.feat(j),
                Err(e) => Err(e),
            },
            "wardrobe" => match (events::index(args.first()), events::index(args.get(1))) {
                (Ok(j), Ok(h)) => game.wardrobe(j, h),
                _ => Err("args"),
            },
            "claim_task" => match (args.first().and_then(Value::as_i64), args.get(1).and_then(Value::as_str)) {
                (Some(i), Some(page)) => game.claim_task(i, page, &today, &monday),
                _ => Err("args"),
            },
            "daily_fight" => match rng.as_mut() {
                Some(r) => {
                    let dates = fights::Dates { today: &today, monday: &monday, stamp_day: &stamp_day, day: &day };
                    match game.daily_fight(r, &dates) {
                        Ok(out) => {
                            party::end_rune_lists(&mut game.g);
                            party::no_rune_lists();
                            let random = r.python_state();
                            return Some(Reply { state: game.g, message: out, random: Some(random), at: None, battles: game.fought });
                        }
                        Err(e) => Err(e),
                    }
                }
                None => Err("args"),
            },
            "endgame" | "play" => {
                let m = args.first().and_then(Value::as_str);
                let j = args.get(1).and_then(Value::as_i64);
                let h = args.get(2).and_then(Value::as_i64);
                match (action.as_str(), m, j, h) {
                    ("endgame", Some(m), Some(j), _) => game.endgame(m, j, &day),
                    ("play", Some(m), Some(j), Some(h)) => game.play(m, j, h, &today, &monday, &day),
                    _ => Err("args"),
                }
            }
            "onboard_check" => match (args.first().and_then(Value::as_str), args.get(1).and_then(Value::as_array)) {
                (Some(m), Some(steps)) => match steps.iter().map(|s| s.as_str().map(String::from)).collect::<Option<Vec<_>>>() {
                    Some(steps) => game.onboard_check(m, &steps),
                    None => Err("args"),
                },
                _ => Err("args"),
            },
            "onboard_seen" => match args.first().and_then(Value::as_str) {
                Some(page) => game.onboard_seen(page).map(|()| String::new()),
                None => Err("args"),
            },
            "challenge" => match args.first() {
                None | Some(Value::Null) => match (game.int("best"), game.int("frontier")) {
                    (Ok(CAP), _) => Ok("Đã chinh phục 100 ải!".to_string()),
                    (Ok(_), Ok(s)) => game.challenge(s),
                    _ => Err("number"),
                },
                Some(v) => match v.as_i64() {
                    Some(s) => game.challenge(s),
                    None => Err("args"),
                },
            },
            "apex" => match args.first().and_then(Value::as_i64) {
                Some(j) => game.apex(j, &day),
                None => Err("args"),
            },
            "new_game" => match (args.first().and_then(Value::as_i64), args.get(1)) {
                (Some(seed), Some(stamp)) => {
                    save::schema(&data.names, data.items.len(), args.get(2)).and_then(|s| game.new_game(&s, seed, stamp))
                }
                _ => Err("args"),
            },
            "migrate" => save::schema(&data.names, data.items.len(), args.first()).and_then(|s| game.migrate(&s)),
            _ => Err("action"),
        };
        party::end_rune_lists(&mut game.g);
        party::no_rune_lists();
        let message = match (action.as_str(), message.ok()?) {
            ("changed" | "onboard_seen" | "new_game" | "migrate", _) => Value::Null,
            (_, m) => json!(m),
        };
        let random = rng.as_mut().map(Random::python_state);
        Some(Reply { state: game.g, message, random, at, battles: game.fought })
    }
}

#[test]
fn python_commas() {
    assert_eq!(commas(0), "0");
    assert_eq!(commas(999), "999");
    assert_eq!(commas(1000), "1,000");
    assert_eq!(commas(-1234567), "-1,234,567");
}
