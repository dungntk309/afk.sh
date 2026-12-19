//! The save schema: engine.new and engine.migrate with every upgrade_* step,
//! talents/ascend/runes/onboard.normalise and kits.state.
//!
//! Keys are inserted in the order the Python dicts get them, so the JSON the
//! host writes is byte for byte the same. Anything the reference would read in
//! a way this file does not follow (a float version, a short level list that
//! makes Python raise, an item with a float where Python formats an int) is an
//! error, and the host runs the reference.
use super::{need, party, Game, Step};
use crate::random::Random;
use serde_json::{json, Map, Value};

const VERSION: i64 = 8;
const START: [i64; 2] = [0, 1];
const PETS: usize = 9;
const EMPTY: i64 = -1;
/// ascend.REBIRTHS
const REBIRTHS: i64 = 4;
/// forge.GEMS through runes.GEM_RUNE: retired gems become grade 3 runes
const GEMS: [(&str, &str, f64); 3] = [("Ruby", "force", 6.0), ("Onyx", "guard", 4.0), ("Opal", "crit", 5.0)];

pub(super) fn int(v: &Value) -> Step<i64> {
    need(v.as_i64(), "number")
}
pub(super) fn zeros(n: usize) -> Value {
    Value::Array(vec![0.into(); n])
}
pub(super) fn fill(n: usize, v: Value) -> Value {
    Value::Array(vec![v; n])
}
pub(super) fn put(m: &mut Map<String, Value>, k: &str, v: Value) {
    m.insert(k.into(), v);
}
/// dict.update: existing keys keep their place, new ones go last.
pub(super) fn update(g: &mut Map<String, Value>, from: Map<String, Value>) {
    for (k, v) in from {
        g.insert(k, v);
    }
}
/// dict.setdefault
pub(super) fn setdefault(g: &mut Map<String, Value>, k: &str, v: Value) {
    if !g.contains_key(k) {
        g.insert(k.into(), v);
    }
}
/// dict.pop(k, None), keeping the order of the rest
pub(super) fn pop(g: &mut Map<String, Value>, k: &str) -> Option<Value> {
    g.shift_remove(k)
}
/// list.extend([v] * (n - len(list)))
pub(super) fn extend(list: &mut Value, n: usize, v: Value) -> Step<()> {
    let list = need(list.as_array_mut(), "list")?;
    while list.len() < n {
        list.push(v.clone());
    }
    Ok(())
}

pub(super) fn tally() -> Value {
    json!({"kills": 0, "bosses": 0, "chests": 0, "forges": 0})
}
pub(super) fn kit_blank() -> Value {
    json!({"lv": {}, "act": [], "pas": [], "mods": {}})
}

pub(super) struct Schema {
    heroes: Vec<String>,
    slots: usize,
    /// len(onboard.STEPS)
    steps: i64,
}

