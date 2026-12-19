//! Build the farm and boss teams from the save, as engine.activity_team does:
//! group (saved sets), profile (loot.unit payload, then build.rs), lineup and
//! synergy. Reads only. Where Python would write while building a team (a
//! missing kit row or a worn item without a rune list), stop and let it run.
use crate::build::Build;
use serde::Deserialize;
use serde_json::{json, Map, Value};

#[derive(Deserialize)]
pub struct Data {
    /// engine.BASE: hero base stats, rare heroes already ×1.1
    base: Vec<[f64; 2]>,
    pub kit: Vec<usize>,
    pub element: Vec<i64>,
    /// config.cosmetics["skins"][i] → (stat, value)
    skins: Vec<(String, f64)>,
    titles: Map<String, Value>,
    monsters: i64,
    skin_count: i64,
    /// config.monsters[z]["boss"]
    boss: Vec<f64>,
    pub names: Vec<String>,
    /// engine.boss_name(s) for s in 1..=100
    #[serde(default)]
    pub bosses: Vec<String>,
    /// engine.NAMES[slot][hero], engine.RARITY, engine.UNIT
    #[serde(default)]
    pub items: Vec<Vec<String>>,
    #[serde(default)]
    pub rarity: Vec<String>,
    #[serde(default)]
    pub units: Map<String, Value>,
    #[serde(default)]
    pub tables: crate::items::Tables,
    /// forms.NAMES and engine.DIFFICULTY, for the hero actions
    #[serde(default)]
    pub forms: Vec<Vec<String>>,
    #[serde(default)]
    pub difficulty: Vec<String>,
}

type Step<T> = Result<T, &'static str>;
fn need<T>(v: Option<T>, why: &'static str) -> Step<T> {
    v.ok_or(why)
}

/// engine.group(g, mode): a saved set overrides team, kit, pet and orders, and
/// its gear ids pick items without moving them.
pub struct View<'a> {
    g: &'a Map<String, Value>,
    over: Map<String, Value>,
}
impl View<'_> {
    /// what a saved set replaces in the save (empty when none applies)
    pub fn overrides(&self) -> &Map<String, Value> {
        &self.over
    }
    fn get(&self, k: &str) -> Option<&Value> {
        self.over.get(k).or_else(|| self.g.get(k))
    }
    fn has(&self, k: &str) -> bool {
        self.over.contains_key(k) || self.g.contains_key(k)
    }
}

fn meta(item: &Value) -> Option<&Map<String, Value>> {
    item.as_array()?.get(7)?.as_object()
}
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Number(n)) => n.as_f64() != Some(0.),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
        Some(Value::Bool(true)) => true,
    }
}

pub fn group<'a>(g: &'a Map<String, Value>, mode: usize) -> Step<View<'a>> {
    let mut mode = mode;
    if mode == 0 && g.get("priority").and_then(Value::as_i64) == Some(1) {
        mode = 2;
    }
    let mut view = View { g, over: Map::new() };
    if !truthy(g.get("auto_sets")) {
        return Ok(view);
    }
    let preset = need(g.get("presets").and_then(Value::as_array), "presets")?;
    let preset = match preset.get(mode) {
        Some(Value::Object(p)) => p,
        Some(Value::Null) => return Ok(view),
        _ => return Err("presets"),
    };
    if preset.is_empty() {
        return Ok(view);
    }
    if let Some(Value::Array(m)) = g.get("mission") {
        if let (Some(h), Some(team)) = (m.first(), preset.get("team").and_then(Value::as_array)) {
            if team.contains(h) {
                return Ok(view);
            }
        }
    }
    for (k, v) in preset {
        if k != "gear" {
            view.over.insert(k.clone(), v.clone());
        }
    }
    if let Some(saved) = preset.get("gear").filter(|v| truthy(Some(v))) {
        let saved = need(saved.as_object(), "presets")?;
        let rows = need(g.get("gear").and_then(Value::as_array), "gear")?;
        let mut pool: Vec<(Value, &Value)> = vec![];
        let worn = rows.iter().filter_map(Value::as_array).flatten();
        let bag = need(g.get("bag").and_then(Value::as_array), "bag")?;
        for i in worn.chain(bag) {
            if truthy(Some(i)) {
                if let Some(uid) = meta(i).and_then(|m| m.get("uid")) {
                    match pool.iter_mut().find(|(k, _)| k == uid) {
                        Some(slot) => slot.1 = i,
                        None => pool.push((uid.clone(), i)),
                    }
                }
            }
        }
        let mut out: Vec<Value> = rows.clone();
        for (key, row) in saved {
            let h: usize = need(key.parse().ok(), "presets")?;
            let row = need(row.as_array(), "presets")?;
            for (slot, want) in row.iter().enumerate() {
                let Some((_, item)) = pool.iter().find(|(k, _)| k == want) else {
                    continue;
                };
                let owner = item.get(0).and_then(Value::as_i64);
                let target = need(out.get_mut(h).and_then(Value::as_array_mut), "gear")?;
                if owner == Some(h as i64) && slot < target.len() {
                    target[slot] = (*item).clone();
                }
            }
        }
        view.over.insert("gear".into(), Value::Array(out));
    }
    Ok(view)
}

