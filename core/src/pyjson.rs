//! JSON exactly as Python's json module writes it, and a strict reader.
//!
//! `dumps` matches `json.dumps(value, ensure_ascii=False)` (separators ", " and
//! ": ") and, with `compact`, `separators=(",", ":")`. Floats follow `repr`:
//! the shortest round-trip digits, fixed notation for exponents -4..16 with at
//! least one decimal, else `1.5e+16`. Keys keep their order.
//!
//! `loads` refuses what serde_json would read differently from Python: an
//! integer outside i64/u64 (serde would turn it into a float), NaN and
//! Infinity (Python accepts them), and lone surrogates.
use serde_json::{Map, Value};
use std::fmt::Write;

/// Python's repr of a finite float.
pub fn float_repr(x: f64) -> Option<String> {
    if !x.is_finite() {
        return None;
    }
    if x == 0.0 {
        return Some(if x.is_sign_negative() { "-0.0" } else { "0.0" }.into());
    }
    // Rust's {:e} gives the shortest digit count that round-trips; Python then
    // picks the correctly rounded value with that many digits (ties to even),
    // which Rust's exact {:.Ne} formatting gives.
    let shortest = format!("{:e}", x.abs());
    let n = shortest.split_once('e')?.0.chars().filter(char::is_ascii_digit).count();
    let sci = format!("{:.*e}", n.saturating_sub(1), x.abs());
    let (mantissa, exp) = sci.split_once('e')?;
    let exp: i32 = exp.parse().ok()?;
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let sign = if x < 0.0 { "-" } else { "" };
    let out = if (-4..16).contains(&exp) {
        let point = exp + 1; // digits before the decimal point
        if point <= 0 {
            format!("0.{}{}", "0".repeat((-point) as usize), digits)
        } else if point as usize >= digits.len() {
            format!("{}{}.0", digits, "0".repeat(point as usize - digits.len()))
        } else {
            let (a, b) = digits.split_at(point as usize);
            format!("{a}.{b}")
        }
    } else {
        let (a, b) = digits.split_at(1);
        let frac = if b.is_empty() { String::new() } else { format!(".{b}") };
        let esign = if exp < 0 { '-' } else { '+' };
        format!("{a}{frac}e{esign}{:02}", exp.abs())
    };
    Some(format!("{sign}{out}"))
}

fn string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write_value(out: &mut String, v: &Value, compact: bool) -> Option<()> {
    let (item, key) = if compact { (",", ":") } else { (", ", ": ") };
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                let _ = write!(out, "{i}");
            } else if let Some(u) = n.as_u64() {
                let _ = write!(out, "{u}");
            } else {
                out.push_str(&float_repr(n.as_f64()?)?);
            }
        }
        Value::String(s) => string(out, s),
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push_str(item);
                }
                write_value(out, x, compact)?;
            }
            out.push(']');
        }
        Value::Object(m) => {
            out.push('{');
            for (i, (k, x)) in m.iter().enumerate() {
                if i > 0 {
                    out.push_str(item);
                }
                string(out, k);
                out.push_str(key);
                write_value(out, x, compact)?;
            }
            out.push('}');
        }
    }
    Some(())
}

/// json.dumps(v, ensure_ascii=False), or with separators=(",", ":") when compact.
pub fn dumps(v: &Value, compact: bool) -> Option<String> {
    let mut out = String::new();
    write_value(&mut out, v, compact)?;
    Some(out)
}

/// json.dumps(v): the default separators, every non-ASCII character escaped.
pub fn dumps_ascii(v: &Value) -> Option<String> {
    let text = dumps(v, false)?;
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii() {
            out.push(c);
        } else {
            let mut units = [0u16; 2];
            for u in c.encode_utf16(&mut units) {
                let _ = write!(out, "\\u{:04x}", u);
            }
        }
    }
    Some(out)
}

/// format(x, "g"): six significant digits, trailing zeros dropped.
pub fn fmt_g(x: f64) -> String {
    fmt_g_prec(x, 6)
}

/// format(x, ".{p}g")
pub fn fmt_g_prec(x: f64, p: usize) -> String {
    if x.is_nan() {
        return "nan".into();
    }
    if x.is_infinite() {
        return if x > 0. { "inf" } else { "-inf" }.into();
    }
    let p = p.max(1);
    if x == 0. {
        return if x.is_sign_negative() { "-0" } else { "0" }.into();
    }
    let sci = format!("{:.*e}", p - 1, x);
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let trim = |s: String| -> String {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s
        }
    };
    if exp < -4 || exp >= p as i32 {
        let m = trim(mantissa.to_string());
        format!("{m}e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs())
    } else {
        let decimals = (p as i32 - 1 - exp).max(0) as usize;
        trim(format!("{:.*}", decimals, x))
    }
}

/// format(n, ","): an integer with thousands commas.
pub fn commas(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// format(x, ",.{p}f")
pub fn commas_f(x: f64, p: usize) -> String {
    let s = format!("{:.*}", p, x.abs());
    let (int, frac) = s.split_once('.').map_or((s.as_str(), ""), |(a, b)| (a, b));
    let mut out = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    let neg = x.is_sign_negative();
    format!("{}{out}{}{frac}", if neg { "-" } else { "" }, if frac.is_empty() { "" } else { "." })
}

/// str() of a JSON value as Python prints it (lists use repr of their items).
pub fn py_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => py_repr(other),
    }
}

