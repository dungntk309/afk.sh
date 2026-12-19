//! The main screen of afk_sh/battle_view.py: home_stats, dashboard, combat
//! and advice, with onboard.recap/recent and progress.todo.
use super::battle_view::{bar, effect, scene as small_scene, wave_label};
use super::colors::{BAD, DIM, GOOD, HERO as HERO_TINT, KEY, TITLE};
use super::fight::{Fight, Frame, Unit};
use super::game::{boss_name, boss_trait, consts, hero, ljust, monster, rjust, s, strs, zone};
use super::text::{colored, commas, duration, number, pct0, sci0, section, short, Line};
use super::{bigscene, int, num, truthy, Tint, DATA};
use afk_core::view::Views;
use serde_json::{json, Map, Value};

/// Engine answers for a screen, at the wall clock `now` (afk_core::mobile::term).
pub struct Calc {
    pub now: f64,
    pub views: Views,
    queries: std::cell::RefCell<afk_core::mobile::TermQueries>,
}

impl Calc {
    pub fn new(now: f64) -> Calc {
        Calc { now, queries: std::cell::RefCell::new(afk_core::mobile::TermQueries::new(now)), views: Views::bundled().expect("bundled tables") }
    }
    pub fn call(&self, g: &Map<String, Value>, name: &str, args: &[Value]) -> Value {
        // These queries only read equipped gear, hero stats or the item
        // passed in args. Avoid copying every unequipped item per HUD row.
        // A saved auto set can equip items straight from the bag.
        let skip_bag = !g.get("auto_sets").is_some_and(truthy) && matches!(name, "team_cp" | "rates" | "reward" | "lineup" | "xp_progress" | "can_wear" | "better" | "profile" | "trial");
        let state = g.iter()
            .filter(|(k, _)| !k.starts_with('_') && !(skip_bag && *k == "bag"))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        self.queries.borrow_mut().query(state, name, args, self.now).unwrap_or(Value::Null)
    }
    pub fn team_cp(&self, g: &Map<String, Value>) -> i64 {
        int(&self.call(g, "team_cp", &[]))
    }
    pub fn rates(&self, g: &Map<String, Value>, s: i64) -> [f64; 3] {
        let r = self.call(g, "rates", &[json!(s)]);
        [num(&r[0]), num(&r[1]), num(&r[2])]
    }
    pub fn todo(&self, g: &Map<String, Value>) -> Vec<String> {
        let steps = DATA["steps"].as_array().map_or(0, Vec::len);
        strs(&self.call(g, "todo", &[json!(steps)]))
    }
}

pub fn loot_count(p: &Value) -> i64 {
    Views::loot_count(p).unwrap_or(0)
}
pub fn loot_g(g: &Map<String, Value>) -> i64 {
    loot_count(&json!({"chests": g.get("chests")}))
}
pub fn cp(u: &Unit) -> i64 {
    Views::cp(&u.raw).unwrap_or(0)
}

/// home_stats's fmt
fn fmt(n: f64) -> String {
    if n < 10000. {
        commas(n as i64)
    } else if n < 1e12 {
        number(n)
    } else {
        sci0(n)
    }
}

