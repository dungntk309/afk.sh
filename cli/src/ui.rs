//! Native terminal client: ui.play of afk_sh, screen for screen and key for key.
//! Only the shared writer (the daemon) advances the game or saves it; a local
//! store serves `afk __script`, the scripted run the tests compare with Python.
use super::{shared::Session, tty, Fail, Game, Res};
use afk_cli::term::{
    colors,
    fight::Fight,
    game::{consts, form, form_heroes, s, strs},
    int, num, panels,
    panels::Ctx,
    progress,
    replay::Replay,
    screens::{self, Calc},
    studio::{self, Dialog, Practice, Reveal},
    text::{number, Line},
    truthy, uikit, wheel, Tint,
};
use serde_json::{json, Map, Value};
use std::collections::VecDeque;
use std::process::ExitCode;
use std::time::Instant;
pub(super) type State = Map<String, Value>;

/// The command line flags ui.play reads
#[derive(Clone, Debug, Default)]
pub struct Args {
    pub hide_battle: bool,
    pub chibi: bool,
    pub compact: bool,
    pub minimal: bool,
    pub speed: f64,
    pub ascii: bool,
    pub theme: String,
    pub no_animation: bool,
    pub effects: Option<String>,
}

impl Args {
    pub fn parse(argv: &[String]) -> Args {
        let flag = |name: &str| argv.iter().any(|v| v == name);
        let option = |name: &str| {
            argv.iter().enumerate().find_map(|(i, v)| {
                if v == name {
                    argv.get(i + 1).cloned()
                } else {
                    v.strip_prefix(&format!("{name}=")).map(String::from)
                }
            })
        };
        let theme = option("--theme").unwrap_or_else(|| {
            if std::env::var("NO_COLOR").is_ok_and(|v| !v.is_empty()) {
                "monochrome".into()
            } else {
                "color".into()
            }
        });
        Args {
            hide_battle: flag("--hide-battle"),
            chibi: flag("--chibi"),
            compact: flag("--compact"),
            minimal: flag("--minimal"),
            speed: option("--speed").and_then(|n| n.parse().ok()).filter(|n| matches!(*n, 1. | 2. | 4.)).unwrap_or(1.),
            ascii: flag("--ascii"),
            theme,
            no_animation: flag("--no-animation"),
            effects: option("--effects"),
        }
    }
}

/// Where the party lives: the shared daemon, or a plain map (scripted runs)
pub enum Store {
    Shared(Box<Session>),
    Local(State),
}

impl Store {
    fn g(&mut self) -> &mut State {
        match self {
            Store::Shared(s) => &mut s.state,
            Store::Local(g) => g,
        }
    }
    fn frame(&mut self, op: &str) -> Res<bool> {
        match self {
            Store::Shared(s) => s.frame(op),
            Store::Local(_) => Ok(false),
        }
    }
    fn notice(&self) -> String {
        match self {
            Store::Shared(s) => s.notice.clone(),
            Store::Local(_) => String::new(),
        }
    }
    fn shared(&self) -> bool {
        matches!(self, Store::Shared(_))
    }
}

enum Open {
    Dialog(Dialog),
    Practice(Box<Practice>),
}

/// What the loop does after a key
#[derive(PartialEq)]
pub enum Flow {
    Next,
    Quit,
}

/// ui.play's local variables
pub struct App {
    pub args: Args,
    pub m: String,
    pub j: i64,
    results: Vec<Value>,
    focus: Value,
    scroll: i64,
    detail: bool,
    spare: i64,
    spun: (Vec<String>, f64, i64, String),
    forced: bool,
    pub hidden: bool,
    collapsed: bool,
    hero: i64,
    filters: [i64; 4],
    grid_rarity: i64,
    guide: bool,
    replay: Option<Replay>,
    auto_floors: bool,
    dialog: Option<Open>,
    reveal: Option<Reveal>,
    preview_form: Option<(i64, i64)>,
    effects: String,
    menu_index: i64,
    info_page: i64,
    back: Vec<(String, i64, i64)>,
    last_enter: f64,
    pub note: String,
    until: f64,
    tab: Option<i64>,
    shown: Vec<uikit::Button>,
    plain: Vec<Line>,
    saved: f64,
    welcome: Vec<Line>,
    save_message: String,
    save_until: f64,
    pub keys: VecDeque<String>,
    limit: i64,
    order: Vec<i64>,
    comparison: bool,
    card: bool,
    pub hd: bool,
    /// the canvas was cleared by the last key (J hides the fight)
    pub clear_canvas: bool,
    reset_armed: f64,
    mono: f64,
    /// how many fresh random streams (Python's random.Random()) were handed out
    fresh: u64,
}

fn n_slots() -> i64 {
    consts("engine", "SLOT").as_array().map_or(10, Vec::len) as i64
}

fn activities() -> Vec<String> {
    let mut v = vec!["m".to_string(), "confirm".to_string()];
    v.extend(strs(consts("progress", "PAGES")));
    v
}

fn is_page(m: &str) -> bool {
    strs(consts("progress", "PAGES")).iter().any(|p| p == m)
}

fn battles_page(m: &str) -> bool {
    progress::BATTLES.contains(&m)
}

fn owned(g: &State) -> Vec<i64> {
    panels::owned_of(g)
}

fn text(v: &Value) -> String {
    super::text(v)
}

fn steps() -> Vec<Value> {
    afk_cli::term::DATA["steps"].as_array().cloned().unwrap_or_default()
}

fn enter_key(k: &str) -> bool {
    matches!(k, "\r" | "\n" | " ")
}

/// engine.save: the save file, without the transient clock of the last sync
fn local_save(game: &Game, g: &mut State) -> Res<()> {
    g.shift_remove("_when");
    game.save(g)
}

/// onboard.banner: the tutorial line at the bottom of every screen
fn banner(g: &State, width: i64) -> String {
    let all = steps();
    let n = g.get("tutorial").map_or(0, int);
    let Some(step) = all.get(n.max(0) as usize) else { return String::new() };
    let text = format!(" HƯỚNG DẪN {}/{} ▸ {} · {}", n + 1, all.len(), s(&step[0]), s(&step[1]));
    text.chars().take((width - 1).max(0) as usize).collect()
}

/// engine.group: the party a mode fights with, presets applied
fn group(g: &State, mode: usize) -> State {
    let mut out = g.clone();
    if let Ok(view) = afk_core::party::group(g, mode) {
        for (k, v) in view.overrides() {
            out.insert(k.clone(), v.clone());
        }
    }
    out.shift_remove("_catalog");
    out
}

fn dungeon_cursor(game: &Game, g: &State) -> i64 {
    let floors = int(&game.host.tables["pages"]["runes"]["floors"]);
    let tab = int(&g["dungeon_tab"]) as usize;
    int(&g["dungeon_best"][tab]).min(floors - 1)
}

impl App {
    pub fn new(args: Args, g: &State, mono: f64) -> App {
        let forced = args.compact || args.minimal;
        let hidden = args.hide_battle || (g.get("hide_battle").is_some_and(truthy) && !args.chibi);
        let collapsed = g.get("compact").is_some_and(truthy) && !(args.hide_battle || args.chibi);
        let effects = args.effects.clone().or_else(|| g.get("effects").and_then(Value::as_str).map(String::from)).unwrap_or_else(|| "normal".into());
        App {
            args,
            m: String::new(),
            j: 0,
            results: vec![],
            focus: Value::Null,
            scroll: 0,
            detail: false,
            spare: 0,
            spun: (vec![], 0., 0, "wheel".into()),
            forced,
            hidden,
            collapsed,
            hero: 0,
            filters: [-1; 4],
            grid_rarity: 0,
            guide: false,
            replay: None,
            auto_floors: false,
            dialog: None,
            reveal: None,
            preview_form: None,
            effects,
            menu_index: 0,
            info_page: 0,
            back: vec![],
            last_enter: -1.,
            note: String::new(),
            until: 0.,
            tab: None,
            shown: vec![],
            plain: vec![],
            saved: mono,
            welcome: vec![],
            save_message: String::new(),
            save_until: 0.,
            keys: VecDeque::new(),
            limit: 1,
            order: vec![],
            comparison: false,
            card: false,
            hd: false,
            clear_canvas: false,
            reset_armed: 0.,
            mono,
            fresh: 0,
        }
    }

    /// The opening note of ui.play: the catch-up summary and its welcome screen
    pub fn greet(&mut self, g: &State, away: Option<(String, State)>, now: f64, mono: f64) {
        let previous = now - num(&g["stamp"]);
        match away {
            Some((summary, before)) if !summary.is_empty() => {
                self.welcome = studio::welcome(g, &before);
                self.note = format!(" {summary}");
                self.until = mono + 15.;
            }
            _ if previous > 60. => {
                self.note = " Đã tính AFK • vàng, EXP vào ví • C nhận rương".into();
                self.until = mono + 5.;
            }
            _ => {}
        }
    }

    fn view(&self, g: &State, hd: bool) -> State {
        let mut view = g.clone();
        view.insert("effects".into(), json!(self.effects));
        view.insert("_still".into(), json!(self.args.no_animation));
        view.insert("_classic".into(), json!(self.args.ascii || self.args.theme != "color"));
        view.insert("_hd".into(), json!(hd));
        view
    }

    fn ctx<'a>(&self, calc: &'a Calc, view: &'a State, mono: f64) -> Ctx<'a> {
        Ctx { calc, g: view, mono, filters: self.filters }
    }

