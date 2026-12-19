//! afk_sh/bigscene.py: the large battle scene for tall terminals.
use super::choreography::{self, Action};
use super::colors::{gradient, shade, BAD, DIM, GOOD, HERO as HERO_TINT};
use super::fight::{Fight, Frame};
use super::game::{appearance, beast, boss_name, center, consts, form, form_heroes, hero, kit, s, skin_rarity, slice, strs, tint as zone_tint};
use super::scenery::{self, Put};
use super::showcase::{self, Gear};
use super::{field_art, foes, fmod, int, pixel, pyround, truthy, vfx, Row, Tint};
use serde_json::{Map, Value};

pub const ROWS: i64 = 14;
pub const HERO_W: i64 = 16;
pub const BEAST_W: i64 = 16;
const BRIGHT: &str = "▲^╱╲ψΨ◢◣◥◤";
const DARK: &str = "▘▝▀≈";

pub struct Stage {
    pub extra: i64,
    pub effects: bool,
    pub w: i64,
    ch: Vec<Vec<char>>,
    tint: Vec<Vec<Tint>>,
}

impl Stage {
    pub fn new(width: i64, extra: i64) -> Stage {
        let n = (ROWS + extra) as usize;
        Stage { extra, effects: false, w: width, ch: vec![vec![' '; width.max(0) as usize]; n], tint: vec![vec![Tint::No; width.max(0) as usize]; n] }
    }

    /// Stage.blit: paste rows; flash recolours every drawn cell
    pub fn blit(&mut self, y: i64, x: i64, rows: &[Row], flash: Option<Tint>) {
        for (dy, (text, tints)) in rows.iter().enumerate() {
            for (dx, ch) in text.chars().enumerate() {
                if ch != ' ' {
                    let k = flash.unwrap_or_else(|| tints.get(dx).copied().unwrap_or(Tint::No));
                    self.put(y + dy as i64, x + dx as i64, &ch.to_string(), k);
                }
            }
        }
    }

    /// Stage.lines: one leading space, trailing blanks dropped
    pub fn lines(&self) -> Vec<Row> {
        self.ch
            .iter()
            .zip(&self.tint)
            .map(|(row, tint)| {
                let text: String = row.iter().collect::<String>().trim_end().to_string();
                let n = text.chars().count();
                let mut t = vec![Tint::No];
                t.extend_from_slice(&tint[..n]);
                (format!(" {text}"), t)
            })
            .collect()
    }
}

impl Put for Stage {
    fn put(&mut self, y: i64, x: i64, text: &str, tint: Tint) {
        let y = y + self.extra;
        if y < 0 || y >= self.ch.len() as i64 {
            return;
        }
        let (row, tints) = (&mut self.ch[y as usize], &mut self.tint[y as usize]);
        for (i, ch) in text.chars().enumerate() {
            let cx = x + i as i64;
            if ch == ' ' || cx < 0 || cx >= self.w {
                continue;
            }
            let cx = cx as usize;
            if self.effects && "▀▄█".contains(row[cx]) {
                // keep both halves when a text effect crosses a sprite
                enum Back {
                    Int(i64),
                    None,
                    Pair(i64, bool),
                }
                let bg = match tints[cx] {
                    Tint::Bg(_, _, g) => Back::Int(g),
                    Tint::C(n) => Back::Int(n),
                    Tint::B(n, b) => Back::Pair(n, b),
                    Tint::BgPair(_, m, b) => Back::Pair(m, b),
                    _ => Back::None,
                };
                let dark = matches!(bg, Back::Int(233 | 235 | 236 | 237 | 238));
                if !dark && !"✦✸✹".contains(ch) {
                    continue;
                }
                let color = match tint {
                    Tint::C(n) | Tint::B(n, _) | Tint::Bg(n, _, _) | Tint::BgNone(n) | Tint::BgPair(n, _, _) => n,
                    _ => 0,
                };
                row[cx] = ch;
                tints[cx] = match bg {
                    Back::Int(g) => Tint::Bg(color, false, g),
                    Back::None => Tint::BgNone(color),
                    Back::Pair(m, b) => Tint::BgPair(color, m, b),
                };
                continue;
            }
            row[cx] = ch;
            tints[cx] = tint;
        }
    }
}

