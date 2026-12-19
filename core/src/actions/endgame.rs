//! Endgame activities and the state-writing pages of the activity screen:
//! endgame.act (saved sets, recycle filter, badges, difficulty, ruins and the
//! journey of journey.py, boss rush, vault, mirror, weekly boss) and the pages of
//! progress.act that write the save (pets, expedition, pinned stage, loss
//! challenge, orders, legacy tree, tower and its sweep).
//!
//! Fights go back to the host for the replay. Tables come from the host so a mod
//! that edits them is followed. Input the reference reads another way is an
//! error, so the host runs the reference.
use super::fights::Fight;
use super::{need, Game, Step};
use crate::party;
use crate::random::Random;
use serde::Deserialize;
use serde_json::{json, Map, Value};

const CAP: i64 = 100;
// arena.Unit fields
const ATK: usize = 1;
const HP: usize = 2;
const SPEED: usize = 3;
const CRIT: usize = 4;
const BONUS: usize = 5;
const GUARD: usize = 6;
const HASTE: usize = 9;
const EVADE: usize = 10;

#[derive(Deserialize)]
pub struct Tables {
    /// endgame.PAGES
    pub(super) pages: Map<String, Value>,
    /// endgame.SETS, RULES, RUIN_OFFSET, NORMAL_OFFSET, TOWER_POWER, THEME_MARK
    pub(super) sets: Vec<String>,
    pub(super) rules: Vec<(String, String, String)>,
    pub(super) ruin_offset: i64,
    pub(super) normal_offset: i64,
    pub(super) tower_power: f64,
    pub(super) theme_mark: Map<String, Value>,
    /// endgame.SEASON
    pub(super) season: i64,
    /// journey.NODES, journey.EVENTS: (name, bonus, key, multiplier)
    pub(super) nodes: Vec<String>,
    pub(super) events: Vec<(String, String, String, Value)>,
    /// progress.ROUTES: (name, minutes, chest tier, dust)
    pub(super) routes: Vec<(String, i64, i64, i64)>,
    /// tactics.ROWS, RULES and the branch names of BRANCHES
    pub(super) rows: Vec<String>,
    pub(super) orders: Vec<String>,
    pub(super) branches: Vec<String>,
    /// onboard.OPEN_AT["pets"]
    pub(super) pets_open: i64,
    /// arena.TRAITS, engine.MONSTER, engine.BOSS_TITLE
    pub(super) traits: Vec<String>,
    pub(super) monsters: Vec<String>,
    pub(super) boss_titles: Vec<String>,
    /// engine.CHEST, engine.PETS, engine.EVOLVED, engine.PET_WHEEL
    pub(super) chest: Vec<String>,
    pub(super) pets: Vec<String>,
    pub(super) evolved: Vec<String>,
    pub(super) pet_wheel: Vec<i64>,
    /// ascend.SEALS, ascend.MARKS
    pub(super) seals: Vec<String>,
    pub(super) marks: Vec<String>,
}

pub(super) fn int(v: Option<&Value>) -> Step<i64> {
    need(v.and_then(Value::as_i64), "number")
}
pub(super) fn num(v: Option<&Value>) -> Step<f64> {
    need(v.and_then(Value::as_f64), "number")
}
pub(super) fn add(a: i64, b: i64) -> Step<i64> {
    need(a.checked_add(b), "overflow")
}
/// Python's round() of a float to an int.
pub(super) fn round(x: f64) -> Step<i64> {
    let r = x.round_ties_even();
    if !r.is_finite() || r.abs() >= 9.0e15 {
        return Err("overflow");
    }
    Ok(r as i64)
}
/// u._replace(field=round(u.field * m)), keeping the unit a list
pub(super) fn scale_int(u: &mut Value, k: usize, m: f64) -> Step<()> {
    let v = num(u.get(k))?;
    u[k] = json!(round(v * m)?);
    Ok(())
}
/// u._replace(field=u.field * m): a float, as in Python
pub(super) fn scale_float(u: &mut Value, k: usize, m: f64) -> Step<()> {
    let v = num(u.get(k))?;
    u[k] = json!(v * m);
    Ok(())
}
pub(super) fn is_blank(u: &Value) -> bool {
    u.get(HP).and_then(Value::as_f64) == Some(0.) && u.get(ATK).and_then(Value::as_f64) == Some(0.)
}
pub(super) fn truthy_num(u: &Value, k: usize) -> bool {
    u.get(k).and_then(Value::as_f64).is_some_and(|v| v != 0.)
}

/// (ISO year, ISO week) of a date given as an ordinal
pub(super) fn iso_week(day: &str) -> Step<(i64, i64)> {
    let o = super::fights::ordinal(day)?;
    let wd = (o + 6).rem_euclid(7);
    let thursday = o - wd + 3;
    let y: i64 = need(day.get(..4).and_then(|y| y.parse().ok()), "day")?;
    let jan1 = |y: i64| super::fights::ordinal(&format!("{y:04}-01-01"));
    let year = if y < 9999 && thursday >= jan1(y + 1)? {
        y + 1
    } else if y > 1 && thursday < jan1(y)? {
        y - 1
    } else {
        y
    };
    Ok((year, (thursday - jan1(year)?) / 7 + 1))
}

impl<'a> Game<'a> {
    pub(super) fn eg(&self) -> Step<&'a Tables> {
        need(self.endgame, "tables")
    }
}

