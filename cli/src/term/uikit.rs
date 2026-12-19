//! ui.py helpers around the screens: clickable buttons, row picking, focus and styling.
use super::panels::Ctx;
use super::progress::{groups_of, label, menu_of};
use super::text::{cells, number, short, Line};
use super::{colors, int, Tint};
use serde_json::{Map, Value};

/// A clickable spot: (row, first column, end column, key)
pub type Button = (usize, i64, i64, String);

fn key_of(word: &str) -> Option<&'static str> {
    match word {
        "Enter" => Some("\r"),
        "Esc" => Some("esc"),
        _ => None,
    }
}

/// ui.buttons: [X] Label boxes, or footer-style "X Label" pairs on key-hint lines
pub fn buttons(lines: &[Line]) -> Vec<Button> {
    let mut found = vec![];
    for (row, line) in lines.iter().enumerate() {
        let chars: Vec<char> = line.text.chars().collect();
        let (mut boxed, mut bare) = (vec![], vec![]);
        // segments: \S+(?: \S+)*
        let mut i = 0;
        while i < chars.len() {
            if chars[i].is_whitespace() {
                i += 1;
                continue;
            }
            let start = i;
            let mut end = i;
            loop {
                while end < chars.len() && !chars[end].is_whitespace() {
                    end += 1;
                }
                if end + 1 < chars.len() && chars[end] == ' ' && !chars[end + 1].is_whitespace() {
                    end += 1;
                    continue;
                }
                break;
            }
            let seg: String = chars[start..end].iter().collect();
            let head = seg.split(' ').next().unwrap_or("").to_string();
            let col = cells(&chars[..start].iter().collect::<String>());
            let span = (row, col, col + cells(&seg));
            let hc: Vec<char> = head.chars().collect();
            let single = |c: char| c.is_ascii_uppercase() || c == '?';
            if hc.len() == 3 && hc[0] == '[' && hc[2] == ']' && (hc[1].is_ascii_uppercase() || hc[1].is_ascii_digit() || hc[1] == '?') {
                boxed.push((span.0, span.1, span.2, hc[1].to_ascii_lowercase().to_string()));
            } else if key_of(&seg).is_some() || (seg.contains(' ') && (key_of(&head).is_some() || (hc.len() == 1 && single(hc[0])))) {
                let k = key_of(&head).map(String::from).unwrap_or_else(|| head.to_lowercase());
                bare.push((span.0, span.1, span.2, k));
            }
            i = end;
        }
        found.extend(boxed);
        if bare.len() >= 2 {
            found.extend(bare);
        }
    }
    found
}

/// ui.highlight: mark display columns [start, end) as the focused button
pub fn highlight(line: &Line, start: i64, end: i64) -> Line {
    let n = line.text.chars().count();
    let mut tint = line.colors.clone().unwrap_or_else(|| vec![Tint::No; n]);
    let mut col = 0;
    for (i, ch) in line.text.chars().enumerate() {
        if start <= col && col < end && i < tint.len() {
            tint[i] = Tint::Focus;
        }
        col += cells(&ch.to_string());
    }
    Line::painted(line.text.clone(), tint)
}

fn strip_chars(s: &str, set: &str) -> String {
    s.trim_matches(|c| set.contains(c)).to_string()
}

