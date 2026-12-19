//! afk_sh/vfx.py: battle effects for the large scene, one recipe per skill.
use super::bigscene::Stage;
use super::fight::{Fight, Frame};
use super::game::{appearance, consts, form, form_heroes, kit, signature, skin_rarity};
use super::scenery::Put;
use super::{floordiv, int, num, pyround, Tint};
use serde_json::{Map, Value};
use std::f64::consts::PI;

const DURATION: f64 = 0.7;
const TOP: i64 = 1;
const GROUND: i64 = 10;

fn pal(name: &str) -> Vec<i64> {
    consts("vfx", name).as_array().map(|a| a.iter().map(int).collect()).unwrap_or_default()
}

fn tone(palette: &[i64], k: i64) -> Tint {
    Tint::B(palette[k.clamp(0, palette.len() as i64 - 1) as usize], true)
}

pub struct Ctx<'a> {
    st: &'a mut dyn Put,
    p: f64,
    caster: (i64, i64),
    targets: Vec<(i64, i64)>,
    allies: Vec<(i64, i64)>,
    area: (i64, i64),
    seed: i64,
}

impl Ctx<'_> {
    fn put(&mut self, y: i64, x: i64, text: &str, tint: Tint) {
        if (TOP - 1..=GROUND + 1).contains(&y) {
            self.st.put(y, x, text, tint);
        }
    }
    fn r(&self, k: i64) -> f64 {
        (self.seed * 7919 + k * 104729).rem_euclid(9973) as f64 / 9973.
    }
}

fn chars(s: &str) -> Vec<String> {
    s.chars().map(String::from).collect()
}

/// Recipe parameters with the primitive's defaults
struct P<'a>(&'a Map<String, Value>, Option<&'a [i64]>);

impl P<'_> {
    fn s(&self, k: &str, d: &str) -> String {
        self.0.get(k).and_then(Value::as_str).unwrap_or(d).to_string()
    }
    fn f(&self, k: &str, d: f64) -> f64 {
        self.0.get(k).map_or(d, num)
    }
    fn i(&self, k: &str, d: i64) -> i64 {
        self.0.get(k).map_or(d, int)
    }
    fn b(&self, k: &str) -> bool {
        self.0.get(k).and_then(Value::as_bool).unwrap_or(false)
    }
    fn pal(&self, d: &str) -> Vec<i64> {
        match (self.1, self.0.get("palette")) {
            (Some(sig), Some(_)) => sig.to_vec(),
            (_, Some(v)) => v.as_array().map(|a| a.iter().map(int).collect()).unwrap_or_default(),
            _ => pal(d),
        }
    }
}

fn projectile(cx: &mut Ctx, glyph: &str, trail: &str, palette: &[i64], until: f64) {
    if cx.p > until {
        return;
    }
    let share = cx.p / until;
    let (sx, sy) = cx.caster;
    let tl = trail.chars().count() as i64;
    for (tx, ty) in cx.targets.clone() {
        let x = pyround(sx as f64 + (tx - sx) as f64 * share);
        let y = pyround(sy as f64 + (ty - sy) as f64 * share);
        for k in 1..4 {
            cx.put(y, x - k * tl, trail, tone(palette, k));
        }
        cx.put(y, x, glyph, tone(palette, 0));
    }
}

