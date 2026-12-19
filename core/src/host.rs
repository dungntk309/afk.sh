//! The game without Python: the tables Python used to send (core/data/tables.json,
//! written by tools/export_tables.py), the clock and calendar, the global random
//! stream, and every save operation (actions, advance, sync, new, load, save).
//!
//! The Rust CLI and the WASM build drive the game through this. Each call
//! builds the same request the Python adapter (afk_sh/native.py) builds.
use crate::advance::{local_date, Full};
use crate::actions::Request;
use crate::random::Random;
use crate::store;
use serde_json::{json, Map, Value};
use std::path::Path;

pub const TABLES: &str = include_str!("../data/tables.json");

// A CLI process owns one party profile. Install a validated data pack before
// constructing any host, view, or skill cache, including in the session daemon.
static PACK: std::sync::OnceLock<Value> = std::sync::OnceLock::new();

pub fn install_pack(tables: Value) -> Result<(), &'static str> {
    PACK.set(tables).map_err(|_| "AFK_MOD already loaded")
}
pub(crate) fn pack() -> Option<&'static Value> { PACK.get() }

pub fn bundled_tables() -> Value {
    pack().cloned().unwrap_or_else(|| serde_json::from_str(TABLES).expect("core/data/tables.json"))
}

/// The clock the host reads: real time, or a fixed one for tests.
pub trait Clock {
    fn now(&self) -> f64;
    /// local ISO date of a timestamp and the Monday of its week
    fn date(&self, t: f64) -> Option<(String, String)> {
        local_date(t)
    }
}

pub struct SystemClock;
impl Clock for SystemClock {
    fn now(&self) -> f64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.)
    }
}

/// What a game call gives back.
pub struct Outcome {
    pub message: Value,
    /// fights for the replay: [title, stage, boss, result, team, key?]
    pub battles: Vec<Value>,
    /// the spot of the item a gear action worked on, afterwards
    pub at: Option<Value>,
}

pub struct Host {
    pub tables: Value,
    pub random: Random,
}

/// Seed words from the OS like random.seed() with no argument.
fn entropy() -> Vec<u32> {
    let mut words = vec![];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        use std::io::Read;
        let mut buf = [0u8; 64];
        if f.read_exact(&mut buf).is_ok() {
            words = buf.chunks(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        }
    }
    if words.is_empty() {
        let t = SystemClock.now().to_bits();
        words = vec![t as u32, (t >> 32) as u32, std::process::id()];
    }
    words
}

const DATED: [&str; 9] = ["open_boxes", "spins", "fuse_items", "forge", "spin", "claim_task", "daily_fight", "play", "endgame"];

impl Host {
    pub fn new() -> Self {
        let words = entropy();
        let seed = words.iter().fold(String::new(), |s, w| format!("{s}{w:08x}"));
        Self::with_random(Random::text(&seed))
    }

    /// A host on a given stream: the browser has no /dev/urandom or clock in
    /// wasm32-unknown-unknown, so its worker brings the seed.
    pub fn with_random(random: Random) -> Self {
        let tables = bundled_tables();
        Host { tables, random }
    }

    /// A host with a given random stream (tests).
    pub fn seeded(seed: u64) -> Self {
        let mut h = Self::new();
        h.random = Random::new(seed);
        h
    }

    fn unlock_pack_heroes(&self, g: &mut Map<String, Value>) {
        let Some(rows) = self.tables["mod_unlocks"].as_array() else { return };
        let best = g.get("best").and_then(Value::as_u64).unwrap_or(0);
        let Some(owned) = g.get_mut("owned").and_then(Value::as_array_mut) else { return };
        for row in rows {
            if row[1].as_u64().is_some_and(|stage| stage <= best) && !owned.contains(&row[0]) {
                owned.push(row[0].clone());
            }
        }
    }

    pub fn steps(&self) -> i64 {
        self.tables["steps"].as_i64().unwrap_or(7)
    }

    pub fn heroes(&self) -> Vec<String> {
        serde_json::from_value(self.tables["data"]["names"].clone()).unwrap_or_default()
    }

    /// events.week(day): (label, featured skin ids, weekly title)
    pub fn week(&self, day: &str) -> Option<(String, Vec<Value>, Value)> {
        let (year, number) = crate::advance::iso_week(day)?;
        let ids = self.tables["week"]["skins"].as_array()?;
        let titles = self.tables["week"]["titles"].as_array()?;
        let mut rng = Random::text(&format!("week/{year}/{number}"));
        let picks = rng.sample(ids.len(), 3)?;
        let featured = picks.into_iter().map(|i| ids[i].clone()).collect();
        let title = titles.get((year * 53 + number).rem_euclid(titles.len() as i64) as usize)?.clone();
        Some((format!("Tuần {number}"), featured, title))
    }