/// ui.pick: a click on a list row → (position, same row?)
#[allow(clippy::too_many_arguments)]
pub fn pick(x: Option<&Ctx>, lines: &[Line], cx: i64, y: i64, j: i64, m: &str) -> Option<(i64, bool)> {
    if matches!(m, "skill" | "wardrobe" | "pets") && lines.iter().any(|l| l.choice.is_some()) {
        if 0 <= y && (y as usize) < lines.len() {
            let (n, edge) = lines[y as usize].choice.unwrap_or((None, 0));
            if let Some(n) = n {
                if 0 <= cx && cx < edge {
                    return Some((n, false));
                }
            }
        }
        return None;
    }
    let text: Vec<String> = lines.iter().map(|l| l.text.clone()).collect();
    if m == "m" {
        let x = x?;
        let shown = menu_of(x);
        let groups = groups_of(x);
        let head = text.iter().position(|v| groups.first().is_some_and(|g| v.contains(&g.0)));
        let Some(head) = head.filter(|&h| groups.len() >= 2 && text[h].contains(&groups[1].0)) else {
            if 0 < y && (y as usize) + 2 < text.len() {
                for (k, key) in shown.iter().enumerate() {
                    if strip_chars(&text[y as usize], " ›●×✓▶") == label(key) {
                        return Some((k as i64, k as i64 == j));
                    }
                }
            }
            return None;
        };
        if y <= head as i64 {
            return None;
        }
        let at = text[head].find(&groups[1].0).map(|b| text[head][..b].chars().count()).unwrap_or(0) as i64;
        let col = (at - 3).max(1);
        let group = ((cx / col) as usize).min(groups.len() - 1);
        let row = (y - head as i64 - 1) as usize;
        let keys = &groups[group].1;
        if row >= keys.len() {
            return None;
        }
        let k = shown.iter().position(|v| *v == keys[row])? as i64;
        return Some((k, k == j));
    }
    let top = text.iter().position(|v| v.chars().take(5).any(|c| c == '›'))?;
    if !(0 <= y && (y as usize) < text.len()) {
        return None;
    }
    let c = text[top].chars().position(|ch| ch == '›')?;
    let row = |v: &str| {
        let chars: Vec<char> = v.chars().collect();
        let left: String = chars.iter().take(c + 1).collect();
        let body: String = chars.iter().skip(c + 1).collect::<String>().trim().to_string();
        left.trim().is_empty() && !body.is_empty() && !body.starts_with(['─', '━'])
    };
    let y = y as usize;
    if y != top {
        let step: i64 = if y > top { 1 } else { -1 };
        let mut n = top as i64 + step;
        loop {
            if !row(&text[n as usize]) {
                return None;
            }
            if n == y as i64 {
                break;
            }
            n += step;
        }
    }
    Some((j + (y as i64 - top as i64), y == top && !matches!(m, "skill" | "pets" | "wardrobe")))
}

const ASCII: [(char, char); 19] = [
    ('━', '#'),
    ('─', '-'),
    ('·', '.'),
    ('›', '>'),
    ('←', '<'),
    ('→', '>'),
    ('↑', '^'),
    ('↓', 'v'),
    ('đ', 'd'),
    ('Đ', 'D'),
    ('×', 'x'),
    ('★', '*'),
    ('◆', '*'),
    ('●', '*'),
    ('✓', '+'),
    ('↔', '='),
    ('✧', '*'),
    ('✦', '*'),
    ('•', '.'),
];

/// The --ascii transliteration of ui.style
pub fn ascii(line: &str) -> String {
    use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};
    let mapped: String = line.chars().map(|c| ASCII.iter().find(|p| p.0 == c).map_or(c, |p| p.1)).collect();
    mapped.nfd().filter(|c| !is_combining_mark(*c)).map(|c| if c.is_ascii() { c } else { '?' }).collect()
}

/// ui.style: cut every line to the width and colour it for the theme
pub fn style(lines: &[Line], ascii_out: bool, theme: &str, w: i64, mono: f64) -> Vec<String> {
    let palette = &super::DATA["themes"][theme];
    let n_lines = lines.len();
    let mut out = vec![];
    for (n, line) in lines.iter().enumerate() {
        let text = if ascii_out { ascii(&line.text) } else { line.text.clone() };
        let cut = short(&text, w - 1);
        let last = n + 1 == n_lines;
        if theme == "color" && !ascii_out {
            out.push(match &line.colors {
                Some(c) => colors::rich_painted(&cut, &c[..c.len().min(cut.chars().count())], mono),
                None => colors::rich(&cut, n as i64, last, mono),
            });
            continue;
        }
        let mut s = cut;
        let has_palette = palette.as_array().is_some_and(|a| !a.is_empty());
        if !has_palette && (s.starts_with(" ›") || ["TRANG BỊ", "DÒNG PHỤ", "HIỆU QUẢ"].iter().any(|t| s.contains(t))) {
            s = format!("\x1b[1m{s}\x1b[0m");
        }
        if has_palette {
            let idx = if n == 0 { 0 } else if last || s.starts_with(" ›") { 2 } else { 1 };
            s = format!("\x1b[38;5;{}m{s}\x1b[0m", int(&palette[idx]));
        }
        out.push(s);
    }
    out
}

/// ui.compact: the one-line view
pub fn compact(calc: &super::screens::Calc, g: &Map<String, Value>) -> String {
    format!(
        "Ải {:02} · LC {} · {}G · {} rương chờ",
        int(&g["stage"]),
        number(calc.team_cp(g) as f64),
        number(super::num(&g["gold"])),
        super::screens::loot_count(&g["pending"])
    )
}