impl Game<'_> {
    pub(super) fn page(&self, m: &str) -> Step<String> {
        Ok(need(self.eg()?.pages.get(m).and_then(Value::as_str), "page")?.to_string())
    }
    /// engine.boss_name
    pub(super) fn boss_name(&self, s: i64) -> Step<String> {
        let eg = self.eg()?;
        let base = need(eg.monsters.get(((s - 1).div_euclid(10)).rem_euclid(10) as usize), "monsters")?;
        let k = (s - 1).rem_euclid(10) as usize;
        Ok(if k == 9 {
            format!("Chúa Tể {base}")
        } else {
            format!("{base} {}", need(eg.boss_titles.get(k), "titles")?)
        })
    }
    /// engine.chest
    pub(super) fn add_chest(&mut self, s: i64, t: i64, n: i64, boss: bool) -> Step<()> {
        let key = format!("{s}:{t}{}", if boss { ":1" } else { "" });
        let chests = need(self.g.get_mut("chests").and_then(Value::as_object_mut), "chests")?;
        let old = match chests.get(&key) {
            None => 0,
            v => int(v)?,
        };
        chests.insert(key, json!(add(old, n)?));
        Ok(())
    }
    /// ascend.add_seal
    pub(super) fn add_seal(&mut self, tier: i64, star: i64, n: i64) -> Step<String> {
        let key = format!("{tier}:{star}");
        let seals = need(self.g.get_mut("seals").and_then(Value::as_object_mut), "seals")?;
        let old = match seals.get(&key) {
            None => 0,
            v => int(v)?,
        };
        seals.insert(key, json!(add(old, n)?));
        let name = need(usize::try_from(tier).ok().and_then(|t| self.eg().ok()?.seals.get(t)), "seals")?;
        Ok(format!("+{n} Huy hiệu {name} ★{star}"))
    }
    /// ascend.add_omni
    pub(super) fn add_omni(&mut self, n: i64) -> Step<String> {
        self.bump_at_key("omni", n)?;
        Ok(format!("+{n} mảnh vạn năng"))
    }
    /// ascend.add_gems
    pub(super) fn add_gems(&mut self, star: i64, n: i64) -> Step<String> {
        let gems = need(self.g.get_mut("soul_gems").and_then(Value::as_object_mut), "soul_gems")?;
        let old = match gems.get(&star.to_string()) {
            None => 0,
            v => int(v)?,
        };
        gems.insert(star.to_string(), json!(add(old, n)?));
        Ok(format!("+{n} Hồn Tinh ★{star}"))
    }
    /// ascend.add_mark
    pub(super) fn add_mark(&mut self, k: usize, n: i64) -> Step<String> {
        let name = need(self.eg()?.marks.get(k), "marks")?.clone();
        self.bump_at("marks", k, n)?;
        Ok(format!("+{n} Tinh chất {name}"))
    }
    /// ascend.region, ascend.star_now
    pub(super) fn region(s: i64) -> i64 {
        ((s.max(1) - 1) / 30).min(3)
    }
    pub(super) fn star_now(&self) -> Step<i64> {
        Ok(add(self.int("difficulty")?, 1)?.min(5))
    }
    /// engine.reset
    pub(super) fn reset_stage(&mut self) -> Step<()> {
        self.g.shift_remove("next_stage");
        let stage = self.best_stage()?;
        for (k, v) in [
            ("snapshot", Value::Null),
            ("elapsed", json!(0.0)),
            ("waves", json!(0)),
            ("boss", json!(false)),
            ("stage", json!(stage)),
        ] {
            self.g.insert(k.into(), v);
        }
        Ok(())
    }

    // ------------------------------------------------------------ progress.act

    /// The progress.act pages that write the save. None: a page this does not
    /// handle (an error, so Python runs it).
    pub(super) fn play(&mut self, m: &str, j: i64, h: i64, today: &str, monday: &str, day: &str) -> Step<String> {
        match m {
            "pets" => self.pets(j),
            "trip" => self.trip(j, h, today, monday),
            "stage" => self.pin_stage(j),
            "loss" => self.loss(j),
            "orders" | "legacy" => {
                let msg = if m == "orders" { self.order(h, j)? } else { self.invest(j)? };
                self.changed()?;
                Ok(msg)
            }
            "tower" if j == 4 => self.sweep(today, monday),
            "tower" => self.tower(j, today, monday),
            "tower_season" => self.tower_season(day),
            _ => Err("page"),
        }
    }

    pub(super) fn pets(&mut self, j: i64) -> Step<String> {
        let k = need(usize::try_from(j).ok(), "args")?;
        let eg = self.eg()?;
        let n = int(need(self.g.get("pets").and_then(Value::as_array), "pets")?.get(k))?;
        let name = |n: i64| -> Step<String> {
            Ok(need(if n >= 10 { eg.evolved.get(k) } else { eg.pets.get(k) }, "pets")?.clone())
        };
        if n == 0 && eg.pet_wheel.contains(&j) {
            return Ok(format!("{} chỉ có ở Vòng quay sự kiện", need(eg.pets.get(k), "pets")?));
        }
        let pet = self.int("pet")?;
        let open = self.int("record")? >= eg.pets_open;
        if !open && (n == 0 || pet == j) {
            return Ok("Qua ải 10 để nhận và nâng thú".into());
        }
        let mut n = n;
        if n == 0 || pet == j {
            if n >= 10 {
                return Ok(format!("{} đã tiến hóa tối đa", name(n)?));
            }
            let cost = need((n + 1).checked_mul(4), "overflow")?;
            if self.int("dust")? < cost {
                return Ok("Chưa đủ bụi".into());
            }
            self.bump_at_key("dust", -cost)?;
            n = self.bump_at("pets", k, 1)?;
        }
        let label = name(n)?;
        self.set("pet", j);
        self.changed()?;
        Ok(format!("{label} Lv{n} · đồng hành từ trận sau"))
    }

    pub(super) fn trip(&mut self, j: i64, h: i64, today: &str, monday: &str) -> Step<String> {
        match self.g.get("mission") {
            Some(Value::Array(m)) if !m.is_empty() => {
                let (who, seconds, route, s) = match m.as_slice() {
                    [a, b, c, d] => (int(Some(a))?, num(Some(b))?, int(Some(c))?, int(Some(d))?),
                    _ => return Err("mission"),
                };
                if seconds > 0. {
                    return Ok("Đang viễn chinh".into());
                }
                let r = need(usize::try_from(route).ok().filter(|&r| r < 3), "mission")?;
                let (_, _, tier, dust) = need(self.eg()?.routes.get(r), "routes")?.clone();
                self.bump_at_key("dust", dust)?;
                self.add_chest(s, tier, 1, false)?;
                crate::advance::record_task(&mut crate::advance::Save(&mut self.g), "trips", 1, today, monday)?;
                self.set("mission", Value::Null);
                let shards = [1, 3, 8][r];
                let w = need(usize::try_from(who).ok().filter(|&w| w < self.data.names.len()), "hero")?;
                self.add_shards(w, shards)?;
                let chest = need(self.eg()?.chest.get(tier as usize), "chest")?;
                Ok(format!("+{dust} bụi, 1 rương {chest} và {shards} mảnh {}", self.data.names[w]))
            }
            None => Err("mission"),
            Some(m) if party::truthy(Some(m)) => Err("mission"),
            Some(_) => {
                if self.ints("team")?.contains(&h) {
                    return Ok("Chọn tướng dự bị bằng ← →".into());
                }
                let r = need(usize::try_from(j).ok(), "args")?;
                let minutes = need(self.eg()?.routes.get(r), "routes")?.1;
                let name = need(usize::try_from(h).ok().and_then(|h| self.data.names.get(h)), "hero")?.clone();
                let s = self.effective(self.int("frontier")?)?;
                self.set("mission", json!([h, need(minutes.checked_mul(60), "overflow")?, j, s]));
                Ok(format!("Đã cử {name}"))
            }
        }
    }

    pub(super) fn pin_stage(&mut self, j: i64) -> Step<String> {
        let top = self.int("frontier")?;
        if j == 0 {
            self.set("pin", Value::Null);
        } else {
            if !(1..=top).contains(&j) {
                return Err("args");
            }
            self.set("pin", top - (j - 1));
        }
        if !self.truthy("boss") {
            self.reset_stage()?;
        }
        Ok(if j == 0 { "Farm tự động".into() } else { format!("Farm ải {} • tự lùi nếu thua", self.int("pin")?) })
    }

    /// engine.challenge(g, s)
    pub(super) fn challenge(&mut self, s: i64) -> Step<String> {
        if self.truthy("boss") {
            return Ok("Đang đấu boss".into());
        }
        if !(1..=CAP).contains(&s) {
            return Err("stage");
        }
        if self.keys(s)? == 0 {
            let name = self.boss_name(s)?;
            return Ok(format!("Cần ⚷ chìa ải {s} ({name}) • rơi 0,1% mỗi quái thường ở ải {s}"));
        }
        self.g.shift_remove("next_stage");
        for (k, v) in [
            ("snapshot", Value::Null),
            ("stage", json!(s)),
            ("boss", json!(true)),
            ("elapsed", json!(0.0)),
            ("waves", json!(0)),
        ] {
            self.g.insert(k.into(), v);
        }
        let frontier = self.int("frontier")?;
        if s == frontier {
            self.set("gate", false);
        }
        let traits = &self.eg()?.traits;
        let t = need(traits.get((s - 1).rem_euclid(10) as usize), "traits")?;
        let t = t.split(':').next().unwrap_or("").to_string();
        let name = self.boss_name(s)?;
        Ok(if s == frontier { format!("Đấu {name} • {t}") } else { format!("Đánh lại {name} bằng chìa ải {s} • {t}") })
    }

    pub(super) fn loss(&mut self, j: i64) -> Step<String> {
        match self.g.get("loss") {
            None | Some(Value::Null) => Ok(String::new()),
            Some(Value::Object(r)) if !r.is_empty() => {
                let heroes = need(r.get("heroes").and_then(Value::as_array), "loss")?.len() as i64;
                if j == heroes {
                    let s = int(r.get("stage"))?;
                    self.challenge(s)
                } else {
                    Ok(String::new())
                }
            }
            Some(Value::Object(_)) => Ok(String::new()),
            Some(_) => Err("loss"),
        }
    }

    /// tactics.change
    pub(super) fn order(&mut self, h: i64, j: i64) -> Step<String> {
        let hu = need(usize::try_from(h).ok().filter(|&h| h < self.data.names.len()), "hero")?;
        let key = if j != 0 {
            let acts = need(self.kit(hu)?.get("act").and_then(Value::as_array), "kit")?;
            let at = need(usize::try_from(j - 1).ok(), "args")?;
            need(acts.get(at).and_then(Value::as_str), "args")?.to_string()
        } else {
            "row".into()
        };
        let eg = self.eg()?;
        let labels = if j != 0 { eg.orders.clone() } else { eg.rows.clone() };
        let orders = need(self.g.get_mut("orders").and_then(Value::as_object_mut), "orders")?;
        let order = orders.entry(h.to_string()).or_insert_with(|| json!({}));
        let order = need(order.as_object_mut(), "orders")?;
        let old = match order.get(&key) {
            None => 0,
            v => int(v)?,
        };
        let v = add(old, 1)?.rem_euclid(labels.len() as i64);
        order.insert(key, json!(v));
        Ok(labels[v as usize].clone())
    }

    /// tactics.invest
    pub(super) fn invest(&mut self, j: i64) -> Step<String> {
        let ranks = self.ints("legacy")?;
        let at = need(usize::try_from(j).ok(), "args")?;
        if at == ranks.len() {
            self.set("legacy", vec![0; ranks.len()]);
            return Ok("Đã hoàn điểm".into());
        }
        let r = *need(ranks.get(at), "args")?;
        if r >= 4 {
            return Ok("Nhánh đã tối đa".into());
        }
        if ranks.iter().sum::<i64>() >= self.int("souls")? {
            return Ok("Hết điểm · Chuyển sinh hoặc hoàn điểm".into());
        }
        self.bump_at("legacy", at, 1)?;
        let name = need(self.eg()?.branches.get(at), "branches")?;
        Ok(format!("{name} · bậc {}", r + 1))
    }

    /// endgame.tower_rule(floor)[1]
    pub(super) fn tower_rule(&self, floor: i64) -> Step<String> {
        if floor <= 10 {
            return Ok(String::new());
        }
        let rules = &self.eg()?.rules;
        let chapter = ((floor - 1).div_euclid(10) - 1).rem_euclid(rules.len() as i64);
        Ok(rules[chapter as usize].1.clone())
    }
    pub(super) fn tower_stage(&self, floor: i64) -> Step<i64> {
        Ok(round(floor as f64 * self.eg()?.tower_power)?.max(1))
    }

    /// endgame.tower_reward
    pub(super) fn tower_reward(&mut self, floor: i64, today: &str, monday: &str) -> Step<Vec<String>> {
        crate::advance::record_task(&mut crate::advance::Save(&mut self.g), "tower", 1, today, monday)?;
        self.bump_at_key("dust", 3)?;
        let mut parts = vec!["+3 bụi".to_string()];
        if floor % 5 == 0 {
            self.add_chest(floor.min(100), 3, 1, true)?;
            parts.push("+1 rương Cổ".into());
            let rule = self.tower_rule(floor)?;
            let k = match self.eg()?.theme_mark.get(&rule) {
                None => 0,
                v => int(v)?,
            };
            parts.push(self.add_mark(need(usize::try_from(k).ok(), "marks")?, 1)?);
        }
        if floor % 10 == 0 {
            parts.push(self.add_omni(5)?);
        }
        if floor % 25 == 0 {
            let tier = Self::region(self.int("record")?);
            let star = self.star_now()?;
            parts.push(self.add_seal(tier, star, 1)?);
        }
        Ok(parts)
    }

    pub(super) fn sweep(&mut self, today: &str, monday: &str) -> Step<String> {
        let top = self.effective(self.int("record")?.max(1))?;
        let top = (0.7 * top as f64 / self.eg()?.tower_power).trunc();
        if top.abs() >= 9.0e15 {
            return Err("overflow");
        }
        let top = top as i64;
        let tower = self.int("tower")?;
        if top <= tower {
            return Ok("Chưa có tầng để quét".into());
        }
        let start = tower + 1;
        for floor in start..=top {
            self.tower_reward(floor, today, monday)?;
        }
        self.set("tower", top);
        Ok(format!("Quét tầng {start}–{top} · nhận thưởng từng tầng"))
    }

    pub(super) fn tower(&mut self, j: i64, today: &str, monday: &str) -> Step<String> {
        let practice = j == 3;
        let tower = self.int("tower")?;
        if practice && tower == 0 {
            return Ok("Chưa qua tầng nào".into());
        }
        let s = if practice { tower } else { add(tower, 1)? };
        let variant = add(need(s.checked_mul(31), "overflow")?, self.int("seed")?)?.rem_euclid(3);
        let mut team = party::team(&self.g, self.data, 3)?;
        for u in team.iter_mut() {
            match variant {
                0 => scale_int(u, ATK, 1.2)?,
                1 => scale_float(u, SPEED, 0.85)?,
                _ => {
                    u[HASTE] = match &u[HASTE] {
                        Value::Number(n) if n.is_i64() => json!(add(int(Some(&u[HASTE]))?, -20)?),
                        v => json!(num(Some(v))? - 20.),
                    }
                }
            }
        }
        if j == 1 || j == 2 {
            let (hp, atk) = if j == 1 { (1.25, 0.9) } else { (0.8, 1.2) };
            for u in team.iter_mut() {
                if !is_blank(u) {
                    u[HP] = json!(round(num(u.get(HP))? * hp)?.max(1));
                    u[ATK] = json!(round(num(u.get(ATK))? * atk)?.max(1));
                }
            }
        }
        let f = Fight {
            stage: self.tower_stage(s)?,
            boss: true,
            variant,
            floor: s,
            rule: self.tower_rule(s)?,
            shown: Some(s),
            ..Fight::default()
        };
        let a = self.fight(&team, &f)?;
        let title = format!("{} · Tầng {s}", if practice { "Tập" } else { "Tháp" });
        self.keep(title, &f, &a, &team, None);
        if practice {
            return Ok("Đấu tập · không thưởng".into());
        }
        if a["win"] != json!(true) {
            let mobs = need(a["frames"].as_array().and_then(|f| f.last()).and_then(|f| f.get(2)).and_then(Value::as_array), "battle")?;
            let left: i64 = mobs.iter().map(|v| v.as_i64().unwrap_or(0)).sum();
            return Ok(format!("Thua • {} • boss còn {left} HP", need(a["reason"].as_str(), "battle")?));
        }
        self.set("tower", s);
        let parts = self.tower_reward(s, today, monday)?;
        Ok(format!("Qua tầng {s} · {}", parts.join(" · ")))
    }

    /// endgame.tower_season(g, today)
    pub(super) fn tower_season(&mut self, day: &str) -> Step<String> {
        let start = match self.g.get("tower_season") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) if s.is_empty() => None,
            Some(Value::String(s)) => Some(s.clone()),
            Some(_) => return Err("season"),
        };
        let Some(start) = start else {
            self.set("tower_season", day);
            return Ok(String::new());
        };
        let days = super::fights::ordinal(day)? - super::fights::ordinal(&start)?;
        let season = self.eg()?.season;
        if days < season {
            return Ok(String::new());
        }
        let best = self.int("tower")?;
        self.bump_at_key("dust", need(best.checked_mul(10), "overflow")?)?;
        self.add_omni(best.div_euclid(5))?;
        self.set("tower", 0);
        let o = super::fights::ordinal(day)? - days.rem_euclid(season);
        self.set("tower_season", iso_of(o)?);
        let msg = format!(
            "Mùa Tháp mới · mùa trước tầng {best}: +{} bụi, +{} mảnh vạn năng",
            10 * best,
            best.div_euclid(5)
        );
        self.log(&msg)?;
        Ok(msg)
    }

    // ------------------------------------------------------------ endgame.act

    /// endgame.period(m): (flag, key)
    pub(super) fn period(m: &str, day: &str) -> Step<(String, String)> {
        if m == "world" {
            let (y, w) = iso_week(day)?;
            return Ok(("weekly".into(), format!("({y}, {w})")));
        }
        Ok((m.into(), day.into()))
    }
    pub(super) fn claimed(&self, m: &str, day: &str) -> Step<bool> {
        let (flag, key) = Self::period(m, day)?;
        Ok(matches!(m, "world" | "vault" | "mirror") && self.g.get(&flag).and_then(Value::as_str) == Some(key.as_str()))
    }

    /// endgame.badges
    pub(super) fn badges(&self) -> Step<Vec<String>> {
        let book = need(self.g.get("book").and_then(Value::as_array), "book")?.len();
        let candidates = [
            (self.int("kills")? >= 100, "Thợ săn"),
            (self.int("record")? >= 10, "Kẻ phá cổng"),
            (self.int("tower")? >= 25, "Người giữ tháp"),
            (self.int("cycles")? > 0, "Bất diệt"),
            (book >= 24, "Nhà sưu tầm"),
            (self.int("rush")? >= 5, "Diệt thần"),
            (self.int("unlocked")? >= 4, "Chúa vực sâu"),
        ];
        let mut names: Vec<String> = candidates.iter().filter(|c| c.0).map(|c| c.1.to_string()).collect();
        if let Some(titles) = self.g.get("titles") {
            for t in need(titles.as_array(), "titles")? {
                let t = need(t.as_str(), "titles")?;
                if !names.iter().any(|n| n == t) {
                    names.push(t.into());
                }
            }
        }
        Ok(names)
    }

    pub(super) fn endgame(&mut self, m: &str, j: i64, day: &str) -> Step<String> {
        match m {
            "sets" => return self.sets(j),
            "filter" => {
                if j == 6 {
                    let on = self.truthy("recycle");
                    self.set("recycle", !on);
                } else {
                    self.set("filter", j);
                }
                return Ok("Đã cập nhật bộ lọc".into());
            }
            "badges" => {
                let badges = self.badges()?;
                if badges.is_empty() {
                    return Ok(String::new());
                }
                let t = need(usize::try_from(j).ok().and_then(|j| badges.get(j)), "args")?.clone();
                self.set("title", t.as_str());
                return Ok(t);
            }
            "report" | "codex" => return Ok(String::new()),
            "difficulty" => return self.difficulty(j),
            "ruins" | "rush" | "vault" | "mirror" | "world" => {}
            _ => return Err("page"),
        }
        let (flag, key) = Self::period(m, day)?;
        if self.claimed(m, day)? {
            return Ok("Đã nhận kỳ này".into());
        }
        let team = party::team(&self.g, self.data, 1)?;
        let s = self.int("record")?.max(1);
        let rule = if m == "world" {
            let rules = &self.eg()?.rules;
            let week = (super::fights::ordinal(day)? - 1).div_euclid(7).rem_euclid(rules.len() as i64);
            rules[week as usize].1.clone()
        } else {
            String::new()
        };
        let mut fight = |game: &mut Self, team: &[Value], stage: i64, boss: bool, variant: i64, name: String| -> Step<bool> {
            let f = Fight { stage, boss, variant, rule: rule.clone(), ..Fight::default() };
            let a = game.fight(team, &f)?;
            game.keep(name, &f, &a, team, None);
            Ok(a["win"] == json!(true))
        };
        let variant: i64 = key.chars().map(|c| c as i64).sum();
        let msg = match m {
            "ruins" => return self.ruins(j, team, &mut fight),
            "rush" => {
                let mut n = 0;
                let first = (s - 4).max(1);
                for stage in first..first + 5 {
                    if !fight(self, &team, stage, true, 0, format!("Boss Rush · {}/5", n + 1))? {
                        break;
                    }
                    n += 1;
                }
                let best = self.int("rush")?;
                self.set("rush", n.max(best));
                if n == 5 {
                    self.add_chest(s, 3, 1, true)?;
                }
                return Ok(format!("Boss Rush {n}/5{}", if n == 5 { " • +1 rương Cổ" } else { "" }));
            }
            "vault" => {
                if !(0..3).contains(&j) {
                    return Ok("Chọn gói rương".into());
                }
                let (stage, tier, count) = [(s, 2, 5), (s + 4, 3, 2), (s + 9, 4, 1)][j as usize];
                if !fight(self, &team, stage, j > 0, variant, self.page(m)?)? {
                    return Ok("Chưa thắng".into());
                }
                self.add_chest(stage, tier, count, false)?;
                let chest = need(self.eg()?.chest.get(tier as usize), "chest")?;
                format!("+{count} rương {chest} · I mở kho")
            }
            "mirror" => {
                let seed = format!("{key}{}", self.int("count")?);
                if !self.mirror(&team, &seed)? {
                    return Ok("Thua trong đấu gương".into());
                }
                self.bump_at_key("dust", 40)?;
                "+40 bụi".into()
            }
            _ => {
                if !fight(self, &team, s + 2, true, variant, self.page(m)?)? {
                    return Ok("Chưa thắng".into());
                }
                self.add_chest(s, 4, 2, true)?;
                let mut msg = format!("+2 rương Thiên · {}", self.add_omni(15)?);
                let unlocked = self.int("unlocked")?;
                if unlocked != 0 {
                    msg += &format!(" · {}", self.add_gems(unlocked.min(4), 3)?);
                }
                msg
            }
        };
        self.set(&flag, key);
        Ok(msg)
    }

    pub(super) fn difficulty(&mut self, j: i64) -> Step<String> {
        if j > self.int("unlocked")? {
            return Ok("Hoàn thành chế độ trước".into());
        }
        let d = self.int("difficulty")?;
        if d == j {
            return Ok("Đang chơi chế độ này".into());
        }
        let name = need(usize::try_from(j).ok().and_then(|j| self.data.difficulty.get(j)), "args")?.clone();
        let (best, depth) = (self.int("best")?, self.int("depth")?);
        let records = need(self.g.get_mut("records").and_then(Value::as_object_mut), "records")?;
        records.insert(d.to_string(), json!([best, depth]));
        let (best, depth) = match records.get(&j.to_string()) {
            None => (0, 0),
            Some(Value::Array(r)) if r.len() == 2 => (int(r.first())?, int(r.get(1))?),
            Some(_) => return Err("records"),
        };
        for (k, v) in [
            ("difficulty", json!(j)),
            ("best", json!(best)),
            ("depth", json!(depth)),
            ("frontier", json!(add(best, 1)?.min(100))),
            ("gate", json!(false)),
        ] {
            self.g.insert(k.into(), v);
        }
        self.reset_stage()?;
        Ok(name)
    }

    /// engine.uid
    pub(super) fn uid(&mut self, h: usize, slot: usize) -> Step<Value> {
        let item = need(self.g["gear"][h].get_mut(slot).and_then(Value::as_array_mut), "gear")?;
        if item.len() != 8 || !item[7].is_object() {
            return Err("item"); // forge.attach would extend it; Python runs
        }
        if let Some(u) = item[7].get("uid") {
            return Ok(u.clone());
        }
        let n = match self.g.get("uids") {
            None => 1,
            v => add(int(v)?, 1)?,
        };
        self.set("uids", n);
        let item = need(self.g["gear"][h].get_mut(slot).and_then(Value::as_array_mut), "gear")?;
        need(item[7].as_object_mut(), "item")?.insert("uid".into(), json!(n));
        Ok(json!(n))
    }

    pub(super) fn sets(&mut self, j: i64) -> Step<String> {
        if j == 8 {
            let on = self.truthy("auto_sets");
            self.set("auto_sets", !on);
        } else if j >= 4 {
            let at = need(usize::try_from(j - 4).ok().filter(|&k| k < 4), "args")?;
            let mut owned = self.ints("owned")?;
            owned.sort_unstable();
            let mut ids = Map::new();
            for h in owned {
                let hu = need(usize::try_from(h).ok(), "hero")?;
                let n = need(self.g.get("gear").and_then(|g| g.get(hu)).and_then(Value::as_array), "gear")?.len();
                let mut row = vec![];
                for slot in 0..n {
                    let worn = &self.g["gear"][hu][slot];
                    row.push(if party::truthy(Some(worn)) { self.uid(hu, slot)? } else { Value::Null });
                }
                ids.insert(h.to_string(), Value::Array(row));
            }
            let mut preset = Map::new();
            for k in ["team", "kit", "pet", "orders"] {
                preset.insert(k.into(), need(self.g.get(k), "missing")?.clone());
            }
            preset.insert("gear".into(), Value::Object(ids));
            let presets = need(self.g.get_mut("presets").and_then(Value::as_array_mut), "presets")?;
            *need(presets.get_mut(at), "presets")? = Value::Object(preset);
        } else {
            let at = need(usize::try_from(j).ok(), "args")?;
            let slot = need(self.g.get("presets").and_then(Value::as_array).and_then(|p| p.get(at)), "presets")?.clone();
            if !party::truthy(Some(&slot)) {
                return Ok("Ô trống".into());
            }
            let slot = need(slot.as_object(), "presets")?.clone();
            if let Some(Value::Array(m)) = self.g.get("mission") {
                if let Some(who) = m.first() {
                    if need(slot.get("team").and_then(Value::as_array), "presets")?.contains(who) {
                        return Ok("Tướng đang đi xa".into());
                    }
                }
            }
            for (k, v) in &slot {
                if k != "gear" {
                    self.g.insert(k.clone(), v.clone());
                }
            }
            let moved = match slot.get("gear") {
                None => 0,
                Some(saved) => self.wear_ids(need(saved.as_object(), "presets")?)?,
            };
            self.set("auto_sets", false);
            self.changed()?;
            let name = need(self.eg()?.sets.get(at), "sets")?;
            return Ok(format!(
                "Đã dùng bộ {name}{}",
                if moved > 0 { format!(" • đổi {moved} món đồ") } else { String::new() }
            ));
        }
        self.changed()?;
        Ok("Đã cập nhật đội".into())
    }

    /// engine.wear_ids
    pub(super) fn wear_ids(&mut self, saved: &Map<String, Value>) -> Step<i64> {
        let mut moved = 0;
        let uid_of = |i: &Value| i.get(7).and_then(|m| m.get("uid")).cloned();
        for (key, row) in saved {
            let h: usize = need(key.parse().ok(), "presets")?;
            for (slot, want) in need(row.as_array(), "presets")?.iter().enumerate() {
                let width = need(self.g.get("gear").and_then(|g| g.get(h)).and_then(Value::as_array), "gear")?.len();
                if !party::truthy(Some(want)) || slot >= width {
                    continue;
                }
                let now = self.g["gear"][h][slot].clone();
                if party::truthy(Some(&now)) && uid_of(&now).as_ref() == Some(want) {
                    continue;
                }
                let bag = need(self.g.get("bag").and_then(Value::as_array), "bag")?;
                let Some(found) = bag.iter().position(|i| uid_of(i).as_ref() == Some(want)) else {
                    continue;
                };
                let bag = need(self.g.get_mut("bag").and_then(Value::as_array_mut), "bag")?;
                let item = bag.remove(found);
                if party::truthy(Some(&now)) {
                    bag.push(now);
                }
                self.g["gear"][h][slot] = item;
                moved += 1;
            }
        }
        Ok(moved)
    }

    #[allow(clippy::type_complexity)]
    pub(super) fn ruins(
        &mut self,
        j: i64,
        team: Vec<Value>,
        fight: &mut dyn FnMut(&mut Self, &[Value], i64, bool, i64, String) -> Step<bool>,
    ) -> Step<String> {
        let d = self.g.get("dungeon").cloned().unwrap_or(Value::Null);
        if !party::truthy(Some(&d)) {
            if j == 2 {
                return self.journey_start(team);
            }
            let hard = j == 1;
            let off = if hard { self.eg()?.ruin_offset } else { self.eg()?.normal_offset };
            let stage = add(self.int("record")?.max(1), off)?;
            let mut d = json!({"buffs": [], "stage": stage});
            if hard {
                d["hard"] = json!(true);
            }
            self.set("dungeon", d);
            return Ok("Chọn buff đầu tiên".into());
        }
        let d = need(d.as_object(), "dungeon")?;
        if d.contains_key("node") {
            return self.journey(j, fight);
        }
        let s = int(d.get("stage"))?;
        let mut buffs: Vec<i64> = need(d.get("buffs").and_then(Value::as_array), "dungeon")?
            .iter()
            .map(|v| int(Some(v)))
            .collect::<Step<_>>()?;
        let level = buffs.len() as i64 + 1;
        let choices = 3 + i64::from(level >= 2);
        if !(0..choices).contains(&j) {
            return Ok("Chọn lại hiệu ứng".into());
        }
        buffs.push(j);
        need(self.g["dungeon"]["buffs"].as_array_mut(), "dungeon")?.push(json!(j));
        let mut team = team;
        for (n, &b) in buffs.iter().enumerate() {
            for u in team.iter_mut() {
                match b {
                    1 => scale_int(u, HP, 1.35)?,
                    2 => scale_float(u, SPEED, 1.2)?,
                    _ => {
                        let scale = if b == 0 {
                            1.3
                        } else if n == 1 {
                            1.35
                        } else {
                            let mut kinds = buffs[..n].to_vec();
                            kinds.sort_unstable();
                            kinds.dedup();
                            1. + 0.14 * kinds.len() as f64
                        };
                        scale_int(u, ATK, scale)?;
                    }
                }
            }
        }
        let level = buffs.len() as i64;
        let hard = d.get("hard").is_some_and(|v| party::truthy(Some(v)));
        let boss = level == 5 || (level == 4 && hard) || (level == 2 && j == 3);
        if !fight(self, &team, s + level, boss, level, format!("Di tích · Phòng {level}/5"))? {
            self.set("dungeon", Value::Null);
            return Ok(format!("Thua phòng {level}"));
        }
        if level < 5 {
            return Ok(format!("Qua phòng {level} • chọn buff tiếp"));
        }
        self.set("dungeon", Value::Null);
        self.add_chest(s, 4, 1, true)?;
        let seal = self.add_seal(Self::region(s), self.star_now()?, 2)?;
        Ok(format!("+1 rương Thiên cấp {s} · {seal} · I mở kho"))
    }

    // ------------------------------------------------------------ journey.py

    pub(super) fn journey_start(&mut self, team: Vec<Value>) -> Step<String> {
        let runs = add(self.int("ruin_runs")?, 1)?;
        self.set("ruin_runs", runs);
        let seed = add(self.int("seed")?, runs)?;
        let n = self.eg()?.events.len();
        if seed < 0 || n == 0 {
            return Err("seed");
        }
        let event = Random::new(seed as u64).range(n);
        let hp: Vec<Value> = team.iter().map(|u| u[HP].clone()).collect();
        let stage = self.int("record")?.max(1);
        self.set("dungeon", json!({
            "node": 0, "stage": stage, "party": team, "hp": hp, "tokens": 0,
            "relics": [], "buffs": [], "event": event,
        }));
        Ok("Đội và HP được giữ suốt hành trình".into())
    }

    #[allow(clippy::type_complexity)]
    pub(super) fn journey(
        &mut self,
        j: i64,
        _fight: &mut dyn FnMut(&mut Self, &[Value], i64, bool, i64, String) -> Step<bool>,
    ) -> Step<String> {
        let d = need(self.g.get("dungeon").and_then(Value::as_object), "dungeon")?.clone();
        let n = int(d.get("node"))?;
        let team = need(d.get("party").and_then(Value::as_array), "dungeon")?.clone();
        let eg = self.eg()?;
        let widths = [1, 2, 3, 2, 3, 1];
        let width = *need(usize::try_from(n).ok().and_then(|n| widths.get(n)), "dungeon")?;
        let event = need(usize::try_from(int(d.get("event"))?).ok().and_then(|e| eg.events.get(e)), "dungeon")?.clone();
        if !(0..width).contains(&j) {
            return Ok("Hãy chọn lại".into());
        }
        let node_name = |k: i64| -> Step<String> { Ok(need(eg.nodes.get(k as usize), "nodes")?.clone()) };
        let mut tokens = int(d.get("tokens"))?;
        let hp: Vec<i64> = need(d.get("hp").and_then(Value::as_array), "dungeon")?
            .iter()
            .map(|v| int(Some(v)))
            .collect::<Step<_>>()?;
        if matches!(n, 0 | 1 | 5) {
            let boss = n == 5 || (n == 1 && j == 1);
            let s = add(int(d.get("stage"))?, n + 1)?;
            let f = Fight { stage: s, boss, variant: n, start: Some(hp), ..Fight::default() };
            let a = self.fight(&team, &f)?;
            self.keep(format!("Di tích · {}", node_name(n)?), &f, &a, &team, None);
            if a["win"] != json!(true) {
                self.set("dungeon", Value::Null);
                return Ok("Đội đã gục · Kết thúc hành trình".into());
            }
            let left = need(a["frames"].as_array().and_then(|f| f.last()).and_then(|f| f.get(1)), "battle")?.clone();
            self.g["dungeon"]["hp"] = left;
            if n == 5 {
                self.set("dungeon", Value::Null);
                self.add_chest(s, 4, 1, true)?;
                return Ok(format!("+1 rương Thiên cấp {s}"));
            }
            if n == 1 {
                self.g["dungeon"]["tokens"] = json!(if j != 0 { 3 } else { 1 });
            }
        } else if n == 4 && j < 2 {
            if j != 0 && tokens < 2 {
                return Ok("Thiếu 2 đồng · Có thể nghỉ miễn phí".into());
            }
            tokens -= 2 * j;
            self.g["dungeon"]["tokens"] = json!(tokens);
            let mut new = vec![];
            for (u, v) in team.iter().zip(hp) {
                let full = int(u.get(HP))?;
                new.push(if j != 0 {
                    full
                } else if v != 0 {
                    full.min(add(v, round(full as f64 * 0.35)?)?)
                } else {
                    0
                });
            }
            self.g["dungeon"]["hp"] = json!(new);
        } else if n == 3 && j == 1 {
            self.g["dungeon"]["tokens"] = json!(add(tokens, 2)?);
        } else if !(n == 2 && j == 2) {
            let (name, key, m) = if n == 3 {
                (event.0.clone(), event.2.clone(), event.3.clone())
            } else {
                let price = [1, 3, 0][j as usize];
                if price > tokens {
                    return Ok(format!("Cần {price} đồng trong lượt"));
                }
                self.g["dungeon"]["tokens"] = json!(tokens - price);
                let m = [1.2, 1.45, 1.25][j as usize];
                (["Bùa", "Ngọc bội", "Lửa trại"][j as usize].to_string(), "atk".to_string(), json!(m))
            };
            need(self.g["dungeon"]["relics"].as_array_mut(), "dungeon")?.push(json!(name));
            let k = match key.as_str() {
                "atk" => ATK,
                "speed" => SPEED,
                "guard" => GUARD,
                "boss" => 8,
                _ => return Err("events"),
            };
            let mut party = vec![];
            for u in team {
                let mut u = u;
                if truthy_num(&u, HP) {
                    let v = num(u.get(k))?;
                    let mv = num(Some(&m))?;
                    u[k] = if key == "guard" {
                        // min(75, value + m) keeps the types Python adds
                        match (&u[k], &m) {
                            (Value::Number(a), Value::Number(b)) if a.is_i64() && b.is_i64() => {
                                json!(75.min(add(int(Some(&u[k]))?, int(Some(&m))?)?))
                            }
                            _ => {
                                let s = v + mv;
                                if 75. <= s { json!(75) } else { json!(s) }
                            }
                        }
                    } else if key == "speed" {
                        json!(v * mv)
                    } else {
                        json!(round(v * mv)?)
                    };
                }
                party.push(u);
            }
            self.g["dungeon"]["party"] = Value::Array(party);
        }
        let next = add(n, 1)?;
        self.g["dungeon"]["node"] = json!(next);
        Ok(format!("Tiếp theo · {}", node_name(next)?))
    }

    // ------------------------------------------------------------ endgame.mirror

    /// endgame.mirror: the symmetric arena, kept for the replay as its own log.
    pub(super) fn mirror(&mut self, team: &[Value], seed: &str) -> Step<bool> {
        if team.len() != 3 {
            return Err("team");
        }
        let mut rng = Random::text(seed);
        let field = |u: &Value, k: usize| num(u.get(k));
        let start: Vec<i64> = team.iter().map(|u| int(u.get(HP))).collect::<Step<_>>()?;
        if start.iter().any(|v| v.abs() > 100_000_000_000_000) {
            return Err("range");
        }
        let mut hp = [start.clone(), start.clone()];
        let mut clocks = [[0i64; 3]; 2];
        let mut frames = vec![json!([0, hp[0], hp[1], [], -1, [], "", 1])];
        let total: i64 = start.iter().sum();
        let finish = |game: &mut Self, frames: Vec<Value>, win: bool, duration: Value, reason: &str| {
            game.fought.push(json!({
                "title": "Đấu gương", "stage": 1, "boss": false, "team": team, "rule": "",
                "mirror": {"hp": total, "enemy": total, "frames": frames, "win": win,
                           "duration": duration, "reason": reason},
            }));
            win
        };
        for t in 0..600i64 {
            let mut sides = [0usize, 1];
            sides.swap(1, rng.range(2));
            for side in sides {
                for (j, u) in team.iter().enumerate() {
                    if hp[side][j] <= 0 || clocks[side][j] > t {
                        continue;
                    }
                    let speed = field(u, SPEED)?;
                    if speed == 0. {
                        return Err("speed");
                    }
                    clocks[side][j] = t + round(10. / speed)?.max(3);
                    let enemy = &mut hp[1 - side];
                    let k = need(enemy.iter().position(|&v| v > 0), "mirror")?;
                    let mut damage = 0;
                    if (rng.range(100) as f64) >= field(&team[k], EVADE)? {
                        let crit = (rng.range(100) as f64) < field(u, CRIT)?;
                        let atk = field(u, ATK)?;
                        let amt = if crit { atk * (1.5 + field(u, BONUS)? / 100.) } else { atk };
                        damage = enemy[k].min(round(amt * (1. - field(&team[k], GUARD)? / 100.))?.max(1));
                        enemy[k] -= damage;
                    }
                    let at = t as f64 / 10.;
                    let target = k + (1 - side) * 3;
                    frames.push(json!([at, hp[0], hp[1], [], side * 3 + j, [[target, -damage, ""]], "", 1]));
                    if !hp[1 - side].iter().any(|&v| v > 0) {
                        let reason = if side == 0 { "" } else { "Hết HP" };
                        return Ok(finish(self, frames, side == 0, json!(at + 0.6), reason));
                    }
                }
            }
        }
        Ok(finish(self, frames, false, json!(60), "Hết giờ"))
    }
}

/// date.fromordinal(o).isoformat()
pub(super) fn iso_of(o: i64) -> Step<String> {
    // civil_from_days, with 0001-01-01 as ordinal 1
    let z = o - 719163 + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    if !(1..=9999).contains(&y) {
        return Err("day");
    }
    Ok(format!("{y:04}-{m:02}-{d:02}"))
}

#[test]
pub(super) fn python_calendar() {
    // str(date.isocalendar()[:2]) and date.fromordinal
    assert_eq!(iso_week("2026-12-19").unwrap(), (2026, 51));
    assert_eq!(iso_week("2027-01-01").unwrap(), (2026, 53));
    assert_eq!(iso_week("2024-12-30").unwrap(), (2025, 1));
    assert_eq!(iso_of(739969).unwrap(), "2026-12-19");
    assert_eq!(iso_of(1).unwrap(), "0001-01-01");
    for day in ["2000-02-29", "2026-03-01", "1999-12-31"] {
        assert_eq!(iso_of(super::fights::ordinal(day).unwrap()).unwrap(), day);
    }
}