fn ints(v: Option<&Value>) -> Vec<Value> {
    v.and_then(Value::as_array).cloned().unwrap_or_default()
}

/// loot.unit via native.unit's payload, for hero h with its worn gear.
pub fn profile(v: &View, data: &Data, h: usize) -> Step<Value> {
    profile_with(v, data, h, None)
}

/// loot.unit with `item` worn in its own slot (engine.profile(g, h, item)).
/// Rune sockets still come from the gear the hero wears.
pub fn profile_with(v: &View, data: &Data, h: usize, item: Option<&Value>) -> Step<Value> {
    let hero_count = data.base.len();
    let kit_rows = need(v.get("kit").and_then(Value::as_array), "kit")?;
    if kit_rows.len() < hero_count {
        return Err("kit"); // kits.state would append rows
    }
    let loadout = need(kit_rows.get(h), "kit")?.clone();
    let rows = need(v.get("gear").and_then(Value::as_array), "gear")?;
    let worn = need(rows.get(h), "gear")?.clone();
    let mut gear = worn.clone();
    if let Some(item) = item {
        let slot = need(item.get(1).and_then(Value::as_u64), "item")? as usize;
        *need(gear.get_mut(slot), "item")? = item.clone();
    }
    let mut sockets = vec![];
    if v.has("rune_bag") {
        // runes.hero_runes on the real gear (a saved set's items are the same objects)
        for (slot, i) in need(worn.as_array(), "gear")?.iter().enumerate() {
            if !truthy(Some(i)) {
                continue;
            }
            let arr = need(i.as_array(), "gear")?;
            if arr.len() > 7 {
                let m = need(arr[7].as_object(), "meta")?;
                match m.get("runes") {
                    Some(Value::Array(rs)) => sockets.extend(rs.iter().cloned()),
                    Some(_) => return Err("runes"),
                    // runes.socketed() adds "runes": [] to the worn item. Callers that
                    // own the save record it; others hand the work back to Python.
                    None if !v.over.contains_key("gear") && note_rune_list(h, slot) => {}
                    None => return Err("runes"),
                }
            }
        }
    }
    let at = |k: &str| -> Value {
        v.get(k)
            .and_then(Value::as_array)
            .and_then(|a| a.get(h))
            .cloned()
            .unwrap_or(json!(0))
    };
    let reborn = v.has("reborn");
    let codex = v.get("codex").and_then(Value::as_object);
    let big = codex.map_or(0, |c| c.values().filter(|n| n.as_f64().is_some_and(|n| n >= 500.)).count());
    let mut album: Vec<String> = vec![];
    for a in ints(v.get("album")) {
        if !(a.is_string() || a.is_i64()) {
            return Err("album");
        }
        let key = a.to_string();
        if !album.contains(&key) {
            album.push(key);
        }
    }
    let record = v.get("record").and_then(Value::as_i64).unwrap_or(0);
    let pets_have = ints(v.get("pets")).iter().filter(|n| truthy(Some(n))).count();
    let skins_have = ints(v.get("skins")).len();
    let training = json!({
        "mastery": at("mastery"),
        "albums": [
            [album.len(), 60],
            [big, data.monsters],
            [record.min(100), 100],
            [pets_have, 9],
            [skins_have, data.skin_count],
        ],
        "breaks": if reborn { at("breaks") } else { json!(0) },
        "reborn": if reborn { at("reborn") } else { json!(0) },
    });
    let skin = match v.get("skin").and_then(Value::as_array).and_then(|a| a.get(h)) {
        None | Some(Value::Null) => Value::Null,
        Some(s) => {
            let k = need(s.as_u64(), "skin")? as usize;
            let (stat, value) = need(data.skins.get(k), "skin")?;
            json!([stat, value])
        }
    };
    let title = match v.get("title") {
        None => data.titles.get("").cloned().unwrap_or(Value::Null),
        Some(Value::String(t)) => data.titles.get(t).cloned().unwrap_or(Value::Null),
        Some(_) => return Err("title"),
    };
    let orders = v
        .get("orders")
        .and_then(Value::as_object)
        .and_then(|o| o.get(&h.to_string()))
        .cloned()
        .unwrap_or(json!({}));
    let payload = json!({
        "hero": h,
        "base": data.base[h],
        "kit": data.kit[h],
        "element": data.element[h],
        "level": need(v.get("level").and_then(|l| l.get(h)), "level")?,
        "rune": need(v.get("runes").and_then(|r| r.get(4)), "runes")?,
        "souls": need(v.get("souls"), "souls")?,
        "gear": gear,
        "sockets": sockets,
        "loadout": loadout,
        "training": training,
        "stars": at("stars"),
        "skin": skin,
        "title": title,
        "pets": need(v.get("pets"), "pets")?,
        "pet": need(v.get("pet"), "pet")?,
        "legacy": v.get("legacy").cloned().unwrap_or(json!([])),
        "orders": orders,
    });
    let build: Build = need(serde_json::from_value(payload).ok(), "build")?;
    need(build.resolve(), "build")
}

