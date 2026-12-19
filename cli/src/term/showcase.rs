//! afk_sh/showcase.py: the 24 x 12 portraits of heroes and pets for the
//! wardrobe, pet and classic battle views, and their frames.
use super::colors::{gradient, shade, shine, DIM, HERO as HERO_TINT, TITLE};
use super::game::{consts, int_at, s, strs};
use super::{fmod, int, pyround, Row, Tint, DATA};
use serde_json::Value;
use std::f64::consts::TAU;

pub const W: i64 = 24;
pub const H: i64 = 12;
const CX: i64 = 11;
const EYE: Tint = Tint::B(231, true);
pub const RARITY_TINT: [i64; 3] = [250, 75, 213];

pub struct Canvas {
    w: i64,
    h: i64,
    ch: Vec<Vec<char>>,
    tint: Vec<Vec<Tint>>,
}

impl Canvas {
    pub fn new(w: i64, h: i64) -> Canvas {
        Canvas { w, h, ch: vec![vec![' '; w as usize]; h as usize], tint: vec![vec![Tint::No; w as usize]; h as usize] }
    }
    /// Canvas.put with a colour per character; spaces are transparent
    pub fn put_by(&mut self, y: i64, x: i64, text: &str, tint: &dyn Fn(char) -> Tint, under: bool) {
        for (i, ch) in text.chars().enumerate() {
            let cx = x + i as i64;
            if ch == ' ' || !(0 <= y && y < self.h && 0 <= cx && cx < self.w) {
                continue;
            }
            if under && self.ch[y as usize][cx as usize] != ' ' {
                continue;
            }
            self.ch[y as usize][cx as usize] = ch;
            self.tint[y as usize][cx as usize] = tint(ch);
        }
    }
    pub fn put(&mut self, y: i64, x: i64, text: &str, tint: Tint) {
        self.put_by(y, x, text, &|_| tint, false);
    }
    pub fn under(&mut self, y: i64, x: i64, text: &str, tint: Tint) {
        self.put_by(y, x, text, &|_| tint, true);
    }
    pub fn rows(&self) -> Vec<Row> {
        self.ch.iter().zip(&self.tint).map(|(r, t)| (r.iter().collect(), t.clone())).collect()
    }
}

pub fn blinking(t: f64, period: f64, offset: f64) -> bool {
    fmod(t + offset, period) < 0.16
}

/// showcase.aura: orbiting glyphs for rare looks, rising motes otherwise
pub fn aura(cv: &mut Canvas, t: f64, glyph: &str, tint: Tint, count: i64, rare: bool) {
    if glyph.is_empty() {
        return;
    }
    if rare {
        for i in 0..count {
            let mut a = t * 1.3 + i as f64 * TAU / count as f64;
            let x = CX + pyround(10. * a.cos());
            let y = 5 + pyround(5. * a.sin());
            let near = (i + (t * 3.) as i64).rem_euclid(count) == 0;
            let k = match tint {
                Tint::C(n) | Tint::B(n, _) if near => Tint::B(n, true),
                other => other,
            };
            cv.under(y, x, glyph, if near { k } else { tint });
            a -= 0.35;
            cv.under(5 + pyround(5. * a.sin()), CX + pyround(10. * a.cos()), "·", Tint::C(DIM));
        }
    } else {
        for i in 0..count {
            let span = (H - 2) as f64;
            let y = H - 2 - fmod(t * 1.6 + i as f64 * span / count as f64, span) as i64;
            let x = [2, 20, 5, 17][(i % 4) as usize];
            cv.under(y, x, glyph, tint);
        }
    }
}

/// showcase.hero_parts
pub fn spec_of(h: i64, skin: Option<i64>) -> serde_json::Map<String, Value> {
    let mut out = consts("showcase", "HERO")[h as usize].as_object().cloned().unwrap_or_default();
    out.insert("main".into(), Value::from(HERO_TINT[h as usize]));
    let motes = out.get("motes").cloned().unwrap_or(Value::Null);
    out.insert("aura".into(), motes);
    if let Some(s) = skin.and_then(|k| consts("showcase", "SKIN").get(k.to_string())).and_then(Value::as_object) {
        for (k, v) in s {
            out.insert(k.clone(), v.clone());
        }
    }
    out
}

/// The rarity of each visible worn part, by name (showcase.gear_tints)
#[derive(Default, Clone, Copy)]
pub struct Gear {
    pub weapon: Option<i64>,
    pub armor: Option<i64>,
    pub helm: Option<i64>,
    pub off: Option<i64>,
}

fn table(module: &str, name: &str, key: &str) -> Vec<String> {
    strs(&consts(module, name)[key])
}