fn burst(cx: &mut Ctx, ring: &str, palette: &[i64], start: f64, size: i64) {
    if cx.p < start {
        return;
    }
    let ring = chars(ring);
    let share = (cx.p - start) / (1. - start);
    let radius = 1 + (share * size as f64) as i64;
    const DIRS: [(i64, i64); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
    for (tx, ty) in cx.targets.clone() {
        cx.put(ty, tx, &ring[0], tone(palette, 0));
        for (dx, dy) in DIRS {
            let glyph = &ring[(ring.len() - 1).min(1 + (share * 2.) as usize)];
            cx.put(ty + floordiv(dy * radius, 2), tx + dx * radius, glyph, tone(palette, 1 + (share * 2.) as i64));
        }
    }
}

fn rain(cx: &mut Ctx, glyphs: &str, palette: &[i64], slant: f64, density: i64, over: &str) {
    let (x0, x1) = if over == "area" {
        cx.area
    } else {
        (cx.allies.iter().map(|a| a.0).min().unwrap_or(0) - 6, cx.allies.iter().map(|a| a.0).max().unwrap_or(0) + 6)
    };
    let g = chars(glyphs);
    for k in 0..density {
        let x = pyround(x0 as f64 + cx.r(k) * (x1 - x0) as f64);
        let y = TOP + (((cx.p * 1.6 + cx.r(k + 50)) * (GROUND - TOP) as f64) as i64).rem_euclid(GROUND - TOP + 1);
        cx.put(y, x + pyround(slant * y as f64), &g[k as usize % g.len()], tone(palette, k % palette.len() as i64));
    }
}

fn pillar(cx: &mut Ctx, glyph: &str, cap: &str, palette: &[i64], on: &str) {
    if cx.p > 0.85 {
        return;
    }
    let spots = if on == "targets" { cx.targets.clone() } else { cx.allies.clone() };
    let reach = ((cx.p * 2.5).min(1.) * (GROUND - TOP) as f64) as i64;
    for (tx, _) in spots {
        for y in TOP..TOP + reach {
            cx.put(y, tx, glyph, tone(palette, 1 + y % 2));
        }
        cx.put(TOP + reach, tx, cap, tone(palette, 0));
    }
}

fn bolt(cx: &mut Ctx, palette: &[i64], cap: &str) {
    if cx.p > 0.6 || ((cx.p * 20.) as i64) % 3 == 2 {
        return;
    }
    for (n, (tx, ty)) in cx.targets.clone().into_iter().enumerate() {
        let n = n as i64;
        let mut x = tx + 2;
        for y in TOP..ty + 1 {
            let odd = (y + n).rem_euclid(2) != 0;
            x += if odd { -1 } else { 1 };
            cx.put(y, x, if odd { "╲" } else { "╱" }, tone(palette, y.rem_euclid(3)));
        }
        cx.put(ty, tx, cap, tone(palette, 0));
    }
}

fn chain(cx: &mut Ctx, palette: &[i64], glyph: &str) {
    let mut hops = vec![cx.caster];
    hops.extend(cx.targets.iter().copied());
    let shown = (hops.len() as i64 - 1).min((cx.p * 1.5 * hops.len() as f64) as i64);
    for k in 0..shown.max(0) as usize {
        let ((ax, ay), (bx, by)) = (hops[k], hops[k + 1]);
        let steps = 1.max((bx - ax).abs());
        let mut s = 0;
        while s < steps {
            let x = ax + floordiv((bx - ax) * s, steps);
            let y = ay + floordiv((by - ay) * s, steps) + if s % 4 != 0 { 1 } else { -1 };
            cx.put(y, x, if s % 4 != 0 { "~" } else { glyph }, tone(palette, s % 3));
            s += 2;
        }
    }
}

fn slashes(cx: &mut Ctx, glyphs: &str, palette: &[i64], count: i64, size: i64) {
    let shown = count.min(1 + (cx.p * count as f64 * 1.4) as i64);
    let g = chars(glyphs);
    for (tx, ty) in cx.targets.clone() {
        for k in 0..shown {
            let gl = g[k as usize % g.len()].as_str();
            for d in floordiv(-size, 2)..floordiv(size, 2) + 1 {
                if gl == "╲" {
                    cx.put(ty + d, tx + d * 2 + k - 1, "╲", tone(palette, d.abs()));
                } else if gl == "╱" {
                    cx.put(ty + d, tx - d * 2 + k - 1, "╱", tone(palette, d.abs()));
                } else {
                    cx.put(ty + k - 1, tx + d * 2, "─", tone(palette, d.abs()));
                }
            }
        }
    }
}

fn beam(cx: &mut Ctx, glyph: &str, head: &str, palette: &[i64], row: i64) {
    if cx.p > 0.75 {
        return;
    }
    let (sx, sy) = cx.caster;
    let end = if cx.p > 0.3 { cx.area.1 } else { sx + ((cx.area.1 - sx) as f64 * cx.p / 0.3) as i64 };
    for x in sx + 2..end {
        cx.put(sy + row, x, glyph, tone(palette, floordiv(x, 2).rem_euclid(3)));
    }
    cx.put(sy + row, end, head, tone(palette, 0));
}

fn wave(cx: &mut Ctx, glyph: &str, palette: &[i64], rows: (i64, i64), reverse: bool) {
    let (mut x0, mut x1) = cx.area;
    if reverse {
        let lo = cx.allies.iter().map(|a| a.0).min().unwrap_or(0) - 4;
        (x0, x1) = (x1, lo);
    }
    let x = pyround(x0 as f64 + (x1 - x0) as f64 * cx.p);
    for y in rows.0..rows.1 + 1 {
        for d in 0..3 {
            cx.put(y, x - d * if x1 > x0 { 1 } else { -1 }, glyph, tone(palette, d));
        }
    }
}

fn guard(cx: &mut Ctx, left: &str, right: &str, palette: &[i64], top: &str) {
    if cx.p > 0.9 {
        return;
    }
    for (ax, _) in cx.allies.clone() {
        for y in 2..9 {
            cx.put(y, ax - 8, left, tone(palette, 1 + y % 2));
            cx.put(y, ax + 8, right, tone(palette, 1 + y % 2));
        }
        cx.put(1, ax - 2, &top.repeat(5), tone(palette, 0));
    }
}

fn rise(cx: &mut Ctx, glyphs: &str, palette: &[i64], on: &str, count: i64) {
    let spots = if on == "allies" { cx.allies.clone() } else { cx.targets.clone() };
    let g = chars(glyphs);
    for (n, (ax, _)) in spots.into_iter().enumerate() {
        let n = n as i64;
        for k in 0..count {
            let x = ax - 6 + (cx.r(n * 10 + k) * 12.) as i64;
            let y = GROUND - 1 - (((cx.p + cx.r(k + 30) * 0.5) * 9.) as i64).rem_euclid(9);
            cx.put(y, x, &g[k as usize % g.len()], tone(palette, k % palette.len() as i64));
        }
    }
}

fn cloud(cx: &mut Ctx, glyphs: &str, palette: &[i64], spread: i64) {
    let g = chars(glyphs);
    for (n, (tx, ty)) in cx.targets.clone().into_iter().enumerate() {
        let n = n as i64;
        for k in 0..10 {
            let dx = ((cx.r(n * 20 + k) - 0.5) * spread as f64 * 2. + cx.p * 2.) as i64;
            let dy = ((cx.r(n * 20 + k + 9) - 0.5) * 4. - cx.p * 2.) as i64;
            cx.put(ty + dy, tx + dx, &g[k as usize % g.len()], tone(palette, k % 4));
        }
    }
}

fn vortex(cx: &mut Ctx, palette: &[i64], core: &str) {
    let (x0, x1) = cx.area;
    let (mx, my) = (floordiv(x0 + x1, 2), 5);
    cx.put(my, mx, core, tone(palette, 0));
    for k in 0..14 {
        let ang = k as f64 * 0.9 + cx.p * 9.;
        let dist = (1. - super::fmod(cx.p + cx.r(k), 1.)) * 9.;
        let x = mx + pyround(ang.cos() * dist * 2.);
        let y = my + pyround(ang.sin() * dist * 0.5);
        cx.put(y, x, ["·", "∘", "°"][(k % 3) as usize], tone(palette, 1 + k % 3));
    }
}

fn drain(cx: &mut Ctx, glyph: &str, palette: &[i64]) {
    let (sx, sy) = cx.caster;
    for (tx, ty) in cx.targets.clone() {
        for k in 0..5 {
            let share = super::fmod(cx.p * 1.5 + k as f64 * 0.2, 1.);
            let x = pyround(tx as f64 + (sx - tx) as f64 * share);
            let y = pyround(ty as f64 + (sy - ty) as f64 * share + if k % 2 != 0 { 1. } else { -1. });
            cx.put(y, x, glyph, tone(palette, k % 4));
        }
    }
}

fn cage(cx: &mut Ctx, palette: &[i64], bx: &str, fill: &str) {
    if cx.p > 0.9 {
        return;
    }
    let b = chars(bx);
    let (tl, h, tr, v, bl, br) = (&b[0], &b[1], &b[2], &b[3], &b[4], &b[5]);
    for (tx, ty) in cx.targets.clone() {
        cx.put(ty - 3, tx - 5, &format!("{tl}{}{tr}", h.repeat(9)), tone(palette, 1));
        cx.put(ty + 3, tx - 5, &format!("{bl}{}{br}", h.repeat(9)), tone(palette, 2));
        for y in ty - 2..ty + 3 {
            cx.put(y, tx - 5, v, tone(palette, 1));
            cx.put(y, tx + 5, v, tone(palette, 2));
            if !fill.is_empty() && (y + (cx.p * 6.) as i64).rem_euclid(2) != 0 {
                cx.put(y, tx - 3, &fill.repeat(7), tone(palette, 3));
            }
        }
    }
}

fn spikes(cx: &mut Ctx, glyph: &str, palette: &[i64], stem: &str) {
    let height = if cx.p < 0.7 { ((cx.p * 3.).min(1.) * 5.) as i64 } else { ((1. - cx.p) / 0.3 * 5.) as i64 };
    for (tx, _) in cx.targets.clone() {
        for dx in [-3, 0, 3] {
            let top = GROUND - height + i64::from(dx != 0);
            for y in top + 1..GROUND + 1 {
                cx.put(y, tx + dx, stem, tone(palette, 2));
            }
            cx.put(top, tx + dx, glyph, tone(palette, 0));
        }
    }
}

fn cone(cx: &mut Ctx, glyphs: &str, palette: &[i64]) {
    let (sx, sy) = cx.caster;
    let reach = if cx.p > 0.4 { cx.area.1 } else { sx + ((cx.area.1 - sx) as f64 * cx.p / 0.4) as i64 };
    if cx.p > 0.85 {
        return;
    }
    let g = chars(glyphs);
    let flicker = (cx.p * 12.) as i64;
    let mut x = sx + 3;
    while x < reach {
        let spread = 3.min(floordiv(x - sx, 14));
        for dy in -spread..spread + 1 {
            if (x + dy * 3 + flicker).rem_euclid(3) != 0 {
                cx.put(sy + dy, x, &g[(x + dy).rem_euclid(g.len() as i64) as usize], tone(palette, dy.abs()));
            }
        }
        x += 2;
    }
}

fn dash(cx: &mut Ctx, glyph: &str, palette: &[i64], ghost: &str) {
    if cx.p > 0.5 || cx.targets.is_empty() {
        return;
    }
    let (sx, sy) = cx.caster;
    let (tx, _) = cx.targets[0];
    for k in 0..5 {
        let share = (cx.p * 2.).min(1.) * (k + 1) as f64 / 5.;
        let x = pyround(sx as f64 + (tx - sx) as f64 * share);
        cx.put(sy, x, if k == 4 { glyph } else { ghost }, tone(palette, 4 - k));
    }
}

fn orbit(cx: &mut Ctx, glyph: &str, palette: &[i64], on: &str, count: i64, radius: f64) {
    let spots = if on == "targets" { cx.targets.clone() } else { cx.allies.clone() };
    for (tx, ty) in spots {
        for k in 0..count {
            let ang = cx.p * 8. + (k * 2) as f64 * PI / count as f64;
            cx.put(ty - 3 + pyround(ang.sin()), tx + pyround(ang.cos() * radius), glyph, tone(palette, k));
        }
    }
}

fn shock(cx: &mut Ctx, glyph: &str, palette: &[i64], rings: i64) {
    let (sx, sy) = cx.caster;
    for k in 0..rings {
        let dist = ((cx.p * 1.4 - k as f64 * 0.15) * (cx.area.1 - sx) as f64) as i64;
        if dist <= 2 {
            continue;
        }
        for dy in -2..3 {
            cx.put(sy + dy, sx + dist - dy.abs(), glyph, tone(palette, k));
        }
    }
}

fn flash(cx: &mut Ctx, glyph: &str, palette: &[i64]) {
    if cx.p > 0.3 {
        return;
    }
    let (sx, sy) = cx.caster;
    for (dx, dy) in [(-7, -3), (7, -3), (-8, 1), (8, 1), (0, -4)] {
        cx.put(sy + dy, sx + dx, glyph, tone(palette, 0));
    }
}

/// vfx.P[name](ctx, **params)
fn run(cx: &mut Ctx, name: &str, p: &P) {
    match name {
        "projectile" => projectile(cx, &p.s("glyph", "◉"), &p.s("trail", "≈"), &p.pal("FIRE"), p.f("until", 0.55)),
        "burst" => burst(cx, &p.s("ring", "✹*·"), &p.pal("FIRE"), p.f("start", 0.4), p.i("size", 3)),
        "rain" => rain(cx, &p.s("glyphs", "'"), &p.pal("FIRE"), p.f("slant", 0.), p.i("density", 10), &p.s("over", "area")),
        "pillar" => pillar(cx, &p.s("glyph", "┃"), &p.s("cap", "✦"), &p.pal("HOLY"), &p.s("on", "targets")),
        "bolt" => bolt(cx, &p.pal("BOLT"), &p.s("cap", "ϟ")),
        "chain" => chain(cx, &p.pal("BOLT"), &p.s("glyph", "ϟ")),
        "slashes" => slashes(cx, &p.s("glyphs", "╲╱─"), &p.pal("STEEL"), p.i("count", 3), p.i("size", 3)),
        "beam" => beam(cx, &p.s("glyph", "═"), &p.s("head", "►"), &p.pal("BOLT"), p.i("row", 0)),
        "wave" => {
            let rows = p.0.get("rows").map_or((3, 8), |r| (int(&r[0]), int(&r[1])));
            wave(cx, &p.s("glyph", "≋"), &p.pal("SHADOW"), rows, p.b("reverse"))
        }
        "guard" => guard(cx, &p.s("left", "("), &p.s("right", ")"), &p.pal("ICE"), &p.s("top", "⌒")),
        "rise" => rise(cx, &p.s("glyphs", "+"), &p.pal("NATURE"), &p.s("on", "allies"), p.i("count", 6)),
        "cloud" => cloud(cx, &p.s("glyphs", "∴∵"), &p.pal("POISON"), p.i("spread", 5)),
        "vortex" => vortex(cx, &p.pal("ARCANE"), &p.s("core", "@")),
        "drain" => drain(cx, &p.s("glyph", "•"), &p.pal("BLOOD")),
        "cage" => cage(cx, &p.pal("ICE"), &p.s("box", "╔═╗║╚╝"), &p.s("fill", "")),
        "spikes" => spikes(cx, &p.s("glyph", "▲"), &p.pal("NATURE"), &p.s("stem", "┃")),
        "cone" => cone(cx, &p.s("glyphs", "≈~"), &p.pal("DRAGON")),
        "dash" => dash(cx, &p.s("glyph", "≫"), &p.pal("STEEL"), &p.s("ghost", "░")),
        "orbit" => orbit(cx, &p.s("glyph", "✦"), &p.pal("GOLD"), &p.s("on", "targets"), p.i("count", 3), p.f("radius", 4.)),
        "shock" => shock(cx, &p.s("glyph", ")"), &p.pal("STEEL"), p.i("rings", 3)),
        "flash" => flash(cx, &p.s("glyph", "✦"), &p.pal("GOLD")),
        _ => {}
    }
}

/// vfx.recipe: the effect recipe of an event, or None
fn recipe(event: &Frame, fight: &Fight, zone: i64, boss: bool, foe: Option<&str>) -> Option<Value> {
    let skill = event.skill.as_str();
    let bosses = consts("vfx", "BOSS");
    if skill.starts_with("Cuồng nộ") {
        return Some(bosses["Cuồng nộ"].clone());
    }
    if event.actor >= 3 && boss {
        if let Some(r) = bosses.get(skill) {
            return Some(r.clone());
        }
    }
    if let Some(r) = consts("vfx", "SKILLS").get(skill) {
        return Some(r.clone());
    }
    if event.actor < 0 {
        return None;
    }
    if event.actor < 3 {
        let basic = consts("vfx", "BASIC");
        let n = basic.as_array().map_or(1, Vec::len) as i64;
        return Some(basic[kit(fight.team[event.actor as usize].hero).rem_euclid(n) as usize].clone());
    }
    if let Some(r) = foe.and_then(|k| consts("vfx", "FOES").get(k)) {
        return Some(r.clone());
    }
    if boss {
        return Some(serde_json::json!([["burst", {"ring": "✸✦·", "palette": pal("BLOOD"), "start": 0.1, "size": 4}]]));
    }
    let beasts = consts("vfx", "BEAST");
    let n = beasts.as_array().map_or(1, Vec::len) as i64;
    Some(beasts[zone.rem_euclid(n) as usize].clone())
}

/// vfx.divine: each final form adds a motif to one signature cast
fn divine(cx: &mut Ctx, h: i64) {
    let (x, y) = cx.caster;
    let phase = (cx.p * 3.) as i64;
    let (gold, ice, fire, blood, shadow, holy, nature, dragon) = (pal("GOLD"), pal("ICE"), pal("FIRE"), pal("BLOOD"), pal("SHADOW"), pal("HOLY"), pal("NATURE"), pal("DRAGON"));
    match h {
        0 => {
            let space = pyround(6. - 12. * cx.p).abs();
            for sign in [-1, 1] {
                cx.put(y, x + sign * space, if space != 0 { "◈" } else { "✦" }, tone(&gold, phase));
            }
            cx.put(y - floordiv(space, 2), x, "✦", tone(&ice, 0));
        }
        1 => {
            orbit(cx, "☾", &ice, "targets", 1, 4.);
            rain(cx, "♣·", &nature, 0., 8, "area");
        }
        2 => {
            vortex(cx, &fire, "◉");
            burst(cx, "◉✧·", &fire, 0.55, 3);
        }
        3 | 7 => {
            for (ax, ay) in cx.allies.clone() {
                let text = if h == 3 { [" ˚ ", "(✿)", "❀✿❀"] } else { [" ♣ ", "❀✿❀", " ● "] }[phase as usize];
                cx.put(ay + 3, ax - 1, text, tone(if h == 3 { &holy } else { &nature }, phase));
            }
        }
        4 => {
            for side in [-1, 1] {
                cx.put(y, x + side * pyround(6. - 12. * cx.p), if side == 1 { "◢" } else { "◣" }, tone(&blood, phase));
            }
        }
        5 => {
            rise(cx, "◉◇", &shadow, "targets", 6);
            cx.put(y + 2 - phase, x, "☠", tone(&shadow, phase));
        }
        6 => orbit(cx, "∴", &ice, "targets", 6, 4.),
        8 => {
            for i in 0..6 {
                cx.put(y + pyround((i as f64 - 2.5) * (1. - cx.p)), x + pyround(12. * cx.p), "✧", tone(&gold, i));
            }
        }
        9 => {
            for (tx, ty) in cx.targets.clone() {
                for side in [-1, 1] {
                    cx.put(ty + side * pyround(3. - 6. * cx.p), pyround(x as f64 + (tx - x) as f64 * cx.p), "♆≈", tone(&dragon, phase));
                }
            }
        }
        _ => {}
    }
}

/// vfx.draw: every effect still running at battle time t
#[allow(clippy::too_many_arguments)]
pub fn draw(st: &mut Stage, fight: &Fight, recent: &[Frame], t: f64, coords: &[(i64, (i64, i64))], area: (i64, i64), zone: i64, boss: bool, foe: Option<&str>, game: Option<&Map<String, Value>>) {
    let get = |i: i64| coords.iter().find(|(k, _)| *k == i).map(|e| e.1);
    let allies: Vec<(i64, i64)> = (0..3).filter_map(get).collect();
    for (n, event) in recent.iter().enumerate() {
        let age = t - event.at;
        if !(0. ..DURATION).contains(&age) {
            continue;
        }
        let Some(steps) = recipe(event, fight, zone, boss, foe) else { continue };
        let steps = steps.as_array().cloned().unwrap_or_default();
        let Some(caster) = get(event.actor) else { continue };
        if steps.is_empty() {
            continue;
        }
        let hit: Vec<(i64, i64)> = event.hits.iter().filter(|h| h.0 != event.actor).filter_map(|h| get(h.0)).collect();
        let mut targets: Vec<(i64, i64)> = event.hits.iter().filter(|h| if event.actor < 3 { h.0 >= 3 } else { h.0 < 3 }).filter_map(|h| get(h.0)).collect();
        if targets.is_empty() {
            targets = hit;
        }
        if targets.is_empty() && allies.is_empty() {
            continue;
        }
        let mut sig: Option<Vec<i64>> = None;
        let mut awakened = false;
        let mut h = 0;
        if let Some(g) = game {
            if !event.skill.is_empty() && (0..3).contains(&event.actor) {
                h = fight.team[event.actor as usize].hero;
                awakened = h < form_heroes() && form(g, h) == 4 && event.skill == signature(h);
                if appearance(g, h).is_some_and(|k| skin_rarity(k) == 2) {
                    let names = ["GOLD", "ICE", "ARCANE", "HOLY", "BLOOD", "SHADOW", "FIRE", "NATURE", "BOLT", "DRAGON"];
                    sig = Some(pal(names[super::game::art_id(h) as usize]));
                }
            }
        }
        let mut cx = Ctx { st, p: age / DURATION, caster, targets: if targets.is_empty() { allies.clone() } else { targets }, allies: allies.clone(), area, seed: n as i64 + 1 };
        let empty = Map::new();
        for step in &steps {
            let name = step[0].as_str().unwrap_or("");
            let params = step[1].as_object().unwrap_or(&empty);
            run(&mut cx, name, &P(params, sig.as_deref()));
        }
        if awakened {
            divine(&mut cx, h);
        }
        if let Some(sp) = &sig {
            burst(&mut cx, if h % 2 == 0 { "♛✦·" } else { "◇✧·" }, sp, 0., 3);
        }
        let st = cx.st;
        for (j, _, mark) in &event.hits {
            if mark == "!" && age < 0.25 {
                if let Some((x, y)) = get(*j) {
                    for (dx, dy, ch) in [(0, -2, "│"), (0, 2, "│"), (-4, 0, "─"), (4, 0, "─")] {
                        st.put(y + dy, x + dx, ch, Tint::B(231, true));
                    }
                    st.put(y, x, "✸", Tint::B(214, true));
                }
            }
        }
    }
}

pub fn demo(st: &mut Stage, p: f64, name: &str, count: usize, seed: i64) {
    let mut cx = Ctx {
        st, p, caster: (3, 5), targets: vec![(24, 5), (30, 5), (36, 5)][..count].to_vec(),
        allies: vec![(3, 5)], area: (19, 39), seed,
    };
    let empty = Map::new();
    for step in consts("vfx", "SKILLS")[name].as_array().unwrap() {
        run(&mut cx, step[0].as_str().unwrap(), &P(step[1].as_object().unwrap_or(&empty), None));
    }
}
