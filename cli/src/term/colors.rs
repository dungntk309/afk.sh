//! afk_sh/colors.py: the shared 256-colour palette, rarity shimmer, ANSI
//! painting and the colouring of plain UI lines.
use super::{Tint, DATA};
use std::cell::Cell;
use std::sync::LazyLock;

pub const TIER: [i64; 5] = [180, 252, 221, 176, 195];
pub const RARITY: [i64; 6] = [250, 114, 75, 141, 214, 210];
pub const TITLE: i64 = 222;
pub const KEY: i64 = 117;
pub const GOOD: i64 = 114;
pub const BAD: i64 = 203;
pub const DIM: i64 = 244;
pub const MYTHIC: [i64; 13] = [210, 211, 212, 213, 177, 141, 111, 117, 123, 159, 158, 222, 216];

pub const ESC: &str = "\x1b[";
pub const RESET: &str = "\x1b[0m";

thread_local! {
    /// colors.LIVE[0]: a frame with moving parts was drawn
    static LIVE: Cell<bool> = const { Cell::new(false) };
    /// colors.STILL: animations frozen (tests, --no-animation)
    static STILL: Cell<bool> = const { Cell::new(false) };
}
pub fn live() -> bool {
    LIVE.with(Cell::get)
}
pub fn set_live(v: bool) {
    LIVE.with(|c| c.set(v));
}
pub fn still() -> bool {
    STILL.with(Cell::get)
}
pub fn set_still(v: bool) {
    STILL.with(|c| c.set(v));
}

