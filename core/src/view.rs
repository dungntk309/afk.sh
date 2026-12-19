//! Read-only views of a save, as the Python game prints them: item labels and
//! affix lines (engine.label, loot.details), team power (engine.cp, team_cp),
//! the CLI status (cli.status, the tmux line) and the fight report
//! (reports.summary, reports.lines).
//!
//! Every string is the Python text; tests/test_native_view.py compares them.
use crate::actions::{field, item_value, main_kind, protected, Step};
use crate::party::{self, Data};
use crate::progress::afk_xp_limit;
use crate::pyjson::{commas, commas_f, fmt_g, py_str};
use serde_json::{json, Map, Value};

fn need<T>(v: Option<T>, why: &'static str) -> Step<T> {
    v.ok_or(why)
}

pub struct Views {
    pub data: Data,
    pub tables: Value,
}

fn int(g: &Map<String, Value>, k: &str) -> Step<i64> {
    need(g.get(k).and_then(Value::as_i64), "number")
}

/// Python round(x) to an int (ties to even).
fn round(x: f64) -> i64 {
    x.round_ties_even() as i64
}

/// "{:.1%}"
fn percent(x: f64) -> String {
    format!("{:.1}%", x * 100.)
}

/// str.ljust on characters
fn ljust(s: &str, n: usize) -> String {
    let len = s.chars().count();
    if len >= n { s.to_string() } else { format!("{s}{}", " ".repeat(n - len)) }
}

impl Views {
    pub fn new(tables: Value) -> Step<Self> {
        let data = need(serde_json::from_value(tables["data"].clone()).ok(), "tables")?;
        Ok(Views { data, tables })
    }

    pub fn bundled() -> Step<Self> {
        Self::new(need(serde_json::from_str(crate::host::TABLES).ok(), "tables")?)
    }

    pub fn hero(&self, h: i64) -> Step<&str> {
        Ok(need(usize::try_from(h).ok().and_then(|h| self.data.names.get(h)), "hero")?.as_str())
    }

    /// engine.label
    pub fn label(&self, i: &Value) -> Step<String> {
        let (h, slot, r, lv) = (field(i, 0)?, field(i, 1)?, field(i, 2)?, field(i, 4)?);
        let kind = main_kind(i)?;
        let shown = item_value(i)? * if kind == "hp" { 6 } else { 1 };
        let unit = need(self.data.units.get(&kind).and_then(Value::as_str), "item")?;
        let name = need(usize::try_from(slot).ok().and_then(|s| self.data.items.get(s)).and_then(|n| n.get(h as usize)), "item")?;
        let rarity = need(usize::try_from(r).ok().and_then(|r| self.data.rarity.get(r)), "item")?;
        Ok(format!(
            "{}{:5} Lv{:<3} {:13} {:12} +{shown}{unit}",
            if protected(i) { "◇" } else { "" },
            self.hero(h)?,
            lv,
            name,
            rarity,
        ))
    }

    /// engine.main_text
    pub fn main_text(&self, i: &Value) -> Step<String> {
        if !party::truthy(Some(i)) {
            return Ok("—".into());
        }
        let kind = main_kind(i)?;
        let shown = item_value(i)? * if kind == "hp" { 6 } else { 1 };
        let unit = need(self.data.units.get(&kind).and_then(Value::as_str), "item")?;
        Ok(format!("+{shown}{unit}"))
    }

    /// forge.tier
    pub fn tier(&self, k: &str, v: f64) -> Step<i64> {
        let a = need(self.data.tables.affixes.get(k).and_then(Value::as_array), "affix")?;
        let (lo, hi) = (need(a[1].as_f64(), "affix")?, need(a[2].as_f64(), "affix")?);
        Ok(if v <= hi { 7.min(1 + round(5. * (v - lo) / (hi - lo))) } else { 7 })
    }

    /// loot.details
    pub fn details(&self, i: &Value) -> Step<Vec<String>> {
        let Some(list) = i.as_array().filter(|l| l.len() >= 7) else { return Ok(vec![]) };
        let mut out = vec![];
        for (k, v) in need(list[5].as_object(), "item")? {
            let a = need(self.data.tables.affixes.get(k).and_then(Value::as_array), "affix")?;
            let x = need(v.as_f64(), "item")?;
            let star = if x > need(a[2].as_f64(), "affix")? { "★" } else { "" };
            let name = need(a[0].as_str(), "affix")?;
            out.push(format!("{star}{name} +{}% T{}", crate::pyjson::py_str(v), self.tier(k, x)?));
        }
        let passive = need(list[6].as_str(), "item")?;
        if !passive.is_empty() {
            out.push(need(self.tables["view"]["passive"][passive].as_str(), "passive")?.to_string());
        }
        Ok(out)
    }

