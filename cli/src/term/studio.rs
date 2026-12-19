//! studio.py: read-only previews and isolated practice fights. Only explicit confirmations commit.
use super::bigscene::{self, Stage};
use super::colors::{self, GOOD, KEY, RARITY, TIER, TITLE};
use super::fight::Fight;
use super::game::{appearance, center, consts, form, form_heroes, hero, kit, kit_of, ljust, s, strs};
use super::replay::{scene_lines, Replay};
use super::screens::Calc;
use super::text::{commas, duration, wrap, Line};
use super::{int, num, truthy, Tint};
use serde_json::{json, Map, Value};

type G = Map<String, Value>;

pub const THEMES: [&str; 3] = ["Nguyên bản", "Hộ vệ băng", "Thiên giới"];

pub fn ink(text: &str, tint: i64) -> Line {
    Line::painted(text, vec![Tint::B(tint, true); text.chars().count()])
}

fn c(module: &str, name: &str) -> &'static Value {
    consts(module, name)
}

/// events.every_skin(h)
pub fn every_skin(h: i64) -> Vec<Value> {
    let name = hero(h);
    c("events", "SKINS").as_array().unwrap().iter().filter(|sk| sk["hero"].as_str() == Some(name.as_str())).cloned().collect()
}

fn skin_name(id: i64) -> String {
    c("events", "SKINS").as_array().unwrap().iter().find(|sk| int(&sk["id"]) == id).map(|sk| s(&sk["name"])).unwrap_or_default()
}

/// studio.costume
pub fn costume(h: i64, j: i64) -> Option<i64> {
    if j == 0 {
        return None;
    }
    let looks = every_skin(h);
    let n = looks.len() as i64;
    looks.get((j - 1).rem_euclid(n.max(1)) as usize).map(|sk| int(&sk["id"]))
}

/// kits.ids(h)
pub fn kit_ids(h: i64) -> Vec<String> {
    let k = kit_of(h);
    let a = k["actives"].as_array().map_or(0, Vec::len);
    let p = k["passives"].as_array().map_or(0, Vec::len);
    (0..a).map(|n| format!("a{n}")).chain((0..p).map(|n| format!("p{n}"))).collect()
}

/// kits.skill(h, sid)
pub fn kit_skill(h: i64, sid: &str) -> &'static Value {
    let k = kit_of(h);
    let n: usize = sid[1..].parse().unwrap_or(0);
    &k[if sid.starts_with('a') { "actives" } else { "passives" }][n]
}

fn owned_skin(g: &G, id: &Value) -> bool {
    g.get("skins").and_then(Value::as_array).is_some_and(|a| a.contains(id))
}

/// studio.theme: the look each team hero gets from a free palette
pub fn theme(g: &G, index: usize) -> Vec<(i64, Option<i64>)> {
    let mut out: Vec<(i64, Option<i64>)> = vec![];
    for h in g["team"].as_array().into_iter().flatten().map(int) {
        if h < 0 {
            continue;
        }
        let mut pick = if index == 0 { None } else { appearance(g, h) };
        if index != 0 {
            let want = if index == 1 { 0 } else { 2 };
            if let Some(sk) = every_skin(h).iter().find(|sk| owned_skin(g, &sk["id"]) && int(&sk["rarity"]) == want) {
                pick = Some(int(&sk["id"]));
            }
        }
        match out.iter_mut().find(|x| x.0 == h) {
            Some(x) => x.1 = pick,
            None => out.push((h, pick)),
        }
    }
    out
}

fn blank_unit() -> Value {
    afk_core::party::blank()
}

/// studio.preview: one staged cast of a skill
#[allow(clippy::too_many_arguments)]
pub fn preview(calc: &Calc, g: &G, h: i64, skin: Option<i64>, t: f64, width: i64, large: bool, sid: &str, height: i64) -> Vec<Line> {
    let mut view = g.clone();
    view.insert("appearance".into(), json!({h.to_string(): skin}));
    view.insert("uniform".into(), json!({}));
    view.insert("boss".into(), json!(true));
    view.insert("elapsed".into(), json!(t));
    view.insert("pet".into(), json!(-1));
    let u = calc.call(&view, "profile", &[json!(h), Value::Null]);
    let hp = int(&u[2]);
    let start = json!([0, [hp, 0, 0], [1000], [100, 0, 0], -1, [], "", 1]);
    let strike = json!([0.55, [hp, 0, 0], [750], [100, 0, 0], 0, [[3, -250, ""]], kit_skill(h, sid)["name"], 1]);
    let fight = Fight::from(json!({"team": [u, blank_unit(), blank_unit()], "frames": [start, strike], "enemy": 1000}));
    let recent = if t >= 0.55 { 2 } else { 1 };
    if large {
        return scene_lines(calc, &view, &fight, recent, width, 1., t, height);
    }
    let f = &fight.frames[recent - 1];
    super::battle_view::scene(&view, &fight, f, recent, width, 1., t).into_iter().map(|(a, b)| Line::painted(a, b)).collect()
}