/// bigscene.hero_rows
pub fn hero_rows(g: &Map<String, Value>, h: i64, t: f64, cast: i64, large: bool) -> Vec<Row> {
    let skin = appearance(g, h);
    let flag = |k: &str| g.get(k).is_some_and(truthy);
    if h < form_heroes() && !flag("_classic") {
        if large {
            let phase = if flag("_still") { 0 } else { ((t / 0.16) as i64).rem_euclid(8) };
            let uniform = g.get("uniform").and_then(|u| u.get(h.to_string())).map_or(0, int);
            return pixel::blocks(&field_art::hero(h, form(g, h), skin, uniform, phase, if flag("_still") { 0 } else { cast }));
        }
        return pixel::rows(g, h, form(g, h), skin, t, (16, 18), cast, false);
    }
    let rarity = skin.map_or(-1, skin_rarity);
    let reborn = g.get("reborn").map_or(0, |r| int(&r[h as usize]));
    let parts = pixel::gear_tints(g, h);
    let gear = Gear { armor: parts[0], helm: parts[1], weapon: parts[2], off: parts[3] };
    let uniform = g.get("uniform").and_then(|u| u.get(h.to_string())).map_or(0, int);
    let rows = showcase::hero(h, skin, t, rarity, true, reborn, gear, uniform);
    rows[1..10].iter().map(|(text, tints)| (slice(text, 4, 20), tints[4..20].to_vec())).collect()
}

/// bigscene.beast_rows
pub fn beast_rows(zone: i64, t: f64, j: i64, tint: Tint, boss: bool, phase: i64) -> Vec<Row> {
    let all = consts("bigscene", "BEAST");
    let frames = &all[zone.rem_euclid(all.as_array().map_or(1, Vec::len) as i64) as usize];
    let frame = strs(&frames[((t * 2.2) as i64 + j).rem_euclid(2) as usize]);
    let blink = fmod(t + j as f64 * 0.7, 3.1) < 0.15;
    let eye = if blink { "─" } else if phase >= 2 { "✹" } else if boss { "◉" } else { "●" };
    shaded(&frame, eye, tint, BEAST_W, t, boss)
}

/// bigscene.shaded: light from above, bright spikes, dark feet, glowing eyes
pub fn shaded(frame: &[String], eye: &str, tint: Tint, width: i64, t: f64, glow: bool) -> Vec<Row> {
    let pulse = if !glow || ((t * 3.) as i64).rem_euclid(2) != 0 { Tint::B(231, true) } else { Tint::B(226, true) };
    let eye_c = eye.chars().next().unwrap_or(' ');
    let n = frame.len() as i64;
    frame
        .iter()
        .enumerate()
        .map(|(y, row)| {
            let row = slice(&super::game::ljust(row, width as usize), 0, width as usize).replace('e', eye);
            let base = gradient(tint, y as i64, n);
            let tints = row
                .chars()
                .map(|ch| {
                    if ch == eye_c {
                        pulse
                    } else if ch == '✹' {
                        Tint::B(BAD, true)
                    } else if BRIGHT.contains(ch) {
                        shade(base, 2)
                    } else if DARK.contains(ch) && y as i64 >= n - 2 {
                        shade(base, -1)
                    } else {
                        base
                    }
                })
                .collect();
            (row, tints)
        })
        .collect()
}

fn medium_rows(zone: i64, tint: Tint) -> Vec<Row> {
    let all = consts("battle_view", "BOSS_ART");
    let art = strs(&all[zone.rem_euclid(all.as_array().map_or(1, Vec::len) as i64) as usize]);
    art.iter().map(|r| (center(r, 11), vec![tint; 11])).collect()
}

pub fn bar(v: i64, total: i64, size: i64) -> String {
    let n = if total != 0 { pyround(v as f64 / total as f64 * size as f64).clamp(0, size) } else { 0 };
    format!("{}{}", "━".repeat(n as usize), "·".repeat((size - n).max(0) as usize))
}

