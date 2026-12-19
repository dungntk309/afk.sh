//! The web adapter (mobile/src/bridge.py) on afk-core: one request from the
//! browser worker in, the new save and everything the page draws out.
//!
//! `run` is bridge.run: sync the save to the clock, run the command (claim,
//! open, forge, upgrade, boss, team swap, skills, activities, practice), then
//! build the view: the running fight, heroes, the activity panel, the bag or
//! item page, and the replays of the fights the command started. `candidate`
//! and `restore` are the bridge's cloud helpers.
//!
//! The browser has no Python: mobile/src/worker.js calls this through
//! WebAssembly (mobile/src/core.js). tests/test_native_mobile.py compares it
//! with the Python bridge.
use crate::actions::pages::{ljust, Pages};
use crate::actions::{Game, Step};
use crate::host::{Clock, Host, Outcome};
use crate::party;
use crate::random::Random;
use crate::store;
use crate::view::Views;
use serde::Deserialize;
use serde_json::{json, Map, Value};

fn need<T>(v: Option<T>, why: &'static str) -> Result<T, String> {
    v.ok_or_else(|| why.to_string())
}
fn step<T>(v: Step<T>) -> Result<T, String> {
    v.map_err(str::to_string)
}
fn num(v: &Value) -> Result<i64, String> {
    need(v.as_i64(), "number")
}

struct Fixed(f64);
impl Clock for Fixed {
    fn now(&self) -> f64 {
        self.0
    }
}

#[derive(Deserialize)]
pub struct Input {
    #[serde(default, rename = "do")]
    action: Option<String>,
    #[serde(default)]
    save: String,
    #[serde(default)]
    request: Value,
    #[serde(default)]
    now: f64,
    /// random.getstate() of the global stream: words and position
    #[serde(default)]
    random: Option<(Vec<u32>, usize)>,
    /// seeds for each random.Random() the command makes (else from the OS)
    #[serde(default)]
    fresh: Vec<u64>,
    /// entropy (hex) for random.seed() when no stream is given: the browser's
    /// crypto.getRandomValues, since wasm has no OS source
    #[serde(default)]
    seed: Option<String>,
    #[serde(default)]
    payload: String,
    #[serde(default)]
    rev: Value,
    #[serde(default)]
    op: String,
}

impl Input {
    pub fn run(self) -> Option<Value> {
        match self.action.as_deref() {
            Some("sync_policy") => crate::mobile_sync::decide(&self.request),
            Some("candidate") => {
                let (head, history, previous) = store::unpack(&self.payload).ok()?;
                let game = crate::pyjson::loads_object(&self.save)?;
                let (payload, _, _) = store::prepare_write(&game, Some(&head), &self.rev, history.as_array()?, &previous, self.op)?;
                Some(json!({"out": payload}))
            }
            Some("restore") => {
                let (mut game, _, op) = store::unpack(&self.payload).ok()?;
                // engine.encounter and engine.team_cp build the units: worn items get rune lists
                let views = Views::new(Host::with_random(Random::new(0)).tables).ok()?;
                party::keep_rune_lists(true);
                let built = views.encounter_team(&game).and_then(|_| views.team_cp(&game));
                party::settle_rune_lists(&mut game);
                party::keep_rune_lists(false);
                built.ok()?;
                let inner = crate::pyjson::dumps_ascii(&Value::Object(game))?;
                Some(json!({"out": crate::pyjson::dumps_ascii(&json!([inner, op]))?}))
            }
            None | Some("run") => {
                let mut m = Mobile::new(self.random, self.seed.as_deref(), self.fresh, self.now);
                Some(match m.run(&self.save, &self.request) {
                    Ok(out) => json!({"out": out, "random": m.host.random.python_state()}),
                    Err(e) => json!({"out": {"error": e}, "random": m.host.random.python_state()}),
                })
            }
            _ => None,
        }
    }
}

/// progress.rows(g, page, h) for the terminal CLI (`afk expedition`): the
/// title, the options and the notes of an activity page at time `now`.
pub fn page_rows(g: &mut Map<String, Value>, page: &str, h: i64, now: f64) -> Result<(String, Vec<String>, Vec<String>), String> {
    let m = Mobile::new(None, Some("rows"), vec![], now);
    m.with(g, |game, p| game.rows(p, page, h))
}

/// A read-only helper of the terminal screens by name (actions/term.rs).
pub fn term(g: &mut Map<String, Value>, name: &str, args: &[Value], now: f64) -> Result<Value, String> {
    let m = Mobile::new(None, Some("term"), vec![], now);
    m.with(g, |game, p| game.term(p, name, args))
}

/// Reuse decoded rules across terminal queries. Only the rules are cached:
/// each query gets its own state, cursor and current clock.
pub struct TermQueries {
    mobile: Mobile,
    rules: Option<(String, crate::actions::Request)>,
}

impl TermQueries {
    pub fn new(now: f64) -> Self {
        Self { mobile: Mobile::new(None, Some("term"), vec![], now), rules: None }
    }

    pub fn query(&mut self, state: Map<String, Value>, name: &str, args: &[Value], now: f64) -> Result<Value, String> {
        self.mobile.clock = Fixed(now);
        let p = self.mobile.pages()?;
        if self.rules.as_ref().is_none_or(|(day, _)| day != &p.today) {
            let rules = need(self.mobile.host.request(&Map::new(), "view", &[], &p.today, &p.monday, None), "request")?;
            self.rules = Some((p.today.clone(), rules));
        }
        let (_, rules) = self.rules.as_ref().unwrap();
        step(rules.game_with(state, |game| game.term(&p, name, args)).0)
    }
}

/// engine.rates(g, s) for the terminal status bar.
pub fn rates(g: &mut Map<String, Value>, s: i64, now: f64) -> Result<[f64; 3], String> {
    let m = Mobile::new(None, Some("rates"), vec![], now);
    m.with(g, |game, _| game.farm_rates(s))
}

/// statusbar.upgrades: bag items a team hero can wear that beat what it wears.
pub fn upgrades(g: &mut Map<String, Value>, now: f64) -> Result<usize, String> {
    let m = Mobile::new(None, Some("upgrades"), vec![], now);
    m.with(g, |game, _| {
        let team = game.save().get("team").cloned().unwrap_or(Value::Null);
        let bag = game.save().get("bag").and_then(Value::as_array).cloned().unwrap_or_default();
        let mut n = 0;
        for i in &bag {
            let hero = i.get(0).cloned().unwrap_or(Value::Null);
            if team.as_array().is_some_and(|t| t.contains(&hero)) && game.better_item(i)? {
                n += 1;
            }
        }
        Ok(n)
    })
}

const SPECIAL: [(&str, i64); 6] = [("fire", 10), ("ice", 11), ("bolt", 12), ("holy", 13), ("rune", 14), ("serpent", 15)];

/// One bridge call.
pub struct Mobile {
    pub host: Host,
    /// daily.LAST: the chest prizes of the last daily fight
    pub last: Vec<String>,
    fresh: Vec<u64>,
    clock: Fixed,
    tables: Value,
}

pub type Battles = Vec<(String, i64, bool, Value, Option<String>)>;