const BLANK: [i64; 3] = [0, 0, 0];

pub fn blank() -> Value {
    json!([0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, 0, false, false, false, 0, 0, 0, 0, 0, 0, 0, 1, [], []])
}
fn is_blank(u: &Value) -> bool {
    u[1].as_f64() == Some(0.) && u[2].as_f64() == Some(0.)
}

/// engine.bonds + engine.synergy on resolved unit lists.
pub fn synergy(team: &mut [Value], data: &Data) -> Step<()> {
    let units: Vec<usize> = (0..team.len()).filter(|&i| !is_blank(&team[i])).collect();
    let elements: Vec<i64> = units
        .iter()
        .map(|&i| team[i][20].as_i64().unwrap_or(0))
        .filter(|&e| e != 0)
        .collect();
    let mut bonds: Vec<(Option<i64>, &str, f64)> = vec![];
    let mut distinct: Vec<i64> = elements.clone();
    distinct.sort_unstable();
    distinct.dedup();
    for &el in &distinct {
        if elements.iter().filter(|&&e| e == el).count() >= 2 {
            bonds.push((Some(el), "elem", 15.));
        }
    }
    if distinct.len() >= 3 {
        bonds.push((None, "atk", 8.));
    }
    let kits: Vec<usize> = units
        .iter()
        .map(|&i| data.kit[team[i][0].as_u64().unwrap_or(0) as usize])
        .collect();
    if kits.contains(&0) && kits.iter().any(|k| matches!(k, 3 | 7)) {
        bonds.push((None, "hp", 10.));
    }
    for (el, field, value) in bonds {
        for u in team.iter_mut() {
            if is_blank(u) || el.is_some_and(|el| u[20].as_i64() != Some(el)) {
                continue;
            }
            if field == "elem" {
                u[19] = match &u[19] {
                    Value::Number(n) if n.is_i64() => json!(n.as_i64().unwrap() + value as i64),
                    Value::Number(n) => json!(n.as_f64().unwrap() + value),
                    _ => return Err("synergy"),
                };
            } else {
                let i = if field == "atk" { 1 } else { 2 };
                let x = need(u[i].as_f64(), "synergy")?;
                let r = (x * (1. + value / 100.)).round_ties_even();
                if r.abs() >= 9e15 {
                    return Err("synergy");
                }
                u[i] = json!(r as i64);
            }
        }
    }
    let _ = BLANK;
    Ok(())
}