/// studio.pet_details
pub fn pet_details(calc: &Calc, g: &G, j: i64) -> Vec<String> {
    let mut trial = g.clone();
    trial.insert("pet".into(), json!(j));
    let ju = j as usize;
    let pet = int(&g["pet"]);
    {
        let pets = trial.get_mut("pets").and_then(Value::as_array_mut).unwrap();
        let n = int(&pets[ju]);
        if n == 0 || (pet == j && n < 10) {
            pets[ju] = json!(n + 1);
        }
    }
    let bonus = |state: &G, stat: &str| -> i64 {
        let gains = calc.call(state, "pet_gains", &[]);
        c("engine", "PET_STAT").as_array().unwrap().iter().enumerate().filter(|(_, st)| st.as_str() == Some(stat)).map(|(k, _)| int(&gains[k])).sum()
    };
    let mut out = vec![];
    let mut seen = vec![];
    for k in [j, pet] {
        if seen.contains(&k) {
            continue;
        }
        seen.push(k);
        if k >= 0 {
            let stat = s(&c("engine", "PET_STAT")[k as usize]);
            out.push(format!("Đội · {} +{}% → +{}%", s(&c("engine", "PET_NAME")[k as usize]), bonus(g, &stat), bonus(&trial, &stat)));
        }
    }
    trial.get_mut("pets").and_then(Value::as_array_mut).unwrap()[ju] = json!(10);
    out.push("Lv10 · Hộ chủ hồi 5% HP một lần/trận".into());
    let gain = int(&calc.call(&trial, "pet_gains", &[])[ju]);
    out.push(format!("Lv10 ◆ {} · +{gain}% {}", s(&c("engine", "EVOLVED")[ju]), s(&c("engine", "PET_NAME")[ju])));
    out
}

fn picks_of(calc: &Calc, g: &G, h: i64, sid: &str) -> Vec<Option<i64>> {
    calc.call(g, "kit_state", &[json!(h), json!(sid)])["picks"].as_array().cloned().unwrap_or_default().iter().map(Value::as_i64).collect()
}

/// An action of the writer: (save, name, args) → message
pub type Act<'a> = dyn FnMut(&mut G, &str, &[Value]) -> Result<Value, String> + 'a;

/// studio.Dialog
#[derive(Clone, Debug, Default)]
pub struct Dialog {
    pub mode: String,
    pub hero: i64,
    pub row: i64,
    pub tier: i64,
    pub index: i64,
}

impl Dialog {
    pub fn new(mode: &str, hero: i64, row: i64, tier: i64, index: i64) -> Dialog {
        Dialog { mode: mode.into(), hero, row, tier, index }
    }

    fn sid(&self) -> String {
        kit_ids(self.hero)[self.row as usize].clone()
    }

    pub fn choices(&self) -> Vec<Value> {
        kit_skill(self.hero, &self.sid())["mods"][self.tier as usize].as_array().cloned().unwrap_or_default()
    }

    /// Dialog.handle: None while open, a message or "" on close
    pub fn handle(&mut self, key: &str, g: &mut G, calc: &Calc, act: &mut Act) -> Result<Option<String>, String> {
        if key == "esc" {
            return Ok(Some(String::new()));
        }
        if matches!(key, "left" | "right" | "up" | "down") {
            let size = match self.mode.as_str() {
                "branch" => self.choices().len() as i64,
                "theme" => 3,
                _ => 2,
            };
            self.index = (self.index + if matches!(key, "right" | "down") { 1 } else { -1 }).rem_euclid(size.max(1));
        }
        if !matches!(key, "\r" | "\n" | " ") {
            return Ok(None);
        }
        let msg;
        match self.mode.as_str() {
            "reset" => {
                let cost = int(c("kits", "RESET"));
                if int(&g["dust"]) < cost {
                    return Ok(Some(format!("Cần {cost} bụi")));
                }
                msg = act(g, "reset_kit", &[json!(self.hero)])?;
            }
            "branch" => {
                let sid = self.sid();
                let before = picks_of(calc, g, self.hero, &sid)[self.tier as usize];
                msg = act(g, "choose", &[json!(self.hero), json!(sid), json!(self.tier), json!(self.index)])?;
                if picks_of(calc, g, self.hero, &sid)[self.tier as usize] == before {
                    return Ok(Some(s(&msg)));
                }
            }
            "theme" => {
                let selected = theme(g, self.index as usize);
                let index = self.index;
                let looks = g.entry("appearance").or_insert_with(|| json!({}));
                for (h, v) in &selected {
                    looks[h.to_string()] = json!(v);
                }
                let uniform = g.entry("uniform").or_insert_with(|| json!({}));
                for (h, _) in &selected {
                    uniform[h.to_string()] = json!(index);
                }
                return Ok(Some(format!("{} · đổi dáng {} tướng", THEMES[index as usize], selected.len())));
            }
            _ => return Ok(Some(String::new())),
        }
        act(g, "changed", &[])?;
        Ok(Some(s(&msg)))
    }

