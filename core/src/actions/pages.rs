//! The activity panels and side views the web adapter shows: progress.rows for
//! every page of the activity menu (with events.rows, endgame.options,
//! daily.rows, tactics.options/tree, journey.options), progress.ready, the
//! skill and breakthrough details, forge.summary/options.
//!
//! Every line is the Python text; tests/test_native_mobile.py compares them.
//! Two pages write like Python does when drawn: the tower settles its season and
//! the rune bag is sorted best first.
use super::{commas, field, item_meta, need, Game, Step};
use crate::party;
use crate::progress::Milestone;
use crate::pyjson::{float_repr, fmt_g, py_str};
use serde_json::{json, Map, Value};

/// The page tables (core/data/tables.json "pages") and the calendar.
pub(crate) struct Pages<'a> {
    pub t: &'a Value,
    pub today: String,
    pub monday: String,
    pub now: f64,
    /// events.week(): label, featured skin ids, weekly title
    pub week: (String, Vec<Value>, Value),
    /// events.CURSOR["j"]: the selected row some pages describe (0 on the web)
    pub cursor: std::cell::Cell<i64>,
}

pub(crate) type Rows = (String, Vec<String>, Vec<String>);

pub(crate) fn ljust(s: &str, n: usize) -> String {
    let len = s.chars().count();
    if len >= n { s.to_string() } else { format!("{s}{}", " ".repeat(n - len)) }
}
pub(crate) fn rjust(s: &str, n: usize) -> String {
    let len = s.chars().count();
    if len >= n { s.to_string() } else { format!("{}{s}", " ".repeat(n - len)) }
}
fn st(v: &Value) -> Step<&str> {
    need(v.as_str(), "text")
}
fn num(v: &Value) -> Step<i64> {
    need(v.as_i64(), "number")
}
fn uidx(v: &Value) -> Step<usize> {
    need(v.as_u64().map(|x| x as usize), "index")
}
fn get_or_zero(m: Option<&Value>, k: &str) -> Step<i64> {
    match m.and_then(|m| m.get(k)) {
        None => Ok(0),
        Some(v) => num(v),
    }
}
/// format(x, ",") for an int or a float, as Python prints it.
pub(crate) fn py_commas(v: &Value) -> Step<String> {
    if let Some(i) = v.as_i64() {
        return Ok(commas(i));
    }
    let x = need(v.as_f64(), "number")?;
    let r = need(float_repr(x), "number")?;
    if r.contains('e') || r.contains("inf") || r.contains("nan") {
        return Ok(r);
    }
    let (sign, body) = r.strip_prefix('-').map_or(("", r.as_str()), |b| ("-", b));
    let (int, frac) = body.split_once('.').unwrap_or((body, ""));
    let n: i64 = need(int.parse().ok(), "number")?;
    Ok(format!("{sign}{}.{frac}", commas(n)))
}
/// round(x) of Python for a float, to an int.
pub(crate) fn pround(x: f64) -> i64 {
    x.round_ties_even() as i64
}
/// "{:.0%}"
pub(crate) fn pct0(x: f64) -> String {
    format!("{:.0}%", x * 100.)
}
fn stars(n: i64, top: i64) -> String {
    format!("{}{}", "★".repeat(n.max(0) as usize), "☆".repeat((top - n).max(0) as usize))
}

impl<'a> Pages<'a> {
    fn strs(&self, k: &str) -> Step<Vec<&'a str>> {
        need(self.t[k].as_array(), "tables")?.iter().map(st).collect()
    }
    pub fn hero(&self, h: i64) -> Step<&'a str> {
        st(need(self.t["hero"].get(h as usize), "hero")?)
    }
    pub fn label(&self, k: &str) -> Step<&'a str> {
        let pages = need(self.t["pages"].as_array(), "tables")?;
        let i = need(pages.iter().position(|p| p == k), "page")?;
        st(&self.t["modes"][i])
    }
    pub fn boss_name(&self, s: i64) -> Step<String> {
        let base = st(&self.t["monster"][((s - 1).div_euclid(10)).rem_euclid(10) as usize])?;
        let k = (s - 1).rem_euclid(10);
        Ok(if k == 9 { format!("Chúa Tể {base}") } else { format!("{base} {}", st(&self.t["boss_title"][k as usize])?) })
    }
    pub fn boss_trait(&self, s: i64) -> Step<&'a str> {
        st(&self.t["traits"][(s - 1).rem_euclid(10) as usize])
    }
    fn stone_odds(&self, s: i64) -> Step<Vec<f64>> {
        let rates = need(self.t["stone_rate"].as_array(), "tables")?;
        let from = need(self.t["stone_from"].as_array(), "tables")?;
        rates
            .iter()
            .zip(from)
            .map(|(r, f)| Ok(if s >= num(f)? { need(r.as_f64(), "rate")? * (0.5 + s as f64 / 100.) } else { 0. }))
            .collect()
    }
    pub fn zone(&self, z: i64) -> Step<&'a str> {
        st(&self.t["zone"][z.rem_euclid(10) as usize])
    }
}