impl Schema {
    pub(super) fn n(&self) -> usize {
        self.heroes.len()
    }
    /// engine.extras
    pub(super) fn extras(&self) -> Map<String, Value> {
        let n = self.n();
        let mut m = Map::new();
        put(&mut m, "skills", fill(n, json!([0, 0])));
        put(&mut m, "pets", zeros(PETS));
        put(&mut m, "pet", (-1).into());
        put(&mut m, "mission", Value::Null);
        put(&mut m, "book", json!([]));
        put(&mut m, "tower", 0.into());
        put(&mut m, "daily", "".into());
        put(&mut m, "souls", 0.into());
        put(&mut m, "record", 0.into());
        put(&mut m, "cycles", 0.into());
        m
    }
    /// engine.additions
    pub(super) fn additions(&self) -> Map<String, Value> {
        let n = self.n();
        let mut m = Map::new();
        put(&mut m, "paths", zeros(n));
        put(&mut m, "presets", fill(4, Value::Null));
        put(&mut m, "auto_sets", false.into());
        for k in ["difficulty", "unlocked", "depth"] {
            put(&mut m, k, 0.into());
        }
        put(&mut m, "filter", 3.into());
        put(&mut m, "records", json!({}));
        put(&mut m, "analytics", json!([]));
        put(&mut m, "minutes", json!(0.0));
        put(&mut m, "codex", json!({}));
        put(&mut m, "weekly", "".into());
        put(&mut m, "dungeon", Value::Null);
        put(&mut m, "achievements", json!([]));
        put(&mut m, "title", "".into());
        put(&mut m, "vault", "".into());
        put(&mut m, "rush", 0.into());
        put(&mut m, "mirror", "".into());
        put(&mut m, "hardcore", false.into());
        put(&mut m, "fallen", false.into());
        put(&mut m, "party_mode", "manual".into());
        put(&mut m, "modheroes", json!(self.heroes));
        m
    }
    /// talents.defaults
    pub(super) fn talents(&self) -> Map<String, Value> {
        let n = self.n();
        let mut m = Map::new();
        put(&mut m, "breaks", zeros(n));
        put(&mut m, "books", 0.into());
        put(&mut m, "mastery", zeros(n));
        put(&mut m, "album", json!([]));
        put(&mut m, "sp_bonus", zeros(n));
        put(&mut m, "prisms", 0.into());
        put(&mut m, "kit_auto", true.into());
        m
    }
    /// engine.v6
    pub(super) fn v6(&self) -> Map<String, Value> {
        let n = self.n();
        let mut m = Map::new();
        put(&mut m, "orders", json!({}));
        put(&mut m, "legacy", json!([0, 0, 0]));
        put(&mut m, "guides", json!([]));
        put(&mut m, "history", json!([]));
        put(&mut m, "ruin_runs", 0.into());
        put(&mut m, "owned", json!(START));
        put(&mut m, "quest", json!({"step": 0, "base": tally()}));
        put(&mut m, "tally", tally());
        for k in ["coins", "pity", "spins"] {
            put(&mut m, k, 0.into());
        }
        put(&mut m, "skins", json!([]));
        put(&mut m, "skin", fill(n, Value::Null));
        put(&mut m, "appearance", json!({}));
        put(&mut m, "titles", json!([]));
        put(&mut m, "keys", json!({}));
        put(&mut m, "pin", Value::Null);
        put(&mut m, "stones", json!([0, 0, 0, 0]));
        update(&mut m, self.talents());
        put(&mut m, "kit", fill(n, kit_blank()));
        put(&mut m, "stars", zeros(n));
        put(&mut m, "shards", zeros(n));
        put(&mut m, "claimed", json!([]));
        put(&mut m, "frame", "".into());
        m
    }
    /// ascend.defaults
    pub(super) fn ascend(&self) -> Map<String, Value> {
        let n = self.n();
        let mut m = Map::new();
        put(&mut m, "reborn", zeros(n));
        put(&mut m, "held", zeros(n));
        put(&mut m, "xp_tenths", 0.into());
        put(&mut m, "seals", json!({}));
        put(&mut m, "marks", json!([0, 0, 0, 0]));
        put(&mut m, "soul_gems", json!({}));
        put(&mut m, "omni", 0.into());
        put(&mut m, "auto_omni", true.into());
        put(&mut m, "omni_day", json!(["", 0]));
        put(&mut m, "mark_pick", Value::Null);
        put(&mut m, "apex", "".into());
        m
    }
    /// runes.defaults
    pub(super) fn runes() -> Map<String, Value> {
        let mut m = Map::new();
        put(&mut m, "rune_bag", json!([]));
        put(&mut m, "dungeon_best", json!([0, 0]));
        put(&mut m, "tickets", json!(["", 0]));
        put(&mut m, "dungeon_tab", 0.into());
        m
    }
}

pub(super) fn schema(heroes: &[String], slots: usize, steps: Option<&Value>) -> Step<Schema> {
    let steps = need(steps.and_then(Value::as_i64), "args")?;
    if slots == 0 || heroes.len() < 2 {
        return Err("schema");
    }
    Ok(Schema { heroes: heroes.to_vec(), slots, steps })
}

