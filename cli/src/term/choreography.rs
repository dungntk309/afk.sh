//! afk_sh/choreography.py: attack poses sampled from the battle clock.
use super::bigscene::Stage;
use super::fight::Fight;
use super::game::{appearance, form};
use super::scenery::Put;
use super::{floordiv, int, motion, pixel, pymod, pyround, truthy, Row, Tint};
use serde_json::{Map, Value};
use std::cell::RefCell;
use std::collections::HashMap;

const MELEE: [i64; 5] = [0, 4, 6, 8, 9];
pub const INK: [i64; 10] = [117, 121, 215, 218, 203, 141, 81, 119, 228, 208];
const MARK: [&str; 10] = ["✦│✦", "↘↘↘", "✹", "❀", "╲✦╱", "◎", "▲▲▲", "❋", "✧┃✧", "══»"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Action {
    pub hero: i64,
    pub target: i64,
    pub ms: i64,
    pub skill: bool,
    pub landed: bool,
}

/// choreography.actions: who is mid-attack, in the order Python's dict keeps
pub fn actions(g: &Map<String, Value>, fight: &Fight, recent: usize) -> Vec<(i64, Action)> {
    if truthy(g.get("_classic").unwrap_or(&Value::Null)) || truthy(g.get("_still").unwrap_or(&Value::Null)) || g.get("effects").and_then(Value::as_str) == Some("low") {
        return vec![];
    }
    let t = super::num(&g["elapsed"]);
    let mut found: Vec<(i64, Action)> = vec![];
    let frames = &fight.frames;
    let mut first = recent;
    while first > 0 && t - frames[first - 1].at <= 0.49 {
        first -= 1;
    }
    for event in &frames[first..] {
        let ms = pyround((t - event.at) * 1000.);
        if ms < -540 {
            break;
        }
        let i = event.actor;
        if !(0..3).contains(&i) || fight.team[i as usize].blank() {
            continue;
        }
        let hero = fight.team[i as usize].hero;
        let skill = !event.skill.is_empty() && !["Tê cóng", "Sốc nhiệt", "Phá giáp", "Vỡ băng"].contains(&event.skill.as_str());
        let window = if skill { (-540..490).contains(&ms) } else { (-210..200).contains(&ms) };
        if hero >= INK.len() as i64 || !window {
            continue;
        }
        let target = event.hits.iter().find(|h| h.0 >= 3 && h.1 <= 0).map_or(i, |h| h.0);
        if target == i && !skill {
            continue;
        }
        let landed = event.hits.iter().any(|h| h.0 == target && h.1 < 0);
        let action = Action { hero, target, ms, skill, landed };
        match found.iter_mut().find(|(k, _)| *k == i) {
            Some((_, old)) => {
                if ms.abs() < old.ms.abs() {
                    *old = action;
                }
            }
            None => found.push((i, action)),
        }
    }
    found
}

pub fn ease(t: f64) -> f64 {
    let p = t.clamp(0., 1.);
    p * p * (3. - 2. * p)
}

/// choreography.position: (x, lift) of an attacker
pub fn position(action: &Action, home: i64, target: i64, scale: f64) -> (i64, i64) {
    let (h, ms) = (action.hero, action.ms as f64);
    if !action.skill {
        return (home + pyround(scale * 3. * ease((ms + 180.) / 170.) * (1. - ease(ms / 190.))), 0);
    }
    let start = [-215., -440., -440., -510., -450., -300., -370., -355., -500., -135.][super::game::art_id(h) as usize];
    let p = ease((ms - start) / -start);
    let back = ease((ms - 145.) / 345.);
    let mut lift = [0., 4., 1., 3., 5., 2., 4., 1., 5., 0.][super::game::art_id(h) as usize] * 4. * p * (1. - p);
    if [3, 5, 8].contains(&h) {
        lift = (if h == 3 { 3. } else if h == 5 { 2. } else { 5. }) * ease((ms - start) / 190.) * (1. - ease((ms + 150.) / 150.));
    }
    
    let x = if MELEE.contains(&h) && target > home {
        let reach = [24., 0., 0., 0., 15., 0., 14., 0., 16., 23.][super::game::art_id(h) as usize];
        let dash = 0.max(target - home - pyround(scale * reach));
        let mut v = dash as f64 * p;
        if h == 4 {
            v += scale * 12. * ease(ms / 115.);
            lift += 3. * 4. * back * (1. - back);
        }
        if h == 0 || h == 9 {
            v -= scale * 3. * ease((ms + 480.) / 220.) * (1. - p);
        }
        v
    } else {
        scale * (if h == 1 { -4. } else { 2. }) * p
    };
    (pyround(home as f64 + x * (1. - back)), pyround(lift * scale))
}

type PoseKey = (i64, i64, Option<i64>, i64, bool, i64, bool);
thread_local! {
    static POSES: RefCell<HashMap<PoseKey, Vec<Row>>> = RefCell::new(HashMap::new());
}

/// choreography.pose: the cropped attack sprite
pub fn pose(h: i64, rank: i64, skin: Option<i64>, uniform: i64, large: bool, ms: i64, skill: bool) -> Vec<Row> {
    let key = (h, rank, skin, uniform, large, ms, skill);
    if let Some(rows) = POSES.with(|c| c.borrow().get(&key).cloned()) {
        return rows;
    }
    let height = if large { 36 } else { 16 };
    let width = if large { 80 } else { 38 };
    let contact = [-25., -100., -25., -90., 0., -65., -20., -65., -10., -60.][super::game::art_id(h) as usize];
    let msf = ms as f64;
    let rig = if skill {
        let raw = if ms < 0 { ((ms + 540) as f64 * (540. + contact)) / 540. - 540. } else { contact + (100. - contact) * ease((msf - 80.) / 260.) };
        motion::special(h as usize, raw).0
    } else {
        motion::sample(h as usize, contact + if ms < 0 { msf } else { 0f64.max(msf - 55.) })
    };
    let cast = if ms < -150 { -1 } else if ms < 80 { 3 } else { 1 };
    let grid = pixel::sprite(h, rank, width, height, skin, uniform, [None; 4], pymod(floordiv(ms, 80), 8), cast, false, Some(&rig), true);
    let cut = (48 + height) as usize;
    let mut rows = pixel::blocks(&grid[..cut.min(grid.len())].to_vec());
    while rows.first().is_some_and(|r| r.0.trim().is_empty()) {
        rows.remove(0);
    }
    let limit = if large { 21 } else { 9 };
    if rows.len() > limit {
        let n = rows.len();
        rows = (0..limit).map(|i| rows[pyround((i * (n - 1)) as f64 / (limit - 1) as f64) as usize].clone()).collect();
    }
    POSES.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 256 {
            c.clear();
        }
        c.insert(key, rows.clone());
    });
    rows
}