/// showcase.hero: a hero portrait as (text, colours) rows
#[allow(clippy::too_many_arguments)]
pub fn hero(h: i64, skin: Option<i64>, t: f64, rarity: i64, bare: bool, reborn: i64, gear: Gear, uniform: i64) -> Vec<Row> {
    let sp = spec_of(h, skin);
    let mut main = int(&sp["main"]);
    let mut accent = int(&sp["accent"]);
    let mut aura_glyph = sp.get("aura").and_then(Value::as_str).map(str::to_string);
    let uniforms = consts("showcase", "UNIFORMS");
    if let Some(u) = uniforms.get(uniform.to_string()) {
        main = int(&u[0]);
        accent = int(&u[1]);
        aura_glyph = Some(s(&u[2]));
    }
    let worn = |part: Option<i64>, fallback: Tint, i: i64, n: i64| -> Tint {
        match part {
            None => fallback,
            Some(r) => match shine(r, i, n, t) {
                Tint::C(k) => Tint::B(k, true),
                other => other,
            },
        }
    };
    let swing = fmod(t, 4.5) < 0.6;
    let sw = i64::from(swing);
    let mut cv = Canvas::new(W, H);
    let bob = ((t * 1.4) as i64).rem_euclid(2);
    let x0 = CX - 3;
    let flag = |k: &str| sp.get(k).is_some_and(super::truthy);
    if flag("wings") {
        let wing = strs(&consts("showcase", "WING")[bob as usize]);
        for (y, row) in wing.iter().enumerate() {
            cv.put(4 + y as i64, x0 - 4, row, Tint::C(accent));
            let mirror: String = row.chars().rev().map(|c| if c == '╲' { '╱' } else { c }).collect();
            cv.put(4 + y as i64, x0 + 7, &mirror, Tint::C(accent));
        }
    }
    if flag("cape") {
        let cape = int(&sp["cape"]);
        for (y, row) in strs(&consts("showcase", "CAPE")[bob as usize]).iter().enumerate() {
            cv.put(5 + y as i64, x0 - 2, row, Tint::C(cape));
        }
    }
    if flag("quiver") {
        cv.put(4, x0 - 2, "⇡⇡", Tint::C(accent));
        cv.put(5, x0 - 1, "▐", Tint::C(94));
    }
    if flag("scarf") {
        cv.put(5, x0 - 4, if bob != 0 { "≈≈~" } else { "~≈≈" }, Tint::C(int(&sp["scarf"])));
    }
    if flag("tail") {
        cv.put(9, x0 - 3, if bob != 0 { "~≈" } else { "≈~" }, Tint::C(accent));
    }
    let hat = strs(&sp["hat"]);
    cv.put(1, x0, &hat[0], worn(gear.helm, Tint::B(super::colors::shade_i(accent, 1), true), 0, 1));
    if flag("halo") {
        let glow = if ((t * 3.) as i64).rem_euclid(3) != 0 { Tint::B(229, true) } else { Tint::B(231, true) };
        cv.put(0, x0 + 1, if bob != 0 { "˙  ˙" } else { " ˙ ˙" }, Tint::C(229));
        let mark = if hat[0].contains('○') { "○".to_string() } else { hat[0].chars().nth(3).map(String::from).unwrap_or_default() };
        cv.put(1, x0 + 3, &mark, glow);
    }
    cv.put(2, x0, &hat[1], worn(gear.helm, Tint::C(super::colors::shade_i(main, 1)), 0, 1));
    let eye = if blinking(t, 3.4, h as f64 * 0.7) { "─".to_string() } else { s(&sp["eyes"]) };
    let side = sp.get("side").map_or("│".to_string(), s);
    let eye_c = eye.chars().next().unwrap_or(' ');
    cv.put_by(3, x0, &format!("{side} {eye} {eye} {side}"), &|ch| if ch == eye_c { EYE } else { Tint::C(main) }, false);
    cv.put(4, x0, " ╰─┬─╯ ", Tint::C(main));
    for (y, row) in table("showcase", "BODY", &s(&sp["body"])).iter().enumerate() {
        let body = gradient(Tint::C(main), y as i64, 5);
        let trim = worn(gear.armor, Tint::C(accent), y as i64, 5);
        cv.put_by(5 + y as i64, x0 - 1, row, &|ch| if "▓░▒═◆".contains(ch) { trim } else { body }, false);
    }
    let weapon = table("showcase", "WEAPON", &s(&sp["weapon"]));
    let wl = weapon.len() as i64;
    let glint = ((t * 4.) as i64).rem_euclid(wl + 8);
    let top = 1 + i64::from(wl < 6) + bob - sw;
    for (y, row) in weapon.iter().enumerate() {
        let y = y as i64;
        let own = if y < 2 { Tint::B(super::colors::shade_i(accent, 1), true) } else { gradient(Tint::C(main), y, wl) };
        cv.put(top + y, CX + 5 + sw, row, worn(gear.weapon, own, y, wl));
        if glint == wl - 1 - y && !row.trim().is_empty() {
            let len = row.chars().count() as i64;
            let k = len - row.trim_start().chars().count() as i64 + row.trim().chars().count() as i64 / 2;
            cv.put(top + y, CX + 5 + k, "✦", Tint::B(231, true));
        }
    }
    if swing {
        for (dy, dx, ch) in [(1, 9, "·"), (2, 10, "╲"), (3, 11, "│"), (4, 10, "╱"), (5, 9, "·")] {
            cv.put(dy, CX + dx, ch, if (2..=4).contains(&dy) { Tint::B(231, true) } else { Tint::B(super::colors::shade_i(accent, 1), true) });
        }
    }
    if flag("off") {
        let off = s(&sp["off"]);
        let lift = if off == "spark" || off == "cross" { bob } else { 0 };
        for (y, row) in table("showcase", "OFF", &off).iter().enumerate() {
            cv.put(5 + y as i64 - lift, x0 - 4, row, worn(gear.off, Tint::C(accent), 0, 1));
        }
    }
    if reborn != 0 {
        aura(&mut cv, t, "✧", Tint::C(229), 3 + reborn, true);
    }
    if uniforms.get(uniform.to_string()).is_some() {
        let a = aura_glyph.clone().unwrap_or_default();
        cv.put(6, CX, &a, Tint::B(accent, true));
        cv.put(2 + bob, CX - 5, &a, Tint::C(accent));
    }
    if rarity == 2 {
        let phase = fmod(t * 2. + h as f64, 6.);
        cv.put(8 - phase as i64, CX - 6 + phase.sin() as i64, if phase < 3. { "✦" } else { "·" }, Tint::C(accent));
    }
    if bare {
        return cv.rows();
    }
    let sh = if rarity == 2 { "░▒▓▒░" } else { "─────" };
    let floor = if rarity >= 0 { RARITY_TINT[rarity as usize] } else { main };
    cv.put(10, CX - 6, &format!("  {sh}▁▁▁{}", sh.chars().rev().collect::<String>()), Tint::C(floor));
    aura(&mut cv, t, aura_glyph.as_deref().unwrap_or(""), Tint::C(accent), if rarity == 2 { 6 } else { 3 }, rarity == 2);
    cv.rows()
}