    /// Dialog.render
    pub fn render(&self, calc: &Calc, g: &G, w: i64, height: i64, t: f64) -> Vec<Line> {
        let (h, j) = (self.hero, self.row);
        let mut footer = " Esc trở về".to_string();
        let mut title = hero(h);
        let mut body: Vec<Line> = vec![];
        let plain = |v: String| Line::plain(v);
        match self.mode.as_str() {
            "reset" => {
                title += " · HOÀN ĐIỂM";
                body = vec![
                    plain(format!(" Phí {} bụi · đang có {}", int(c("kits", "RESET")), int(&g["dust"]))),
                    plain(" Gỡ chiêu và xóa mọi nhánh đã chọn.".into()),
                    plain(" Không trả lại sách hay ngọc đã dùng.".into()),
                ];
                footer = " Enter xác nhận   Esc hủy".into();
            }
            "branch" => {
                let sid = self.sid();
                let opts = self.choices();
                let picks = picks_of(calc, g, h, &sid);
                let old = picks[self.tier as usize];
                let skill = kit_skill(h, &sid);
                title = format!("{} · Lv{}", s(&skill["name"]), int(&c("kits", "TIERS")[self.tier as usize]));
                let price = if old.is_some_and(|o| o != self.index) { int(c("kits", "REMOD")) } else { 0 };
                let cost = if price != 0 { format!("{price} ngọc · có {}", int(&g["prisms"])) } else { "Miễn phí".into() };
                let pick = &opts[self.index as usize];
                body = vec![ink(&format!(" › {} · {cost}", s(&pick["name"])), KEY), plain(format!(" {}", s(&pick["desc"])))];
                if let Some(o) = old {
                    body.push(plain(format!(" Đang dùng · {}", s(&opts[o as usize]["name"]))));
                }
                let mut trial = g.clone();
                let mut new_picks: Vec<Value> = picks.iter().map(|p| json!(p)).collect();
                new_picks[self.tier as usize] = json!(self.index);
                let kit = trial.get_mut("kit").unwrap();
                let slot = if kit.is_array() { &mut kit[h as usize] } else { &mut kit[h.to_string()] };
                if !slot["mods"].is_object() {
                    slot["mods"] = json!({});
                }
                slot["mods"][&sid] = Value::Array(new_picks);
                for (heading, source) in [("Hiện tại", g), ("Sau đổi", &trial)] {
                    let d = s(&calc.call(source, "kit_state", &[json!(h), json!(sid)])["describe"]);
                    body.extend(wrap(&format!("{heading} · {d}"), w - 3).into_iter().map(|p| plain(format!(" {p}"))));
                }
                for (n, x) in opts.iter().enumerate() {
                    body.push(plain(format!("{}{}", if n as i64 == self.index { " ● " } else { " ○ " }, s(&x["name"]))));
                }
                footer = " ←→ Xem   Enter chọn   Esc hủy".into();
            }
            "theme" => {
                title = format!("TRANG PHỤC ĐỘI · {}", THEMES[self.index as usize]);
                let selected = theme(g, self.index as usize);
                for who in g["team"].as_array().into_iter().flatten().map(int) {
                    if who < 0 {
                        continue;
                    }
                    let name = match selected.iter().find(|x| x.0 == who) {
                        None => "Giữ nguyên · chưa có".to_string(),
                        Some((_, None)) => "Mặc định".into(),
                        Some((_, Some(id))) => skin_name(*id),
                    };
                    body.push(plain(format!(" {} {name}", ljust(&hero(who), 7))));
                }
                body.push(plain(" Chỉ thay dáng, giữ nguyên chỉ số".into()));
                if w >= 54 && height >= 17 {
                    let mut dressed = g.clone();
                    dressed.insert("appearance".into(), Value::Object(selected.iter().map(|(k, v)| (k.to_string(), json!(v))).collect()));
                    dressed.insert("uniform".into(), Value::Object(selected.iter().map(|(k, _)| (k.to_string(), json!(self.index))).collect()));
                    let mut stage = Stage::new(w - 2, 0);
                    for (n, (who, _)) in selected.iter().enumerate() {
                        stage.blit(0, n as i64 * 17, &bigscene::hero_rows(&dressed, *who, t, 0, false), None);
                    }
                    body.extend(stage.lines().into_iter().take(9).map(|(a, b)| Line::painted(a, b)));
                }
                footer = " ←→ Bộ   Enter áp dụng   Esc hủy".into();
            }
            "pet" => {
                title = format!("{} → {}", s(&c("engine", "PETS")[j as usize]), s(&c("engine", "EVOLVED")[j as usize]));
                body = pet_details(calc, g, j).into_iter().map(|v| plain(format!(" {v}"))).collect();
                if height >= 18 {
                    let forms: Vec<bool> = if w >= 55 { vec![false, true] } else { vec![self.index != 0] };
                    let size = 26.min(2 * (height - 8)).max(0) as usize;
                    let arts: Vec<_> = forms.iter().map(|&f| super::chibi::portrait(j, Some(i64::from(f)), t, size, &Value::Null, true)).collect();
                    let n = arts.iter().map(Vec::len).min().unwrap_or(0);
                    for y in 0..n {
                        let text = arts.iter().map(|a| a[y].0.clone()).collect::<Vec<_>>().join("  ");
                        let mut tints = vec![];
                        for a in &arts {
                            tints.extend(a[y].1.iter().copied());
                            tints.extend([Tint::No, Tint::No]);
                        }
                        tints.truncate(tints.len() - 2);
                        body.push(Line::painted(text, tints));
                    }
                } else {
                    let a = strs(&c("engine", "PET_SPRITE")[j as usize]);
                    let b = strs(&c("engine", "PET_EVOLVED")[j as usize]);
                    for (x, y) in a.iter().zip(&b) {
                        body.push(plain(format!("   {x}    →    {y}")));
                    }
                }
                if w < 55 {
                    footer = " ←→ Dạng   Esc về".into();
                }
            }
            "skin" => {
                let skin = costume(h, j);
                title += &format!(" · {}", skin.map_or("Mặc định".to_string(), skin_name));
                let large = w >= 76 && height >= 17 && self.index == 0;
                let mut trial = g.clone();
                trial.insert("effects".into(), json!("normal"));
                let mut sid = "a0".to_string();
                if h < form_heroes() {
                    let n = form(g, h);
                    trial.insert("_preview_form".into(), json!(n));
                    title += &format!(" · {}", s(&c("forms", "NAMES")[h as usize][n as usize]));
                    if n == 4 {
                        sid = format!("a{}", int(&c("forms", "SIGNATURE")[h as usize]));
                    }
                }
                body = preview(calc, &trial, h, skin, t, w, large, &sid, height);
                footer = if w >= 76 && height >= 17 { " ←→ Cỡ cảnh   Esc về" } else { " Cảnh nhỏ · Esc về" }.into();
            }
            _ => {
                let sid = kit_ids(h)[j as usize].clone();
                title += &format!(" · {}", s(&kit_skill(h, &sid)["name"]));
                let state = calc.call(g, "kit_state", &[json!(h), json!(sid)]);
                body = wrap(&s(&state["describe"]), w - 3).into_iter().map(|p| plain(format!(" {p}"))).collect();
                if int(&state["level"]) < int(&state["cap"]) {
                    body.extend(wrap(&format!("Cấp sau · {}", s(&state["preview"])), w - 3).into_iter().map(|p| plain(format!(" {p}"))));
                }
                let available = height - body.len() as i64 - 2;
                if sid.starts_with('a') && w >= 80 && available >= bigscene::ROWS && !g.get("_classic").is_some_and(truthy) {
                    let tall = height >= 44 && available >= bigscene::ROWS + 12;
                    body.extend(preview(calc, g, h, appearance(g, h), t, w, true, &sid, if tall { 44 } else { 32 }));
                } else if let Some(index) = sid.strip_prefix('a') {
                    let n: usize = index.parse().unwrap_or(0);
                    let rows = super::gallery::skill_panel(h as usize, n, (t / 1.35).min(1.));
                    let k = rows.len().saturating_sub(1);
                    body.extend(rows.into_iter().take(k).map(|(a, b)| Line::painted(a, b)));
                } else {
                    body.push(plain(" Nội tại · hiệu lực khi lắp".into()));
                }
            }
        }
        let mut out = vec![ink(&format!("  {title}"), TITLE)];
        out.extend(body.into_iter().take((height - 2).max(0) as usize));
        out.push(Line::plain(footer));
        out
    }
}

