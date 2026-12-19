//! The tutorial and the ✦ marks on newly opened pages: onboard.check and
//! onboard.seen, the two onboarding calls that write the save.
//!
//! The host sends the step instructions (onboard.STEPS text), so a mod that
//! rewords them is followed; it runs the reference itself when the done checks
//! were replaced. Input Python reads another way (a negative or non-integer
//! step, a fresh list that is not a list) is an error, so the host runs the
//! reference.
use super::{need, Game, Step};
use serde_json::Value;

/// Python truthiness of a JSON value.
pub(super) fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

impl Game<'_> {
    /// The done check of tutorial step n (onboard.STEPS[n][2]) after page m.
    pub(super) fn step_done(&self, n: usize, m: &str) -> Step<bool> {
        Ok(match n {
            0 => m == "i",
            1 => {
                let tally = need(self.g.get("tally").and_then(Value::as_object), "tally")?;
                need(tally.get("chests").and_then(Value::as_i64), "tally")? > 0
            }
            2 => {
                let rows = need(self.g.get("gear").and_then(Value::as_array), "gear")?;
                let mut any = false;
                for row in rows {
                    let row = need(row.as_array(), "gear")?;
                    if row.iter().any(truthy) {
                        any = true;
                        break;
                    }
                }
                any
            }
            3 => m.is_empty(),
            4 => m == "h",
            5 => m == "skill",
            6 => m == "m",
            _ => return Err("onboard"),
        })
    }

    /// onboard.check(g, m): advance the tutorial when its step is done.
    pub(super) fn onboard_check(&mut self, m: &str, steps: &[String]) -> Step<String> {
        if steps.len() != 7 {
            return Err("onboard");
        }
        let n = match self.g.get("tutorial") {
            None => 0,
            Some(v) => need(v.as_i64(), "tutorial")?,
        };
        if n < 0 {
            return Err("tutorial"); // Python would count from the end
        }
        let Some(text) = steps.get(n as usize) else {
            return Ok(String::new());
        };
        if !self.step_done(n as usize, m)? {
            return Ok(String::new());
        }
        let next = n + 1;
        self.set("tutorial", next);
        if next as usize >= steps.len() {
            self.log("✦ Xong hướng dẫn · ? xem toàn bộ phím")?;
            return Ok("Xong hướng dẫn! Bấm ? bất cứ lúc nào để xem phím.".into());
        }
        Ok(format!("✓ Xong: {text}"))
    }

    /// onboard.seen(g, page): drop the ✦ mark of a page once opened.
    pub(super) fn onboard_seen(&mut self, page: &str) -> Step<()> {
        let Some(fresh) = self.g.get_mut("fresh") else {
            return Ok(());
        };
        let fresh = need(fresh.as_array_mut(), "fresh")?;
        if let Some(i) = fresh.iter().position(|v| v.as_str() == Some(page)) {
            fresh.remove(i);
        }
        Ok(())
    }
}

#[test]
pub(super) fn python_truthiness() {
    use serde_json::json;
    for (v, t) in [
        (json!(null), false),
        (json!(0), false),
        (json!(0.0), false),
        (json!(""), false),
        (json!([]), false),
        (json!({}), false),
        (json!(false), false),
        (json!([0]), true),
        (json!(1), true),
        (json!("x"), true),
    ] {
        assert_eq!(truthy(&v), t, "{v}");
    }
}
