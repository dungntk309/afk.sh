//! Activity actions with no fight: events.star_up, finish_quest, spin, spins,
//! buy, feat, the wardrobe branch of events.act, and daily.claim_task.
//!
//! Tables (skins, titles, quests, prizes, tasks) and this week's featured skins
//! come from the host, so a mod that edits them is followed. Every message is
//! the Python text. Input the reference reads another way (a negative index,
//! a float count, a missing key Python would raise on) is an error, so the host
//! runs the reference.
use super::{commas, need, Game, Step};
use crate::random::Random;
use serde::Deserialize;
use serde_json::{json, Map, Value};

const SHARDS: i64 = 10;
const MAX_STARS: i64 = 5;
const PITY: i64 = 60;
const SKIN_RARITY: [&str; 3] = ["Thường", "Hiếm", "Siêu hiếm"];

#[derive(Deserialize)]
pub struct Skin {
    pub(super) id: Value,
    pub(super) hero: String,
    pub(super) name: String,
    pub(super) rarity: i64,
    pub(super) stat: String,
    pub(super) value: i64,
}

#[derive(Deserialize)]
pub struct Tables {
    pub(super) skins: Vec<Skin>,
    /// config.cosmetics["titles"]: title → (stat, value)
    pub(super) titles: Map<String, Value>,
    pub(super) wheel_titles: Vec<String>,
    pub(super) frames: Map<String, Value>,
    /// events.STAT
    pub(super) stat: Map<String, Value>,
    pub(super) rare: Vec<i64>,
    /// events.QUESTS: (hero name, tally key, goal, text)
    pub(super) quests: Vec<(String, String, i64, String)>,
    /// events.PRIZES: (weight, kind)
    pub(super) prizes: Vec<(i64, String)>,
    /// events.FEATS without the measure: (text, goal, title)
    pub(super) feats: Vec<(String, i64, String)>,
    pub(super) pets: Vec<String>,
    pub(super) pet_art: Vec<String>,
    pub(super) evolved: Vec<String>,
    pub(super) pet_wheel: Vec<i64>,
    pub(super) chest: Vec<String>,
    /// events.week(): featured skin ids and the weekly title
    pub(super) featured: Vec<Value>,
    pub(super) weekly: String,
    /// daily.TASKS, daily.WEEKLY: (key, label, goal, dust)
    pub(super) tasks: Vec<(String, String, i64, i64)>,
    pub(super) week_tasks: Vec<(String, String, i64, i64)>,
    /// daily.MILESTONES: (points, field, quantity, name)
    pub(super) milestones: Vec<(i64, String, i64, String)>,
}

pub(super) fn int(v: &Value) -> Step<i64> {
    need(v.as_i64(), "number")
}
pub(super) fn add(a: i64, b: i64) -> Step<i64> {
    need(a.checked_add(b), "overflow")
}

/// Python's `x in list` for the strings and ints a save holds.
pub(super) fn holds(list: &[Value], x: &Value) -> bool {
    list.iter().any(|v| v == x)
}

/// A non-negative list index as Python reads it, or an error for the
/// negative and float indices the reference would read from the end.
pub(super) fn index(v: Option<&Value>) -> Step<usize> {
    need(v.and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()), "args")
}

pub(super) struct Good {
    pub(super) label: String,
    pub(super) price: i64,
    pub(super) kind: &'static str,
    pub(super) what: Value,
}

