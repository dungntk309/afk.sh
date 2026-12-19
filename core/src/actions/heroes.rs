//! Hero actions: skills (kits.learn, place, choose, reset), forms.pin and
//! breakthroughs (ascend.advance, toggle_omni, trade_dust).
//!
//! Every message is the Python text. Any value the reference would read in a
//! way this file does not follow (a float where Python keeps an int, a short
//! list Python would extend, a negative index) is an error, so the host runs
//! the reference instead.
use super::{commas, need, party, Game, Step};
use crate::progress::{afk_xp_limit, major_count, milestone, Milestone};
use serde_json::{json, Map, Value};

const A_MAX: i64 = 20;
const P_MAX: i64 = 10;
const TIERS: [i64; 4] = [5, 10, 15, 20];
const A_UNLOCK: [i64; 6] = [1, 1, 20, 50, 100, 150];
const P_UNLOCK: [i64; 8] = [1, 1, 1, 20, 40, 70, 120, 180];
const RESET: i64 = 60;
const REMOD: i64 = 1;
const LEVELS: [i64; 5] = [0, 50, 100, 150, 200];
const REBIRTHS: i64 = 4;
const SEALS: [&str; 4] = ["Đồng", "Bạc", "Vàng", "Bạch kim"];
const MARKS: [&str; 4] = ["Thánh", "Lửa", "Băng", "Sét"];
const OMNI_DAILY: i64 = 5;
const OMNI_DUST: i64 = 100;

pub(super) fn int(v: &Value) -> Step<i64> {
    need(v.as_i64(), "number")
}
pub(super) fn int_or_zero(v: Option<&Value>) -> Step<i64> {
    v.map_or(Ok(0), int)
}
pub(super) fn add(a: i64, b: i64) -> Step<i64> {
    need(a.checked_add(b), "overflow")
}
pub(super) fn sub(a: i64, b: i64) -> Step<i64> {
    need(a.checked_sub(b), "overflow")
}

/// "a3" → (true, 3). Python's int() takes more spellings; those go to Python.
pub(super) fn parse_skill(sid: &str) -> Step<(bool, usize)> {
    let active = match sid.as_bytes().first() {
        Some(b'a') => true,
        Some(b'p') => false,
        _ => return Err("skill"),
    };
    let rest = &sid[1..];
    if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return Err("skill");
    }
    Ok((active, need(rest.parse().ok(), "skill")?))
}

pub(super) struct Skill {
    pub(super) active: bool,
    pub(super) data: &'static Value,
    pub(super) unlock: i64,
    pub(super) name: String,
}