    /// Whether this frame animates (ui.play's key timeout)
    pub fn timeout(&self, picture: bool) -> f64 {
        let fight = (self.m.is_empty() && !self.hidden && !self.collapsed && !self.forced)
            || self.m == "replay"
            || matches!(&self.dialog, Some(Open::Practice(_)))
            || matches!(&self.dialog, Some(Open::Dialog(d)) if matches!(d.mode.as_str(), "skin" | "skill"));
        let fast = fight && !(self.args.ascii || self.args.theme != "color") && self.effects != "low";
        let interval = if fast { if picture { 1. / 30. } else { 0.05 } } else { 0.12 };
        if !self.args.no_animation && (self.m == "spin" || colors::live() || fight) {
            interval
        } else {
            0.55
        }
    }

    /// One frame of ui.play: the lines to draw, before styling. None once the party fell.
    #[allow(clippy::too_many_arguments)]
    pub fn frame(&mut self, store: &mut Store, game: &mut Game, calc: &Calc, w: i64, h: i64, mono: f64, canvas_ok: bool) -> Res<Option<Vec<Line>>> {
        let now = mono;
        self.mono = mono;
        if store.frame("get")? {
            if self.m == "replay" {
                if let Some(r) = self.replay.as_mut() {
                    r.auto = false;
                    r.next_floor = 0;
                }
            }
            self.dialog = None;
        }
        let notice = store.notice();
        if !notice.is_empty() {
            self.note = notice;
            self.until = now + 3.;
        }
        if !store.shared() {
            let now_t = game.now();
            game.host.sync(game.clock.as_ref(), store.g(), now_t).map_err(Fail::Error)?;
        }
        colors::set_live(matches!(self.m.as_str(), "wardrobe" | "pets") && w >= 72 && h >= 19);
        if truthy(&store.g()["fallen"]) {
            return Ok(None);
        }
        if now - self.saved >= 10. {
            if !store.shared() {
                local_save(game, store.g())?;
            }
            self.saved = now;
        }
        let g = &*store.g();
        self.hd = canvas_ok && !(self.args.ascii || self.args.theme != "color") && !self.args.no_animation && std::env::var("AFK_NO_DOTS").unwrap_or_default().is_empty() && w >= 72 && h >= 20;
        let mut view = self.view(g, self.hd);
        if self.m != "wardrobe" || self.preview_form.is_some_and(|p| p.0 != self.hero) {
            self.preview_form = None;
        }
        if let Some((_, n)) = self.preview_form {
            view.insert("_preview_form".into(), json!(n));
        }
        self.comparison = self.m == "g" && self.back.last().is_some_and(|b| b.0 == "i");
        let inventory = self.m == "i" || self.comparison;
        let ctx = self.ctx(calc, &view, mono);
        let upgrades = if inventory { panels::upgrades(&ctx) } else { vec![] };
        self.order = if inventory { panels::order_with(&ctx, &upgrades) } else { vec![] };
        if self.comparison {
            if self.order.is_empty() {
                self.pop_back();
                return self.frame(store, game, calc, w, h, mono, canvas_ok);
            }
            let bag: Vec<Value> = self.order.iter().map(|&i| g["bag"][i as usize].clone()).collect();
            view.insert("bag".into(), Value::Array(bag));
        }
        let n = n_slots();
        let roster = owned(g).len() as i64;
        self.limit = match self.m.as_str() {
            "worn" => n * roster,
            "i" => (self.order.len() as i64).max(1),
            "grid" => n,
            "filters" => 4,
            "g" => view["bag"].as_array().map_or(0, Vec::len) as i64,
            "o" => self.results.len() as i64,
            "h" => roster,
            "r" | "f" => 5,
            "?" => panels::menu(&self.ctx(calc, &view, mono), "?", 0, &[], h).0.len() as i64,
            "l" => {
                let hist = g["history"].as_array().map_or(0, Vec::len);
                let n = if hist > 0 { hist } else { g["log"].as_array().map_or(0, Vec::len) };
                n.min(10) as i64 + 1
            }
            _ => 1,
        };
        if self.m == "forge" && !truthy(&self.item_at(g)) {
            self.m.clear();
            self.focus = Value::Null;
            self.note = "Trang bị đã đổi • chọn lại món cần rèn".into();
            self.until = now + 3.;
        }
        if self.m == "forge" {
            self.limit = calc.call(g, "forge_options", &[self.item_at(g)]).as_array().map_or(0, Vec::len) as i64;
        }
        let in_acts = activities().contains(&self.m);
        if in_acts {
            let x = self.ctx(calc, &view, mono);
            self.limit = progress::rows(&x, &self.m, self.hero, self.j).1.len() as i64;
        }
        if self.m != "replay" {
            self.j = self.j.min(self.limit - 1).max(0);
        }
        let still = self.args.no_animation;
        let mut lines: Vec<Line> = if w < 40 || h < 5 {
            vec![Line::plain(if self.m.is_empty() { uikit::compact(calc, &g) } else { "Cần 40 cột × 5 dòng • Esc quay lại".into() })]
        } else if self.dialog.is_some() {
            let out = match self.dialog.as_mut().unwrap() {
                Open::Practice(p) => p.render(calc, w, h, now),
                Open::Dialog(d) => d.render(calc, &view, w, h, if still { 0.86 } else { now.rem_euclid(1.6) }),
            };
            colors::set_live(!still);
            out
        } else if self.m == "worn" && self.guide {
            panels::stat_sheet(&self.ctx(calc, &view, mono), self.j, w, h, self.info_page)
        } else if self.m == "replay" {
            let r = self.replay.as_mut().unwrap();
            let mut out = r.render(calc, now, w, h);
            if still || self.hidden {
                let n = out.len();
                out[n - 1] = Line::plain(out[n - 1].text.replace("R xem lại  ", ""));
            }
            out
        } else if self.m == "forge" {
            panels::forge_view(&self.ctx(calc, g, mono), &self.item_at(g), self.j, w, h)
        } else if self.m == "spin" {
            let t = if still { wheel::duration() + 1. } else { now - self.spun.1 };
            if self.spun.3 == "daily" {
                let tiers = consts("daily", "TIERS").as_array().map_or(3, Vec::len) as i64;
                let done = int(&calc.call(g, "daily_done", &[]));
                let o = wheel::Opts {
                    segments: Some(consts("daily", "SEGMENTS")),
                    rank: Some(strs(consts("daily", "RANK"))),
                    title: Some(format!("  RƯƠNG BOSS NGÀY   ·   {} quà   ·   {done}/3 tầng", self.spun.0.len())),
                    again: Some(if done < tiers { "  Enter đánh tầng tiếp   Esc về boss ngày" } else { "  Đã hạ cả 3 tầng · Esc trở về" }.into()),
                    show_all: true,
                    game: None,
                    mono,
                };
                wheel::render_with(&self.spun.0, t, int(&g["coins"]), w, h, &o)
            } else {
                let o = wheel::Opts { game: Some(&view), mono, ..Default::default() };
                wheel::render_with(&self.spun.0, t, int(&g["coins"]), w, h, &o)
            }
        } else if self.m == "grid" {
            panels::grid(g, self.j, self.grid_rarity, h)
        } else if self.m == "filters" {
            panels::filter_panel(&self.ctx(calc, &view, mono), self.j, h)
        } else if in_acts {
            let out = progress::page(&self.ctx(calc, &view, mono), &self.m, self.j, self.hero, w, h, self.info_page, self.guide && is_page(&self.m));
            if is_page(&self.m) {
                let seen = g["guides"].as_array().is_some_and(|a| a.contains(&json!(self.m)));
                if !seen && !self.guide && now >= self.until {
                    if let Some(list) = store.g().get_mut("guides").and_then(Value::as_array_mut) {
                        list.push(json!(self.m));
                    }
                    let hint = consts("progress", "HINTS").get(&self.m).and_then(Value::as_str).unwrap_or("Đồ đặc trưng tăng vàng cho cả đội");
                    self.note = format!("? {hint}");
                    self.until = now + 5.;
                }
            }
            out
        } else if self.m == "i" {
            panels::chests_with(&self.ctx(calc, &view, mono), w, h, self.j, &self.order, &upgrades)
        } else if !self.m.is_empty() {
            let scroll = if self.m == "worn" { self.spare } else { self.scroll };
            panels::panel(&self.ctx(calc, &view, mono), &self.m, self.j, &self.results, w, h, self.detail, scroll)
        } else if self.forced || self.collapsed {
            vec![Line::plain(if self.args.minimal {
                format!("{:02}  {}G  [{}]", int(&g["stage"]), number(num(&g["gold"])), screens::loot_count(&g["pending"]))
            } else {
                uikit::compact(calc, &g)
            })]
        } else if self.hidden {
            screens::dashboard(calc, &view, w, h)
        } else {
            screens::combat(calc, &view, w, h, self.args.speed, still, mono)
        };
        // onboard.check: advance the tutorial when its step is done
        let all = steps();
        if self.dialog.is_none() && (store.g().get("tutorial").map_or(99, int) as usize) < all.len() {
            let ids: Vec<Value> = all.iter().map(|s| s[0].clone()).collect();
            let m = self.m.clone();
            let done = match store {
                Store::Shared(s) => s.edit(|g| game.act(g, "onboard_check", &[json!(m), json!(ids)]).map(|v| text(&v)))?,
                Store::Local(g) => text(&game.act(g, "onboard_check", &[json!(m), json!(ids)])?),
            };
            if !done.is_empty() {
                self.note = if now < self.until && !self.note.trim().is_empty() { format!("{} · {done}", self.note.trim_end()) } else { format!(" {done}") };
                self.until = now + 4.;
            }
        }
        let g = store.g();
        if !self.welcome.is_empty() && now >= self.until {
            self.welcome.clear();
        }
        if !self.welcome.is_empty() && self.m.is_empty() && !(self.forced || self.collapsed) && now < self.until && h >= 10 {
            lines = self.welcome.iter().take((h - 2).max(0) as usize).cloned().collect();
            lines.push(Line::plain(" C nhận rương  I kho  Esc đóng"));
            self.note.clear();
        }
        self.card = false;
        if let Some(rv) = &self.reveal {
            if self.dialog.is_none() && self.m == rv.page && now < rv.end {
                self.card = rv.page == "ascend" || (matches!(rv.page.as_str(), "o" | "i" | "forge") && rv.rare && h >= 10 && w >= 48);
                rv.draw(&mut lines, w, h, now, still, mono);
                colors::set_live(!still);
            }
        }
        if self.dialog.is_none() && !self.note.is_empty() && now < self.until && (!self.m.is_empty() || !(self.forced || self.collapsed)) {
            if h > lines.len() as i64 {
                lines.push(Line::plain(format!(" {}", self.note)));
            } else if lines.len() >= 3 && !self.card && self.welcome.is_empty() && (matches!(self.m.as_str(), "album" | "book" | "skill" | "pets" | "wardrobe") || self.note.contains("LC ")) {
                let n = lines.len();
                lines[n - 2] = Line::plain(format!(" {}", self.note));
            }
        }
        let guide_line = if self.dialog.is_none() && !(self.forced || self.collapsed) && h >= 8 { banner(g, w) } else { String::new() };
        if !guide_line.is_empty() && self.welcome.is_empty() && !self.card {
            let painted = Line::painted(guide_line.clone(), vec![Tint::B(colors::TITLE, true); guide_line.chars().count()]);
            if h > lines.len() as i64 {
                lines.push(painted);
            } else if lines.len() >= 3 {
                let n = lines.len();
                lines[n - 3] = painted;
            }
        }
        lines.truncate(h.max(0) as usize);
        if now < self.save_until && h > 0 {
            if (lines.len() as i64) < h {
                lines.push(Line::plain(self.save_message.clone()));
            } else {
                let n = lines.len();
                lines[n - 1] = Line::plain(self.save_message.clone());
            }
        }
        self.plain = lines.clone();
        self.shown = uikit::buttons(&lines);
        if let Some(t) = self.tab {
            if !self.shown.is_empty() {
                let t = t.rem_euclid(self.shown.len() as i64);
                self.tab = Some(t);
                let (row, a, b, _) = self.shown[t as usize].clone();
                lines[row] = uikit::highlight(&lines[row], a, b);
            }
        }
        Ok(Some(lines))
    }

