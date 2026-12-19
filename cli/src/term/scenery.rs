//! afk_sh/scenery.py: shared stage dressing. Reads the timeline only.
use super::colors::{BAD, DIM, GOOD, HERO, TITLE};
use super::fight::{Fight, Frame};
use super::game::{boss_name, consts, int_at, pet_look, s, strs};
use super::{int, pyround, truthy, Tint};
use serde_json::{Map, Value};

/// A canvas the drawing helpers write text into.
pub trait Put {
    fn put(&mut self, y: i64, x: i64, text: &str, tint: Tint);
}

fn land(zone: i64) -> (String, String, String, i64) {
    let l = &consts("scenery", "LAND")[zone.rem_euclid(10) as usize];
    (s(&l[0]), s(&l[1]), s(&l[2]), int(&l[3]))
}

/// scenery.ground
pub fn ground(put: &mut dyn Put, width: i64, zone: i64, t: f64, quality: &str, floor: i64) {
    if quality == "low" {
        return;
    }
    let (outline, fleck, base, color) = land(zone);
    let mut x = 1;
    while x < width - 3 {
        put.put(floor, x, if x % 3 == 0 { &base } else { "▁▁" }, Tint::C(if x % 3 == 0 { color } else { 238 }));
        x += 5;
    }
    let mut x = width / 2 - 7;
    while x < width - 4 {
        put.put(floor - 2 - x.rem_euclid(2), x, &outline, Tint::C(238));
        x += 19;
    }
    if quality == "ultra" {
        for i in 0..width / 8 {
            let y = 1 + (i * 7 + (t * 3.) as i64).rem_euclid(floor - 1);
            put.put(y, (i * 29 + (t * 2.) as i64).rem_euclid(width), &fleck, Tint::C(color));
        }
    }
}

/// scenery.cue: the caption over the stage
pub fn cue(g: &Map<String, Value>, a: &Fight, recent: usize) -> (String, i64) {
    let t = super::num(&g["elapsed"]);
    let rec = &a.frames[..recent];
    for f in rec.iter().rev() {
        if t - f.at > 0.65 {
            break;
        }
        for (_, n, mark) in &f.hits {
            if mark == "♥" {
                return (format!("♥ Hộ chủ +{n}"), GOOD);
            }
        }
    }
    if truthy(&g["boss"]) {
        for event in &a.frames[recent..] {
            if event.at - t > 1.1 {
                break;
            }
            if event.actor >= 3 && !event.skill.is_empty() {
                return (format!("⚠ {} · {:.1}s", event.skill, event.at - t), BAD);
            }
        }
        if t < 0.42 {
            if let Some(foe) = g.get("_foe").filter(|f| truthy(f)) {
                return (format!("♛ {}", s(&consts("foes", "FOES")[foe.as_str().unwrap_or("")]["name"])), TITLE);
            }
            return (format!("♛ {}", boss_name(int(&g["stage"]))), TITLE);
        }
        for i in (1..rec.len()).rev() {
            if t - rec[i].at > 0.7 {
                break;
            }
            if rec[i].phase > rec[i - 1].phase {
                return (format!("◆ GIAI ĐOẠN {} ◆", rec[i].phase), BAD);
            }
        }
    }
    for event in rec.iter().rev() {
        if t - event.at > 0.65 {
            break;
        }
        if !event.skill.is_empty() && (0..3).contains(&event.actor) {
            let h = a.team[event.actor as usize].hero;
            if consts("scenery", "COMBOS").get(&event.skill).is_some() {
                return (format!("✦ {}", event.skill), TITLE);
            }
            return (event.skill.clone(), HERO[h as usize]);
        }
    }
    (String::new(), DIM)
}

/// scenery.companion: the active pet beside the party
pub fn companion(put: &mut dyn Put, g: &Map<String, Value>, recent: &[Frame], x: i64, floor: i64, t: f64) {
    let k = g.get("pet").map_or(-1, int);
    if k < 0 || !truthy(&g["pets"][k as usize]) {
        return;
    }
    let tint = int_at(consts("showcase", "PET_TINT"), k);
    let mut rows = pet_look(g, k);
    let elapsed = super::num(&g["elapsed"]);
    let tail = &recent[recent.len().saturating_sub(4)..];
    let mut hit = None;
    'outer: for f in tail.iter().rev() {
        if elapsed - f.at < 0.45 {
            for (i, n, _) in &f.hits {
                if *i < 3 && *n < 0 {
                    hit = Some(*i);
                    break 'outer;
                }
            }
        }
    }
    let resting = hit.is_none() && !truthy(&g["boss"]) && super::fmod(t, 8.) > 6.4;
    let hop = if hit.is_some() { 1 } else { i64::from(!resting && super::fmod(t * 4., 4.) < 1.) };
    let mut x = x;
    if resting {
        rows = rows.iter().map(|r| r.chars().map(|c| if "o•◕◉".contains(c) { '─' } else { c }).collect()).collect();
    } else if hit.is_none() {
        x += ((t * 3.) as i64).rem_euclid(2);
    }
    for (y, row) in rows.iter().enumerate() {
        put.put(floor - 2 - hop + y as i64, x, row, Tint::B(tint, true));
    }
    if hit.is_some() {
        let aid = tail.iter().any(|f| f.hits.iter().any(|h| h.2 == "♥"));
        put.put(floor - 4, x, if aid { "♥ Hộ chủ" } else { "!" }, Tint::B(if aid { GOOD } else { tint }, true));
    } else if resting {
        put.put(floor - 3, x + 4, "zZ", Tint::C(DIM));
    } else {
        put.put(floor, x + 2, if ((t * 5.) as i64).rem_euclid(2) != 0 { "ˎˏ" } else { "ˏˎ" }, Tint::C(tint));
    }
}

/// scenery.dissolve: a beaten foe sparkles away
pub fn dissolve(put: &mut dyn Put, y: i64, x: i64, age: f64) {
    for (i, sign) in "·✧✦✧·".chars().enumerate() {
        let i = i as i64;
        let dx = pyround((i - 2) as f64 * (1. + age * 4.));
        let glyph = if age < 0.24 { sign.to_string() } else { "·".to_string() };
        put.put(y - (age * (4 + i % 2) as f64) as i64, x + dx, &glyph, Tint::C(221));
    }
}

/// scenery.landmark: distant scenery between the two sides
pub fn landmark(put: &mut dyn Put, x: i64, zone: i64, _t: f64, floor: i64) {
    let rows = strs(&consts("scenery", "HORIZON")[zone.rem_euclid(10) as usize]);
    let color = land(zone).3;
    for (i, row) in rows.iter().enumerate() {
        put.put(floor - 4 + i as i64, x, row, Tint::C(if i == 0 { color } else { 241 - i as i64 }));
    }
}