/// engine.bonds: team bonuses as (text, element, field, value)
pub fn bonds(team: &[Value]) -> Vec<(String, Option<i64>, &'static str, i64)> {
    let units: Vec<&Value> = team.iter().filter(|u| !super::game::blank_raw(u)).collect();
    let mut out = vec![];
    let elements: Vec<i64> = units.iter().map(|u| int(&u[20])).filter(|&e| e != 0).collect();
    let mut kinds = elements.clone();
    kinds.sort_unstable();
    kinds.dedup();
    for &el in &kinds {
        if elements.iter().filter(|&&e| e == el).count() >= 2 {
            out.push((format!("2 tướng hệ {}: +15% ST nguyên tố", s(&c("arena", "ELEMENTS")[el as usize])), Some(el), "elem", 15));
        }
    }
    if kinds.len() >= 3 {
        out.push(("3 hệ khác nhau: cả đội +8% ATK".into(), None, "atk", 8));
    }
    let kits: Vec<i64> = units.iter().map(|u| kit(int(&u[0]))).collect();
    let healers: Vec<i64> = c("engine", "HEALERS").as_array().unwrap().iter().map(int).collect();
    if kits.contains(&0) && kits.iter().any(|k| healers.contains(k)) {
        out.push(("Tank + hồi máu: cả đội +10% HP".into(), None, "hp", 10));
    }
    out
}

/// studio.Practice: a copy of the party; edits never reach the save
pub struct Practice {
    pub g: G,
    pub stage: i64,
    pub row: usize,
    pub elements: [Option<i64>; 3],
    pub skills: [Option<String>; 3],
    pub replay: Option<Replay>,
    pub result: String,
    pub still: bool,
}

impl Practice {
    pub fn new(g: &G) -> Practice {
        let mut copy: G = g.iter().filter(|(k, _)| !matches!(k.as_str(), "_catalog" | "bag" | "history")).map(|(k, v)| (k.clone(), v.clone())).collect();
        copy.insert("bag".into(), json!([]));
        copy.shift_remove("snapshot");
        let stage = int(&g["frontier"]).clamp(1, 100);
        Practice { g: copy, stage, row: 0, elements: [None; 3], skills: [None, None, None], replay: None, result: String::new(), still: false }
    }