    /// engine.cp
    pub fn cp(u: &Value) -> Step<i64> {
        Ok(round(10. * party::rating(u)?))
    }

    /// engine.team_cp
    pub fn team_cp(&self, g: &Map<String, Value>) -> Step<i64> {
        party::begin_rune_lists();
        let team = party::lineup(g, &self.data);
        party::no_rune_lists();
        team?.iter().map(Self::cp).sum()
    }

    /// engine.encounter(g)["team"]: the running fight's snapshot, else the team for it.
    pub fn encounter_team(&self, g: &Map<String, Value>) -> Step<Vec<Value>> {
        if let Some(snap) = g.get("snapshot").filter(|v| party::truthy(Some(v))) {
            return Ok(need(snap.as_array(), "snapshot")?.clone());
        }
        let boss = party::truthy(g.get("boss"));
        party::begin_rune_lists();
        let team = party::team(g, &self.data, if boss { 1 } else { 0 });
        party::no_rune_lists();
        team
    }

    /// engine.encounter(g, s, boss): the whole fight log, with its team.
    pub fn encounter(&self, g: &Map<String, Value>, s: Option<i64>, boss: Option<bool>) -> Step<Value> {
        let active = s.is_none() && boss.is_none();
        let s = match s {
            Some(s) => s,
            None => int(g, "stage")?,
        };
        let boss = boss.unwrap_or_else(|| party::truthy(g.get("boss")));
        let team = match g.get("snapshot").filter(|v| active && party::truthy(Some(v))) {
            Some(snap) => need(snap.as_array(), "snapshot")?.clone(),
            None => {
                party::begin_rune_lists();
                let team = party::team(g, &self.data, if boss { 1 } else { 0 });
                party::no_rune_lists();
                team?
            }
        };
        let tier = need(int(g, "difficulty")?.checked_add(int(g, "depth")?), "overflow")?;
        let eff = need(tier.checked_mul(100).and_then(|t| t.checked_add(s)), "overflow")?;
        let variant = if boss { 0 } else { int(g, "count")?.rem_euclid(6) };
        let mut snap = party::battle(&team, &self.data, eff, boss, &Value::Null)?;
        snap["variant"] = json!(variant);
        let battle: crate::Battle = need(serde_json::from_value(snap).ok(), "team")?;
        let mut out = need(serde_json::to_value(need(battle.run(), "fight")?).ok(), "fight")?;
        out["team"] = Value::Array(team);
        Ok(out)
    }

    /// engine.encounter(g)["duration"]
    pub fn encounter_duration(&self, g: &Map<String, Value>) -> Step<f64> {
        let team = self.encounter_team(g)?;
        let boss = party::truthy(g.get("boss"));
        let tier = need(int(g, "difficulty")?.checked_add(int(g, "depth")?), "overflow")?;
        let eff = need(tier.checked_mul(100).and_then(|t| t.checked_add(int(g, "stage").ok()?)), "overflow")?;
        let variant = if boss { 0 } else { int(g, "count")?.rem_euclid(6) };
        let snap = party::battle(&team, &self.data, eff, boss, &Value::Null)?;
        let mut battle: crate::Battle = need(serde_json::from_value(snap).ok(), "team")?;
        Ok(need(battle.outcome(eff, variant), "fight")?.duration)
    }

    fn is_blank(u: &Value) -> bool {
        u[2].as_f64() == Some(0.) && u[1].as_f64() == Some(0.)
    }

    /// engine.loot_count
    pub fn loot_count(p: &Value) -> Step<i64> {
        let chests = need(p.get("chests").and_then(Value::as_object), "chests")?;
        chests.values().map(|v| need(v.as_i64(), "chests")).sum()
    }

    /// The tmux line of `afk tmux`.
    pub fn tmux(&self, g: &Map<String, Value>) -> Step<String> {
        Ok(format!(
            "AFK {:02} | {} LC | {}G | {}▣",
            int(g, "stage")?,
            self.team_cp(g)?,
            int(g, "gold")?,
            Self::loot_count(need(g.get("pending"), "pending")?)?
        ))
    }