/// battle_view.home_stats: formation rows beside the wallet
pub fn home_stats(calc: &Calc, g: &Map<String, Value>, w: i64, team: &[Unit], frame: Option<&Frame>) -> Vec<Line> {
    let span = (w - 3).min(104);
    let split = if span < 84 { span - 32 } else { span - 38 };
    let wide = split >= 46;
    let waiting = loot_count(&g["pending"]);
    let [gold, xp, chests] = calc.rates(g, int(&g["stage"]));
    let income = [
        ("Vàng", fmt(num(&g["gold"])), String::new(), fmt(super::pyround(gold) as f64), 221),
        ("EXP", fmt(num(&g["xp"])), String::new(), fmt(super::pyround(xp) as f64), 117),
        ("Rương", fmt(loot_g(g) as f64), if waiting != 0 { format!("+{} C", fmt(waiting as f64)) } else { String::new() }, format!("{chests:.1}"), 177),
    ];
    let title = section("ĐỘI HÌNH", split - 2, KEY);
    let right = section("TÀI NGUYÊN", span - split, TITLE);
    let mut first_colors = title.colors.clone().unwrap_or_default();
    first_colors.extend([Tint::No, Tint::No]);
    first_colors.extend(right.colors.clone().unwrap_or_default());
    let mut result = vec![Line::painted(format!("{}  {}", title.text, right.text), first_colors)];
    let mut head = if frame.is_some() { "  Tướng      Cấp      HP" } else { "  Tướng      Cấp    Sao     LC" }.to_string();
    if wide {
        head = ljust(&head, 31) + if frame.is_some() { "Năng lượng" } else { "   EXP" };
    }
    let columns = "         Đang có  Mỗi phút";
    result.push(colored(&[(ljust(&head, split.max(0) as usize), Tint::C(252)), (columns.into(), Tint::C(252))]));
    let total = |parts: &[(String, Tint)]| parts.iter().map(|(t, _)| t.chars().count() as i64).sum::<i64>();
    for (i, u) in team.iter().enumerate() {
        let mut parts: Vec<(String, Tint)>;
        if u.blank() {
            parts = vec![("  Trống   ·   M → Thành tựu".into(), Tint::C(DIM))];
        } else {
            let h = u.hero;
            parts = vec![
                (format!("  {} ", ljust(&hero(h), 7)), Tint::B(HERO_TINT[h as usize], true)),
                (format!("{}   ", rjust(&fmt(num(&g["level"][h as usize])), 6)), Tint::No),
            ];
            if let Some(f) = frame {
                let life = f.hp[i];
                parts.push((format!("{}/{}", fmt(life as f64), fmt(u.hp as f64)), Tint::C(if 3 * life < u.hp { BAD } else { GOOD })));
                if wide {
                    let pad = (31 - total(&parts)).max(2) as usize;
                    parts.push((" ".repeat(pad), Tint::No));
                    parts.push((bar(f.mana[i], 100, 9), Tint::C(75)));
                }
            } else {
                parts.push((format!(" {}★   ", int(&g["stars"][h as usize])), Tint::C(221)));
                parts.push((rjust(&fmt(cp(u) as f64), 6), Tint::No));
                if wide {
                    let p = num(&calc.call(g, "xp_progress", &[json!(h)]));
                    parts.push((format!("   {}", pct0(p)), Tint::C(117)));
                }
            }
        }
        let (label, have, pending, rate, color) = &income[i.min(2)];
        let pad = (split - total(&parts)).max(2) as usize;
        parts.push((" ".repeat(pad), Tint::No));
        parts.push((format!("{}  {}", ljust(label, 6), rjust(have, 7)), Tint::B(*color, true)));
        parts.push((format!("  {}", rjust(rate, 8)), Tint::C(DIM)));
        if !pending.is_empty() {
            parts.push((format!("  {pending}"), Tint::B(*color, true)));
        }
        result.push(colored(&parts));
    }
    result
}

/// onboard.icon
fn icon(msg: &str) -> (String, i64) {
    for entry in consts("onboard", "ICONS").as_array().into_iter().flatten() {
        if entry[2].as_array().into_iter().flatten().any(|w| msg.contains(w.as_str().unwrap_or("\u{0}"))) {
            return (s(&entry[0]), int(&entry[1]));
        }
    }
    ("·".into(), 250)
}