impl Game<'_> {
    pub(super) fn hero_at(&self, k: &str, h: usize) -> Step<i64> {
        need(self.ints(k)?.get(h).copied(), "hero")
    }
    pub(super) fn hero_set(&mut self, k: &str, h: usize, v: i64) -> Step<()> {
        self.set_at(k, h, v)
    }
    pub(super) fn hero_name(&self, h: usize) -> Step<String> {
        Ok(need(self.data.names.get(h), "hero")?.clone())
    }

    /// kits.skill, with the unlock level kits.py adds on import.
    pub(super) fn skill(&self, h: usize, sid: &str) -> Step<Skill> {
        let (active, n) = parse_skill(sid)?;
        let kit = *need(self.data.kit.get(h), "hero")?;
        let pack = need(crate::skills::data(h, kit), "kit")?;
        let list = need(pack[if active { "actives" } else { "passives" }].as_array(), "kit")?;
        let data = need(list.get(n), "skill")?;
        let unlock = if active { A_UNLOCK[n.min(5)] } else { P_UNLOCK[n.min(7)] };
        let name = need(data["name"].as_str(), "kit")?.to_string();
        Ok(Skill { active, data, unlock, name })
    }

    /// kits.state, where Python would not have to add rows.
    pub(super) fn kit(&self, h: usize) -> Step<&Map<String, Value>> {
        let rows = need(self.g.get("kit").and_then(Value::as_array), "kit")?;
        if rows.len() < self.data.names.len() {
            return Err("kit");
        }
        need(rows.get(h).and_then(Value::as_object), "kit")
    }
    pub(super) fn kit_mut(&mut self, h: usize) -> Step<&mut Map<String, Value>> {
        self.kit(h)?;
        let rows = need(self.g.get_mut("kit").and_then(Value::as_array_mut), "kit")?;
        need(rows.get_mut(h).and_then(Value::as_object_mut), "kit")
    }
    pub(super) fn kit_list(&self, h: usize, group: &str) -> Step<&Vec<Value>> {
        need(self.kit(h)?.get(group).and_then(Value::as_array), "kit")
    }
    pub(super) fn kit_list_mut(&mut self, h: usize, group: &str) -> Step<&mut Vec<Value>> {
        need(self.kit_mut(h)?.get_mut(group).and_then(Value::as_array_mut), "kit")
    }
    pub(super) fn lv(&self, h: usize) -> Step<&Map<String, Value>> {
        need(self.kit(h)?.get("lv").and_then(Value::as_object), "kit")
    }
    /// kits.level
    pub(super) fn skill_level(&self, h: usize, sid: &str) -> Step<i64> {
        int_or_zero(self.lv(h)?.get(sid))
    }
    /// kits.reborn
    pub(super) fn kit_reborn(&self, h: usize) -> Step<i64> {
        match self.g.get("reborn") {
            None => Ok(0),
            Some(v) => int_or_zero(need(v.as_array(), "reborn")?.get(h)),
        }
    }
    /// kits.slots: (actives, passives)
    pub(super) fn slots(&self, h: usize) -> Step<(i64, i64)> {
        let lv = self.hero_at("level", h)?;
        let r = self.kit_reborn(h)?;
        Ok((
            2 + i64::from(lv >= 100) + i64::from(r >= 2),
            3 + i64::from(lv >= 60) + i64::from(lv >= 150),
        ))
    }
    /// kits.points
    pub(super) fn points(&self, h: usize) -> Step<i64> {
        let extra = match self.g.get("sp_bonus") {
            None => 0,
            Some(v) => int_or_zero(need(v.as_array(), "sp_bonus")?.get(h))?,
        };
        let earned = if self.g.contains_key("reborn") {
            let n = self.hero_at("breaks", h)?;
            add(n, need(major_count(n).checked_mul(2), "overflow")?)?
        } else {
            0
        };
        add(add(1 + self.hero_at("level", h)?.div_euclid(2), earned)?, extra)
    }
    /// kits.free
    pub(super) fn free(&self, h: usize) -> Step<i64> {
        let mut spent: i64 = 0;
        for v in self.lv(h)?.values() {
            spent = add(spent, int(v)?)?;
        }
        Ok(sub(self.points(h)?, spent)?.max(0))
    }
    /// kits.cap with the save, and without it.
    pub(super) fn skill_cap(&self, h: usize, active: bool) -> Step<i64> {
        let top = if active {
            add(A_MAX, need(self.kit_reborn(h)?.checked_mul(5), "overflow")?)?
        } else {
            P_MAX
        };
        Ok(top.min(self.hero_at("level", h)?.div_euclid(5).max(1)))
    }

    /// kits.learn
    pub(super) fn learn(&mut self, h: usize, sid: &str) -> Step<String> {
        let s = self.skill(h, sid)?;
        let lv = self.skill_level(h, sid)?;
        if self.hero_at("level", h)? < s.unlock {
            return Ok(format!("{} mở ở Lv{}", s.name, s.unlock));
        }
        let cap = self.skill_cap(h, s.active)?;
        if lv >= cap {
            if cap < if s.active { A_MAX } else { P_MAX } {
                return Ok(format!("{} tối đa Lv{cap} lúc này · cấp tướng ÷ 5", s.name));
            }
            return Ok(format!("{} đã tối đa Lv{cap}", s.name));
        }
        if self.free(h)? <= 0 {
            return Ok("Hết điểm kỹ năng • lên cấp (2 cấp +1), đột phá, boss ngày".into());
        }
        let books = if !s.active || lv == 0 { 0 } else { lv.div_euclid(2) + 1 };
        let have = int_or_zero(self.g.get("books"))?;
        if have < books {
            return Ok(format!("Cần {books} sách kỹ năng • rơi từ boss, rương boss ngày, vòng quay"));
        }
        self.set("books", have - books);
        let lv_map = need(self.kit_mut(h)?.get_mut("lv").and_then(Value::as_object_mut), "kit")?;
        lv_map.insert(sid.into(), (lv + 1).into());
        if lv == 0 {
            self.place(h, sid, true)?;
        }
        let spent = if books != 0 { format!(" • -{books} sách") } else { String::new() };
        Ok(format!("{} Lv{}{spent}", s.name, lv + 1))
    }

    /// kits.place
    pub(super) fn place(&mut self, h: usize, sid: &str, quiet: bool) -> Step<String> {
        let s = self.skill(h, sid)?;
        let group = if s.active { "act" } else { "pas" };
        let room = if s.active { self.slots(h)?.0 } else { self.slots(h)?.1 };
        let id = Value::String(sid.into());
        let worn = self.kit_list(h, group)?;
        if let Some(at) = worn.iter().position(|v| *v == id) {
            if quiet {
                return Ok(String::new());
            }
            self.kit_list_mut(h, group)?.remove(at);
            return Ok(format!("Tháo {}", s.name));
        }
        if self.skill_level(h, sid)? == 0 {
            return Ok(format!("Học {} trước (Enter)", s.name));
        }
        if worn.len() as i64 >= room {
            if quiet {
                return Ok(String::new());
            }
            let kind = if s.active { "chủ động" } else { "nội tại" };
            return Ok(format!("Đủ {room} ô {kind} • tháo bớt trước"));
        }
        self.kit_list_mut(h, group)?.push(id);
        Ok(format!("Lắp {}", s.name))
    }

    /// kits.choose
    pub(super) fn choose(&mut self, h: usize, sid: &str, tier: i64, option: i64) -> Step<String> {
        let s = self.skill(h, sid)?;
        if !s.active || !(0..TIERS.len() as i64).contains(&tier) {
            return Ok(String::new());
        }
        let t = tier as usize;
        if self.skill_level(h, sid)? < TIERS[t] {
            return Ok(format!("Mở ở Lv{} của {}", TIERS[t], s.name));
        }
        if t == 3 && self.kit_reborn(h)? < 1 {
            return Ok("Thức tỉnh cần trùng sinh 1".into());
        }
        let options = need(s.data["mods"].get(t).and_then(Value::as_array), "kit")?;
        if !(0..options.len() as i64).contains(&option) {
            return Ok(String::new());
        }
        let label = need(options[option as usize]["name"].as_str(), "kit")?;
        let mods = need(self.kit_mut(h)?.get_mut("mods").and_then(Value::as_object_mut), "kit")?;
        let picks = mods.entry(sid).or_insert_with(|| json!([null, null, null, null]));
        let picks = need(picks.as_array_mut(), "kit")?;
        while picks.len() < TIERS.len() {
            picks.push(Value::Null);
        }
        let old = &picks[t];
        if !old.is_null() && old.as_i64().is_none() {
            return Err("kit");
        }
        if old.as_i64() == Some(option) {
            return Ok("Đang dùng".into());
        }
        if !old.is_null() {
            let prisms = int_or_zero(self.g.get("prisms"))?;
            if prisms < REMOD {
                return Ok("Đổi nâng cấp cần 1 ngọc kỹ năng • rơi từ rương boss ngày".into());
            }
            self.set("prisms", prisms - REMOD);
        }
        let mods = need(self.kit_mut(h)?.get_mut("mods").and_then(Value::as_object_mut), "kit")?;
        need(mods.get_mut(sid).and_then(Value::as_array_mut), "kit")?[t] = option.into();
        Ok(format!("{} • {label}", s.name))
    }

    /// kits.reset
    pub(super) fn reset_kit(&mut self, h: usize) -> Step<String> {
        let dust = self.int("dust")?;
        if dust < RESET {
            return Ok(format!("Cần {RESET} bụi"));
        }
        let rows = need(self.g.get_mut("kit").and_then(Value::as_array_mut), "kit")?;
        let row = need(rows.get_mut(h), "kit")?;
        *row = json!({"lv": {}, "act": [], "pas": [], "mods": {}});
        self.set("dust", dust - RESET);
        Ok("Đã hoàn toàn bộ điểm kỹ năng".into())
    }

    /// forms.unlocked
    pub(super) fn form_top(&self, h: usize) -> Step<i64> {
        if party::truthy(self.g.get("reborn")) && self.hero_at("reborn", h)? != 0 {
            return Ok(4);
        }
        if !party::truthy(self.g.get("breaks")) {
            return Ok(0);
        }
        Ok(3.min(self.hero_at("breaks", h)?.div_euclid(5)))
    }

    /// forms.pin
    pub(super) fn pin_form(&mut self, h: usize, index: i64) -> Step<String> {
        if !(0..5).contains(&index) {
            return Err("args");
        }
        if index > self.form_top(h)? {
            if index == 4 {
                return Ok("Cần trùng sinh lần đầu".into());
            }
            return Ok(format!("Cần đột phá Lv{}", LEVELS[index as usize]));
        }
        let name = need(self.data.forms.get(h).and_then(|r| r.get(index as usize)), "forms")?.clone();
        if !self.g.contains_key("form_pins") {
            self.set("form_pins", Map::new());
        }
        let pins = need(self.g.get_mut("form_pins").and_then(Value::as_object_mut), "form_pins")?;
        let key = h.to_string();
        match pins.get(&key) {
            Some(Value::Bool(_)) | Some(Value::Null) => return Err("form_pins"),
            Some(v) if v.as_i64().is_none() && v.is_number() => return Err("form_pins"),
            Some(v) if v.as_i64() == Some(index) => {
                pins.shift_remove(&key);
                return Ok("Tự đổi theo mốc".into());
            }
            _ => {}
        }
        pins.insert(key, index.into());
        Ok(format!("Đã ghim {name}"))
    }

    // ------------------------------------------------------------ ascend

    /// ascend.cost through progress::milestone (Python checks it against the
    /// reference in verify).
    pub(super) fn milestone(&self, h: usize) -> Step<Milestone> {
        let (breaks, reborn) = (self.hero_at("breaks", h)?, self.hero_at("reborn", h)?);
        if !(0..=1_000_000).contains(&breaks) || !(0..=REBIRTHS).contains(&reborn) {
            return Err("milestone");
        }
        need(milestone(breaks, reborn), "milestone")
    }

    /// ascend.cleared
    pub(super) fn cleared(&self, d: i64) -> Step<i64> {
        if self.int("unlocked")? > d {
            return Ok(100);
        }
        let (best, depth) = if self.int("difficulty")? == d {
            (self.int("best")?, self.int("depth")?)
        } else {
            let records = need(self.g.get("records").and_then(Value::as_object), "records")?;
            match records.get(&d.to_string()) {
                None => (0, 0),
                Some(v) => match need(v.as_array(), "records")?.as_slice() {
                    [b, p] => (int(b)?, int(p)?),
                    _ => return Err("records"),
                },
            }
        };
        add(best, if d == 4 { need(depth.checked_mul(100), "overflow")? } else { 0 })
    }

    pub(super) fn element(&self, h: usize) -> Step<usize> {
        let k = *need(self.data.element.get(h), "hero")?;
        need(usize::try_from(k).ok().filter(|&k| k < MARKS.len()), "element")
    }
    pub(super) fn count_in(&self, k: &str, key: &str) -> Step<i64> {
        int_or_zero(need(self.g.get(k).and_then(Value::as_object), "missing")?.get(key))
    }
    /// ascend.shards_of
    pub(super) fn shards_of(&self, h: usize) -> Step<i64> {
        let own = self.hero_at("shards", h)?;
        let omni = match self.g.get("auto_omni") {
            Some(v) if !party::truthy(Some(v)) => 0,
            _ => self.int("omni")?,
        };
        add(own, omni)
    }

    /// ascend.missing
    pub(super) fn missing(&self, h: usize, c: &Milestone) -> Step<Vec<String>> {
        let mut out = vec![];
        if self.hero_at("level", h)? < c.level {
            out.push(format!("đạt Lv{}", c.level));
        }
        let (d, s) = c.stage;
        if self.cleared(d)? < s {
            let name = need(self.data.difficulty.get(d as usize), "difficulty")?;
            out.push(format!("qua ải {s} {name}"));
        }
        let gold = self.int("gold")?;
        if gold < c.gold {
            out.push(format!("{} vàng", commas(c.gold - gold)));
        }
        let (tier, star, n) = c.seal;
        let have = self.count_in("seals", &format!("{tier}:{star}"))?;
        if have < n {
            out.push(format!("{} Huy hiệu {} ★{star}", n - have, SEALS[tier as usize]));
        }
        if c.mark != 0 {
            let k = self.element(h)?;
            let marks = self.ints("marks")?;
            let have = *need(marks.get(k), "marks")?;
            if have < c.mark {
                out.push(format!("{} Tinh chất {}", c.mark - have, MARKS[k]));
            }
        }
        if c.shards != 0 {
            let have = self.shards_of(h)?;
            if have < c.shards {
                out.push(format!("{} mảnh", c.shards - have));
            }
        }
        if c.gems != 0 {
            let have = self.count_in("soul_gems", &c.star.to_string())?;
            if have < c.gems {
                out.push(format!("{} Hồn Tinh ★{}", c.gems - have, c.star));
            }
        }
        Ok(out)
    }

    pub(super) fn take_from(&mut self, k: &str, key: &str, n: i64) -> Step<()> {
        let map = need(self.g.get_mut(k).and_then(Value::as_object_mut), "missing")?;
        let slot = need(map.get_mut(key), "missing")?;
        *slot = sub(int(slot)?, n)?.into();
        Ok(())
    }

    /// ascend.share_exp
    pub(super) fn share_exp(&mut self, tenths: i64) -> Step<i64> {
        let total = add(tenths, int_or_zero(self.g.get("xp_tenths"))?)?;
        let whole = total.div_euclid(10);
        self.set("xp_tenths", total.rem_euclid(10));
        let xp = add(self.int("xp")?, whole)?;
        self.set("xp", xp);
        Ok(whole)
    }

    pub(super) fn xp_limit(level: i64) -> Step<i64> {
        if !(1..=crate::progress::MAX_LEVEL + 10).contains(&level) {
            return Err("level");
        }
        Ok(afk_xp_limit(level))
    }

    /// ascend.reference_climb
    pub(super) fn climb(&mut self, h: usize) -> Step<i64> {
        let stop = self.gate(h)?;
        let old = self.hero_at("level", h)?;
        let (mut level, mut personal) = (old, self.hero_at("personal", h)?);
        let mut cost = Self::xp_limit(level)?;
        while personal >= cost && level < stop {
            personal -= cost;
            level += 1;
            cost = Self::xp_limit(level)?;
        }
        self.hero_set("level", h, level)?;
        self.hero_set("personal", h, personal)?;
        if level >= stop && personal != 0 {
            let mut cap: i64 = 0;
            for n in level..level + 10 {
                cap = add(cap, Self::xp_limit(n)?)?;
            }
            let held = self.hero_at("held", h)?;
            let keep = sub(cap, held)?.max(0).min(personal);
            self.hero_set("held", h, add(held, keep)?)?;
            self.share_exp(personal - keep)?;
            self.hero_set("personal", h, 0)?;
        }
        Ok(level - old)
    }

    /// ascend.release
    pub(super) fn release(&mut self, h: usize) -> Step<i64> {
        let available = add(self.hero_at("personal", h)?, self.hero_at("held", h)?)?;
        let cost = Self::xp_limit(self.hero_at("level", h)?)?;
        self.hero_set("held", h, 0)?;
        self.hero_set("personal", h, cost.min(available))?;
        if self.climb(h)? != 0 {
            let level = self.hero_at("level", h)?;
            let peak = self.hero_at("peak", h)?;
            self.hero_set("peak", h, peak.max(level))?;
        }
        self.share_exp((available - cost).max(0))
    }

    /// engine.log
    pub(super) fn log(&mut self, msg: &str) -> Step<()> {
        if !self.g.contains_key("history") {
            self.set("history", Vec::<Value>::new());
        }
        let history = need(self.g.get_mut("history").and_then(Value::as_array_mut), "history")?;
        match history.last_mut().and_then(Value::as_array_mut) {
            Some(row) if row.first().and_then(Value::as_str) == Some(msg) => {
                let n = need(row.get(1), "history")?;
                row[1] = add(int(n)?, 1)?.into();
            }
            _ => {
                history.push(json!([msg, 1]));
                let extra = history.len().saturating_sub(60);
                history.drain(..extra);
            }
        }
        let lines = need(self.g.get_mut("log").and_then(Value::as_array_mut), "log")?;
        if lines.last().and_then(Value::as_str) != Some(msg) {
            lines.push(msg.into());
            let extra = lines.len().saturating_sub(5);
            lines.drain(..extra);
        }
        Ok(())
    }

    /// ascend.advance: break through, or be reborn, when nothing is missing.
    pub(super) fn ascend(&mut self, h: usize) -> Step<String> {
        let name = self.hero_name(h)?;
        if !self.owns(h as i64)? {
            return Ok("Chưa mở tướng này".into());
        }
        let c = self.milestone(h)?;
        let lack = self.missing(h, &c)?;
        let gate = self.gate(h)?;
        let level = self.hero_at("level", h)?;
        if !lack.is_empty() && self.hero_at("breaks", h)? != 0 && level < gate {
            return Ok(format!(
                "{name} đã qua mốc Lv{} · Tích EXP lên Lv{} · Mốc tiếp theo Lv{gate}",
                gate - 10,
                level + 1
            ));
        }
        if !lack.is_empty() {
            return Ok(format!("Thiếu: {}", lack.join(", ")));
        }
        let gold = self.int("gold")?;
        self.set("gold", gold - c.gold);
        let (tier, star, n) = c.seal;
        self.take_from("seals", &format!("{tier}:{star}"), n)?;
        if c.mark != 0 {
            let k = self.element(h)?;
            let have = *need(self.ints("marks")?.get(k), "marks")?;
            self.set_at("marks", k, have - c.mark)?;
        }
        if c.shards != 0 {
            let own = c.shards.min(self.hero_at("shards", h)?);
            let left = self.hero_at("shards", h)? - own;
            self.hero_set("shards", h, left)?;
            let omni = self.int("omni")?;
            self.set("omni", sub(omni, c.shards - own)?);
        }
        if c.gems != 0 {
            self.take_from("soul_gems", &c.star.to_string(), c.gems)?;
        }
        let breaks = self.hero_at("breaks", h)?;
        self.hero_set("breaks", h, breaks + 1)?;
        let mut msg = if c.kind == "rebirth" {
            let r = self.hero_at("reborn", h)? + 1;
            self.hero_set("reborn", h, r)?;
            let souls = add(self.int("souls")?, 2 * r)?;
            self.set("souls", souls);
            let cap = if r >= REBIRTHS { "∞".to_string() } else { (200 + 100 * r).to_string() };
            format!("✦ {name} TRÙNG SINH {r} · giới hạn Lv{cap}")
        } else {
            format!("{name} đột phá Lv{}", c.level)
        };
        let old = self.hero_at("level", h)?;
        let shared = self.release(h)?;
        let now = self.hero_at("level", h)?;
        if now != old {
            msg += &format!(" → Lv{now}");
        } else {
            let personal = self.hero_at("personal", h)?;
            let share = need(personal.checked_mul(100), "overflow")?.div_euclid(Self::xp_limit(old)?);
            msg += &format!(" · đã mở tới Lv{} · EXP lên Lv{} {share}%", self.gate(h)?, old + 1);
        }
        if shared != 0 {
            msg += &format!(" · +{} EXP chung", commas(shared));
        }
        self.auto(h)?;
        self.changed()?;
        self.log(&msg)?;
        Ok(msg)
    }

    /// ascend.toggle_omni
    pub(super) fn toggle_omni(&mut self) -> Step<String> {
        let on = !self.g.get("auto_omni").is_none_or(|v| party::truthy(Some(v)));
        let omni = self.int("omni")?;
        self.set("auto_omni", on);
        let mode = if on { "BẬT" } else { "TẮT" };
        Ok(format!("Vạn năng {omni}  [U] Tự bù {mode} · chỉ khi đột phá hoặc trùng sinh"))
    }

    /// ascend.trade_dust, with ascend's date.today() from the host.
    pub(super) fn trade_dust(&mut self, day: &str) -> Step<String> {
        if day.is_empty() {
            return Err("day");
        }
        let used = match need(self.g.get("omni_day").and_then(Value::as_array), "omni_day")?.as_slice() {
            [d, n] if d.as_str() == Some(day) => int(n)?,
            [_, _] => 0,
            _ => return Err("omni_day"),
        };
        if OMNI_DAILY - used <= 0 {
            return Ok(format!("Hết lượt đổi hôm nay ({OMNI_DAILY}/{OMNI_DAILY})"));
        }
        let dust = self.int("dust")?;
        if dust < OMNI_DUST {
            return Ok(format!("Cần {OMNI_DUST} bụi"));
        }
        let omni = add(self.int("omni")?, 1)?;
        self.set("omni_day", json!([day, used + 1]));
        self.set("dust", dust - OMNI_DUST);
        self.set("omni", omni);
        Ok(format!("+1 mảnh vạn năng · còn {} lượt", OMNI_DAILY - used - 1))
    }
}

#[test]
pub(super) fn skill_ids() {
    assert_eq!(parse_skill("a3"), Ok((true, 3)));
    assert_eq!(parse_skill("p10"), Ok((false, 10)));
    assert!(parse_skill("a").is_err());
    assert!(parse_skill("a+1").is_err());
    assert!(parse_skill("x1").is_err());
}