impl Game<'_> {
    pub(super) fn ev(&self) -> Step<&Tables> {
        need(self.events, "tables")
    }
    pub(super) fn list(&self, k: &str) -> Step<&Vec<Value>> {
        need(self.g.get(k).and_then(Value::as_array), "missing")
    }
    pub(super) fn list_mut(&mut self, k: &str) -> Step<&mut Vec<Value>> {
        need(self.g.get_mut(k).and_then(Value::as_array_mut), "missing")
    }
    pub(super) fn at(&self, k: &str, h: usize) -> Step<i64> {
        int(need(self.list(k)?.get(h), "hero")?)
    }
    pub(super) fn name(&self, h: usize) -> Step<String> {
        Ok(need(self.data.names.get(h), "hero")?.clone())
    }
    pub(super) fn hero_index(&self, name: &str) -> Step<usize> {
        need(self.data.names.iter().position(|n| n == name), "hero")
    }
    /// engine.owned: sorted copy
    pub(super) fn roster(&self) -> Step<Vec<i64>> {
        let mut owned = self.ints("owned")?;
        owned.sort_unstable();
        Ok(owned)
    }
    pub(super) fn hero_of(&self, h: i64) -> Step<usize> {
        need(usize::try_from(h).ok().filter(|&h| h < self.data.names.len()), "hero")
    }
    pub(super) fn bonus(&self, stat: &str, value: &Value) -> Step<String> {
        let label = need(self.ev()?.stat.get(stat).and_then(Value::as_str), "stat")?;
        Ok(format!("+{}% {label}", int(value)?))
    }
    pub(super) fn title_bonus(&self, title: &str) -> Step<String> {
        let pair = need(self.ev()?.titles.get(title).and_then(Value::as_array), "title")?;
        match pair.as_slice() {
            [stat, value] => self.bonus(need(stat.as_str(), "title")?, value),
            _ => Err("title"),
        }
    }
    /// engine.chest on the save's own chests
    pub(super) fn chest(&mut self, level: i64, tier: i64, n: i64, boss: bool) -> Step<()> {
        let key = format!("{level}:{tier}{}", if boss { ":1" } else { "" });
        let chests = need(self.g.get_mut("chests").and_then(Value::as_object_mut), "chests")?;
        let old = match chests.get(&key) {
            None => 0,
            Some(v) => int(v)?,
        };
        chests.insert(key, add(old, n)?.into());
        Ok(())
    }
    pub(super) fn add_int(&mut self, k: &str, n: i64) -> Step<()> {
        let v = add(self.int(k)?, n)?;
        self.set(k, v);
        Ok(())
    }
    /// g[k] = g.get(k, 0) + n
    pub(super) fn add_or_zero(&mut self, k: &str, n: i64) -> Step<()> {
        let old = match self.g.get(k) {
            None => 0,
            Some(v) => int(v)?,
        };
        self.set(k, add(old, n)?);
        Ok(())
    }

    /// events.add_shards
    pub(super) fn add_shards(&mut self, h: usize, n: i64) -> Step<String> {
        let v = add(self.at("shards", h)?, n)?;
        self.set_at("shards", h, v)?;
        Ok(format!("+{n} mảnh {}", self.name(h)?))
    }

    /// events.unlock
    pub(super) fn unlock(&mut self, h: usize) -> Step<()> {
        if self.ints("owned")?.contains(&(h as i64)) {
            return Ok(());
        }
        self.list_mut("owned")?.push(h.into());
        let team = self.ints("team")?;
        if let Some(at) = team.iter().position(|&t| t == -1) {
            self.set_at("team", at, h)?;
            self.changed()?;
        }
        let msg = format!("Mở tướng {}", self.name(h)?);
        self.log(&msg)
    }

    /// events.star_up
    pub(super) fn star_up(&mut self, h: usize) -> Step<String> {
        if !self.ints("owned")?.contains(&(h as i64)) {
            return Ok("Chưa mở tướng này".into());
        }
        let stars = self.at("stars", h)?;
        if stars >= MAX_STARS {
            return Ok("Đã đủ 5 sao".into());
        }
        let shards = self.at("shards", h)?;
        if shards < SHARDS {
            return Ok(format!("Cần {SHARDS} mảnh riêng • có {shards}"));
        }
        self.set_at("shards", h, shards - SHARDS)?;
        self.set_at("stars", h, stars + 1)?;
        self.changed()?;
        Ok(format!("{} lên {}★ • +5% ATK và HP", self.name(h)?, stars + 1))
    }

    pub(super) fn tally(&self, key: &str) -> Step<i64> {
        int(need(self.g.get("tally").and_then(|t| t.get(key)), "tally")?)
    }

    /// events.quest: (hero, text, done, goal) of the active quest.
    pub(super) fn quest(&self) -> Step<Option<(usize, String, i64, i64)>> {
        let q = need(self.g.get("quest").and_then(Value::as_object), "quest")?;
        let mut step = need(usize::try_from(int(need(q.get("step"), "quest")?)?).ok(), "quest")?;
        let quests = &self.ev()?.quests;
        let owned = self.ints("owned")?;
        while step < quests.len() && owned.contains(&(self.hero_index(&quests[step].0)? as i64)) {
            step += 1;
        }
        let Some((name, key, goal, text)) = quests.get(step) else { return Ok(None) };
        let base = need(q.get("base").and_then(Value::as_object), "quest")?;
        let start = match base.get(key) {
            None => 0,
            Some(v) => int(v)?,
        };
        let done = need(self.tally(key)?.checked_sub(start), "overflow")?;
        Ok(Some((self.hero_index(name)?, text.clone(), (*goal).min(done), *goal)))
    }

    /// events.finish_quest
    pub(super) fn finish_quest(&mut self) -> Step<String> {
        let Some((h, _, done, goal)) = self.quest()? else {
            return Ok("Đã nhận mọi thành tựu mở tướng".into());
        };
        if done < goal {
            return Ok(format!("Chưa xong • {}/{}", commas(done), commas(goal)));
        }
        self.unlock(h)?;
        let q = need(self.g.get("quest").and_then(Value::as_object), "quest")?;
        let step = add(int(need(q.get("step"), "quest")?)?, 1)?;
        let tally = need(self.g.get("tally").and_then(Value::as_object), "tally")?.clone();
        self.set("quest", json!({"step": step, "base": tally}));
        Ok(format!("Mở tướng {}!", self.name(h)?))
    }

    pub(super) fn pick_owned(&self, rng: &mut Random) -> Step<usize> {
        let owned = self.roster()?;
        if owned.is_empty() {
            return Err("owned");
        }
        self.hero_of(owned[rng.choice(owned.len())])
    }

    /// events.spin with the stream the host passed.
    pub(super) fn spin(&mut self, rng: &mut Random, stamp_day: &str) -> Step<String> {
        if self.int("coins")? <= 0 {
            return Ok("Cần Xu Thiên".into());
        }
        self.add_int("coins", -1)?;
        self.add_int("spins", 1)?;
        self.add_int("pity", 1)?;
        let ev = self.ev()?;
        let kind = if self.int("pity")? >= PITY {
            "hero".to_string()
        } else {
            let weights: Vec<i64> = ev.prizes.iter().map(|(w, _)| *w).collect();
            if weights.is_empty() || weights.iter().any(|&w| w < 0) || weights.iter().sum::<i64>() <= 0 {
                return Err("prizes");
            }
            ev.prizes[rng.choices(&weights)].1.clone()
        };
        if kind == "hero" {
            self.set("pity", 0);
            let owned = self.ints("owned")?;
            let rare = &self.ev()?.rare;
            let missing: Vec<i64> = rare.iter().copied().filter(|h| !owned.contains(h)).collect();
            let pool = if missing.is_empty() { rare.clone() } else { missing };
            if pool.is_empty() {
                return Err("rare");
            }
            let h = self.hero_of(pool[rng.choice(pool.len())])?;
            if owned.contains(&(h as i64)) {
                return Ok(format!("★ Trùng tướng siêu hiếm • {}", self.add_shards(h, SHARDS)?));
            }
            self.unlock(h)?;
            return Ok(format!("★ TƯỚNG SIÊU HIẾM {}! +10% ATK và HP cơ bản", self.name(h)?));
        }
        let level = self.effective(self.int("best")?.max(1))?;
        match kind.as_str() {
            "shard" => {
                let h = self.pick_owned(rng)?;
                let n = rng.randint(1, 3);
                self.add_shards(h, n)
            }
            "chest3" | "chest4" => {
                let (tier, n) = if kind == "chest3" { (3, 2) } else { (4, 1) };
                self.chest(level, tier, n, true)?;
                let name = need(self.ev()?.chest.get(tier as usize), "chest")?;
                Ok(format!("+{n} rương {name} (kho)"))
            }
            "skin" | "superskin" => {
                let owned = self.ints("owned")?;
                let have = self.list("skins")?;
                let ev = self.ev()?;
                let mut pool = vec![];
                for (i, s) in ev.skins.iter().enumerate() {
                    if !holds(have, &s.id)
                        && owned.contains(&(self.hero_index(&s.hero)? as i64))
                        && (s.rarity == 2) == (kind == "superskin")
                    {
                        pool.push(i);
                    }
                }
                if pool.is_empty() {
                    let h = self.pick_owned(rng)?;
                    return Ok(format!("Trùng skin • {}", self.add_shards(h, 2)?));
                }
                let hot: Vec<usize> = pool.iter().copied().filter(|&i| holds(&ev.featured, &ev.skins[i].id)).collect();
                let from = if !hot.is_empty() && rng.random() < 0.5 { &hot } else { &pool };
                let s = &ev.skins[from[rng.choice(from.len())]];
                let rarity = need(usize::try_from(s.rarity).ok().and_then(|r| SKIN_RARITY.get(r)), "skin")?;
                let msg = format!("Skin {rarity}: {} ({})", s.name, s.hero);
                let id = s.id.clone();
                self.list_mut("skins")?.push(id);
                Ok(msg)
            }
            "books" => {
                self.add_or_zero("books", 3)?;
                Ok("+3 sách kỹ năng".into())
            }
            "pet" => {
                let pets = self.ints("pets")?;
                let wheel = &self.ev()?.pet_wheel;
                let mut missing = vec![];
                let mut available = vec![];
                for &k in wheel {
                    let n = *need(usize::try_from(k).ok().and_then(|k| pets.get(k)), "pets")?;
                    if n == 0 {
                        missing.push(k);
                    }
                    if n < 10 {
                        available.push(k);
                    }
                }
                if available.is_empty() {
                    let h = self.pick_owned(rng)?;
                    return Ok(format!("Thú đã tối đa • {}", self.add_shards(h, 3)?));
                }
                let from = if missing.is_empty() { &available } else { &missing };
                let k = from[rng.choice(from.len())] as usize;
                let n = pets[k] + 1;
                self.set_at("pets", k, n)?;
                let ev = self.ev()?;
                let pet = need(ev.pets.get(k), "pets")?;
                Ok(match n {
                    1 => format!("✦ THÚ HIẾM {} {pet}! • M → Thú đồng hành", need(ev.pet_art.get(k), "pets")?),
                    10 => format!("✦ {pet} TIẾN HÓA thành {}!", need(ev.evolved.get(k), "pets")?),
                    _ => format!("{pet} lên Lv{n}"),
                })
            }
            "relic" => {
                let h = self.pick_owned(rng)?;
                let mut i = self.data.tables.roll_at(rng, add(level, 5)?, 4, (h as i64, 0), stamp_day)?;
                let items = need(i.as_array_mut(), "item")?;
                items[2] = 5.into();
                items[3] = add(super::items::round_value(int(&items[3])? as f64 * 1.6)?, 4)?.into();
                let meta = need(items[7].as_object_mut(), "item")?;
                meta.insert("unique".into(), true.into());
                meta.insert("origin".into(), "Thần khí • Vòng quay".into());
                self.list_mut("bag")?.push(i.clone());
                self.discover(std::slice::from_ref(&i))?;
                let item = need(self.data.items.first().and_then(|n| n.get(h)), "item")?;
                Ok(format!("Thần khí: {item} cho {}!", self.name(h)?))
            }
            "title" => {
                let ev = self.ev()?;
                let titles = self.list("titles")?;
                let weekly = ev.weekly.clone();
                let new: Vec<String> =
                    ev.wheel_titles.iter().filter(|t| !holds(titles, &json!(t))).cloned().collect();
                if !holds(titles, &json!(weekly)) && (new.is_empty() || rng.random() < 0.5) {
                    self.list_mut("titles")?.push(weekly.clone().into());
                    return Ok(format!("Danh hiệu tuần: {weekly} ({})", self.title_bonus(&weekly)?));
                }
                if new.is_empty() {
                    let h = self.pick_owned(rng)?;
                    return Ok(format!("Đã đủ danh hiệu • {}", self.add_shards(h, 3)?));
                }
                let t = new[rng.choice(new.len())].clone();
                self.list_mut("titles")?.push(t.clone().into());
                Ok(format!("Danh hiệu: {t} ({})", self.title_bonus(&t)?))
            }
            _ => Err("prize"),
        }
    }

    /// events.spins: (message, prizes) with the global stream.
    pub(super) fn spins(&mut self, n: i64, rng: &mut Random, stamp_day: &str) -> Step<Value> {
        let n = n.min(self.int("coins")?);
        if n <= 0 {
            return Ok(json!(["Cần Xu Thiên • rơi 0.01% mỗi quái hạ được", []]));
        }
        let mut prizes = vec![];
        for _ in 0..n {
            prizes.push(self.spin(rng, stamp_day)?);
        }
        for p in &prizes {
            self.log(&format!("Vòng quay • {p}"))?;
        }
        let tail = &prizes[prizes.len().saturating_sub(3)..];
        let more = if n > 3 { format!(" (+{} khác)", n - 3) } else { String::new() };
        Ok(json!([tail.join(" • ") + &more, prizes]))
    }

    /// events.shop
    pub(super) fn shop(&self) -> Step<Vec<Good>> {
        let ev = self.ev()?;
        let owned = self.ints("owned")?;
        let have = self.list("skins")?;
        let mut goods = vec![];
        for s in &ev.skins {
            if holds(have, &s.id) || !owned.contains(&(self.hero_index(&s.hero)? as i64)) {
                continue;
            }
            let hot = holds(&ev.featured, &s.id);
            let price = *need(usize::try_from(s.rarity).ok().and_then(|r| [3, 6, 12].get(r)), "skin")?;
            let label = format!(
                "Skin {} ({}) {}{}",
                s.name,
                s.hero,
                self.bonus(&s.stat, &json!(s.value))?,
                if hot { " 🔥" } else { "" }
            );
            goods.push(Good { label, price: price - i64::from(hot), kind: "skin", what: s.id.clone() });
        }
        if !holds(self.list("titles")?, &json!(ev.weekly)) {
            let label = format!("Danh hiệu tuần {} {}", ev.weekly, self.title_bonus(&ev.weekly)?);
            goods.push(Good { label, price: 8, kind: "title", what: json!(ev.weekly) });
        }
        goods.push(Good { label: "Rương Thiên ×1".into(), price: 2, kind: "chest", what: json!(4) });
        goods.push(Good { label: "5 sách kỹ năng".into(), price: 2, kind: "books", what: json!(5) });
        goods.push(Good { label: "5 mảnh cho tướng đang chọn (← →)".into(), price: 3, kind: "shards", what: json!(5) });
        Ok(goods)
    }

    /// events.buy
    pub(super) fn buy(&mut self, j: usize, h: usize) -> Step<String> {
        let goods = self.shop()?;
        let Some(Good { label, price, kind, what }) = goods.into_iter().nth(j) else {
            return Ok(String::new());
        };
        let coins = self.int("coins")?;
        if coins < price {
            return Ok(format!("Cần {price} xu • đang có {coins}"));
        }
        if kind == "shards" {
            // validate before paying: Python raises on a bad hero after the coins went
            self.at("shards", h)?;
        }
        self.set("coins", coins - price);
        match kind {
            "skin" => self.list_mut("skins")?.push(what),
            "title" => self.list_mut("titles")?.push(what),
            "books" => self.add_or_zero("books", int(&what)?)?,
            "chest" => {
                let level = self.effective(self.int("best")?.max(1))?;
                self.chest(level, int(&what)?, 1, true)?;
            }
            _ => return Ok(format!("{} • -{price} xu", self.add_shards(h, int(&what)?)?)),
        }
        let short = label.split(" (").next().unwrap_or(&label);
        Ok(format!("Đã mua {short} • -{price} xu"))
    }

    /// events.forged: the highest forge level of any item.
    pub(super) fn forged(&self) -> Step<i64> {
        let mut best = 0;
        let mut items = vec![];
        for row in self.list("gear")? {
            for i in need(row.as_array(), "gear")? {
                if super::party::truthy(Some(i)) {
                    items.push(i);
                }
            }
        }
        items.extend(self.list("bag")?);
        for i in items {
            let i = need(i.as_array(), "item")?;
            if i.len() > 7 {
                let meta = need(i[7].as_object(), "item")?;
                best = best.max(meta.get("level").map_or(Ok(0), int)?);
            }
        }
        Ok(best)
    }

    pub(super) fn measure(&self, j: usize) -> Step<i64> {
        match j {
            0 => self.int("kills"),
            1 => self.tally("chests"),
            2 => self.forged(),
            3 => self.int("spins"),
            4 => {
                let rare = &self.ev()?.rare;
                Ok(self.ints("owned")?.iter().filter(|h| !rare.contains(h)).count() as i64)
            }
            5 => self.tally("bosses"),
            _ => Err("feat"),
        }
    }

    /// events.feat
    pub(super) fn feat(&mut self, j: usize) -> Step<String> {
        let ev = self.ev()?;
        if ev.feats.len() != 6 {
            return Err("feat");
        }
        let (_, goal, title) = need(ev.feats.get(j), "feat")?.clone();
        let done = goal.min(self.measure(j)?);
        let frame = need(self.g.get("frame").and_then(Value::as_str), "frame")?.to_string();
        if holds(self.list("claimed")?, &json!(title)) {
            if frame == title {
                self.set("frame", "");
                return Ok("Bỏ khung tên".into());
            }
            self.set("frame", title.clone());
            let (left, right) = match self.ev()?.frames.get(&title).and_then(Value::as_array).map(Vec::as_slice) {
                None => ("", ""),
                Some([l, r]) => (need(l.as_str(), "frame")?, need(r.as_str(), "frame")?),
                Some(_) => return Err("frame"),
            };
            return Ok(format!("Dùng khung {left}{title}{right}"));
        }
        if done < goal {
            return Ok(format!("Chưa xong • {}/{}", commas(done), commas(goal)));
        }
        let bonus = self.title_bonus(&title)?;
        self.list_mut("claimed")?.push(title.clone().into());
        self.list_mut("titles")?.push(title.clone().into());
        if frame.is_empty() {
            self.set("frame", title.clone());
        }
        Ok(format!("Thành tựu! Danh hiệu {title} ({bonus}) và khung tên"))
    }

    /// events.act(g, "wardrobe", j, h)
    pub(super) fn wardrobe(&mut self, j: usize, h: usize) -> Step<String> {
        let name = self.name(h)?;
        let looks: Vec<Value> =
            self.ev()?.skins.iter().filter(|s| s.hero == name).map(|s| s.id.clone()).collect();
        let id = if j == 0 {
            Value::Null
        } else {
            let id = need(looks.get(j - 1), "skin")?.clone();
            if !holds(self.list("skins")?, &id) {
                return Ok("Chưa có skin này • mua ở Cửa hàng xu hoặc quay Vòng quay".into());
            }
            id
        };
        need(self.list("skin")?.get(h), "skin")?;
        if !self.g.contains_key("appearance") {
            self.set("appearance", Map::new());
        }
        need(self.g.get_mut("appearance").and_then(Value::as_object_mut), "appearance")?.shift_remove(&h.to_string());
        if let Some(u) = self.g.get_mut("uniform") {
            need(u.as_object_mut(), "uniform")?.shift_remove(&h.to_string());
        }
        *need(self.list_mut("skin")?.get_mut(h), "skin")? = id;
        self.changed()?;
        Ok("Đã đổi skin • hiệu lực trận sau".into())
    }

    /// daily.claim_task with daily.today() and its monday from the host.
    pub(super) fn claim_task(&mut self, index: i64, page: &str, today: &str, monday: &str) -> Step<String> {
        if today.is_empty() || monday.is_empty() {
            return Err("day");
        }
        let weekly = page == "weekly";
        let name = if weekly { "week_tasks" } else { "tasks" };
        let start = if weekly { monday } else { today };
        let live = self
            .g
            .get(name)
            .map(|s| need(s.as_object(), "tasks"))
            .transpose()?
            .filter(|s| s.get("day").and_then(Value::as_str) == Some(start));
        let empty = Map::new();
        let state = live.unwrap_or(&empty);
        let count = |k: &str| state.get(k).map_or(Ok(0), int);
        let ev = self.ev()?;
        let mut rows: Vec<(String, String, i64, i64, String, i64, String)> = vec![];
        for (key, label, goal, dust) in if weekly { &ev.week_tasks } else { &ev.tasks } {
            rows.push((key.clone(), label.clone(), count(key)?, *goal, "dust".into(), *dust, "bụi".into()));
        }
        if page == "tasks" {
            let mut total = 0;
            for (key, _, goal, _) in &ev.tasks {
                total += i64::from(count(key)? >= *goal);
            }
            let total = need(total.checked_mul(20), "overflow")?;
            for (goal, field, qty, label) in &ev.milestones {
                rows.push((format!("bonus{goal}"), format!("★ Mốc {goal} điểm"), total, *goal, field.clone(), *qty, label.clone()));
            }
        }
        let Some((key, label, count, goal, field, qty, what)) =
            usize::try_from(index).ok().and_then(|i| rows.get(i)).cloned()
        else {
            return Ok("Không có nhiệm vụ này".into());
        };
        let claimed = match state.get("claimed") {
            None => false,
            Some(c) => holds(need(c.as_array(), "tasks")?, &json!(key)),
        };
        if count < goal || claimed {
            return Ok("Chưa hoàn thành hoặc đã nhận".into());
        }
        need(state.get("claimed").and_then(Value::as_array), "tasks")?;
        if field == "heaven" {
            let level = self.effective(self.int("frontier")?)?;
            self.chest(level, 4, qty, false)?;
        } else {
            self.add_or_zero(&field, qty)?;
        }
        let state = need(self.g.get_mut(name).and_then(Value::as_object_mut), "tasks")?;
        need(state.get_mut("claimed").and_then(Value::as_array_mut), "tasks")?.push(key.into());
        Ok(format!("{label} · +{qty} {what}"))
    }
}
