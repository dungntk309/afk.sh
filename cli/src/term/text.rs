//! A screen line (Python str or colors.Painted) and the text helpers of
//! afk_sh/ui.py and battle_view.py: number, duration, short, cells, bar,
//! colored, section.
use super::Tint;
use serde_json::{json, Value};

/// A line as ui.py holds it: plain text, or text with one colour per
/// character; `choice` and `dots` are the attributes Painted lines carry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    pub text: String,
    pub colors: Option<Vec<Tint>>,
    /// (list position, clickable width) of a list row (showcase.page)
    pub choice: Option<(Option<i64>, i64)>,
    /// the snapshot the HD renderer draws from this row down
    pub dots: Option<Value>,
    pub dots_area: bool,
}

impl Line {
    pub fn plain(text: impl Into<String>) -> Line {
        Line { text: text.into(), ..Line::default() }
    }
    /// colors.Painted(text, colors): missing colours are None
    pub fn painted(text: impl Into<String>, colors: Vec<Tint>) -> Line {
        let text = text.into();
        Line { colors: Some(colors), text, ..Line::default() }
    }
    pub fn is_painted(&self) -> bool {
        self.colors.is_some()
    }
    pub fn json(&self) -> Value {
        let colors = match &self.colors {
            Some(c) => json!(c.iter().map(|t| t.json()).collect::<Vec<_>>()),
            None => Value::Null,
        };
        match &self.dots {
            Some(d) => json!([self.text, colors, d]),
            None => json!([self.text, colors]),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
    /// The inverse of json(): [text, colours|null, dots?]
    pub fn from_json(v: &Value) -> Line {
        let text = v[0].as_str().unwrap_or("").to_string();
        let colors = v[1].as_array().map(|a| a.iter().map(Tint::from_json).collect());
        let dots = v.get(2).filter(|d| !d.is_null()).cloned();
        Line { text, colors, dots, ..Line::default() }
    }
    pub fn len(&self) -> usize {
        self.text.chars().count()
    }
}

impl From<&str> for Line {
    fn from(s: &str) -> Line {
        Line::plain(s)
    }
}
impl From<String> for Line {
    fn from(s: String) -> Line {
        Line::plain(s)
    }
}

pub fn lines_json(lines: &[Line]) -> Value {
    Value::Array(lines.iter().map(Line::json).collect())
}

/// ui.number
pub fn number(n: f64) -> String {
    for (v, s) in [(1e9, "B"), (1e6, "M"), (1e3, "k")] {
        if n >= v {
            return format!("{:.1}{s}", n / v);
        }
    }
    format!("{}", n as i64)
}

/// ui.duration
pub fn duration(t: f64) -> String {
    let t = t as i64;
    format!("{:02}:{:02}:{:02}", t.div_euclid(3600), t.div_euclid(60).rem_euclid(60), t.rem_euclid(60))
}

pub fn wide(c: char) -> bool {
    crate::statusbar::wide(c)
}

/// ui.short: cut to w display columns
pub fn short(s: &str, w: i64) -> String {
    let mut w = w;
    let mut line = String::new();
    for c in s.chars() {
        w -= if wide(c) { 2 } else { 1 };
        if w < 0 {
            break;
        }
        line.push(c);
    }
    line
}

/// ui.cells: display columns
pub fn cells(s: &str) -> i64 {
    s.chars().map(|c| if wide(c) { 2 } else { 1 }).sum()
}

/// ui.bar(percent, n)
pub fn pbar(percent: f64, n: i64) -> String {
    let k = super::pyround(n as f64 * percent).clamp(0, n);
    format!("{}{}", "━".repeat(k as usize), "·".repeat((n - k) as usize))
}

/// battle_view.colored(*parts)
pub fn colored(parts: &[(String, Tint)]) -> Line {
    let mut text = String::new();
    let mut colors = vec![];
    for (t, c) in parts {
        text.push_str(t);
        colors.extend(std::iter::repeat_n(*c, t.chars().count()));
    }
    Line::painted(text, colors)
}

/// battle_view.section
pub fn section(label: &str, width: i64, color: i64) -> Line {
    let n = (width - label.chars().count() as i64 - 4).max(0) as usize;
    colored(&[(format!("  {label}  "), Tint::B(color, true)), ("─".repeat(n), Tint::C(super::colors::DIM))])
}

/// format(n, ",") for an int
pub fn commas(n: i64) -> String {
    afk_core::actions::commas(n)
}

/// Python's f"{x:.0e}"
pub fn sci0(x: f64) -> String {
    let s = format!("{x:.0e}");
    match s.split_once('e') {
        Some((m, e)) => {
            let e: i64 = e.parse().unwrap_or(0);
            format!("{m}e{}{:02}", if e < 0 { '-' } else { '+' }, e.abs())
        }
        None => s,
    }
}

/// Python's f"{x:.0%}"
pub fn pct0(x: f64) -> String {
    format!("{:.0}%", x * 100.)
}

/// panels.fit: cut to n characters with an ellipsis
pub fn fit(s: &str, n: i64) -> String {
    let len = s.chars().count() as i64;
    if len <= n {
        return s.to_string();
    }
    let keep = (n - 1).max(0) as usize;
    s.chars().take(keep).collect::<String>() + "…"
}

/// Python's items[:n] for a possibly negative n
pub fn head<T: Clone>(items: &[T], n: i64) -> Vec<T> {
    let len = items.len() as i64;
    let end = if n < 0 { (len + n).max(0) } else { n.min(len) };
    items[..end as usize].to_vec()
}

fn alpha(c: Option<&char>) -> bool {
    c.is_some_and(|c| c.is_alphabetic())
}

/// textwrap.wrap(text, width) with the default TextWrapper settings
pub fn wrap(text: &str, width: i64) -> Vec<String> {
    wrap_indent(text, width, "")
}

/// textwrap.wrap(text, width, subsequent_indent=indent)
pub fn wrap_indent(text: &str, width: i64, indent: &str) -> Vec<String> {
    let text: Vec<char> = text.chars().map(|c| if "\t\n\x0b\x0c\r".contains(c) { ' ' } else { c }).collect();
    // chunks: runs of spaces, words split after inner hyphens
    let mut chunks: Vec<Vec<char>> = vec![];
    let mut i = 0;
    while i < text.len() {
        let start = i;
        if text[i] == ' ' {
            while i < text.len() && text[i] == ' ' {
                i += 1;
            }
        } else {
            i += 1;
            while i < text.len() && text[i] != ' ' {
                if text[i] == '-' && i > start {
                    let before = |k: usize| if i >= k { text.get(i - k) } else { None };
                    let after = |k: usize| text.get(i + k);
                    let hyphen_ok = (alpha(before(1)) && alpha(before(2)) && i >= start + 2)
                        || (alpha(before(1)) && before(2) == Some(&'-') && alpha(before(3)));
                    let next_ok = alpha(after(1)) && (alpha(after(2)) || (after(2) == Some(&'-') && alpha(after(3))));
                    if hyphen_ok && next_ok {
                        i += 1;
                        break;
                    }
                }
                i += 1;
            }
        }
        chunks.push(text[start..i].to_vec());
    }
    chunks.reverse();
    let full = width;
    let mut lines: Vec<String> = vec![];
    let blank = |c: &Vec<char>| c.iter().all(|&x| x == ' ');
    while !chunks.is_empty() {
        let mut cur: Vec<Vec<char>> = vec![];
        let mut cur_len = 0;
        let prefix = if lines.is_empty() { "" } else { indent };
        let width = (full - prefix.chars().count() as i64).max(1) as usize;
        if !lines.is_empty() && chunks.last().is_some_and(blank) {
            chunks.pop();
        }
        while let Some(c) = chunks.last() {
            if cur_len + c.len() <= width {
                cur_len += c.len();
                cur.push(chunks.pop().unwrap());
            } else {
                break;
            }
        }
        if let Some(chunk) = chunks.pop_if(|c| c.len() > width) {
            let space_left = if width > cur_len { width - cur_len } else { 1 };
            let mut end = space_left;
            if chunk.len() > space_left {
                if let Some(h) = chunk[..space_left].iter().rposition(|&c| c == '-') {
                    if h > 0 && chunk[..h].iter().any(|&c| c != '-') {
                        end = h + 1;
                    }
                }
            }
            cur.push(chunk[..end].to_vec());
            chunks.push(chunk[end..].to_vec());
        }
        if cur.last().is_some_and(blank) {
            cur.pop();
        }
        if !cur.is_empty() {
            lines.push(prefix.to_string() + &cur.concat().into_iter().collect::<String>());
        }
    }
    lines
}