/// choreography.actor: draw a posed attacker on the big stage; its x
pub fn actor(st: &mut Stage, g: &Map<String, Value>, action: &Action, home: i64, target: i64, large: bool) -> i64 {
    let h = action.hero;
    let (x, jump) = position(action, home, target, if large { 1. } else { 0.48 });
    let uniform = g.get("uniform").and_then(|u| u.get(h.to_string())).map_or(0, int);
    let ms40 = pyround(action.ms as f64 / 40.) * 40;
    let rows = pose(h, form(g, h), appearance(g, h), uniform, large, ms40, action.skill);
    let floor = (10 - jump).max(rows.len() as i64 - st.extra + 1);
    let width = |t: &str| t.chars().count() as i64;
    let left = rows.iter().map(|(t, _)| width(t) - width(t.trim_start())).min().unwrap_or(0);
    let right = rows.iter().map(|(t, _)| width(t.trim_end())).max().unwrap_or(0);
    let mid = rows.first().map_or(0, |r| width(&r.0) / 2);
    let x = (st.w - right + mid).min((mid - left).max(x));
    if action.skill && MELEE.contains(&h) && -190 < action.ms && action.ms < 120 {
        for k in 0..3 {
            st.put(floor - 3 - k * 2, x - if large { 15 } else { 9 } - k, "··──", Tint::C(INK[super::game::art_id(h) as usize]));
        }
    }
    let top = floor - rows.len() as i64;
    for (k, (text, colors)) in rows.iter().enumerate() {
        let y = top + k as i64;
        if -st.extra <= y && y < 10 {
            st.blit(y, x - width(text) / 2, &[(text.clone(), colors.clone())], None);
        }
    }
    x
}

