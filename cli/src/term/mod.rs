//! The terminal screens of afk_sh in Rust: colours, pixel sprites, scenes,
//! panels and the interactive loop. Static tables come from
//! cli/data/term.json (tools/export_term.py); every function mirrors the
//! Python one it names, so tests/test_native_term.py can compare them.
use serde_json::{json, Value};
use std::sync::LazyLock;

pub mod battle_view;
pub mod bigscene;
pub mod bram;
pub mod chibi;
pub mod choreography;
pub mod colors;
pub mod dots;
pub mod fight;
pub mod field_art;
pub mod foes;
pub mod game;
pub mod gallery;
pub mod scenery;
pub mod screens;
pub mod showcase;
pub mod text;
pub mod vfx;
pub mod wheel;
pub mod motion;
pub mod panels;
pub mod progress;
pub mod replay;
pub mod studio;
pub mod uikit;
pub mod pixel;
pub mod portraits;

pub static DATA: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../data/term.json")).expect("cli/data/term.json"));

/// One character's colour: None, an xterm index, (index, bold),
/// (index, bold, background) or the reverse-video focus mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tint {
    #[default]
    No,
    C(i64),
    B(i64, bool),
    Bg(i64, bool, i64),
    /// (index, False, None): an effect over a cell that had no colour
    BgNone(i64),
    /// (index, False, (n, bold)): an effect over a bold sprite cell; Python
    /// writes the tuple into the escape as it is
    BgPair(i64, i64, bool),
    Focus,
}

impl Tint {
    pub fn json(self) -> Value {
        match self {
            Tint::No => Value::Null,
            Tint::C(n) => json!(n),
            Tint::B(n, b) => json!([n, b]),
            Tint::Bg(n, b, k) => json!([n, b, k]),
            Tint::BgNone(n) => json!([n, false, null]),
            Tint::BgPair(n, m, b) => json!([n, false, [m, b]]),
            Tint::Focus => json!("focus"),
        }
    }
    pub fn from_json(v: &Value) -> Tint {
        match v {
            Value::Null => Tint::No,
            Value::String(_) => Tint::Focus,
            Value::Array(a) if a.len() == 3 && a[2].is_null() => Tint::BgNone(int(&a[0])),
            Value::Array(a) if a.len() == 3 && a[2].is_array() => Tint::BgPair(int(&a[0]), int(&a[2][0]), a[2][1].as_bool().unwrap_or(false)),
            Value::Array(a) if a.len() == 3 => Tint::Bg(int(&a[0]), a[1].as_bool().unwrap_or(false), int(&a[2])),
            Value::Array(a) => Tint::B(int(&a[0]), a.get(1).and_then(Value::as_bool).unwrap_or(false)),
            v => Tint::C(int(v)),
        }
    }
    /// a three-item tuple in Python
    pub fn triple(self) -> bool {
        matches!(self, Tint::Bg(..) | Tint::BgNone(_) | Tint::BgPair(..))
    }
    pub fn is_none(self) -> bool {
        self == Tint::No
    }
}

/// A row of text with one colour per character (Python's (text, tints) pairs).
pub type Row = (String, Vec<Tint>);

pub fn row_json(r: &Row) -> Value {
    json!([r.0, r.1.iter().map(|t| t.json()).collect::<Vec<_>>()])
}
pub fn rows_json(rows: &[Row]) -> Value {
    Value::Array(rows.iter().map(row_json).collect())
}

pub fn int(v: &Value) -> i64 {
    v.as_i64().unwrap_or_else(|| v.as_f64().map_or(0, |x| x as i64))
}
/// Python truthiness of a JSON value
pub fn truthy(v: &Value) -> bool {
    afk_core::party::truthy(Some(v))
}
pub fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.)
}

/// Python round(): halves to even
pub fn pyround(x: f64) -> i64 {
    x.round_ties_even() as i64
}

/// tuple[i] with Python's negative indices
pub fn at<T: Copy>(items: &[T], i: i64) -> T {
    let n = items.len() as i64;
    items[(if i < 0 { n + i } else { i }) as usize]
}

/// a // b and a % b on ints, as Python floors them
pub fn floordiv(a: i64, b: i64) -> i64 {
    a.div_euclid(b) - if b < 0 && a.rem_euclid(b) != 0 { 1 } else { 0 }
}
pub fn pymod(a: i64, b: i64) -> i64 {
    a - b * floordiv(a, b)
}
/// float % float as Python takes it (the sign of the divisor)
pub fn fmod(a: f64, b: f64) -> f64 {
    let r = a % b;
    if r != 0. && (r < 0.) != (b < 0.) { r + b } else { r }
}