/// onboard.recent: the n newest log entries, newest first
pub fn recent(g: &Map<String, Value>, n: usize) -> Vec<(String, String, i64)> {
    let history: Vec<(String, i64)> = match g.get("history").and_then(Value::as_array).filter(|h| !h.is_empty()) {
        Some(h) => h.iter().map(|e| (s(&e[0]), int(&e[1]))).collect(),
        None => g.get("log").and_then(Value::as_array).into_iter().flatten().map(|m| (s(m), 1)).collect(),
    };
    let start = history.len().saturating_sub(n);
    history[start..]
        .iter()
        .rev()
        .map(|(msg, count)| {
            let text = msg.trim_start_matches(|c: char| "◈⚷✦★✧†▣↑⚔✖· ".contains(c));
            let (glyph, tint) = icon(msg);
            (format!("{text}{}", if *count > 1 { format!("  ×{count}") } else { String::new() }), glyph, tint)
        })
        .collect()
}

/// onboard.recap: the last half hour in one line
pub fn recap(g: &Map<String, Value>) -> String {
    let Ok(r) = Views::summary(g) else { return String::new() };
    if !truthy(&r["seconds"]) {
        return String::new();
    }
    let minutes = super::pyround(num(&r["seconds"]) / 60.).max(1);
    format!(
        "{minutes} phút qua: {} đợt thắng · +{} vàng · +{} EXP · {} rương",
        int(&r["wins"]),
        commas(int(&r["gold"])),
        commas(int(&r["xp"])),
        int(&r["boxes"])
    )
}

fn recent_lines(g: &Map<String, Value>, span: i64, n: usize, skip: usize, lines: &mut Vec<Line>) {
    for (text, glyph, tint) in recent(g, n).into_iter().skip(skip) {
        lines.push(colored(&[(format!("  {glyph} "), Tint::B(tint, true)), (short(&text, span - 6), Tint::C(252))]));
    }
}

/// battle_view.dashboard: the controls without the fight
pub fn dashboard(calc: &Calc, g: &Map<String, Value>, w: i64, h: i64) -> Vec<Line> {
    let stage = int(&g["stage"]);
    let mut lines: Vec<Line> = vec![
        Line::plain(format!(" AFK · Ải {stage} · {} · LC {}", zone((stage - 1).div_euclid(10)), commas(calc.team_cp(g)))),
        Line::plain(format!(" {} G · {} EXP · {} rương chờ", commas(int(&g["gold"])), commas(int(&g["xp"])), loot_count(&g["pending"]))),
    ];
    let controls = if w >= 86 {
        " [C] Nhận  [I] Kho  [H] Đội  [E] Tự mặc  [B] Boss  [M] Hoạt động  [?] Phím  [Q] Thoát"
    } else if w >= 70 {
        " [C] Nhận  [I] Kho  [H] Đội  [E] Mặc  [B] Boss  [M] Menu  [?]  [Q]"
    } else {
        " [C]  [I]  [H]  [E]  [B]  [M]  [?]  [Q]"
    };
    let roomy = w >= 72 && h >= 17;
    if roomy {
        let span = (w - 3).min(104);
        let team: Vec<Unit> = calc.call(g, "lineup", &[])["team"].as_array().into_iter().flatten().map(Unit::from).collect();
        let first = format!("{}    ·    {}", lines[0].text, duration(num(&g["pending"]["seconds"])));
        lines = vec![Line::plain(first), Line::plain("")];
        lines.extend(home_stats(calc, g, w, &team, None));
        lines.push(Line::plain(""));
        lines.push(section("GỢI Ý", span, 177));
        for t in calc.todo(g).iter().take(3) {
            lines.push(Line::plain(format!("  ▸  {}", short(t, w - 6))));
        }
        let room = h - lines.len() as i64 - 6;
        if room >= 2 {
            lines.push(Line::plain(""));
            lines.push(section("NHẬT KÝ", span, 117));
            let r = recap(g);
            if !r.is_empty() {
                lines.push(colored(&[("  ⌛ ".into(), Tint::B(KEY, true)), (short(&r, span - 6), Tint::C(DIM))]));
            }
            recent_lines(g, span, 10.min(room - 1) as usize, 0, &mut lines);
        }
        lines.push(Line::plain(""));
        lines.push(section("ĐIỀU KHIỂN", span, KEY));
    } else if h >= 7 {
        let [gold, xp, boxes] = calc.rates(g, stage);
        lines.push(Line::plain(format!(" Mỗi phút · {gold:.0} G · {xp:.0} EXP · {boxes:.1} rương")));
        let names: Vec<String> = g["team"]
            .as_array()
            .into_iter()
            .flatten()
            .map(int)
            .filter(|&i| i >= 0)
            .map(|i| format!("{} Lv{}", hero(i), int(&g["level"][i as usize])))
            .collect();
        lines.push(Line::plain(format!(" Đội · {}", names.join(" · "))));
    }
    if h >= 9 && !roomy {
        for task in calc.todo(g).iter().take(3.min(h - 7).max(0) as usize) {
            lines.push(Line::plain(format!(" › {task}")));
        }
    }
    if lines.len() as i64 + 3 <= h && !roomy {
        lines.push(Line::plain(""));
    }
    lines.push(Line::plain(if w < 86 { " [J] Hiện trận  [V] Một dòng" } else { " [J] Hiện trận  [K] Kỹ năng  [R] Phù văn  [L] Nhật ký  [V] Một dòng" }));
    lines.push(Line::plain(controls));
    lines.into_iter().map(|l| if l.is_painted() { l } else { Line::plain(short(&l.text, w - 1)) }).collect()
}