/// showcase.pet
pub fn pet(k: i64, evolved: bool, t: f64, owned: bool) -> Vec<Row> {
    let frames = &consts("showcase", "PET")[k as usize];
    let frame = strs(&frames[((t * 2.5) as i64).rem_euclid(2) as usize]);
    let hop = ((t * 2.5 + 0.5) as i64).rem_euclid(2);
    let mut body = int_at(consts("showcase", if evolved { "EVO_TINT" } else { "PET_TINT" }), k);
    if !owned {
        body = DIM;
    }
    let eye = if blinking(t, 3.0, k as f64 * 0.4) { '─' } else if evolved { '◕' } else { '•' };
    let mut cv = Canvas::new(W, H);
    let width = frame.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i64;
    let x0 = CX + 1 - width / 2;
    let y0 = H - 2 - frame.len() as i64 - hop;
    for (y, row) in frame.iter().enumerate() {
        let tone = if owned { gradient(Tint::C(body), y as i64, frame.len() as i64) } else { Tint::C(body) };
        let text = row.replace('e', &eye.to_string());
        cv.put_by(y0 + y as i64, x0, &text, &|ch| if ch == eye && owned { EYE } else { tone }, false);
    }
    let evo = int_at(consts("showcase", "EVO_TINT"), k);
    if evolved && owned {
        let crown = s(&consts("showcase", "CROWN")[k as usize]);
        cv.put(y0 - 1, CX + 1, &crown, if ((t * 2.) as i64).rem_euclid(2) != 0 { Tint::B(231, true) } else { Tint::B(evo, true) });
        aura(&mut cv, t, &s(&consts("showcase", "PET_AURA")[k as usize]), Tint::C(evo), 5, true);
    } else if owned {
        aura(&mut cv, t, "·", Tint::C(body), 2, false);
    }
    let sh = if evolved { "░▒▓▒░" } else { "─────" };
    cv.put(10, CX - 6, &format!("  {sh}▁▁▁{}", sh.chars().rev().collect::<String>()), Tint::C(if owned { body } else { DIM }));
    if !owned {
        cv.put(y0 - 1, CX + 1, "?", Tint::B(TITLE, true));
    }
    cv.rows()
}

/// showcase.framed: a portrait in a box, the label on the top edge
pub fn framed(rows: &[Row], border: Tint, label: &str) -> Vec<Row> {
    let inner = rows[0].0.chars().count();
    let label = if label.chars().count() + 4 <= inner {
        label.to_string()
    } else {
        format!("{}…", label.chars().take(inner.saturating_sub(5)).collect::<String>())
    };
    let head = format!("─ {label} ");
    let pad = inner.saturating_sub(head.chars().count());
    let top = format!("╭{head}{}╮", "─".repeat(pad));
    let mut out = vec![(top.clone(), vec![border; top.chars().count()])];
    for (text, tints) in rows {
        let mut t = vec![border];
        t.extend(tints.iter().copied());
        t.push(border);
        out.push((format!("│{text}│"), t));
    }
    out.push((format!("╰{}╯", "─".repeat(inner)), vec![border; inner + 2]));
    out
}

/// showcase.hero_parts main colour of a skin (for the pixel rig)
pub fn skin_count() -> usize {
    DATA["cosmetics"]["skins"].as_array().map_or(0, Vec::len)
}

/// shade of a tint, re-exported for callers of this module
pub fn lighter(t: Tint) -> Tint {
    shade(t, 1)
}
