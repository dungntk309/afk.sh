//! The waves of engine.advance, several per call: normal waves and bosses.
//!
//! The host sends the part of the save one wave touches, the farm team and the
//! time already spent. Each wave runs on a copy and is committed whole. A boss
//! wave (won or lost) runs with engine.reset after it; its unique item goes
//! back in Done::prizes for the host's bag. A wave that needs code still in the
//! host (numbers out of range, a missing table, a team built from a snapshot)
//! is left untouched and the loop returns, so the host runs exactly that wave
//! itself. Keep the order of every update: new save keys are appended in the
//! order the Python engine creates them.
use crate::arena::{Battle, Outcome};
use crate::progress::{afk_climb, Bonuses};
use crate::random::Random;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashMap;

const CAP: i64 = 100;
const COIN: f64 = 0.0001;
const KEY: f64 = 0.001;

/// A Python number: int stays int until it meets a float.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Num {
    I(i64),
    F(f64),
}
impl Num {
    fn of(v: &Value) -> Option<Num> {
        match v {
            Value::Number(n) => n.as_i64().map(Num::I).or_else(|| {
                if n.is_f64() {
                    n.as_f64().map(Num::F)
                } else {
                    None
                }
            }),
            _ => None,
        }
    }
    fn f(self) -> f64 {
        match self {
            Num::I(v) => v as f64,
            Num::F(v) => v,
        }
    }
    fn add(self, o: Num) -> Option<Num> {
        match (self, o) {
            (Num::I(a), Num::I(b)) => a.checked_add(b).map(Num::I),
            _ => finite(self.f() + o.f()),
        }
    }
    fn sub(self, o: Num) -> Option<Num> {
        match (self, o) {
            (Num::I(a), Num::I(b)) => a.checked_sub(b).map(Num::I),
            _ => finite(self.f() - o.f()),
        }
    }
    fn value(self) -> Option<Value> {
        match self {
            Num::I(v) => Some(Value::from(v)),
            Num::F(v) => serde_json::Number::from_f64(v).map(Value::Number),
        }
    }
}
fn finite(v: f64) -> Option<Num> {
    v.is_finite().then_some(Num::F(v))
}

#[derive(Deserialize)]
pub struct Names {
    boss: Vec<String>,
    chest: Vec<String>,
    stone: String,
    seal: Vec<String>,
    /// engine.MONSTER, for the origin of a boss's unique item
    #[serde(default)]
    monster: Vec<String>,
    /// onboard.OPEN_AT in order, with progress.label of each page
    #[serde(default)]
    open_at: Vec<(String, i64, Option<String>)>,
    /// arena.TRAITS and arena.ELEMENTS, for reports.defeat
    #[serde(default)]
    traits: Vec<String>,
    #[serde(default)]
    elements: Vec<String>,
}

#[derive(Deserialize)]
pub struct Segment {
    state: Map<String, Value>,
    /// Read-only parts of the save that teams are built from.
    #[serde(default)]
    context: Map<String, Value>,
    /// The farm team; absent when the call starts on a boss.
    #[serde(default)]
    party: Option<Battle>,
    spent: Value,
    names: Names,
    #[serde(default)]
    data: Option<crate::party::Data>,
    #[serde(default)]
    overrides: Value,
    #[serde(default)]
    limit: Option<usize>,
    /// forge's date.today(), written on a boss's unique item
    #[serde(default)]
    stamp_day: String,
    /// sys.version_info >= (3, 12), for best_stage's forecasts
    #[serde(default)]
    compensated: bool,
}

#[derive(Serialize)]
pub struct Done {
    state: Map<String, Value>,
    waves: usize,
    spent: Value,
    stop: &'static str,
    /// Unique items from bosses, for the host to append to the bag in order.
    prizes: Vec<Value>,
    /// Boss waves resolved here: the host rebuilds its farm team after one.
    bosses: usize,
}
impl Done {
    pub fn waves(&self) -> usize {
        self.waves
    }
}

/// Why a wave goes back to the host. Nothing of that wave is kept.
type Step<T> = Result<T, &'static str>;

fn need<T>(v: Option<T>, why: &'static str) -> Step<T> {
    v.ok_or(why)
}

pub(crate) struct Save<'a>(pub(crate) &'a mut Map<String, Value>);
impl Save<'_> {
    fn get(&self, k: &str) -> Step<&Value> {
        need(self.0.get(k), "missing")
    }
    fn num(&self, k: &str) -> Step<Num> {
        need(Num::of(self.get(k)?), "number")
    }
    fn int(&self, k: &str) -> Step<i64> {
        match self.num(k)? {
            Num::I(v) => Ok(v),
            Num::F(_) => Err("number"),
        }
    }
    fn truthy(&self, k: &str) -> bool {
        match self.0.get(k) {
            None | Some(Value::Null) | Some(Value::Bool(false)) => false,
            Some(Value::Number(n)) => n.as_f64() != Some(0.),
            Some(Value::String(s)) => !s.is_empty(),
            Some(Value::Array(a)) => !a.is_empty(),
            Some(Value::Object(o)) => !o.is_empty(),
            _ => true,
        }
    }
    fn set(&mut self, k: &str, v: Num) -> Step<()> {
        let v = need(v.value(), "number")?;
        self.0.insert(k.to_string(), v);
        Ok(())
    }
    fn bump(&mut self, k: &str, n: Num) -> Step<()> {
        let v = need(self.num(k)?.add(n), "overflow")?;
        self.set(k, v)
    }
    fn list(&mut self, k: &str) -> Step<&mut Vec<Value>> {
        need(self.0.get_mut(k).and_then(Value::as_array_mut), "missing")
    }
    fn obj(&mut self, k: &str) -> Step<&mut Map<String, Value>> {
        need(self.0.get_mut(k).and_then(Value::as_object_mut), "missing")
    }
    fn ints(&self, k: &str) -> Step<Vec<i64>> {
        need(self.get(k)?.as_array(), "missing")?
            .iter()
            .map(|v| need(v.as_i64(), "number"))
            .collect()
    }
}

fn bump_in(map: &mut Map<String, Value>, k: &str, n: Num) -> Step<()> {
    let old = match map.get(k) {
        None => Num::I(0),
        Some(v) => need(Num::of(v), "number")?,
    };
    let v = need(need(old.add(n), "overflow")?.value(), "number")?;
    map.insert(k.to_string(), v);
    Ok(())
}
fn bump_at(list: &mut [Value], i: usize, n: i64) -> Step<()> {
    let slot = need(list.get_mut(i), "index")?;
    let v = need(slot.as_i64(), "number")?;
    *slot = Value::from(need(v.checked_add(n), "overflow")?);
    Ok(())
}