    /// cli.status
    pub fn status(&self, g: &Map<String, Value>) -> Step<Value> {
        let p = need(g.get("pending"), "pending")?;
        let team = self.encounter_team(g)?;
        let mut power = 0;
        let mut names = vec![];
        for u in &team {
            power += Self::cp(u)?;
            if !Self::is_blank(u) {
                names.push(self.hero(need(u[0].as_i64(), "unit")?)?.to_string());
            }
        }
        let mut owned: Vec<i64> = need(g.get("owned").and_then(|v| serde_json::from_value(v.clone()).ok()), "owned")?;
        owned.sort_unstable();
        let mut heroes = Map::new();
        let level = need(g.get("level").and_then(Value::as_array), "level")?;
        let personal = need(g.get("personal").and_then(Value::as_array), "personal")?;
        for h in owned {
            let i = h as usize;
            let lv = need(level.get(i).and_then(Value::as_i64), "level")?;
            let exp = need(personal.get(i).and_then(Value::as_f64), "personal")? / 10.;
            heroes.insert(
                self.hero(h)?.to_string(),
                json!({"level": lv, "exp": exp, "needed": afk_xp_limit(lv).div_euclid(10)}),
            );
        }
        let seconds = need(p.get("seconds").and_then(Value::as_f64), "seconds")?.trunc() as i64;
        let state = if party::truthy(g.get("fallen")) {
            "Fallen"
        } else if party::truthy(g.get("boss")) {
            "Boss"
        } else {
            "Farming"
        };
        let mut out = Map::new();
        out.insert("stage".into(), need(g.get("stage"), "stage")?.clone());
        out.insert("best".into(), need(g.get("best"), "best")?.clone());
        out.insert("power".into(), power.into());
        out.insert("gold".into(), need(g.get("gold"), "gold")?.clone());
        out.insert("xp".into(), need(g.get("xp"), "xp")?.clone());
        out.insert("pending_gold".into(), need(p.get("gold"), "pending")?.clone());
        out.insert("pending_xp".into(), need(p.get("xp"), "pending")?.clone());
        out.insert("pending_chests".into(), Self::loot_count(p)?.into());
        out.insert("chests".into(), Self::loot_count(&Value::Object(g.clone()))?.into());
        out.insert("seconds".into(), seconds.into());
        out.insert("state".into(), state.into());
        out.insert("party".into(), json!(names));
        out.insert("heroes".into(), Value::Object(heroes));
        out.insert("expedition".into(), g.get("mission").cloned().unwrap_or(Value::Null));
        Ok(Value::Object(out))
    }

    /// cli.main's text form of status
    pub fn status_lines(status: &Value) -> Step<Vec<String>> {
        let mut out = vec![];
        for (k, v) in need(status.as_object(), "status")? {
            if k == "heroes" {
                for (name, x) in need(v.as_object(), "status")? {
                    let exp = fmt_g(need(x["exp"].as_f64(), "status")?);
                    let level = need(x["level"].as_i64(), "status")?;
                    out.push(format!("{name:10} Lv{level:<4} {exp}/{} EXP", x["needed"]));
                }
            } else {
                out.push(format!("{k:18} {}", crate::pyjson::py_str(v)));
            }
        }
        Ok(out)
    }

    /// reports.summary
    pub fn summary(g: &Map<String, Value>) -> Step<Value> {
        let mut total = json!({
            "minute": 0, "seconds": 0, "wins": 0, "fights": 0, "damage": {}, "taken": {},
            "healing": {}, "heal": 0, "crit": 0, "hits": 0, "gold": 0, "xp": 0, "boxes": 0,
        });
        for r in need(g.get("analytics").and_then(Value::as_array), "analytics")? {
            for (k, v) in need(r.as_object(), "analytics")? {
                if matches!(k.as_str(), "damage" | "taken" | "healing") {
                    let into = need(total[k].as_object_mut(), "analytics")?;
                    for (h, n) in need(v.as_object(), "analytics")? {
                        let old = into.get(h).cloned().unwrap_or(json!(0));
                        into.insert(h.clone(), add(&old, n)?);
                    }
                } else if k != "minute" {
                    let old = total.get(k).cloned().unwrap_or(json!(0));
                    total[k] = add(&old, v)?;
                }
            }
        }
        Ok(total)
    }

    /// reports.lines
    pub fn lines(&self, g: &Map<String, Value>) -> Step<Vec<String>> {
        report_lines(g, &self.data.names)
    }
}