impl Game<'_> {
    fn gv(&self, k: &str) -> Step<&Value> {
        need(self.g.get(k), "missing")
    }
    fn owned_sorted(&self) -> Step<Vec<i64>> {
        let mut o = self.ints("owned")?;
        o.sort_unstable();
        Ok(o)
    }

    /// onboard.available
    pub(crate) fn available(&self, p: &Pages, page: &str) -> Step<bool> {
        Ok(match page {
            "difficulty" | "apex" => self.int("unlocked")? >= 1,
            "legacy" => party::truthy(self.g.get("souls")),
            "loss" => party::truthy(self.g.get("loss")),
            _ => self.int("record")? >= get_or_zero(Some(&p.t["open_at"]), page)?,
        })
    }
    /// progress.menu_of
    pub(crate) fn menu_of(&self, p: &Pages) -> Step<Vec<String>> {
        let mut out = vec![];
        for m in p.strs("menu")? {
            if self.available(p, m)? {
                out.push(m.to_string());
            }
        }
        Ok(out)
    }

    /// engine.keys(g, s)
    fn keys_at(&self, s: i64) -> Step<i64> {
        get_or_zero(self.g.get("keys"), &s.to_string())
    }

    /// engine.appearance
    pub(crate) fn appearance(&self, h: i64) -> Value {
        if let Some(v) = self.g.get("appearance").and_then(|a| a.get(h.to_string())) {
            return v.clone();
        }
        self.g.get("skin").and_then(|s| s.get(h as usize)).cloned().unwrap_or(Value::Null)
    }

    // ------------------------------------------------------------ daily tasks
    fn task_state(&self, p: &Pages, weekly: bool) -> Map<String, Value> {
        let state = self.g.get(if weekly { "week_tasks" } else { "tasks" }).and_then(Value::as_object);
        let want = if weekly { &p.monday } else { &p.today };
        match state {
            Some(s) if s.get("day").and_then(Value::as_str) == Some(want.as_str()) => s.clone(),
            _ => Map::new(),
        }
    }
    fn task_score(&self, state: &Map<String, Value>) -> Step<i64> {
        let ev = self.ev()?;
        let mut n = 0;
        for (key, _, goal, _) in &ev.tasks {
            if get_or_zero(Some(&Value::Object(state.clone())), key)? >= *goal {
                n += 1;
            }
        }
        Ok(20 * n)
    }
    /// daily.task_rows
    fn task_rows(&self, p: &Pages, page: &str) -> Step<Vec<(String, bool)>> {
        let weekly = page == "weekly";
        let state = self.task_state(p, weekly);
        let ev = self.ev()?;
        let claimed = state.get("claimed").and_then(Value::as_array).cloned().unwrap_or_default();
        let sv = Value::Object(state.clone());
        let mut rows = vec![];
        let list = if weekly { &ev.week_tasks } else { &ev.tasks };
        for (key, label, goal, dust) in list {
            rows.push((key.clone(), label.clone(), get_or_zero(Some(&sv), key)?, *goal, *dust, "bụi".to_string()));
        }
        if !weekly {
            let total = self.task_score(&state)?;
            for (goal, _field, qty, name) in &ev.milestones {
                rows.push((format!("bonus{goal}"), format!("★ Mốc {goal} điểm"), total, *goal, *qty, name.clone()));
            }
        }
        Ok(rows
            .into_iter()
            .map(|(key, label, count, goal, qty, name)| {
                let done = claimed.iter().any(|c| c.as_str() == Some(key.as_str()));
                let mark = if done { "✓ Đã nhận".to_string() } else if count >= goal { "● Nhận".to_string() } else { format!("{count}/{goal}") };
                (format!("{label} · {mark} · {qty} {name}"), count >= goal && !done)
            })
            .collect())
    }

    // ------------------------------------------------------------ party info
    /// engine.group(g, mode) as a dict, and whether a saved set applied.
    pub(crate) fn group_map(&self, mode: usize) -> Step<(Map<String, Value>, bool)> {
        let view = party::group(&self.g, mode)?;
        let over = view.overrides().clone();
        let applied = !over.is_empty();
        let mut m = self.g.clone();
        for (k, v) in over {
            m.insert(k, v);
        }
        Ok((m, applied))
    }
    /// engine.team_cp(g)
    pub(crate) fn team_cp_of(&self, g: &Map<String, Value>) -> Step<i64> {
        let team = party::lineup(g, self.data)?;
        let mut sum = 0;
        for u in &team {
            sum += pround(10. * party::rating(u)?);
        }
        Ok(sum)
    }
    /// endgame.party_info
    pub(crate) fn party_info(&self, p: &Pages, mode: usize) -> Step<String> {
        let (view, applied) = self.group_map(mode)?;
        let sets = &p.t["endgame"]["sets"];
        let mut source = if applied { st(&sets[mode])?.to_string() } else { "chính".to_string() };
        if !applied && self.truthy("auto_sets") && party::truthy(self.gv("presets")?.get(mode)) {
            source += " (tướng lưu đang đi xa)";
        }
        let mut names = vec![];
        for h in need(view.get("team").and_then(Value::as_array), "team")? {
            let h = num(h)?;
            if h >= 0 {
                names.push(p.hero(h)?);
            }
        }
        Ok(format!("Đội {source} · {} · LC {}", names.join(" · "), commas(self.team_cp_of(&view)?)))
    }

    // ------------------------------------------------------------ rows
    /// progress.rows(g, m, h)
    pub(crate) fn rows(&mut self, p: &Pages, m: &str, h: i64) -> Step<Rows> {
        let hint = |k: &str| -> Step<String> { Ok(st(&p.t["hints"][k])?.to_string()) };
        match m {
            "tasks" | "weekly" => {
                let title = if m == "tasks" {
                    let state = self.task_state(p, false);
                    format!("Nhiệm vụ ngày · {}/{} điểm", self.task_score(&state)?, 20 * self.ev()?.tasks.len())
                } else {
                    format!("Nhiệm vụ tuần · từ {}", p.monday)
                };
                let opts = self.task_rows(p, m)?.into_iter().map(|(t, _)| t).collect();
                return Ok((title, opts, vec![hint(m)?, "Enter nhận từng phần thưởng.".into()]));
            }
            "orders" => return self.orders_rows(p, h),
            "legacy" => return self.tree_rows(p),
            "loss" => return self.loss_rows(p),
            "album" => return self.album_rows(p),
            "stage" => return self.stage_rows(p),
            _ => {}
        }
        if p.t["events"]["pages"].get(m).is_some() {
            return self.event_rows(p, m, h);
        }
        if let Some(title) = p.t["endgame"]["pages"].get(m) {
            let (opts, desc) = self.end_options(p, m)?;
            return Ok((st(title)?.to_string(), opts, desc));
        }
        match m {
            "skill" => self.skill_rows(p, h),
            "pets" => self.pet_rows(p),
            "trip" => self.trip_rows(p, h),
            "daily" => {
                let n = self.daily_done(p)?;
                let (title, opts, notes) = self.daily_rows(p, n.min(2))?;
                let mut desc = vec![self.party_info(p, 1)?];
                desc.extend(notes);
                Ok((title, opts, desc))
            }
            "tower" => self.tower_rows(p),
            "book" => self.book_rows(p),
            "ascend" => self.ascend_rows(p),
            "dungeon" => self.dungeon_rows(p),
            "runebag" => self.rune_rows(p),
            "apex" => self.apex_rows(p),
            _ => Err("page"),
        }
    }

    fn orders_rows(&self, p: &Pages, h: i64) -> Step<Rows> {
        let tac = &p.t["tactics"];
        let order = self.g.get("orders").and_then(|o| o.get(h.to_string())).and_then(Value::as_object);
        let ov = order.map(|o| Value::Object(o.clone()));
        let mut opts = vec![format!("Vị trí · {}", st(&tac["rows"][get_or_zero(ov.as_ref(), "row")? as usize])?)];
        for sid in self.kit_list(h as usize, "act")?.clone() {
            let sid = st(&sid)?;
            let name = self.skill(h as usize, sid)?.name;
            opts.push(format!("{name} · {}", st(&tac["rules"][get_or_zero(ov.as_ref(), sid)? as usize])?));
        }
        Ok((
            format!("Chiến thuật · {}", p.hero(h)?),
            opts,
            vec![
                "← → đổi tướng · Enter đổi lựa chọn. Áp dụng từ trận sau.".into(),
                "Địch thường nhắm hàng trước. Khiêu khích và đòn xuyên hàng có thể đổi mục tiêu.".into(),
                "Khi đủ năng lượng, chiêu đúng điều kiện được ưu tiên theo thứ tự lắp. Các chiêu luân phiên dùng sau.".into(),
                "Hai hệ khác nhau trong 2 giây trên cùng mục tiêu gây cộng hưởng. Lửa + Băng tăng 35% ST, Lửa + Sét xuyên 20 giáp, Băng + Sét làm chậm.".into(),
                "Bộ 4 món · Sao băng +25% ST khi địch ≤30% HP. Rễ cổ giảm 10% ST cho đồng đội. Gió lốc +25% năng lượng.".into(),
            ],
        ))
    }

    fn tree_rows(&self, p: &Pages) -> Step<Rows> {
        let ranks = self.ints("legacy")?;
        let souls = self.int("souls")?;
        let free = souls - ranks.iter().sum::<i64>();
        let branches = need(p.t["tactics"]["branches"].as_array(), "tables")?;
        let mut opts = vec![];
        let mut lines = vec![];
        for (b, &n) in branches.iter().zip(&ranks) {
            let (name, stat, step, text) = (st(&b[0])?, st(&b[1])?, num(&b[2])?, st(&b[4])?);
            opts.push(format!("{name} {n}/4 · {}", if n < 3 { format!("+{step}% {stat}") } else { text.to_string() }));
            lines.push(format!("{name} · +{}% {stat} · {}{text}", n.min(3) * step, if n == 4 { "Đã mở " } else { "Bậc 4 · " }));
        }
        opts.push("Hoàn điểm miễn phí".into());
        let mut desc = vec![
            "Mỗi hồn cho 1 điểm. Phân bổ không làm mất thưởng gốc +5% ATK, HP và vàng.".to_string(),
            "Ba bậc đầu cộng dồn. Bậc 4 mở hiệu ứng riêng cho toàn đội.".to_string(),
        ];
        desc.extend(lines);
        desc.push("Chuyển sinh từ ải 20 để nhận thêm hồn.".into());
        Ok((format!("Cây hồn · {free}/{souls} điểm trống"), opts, desc))
    }

    fn loss_rows(&self, p: &Pages) -> Step<Rows> {
        let r = match self.g.get("loss") {
            Some(r) if party::truthy(Some(r)) => r,
            _ => {
                return Ok(("Trận thua".into(), vec!["Chưa thua boss nào".into()], vec!["Báo cáo trận thua boss gần nhất hiện ở đây.".into()]));
            }
        };
        let mut opts = vec![];
        for row in need(r["heroes"].as_array(), "loss")? {
            let fate = match &row[4] {
                Value::Null => "sống sót".to_string(),
                v => format!("chết lúc {:.1}s", need(v.as_f64(), "loss")?),
            };
            opts.push(format!(
                "{} gây {}  nhận {}  hồi {}  {fate}",
                ljust(p.hero(num(&row[0])?)?, 6),
                rjust(&py_commas(&row[1])?, 11),
                rjust(&py_commas(&row[2])?, 9),
                rjust(&py_commas(&row[3])?, 9),
            ));
        }
        opts.push(format!("Đánh lại {} (ải {})", py_str(&r["name"]), py_str(&r["stage"])));
        let mut desc = vec!["Gợi ý:".to_string()];
        for t in need(r["tips"].as_array(), "loss")? {
            desc.push(format!("• {}", py_str(t)));
        }
        desc.push(py_str(&r["trait"]));
        Ok((
            format!(
                "Trận thua • {} ải {} • {} sau {}s • boss còn {}% HP",
                py_str(&r["name"]), py_str(&r["stage"]), py_str(&r["reason"]), py_str(&r["at"]), py_str(&r["left"])
            ),
            opts,
            desc,
        ))
    }

    /// talents.album_progress
    pub(crate) fn album_progress(&self, p: &Pages) -> Step<Vec<(i64, i64)>> {
        let totals = need(p.t["album_totals"].as_array(), "tables")?;
        let mut seen: Vec<String> = vec![];
        if let Some(a) = self.g.get("album").and_then(Value::as_array) {
            for v in a {
                let k = py_str(v);
                if !seen.contains(&k) {
                    seen.push(k);
                }
            }
        }
        let codex = self.g.get("codex").and_then(Value::as_object);
        let monsters = codex.map_or(0, |c| c.values().filter(|v| v.as_f64().is_some_and(|x| x >= 500.)).count()) as i64;
        let pets = self.g.get("pets").and_then(Value::as_array).map_or(0, |a| a.iter().filter(|v| party::truthy(Some(v))).count()) as i64;
        let skins = self.g.get("skins").and_then(Value::as_array).map_or(0, Vec::len) as i64;
        let record = self.g.get("record").and_then(Value::as_i64).unwrap_or(0).min(100);
        Ok(vec![
            (seen.len() as i64, num(&totals[0])?),
            (monsters, num(&totals[1])?),
            (record, num(&totals[2])?),
            (pets, num(&totals[3])?),
            (skins, num(&totals[4])?),
        ])
    }
    fn album_rows(&self, p: &Pages) -> Step<Rows> {
        let albums = need(p.t["albums"].as_array(), "tables")?;
        let progress = self.album_progress(p)?;
        let mut bonus: Vec<(String, i64)> = vec![];
        for (a, &(have, total)) in albums.iter().zip(&progress) {
            let share = if total != 0 { have as f64 / total as f64 } else { 0. };
            let tiers = need(a[2].as_array(), "tables")?;
            let cuts = [1., 0.5, 0.25];
            let mut gain = 0;
            for (t, cut) in tiers.iter().rev().zip(cuts) {
                if share >= cut {
                    gain = num(t)?;
                    break;
                }
            }
            let stat = st(&a[1])?.to_string();
            match bonus.iter_mut().find(|(k, _)| *k == stat) {
                Some(b) => b.1 += gain,
                None => bonus.push((stat, gain)),
            }
        }
        let mut opts = vec![];
        for (a, &(have, total)) in albums.iter().zip(&progress) {
            let stat = st(&a[1])?;
            let b = bonus.iter().find(|(k, _)| k == stat).map_or(0, |b| b.1);
            opts.push(format!(
                "{} {}/{}  +{b}% {}",
                ljust(st(&a[0])?, 9),
                rjust(&have.to_string(), 3),
                ljust(&total.to_string(), 3),
                st(&p.t["stat"][stat])?
            ));
        }
        Ok(("Sưu tập · Album  ↔  Đồ đặc trưng".into(), opts, vec![]))
    }

    fn stage_rows(&self, p: &Pages) -> Step<Rows> {
        let pin = self.g.get("pin").cloned().unwrap_or(Value::Null);
        let priority = st(&p.t["priority"][self.int("priority")? as usize])?;
        let mut opts = vec![format!("{}Tự động • theo ưu tiên {priority}", if party::truthy(Some(&pin)) { "  " } else { "◆ " })];
        let (best, stage, boss) = (self.int("best")?, self.int("stage")?, self.truthy("boss"));
        let icons = need(p.t["stone_icon"].as_array(), "tables")?;
        let mut s = self.int("frontier")?;
        while s > 0 {
            let trait_ = p.boss_trait(s)?;
            let head = trait_.split(':').next().unwrap_or("");
            let keys = self.keys_at(s)?;
            let mut tag = ljust(head, 12);
            if s > best {
                tag += "boss chưa hạ";
            }
            if keys != 0 {
                tag += &format!("  ⚷×{keys} → B đánh {}", p.boss_name(s)?);
            }
            let here = if s == stage && !boss { " ← đang đánh" } else { "" };
            let odds = p.stone_odds(s)?;
            tag += "  ";
            for (k, o) in odds.iter().enumerate().take(4) {
                if *o != 0. {
                    tag += st(&icons[k])?;
                }
            }
            let mark = if pin.as_i64() == Some(s) || pin.as_f64() == Some(s as f64) { "◆ " } else { "  " };
            opts.push(format!("{mark}Ải {} {} {tag}{here}", ljust(&s.to_string(), 3), ljust(p.zone((s - 1).div_euclid(10))?, 11)));
            s -= 1;
        }
        Ok((
            "Chọn ải farm".into(),
            opts,
            vec![
                "Ải quá khó thì chọn ải thấp hơn để farm. Thua ở ải đã chọn thì đội tự lùi 1 ải.".into(),
                "Enter chọn ải farm • B dùng chìa của ải đang chọn để đánh boss ải đó.".into(),
                "Mỗi ải rơi chìa riêng (0,1%/quái). Thua boss không mất chìa.".into(),
                "Đá: ◆ đổi dòng (mọi ải) ◈ khóa dòng (từ ải 30) ⬙ thăng phẩm (từ ải 50) ✧ tinh luyện (boss ải chẵn chục, boss ngày) • ải cao rơi nhiều hơn".into(),
            ],
        ))
    }

    // ------------------------------------------------------------ pets, trips
    pub(crate) fn pet_gain(&self, k: usize) -> Step<i64> {
        let n = self.at("pets", k)?;
        let steps = [3, 5, 2, 1, 1, 3, 4, 4, 3];
        let step = *need(steps.get(k), "pet")?;
        let companion = self.int("pet")? == k as i64;
        if !companion && n < 10 {
            return Ok(n * step);
        }
        Ok(pround(n as f64 * step as f64 * if companion { 1.5 } else { 1. } * if n >= 10 { 1.5 } else { 1. }))
    }
    pub(crate) fn pet_name<'p>(&self, p: &Pages<'p>, k: usize) -> Step<&'p str> {
        let n = self.at("pets", k)?;
        st(&p.t[if n >= 10 { "evolved" } else { "pets" }][k])
    }
    fn pet_rows(&self, p: &Pages) -> Step<Rows> {
        let pets = self.ints("pets")?;
        let pet = self.int("pet")?;
        let wheel = need(p.t["pet_wheel"].as_array(), "tables")?;
        let mut opts = vec![];
        for (i, &n) in pets.iter().enumerate() {
            let cost = if n == 0 && wheel.iter().any(|w| w.as_i64() == Some(i as i64)) {
                "✦ chỉ ở Vòng quay".to_string()
            } else if n >= 10 {
                if pet == i as i64 { "TIẾN HÓA" } else { "Chọn" }.to_string()
            } else if n != 0 && i as i64 != pet {
                "Chọn".to_string()
            } else {
                format!("{} bụi", (n + 1) * 4)
            };
            opts.push(format!(
                "{}{}{} Lv{} +{}% {} {cost}",
                if i as i64 == pet { "◆ " } else { "  " },
                if n >= 10 { "✦" } else { " " },
                ljust(self.pet_name(p, i)?, 12),
                ljust(&n.to_string(), 2),
                rjust(&self.pet_gain(i)?.to_string(), 2),
                ljust(st(&p.t["pet_name"][i])?, 11),
            ));
        }
        let at = (p.cursor.get().max(0) as usize).min(pets.len().saturating_sub(1));
        let evolved = pets[at] >= 10;
        let look = &p.t[if evolved { "pet_evolved" } else { "pet_sprite" }][at];
        let next = if evolved {
            "đã tiến hóa ✦ bonus ×1,5".to_string()
        } else {
            format!("Lv10 tiến hóa thành {}", st(&p.t["evolved"][at])?)
        };
        Ok((
            "Thú đồng hành".into(),
            opts,
            vec![
                format!("      {}", st(&look[0])?),
                format!("      {}      {} • {next}", st(&look[1])?, self.pet_name(p, at)?),
                "Sưu tầm là có chỉ số; thú đồng hành (◆) cộng ×1,5 và theo đội ra trận.".into(),
                "Mèo vàng +vàng, Cú tuyết +EXP, Sóc kho báu +rương • Enter nhận / chọn / nâng.".into(),
            ],
        ))
    }
    fn route_bar(p: &Pages, route: usize, seconds: f64) -> Step<String> {
        let r = &p.t["routes"][route];
        let total = num(&r[1])? as f64 * 60.;
        let done = ((24. * (total - seconds) / total).trunc() as i64).clamp(0, 24) as usize;
        Ok(format!("Trại  {}◆{}  {}", "━".repeat(done), "┄".repeat(24 - done), st(&r[0])?))
    }
    fn trip_rows(&self, p: &Pages, h: i64) -> Step<Rows> {
        let mission = self.gv("mission")?;
        if party::truthy(Some(mission)) {
            let who = num(&mission[0])?;
            let seconds = need(mission[1].as_f64(), "mission")?;
            let route = uidx(&mission[2])?;
            let state = if seconds != 0. { format!("còn {}s", seconds.trunc() as i64 + 1) } else { "Enter nhận".into() };
            return Ok((
                "Viễn chinh".into(),
                vec![format!("{}  •  {}  •  {state}", p.hero(who)?, st(&p.t["routes"][route][0])?)],
                vec![Self::route_bar(p, route, seconds)?, "Tướng trở về khi nhận thưởng.".into()],
            ));
        }
        let mut opts = vec![];
        for (icon, r) in ["≈", "▲", "◈"].iter().zip(need(p.t["routes"].as_array(), "tables")?) {
            opts.push(format!(
                "{icon}  {}  {} phút  ✦ {} bụi · 1 {}",
                ljust(st(&r[0])?, 10),
                rjust(&num(&r[1])?.to_string(), 3),
                num(&r[3])?,
                st(&p.t["chest"][num(&r[2])? as usize])?
            ));
        }
        let busy = self.ints("team")?.contains(&h);
        Ok((
            format!("Viễn chinh • {}", p.hero(h)?),
            opts,
            vec![
                "← → chọn tướng dự bị. Tính cả thời gian offline.".into(),
                if busy { "Đang ra trận • hãy chọn tướng khác" } else { "Sẵn sàng khởi hành" }.into(),
            ],
        ))
    }

    // ------------------------------------------------------------ daily boss
    pub(crate) fn daily_done(&self, p: &Pages) -> Step<i64> {
        if self.g.get("daily").and_then(Value::as_str) == Some(p.today.as_str()) {
            return get_or_zero(Some(&Value::Object(self.g.clone())), "daily_tier");
        }
        Ok(0)
    }
    /// ascend.today_mark: (element, free day)
    pub(crate) fn mark_today(&self, p: &Pages) -> Step<(i64, bool)> {
        let wd = super::fights::weekday(&p.today)?;
        match &p.t["ascend"]["day_mark"][wd as usize] {
            Value::Null => {}
            v => return Ok((num(v)?, false)),
        }
        if let Some(v) = self.g.get("mark_pick").filter(|v| !v.is_null()) {
            return Ok((num(v)?, true));
        }
        let team: Vec<i64> = self.ints("team")?.into_iter().filter(|&h| h >= 0).collect();
        let pick = match team.first() {
            Some(&h) => self.element(h as usize)? as i64,
            None => 0,
        };
        Ok((pick, true))
    }
    fn daily_key<'p>(&self, p: &Pages<'p>) -> Step<&'p str> {
        let (k, _) = self.mark_today(p)?;
        st(&p.t["daily_foes"][k as usize])
    }
    fn daily_stage_at(&self, p: &Pages, tier: usize) -> Step<i64> {
        let base = if self.effective(1)? > 1 { self.int("best")? } else { self.int("record")? };
        Ok(self.effective(base.max(1))? + num(&p.t["daily"]["tiers"][tier])?)
    }
    fn daily_rows(&self, p: &Pages, selected: i64) -> Step<Rows> {
        let n = self.daily_done(p)?;
        let d = &p.t["daily"];
        let mut opts = vec![];
        for t in 0..3i64 {
            let state = if t < n { "✓ đã hạ" } else if t == n { "← đánh" } else { "🔒 hạ tầng trước" };
            let rolls = num(&d["rolls"][t as usize])?;
            opts.push(format!("Tầng {} • ải {} • {}–{} quà   {state}", t + 1, self.daily_stage_at(p, t as usize)?, rolls, rolls + 2));
        }
        let foe = &p.t["foes"][self.daily_key(p)?];
        Ok((format!("Boss ngày · {} · {n}/3 tầng", st(&foe["name"])?), opts, self.daily_details(p, selected)?))
    }
    pub(crate) fn daily_details(&self, p: &Pages, selected: i64) -> Step<Vec<String>> {
        let s = selected as usize;
        let power = &p.t["daily_power"][s];
        let (hp, atk) = (need(power[0].as_f64(), "tables")?, need(power[1].as_f64(), "tables")?);
        let (k, free) = self.mark_today(p)?;
        let mark = format!(
            "Tinh chất {} ×{} + 3 mảnh vạn năng{}",
            st(&p.t["ascend"]["marks"][k as usize])?,
            selected + 1,
            if free { "   ·   ←→ đổi hệ (hôm nay tự chọn)" } else { "" }
        );
        let foe = &p.t["foes"][self.daily_key(p)?];
        let d = &p.t["daily"];
        let mut lines = vec![format!("{} · {}", st(&foe["name"])?, st(&foe["title"])?), mark];
        lines.push(format!("Tầng {} · HP ×{} · Đòn đánh ×{} so với boss cùng ải.", selected + 1, fmt_g(hp), fmt_g(atk)));
        lines.push("Sau 15 giây đòn đánh mạnh thêm 50%. Ưu tiên sát thương boss.".into());
        let bonus = &d["bonus"][s];
        lines.push(format!(
            "{} bụi + {} quà chắc chắn. Hai lượt thêm độc lập {}% và {}%.",
            25 * (selected + 1),
            num(&d["rolls"][s])?,
            num(&bonus[0])?,
            num(&bonus[1])?
        ));
        lines.push("Mỗi lượt chọn một quà, có thể trùng. Thua được thử lại.".into());
        let segs = need(d["segments"].as_array(), "tables")?;
        let prizes = need(d["prizes"].as_array(), "tables")?;
        let mut i = 0;
        while i < prizes.len() {
            let mut parts = vec![];
            for k in i..(i + 3).min(prizes.len()).min(segs.len()) {
                parts.push(format!("{} {}%", st(&segs[k][1])?, num(&prizes[k][0])?));
            }
            lines.push(parts.join(" · "));
            i += 3;
        }
        lines.push("Trùng danh hiệu đổi thành đồ Huyền thoại. Thú tối đa đổi 120 bụi. L xem lịch sử.".into());
        lines.push("Tinh chất: T2 Lửa · T3 Băng · T4 Sét · T5 Thánh · T6, T7, CN tự chọn.".into());
        Ok(lines)
    }

    // ------------------------------------------------------------ tower
    pub(crate) fn tower_sweep(&self, p: &Pages) -> Step<i64> {
        let top = self.effective(self.int("record")?.max(1))?;
        let power = need(p.t["endgame"]["tower_power"].as_f64(), "tables")?;
        Ok((0.7 * top as f64 / power).trunc() as i64)
    }
    fn season_left(&self, p: &Pages) -> Step<i64> {
        let start = match self.g.get("tower_season").and_then(Value::as_str) {
            Some(s) if !s.is_empty() => s.to_string(),
            _ => p.today.clone(),
        };
        let days = super::fights::ordinal(&p.today)? - super::fights::ordinal(&start)?;
        Ok((num(&p.t["endgame"]["season"])? - days).max(0))
    }
    fn tower_rows(&mut self, p: &Pages) -> Step<Rows> {
        self.tower_season(&p.today)?;
        let floor = self.int("tower")? + 1;
        let variant = (floor * 31 + self.int("seed")?).rem_euclid(3);
        let sweep = self.tower_sweep(p)?;
        let eg = &p.t["endgame"];
        let rule = self.tower_rule(floor)?;
        let mark = st(&p.t["ascend"]["marks"][get_or_zero(Some(&eg["theme_mark"]), &rule)? as usize])?;
        let power = need(eg["tower_power"].as_f64(), "tables")?;
        let mut opts: Vec<String> = vec!["Cân bằng".into(), "Phòng thủ · +25% HP, −10% ATK".into(), "Đột kích · +20% ATK, −20% HP".into()];
        opts.push(if floor > 1 { format!("Tập tầng {} · không thưởng", floor - 1) } else { "Tập · chưa qua tầng nào".into() });
        if sweep > self.int("tower")? {
            opts.push(format!("Quét nhanh tới tầng {sweep} · nhận thưởng, không đánh"));
        }
        Ok((
            format!("Tháp · Tầng {floor} · {} · sức mạnh ải {}", p.boss_name(floor)?, self.tower_stage(floor)?),
            opts,
            vec![
                st(&eg["mods"][variant as usize])?.to_string(),
                p.boss_trait(floor)?.to_string(),
                format!("Thưởng: +3 bụi · mỗi 5 tầng rương Cổ và 1 Tinh chất {mark} · mỗi 10 tầng 5 mảnh vạn năng · mỗi 25 tầng 1 Huy hiệu"),
                format!("Tầng N mạnh như ải N×{}. Tầng ≤ {sweep} quét nhanh được. Thua giữ tầng.", fmt_g(power)),
                format!("Mùa còn {} ngày · hết mùa về tầng 0, thưởng 10 bụi/tầng và 1 mảnh vạn năng/5 tầng.", self.season_left(p)?),
                self.party_info(p, 3)?,
                "Chọn chiến thuật trước trận · Đội AFK không đổi.".into(),
            ],
        ))
    }

    fn book_rows(&self, p: &Pages) -> Step<Rows> {
        let book = self.ints("book")?;
        let heroes = need(p.t["hero"].as_array(), "tables")?;
        let mut opts = vec![];
        for (i, name) in heroes.iter().enumerate() {
            let parts: Vec<String> = (0..3)
                .map(|k| Ok(format!("{}{}", if book.contains(&(i as i64 * 3 + k)) { "◆" } else { "·" }, st(&p.t["book_names"][k as usize][i])?)))
                .collect::<Step<_>>()?;
            opts.push(format!("{}  {}", ljust(st(name)?, 6), parts.join("  ")));
        }
        Ok((format!("Đồ đặc trưng {}/{} · +{}% vàng", book.len(), heroes.len() * 3, 2 * (book.len() / 3)), opts, vec![]))
    }

    fn apex_rows(&self, p: &Pages) -> Step<Rows> {
        if self.int("unlocked")? < 1 {
            return Ok(("Boss ải 100".into(), vec!["Chưa mở".into()], vec!["Phá ải 100 Normal để mở. Boss rơi Hồn Tinh dùng để trùng sinh.".into()]));
        }
        let opts = (0..self.int("unlocked")?.min(4))
            .map(|d| Ok(format!("{} · ải 100 · Hồn Tinh ★{}", st(&p.t["difficulty"][d as usize])?, d + 1)))
            .collect::<Step<_>>()?;
        let done = self.g.get("apex").and_then(Value::as_str) == Some(p.today.as_str());
        Ok((
            format!("Boss ải 100{}", if done { " · đã đánh hôm nay" } else { "" }),
            opts,
            vec![
                "Mỗi ngày một lần, chọn độ khó đã phá. Thua được đánh lại.".into(),
                "Thưởng: 1–2 Hồn Tinh và 1 Huy hiệu Bạch kim cùng sao. Boss tuần thêm 3 Hồn Tinh.".into(),
                self.party_info(p, 1)?,
            ],
        ))
    }

    // ------------------------------------------------------------ dungeons, runes
    pub(crate) fn tickets_left(&self, p: &Pages) -> Step<i64> {
        let t = self.gv("tickets")?;
        let used = if t[0].as_str() == Some(p.today.as_str()) { num(&t[1])? } else { 0 };
        Ok(num(&p.t["runes"]["tickets"])? - used)
    }
    fn floor_stage(&self, floor: i64) -> Step<i64> {
        self.effective(10 * floor)
    }
    fn dungeon_rows(&self, p: &Pages) -> Step<Rows> {
        let tab = self.int("dungeon_tab")? as usize;
        let best = self.at("dungeon_best", tab)?;
        let floors = num(&p.t["runes"]["floors"])?;
        let mut opts = vec![];
        for f in 1..=floors {
            let state = if f <= best { "✓ Enter quét" } else if f == best + 1 { "← đánh" } else { "khóa" };
            opts.push(format!("Tầng {} · sức mạnh ải {}   {state}", rjust(&f.to_string(), 2), rjust(&self.floor_stage(f)?.to_string(), 3)));
        }
        let f = p.cursor.get().clamp(0, floors - 1) + 1;
        let mut drop = if tab == 0 {
            let top = 6.min(1 + f / 2);
            vec![
                format!("Mỗi lượt {}% rơi 1 rune, bậc tới ★{top}{}", 30 + 3 * f, if top == 6 { " (★6 rất hiếm)" } else { "" }),
                if f >= 6 { "Từ tầng 6 có thể rơi Ngộ Đạo: +1–3 cấp chiêu, vượt giới hạn." } else { "Ngộ Đạo (rune kỹ năng) rơi từ tầng 6." }.into(),
            ]
        } else {
            let tier = 3.min((f - 1) / 3);
            let star = (self.int("difficulty")? + 1).min(5);
            vec![
                format!("Mỗi lượt 1–2 Huy hiệu {} ★{star} · {}% thêm 1 Tinh chất ngẫu nhiên", st(&p.t["ascend"]["seals"][tier as usize])?, 25 + 4 * f),
                "Tầng 1–3 Đồng · 4–6 Bạc · 7–9 Vàng · 10 Bạch kim".into(),
            ]
        };
        let foe = &p.t["foes"][st(&p.t["dungeon_foes"][tab])?];
        drop.insert(0, format!("Boss: {} · {}", st(&foe["name"])?, st(&foe["title"])?));
        drop.push("Lần đầu phải thắng tầng. Tầng đã qua được quét nhanh. Thua không mất vé.".into());
        drop.push(self.party_info(p, 1)?);
        Ok((
            format!(
                "{} · Đã qua {best}/{floors} tầng  ·  ←→ đổi hầm  ·  vé {}/{}",
                st(&p.t["runes"]["dungeons"][tab])?,
                self.tickets_left(p)?,
                num(&p.t["runes"]["tickets"])?
            ),
            opts,
            drop,
        ))
    }
    fn rune_rows(&mut self, p: &Pages) -> Step<Rows> {
        let gear = need(self.gear, "tables")?;
        let mut bag = need(self.g.get("rune_bag").and_then(Value::as_array), "rune_bag")?.clone();
        let mut scored = vec![];
        for r in bag.drain(..) {
            scored.push((gear.score(&r, self.compensated)?, r));
        }
        scored.sort_by(|a, b| b.0.total_cmp(&a.0));
        let bag: Vec<Value> = scored.into_iter().map(|(_, r)| r).collect();
        self.g.insert("rune_bag".into(), Value::Array(bag.clone()));
        let mut opts = vec!["Tự khảm rune vào lỗ trống của đội".to_string(), "Phân giải rune ★1–★2 ra bụi".to_string()];
        for r in &bag {
            opts.push(gear.rune_name(r)?);
        }
        if bag.is_empty() {
            opts.push("Túi rune trống · đánh Hầm Rune".into());
        }
        let j = p.cursor.get().min(opts.len() as i64 - 1).max(0) as usize;
        let mut desc = vec![format!("{} rune trong túi · khảm và tháo từng lỗ ở U (Rèn) của món đồ.", bag.len())];
        if j >= 2 && !bag.is_empty() {
            let r = &bag[j - 2];
            let level = num(&r["level"])?;
            let grade = num(&r["grade"])?;
            let (gold, dust) = (1500 * grade * (level + 1), 5 * grade * (level + 1));
            desc.push(if level < num(&p.t["runes"]["max_level"])? {
                format!("Enter cường hóa +{level} → +{}: {} vàng, {dust} bụi", level + 1, commas(gold))
            } else {
                "Đã +10".into()
            });
            desc.push("Mỗi cấp +8% chỉ số chính · +3/+6/+9 một dòng phụ tăng 50%.".into());
        }
        desc.extend([
            "Lỗ theo phẩm: Thường 0 · Tốt 1 · Hiếm 1 · Sử thi 2 · Huyền thoại 3 · Thần thoại 4.".into(),
            format!("Bộ {} rune cùng loại trên 1 tướng: thêm chỉ số của loại đó.", num(&p.t["runes"]["set_size"])?),
        ]);
        Ok(("Rune".into(), opts, desc))
    }

    // ------------------------------------------------------------ events
    fn omni_left(&self, p: &Pages) -> Step<i64> {
        let d = self.gv("omni_day")?;
        let used = if d[0].as_str() == Some(p.today.as_str()) { num(&d[1])? } else { 0 };
        Ok(num(&p.t["events"]["omni_daily"])? - used)
    }
    pub(crate) fn star_status(&self, p: &Pages, h: usize) -> Step<String> {
        let n = self.at("stars", h)?;
        let shards = self.at("shards", h)?;
        let (top, need_) = (num(&p.t["events"]["max_stars"])?, num(&p.t["events"]["shards"])?);
        Ok(if n >= top { "Tối đa".into() } else { format!("{shards}/{need_} mảnh{}", if shards >= need_ { "  ●" } else { "" }) })
    }
    pub(crate) fn can_star(&self, p: &Pages, h: i64) -> Step<bool> {
        let (top, need_) = (num(&p.t["events"]["max_stars"])?, num(&p.t["events"]["shards"])?);
        Ok(self.ints("owned")?.contains(&h) && self.at("stars", h as usize)? < top && self.at("shards", h as usize)? >= need_)
    }
    fn every_skin<'p>(&self, p: &'p Pages, h: i64) -> Step<Vec<&'p Value>> {
        let name = p.hero(h)?;
        Ok(need(p.t["events"]["skins"].as_array(), "tables")?.iter().filter(|s| s["hero"].as_str() == Some(name)).collect())
    }
    fn event_badges(&self) -> Step<Vec<String>> {
        self.badges()
    }
    fn event_rows(&self, p: &Pages, m: &str, h: i64) -> Step<Rows> {
        let ev = &p.t["events"];
        let max = num(&ev["max_stars"])?;
        match m {
            "stars" => {
                let mut opts = vec![];
                for i in self.owned_sorted()? {
                    opts.push(format!("{}  {}   {}", ljust(p.hero(i)?, 6), stars(self.at("stars", i as usize)?, max), self.star_status(p, i as usize)?));
                }
                opts.push(format!(
                    "Đổi {} bụi → 1 mảnh vạn năng   (còn {}/{} lượt hôm nay)",
                    num(&ev["omni_dust"])?,
                    self.omni_left(p)?,
                    num(&ev["omni_daily"])?
                ));
                Ok(("Tăng sao tướng".into(), opts, vec![]))
            }
            "quest" => {
                let Some((hero, text, done, goal)) = self.quest()? else {
                    return Ok(("Thành tựu".into(), vec!["Đã mở mọi tướng thường".into()], vec!["Tướng siêu hiếm chỉ có ở Vòng quay.".into()]));
                };
                let fill = pround(20. * done as f64 / goal as f64).clamp(0, 20) as usize;
                let state = if done >= goal { "Enter nhận thưởng".to_string() } else { format!("{}/{}", commas(done), commas(goal)) };
                let step = num(&self.gv("quest")?["step"])? as usize;
                let quests = &self.ev()?.quests;
                let mut desc = vec![format!("{}{}  {state}", "━".repeat(fill), "·".repeat(20 - fill)), String::new(), "Tiếp theo:".into()];
                for q in quests.iter().skip(step + 1) {
                    desc.push(format!("   {} • {}", q.0, q.3));
                }
                desc.push("Tướng siêu hiếm: Vòng quay.".into());
                Ok((
                    "Thành tựu mở tướng".into(),
                    vec![format!("Mở {} ({}) • {text}", p.hero(hero as i64)?, st(&p.t["role"][hero])?)],
                    desc,
                ))
            }
            "wheel" => {
                let left = num(&ev["pity"])? - self.int("pity")?;
                let owned = self.ints("owned")?;
                let rare: Vec<&str> = self.ev()?.rare.iter().filter(|r| !owned.contains(r)).map(|&r| p.hero(r)).collect::<Step<_>>()?;
                let rare = if rare.is_empty() { "trùng → 10 mảnh".to_string() } else { rare.join(", ") };
                let (label, featured, weekly) = &p.week;
                let skins = need(ev["skins"].as_array(), "tables")?;
                let names: Vec<&str> = featured.iter().map(|k| st(&skins[uidx(k)?]["name"])).collect::<Step<_>>()?;
                let double = if crate::drops::afk_weekend(p.now) == 1 { "ĐANG x2 XU (cuối tuần)" } else { "Cuối tuần x2 xu" };
                let weekly = st(weekly)?;
                let mut desc = vec![format!("Bảo đảm tướng siêu hiếm trong {left} lượt nữa  ·  {rare}"), "TỶ LỆ MỖI LƯỢT".into()];
                for o in need(ev["odds"].as_array(), "tables")? {
                    desc.push(st(o)?.to_string());
                }
                desc.push("Hết skin hợp lệ → 2 mảnh. Đủ thú hoặc danh hiệu → 3 mảnh.".into());
                desc.push(format!("{}   ·   Skin nổi bật   {}", label.to_uppercase(), names.join(", ")));
                desc.push(format!("Danh hiệu tuần   {weekly} ({})   ·   {double}", self.title_bonus(weekly)?));
                desc.push("Xu Thiên rơi 0.01% mỗi quái hạ được.".into());
                Ok((format!("Vòng quay • {} Xu Thiên", self.int("coins")?), vec!["Quay 1 lần • 1 xu".into(), "Quay 10 lần • 10 xu".into()], desc))
            }
            "shop" => {
                let goods = self.shop()?;
                Ok((
                    format!("Cửa hàng xu • {} Xu Thiên", self.int("coins")?),
                    goods.iter().map(|g| format!("{}  ·  {} xu", g.label, g.price)).collect(),
                    vec!["🔥 skin nổi bật tuần này giảm 1 xu.".into(), "Tướng siêu hiếm chỉ có ở Vòng quay.".into()],
                ))
            }
            "feats" => {
                let claimed = self.list("claimed")?.clone();
                let frame = self.g.get("frame").and_then(Value::as_str).unwrap_or("").to_string();
                let mut opts = vec![];
                for (j, (text, goal, title)) in self.ev()?.feats.iter().enumerate() {
                    let done = (*goal).min(self.measure(j)?);
                    let state = if claimed.iter().any(|c| c.as_str() == Some(title.as_str())) {
                        if frame == *title { "✓ khung đang dùng" } else { "✓ Enter dùng khung" }.to_string()
                    } else if done >= *goal {
                        "Enter nhận".into()
                    } else {
                        format!("{}/{}", commas(done), commas(*goal))
                    };
                    opts.push(format!("{} {} {state}", ljust(text, 22), ljust(title, 19)));
                }
                Ok(("Thành tựu".into(), opts, vec!["Thưởng: danh hiệu có chỉ số và khung tên ở màn chính, thẻ nhân vật.".into()]))
            }
            "wardrobe" => {
                let looks = self.every_skin(p, h)?;
                let worn = self.appearance(h);
                let have = self.list("skins")?.clone();
                let goods = self.shop()?;
                let mut opts = vec![format!("Mặc định{}", if worn.is_null() { "  ✓ đang mặc" } else { "" })];
                for s in &looks {
                    let state = if !have.contains(&s["id"]) {
                        let price = goods.iter().find(|g| g.kind == "skin" && g.what == s["id"]).map(|g| g.price);
                        let place = match price {
                            None => "Vòng quay".to_string(),
                            Some(v) => format!("Cửa hàng {v} xu / Vòng quay"),
                        };
                        format!("  🔒 {place}")
                    } else if worn == s["id"] {
                        "  ✓ đang mặc".into()
                    } else {
                        String::new()
                    };
                    let rarity = st(&ev["skin_rarity"][uidx(&s["rarity"])?])?;
                    opts.push(format!(
                        "{} {} {}{state}",
                        ljust(st(&s["name"])?, 22),
                        ljust(rarity, 9),
                        ljust(&self.bonus(st(&s["stat"])?, &s["value"])?, 14)
                    ));
                }
                let art = need(p.t["looks"][h.to_string()][""].as_array(), "tables")?;
                let mut desc: Vec<String> = art.iter().map(|r| Ok(format!("      {}", st(r)?))).collect::<Step<_>>()?;
                desc.push("Enter mặc cả hai · X chỉ đổi dáng · P xem · S sao · T bộ".into());
                desc.push(format!(
                    "Sao {}   Mảnh {}/{}   (+5% ATK và HP mỗi sao)",
                    stars(self.at("stars", h as usize)?, max),
                    self.at("shards", h as usize)?,
                    num(&ev["shards"])?
                ));
                let titles = &self.ev()?.titles;
                let title = self.g.get("title").and_then(Value::as_str).unwrap_or("");
                desc.push(format!(
                    "Danh hiệu: {}",
                    if titles.contains_key(title) { format!("{title} ({})", self.title_bonus(title)?) } else { "—".into() }
                ));
                let badges = self.event_badges()?;
                let mut available = badges.clone();
                for t in self.list("titles")? {
                    let t = st(t)?.to_string();
                    if !badges.contains(&t) {
                        available.push(t);
                    }
                }
                let count = titles.keys().filter(|t| available.contains(t)).count();
                desc.push(format!("Có {count} danh hiệu • M → Danh hiệu để đổi."));
                Ok((format!("Tủ đồ • {}", p.hero(h)?), opts, desc))
            }
            _ => Err("page"),
        }
    }

    // ------------------------------------------------------------ endgame
    fn ruin_base(&self, p: &Pages, hard: bool) -> Step<i64> {
        let _ = p;
        let eg = self.eg()?;
        Ok(self.int("record")?.max(1) + if hard { eg.ruin_offset } else { eg.normal_offset })
    }
    fn end_options(&self, p: &Pages, m: &str) -> Step<(Vec<String>, Vec<String>)> {
        let eg = &p.t["endgame"];
        match m {
            "sets" => {
                let presets = need(self.gv("presets")?.as_array(), "presets")?;
                let sets = need(eg["sets"].as_array(), "tables")?;
                let mut opts = vec![];
                for action in ["Dùng", "Lưu vào"] {
                    for (name, preset) in sets.iter().zip(presets) {
                        let body = if party::truthy(Some(preset)) {
                            let team = need(preset["team"].as_array(), "presets")?;
                            team.iter().map(|x| p.hero(num(x)?)).collect::<Step<Vec<_>>>()?.join(" / ")
                        } else {
                            "Trống".into()
                        };
                        opts.push(format!("{action} {} • {body}", st(name)?));
                    }
                }
                opts.push(format!("Tự đổi   {}", if self.truthy("auto_sets") { "BẬT" } else { "TẮT" }));
                Ok((
                    opts,
                    vec![
                        "Lưu đội, kỹ năng (ô lắp, cấp, nâng cấp), trang bị đang mặc và thú.".into(),
                        "Dùng bộ: mặc lại đúng món đã lưu nếu còn trong túi. Đội vàng theo ưu tiên F.".into(),
                        "Nếu tướng bận viễn chinh thì dùng đội hiện tại.".into(),
                    ],
                ))
            }
            "filter" => {
                let f = self.int("filter")?;
                let mut opts: Vec<String> = need(p.t["rarity"].as_array(), "tables")?
                    .iter()
                    .enumerate()
                    .map(|(i, n)| Ok(format!("{}Phân giải đến {}", if f == i as i64 { "◆ " } else { "  " }, st(n)?)))
                    .collect::<Step<_>>()?;
                opts.push(format!("Tự phân giải   {}", if self.truthy("recycle") { "BẬT" } else { "TẮT" }));
                Ok((
                    opts,
                    vec!["Giữ đồ mạnh, đồ khóa, đã nâng và đồ độc bản.".into(), "Áp dụng khi mở rương và phím S trong Kho. Esc về Kho.".into()],
                ))
            }
            "report" => {
                let names: Vec<String> = self.data.names.clone();
                let mut opts = crate::view::report_lines(&self.g, &names)?;
                opts.push(format!("Ải đề xuất {}", self.best_stage()?));
                Ok((opts, vec![]))
            }
            "difficulty" => {
                let (d, unlocked) = (self.int("difficulty")?, self.int("unlocked")?);
                let opts = need(p.t["difficulty"].as_array(), "tables")?
                    .iter()
                    .enumerate()
                    .map(|(i, n)| Ok(format!("{}{}{}", if i as i64 == d { "◆ " } else { "  " }, st(n)?, if i as i64 > unlocked { "  • khóa" } else { "" })))
                    .collect::<Step<_>>()?;
                Ok((opts, vec!["Mỗi lần qua 100 ải mở độ khó kế tiếp.".into(), "Đổi chế độ lưu mốc đã qua. Vực sâu lặp vô tận.".into()]))
            }
            "ruins" => self.ruins_options(p),
            "codex" => {
                let codex = self.g.get("codex").and_then(Value::as_object);
                let opts = need(p.t["monster"].as_array(), "tables")?
                    .iter()
                    .enumerate()
                    .map(|(i, n)| {
                        let v = codex.and_then(|c| c.get(&i.to_string())).cloned().unwrap_or(json!(0));
                        Ok(format!("{} {} lần hạ", ljust(st(n)?, 14), py_str(&v)))
                    })
                    .collect::<Step<_>>()?;
                Ok((opts, vec!["Mỗi vùng đủ 100 quái +1% EXP.".into()]))
            }
            "badges" => {
                let titles = &self.ev()?.titles;
                let mut shown = vec![];
                for t in self.badges()? {
                    shown.push(if titles.contains_key(&t) { format!("{t}  {}", self.title_bonus(&t)?) } else { t });
                }
                if shown.is_empty() {
                    shown.push("Chưa mở • hạ 100 quái".into());
                }
                Ok((shown, vec!["Enter chọn danh hiệu • cộng chỉ số cho cả đội.".into()]))
            }
            "rush" | "world" | "vault" | "mirror" => {
                let info = match m {
                    "rush" => format!("5 boss liên tiếp • kỷ lục {}/5 • thắng cả chuỗi nhận rương Cổ", self.int("rush")?),
                    "world" => "Mỗi tuần một boss • 2 rương Thiên".into(),
                    "vault" => "Một lần mỗi ngày • 5 rương Vàng".into(),
                    _ => "Đấu với bản sao đội hiện tại • 40 bụi mỗi ngày".into(),
                };
                if self.claimed(m, &p.today)? {
                    return Ok((
                        vec![if m == "world" { "Đã nhận tuần này" } else { "Đã nhận hôm nay" }.into()],
                        vec![
                            if m == "world" { "Đặt lại vào thứ Hai" } else { "Đặt lại lúc 0 giờ" }.into(),
                            if m != "mirror" { "I mở kho rương" } else { "Dùng bụi để cường hóa đồ (U)" }.into(),
                        ],
                    ));
                }
                let stage = self.int("record")?.max(1);
                if m == "vault" {
                    let choices = [(stage, 2, 5), (stage + 4, 3, 2), (stage + 9, 4, 1)];
                    let opts = ["Thường", "Khó", "Hiểm"]
                        .iter()
                        .zip(choices)
                        .map(|(mode, (n, tier, count))| Ok(format!("{mode} · Ải {n} · {count} rương {}", st(&p.t["chest"][tier as usize])?)))
                        .collect::<Step<_>>()?;
                    return Ok((opts, vec!["Khó và Hiểm đấu boss. Mỗi ngày nhận một gói, thua được đổi độ khó.".into(), self.party_info(p, 1)?]));
                }
                if m == "world" {
                    let rules = need(eg["rules"].as_array(), "tables")?;
                    let ord = super::fights::ordinal(&p.today)?;
                    let rule = &rules[((ord - 1).div_euclid(7)).rem_euclid(rules.len() as i64) as usize];
                    let (_, week) = need(crate::advance::iso_week(&p.today), "date")?;
                    return Ok((
                        vec![format!("Đánh {}", p.boss_name(stage + 2)?)],
                        vec![
                            format!("Tuần {week} · {} · {}", st(&rule[0])?, st(&rule[2])?),
                            p.boss_trait(stage + 2)?.to_string(),
                            info,
                            self.party_info(p, 1)?,
                        ],
                    ));
                }
                let action = match m {
                    "rush" => "Bắt đầu chuỗi 5 boss".to_string(),
                    _ => "Đấu với bản sao".to_string(),
                };
                Ok((vec![action], vec![info, self.party_info(p, 1)?, "Trận AFK vẫn tiếp diễn.".into()]))
            }
            _ => Err("page"),
        }
    }
    fn ruins_options(&self, p: &Pages) -> Step<(Vec<String>, Vec<String>)> {
        let d = self.gv("dungeon")?;
        if !party::truthy(Some(d)) {
            let mut opts = vec![];
            for (name, hard) in [("Thường", false), ("Khó", true)] {
                let n = self.ruin_base(p, hard)?;
                opts.push(format!("{name} · Ải {}–{} · Rương Thiên {n}", n + 1, n + 5));
            }
            opts.push("Thám hiểm · 6 điểm · Giữ HP".into());
            return Ok((
                opts,
                vec![
                    "Thường và Khó hồi đầy sau mỗi phòng. Thua mất buff.".into(),
                    "Phòng 2 có đường hiểm. Phòng 5 đấu boss.".into(),
                    self.party_info(p, 1)?,
                ],
            ));
        }
        if d.get("node").is_some() {
            return self.journey_options(p, d);
        }
        let buffs: Vec<i64> = need(d["buffs"].as_array(), "dungeon")?.iter().map(num).collect::<Step<_>>()?;
        let room = buffs.len() as i64 + 1;
        let mut parts = vec![];
        for (i, x) in ["ATK", "HP", "Tốc", "Đặc biệt"].iter().enumerate() {
            let c = buffs.iter().filter(|&&b| b == i as i64).count();
            if c > 0 {
                parts.push(format!("{x} ×{c}"));
            }
        }
        let summary = parts.join(" · ");
        let level = buffs.len() + 1;
        let mut choices: Vec<String> = need(p.t["endgame"]["buffs"].as_array(), "tables")?.iter().map(|b| Ok(st(b)?.to_string())).collect::<Step<_>>()?;
        if level == 2 {
            choices.push("Đường hiểm · đấu boss lấy +35% ATK".into());
        } else if level >= 3 {
            let mut kinds = buffs.clone();
            kinds.sort_unstable();
            kinds.dedup();
            choices.push(format!("Cộng hưởng · +{}% ATK theo số loại buff", 14 * kinds.len()));
        }
        let hard = party::truthy(d.get("hard"));
        let boss = room == 5 || (room == 4 && hard);
        let stage = num(&d["stage"])?;
        Ok((
            choices,
            vec![
                format!("Phòng {room}/5 · {}", if boss { p.boss_name(stage + room)? } else { "Bầy quái".into() }),
                format!("Đang có · {}", if summary.is_empty() { "Chưa có buff".into() } else { summary }),
                format!("{}◆ {} → Rương Thiên", "✓ ".repeat(buffs.len()), "· ".repeat((5 - room).max(0) as usize)),
                "ESC để sau · Thua bắt đầu lại".into(),
                self.party_info(p, 1)?,
            ],
        ))
    }
    fn journey_options(&self, p: &Pages, d: &Value) -> Step<(Vec<String>, Vec<String>)> {
        let n = num(&d["node"])? as usize;
        let jt = &p.t["journey"];
        let ev = &jt["events"][uidx(&d["event"])?];
        let (event, bonus) = (st(&ev[0])?, st(&ev[1])?);
        let party_ = need(d["party"].as_array(), "dungeon")?;
        let hp = need(d["hp"].as_array(), "dungeon")?;
        let mut names = vec![];
        for (u, v) in party_.iter().zip(hp) {
            let uhp = &u[2];
            if party::truthy(Some(uhp)) {
                names.push(format!("{} {}/{}", p.hero(num(&u[0])?)?, py_str(v), py_str(uhp)));
            }
        }
        let stage = num(&d["stage"])?;
        let choices: Vec<String> = match n {
            0 => vec!["Vào cổng · đánh quái".into()],
            1 => vec!["Đường rừng · quái, 1 đồng".into(), "Hầm sâu · boss, 3 đồng".into()],
            2 => vec!["Mua bùa +20% ATK · 1 đồng".into(), "Mua ấn +45% ATK · 3 đồng".into(), "Giữ tiền tới suối".into()],
            3 => vec![format!("{event} · {bonus}"), "Đổi di vật lấy 2 đồng".into()],
            4 => vec!["Nghỉ · hồi 35% HP".into(), "Hồi đầy và hồi sinh · 2 đồng".into(), "Tăng 25% ATK, bỏ hồi máu".into()],
            5 => vec![format!("Đánh {}", p.boss_name(stage + 6)?)],
            _ => return Err("node"),
        };
        let nodes = need(jt["nodes"].as_array(), "tables")?;
        let route = nodes
            .iter()
            .enumerate()
            .map(|(i, name)| Ok(if i == n { format!("[{}]", st(name)?) } else { st(name)?.to_string() }))
            .collect::<Step<Vec<_>>>()?
            .join(" → ");
        let relics: Vec<String> = need(d["relics"].as_array(), "dungeon")?.iter().map(py_str).collect();
        Ok((
            choices,
            vec![
                names.join(" · "),
                format!("{} đồng trong lượt · {}", py_str(&d["tokens"]), if relics.is_empty() { "Chưa có di vật".into() } else { relics.join(", ") }),
                route,
                "Giữ HP giữa phòng. Thua mất di vật và tiền trong lượt. Thắng nhận 1 rương Thiên.".into(),
                if n == 5 { p.boss_trait(stage + 6)?.to_string() } else { "Esc tạm dừng, vào lại để tiếp tục.".into() },
            ],
        ))
    }

    // ------------------------------------------------------------ skills
    pub(crate) fn picks_of(&self, h: usize, sid: &str, tiers: usize) -> Step<Vec<Value>> {
        let mods = self.kit(h)?.get("mods").and_then(Value::as_object);
        let mut picks: Vec<Value> = mods.and_then(|m| m.get(sid)).and_then(Value::as_array).cloned().unwrap_or_default();
        while picks.len() < tiers {
            picks.push(Value::Null);
        }
        Ok(picks)
    }
    pub(crate) fn skill_ids(&self, p: &Pages, h: usize) -> Step<Vec<String>> {
        let k = uidx(&p.t["kits"]["kit_of"][h])?;
        let kit = &p.t["kits"]["kits"][k];
        let a = need(kit["actives"].as_array(), "kits")?.len();
        let q = need(kit["passives"].as_array(), "kits")?.len();
        Ok((0..a).map(|n| format!("a{n}")).chain((0..q).map(|n| format!("p{n}"))).collect())
    }
    pub(crate) fn skill_data<'p>(&self, p: &'p Pages, h: usize, sid: &str) -> Step<&'p Value> {
        let k = uidx(&p.t["kits"]["kit_of"][h])?;
        let kit = &p.t["kits"]["kits"][k];
        let n: usize = need(sid[1..].parse().ok(), "skill")?;
        Ok(&kit[if sid.starts_with('a') { "actives" } else { "passives" }][n])
    }
    pub(crate) fn skill_state(&self, p: &Pages, h: usize, sid: &str) -> Step<String> {
        let s = self.skill_data(p, h, sid)?;
        let lv = self.skill_level(h, sid)?;
        let unlock = num(&s["unlock"])?;
        if self.at("level", h)? < unlock {
            return Ok(format!("Lv{unlock} mở"));
        }
        if lv == 0 {
            return Ok("chưa học".into());
        }
        Ok(format!("{lv}/{}", self.skill_cap(h, sid.starts_with('a'))?))
    }
    fn skill_rows(&mut self, p: &Pages, h: i64) -> Step<Rows> {
        let hu = h as usize;
        let act: Vec<String> = self.kit_list(hu, "act")?.iter().map(|v| Ok(st(v)?.to_string())).collect::<Step<_>>()?;
        let pas: Vec<String> = self.kit_list(hu, "pas")?.iter().map(|v| Ok(st(v)?.to_string())).collect::<Step<_>>()?;
        let room = self.slots(hu)?;
        let ids = self.skill_ids(p, hu)?;
        let tiers = need(p.t["kits"]["tiers"].as_array(), "tables")?.len();
        let mut opts = vec![];
        for sid in &ids {
            let s = self.skill_data(p, hu, sid)?;
            let worn = act.contains(sid) || pas.contains(sid);
            let mark = if worn { "◆" } else if self.skill_level(hu, sid)? != 0 { "·" } else { " " };
            let kind = if sid.starts_with('a') { "CHỦ ĐỘNG" } else { "NỘI TẠI " };
            let mut extra = String::new();
            if sid.starts_with('a') {
                for (t, x) in self.picks_of(hu, sid, tiers)?.iter().enumerate() {
                    if !x.is_null() {
                        extra.push(['①', '②', '③', '④'][t]);
                    }
                }
            }
            opts.push(format!("{mark} {kind} {} {} {extra}", ljust(st(&s["name"])?, 17), ljust(&self.skill_state(p, hu, sid)?, 10)));
        }
        let auto = match self.g.get("kit_auto") {
            None => true,
            v => party::truthy(v),
        };
        opts.push(format!("  Tự cộng điểm khi lên cấp   {}", if auto { "BẬT" } else { "TẮT" }));
        opts.push(format!("  Hoàn toàn bộ điểm • {} bụi", num(&p.t["kits"]["reset"])?));
        let mut desc = vec![format!(
            "Chủ động {}/{} ô • nội tại {}/{} ô • sách {} • ngọc kỹ năng {}",
            act.len(),
            room.0,
            pas.len(),
            room.1,
            py_str(self.g.get("books").unwrap_or(&json!(0))),
            py_str(self.g.get("prisms").unwrap_or(&json!(0)))
        )];
        let j = p.cursor.get().min(opts.len() as i64 - 1).max(0) as usize;
        if let Some(sid) = ids.get(j) {
            desc.extend(self.skill_detail(p, hu, sid)?);
        }
        desc.push("Enter nâng  L lắp  1–4 nhánh  P xem  T tập  ←→ tướng".into());
        Ok((
            format!("Kỹ năng • {} Lv{} • {} điểm trống / {}", p.hero(h)?, self.at("level", hu)?, self.free(hu)?, self.points(hu)?),
            opts,
            desc,
        ))
    }
    /// kits.rune_levels
    fn rune_levels(&mut self, h: usize, sid: &str) -> Step<i64> {
        if !self.g.contains_key("rune_bag") {
            return Ok(0);
        }
        let act: Vec<String> = self.kit_list(h, "act")?.iter().map(|v| Ok(st(v)?.to_string())).collect::<Step<_>>()?;
        let Some(slot) = act.iter().position(|a| a == sid) else { return Ok(0) };
        let mut bonus = 0;
        let row = need(self.g.get_mut("gear").and_then(|g| g.get_mut(h)).and_then(Value::as_array_mut), "gear")?;
        for i in row.iter_mut() {
            if !party::truthy(Some(i)) {
                continue;
            }
            let Some(m) = i.get_mut(7).and_then(Value::as_object_mut) else { continue };
            let runes = m.entry("runes").or_insert_with(|| json!([]));
            for r in need(runes.as_array(), "runes")? {
                if r["kind"].as_str() == Some("skill") && r["slot"].as_u64() == Some(slot as u64) {
                    bonus += num(&r["plus"])?;
                }
            }
        }
        Ok(bonus)
    }
    /// kits.describe, with the level the hero would have (`bump` adds one).
    pub(crate) fn describe(&mut self, p: &Pages, h: usize, sid: &str, bump: bool) -> Step<String> {
        let s = self.skill_data(p, h, sid)?;
        let lv = self.skill_level(h, sid)? + i64::from(bump);
        let k = &p.t["kits"];
        if sid.starts_with('p') {
            let n = lv.max(1);
            let mut parts = vec![];
            for (key, v) in need(s["stat"].as_object(), "kits")? {
                let label = k["stat"].get(key).and_then(Value::as_str).unwrap_or(key);
                parts.push(format!("+{}% {label}", times(v, n)?));
            }
            for (key, v) in need(s["special"].as_object(), "kits")? {
                let text = st(&k["special"][key])?;
                parts.push(text.replacen("{}", &times(v, n)?, 1));
            }
            return Ok(format!("{}: {}", st(&s["desc"])?, parts.join(", ")));
        }
        let level = lv.max(1) + self.rune_levels(h, sid)?;
        let picks = self.picks_of(h, sid, 0)?;
        let choices: Vec<Option<usize>> = picks.iter().map(|v| v.as_u64().map(|x| x as usize)).collect();
        let act = need(crate::skills::active_of(s, level, &choices), "skill")?;
        let (cd, mult, target, hits, elem) = (num(&act[1])?, need(act[2].as_f64(), "skill")?, st(&act[3])?, num(&act[4])?, num(&act[5])?);
        let mut parts = vec![];
        if mult != 0. {
            parts.push(format!("{:.0}% ST{}", mult * 100., if hits > 1 { format!(" ×{hits}") } else { String::new() }));
            parts.push(k["targets"].get(target).and_then(Value::as_str).unwrap_or(target).to_string());
        }
        for fx in need(act[6].as_array(), "skill")? {
            let key = st(&fx[0])?;
            parts.push(k["fx"].get(key).and_then(Value::as_str).unwrap_or(key).to_string());
        }
        if elem != 0 {
            parts.push(["", "Lửa", "Băng", "Sét"][elem as usize].to_string());
        }
        parts.push(format!("hồi {:.1}s", cd as f64 / 10.));
        Ok(parts.join(" · "))
    }
    fn books_for(sid: &str, lv: i64) -> i64 {
        if sid.starts_with('p') || lv == 0 { 0 } else { lv / 2 + 1 }
    }
    fn skill_detail_mut(&mut self, p: &Pages, h: usize, sid: &str) -> Step<Vec<String>> {
        let s = self.skill_data(p, h, sid)?;
        let lv = self.skill_level(h, sid)?;
        let active = sid.starts_with('a');
        let top = self.skill_cap(h, active)?;
        let base = if active { num(&p.t["kits"]["a_max"])? } else { num(&p.t["kits"]["p_max"])? };
        let full = base + if active { 5 * self.kit_reborn(h)? } else { 0 };
        let act: Vec<String> = self.kit_list(h, "act")?.iter().map(|v| Ok(st(v)?.to_string())).collect::<Step<_>>()?;
        let pas: Vec<String> = self.kit_list(h, "pas")?.iter().map(|v| Ok(st(v)?.to_string())).collect::<Step<_>>()?;
        let slot = if let Some(i) = act.iter().position(|a| a == sid) {
            format!("ô {}", i + 1)
        } else if let Some(i) = pas.iter().position(|a| a == sid) {
            format!("ô {}", i + 1)
        } else {
            "chưa lắp".to_string()
        };
        let name = st(&s["name"])?;
        let mut out = vec![
            format!("{}   Lv{lv}/{top}{}   ·   {slot}", name.to_uppercase(), if top < full { format!(" (tối đa {full})") } else { String::new() }),
            st(&s["desc"])?.to_string(),
        ];
        let unlock = num(&s["unlock"])?;
        if self.at("level", h)? < unlock {
            out.push(format!("Mở khi {} đạt Lv{unlock} (mốc đột phá)", p.hero(h as i64)?));
            return Ok(out);
        }
        let now = self.describe(p, h, sid, lv == 0)?;
        out.extend([String::new(), if lv != 0 { "HIỆU ỨNG HIỆN TẠI" } else { "HIỆU ỨNG KHI HỌC" }.into(), format!("• {now}"), String::new(), if lv != 0 { "NÂNG CẤP" } else { "CÁCH HỌC" }.into()]);
        let books_have = self.g.get("books").and_then(Value::as_i64).unwrap_or(0);
        if lv < top {
            let books = Self::books_for(sid, lv);
            let cost = format!("1 điểm{}", if books != 0 { format!(" + {books} sách") } else { String::new() });
            if lv != 0 {
                out.push(format!("• Lv{lv} → {}  {}", lv + 1, self.describe(p, h, sid, true)?));
            }
            out.push(format!("• Enter dùng {cost}"));
            if self.free(h)? == 0 {
                out.push("• Hết điểm. Lên 2 cấp tướng để có thêm 1 điểm.".into());
            }
            if books > books_have {
                out.push(format!("• Thiếu {} sách. Hạ boss để nhận.", books - books_have));
            }
        } else if lv != 0 {
            out.push(if top < full { format!("• {} Lv{} → chiêu tối đa Lv{}", p.hero(h as i64)?, (top + 1) * 5, top + 1) } else { "• Đã đạt cấp tối đa".into() });
        }
        if lv != 0 {
            out.push(if slot != "chưa lắp" { "• L để tháo khỏi bộ chiêu" } else { "• L để lắp vào ô trống" }.into());
        }
        if active {
            out.extend([String::new(), "NHÁNH KỸ NĂNG   ·   Chọn một hiệu ứng mỗi mốc".into()]);
            let tiers = need(p.t["kits"]["tiers"].as_array(), "tables")?;
            let picks = self.picks_of(h, sid, tiers.len())?;
            for (t, options) in need(s["mods"].as_array(), "kits")?.iter().enumerate() {
                let options = need(options.as_array(), "kits")?;
                let need_ = num(&tiers[t])?;
                let locked = lv < need_ || (t == 3 && self.kit_reborn(h)? == 0);
                let pick = picks[t].as_i64();
                if locked {
                    out.push(format!("  {}  Mở ở cấp chiêu {need_}{}", t + 1, if t == 3 { " và trùng sinh 1 · Thức tỉnh" } else { "" }));
                } else if let Some(o) = pick.filter(|&x| x >= 0 && (x as usize) < options.len()) {
                    let o = &options[o as usize];
                    out.push(format!(" [{}] ✓ {} · {}", t + 1, st(&o["name"])?, st(&o["desc"])?));
                } else {
                    let names: Vec<&str> = options.iter().map(|o| st(&o["name"])).collect::<Step<_>>()?;
                    out.push(format!(" [{}] Chọn miễn phí · {}", t + 1, names.join(" / ")));
                }
            }
            out.push("• Bấm 1–4 để xem. Đổi nhánh đã chọn tốn 1 ngọc.".into());
        } else {
            out.push("• Nội tại có hiệu lực khi lắp, không cần kích hoạt.".into());
        }
        Ok(out)
    }
    /// progress.skill_detail (describe adds a missing rune list to worn items, as Python does)
    pub(crate) fn skill_detail(&mut self, p: &Pages, h: usize, sid: &str) -> Step<Vec<String>> {
        self.skill_detail_mut(p, h, sid)
    }

    // ------------------------------------------------------------ breakthroughs
    pub(crate) fn ascend_cost(&self, h: usize) -> Step<Milestone> {
        self.milestone(h)
    }
    fn gate_of(&self, h: usize) -> Step<i64> {
        Ok(10 * (self.at("breaks", h)? + 1))
    }
    pub(crate) fn waiting(&self, h: usize) -> Step<bool> {
        Ok(self.at("level", h)? >= self.gate_of(h)?)
    }
    /// ascend.big
    pub(crate) fn big(m: i64) -> bool {
        if m <= 200 {
            return matches!(m, 50 | 100 | 150);
        }
        let star = ((m - 1) / 100).min(5);
        if star == 5 {
            return m % 50 == 0;
        }
        let offset = (m - 1) % 100 + 1;
        matches!((2 * offset).min(190), 50 | 100 | 150)
    }
    pub(crate) fn hold_cap(&self, h: usize) -> Step<i64> {
        let level = self.at("level", h)?;
        let mut sum = 0i64;
        for n in level..level + 10 {
            sum = need(sum.checked_add(crate::progress::afk_xp_limit(n)), "overflow")?;
        }
        Ok(sum)
    }
    fn xp_limit_of(level: i64) -> i64 {
        crate::progress::afk_xp_limit(level)
    }
    pub(crate) fn level_progress(&self, h: usize) -> Step<String> {
        let prior = 10 * self.at("breaks", h)?;
        let prefix = if prior != 0 { format!("✓ Đã qua mốc Lv{prior} · ") } else { String::new() };
        let personal = &self.gv("personal")?[h];
        let x = need(personal.as_f64(), "number")? / 10.;
        let shown = crate::pyjson::fmt_g(x);
        let shown = with_commas_g(&shown);
        Ok(format!("{prefix}EXP lên Lv{}  {shown}/{}", self.at("level", h)? + 1, commas(Self::xp_limit_of(self.at("level", h)?) / 10)))
    }
    pub(crate) fn stock(&self, p: &Pages) -> Step<(Vec<String>, Vec<String>, Vec<String>)> {
        let a = &p.t["ascend"];
        let mut seals: Vec<(String, i64)> = need(self.gv("seals")?.as_object(), "seals")?.iter().map(|(k, v)| Ok((k.clone(), num(v)?))).collect::<Step<_>>()?;
        seals.sort_by(|x, y| {
            let kx = (x.0.chars().nth(2), x.0.chars().next());
            let ky = (y.0.chars().nth(2), y.0.chars().next());
            kx.cmp(&ky)
        });
        let mut s = vec![];
        for (k, v) in seals {
            if v != 0 {
                let tier: usize = need(k[..1].parse().ok(), "seals")?;
                s.push(format!("{}★{} {v}", st(&a["seals"][tier])?, &k[2..3]));
            }
        }
        let marks = self.ints("marks")?.iter().enumerate().filter(|(_, &v)| v != 0).map(|(k, v)| Ok(format!("{} {v}", st(&a["marks"][k])?))).collect::<Step<_>>()?;
        let mut gems: Vec<(String, i64)> = need(self.gv("soul_gems")?.as_object(), "gems")?.iter().map(|(k, v)| Ok((k.clone(), num(v)?))).collect::<Step<_>>()?;
        gems.sort();
        let gems = gems.into_iter().filter(|(_, v)| *v != 0).map(|(k, v)| format!("Hồn Tinh★{k} {v}")).collect();
        Ok((s, marks, gems))
    }
    fn ascend_rows(&self, p: &Pages) -> Step<Rows> {
        let heroes = self.owned_sorted()?;
        let mut opts = vec![];
        for &h in &heroes {
            let hu = h as usize;
            let c = self.ascend_cost(hu)?;
            let lack = self.missing(hu, &c)?;
            let kind = if c.kind == "rebirth" { "Trùng sinh".to_string() } else { format!("Lv{}", c.level) };
            let level = self.at("level", hu)?;
            let state = if lack.is_empty() {
                "● sẵn sàng".to_string()
            } else if level < c.level {
                format!("lên Lv{}", c.level)
            } else {
                format!("thiếu {} thứ", lack.len())
            };
            let r = self.at("reborn", hu)?;
            let reborn = if r != 0 { format!("TS{r}") } else { "   ".into() };
            opts.push(format!("{} Lv{}  {reborn}  → {} {state}", ljust(p.hero(h)?, 6), rjust(&level.to_string(), 3), ljust(&kind, 11)));
        }
        let at = (p.cursor.get().max(0) as usize).min(heroes.len().saturating_sub(1));
        let first = *need(heroes.get(at), "owned")? as usize;
        Ok(("Đột phá & Trùng sinh".into(), opts, self.ascend_detail(p, first)?))
    }
    fn ascend_detail(&self, p: &Pages, h: usize) -> Step<Vec<String>> {
        let c = self.ascend_cost(h)?;
        let (d, need_) = c.stage;
        let (tier, star, n) = c.seal;
        let k = self.element(h)?;
        let waiting = self.waiting(h)?;
        let ok = |v: bool| if v { "✓" } else if waiting { "✗" } else { "·" };
        let seals = need(self.gv("seals")?.as_object(), "seals")?;
        let have_seal = get_or_zero(Some(&Value::Object(seals.clone())), &format!("{tier}:{star}"))?;
        let big = Self::big(c.level);
        let (head, gain) = if c.kind == "rebirth" {
            let r = self.at("reborn", h)?;
            let rebirths = num(&p.t["ascend"]["rebirths"])?;
            let mut head = format!(
                "TRÙNG SINH {} · giới hạn Lv{} → {}",
                r + 1,
                c.level,
                if r + 1 >= rebirths { "∞".to_string() } else { (c.level + 100).to_string() }
            );
            if c.level == 200 {
                head += " · HÓA THẦN";
            }
            (head, "+20% chỉ số gốc · kỹ năng tối đa +5 · mở nhánh Thức tỉnh · hồn cho Cây hồn".to_string())
        } else {
            (
                format!("MỐC Lv{}{}", c.level, if big { " · mốc lớn" } else { "" }),
                if big { "+10% ATK và HP · +3 điểm kỹ năng" } else { "+5% ATK và HP · +1 điểm kỹ năng" }.to_string(),
            )
        };
        let held = self.at("held", h)?;
        let mut line2 = if waiting { format!("✓ Đạt Lv{}", c.level) } else { self.level_progress(h)? };
        if held != 0 {
            line2 += &format!("   ·   EXP chờ {} · tối đa +1 cấp, dư vào EXP chung", pct0(held as f64 / self.hold_cap(h)?.max(1) as f64));
        }
        let gold = self.int("gold")?;
        let diff = |d: i64| -> Step<&str> { st(&p.t["difficulty"][d as usize]) };
        let mut out = vec![
            if waiting { head } else { format!("Tiếp theo · {head}") },
            line2,
            format!("{} Qua ải {need_} {}   ·   {} {} vàng", ok(self.cleared(d)? >= need_), diff(d)?, ok(gold >= c.gold), commas(c.gold)),
            format!(
                "{} {n} Huy hiệu {} ★{star} (có {have_seal}) · rơi ở ải {}–{} {}",
                ok(have_seal >= n),
                st(&p.t["ascend"]["seals"][tier as usize])?,
                tier * 30 + 1,
                (tier * 30 + 30).min(100),
                if star <= 5 { diff(star - 1)? } else { "" }
            ),
        ];
        if c.mark != 0 {
            let m = self.at("marks", k)?;
            out.push(format!("{} {} Tinh chất {} (có {m}) · Boss ngày, Tháp", ok(m >= c.mark), c.mark, st(&p.t["ascend"]["marks"][k])?));
        }
        if c.shards != 0 {
            let have = self.shards_of(h)?;
            out.push(format!("{} {} mảnh (có thể dùng {have}, riêng {})", ok(have >= c.shards), c.shards, self.at("shards", h)?));
        }
        if c.gems != 0 {
            let gems = get_or_zero(self.g.get("soul_gems"), &c.star.to_string())?;
            out.push(format!("{} {} Hồn Tinh ★{} (có {gems}) · Boss ải 100", ok(gems >= c.gems), c.gems, c.star));
        }
        out.push(format!("Thưởng: {gain}"));
        let (s, m, g) = self.stock(p)?;
        let all: Vec<String> = s.into_iter().chain(m).chain(g).collect();
        out.push(format!("Nguyên liệu: {}", if all.is_empty() { "chưa có".into() } else { all.join(" · ") }));
        Ok(out)
    }
    /// ascend.omni_label
    pub(crate) fn omni_label(&self) -> Step<String> {
        let on = match self.g.get("auto_omni") {
            None => true,
            v => party::truthy(v),
        };
        Ok(format!("Vạn năng {}  [U] Tự bù {}", py_str(self.gv("omni")?), if on { "BẬT" } else { "TẮT" }))
    }

    // ------------------------------------------------------------ ready
    /// progress.ready
    pub(crate) fn ready(&self, p: &Pages, k: &str) -> Step<bool> {
        Ok(match k {
            "tasks" | "weekly" => self.task_rows(p, k)?.iter().any(|(_, ok)| *ok),
            "vault" | "world" | "mirror" => !self.claimed(k, &p.today)?,
            "skill" => {
                let mut any = false;
                for h in self.ints("team")? {
                    if h >= 0 && self.free(h as usize)? > 0 {
                        any = true;
                    }
                }
                any
            }
            "trip" => {
                let m = self.gv("mission")?;
                party::truthy(Some(m)) && need(m[1].as_f64(), "mission")? <= 0.
            }
            "daily" => self.daily_done(p)? < 3,
            "quest" => matches!(self.quest()?, Some((_, _, done, goal)) if done >= goal),
            "wheel" => self.int("coins")? > 0,
            "feats" => {
                let claimed = self.list("claimed")?.clone();
                let mut any = false;
                for (j, (_, goal, title)) in self.ev()?.feats.iter().enumerate() {
                    if !claimed.iter().any(|c| c.as_str() == Some(title.as_str())) && self.measure(j)? >= *goal {
                        any = true;
                    }
                }
                any
            }
            "stars" => {
                let mut any = false;
                for h in self.ints("owned")? {
                    any |= self.can_star(p, h)?;
                }
                any
            }
            "apex" => self.int("unlocked")? >= 1 && self.g.get("apex").and_then(Value::as_str) != Some(p.today.as_str()),
            "dungeon" => self.tickets_left(p)? > 0,
            "ascend" => {
                let mut any = false;
                for h in self.owned_sorted()? {
                    let hu = h as usize;
                    if self.waiting(hu)? {
                        let c = self.ascend_cost(hu)?;
                        if self.missing(hu, &c)?.is_empty() {
                            any = true;
                        }
                    }
                }
                any
            }
            _ => false,
        })
    }

    // ------------------------------------------------------------ for the web adapter
    pub(crate) fn int_of(&self, k: &str) -> Step<i64> {
        self.int(k)
    }
    pub(crate) fn hero_value(&self, k: &str, h: usize) -> Step<i64> {
        self.at(k, h)
    }
    pub(crate) fn save(&self) -> &Map<String, Value> {
        &self.g
    }
    /// engine.effective
    pub(crate) fn effective_stage(&self, s: i64) -> Step<i64> {
        self.effective(s)
    }
    /// the rune bag entry k by name
    pub(crate) fn rune_label(&self, k: usize) -> Step<String> {
        let gear = need(self.gear, "tables")?;
        let bag = need(self.g.get("rune_bag").and_then(Value::as_array), "rune_bag")?;
        gear.rune_name(need(bag.get(k), "rune_bag")?)
    }
    /// kits.active(g, h, sid) as the fight's act tuple
    pub(crate) fn active_tuple(&mut self, p: &Pages, h: usize, sid: &str) -> Step<Value> {
        let s = self.skill_data(p, h, sid)?.clone();
        let level = self.skill_level(h, sid)?.max(1) + self.rune_levels(h, sid)?;
        let picks = self.picks_of(h, sid, 0)?;
        let choices: Vec<Option<usize>> = picks.iter().map(|v| v.as_u64().map(|x| x as usize)).collect();
        need(crate::skills::active_of(&s, level, &choices), "skill")
    }
    /// engine.better
    pub(crate) fn better_item(&self, i: &Value) -> Step<bool> {
        let h = field(i, 0)?;
        if !self.owns(h)? || !self.can_wear(i)? {
            return Ok(false);
        }
        Ok(self.rate(h as usize, Some(i))? > self.rate(h as usize, None)? + 1e-9)
    }
    /// engine.rates(g, s): gold, EXP and chests per second of the farm team
    pub(crate) fn farm_rates(&self, s: i64) -> Step<[f64; 3]> {
        let team = party::team(&self.g, self.data, 0)?;
        self.rates(&team, s)
    }
    /// engine.target
    pub(crate) fn target_slot(&self, i: &Value) -> Step<usize> {
        self.target(i)
    }

    // ------------------------------------------------------------ items
    /// forge.summary
    pub(crate) fn forge_summary(&self, p: &Pages, i: &Value) -> Step<Vec<String>> {
        if !party::truthy(Some(i)) {
            return Ok(vec![]);
        }
        let m = item_meta(i);
        let affixes = &p.t["forge"]["affixes"];
        let lines = need(i.get(5).and_then(Value::as_object), "item")?;
        let mut scores = vec![];
        for (k, v) in lines {
            scores.push(need(v.as_f64(), "item")? / need(affixes[k][2].as_f64(), "affix")?);
        }
        let q = if scores.is_empty() {
            "—".to_string()
        } else {
            let sum = super::gear::fsum(&scores, self.compensated);
            format!("{:.0}%", 100. * sum / scores.len() as f64)
        };
        let mg = |k: &str| m.and_then(|m| m.get(k));
        let set = mg("set").and_then(Value::as_i64).unwrap_or(0);
        let gems: Vec<String> = mg("gems").and_then(Value::as_array).map(|a| a.iter().map(py_str).collect()).unwrap_or_default();
        let mut out = vec![
            format!(
                "+{}  ★{}  {}  •  Roll {q}  {}",
                py_str(mg("level").unwrap_or(&json!(0))),
                py_str(mg("stars").unwrap_or(&json!(0))),
                st(&p.t["forge"]["sets"][set as usize])?,
                if party::truthy(mg("locked")) { "KHÓA" } else { "" }
            ),
            format!(
                "{}   {}   {}",
                mg("origin").map_or("Di sản".to_string(), py_str),
                mg("day").map_or(String::new(), py_str),
                gems.join(" ")
            ),
        ];
        if party::truthy(mg("unique")) {
            out.push("Độc bản • +20% sát thương boss".into());
        }
        if let Some(l) = mg("legend") {
            let legends = need(p.t["forge"]["legend"].as_array(), "tables")?;
            let row = &legends[num(l)?.rem_euclid(legends.len() as i64) as usize];
            out.push(format!("† {}: {}", st(&row[0])?, st(&row[1])?));
        }
        Ok(out)
    }
    /// forge.options
    pub(crate) fn forge_options(&self, p: &Pages, i: &Value) -> Step<Vec<String>> {
        let m = item_meta(i);
        let mg = |k: &str| m.and_then(|m| m.get(k));
        let f = &p.t["forge"];
        let rarity = field(i, 2)?;
        let asc = need(f["ascend"].as_array(), "tables")?;
        let pity = match mg("pity") {
            Some(v) if party::truthy(Some(v)) => format!(" +{} bảo hiểm", py_str(v)),
            _ => String::new(),
        };
        let up = if (rarity as usize) < asc.len() {
            let chance = num(&asc[rarity as usize])? + mg("pity").and_then(Value::as_i64).unwrap_or(0);
            format!("Thăng phẩm → {} ({}%{pity}) • 1 đá thăng", st(&p.t["rarity"][rarity as usize + 1])?, chance.min(100))
        } else {
            "Thăng phẩm (phẩm cao nhất) • —".into()
        };
        let level = mg("level").and_then(Value::as_i64).unwrap_or(0);
        let mut out = vec![
            if party::truthy(mg("locked")) { "Mở khóa" } else { "Khóa món này" }.to_string(),
            format!("Cường hóa +{level}/30   {} bụi", 2 * (level + 1)),
            "Thêm sao • dùng 1 bản trùng trong túi".into(),
            up,
        ];
        let lines = need(i.get(5).and_then(Value::as_object), "item")?;
        let name = |k: &str| -> Step<&str> { st(&f["affixes"][k][0]) };
        let reroll = num(&f["reroll_dust"])?;
        for (k, v) in lines {
            out.push(format!("Đổi {} +{}% • 1 đá đổi/{reroll} bụi", name(k)?, py_str(v)));
        }
        for (k, v) in lines {
            out.push(format!("Khắc {} +{}% (giữ, đổi dòng khác) • 1 đá khóa", name(k)?, py_str(v)));
        }
        for (k, v) in lines {
            out.push(format!("Tinh luyện {} +{}% • 1 đá tinh", name(k)?, py_str(v)));
        }
        let gear = need(self.gear, "tables")?;
        let holes = *need(gear.sockets.get((rarity as usize).min(gear.sockets.len() - 1)), "sockets")?;
        let have: Vec<Value> = mg("runes").and_then(Value::as_array).cloned().unwrap_or_default();
        for k in 0..holes as usize {
            out.push(format!(
                "Rune ô {}: {}",
                k + 1,
                if k < have.len() { format!("{} · Enter tháo", gear.rune_name(&have[k])?) } else { "trống · Enter khảm rune tốt nhất".into() }
            ));
        }
        Ok(out)
    }
}


/// v * n for a JSON number, printed as Python prints the product.
fn times(v: &Value, n: i64) -> Step<String> {
    if let Some(i) = v.as_i64() {
        return Ok((i * n).to_string());
    }
    let x = need(v.as_f64(), "number")? * n as f64;
    need(float_repr(x), "number")
}

/// format(x, ",g")
fn with_commas_g(s: &str) -> String {
    if s.contains('e') {
        return s.to_string();
    }
    let (sign, body) = s.strip_prefix('-').map_or(("", s), |b| ("-", b));
    let (int, frac) = body.split_once('.').map_or((body, None), |(a, b)| (a, Some(b)));
    let n: i64 = int.parse().unwrap_or(0);
    match frac {
        Some(f) => format!("{sign}{}.{f}", commas(n)),
        None => format!("{sign}{}", commas(n)),
    }
}