impl Mobile {
    pub fn new(random: Option<(Vec<u32>, usize)>, seed: Option<&str>, fresh: Vec<u64>, now: f64) -> Self {
        let given = random.and_then(|(words, pos)| Random::from_python(&words, pos));
        let host = match (given, seed) {
            (Some(r), _) => Host::with_random(r),
            (None, Some(s)) => Host::with_random(Random::text(s)),
            (None, None) => Host::new(),
        };
        let tables = host.tables.clone();
        Mobile { host, last: vec![], fresh, clock: Fixed(now), tables }
    }

    /// random.Random(): a seed the caller gave, else one from the main stream
    /// (Python takes the OS's; either way the stream is unpredictable).
    fn fresh_stream(&mut self) -> Random {
        if self.fresh.is_empty() {
            Random::new(self.host.random.below(1 << 32))
        } else {
            Random::new(self.fresh.remove(0))
        }
    }

    fn dates(&self) -> Result<(String, String), String> {
        need(self.clock.date(self.clock.0), "calendar")
    }

    fn pages(&self) -> Result<Pages<'_>, String> {
        let (today, monday) = self.dates()?;
        let week = need(self.host.week(&today), "week")?;
        Ok(Pages { t: &self.tables["pages"], today, monday, now: self.clock.0, week, cursor: std::cell::Cell::new(0) })
    }

    /// A view on g with the game's tables; g gets what the view writes.
    fn with<R>(&self, g: &mut Map<String, Value>, f: impl FnOnce(&mut Game, &Pages) -> Step<R>) -> Result<R, String> {
        let p = self.pages()?;
        let request = need(self.host.request(g, "view", &[], &p.today, &p.monday, None), "request")?;
        let (out, mut after) = request.game(|game| f(game, &p));
        crate::host::keep_hidden(g, &mut after);
        *g = after;
        step(out)
    }

    fn act(&mut self, g: &mut Map<String, Value>, name: &str, args: &[Value]) -> Result<Outcome, String> {
        let clock = Fixed(self.clock.0);
        self.host.action(&clock, g, name, args)
    }
    fn act_with(&mut self, g: &mut Map<String, Value>, name: &str, args: &[Value], rng: &mut Random) -> Result<Outcome, String> {
        let clock = Fixed(self.clock.0);
        self.host.action_with(&clock, g, name, args, Some(rng))
    }
    fn text(out: Outcome) -> Value {
        out.message
    }
    fn changed(&mut self, g: &mut Map<String, Value>) -> Result<(), String> {
        self.act(g, "changed", &[]).map(|_| ())
    }

    fn keep(battles: &mut Battles, out: &Outcome) -> Result<(), String> {
        for f in &out.battles {
            let result = match f.get("mirror") {
                Some(m) => {
                    let frames = need(m["frames"].as_array(), "mirror")?
                        .iter()
                        .map(|fr| {
                            let mut a = need(fr.as_array(), "mirror")?.clone();
                            while a.len() < 10 {
                                a.push(json!([]));
                            }
                            Ok(Value::Array(a))
                        })
                        .collect::<Result<Vec<_>, String>>()?;
                    json!({"frames": frames, "casts": {}, "duration": m["duration"], "win": m["win"], "team": f["team"],
                           "hp": m["hp"], "enemy": m["enemy"], "reason": m["reason"]})
                }
                None => {
                    let mut r = f["result"].clone();
                    r["team"] = f["team"].clone();
                    fix_duration(&mut r);
                    r
                }
            };
            battles.push((
                need(f["title"].as_str(), "fight")?.to_string(),
                num(&f["stage"])?,
                need(f["boss"].as_bool(), "fight")?,
                result,
                f.get("key").and_then(Value::as_str).map(String::from),
            ));
        }
        Ok(())
    }

    /// arena.fight(team, stage, boss, variant) for the view and practice.
    fn fight(&self, team: Vec<Value>, stage: i64, boss: bool, variant: i64) -> Result<Value, String> {
        let views = step(Views::new(self.tables.clone()))?;
        let mut snap = step(party::battle(&team, &views.data, stage, boss, &Value::Null))?;
        snap["variant"] = json!(variant);
        let battle: crate::Battle = serde_json::from_value(snap).map_err(|e| e.to_string())?;
        let mut r = serde_json::to_value(need(battle.run(), "fight")?).map_err(|e| e.to_string())?;
        r["team"] = Value::Array(team);
        fix_duration(&mut r);
        Ok(r)
    }

    pub fn run(&mut self, save: &str, request: &Value) -> Result<Value, String> {
        party::keep_rune_lists(true);
        let out = self.run_kept(save, request);
        party::keep_rune_lists(false);
        out
    }

    fn run_kept(&mut self, save: &str, request: &Value) -> Result<Value, String> {
        let r = need(request.as_object(), "request")?;
        let clock = Fixed(self.clock.0);
        let mut g = if save.is_empty() {
            self.host.new_game(&clock)?
        } else {
            need(crate::pyjson::loads_object(save), "save")?
        };
        let before = snapshot(&g)?;
        self.host.sync(&clock, &mut g, self.clock.0)?;
        party::settle_rune_lists(&mut g);
        let away = away(&before, &g)?;
        let mut page = need(r.get("page").and_then(Value::as_str), "page")?.to_string();
        let mut h = num(need(r.get("hero"), "hero")?)?;
        let mut idx = num(need(r.get("idx"), "idx")?)?;
        let owned = sorted_owned(&g)?;
        if !owned.contains(&h) {
            h = *need(owned.first(), "owned")?;
        }
        let cmd = r.get("cmd").and_then(Value::as_str).map(String::from);
        // the page sends NaN (null) for a missing number; Python's code never reads it then
        let j = r.get("j").filter(|v| !v.is_null()).map_or(Ok(0), num)?;
        let sub = r.get("sub").filter(|v| !v.is_null()).map_or(Ok(0), num)?;
        let mut battles: Battles = vec![];
        let (msg, at) = self.action(&mut g, &page, h, cmd.as_deref(), j, idx, sub, &mut battles)?;
        party::settle_rune_lists(&mut g);
        if cmd.as_deref() == Some("equip") {
            page = "bag".into();
        }
        if cmd.as_deref() == Some("forge") && idx >= 0 {
            if let Some(n) = at.as_ref().and_then(|a| (a[0] == "bag").then(|| a[1].as_i64()).flatten()) {
                idx = n;
            }
        }
        let start = num(need(r.get("start"), "start")?)?;
        let v = self.view(&mut g, &page, h, idx, start);
        party::settle_rune_lists(&mut g);
        let mut v = v?;
        v.insert("idx".into(), json!(idx));
        if cmd.as_deref() == Some("practice") {
            let team = self.practice(&g, h, sub, r.get("element"))?;
            let stage = j.clamp(1, 100);
            let eff = self.with(&mut g.clone(), |game, _| game.effective_stage(stage))?;
            let fight = self.fight(team, eff, true, 0)?;
            battles.push(("Luyện tập".into(), stage, true, fight, None));
        }
        if !battles.is_empty() && (page == "tower" || page == "dungeon") {
            let won = battles.last().is_some_and(|b| b.3["win"].as_bool() == Some(true));
            let floor = self.next_floor(&mut g, &page, j, won)?;
            if floor != 0 {
                let tab = num(need(g.get("dungeon_tab"), "dungeon_tab")?)?;
                v.insert(
                    "climb".into(),
                    json!({"page": page, "floor": floor, "j": if page == "tower" { j } else { floor - 1 },
                           "sub": if page == "tower" { floor } else { tab }}),
                );
            }
        }
        let mut replays = vec![];
        for (name, stage, boss, fight, key) in &battles {
            let zone = (stage - 1).div_euclid(10).rem_euclid(10);
            let monster = key.as_deref().map_or(zone, |k| SPECIAL.iter().find(|(s, _)| *s == k).map_or(zone, |x| x.1));
            let mut b = self.battle(fight)?;
            b.insert("zone".into(), json!(zone));
            b.insert("stage".into(), json!(stage));
            b.insert("zoneName".into(), self.tables["pages"]["zone"][zone as usize].clone());
            b.insert("boss".into(), json!(boss));
            b.insert("label".into(), json!(name));
            b.insert("monster".into(), json!(monster));
            replays.push(Value::Object(b));
        }
        v.insert("replays".into(), Value::Array(replays));
        let text = need(crate::pyjson::dumps_ascii(&Value::Object(g)), "save")?;
        Ok(json!({"save": text, "view": v, "msg": msg, "away": away}))
    }

    pub fn next_floor(&self, g: &mut Map<String, Value>, page: &str, choice: i64, won: bool) -> Result<i64, String> {
        if won && page == "tower" && (0..3).contains(&choice) {
            return Ok(num(need(g.get("tower"), "tower")?)? + 1);
        }
        if won && page == "dungeon" {
            let floors = num(&self.tables["pages"]["runes"]["floors"])?;
            return self.with(g, |game, p| {
                if game.tickets_left(p)? <= 0 {
                    return Ok(0);
                }
                let tab = game.int_of("dungeon_tab")? as usize;
                let best = game.hero_value("dungeon_best", tab)?;
                Ok(if best == choice + 1 && best < floors { best + 1 } else { 0 })
            });
        }
        Ok(0)
    }

    #[allow(clippy::too_many_arguments)]
    fn action(&mut self, g: &mut Map<String, Value>, page: &str, h: i64, cmd: Option<&str>, j: i64, idx: i64, sub: i64, battles: &mut Battles) -> Result<(Value, Option<Value>), String> {
        let none = Ok((json!(""), None));
        let Some(cmd) = cmd else { return none };
        let hv = json!(h);
        match cmd {
            "omni" if page == "ascend" || page == "stars" => return Ok((Self::text(self.act(g, "toggle_omni", &[])?), None)),
            "look" => return Ok((self.outfit(g, h, idx)?, None)),
            "claim" => return Ok((Self::text(self.act(g, "claim", &[])?), None)),
            "open" => {
                let out = self.act(g, "open_boxes", &[json!(j)])?;
                let views = step(Views::new(self.tables.clone()))?;
                let items = need(out.message.as_array(), "items")?;
                let labels: Vec<String> = items.iter().map(|i| step(views.label(i))).collect::<Result<_, _>>()?;
                return Ok((json!(if labels.is_empty() { "Kho trống".to_string() } else { labels.join("\n") }), None));
            }
            "best" => return Ok((Self::text(self.act(g, "equip_best", &[])?), None)),
            "equip" => return Ok((Self::text(self.act(g, "equip", &[json!(idx)])?), None)),
            "forge" => {
                let spot = item_spot(g, h, idx)?;
                let out = self.act(g, "forge", &[spot, json!(j)])?;
                self.changed(g)?;
                return Ok((out.message, out.at));
            }
            "up" => return Ok((Self::text(self.act(g, "upgrade", &[hv, json!(j != 0)])?), None)),
            "boss" => return Ok((Self::text(self.act(g, "challenge", &[])?), None)),
            "auto" => {
                let on = !party::truthy(g.get("auto"));
                g.insert("auto".into(), json!(on));
                return Ok((json!(format!("Tự đánh boss {}", if on { "bật" } else { "tắt" })), None));
            }
            "swap" => {
                let mission = need(g.get("mission"), "mission")?;
                if party::truthy(Some(mission)) && mission.get(0).and_then(Value::as_i64) == Some(h) {
                    return Ok((json!("Đang viễn chinh"), None));
                }
                let team = need(g.get_mut("team").and_then(Value::as_array_mut), "team")?;
                let k = py_index(j, team.len())?;
                if let Some(pos) = team.iter().position(|x| x.as_i64() == Some(h)) {
                    team[pos] = team[k].clone();
                }
                team[k] = json!(h);
                self.changed(g)?;
                let name = self.tables["pages"]["hero"][h as usize].as_str().unwrap_or("");
                return Ok((json!(format!("{name} vào vị trí {}", j + 1)), None));
            }
            "dungeon" => {
                g.insert("dungeon_tab".into(), json!(j));
            }
            "place" | "branch" | "refund" => {
                let out = if cmd == "refund" {
                    self.act(g, "reset_kit", &[hv])?
                } else {
                    let ids = self.skill_ids(h)?;
                    let sid = ids[py_index(idx, ids.len())?].clone();
                    if cmd == "place" {
                        self.act(g, "place", &[hv, json!(sid)])?
                    } else {
                        self.act(g, "choose", &[hv, json!(sid), json!(j), json!(sub)])?
                    }
                };
                self.changed(g)?;
                return Ok((out.message, None));
            }
            _ => {}
        }
        let menu = self.with(g, |game, p| game.menu_of(p))?;
        if cmd == "continue" && (page == "tower" || page == "dungeon") && menu.iter().any(|m| m == page) {
            self.with(g, |game, p| game.rows(p, page, h).map(|_| ()))?;
            if page == "dungeon" {
                let tab = num(need(g.get("dungeon_tab"), "tab")?)?;
                let best = num(need(g.get("dungeon_best").and_then(|b| b.get(sub as usize)), "best")?)?;
                if sub != tab || j != best {
                    return Ok((json!("Tầng đã thay đổi. Hãy chọn lại."), None));
                }
            } else if sub != num(need(g.get("tower"), "tower")?)? + 1 || !(0..3).contains(&j) {
                return Ok((json!("Tầng đã thay đổi. Hãy chọn lại."), None));
            }
            return Ok((self.play(g, page, j, h, battles)?, None));
        }
        if cmd == "act" && page != "reset" && menu.iter().any(|m| m == page) {
            let n = self.with(g, |game, p| game.rows(p, page, h).map(|r| r.1.len()))?;
            if j >= 0 && (j as usize) < n {
                return Ok((self.play(g, page, j, h, battles)?, None));
            }
        }
        none
    }

    pub fn skill_ids(&self, h: i64) -> Result<Vec<String>, String> {
        let t = &self.tables["pages"]["kits"];
        let k = need(t["kit_of"][h as usize].as_u64(), "kit")? as usize;
        let kit = &t["kits"][k];
        let a = need(kit["actives"].as_array(), "kit")?.len();
        let q = need(kit["passives"].as_array(), "kit")?.len();
        Ok((0..a).map(|n| format!("a{n}")).chain((0..q).map(|n| format!("p{n}"))).collect())
    }

    /// studio.outfit
    pub fn outfit(&self, g: &mut Map<String, Value>, h: i64, j: i64) -> Result<Value, String> {
        let skin = self.costume(h, j)?;
        let have = need(g.get("skins").and_then(Value::as_array), "skins")?;
        if !skin.is_null() && !have.contains(&skin) {
            return Ok(json!("Chưa sở hữu · P để thử"));
        }
        let looks = g.entry("appearance").or_insert_with(|| json!({}));
        need(looks.as_object_mut(), "appearance")?.insert(h.to_string(), skin);
        if let Some(u) = g.get_mut("uniform").and_then(Value::as_object_mut) {
            u.shift_remove(&h.to_string());
        }
        Ok(json!("Đã đổi ngoại hình · giữ nguyên chỉ số"))
    }
    fn every_skin(&self, h: i64) -> Result<Vec<&Value>, String> {
        let name = &self.tables["pages"]["hero"][h as usize];
        Ok(need(self.tables["pages"]["events"]["skins"].as_array(), "skins")?.iter().filter(|s| &s["hero"] == name).collect())
    }
    /// studio.costume
    fn costume(&self, h: i64, j: i64) -> Result<Value, String> {
        if j == 0 {
            return Ok(Value::Null);
        }
        let looks = self.every_skin(h)?;
        Ok(looks[py_index(j - 1, looks.len())?]["id"].clone())
    }

    /// progress.act from the bridge (the activity's Enter), with its fights.
    /// Run a validated terminal menu choice and retain raw fights for replay.
    /// Practice uses a copy of the party and never writes rewards.
    pub fn training(&self, g: &Map<String, Value>, h: i64, skill: i64, stage: i64) -> Result<Value, String> {
        let team = self.practice(g, h, skill, None)?;
        let eff = self.with(&mut g.clone(), |game, _| game.effective_stage(stage))?;
        self.fight(team, eff, true, 0)
    }

    /// studio.Practice.team(): the party copy with per-slot skill and element picks
    pub fn practice_team(&self, g: &Map<String, Value>, skills: &[Option<String>], elements: &[Option<i64>]) -> Result<Vec<Value>, String> {
        let mut copy = g.clone();
        copy.shift_remove("bag");
        copy.shift_remove("history");
        copy.insert("bag".into(), json!([]));
        copy.shift_remove("snapshot");
        let views = step(Views::new(self.tables.clone()))?;
        let team: Vec<i64> = need(copy.get("team").and_then(Value::as_array), "team")?.iter().map(|v| v.as_i64().unwrap_or(-1)).collect();
        let mut units = vec![];
        for (i, &h) in team.iter().enumerate() {
            if h < 0 {
                units.push(party::blank());
                continue;
            }
            let mut u = step(party::profile(&party::plain(&copy), &views.data, h as usize))?;
            party::settle_rune_lists(&mut copy);
            if let Some(Some(sid)) = skills.get(i) {
                let act = self.with(&mut copy, |game, p| game.active_tuple(p, h as usize, sid))?;
                u[22] = json!([act]);
            }
            if let Some(Some(el)) = elements.get(i) {
                let acts: Vec<Value> = need(u[22].as_array(), "unit")?
                    .iter()
                    .map(|a| {
                        let mut a = a.clone();
                        a[5] = json!(el);
                        a
                    })
                    .collect();
                u[22] = Value::Array(acts);
                u[20] = json!(el);
            }
            units.push(u);
        }
        step(party::synergy(&mut units, &views.data))?;
        Ok(units)
    }

    /// arena.fight(team, effective(g, stage), True, 0) for practice
    pub fn practice_fight(&self, g: &Map<String, Value>, team: Vec<Value>, stage: i64) -> Result<Value, String> {
        let eff = self.with(&mut g.clone(), |game, _| game.effective_stage(stage))?;
        self.fight(team, eff, true, 0)
    }

    pub fn terminal_continue(&mut self, g: &mut Map<String, Value>, page: &str, j: i64, h: i64, sub: i64, battles: &mut Battles) -> Result<Value, String> {
        self.action(g, page, h, Some("continue"), j, 0, sub, battles).map(|r| r.0)
    }

    /// The wheel's Enter: (message, prizes) of 1 or 10 spins
    pub fn terminal_spins(&mut self, g: &mut Map<String, Value>, j: i64) -> Result<(Value, Vec<String>), String> {
        let out = self.act(g, "spins", &[json!(if j == 0 { 1 } else { 10 })])?;
        let prizes = out.message[1].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default();
        Ok((out.message[0].clone(), prizes))
    }

    pub fn terminal_play(&mut self, g: &mut Map<String, Value>, page: &str, j: i64, h: i64, battles: &mut Battles) -> Result<Value, String> {
        self.action(g, page, h, Some("act"), j, 0, 0, battles).map(|r| r.0)
    }

    /// progress.act as ui.play calls it: no menu or row check, the page's rows untouched
    pub fn terminal_act(&mut self, g: &mut Map<String, Value>, page: &str, j: i64, h: i64, battles: &mut Battles) -> Result<Value, String> {
        self.play(g, page, j, h, battles)
    }

    fn play(&mut self, g: &mut Map<String, Value>, m: &str, j: i64, h: i64, battles: &mut Battles) -> Result<Value, String> {
        let p = &self.tables["pages"];
        let in_dict = |k: &str, d: &str| p[d]["pages"].get(m).is_some() && !k.is_empty();
        let out = match m {
            "tasks" | "weekly" => self.act(g, "claim_task", &[json!(j), json!(m)])?,
            "ascend" => {
                let owned = sorted_owned(g)?;
                let h = owned[(j.max(0) as usize).min(owned.len() - 1)];
                self.act(g, "ascend", &[json!(h)])?
            }
            "apex" => self.act(g, "apex", &[json!(j)])?,
            "dungeon" => {
                let tab = num(need(g.get("dungeon_tab"), "tab")?)?;
                let mut rng = self.fresh_stream();
                self.act_with(g, "rune_run", &[json!(tab), json!(j + 1)], &mut rng)?
            }
            "runebag" => {
                if j == 0 {
                    self.act(g, "rune_auto", &[])?
                } else if j == 1 {
                    self.act(g, "rune_salvage", &[json!(2)])?
                } else {
                    let bag = need(g.get("rune_bag").and_then(Value::as_array), "rune_bag")?;
                    let k = (j - 2) as usize;
                    if k >= bag.len() {
                        return Ok(json!("Túi rune trống"));
                    }
                    let name = self.with(&mut g.clone(), |game, _| game.rune_label(k))?;
                    let mut rng = self.fresh_stream();
                    let out = self.act_with(g, "rune_enhance", &[json!(["rune_bag", k])], &mut rng)?;
                    return Ok(json!(format!("{name} · {}", need(out.message.as_str(), "message")?)));
                }
            }
            "pets" | "trip" | "stage" | "loss" | "orders" | "legacy" | "tower" => self.act(g, "play", &[json!(m), json!(j), json!(h)])?,
            "album" => return Ok(json!("")),
            "stars" if in_dict(m, "events") => {
                let owned = sorted_owned(g)?;
                if j < 0 || j as usize > owned.len() {
                    return Ok(json!("Chọn tướng"));
                }
                if j as usize == owned.len() {
                    self.act(g, "trade_dust", &[])?
                } else {
                    self.act(g, "star_up", &[json!(owned[j as usize])])?
                }
            }
            "quest" => self.act(g, "finish_quest", &[])?,
            "wheel" => {
                let out = self.act(g, "spins", &[json!(if j == 0 { 1 } else { 10 })])?;
                return Ok(out.message[0].clone());
            }
            "shop" => self.act(g, "buy", &[json!(j), json!(h)])?,
            "feats" => self.act(g, "feat", &[json!(j)])?,
            "wardrobe" => self.act(g, "wardrobe", &[json!(j), json!(h)])?,
            "skill" => {
                let ids = self.skill_ids(h)?;
                let out = if (j as usize) < ids.len() {
                    self.act(g, "learn", &[json!(h), json!(ids[j as usize])])?.message
                } else if j as usize == ids.len() {
                    self.act(g, "kit_auto", &[json!(h)])?.message
                } else {
                    json!("Enter để xem phí hoàn điểm")
                };
                self.changed(g)?;
                return Ok(out);
            }
            "daily" => {
                let n = self.with(g, |game, p| game.daily_done(p))?;
                if j != n {
                    return Ok(json!(if j < n { "Đã nhận tầng này".to_string() } else { format!("Hãy hạ tầng {} trước", n + 1) }));
                }
                let mut rng = self.fresh_stream();
                let out = self.act_with(g, "daily_fight", &[], &mut rng)?;
                self.last = out.message[1].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default();
                Self::keep(battles, &out)?;
                return Ok(out.message[0].clone());
            }
            _ if p["endgame"]["pages"].get(m).is_some() => self.act(g, "endgame", &[json!(m), json!(j)])?,
            _ => return Ok(json!("")),
        };
        Self::keep(battles, &out)?;
        Ok(out.message)
    }

    /// studio.Practice(g).team() with one hero, one skill and one element picked.
    fn practice(&self, g: &Map<String, Value>, h: i64, sub: i64, element: Option<&Value>) -> Result<Vec<Value>, String> {
        let mut copy = g.clone();
        copy.shift_remove("bag");
        copy.shift_remove("history");
        copy.insert("bag".into(), json!([]));
        copy.shift_remove("snapshot");
        copy.insert("team".into(), json!([h, -1, -1]));
        let el = element.filter(|v| party::truthy(Some(v))).and_then(Value::as_i64);
        let skill = (sub != 0).then(|| format!("a{}", sub - 1));
        let views = step(Views::new(self.tables.clone()))?;
        let unit = party::profile(&party::plain(&copy), &views.data, h as usize);
        party::settle_rune_lists(&mut copy);
        let mut u = step(unit)?;
        if let Some(sid) = &skill {
            let act = self.with(&mut copy, |game, p| game.active_tuple(p, h as usize, sid))?;
            u[22] = json!([act]);
        }
        if let Some(el) = el {
            let acts: Vec<Value> = need(u[22].as_array(), "unit")?
                .iter()
                .map(|a| {
                    let mut a = a.clone();
                    a[5] = json!(el);
                    a
                })
                .collect();
            u[22] = Value::Array(acts);
            u[20] = json!(el);
        }
        let mut team = vec![u, party::blank(), party::blank()];
        step(party::synergy(&mut team, &views.data))?;
        Ok(team)
    }

    /// bridge.battle(fight)
    fn battle(&self, fight: &Value) -> Result<Map<String, Value>, String> {
        let frames = need(fight["frames"].as_array(), "frames")?;
        let team = need(fight["team"].as_array(), "team")?;
        let casts = fight["casts"].as_object().cloned().unwrap_or_default();
        let kit_of = |u: &Value| -> Result<usize, String> {
            let hero = num(&u[0])?;
            Ok(need(self.tables["data"]["kit"][hero as usize].as_u64(), "kit")? as usize)
        };
        // bram.enemy_effects
        let mut effects = vec![];
        let mut keys: Vec<(usize, &Value)> = casts.iter().map(|(k, v)| Ok((need(k.parse().ok(), "cast")?, v))).collect::<Result<_, String>>()?;
        keys.sort_by_key(|x| x.0);
        let ordered = keys.clone();
        // Python iterates the casts dict in insertion order (frame order)
        for (index, cast) in &ordered {
            let (name, element) = (need(cast[0].as_str(), "cast")?, num(&cast[1])?);
            if *index >= frames.len() {
                continue;
            }
            let frame = &frames[*index];
            let actor = num(&frame[4])?;
            if !(0..3).contains(&actor) {
                continue;
            }
            let start = round_ms(&frame[0])?;
            let unit = &team[actor as usize];
            if !matches!(num(&unit[0])?, 0 | 2 | 3) {
                continue;
            }
            let Some(act) = need(unit[22].as_array(), "unit")?.iter().find(|a| a[0].as_str() == Some(name)) else { continue };
            let fx = fx_map(&act[6])?;
            let get = |k: &str| fx.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone());
            if unit[0] == 3 {
                let shield = get("shield").and_then(|v| v.as_f64()).unwrap_or(0.);
                if shield > 0. || get("buff").is_some_and(|v| truthy_num(&v)) {
                    let (variant, ticks) = if shield > 0. { (5, py_round(shield)) } else { (2, 30) };
                    effects.push(json!([-1, variant, start, start + ticks * 100, []]));
                }
            }
            if element == 0 || !truthy_num(&act[2]) {
                continue;
            }
            let mut length: i64 = 650;
            if element == 1 && get("burn").is_some_and(|v| truthy_num(&v)) {
                length = 3000;
            } else if element == 2 && get("freeze").is_some_and(|v| truthy_num(&v)) {
                length = py_round(need(get("freeze").and_then(|v| v.as_f64()), "fx")?) * 100;
            } else if element == 3 {
                let stun = get("stun").and_then(|v| v.as_f64()).unwrap_or(0.);
                length = 650.max(py_round(stun) * 100);
            }
            let mut targets: Vec<i64> = vec![];
            for hit in need(frame[5].as_array(), "hits")? {
                let (t, n) = (num(&hit[0])?, num_f(&hit[1])?);
                if t >= 3 && n < 0. && !targets.contains(&t) {
                    targets.push(t);
                }
            }
            for target in targets {
                if get("mark").is_some_and(|v| truthy_num(&v)) {
                    effects.push(json!([target, 4, start, start + 3000, []]));
                }
                // Innate affinity alone does not apply a status.
                if unit[0] != 0 && !get(match element { 1 => "burn", 2 => "freeze", _ => "stun" }).is_some_and(|v| truthy_num(&v)) {
                    continue;
                }
                let mut end = start + length;
                let mut pulses = vec![];
                for event in &frames[index + 1..] {
                    let at = round_ms(&event[0])?;
                    if at > end {
                        break;
                    }
                    let hits = need(event[5].as_array(), "hits")?;
                    if !hits.iter().any(|x| x[0].as_i64() == Some(target) && x[1].as_f64().is_some_and(|n| n < 0.)) {
                        continue;
                    }
                    let skill = event[6].as_str().unwrap_or("");
                    let ea = num(&event[4])?;
                    if element == 1 && ea == actor && skill == "Cháy" {
                        pulses.push(at);
                        if pulses.len() == 3 {
                            end = at + 140;
                            break;
                        }
                    }
                    if element == 2 && (0..3).contains(&ea) && !["Cháy", "Độc", "Chảy máu"].contains(&skill) && [0, 1, 4, 6].contains(&kit_of(&team[ea as usize])?) {
                        end = at;
                        break;
                    }
                }
                effects.push(json!([target, element, start, end, pulses]));
            }
        }
        let mut bram_casts = Map::new();
        for (index, cast) in &ordered {
            if *index < frames.len() {
                let actor = num(&frames[*index][4])?;
                if (0..3).contains(&actor) && matches!(num(&team[actor as usize][0])?, 0 | 2 | 3) {
                    bram_casts.insert(index.to_string(), (*cast).clone());
                }
            }
        }
        // iris.event
        let mut iris = vec![];
        let k1 = &self.tables["pages"]["kits"]["kits"][need(self.tables["pages"]["kits"]["kit_of"][1].as_u64(), "kit")? as usize];
        let skills = need(k1["actives"].as_array(), "kit")?;
        for (i, f) in frames.iter().enumerate() {
            let owner = num(&f[4])?;
            if !(0..3).contains(&owner) || num(&team[owner as usize][0])? != 1 {
                continue;
            }
            let hits = need(f[5].as_array(), "hits")?;
            let mut arrows = vec![];
            for x in hits {
                if num(&x[0])? >= 3 && num_f(&x[1])? <= 0. {
                    arrows.push(num(&x[0])?);
                }
            }
            if arrows.is_empty() {
                continue;
            }
            let raw = casts.get(&i.to_string()).and_then(|c| c[0].as_str()).unwrap_or(f[6].as_str().unwrap_or(""));
            let name = raw.strip_suffix(" ✦").unwrap_or(raw);
            let variant = skills.iter().position(|s| s["name"].as_str() == Some(name)).map_or(-1, |v| v as i64);
            let act = need(team[owner as usize][22].as_array(), "unit")?.iter().find(|a| a[0].as_str() == Some(name));
            let fx = match act {
                Some(a) => fx_map(&a[6])?,
                None => vec![],
            };
            let has = |k: &str| fx.iter().any(|(x, _)| x == k);
            let stun = fx.iter().find(|(x, _)| x == "stun").and_then(|(_, v)| v.as_f64()).unwrap_or(0.);
            let element = if has("burn") {
                1
            } else if has("freeze") {
                2
            } else if stun > if variant == 5 { 4. } else { 0. } {
                3
            } else {
                0
            };
            let mut landed: Vec<i64> = vec![];
            for x in hits {
                let t = num(&x[0])?;
                if t >= 3 && num_f(&x[1])? < 0. && !landed.contains(&t) {
                    landed.push(t);
                }
            }
            landed.sort_unstable();
            let mut flags = vec![];
            if let Some(tr) = f.get(9).and_then(Value::as_array) {
                for t in tr {
                    let tag = t[0].as_str().unwrap_or("");
                    if num(&t[1])? == owner && tag.starts_with("iris-") {
                        flags.push(json!([&tag[5..], t[2]]));
                    }
                }
            }
            let skill = f[6].as_str().unwrap_or("");
            let dot = ["Cháy", "Độc", "Chảy máu"].contains(&skill);
            let shown = if variant >= 0 { name } else { "" };
            let first = arrows[0];
            let variant = variant.max(0);
            iris.push(json!({
                "actor": owner, "at": f[0], "target": first, "arrows": arrows, "landed": landed,
                "skill": shown, "variant": variant, "element": element,
                "dot": dot, "flags": flags,
            }));
        }
        let mut party_ = vec![];
        let mut variants = vec![];
        for u in team {
            let hero = num(&u[0])?;
            party_.push(if truthy_num(&u[2]) { json!(hero) } else { json!(-1) });
            let k = need(self.tables["pages"]["kits"]["kit_of"][hero as usize].as_u64(), "kit")? as usize;
            let acts = need(self.tables["pages"]["kits"]["kits"][k]["actives"].as_array(), "kit")?;
            let mut m = Map::new();
            for (n, s) in acts.iter().enumerate() {
                m.insert(need(s["name"].as_str(), "kit")?.to_string(), json!(n));
            }
            variants.push(Value::Object(m));
        }
        let mut out = Map::new();
        out.insert("frames".into(), Value::Array(frames.clone()));
        out.insert("bramEffects".into(), Value::Array(effects));
        out.insert("bram_casts".into(), Value::Object(bram_casts));
        out.insert("iris".into(), Value::Array(iris));
        out.insert("duration".into(), fight["duration"].clone());
        out.insert("win".into(), fight["win"].clone());
        out.insert("party".into(), Value::Array(party_));
        out.insert("variants".into(), Value::Array(variants));
        Ok(out)
    }

    /// bridge.palette
    fn palette(&self, g: &Map<String, Value>, hero: i64) -> Value {
        let t = &self.tables["pages"];
        if let Some(u) = g.get("uniform").and_then(|u| u.get(hero.to_string())).and_then(Value::as_f64) {
            if let Some(p) = t["uniforms"].get((u as i64).to_string()).filter(|_| u.fract() == 0.) {
                return p.clone();
            }
        }
        let skin = appearance(g, hero);
        if skin.is_null() {
            return Value::Null;
        }
        hero_parts(t, hero, &skin)
    }

    fn view(&mut self, g: &mut Map<String, Value>, page: &str, h: i64, idx: i64, start: i64) -> Result<Map<String, Value>, String> {
        let t = self.tables["pages"].clone();
        let views = step(Views::new(self.tables.clone()))?;
        let stage = num(need(g.get("stage"), "stage")?)?;
        let z = (stage - 1).div_euclid(10);
        let mut heroes = vec![];
        for i in sorted_owned(g)? {
            let unit = step(party::profile(&party::plain(g), &views.data, i as usize))?;
            let level = num(&g["level"][i as usize])?;
            let cost = json!([(32. * (level as f64).powf(1.42)).trunc() as i64, crate::progress::afk_xp_limit(level) / 10]);
            heroes.push(json!({
                "id": i, "name": t["hero"][i as usize], "level": level, "stats": [unit[1], unit[2]], "cost": cost,
                "skin": appearance(g, i), "palette": self.palette(g, i), "equipment": sprite_gear(g, i)?,
            }));
        }
        let mut v = Map::new();
        for k in ["gold", "xp", "coins", "dust", "stage", "boss", "best", "auto", "frontier", "team", "elapsed", "kills", "pin", "record", "count", "waves"] {
            v.insert(k.into(), need(g.get(k), "missing")?.clone());
        }
        let boss = party::truthy(g.get("boss"));
        let team = step(views.encounter_team(g))?;
        let eff = self.with(&mut g.clone(), |game, _| game.effective_stage(stage))?;
        let count = num(need(g.get("count"), "count")?)?;
        let fight = self.fight(team, eff, boss, if boss { 0 } else { count.rem_euclid(6) })?;
        for (k, x) in self.battle(&fight)? {
            v.insert(k, x);
        }
        v.insert("heroes".into(), Value::Array(heroes));
        let pet = num(need(g.get("pet"), "pet")?)?;
        v.insert(
            "companion".into(),
            if pet >= 0 { json!([pet, num(&g["pets"][pet as usize])? >= 10]) } else { Value::Null },
        );
        v.insert("zone".into(), t["zone"][z as usize].clone());
        v.insert("monster".into(), json!(z));
        let p = self.pages()?;
        v.insert("foe".into(), if boss { json!(step(p.boss_name(stage))?) } else { t["monster"][z as usize].clone() });
        v.insert("pending".into(), json!(step(Views::loot_count(need(g.get("pending"), "pending")?))?));
        v.insert("boxes".into(), json!(step(Views::loot_count(&Value::Object(g.clone())))?));
        v.insert("seconds".into(), g["pending"]["seconds"].clone());
        let frontier = num(need(g.get("frontier"), "frontier")?)?;
        v.insert("keys".into(), g.get("keys").and_then(|k| k.get(frontier.to_string())).cloned().unwrap_or(json!(0)));
        let mut log = vec![];
        if let Some(hist) = g.get("history").and_then(Value::as_array) {
            for e in &hist[hist.len().saturating_sub(10)..] {
                let n = num(&e[1])?;
                let m = need(e[0].as_str(), "history")?;
                log.push(json!(if n > 1 { format!("{m} ×{n}") } else { m.to_string() }));
            }
        }
        if log.is_empty() {
            let l = need(g.get("log").and_then(Value::as_array), "log")?;
            log = l[l.len().saturating_sub(10)..].to_vec();
        }
        v.insert("log".into(), Value::Array(log));
        let menu: Vec<String> = need(t["menu"].as_array(), "menu")?.iter().filter_map(|m| m.as_str().map(String::from)).collect();
        let pages = self.with(g, |game, p| {
            let mut out = vec![];
            for m in &menu {
                if m == "reset" {
                    continue;
                }
                out.push(json!([m, p.label(m)?, game.available(p, m)?, p.t["open_at"].get(m).cloned().unwrap_or(Value::Null), game.ready(p, m)?]));
            }
            Ok(out)
        })?;
        v.insert("pages".into(), Value::Array(pages));
        let open = self.with(g, |game, p| game.menu_of(p))?;
        let ids = self.skill_ids(h)?;
        if open.iter().any(|m| m == page) && page != "reset" {
            let rows = self.with(g, |game, p| game.rows(p, page, h))?;
            v.insert("panel".into(), json!([rows.0, rows.1, rows.2]));
            if page == "ascend" || page == "stars" {
                let label = self.with(g, |game, _| game.omni_label())?;
                v.insert("omni".into(), json!(label.replace("[U] ", "")));
            }
            if page == "trip" {
                let m = need(g.get("mission"), "mission")?;
                let runner = if party::truthy(Some(m)) { Value::Array(need(m.as_array(), "mission")?[..3].to_vec()) } else { json!([h, null, 0]) };
                v.insert("runner".into(), runner);
            }
            if page == "stars" {
                let owned = sorted_owned(g)?;
                let can = self.with(g, |game, p| owned.iter().map(|&k| game.can_star(p, k)).collect::<Step<Vec<_>>>())?;
                v.insert("canStar".into(), json!(can));
            }
            if page == "dungeon" {
                let floors = num(&t["runes"]["floors"])?;
                let tab = num(need(g.get("dungeon_tab"), "tab")?)? as usize;
                let best = num(need(g.get("dungeon_best").and_then(|b| b.get(tab)), "best")?)?;
                let cursor = best.min(floors - 1);
                v.insert("cursor".into(), json!(cursor));
                let climb = self.next_floor(g, "dungeon", cursor - 1, true)? > 0;
                v.insert("canClimb".into(), json!(climb));
            }
            if page == "skill" {
                v.insert("refund".into(), t["kits"]["reset"].clone());
                v.insert("skills".into(), json!(ids.len()));
                if idx >= 0 && (idx as usize) < ids.len() {
                    let sid = ids[idx as usize].clone();
                    let detail = self.with(g, |game, p| game.skill_detail(p, h as usize, &sid))?;
                    let s = self.with(g, |game, p| game.skill_data(p, h as usize, &sid).cloned())?;
                    v.insert("detail".into(), json!(detail));
                    v.insert("mods".into(), s.get("mods").cloned().unwrap_or(json!([])));
                }
            }
        }
        if page == "training" {
            let mut moves = vec![];
            for sid in ids.iter().filter(|s| s.starts_with('a')) {
                let s = self.with(g, |game, p| game.skill_data(p, h as usize, sid).cloned())?;
                moves.push(s["name"].clone());
            }
            v.insert("moves".into(), Value::Array(moves));
        }
        if page == "wardrobe" {
            let looks = self.every_skin(h)?.len() as i64;
            let shown = (0..=looks).contains(&idx);
            let skin = if shown { self.costume(h, idx)? } else { appearance(g, h) };
            let mut colors = self.palette(g, h);
            if shown {
                colors = if skin.is_null() { Value::Null } else { hero_parts(&t, h, &skin) };
            }
            v.insert("preview".into(), json!({"hero": h, "skin": skin, "palette": colors}));
        }
        if page == "pets" && v.contains_key("panel") {
            let n = need(t["pets"].as_array(), "pets")?.len() as i64;
            let pet = if (0..n).contains(&idx) { idx } else { pet.max(0) };
            v.insert("petArt".into(), json!([pet, num(&g["pets"][pet as usize])? >= 10]));
        }
        if page == "heroes" {
            let row = need(g["gear"].get(h as usize).and_then(Value::as_array), "gear")?;
            let mut gear = vec![];
            for (i, x) in row.iter().enumerate() {
                if party::truthy(Some(x)) {
                    gear.push(json!([-(i as i64) - 1, step(views.label(x))?]));
                }
            }
            v.insert("gear".into(), Value::Array(gear));
        }
        if page == "bag" {
            let size = need(g.get("bag").and_then(Value::as_array), "bag")?.len() as i64;
            let start = start.min((size - 1).div_euclid(20) * 20).max(0);
            let bag = need(g.get("bag").and_then(Value::as_array), "bag")?.clone();
            let mut rows = vec![];
            for (i, x) in bag.iter().enumerate().skip(start as usize).take(20) {
                let better = self.with(g, |game, _| game.better_item(x))?;
                rows.push(json!([i, step(views.label(x))?, better]));
            }
            v.insert("start".into(), json!(start));
            v.insert("size".into(), json!(size));
            v.insert("bag".into(), Value::Array(rows));
        }
        if page == "item" {
            let item = item_at(g, h, idx)?;
            let (summary, options, old) = self.with(g, |game, p| {
                let target = game.target_slot(&item)?;
                let old = game.save()["gear"][crate::actions::field(&item, 0)? as usize][target].clone();
                Ok((game.forge_summary(p, &item)?, game.forge_options(p, &item)?, old))
            })?;
            // forge.options lists the sockets through runes.socketed, which adds the list
            let spot = if idx >= 0 {
                g.get_mut("bag").and_then(|b| b.get_mut(idx as usize))
            } else {
                let row = g.get_mut("gear").and_then(|r| r.get_mut(h as usize)).and_then(Value::as_array_mut);
                row.and_then(|r| {
                    let n = py_index(-idx - 1, r.len()).ok()?;
                    r.get_mut(n)
                })
            };
            if let Some(m) = spot.and_then(|i| i.get_mut(7)).and_then(Value::as_object_mut) {
                m.entry("runes").or_insert_with(|| json!([]));
            }
            v.insert("item".into(), json!(step(views.label(&item))?));
            v.insert("info".into(), json!(summary));
            v.insert("options".into(), json!(options));
            v.insert("old".into(), json!(if party::truthy(Some(&old)) && idx >= 0 { step(views.label(&old))? } else { String::new() }));
        }
        let _ = ljust;
        Ok(v)
    }
}