/// battle_view.advice: why the boss at the frontier is not won yet
pub fn advice(calc: &Calc, g: &Map<String, Value>) -> String {
    let st = int(&g["frontier"]);
    let Ok(a) = Fight::of(&calc.views, g, Some(st), Some(true)) else { return String::new() };
    if a.win {
        return format!("Boss {st} • dự kiến thắng sau {:.1}s • B thử lại", a.duration);
    }
    let loss = g.get("loss").filter(|l| truthy(l));
    let hint = match loss {
        Some(l) if int(&l["stage"]) == st => {
            let tip = s(&l["tips"][0]);
            format!("{} (M → Trận thua)", tip.split(':').next().unwrap_or(""))
        }
        _ => if a.reason == "Hết giờ" { "cần thêm sát thương" } else { "cần thêm HP hoặc giảm ST" }.into(),
    };
    let tr = boss_trait(st);
    let tr = tr.split(':').next().unwrap_or("");
    let left: i64 = a.frames.last().map_or(0, |f| f.mobs.iter().sum());
    format!("{} ({tr}) còn {left} HP • {} • {hint}", boss_name(st), a.reason)
}

fn keys(g: &Map<String, Value>) -> i64 {
    g.get("keys").and_then(|k| k.get(int(&g["frontier"]).to_string())).map_or(0, int)
}

/// battle_view.combat: the main screen with the fight
#[allow(clippy::too_many_arguments)]
pub fn combat(calc: &Calc, g: &Map<String, Value>, w: i64, h: i64, speed: f64, still: bool, mono: f64) -> Vec<Line> {
    let Ok(a) = Fight::of(&calc.views, g, None, None) else { return vec![Line::plain(" …")] };
    combat_fight(calc, g, w, h, speed, still, mono, &a)
}

