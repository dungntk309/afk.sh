//! Deterministic animation of prizes already committed by the writer.
use super::{
    colors::{DIM, TITLE},
    game::{consts, strs},
    int, num, pyround,
    text::Line,
    Tint,
};
use serde_json::{Map, Value};
use std::f64::consts::{FRAC_PI_2, TAU};
pub fn duration() -> f64 {
    num(consts("wheel", "SPIN"))
}
/// Optional parts of wheel.render
#[derive(Default)]
pub struct Opts<'a> {
    pub segments: Option<&'a Value>,
    pub rank: Option<Vec<String>>,
    pub title: Option<String>,
    pub again: Option<String>,
    pub show_all: bool,
    pub game: Option<&'a Map<String, Value>>,
    pub mono: f64,
}

/// wheel.best: the prize the pointer lands on
pub fn best<'a>(prizes: &'a [String], rank: &[String]) -> &'a String {
    rank.iter().find_map(|word| prizes.iter().find(|p| p.contains(word.as_str()))).unwrap_or(&prizes[0])
}

/// wheel.render: the spinning wheel, then the prizes
pub fn render(prizes: &[String], t: f64, coins: i64, w: i64, h: i64) -> Vec<Line> {
    render_with(prizes, t, coins, w, h, &Opts::default())
}