fn truthy_num(v: &Value) -> bool {
    party::truthy(Some(v))
}
fn num_f(v: &Value) -> Result<f64, String> {
    need(v.as_f64(), "number")
}
fn py_round(x: f64) -> i64 {
    x.round_ties_even() as i64
}
fn round_ms(at: &Value) -> Result<i64, String> {
    Ok(py_round(num_f(at)? * 1000.))
}
fn fx_map(v: &Value) -> Result<Vec<(String, Value)>, String> {
    need(v.as_array(), "fx")?.iter().map(|p| Ok((need(p[0].as_str(), "fx")?.to_string(), p[1].clone()))).collect()
}
/// Python's list[i] for a possibly negative index.
fn py_index(i: i64, len: usize) -> Result<usize, String> {
    let k = if i < 0 { i + len as i64 } else { i };
    if k < 0 || k >= len as i64 {
        return Err("IndexError".into());
    }
    Ok(k as usize)
}
/// native.decode_fight: the int 2 for short fights, an int 0 for frames no
/// one acted in, and every frame with its ten fields.
fn fix_duration(r: &mut Value) {
    if r["duration"].as_f64() == Some(2.) {
        r["duration"] = json!(2);
    }
    if let Some(frames) = r.get_mut("frames").and_then(Value::as_array_mut) {
        for f in frames {
            if let Some(a) = f.as_array_mut() {
                if a.get(4).and_then(Value::as_i64) == Some(-1) {
                    a[0] = json!(0);
                }
                while a.len() < 10 {
                    a.push(json!([]));
                }
            }
        }
    }
}
fn sorted_owned(g: &Map<String, Value>) -> Result<Vec<i64>, String> {
    let mut o: Vec<i64> = need(g.get("owned").and_then(Value::as_array), "owned")?.iter().map(num).collect::<Result<_, _>>()?;
    o.sort_unstable();
    Ok(o)
}
fn appearance(g: &Map<String, Value>, h: i64) -> Value {
    if let Some(v) = g.get("appearance").and_then(|a| a.get(h.to_string())) {
        return v.clone();
    }
    g.get("skin").and_then(|s| s.get(h as usize)).cloned().unwrap_or(Value::Null)
}
/// showcase.hero_parts(h, skin) → [main, accent]
fn hero_parts(t: &Value, h: i64, skin: &Value) -> Value {
    let base = &t["palette"][h as usize];
    let (mut main, mut accent) = (base[0].clone(), base[1].clone());
    if let Some(over) = skin.as_i64().and_then(|k| t["skin_palette"].get(k.to_string())) {
        if !over[0].is_null() {
            main = over[0].clone();
        }
        if !over[1].is_null() {
            accent = over[1].clone();
        }
    }
    json!([main, accent])
}
/// showcase.sprite_gear
pub fn sprite_gear(g: &Map<String, Value>, h: i64) -> Result<Value, String> {
    let mut out = Map::new();
    let worn = g.get("gear").and_then(|r| r.get(h as usize)).and_then(Value::as_array).cloned().unwrap_or_default();
    let slots = [("weapon", 0), ("armor", 1), ("helm", 3), ("off", 7)];
    for (key, slot) in slots {
        if let Some(item) = worn.get(slot).filter(|i| party::truthy(Some(i))) {
            out.insert(key.into(), item[2].clone());
        }
    }
    if (h == 0 || h == 1) && !out.is_empty() {
        let mut sets = Map::new();
        for (key, slot) in slots {
            if out.contains_key(key) {
                let item = &worn[slot];
                let set = match crate::actions::item_meta(item).and_then(|m| m.get("set")) {
                    Some(s) => s.clone(),
                    None => json!((num(&item[4])? - 1).rem_euclid(3)),
                };
                sets.insert(key.into(), set);
            }
        }
        out.insert("sets".into(), Value::Object(sets));
    }
    Ok(Value::Object(out))
}
fn item_at(g: &Map<String, Value>, h: i64, index: i64) -> Result<Value, String> {
    if index >= 0 {
        let bag = need(g.get("bag").and_then(Value::as_array), "bag")?;
        return Ok(need(bag.get(index as usize), "IndexError")?.clone());
    }
    let row = need(g.get("gear").and_then(|r| r.get(h as usize)).and_then(Value::as_array), "gear")?;
    Ok(row[py_index(-index - 1, row.len())?].clone())
}
fn item_spot(g: &Map<String, Value>, h: i64, index: i64) -> Result<Value, String> {
    let item = item_at(g, h, index)?;
    if !party::truthy(Some(&item)) {
        return Err("item".into());
    }
    if index >= 0 {
        return Ok(json!(["bag", index]));
    }
    let row = need(g.get("gear").and_then(|r| r.get(h as usize)).and_then(Value::as_array), "gear")?;
    Ok(json!(["gear", h, py_index(-index - 1, row.len())?]))
}