/// engine.activity_team(g, mode) as resolved unit lists.
pub fn team(g: &Map<String, Value>, data: &Data, mode: usize) -> Step<Vec<Value>> {
    let view = group(g, mode)?;
    let ids = need(view.get("team").and_then(Value::as_array), "team")?.clone();
    let mut out = vec![];
    for h in ids {
        let h = need(h.as_i64(), "team")?;
        out.push(if h == -1 {
            blank()
        } else {
            let h = need(usize::try_from(h).ok().filter(|&h| h < data.base.len()), "team")?;
            profile(&view, data, h)?
        });
    }
    synergy(&mut out, data)?;
    Ok(out)
}

/// native.snapshot for a fight with this team.
pub fn battle(team: &[Value], data: &Data, stage: i64, boss: bool, overrides: &Value) -> Step<Value> {
    if team.len() != 3 {
        return Err("team");
    }
    let mut units = vec![];
    let mut kits = vec![];
    for u in team {
        if u[1].as_f64().is_none_or(|v| v.abs() > 1e14) || u[2].as_f64().is_none_or(|v| v.abs() > 1e14) {
            return Err("range");
        }
        let mut u = u.clone();
        for i in 11..14 {
            u[i] = json!(truthy(Some(&u[i])));
        }
        kits.push(data.kit[need(u[0].as_u64(), "team")? as usize]);
        units.push(u);
    }
    let scale = if boss {
        *need(data.boss.get(((stage - 1).div_euclid(10)).rem_euclid(10) as usize), "boss")?
    } else {
        1.
    };
    Ok(json!({
        "team": units, "kits": kits, "stage": stage, "boss": boss, "variant": 0, "floor": 0,
        "rule": "", "daily": 0, "start": null, "boss_scale": scale, "override_stats": overrides,
    }))
}

thread_local! {
    static RUNE_KEEP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static RUNE_LISTS: std::cell::RefCell<Option<Vec<(usize, usize)>>> = const { std::cell::RefCell::new(None) };
}

fn note_rune_list(h: usize, slot: usize) -> bool {
    RUNE_LISTS.with(|r| match r.borrow_mut().as_mut() {
        Some(list) => {
            if !list.contains(&(h, slot)) {
                list.push((h, slot));
            }
            true
        }
        None => false,
    })
}

/// Start recording the rune lists Python adds while units are built.
pub fn begin_rune_lists() {
    RUNE_LISTS.with(|r| {
        let mut r = r.borrow_mut();
        if !(RUNE_KEEP.get() && r.is_some()) {
            *r = Some(vec![]);
        }
    });
}

/// The web adapter owns its save for the whole call: record every rune list
/// Python would add, whoever builds the unit, until it is turned off.
pub fn keep_rune_lists(on: bool) {
    RUNE_KEEP.set(on);
    RUNE_LISTS.with(|r| *r.borrow_mut() = on.then(Vec::new));
}