    fn item_at(&self, g: &State) -> Value {
        let f = &self.focus;
        match f[0].as_str() {
            Some("gear") => g["gear"][int(&f[1]) as usize][int(&f[2]) as usize].clone(),
            Some("bag") => g["bag"][int(&f[1]) as usize].clone(),
            _ => Value::Null,
        }
    }

    fn pop_back(&mut self) {
        if let Some((m, j, hero)) = self.back.pop() {
            self.m = m;
            self.j = j;
            self.hero = hero;
        }
    }

    /// progress.act through afk-core, on the game's random stream: (message, prizes)
    fn play_page(&mut self, game: &mut Game, g: &mut State, m: &str, j: i64, battles: &mut afk_core::mobile::Battles) -> Result<(String, Vec<String>), String> {
        if m == "reset" || m == "confirm" {
            return self.reset_page(game, g, j).map(|v| (v, vec![]));
        }
        let mut mobile = afk_core::mobile::Mobile::new(None, None, vec![self.fresh_seed()], game.now());
        std::mem::swap(&mut mobile.host.random, &mut game.host.random);
        let out = if m == "wheel" { mobile.terminal_spins(g, j) } else { mobile.terminal_act(g, m, j, self.hero, battles).map(|v| (v, vec![])) };
        std::mem::swap(&mut mobile.host.random, &mut game.host.random);
        let (msg, prizes) = out?;
        let prizes = if m == "daily" { mobile.last.clone() } else { prizes };
        Ok((text(&msg), prizes))
    }

    /// The seed of an unseeded random.Random(): OS entropy, or AFK_FRESH + n for tests
    fn fresh_seed(&mut self) -> u64 {
        self.fresh += 1;
        if let Some(base) = std::env::var("AFK_FRESH").ok().and_then(|v| v.parse::<u64>().ok()) {
            return base + self.fresh - 1;
        }
        use std::hash::{BuildHasher, Hasher};
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u64(self.fresh);
        h.finish() & 0xffff_ffff
    }

    /// progress.act for "reset": Enter twice within 10 seconds
    fn reset_page(&mut self, game: &mut Game, g: &mut State, j: i64) -> Result<String, String> {
        let mono = self.mono;
        if j == 0 {
            self.reset_armed = 0.;
            progress::RESET_ARMED.with(|c| c.set(0.));
            return Ok("Đã hủy".into());
        }
        if mono - self.reset_armed < 10. {
            self.reset_armed = 0.;
            progress::RESET_ARMED.with(|c| c.set(0.));
            if game.home.join(".cloud").exists() {
                return Ok("Chạy afk cloud off trước khi reset.".into());
            }
            let seed = game.host.random.below(1 << 32);
            let now = game.now();
            let steps = game.host.steps();
            let new_game = super::new_game_request(game, seed, now, steps);
            let out = afk_core::store::StoreRequest::Reset { home: game.home.clone(), state: g.clone(), purge: false, stamp: super::local_stamp(now), new_game }.run().ok_or("reset")?;
            let hard = g.get("hardcore").cloned();
            *g = out["state"].as_object().cloned().unwrap_or_default();
            if let Some(hc) = hard {
                g.insert("hardcore".into(), hc);
            }
            return Ok(text(&out["message"]));
        }
        self.reset_armed = mono;
        progress::RESET_ARMED.with(|c| c.set(mono));
        Ok("⚠ Bấm Enter lần nữa trong 10 giây để xóa vĩnh viễn".into())
    }

    fn act(game: &mut Game, g: &mut State, name: &str, args: &[Value]) -> String {
        match game.act(g, name, args) {
            Ok(v) => text(&v),
            Err(Fail::Error(e)) => e,
            Err(_) => String::new(),
        }
    }

    /// ui.sort_bag: upgrades, then wearable items, then the rest (stable)
    fn sort_bag(calc: &Calc, g: &mut State) {
        let owned = owned(g);
        let snapshot = g.clone();
        let Some(bag) = g.get_mut("bag").and_then(Value::as_array_mut) else { return };
        let rank = |i: &Value| -> i64 {
            if !owned.contains(&int(&i[0])) {
                return 3;
            }
            if !truthy(&calc.call(&snapshot, "can_wear", std::slice::from_ref(i))) {
                return 2;
            }
            if truthy(&calc.call(&snapshot, "better", std::slice::from_ref(i))) {
                0
            } else {
                1
            }
        };
        let mut keyed: Vec<(i64, Value)> = bag.drain(..).map(|i| (rank(&i), i)).collect();
        keyed.sort_by_key(|x| x.0);
        bag.extend(keyed.into_iter().map(|x| x.1));
    }