    pub fn team(&self) -> Vec<Value> {
        let m = afk_core::mobile::Mobile::new(None, Some("practice"), vec![], 0.);
        m.practice_team(&self.g, &self.skills, &self.elements).unwrap_or_else(|_| vec![blank_unit(), blank_unit(), blank_unit()])
    }

    fn team_ids(&self) -> Vec<i64> {
        self.g["team"].as_array().into_iter().flatten().map(int).collect()
    }

    /// Practice.handle
    pub fn handle(&mut self, key: &str, now: f64, still: bool) -> Option<String> {
        let enter = matches!(key, "\r" | "\n" | " ");
        if let Some(r) = self.replay.as_mut() {
            if enter || key == "esc" {
                if r.done {
                    self.replay = None;
                } else {
                    r.done = true;
                }
            } else if key == "r" && !still {
                r.restart(now);
            } else if key == "f" && !r.done {
                let elapsed = (now - r.start) * r.speed;
                r.speed = (r.speed * 2.).min(32.);
                r.start = now - elapsed / r.speed;
            }
            return None;
        }
        if key == "esc" {
            return Some(String::new());
        }
        let i = self.row;
        let team = self.team_ids();
        let h = team[i];
        if matches!(key, "up" | "down") {
            self.row = (i as i64 + if key == "down" { 1 } else { -1 }).rem_euclid(3) as usize;
        } else if matches!(key, "left" | "right") {
            let mut available: Vec<i64> = super::panels::owned_of(&self.g).into_iter().filter(|x| *x == h || !team.contains(x)).collect();
            if team.iter().enumerate().any(|(k, x)| k != i && *x >= 0) {
                available.push(-1);
            }
            let at = available.iter().position(|x| *x == h).unwrap_or(0) as i64;
            let next = available[(at + if key == "right" { 1 } else { -1 }).rem_euclid(available.len() as i64) as usize];
            self.g.get_mut("team").unwrap()[i] = json!(next);
            self.elements[i] = None;
            self.skills[i] = None;
        } else if key == "e" && h >= 0 {
            let opts = [None, Some(1), Some(2), Some(3)];
            let at = opts.iter().position(|x| *x == self.elements[i]).unwrap_or(0);
            self.elements[i] = opts[(at + 1) % 4];
        } else if key == "k" && h >= 0 {
            let mut opts: Vec<Option<String>> = vec![None];
            opts.extend(kit_ids(h).into_iter().filter(|x| x.starts_with('a')).map(Some));
            let at = opts.iter().position(|x| *x == self.skills[i]).unwrap_or(0);
            self.skills[i] = opts[(at + 1) % opts.len()].clone();
        } else if key == "[" || key == "]" {
            self.stage = (self.stage + if key == "]" { 1 } else { -1 }).clamp(1, 100);
        } else if enter {
            self.still = still;
            let m = afk_core::mobile::Mobile::new(None, Some("practice"), vec![], 0.);
            let raw = m.practice_fight(&self.g, self.team(), self.stage).unwrap_or(Value::Null);
            let fight = Fight::from(raw);
            let combos = c("scenery", "COMBOS").as_object().unwrap();
            let counts: Vec<&String> = fight.frames.iter().map(|f| &f.skill).filter(|sk| combos.contains_key(sk.as_str())).collect();
            let mut order: Vec<&String> = vec![];
            for sk in &counts {
                if !order.contains(sk) {
                    order.push(sk);
                }
            }
            self.result = order.iter().map(|sk| format!("{sk} ×{}", counts.iter().filter(|x| x == &sk).count())).collect::<Vec<_>>().join(" · ");
            if self.result.is_empty() {
                self.result = "Chưa kích hoạt combo".into();
            }
            self.replay = Some(Replay::new(vec![("Tập".into(), self.stage, true, fight, None)], &self.result, "practice", self.g.clone(), now, 1., vec![], still));
        }
        None
    }

