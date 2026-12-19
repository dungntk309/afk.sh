//! Activities with a fight: daily.fight (boss ngày and its chest), ascend.apex
//! (stage 100 boss of a cleared difficulty) and the first run of a dungeon floor
//! in runes.run.
//!
//! The fight runs here with the team engine.activity_team(g, 1) builds. Each
//! fight is returned to the host with the units it used, so the host can show
//! it in the replay exactly as arena.fight would have. Messages are the Python
//! text; input the reference reads another way is an error, so the host runs it.
use super::{need, Game, Step};
use crate::arena::Battle;
use crate::party;
use crate::random::Random;
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
pub struct Tables {
    /// daily.TIERS, ROLLS, BONUS, TITLE, PRIZES
    pub(super) tiers: Vec<i64>,
    pub(super) rolls: Vec<i64>,
    pub(super) bonus: Vec<Vec<i64>>,
    pub(super) title: String,
    pub(super) prizes: Vec<(i64, String)>,
    /// ascend.DAY_MARK (Monday first) and ascend.MARKS
    pub(super) day_mark: Vec<Option<i64>>,
    pub(super) marks: Vec<String>,
    /// foes.DAILY by element seal, foes.DUNGEON by tab
    pub(super) daily_foes: Vec<String>,
    pub(super) dungeon_foes: Vec<String>,
    /// runes.DUNGEONS
    pub(super) dungeons: Vec<String>,
    /// loot.LEGEND names
    pub(super) legends: Vec<String>,
    /// engine.PETS, engine.PET_WHEEL, len(engine.SLOT)
    pub(super) pets: Vec<String>,
    pub(super) pet_wheel: Vec<i64>,
    pub(super) slots: i64,
    /// ascend.SEALS
    pub(super) seals: Vec<String>,
}

pub(super) fn int(v: Option<&Value>) -> Step<i64> {
    need(v.and_then(Value::as_i64), "number")
}
pub(super) fn add(a: i64, b: i64) -> Step<i64> {
    need(a.checked_add(b), "overflow")
}

/// Days since 0001-01-01 plus one: date.toordinal() of an ISO date.
pub(crate) fn ordinal(iso: &str) -> Step<i64> {
    let mut parts = iso.splitn(3, '-').map(|p| p.parse::<i64>().ok());
    let (Some(Some(y)), Some(Some(m)), Some(Some(d))) = (parts.next(), parts.next(), parts.next()) else {
        return Err("day");
    };
    if iso.len() != 10 || !(1..=9999).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err("day");
    }
    // days_from_civil, shifted so that 0001-01-01 is 1
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Ok(era * 146097 + doe - 719468 + 719163)
}

/// date.weekday(): Monday is 0.
pub(crate) fn weekday(iso: &str) -> Step<usize> {
    Ok((ordinal(iso)? + 6).rem_euclid(7) as usize)
}

/// f"{x:.0%}"
pub(super) fn percent(x: f64) -> String {
    format!("{:.0}%", x * 100.)
}

impl<'a> Game<'a> {
    pub(super) fn ft(&self) -> Step<&'a Tables> {
        need(self.fights, "tables")
    }
}

