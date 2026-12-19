//! Read-only engine helpers the screens use (afk_sh/engine.py, forms.py,
//! battle_view.py lookups), over the save map and the exported tables.
use super::{int, truthy, DATA};
use serde_json::{Map, Value};

pub fn consts(module: &str, name: &str) -> &'static Value {
    &DATA["consts"][module][name]
}
pub fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}
pub fn strs(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().map(s).collect()).unwrap_or_default()
}

/// engine.HERO[h]
pub fn hero(h: i64) -> String {
    s(&consts("engine", "HERO")[h as usize])
}
/// engine.ZONE[zone]
pub fn zone(z: i64) -> String {
    let all = consts("engine", "ZONE");
    s(&all[z.rem_euclid(all.as_array().map_or(1, Vec::len) as i64) as usize])
}
pub fn monster(z: i64) -> String {
    s(&consts("engine", "MONSTER")[z.rem_euclid(10) as usize])
}

/// engine.boss_name
pub fn boss_name(st: i64) -> String {
    let base = monster((st - 1).div_euclid(10));
    let k = (st - 1).rem_euclid(10);
    if k == 9 {
        format!("Chúa Tể {base}")
    } else {
        format!("{base} {}", s(&consts("engine", "BOSS_TITLE")[k as usize]))
    }
}
/// engine.boss_trait
pub fn boss_trait(st: i64) -> String {
    s(&consts("arena", "TRAITS")[(st - 1).rem_euclid(10) as usize])
}

/// engine.appearance: an explicit None overrides the equipped skin
pub fn appearance(g: &Map<String, Value>, h: i64) -> Option<i64> {
    if let Some(v) = g.get("appearance").and_then(|a| a.get(h.to_string())) {
        return v.as_i64();
    }
    g.get("skin").and_then(|s| s.get(h as usize)).and_then(Value::as_i64)
}

/// forms.current
pub fn form(g: &Map<String, Value>, h: i64) -> i64 {
    if let Some(v) = g.get("_preview_form") {
        return int(v);
    }
    let top = if g.get("reborn").is_some_and(|r| truthy(&r[h as usize])) {
        4
    } else if g.get("breaks").is_some_and(truthy) {
        (int(&g["breaks"][h as usize]) / 5).min(3)
    } else {
        0
    };
    match g.get("form_pins").and_then(|p| p.get(h.to_string())) {
        Some(Value::Number(n)) if n.is_i64() && (0..=top).contains(&n.as_i64().unwrap_or(-1)) => n.as_i64().unwrap_or(0),
        Some(Value::Bool(b)) if i64::from(*b) <= top => i64::from(*b),
        _ => top,
    }
}
/// len(forms.NAMES)
pub fn form_heroes() -> i64 {
    consts("forms", "NAMES").as_array().map_or(0, Vec::len) as i64
}

/// arena.kit(u): the hero's kit index
pub fn kit(hero: i64) -> i64 {
    int(&DATA["heroes"][hero as usize]["kit"])
}

/// kits.kit_of(h)
pub fn kit_of(h: i64) -> &'static Value {
    let kits = consts("kits", "KITS");
    if (h as usize) < kits.as_array().map_or(0, Vec::len) {
        &kits[h as usize]
    } else {
        &kits[kit(h) as usize]
    }
}
/// forms.signature(h): the name of the hero's signature active
pub fn signature(h: i64) -> String {
    let n = int(&consts("forms", "SIGNATURE")[h as usize]);
    s(&kit_of(h)["actives"][n as usize]["name"])
}

/// events.SKINS[skin]["rarity"]
pub fn skin_rarity(skin: i64) -> i64 {
    int(&DATA["cosmetics"]["skins"][skin as usize]["rarity"])
}

/// engine.pet_look
pub fn pet_look(g: &Map<String, Value>, k: i64) -> Vec<String> {
    let evolved = int(&g["pets"][k as usize]) >= 10;
    strs(&consts("engine", if evolved { "PET_EVOLVED" } else { "PET_SPRITE" })[k as usize])
}