    /// Practice.render
    pub fn render(&mut self, calc: &Calc, w: i64, height: i64, now: f64) -> Vec<Line> {
        if let Some(r) = self.replay.as_mut() {
            let mut lines = r.render(calc, now, w, height);
            if r.done {
                let n = lines.len();
                lines[n - 1] = Line::plain(if self.still { " Enter về tập   Esc" } else { " Enter về tập   R xem lại   Esc" });
                if !r.battles.last().unwrap().3.win {
                    let parts: Vec<Line> = wrap(&self.result, w - 3).into_iter().map(|p| Line::plain(format!(" {p}"))).collect();
                    lines.splice(1..1, parts);
                }
            }
            if lines.len() as i64 > height {
                let last = lines.last().unwrap().clone();
                lines.truncate((height - 1).max(0) as usize);
                lines.push(last);
            }
            return lines;
        }
        let team = self.team();
        let mut lines = vec![ink(&format!(" PHÒNG TẬP   ·   Boss {}   ·   Miễn phí", self.stage), TITLE)];
        let elements = c("arena", "ELEMENTS");
        for (i, u) in team.iter().enumerate() {
            let text = if super::game::blank_raw(u) {
                "Trống".to_string()
            } else {
                format!(
                    "{}  {}  {}",
                    ljust(&hero(int(&u[0])), 6),
                    ljust(&s(&elements[int(&u[20]) as usize]), 5),
                    if self.skills[i].is_some() { s(&u[22][0][0]) } else { "Chiêu đang lắp".into() }
                )
            };
            lines.push(if i == self.row { ink(&format!(" › {text}"), KEY) } else { Line::plain(format!("   {text}")) });
        }
        for t in ["", " ↑↓ Ô  ←→ Tướng  E Hệ  K Chiêu  [ ] Ải", " Chỉ mô phỏng · không tiêu đồ hay nhận quà", " Chiêu chưa học thử ở Lv1 · hệ thử áp dụng cho mọi đòn", ""] {
            lines.push(Line::plain(t));
        }
        lines.extend(bonds(&team).into_iter().map(|b| Line::plain(format!(" ✦ {}", b.0))));
        if height >= 21 && w >= 57 {
            if !self.g.get("_classic").is_some_and(truthy) {
                let mut stage = Stage::new(w - 2, 0);
                for (slot, u) in team.iter().enumerate() {
                    if !super::game::blank_raw(u) {
                        let h = int(&u[0]);
                        let rows = super::pixel::rows(&self.g, h, form(&self.g, h), appearance(&self.g, h), now, (13, 8), 0, false);
                        stage.blit(0, 2 + slot as i64 * 16, &rows, None);
                    }
                }
                let art: Vec<Line> = stage.lines().into_iter().take(4).map(|(a, b)| Line::painted(a, b)).collect();
                lines.splice(4..4, art);
            } else {
                for y in 0..4 {
                    let row = team
                        .iter()
                        .map(|u| center(&if super::game::blank_raw(u) { " ".to_string() } else { super::battle_view::look(&self.g, int(&u[0])).0[y].clone() }, 13))
                        .collect::<Vec<_>>()
                        .join("   ");
                    lines.insert(4 + y, Line::plain(format!("   {row}")));
                }
            }
            let names = team.iter().map(|u| center(&if super::game::blank_raw(u) { "—".to_string() } else { hero(int(&u[0])) }, 13)).collect::<Vec<_>>().join("   ");
            lines.insert(8, Line::plain(format!("   {names}")));
        }
        lines.push(ink(" COMBO · 2 hệ khác nhau trong 2 giây", TITLE));
        for (name, desc) in c("scenery", "COMBOS").as_object().unwrap() {
            lines.push(Line::plain(format!(" {} {}", ljust(name, 11), s(desc))));
        }
        lines.truncate((height - 1).max(0) as usize);
        lines.push(Line::plain(" Enter đánh thử   Esc thoát"));
        lines
    }
}

/// studio.Reveal: a short card for rare finds
#[derive(Clone, Debug)]
pub struct Reveal {
    pub page: String,
    pub name: String,
    pub tint: i64,
    pub end: f64,
    pub rare: bool,
    pub pet: i64,
    pub detail: String,
    /// studio.Transformation in place of a card
    pub transform: Option<(G, i64)>,
}

impl Reveal {
    pub fn new(page: &str, name: &str, tint: i64, end: f64, rare: bool, pet: i64, detail: &str) -> Reveal {
        Reveal { page: page.into(), name: name.into(), tint, end, rare, pet, detail: detail.into(), transform: None }
    }

    /// studio.Transformation(view, hero, now)
    pub fn transformation(view: &G, hero: i64, now: f64) -> Reveal {
        Reveal { page: "ascend".into(), name: String::new(), tint: 0, end: now + 1.6, rare: true, pet: -1, detail: String::new(), transform: Some((view.clone(), hero)) }
    }