/// colors.HERO: each hero's colour
pub static HERO: LazyLock<Vec<i64>> = LazyLock::new(|| {
    DATA["heroes"].as_array().map(|a| a.iter().map(|h| h.get("color").and_then(|c| c.as_i64()).unwrap_or(252)).collect()).unwrap_or_default()
});
static HERO_NAMES: LazyLock<Vec<String>> = LazyLock::new(|| {
    DATA["heroes"].as_array().map(|a| a.iter().map(|h| h["name"].as_str().unwrap_or("").to_string()).collect()).unwrap_or_default()
});
/// colors.TITLES, the cosmetic titles in their table order
static TITLES: LazyLock<Vec<String>> = LazyLock::new(|| {
    DATA["colors"]["titles"].as_array().map(|a| a.iter().map(|t| t.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default()
});
static TITLE_ORDER: LazyLock<Vec<String>> = LazyLock::new(|| {
    let mut t = TITLES.clone();
    t.sort_by_key(|s| std::cmp::Reverse(s.chars().count()));
    t
});
static TITLE_RAMPS: LazyLock<Vec<[i64; 3]>> = LazyLock::new(|| {
    DATA["colors"]["title_ramps"]
        .as_array()
        .map(|a| a.iter().map(|r| [super::int(&r[0]), super::int(&r[1]), super::int(&r[2])]).collect())
        .unwrap_or_default()
});

/// colors.shade on an index
pub fn shade_i(n: i64, k: i64) -> i64 {
    if k == 0 {
        return n;
    }
    if (16..232).contains(&n) {
        let v = n - 16;
        let (r, g, b) = (v / 36, v / 6 % 6, v % 6);
        let step = |x: i64| (x + k).clamp(0, 5);
        return 16 + 36 * step(r) + 6 * step(g) + step(b);
    }
    if (232..256).contains(&n) {
        return (n + 3 * k).clamp(232, 255);
    }
    n
}

/// colors.shade: a lighter (k > 0) or darker (k < 0) neighbour
pub fn shade(t: Tint, k: i64) -> Tint {
    match t {
        Tint::C(n) => Tint::C(shade_i(n, k)),
        Tint::B(n, b) => Tint::B(shade_i(n, k), b),
        Tint::Bg(n, b, g) => Tint::Bg(shade_i(n, k), b, g),
        Tint::BgNone(n) => Tint::BgNone(shade_i(n, k)),
        Tint::BgPair(n, m, b) => Tint::BgPair(shade_i(n, k), m, b),
        other => other,
    }
}

/// colors.gradient: light from above
pub fn gradient(t: Tint, y: i64, rows: i64) -> Tint {
    let share = y as f64 / (rows - 1).max(1) as f64;
    shade(t, if share < 0.3 { 1 } else if share > 0.75 { -1 } else { 0 })
}

/// colors.shine: character i of an n-long label of rarity r at time t
pub fn shine(r: i64, i: i64, n: i64, t: f64) -> Tint {
    if r < 4 || still() {
        return Tint::C(RARITY[r as usize]);
    }
    set_live(true);
    if r == 4 {
        let d = i - super::pymod((t * 10.) as i64, n + 12);
        return Tint::B(if d == 0 { 231 } else if d == -1 || d == 1 { 229 } else { 214 }, true);
    }
    Tint::B(MYTHIC[super::pymod(i - (t * 6.) as i64, MYTHIC.len() as i64) as usize], true)
}

pub fn fg(n: i64, bold: bool, background: Option<i64>) -> String {
    if let Some(b) = background {
        return format!("{ESC}38;5;{n};48;5;{b}m");
    }
    format!("{ESC}{}38;5;{n}m", if bold { "1;" } else { "" })
}

/// colors.paint: ANSI escapes around runs of one colour
pub fn paint(text: &str, colors: &[Tint]) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    let mut current = Tint::No;
    for (i, c) in text.chars().enumerate() {
        let k = colors.get(i).copied().unwrap_or(Tint::No);
        if k != current {
            if current.triple() && k != Tint::No {
                out.push_str(ESC);
                out.push_str("49m");
            }
            match k {
                Tint::No => out.push_str(RESET),
                Tint::Focus => {
                    out.push_str(RESET);
                    out.push_str(ESC);
                    out.push_str("7;1m");
                }
                Tint::C(n) => out.push_str(&fg(n, false, None)),
                Tint::B(n, b) => out.push_str(&fg(n, b, None)),
                Tint::Bg(n, b, g) => out.push_str(&fg(n, b, Some(g))),
                Tint::BgNone(n) => out.push_str(&fg(n, false, None)),
                Tint::BgPair(n, m, b) => out.push_str(&format!("{ESC}38;5;{n};48;5;({m}, {})m", if b { "True" } else { "False" })),
            }
            current = k;
        }
        out.push(c);
    }
    if current != Tint::No {
        out.push_str(RESET);
    }
    out
}

/// Python's \w on one character
pub fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
/// [^\W\d_]
fn letter(c: char) -> bool {
    c.is_alphabetic()
}
/// str.isupper
pub fn isupper(s: &str) -> bool {
    let mut cased = false;
    for c in s.chars() {
        if c.is_lowercase() {
            return false;
        }
        if c.is_uppercase() {
            cased = true;
        }
    }
    cased
}

/// re.finditer of `(?<![\w])(a|b|...)(?![\w])`: (start, end) in characters
fn words(line: &[char], names: &[String]) -> Vec<(usize, usize)> {
    let names: Vec<Vec<char>> = names.iter().map(|n| n.chars().collect()).collect();
    let mut out = vec![];
    let mut i = 0;
    while i <= line.len() {
        if i > 0 && word(line[i - 1]) {
            i += 1;
            continue;
        }
        let mut hit = None;
        for n in &names {
            if !n.is_empty() && line[i..].starts_with(n) && line.get(i + n.len()).is_none_or(|c| !word(*c)) {
                hit = Some(n.len());
                break;
            }
        }
        match hit {
            Some(k) => {
                out.push((i, i + k));
                i += k;
            }
            None => i += 1,
        }
    }
    out
}

/// UPPER_RE = [^\W\d_]{2,}(?:(?: & | )[^\W\d_]{2,})*
fn upper_runs(line: &[char]) -> Vec<(usize, usize)> {
    let run = |from: usize| -> usize { line[from..].iter().take_while(|c| letter(**c)).count() };
    let mut out = vec![];
    let mut i = 0;
    while i < line.len() {
        let n = run(i);
        if n < 2 {
            i += n.max(1);
            continue;
        }
        let start = i;
        let mut end = i + n;
        loop {
            let amp = ['\u{20}', '&', '\u{20}'];
            let next = if line[end..].starts_with(&amp) && run(end + 3) >= 2 {
                end + 3
            } else if line.get(end) == Some(&' ') && run(end + 1) >= 2 {
                end + 1
            } else {
                break;
            };
            end = next + run(next);
        }
        out.push((start, end));
        i = end;
    }
    out
}

const PLAIN: [&str; 12] = ["LC", "EXP", "ATK", "HP", "ST", "DPS", "MAX", "AFK", "CRIT", "LV", "MANA", "BOSS"];

fn heading(word: &str) -> bool {
    isupper(word) && !word.split_whitespace().all(|w| PLAIN.contains(&w))
}

/// KEY_RE matches: \[[^\]\s]{1,5}\] or a lone key name between spaces
fn keys(line: &[char]) -> Vec<(usize, usize)> {
    let mut out = vec![];
    let mut i = 0;
    while i < line.len() {
        if line[i] == '[' {
            let n = line[i + 1..].iter().take_while(|c| **c != ']' && !c.is_whitespace()).count();
            if (1..=5).contains(&n) && line.get(i + 1 + n) == Some(&']') {
                out.push((i, i + n + 2));
                i += n + 2;
                continue;
            }
        }
        if i > 0 && line[i - 1].is_whitespace() {
            let space = |k: usize| line.get(k).is_some_and(|c| c.is_whitespace());
            let mut hit = None;
            for w in ["Enter", "Esc", "Tab", "↑↓", "←→"] {
                let w: Vec<char> = w.chars().collect();
                if line[i..].starts_with(&w) && space(i + w.len()) {
                    hit = Some(w.len());
                    break;
                }
            }
            if hit.is_none() && (line[i].is_ascii_uppercase() || line[i] == '?') {
                if line.get(i + 1) == Some(&'/') && line.get(i + 2).is_some_and(char::is_ascii_uppercase) && space(i + 3) {
                    hit = Some(3);
                } else if space(i + 1) {
                    hit = Some(1);
                }
            }
            if hit.is_none() && ('1'..='3').contains(&line[i]) {
                if line.get(i + 1) == Some(&'–') && line.get(i + 2) == Some(&'3') && space(i + 3) {
                    hit = Some(3);
                } else if space(i + 1) {
                    hit = Some(1);
                }
            }
            if let Some(k) = hit {
                out.push((i, i + k));
                i += k;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// colors.title_glow: cosmetic titles shimmer along their ramp
pub fn title_glow(line: &str, mut colors: Vec<Tint>, t: f64) -> String {
    let chars: Vec<char> = line.chars().collect();
    colors.resize(colors.len().max(chars.len()), Tint::No);
    for (start, end) in words(&chars, &TITLE_ORDER) {
        let text: String = chars[start..end].iter().collect();
        let style = TITLES.iter().position(|x| *x == text).unwrap_or(0) as i64;
        if !still() {
            set_live(true);
        }
        let tick = if still() { 0 } else { (t * (4 + style % 4) as f64) as i64 };
        for (i, c) in colors.iter_mut().enumerate().take(end).skip(start) {
            let phase = i as i64 - start as i64 + tick * if style % 2 != 0 { -1 } else { 1 };
            let [low, mid, high] = TITLE_RAMPS[(style as usize) % TITLE_RAMPS.len()];
            let ramp = [231, high, mid, low, mid, high, mid, low];
            *c = Tint::B(ramp[super::pymod(phase + style, 8) as usize], true);
        }
    }
    paint(line, &colors)
}

/// colors.rich on a Painted line: only the title shimmer is added
pub fn rich_painted(line: &str, colors: &[Tint], t: f64) -> String {
    title_glow(line, colors.to_vec(), t)
}

/// colors.rich: title, headings, keys, hero and rarity names of a plain line
pub fn rich(line: &str, n: i64, last: bool, t: f64) -> String {
    let chars: Vec<char> = line.chars().collect();
    let len = chars.len();
    let mut colors = vec![Tint::No; len];
    let title = Tint::B(TITLE, true);
    let mut ws: Vec<String> = vec![];
    let mut k = 0;
    while k < len {
        let r = chars[k..].iter().take_while(|c| letter(**c)).count();
        if r > 1 {
            ws.push(chars[k..k + r].iter().collect());
        }
        k += r.max(1);
    }
    let upper = ws.iter().filter(|w| isupper(w)).count() as f64;
    if n == 0 || (!ws.is_empty() && upper >= 2f64.max(ws.len() as f64 * 0.8)) {
        colors = vec![title; len];
    } else {
        for (s, e) in upper_runs(&chars) {
            let text: String = chars[s..e].iter().collect();
            if heading(&text) {
                colors[s..e].fill(title);
            }
        }
    }
    for (s, e) in words(&chars, &HERO_NAMES) {
        let text: String = chars[s..e].iter().collect();
        let h = HERO_NAMES.iter().position(|x| *x == text).unwrap_or(0);
        colors[s..e].fill(Tint::C(HERO[h]));
    }
    const RARITY_NAMES: [&str; 6] = ["Huyền thoại", "Thần thoại", "Sử thi", "Thường", "Hiếm", "Tốt"];
    const ORDER: [&str; 6] = ["Thường", "Tốt", "Hiếm", "Sử thi", "Huyền thoại", "Thần thoại"];
    let names: Vec<String> = RARITY_NAMES.iter().map(|s| s.to_string()).collect();
    for (s, e) in words(&chars, &names) {
        let text: String = chars[s..e].iter().collect();
        let r = ORDER.iter().position(|x| *x == text).unwrap_or(0) as i64;
        let n = (e - s) as i64;
        for (x, tint) in colors[s..e].iter_mut().enumerate() {
            *tint = shine(r, x as i64, n, t);
        }
    }
    for x in 1..len.saturating_sub(1) {
        if (chars[x] == '↑' || chars[x] == '×') && chars[x - 1].is_whitespace() && chars[x + 1].is_whitespace() {
            colors[x] = Tint::C(if chars[x] == '↑' { GOOD } else { BAD });
        }
    }
    if last || line.trim_start().starts_with('[') {
        for (s, e) in keys(&chars) {
            colors[s..e].fill(Tint::B(KEY, true));
        }
    }
    if line.starts_with(" ›") {
        colors = colors
            .into_iter()
            .map(|c| match c {
                Tint::B(n, _) | Tint::Bg(n, _, _) | Tint::BgNone(n) | Tint::BgPair(n, _, _) => Tint::B(n, true),
                Tint::C(0) => Tint::B(231, true),
                Tint::C(n) => Tint::B(n, true),
                Tint::Focus => Tint::B(0, true),
                Tint::No => Tint::B(231, true),
            })
            .collect();
    }
    title_glow(line, colors, t)
}