impl Game<'_> {

    /// arena.fight(engine.activity_team(g, 1), stage, True, variant, daily_tier=tier)
    /// as (result, team).
    pub(super) fn boss_fight(&mut self, stage: i64, variant: i64, daily: i64) -> Step<(Value, Vec<Value>)> {
        let team = party::team(&self.g, self.data, 1)?;
        let result = self.fight(&team, &Fight { stage, boss: true, variant, daily, ..Fight::default() })?;
        Ok((result, team))
    }

    /// arena.fight(team, ...) through native.fight's limits: an error where Python
    /// would use reference_fight.
    pub(super) fn fight(&self, team: &[Value], f: &Fight) -> Step<Value> {
        if !(1..=10_000).contains(&f.stage) || f.variant.abs() > 1 << 62 {
            return Err("range");
        }
        if f.start.as_ref().is_some_and(|s| s.len() != 3 || s.iter().any(|v| v.abs() > 100_000_000_000_000)) {
            return Err("range");
        }
        let mut snapshot = party::battle(team, self.data, f.stage, f.boss, self.overrides)?;
        snapshot["variant"] = json!(f.variant);
        snapshot["daily"] = json!(f.daily);
        snapshot["floor"] = json!(f.floor);
        snapshot["rule"] = json!(f.rule);
        snapshot["start"] = json!(f.start);
        let battle: Battle = serde_json::from_value(snapshot).map_err(|_| "battle")?;
        serde_json::to_value(need(battle.run(), "battle")?).map_err(|_| "battle")
    }

    /// Keep a fight for the host's replay list: (title, stage, boss, fight[, key]).
    pub(super) fn keep(&mut self, title: String, f: &Fight, result: &Value, team: &[Value], key: Option<&str>) {
        let mut entry = json!({
            "title": title, "stage": f.shown.unwrap_or(f.stage), "boss": f.boss,
            "result": result, "team": team, "rule": f.rule,
        });
        if let Some(k) = key {
            entry["key"] = json!(k);
        }
        self.fought.push(entry);
    }

    // ------------------------------------------------------------ daily boss

    /// ascend.today_mark(g, day)
    pub(super) fn today_mark(&self, day: &str) -> Step<usize> {
        let ft = self.ft()?;
        let k = match *need(ft.day_mark.get(weekday(day)?), "day")? {
            Some(k) => k,
            None => match self.g.get("mark_pick") {
                None | Some(Value::Null) => {
                    let team: Vec<i64> = self.ints("team")?.into_iter().filter(|&h| h >= 0).collect();
                    match team.first() {
                        Some(&h) => *need(usize::try_from(h).ok().and_then(|h| self.data.element.get(h)), "hero")?,
                        None => 0,
                    }
                }
                Some(v) => int(Some(v))?,
            },
        };
        need(usize::try_from(k).ok().filter(|&k| k < ft.marks.len()), "mark")
    }

    /// daily.done
    pub(super) fn tiers_done(&self, today: &str) -> Step<i64> {
        if self.g.get("daily").and_then(Value::as_str) == Some(today) {
            match self.g.get("daily_tier") {
                None => Ok(0),
                v => int(v),
            }
        } else if self.g.get("daily").is_some_and(|v| !v.is_string()) {
            Err("daily")
        } else {
            Ok(0)
        }
    }

    /// daily.stage
    pub(super) fn daily_stage(&self, tier: usize) -> Step<i64> {
        let base = if self.effective(1)? > 1 { self.int("best")? } else { self.int("record")? };
        add(self.effective(base.max(1))?, *need(self.ft()?.tiers.get(tier), "tier")?)
    }

    pub(super) fn bump(&mut self, k: &str, n: i64) -> Step<()> {
        let old = match self.g.get(k) {
            None => 0,
            v => int(v)?,
        };
        self.set(k, add(old, n)?);
        Ok(())
    }
    pub(super) fn bump_at(&mut self, k: &str, i: usize, n: i64) -> Step<i64> {
        let list = need(self.g.get_mut(k).and_then(Value::as_array_mut), "missing")?;
        let slot = need(list.get_mut(i), "index")?;
        let v = add(int(Some(slot))?, n)?;
        *slot = json!(v);
        Ok(v)
    }
    pub(super) fn bump_stone(&mut self, k: usize) -> Step<()> {
        let have = self.g.entry("stones").or_insert_with(|| json!([0, 0, 0, 0]));
        let have = need(have.as_array_mut(), "stones")?;
        let slot = need(have.get_mut(k), "stones")?;
        *slot = json!(add(int(Some(slot))?, 1)?);
        Ok(())
    }
    pub(super) fn stone_name(&self, k: usize) -> Step<String> {
        need(self.gear, "gear")?.stone_name(k)
    }

    /// daily.legendary
    pub(super) fn legendary(&mut self, hero: i64, rng: &mut Random, stamp_day: &str) -> Step<Value> {
        let slots = self.ft()?.slots;
        if slots <= 0 {
            return Err("slots");
        }
        let slot = rng.range(slots as usize) as i64;
        let stage = self.daily_stage(0)?;
        let item = self.data.tables.roll_at(rng, stage, 4, (hero, slot), stamp_day)?;
        // forge.ascend works on the item wherever it is; it goes to the bag's front
        // afterwards, so work on it there.
        need(self.g.get_mut("bag").and_then(Value::as_array_mut), "bag")?.insert(0, item);
        let at = super::gear::Spot::Bag(0);
        while int(self.g["bag"][0].get(2))? < 4 {
            let meta = need(self.g["bag"][0].get_mut(7).and_then(Value::as_object_mut), "meta")?;
            meta.insert("pity".into(), json!(100));
            self.bump_stone(2)?;
            self.ascend_item(at, rng)?;
        }
        let n = self.ft()?.legends.len();
        if n == 0 {
            return Err("legends");
        }
        let legend = rng.range(n);
        let meta = need(self.g["bag"][0].get_mut(7).and_then(Value::as_object_mut), "meta")?;
        meta.insert("legend".into(), json!(legend));
        meta.insert("origin".into(), json!("Rương boss ngày"));
        meta.insert("pity".into(), json!(0));
        let item = self.g["bag"][0].clone();
        self.discover(std::slice::from_ref(&item))?;
        Ok(item)
    }

    /// daily.prize
    pub(super) fn prize(&mut self, rng: &mut Random, stamp_day: &str) -> Step<String> {
        let ft = self.ft()?;
        let weights: Vec<i64> = ft.prizes.iter().map(|(w, _)| *w).collect();
        if weights.is_empty() || weights.iter().any(|&w| w < 0) || weights.iter().sum::<i64>() <= 0 {
            return Err("prizes");
        }
        let kind = ft.prizes[rng.choices(&weights)].1.clone();
        let mut owned = self.ints("owned")?;
        owned.sort_unstable();
        if owned.is_empty() {
            return Err("owned");
        }
        let hero = owned[rng.choice(owned.len())];
        let h = need(usize::try_from(hero).ok().filter(|&h| h < self.data.names.len()), "hero")?;
        match kind.as_str() {
            "books" => {
                let n = rng.randint(2, 5);
                self.bump("books", n)?;
                return Ok(format!("+{n} sách kỹ năng"));
            }
            "refine" => {
                self.bump_stone(3)?;
                return Ok(format!("+1 {}", self.stone_name(3)?));
            }
            "ascend" => {
                self.bump_stone(2)?;
                return Ok(format!("+1 {}", self.stone_name(2)?));
            }
            "point" => {
                self.bump_at("sp_bonus", h, 1)?;
                return Ok(format!("+1 điểm kỹ năng cho {}", self.data.names[h]));
            }
            "prism" => {
                self.bump("prisms", 1)?;
                return Ok("+1 ngọc kỹ năng (đổi nâng cấp phụ)".into());
            }
            "shard" => {
                let n = rng.randint(1, 3);
                return self.add_shards(h, n);
            }
            "coin" => {
                self.bump_at_key("coins", 1)?;
                return Ok("+1 Xu Thiên".into());
            }
            "pet" => {
                let wheel = &self.ft()?.pet_wheel;
                if wheel.is_empty() {
                    return Err("pets");
                }
                let k = wheel[rng.choice(wheel.len())];
                let k = need(usize::try_from(k).ok(), "pets")?;
                let name = need(self.ft()?.pets.get(k), "pets")?.clone();
                let have = int(need(self.g.get("pets").and_then(Value::as_array), "pets")?.get(k))?;
                if have >= 10 {
                    self.bump_at_key("dust", 120)?;
                    return Ok(format!("{name} đã tối đa • +120 bụi"));
                }
                let v = self.bump_at("pets", k, 1)?;
                return Ok(if v == 1 { format!("✦ THÚ HIẾM {name}!") } else { format!("{name} lên Lv{v}") });
            }
            "title" => {
                let title = self.ft()?.title.clone();
                let titles = need(self.g.get_mut("titles").and_then(Value::as_array_mut), "titles")?;
                if !titles.iter().any(|t| t.as_str() == Some(title.as_str())) {
                    titles.push(json!(title));
                    return Ok(format!("Danh hiệu: {title} (+8% ST boss)"));
                }
            }
            _ => {}
        }
        let item = self.legendary(hero, rng, stamp_day)?;
        let slot = need(usize::try_from(int(item.get(1))?).ok(), "item")?;
        let name = need(self.data.items.get(slot).and_then(|row| row.get(h)), "names")?;
        let legend = int(item.get(7).and_then(|m| m.get("legend")))? as usize;
        Ok(format!("† ĐỒ HUYỀN THOẠI: {name} • {}", self.ft()?.legends[legend]))
    }
    /// g[k] += n on a key that must exist
    pub(super) fn bump_at_key(&mut self, k: &str, n: i64) -> Step<()> {
        let v = add(self.int(k)?, n)?;
        self.set(k, v);
        Ok(())
    }

    /// daily.open_chest
    pub(super) fn open_chest(&mut self, tier: usize, rng: &mut Random, stamp_day: &str) -> Step<Vec<String>> {
        let ft = self.ft()?;
        let mut count = *need(ft.rolls.get(tier), "tier")?;
        for &chance in need(ft.bonus.get(tier), "tier")? {
            count += i64::from((rng.range(100) as i64) < chance);
        }
        let mut out = vec![];
        for _ in 0..count {
            out.push(self.prize(rng, stamp_day)?);
        }
        Ok(out)
    }

    /// daily.fight: (message, prizes)
    pub(super) fn daily_fight(&mut self, rng: &mut Random, d: &Dates) -> Step<Value> {
        let n = self.tiers_done(d.today)?;
        let tiers = self.ft()?.tiers.len() as i64;
        if n >= tiers {
            return Ok(json!(["Đã hạ cả 3 tầng hôm nay • quay lại ngày mai", []]));
        }
        let tier = need(usize::try_from(n).ok(), "tier")?;
        let s = self.daily_stage(tier)?;
        let variant: i64 = d.today.chars().map(|c| c as i64).sum();
        let mark = self.today_mark(d.day)?;
        let key = need(self.ft()?.daily_foes.get(mark), "foes")?.clone();
        let (a, team) = self.boss_fight(s, variant, n + 1)?;
        let f = Fight { stage: s, boss: true, ..Fight::default() };
        self.keep(format!("Boss ngày · Tầng {}", n + 1), &f, &a, &team, Some(&key));
        if a["win"] != json!(true) {
            let mobs = need(a["frames"].as_array().and_then(|f| f.last()).and_then(|f| f.get(2)).and_then(Value::as_array), "battle")?;
            let left: i64 = mobs.iter().map(|v| v.as_i64().unwrap_or(0)).sum();
            let left = left as f64 / int(a.get("enemy"))?.max(1) as f64;
            let reason = need(a["reason"].as_str(), "battle")?;
            return Ok(json!([format!("Thua tầng {} (ải {s}) • {reason} • boss còn {} HP", n + 1, percent(left)), []]));
        }
        crate::advance::record_task(&mut crate::advance::Save(&mut self.g), "hunts", 1, d.today, d.monday)?;
        self.set("daily", d.today);
        self.set("daily_tier", n + 1);
        self.bump_at_key("dust", 25 * (n + 1))?;
        let mark = self.today_mark(d.day)?;
        let marks = self.ft()?.marks[mark].clone();
        self.bump_at("marks", mark, n + 1)?;
        let mut prizes = vec![format!("+{} Tinh chất {marks}", n + 1)];
        self.bump_at_key("omni", 3)?;
        prizes.push("+3 mảnh vạn năng".into());
        prizes.extend(self.open_chest(tier, rng, d.stamp_day)?);
        for p in &prizes {
            self.log(&format!("Boss ngày T{} • {p}", n + 1))?;
        }
        Ok(json!([format!("Hạ tầng {} • +{} bụi • {} quà", n + 1, 25 * (n + 1), prizes.len()), prizes]))
    }

    // ------------------------------------------------------------ apex boss

    /// ascend.apex
    pub(super) fn apex(&mut self, j: i64, day: &str) -> Step<String> {
        let unlocked = self.int("unlocked")?;
        if unlocked < 1 {
            return Ok("Mở khi phá ải 100 Normal".into());
        }
        match self.g.get("apex") {
            Some(Value::String(s)) if s == day => return Ok("Đã đánh hôm nay · quay lại ngày mai".into()),
            None | Some(Value::String(_)) | Some(Value::Null) => {}
            Some(_) => return Err("apex"),
        }
        let d = j.min(unlocked - 1);
        if d < 0 {
            return Err("args");
        }
        let name = need(self.data.difficulty.get(d as usize), "difficulty")?.clone();
        let s = 100 + d * 100;
        let (a, team) = self.boss_fight(s, ordinal(day)?, 0)?;
        let f = Fight { stage: s, boss: true, ..Fight::default() };
        self.keep(format!("Boss ải 100 · {name}"), &f, &a, &team, None);
        if a["win"] != json!(true) {
            return Ok(format!("Thua · {} · thử lại được", need(a["reason"].as_str(), "battle")?));
        }
        self.set("apex", day);
        let n = 1 + self.int("count")?.rem_euclid(2);
        let star = d + 1;
        let gems = need(self.g.get_mut("soul_gems").and_then(Value::as_object_mut), "soul_gems")?;
        let have = match gems.get(&star.to_string()) {
            None => 0,
            v => int(v)?,
        };
        gems.insert(star.to_string(), json!(add(have, n)?));
        let key = format!("3:{star}");
        let seals = need(self.g.get_mut("seals").and_then(Value::as_object_mut), "seals")?;
        let have = match seals.get(&key) {
            None => 0,
            v => int(v)?,
        };
        seals.insert(key, json!(add(have, 1)?));
        let seal = need(self.ft()?.seals.get(3), "seals")?;
        Ok(format!("Hạ boss ải 100 · +{n} Hồn Tinh ★{star} · +1 Huy hiệu {seal} ★{star}"))
    }

    // ------------------------------------------------------------ dungeon

    /// The fight of runes.run on a floor not cleared yet: None after a win.
    pub(super) fn dungeon_fight(&mut self, tab: usize, floor: i64) -> Step<Option<String>> {
        let s = self.effective(need(floor.checked_mul(10), "overflow")?)?;
        let variant = add(need(floor.checked_mul(97), "overflow")?, tab as i64)?;
        let (a, team) = self.boss_fight(s, variant, 0)?;
        let ft = self.ft()?;
        let title = format!("{} · Tầng {floor}", need(ft.dungeons.get(tab), "tab")?);
        let key = need(ft.dungeon_foes.get(tab), "foes")?.clone();
        let f = Fight { stage: s, boss: true, ..Fight::default() };
        self.keep(title, &f, &a, &team, Some(&key));
        if a["win"] != json!(true) {
            return Ok(Some(format!("Thua tầng {floor} · {} · không mất vé", need(a["reason"].as_str(), "battle")?)));
        }
        let bests = need(self.g.get_mut("dungeon_best").and_then(Value::as_array_mut), "dungeon_best")?;
        *need(bests.get_mut(tab), "tab")? = json!(floor);
        Ok(None)
    }
}