#[allow(clippy::too_many_arguments)]
pub fn combat_fight(calc: &Calc, g: &Map<String, Value>, w: i64, h: i64, speed: f64, still: bool, mono: f64, a: &Fight) -> Vec<Line> {
    let t = num(&g["elapsed"]);
    let recent_n = a.recent(t).max(1);
    let f = a.frames[recent_n - 1].clone();
    let st = int(&g["stage"]);
    let boss = truthy(&g["boss"]);
    let alive = f.mobs.iter().filter(|&&v| v > 0).count();
    let label = if boss { format!("{} • P{}", boss_name(st), f.phase) } else { format!("Quái {alive}/{}", f.mobs.len()) };
    let status = wave_label(g);
    let zname = zone((st - 1).div_euclid(10));
    let hp: i64 = f.hp.iter().sum();
    let mobs: i64 = f.mobs.iter().sum();
    let mut lines: Vec<Line> = vec![
        Line::plain(format!(" LC {}   {st:02} {zname}  {status}   {label}   Đã qua {}/100", commas(calc.team_cp(g)), int(&g["best"]))),
        Line::plain(format!(" {} {hp:5}   {} {mobs}", bar(hp, a.hp, 9), bar(mobs, a.enemy, 9))),
    ];
    let roomy = w >= 72 && h >= 20;
    let hd = roomy && g.get("_hd").is_some_and(truthy) && !still;
    let mut span = 0;
    if roomy {
        let k = keys(g);
        let phase = if int(&g["best"]) == 100 {
            "Đã phá đảo".to_string()
        } else if boss {
            format!("Đánh boss • P{}", f.phase)
        } else if truthy(&g["gate"]) {
            "Thua boss • đang farm".into()
        } else if !truthy(&g["auto"]) {
            "Tự vượt ải: tắt".into()
        } else if k == 0 {
            format!("Săn ⚷ chìa ải {}", int(&g["frontier"]))
        } else if int(&g["waves"]) >= 5 {
            "Đủ lượt · có chìa boss".into()
        } else {
            format!("⚷{k} • Boss sau {} lượt thắng", 5 - int(&g["waves"]))
        };
        let mobs_label = if boss { boss_name(st) } else { format!("Quái {alive}/{}", f.mobs.len()) };
        let difficulty = int(&g["difficulty"]);
        let mode = if difficulty == 0 { String::new() } else { format!("{}   ", s(&consts("engine", "DIFFICULTY")[difficulty as usize])) };
        let mut head = format!("  Ải {st} · {zname}    {phase}    {mobs_label}");
        let total_cp: i64 = a.team.iter().map(cp).sum();
        let mut tail = format!("{mode}LC {}    Kỷ lục {}/100", commas(total_cp), int(&g["best"]));
        span = (w - 3).min(94);
        let n = |x: &str| x.chars().count() as i64;
        if n(&head) + n(&tail) + 3 > span {
            tail = tail.split("    Kỷ lục").next().unwrap_or("").to_string();
        }
        if n(&head) + n(&tail) + 3 > span {
            head = format!("  Ải {st}   ·   {phase}   ·   {mobs_label}");
        }
        if hd {
            head = format!("  {phase}");
        } else if !boss {
            head = format!("  Ải {st} · {status} · {phase} · {mobs_label}");
        }
        let first = if n(&head) + n(&tail) + 3 <= span { ljust(&head, (span - n(&tail)).max(0) as usize) + &tail } else { head };
        lines = vec![Line::plain(first), Line::plain("")];
        if h < 12 || still {
            lines.push(Line::plain(format!(
                "  Đội   {}  {}      Địch   {}  {}",
                bar(hp, a.hp, 14),
                commas(hp),
                bar(mobs, a.enemy, 14),
                commas(mobs)
            )));
        }
    }
    let who = if (0..3).contains(&f.actor) {
        hero(a.team[f.actor as usize].hero)
    } else if f.actor >= 3 {
        monster(((st - 1).div_euclid(10) + (f.actor - 3).rem_euclid(3)).rem_euclid(10))
    } else {
        String::new()
    };
    let mut event = format!(" {who}  {}  {}", f.skill, effect(&f));
    if a.elite >= 0 {
        event += &format!("   ◆ {}", s(&consts("arena", "ELITES")[a.elite as usize]));
    }
    if boss {
        event += &format!(" · {}", boss_trait(st));
    }
    if still {
        event = format!(" Danh hiệu: {}   {}", s(&g["title"]), s(&consts("engine", "DIFFICULTY")[int(&g["difficulty"]) as usize]));
    }
    if f.mobs.iter().all(|&m| m == 0) && t - f.at > 0.28 {
        let gold = int(&calc.call(g, "reward", &[json!(st)])[0]);
        event = format!(" ✧ Hạ {} mục tiêu  •  +{}G", f.mobs.len(), gold * if boss { 6 } else { 1 });
    }
    let classic = g.get("_classic").is_some_and(truthy);
    let fitted = !still && !classic && h >= 24 && w >= 80 && (h < 32 || w < 100);
    let mut stage_rows = 0;
    if hd || ((h >= 32 && w >= 100 || fitted) && !still) {
        let mut stage: Vec<Line> = if g.get("_hd").is_some_and(truthy) {
            // the renderer draws the fight over these rows
            let large = h >= 44 && w >= 160 && !classic;
            let n = bigscene::ROWS + if large { 12 } else { 0 };
            let mut rows: Vec<Line> = (0..n).map(|_| Line { dots_area: true, ..Line::painted(" ", vec![Tint::No]) }).collect();
            rows[0].dots = Some(super::dots::snapshot(calc, g, a, &f));
            rows
        } else {
            bigscene::scene(g, a, &f, recent_n, w, speed, mono, h).into_iter().map(|(t, c)| Line::painted(t, c)).collect()
        };
        if hd && h < 30 {
            stage.truncate(12.min(h - 12).max(0) as usize);
        } else if fitted && h < 30 {
            let (eleven, twelve) = (stage[11].clone(), stage[12].clone());
            stage.truncate(10);
            stage.push(eleven);
            stage.push(twelve);
        }
        stage_rows = stage.len();
        lines.extend(stage);
    } else if h >= 12 && !still {
        lines.extend(small_scene(g, a, &f, recent_n, w, speed, mono).into_iter().map(|(t, c)| Line::painted(t, c)));
    } else if h >= 6 {
        let heroes: Vec<String> = a.team.iter().enumerate().filter(|(_, u)| !u.blank()).map(|(j, u)| if f.hp[j] != 0 { hero(u.hero) } else { "×".into() }).collect();
        let foes: String = f.mobs.iter().map(|&m| if m != 0 { "ø " } else { "· " }).collect();
        lines.push(Line::plain(format!(" {}  ›  {foes}", heroes.join(" "))));
    }
    if roomy {
        lines.push(Line::plain(format!("  {}", short(event.trim(), span - 2))));
        if h >= 22 {
            lines.push(Line::plain(""));
        }
        lines.extend(home_stats(calc, g, w, &a.team, Some(&f)));
        if h >= 22 {
            lines.push(Line::plain(""));
        }
        if h >= 21 {
            lines.push(section("HÀNH TRÌNH", span, 177));
        }
        let story = if !boss && st % 10 == 1 && int(&g["best"]) < st && int(&g["waves"]) == 0 && !truthy(&g["gate"]) {
            s(&consts("progress", "STORIES")[(st - 1).div_euclid(10) as usize])
        } else if truthy(&g["gate"]) {
            advice(calc, g)
        } else {
            g["log"].as_array().and_then(|l| l.last()).map(s).unwrap_or_default()
        };
        lines.push(Line::plain(format!("  {}", short(&story, span - 2))));
        let mut room = h - lines.len() as i64 - 1 - i64::from(h >= 23) - i64::from(h >= 24) - 1;
        if room >= 2 {
            let r = recap(g);
            if !r.is_empty() {
                lines.push(colored(&[("  ⌛ ".into(), Tint::B(KEY, true)), (short(&r, span - 6), Tint::C(DIM))]));
                room -= 1;
            }
            recent_lines(g, span, 10.min(room) as usize, 1, &mut lines);
        }
        let tasks = calc.todo(g);
        if let Some(first) = tasks.first() {
            lines.push(colored(&[("  Gợi ý    ".into(), Tint::B(177, true)), (short(first, span - 12), Tint::No)]));
        }
        if h >= 23 {
            lines.push(Line::plain(""));
        }
        if h >= 24 {
            let title = s(&g["title"]);
            lines.push(colored(&[
                ("  J Ẩn trận    ".into(), Tint::C(KEY)),
                (format!("AFK {}", duration(num(&g["pending"]["seconds"]))), Tint::C(DIM)),
                (format!("     Danh hiệu   {}", if title.is_empty() { "—" } else { &title }), Tint::C(TITLE)),
            ]));
        }
        if hd {
            lines.remove(1);
        }
        if fitted || hd {
            loop {
                let from = 1 + stage_rows;
                if (lines.len() as i64) < h || from > lines.len() {
                    break;
                }
                match lines[from..].iter().position(|l| l.text.is_empty()) {
                    Some(k) => {
                        lines.remove(from + k);
                    }
                    None => break,
                }
            }
        }
        if lines.len() as i64 >= h {
            if hd {
                lines.truncate((h - 1).max(0) as usize);
            } else {
                lines.remove(1);
            }
        }
        let n = lines.len() as i64;
        if h >= 24 && n <= h - 2 {
            lines.push(Line::plain(""));
        } else if h >= 24 && n == h - 1 && lines[(n - 2) as usize].text.is_empty() {
            let last = lines.len() - 1;
            lines.swap(last - 1, last);
            lines[last] = Line::plain("");
        }
        lines.push(Line::plain(if w >= 90 {
            "  [C] Nhận  [I] Kho  [H] Đội  [E] Tự mặc  [B] Boss  [M] Hoạt động  [?] Phím  [Q] Thoát"
        } else if w >= 72 {
            "  [C] Nhận  [I] Kho  [H] Đội  [E] Tự mặc  [B] Boss  [M] Menu  [?]"
        } else {
            "  [C] Nhận    [I] Kho    [H] Đội    [M] Hoạt động    [?] Phím"
        }));
        return lines;
    }
    if h >= 7 {
        lines.push(Line::plain(event));
    }
    lines.push(Line::plain(format!(
        " {}G   {} EXP   [{} rương chờ]   {}",
        commas(int(&g["gold"])),
        commas(int(&g["xp"])),
        loot_count(&g["pending"]),
        duration(num(&g["pending"]["seconds"]))
    )));
    if lines.len() as i64 + 2 <= h {
        let text = if truthy(&g["gate"]) { advice(calc, g) } else { g["log"].as_array().and_then(|l| l.last()).map(s).unwrap_or_default() };
        lines.push(Line::plain(format!(" {text}")));
    }
    if lines.len() as i64 + 2 <= h {
        let [gold, xp, boxes] = calc.rates(g, st);
        lines.push(Line::plain(format!(" Farm / phút   {gold:.0}G   {xp:.0} EXP   {boxes:.1} rương")));
    }
    if lines.len() as i64 + 5 <= h {
        lines.push(Line::plain(" TƯỚNG    HP         MANA       ATK    ĐÒN/s    CRIT   LC"));
        for (i, u) in a.team.iter().enumerate() {
            if u.blank() {
                lines.push(Line::plain(" Trống"));
                continue;
            }
            lines.push(Line::plain(format!(
                " {} {:4}/{} {} {:5}    {:.2}     {}%   {}",
                ljust(&hero(u.hero), 6),
                f.hp[i],
                ljust(&u.hp.to_string(), 5),
                bar(f.mana[i], 100, 8),
                u.atk,
                u.speed,
                u.crit,
                commas(cp(u))
            )));
        }
    }
    if lines.len() as i64 + 2 <= h {
        lines.push(Line::plain(" M hoạt động   K kỹ năng   V gọn   A tự vượt   ?"));
    }
    lines.push(Line::plain(" C Nhận   I Kho   H Đội   M Menu   ?"));
    lines
}