pub fn life(v: i64, total: i64) -> Tint {
    let share = if total != 0 { v as f64 / total as f64 } else { 0. };
    Tint::C(if share <= 0.3 { BAD } else if share <= 0.6 { 221 } else { GOOD })
}

fn hit_text(n: i64, mark: &str) -> String {
    if n < 0 {
        format!("{n}{mark}")
    } else if n != 0 {
        format!("+{n}")
    } else {
        "MISS".into()
    }
}

/// Entries of a Python dict that keeps the first insertion position
pub fn dict_set<K: PartialEq, V>(d: &mut Vec<(K, V)>, k: K, v: V) {
    match d.iter_mut().find(|(key, _)| *key == k) {
        Some(e) => e.1 = v,
        None => d.push((k, v)),
    }
}
pub fn dict_get<K: PartialEq + Copy, V: Clone>(d: &[(K, V)], k: K) -> Option<V> {
    d.iter().find(|(key, _)| *key == k).map(|e| e.1.clone())
}

/// bigscene.scene: the battle as painted lines
#[allow(clippy::too_many_arguments)]
pub fn scene(g: &Map<String, Value>, a: &Fight, f: &Frame, recent: usize, w: i64, speed: f64, now: f64, height: i64) -> Vec<Row> {
    let t = super::num(&g["elapsed"]);
    let team = &a.team;
    let boss = truthy(&g["boss"]);
    let stage = int(&g["stage"]);
    let zone = (stage - 1).div_euclid(10);
    let flag = |k: &str| g.get(k).is_some_and(truthy);
    let large = height >= 44 && w >= 160 && !flag("_classic");
    let extra = if large { 12 } else { 0 };
    let rec = &a.frames[..recent];
    let width = (w - 2).min(if large { 178 } else { 150 });
    let mut st = Stage::new(width, extra);
    let quality = g.get("effects").and_then(Value::as_str).unwrap_or("normal").to_string();
    scenery::ground(&mut st, width, zone, t, if large && quality == "ultra" { "normal" } else { &quality }, 10);
    if large && zone == 6 && quality != "low" {
        st.blit(-10, 0, &field_art::valley(width), None);
    }
    let tint = Tint::C(zone_tint(zone));
    let mut hits: Vec<(i64, (String, f64))> = vec![];
    for event in rec {
        if t - event.at > 0.5 {
            continue;
        }
        for (j, n, mark) in &event.hits {
            dict_set(&mut hits, *j, (hit_text(*n, mark), event.at));
        }
    }
    let actions: Vec<(i64, Action)> = choreography::actions(g, a, recent);
    let mut recoil: Vec<(i64, i64)> = vec![];
    for (_, action) in &actions {
        if action.skill && action.landed && action.target >= 3 && (0..250).contains(&action.ms) {
            dict_set(&mut recoil, action.target, pyround((if large { 3. } else { 2. }) * (1. - action.ms as f64 / 250.)));
        }
    }
    let recoil_of = |j: i64| dict_get(&recoil, j).unwrap_or(0);
    let shown: Vec<i64> = (0..3).filter(|&i| !team[i as usize].blank()).collect();
    let mut hero_x: Vec<(i64, i64)> = vec![];
    let pet = g.get("pet").map_or(-1, int);
    let companion = pet >= 0 && truthy(&g["pets"][pet as usize]);
    let mut stride = if boss || width >= 106 { 16 } else { 14 };
    if large {
        stride = 33;
    }
    let low = quality == "low";
    for (k, &i) in shown.iter().enumerate() {
        let k = k as i64;
        let mut x = if companion { 9 + k * stride } else { 1 + k * HERO_W };
        if large {
            x = (if companion { 9 } else { 2 }) + k * stride;
        }
        let cx = x + if large { 15 } else { HERO_W / 2 };
        hero_x.push((i, cx));
        let u = &team[i as usize];
        if f.hp[i as usize] == 0 {
            st.put(8, cx - 3, "─ × ─", Tint::C(DIM));
            st.put(12, cx - 7, &center(&hero(u.hero), (HERO_W - 2) as usize), Tint::C(DIM));
            continue;
        }
        let active = rec.iter().any(|r| r.actor == i && t - r.at < 0.25);
        let hit = dict_get(&hits, i);
        let hurt = hit.as_ref().is_some_and(|(text, at)| text.starts_with('-') && t - at < 0.15);
        let mut cast = 0;
        if active && !low {
            let at = rec.iter().rev().find(|r| r.actor == i).map_or(0., |r| r.at);
            cast = [3, 3, 3, 2, 2, 1][(((t - at) * 24.) as i64).min(5) as usize];
        }
        let end = (recent + 3).min(a.frames.len());
        let windup = a.frames[recent..end].iter().any(|r| r.actor == i && 0. < r.at - t && r.at - t < 0.22);
        if windup && !active && !low {
            cast = -1;
        }
        let rows = if actions.iter().any(|(k, _)| *k == i) { vec![] } else { hero_rows(g, u.hero, now, cast, large) };
        let mut shift = if active { 2 } else if windup { -1 } else { 0 };
        if stride == 14 && companion {
            shift = 0;
        }
        let mut flash = if hurt { Some(Tint::B(if t - hit.as_ref().map_or(0., |h| h.1) < 0.08 { BAD } else { 217 }, true)) } else { None };
        if large {
            if let Some(fl) = flash {
                st.put(11, cx - 8, "✦", fl);
                flash = None;
            }
        }
        st.blit(10 - rows.len() as i64, x + shift, &rows, flash);
        let x = cx - HERO_W / 2;
        st.put(10, x + 4, "▁▂▂▂▂▂▁", Tint::C(240));
        if active && !low {
            st.put(9, x, "˙ˎ·", Tint::C(246));
        }
        st.put(11, x + 2, &bar(f.hp[i as usize], u.hp, 12), life(f.hp[i as usize], u.hp));
        st.put(12, x + 1, &center(&hero(u.hero), (HERO_W - 2) as usize), Tint::B(HERO_TINT[u.hero as usize], true));
        st.put(13, x + 2, &bar(f.mana[i as usize], 100, 12), Tint::C(75));
    }
    scenery::companion(&mut st, g, rec, 0, 9, now);
    // foes
    let mut start = if companion { 52.max(10 + shown.len() as i64 * stride) } else { 52 };
    if large {
        start = 110;
    }
    let room = width - start - 1;
    let count = f.mobs.len() as i64;
    let mut mob_x: Vec<(i64, i64)> = vec![];
    let mut mob_y: Vec<(i64, i64)> = vec![];
    let first = &a.frames[0].mobs;
    let foe = g.get("_foe").filter(|v| truthy(v)).and_then(Value::as_str).map(str::to_string);
    if boss && zone == 6 && foe.is_none() && !flag("_classic") {
        let span = if large { 46 } else { 22.min(room) };
        let x = start + (room - span).div_euclid(2);
        mob_x.push((3, x + span / 2));
        let hp = f.mobs[0];
        if hp != 0 {
            let strike = !low && rec.iter().any(|r| r.actor == 3 && t - r.at < 0.24);
            let mut bear = field_art::bear(((now / 0.16) as i64).rem_euclid(8), strike, f.phase >= 2);
            if !large {
                bear = (0..18)
                    .map(|y| (0..span).map(|k| bear[pyround(y as f64 * 39. / 17.) as usize][pyround(k as f64 * 45. / (span - 1) as f64) as usize]).collect())
                    .collect();
            }
            let rows = pixel::blocks(&bear);
            st.blit(10 - rows.len() as i64, (width - span).min(x + recoil_of(3)), &rows, None);
            let length = 32.min(span - 2);
            st.put(11, x + (span - length).div_euclid(2), &bar(hp, first[0], length), Tint::C(BAD));
            st.put(12, x, &center(&boss_name(stage), span as usize), Tint::B(BAD, true));
        } else {
            scenery::dissolve(&mut st, 6, x + span / 2, t - f.at);
        }
    } else if boss {
        let mut x = start + 0.max((room - BEAST_W).div_euclid(2));
        if !low && t < 0.42 {
            x += pyround(9. * (1. - t / 0.42).powf(2.));
        }
        if !low && x - start > 9 {
            scenery::landmark(&mut st, start + (x - start - 9).div_euclid(2), zone, t, 10);
        }
        mob_x.push((3, x + BEAST_W / 2));
        let hp = f.mobs[0];
        if hp != 0 {
            let x = (width - BEAST_W).min(x + recoil_of(3));
            let crown = s(&consts("engine", "BOSS_CROWN")[(stage - 1).rem_euclid(10) as usize]);
            let crown = if crown.is_empty() { "♛".to_string() } else { crown };
            let btint = super::game::boss_tint(stage);
            let hurt = dict_get(&hits, 3).is_some_and(|h| t - h.1 < 0.15);
            let flash = if hurt { Some(Tint::B(BAD, true)) } else { None };
            if let Some(key) = &foe {
                st.blit(1, x - 1, &foes::big(key, now, f.phase), flash);
            } else {
                st.blit(2, x, &beast_rows(zone, now, 0, Tint::B(btint, f.phase >= 2), true, f.phase), flash);
                st.put(1, x + 3, &crown.repeat(3), Tint::B(221, true));
            }
            if f.phase >= 3 {
                for k in 0..6 {
                    let ang = fmod(now * 3. + k as f64, 6.);
                    st.put(2 + ang as i64, if k % 2 != 0 { x - 1 } else { x + BEAST_W }, "≋", Tint::B(BAD, true));
                }
            }
            st.put(11, x, &bar(hp, first[0], BEAST_W), Tint::C(BAD));
            let title = match &foe {
                Some(key) => foes::name(key),
                None => boss_name(stage),
            };
            st.put(12, x - 1, &center(&slice(&title, 0, (BEAST_W + 2) as usize), (BEAST_W + 2) as usize), Tint::B(BAD, true));
        } else {
            scenery::dissolve(&mut st, 6, x + 7, t - f.at);
        }
    } else if count <= 3 && room >= count * BEAST_W {
        let gap = BEAST_W.max(room.div_euclid(count.max(1)));
        for (j, &hp) in f.mobs.iter().enumerate() {
            let j = j as i64;
            let x = start + j * gap;
            mob_x.push((j + 3, x + BEAST_W / 2));
            let hit = dict_get(&hits, j + 3);
            if hp == 0 {
                if let Some(h) = hit {
                    scenery::dissolve(&mut st, 5, x + 6, t - h.1);
                }
                continue;
            }
            let hurt = hit.is_some_and(|h| t - h.1 < 0.15);
            st.blit(3, x + recoil_of(j + 3), &beast_rows(zone, now, j, tint, false, 1), if hurt { Some(Tint::B(BAD, true)) } else { None });
            st.put(11, x + 2, &bar(hp, first[j as usize], 12), life(hp, first[j as usize]));
        }
    } else {
        let per = 4.min(((count + 1).div_euclid(2)).max(count.min(room.div_euclid(12))));
        let cell = 12.min(room.div_euclid(per));
        for (j, &hp) in f.mobs.iter().enumerate() {
            let j = j as i64;
            let (row, col) = (j.div_euclid(per), j.rem_euclid(per));
            let x = start + col * cell;
            let y = row * 6;
            dict_set(&mut mob_x, j + 3, x + cell.div_euclid(2));
            dict_set(&mut mob_y, j + 3, y + 2);
            if y + 5 >= ROWS {
                break;
            }
            let hit = dict_get(&hits, j + 3);
            if hp == 0 {
                if let Some(h) = hit {
                    scenery::dissolve(&mut st, y + 2, x + 5, t - h.1);
                }
                continue;
            }
            let hurt = hit.is_some_and(|h| t - h.1 < 0.15);
            let bob = if hurt { 0 } else { ((now * 2.) as i64 + j).rem_euclid(2) };
            let rows = if cell >= 11 {
                medium_rows(zone, tint)
            } else {
                beast(zone, stage, j).iter().map(|r| (center(r, cell as usize), vec![tint; cell as usize])).collect()
            };
            st.blit(y - bob + 1, x + recoil_of(j + 3), &rows, if hurt { Some(Tint::B(BAD, true)) } else { None });
            st.put(y + 5, x + 1, &bar(hp, first[j as usize], 9.min(cell - 2)), life(hp, first[j as usize]));
        }
    }
    let mut moving: Vec<(i64, i64)> = vec![];
    for (i, action) in &actions {
        if let Some(home) = dict_get(&hero_x, *i) {
            if f.hp[*i as usize] != 0 {
                let target = dict_get(&mob_x, action.target).unwrap_or(home);
                let x = choreography::actor(&mut st, g, action, home, target, large);
                moving.push((*i, x));
            }
        }
    }
    st.effects = large;
    let mut coords = hero_x.clone();
    for (j, x) in &mob_x {
        dict_set(&mut coords, *j, *x);
    }
    for event in &a.frames[recent..] {
        let gap = event.at - t;
        if gap > 0.4 / speed {
            break;
        }
        let i = event.actor;
        let Some(ci) = dict_get(&coords, i).filter(|_| i >= 0) else { continue };
        if actions.iter().any(|(k, act)| *k == i && act.skill) && !event.skill.is_empty() {
            continue;
        }
        for (j, n, _) in &event.hits {
            let Some(cj) = dict_get(&coords, *j) else { continue };
            if *n > 0 {
                continue;
            }
            let share = 1. - gap * speed / 0.4;
            let x = pyround(ci as f64 + (cj - ci) as f64 * share);
            if i < 3 {
                let k = kit(team[i as usize].hero);
                let glyph = if event.skill.is_empty() { "›" } else { ["▣›", "══›", "✦", "✚", "»", "◎", "╳", "❋"][k as usize] };
                st.put(5 + j.rem_euclid(3), x, glyph, if event.skill.is_empty() { Tint::C(252) } else { Tint::B(221, true) });
            } else {
                st.put(6, x, "‹", Tint::C(BAD));
            }
        }
    }
    let mut spots: Vec<(i64, (i64, i64))> = hero_x.iter().map(|&(i, x)| (i, (dict_get(&moving, i).unwrap_or(x), 5))).collect();
    for &(j, x) in &mob_x {
        dict_set(&mut spots, j, (x, dict_get(&mob_y, j).unwrap_or(6)));
    }
    if !low {
        vfx::draw(&mut st, a, rec, t, &spots, (start, width - 2), zone, boss, foe.as_deref(), Some(g));
    }
    st.effects = false;
    for &(i, x) in &moving {
        let action = dict_get(&actions, i).expect("moving actor");
        let target = action.target;
        choreography::effect(&mut st, &action, x, dict_get(&mob_x, target).unwrap_or(x), dict_get(&mob_y, target).unwrap_or(if large { 3 } else { 5 }), false);
    }
    let (caption, ink) = scenery::cue(g, a, recent);
    if !caption.is_empty() {
        st.put(-extra, (width - caption.chars().count() as i64).div_euclid(2), &caption, Tint::B(ink, true));
    }
    for (j, (text, at)) in &hits {
        let Some(cj) = dict_get(&coords, *j) else { continue };
        let lift = 1.min(((t - at) * 4.) as i64);
        let color = if text.starts_with('+') {
            Tint::C(GOOD)
        } else if text == "MISS" {
            Tint::C(DIM)
        } else if text.contains('!') {
            Tint::B(214, true)
        } else {
            Tint::B(BAD, true)
        };
        let text = if text.contains('!') {
            if t - at < 0.28 { format!("✦ {text} ✦") } else { format!("✦{text}✦") }
        } else {
            text.clone()
        };
        let n = text.chars().count() as i64;
        let y = if large { 1 - extra } else { 0.max(dict_get(&mob_y, *j).unwrap_or(2) - 1 - lift) };
        st.put(y, (width - n).min(cj - n.div_euclid(2)), &text, color);
    }
    st.lines()
}