/// Every item worn or in the bag, in engine order: gear rows, then the bag.
pub(super) fn items(g: &Map<String, Value>) -> Step<Vec<(usize, usize, bool)>> {
    let mut out = vec![];
    for (h, row) in need(g.get("gear").and_then(Value::as_array), "gear")?.iter().enumerate() {
        for (s, i) in need(row.as_array(), "gear")?.iter().enumerate() {
            if party::truthy(Some(i)) {
                out.push((h, s, false));
            }
        }
    }
    for (n, i) in need(g.get("bag").and_then(Value::as_array), "bag")?.iter().enumerate() {
        if !party::truthy(Some(i)) {
            return Err("bag"); // Python would keep a falsy bag entry in later loops
        }
        out.push((n, 0, true));
    }
    Ok(out)
}
pub(super) fn item_at(g: &mut Map<String, Value>, at: (usize, usize, bool)) -> Step<&mut Value> {
    let (a, b, bag) = at;
    if bag {
        need(g.get_mut("bag").and_then(Value::as_array_mut).and_then(|l| l.get_mut(a)), "bag")
    } else {
        need(
            g.get_mut("gear").and_then(Value::as_array_mut).and_then(|l| l.get_mut(a)).and_then(Value::as_array_mut).and_then(|r| r.get_mut(b)),
            "gear",
        )
    }
}