    fn events(&self, day: &str) -> Option<Value> {
        let mut ev = self.tables["events"].clone();
        let (_, featured, weekly) = self.week(day)?;
        ev["featured"] = json!(featured);
        ev["weekly"] = weekly;
        Some(ev)
    }

    /// The afk_action request for `name` on g, as native.action builds it (the
    /// engine never sees the "_" fields; keep_hidden puts them back).
    pub(crate) fn request(&self, g: &Map<String, Value>, name: &str, args: &[Value], today: &str, monday: &str, random: Option<(Vec<u32>, usize)>) -> Option<Request> {
        let mut state = Map::new();
        for (k, v) in g {
            if !k.starts_with('_') {
                state.insert(k.clone(), v.clone());
            }
        }
        let mut r = json!({
            "state": {}, "data": self.tables["data"], "action": name, "args": args,
            "overrides": null, "compensated": true,
            "gear": self.tables["gear"], "fights": self.tables["fights"], "endgame": self.tables["endgame"],
            "events": self.events(today)?,
        });
        if DATED.contains(&name) {
            r["today"] = json!(today);
            r["monday"] = json!(monday);
            r["stamp_day"] = json!(today);
        }
        r["day"] = json!(today);
        if let Some(random) = random {
            r["random"] = json!(random);
        }
        r["state"] = Value::Object(state);
        serde_json::from_value(r).ok()
    }

    /// Run an engine action on g in place. `own_stream` is the action's own
    /// random.Random when it has one; else the global stream is used when the
    /// action draws from it. Err leaves g untouched.
    pub fn action_with(&mut self, clock: &dyn Clock, g: &mut Map<String, Value>, name: &str, args: &[Value], own_stream: Option<&mut Random>) -> Result<Outcome, String> {
        let (today, monday) = clock.date(clock.now()).ok_or("calendar")?;
        let global = matches!(name, "open_boxes" | "spins" | "forge");
        let state = match own_stream {
            Some(r) => Some((r.python_state(), true)),
            None if global => Some((self.random.python_state(), false)),
            None => None,
        };
        let request = self.request(g, name, args, &today, &monday, state.as_ref().map(|s| s.0.clone())).ok_or("request")?;
        let reply = request.run().ok_or_else(|| format!("afk-core declined {name}"))?;
        let (new, message, random, at, battles) = reply.into_parts();
        if let (Some((words, pos)), Some((_, own))) = (random, state) {
            let r = Random::from_python(&words, pos).ok_or("random")?;
            if !own {
                self.random = r;
            }
        }
        let mut new = new;
        keep_hidden(g, &mut new);
        self.unlock_pack_heroes(&mut new);
        *g = new;
        Ok(Outcome { message, battles, at })
    }

    pub fn action(&mut self, clock: &dyn Clock, g: &mut Map<String, Value>, name: &str, args: &[Value]) -> Result<Outcome, String> {
        self.action_with(clock, g, name, args, None)
    }

    /// engine.new: the stamp, then the seed, as Python draws them.
    pub fn new_game(&mut self, clock: &dyn Clock) -> Result<Map<String, Value>, String> {
        let stamp = clock.now();
        let seed = self.random.below(1 << 32);
        let mut g = Map::new();
        self.action(clock, &mut g, "new_game", &[json!(seed), json!(stamp), json!(self.steps())])?;
        Ok(g)
    }

    pub fn migrate(&mut self, clock: &dyn Clock, g: &mut Map<String, Value>) -> Result<(), String> {
        let steps = self.steps();
        self.action(clock, g, "migrate", &[json!(steps)]).map(|_| ())
    }

    /// engine.advance(g, seconds), whole.
    pub fn advance(&mut self, clock: &dyn Clock, g: &mut Map<String, Value>, seconds: f64) -> Result<(), String> {
        let (today, _) = clock.date(clock.now()).ok_or("calendar")?;
        let mut state = Map::new();
        // Auto sets resolve saved equipment IDs against the bag. Otherwise
        // advance only appends boss prizes, so keep the old items in place.
        let append_only = !crate::party::truthy(g.get("auto_sets")) && g.get("bag").is_some_and(Value::is_array);
        for (k, v) in g.iter() {
            if append_only && k == "bag" {
                state.insert(k.clone(), Value::Array(Vec::new()));
            } else if !k.starts_with('_') {
                state.insert(k.clone(), v.clone());
            }
        }
        let mut request = json!({
            "state": {}, "seconds": seconds, "names": self.tables["names"], "data": self.tables["data"],
            "overrides": null, "stamp_day": today, "compensated": true,
        });
        request["state"] = Value::Object(state);
        let full: Full = serde_json::from_value(request).map_err(|e| e.to_string())?;
        let done = full.run().ok_or("afk-core could not advance this save")?;
        // the state as advance left it: fields it dropped (next_stage) stay dropped
        let mut new = done.into_state();
        if append_only {
            let prizes = new.get_mut("bag").and_then(Value::as_array_mut).ok_or("missing bag")?;
            let bag = g.get_mut("bag").and_then(Value::as_array_mut).ok_or("missing bag")?;
            bag.append(prizes);
            std::mem::swap(bag, prizes);
        }
        keep_hidden(g, &mut new);
        self.unlock_pack_heroes(&mut new);
        *g = new;
        Ok(())
    }

