//! afk_sh/foes.py: the daily boss and dungeon foes with their own art.
use super::bigscene::shaded;
use super::game::{center, consts, s, strs};
use super::{fmod, int, Row, Tint};

pub const WIDTH: i64 = 18;

pub fn name(key: &str) -> String {
    s(&consts("foes", "FOES")[key]["name"])
}
pub fn tint(key: &str) -> i64 {
    int(&consts("foes", "FOES")[key]["tint"])
}

/// foes.big: a large idle frame, eyes and flames animated
pub fn big(key: &str, t: f64, phase: i64) -> Vec<Row> {
    let foe = &consts("foes", "FOES")[key];
    let frame = strs(&foe["big"][((t * 2.2) as i64).rem_euclid(2) as usize]);
    let blink = fmod(t, 3.3) < 0.15;
    let eye = if blink { "─" } else if phase >= 2 { "✹" } else { "◉" };
    let rows = shaded(&frame, eye, Tint::B(int(&foe["tint"]), phase >= 2), WIDTH, t, true);
    let flare = if ((t * 4.) as i64).rem_euclid(2) != 0 { Tint::B(214, true) } else { Tint::B(229, true) };
    rows.into_iter()
        .map(|(text, tints)| {
            let k = text.chars().zip(tints).map(|(ch, k)| if "^ϟ✦✧◈◆◇†".contains(ch) { flare } else { k }).collect();
            (text, k)
        })
        .collect()
}

/// foes.small
pub fn small(key: &str) -> Vec<String> {
    strs(&consts("foes", "FOES")[key]["small"]).iter().map(|r| center(&r.replace('e', "◉"), 11)).collect()
}