/// Add the recorded rune lists to the worn items. Call before any item moves,
/// since a note names a gear position.
pub fn settle_rune_lists(g: &mut Map<String, Value>) {
    let list = RUNE_LISTS.with(|r| r.borrow_mut().as_mut().map(std::mem::take)).unwrap_or_default();
    for (h, slot) in list {
        if let Some(m) = g
            .get_mut("gear")
            .and_then(|rows| rows.get_mut(h))
            .and_then(|row| row.get_mut(slot))
            .and_then(|i| i.get_mut(7))
            .and_then(Value::as_object_mut)
        {
            m.entry("runes").or_insert_with(|| Value::Array(vec![]));
        }
    }
}

/// Units built from now on hand a missing rune list back to Python.
pub fn no_rune_lists() {
    if !RUNE_KEEP.get() {
        RUNE_LISTS.with(|r| *r.borrow_mut() = None);
    }
}

pub fn end_rune_lists(g: &mut Map<String, Value>) {
    settle_rune_lists(g);
    no_rune_lists();
}

/// engine.lineup(g): the team as saved, with synergy, no saved set.
pub fn lineup(g: &Map<String, Value>, data: &Data) -> Step<Vec<Value>> {
    let view = plain(g);
    let ids = need(g.get("team").and_then(Value::as_array), "team")?.clone();
    let mut out = vec![];
    for h in ids {
        let h = need(h.as_i64(), "team")?;
        out.push(if h == -1 {
            blank()
        } else {
            let h = need(usize::try_from(h).ok().filter(|&h| h < data.base.len()), "team")?;
            profile(&view, data, h)?
        });
    }
    synergy(&mut out, data)?;
    Ok(out)
}

/// A view of the save itself, without a saved set.
pub fn plain(g: &Map<String, Value>) -> View<'_> {
    View { g, over: Map::new() }
}

/// loot.rating on a resolved unit list.
pub fn rating(u: &Value) -> Step<f64> {
    let f = |i: usize| -> Step<f64> {
        match &u[i] {
            Value::Bool(b) => Ok(f64::from(u8::from(*b))),
            v => need(v.as_f64(), "unit"),
        }
    };
    let (atk, speed, crit, bonus) = (f(1)?, f(3)?, f(4)?, f(5)?);
    let echo = if f(11)? != 0. { 1.25 } else { 1. };
    let dps = atk * speed * (1. + crit / 100. * (0.5 + bonus / 100.)) * echo;
    let mut damage = dps * (1. + f(8)? / 200. + f(9)? / 500. + 0.1 * f(13)?);
    damage *= (1. + f(15)? / 300.) * (1. + f(19)? / 150.);
    for act in need(u[22].as_array(), "unit")? {
        let mult = need(act[2].as_f64(), "unit")?;
        let cd = need(act[1].as_f64(), "unit")?;
        let hits = need(act[4].as_f64(), "unit")?.max(1.);
        let all = matches!(act[3].as_str(), Some("all" | "rand5"));
        damage *= 1. + mult * hits * if all { 2. } else { 1. } / cd * 2.;
    }
    let mut special = std::collections::HashMap::new();
    for pair in need(u[23].as_array(), "unit")? {
        special.insert(need(pair[0].as_str(), "unit")?, need(pair[1].as_f64(), "unit")?);
    }
    let sp = |k: &str| special.get(k).copied().unwrap_or(0.);
    damage *= 1. + (sp("double") + sp("execute") / 3. + sp("fury") / 2.) / 100.;
    let mut life = (f(2)? + damage * f(7)? / 40.)
        / ((1. - 0.6 * f(6)? / 100.) * (1. - 0.5 * f(10)? / 100.));
    life *= (1. + f(16)? / 200.) * (1. + f(17)? / 25.) * (1. + f(18)? / 400.);
    life *= 1. + (sp("undying") + sp("guardian") * 2. + sp("thorns")) / 100.;
    let tank = u[0].as_i64() == Some(0);
    let ward = 1. + 0.2 * f(12)?;
    Ok(damage.powf(if tank { 0.48 } else { 0.68 }) * (life * ward).powf(if tank { 0.52 } else { 0.32 }))
}
