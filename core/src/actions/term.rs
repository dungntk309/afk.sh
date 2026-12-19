//! Read-only engine helpers for the terminal screens of the Rust `afk`
//! (cli/src/ui): the few engine.py, progress.py and ascend.py answers a screen
//! needs that are not already a page of pages.rs. Each name is the Python
//! function it mirrors; tests/test_native_ui.py compares the screens.
use super::pages::{Pages, Rows};
use super::{need, Game, Step};
use crate::party;
use serde_json::{json, Value};

fn arg_i(args: &[Value], i: usize) -> Step<i64> {
    need(args.get(i).and_then(Value::as_i64), "argument")
}
fn arg_s(args: &[Value], i: usize) -> Step<&str> {
    need(args.get(i).and_then(Value::as_str), "argument")
}

impl Game<'_> {
    /// One helper by name (see the match below).
    pub(crate) fn term(&mut self, p: &Pages, name: &str, args: &[Value]) -> Step<Value> {
        Ok(match name {
            "team_cp" => json!(self.team_cp_of(&self.g.clone())?),
            "rates" => json!(self.farm_rates(arg_i(args, 0)?)?),
            "reward" => {
                let r = self.bonuses()?.reward(arg_i(args, 0)?);
                json!([r.gold, r.xp, r.chance])
            }
            // engine.lineup with engine.cp of every unit
            "lineup" => {
                let team = party::lineup(&self.g, self.data)?;
                let cps: Vec<i64> = team.iter().map(|u| party::rating(u).map(|r| super::pages::pround(10. * r))).collect::<Step<_>>()?;
                json!({"team": team, "cp": cps})
            }
            "xp_progress" => {
                let h = arg_i(args, 0)? as usize;
                let have = need(self.g["personal"].get(h).and_then(Value::as_f64), "personal")?;
                let level = need(self.g["level"].get(h).and_then(Value::as_i64), "level")?;
                json!(have / Self::xp_limit(level)? as f64)
            }
            "todo" => json!(self.todo(p, arg_i(args, 0)? as usize)?),
            "daily_done" => json!(self.daily_done(p)?),
            "ready" => json!(self.ready(p, arg_s(args, 0)?)?),
            "menu_of" => json!(self.menu_of(p)?),
            "available" => json!(self.available(p, arg_s(args, 0)?)?),
            "rows" => {
                p.cursor.set(args.get(2).and_then(Value::as_i64).unwrap_or(0));
                let (title, opts, notes): Rows = self.rows(p, arg_s(args, 0)?, arg_i(args, 1)?)?;
                json!([title, opts, notes])
            }
            "skill_detail" => json!(self.skill_detail(p, arg_i(args, 0)? as usize, arg_s(args, 1)?)?),
            "mark_options" => {
                let ft = self.ft()?;
                if ft.day_mark[super::fights::weekday(&p.today)?].is_some() {
                    Value::Null
                } else {
                    json!([self.today_mark(&p.today)?, ft.marks.len()])
                }
            }
            "rune_costs" => {
                let reach = self.int("record")?.max(self.effective(self.int("best")?)?);
                let mut costs = vec![];
                for n in self.ints("runes")? {
                    costs.push(match super::RUNE_STAGES.get(n as usize) {
                        None => "MAX".into(),
                        Some(&stage) => {
                            let gate = if reach < stage { format!(" · cần qua ải {stage}") } else { String::new() };
                            format!("{} bụi{gate}", super::commas(6 * (n+1) + 4*n*n))
                        }
                    });
                }
                json!(costs)
            }
            "better" => json!(self.better_item(need(args.first(), "argument")?)?),
            "can_wear" => json!(self.can_wear(need(args.first(), "argument")?)?),
            "cost" => json!(self.cost(arg_i(args, 0)? as usize)?),
            // engine.profile(g, h[, item])
            "profile" => party::profile_with(&party::plain(&self.g), self.data, arg_i(args, 0)? as usize, args.get(1).filter(|v| !v.is_null()))?,
            // indices of the bag items engine.better holds for (catalog.upgrades)
            "better_set" => {
                json!(self.upgrade_indices()?)
            }
            // panels.compare's trial: team ATK against the frontier boss, with
            // hero h wearing `item` when given
            "trial" => {
                let h = arg_i(args, 0)?;
                let team_ids = self.ints("team")?;
                let mut team = vec![];
                for &x in &team_ids {
                    team.push(if x >= 0 {
                        let item = if x == h { args.get(1).filter(|v| !v.is_null()) } else { None };
                        party::profile_with(&party::plain(&self.g), self.data, x as usize, item)?
                    } else {
                        party::blank()
                    });
                }
                party::synergy(&mut team, self.data)?;
                let eff = self.effective(self.int("frontier")?)?;
                let mut snap = party::battle(&team, self.data, eff, true, &Value::Null)?;
                snap["variant"] = json!(0);
                let battle: crate::Battle = need(serde_json::from_value(snap).ok(), "team")?;
                let out = need(serde_json::to_value(need(battle.run(), "fight")?).ok(), "fight")?;
                out["atk"].clone()
            }
            "forge_summary" => json!(self.forge_summary(p, need(args.first(), "argument")?)?),
            "forge_options" => json!(self.forge_options(p, need(args.first(), "argument")?)?),
            "star_status" => json!(self.star_status(p, arg_i(args, 0)? as usize)?),
            "can_star" => json!(self.can_star(p, arg_i(args, 0)?)?),
            "pet_name" => json!(self.pet_name(p, arg_i(args, 0)? as usize)?),
            "badge" => json!(self.badge(p, arg_s(args, 0)?)?),
            "claimed" => json!(self.claimed(arg_s(args, 0)?, &p.today)?),
            "badges" => json!(self.badges()?),
            "star_details" => json!(self.star_details(p, arg_i(args, 0)?)?),
            "daily_details" => json!(self.daily_details(p, arg_i(args, 0)?)?),
            "album_progress" => json!(self.album_progress(p)?),
            "omni_label" => json!(self.omni_label()?),
            "party_info" => json!(self.party_info(p, arg_i(args, 0)? as usize)?),
            "quest" => json!(self.quest()?),
            // engine.activity_team(g, mode)
            "activity_team" => {
                let (view, _) = self.group_map(arg_i(args, 0)? as usize)?;
                json!(party::lineup(&view, self.data)?)
            }
            // what progress.ascend_page reads for hero h
            "ascend_info" => {
                let h = arg_i(args, 0)? as usize;
                let c = self.ascend_cost(h)?;
                let missing = self.missing(h, &c)?;
                json!({
                    "level": c.level, "star": c.star, "kind": c.kind, "shards": c.shards, "mark": c.mark,
                    "gems": c.gems, "gold": c.gold, "seal": [c.seal.0, c.seal.1, c.seal.2], "stage": [c.stage.0, c.stage.1],
                    "cleared": self.cleared(c.stage.0)?, "shards_of": self.shards_of(h)?, "hold_cap": self.hold_cap(h)?,
                    "element": self.element(h)?, "level_progress": self.level_progress(h)?, "waiting": self.waiting(h)?,
                    "missing": missing,
                })
            }
            // kits.state, slots, ids and skill_state for the skill page
            "skill_info" => {
                let h = arg_i(args, 0)? as usize;
                let ids = self.skill_ids(p, h)?;
                let mut names = vec![];
                let mut states = vec![];
                for sid in &ids {
                    names.push(self.skill_data(p, h, sid)?["name"].clone());
                    states.push(self.skill_state(p, h, sid)?);
                }
                let (a, b) = self.slots(h)?;
                json!({
                    "ids": ids, "names": names, "states": states, "room": [a, b],
                    "act": self.kit_list(h, "act")?, "pas": self.kit_list(h, "pas")?,
                })
            }
            "big" => json!(Self::big(arg_i(args, 0)?)),
            // kits.describe, progress.skill_preview, kits.level/cap/reborn and the picked branches
            "kit_state" => {
                let (h, sid) = (arg_i(args, 0)? as usize, arg_s(args, 1)?);
                let level = self.skill_level(h, sid)?;
                json!({
                    "describe": self.describe(p, h, sid, false)?,
                    "preview": self.describe(p, h, sid, true)?,
                    "level": level,
                    "cap": self.skill_cap(h, sid.starts_with('a'))?,
                    "reborn": self.kit_reborn(h)?,
                    "picks": self.picks_of(h, sid, 4)?,
                })
            }
            "pet_gains" => {
                let n = need(self.g.get("pets").and_then(Value::as_array), "pets")?.len();
                json!((0..n).map(|k| self.pet_gain(k)).collect::<Step<Vec<_>>>()?)
            }
            "skin_price" => {
                let id = need(args.first(), "argument")?;
                json!(self.shop()?.iter().find(|g| g.kind == "skin" && &g.what == id).map(|g| g.price))
            }
            "kit_free" => json!(self.free(arg_i(args, 0)? as usize)?),
            "stock" => json!(self.stock(p)?),
            "active" => self.active_tuple(p, arg_i(args, 0)? as usize, arg_s(args, 1)?)?,
            _ => return Err("unknown helper"),
        })
    }

    fn upgrade_indices(&self) -> Step<Vec<usize>> {
        let bag = need(self.g.get("bag").and_then(Value::as_array), "bag")?;
        let mut ratings = std::collections::HashMap::new();
        let mut out = Vec::new();
        for (n, item) in bag.iter().enumerate() {
            let h = super::field(item, 0)?;
            if self.owns(h)? && self.can_wear(item)? && self.beats_equipped(h as usize, item, &mut ratings)? {
                out.push(n);
            }
        }
        Ok(out)
    }

    /// progress.todo: the few most useful things to do now
    fn todo(&mut self, p: &Pages, steps: usize) -> Step<Vec<String>> {
        let mut out: Vec<String> = vec![];
        let hero = |h: usize| p.hero(h as i64);
        let frontier = self.int("frontier")?;
        if self.truthy("gate") {
            out.push(format!("M → Trận thua: cách qua boss ải {frontier}"));
        } else if self.keys(frontier)? != 0 && !self.truthy("boss") && self.int("best")? < 100 {
            out.push(format!("B đánh boss ải {frontier}"));
        }
        let tally = need(self.g.get("tally").and_then(|t| t.get("chests")), "tally")?.clone();
        let chests_opened = party::truthy(Some(&tally));
        let stock = self.loot_count_of("chests")?;
        let tutorial = self.g.get("tutorial").and_then(Value::as_i64).unwrap_or(0);
        if !chests_opened && stock != 0 && tutorial as usize >= steps {
            out.push("I mở kho → 3 mở hết → E tự mặc".into());
        }
        if let Some((h, _, done, goal)) = self.quest()? {
            let sora = need(p.t["hero"].as_array().and_then(|a| a.iter().position(|n| n == "Sora")), "hero")?;
            if done < goal && h == sora {
                out.push(format!("M → Thành tựu · {} {done}/{goal} quái", hero(h)?));
            }
        }
        let team = self.ints("team")?;
        if let Some(&h) = team.iter().find(|&&h| h >= 0 && self.waiting(h as usize).unwrap_or(false)) {
            let h = h as usize;
            let lack = self.missing(h, &self.milestone(h)?)?;
            let tail = match lack.first() {
                Some(first) => format!(" · thiếu {first}"),
                None => " · đủ nguyên liệu".into(),
            };
            out.insert(0, format!("● {} chờ đột phá Lv{} · H → P{tail}", hero(h)?, self.gate(h)?));
        }
        let pending = self.loot_count_of("pending")?;
        if pending != 0 {
            out.push(format!("C nhận {pending} rương"));
        }
        if chests_opened && stock != 0 {
            let total: i64 = need(self.g.get("chests").and_then(Value::as_object), "chests")?.values().map(|v| v.as_i64().unwrap_or(0)).sum();
            out.push(format!("I mở {total} rương"));
        }
        let up = self.upgrade_indices()?.len();
        if up != 0 {
            out.push(format!("E mặc {up} món tốt hơn"));
        }
        let kit_auto = self.g.get("kit_auto").is_none_or(|v| party::truthy(Some(v)));
        if !kit_auto && team.iter().any(|&h| h >= 0 && self.free(h as usize).unwrap_or(0) > 0) {
            out.push("K cộng điểm kỹ năng".into());
        }
        let done = self.daily_done(p)?;
        if done < 3 {
            out.push(format!("Boss ngày {done}/3"));
        }
        if !self.g.contains_key("stones") {
            self.g.insert("stones".into(), json!([0, 0, 0, 0]));
        }
        if party::truthy(self.g["stones"].get(2)) {
            out.push("U thăng phẩm đồ".into());
        }
        let coins = self.int("coins")?;
        if coins != 0 {
            out.push(format!("Vòng quay ({coins} xu)"));
        }
        if self.ready(p, "quest")? {
            out.insert(0, "M → Thành tựu · Nhận tướng".into());
        }
        Ok(out)
    }

    /// engine.loot_count of g["pending"] or of g itself
    fn loot_count_of(&self, key: &str) -> Step<i64> {
        let holder = if key == "pending" { need(self.g.get("pending"), "pending")?.clone() } else { Value::Object(self.g.clone()) };
        crate::view::Views::loot_count(&holder)
    }
}