/// choreography.effect: the skill's mark between caster and target
pub fn effect(put: &mut dyn Put, action: &Action, x: i64, target: i64, y: i64, compact: bool) {
    let (h, ms) = (action.hero, action.ms);
    if !action.skill {
        return;
    }
    let color = Tint::B(INK[super::game::art_id(h) as usize], true);
    let mark = MARK[super::game::art_id(h) as usize];
    if !compact && h == 9 && -110 < ms && ms < 125 {
        for k in 0..3 {
            put.put(y + k, x - 17 + k * 2, "▄▄▄▄▄▄▄▄", Tint::C([196, 208, 220][k as usize]));
        }
    }
    if ms < 0 && !MELEE.contains(&h) {
        let p = ease((ms + 400) as f64 / 400.);
        let high = if compact { 1. } else { 4. };
        let u = pyround(x as f64 + (target - x) as f64 * p);
        if h == 1 {
            for k in 0..3 {
                put.put(y - pyround(4. * p * (1. - p) * high) + k - 1, u - k, if compact { "↘" } else { "▀▀▄›" }, color);
            }
        } else if h == 2 {
            let col = target - pyround((1. - p) * if compact { 10. } else { 22. });
            let row = y - pyround((1. - p * p) * high);
            if !compact {
                for k in 1..5 {
                    put.put(row - k, col - 2 * k, "▀▄█▄", Tint::C(if k > 2 { 202 } else { 220 }));
                }
            }
            put.put(row, col, "╲✹", color);
        } else if h == 5 {
            let r = pyround(1. + (1. - p) * 6.);
            put.put(y, target - r, "›", color);
            put.put(y, target + r, "‹", color);
        } else {
            put.put(y, u, mark, color);
        }
    }
    if action.landed && (0..260).contains(&ms) {
        put.put(y, target - mark.chars().count() as i64 / 2, mark, color);
        if compact {
            return;
        }
        let r = 1 + (ms as f64 / 70.) as i64;
        for side in [-1i64, 1] {
            if h == 4 {
                for k in 1..r + 2 {
                    if 0 <= y - k && y + k <= 9 {
                        put.put(y - k, target + side * 2 * k, if side < 0 { "▀▄" } else { "▄▀" }, color);
                        put.put(y + k, target + side * 2 * k, if side < 0 { "▄▀" } else { "▀▄" }, color);
                    }
                }
            } else if h == 0 {
                put.put(y - 1, target + side * r, "✦", color);
                put.put(y + 1, target + side * r, "✦", color);
            } else if h == 6 || h == 7 {
                for k in 0..r {
                    let col = target + side * r * 2;
                    if h == 6 {
                        put.put(9 - k, col, if k == r - 1 { "▲" } else { "█▌" }, color);
                    } else {
                        put.put(9 - k, col + k % 2, if k == r - 1 { "❋" } else { "╱" }, color);
                    }
                }
            } else if h == 8 {
                for k in 1..r + 1 {
                    put.put(y - k, target, "█", color);
                }
                put.put(9, target + side * r * 2, "✦", color);
            } else {
                put.put(y - 1, target + side * 2 * r, "✧", color);
            }
        }
    }
}