    /// engine.offline_limit
    pub fn offline_limit(g: &Map<String, Value>) -> f64 {
        let r = g.get("runes").and_then(|r| r.get(3)).and_then(Value::as_i64).unwrap_or(0);
        3600. * (12 + r) as f64
    }

    /// engine.sync(g, now)
    pub fn sync(&mut self, clock: &dyn Clock, g: &mut Map<String, Value>, now: f64) -> Result<(), String> {
        let stamp = g.get("stamp").and_then(Value::as_f64).ok_or("stamp")?;
        let dt = (now - stamp).max(0.);
        self.advance(clock, g, dt.min(Self::offline_limit(g)))?;
        if now > stamp {
            g.insert("stamp".into(), json!(now));
        }
        Ok(())
    }

    /// engine.load: the save migrated, or a new game.
    pub fn load(&mut self, clock: &dyn Clock, home: &Path) -> Result<Map<String, Value>, String> {
        let path = home.join("party.json");
        if !path.exists() {
            return self.new_game(clock);
        }
        let steps = self.steps();
        let (today, monday) = clock.date(clock.now()).ok_or("calendar")?;
        let migrate = |g: Map<String, Value>| -> Option<Map<String, Value>> {
            let r = self.request(&g, "migrate", &[json!(steps)], &today, &monday, None)?;
            r.run().map(|reply| reply.into_state())
        };
        match store::load(home, migrate, false) {
            Some(store::Loaded::Game(g, _)) => Ok(g),
            Some(store::Loaded::Missing) => self.new_game(clock),
            None => Err("Save hỏng hoặc khác phiên bản".into()),
        }
    }

    pub fn save(home: &Path, g: &Map<String, Value>) -> Result<(), String> {
        store::save(home, g)
    }
}

impl Default for Host {
    fn default() -> Self {
        Self::new()
    }
}

/// Put g's own "_" fields (the wave clock, the away note) back into the save an
/// action returned, each after the field it followed, as Python's dict keeps them.
pub(crate) fn keep_hidden(old: &Map<String, Value>, new: &mut Map<String, Value>) {
    // each hidden field goes after the last plain field before it ("" = the front)
    let mut place: Vec<(String, String, Value)> = vec![];
    let mut after = String::new();
    for (k, v) in old {
        if !k.starts_with('_') {
            after = k.clone();
        } else {
            // a field the engine set again keeps its place, with the new value
            let v = new.shift_remove(k).unwrap_or_else(|| v.clone());
            let anchor = if after.is_empty() || new.contains_key(&after) { after.clone() } else { String::new() };
            place.push((anchor, k.clone(), v));
        }
    }
    if place.is_empty() {
        return;
    }
    let mut out = Map::new();
    let put = |out: &mut Map<String, Value>, anchor: &str| {
        for (a, k, v) in &place {
            if a == anchor {
                out.insert(k.clone(), v.clone());
            }
        }
    };
    put(&mut out, "");
    for (k, v) in std::mem::take(new) {
        out.insert(k.clone(), v);
        put(&mut out, &k);
    }
    *new = out;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed(f64);
    impl Clock for Fixed {
        fn now(&self) -> f64 {
            self.0
        }
    }

    #[test]
    fn plays_without_python() {
        let clock = Fixed(1_800_000_000.);
        let mut host = Host::seeded(1);
        let mut g = host.new_game(&clock).unwrap();
        assert_eq!(g["version"], json!(8));
        host.sync(&clock, &mut g, 1_800_003_600.).unwrap();
        assert!(g["kills"].as_i64().unwrap() > 0);
        let out = host.action(&clock, &mut g, "claim", &[]).unwrap();
        assert!(out.message.is_string());
        let (label, featured, _) = host.week("2026-12-19").unwrap();
        assert_eq!(label, "Tuần 51");
        assert_eq!(featured.len(), 3);
    }
}
