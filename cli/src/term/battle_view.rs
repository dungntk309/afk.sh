//! afk_sh/battle_view.py: the small battle scene and its helpers. The
//! screen around it (combat, dashboard, home_stats) is in screens.rs.
use super::bigscene::{dict_get, dict_set};
use super::choreography;
use super::colors::{shine, BAD, DIM, GOOD, HERO as HERO_TINT};
use super::fight::{Fight, Frame};
use super::game::{appearance, beast, boss_art, boss_tint, center, consts, form, form_heroes, hero, kit, pet_look, s, strs, tint as zone_tint};
use super::scenery::{self, Put};
use super::{foes, int, pixel, pyround, truthy, Row, Tint, DATA};
use serde_json::{Map, Value};

pub fn bar(v: i64, total: i64, size: i64) -> String {
    let n = pyround(v as f64 / total as f64 * size as f64).clamp(0, size);
    format!("{}{}", "━".repeat(n as usize), "·".repeat((size - n) as usize))
}

/// battle_view.look: sprite rows and weapon glyphs, with the skin
pub fn look(g: &Map<String, Value>, h: i64) -> (Vec<String>, String) {
    let spec = match appearance(g, h) {
        Some(k) => &DATA["cosmetics"]["skins"][k as usize],
        None => &DATA["heroes"][h as usize],
    };
    let mut art = strs(&spec["sprite"]);
    if h < form_heroes() {
        let n = form(g, h);
        if n != 0 {
            let sigil = s(consts("forms", "SIGILS")).chars().nth(h as usize).map(String::from).unwrap_or_default();
            let left = ["", "╱", "V", "◢", &sigil][n as usize];
            let right = "  V◣✧".chars().nth(n as usize).unwrap_or(' ');
            let mid: String = art[0].chars().skip(1).take(3).collect();
            art[0] = format!("{left}{mid}{right}");
        }
    }
    (art, spec.get("weapon").and_then(Value::as_str).unwrap_or("").to_string())
}

fn gear_tint(g: &Map<String, Value>, h: i64, slot: usize, now: f64) -> Option<Tint> {
    let item = g.get("gear")?.get(h as usize)?.get(slot)?;
    if !truthy(item) {
        return None;
    }
    Some(match shine(int(&item[2]), 0, 1, now) {
        Tint::C(n) => Tint::B(n, true),
        other => other,
    })
}