impl Game<'_> {
    /// progress.badge
    fn badge(&self, p: &Pages, k: &str) -> Step<&'static str> {
        let fresh = self.g.get("fresh").and_then(Value::as_array).is_some_and(|f| f.iter().any(|x| x.as_str() == Some(k)));
        if fresh {
            return Ok("✦ ");
        }
        if self.claimed(k, &p.today)? || (k == "daily" && self.daily_done(p)? >= 3) {
            return Ok("✓ ");
        }
        let souls = self.int("souls")?;
        let mission = party::truthy(self.g.get("mission"));
        let team = self.ints("team")?;
        let owned = self.ints("owned")?;
        if (k == "legacy" && souls == 0) || (k == "trip" && !mission && owned.iter().all(|h| team.contains(h))) {
            return Ok("× ");
        }
        if k == "ruins" && party::truthy(self.g.get("dungeon")) {
            return Ok("▶ ");
        }
        if k == "legacy" {
            let legacy = self.ints("legacy")?;
            if souls > legacy.iter().sum::<i64>() && legacy.iter().min().is_some_and(|&m| m < 4) {
                return Ok("● ");
            }
        }
        Ok(if self.ready(p, k)? { "● " } else { "  " })
    }

    /// events.star_details
    fn star_details(&self, p: &Pages, h: i64) -> Step<Vec<String>> {
        let ev = &p.t["events"];
        let max = need(ev["max_stars"].as_i64(), "tables")?;
        let shards_need = need(ev["shards"].as_i64(), "tables")?;
        let hu = h as usize;
        let n = self.at("stars", hu)?;
        let name = p.hero(h)?;
        if n >= max {
            return Ok(vec![format!("{name} đã đạt {max}★   ·   +{}% ATK và HP", n * 5)]);
        }
        let a = party::profile(&party::plain(&self.g), self.data, hu)?;
        let mut preview = self.g.clone();
        preview.remove("_catalog");
        if let Some(stars) = preview.get_mut("stars").and_then(|s| s.get_mut(hu)) {
            *stars = json!(n + 1);
        }
        let b = party::profile(&party::plain(&preview), self.data, hu)?;
        let missing = shards_need - self.at("shards", hu)?;
        let num = |u: &Value, i: usize| u[i].as_i64().unwrap_or(0);
        Ok(vec![
            format!("{name}    {n}★ → {}★    {}", n + 1, if missing > 0 { format!("Thiếu {missing} mảnh") } else { format!("Dùng {shards_need} mảnh") }),
            format!("ATK {} → {}     HP {} → {}", super::commas(num(&a, 1)), super::commas(num(&b, 1)), super::commas(num(&a, 2)), super::commas(num(&b, 2))),
            format!("Mỗi sao cộng 5% ATK và HP cho riêng tướng này. Tối đa {max} sao, giữ khi chuyển sinh."),
            "Mảnh riêng: Viễn chinh, Vòng quay, Cửa hàng xu. Mảnh vạn năng cho đột phá: Boss ngày, Tháp mỗi 10 tầng, boss mốc 10, Boss tuần, đổi bụi.".into(),
            format!("Đang có {} mảnh vạn năng · không dùng để tăng sao.", crate::pyjson::py_str(self.g.get("omni").unwrap_or(&Value::Null))),
        ])
    }
}