impl Game<'_> {
    pub(super) fn version(&self) -> Step<i64> {
        match self.g.get("version") {
            Some(Value::Number(n)) => need(n.as_i64(), "version"),
            _ => Err("version"),
        }
    }

    /// engine.new, with the stamp and seed the host drew.
    pub(super) fn new_game(&mut self, s: &Schema, seed: i64, stamp: &Value) -> Step<String> {
        if !self.g.is_empty() || !stamp.as_f64().is_some_and(f64::is_finite) {
            return Err("args");
        }
        let n = s.n();
        let mut g = s.extras();
        update(&mut g, s.additions());
        update(&mut g, s.v6());
        put(&mut g, "version", VERSION.into());
        put(&mut g, "personal", zeros(n));
        put(&mut g, "peak", fill(n, 1.into()));
        put(&mut g, "stamp", stamp.clone());
        put(&mut g, "gold", 160.into());
        put(&mut g, "xp", 90.into());
        put(&mut g, "dust", 0.into());
        put(&mut g, "level", fill(n, 1.into()));
        put(&mut g, "team", json!([0, 1, EMPTY]));
        put(&mut g, "gear", fill(n, fill(s.slots, Value::Null)));
        put(&mut g, "bag", json!([]));
        put(&mut g, "chests", json!({"1:0": 4, "1:1": 1}));
        put(&mut g, "pending", json!({"gold": 0, "xp": 0, "kills": 0, "chests": {}, "seconds": 0, "coins": 0}));
        put(&mut g, "runes", zeros(5));
        put(&mut g, "frontier", 1.into());
        put(&mut g, "stage", 1.into());
        put(&mut g, "boss", false.into());
        put(&mut g, "auto", true.into());
        put(&mut g, "priority", 0.into());
        put(&mut g, "waves", 0.into());
        put(&mut g, "elapsed", json!(0.0));
        put(&mut g, "kills", 0.into());
        put(&mut g, "best", 0.into());
        put(&mut g, "compact", false.into());
        put(&mut g, "recycle", true.into());
        put(&mut g, "gate", false.into());
        put(&mut g, "log", json!(["Quà đầu game • 5 rương trong kho [I]"]));
        put(&mut g, "seed", seed.into());
        put(&mut g, "count", 0.into());
        pop(&mut g, "skills");
        pop(&mut g, "paths");
        self.g = g;
        self.normalise_ascend()?;
        self.normalise_runes()?;
        self.normalise_onboard(s, true)?;
        for h in START {
            self.learn(h as usize, "a0")?; // the starting point goes to the first active
        }
        Ok(String::new())
    }

    /// talents.normalise
    pub(super) fn normalise_talents(&mut self, s: &Schema) -> Step<()> {
        for (k, v) in s.talents() {
            setdefault(&mut self.g, &k, v);
        }
        for k in ["breaks", "mastery", "sp_bonus"] {
            extend(need(self.g.get_mut(k), "list")?, s.n(), 0.into())?;
        }
        Ok(())
    }

    /// ascend.normalise
    pub(super) fn normalise_ascend(&mut self) -> Step<()> {
        let n = self.data.names.len();
        let first = !self.g.contains_key("reborn");
        let s = Schema { heroes: self.data.names.clone(), slots: 0, steps: 0 };
        for (k, v) in s.ascend() {
            setdefault(&mut self.g, &k, v);
        }
        for k in ["reborn", "held"] {
            extend(need(self.g.get_mut(k), "list")?, n, 0.into())?;
        }
        if first {
            for h in 0..n {
                let level = int(need(self.g.get("level").and_then(Value::as_array).and_then(|l| l.get(h)), "level")?)?;
                let reborn = REBIRTHS.min(0.max((level - 1).div_euclid(100) - 1));
                self.set_at("reborn", h, reborn)?;
                self.set_at("breaks", h, 0.max((level - 1).div_euclid(10)))?;
            }
        }
        Ok(())
    }

    /// runes.normalise
    pub(super) fn normalise_runes(&mut self) -> Step<()> {
        for (k, v) in Schema::runes() {
            setdefault(&mut self.g, &k, v);
        }
        if !self.g.get("gear").is_some_and(Value::is_array) || !self.g.get("bag").is_some_and(Value::is_array) {
            return Err("gear"); // Python reads them with .get(..., [])
        }
        for at in items(&self.g)? {
            let item = item_at(&mut self.g, at)?;
            let Some(list) = item.as_array_mut() else { return Err("item") };
            if list.len() <= 7 {
                continue; // forge.meta gives a fresh {} that nothing keeps
            }
            let Some(meta) = list[7].as_object_mut() else { return Err("meta") };
            let gems = match meta.get("gems") {
                None | Some(Value::Null) => vec![],
                Some(Value::Array(a)) => a.clone(),
                Some(_) => return Err("gems"),
            };
            if !gems.is_empty() {
                meta.insert("gems".into(), json!([]));
            }
            for gem in gems {
                let Some(gem) = gem.as_str() else { return Err("gems") };
                if let Some(&(_, kind, main)) = GEMS.iter().find(|(name, ..)| *name == gem) {
                    let rune = json!({"kind": kind, "grade": 3, "level": 0, "subs": {}, "main": main});
                    need(self.g.get_mut("rune_bag").and_then(Value::as_array_mut), "rune_bag")?.push(rune);
                }
            }
        }
        Ok(())
    }

    /// onboard.normalise
    pub(super) fn normalise_onboard(&mut self, s: &Schema, new: bool) -> Step<()> {
        if !self.g.contains_key("tutorial") {
            let fresh = new || {
                let record = need(self.g.get("record").and_then(Value::as_i64), "record")?;
                let chests = need(self.g.get("tally").and_then(|t| t.get("chests")), "tally")?;
                record < 3 && !party::truthy(Some(chests))
            };
            self.set("tutorial", if fresh { 0 } else { s.steps });
        }
        setdefault(&mut self.g, "fresh", json!([]));
        Ok(())
    }

    /// engine.discover over every item, worn first
    pub(super) fn discover_all(&mut self) -> Step<()> {
        let mut found = vec![];
        for at in items(&self.g)? {
            found.push(item_at(&mut self.g, at)?.clone());
        }
        self.discover(&found)
    }

    /// loot.top_up
    pub(super) fn top_up(&mut self, at: (usize, usize, bool)) -> Step<()> {
        let tables = &self.data.tables;
        let item = need(item_at(&mut self.g, at)?.as_array_mut(), "item")?;
        if item.len() < 7 {
            return Ok(());
        }
        let head: Vec<i64> = item[..5].iter().map(|v| match v {
            Value::Number(n) if n.is_i64() => Ok(n.as_i64().unwrap_or(0)),
            _ => Err("item"),
        }).collect::<Step<_>>()?;
        let (slot, r) = (head[1], head[2]);
        let want = *need(usize::try_from(r).ok().and_then(|r| tables.lines.get(r)), "lines")?;
        let seed = format!("topup/[{}]", head.iter().map(i64::to_string).collect::<Vec<_>>().join(", "));
        let lines = need(item[5].as_object_mut(), "lines")?;
        if lines.len() as i64 >= want {
            return Ok(());
        }
        let mut rng = Random::text(&seed);
        while (lines.len() as i64) < want {
            let before = lines.len();
            tables.add_line(lines, slot, r, &mut rng)?;
            if lines.len() == before {
                return Err("lines"); // Python would loop forever
            }
        }
        Ok(())
    }

    /// engine.upgrade_v1
    pub(super) fn upgrade_v1(&mut self) -> Step<()> {
        let seed = need(self.g.get("seed").and_then(Value::as_u64), "seed")?;
        let mut rng = Random::new(seed);
        let rows = need(self.g.get("gear").and_then(Value::as_array), "gear")?.len();
        for row in 0..=rows {
            let len = if row < rows {
                need(self.g["gear"][row].as_array(), "gear")?.len()
            } else {
                need(self.g.get("bag").and_then(Value::as_array), "bag")?.len()
            };
            for k in 0..len {
                let tables = &self.data.tables;
                let item = if row < rows { &mut self.g["gear"][row][k] } else { &mut self.g["bag"][k] };
                if !party::truthy(Some(item)) {
                    continue;
                }
                let list = need(item.as_array_mut(), "item")?;
                if list.len() > 5 {
                    continue;
                }
                if list.len() != 5 {
                    return Err("item");
                }
                let slot = need(list[1].as_i64(), "item")?;
                let r = need(list[2].as_i64(), "item")?;
                let (lines, passive) = tables.enrich(slot, r, &mut rng)?;
                list.push(Value::Object(lines));
                list.push(passive.into());
            }
        }
        self.set("version", 2);
        self.set("elapsed", json!(0.0));
        self.set("gate", false);
        self.set("waves", 0);
        self.log("Đã thêm dòng phụ • trận dở bắt đầu lại")
    }

    /// engine.upgrade_old
    pub(super) fn upgrade_old(&mut self, s: &Schema) -> Step<()> {
        if self.version()? == 1 {
            self.upgrade_v1()?;
        }
        if self.version()? != 2 {
            return Ok(());
        }
        update(&mut self.g, s.extras());
        let best = need(self.g.get("best").cloned(), "best")?;
        self.set("record", best);
        let gear = need(self.g.get_mut("gear").and_then(Value::as_array_mut), "gear")?;
        while gear.len() < s.n() {
            gear.push(fill(3, Value::Null));
        }
        extend(need(self.g.get_mut("level"), "level")?, s.n(), 1.into())?;
        let mut rows: Vec<Vec<Value>> = vec![];
        for row in need(self.g.get("gear").and_then(Value::as_array), "gear")? {
            rows.push(need(row.as_array(), "gear")?.clone());
        }
        rows.push(need(self.g.get("bag").and_then(Value::as_array), "bag")?.clone());
        for row in rows {
            let row: Vec<Value> = row.into_iter().filter(|i| party::truthy(Some(i))).collect();
            self.discover(&row)?;
        }
        self.set("version", 3);
        Ok(())
    }

    /// engine.upgrade_v7
    pub(super) fn upgrade_v7(&mut self, s: &Schema) -> Step<()> {
        let old = self.g.get("skill_lv").cloned().unwrap_or_else(|| json!([]));
        let old = need(old.as_array(), "skill_lv")?;
        let owned = self.ints("owned")?;
        let mut kit = vec![];
        for h in 0..s.n() {
            let mut st = kit_blank();
            if owned.contains(&(h as i64)) {
                let first = match old.get(h) {
                    Some(row) => int(need(row.get(0), "skill_lv")?)?,
                    None => 1,
                };
                st["lv"]["a0"] = 1.max(first).into();
                need(st["act"].as_array_mut(), "kit")?.push("a0".into());
            }
            kit.push(st);
        }
        self.set("kit", kit);
        for k in ["talents", "skill_lv", "skills", "paths"] {
            pop(&mut self.g, k);
        }
        if let Some(presets) = self.g.get_mut("presets").and_then(Value::as_array_mut) {
            for p in presets.iter_mut() {
                if party::truthy(Some(p)) {
                    let p = need(p.as_object_mut(), "preset")?;
                    pop(p, "skills");
                    pop(p, "paths");
                }
            }
        } else {
            return Err("presets");
        }
        self.set("snapshot", Value::Null);
        self.set("elapsed", json!(0.0));
        self.set("version", VERSION);
        for h in owned {
            self.auto(need(usize::try_from(h).ok().filter(|&h| h < s.n()), "owned")?)?;
        }
        Ok(())
    }

    /// engine.migrate
    pub(super) fn migrate(&mut self, s: &Schema) -> Step<String> {
        // Gold and EXP no longer wait for C; move anything still pending into the wallet.
        let pend = match self.g.get("pending") {
            None | Some(Value::Null) => None,
            Some(Value::Object(m)) => Some(m.clone()),
            Some(_) => return Err("pending"),
        };
        let pend = pend.unwrap_or_default();
        let part = |k: &str| -> Step<i64> { pend.get(k).map_or(Ok(0), int) };
        let wallet = |g: &Map<String, Value>, k: &str| -> Step<i64> { g.get(k).map_or(Ok(0), int) };
        let gold = need(wallet(&self.g, "gold")?.checked_add(part("gold")?), "overflow")?;
        let xp = need(wallet(&self.g, "xp")?.checked_add(part("xp")?), "overflow")?;
        self.set("gold", gold);
        self.set("xp", xp);
        if !pend.is_empty() {
            let p = need(self.g.get_mut("pending").and_then(Value::as_object_mut), "pending")?;
            p.insert("gold".into(), 0.into());
            p.insert("xp".into(), 0.into());
        }
        let v = self.version()?;
        if v == 1 || v == 2 {
            self.upgrade_old(s)?;
        }
        if self.version()? == 3 {
            update(&mut self.g, s.additions());
            if party::truthy(self.g.get("snapshot")) {
                self.set("snapshot", Value::Null);
                self.set("elapsed", json!(0.0));
            }
            self.set("version", 4);
            if self.g.get("best").and_then(Value::as_i64) == Some(100) {
                self.set("unlocked", 1);
            } else if !self.g.get("best").is_some_and(Value::is_i64) {
                return Err("best");
            }
        }
        if self.version()? == 4 {
            self.set("personal", zeros(s.n()));
            let mut peak = self.ints("level")?;
            let mut sources = vec![self.g.clone()];
            for p in need(self.g.get("presets").and_then(Value::as_array), "presets")? {
                if party::truthy(Some(p)) {
                    sources.push(need(p.as_object(), "preset")?.clone());
                }
            }
            for preset in sources {
                for (h, path) in need(preset.get("paths").and_then(Value::as_array), "paths")?.iter().enumerate() {
                    let path = int(path)?;
                    if path != 0 {
                        let slot = need(peak.get_mut(h), "peak")?;
                        *slot = (*slot).max(need(path.checked_mul(3), "overflow")?);
                    }
                }
            }
            self.set("peak", peak);
            self.set("version", 5);
        }
        if self.version()? == 5 {
            let mod_heroes: Vec<String> = need(self.g.get("modheroes").and_then(|v| serde_json::from_value(v.clone()).ok()), "modheroes")?;
            if mod_heroes.len() <= s.n() && s.heroes[..mod_heroes.len()] == mod_heroes[..] {
                self.set("modheroes", json!(s.heroes));
            }
            update(&mut self.g, s.v6());
            // Heroes beyond Bram and Iris are earned again through quests.
            let keep = |h: i64| if START.contains(&h) { h } else { EMPTY };
            let mut team: Vec<i64> = self.ints("team")?.into_iter().map(keep).collect();
            for h in START {
                if !team.contains(&h) {
                    let at = need(team.iter().position(|&x| x == EMPTY), "team")?;
                    team[at] = h;
                }
            }
            self.set("team", team);
            for p in need(self.g.get_mut("presets").and_then(Value::as_array_mut), "presets")?.iter_mut() {
                if party::truthy(Some(p)) {
                    let t: Vec<i64> = need(p.get("team").and_then(|t| serde_json::from_value(t.clone()).ok()), "preset")?;
                    p["team"] = json!(t.into_iter().map(keep).collect::<Vec<_>>());
                }
            }
            let mission = self.g.get("mission").cloned().unwrap_or(Value::Null);
            if party::truthy(Some(&mission)) {
                let h = int(need(mission.get(0), "mission")?)?;
                if !START.contains(&h) {
                    self.set("mission", Value::Null);
                }
            }
            self.set("snapshot", Value::Null);
            self.set("elapsed", json!(0.0));
            let p = need(self.g.get_mut("pending").and_then(Value::as_object_mut), "pending")?;
            setdefault(p, "coins", 0.into());
            self.set("version", 6);
        }
        for (k, v) in s.v6() {
            setdefault(&mut self.g, &k, v);
        }
        if self.version()? == 6 {
            // Ten equipment slots, rolled main stats, more affix lines, wheel pets.
            for row in need(self.g.get_mut("gear").and_then(Value::as_array_mut), "gear")?.iter_mut() {
                extend(row, s.slots, Value::Null)?;
            }
            for p in need(self.g.get_mut("presets").and_then(Value::as_array_mut), "presets")?.iter_mut() {
                if party::truthy(Some(p)) {
                    if let Some(rows) = need(p.as_object_mut(), "preset")?.get_mut("gear") {
                        for row in need(rows.as_array_mut(), "preset")?.iter_mut() {
                            extend(row, s.slots, Value::Null)?;
                        }
                    }
                }
            }
            for at in items(&self.g)? {
                self.top_up(at)?;
            }
            extend(need(self.g.get_mut("pets"), "pets")?, PETS, 0.into())?;
            self.set("version", 7);
        }
        for row in need(self.g.get_mut("gear").and_then(Value::as_array_mut), "gear")?.iter_mut() {
            extend(row, s.slots, Value::Null)?;
        }
        extend(need(self.g.get_mut("pets"), "pets")?, PETS, 0.into())?;
        self.normalise_talents(s)?;
        self.normalise_ascend()?;
        self.normalise_runes()?;
        self.normalise_onboard(s, false)?;
        // Older saves may be missing rarities earned by ascending gear.
        self.discover_all()?;
        setdefault(&mut self.g, "keys", json!({}));
        setdefault(&mut self.g, "pin", Value::Null);
        setdefault(&mut self.g, "stones", json!([0, 0, 0, 0]));
        if self.version()? == 7 {
            self.upgrade_v7(s)?;
        }
        if self.version()? != VERSION {
            return Err("version"); // Python raises "Unsupported save version"
        }
        if self.g.get("modheroes") != Some(&json!(s.heroes)) {
            return Err("modheroes"); // Python raises "Use the original mod and save profile"
        }
        while need(self.g.get("level").and_then(Value::as_array), "level")?.len() < s.n() {
            need(self.g.get_mut("level").and_then(Value::as_array_mut), "level")?.push(1.into());
            need(self.g.get_mut("gear").and_then(Value::as_array_mut), "gear")?.push(fill(s.slots, Value::Null));
        }
        for (k, v) in [("personal", json!(0)), ("peak", json!(1)), ("skin", Value::Null), ("stars", json!(0)), ("shards", json!(0))] {
            extend(need(self.g.get_mut(k), "list")?, s.n(), v)?;
        }
        setdefault(&mut self.g, "appearance", json!({}));
        // kits.state(g, 0) pads the per-hero skill list
        setdefault(&mut self.g, "kit", json!([]));
        extend(need(self.g.get_mut("kit"), "kit")?, s.n(), kit_blank())?;
        Ok(String::new())
    }
}