    /// One key of ui.play
    #[allow(clippy::too_many_arguments)]
    /// `now` is the frame's start, `mono` the clock when the key arrived (ui.play's
    /// `now` and `time.monotonic()`)
    pub fn key(&mut self, k: String, store: &mut Store, game: &mut Game, calc: &Calc, w: i64, h: i64, now: f64, mono: f64) -> Res<Flow> {
        self.mono = mono;
        self.clear_canvas = false;
        let mut k = k;
        if k.is_empty() && self.m == "replay" {
            if let Some(r) = &self.replay {
                if r.done && r.auto && r.deadline != 0. && mono >= r.deadline {
                    k = "n".into();
                }
            }
        }
        if k.is_empty() {
            return Ok(Flow::Next);
        }
        if k == "f5" {
            self.save_message = match store {
                Store::Shared(s) => s.save_now()?,
                Store::Local(g) => {
                    let t = game.now();
                    game.host.sync(game.clock.as_ref(), g, t).map_err(Fail::Error)?;
                    local_save(game, g)?;
                    "✓ Đã lưu Local".into()
                }
            };
            self.save_message += &format!(" • {}", super::local_clock(game.now()));
            self.save_until = mono + 4.;
            return Ok(Flow::Next);
        }
        if store.shared() && matches!(k.as_str(), "q" | "z" | "\x03") {
            return Ok(Flow::Quit);
        }
        let dialog_open = self.dialog.is_some();
        if matches!(self.m.as_str(), "i" | "o" | "g") && !dialog_open && !self.guide && matches!(k.as_str(), "up" | "down") {
            self.tab = None;
            self.until = 0.;
            self.j = (self.j + if k == "down" { 1 } else { -1 }).clamp(0, (self.limit - 1).max(0));
            self.reveal = None;
            self.scroll = 0;
            return Ok(Flow::Next);
        }
        if k == "j" && !self.hidden && !dialog_open && !self.guide {
            self.clear_canvas = true;
        }
        if store.shared() && store.frame("begin")? {
            self.auto_floors = false;
            if let Some(r) = self.replay.as_mut() {
                r.auto = false;
                r.next_floor = 0;
            }
            self.dialog = None;
            self.note = store.notice();
            self.until = now + 3.;
            return Ok(Flow::Next);
        }
        self.reveal = None;
        if self.card && matches!(k.as_str(), " " | "esc") {
            self.tab = None;
            return Ok(Flow::Next);
        }
        if !self.welcome.is_empty() {
            self.welcome.clear();
            self.until = 0.;
        }
        if k != "d" && !k.starts_with("click:") {
            self.info_page = 0;
        }
        let n = n_slots();
        if let Some(rest) = k.strip_prefix("click:") {
            let mut it = rest.split(':').map(|v| v.parse::<i64>().unwrap_or(0));
            let (x, y) = (it.next().unwrap_or(0) - 1, it.next().unwrap_or(0) - 1);
            k = self.shown.iter().find(|b| b.0 as i64 == y && b.1 <= x && x < b.2).map(|b| b.3.clone()).unwrap_or_default();
            self.tab = None;
            if !(0 <= y && (y as usize) < self.plain.len()) {
                return Ok(Flow::Next);
            }
            if self.dialog.is_some() && k.is_empty() {
                return Ok(Flow::Next);
            }
            let line = |i: i64| self.plain.get(i as usize).map(|l| l.text.clone()).unwrap_or_default();
            if k.is_empty() && self.m == "grid" && 0 < y && (y as usize) + 2 < self.plain.len() {
                if let Some(selected) = self.plain.iter().position(|l| l.text.starts_with(" › ")) {
                    if (14..32).contains(&x) {
                        self.j += y - selected as i64;
                        self.grid_rarity = (x - 14) / 3;
                    }
                }
                return Ok(Flow::Next);
            }
            if k.is_empty() && self.m == "worn" && line(y).contains(['┏', '┌', '┗', '└']) {
                if let Some(top) = self.plain.iter().position(|l| l.text.contains(['┏', '┌'])) {
                    if let Some(sl) = panels::slot_at(w, x, y - top as i64) {
                        self.j = self.j / n * n + sl;
                        self.spare = 0;
                    }
                }
                return Ok(Flow::Next);
            }
            let list = panels::LIST.with(|l| l.borrow().clone());
            if k.is_empty() && self.m == "worn" && y == 0 {
                if let Some(hit) = list.tabs.iter().find(|t| t.0 <= x && x < t.1).map(|t| t.2) {
                    self.j = hit * n + self.j % n;
                    self.spare = 0;
                }
                return Ok(Flow::Next);
            }
            if k.is_empty() && self.m == "worn" && list.row.is_some_and(|r| y >= r) && x >= list.col {
                let pos = list.first + y - list.row.unwrap_or(0);
                if pos == self.spare {
                    k = "\r".into();
                } else {
                    self.spare = pos;
                    return Ok(Flow::Next);
                }
            }
            if k.is_empty() {
                let g = store.g().clone();
                let view = self.view(&g, self.hd);
                let ctx = self.ctx(calc, &view, mono);
                let Some((pos, same)) = uikit::pick(Some(&ctx), &self.plain, x, y, self.j, &self.m) else { return Ok(Flow::Next) };
                if !same {
                    self.info_page = 0;
                    self.j = pos.clamp(0, (self.limit - 1).max(0));
                    return Ok(Flow::Next);
                }
                k = "\r".into();
            }
        } else if k == "\t" || k == "backtab" {
            if !self.shown.is_empty() {
                let step = if k == "\t" { 1 } else { -1 };
                let t = match self.tab {
                    None => if step > 0 { 0 } else { -1 },
                    Some(t) => t + step,
                };
                self.tab = Some(t.rem_euclid(self.shown.len() as i64));
            }
            return Ok(Flow::Next);
        } else if let Some(t) = self.tab {
            if matches!(k.as_str(), "\r" | "\n") && !self.shown.is_empty() {
                k = self.shown[t.rem_euclid(self.shown.len() as i64) as usize].3.clone();
            }
            self.tab = None;
        }
        if !store.shared() {
            let t = game.now();
            game.host.sync(game.clock.as_ref(), store.g(), t).map_err(Fail::Error)?;
        }
        if matches!(k.as_str(), "q" | "z" | "\x03") {
            return Ok(Flow::Quit);
        }
        let enter = enter_key(&k);
        let still = self.args.no_animation;
        // dialogs
        if let Some(open) = self.dialog.as_mut() {
            if w < 40 || h < 5 {
                if k == "esc" {
                    self.dialog = None;
                }
                return Ok(Flow::Next);
            }
            let response = match open {
                Open::Practice(p) => p.handle(&k, mono, still || self.hidden),
                Open::Dialog(d) => {
                    let g = store.g();
                    let mut act = |g: &mut State, name: &str, args: &[Value]| game.act(g, name, args).map_err(|e| match e {
                        Fail::Error(s) => s,
                        _ => String::new(),
                    });
                    d.handle(&k, g, calc, &mut act).unwrap_or_else(Some)
                }
            };
            if let Some(resp) = response {
                self.dialog = None;
                self.tab = None;
                self.until = if resp.is_empty() { 0. } else { now + 4. };
                if !resp.is_empty() && !store.shared() {
                    local_save(game, store.g())?;
                }
                self.note = resp;
            }
            return Ok(Flow::Next);
        }
        if enter && (matches!(self.m.as_str(), "replay" | "spin") || battles_page(&self.m)) {
            let gap = mono - self.last_enter;
            self.last_enter = mono;
            if gap < 0.22 {
                return Ok(Flow::Next);
            }
        }
        if self.guide {
            if self.m == "worn" && k == "d" {
                self.info_page += 1;
                return Ok(Flow::Next);
            }
            self.guide = false;
            self.until = 0.;
            return Ok(Flow::Next);
        }
        let mut g = store.g().clone();
        let save = |game: &mut Game, store: &mut Store, g: State| -> Res<()> {
            *store.g() = g;
            if !store.shared() {
                local_save(game, store.g())?;
            }
            Ok(())
        };
        if self.m.is_empty() && k == "y" {
            let modes = ["low", "normal", "ultra"];
            let at = modes.iter().position(|m| *m == self.effects).unwrap_or(1);
            self.effects = modes[(at + 1) % 3].into();
            g.insert("effects".into(), json!(self.effects));
            self.note = format!("Hiệu ứng · {} · Y đổi", self.effects.to_uppercase());
            self.until = now + 3.;
            save(game, store, g)?;
            return Ok(Flow::Next);
        }
        if matches!(self.m.as_str(), "skill" | "pets" | "wardrobe") && w >= 40 && h >= 5 {
            let hero = self.hero;
            if self.m == "skill" {
                let ids = studio::kit_ids(hero);
                let j = self.j as usize;
                if k == "t" {
                    let mut view = self.view(&g, self.hd);
                    if let Some((_, n)) = self.preview_form {
                        view.insert("_preview_form".into(), json!(n));
                    }
                    self.dialog = Some(Open::Practice(Box::new(Practice::new(&view))));
                } else if k == "p" && j < ids.len() {
                    self.dialog = Some(Open::Dialog(Dialog::new("skill", hero, self.j, 0, 0)));
                } else if enter && j == ids.len() + 1 {
                    self.dialog = Some(Open::Dialog(Dialog::new("reset", hero, 0, 0, 0)));
                } else if matches!(k.as_str(), "1" | "2" | "3" | "4") && j < ids.len() && ids[j].starts_with('a') {
                    let tier: i64 = k.parse::<i64>().unwrap() - 1;
                    let sid = &ids[j];
                    let state = calc.call(&g, "kit_state", &[json!(hero), json!(sid)]);
                    let need = int(&consts("kits", "TIERS")[tier as usize]);
                    if int(&state["level"]) >= need && (tier != 3 || int(&state["reborn"]) != 0) {
                        let old = state["picks"][tier as usize].as_i64().unwrap_or(0);
                        self.dialog = Some(Open::Dialog(Dialog::new("branch", hero, self.j, tier, old)));
                    }
                }
            } else if self.m == "wardrobe" && hero < form_heroes() && matches!(k.as_str(), "[" | "]" | "g") {
                let mut view = g.clone();
                if let Some((_, n)) = self.preview_form {
                    view.insert("_preview_form".into(), json!(n));
                }
                let index = form(&view, hero);
                if k == "g" {
                    self.note = Self::act(game, &mut g, "pin_form", &[json!(hero), json!(index)]);
                    self.until = now + 3.;
                    self.preview_form = None;
                    save(game, store, g)?;
                } else {
                    let levels = consts("forms", "LEVELS").as_array().map_or(5, Vec::len) as i64;
                    let index = (index + if k == "]" { 1 } else { -1 }).rem_euclid(levels);
                    self.preview_form = Some((hero, index));
                    self.note = s(&consts("forms", "NAMES")[hero as usize][index as usize]);
                    self.until = if w < 72 || h < 19 { now + 2. } else { 0. };
                }
                return Ok(Flow::Next);
            } else if k == "p" {
                self.dialog = Some(Open::Dialog(Dialog::new(if self.m == "pets" { "pet" } else { "skin" }, hero, self.j, 0, 0)));
            } else if self.m == "wardrobe" && k == "t" {
                self.dialog = Some(Open::Dialog(Dialog::new("theme", 0, 0, 0, 0)));
            } else if self.m == "wardrobe" && k == "x" {
                let m = afk_core::mobile::Mobile::new(None, Some("outfit"), vec![], game.now());
                self.note = m.outfit(&mut g, hero, self.j).map(|v| text(&v)).unwrap_or_else(|e| e);
                self.until = now + 3.;
                save(game, store, g)?;
                return Ok(Flow::Next);
            }
            if self.dialog.is_some() {
                self.tab = None;
                self.until = 0.;
                return Ok(Flow::Next);
            }
        }
        if k == "?" && (is_page(&self.m) || self.m == "worn") {
            self.guide = true;
            self.until = 0.;
            return Ok(Flow::Next);
        }
        if self.m == "filters" {
            if matches!(k.as_str(), "up" | "down") {
                self.j = (self.j + if k == "down" { 1 } else { -1 }).rem_euclid(4);
            } else if matches!(k.as_str(), "left" | "right") {
                panels::cycle(&mut self.filters, self.j as usize, if k == "right" { 1 } else { -1 });
            } else if k == "0" {
                self.filters = [-1; 4];
            } else if enter || k == "t" || k == "esc" {
                self.m = "i".into();
                self.j = 0;
            }
            return Ok(Flow::Next);
        }
        if self.m == "grid" {
            if matches!(k.as_str(), "left" | "right") {
                let n = consts("engine", "RARITY").as_array().map_or(6, Vec::len) as i64;
                self.grid_rarity = (self.grid_rarity + if k == "right" { 1 } else { -1 }).rem_euclid(n);
                return Ok(Flow::Next);
            }
            if enter {
                self.back.push((self.m.clone(), self.j, self.hero));
                self.m = "i".into();
                self.j = 0;
                self.until = 0.;
                return Ok(Flow::Next);
            }
        }
        if self.m == "album" && self.j == 0 && k == "g" {
            self.back.push((self.m.clone(), self.j, self.hero));
            self.m = "grid".into();
            let (a, b) = progress::missing(&g).first().copied().unwrap_or((0, 0));
            self.j = a;
            self.grid_rarity = b;
            self.until = 0.;
            return Ok(Flow::Next);
        }
        if self.m == "i" && k == "t" {
            self.m = "filters".into();
            self.j = 0;
            self.until = 0.;
            return Ok(Flow::Next);
        }
        if k == "j" {
            self.hidden = if !(self.forced || self.collapsed) { !self.hidden } else { true };
            if self.forced || self.collapsed {
                self.forced = false;
                self.collapsed = false;
                g.insert("compact".into(), json!(false));
            }
            g.insert("hide_battle".into(), json!(self.hidden));
            if self.hidden {
                self.clear_canvas = true;
            }
            if self.m == "replay" && self.hidden {
                if let Some(r) = self.replay.as_mut() {
                    r.done = true;
                }
            }
            self.note = if self.hidden { "Đã ẩn trận · J hiện lại" } else { "Đã bật cảnh chiến đấu · J để ẩn" }.into();
            self.until = mono + 3.;
            save(game, store, g)?;
            return Ok(Flow::Next);
        }
        if self.m == "replay" {
            let r = self.replay.as_mut().unwrap();
            if k == "a" && r.next_floor != 0 {
                r.auto = !r.auto;
                r.deadline = 0.;
                return Ok(Flow::Next);
            }
            if !r.done {
                if k == "f" {
                    let speed = (r.speed * 2.).min(32.);
                    r.start = mono - (mono - r.start) * r.speed / speed;
                    r.speed = speed;
                } else if enter || k == "esc" {
                    r.done = true;
                }
                return Ok(Flow::Next);
            }
            let source = r.source.clone();
            let mut stay = true;
            if k == "n" && r.next_floor != 0 {
                let won = r.battles.last().is_some_and(|b| b.3.win);
                let _ = won;
                let mobile = afk_core::mobile::Mobile::new(None, Some("floor"), vec![], game.now());
                let next = mobile.next_floor(&mut g.clone(), &source, self.j, true).unwrap_or(0);
                if next != r.next_floor {
                    self.m = source;
                    return Ok(Flow::Next);
                }
                self.auto_floors = r.auto;
                self.m = source.clone();
                k = "\r".into();
                if self.m == "dungeon" {
                    self.j = dungeon_cursor(game, &g);
                }
                stay = false;
            } else if k == "r" && !still && !self.hidden {
                r.auto = false;
                r.speed = self.args.speed;
                r.restart(mono);
            } else if enter && !r.prizes.is_empty() {
                self.spun = (r.prizes.clone(), mono, self.j, "daily".into());
                self.m = "spin".into();
            } else if k == "h" || k == "i" {
                self.back.push((source, self.j, self.hero));
                self.m = k.clone();
                self.j = 0;
            } else if enter || k == "esc" {
                self.m = source;
                if self.m == "dungeon" {
                    self.j = dungeon_cursor(game, &g);
                }
                return Ok(Flow::Next);
            }
            if stay && matches!(self.m.as_str(), "replay" | "spin" | "h" | "i") {
                return Ok(Flow::Next);
            }
        }
        let enter = enter_key(&k);
        if k == "d" && is_page(&self.m) {
            self.info_page += 1;
            self.until = 0.;
            return Ok(Flow::Next);
        }
        if self.m == "spin" {
            if !still && mono - self.spun.1 < wheel::duration() {
                self.spun.1 -= wheel::duration();
                return Ok(Flow::Next);
            }
            let source = self.spun.3.clone();
            if k == "l" {
                self.back.push((source, self.j, self.hero));
                self.m = "l".into();
                self.j = 0;
                return Ok(Flow::Next);
            }
            if source == "daily" {
                let tiers = consts("daily", "TIERS").as_array().map_or(3, Vec::len) as i64;
                let done = int(&calc.call(&g, "daily_done", &[]));
                self.m = "daily".into();
                self.j = done.min(tiers - 1);
                if !enter || done >= tiers {
                    return Ok(Flow::Next);
                }
            } else if enter {
                let mut battles = vec![];
                let (msg, prizes) = self.play_page(game, &mut g, &source, self.spun.2, &mut battles).unwrap_or_else(|e| (e, vec![]));
                if !prizes.is_empty() {
                    self.spun = (prizes, mono, self.spun.2, source);
                    save(game, store, g)?;
                    return Ok(Flow::Next);
                }
                *store.g() = g;
                self.note = msg;
                self.until = mono + 3.;
                self.m = source;
                return Ok(Flow::Next);
            } else {
                self.m = source;
                return Ok(Flow::Next);
            }
        }
        if k == "esc" {
            let acts = activities();
            if self.m == "forge" {
                let at = self.focus.clone();
                if at[0] == "gear" {
                    self.m = "worn".into();
                    let h = int(&at[1]);
                    self.j = owned(&g).iter().position(|&x| x == h).map_or(0, |p| p as i64 * n + int(&at[2]));
                } else {
                    let bag_index = int(&at[1]);
                    self.m = "g".into();
                    if self.back.last().is_some_and(|b| b.0 == "i") {
                        let view = self.view(&g, self.hd);
                        let current = panels::order(&self.ctx(calc, &view, mono));
                        match current.iter().position(|&x| x == bag_index) {
                            Some(p) => self.j = p as i64,
                            None => {
                                self.pop_back();
                                return Ok(Flow::Next);
                            }
                        }
                    } else {
                        self.j = bag_index;
                    }
                }
            } else if !self.back.is_empty() {
                let previous_j = self.j;
                self.pop_back();
                if self.comparison {
                    self.j = previous_j;
                }
            } else if acts.contains(&self.m) && self.m != "m" {
                self.m = "m".into();
                self.j = self.menu_index;
            } else {
                self.m.clear();
            }
            self.until = 0.;
            return Ok(Flow::Next);
        }
        let mut msg = String::new();
        if matches!(self.m.as_str(), "album" | "book") && matches!(k.as_str(), "left" | "right") {
            self.m = if self.m == "album" { "book" } else { "album" }.into();
            self.j = 0;
            self.until = 0.;
            return Ok(Flow::Next);
        }
        if self.m == "m" && matches!(k.as_str(), "left" | "right") {
            let view = self.view(&g, self.hd);
            let ctx = self.ctx(calc, &view, mono);
            let groups = progress::groups_of(&ctx);
            let shown = progress::menu_of(&ctx);
            let starts: Vec<i64> = groups.iter().map(|(_, keys)| shown.iter().position(|v| *v == keys[0]).unwrap_or(0) as i64).collect();
            let group = starts.iter().enumerate().filter(|(_, &a)| a <= self.j).map(|(n, _)| n).max().unwrap_or(0);
            let row = self.j - starts[group];
            let group = (group as i64 + if k == "right" { 1 } else { -1 }).rem_euclid(starts.len() as i64) as usize;
            let size = groups[group].1.len() as i64;
            self.j = starts[group] + row.min(size - 1);
            return Ok(Flow::Next);
        }
        if matches!(self.m.as_str(), "o" | "g") && matches!(k.as_str(), "left" | "right") {
            self.scroll += if k == "right" { 1 } else { -1 };
            self.until = 0.;
            return Ok(Flow::Next);
        }
        self.scroll = 0;
        let acts = activities();
        let m = self.m.clone();
        let j = self.j;
        let pages = ["", "i", "g", "h", "r", "f", "l", "?"];
        if k == "v" {
            if self.forced {
                self.forced = false;
                g.insert("compact".into(), json!(false));
            } else {
                g.insert("compact".into(), json!(!self.collapsed));
            }
            self.collapsed = truthy(&g["compact"]);
            if self.collapsed {
                self.clear_canvas = true;
            }
            self.m.clear();
            self.back.clear();
        } else if w < 40 || h < 5 {
            return Ok(Flow::Next);
        } else if k == "d" && matches!(m.as_str(), "o" | "g") {
            self.detail = !self.detail;
            self.until = 0.;
            return Ok(Flow::Next);
        } else if k == "g" && m == "o" && !self.results.is_empty() {
            let item = self.results[j as usize].clone();
            if let Some(pos) = g["bag"].as_array().and_then(|b| b.iter().position(|x| *x == item)) {
                self.m = "g".into();
                self.j = pos as i64;
                self.detail = false;
                self.until = 0.;
                return Ok(Flow::Next);
            }
            let (hh, slot) = (int(&item[0]), int(&item[1]));
            if g["gear"][hh as usize][slot as usize] == item && owned(&g).contains(&hh) {
                self.m = "worn".into();
                self.j = owned(&g).iter().position(|&x| x == hh).unwrap_or(0) as i64 * n + slot;
                return Ok(Flow::Next);
            }
            msg = "Món này đã được phân giải".into();
        } else if k == "u" && matches!(m.as_str(), "g" | "worn") {
            self.focus = if m == "g" {
                if g["bag"].as_array().is_some_and(|b| !b.is_empty()) {
                    json!(["bag", if self.comparison { self.order[j as usize] } else { j }])
                } else {
                    Value::Null
                }
            } else {
                json!(["gear", owned(&g)[(j / n) as usize], j % n])
            };
            if truthy(&self.item_at(&g)) {
                self.m = "forge".into();
                self.j = 0;
                self.until = 0.;
                return Ok(Flow::Next);
            }
            msg = "Ô trống".into();
        } else if m == "forge" && enter {
            let before = self.item_at(&g);
            let out = game.host.action(game.clock.as_ref(), &mut g, "forge", &[self.focus.clone(), json!(j)]);
            match out {
                Ok(o) => {
                    if let Some(at) = o.at {
                        self.focus = at;
                    }
                    msg = text(&o.message);
                    let after = self.item_at(&g);
                    if int(&after[2]) > int(&before[2]) && int(&after[2]) >= 4 {
                        let mut r = studio::loot_card(calc, &[after], now);
                        r.page = "forge".into();
                        self.reveal = Some(r);
                    }
                    Self::act(game, &mut g, "changed", &[]);
                }
                Err(e) => msg = e,
            }
        } else if matches!(m.as_str(), "stars" | "ascend") && k == "u" {
            msg = Self::act(game, &mut g, "toggle_omni", &[]);
        } else if m == "skill" && matches!(k.as_str(), "l" | "1" | "2" | "3" | "4") {
            let ids = studio::kit_ids(self.hero);
            if j as usize >= ids.len() {
                return Ok(Flow::Next);
            }
            let sid = ids[j as usize].clone();
            if k == "l" {
                msg = Self::act(game, &mut g, "place", &[json!(self.hero), json!(sid)]);
                Self::act(game, &mut g, "changed", &[]);
            } else {
                let tier = k.parse::<usize>().unwrap() - 1;
                let need = int(&consts("kits", "TIERS")[tier]);
                let state = calc.call(&g, "kit_state", &[json!(self.hero), json!(sid)]);
                msg = if !sid.starts_with('a') {
                    "Nội tại không có nhánh".into()
                } else if int(&state["level"]) < need {
                    format!("Mở ở Lv{need} của {}", s(&studio::kit_skill(self.hero, &sid)["name"]))
                } else if tier == 3 && int(&state["reborn"]) == 0 {
                    "Thức tỉnh cần trùng sinh 1".into()
                } else {
                    "Chọn nhánh rồi Enter xác nhận".into()
                };
            }
        } else if k == "k" && m == "i" {
            msg = Self::act(game, &mut g, "fuse_keys", &[]);
        } else if k == "m" || k == "k" {
            if m == "h" || m == "worn" {
                let ids = owned(&g);
                self.hero = ids[(if m == "h" { j } else { j / n }) as usize];
            }
            if k == "k" && m != "skill" {
                self.back.push((m.clone(), j, self.hero));
            } else if k == "m" {
                self.back.clear();
            }
            self.m = if k == "m" { "m" } else { "skill" }.into();
            self.j = if k == "m" { self.menu_index } else { 0 };
            self.until = 0.;
            return Ok(Flow::Next);
        } else if matches!(k.as_str(), "left" | "right") && m == "dungeon" {
            let tab = 1 - int(&g["dungeon_tab"]);
            g.insert("dungeon_tab".into(), json!(tab));
            self.j = dungeon_cursor(game, &g);
            self.until = 0.;
            *store.g() = g;
            return Ok(Flow::Next);
        } else if matches!(k.as_str(), "left" | "right") && m == "daily" && calc.call(&g, "mark_options", &[]).is_array() {
            let marks = calc.call(&g, "mark_options", &[]);
            let count = int(&marks[1]);
            g.insert("mark_pick".into(), json!((int(&marks[0]) + if k == "right" { 1 } else { -1 }).rem_euclid(count.max(1))));
            self.until = 0.;
            *store.g() = g;
            return Ok(Flow::Next);
        } else if matches!(k.as_str(), "left" | "right") && matches!(m.as_str(), "skill" | "orders" | "trip" | "wardrobe" | "shop") {
            let team = owned(&g);
            let at = team.iter().position(|&x| x == self.hero).unwrap_or(0) as i64;
            self.hero = team[(at + if k == "right" { 1 } else { -1 }).rem_euclid(team.len() as i64) as usize];
            self.until = 0.;
            return Ok(Flow::Next);
        } else if m == "worn" && matches!(k.as_str(), "left" | "right" | "up" | "down" | "w" | "[" | "]" | "t") {
            if matches!(k.as_str(), "left" | "right") {
                let order: Vec<i64> = consts("engine", "ORDER").as_array().map(|a| a.iter().map(int).collect()).unwrap_or_default();
                let at = order.iter().position(|&x| x == j % n).unwrap_or(0) as i64 + if k == "right" { 1 } else { -1 };
                self.j = j / n * n + order[at.rem_euclid(n) as usize];
                self.spare = 0;
            } else if matches!(k.as_str(), "[" | "]" | "t") {
                let roster = owned(&g).len() as i64;
                self.j = ((j / n + if k == "[" { -1 } else { 1 }).rem_euclid(roster)) * n + j % n;
                self.spare = 0;
            } else {
                let view = self.view(&g, self.hd);
                let count = panels::spares(&self.ctx(calc, &view, mono), owned(&g)[(j / n) as usize], j % n).len() as i64;
                self.spare = (self.spare + if k == "down" { 1 } else { -1 }).min(count - 1).max(0);
            }
            return Ok(Flow::Next);
        } else if matches!(k.as_str(), "up" | "down" | "w" | "left" | "right") {
            self.j = (j + if matches!(k.as_str(), "up" | "w" | "left") { -1 } else { 1 }).rem_euclid(self.limit.max(1));
            return Ok(Flow::Next);
        } else if k == "c" && m != "forge" {
            let p = &g["pending"];
            if screens::loot_count(p) != 0 || truthy(&p["coins"]) {
                msg = Self::act(game, &mut g, "claim", &[]) + " • 3 mở hết";
                self.m = "i".into();
                self.j = 0;
            } else {
                msg = "Chưa có rương chờ nhận · vàng và EXP tự vào ví".into();
            }
        } else if k == "e" && matches!(m.as_str(), "" | "h" | "worn") {
            let power = calc.team_cp(&g);
            let out = Self::act(game, &mut g, "equip_best", &[]);
            let after = calc.team_cp(&g);
            msg = format!("{out} · LC {} → {} ({})", super::commas(power), super::commas(after), super::signed_commas(after - power));
        } else if k == "\t" || (pages.contains(&k.as_str()) && !(m == "i" && k == "f")) {
            if acts.contains(&m) && (k == "h" || k == "i") {
                self.back.push((m.clone(), j, self.hero));
            }
            self.m = if k == "\t" && pages.contains(&m.as_str()) {
                pages[(pages.iter().position(|p| *p == m).unwrap() + 1) % pages.len()].into()
            } else if k == "\t" {
                "i".into()
            } else {
                k.clone()
            };
            self.detail = false;
            self.j = if self.m == "f" { int(&g["priority"]) } else { 0 };
            if self.m == "g" && h >= 12 {
                self.m = "i".into();
            }
            if self.m == "g" {
                Self::sort_bag(calc, &mut g);
                *store.g() = g;
            }
            self.until = 0.;
            return Ok(Flow::Next);
        } else if acts.contains(&m) && (enter || (k == "a" && matches!(m.as_str(), "tower" | "dungeon"))) {
            if k == "a" {
                self.auto_floors = true;
                if m == "dungeon" {
                    self.j = dungeon_cursor(game, &g);
                    let tab = int(&g["dungeon_tab"]) as usize;
                    if self.j < int(&g["dungeon_best"][tab]) {
                        self.auto_floors = false;
                        self.note = "Đã hoàn thành mọi tầng".into();
                        self.until = now + 3.;
                        return Ok(Flow::Next);
                    }
                } else if self.j >= 3 {
                    self.j = 0;
                }
            }
            let j = self.j;
            if m == "m" {
                self.menu_index = j;
                let view = self.view(&g, self.hd);
                let menu = progress::menu_of(&self.ctx(calc, &view, mono));
                let target = menu[(j as usize).min(menu.len() - 1)].clone();
                self.m = target.clone();
                self.until = 0.;
                if g.get("fresh").and_then(Value::as_array).is_some_and(|a| a.contains(&json!(target))) {
                    Self::act(game, &mut g, "onboard_seen", &[json!(target)]);
                    let tip = consts("onboard", "TIPS").get(&target).and_then(Value::as_str).map(String::from).unwrap_or_else(|| consts("progress", "HINTS").get(&target).and_then(Value::as_str).unwrap_or("").to_string());
                    self.note = format!(" ✦ {tip}");
                    self.until = mono + 8.;
                }
                if target == "trip" {
                    let team = g["team"].as_array().cloned().unwrap_or_default();
                    if let Some(x) = owned(&g).into_iter().find(|h| !team.contains(&json!(h))) {
                        self.hero = x;
                    }
                }
                self.j = if target == "daily" {
                    int(&calc.call(&g, "daily_done", &[])).min(2)
                } else if target == "dungeon" {
                    dungeon_cursor(game, &g)
                } else {
                    0
                };
                *store.g() = g;
                return Ok(Flow::Next);
            }
            if matches!(m.as_str(), "album" | "book") {
                if let Some((target, tj, th)) = progress::destination(&g, &m, j, self.hero) {
                    if !truthy(&calc.call(&g, "available", &[json!(target)])) {
                        let need = consts("onboard", "OPEN_AT").get(&target).map(afk_core::pyjson::py_str).unwrap_or_else(|| "None".into());
                        self.note = format!("Qua ải {need} để mở {}", progress::label(&target));
                        self.until = now + 3.;
                        return Ok(Flow::Next);
                    }
                    self.back.push((m.clone(), j, self.hero));
                    self.m = target;
                    self.j = tj;
                    self.hero = th;
                    self.until = 0.;
                }
                return Ok(Flow::Next);
            }
            // ui.play's `view`: the party as the frame drew it, before this action
            let frame_view = self.view(&g, self.hd);
            let pets_before: Vec<i64> = g["pets"].as_array().map(|a| a.iter().map(int).collect()).unwrap_or_default();
            let skins_before = g["skins"].as_array().map_or(0, Vec::len);
            let mut who = -1;
            let mut previous_form = 0;
            if m == "ascend" {
                let ids = owned(&g);
                who = ids[(j as usize).min(ids.len() - 1)];
                previous_form = studio::unlocked(&g, who);
            }
            let mut battles = vec![];
            let (mut out, prizes) = self.play_page(game, &mut g, &m, j, &mut battles).unwrap_or_else(|e| (e, vec![]));
            self.reveal = studio::acquired(calc, &g, &m, &pets_before, skins_before, now);
            if m == "ascend" && who < form_heroes() && studio::unlocked(&g, who) > previous_form {
                let view = self.view(&g, self.hd);
                self.reveal = Some(Reveal::transformation(&view, who, now));
                out += &format!(" · {}", s(&consts("forms", "NAMES")[who as usize][studio::unlocked(&g, who) as usize]));
            }
            if !battles.is_empty() {
                let mut j = self.j;
                if m == "daily" && !prizes.is_empty() {
                    j = int(&calc.call(&g, "daily_done", &[])).min(2);
                }
                if m == "ruins" {
                    j = 0;
                }
                self.j = j;
                Self::log(game, &mut g, &out);
                let party = group(&frame_view, if m == "tower" { 3 } else { 1 });
                let fights = battles.into_iter().map(|(t, st, b, raw, key)| (t, st, b, Fight::from(raw), key)).collect::<Vec<_>>();
                let won = fights.last().is_some_and(|f| f.3.win);
                let mut r = Replay::new(fights, &out, &m, party, mono, self.args.speed, if m == "daily" { prizes } else { vec![] }, still || self.hidden);
                let mobile = afk_core::mobile::Mobile::new(None, Some("floor"), vec![], game.now());
                r.next_floor = mobile.next_floor(&mut g.clone(), &m, j, won).unwrap_or(0);
                r.auto = self.auto_floors && r.next_floor != 0;
                self.auto_floors = false;
                self.replay = Some(r);
                self.m = "replay".into();
                self.until = 0.;
                save(game, store, g)?;
                return Ok(Flow::Next);
            }
            self.auto_floors = false;
            if m == "wheel" && !prizes.is_empty() {
                self.spun = (prizes, mono, j, m.clone());
                self.m = "spin".into();
                save(game, store, g)?;
                return Ok(Flow::Next);
            }
            if matches!(m.as_str(), "trip" | "ruins") {
                self.j = 0;
            }
            if !out.is_empty() {
                Self::log(game, &mut g, &out);
            }
            msg = out;
        } else if k == "b" && m == "stage" && j > 0 {
            let stage = int(&g["frontier"]) - j + 1;
            msg = Self::act(game, &mut g, "challenge", &[json!(stage)]);
            self.m.clear();
        } else if k == "b" {
            msg = Self::act(game, &mut g, "challenge", &[Value::Null]);
            self.m.clear();
        } else if k == "a" && m == "i" {
            self.back.push((m.clone(), j, self.hero));
            self.m = "filter".into();
            self.j = int(&g["filter"]);
            self.until = 0.;
            return Ok(Flow::Next);
        } else if k == "a" {
            let auto = !truthy(&g["auto"]);
            g.insert("auto".into(), json!(auto));
            g.insert("gate".into(), json!(false));
            msg = format!("Tự vượt {}", if auto { "bật" } else { "tắt" });
        } else if m == "c" && enter {
            msg = Self::act(game, &mut g, "claim", &[]);
            self.m = "i".into();
        } else if m == "i" && enter && self.order.is_empty() && self.filters.iter().any(|&v| v >= 0) {
            msg = "Không có món phù hợp · T đổi lọc".into();
        } else if m == "i" && enter && !self.order.is_empty() {
            self.back.push((m.clone(), j, self.hero));
            self.m = "g".into();
            self.detail = true;
            return Ok(Flow::Next);
        } else if m == "i" && (enter || matches!(k.as_str(), "1" | "2" | "3")) {
            if screens::loot_g(&g) == 0 && screens::loot_count(&g["pending"]) != 0 {
                Self::act(game, &mut g, "claim", &[]);
            }
            let album = g["album"].as_array().map_or(0, Vec::len);
            let book = g["book"].as_array().map_or(0, Vec::len);
            let bag_before = g["bag"].as_array().map_or(0, Vec::len) as i64;
            let dust_before = int(&g["dust"]);
            let count = match k.as_str() {
                "3" => screens::loot_g(&g),
                "1" => 1,
                _ => 10,
            };
            let items = game.act(&mut g, "open_boxes", &[json!(count), json!(true)]).unwrap_or(Value::Null);
            let items = match items { Value::Array(items) => items, _ => Vec::new() };
            if !items.is_empty() {
                self.j = 0;
                self.m = "o".into();
                self.detail = false;
                self.reveal = Some(studio::loot_card(calc, &items, now));
                msg = format!("Mở {} món · E tự mặc", items.len());
                let recycled = items.len() as i64 - (g["bag"].as_array().map_or(0, Vec::len) as i64 - bag_before);
                if recycled != 0 {
                    msg += &format!(" · Tách {recycled} (+{} bụi)", int(&g["dust"]) - dust_before);
                }
                let album_now = g["album"].as_array().map_or(0, Vec::len);
                if album_now > album {
                    msg += &format!(" · Album +{}", album_now - album);
                }
                let book_now = g["book"].as_array().map_or(0, Vec::len);
                if book_now > book {
                    msg += &format!(" · Đồ đặc trưng +{}", book_now - book);
                }
                self.results = items;
            } else {
                msg = "Không còn rương • đợi thêm hoặc đánh boss".into();
            }
        } else if matches!(m.as_str(), "g" | "o" | "i") && k == "e" {
            let power = calc.team_cp(&g);
            let out = Self::act(game, &mut g, "equip_best", &[]);
            let after = calc.team_cp(&g);
            msg = format!("{out} · LC {} → {} ({})", super::commas(power), super::commas(after), super::signed_commas(after - power));
        } else if m == "i" && k == "f" {
            let old = g["bag"].as_array().map_or(0, Vec::len);
            msg = if self.order.is_empty() {
                "Không có món phù hợp · T đổi lọc".into()
            } else {
                let pick = self.order[(j as usize).min(self.order.len() - 1)];
                Self::act(game, &mut g, "fuse_items", &[json!(pick), json!(self.order)])
            };
            if g["bag"].as_array().map_or(0, Vec::len) < old && int(&g["bag"][0][2]) >= 4 {
                let mut r = studio::loot_card(calc, &[g["bag"][0].clone()], now);
                r.page = "i".into();
                self.reveal = Some(r);
            }
        } else if matches!(m.as_str(), "g" | "o" | "i") && k == "s" {
            let set = if m == "i" { json!(self.order) } else { Value::Null };
            msg = Self::act(game, &mut g, "salvage", &[set]);
            if m == "o" {
                self.m = "i".into();
            }
            self.j = 0;
        } else if m == "g" && enter && g["bag"].as_array().is_some_and(|b| !b.is_empty()) {
            let power = calc.team_cp(&g);
            let idx = if self.comparison { self.order[j as usize] } else { j };
            let out = Self::act(game, &mut g, "equip", &[json!(idx)]);
            let after = calc.team_cp(&g);
            msg = format!("{out} · LC {} ({})", super::commas(after), super::signed_commas(after - power));
        } else if m == "h" && k == "s" {
            self.back.push((m.clone(), j, self.hero));
            self.m = "stars".into();
            self.until = 0.;
            return Ok(Flow::Next);
        } else if m == "h" && k == "p" {
            self.back.push((m.clone(), j, self.hero));
            self.m = "ascend".into();
            self.until = 0.;
            return Ok(Flow::Next);
        } else if m == "h" && k == "d" {
            self.m = "worn".into();
            self.j = j * n;
            self.spare = 0;
            return Ok(Flow::Next);
        } else if m == "worn" && k == "d" {
            self.m = "h".into();
            self.j = j / n;
            return Ok(Flow::Next);
        } else if matches!(m.as_str(), "wardrobe" | "worn") && k == "s" {
            let who = if m == "wardrobe" { self.hero } else { owned(&g)[(j / n) as usize] };
            self.back.push((m.clone(), j, self.hero));
            self.m = "stars".into();
            self.j = owned(&g).iter().position(|&x| x == who).unwrap_or(0) as i64;
            self.until = 0.;
            return Ok(Flow::Next);
        } else if m == "worn" && enter {
            let view = self.view(&g, self.hd);
            let found = panels::spares(&self.ctx(calc, &view, mono), owned(&g)[(j / n) as usize], j % n);
            if !found.is_empty() {
                let power = calc.team_cp(&g);
                let pick = found[(self.spare as usize).min(found.len() - 1)].0;
                let out = Self::act(game, &mut g, "equip", &[json!(pick)]);
                let after = calc.team_cp(&g);
                msg = format!("{out} · LC {} ({})", super::commas(after), super::signed_commas(after - power));
                self.spare = 0;
            } else {
                msg = "Túi không có món nào cho ô này".into();
            }
        } else if m == "h" && (enter || k == "x") {
            let hero = owned(&g)[j as usize];
            msg = Self::act(game, &mut g, "upgrade", &[json!(hero), json!(k == "x")]);
        } else if m == "h" && matches!(k.as_str(), "1" | "2" | "3") {
            let hero = owned(&g)[j as usize];
            let slot = k.parse::<usize>().unwrap() - 1;
            msg = if g["mission"].get(0).is_some_and(|v| int(v) == hero) && truthy(&g["mission"]) {
                "Tướng đang viễn chinh".into()
            } else {
                let team = g.get_mut("team").and_then(Value::as_array_mut).unwrap();
                if let Some(old) = team.iter().position(|v| int(v) == hero) {
                    team[old] = team[slot].clone();
                }
                team[slot] = json!(hero);
                Self::act(game, &mut g, "changed", &[]);
                format!("{} → vị trí {}", afk_cli::term::game::hero(hero), slot + 1)
            };
        } else if m == "r" && enter {
            msg = Self::act(game, &mut g, "rune", &[json!(j)]);
        } else if m == "f" && enter {
            g.insert("priority".into(), json!(j));
            if !truthy(&g["boss"]) {
                let stage = game.act(&mut g, "best_stage", &[])?;
                g.shift_remove("next_stage");
                g.insert("snapshot".into(), Value::Null);
                g.insert("elapsed".into(), json!(0.0));
                g.insert("waves".into(), json!(0));
                g.insert("boss".into(), json!(false));
                g.insert("stage".into(), json!(text(&stage).parse::<i64>().unwrap_or(1)));
            }
            msg = format!("Ưu tiên {}", s(&consts("engine", "PRIORITY")[j as usize]));
        } else {
            *store.g() = g;
            return Ok(Flow::Next);
        }
        let last = g["log"].as_array().and_then(|l| l.last()).cloned();
        if !msg.is_empty() && !acts.contains(&self.m) && last != Some(json!(msg)) {
            Self::log(game, &mut g, &msg);
        }
        self.until = if msg.is_empty() { 0. } else { mono + 3. };
        self.note = msg;
        save(game, store, g)?;
        Ok(Flow::Next)
    }