/// One arena.fight call.
#[derive(Default)]
pub(super) struct Fight {
    pub stage: i64,
    pub boss: bool,
    pub variant: i64,
    pub daily: i64,
    /// arena.fight's tower=: the floor, or 0
    pub floor: i64,
    pub rule: String,
    pub start: Option<Vec<i64>>,
    /// the stage shown in the replay list when it is not the fight's stage
    pub shown: Option<i64>,
}

/// The dates the fight actions read, each from the module the reference uses.
pub(super) struct Dates<'a> {
    /// daily.today()
    pub today: &'a str,
    pub monday: &'a str,
    /// forge.date.today(), written on items
    pub stamp_day: &'a str,
    /// ascend's date.today(), for today_mark
    pub day: &'a str,
}

#[test]
pub(super) fn python_dates() {
    // date(2026, 12, 19).toordinal(), .weekday()
    assert_eq!(ordinal("2026-12-19").unwrap(), 739969);
    assert_eq!(ordinal("0001-01-01").unwrap(), 1);
    assert_eq!(ordinal("2000-02-29").unwrap(), 730179);
    assert_eq!(weekday("2026-12-19").unwrap(), 5);
    assert_eq!(weekday("2026-12-21").unwrap(), 0);
    assert!(ordinal("2026-1-19").is_err());
}

#[test]
pub(super) fn python_percent() {
    assert_eq!(percent(0.125), "12%");
    assert_eq!(percent(0.135), "14%");
    assert_eq!(percent(1.0), "100%");
    assert_eq!(percent(0.0), "0%");
    assert_eq!(percent(0.005), "0%");
    assert_eq!(percent(0.015), "2%");
}