/// repr() of a JSON value as Python prints the equal object.
pub fn py_repr(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(b) => if *b { "True" } else { "False" }.into(),
        Value::Number(n) => match n.as_i64() {
            Some(i) => i.to_string(),
            None => match n.as_u64() {
                Some(u) => u.to_string(),
                None => float_repr(n.as_f64().unwrap_or(0.)).unwrap_or_default(),
            },
        },
        Value::String(s) => {
            let quote = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
            let mut out = String::from(quote);
            for c in s.chars() {
                match c {
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    c if c == quote => {
                        out.push('\\');
                        out.push(c);
                    }
                    c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                        let _ = write!(out, "\\x{:02x}", c as u32);
                    }
                    c => out.push(c),
                }
            }
            out.push(quote);
            out
        }
        Value::Array(a) => format!("[{}]", a.iter().map(py_repr).collect::<Vec<_>>().join(", ")),
        Value::Object(m) => format!(
            "{{{}}}",
            m.iter().map(|(k, v)| format!("{}: {}", py_repr(&Value::String(k.clone())), py_repr(v))).collect::<Vec<_>>().join(", ")
        ),
    }
}

/// True when the text has a number serde_json would read differently from Python.
fn python_only(text: &str) -> bool {
    let b = text.as_bytes();
    let mut i = 0;
    let mut in_string = false;
    while i < b.len() {
        let c = b[i];
        if in_string {
            match c {
                b'\\' => i += 1,
                b'"' => in_string = false,
                _ => {}
            }
            i += 1;
            continue;
        }
        match c {
            b'"' => in_string = true,
            b'N' | b'I' => return true, // NaN, Infinity, -Infinity
            b'-' | b'0'..=b'9' => {
                let start = i;
                let mut float = false;
                i += 1;
                while i < b.len() && matches!(b[i], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-') {
                    float |= matches!(b[i], b'.' | b'e' | b'E');
                    i += 1;
                }
                if !float {
                    let token = &text[start..i];
                    if token.parse::<i64>().is_err() && token.parse::<u64>().is_err() {
                        return true;
                    }
                }
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    false
}

/// json.loads, or None where Python would read a value serde_json cannot hold.
pub fn loads(text: &str) -> Option<Value> {
    if python_only(text) {
        return None;
    }
    serde_json::from_str(text).ok()
}

/// A JSON object, read like loads.
pub fn loads_object(text: &str) -> Option<Map<String, Value>> {
    match loads(text)? {
        Value::Object(m) => Some(m),
        _ => None,
    }
}

#[test]
fn python_float_repr() {
    // values and repr() from CPython 3.14
    let cases = [
        (0.1, "0.1"),
        (1.0, "1.0"),
        (-2.5, "-2.5"),
        (1800000000.5, "1800000000.5"),
        (1e16, "1e+16"),
        (1.5e16, "1.5e+16"),
        (9999999999999998.0, "9999999999999998.0"),
        (0.0001, "0.0001"),
        (0.00001, "1e-05"),
        (1.25e-7, "1.25e-07"),
        (123456789.123, "123456789.123"),
        (1e300, "1e+300"),
        (2.0f64.powi(-1074), "5e-324"),
        (1.0 / 3.0, "0.3333333333333333"),
        (100.0, "100.0"),
        (-0.0, "-0.0"),
        (0.0014200210571289062, "0.0014200210571289062"),
    ];
    for (x, want) in cases {
        assert_eq!(float_repr(x).as_deref(), Some(want), "{x}");
    }
}

#[test]
fn python_formats() {
    assert_eq!(fmt_g(1.2), "1.2");
    assert_eq!(fmt_g(0.0), "0");
    assert_eq!(fmt_g(123456.0), "123456");
    assert_eq!(fmt_g(1234567.0), "1.23457e+06");
    assert_eq!(fmt_g(0.0001), "0.0001");
    assert_eq!(fmt_g(0.00001234), "1.234e-05");
    assert_eq!(fmt_g(2.5), "2.5");
    assert_eq!(commas_f(1234567.5, 0), "1,234,568");
    assert_eq!(commas_f(-0.4, 0), "-0");
    assert_eq!(py_repr(&serde_json::json!(["a'b", null, true, 1.5, {"k": [1]}])), "[\"a'b\", None, True, 1.5, {'k': [1]}]");
}

#[test]
fn python_dumps() {
    let v: Value = serde_json::from_str(r#"{"a": [1, 2.0, "é\n\u0001\"", null, true], "b": {}}"#).unwrap();
    assert_eq!(dumps(&v, false).unwrap(), "{\"a\": [1, 2.0, \"é\\n\\u0001\\\"\", null, true], \"b\": {}}");
    assert_eq!(dumps(&v, true).unwrap(), "{\"a\":[1,2.0,\"é\\n\\u0001\\\"\",null,true],\"b\":{}}");
    assert!(loads("[1180591620717411303424]").is_none());
    assert!(loads("[NaN]").is_none());
    assert!(loads("[\"NaN 1180591620717411303424\"]").is_some());
    assert!(loads("[-9223372036854775808, 18446744073709551615]").is_some());
}