    fn log(game: &mut Game, g: &mut State, msg: &str) {
        let _ = game.act(g, "log", &[json!(msg)]);
    }

    /// The HD picture: which line holds it, how many rows it covers
    pub fn picture(&self, lines: &[Line]) -> Option<(usize, usize, Value)> {
        if !self.hd {
            return None;
        }
        let idx = lines.iter().position(|l| l.dots.is_some())?;
        let mut end = idx + 1;
        while end < lines.len() && lines[end].dots_area {
            end += 1;
        }
        Some((idx, end, lines[idx].dots.clone().unwrap()))
    }
}

/// ui.main: the interactive client on the shared daemon
pub fn play(mut game: Game, hardcore: bool, argv: &[String]) -> Res<ExitCode> {
    let args = Args::parse(argv);
    colors::set_still(args.no_animation);
    let session = Session::open(&game.home, hardcore)?;
    let _terminal = tty::Terminal::enter()?;
    let start = Instant::now();
    let mono = || start.elapsed().as_secs_f64() + 1000.;
    let mut store = Store::Shared(Box::new(session));
    let away = match &mut store {
        Store::Shared(s) => s.away.take(),
        Store::Local(_) => None,
    };
    let g0 = store.g().clone();
    let mut app = App::new(args.clone(), &g0, mono());
    app.greet(&g0, away, game.now(), mono());
    let previous_compact = g0.get("compact").cloned();
    let mut allow_hd = !(args.ascii || args.theme != "color") && !args.no_animation && std::env::var("AFK_NO_DOTS").unwrap_or_default().is_empty();
    let mut canvas: Option<tty::Canvas> = None;
    let mut calc = Calc::new(game.now());
    let mut old: Vec<String> = vec![];
    let mut dims = (0, 0);
    loop {
        let win = tty::size();
        let (w, h) = (win.ws_col as i64, win.ws_row as i64);
        if dims != (w, h) {
            old.clear();
            dims = (w, h);
            tty::write("\x1b[2J")?;
        }
        if allow_hd && canvas.is_none() && w >= 72 && h >= 20 {
            canvas = tty::Canvas::new();
            allow_hd = canvas.is_some();
        }
        calc.now = game.now();
        let now = mono();
        let Some(mut lines) = app.frame(&mut store, &mut game, &calc, w, h, now, canvas.is_some())? else { break };
        let mut picture = false;
        if let Some((idx, end, state)) = app.picture(&lines) {
            if let Some(c) = canvas.as_mut() {
                // A queued key may hide or replace the scene. Avoid writing
                // a large stale image before handling it.
                if app.keys.is_empty() {
                    let k = tty::key(0);
                    if !k.is_empty() {
                        app.keys.push_back(k);
                    }
                }
                if app.keys.is_empty() && c.draw(&state, w, (end - idx) as i64, idx as i64 + 1).is_err() {
                    canvas = None;
                    allow_hd = false;
                    lines[idx] = Line::plain("  Chibi cần Ghostty/Kitty và afk-render (Rust)");
                } else {
                    picture = true;
                    colors::set_live(true);
                    let left = state.get("wardrobeLeft").map_or(0, int) as usize;
                    let visible = canvas.as_ref().is_some_and(tty::Canvas::visible);
                    for row in lines.iter_mut().take(end).skip(idx) {
                        if left > 0 {
                            let text: String = row.text.chars().take(left).collect();
                            let colors = row.colors.as_ref().map(|c| c.iter().take(left).copied().collect());
                            *row = Line { text, colors, ..Line::default() };
                        } else {
                            *row = Line::plain("");
                        }
                    }
                    if !visible && left == 0 {
                        lines[idx] = Line::plain("  Đang tải trận chibi…");
                    }
                }
            }
        }
        if !picture {
            if let Some(c) = canvas.as_mut() {
                c.clear();
            }
        }
        let styled = uikit::style(&lines, args.ascii, &args.theme, w, now);
        let mut data = String::new();
        for n in 0..old.len().max(styled.len()) {
            let line = styled.get(n).cloned().unwrap_or_default();
            if n >= old.len() || line != old[n] {
                data += &format!("\x1b[{};1H{line}\x1b[K", n + 1);
            }
        }
        if !data.is_empty() {
            tty::write(&data)?;
        }
        old = styled;
        let wait = app.timeout(picture) - (mono() - now);
        let k = match app.keys.pop_front() {
            Some(k) => k,
            None => {
                let ms = (wait.max(0.001) * 1000.) as i32;
                match canvas.as_mut() {
                    Some(c) if picture => c.wait_key(ms),
                    _ => tty::key(ms),
                }
            }
        };
        let handled_key = !k.is_empty();
        let toggle_home = k == "j" && app.m.is_empty() && app.dialog.is_none() && !app.guide;
        if app.key(k, &mut store, &mut game, &calc, w, h, now, mono())? == Flow::Quit {
            break;
        }
        if let Some(c) = canvas.as_mut() {
            if toggle_home && app.hidden && picture {
                c.hide_battle();
            } else if !toggle_home && handled_key {
                c.cancel_resume();
            }
        }
        if app.clear_canvas {
            if let Some(c) = canvas.as_mut() {
                c.clear();
            }
        }
    }
    if args.compact || args.minimal {
        if let Some(v) = previous_compact {
            store.frame("begin")?;
            store.g().insert("compact".into(), v);
            store.frame("get")?;
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// `afk __script`: run the client on a save in memory with a list of keys,
/// a fixed clock and terminal size; print every frame as JSON lines.
pub fn script(mut game: Game, input: &str) -> Res<ExitCode> {
    let spec: Value = serde_json::from_str(input).map_err(|e| Fail::Error(e.to_string()))?;
    let args = Args::parse(&super::strs_of(&spec["argv"]));
    colors::set_still(args.no_animation);
    let mut store = Store::Local(spec["g"].as_object().cloned().unwrap_or_default());
    let (w, h) = (int(&spec["w"]), int(&spec["h"]));
    let step = num(&spec["step"]);
    let mut mono = num(&spec["mono"]);
    let g0 = store.g().clone();
    let mut app = App::new(args, &g0, mono);
    let before = spec["before"].as_object().cloned();
    app.greet(&g0, before.map(|b| (text(&spec["summary"]), b)), game.now(), mono);
    let calc = Calc::new(game.now());
    let mut frames = vec![];
    for k in super::strs_of(&spec["keys"]) {
        let Some(lines) = app.frame(&mut store, &mut game, &calc, w, h, mono, false)? else { break };
        frames.push(json!({"lines": afk_cli::term::text::lines_json(&lines), "m": app.m, "j": app.j}));
        let now = mono;
        mono += step;
        if app.key(k, &mut store, &mut game, &calc, w, h, now, mono)? == Flow::Quit {
            break;
        }
    }
    if let Some(lines) = app.frame(&mut store, &mut game, &calc, w, h, mono, false)? {
        frames.push(json!({"lines": afk_cli::term::text::lines_json(&lines), "m": app.m, "j": app.j}));
    }
    let out = json!({"frames": frames, "g": store.g().clone()});
    println!("{out}");
    Ok(ExitCode::SUCCESS)
}