    /// Reveal.draw / Transformation.draw
    pub fn draw(&self, lines: &mut Vec<Line>, w: i64, h: i64, now: f64, still: bool, mono: f64) {
        if let Some((g, hero_id)) = &self.transform {
            return transformation(g, *hero_id, self.end, lines, w, h, now, still);
        }
        let phase = if still { 3 } else { ((self.end - now) * 6.) as i64 }.rem_euclid(4);
        let star = if self.rare { "✦✧✶✧".chars().nth(phase as usize).unwrap().to_string() } else { "◇".into() };
        let label = format!("{star}  {}  {star}", self.name);
        lines[0] = ink(&center(&label, 92.min(w - 1).max(0) as usize), self.tint);
        if matches!(self.page.as_str(), "o" | "i" | "forge") && self.rare && h >= 10 && w >= 48 {
            let size = (w - 5).min(64);
            let left = " ".repeat(((w - size - 2) / 2) as usize);
            let border = "─".repeat(size as usize);
            let gap = (3 + phase) as usize;
            let sparkle = format!("{}◇{}", center("✦", gap), center("✦", gap));
            let mut chest = vec!["╭───────╮".to_string(), "╞═══◆═══╡".into(), "╰───────╯".into()];
            if phase < 2 {
                chest[0] = "╱───────╲".into();
            }
            let action = if self.page == "o" { "E tự mặc   Enter xem đồ" } else { "Enter xem đồ" };
            let mut card = vec![sparkle];
            card.extend(chest);
            card.extend([self.name.clone(), self.detail.clone(), action.into()]);
            let mut out = vec![ink(&format!("{left}╭{border}╮"), self.tint)];
            for (n, text) in card.iter().enumerate() {
                let cut: String = text.chars().take(size as usize).collect();
                let row = format!("{left}│{}│", center(&cut, size as usize));
                let len = row.chars().count() as i64;
                let paint = if n == 4 {
                    let r = if self.tint == RARITY[5] { 5 } else { 4 };
                    (0..len).map(|i| colors::shine(r, i, len, now)).collect()
                } else {
                    vec![Tint::C(self.tint); len as usize]
                };
                out.push(Line::painted(row, paint));
            }
            out.push(ink(&format!("{left}╰{border}╯"), self.tint));
            *lines = out;
            return;
        }
        if self.pet >= 0 && w >= 72 && h >= 19 {
            let evolved = self.rare && (still || self.end - now < 1.45);
            let art = super::chibi::portrait(self.pet, Some(i64::from(evolved)), if still { 0.8 } else { mono }, 22, &Value::Null, true);
            for (y, (text, tints)) in art.iter().enumerate() {
                let y = y + 2;
                let Some(line) = lines.get(y) else { break };
                let Some(choice) = line.choice else { continue };
                let x = (choice.1 + 3) as usize;
                let chars: Vec<char> = line.text.chars().collect();
                let n = text.chars().count();
                let before: String = chars.iter().take(x).collect();
                let after: String = chars.iter().skip(x + n).collect();
                let colors = line.colors.clone().unwrap_or_else(|| vec![Tint::No; chars.len()]);
                let mut paint: Vec<Tint> = colors.iter().take(x).copied().collect();
                paint.extend(tints.iter().copied());
                paint.extend(colors.iter().skip(x + n).copied());
                let mut new = Line::painted(format!("{before}{text}{after}"), paint);
                new.choice = Some(choice);
                lines[y] = new;
            }
        }
        if self.rare && lines.len() as i64 + 2 <= h {
            let width = 64.min(w - 3);
            let p = phase as usize;
            let rule = format!("{} ✧ {} ✧ {}", "─".repeat(p), "━".repeat((width - 9 - 2 * phase).max(0) as usize), "─".repeat(p));
            lines.push(ink(&center(&rule, width.max(0) as usize), self.tint));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn transformation(g: &G, hero_id: i64, end: f64, lines: &mut Vec<Line>, w: i64, h: i64, now: f64, still: bool) {
    let n = unlocked(g, hero_id);
    let elapsed = if still || g.get("effects").and_then(Value::as_str) == Some("low") { 1.6 } else { now - end + 1.6 };
    let names = c("forms", "NAMES");
    let title = format!(
        "{} · {}",
        if n == 4 { "HÓA THẦN".to_string() } else { format!("ĐỘT PHÁ {}", afk_core::pyjson::py_str(&c("forms", "LEVELS")[n as usize])) },
        s(&names[hero_id as usize][n as usize])
    );
    if h < 13 || w < 40 || g.get("_classic").is_some_and(truthy) {
        let cut: String = title.chars().take((w - 1).max(0) as usize).collect();
        lines[0] = ink(&cut, TITLE);
        return;
    }
    let size = if h >= 40 && w >= 56 { (48, 72) } else if h >= 16 { (24, 24) } else { (16, 18) };
    let art = super::pixel::rows(g, hero_id, n - i64::from(elapsed < 0.62), appearance(g, hero_id), elapsed, size, i64::from((0.3..0.9).contains(&elapsed)), elapsed < 0.65);
    let pad = " ".repeat(((w - 1 - size.0) / 2).max(0) as usize);
    let mut out = vec![ink(&center(&title, (w - 1).max(0) as usize), TITLE)];
    for (row, (text, tints)) in art.into_iter().enumerate() {
        let mut chars: Vec<char> = text.chars().collect();
        let mut tints = tints;
        if (0.3..1.2).contains(&elapsed) {
            for (i, (x, y)) in [(1, 4), (2, 2), (5, 1), (8, 2), (14, 1), (18, 3), (21, 2)].into_iter().enumerate() {
                if row == y && (i as f64) < (elapsed - 0.3) * 16. && x < chars.len() {
                    chars[x] = '✦';
                    tints[x] = Tint::C(229);
                }
            }
        }
        let mut paint = vec![Tint::No; pad.chars().count()];
        paint.extend(tints);
        out.push(Line::painted(format!("{pad}{}", chars.into_iter().collect::<String>()), paint));
    }
    out.push(Line::plain(" Nhấn phím để bỏ qua"));
    *lines = out;
}

/// forms.unlocked
pub fn unlocked(g: &G, h: i64) -> i64 {
    if g.get("reborn").is_some_and(|r| truthy(&r[h as usize])) {
        return 4;
    }
    if g.get("breaks").is_some_and(truthy) {
        (int(&g["breaks"][h as usize]) / 5).min(3)
    } else {
        0
    }
}

/// studio.acquired: a new skin or pet after an activity
pub fn acquired(calc: &Calc, g: &G, page: &str, before: &[i64], skins: usize, now: f64) -> Option<Reveal> {
    let have = g["skins"].as_array().map_or(0, Vec::len);
    if have > skins {
        let id = int(&g["skins"][have - 1]);
        return Some(Reveal::new(page, &format!("SKIN MỚI · {}", skin_name(id)), 213, now + 2.6, true, -1, ""));
    }
    for (i, n) in g["pets"].as_array().into_iter().flatten().map(int).enumerate() {
        if n > before.get(i).copied().unwrap_or(0) && (n == 1 || n == 10) {
            let title = if n == 10 { "TIẾN HÓA" } else { "BẠN MỚI" };
            let name = s(&calc.call(g, "pet_name", &[json!(i)]));
            return Some(Reveal::new(page, &format!("{title} · {name}"), int(&c("showcase", "PET_TINT")[i]), now + 2.6, n == 10, i as i64, ""));
        }
    }
    None
}

/// studio.loot_card: the best of the items just opened
pub fn loot_card(calc: &Calc, items: &[Value], now: f64) -> Reveal {
    let mut item = &items[0];
    for i in items {
        if int(&i[2]) > int(&item[2]) {
            item = i;
        }
    }
    let (h, slot, r) = (int(&item[0]), int(&item[1]), int(&item[2]));
    let title = format!("{} · {} · {}", s(&c("engine", "RARITY")[r as usize]).to_uppercase(), s(&c("engine", "NAMES")[slot as usize][h as usize]), hero(h));
    let detail = if item.as_array().map_or(0, Vec::len) > 4 { format!("Lv{}   {}", afk_core::pyjson::py_str(&item[4]), calc.views.main_text(item).unwrap_or_default()) } else { String::new() };
    Reveal::new("o", &title, RARITY[r as usize], now + if r >= 4 { 3. } else { 1.2 }, r >= 4, -1, &detail)
}

/// engine.snapshot: a few numbers to compare after an offline catch-up
pub fn snapshot(g: &G) -> Value {
    let sum = |v: Option<&Value>| -> i64 {
        match v {
            Some(Value::Object(m)) => m.values().map(int).sum(),
            Some(Value::Array(a)) => a.iter().map(int).sum(),
            _ => 0,
        }
    };
    let p = &g["pending"];
    json!({
        "stamp": g["stamp"],
        "gold": g["gold"],
        "xp": g["xp"],
        "best": g["best"],
        "keys": sum(g.get("keys")),
        "stones": sum(g.get("stones")),
        "coins": p.get("coins").cloned().unwrap_or(json!(0)),
        "chests": super::screens::loot_count(p),
        "unopened": p["chests"],
        "record": g["record"],
        "levels": g["level"],
        "bag": g["bag"].as_array().map_or(0, Vec::len),
        "bosses": g["tally"]["bosses"],
        "kills": g["tally"]["kills"],
    })
}

/// studio.welcome: what an offline catch-up brought
pub fn welcome(g: &G, before: &G) -> Vec<Line> {
    let now = snapshot(g);
    let before = &Value::Object(before.clone());
    let d = |k: &str| int(&now[k]) - int(&before[k]);
    let mut lines = vec![
        ink(&format!("  ✦  TRỞ VỀ  ·  {}", duration(num(&now["stamp"]) - num(&before["stamp"]))), TITLE),
        Line::plain(""),
        ink("  ĐÃ VÀO VÍ", KEY),
        Line::plain(format!("  +{} vàng   +{} EXP", commas(d("gold")), commas(d("xp")))),
        Line::plain(format!("  {} quái   {} boss   +{} chìa", commas(d("kills")), d("bosses"), d("keys"))),
        ink(&format!("  CHỜ NHẬN   {} rương mới · {} xu mới", d("chests"), d("coins")), KEY),
    ];
    let limit = 3600 * (12 + int(&g["runes"][3]));
    if num(&g["stamp"]) - num(&before["stamp"]) > limit as f64 {
        lines[1] = Line::plain(format!("  Giới hạn AFK {} giờ", limit / 3600));
    }
    let chests = c("engine", "CHEST").as_array().unwrap();
    let mut tiers = vec![0; chests.len()];
    if let Some(u) = now["unopened"].as_object() {
        for (key, n) in u {
            let tier: usize = key.split(':').nth(1).and_then(|v| v.parse().ok()).unwrap_or(0);
            tiers[tier] += int(n) - before["unopened"].get(key).map_or(0, int);
        }
    }
    for tier in (0..tiers.len()).rev() {
        if tiers[tier] != 0 {
            lines.push(ink(&format!("  ◇ Rương {} ×{}", s(&chests[tier]), tiers[tier]), TIER[tier]));
        }
    }
    let (a, b) = (int(&before["record"]), int(&now["record"]));
    if b > a {
        lines.push(ink(&format!("  Kỷ lục ải {a} → {b}"), GOOD));
        for (page, need) in c("onboard", "OPEN_AT").as_object().unwrap() {
            let need = int(need);
            if a < need && need <= b {
                lines.push(Line::plain(format!("  Mở · {}", super::progress::label(page))));
            }
        }
    }
    for i in super::panels::owned_of(g) {
        let (x, y) = (int(&before["levels"][i as usize]), int(&now["levels"][i as usize]));
        if y > x {
            lines.push(Line::plain(format!("  {} Lv{x} → {y}", hero(i))));
        }
    }
    lines
}