/// engine.snapshot
pub fn snapshot(g: &Map<String, Value>) -> Result<Map<String, Value>, String> {
    let sum = |k: &str| -> Result<i64, String> {
        match g.get(k) {
            None => Ok(0),
            Some(Value::Object(m)) => m.values().map(num).sum(),
            Some(Value::Array(a)) => a.iter().map(num).sum(),
            _ => Err("number".into()),
        }
    };
    let p = need(g.get("pending"), "pending")?;
    let mut s = Map::new();
    s.insert("stamp".into(), g["stamp"].clone());
    s.insert("gold".into(), g["gold"].clone());
    s.insert("xp".into(), g["xp"].clone());
    s.insert("best".into(), g["best"].clone());
    s.insert("keys".into(), json!(sum("keys")?));
    s.insert("stones".into(), json!(sum("stones")?));
    s.insert("coins".into(), p.get("coins").cloned().unwrap_or(json!(0)));
    s.insert("chests".into(), json!(step(Views::loot_count(p))?));
    s.insert("record".into(), g["record"].clone());
    s.insert("bosses".into(), g["tally"]["bosses"].clone());
    s.insert("kills".into(), g["tally"]["kills"].clone());
    Ok(s)
}

/// engine.away
pub fn away(before: &Map<String, Value>, g: &Map<String, Value>) -> Result<String, String> {
    let gone = num_f(&g["stamp"])? - num_f(&before["stamp"])?;
    if gone < 300. {
        return Ok(String::new());
    }
    let now = snapshot(g)?;
    let (hours, minutes) = ((gone / 3600.).floor() as i64, (gone % 3600. / 60.).floor() as i64);
    let mut parts = vec![format!("Vắng {hours}g{minutes:02}p")];
    let limit = 3600 * (12 + g.get("runes").and_then(|r| r.get(3)).and_then(Value::as_i64).unwrap_or(0));
    if gone > limit as f64 {
        parts.push(format!("Giới hạn AFK {} giờ", limit / 3600));
    }
    type Label = (&'static str, fn(i64) -> String);
    let labels: [Label; 9] = [
        ("gold", |n| format!("+{} vàng", crate::pyjson::commas(n))),
        ("xp", |n| format!("+{} EXP", crate::pyjson::commas(n))),
        ("kills", |n| format!("{} quái", crate::pyjson::commas(n))),
        ("bosses", |n| format!("{n} boss")),
        ("best", |n| format!("kỷ lục +{n}")),
        ("keys", |n| format!("+{n} chìa")),
        ("stones", |n| format!("+{n} đá")),
        ("chests", |n| format!("+{n} rương")),
        ("coins", |n| format!("+{n} xu")),
    ];
    for (k, text) in labels {
        let gain = num(&now[k])? - num(&before[k])?;
        if gain > 0 {
            parts.push(text(gain));
        }
    }
    if party::truthy(g.get("gate")) {
        parts.push(format!("kẹt boss ải {} • M → Trận thua", py(&g["frontier"])));
    }
    let tail = if step(Views::loot_count(&g["pending"]))? != 0 { " • C nhận rương" } else { "" };
    Ok(parts.join(" • ") + tail)
}
fn py(v: &Value) -> String {
    crate::pyjson::py_str(v)
}