/// battle_view.wave_label
pub fn wave_label(g: &Map<String, Value>) -> String {
    if truthy(&g["boss"]) {
        return "BOSS".into();
    }
    let w = int(&g["waves"]);
    format!("Vòng {} · Lượt {}/5", w.div_euclid(5) + 1, w.rem_euclid(5) + 1)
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

/// battle_view.effect: what the latest event did
pub fn effect(f: &Frame) -> String {
    if f.actor < 0 {
        return "Tiếp cận".into();
    }
    let aid: i64 = f.hits.iter().filter(|h| h.2 == "♥").map(|h| h.1).sum();
    let mut totals: Vec<(i64, (i64, String))> = vec![];
    for (i, n, mark) in &f.hits {
        if mark == "♥" {
            continue;
        }
        let before = dict_get(&totals, *i).map_or(0, |v| v.0);
        dict_set(&mut totals, *i, (before + n, mark.clone()));
    }
    let mut out = totals.iter().map(|(_, (n, mark))| hit_text(*n, mark)).collect::<Vec<_>>().join(" ");
    if aid != 0 {
        out += &format!(" · ♥ Hộ chủ +{aid}");
    }
    out
}

/// The small scene's canvas: 7 rows; spaces overwrite, rows wrap like a list
struct Canvas {
    width: i64,
    ch: Vec<Vec<char>>,
    tint: Vec<Vec<Tint>>,
}

impl Put for Canvas {
    fn put(&mut self, y: i64, x: i64, text: &str, tint: Tint) {
        let y = if y < 0 { y + 7 } else { y };
        if !(0..7).contains(&y) {
            return;
        }
        for (i, ch) in text.chars().enumerate() {
            let cx = x + i as i64;
            if 0 <= cx && cx < self.width {
                self.ch[y as usize][cx as usize] = ch;
                self.tint[y as usize][cx as usize] = tint;
            }
        }
    }
}

fn life(v: i64, total: i64) -> Tint {
    let share = if total != 0 { v as f64 / total as f64 } else { 0. };
    Tint::C(if share <= 0.3 { BAD } else if share <= 0.6 { 221 } else { GOOD })
}

/// battle_view.scene: the compact battle, seven painted rows
pub fn scene(g: &Map<String, Value>, a: &Fight, f: &Frame, recent: usize, w: i64, speed: f64, now: f64) -> Vec<Row> {
    let t = super::num(&g["elapsed"]);
    let team = &a.team;
    let boss = truthy(&g["boss"]);
    let stage = int(&g["stage"]);
    let zone = (stage - 1).div_euclid(10);
    let count = f.mobs.len() as i64;
    let width = (w - 2).min(118);
    let rec = &a.frames[..recent];
    let flag = |k: &str| g.get(k).is_some_and(truthy);
    let mut cv = Canvas { width, ch: vec![vec![' '; width.max(0) as usize]; 7], tint: vec![vec![Tint::No; width.max(0) as usize]; 7] };
    let quality = g.get("effects").and_then(Value::as_str).unwrap_or("normal").to_string();
    scenery::ground(&mut cv, width, zone, t, &quality, 4);
    let row_of = |j: usize| {
        let u = &team[j];
        let default = if kit(u.hero) == 0 { 1. } else { 2. };
        (u.blank(), -(u.spec("row").unwrap_or(default)))
    };
    let mut order: Vec<usize> = (0..3).collect();
    order.sort_by(|&x, &y| row_of(x).partial_cmp(&row_of(y)).unwrap_or(std::cmp::Ordering::Equal));
    let step = if width >= 80 { 9 } else if width >= 60 { 7 } else { 6 };
    let hero_x: Vec<i64> = (0..3).map(|i| 3 + order.iter().position(|&k| k == i).unwrap_or(0) as i64 * step).collect();
    let spacing = if boss { 11 } else { 10.min((width - 6 - step * 3).div_euclid(count)) };
    let march = 0.max(((1. - (t / 1.35).min(1.)) * 4.) as i64);
    let start = if count <= 5 { width.min(90) - spacing * count - 5 + march } else { width - spacing * count - 5 + march };
    let mut mob_x: Vec<i64> = (0..count).map(|j| start + j * spacing + spacing.div_euclid(2)).collect();
    let coords: Vec<i64> = hero_x.iter().chain(&mob_x).copied().collect();
    let actions = choreography::actions(g, a, recent);
    if quality == "ultra" && mob_x[0] - 3 * step > 23 {
        scenery::landmark(&mut cv, (3 * step + mob_x[0]).div_euclid(2) - 3, zone, t, 4);
    }
    let mut hits: Vec<(i64, (String, f64))> = vec![];
    for event in rec {
        if t - event.at > 0.48 {
            continue;
        }
        for (j, n, mark) in &event.hits {
            let (prev, at) = dict_get(&hits, *j).unwrap_or((String::new(), -1.));
            let (mut n, mut mark) = (*n, mark.clone());
            if at == event.at && n < 0 && prev.starts_with('-') {
                n += prev.trim_end_matches('!').parse::<i64>().unwrap_or(0);
                if prev.contains('!') {
                    mark = "!".into();
                }
            }
            dict_set(&mut hits, *j, (hit_text(n, &mark), event.at));
        }
    }
    for (j, (text, at)) in &hits {
        if *j >= 3 && !boss && t - at < 0.2 && !text.starts_with('+') {
            mob_x[(*j - 3) as usize] += 1;
        }
    }
    for (i, u) in team.iter().enumerate().take(3) {
        let x = hero_x[i];
        if u.blank() {
            continue;
        }
        if f.hp[i] == 0 {
            cv.put(4, x - 1, "─×─", Tint::C(DIM));
            continue;
        }
        let active = rec.iter().any(|r| r.actor == i as i64 && t - r.at < 0.23);
        let (mut dx_move, mut jump) = (i64::from(active), 0);
        if let Some(action) = dict_get(&actions, i as i64) {
            let (dest, j) = choreography::position(&action, x, coords[action.target as usize], 0.25);
            dx_move = 2.max(dest.min(mob_x[0] - 8)) - x;
            jump = 1.min(j);
        }
        if !flag("_classic") && u.hero < choreography::INK.len() as i64 {
            let size = 9.min(step);
            let phase = if flag("_still") { 0. } else { t };
            let rows = pixel::rows(g, u.hero, form(g, u.hero), appearance(g, u.hero), phase, (size, 8), if active { 3 } else { 0 }, false);
            for (y, (row, tints)) in rows.iter().enumerate() {
                for (dx, ch) in row.chars().enumerate() {
                    if ch != ' ' {
                        cv.put(1 + y as i64 - jump, 0.max(x + dx_move - size / 2) + dx as i64, &ch.to_string(), tints[dx]);
                    }
                }
            }
        } else {
            let (art, weapon) = look(g, u.hero);
            let blade = gear_tint(g, u.hero, 0, now).unwrap_or(Tint::B(HERO_TINT[u.hero as usize], true));
            let helm = gear_tint(g, u.hero, 3, now);
            let uniform = g.get("uniform").and_then(|m| m.get(u.hero.to_string())).and_then(|n| consts("showcase", "UNIFORMS").get(int(n).to_string()));
            for (y, row) in art.iter().enumerate() {
                for (dx, ch) in row.chars().enumerate() {
                    if ch == ' ' {
                        continue;
                    }
                    let mut tint = if weapon.contains(ch) {
                        blade
                    } else if y == 0 && helm.is_some() {
                        helm.unwrap_or_default()
                    } else {
                        Tint::C(if active { 231 } else { 252 })
                    };
                    if let Some(un) = uniform {
                        if !weapon.contains(ch) {
                            tint = Tint::B(int(&un[y % 2]), true);
                        }
                    }
                    cv.put(1 + y as i64 - jump, x - 2 + dx_move + dx as i64, &ch.to_string(), tint);
                }
            }
        }
        cv.put(5, x - 2, &bar(f.hp[i], u.hp, 5), life(f.hp[i], u.hp));
        cv.put(6, x - 2, &center(&hero(u.hero), 5), Tint::B(HERO_TINT[u.hero as usize], true));
    }
    let pet = g.get("pet").map_or(-1, int);
    let arts = consts("engine", "PET_ART").as_array().map_or(0, Vec::len) as i64;
    if 0 <= pet && pet < arts && truthy(&g["pets"][pet as usize]) {
        let shown = team.iter().take(3).filter(|u| !u.blank()).count() as i64;
        let mut px = 3 + shown * step - 2;
        if px + 9 >= mob_x[0] - spacing.div_euclid(2) {
            px = 0.max(px - 1);
        }
        if px + 9 >= mob_x[0] - spacing.div_euclid(2) {
            cv.put(0, px - 2, &pet_look(g, pet)[1], Tint::C(super::colors::KEY));
        } else {
            scenery::companion(&mut cv, g, rec, px, 4, t);
        }
    }
    let ztint = zone_tint(zone);
    let first = &a.frames[0].mobs;
    for (j, &hp) in f.mobs.iter().enumerate() {
        let x = mob_x[j];
        let key = j as i64 + 3;
        let hit = dict_get(&hits, key);
        if hp == 0 {
            if let Some(h) = &hit {
                scenery::dissolve(&mut cv, 3, x, t - h.1);
            }
            if f.mobs.iter().all(|&m| m == 0) && t - f.at > 0.25 && j == 0 {
                cv.put(4, x - 1, "[¤]", Tint::B(221, true));
            }
            continue;
        }
        if boss && t < 0.38 {
            cv.put(3, x - 5, "« BOSS »", Tint::B(BAD, true));
            continue;
        }
        if boss {
            let mut tint = boss_tint(stage);
            let mut art = boss_art(stage, f.phase);
            if let Some(key) = g.get("_foe").filter(|v| truthy(v)).and_then(Value::as_str) {
                art = foes::small(key);
                tint = foes::tint(key);
            }
            for (y, row) in art.iter().enumerate() {
                for (dx, ch) in row.chars().enumerate() {
                    if ch != ' ' {
                        let hot = "✹≋".contains(ch) || (hit.is_some() && "◉◣◢".contains(ch));
                        cv.put(y as i64 + 1, x - 5 + dx as i64, &ch.to_string(), if hot { Tint::B(BAD, true) } else { Tint::B(tint, f.phase >= 2) });
                    }
                }
            }
            cv.put(6, x - 5, &bar(hp, a.enemy, 11), Tint::C(BAD));
        } else {
            if spacing >= 5 {
                for (y, row) in beast(zone, stage, j as i64).iter().enumerate() {
                    cv.put(2 + y as i64, x - 2, row, if hit.is_some() { Tint::B(BAD, true) } else { Tint::C(ztint) });
                }
            } else {
                cv.put(4, x - 1, if spacing < 3 { "ø" } else { "(o)" }, Tint::C(ztint));
            }
            let n = 1.max(spacing - 1);
            cv.put(5, x - n.div_euclid(2), &bar(hp, first[j], n), life(hp, first[j]));
        }
    }
    for event in &a.frames[recent..] {
        let gap = event.at - t;
        if gap > 0.4 / speed {
            break;
        }
        let i = event.actor;
        if i < 0 {
            continue;
        }
        for (j, n, _) in &event.hits {
            if *n > 0 || f.alive(i) == 0 || f.alive(*j) == 0 {
                continue;
            }
            let (ci, cj) = (coords[i as usize], coords[*j as usize]);
            let x = pyround(ci as f64 + (cj - ci) as f64 * (1. - gap * speed / 0.4));
            if step * 3 <= x && x < mob_x[0] - 1 {
                if !event.skill.is_empty() && i < 3 {
                    let u = &team[i as usize];
                    let k = kit(u.hero);
                    if k == 2 {
                        let glyph = ["✧", "*", "❄", "ϟ"][u.element as usize];
                        cv.put(0.max(pyround(3. - gap * speed * 8.)), cj, glyph, Tint::B(HERO_TINT[u.hero as usize], true));
                    } else if k == 4 {
                        cv.put(3, x - 1, "<·>", Tint::C(221));
                    } else {
                        cv.put(2 + j % 2, x - 1, ["▣›", "══›", "*", "✚", "·", "◎", "╳", "❋"][k as usize], Tint::B(221, true));
                    }
                } else {
                    let symbol = if i < 3 { ["╱", "─›", "✧", "+", "»", "°", "×", "*"][kit(team[i as usize].hero) as usize] } else { "‹" };
                    cv.put(2 + j % 2, x, symbol, Tint::C(if i < 3 { 221 } else { BAD }));
                }
            }
        }
    }
    for (i, action) in &actions {
        if f.hp[*i as usize] != 0 {
            choreography::effect(&mut cv, action, hero_x[*i as usize], coords[action.target as usize], 3, true);
        }
    }
    for (j, &until) in f.effects.iter().enumerate() {
        if until as f64 > t * 10. {
            cv.put(1, mob_x[j], "❄", Tint::C(153));
        }
    }
    for event in &rec[rec.len().saturating_sub(4)..] {
        if t - event.at > 0.32 / speed {
            continue;
        }
        for (j, amt, _) in &event.hits {
            if *amt > 0 && *j < 3 {
                cv.put(1, hero_x[*j as usize], "+", Tint::C(GOOD));
            } else if *amt > 0 && boss {
                cv.put(1, mob_x[0], "♥", Tint::C(BAD));
            }
        }
    }
    let (caption, ink) = scenery::cue(g, a, recent);
    if !caption.is_empty() && width >= 65 {
        cv.put(0, (width - caption.chars().count() as i64).div_euclid(2), &caption, Tint::B(ink, true));
    }
    for (j, (text, at)) in &hits {
        let x = coords[*j as usize];
        let mut text = text.clone();
        if *j >= 3 && !boss && spacing < 4 {
            text = if text.contains('!') { "!".into() } else { "*".into() };
        }
        let color = if text.starts_with('+') {
            Tint::C(GOOD)
        } else if text == "MISS" {
            Tint::C(DIM)
        } else if text.contains('!') {
            Tint::B(214, true)
        } else {
            Tint::B(BAD, true)
        };
        cv.put(0, x - (text.chars().count() as i64).div_euclid(2), &text, color);
        if *j >= 3 && f.alive(*j) == 0 {
            continue;
        }
        if t - at < 0.18 {
            cv.put(2, x, "✦", Tint::C(231));
        }
    }
    cv.ch
        .iter()
        .zip(&cv.tint)
        .map(|(row, tint)| {
            let text = row.iter().collect::<String>().trim_end().to_string();
            let n = text.chars().count();
            let mut t = vec![Tint::No];
            t.extend_from_slice(&tint[..n]);
            (format!(" {text}"), t)
        })
        .collect()
}