/// engine.log
fn log(g: &mut Save, msg: &str) -> Step<()> {
    if !g.0.contains_key("history") {
        g.0.insert("history".into(), Value::Array(vec![]));
    }
    let history = g.list("history")?;
    let same = history
        .last()
        .and_then(|row| row.get(0))
        .and_then(Value::as_str)
        == Some(msg);
    if same {
        let row = need(history.last_mut().and_then(Value::as_array_mut), "log")?;
        bump_at(row, 1, 1)?;
    } else {
        history.push(Value::Array(vec![msg.into(), 1.into()]));
        let extra = history.len().saturating_sub(60);
        history.drain(..extra);
    }
    let lines = g.list("log")?;
    if lines.last().and_then(Value::as_str) != Some(msg) {
        lines.push(msg.into());
        let extra = lines.len().saturating_sub(5);
        lines.drain(..extra);
    }
    Ok(())
}

/// Local calendar day of a timestamp, as date.fromtimestamp floors it.
#[cfg(any(unix, windows))]
pub(crate) fn local_day(t: f64) -> Option<(i64, i64, i64, i64)> {
    if !(0.0..=253_402_214_400.).contains(&t) {
        return None;
    }
    // Infer the platform time_t from localtime and reject overflow on narrow hosts.
    let secs = t.floor() as _;
    if secs as f64 != t.floor() {
        return None;
    }
    let mut tm = std::mem::MaybeUninit::<libc::tm>::uninit();
    // SAFETY: Both localtime APIs write the caller-owned tm on success.
    let tm = unsafe {
        #[cfg(unix)]
        if libc::localtime_r(&secs, tm.as_mut_ptr()).is_null() {
            return None;
        }
        #[cfg(windows)]
        if libc::localtime_s(tm.as_mut_ptr(), &secs) != 0 {
            return None;
        }
        tm.assume_init()
    };
    Some((
        tm.tm_year as i64 + 1900,
        tm.tm_mon as i64 + 1,
        tm.tm_mday as i64,
        (tm.tm_wday as i64 + 6) % 7,
    ))
}
/// On the web the page's clock knows the time zone: the host imports
/// afk_host_local_day(t) = year·100000 + month·1000 + day·10 + weekday
/// (Monday 0) for the second t, from JS Date, or -1.
#[cfg(all(not(unix), target_arch = "wasm32"))]
pub(crate) fn local_day(t: f64) -> Option<(i64, i64, i64, i64)> {
    #[link(wasm_import_module = "env")]
    extern "C" {
        fn afk_host_local_day(t: f64) -> f64;
    }
    if !(0.0..=253_402_214_400.).contains(&t) {
        return None;
    }
    // SAFETY: a pure function the host provides.
    let v = unsafe { afk_host_local_day(t.floor()) };
    if !(v >= 0. && v.fract() == 0.) {
        return None;
    }
    let v = v as i64;
    Some((v / 100000, v / 1000 % 100, v / 10 % 100, v % 10))
}
#[cfg(not(any(unix, windows, target_arch = "wasm32")))]
pub(crate) fn local_day(_: f64) -> Option<(i64, i64, i64, i64)> {
    None
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}
fn iso(y: i64, m: i64, d: i64) -> String {
    format!("{y:04}-{m:02}-{d:02}")
}

/// The local date of a timestamp, and the Monday of its week, as ISO strings.
pub fn local_date(t: f64) -> Option<(String, String)> {
    let (y, m, d, wd) = local_day(t)?;
    let (my, mm, md) = civil_from_days(days_from_civil(y, m, d) - wd);
    Some((iso(y, m, d), iso(my, mm, md)))
}