/// reports.lines(g, names)
pub fn report_lines(g: &Map<String, Value>, names: &[String]) -> Step<Vec<String>> {
    let hero = |h: usize| -> Step<&str> { Ok(need(names.get(h), "hero")?.as_str()) };
    {
        let r = Views::summary(g)?;
        let f = |k: &str| r[k].as_f64().unwrap_or(0.);
        let t = 0.1f64.max(f("seconds"));
        let damage = need(r["damage"].as_object(), "damage")?;
        let dmg: f64 = damage.values().filter_map(Value::as_f64).fold(0., |a, b| a + b);
        let mut out = vec![
            format!("Trong {}s gần nhất • {} trận", t.trunc() as i64, py_str(&r["fights"])),
            format!(
                "DPS {:.1}   Hồi {}   Crit {}   Thắng {}",
                dmg / t,
                py_str(&r["heal"]),
                percent(f("crit") / f("hits").max(1.)),
                percent(f("wins") / f("fights").max(1.)),
            ),
            format!(
                "Mỗi giờ  {}G   {} EXP   {:.1} rương",
                commas_f(f("gold") * 3600. / t, 0),
                commas_f(f("xp") * 3600. / t, 0),
                f("boxes") * 3600. / t
            ),
        ];
        let mut rows: Vec<(&String, f64)> = damage.iter().map(|(h, v)| (h, v.as_f64().unwrap_or(0.))).collect();
        rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)); // stable, like sorted
        for (h, v) in rows {
            let name = hero(need(h.parse().ok(), "hero")?)?;
            let bar = "━".repeat(round(22. * v / dmg.max(1.)).max(0) as usize);
            out.push(format!(
                "{name:7}  {}  {}  {:.1} DPS",
                ljust(&bar, 22),
                percent(v / dmg.max(1.)),
                v / t
            ));
        }
        let taken = need(r["taken"].as_object(), "taken")?;
        let healing = need(r["healing"].as_object(), "healing")?;
        let mut keys: Vec<&String> = taken.keys().chain(healing.keys()).collect();
        keys.sort();
        keys.dedup();
        for h in keys {
            let name = hero(need(h.parse().ok(), "hero")?)?;
            let a = taken.get(h).and_then(Value::as_i64).unwrap_or(0);
            let b = healing.get(h).and_then(Value::as_i64).unwrap_or(0);
            out.push(format!("{name:7}  Nhận {} ST · Hồi {} HP", commas(a), commas(b)));
        }
        let rows = need(g.get("analytics").and_then(Value::as_array), "analytics")?;
        let last: Vec<String> = rows[rows.len().saturating_sub(7)..].iter().map(|r| crate::pyjson::py_str(&r["gold"])).collect();
        out.push(format!("Vàng / 1 phút  {}", last.join(" ")));
        Ok(out)
    }
}

/// a + b for two JSON numbers, int while both are ints.
fn add(a: &Value, b: &Value) -> Step<Value> {
    match (a.as_i64(), b.as_i64()) {
        (Some(x), Some(y)) => Ok(need(x.checked_add(y), "overflow")?.into()),
        _ => {
            let s = need(a.as_f64(), "number")? + need(b.as_f64(), "number")?;
            Ok(need(serde_json::Number::from_f64(s), "number")?.into())
        }
    }
}

/// A request through afk_view, for the host's tests.
#[derive(serde::Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum ViewRequest {
    Label { item: Value },
    Details { item: Value },
    Status { state: Map<String, Value> },
    StatusLines { state: Map<String, Value> },
    Tmux { state: Map<String, Value> },
    TeamCp { state: Map<String, Value> },
    Summary { state: Map<String, Value> },
    Lines { state: Map<String, Value> },
    Week { day: String },
    Tables,
}

impl ViewRequest {
    pub fn run(self) -> Option<Value> {
        let v = Views::bundled().ok()?;
        Some(match self {
            ViewRequest::Label { item } => json!(v.label(&item).ok()?),
            ViewRequest::Details { item } => json!(v.details(&item).ok()?),
            ViewRequest::Status { state } => v.status(&state).ok()?,
            ViewRequest::StatusLines { state } => json!(Views::status_lines(&v.status(&state).ok()?).ok()?),
            ViewRequest::Tmux { state } => json!(v.tmux(&state).ok()?),
            ViewRequest::TeamCp { state } => json!(v.team_cp(&state).ok()?),
            ViewRequest::Summary { state } => Views::summary(&state).ok()?,
            ViewRequest::Lines { state } => json!(v.lines(&state).ok()?),
            ViewRequest::Week { day } => {
                let (label, featured, title) = crate::host::Host::new().week(&day)?;
                json!([label, featured, title])
            }
            ViewRequest::Tables => v.tables,
        })
    }
}