/// battle_view.TINT[zone % len]
pub fn tint(zone: i64) -> i64 {
    let t = consts("battle_view", "TINT");
    int(&t[zone.rem_euclid(t.as_array().map_or(1, Vec::len) as i64) as usize])
}
/// battle_view.boss_tint
pub fn boss_tint(st: i64) -> i64 {
    let k = (st - 1).rem_euclid(10);
    consts("engine", "BOSS_TINT")[k as usize].as_i64().unwrap_or_else(|| tint((st - 1).div_euclid(10)))
}

/// battle_view.beast: a zone's pack member for this stage
pub fn beast(zone: i64, stage: i64, j: i64) -> Vec<String> {
    let packs = consts("battle_view", "PACKS");
    let pack = &packs[zone.rem_euclid(packs.as_array().map_or(1, Vec::len) as i64) as usize];
    let n = pack.as_array().map_or(1, Vec::len) as i64;
    strs(&pack[(stage + j * (1 + stage % 2)).rem_euclid(n) as usize])
}

/// str.center as Python pads
pub fn center(text: &str, n: usize) -> String {
    let len = text.chars().count();
    if len >= n {
        return text.to_string();
    }
    let gap = n - len;
    let left = gap / 2 + (gap & n & 1);
    format!("{}{text}{}", " ".repeat(left), " ".repeat(gap - left))
}
pub fn ljust(text: &str, n: usize) -> String {
    let len = text.chars().count();
    if len >= n { text.to_string() } else { format!("{text}{}", " ".repeat(n - len)) }
}
pub fn rjust(text: &str, n: usize) -> String {
    let len = text.chars().count();
    if len >= n { text.to_string() } else { format!("{}{text}", " ".repeat(n - len)) }
}
pub fn clen(text: &str) -> usize {
    text.chars().count()
}
/// text[a:b] in characters
pub fn slice(text: &str, a: usize, b: usize) -> String {
    text.chars().skip(a).take(b.saturating_sub(a)).collect()
}

/// battle_view.boss_art(s, phase)
pub fn boss_art(st: i64, phase: i64) -> Vec<String> {
    let arts = consts("battle_view", "BOSS_ART");
    let n = arts.as_array().map_or(1, Vec::len) as i64;
    let mut rows: Vec<String> = strs(&arts[((st - 1).div_euclid(10)).rem_euclid(n) as usize]).iter().map(|r| center(r, 11)).collect();
    let crown = s(&consts("engine", "BOSS_CROWN")[(st - 1).rem_euclid(10) as usize]);
    if !crown.is_empty() {
        let mut top: Vec<char> = rows[0].chars().collect();
        let c: Vec<char> = crown.chars().collect();
        top.splice(5..6, c);
        rows[0] = top.into_iter().collect();
    }
    if phase >= 2 {
        rows = rows.iter().map(|r| r.replace('◉', "✹").replace(['◣', '◢'], "▲")).collect();
        for n in [1, 3] {
            if let Some(r) = rows.get_mut(n) {
                let ch: Vec<char> = r.chars().collect();
                if ch.len() >= 2 {
                    *r = format!("≋{}≋", ch[1..ch.len() - 1].iter().collect::<String>());
                }
            }
        }
    }
    rows
}

/// engine.is_blank on a raw unit
pub fn blank_raw(u: &Value) -> bool {
    int(&u[2]) == 0 && int(&u[1]) == 0
}

/// table[i] as an int, with Python's negative indices
pub fn int_at(v: &Value, i: i64) -> i64 {
    let n = v.as_array().map_or(0, Vec::len) as i64;
    int(&v[(if i < 0 { n + i } else { i }) as usize])
}

/// Art for an added hero comes from its base kit. Save indices stay unchanged.
pub fn art_id(h: i64) -> i64 {
    if h >= 10 { kit(h) } else { h }
}