pub fn render_with(prizes: &[String], t: f64, coins: i64, w: i64, h: i64, o: &Opts) -> Vec<Line> {
    if prizes.is_empty() {
        return vec![];
    }
    let segments = o.segments.unwrap_or(consts("wheel", "SEGMENTS")).as_array().unwrap();
    let n = segments.len();
    let rank = o.rank.clone().unwrap_or_else(|| strs(consts("wheel", "RANK")));
    let top = best(prizes, &rank);
    let land = segments
        .iter()
        .position(|s| strs(&s[3]).iter().any(|word| top.contains(word.as_str())))
        .unwrap_or(0);
    let at = pyround((1. - (1. - (t / duration()).min(1.)).powi(3)) * (3 * n + land) as f64) as usize % n;
    let count = prizes.len();
    let mut title = o.title.clone().unwrap_or_else(|| format!("  VÒNG QUAY    ·    {count} lượt    ·    Còn {coins} xu"));
    let mut again = o.again.clone().unwrap_or_else(|| {
        if coins > 0 { "  Enter quay tiếp    L nhật ký    Esc về" } else { "  Hết xu    L nhật ký    Esc về" }.into()
    });
    if w < 50 && !o.show_all {
        title = format!("  VÒNG QUAY   {count} lượt   {coins} xu");
        again = if coins > 0 { "  Enter quay   L nhật ký   Esc" } else { "  Hết xu   L nhật ký   Esc" }.into();
    }
    if t >= duration() {
        let mut keys: Vec<&String> = vec![];
        for p in prizes {
            if !keys.contains(&p) {
                keys.push(p)
            }
        }
        let mut summary: Vec<Line> = keys
            .iter()
            .map(|p| {
                let c = prizes.iter().filter(|v| v == p).count();
                Line::plain(format!("  {p}{}", if c > 1 { format!(" ×{c}") } else { String::new() }))
            })
            .collect();
        if !o.show_all {
            let i = keys.iter().position(|p| *p == top).unwrap_or(0);
            let line = summary.remove(i);
            summary.insert(0, Line::plain(format!("  ★  {}", line.text.trim())));
        }
        if summary.len() as i64 + 4 <= h {
            summary.insert(0, Line::plain(""));
            summary.push(Line::plain(""));
        }
        if summary.len() as i64 > h - 2 {
            summary.truncate((h - 3).max(0) as usize);
            summary.push(Line::plain("  L xem đủ quà trong nhật ký"));
        }
        if !o.show_all && w >= 48 && h >= summary.len() as i64 + 16 {
            let skins = consts("events", "SKINS").as_array().unwrap();
            let skin = skins.iter().find(|s| top.starts_with("Skin ") && top.contains(s["name"].as_str().unwrap_or("\u{0}")));
            let pets = strs(consts("engine", "PETS"));
            let pet = pets.iter().position(|name| top.contains(name.as_str()) && (top.contains("THÚ") || top.contains("TIẾN HÓA")));
            let heroes = strs(consts("engine", "HERO"));
            let hero = match skin {
                Some(s) => heroes.iter().position(|x| *x == s["hero"]).map(|i| i as i64),
                None => consts("events", "RARE").as_array().unwrap().iter().map(int).find(|&i| top.contains("TƯỚNG SIÊU HIẾM") && top.contains(heroes[i as usize].as_str())),
            };
            let skin_id = skin.map(|s| int(&s["id"]));
            let evolved = top.contains("TIẾN HÓA");
            let empty = Map::new();
            let game = o.game.unwrap_or(&empty);
            if o.game.is_some_and(|g| g.get("_hd").is_some_and(super::truthy)) && (hero.is_some() || pet.is_some()) {
                let mut panel: Vec<Line> = (0..18.min(h - summary.len() as i64 - 2).max(0)).map(|_| Line::painted("  ", vec![Tint::No; 2])).collect();
                super::progress::portrait_of(&mut panel, 2, game, o.mono, hero, skin_id, pet.map(|p| p as i64), evolved);
                let mut out = vec![Line::plain(title)];
                out.extend(panel);
                out.extend(summary);
                out.push(Line::plain(again));
                return out;
            }
            let size = 32.min(2 * (h - summary.len() as i64 - 4)).max(0) as usize;
            let art = if let Some(hero) = hero {
                Some(super::chibi::portrait(hero, skin_id, t, size, &super::chibi::equipment(game, hero), false))
            } else {
                pet.map(|p| super::chibi::portrait(p as i64, Some(i64::from(evolved)), t, size, &Value::Null, true))
            };
            if let Some(art) = art {
                for (text, colors) in super::showcase::framed(&art, Tint::C(TITLE), "").into_iter().rev() {
                    let mut c = vec![Tint::No, Tint::No];
                    c.extend(colors);
                    summary.insert(0, Line::painted(format!("  {text}"), c));
                }
            }
        }
        let mut out = vec![Line::plain(title)];
        out.extend(summary);
        out.push(Line::plain(again));
        out.truncate(h.max(0) as usize);
        return out;
    }
    let label = |i: usize, k: usize| segments[i % n][k].as_str().unwrap();
    if h < 17 || w < 70 {
        let mut out = vec![Line::plain(title), Line::plain("")];
        for i in (0..n.min(((h - 3).max(0) / 2 * 2) as usize)).step_by(2) {
            let j = at + i;
            out.push(Line::plain(format!(
                "{}{} {}    {} {}",
                if i == 0 { "  › " } else { "    " },
                label(j, 0),
                super::game::ljust(label(j, 1), 14),
                label(j + 1, 0),
                label(j + 1, 1)
            )))
        }
        out.push(Line::plain("  Đang quay…    Enter xem quà"));
        return out;
    }
    let (width, rows) = ((w - 2).min(72), (h - 4).min(15));
    let (cx, cy) = (width / 2, rows / 2);
    let (rx, ry) = ((cx - 8).min(26) as f64, (cy - 1).max(4) as f64);
    let mut grid = vec![vec![(' ', Tint::No); width as usize]; rows as usize];
    let mut put = |x: i64, y: i64, s: &str, tint: Tint| {
        for (i, c) in s.chars().enumerate() {
            if let Some(cell) = grid
                .get_mut(y as usize)
                .and_then(|r| r.get_mut((x + i as i64) as usize))
            {
                *cell = (c, tint)
            }
        }
    };
    let pos = |k: usize, r: f64| {
        let a = TAU * k as f64 / n as f64 - FRAC_PI_2;
        (
            cx + pyround(rx * r * a.cos()),
            cy + pyround(ry * r * a.sin()),
        )
    };
    for (k, s) in segments.iter().enumerate() {
        let (x, y) = pos(k, 1.);
        let text = format!("{} {}", label(k, 0), label(k, 1));
        let (text, tint) = if k == at {
            (format!("[{text}]"), Tint::B(int(&s[2]), true))
        } else {
            (format!(" {text} "), Tint::C(DIM))
        };
        put(x - text.chars().count() as i64 / 2, y, &text, tint)
    }
    for r in [0.35, 0.55, 0.75] {
        let (x, y) = pos(at, r);
        put(x, y, if r < 0.7 { "•" } else { "◆" }, Tint::B(221, true))
    }
    put(cx - 4, cy, "✦ QUAY ✦", Tint::B(222, true));
    let mut colors = vec![Tint::B(TITLE, true); title.chars().count()];
    colors[..2].fill(Tint::No);
    let mut out = vec![Line::painted(title, colors), Line::plain("")];
    for row in grid {
        let s: String = row.iter().map(|v| v.0).collect();
        let text = s.trim_end();
        let mut colors = vec![Tint::No; 2];
        colors.extend(row.iter().take(text.chars().count()).map(|v| v.1));
        out.push(Line::painted(format!("  {text}"), colors))
    }
    out.push(Line::plain(""));
    out.push(Line::plain("  Đang quay…    Enter xem quà"));
    out
}