/// date.fromisoformat(day).isocalendar()[:2]: ISO year and week number.
pub fn iso_week(day: &str) -> Option<(i64, i64)> {
    let mut it = day.split('-').map(|x| x.parse::<i64>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    let days = days_from_civil(y, m, d);
    let wd = (days + 3).rem_euclid(7); // Monday 0
    let thursday = days - wd + 3;
    let (ty, _, _) = civil_from_days(thursday);
    let jan1 = days_from_civil(ty, 1, 1);
    Some((ty, (thursday - jan1) / 7 + 1))
}

/// daily.record_task with the day already known.
pub(crate) fn record_task(g: &mut Save, key: &str, amount: i64, day: &str, monday: &str) -> Step<()> {
    if amount <= 0 {
        return Ok(());
    }
    let day_of = |g: &Save, name: &str| -> String {
        g.0.get(name)
            .and_then(|v| v.get("day"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    if day < day_of(g, "tasks").as_str() {
        return Ok(());
    }
    for (name, start) in [("tasks", day), ("week_tasks", monday)] {
        if let Some(v) = g.0.get(name) {
            if !v.is_object() {
                return Err("tasks");
            }
        }
        let current = day_of(g, name);
        if start < current.as_str() {
            continue;
        }
        let same = g.0.get(name).and_then(|v| v.get("day")).and_then(Value::as_str) == Some(start);
        if !same {
            let mut fresh = Map::new();
            fresh.insert("day".into(), start.into());
            fresh.insert("claimed".into(), Value::Array(vec![]));
            g.0.insert(name.into(), Value::Object(fresh));
        }
        bump_in(g.obj(name)?, key, Num::I(amount))?;
    }
    Ok(())
}

/// afk_weekend: datetime.fromtimestamp rounds to microseconds first.
fn weekend(t: f64) -> Step<bool> {
    match crate::drops::afk_weekend(t) {
        -1 => Err("calendar"),
        v => Ok(v == 1),
    }
}

fn mastery_level(xp: i64) -> i64 {
    30.min(((xp as f64 / 40.).powf(0.5)) as i64)
}

struct Loop {
    party: Option<Battle>,
    /// the units of `party`, for the snapshot a full advance leaves behind
    party_team: Option<Vec<Value>>,
    /// a boss fight's team from the save's snapshot (engine.encounter)
    boss_team: Option<Vec<Value>>,
    fights: HashMap<(i64, i64), Outcome>,
    names: Names,
    team: Vec<i64>,
    data: Option<crate::party::Data>,
    context: Map<String, Value>,
    overrides: Value,
    stamp_day: String,
    compensated: bool,
}

/// A boss wave written by Loop::boss.
struct BossWave {
    spent: Num,
    fallen: bool,
    prize: Option<Value>,
}

/// engine.discover for one item.
fn discover(g: &mut Save, item: &Value) -> Step<()> {
    let field = |n: usize| need(item.get(n).and_then(Value::as_i64), "item");
    let (h, slot, r) = (field(0)?, field(1)?, field(2)?);
    let mut album: Vec<i64> = match g.0.get("album") {
        None => vec![],
        Some(v) => need(serde_json::from_value(v.clone()).ok(), "album")?,
    };
    album.push(slot * 10 + r);
    let mut book = g.ints("book")?;
    if slot < 3 {
        book.push(h * 3 + slot);
    }
    for v in [&mut album, &mut book] {
        v.sort_unstable();
        v.dedup();
    }
    g.0.insert("album".into(), album.into());
    g.0.insert("book".into(), book.into());
    Ok(())
}

/// One hero's EXP after a won wave.
struct Gain {
    hero: usize,
    level: i64,
    personal: i64,
    held: i64,
    share: bool,
    overflow: i64,
    /// kits.auto: (learned, act, pas, books)
    auto: Option<(Vec<String>, Value, Value, i64)>,
}

impl Loop {
    fn fight(&mut self, stage: i64, variant: i64) -> Step<&Outcome> {
        if !self.fights.contains_key(&(stage, variant)) {
            let party = need(self.party.as_mut(), "team")?;
            let out = need(party.outcome(stage, variant), "fight")?;
            self.fights.insert((stage, variant), out);
        }
        Ok(&self.fights[&(stage, variant)])
    }

    fn signature(g: &Save) -> Step<(Vec<i64>, Vec<i64>, i64)> {
        let levels = g.ints("level")?;
        let mastery = g.ints("mastery")?.into_iter().map(mastery_level).collect();
        let codex = need(g.get("codex")?.as_object(), "codex")?;
        let mut big = 0;
        for v in codex.values() {
            big += i64::from(need(Num::of(v), "number")?.f() >= 500.);
        }
        Ok((levels, mastery, big))
    }

    fn boss_now(&self, state: &Map<String, Value>) -> bool {
        crate::party::truthy(state.get("boss"))
    }

    /// The save with the read-only context, for team building.
    fn whole(&self, g: &Save) -> Map<String, Value> {
        let mut all = self.context.clone();
        for (k, v) in g.0.iter() {
            all.insert(k.clone(), v.clone());
        }
        all
    }

    fn read<'a>(&'a self, g: &'a Save, k: &str) -> Option<&'a Value> {
        g.0.get(k).or_else(|| self.context.get(k))
    }

    /// kits.auto for hero h at its new level, through skills::Allocation.
    #[allow(clippy::type_complexity)]
    fn auto(&self, g: &Save, h: usize, level: i64, books: &mut i64) -> Step<Option<(Vec<String>, Value, Value, i64)>> {
        let data = need(self.data.as_ref(), "level")?;
        let rows = need(self.read(g, "kit").and_then(Value::as_array), "kit")?;
        if rows.len() < data.names.len() {
            return Err("kit");
        }
        let row = need(rows.get(h), "kit")?;
        if !matches!(self.read(g, "kit_auto"), None | Some(Value::Bool(true))) {
            if crate::party::truthy(self.read(g, "kit_auto")) {
                return Err("kit");
            }
            return Ok(Some((vec![], row["act"].clone(), row["pas"].clone(), *books)));
        }
        let at = |k: &str| -> Step<i64> {
            match self.read(g, k).and_then(Value::as_array).and_then(|a| a.get(h)) {
                None => Ok(0),
                Some(v) => need(v.as_i64(), "number"),
            }
        };
        let reborn = self.read(g, "reborn").is_some();
        let payload = serde_json::json!({
            "state": row,
            "level": level,
            "breaks": if reborn { at("breaks")? } else { 0 },
            "reborn": at("reborn")?,
            "extra": at("sp_bonus")?,
            "books": *books,
        });
        let alloc: crate::skills::Allocation = need(serde_json::from_value(payload).ok(), "kit")?;
        let out = need(alloc.auto(), "kit")?;
        let learned: Vec<String> = need(serde_json::from_value(out[0].clone()).ok(), "kit")?;
        let left = need(out[3].as_i64(), "kit")?;
        if !learned.is_empty() {
            *books = left;
        }
        Ok(Some((learned, out[1].clone(), out[2].clone(), left)))
    }

    /// engine.activity_team(g, mode) as a Battle at `stage`.
    fn team_battle(&self, g: &Save, mode: usize, stage: i64, boss: bool) -> Step<Battle> {
        let team = self.team_values(g, mode)?;
        self.battle_of(&team, stage, boss)
    }

    /// engine.activity_team(g, mode): the units, as JSON keeps arena.Unit.
    fn team_values(&self, g: &Save, mode: usize) -> Step<Vec<Value>> {
        let data = need(self.data.as_ref(), "team")?;
        crate::party::team(&self.whole(g), data, mode)
    }

    fn battle_of(&self, team: &[Value], stage: i64, boss: bool) -> Step<Battle> {
        let data = need(self.data.as_ref(), "team")?;
        let snap = crate::party::battle(team, data, stage, boss, &self.overrides)?;
        need(serde_json::from_value(snap).ok(), "team")
    }

    /// Rebuild the farm team (engine.advance after a boss or a signature change).
    fn farm(&mut self, g: &Save) -> Step<()> {
        let team = self.team_values(g, 0)?;
        self.party = Some(self.battle_of(&team, 1, false)?);
        self.party_team = Some(team);
        self.fights.clear();
        Ok(())
    }

    fn effective(g: &Save, s: i64) -> Step<i64> {
        let tier = need(g.int("difficulty")?.checked_add(g.int("depth")?), "overflow")?;
        need(tier.checked_mul(100).and_then(|t| t.checked_add(s)), "overflow")
    }

    fn bonuses(g: &Save) -> Step<Bonuses> {
        let runes = g.ints("runes")?;
        let pets = g.ints("pets")?;
        let book = need(g.get("book")?.as_array(), "book")?.len() as i64;
        let (difficulty, depth, souls, pet) =
            (g.int("difficulty")?, g.int("depth")?, g.int("souls")?, g.int("pet")?);
        if runes.len() < 3 || pets.len() < 9 {
            return Err("bonuses");
        }
        let values = [difficulty, depth, souls, pet, runes[0], runes[1], runes[2], pets[6], pets[7], pets[8]];
        if values.iter().any(|v| v.abs() > 1_000_000) || depth >= 10000 {
            return Err("bonuses");
        }
        let codex = need(g.get("codex")?.as_object(), "codex")?;
        let mut done = 0;
        for v in codex.values() {
            done += i64::from(need(Num::of(v), "number")?.f() >= 100.);
        }
        Ok(Bonuses {
            tier: difficulty + depth,
            runes: [runes[0], runes[1], runes[2]],
            souls,
            books: book,
            codex: done,
            pets: [pets[6], pets[7], pets[8]],
            companion: pet,
        })
    }

    /// reports.record
    fn record(g: &mut Save, e: &Outcome, dur: Num, s: i64) -> Step<()> {
        let minutes = need(g.num("minutes")?.add(Num::F(dur.f() / 60.)), "number")?;
        g.set("minutes", minutes)?;
        let minute = minutes.f().trunc();
        if !(0.0..9e15).contains(&minute) {
            return Err("minutes");
        }
        let minute = minute as i64;
        let rows = g.list("analytics")?;
        let current = rows.last().and_then(|r| r.get("minute")).and_then(Value::as_i64);
        if current != Some(minute) {
            let row = serde_json::json!({
                "minute": minute, "seconds": 0, "wins": 0, "fights": 0, "damage": {},
                "taken": {}, "healing": {}, "heal": 0, "crit": 0, "hits": 0,
                "gold": 0, "xp": 0, "boxes": 0,
            });
            rows.push(row);
            let extra = rows.len().saturating_sub(30);
            rows.drain(..extra);
        }
        let row = need(rows.last_mut().and_then(Value::as_object_mut), "analytics")?;
        bump_in(row, "seconds", dur)?;
        bump_in(row, "fights", Num::I(1))?;
        bump_in(row, "wins", Num::I(i64::from(e.win)))?;
        for (name, part) in [("damage", &e.damage), ("taken", &e.taken), ("healing", &e.healing)] {
            if !part.is_empty() {
                let amounts = need(row.get_mut(name).and_then(Value::as_object_mut), "analytics")?;
                for &(h, n) in part {
                    bump_in(amounts, &h.to_string(), Num::I(n))?;
                }
            }
        }
        bump_in(row, "hits", Num::I(e.hits))?;
        bump_in(row, "crit", Num::I(e.crit))?;
        bump_in(row, "heal", Num::I(e.heal))?;
        if e.win {
            let key = (s - 1).div_euclid(10).to_string();
            bump_in(g.obj("codex")?, &key, Num::I(e.killed))?;
        }
        Ok(())
    }

    /// Everything a wave decides before it writes: it may still go back to the host.
    fn plan(&mut self, g: &Save, spent: Num) -> Step<Plan> {
        let s = g.int("stage")?;
        if !(1..=CAP).contains(&s) {
            return Err("stage");
        }
        let variant = g.int("count")?.rem_euclid(6);
        let eff = Self::effective(g, s)?;
        if !(1..=10_000).contains(&eff) {
            return Err("stage");
        }
        let e = self.fight(eff, variant)?;
        let dur = if e.duration == 2. { Num::I(2) } else { Num::F(e.duration) };
        let spent = need(spent.add(dur), "overflow")?;
        let when = need(g.num("stamp")?.add(spent), "overflow")?;
        let left = need(g.num("elapsed")?.sub(dur), "overflow")?;
        let left = if left.f() > 0. { left } else { Num::F(0.) };
        let mut plan = Plan {
            s, eff, variant, dur, spent, when, left, elite: e.elite,
            killed: e.killed, reward: None, award: vec![], fallen: false, day: None, drops: None,
        };
        if !e.win {
            plan.fallen = g.truthy("hardcore");
            return Ok(plan);
        }
        let mult = if e.elite >= 0 { 2 } else { 1 };
        let mut bonus = Self::bonuses(g)?;
        // reports.record adds this wave's kills to the codex before the reward.
        let key = (s - 1).div_euclid(10).to_string();
        let codex = need(g.get("codex")?.as_object(), "codex")?;
        let old = match codex.get(&key) {
            Some(v) => need(Num::of(v), "number")?,
            None => Num::I(0),
        };
        let new = need(old.add(Num::I(e.killed)), "overflow")?;
        bonus.codex += i64::from(new.f() >= 100.) - i64::from(codex.contains_key(&key) && old.f() >= 100.);
        let r = bonus.reward(s);
        if r.gold.abs() >= 1 << 62 || r.xp.abs() >= 1 << 62 {
            return Err("reward");
        }
        let amount = need(r.xp.checked_mul(mult), "overflow")?;
        let e = &self.fights[&(eff, variant)];
        let award = self.award(g, e, amount)?;
        if award.iter().any(|a| a.auto.is_some()) && g.truthy("gate") && g.truthy("auto") {
            // the gate check after a level up builds the boss team; fail here, not in apply
            self.team_battle(g, 1, 1, true)?;
        }
        plan.award = award;
        let t = when.f();
        let (y, m, d, wd) = need(local_day(t), "calendar")?;
        let (my, mm, md) = civil_from_days(days_from_civil(y, m, d) - wd);
        plan.day = Some((iso(y, m, d), iso(my, mm, md)));
        let chance = COIN * if weekend(t)? { 2. } else { 1. };
        let c = if e.elite >= 0 { 0.9_f64.min(r.chance * 2.) } else { r.chance };
        let mut ids = [0u64; 4];
        for (slot, k) in ids.iter_mut().zip(["seed", "kills", "count", "cycles"]) {
            let mut id = g.int(k)?;
            if k == "kills" {
                id = need(id.checked_add(e.killed), "overflow")?;
            }
            if !(0..1 << 62).contains(&id) {
                return Err("seed");
            }
            *slot = id as u64;
        }
        let gap = match g.0.get("key_gap") {
            None => 0,
            Some(x) => need(x.as_i64(), "number")?,
        };
        let drops = crate::drops::afk_wave(
            ids[0], ids[1], ids[2], ids[3], s, e.killed, gap <= e.killed, chance, KEY, c,
        );
        if drops.seal != 0 && !g.0.get("seals").is_some_and(Value::is_object) {
            return Err("seal");
        }
        plan.drops = Some(drops);
        plan.reward = Some(r);
        Ok(plan)
    }

    /// engine.award: EXP, levels and kits.auto for each owned hero in order.
    fn award(&self, g: &Save, e: &Outcome, amount: i64) -> Step<Vec<Gain>> {
        let mut owned = g.ints("owned")?;
        owned.sort_unstable();
        if owned.windows(2).any(|w| w[0] == w[1]) {
            return Err("owned");
        }
        let active: Vec<i64> = (0..3).filter(|&i| !e.blank[i]).map(|i| e.heroes[i]).collect();
        let (level, personal, held, breaks) =
            (g.ints("level")?, g.ints("personal")?, g.ints("held")?, g.ints("breaks")?);
        let mut changes = vec![];
        let mut books = match g.0.get("books") {
            None => 0,
            Some(v) => need(v.as_i64(), "number")?,
        };
        for h in owned {
            let i = need(usize::try_from(h).ok(), "hero")?;
            let share = if active.contains(&h) { 10 } else { 3 };
            let gain = need(amount.checked_mul(share), "overflow")?;
            let p = need(need(personal.get(i), "hero")?.checked_add(gain), "overflow")?;
            let (lv, hd, br) = (
                *need(level.get(i), "hero")?,
                *need(held.get(i), "hero")?,
                *need(breaks.get(i), "hero")?,
            );
            let range = 0..=1_000_000_000_000_000;
            if !(1..=crate::progress::MAX_LEVEL).contains(&lv) || ![p, hd, br].iter().all(|v| range.contains(v)) {
                return Err("experience");
            }
            let r = afk_climb(lv, p, hd, br);
            let mut auto = None;
            if r.level != lv {
                if self.data.is_none() {
                    return Err("level");
                }
                auto = self.auto(g, i, r.level, &mut books)?;
            }
            changes.push(Gain {
                hero: i,
                level: r.level,
                personal: r.personal,
                held: r.held,
                share: r.held != hd || r.overflow != 0,
                overflow: r.overflow,
                auto,
            });
        }
        Ok(changes)
    }

    /// The rest of engine.award: write EXP, levels and kits, log and retry the gate.
    fn grant(&mut self, g: &mut Save, award: &[Gain]) -> Step<()> {
        let mut gained = vec![];
        for a in award {
            let i = a.hero;
            g.list("personal")?[i] = a.personal.into();
            g.list("level")?[i] = a.level.into();
            g.list("held")?[i] = a.held.into();
            if a.share {
                let tenths = match g.0.get("xp_tenths") {
                    None => 0,
                    Some(v) => need(v.as_i64(), "number")?,
                };
                let total = need(a.overflow.checked_add(tenths), "overflow")?;
                g.set("xp_tenths", Num::I(total.rem_euclid(10)))?;
                g.bump("xp", Num::I(total.div_euclid(10)))?;
            }
            if let Some((learned, act, pas, books)) = &a.auto {
                let peak = g.list("peak")?;
                let old = need(need(peak.get(i), "peak")?.as_i64(), "peak")?;
                peak[i] = old.max(a.level).into();
                let name = need(self.data.as_ref().and_then(|d| d.names.get(i)), "names")?;
                gained.push(format!("{name} Lv{}", a.level));
                let st = need(g.list("kit")?.get_mut(i).and_then(Value::as_object_mut), "kit")?;
                st.insert("act".into(), act.clone());
                st.insert("pas".into(), pas.clone());
                let lv = need(st.get_mut("lv").and_then(Value::as_object_mut), "kit")?;
                for sid in learned {
                    bump_in(lv, sid, Num::I(1))?;
                }
                if !learned.is_empty() {
                    g.set("books", Num::I(*books))?;
                }
            }
        }
        if !gained.is_empty() {
            log(g, &format!("Lên cấp • {}", gained.join(", ")))?;
            if g.truthy("gate") && g.truthy("auto") {
                let frontier = g.int("frontier")?;
                let eff = Self::effective(g, frontier)?;
                let mut boss = self.team_battle(g, 1, eff, true)?;
                if need(boss.outcome(eff, 0), "fight")?.win {
                    g.0.insert("gate".into(), false.into());
                }
            }
        }
        Ok(())
    }

    /// One boss wave as engine.advance resolves it, then engine.reset. Runs on a
    /// copy: any error hands the whole wave to the host.
    fn boss(&mut self, g: &mut Save, spent: Num) -> Step<BossWave> {
        let s = g.int("stage")?;
        if !(1..=CAP).contains(&s) {
            return Err("stage");
        }
        let eff = Self::effective(g, s)?;
        if !(1..=10_000).contains(&eff) {
            return Err("stage");
        }
        let mut battle = match &self.boss_team {
            Some(team) => self.battle_of(team, eff, true)?,
            None => self.team_battle(g, 1, eff, true)?,
        };
        let e = need(battle.outcome(eff, 0), "fight")?;
        if g.num("elapsed")?.f() + 1e-7 < e.duration {
            return Err("time");
        }
        let dur = if e.duration == 2. { Num::I(2) } else { Num::F(e.duration) };
        let spent = need(spent.add(dur), "overflow")?;
        let when = need(g.num("stamp")?.add(spent), "overflow")?;
        let left = need(g.num("elapsed")?.sub(dur), "overflow")?;
        let left = if left.f() > 0. { left } else { Num::F(0.) };
        g.set("_when", when)?;
        g.0.insert("snapshot".into(), Value::Null);
        Self::record(g, &e, dur, s)?;
        if !e.win && g.truthy("hardcore") {
            g.0.insert("fallen".into(), true.into());
            g.set("elapsed", Num::F(0.))?;
            log(g, "Hardcore • Đội đã ngã xuống")?;
            return Ok(BossWave { spent, fallen: true, prize: None });
        }
        let difficulty = g.int("difficulty")?;
        let prize = if e.win {
            self.boss_won(g, &e, s, eff, when)?
        } else {
            // reports.defeat
            let name = need(self.names.boss.get((s - 1) as usize), "names")?.clone();
            let boss_trait = need(self.names.traits.get(((s - 1) % 10) as usize), "names")?.clone();
            let d = need(battle.defeat(eff, &boss_trait, &self.names.elements), "defeat")?;
            if s == g.int("frontier")? {
                g.0.insert("gate".into(), true.into());
            }
            let msg = format!("{name} • {} • {} • M → Trận thua", d.reason, need(d.tips.first(), "defeat")?);
            let loss = serde_json::json!({
                "stage": s, "name": name, "trait": boss_trait, "reason": d.reason,
                "left": d.left, "at": d.at, "heroes": d.heroes, "tips": d.tips,
            });
            g.0.insert("loss".into(), loss);
            log(g, &msg)?;
            None
        };
        if g.int("best")? == CAP && difficulty == 4 {
            let depth = need(g.int("depth")?.checked_add(1), "overflow")?;
            g.set("depth", Num::I(depth))?;
            g.set("best", Num::I(0))?;
            g.set("frontier", Num::I(1))?;
        }
        // engine.reset
        g.0.shift_remove("next_stage");
        let data = need(self.data.as_ref(), "team")?;
        let stage = crate::actions::best_stage(self.whole(g), data, &self.overrides, self.compensated)?;
        g.0.insert("snapshot".into(), Value::Null);
        g.set("elapsed", Num::F(0.))?;
        g.set("waves", Num::I(0))?;
        g.0.insert("boss".into(), false.into());
        g.set("stage", Num::I(stage))?;
        g.set("elapsed", left)?;
        Ok(BossWave { spent, fallen: false, prize })
    }

    /// The won-boss branch of engine.advance, up to its log line.
    fn boss_won(&mut self, g: &mut Save, e: &Outcome, s: i64, eff: i64, when: Num) -> Step<Option<Value>> {
        // reports.record already added this fight's kills to the codex
        let r = Self::bonuses(g)?.reward(s);
        if r.gold.abs() >= 1 << 62 || r.xp.abs() >= 1 << 62 {
            return Err("reward");
        }
        let gold = need(r.gold.checked_mul(6), "overflow")?;
        let xp = need(r.xp.checked_mul(6), "overflow")?;
        let stat = need(g.list("analytics")?.last_mut().and_then(Value::as_object_mut), "analytics")?;
        bump_in(stat, "gold", Num::I(gold))?;
        bump_in(stat, "xp", Num::I(xp))?;
        bump_in(stat, "boxes", Num::I(1))?;
        let award = self.award(g, e, xp)?;
        self.grant(g, &award)?;
        let t = when.f();
        let (y, m, d, wd) = need(local_day(t), "calendar")?;
        let (my, mm, md) = civil_from_days(days_from_civil(y, m, d) - wd);
        let (day, monday) = (iso(y, m, d), iso(my, mm, md));
        let next = need(g.int("difficulty")?.checked_add(1), "overflow")?;
        if s == CAP {
            let unlocked = g.int("unlocked")?;
            g.set("unlocked", Num::I(unlocked.max(4.min(next))))?;
        }
        let mut prize = None;
        if s % 10 == 0 {
            let data = need(self.data.as_ref(), "team")?;
            if self.stamp_day.is_empty() {
                return Err("date");
            }
            let (seed, count, cycles) = (g.int("seed")?, g.int("count")?, g.int("cycles")?);
            let mut rng = Random::text(&format!("{seed}/{count}/{cycles}/{eff}"));
            let mut heroes = g.ints("owned")?;
            heroes.sort_unstable();
            let mut item = data.tables.roll(&mut rng, eff, 4, &heroes, true, &self.stamp_day)?;
            let monster = need(self.names.monster.get(((s - 1) / 10) as usize), "names")?;
            let meta = need(item.get_mut(7).and_then(Value::as_object_mut), "item")?;
            meta.insert("unique".into(), true.into());
            meta.insert("origin".into(), format!("Boss {monster}").into());
            discover(g, &item)?;
            prize = Some(item);
        }
        // a key is used only when the boss falls
        let key = s.to_string();
        let have = match g.0.get("keys") {
            None => 0,
            Some(Value::Object(k)) => match k.get(&key) {
                None => 0,
                Some(v) => need(v.as_i64(), "number")?,
            },
            Some(_) => return Err("keys"),
        };
        if have - 1 > 0 {
            g.obj("keys")?.insert(key, (have - 1).into());
        } else if let Some(Value::Object(k)) = g.0.get_mut("keys") {
            k.shift_remove(&key);
        }
        let best = g.int("best")?;
        g.set("best", Num::I(best.max(s)))?;
        let record = g.int("record")?;
        if s > record {
            // onboard.announce
            if self.names.open_at.is_empty() {
                return Err("onboard");
            }
            let mut pages = vec![];
            let mut labels = vec![];
            for (page, at, label) in &self.names.open_at {
                if record < *at && *at <= s {
                    pages.push(Value::from(page.as_str()));
                    labels.push(need(label.clone(), "onboard")?);
                }
            }
            if !pages.is_empty() {
                if !g.0.contains_key("fresh") {
                    g.0.insert("fresh".into(), Value::Array(vec![]));
                }
                g.list("fresh")?.extend(pages);
                let msg = format!("✦ Mở tính năng: {} · M → mục có dấu ✦ để xem hướng dẫn", labels.join(", "));
                log(g, &msg)?;
            }
        }
        g.set("record", Num::I(record.max(s)))?;
        let frontier = g.int("frontier")?;
        g.set("frontier", Num::I(frontier.max(CAP.min(s + 1))))?;
        let tier = if s % 10 == 0 { 4 } else if s % 5 == 0 { 3 } else { 1 };
        let pending = g.obj("pending")?;
        let chests = need(pending.get_mut("chests").and_then(Value::as_object_mut), "chests")?;
        bump_in(chests, &format!("{eff}:{tier}:1"), Num::I(1))?;
        g.bump("gold", Num::I(gold))?;
        g.bump("xp", Num::I(xp))?;
        bump_in(g.obj("pending")?, "kills", Num::I(1))?;
        g.bump("kills", Num::I(1))?;
        record_task(g, "bosses", 1, &day, &monday)?;
        bump_in(g.obj("tally")?, "bosses", Num::I(1))?;
        bump_in(g.0, "books", Num::I(if s % 10 == 0 { 3 } else { 1 }))?;
        // ascend.on_boss
        let region = 3.min((s.max(1) - 1) / 30);
        let star = 5.min(next);
        let n = if s % 10 == 0 { 2 } else { 1 };
        bump_in(g.obj("seals")?, &format!("{region}:{star}"), Num::I(n))?;
        let seal = need(self.names.seal.get(region as usize), "names")?;
        let mut got = format!("+{n} Huy hiệu {seal} ★{star}");
        if s % 10 == 0 {
            g.bump("omni", Num::I(3))?;
            got.push_str(" · +3 mảnh vạn năng");
        }
        log(g, &format!("◈ Boss ải {s}: {got}"))?;
        // find_stones(boss=True) and coins(g, 1) after the kill counts
        let (seed, kills, count, cycles) = (g.int("seed")?, g.int("kills")?, g.int("count")?, g.int("cycles")?);
        let mut rng = Random::text(&format!("{seed}/stone/{kills}/{count}/{cycles}/True"));
        let gain = [
            1 + s / 25,
            i64::from(s >= 30 && rng.random() < 0.5),
            i64::from(s >= 50 && rng.random() < 0.2),
            i64::from(s % 10 == 0),
        ];
        if !g.0.contains_key("stones") {
            g.0.insert("stones".into(), serde_json::json!([0, 0, 0, 0]));
        }
        let stones = g.list("stones")?;
        for (k, &n) in gain.iter().enumerate() {
            bump_at(stones, k, n)?;
        }
        for h in g.ints("team")? {
            if h >= 0 {
                bump_at(g.list("mastery")?, h as usize, 5)?;
            }
        }
        record_task(g, "kills", 1, &day, &monday)?;
        bump_in(g.obj("tally")?, "kills", Num::I(1))?;
        let chance = COIN * if weekend(t)? { 2. } else { 1. };
        let mut rng = Random::text(&format!("{seed}/coin/{kills}/{count}/{cycles}"));
        if rng.random() < chance {
            bump_in(g.obj("pending")?, "coins", Num::I(1))?;
            log(g, "✦ Nhặt được Xu Thiên!")?;
        }
        let name = need(self.names.boss.get((s - 1) as usize), "names")?;
        let end = if s == CAP { " • Phá đảo!" } else { "" };
        log(g, &format!("Thắng {name} (ải {s}) • +1 rương{end}"))?;
        Ok(prize)
    }

    /// Write a planned wave. An error here abandons the whole call.
    fn apply(&mut self, g: &mut Save, p: Plan) -> Step<bool> {
        let s = p.s;
        g.set("_when", p.when)?;
        g.0.insert("snapshot".into(), Value::Null);
        let e = &self.fights[&(p.eff, p.variant)];
        Self::record(g, e, p.dur, s)?;
        if let Some(r) = &p.reward {
            let mult = if p.elite >= 0 { 2 } else { 1 };
            let stat = need(
                g.list("analytics")?.last_mut().and_then(Value::as_object_mut),
                "analytics",
            )?;
            bump_in(stat, "gold", Num::I(need(r.gold.checked_mul(mult), "overflow")?))?;
            bump_in(stat, "xp", Num::I(need(r.xp.checked_mul(mult), "overflow")?))?;
            bump_in(stat, "boxes", Num::I(0))?;
            self.grant(g, &p.award)?;
        }
        if p.fallen {
            g.0.insert("fallen".into(), true.into());
            g.set("elapsed", Num::F(0.))?;
            log(g, "Hardcore • Đội đã ngã xuống")?;
            return Ok(true);
        }
        if let (Some(r), Some(drops), Some((day, monday))) = (p.reward, p.drops, p.day) {
            let (mut a, mut b) = (r.gold, r.xp);
            if p.elite >= 0 {
                a *= 2;
                b *= 2;
            }
            let killed = p.killed;
            g.bump("gold", Num::I(a))?;
            g.bump("xp", Num::I(b))?;
            bump_in(g.obj("pending")?, "kills", Num::I(killed))?;
            g.bump("kills", Num::I(killed))?;
            record_task(g, "kills", killed, &day, &monday)?;
            bump_in(g.obj("tally")?, "kills", Num::I(killed))?;
            if drops.coins != 0 {
                bump_in(g.obj("pending")?, "coins", Num::I(drops.coins))?;
                log(g, "✦ Nhặt được Xu Thiên!")?;
            }
            let gap = match g.0.get("key_gap") {
                None => 0,
                Some(x) => need(x.as_i64(), "number")?,
            };
            let gap = 0.max(need(gap.checked_sub(killed), "overflow")?);
            g.set("key_gap", Num::I(gap))?;
            if gap == 0 && drops.key != 0 {
                g.set("key_gap", Num::I(500 + 30 * s.min(100)))?;
                bump_in(g.obj("keys")?, &s.to_string(), Num::I(drops.key))?;
                let name = need(self.names.boss.get((s - 1) as usize), "names")?;
                let msg = format!("⚷ Nhặt chìa {name} (ải {s})!");
                log(g, &msg)?;
            }
            if !g.0.contains_key("stones") {
                g.0.insert("stones".into(), serde_json::json!([0, 0, 0, 0]));
            }
            let stones = g.list("stones")?;
            for (k, &n) in drops.stones.iter().enumerate() {
                bump_at(stones, k, n)?;
            }
            if drops.stones[2] != 0 {
                let msg = format!("⬙ Nhặt {} ở ải {s}!", self.names.stone);
                log(g, &msg)?;
            }
            for &h in &self.team {
                if h >= 0 {
                    bump_at(g.list("mastery")?, h as usize, 1)?;
                }
            }
            g.bump("waves", Num::I(1))?;
            g.bump("count", Num::I(1))?;
            if drops.seal != 0 {
                // ascend.award_wave_seal: region of the stage, star of the difficulty
                let tier = 3.min((s.max(1) - 1) / 30);
                let star = 5.min(need(g.int("difficulty")?.checked_add(1), "overflow")?);
                bump_in(g.obj("seals")?, &format!("{tier}:{star}"), Num::I(1))?;
                let name = need(self.names.seal.get(tier as usize), "names")?;
                let msg = format!("◈ Nhặt 1 Huy hiệu {name} ★{star} ở ải {s}");
                log(g, &msg)?;
            }
            if drops.chest >= 0 {
                let k = format!("{}:{}", p.eff, drops.chest);
                let pending = g.obj("pending")?;
                let chests = need(pending.get_mut("chests").and_then(Value::as_object_mut), "chests")?;
                bump_in(chests, &k, Num::I(1))?;
                let stat = need(
                    g.list("analytics")?.last_mut().and_then(Value::as_object_mut),
                    "analytics",
                )?;
                bump_in(stat, "boxes", Num::I(1))?;
                if drops.chest >= 2 {
                    let name = need(self.names.chest.get(drops.chest as usize), "names")?;
                    let msg = format!("Nhặt rương {name} ở ải {s}");
                    log(g, &msg)?;
                }
            }
            let next = g.0.shift_remove("next_stage").unwrap_or(Value::from(s));
            g.0.insert("stage".into(), next);
            let frontier = g.int("frontier")?;
            let has_key = match g.0.get("keys").and_then(|k| k.get(frontier.to_string())) {
                None => false,
                Some(v) => need(Num::of(v), "number")?.f() != 0.,
            };
            if g.truthy("auto")
                && !g.truthy("gate")
                && g.num("best")?.f() < CAP as f64
                && g.num("waves")?.f() >= 5.
                && has_key
            {
                // engine.challenge(g) for the frontier boss
                g.0.insert("snapshot".into(), Value::Null);
                g.0.insert("stage".into(), Value::from(frontier));
                g.0.insert("boss".into(), true.into());
                g.set("elapsed", Num::F(0.))?;
                g.set("waves", Num::I(0))?;
                g.0.insert("gate".into(), false.into());
            }
        } else {
            let next = g.0.shift_remove("next_stage").unwrap_or(Value::from(1.max(s - 1)));
            g.0.insert("stage".into(), next);
            g.set("waves", Num::I(0))?;
        }
        g.set("elapsed", p.left)?;
        Ok(false)
    }
}

struct Plan {
    s: i64,
    eff: i64,
    variant: i64,
    dur: Num,
    spent: Num,
    when: Num,
    left: Num,
    elite: i64,
    killed: i64,
    reward: Option<crate::progress::Reward>,
    award: Vec<Gain>,
    fallen: bool,
    day: Option<(String, String)>,
    drops: Option<crate::drops::Drops>,
}

impl Segment {
    pub fn run(self) -> Option<Done> {
        let Segment { mut state, context, party, spent, names, data, overrides, limit, stamp_day, compensated } = self;
        crate::party::no_rune_lists();
        let mut spent = Num::of(&spent)?;
        let team = state.get("team")?.as_array()?.iter().map(Value::as_i64).collect::<Option<Vec<_>>>()?;
        let mut run = Loop {
            party, party_team: None, boss_team: None, fights: HashMap::new(), names, team, data, context,
            overrides, stamp_day, compensated,
        };
        let start = Loop::signature(&Save(&mut state)).ok();
        let d = run.drive(&mut state, &mut spent, limit, start)?;
        Some(Done { state, waves: d.waves, spent: spent.value()?, stop: d.stop, prizes: d.prizes, bosses: d.bosses })
    }
}

/// What Loop::drive did.
struct Drove {
    stop: &'static str,
    waves: usize,
    bosses: usize,
    prizes: Vec<Value>,
}

impl Loop {
    /// The wave loop of engine.advance from the current fight on: normal waves
    /// with the farm team (or the first one with a snapshot team) and bosses.
    /// `start` is the farm signature `party` was built for; None rebuilds it
    /// after the first wave. Returns None when a wave failed half written.
    fn drive(&mut self, state: &mut Map<String, Value>, spent: &mut Num, limit: Option<usize>, mut start: Option<(Vec<i64>, Vec<i64>, i64)>) -> Option<Drove> {
        let run = self;
        let (mut waves, mut bosses, mut prizes) = (0, 0, vec![]);
        let stop = loop {
            if limit.is_some_and(|n| waves >= n) {
                break "limit";
            }
            let g = Save(state);
            if g.truthy("fallen") {
                break "fallen";
            }
            if g.truthy("boss") {
                let mut trial = state.clone();
                let done = match run.boss(&mut Save(&mut trial), *spent) {
                    Ok(done) => done,
                    Err(why) => break why,
                };
                *state = trial;
                run.boss_team = None;
                *spent = done.spent;
                waves += 1;
                bosses += 1;
                prizes.extend(done.prize);
                if done.fallen {
                    break "fallen";
                }
                // engine.advance always rebuilds the farm team after a boss
                match run.farm(&Save(state)) {
                    Ok(()) => start = Loop::signature(&Save(state)).ok(),
                    Err(_) => break "team",
                }
                continue;
            }
            let (elapsed, stage, count) = match (g.num("elapsed"), g.int("stage"), g.int("count")) {
                (Ok(a), Ok(b), Ok(c)) => (a, b, c),
                _ => break "missing",
            };
            let eff = match Loop::effective(&g, stage) {
                Ok(v) => v,
                Err(why) => break why,
            };
            let duration = match run.fight(eff, count.rem_euclid(6)) {
                Ok(e) => e.duration,
                Err(why) => break why,
            };
            if elapsed.f() + 1e-7 < duration {
                break "time";
            }
            let plan = match run.plan(&Save(state), *spent) {
                Ok(plan) => plan,
                Err(why) => break why,
            };
            *spent = plan.spent;
            let fallen = run.apply(&mut Save(state), plan).ok()?;
            waves += 1;
            if fallen {
                break "fallen";
            }
            let now = Loop::signature(&Save(state)).ok();
            if now != start {
                // engine.advance rebuilds the farm team when its signature changes
                if run.boss_now(state) {
                    // the boss fight builds its own team; the farm team waits
                    if run.team_values(&Save(state), 0).is_err() {
                        break "team";
                    }
                } else {
                    match run.farm(&Save(state)) {
                        Ok(()) => start = now,
                        Err(_) => break "team",
                    }
                }
            }
        };
        Some(Drove { stop, waves, bosses, prizes })
    }
}

/// engine.advance(g, seconds) whole: the clock, every wave and the snapshot of
/// the fight still running. Anything the loop cannot do (a stop other than the
/// clock or a fall) fails the whole call, so the host runs its reference from
/// the state it kept.
#[derive(Deserialize)]
pub struct Full {
    state: Map<String, Value>,
    seconds: Value,
    names: Names,
    data: crate::party::Data,
    #[serde(default)]
    overrides: Value,
    #[serde(default)]
    stamp_day: String,
    #[serde(default)]
    compensated: bool,
    /// fail on purpose after this many waves (tests of the host's fallback)
    #[serde(default)]
    limit: Option<usize>,
}

#[derive(Serialize)]
pub struct FullDone {
    state: Map<String, Value>,
    waves: usize,
    bosses: usize,
    stop: &'static str,
}

impl FullDone {
    pub fn into_state(self) -> Map<String, Value> {
        self.state
    }
}

impl Full {
    pub fn run(self) -> Option<FullDone> {
        let Full { mut state, seconds, names, data, overrides, stamp_day, compensated, limit } = self;
        crate::party::no_rune_lists();
        let seconds = Num::of(&seconds)?;
        let g = Save(&mut state);
        if seconds.f() <= 0. || g.truthy("fallen") {
            return Some(FullDone { state, waves: 0, bosses: 0, stop: "none" });
        }
        let team = state.get("team")?.as_array()?.iter().map(Value::as_i64).collect::<Option<Vec<_>>>()?;
        let mut run = Loop {
            party: None, party_team: None, boss_team: None, fights: HashMap::new(), names, team,
            data: Some(data), context: Map::new(), overrides, stamp_day, compensated,
        };
        let mut g = Save(&mut state);
        let pending = g.obj("pending").ok()?;
        let total = Num::of(pending.get("seconds")?)?.add(seconds)?;
        pending.insert("seconds".into(), total.value()?);
        if crate::party::truthy(g.0.get("mission")) {
            let m = g.0.get_mut("mission")?.as_array_mut()?;
            let left = Num::of(m.get(1)?)?.sub(seconds)?;
            // max(0, x): the int 0 wins only when x is below it
            m[1] = if left.f() < 0. { Value::from(0) } else { left.value()? };
        }
        let start = g.num("elapsed").ok()?;
        g.set("elapsed", start.add(seconds)?).ok()?;
        let snapshot = match g.0.get("snapshot") {
            Some(v) if crate::party::truthy(Some(v)) => Some(v.as_array()?.clone()),
            _ => None,
        };
        let boss = g.truthy("boss");
        let mut first = None;
        if boss {
            run.boss_team = snapshot.clone();
        } else if let Some(team) = &snapshot {
            run.party = Some(run.battle_of(team, 1, false).ok()?);
            run.party_team = Some(team.clone());
            first = None; // the farm team is built after the first wave
        } else {
            run.farm(&g).ok()?;
            first = Loop::signature(&g).ok();
        }
        let mut spent = Num::I(0).sub(start)?;
        let d = run.drive(&mut state, &mut spent, limit, first)?;
        if !matches!(d.stop, "time" | "fallen") {
            return None;
        }
        state.get_mut("bag")?.as_array_mut()?.extend(d.prizes);
        if d.stop == "time" {
            let g = Save(&mut state);
            if g.num("elapsed").ok()?.f() > 0. {
                let team = if g.truthy("boss") {
                    match &run.boss_team {
                        Some(t) => t.clone(),
                        None => run.team_values(&g, 1).ok()?,
                    }
                } else {
                    run.party_team.clone()?
                };
                state.insert("snapshot".into(), Value::Array(team));
            }
        }
        Some(FullDone { state, waves: d.waves, bosses: d.bosses, stop: d.stop })
    }
}

#[test]
fn calendar_math() {
    assert_eq!(civil_from_days(days_from_civil(2026, 12, 19) - 5), (2026, 12, 14));
    assert_eq!(civil_from_days(days_from_civil(2027, 1, 1) - 4), (2026, 12, 28));
    assert_eq!(civil_from_days(days_from_civil(2024, 3, 1) - 4), (2024, 2, 26));
}