/// `afk __art`: JSON lines {"f": name, "a": [args]} in, one JSON result out
/// per line. tests/test_native_term.py drives the drawing functions with it.
pub fn serve() -> std::process::ExitCode {
    use std::io::{BufRead, Write};
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let req: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(e) => json!({"error": e.to_string()}),
        };
        let f = req["f"].as_str().unwrap_or("");
        let a = req["a"].as_array().cloned().unwrap_or_default();
        let result = match std::panic::catch_unwind(|| call(f, &a)) {
            Ok(Ok(v)) => json!({"ok": v}),
            Ok(Err(e)) => json!({"error": e}),
            Err(_) => json!({"error": "panic"}),
        };
        let _ = writeln!(out, "{result}");
        let _ = out.flush();
    }
    std::process::ExitCode::SUCCESS
}

fn call(f: &str, a: &[Value]) -> Result<Value, String> {
    let arg = |i: usize| a.get(i).cloned().unwrap_or(Value::Null);
    Ok(match f {
        "dots.shot" => dots::shot(int(&arg(0)),int(&arg(1)),int(&arg(2)),truthy(&arg(3))),
        "chibi.hero" | "chibi.pet" => rows_json(&chibi::portrait(int(&arg(0)),arg(1).as_i64(),num(&arg(2)),int(&arg(3)) as usize,&arg(4),f=="chibi.pet")),
        "chibi.trail" => rows_json(&chibi::trail(int(&arg(0)),arg(1).as_i64(),int(&arg(2)) as usize,int(&arg(3)) as usize,int(&arg(4)) as usize,int(&arg(5)) as usize,&arg(6))),
        "colors.shade" => colors::shade(Tint::from_json(&arg(0)), int(&arg(1))).json(),
        "colors.paint" => {
            let tints: Vec<Tint> = arg(1).as_array().map(|v| v.iter().map(Tint::from_json).collect()).unwrap_or_default();
            json!(colors::paint(arg(0).as_str().unwrap_or(""), &tints))
        }
        "colors.shine" => colors::shine(int(&arg(0)), int(&arg(1)), int(&arg(2)), num(&arg(3))).json(),
        "colors.rich" => {
            colors::set_still(arg(3).as_bool().unwrap_or(false));
            let line = arg(0);
            let r = if let Some(p) = line.as_array() {
                let tints: Vec<Tint> = p[1].as_array().map(|v| v.iter().map(Tint::from_json).collect()).unwrap_or_default();
                colors::rich_painted(p[0].as_str().unwrap_or(""), &tints, num(&arg(4)))
            } else {
                colors::rich(line.as_str().unwrap_or(""), int(&arg(1)), arg(2).as_bool().unwrap_or(false), num(&arg(4)))
            };
            colors::set_still(false);
            json!(r)
        }
        "motion.sample" => motion::sample(int(&arg(0)) as usize, num(&arg(1))).json(),
        "motion.special" => {
            let (rig, h, t) = motion::special(int(&arg(0)) as usize, num(&arg(1)));
            json!([rig.json(), h, t])
        }
        "motion.trail_point" => {
            let rig = motion::Pose::from_json(&arg(2));
            json!(motion::trail_point(int(&arg(0)), int(&arg(1)), &rig, int(&arg(3))))
        }
        "pixel.sprite" | "pixel.portrait" => {
            let gear: Vec<Option<i64>> = arg(6).as_array().map(|v| v.iter().map(|x| x.as_i64()).collect()).unwrap_or_default();
            let gear = [gear[0], gear[1], gear[2], gear[3]];
            let (h, n, w, height) = (int(&arg(0)), int(&arg(1)), int(&arg(2)), int(&arg(3)));
            let skin = arg(4).as_i64();
            let (uniform, phase, cast) = (int(&arg(5)), int(&arg(7)), int(&arg(8)));
            let kneel = arg(9).as_bool().unwrap_or(false);
            let grid = if f == "pixel.portrait" {
                pixel::portrait(h, n, w, height, skin, uniform, gear, phase, cast, kneel)
            } else {
                let pose = (!arg(10).is_null()).then(|| motion::Pose::from_json(&arg(10)));
                pixel::sprite(h, n, w, height, skin, uniform, gear, phase, cast, kneel, pose.as_ref(), arg(11).as_bool().unwrap_or(false))
            };
            pixel::grid_json(&grid)
        }
        "pixel.rows" => {
            let size = arg(5);
            let size = if size.is_null() { (24, 24) } else { (int(&size[0]), int(&size[1])) };
            let g = arg(0);
            let g = g.as_object().cloned().unwrap_or_default();
            rows_json(&pixel::rows(&g, int(&arg(1)), int(&arg(2)), arg(3).as_i64(), num(&arg(4)), size, int(&arg(6)), arg(7).as_bool().unwrap_or(false)))
        }
        "battle.scene" => {
            let g = arg(0).as_object().cloned().unwrap_or_default();
            let views = afk_core::view::Views::bundled().map_err(str::to_string)?;
            let a = fight::Fight::of(&views, &g, None, None)?;
            let recent = a.recent(num(&g["elapsed"]));
            let f = a.frames[recent - 1].clone();
            let (w, height, now, speed) = (int(&arg(1)), int(&arg(2)), num(&arg(3)), num(&arg(4)));
            let rows = if arg(5).as_bool().unwrap_or(false) {
                bigscene::scene(&g, &a, &f, recent, w, speed, now, height)
            } else {
                battle_view::scene(&g, &a, &f, recent, w, speed, now)
            };
            rows_json(&rows)
        }
        // [battles, message, source, party, start, speed, prizes, done, next_floor, auto, deadline, now, w, h]
        "replay.render" => {
            let battles = arg(0)
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .map(|b| (b[0].as_str().unwrap_or("").to_string(), int(&b[1]), truthy(&b[2]), fight::Fight::from(b[3].clone()), b[4].as_str().map(String::from)))
                .collect();
            let party = arg(3).as_object().cloned().unwrap_or_default();
            let mut r = replay::Replay::new(battles, arg(1).as_str().unwrap_or(""), arg(2).as_str().unwrap_or(""), party, num(&arg(4)), num(&arg(5)), game::strs(&arg(6)), truthy(&arg(7)));
            r.next_floor = int(&arg(8));
            r.auto = truthy(&arg(9));
            r.deadline = num(&arg(10));
            let calc = screens::Calc::new(num(&arg(11)));
            let lines = r.render(&calc, num(&arg(11)), int(&arg(12)), int(&arg(13)));
            json!({"lines": text::lines_json(&lines), "done": r.done, "index": r.index, "start": r.start, "deadline": r.deadline})
        }
        // [g, mode, hero, row, tier, index, w, h, t, now]
        "studio.dialog" => {
            let g = arg(0).as_object().cloned().unwrap_or_default();
            let d = studio::Dialog::new(arg(1).as_str().unwrap_or(""), int(&arg(2)), int(&arg(3)), int(&arg(4)), int(&arg(5)));
            let calc = screens::Calc::new(num(&arg(9)));
            text::lines_json(&d.render(&calc, &g, int(&arg(6)), int(&arg(7)), num(&arg(8))))
        }
        // [g, mode, hero, row, tier, index, keys, now] → {msg, g, index}
        "studio.dialog_keys" => {
            let mut g = arg(0).as_object().cloned().unwrap_or_default();
            let mut d = studio::Dialog::new(arg(1).as_str().unwrap_or(""), int(&arg(2)), int(&arg(3)), int(&arg(4)), int(&arg(5)));
            let now = num(&arg(7));
            let calc = screens::Calc::new(now);
            struct At(f64);
            impl afk_core::host::Clock for At {
                fn now(&self) -> f64 {
                    self.0
                }
            }
            let mut host = afk_core::host::Host::seeded(1);
            let clock = At(now);
            let mut act = |g: &mut serde_json::Map<String, Value>, name: &str, args: &[Value]| host.action(&clock, g, name, args).map(|o| o.message);
            let mut msg = Value::Null;
            for k in game::strs(&arg(6)) {
                if let Some(m) = d.handle(&k, &mut g, &calc, &mut act)? {
                    msg = json!(m);
                    break;
                }
            }
            json!({"msg": msg, "g": g, "index": d.index})
        }
        // [g, keys, now, w, h, still] → lines after each key
        "studio.practice" => {
            let g = arg(0).as_object().cloned().unwrap_or_default();
            let now = num(&arg(2));
            let calc = screens::Calc::new(now);
            let mut p = studio::Practice::new(&g);
            let mut out = vec![];
            for (n, k) in game::strs(&arg(1)).iter().enumerate() {
                let t = now + n as f64 * 0.7;
                let closed = p.handle(k, t, truthy(&arg(5)));
                out.push(json!({"closed": closed, "lines": text::lines_json(&p.render(&calc, int(&arg(3)), int(&arg(4)), t + 0.35))}));
            }
            json!(out)
        }
        // [lines, page, name, tint, end, rare, pet, detail, w, h, now, still, mono, transform_g, hero]
        "studio.reveal" => {
            let mut lines: Vec<text::Line> = arg(0).as_array().cloned().unwrap_or_default().iter().map(text::Line::from_json).collect();
            for (l, c) in lines.iter_mut().zip(arg(15).as_array().cloned().unwrap_or_default()) {
                if !c.is_null() {
                    l.choice = Some((c[0].as_i64(), int(&c[1])));
                }
            }
            let r = if let Some(view) = arg(13).as_object() {
                let mut r = studio::Reveal::transformation(view, int(&arg(14)), 0.);
                r.end = num(&arg(4));
                r
            } else {
                studio::Reveal::new(arg(1).as_str().unwrap_or(""), arg(2).as_str().unwrap_or(""), int(&arg(3)), num(&arg(4)), truthy(&arg(5)), int(&arg(6)), arg(7).as_str().unwrap_or(""))
            };
            r.draw(&mut lines, int(&arg(8)), int(&arg(9)), num(&arg(10)), truthy(&arg(11)), num(&arg(12)));
            text::lines_json(&lines)
        }
        "studio.welcome" => {
            let g = arg(0).as_object().cloned().unwrap_or_default();
            let before = arg(1).as_object().cloned().unwrap_or_default();
            text::lines_json(&studio::welcome(&g, &before))
        }
        "studio.snapshot" => studio::snapshot(&arg(0).as_object().cloned().unwrap_or_default()),
        // [g, page, before_pets, skins, now] or [items, now]
        "studio.acquired" => {
            let g = arg(0).as_object().cloned().unwrap_or_default();
            let before: Vec<i64> = arg(2).as_array().map(|a| a.iter().map(int).collect()).unwrap_or_default();
            let calc = screens::Calc::new(num(&arg(4)));
            match studio::acquired(&calc, &g, arg(1).as_str().unwrap_or(""), &before, int(&arg(3)) as usize, num(&arg(4))) {
                Some(r) => json!([r.page, r.name, r.tint, r.end, r.rare, r.pet, r.detail]),
                None => Value::Null,
            }
        }
        "studio.loot_card" => {
            let calc = screens::Calc::new(0.);
            let r = studio::loot_card(&calc, arg(0).as_array().map(Vec::as_slice).unwrap_or(&[]), num(&arg(1)));
            json!([r.page, r.name, r.tint, r.end, r.rare, r.pet, r.detail])
        }
        "ui.buttons" => {
            let lines: Vec<text::Line> = arg(0).as_array().cloned().unwrap_or_default().iter().map(text::Line::from_json).collect();
            json!(uikit::buttons(&lines))
        }
        // [lines, choices, x, y, j, m, g, now]
        "ui.pick" => {
            let mut lines: Vec<text::Line> = arg(0).as_array().cloned().unwrap_or_default().iter().map(text::Line::from_json).collect();
            for (l, c) in lines.iter_mut().zip(arg(1).as_array().cloned().unwrap_or_default()) {
                if !c.is_null() {
                    l.choice = Some((c[0].as_i64(), int(&c[1])));
                }
            }
            let g = arg(6).as_object().cloned().unwrap_or_default();
            let calc = screens::Calc::new(num(&arg(7)));
            let x = panels::Ctx { calc: &calc, g: &g, mono: 0., filters: [-1; 4] };
            json!(uikit::pick(Some(&x), &lines, int(&arg(2)), int(&arg(3)), int(&arg(4)), arg(5).as_str().unwrap_or("")))
        }
        "ui.highlight" => uikit::highlight(&text::Line::from_json(&arg(0)), int(&arg(1)), int(&arg(2))).json(),
        // [lines, ascii, theme, w, mono]
        "ui.style" => {
            let lines: Vec<text::Line> = arg(0).as_array().cloned().unwrap_or_default().iter().map(text::Line::from_json).collect();
            colors::set_still(true);
            let out = uikit::style(&lines, truthy(&arg(1)), arg(2).as_str().unwrap_or("color"), int(&arg(3)), num(&arg(4)));
            colors::set_still(false);
            json!(out)
        }
        // [prizes, t, coins, w, h, daily, title, again, show_all, game, mono]
        "wheel.render" => {
            let daily = truthy(&arg(5));
            let game_ = arg(9).as_object().cloned();
            let o = wheel::Opts {
                segments: if daily { Some(game::consts("daily", "SEGMENTS")) } else { None },
                rank: if daily { Some(game::strs(game::consts("daily", "RANK"))) } else { None },
                title: arg(6).as_str().map(String::from),
                again: arg(7).as_str().map(String::from),
                show_all: truthy(&arg(8)),
                game: game_.as_ref(),
                mono: num(&arg(10)),
            };
            text::lines_json(&wheel::render_with(&game::strs(&arg(0)), num(&arg(1)), int(&arg(2)), int(&arg(3)), int(&arg(4)), &o))
        }
        "ui.combat" | "ui.dashboard" => {
            let g = arg(0).as_object().cloned().unwrap_or_default();
            let calc = screens::Calc::new(num(&arg(6)));
            let lines = if f == "ui.combat" {
                screens::combat(&calc, &g, int(&arg(1)), int(&arg(2)), num(&arg(3)), arg(4).as_bool().unwrap_or(false), num(&arg(5)))
            } else {
                screens::dashboard(&calc, &g, int(&arg(1)), int(&arg(2)))
            };
            text::lines_json(&lines)
        }
        "showcase.hero" => {
            let gear = arg(6);
            let part = |k: &str| gear.get(k).and_then(Value::as_i64);
            let gear = showcase::Gear { weapon: part("weapon"), armor: part("armor"), helm: part("helm"), off: part("off") };
            rows_json(&showcase::hero(int(&arg(0)), arg(1).as_i64(), num(&arg(2)), int(&arg(3)), arg(4).as_bool().unwrap_or(false), int(&arg(5)), gear, int(&arg(7))))
        }
        "showcase.pet" => rows_json(&showcase::pet(int(&arg(0)), arg(1).as_bool().unwrap_or(false), num(&arg(2)), arg(3).as_bool().unwrap_or(true))),
        "foes.big" => rows_json(&foes::big(arg(0).as_str().unwrap_or(""), num(&arg(1)), int(&arg(2)))),
        "field_art.bear" => pixel::grid_json(&field_art::bear(int(&arg(0)), arg(1).as_bool().unwrap_or(false), arg(2).as_bool().unwrap_or(false))),
        "field_art.valley" => rows_json(&field_art::valley(int(&arg(0)))),
        // [g, m, j, hero, w, h, page, guide, now, mono]
        "progress.page" | "progress.expedition" => {
            let g = arg(0).as_object().cloned().unwrap_or_default();
            let calc = screens::Calc::new(num(&arg(8)));
            let x = panels::Ctx { calc: &calc, g: &g, mono: num(&arg(9)), filters: [-1; 4] };
            let m = arg(1).as_str().unwrap_or("").to_string();
            let (j, hero, w, h) = (int(&arg(2)), int(&arg(3)), int(&arg(4)), int(&arg(5)));
            let lines = if f == "progress.page" {
                progress::page(&x, &m, j, hero, w, h, int(&arg(6)), truthy(&arg(7)))
            } else {
                progress::expedition(&x, hero, j, w, h)
            };
            text::lines_json(&lines)
        }
        // [g, m, j, results, w, h, detail, scroll, now, mono, filters]
        "ui.panel" | "panels.stat_sheet" | "panels.forge_view" | "catalog.panel" | "catalog.grid" | "ui.menu" => {
            let g = arg(0).as_object().cloned().unwrap_or_default();
            let calc = screens::Calc::new(num(&arg(8)));
            let mut filters = [-1i64; 4];
            if let Some(v) = arg(10).as_array() {
                for (k, x) in v.iter().enumerate().take(4) {
                    filters[k] = int(x);
                }
            }
            let x = panels::Ctx { calc: &calc, g: &g, mono: num(&arg(9)), filters };
            let m = arg(1).as_str().unwrap_or("").to_string();
            let results = arg(3).as_array().cloned().unwrap_or_default();
            let (j, w, h) = (int(&arg(2)), int(&arg(4)), int(&arg(5)));
            let lines = match f {
                "ui.panel" => panels::panel(&x, &m, j, &results, w, h, truthy(&arg(6)), int(&arg(7))),
                "panels.stat_sheet" => panels::stat_sheet(&x, j, w, h, int(&arg(7))),
                "panels.forge_view" => panels::forge_view(&x, &arg(3), j, w, h),
                "catalog.panel" => panels::filter_panel(&x, j, h),
                "catalog.grid" => panels::grid(&g, j, int(&arg(7)), h),
                _ => {
                    let (rows, foot) = panels::menu(&x, &m, j, &results, h);
                    return Ok(json!([rows, foot]));
                }
            };
            text::lines_json(&lines)
        }
        _ => return Err(format!("unknown {f}")),
    })
}
