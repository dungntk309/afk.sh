//! afk_sh/progress.py's screens: the activity menu (M), every activity page
//! (panel, guide), the expedition, breakthrough and skill pages, with
//! showcase.wardrobe/pets and wheel.preview. The rows come from afk-core
//! (progress.rows); this module lays them out like the Python panel.
use super::colors::{BAD, DIM, GOOD, HERO as HERO_TINT, KEY, TITLE};
use super::game::{appearance, boss_name, boss_trait, consts, hero as hero_name, ljust, rjust, s, strs};
use super::panels::Ctx;
use super::text::{colored, commas, duration, head, section, short, wrap, wrap_indent, Line};
use super::{int, num, pyround, truthy, Row, Tint};
use serde_json::{json, Map, Value};

type G = Map<String, Value>;
pub type Data = (String, Vec<String>, Vec<String>);

fn c(module: &str, name: &str) -> &'static Value {
    consts(module, name)
}
fn py(v: &Value) -> String {
    afk_core::pyjson::py_str(v)
}
fn has(list: &Value, x: i64) -> bool {
    list.as_array().is_some_and(|a| a.iter().any(|v| v.as_i64() == Some(x)))
}
fn ints(v: &Value) -> Vec<i64> {
    v.as_array().map(|a| a.iter().map(int).collect()).unwrap_or_default()
}

thread_local! {
    /// progress.RESET_ARMED: when the delete was armed (monotonic seconds)
    pub static RESET_ARMED: std::cell::Cell<f64> = const { std::cell::Cell::new(f64::NEG_INFINITY) };
}

pub const BATTLES: [&str; 7] = ["vault", "world", "mirror", "rush", "tower", "ruins", "daily"];

/// progress.label
pub fn label(k: &str) -> String {
    let pages = strs(c("progress", "PAGES"));
    pages.iter().position(|p| p == k).map_or(String::new(), |i| s(&c("progress", "MODES")[i]))
}
pub fn hint(k: &str) -> Option<String> {
    c("progress", "HINTS").get(k).map(s)
}
fn fresh(g: &G, k: &str) -> bool {
    g.get("fresh").and_then(Value::as_array).is_some_and(|f| f.iter().any(|x| x.as_str() == Some(k)))
}
fn tip(k: &str) -> Option<String> {
    c("onboard", "TIPS").get(k).map(s)
}

/// progress.menu_of
pub fn menu_of(x: &Ctx) -> Vec<String> {
    strs(&x.call("menu_of", &[]))
}
/// progress.groups_of
pub fn groups_of(x: &Ctx) -> Vec<(String, Vec<String>)> {
    let shown = menu_of(x);
    c("progress", "GROUPS")
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|grp| (s(&grp[0]), strs(&grp[1]).into_iter().filter(|k| shown.contains(k)).collect::<Vec<_>>()))
        .filter(|(_, keys)| !keys.is_empty())
        .collect()
}
/// onboard.next_open
fn next_open(g: &G) -> Option<(String, i64)> {
    let record = int(&g["record"]);
    let at = c("onboard", "OPEN_AT");
    strs(c("progress", "MENU")).into_iter().filter_map(|p| at.get(&p).map(|n| (int(n), p))).filter(|(n, _)| record < *n).min().map(|(n, p)| (p, n))
}

/// progress.rows(g, m, h) with events.CURSOR["j"] = j
pub fn rows(x: &Ctx, m: &str, h: i64, j: i64) -> Data {
    if m == "m" {
        let opts = menu_of(x).iter().map(|k| s(&x.call("badge", &[json!(k)])) + &label(k)).collect();
        return ("AFK.sh · Hoạt động".into(), opts, vec!["● có việc cần làm".into()]);
    }
    if m == "reset" {
        let armed = x.mono - RESET_ARMED.with(std::cell::Cell::get) < 10.;
        return (
            "Chơi lại từ đầu".into(),
            vec!["Hủy, quay lại".into(), if armed { "⚠ Bấm Enter lần nữa để XÓA" } else { "Xóa nhân vật và chơi lại" }.into()],
            vec![
                "Xóa toàn bộ tướng, cấp, đồ, rương, Huy hiệu, Tinh chất, Rune, vàng, bụi và tiến độ ải.".into(),
                "Bắt đầu lại với Bram và Iris ở ải 1, có hướng dẫn từng bước.".into(),
                "Trước khi xóa, game lưu 1 bản sao party-before-reset-….json trong thư mục save.".into(),
                "Muốn xóa cả bản sao: thoát game rồi chạy  afk reset --yes --purge".into(),
            ],
        );
    }
    let r = x.call("rows", &[json!(m), json!(h), json!(j)]);
    let mut data = (s(&r[0]), strs(&r[1]), strs(&r[2]));
    if m == "wardrobe" && (j > 0 || x.g.get("_classic").is_some_and(truthy)) {
        // the narrow page shows the chosen look (core draws the default one)
        let looks: Vec<Value> = c("events", "SKINS").as_array().cloned().unwrap_or_default().into_iter().filter(|sk| s(&sk["hero"]) == hero_name(h)).collect();
        let classic = x.g.get("_classic").is_some_and(truthy);
        let art: Vec<String> = if !classic && h < super::game::form_heroes() {
            let skin = if j as usize <= looks.len() { looks[j as usize - 1]["id"].as_i64() } else { None };
            super::chibi::portrait(h, skin, 0., 8, &Value::Null, false).into_iter().map(|r| r.0).collect()
        } else if j == 0 || j as usize > looks.len() {
            strs(&c("battle_view", "HEROES")[h as usize])
        } else {
            strs(&looks[j as usize - 1]["sprite"])
        };
        for (k, line) in art.iter().enumerate() {
            if k < data.2.len() {
                data.2[k] = format!("      {line}");
            }
        }
    }
    data
}

/// progress.route_bar
fn route_bar(route: i64, seconds: f64) -> String {
    let r = &c("progress", "ROUTES")[route as usize];
    let total = num(&r[1]) * 60.;
    let done = 0.max(24.min((24. * (total - seconds) / total) as i64));
    format!("Trại  {}◆{}  {}", "━".repeat(done as usize), "┄".repeat((24 - done) as usize), s(&r[0]))
}

/// progress.missing: album gaps as (slot, rarity)
pub fn missing(g: &G) -> Vec<(i64, i64)> {
    let slots = c("engine", "SLOT").as_array().map_or(0, Vec::len) as i64;
    let rarities = c("engine", "RARITY").as_array().map_or(0, Vec::len) as i64;
    let mut out = vec![];
    for r in 0..rarities {
        for sl in 0..slots {
            if !has(&g["album"], sl * 10 + r) {
                out.push((sl, r));
            }
        }
    }
    out
}

/// progress.destination: (page, j, hero) a collection row leads to
pub fn destination(g: &G, m: &str, j: i64, hero: i64) -> Option<(String, i64, i64)> {
    if m == "book" {
        if !has(&g["owned"], j) {
            return Some((if has(c("events", "RARE"), j) { "wheel" } else { "quest" }.into(), 0, hero));
        }
        return (0..3).find(|k| !has(&g["book"], 3 * j + k)).map(|_| ("i".to_string(), 0, j));
    }
    if j == 0 {
        return if missing(g).is_empty() { None } else { Some(("i".into(), 0, hero)) };
    }
    if j == 1 {
        let n = c("engine", "MONSTER").as_array().map_or(0, Vec::len);
        let idx = (0..n).find(|i| g["codex"].get(i.to_string()).map_or(0, int) < 500).unwrap_or(0);
        return Some(("codex".into(), idx as i64, hero));
    }
    Some((["stage", "pets", "wardrobe"][(j - 2) as usize].into(), 0, hero))
}

fn stat_name(k: &str) -> String {
    s(&c("progress", "STAT")[k])
}

/// progress.collection_info
fn collection_info(x: &Ctx, m: &str, j: i64, hero: i64) -> (Vec<String>, String) {
    let g = x.g;
    let target = destination(g, m, j, hero);
    let action = match &target {
        Some((p, _, _)) => format!("Enter {}", if p == "i" { "Kho".to_string() } else { label(p) }),
        None => "Đã đủ".into(),
    };
    let book = g["book"].as_array().map_or(0, Vec::len) as i64;
    let mut desc: Vec<String>;
    if m == "book" {
        let need = 3 - book % 3;
        let gap = (0..3).find(|k| !has(&g["book"], j * 3 + k));
        desc = vec![
            match gap {
                None => format!("Đủ bộ {}", hero_name(j)),
                Some(k) => format!("Thiếu {} · {}", s(&c("engine", "NAMES")[k as usize][j as usize]), s(&c("engine", "SLOT")[k as usize])),
            },
            "◆ đã có   ·   Không cần mặc, phân giải vẫn giữ thưởng.".into(),
        ];
        let heroes = c("engine", "HERO").as_array().map_or(0, Vec::len) as i64;
        if book < heroes * 3 {
            desc[0] += &format!(" · Còn {need} món +2% vàng");
        }
        if !has(&g["owned"], j) {
            let line = if has(c("events", "RARE"), j) {
                "Tướng hiếm từ Vòng quay".to_string()
            } else {
                let q = c("events", "QUESTS").as_array().cloned().unwrap_or_default();
                format!("Mở qua Thành tựu · {}", q.iter().find(|q| s(&q[0]) == hero_name(j)).map_or(String::new(), |q| s(&q[3])))
            };
            desc.insert(1, line);
        } else if gap.is_some() {
            desc.push("Rơi từ rương khi đi ải · Enter mở Kho.".into());
        }
    } else {
        let progress = x.call("album_progress", &[]);
        let (have, total) = (int(&progress[j as usize][0]), int(&progress[j as usize][1]));
        let album = &c("talents", "ALBUMS")[j as usize];
        let stat = s(&album[1]);
        let tiers = ints(&album[2]);
        let goals = [(total + 3).div_euclid(4), (total + 1).div_euclid(2), total];
        desc = vec![goals
            .iter()
            .zip(&tiers)
            .find(|(goal, _)| **goal > have)
            .map_or("Đã đủ · Mốc tối đa".to_string(), |(goal, value)| format!("Còn {} để đạt {goal}/{total} → +{value}% {}", goal - have, stat_name(&stat)))];
        if j == 0 {
            if let Some(&(sl, r)) = missing(g).first() {
                desc.push(format!(
                    "Thiếu {} {} · {}",
                    s(&c("engine", "SLOT")[sl as usize]),
                    s(&c("engine", "RARITY")[r as usize]),
                    if r == 5 {
                        "Ghép hoặc thăng phẩm"
                    } else if r >= 3 {
                        "Rương Cổ, Thiên và boss"
                    } else {
                        "Mở rương trong Kho"
                    }
                ));
            }
            desc.insert(1, "G chọn ô và phẩm trong bảng sưu tập".into());
            desc.push("Mỗi ô × phẩm tính một lần, gồm cả thăng phẩm.".into());
        } else {
            desc.push(
                ["", "Hạ 500 con mỗi loài. Mốc 100 tăng EXP.", "Tính theo kỷ lục ải chiến dịch.", "Thu thập từng loài thú.", "Sở hữu trang phục khác nhau."][j as usize].into(),
            );
        }
        desc.push(format!("Tự cộng toàn đội · 25/50/100% → {}", tiers.iter().map(|t| format!("+{t}%")).collect::<Vec<_>>().join(" / ")));
    }
    if m == "album" {
        desc.insert(0, "Album tự tăng chỉ số cả đội. Mỗi nhóm chỉ tính mốc cao nhất.".into());
        desc.push(format!("→ Đồ đặc trưng đang cộng {}% vàng chiến dịch.", 2 * (book / 3)));
    } else {
        desc.insert(0, "Mỗi 3 món khác nhau tăng 2% vàng chiến dịch. Không cần cùng tướng.".into());
    }
    (desc, format!(" ←→ đổi tab  {action}  Esc"))
}

fn star_desc(x: &Ctx, j: i64) -> Vec<String> {
    let owned = x.owned();
    if (j as usize) < owned.len() {
        return strs(&x.call("star_details", &[json!(owned[j as usize])]));
    }
    vec![
        format!("Đổi {} bụi lấy 1 mảnh vạn năng · tối đa {} lần mỗi ngày.", py(c("events", "OMNI_DUST")), py(c("events", "OMNI_DAILY"))),
        format!("Đang có {} bụi · {} mảnh vạn năng.", py(&x.g["dust"]), py(&x.g["omni"])),
        "Mảnh vạn năng chỉ dùng cho đột phá. Tăng sao cần mảnh riêng.".into(),
    ]
}

/// progress.guide: the ? page of an activity
pub fn guide(x: &Ctx, m: &str, h: i64, j: i64, width: i64, height: i64, data: &Data) -> Vec<Line> {
    let g = x.g;
    let (title, _, desc) = data;
    let mut desc = desc.clone();
    if m == "stars" {
        desc = star_desc(x, j);
    }
    if m == "daily" {
        let mut d = vec![desc[0].clone()];
        d.extend(strs(&x.call("daily_details", &[json!(j)])));
        desc = d;
    }
    if m == "album" || m == "book" {
        desc = collection_info(x, m, j, h).0;
    }
    let mut lead = hint(m).unwrap_or("Mỗi 3 món đặc trưng tăng 2% vàng".into());
    if m == "ruins" && g["dungeon"].get("node").is_some() {
        lead = "Giữ HP qua các phòng. Đổi đồng ở thương nhân hoặc để dành hồi sinh.".into();
    }
    let mut lines = vec![lead];
    lines.extend(desc);
    let body: Vec<String> = lines.iter().flat_map(|l| wrap(l, width - 3)).collect();
    let mut out = vec![short(&format!(" ? {title}"), width - 1)];
    out.extend(head(&body, height - 2).into_iter().map(|v| format!(" {v}")));
    out.push(" Esc đóng · D đọc tiếp ở trang chính".into());
    out.into_iter().map(Line::plain).collect()
}

fn boosted(team: &[Value], buffs: &[i64]) -> Vec<(f64, f64, f64, bool)> {
    let mut t: Vec<(f64, f64, f64, bool)> = team.iter().map(|u| (num(&u[1]), num(&u[2]), num(&u[3]), num(&u[1]) == 0. && num(&u[2]) == 0.)).collect();
    for (n, &b) in buffs.iter().enumerate() {
        if b == 1 {
            t.iter_mut().for_each(|u| u.1 = pyround(u.1 * 1.35) as f64);
        } else if b == 2 {
            t.iter_mut().for_each(|u| u.2 *= 1.2);
        } else {
            let mut seen: Vec<i64> = buffs[..n].to_vec();
            seen.sort_unstable();
            seen.dedup();
            let scale = if b == 0 {
                1.3
            } else if n == 1 {
                1.35
            } else {
                1. + 0.14 * seen.len() as f64
            };
            t.iter_mut().for_each(|u| u.0 = pyround(u.0 * scale) as f64);
        }
    }
    t
}

fn tower_rule(floor: i64) -> (String, String) {
    if floor <= 10 {
        return ("Đồi Sương".into(), "Trụ qua đòn mạnh ở tầng 5, dồn sát thương ở tầng 10.".into());
    }
    let rules = c("endgame", "RULES");
    let n = rules.as_array().map_or(1, Vec::len) as i64;
    let chapter = ((floor - 1).div_euclid(10) - 1).rem_euclid(n);
    let r = &rules[chapter as usize];
    let mut title = s(&r[0]);
    let mut details = s(&r[2]);
    if floor % 10 == 0 {
        title = ["Nữ vương sương", "Người gác thép", "Kẻ giữ giờ", "Chúa lò than"][chapter as usize].into();
        if s(&r[1]) == "thép" {
            details += " · Thắng khi mọi tướng sống sót";
        }
    }
    (title, details)
}

/// progress.panel: one activity page
#[allow(clippy::too_many_arguments)]
pub fn panel(x: &Ctx, m: &str, j: i64, h: i64, height: i64, width: i64, page: i64, data: &Data) -> Vec<Line> {
    let g = x.g;
    let (mut title, opts, desc) = data.clone();
    let mut desc = desc;
    let mut page = page;
    if m == "stars" {
        desc = star_desc(x, j);
    }
    if m == "daily" {
        let mut d = vec![desc[0].clone()];
        d.extend(strs(&x.call("daily_details", &[json!(j)])));
        desc = d;
    }
    if m == "m" {
        return menu_page(x, j, height, width, &opts);
    }
    if m == "ascend" && width >= 90 && height >= 20 {
        return ascend_page(x, j, width, height);
    }
    if m == "skill" && width >= 90 && height >= 22 {
        return skill_page(x, h, j, width, height, page, &opts, &title);
    }
    if (m == "wardrobe" || m == "pets") && width >= 72 && height >= 19 {
        return if m == "wardrobe" { wardrobe(x, h, j, width, height) } else { pets(x, j, width, height) };
    }
    if m == "wheel" && height >= 15 {
        if page == 0 {
            return wheel_preview(x, j, width, height, &opts);
        }
        page -= 1;
    }
    let mut footer = " ↑↓ chọn  Enter dùng  M menu  Esc".to_string();
    let claimed = |k: &str| truthy(&x.call("claimed", &[json!(k)]));
    let record = int(&g["record"]);
    if m == "book" || m == "album" {
        let (d, f) = collection_info(x, m, j, h);
        desc = d;
        footer = f;
        if m == "album" && j == 0 {
            footer = " ←→ tab  G lưới  Enter nguồn  Esc".into();
            if width < 55 {
                desc = head(&desc, 3);
            }
        }
    } else if m == "report" || m == "codex" || (m == "badges" && x.call("badges", &[]).as_array().is_none_or(Vec::is_empty)) {
        footer = " ↑↓ xem  M menu  Esc".into();
        if m == "codex" {
            let stage = j * 10 + 1;
            desc = vec![
                format!(
                    "{} · Ải {stage}–{} · Yếu hệ {}",
                    s(&c("engine", "ZONE")[j as usize]),
                    stage + 9,
                    s(&c("arena", "ELEMENTS")[int(&c("arena", "WEAK")[j as usize]) as usize])
                ),
                "100 mạng +1% EXP · 500 tính Album".into(),
                if record >= stage - 1 { s(&c("progress", "STORIES")[j as usize]) } else { "Đến vùng để mở nhật ký".into() },
            ];
            for n in stage..(stage + 10).min(record + 1) {
                desc.push(format!("Ải {n} · {} · {}", boss_name(n), boss_trait(n)));
            }
        }
    } else if m == "loss" && (!g.get("loss").is_some_and(truthy) || j != opts.len() as i64 - 1) {
        footer = " ↑↓ xem  M menu  Esc".into();
    } else if BATTLES.contains(&m) {
        if claimed(m) {
            footer = " I kho  Esc quay lại".into();
        } else if m == "ruins" {
            let d = &g["dungeon"];
            if truthy(d) && d.get("node").is_some() {
                let n = int(&d["node"]);
                title = format!("Thám hiểm {}/6 · {}", n + 1, s(&c("journey", "NODES")[n as usize]));
                footer = " ↑↓ chọn  Enter tiếp  Esc để sau".into();
            } else if truthy(d) {
                let first = if desc.is_empty() { String::new() } else { desc.remove(0) };
                title = format!("{}{first}", if d.get("hard").is_some_and(truthy) { "Khó · " } else { "Di tích · " });
                let buffs = ints(&d["buffs"]);
                let before = x.call("activity_team", &[json!(1)]).as_array().cloned().unwrap_or_default();
                let mut all = buffs.clone();
                all.push(j);
                let after = boosted(&before, &all);
                let speed: f64 = after.iter().filter(|u| !u.3).map(|u| u.2).sum();
                desc.insert(
                    0,
                    format!("Chọn → ATK {} · HP {} · {speed:.1} đòn/s", after.iter().map(|u| u.0 as i64).sum::<i64>(), after.iter().map(|u| u.1 as i64).sum::<i64>()),
                );
                let room = buffs.len() as i64 + 1;
                let hard = d.get("hard").is_some_and(truthy);
                if room == 5 || (room == 4 && hard) || (room == 2 && j == 3) {
                    let stage = int(&d["stage"]) + room;
                    title = format!("{}Phòng {room}/5 · {}", if hard { "Khó · " } else { "Di tích · " }, boss_name(stage));
                    desc.insert(1, format!("Boss ải {stage} · {}", boss_trait(stage)));
                }
                footer = " ↑↓ buff  Enter chọn và đánh  Esc".into();
            } else {
                if j == 2 {
                    desc = vec![
                        "Giữ đội và HP qua 6 điểm · 1 rương Thiên".into(),
                        "Cổng → Rẽ nhánh → Thương nhân → Di vật → Suối cổ → Boss".into(),
                        s(&x.call("party_info", &[json!(1)])),
                    ];
                } else {
                    desc.insert(0, if j != 0 { "Khó · Boss ở phòng 4 và 5" } else { "Thường · Boss cuối ở phòng 5" }.into());
                }
                footer = " ↑↓ độ khó  Enter bắt đầu  Esc".into();
            }
        } else if m == "daily" && j != int(&x.call("daily_done", &[])) {
            footer = " ↑↓ chọn tầng mở  Esc".into();
        } else {
            footer = " ↑↓ chọn  Enter đánh  H đội  Esc".into();
            if m == "vault" && (j == 1 || j == 2) {
                let st = record.max(1) + if j == 1 { 4 } else { 9 };
                desc.insert(0, format!("{} · {}", boss_name(st), boss_trait(st)));
            }
            let tower = int(&g["tower"]);
            if m == "tower" && j == 3 {
                title = format!("Tập · Tầng {tower} · {}", boss_name(tower));
                desc = vec![
                    s(&c("endgame", "MODS")[(tower * 31 + int(&g["seed"])).rem_euclid(3) as usize]),
                    boss_trait(tower),
                    "Không thưởng · Không đổi tầng".into(),
                ];
            }
            if m == "tower" {
                let floor = if j == 3 { tower } else { tower + 1 };
                let (theme, rule) = tower_rule(floor);
                desc.insert(1.min(desc.len()), format!("{theme} · {rule}"));
                if floor % 10 == 5 {
                    desc.insert(0, "Địa chấn · Sau 6s, một đòn ×2 lên tuyến trước.".into());
                } else if floor % 10 == 0 {
                    desc.insert(0, "Bão lửa · Sau 10s, boss tăng 40% sát thương.".into());
                }
            }
        }
    } else if m == "orders" {
        footer = " ←→ tướng  ↑↓ dòng  Enter đổi  Esc".into();
    } else if m == "skill" {
        let ids = x.call("skill_info", &[json!(h)])["ids"].as_array().map_or(0, Vec::len) as i64;
        footer = if j < ids {
            if width >= 44 { " Enter học  L lắp  1–4  P xem  T tập  Esc" } else { " Enter học  L lắp  P xem  T tập  Esc" }
        } else {
            " Enter dùng  ←→ đổi  Esc"
        }
        .into();
    } else if m == "pets" {
        footer = format!(" {}  P xem  Esc", pet_action(g, j));
    } else if m == "wardrobe" {
        footer = " Enter mặc X dáng [ ] mốc G ghim Esc".into();
    } else if m == "confirm" {
        footer = " Enter xác nhận lựa chọn  Esc hủy".into();
    }
    if m == "stars" {
        let heroes = x.owned();
        if j as usize >= heroes.len() {
            footer = " ↑↓ Chọn   Enter Đổi bụi   Esc".into();
        } else {
            let who = heroes[j as usize];
            let action = if truthy(&x.call("can_star", &[json!(who)])) {
                "Enter Tăng sao".to_string()
            } else if int(&g["stars"][who as usize]) >= int(c("events", "MAX_STARS")) {
                "Đã tối đa".into()
            } else {
                format!("Thiếu {} mảnh riêng", int(c("events", "SHARDS")) - int(&g["shards"][who as usize]))
            };
            footer = format!(" ↑↓ Tướng   {action}   Esc");
        }
    }
    if m == "wheel" {
        footer = if width >= 45 { " ↑↓ Chọn   Enter Quay   L Nhật ký   Esc" } else { " ↑↓ Chọn   Enter Quay   L Log   Esc" }.into();
        if width < 54 {
            // events.rows(wide=False): the odds one per line
            let wide = odds(true).len();
            let mut d = desc[..2.min(desc.len())].to_vec();
            d.extend(odds(false));
            d.extend(desc.iter().skip(2 + wide).cloned());
            desc = d;
        }
    }
    if m == "trip" {
        if width >= 64 && height >= 16 {
            return expedition(x, h, j, width, height);
        }
        if !truthy(&g["mission"]) {
            desc.insert(0, route_bar(j, num(&c("progress", "ROUTES")[j as usize][1]) * 60.));
            desc.push(format!("Thưởng thêm mảnh {} khi trở về.", hero_name(h)));
            footer = if width >= 45 { " ←→ Tướng  ↑↓ Lộ trình  Enter Khởi hành  Esc" } else { " ←→ Tướng  ↑↓ Tuyến  Enter Đi  Esc" }.into();
        } else {
            footer = " Enter nhận thưởng  Esc".into();
        }
    }
    if (m == "tower" || m == "dungeon") && (m == "dungeon" || j < 3) {
        footer = " Enter đánh  [A] Tự đánh  Esc về".into();
        if m == "dungeon" && width >= 46 {
            footer += "  ←→ đổi hầm";
        }
    }
    if m == "ascend" || m == "stars" {
        title = format!("{}   {title}", s(&x.call("omni_label", &[])));
        if m == "stars" {
            desc.insert(0, "Chỉ tự bù khi đột phá hoặc trùng sinh. Tăng sao cần mảnh riêng.".into());
        }
    }
    let room = width - 3;
    let mut flowing: Vec<String> = vec![];
    for row in &desc {
        let text = row.trim();
        if !text.is_empty() {
            let prefix = if text.starts_with('•') || text.starts_with('✦') || text.starts_with('★') { "" } else { "• " };
            flowing.extend(wrap_indent(&format!("{prefix}{text}"), room, "  "));
        }
    }
    let reserve = (flowing.len() as i64).min(1.max(7.min(height.div_euclid(3))));
    let count = (opts.len() as i64).min(1.max(height - 3 - reserve));
    let start = 0.max(j - count.div_euclid(2)).min(opts.len() as i64 - count);
    if width >= 80 && !BATTLES.contains(&m) && m != "wheel" {
        title += &format!("   ·   LC {}   {} bụi", commas(x.calc.team_cp(g)), py(&g["dust"]));
    }
    let mut lines = vec![format!(" {title}")];
    for n in start..start + count {
        let mut text = opts[n as usize].clone();
        if m == "book" && width < 58 {
            text = format!(
                "{}  {}",
                ljust(&hero_name(n), 6),
                (0..3).map(|i| format!("{}{}", if has(&g["book"], 3 * n + i) { "◆" } else { "·" }, s(&c("engine", "SHORT")[i as usize]))).collect::<Vec<_>>().join("  ")
            );
        }
        lines.push(format!("{}{text}", if n == j { " › " } else { "   " }));
    }
    if height >= (lines.len() + flowing.len()) as i64 + 4 {
        lines.push(format!("  {}", "─".repeat((width - 5).clamp(0, 70) as usize)));
    }
    let space = 1.max(height - lines.len() as i64 - 2);
    if flowing.len() as i64 > space {
        let pages = (flowing.len() as i64 + space - 1).div_euclid(space);
        let page = page.rem_euclid(pages);
        let marker = format!("D {}/{pages}", page + 1);
        if ((footer.chars().count() + marker.chars().count() + 2) as i64) < width {
            footer += &format!("  {marker}");
        } else {
            lines[0] = short(&lines[0], width - marker.chars().count() as i64 - 3) + "  " + &marker;
        }
        flowing = flowing[((space * page) as usize).min(flowing.len())..].to_vec();
    }
    lines.extend(flowing.iter().take(space as usize).map(|r| format!(" {r}")));
    lines.push(footer);
    lines.iter().map(|l| Line::plain(short(l, width - 1))).collect()
}

fn menu_page(x: &Ctx, j: i64, height: i64, width: i64, opts: &[String]) -> Vec<Line> {
    let g = x.g;
    let shown = menu_of(x);
    let key = shown[(j as usize).min(shown.len() - 1)].clone();
    let mut hint_text = format!(" {}", hint(&key).unwrap_or_default());
    if fresh(g, &key) {
        hint_text = format!(" ✦ MỚI · {}", tip(&key).or_else(|| hint(&key)).unwrap_or_default());
    }
    if let Some((page, stage)) = next_open(g) {
        if width >= 80 {
            hint_text += &format!("   ·   Sắp mở: {} (ải {stage})", label(&page));
        }
    }
    let badge = s(&x.call("badge", &[json!(key)]));
    if badge == "✓ " {
        hint_text = " Đã nhận thưởng kỳ này".into();
    } else if badge == "× " {
        hint_text = if key == "legacy" { " Trùng sinh tướng để có hồn" } else { " Cần một tướng dự bị" }.into();
    } else if key == "ruins" && truthy(&g["dungeon"]) {
        hint_text = " Tiếp tục lượt đang chơi".into();
    }
    let groups = groups_of(x);
    let team_cp = commas(x.calc.team_cp(g));
    if height >= 14 && width >= 80 {
        let col = 26.min((width - 4).div_euclid(groups.len() as i64)) as usize;
        let tall = groups.iter().map(|g| g.1.len()).max().unwrap_or(0);
        let headline: String = groups.iter().map(|(name, _)| ljust(&format!("   {name}"), col)).collect();
        let mut lines = vec![format!("  HOẠT ĐỘNG     LC {team_cp}    {} bụi", py(&g["dust"])), format!("  {}", "─".repeat((col * groups.len()).saturating_sub(2))), headline];
        for r in 0..tall {
            let mut row = String::new();
            for (_, keys) in &groups {
                let text = match keys.get(r) {
                    Some(k) => {
                        let at = shown.iter().position(|v| v == k).unwrap_or(0);
                        format!("{}{}", if j == at as i64 { " › " } else { "   " }, opts[at])
                    }
                    None => String::new(),
                };
                row += &ljust(&text, col);
            }
            lines.push(row.trim_end().to_string());
        }
        if height < lines.len() as i64 + 2 {
            lines.remove(1);
        }
        lines.push(short(&hint_text, width - 1));
        lines.push(" ↑↓ Chọn  ←→ Nhóm  Enter Mở  ● có việc  ✦ mới  ✓ xong  × khóa  ? giúp  Esc".into());
        return lines.into_iter().map(Line::plain).collect();
    }
    let mut flat: Vec<(Option<i64>, String)> = vec![];
    for (name, keys) in &groups {
        flat.push((None, name.clone()));
        for k in keys {
            let at = shown.iter().position(|v| v == k).unwrap_or(0);
            flat.push((Some(at as i64), opts[at].clone()));
        }
    }
    let at = flat.iter().position(|(k, _)| *k == Some(j)).unwrap_or(0) as i64;
    let count = 1.max(height - 3);
    let start = 0.max(at - count.div_euclid(2)).min(0.max(flat.len() as i64 - count)) as usize;
    let mut lines = vec![format!(" Hoạt động  •  LC {team_cp}")];
    for (k, text) in flat.iter().skip(start).take(count as usize) {
        lines.push(match k {
            None => format!(" {text}"),
            Some(k) => format!("{}{text}", if *k == j { " › " } else { "   " }),
        });
    }
    lines.push(hint_text.chars().take((width - 1).max(0) as usize).collect());
    lines.push(" ↑↓ chọn  ←→ nhóm  Enter mở  Esc".into());
    lines.into_iter().map(Line::plain).collect()
}

/// events.odds
fn odds(wide: bool) -> Vec<String> {
    let labels = c("events", "LABELS");
    let parts: Vec<String> = c("events", "PRIZES")
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|p| format!("{} {}%", s(&labels[s(&p[1])]), afk_core::pyjson::fmt_g(num(&p[0]) / 100.)).replace('.', ","))
        .collect();
    if !wide {
        return parts;
    }
    parts.chunks(2).map(|p| format!("{}   {}", ljust(&p[0], 23), p.get(1).map_or("", String::as_str))).collect()
}

/// showcase.pet_action
pub fn pet_action(g: &G, j: i64) -> String {
    let n = int(&g["pets"][j as usize]);
    if n == 0 && has(c("engine", "PET_WHEEL"), j) {
        return "Chỉ ở Vòng quay".into();
    }
    if n != 0 && int(&g["pet"]) != j {
        return "Enter Chọn miễn phí".into();
    }
    if n >= 10 {
        return "Đã tối đa".into();
    }
    format!("{} {} bụi", if n != 0 { "Enter Nâng" } else { "Enter Nhận" }, (n + 1) * 4)
}

/// progress.expedition
pub fn expedition(x: &Ctx, hero: i64, j: i64, width: i64, height: i64) -> Vec<Line> {
    let g = x.g;
    let mission = &g["mission"];
    let (mut hero, mut j) = (hero, j);
    let seconds = if truthy(mission) {
        hero = int(&mission[0]);
        j = int(&mission[2]);
        num(&mission[1])
    } else {
        num(&c("progress", "ROUTES")[j as usize][1]) * 60.
    };
    let route = &c("progress", "ROUTES")[j as usize];
    let (name, minutes, tier, dust) = (s(&route[0]), num(&route[1]), int(&route[2]), int(&route[3]));
    let mut span = 80.min(width - 4);
    let tint = [117, 114, 177][j as usize];
    let title = if seconds == 0. {
        "ĐÃ VỀ TRẠI"
    } else if truthy(mission) {
        "ĐANG ĐI"
    } else {
        "CHỌN TUYẾN"
    };
    let heading = colored(&[("  VIỄN CHINH    ".into(), Tint::B(TITLE, true)), (hero_name(hero), Tint::C(HERO_TINT[hero as usize])), (format!("   ·   {title}"), Tint::C(tint))]);
    let chests = strs(c("engine", "CHEST"));
    let mut routes = vec![];
    for (i, r) in c("progress", "ROUTES").as_array().cloned().unwrap_or_default().iter().enumerate() {
        let text = format!(
            "{} {} phút    {} bụi    {}  {} mảnh",
            ljust(&s(&r[0]), 12),
            rjust(&py(&r[1]), 3),
            rjust(&py(&r[3]), 3),
            ljust(&chests[int(&r[2]) as usize], 8),
            [1, 3, 8][i]
        );
        routes.push(colored(&[
            (if j == i as i64 { " › " } else { "   " }.into(), Tint::C(KEY)),
            (text, if j == i as i64 { Tint::B(tint, true) } else { Tint::C(DIM) }),
        ]));
    }
    let percent = 0.max(100.min((100. * (1. - seconds / (minutes * 60.))) as i64));
    let bar = colored(&[(format!("  {}", route_bar(j, seconds)), Tint::C(tint)), (format!("   {}%", rjust(&percent.to_string(), 3)), Tint::C(TITLE))]);
    let (status, footer) = if truthy(mission) {
        if seconds != 0. {
            (format!("Còn {} tới {name}", duration(seconds)), " Esc về")
        } else {
            ("Có thể nhận thưởng".to_string(), " Enter nhận thưởng  Esc về")
        }
    } else {
        (
            if has(&g["team"], hero) { "Đang ra trận, hãy chọn tướng dự bị" } else { "Sẵn sàng khởi hành" }.to_string(),
            " ←→ Tướng  ↑↓ Lộ trình  Enter Khởi hành  Esc",
        )
    };
    let status = format!("  • {status}");
    let mut lines: Vec<Line>;
    if !g.get("_classic").is_some_and(truthy) {
        let moving = !g.get("_still").is_some_and(truthy) && seconds > 0.;
        let mut step = if moving { ((x.mono / 0.12) as i64).rem_euclid(8) } else { 0 };
        if (hero == 0 || hero == 1) && moving {
            step = ((x.mono * 24.) as i64).rem_euclid(64);
        }
        let size = 20.min(height - 8);
        span = 128.min(width - 1).min(size * 7);
        let scene = super::chibi::trail(hero, appearance(g, hero), j as usize, step as usize, span.max(0) as usize, size.max(0) as usize, &super::chibi::equipment(g, hero));
        lines = vec![heading];
        lines.extend(scene.into_iter().map(|(t, c)| Line::painted(t, c)));
        lines.extend(routes);
        lines.push(bar);
        lines.push(Line::plain(short(&status, width - 1)));
        lines.push(Line::plain(short(footer, width - 1)));
    } else {
        lines = vec![heading, Line::plain(""), section("LỘ TRÌNH", span, tint)];
        lines.extend(routes);
        lines.extend([Line::plain(""), bar, Line::plain(""), section("KHI TRỞ VỀ", span, tint)]);
        for t in [
            format!("  ✦ {dust} bụi   ·   1 rương {}   ·   {} mảnh {}", chests[tier as usize], [1, 3, 8][j as usize], hero_name(hero)),
            status,
            "  • Vẫn tính thời gian khi offline.".into(),
            String::new(),
            footer.into(),
        ] {
            lines.push(Line::plain(short(&t, width - 1)));
        }
    }
    lines
}

/// Python's Painted + str concatenation in ascend_page and skill_page
fn painted(l: &Line) -> Vec<Tint> {
    l.colors.clone().unwrap_or_else(|| vec![Tint::No; l.len()])
}

/// progress.ascend_page
pub fn ascend_page(x: &Ctx, j: i64, width: i64, height: i64) -> Vec<Line> {
    let g = x.g;
    let heroes = x.owned();
    let j = j.min(heroes.len() as i64 - 1).max(0);
    let h = heroes[j as usize];
    let left = 31usize;
    let mut rows = vec![];
    for (n, &hx) in heroes.iter().enumerate() {
        let info = x.call("ascend_info", &[json!(hx)]);
        let gate = 10 * (int(&g["breaks"][hx as usize]) + 1);
        let lack = !info["missing"].as_array().is_none_or(Vec::is_empty);
        let level = int(&g["level"][hx as usize]);
        let span = 10;
        let prev = gate - 10;
        let fill = 0.max(span.min(pyround((level - prev) as f64 / 10. * span as f64)));
        let mark = if !lack { "●" } else { "·" };
        let tint = if !lack {
            Tint::C(GOOD)
        } else if level >= gate {
            Tint::C(221)
        } else {
            Tint::C(DIM)
        };
        rows.push(colored(&[
            (if n as i64 == j { " › " } else { "   " }.into(), Tint::B(231, true)),
            (ljust(&hero_name(hx), 6), Tint::B(HERO_TINT[hx as usize], true)),
            (format!(" Lv{} ", rjust(&level.to_string(), 3)), Tint::No),
            ("━".repeat(fill as usize) + &"·".repeat((span - fill) as usize), tint),
            (format!(" {}{mark}", ljust(&gate.to_string(), 3)), tint),
        ]));
    }
    let ci = x.call("ascend_info", &[json!(h)]);
    let (d, need) = (int(&ci["stage"][0]), int(&ci["stage"][1]));
    let (tier, star, count) = (int(&ci["seal"][0]), int(&ci["seal"][1]), int(&ci["seal"][2]));
    let k = int(&ci["element"]);
    let level_c = int(&ci["level"]);
    let ok_c = Tint::B(GOOD, true);
    let ready = truthy(&ci["waiting"]);
    let bad_c = if ready { Tint::B(BAD, true) } else { Tint::C(DIM) };
    let need_row = |done: bool, lbl: &str, want: &str, have: &str, place: &str| {
        colored(&[
            (if done { "  ✓  " } else if ready { "  ✗  " } else { "  ·  " }.into(), if done { ok_c } else { bad_c }),
            (ljust(lbl, 14), if !done { Tint::B(231, true) } else { Tint::C(252) }),
            (rjust(want, 12), Tint::No),
            (format!("   có {}", ljust(have, 16)), if done { ok_c } else { bad_c }),
            (place.into(), Tint::C(DIM)),
        ])
    };
    let big = |m: i64| truthy(&x.call("big", &[json!(m)]));
    let rebirth = s(&ci["kind"]) == "rebirth";
    let mut headline = if rebirth {
        format!("{} · TRÙNG SINH {}", hero_name(h).to_uppercase(), int(&g["reborn"][h as usize]) + 1)
    } else {
        format!("{} · ĐỘT PHÁ Lv{level_c}{}", hero_name(h).to_uppercase(), if big(level_c) { "  · mốc lớn" } else { "" })
    };
    if level_c == 200 {
        headline += " · HÓA THẦN";
    }
    if !ready {
        headline = headline.replacen(" · ", " · MỐC TIẾP THEO  ", 1);
    }
    let mut right: Vec<Line> = vec![colored(&[(headline, Tint::B(TITLE, true))]), colored(&[("─".repeat((width - left as i64 - 6).max(0) as usize), Tint::C(DIM))])];
    if !ready {
        right.push(colored(&[(s(&ci["level_progress"]), if int(&g["breaks"][h as usize]) != 0 { ok_c } else { Tint::C(KEY) })]));
    }
    right.push(colored(&[(if ready { "CẦN" } else { "CHUẨN BỊ" }.into(), Tint::B(KEY, true))]));
    let lv = int(&g["level"][h as usize]);
    if ready {
        right.push(need_row(true, "Cấp", &format!("Lv{level_c}"), &format!("Lv{lv}"), ""));
    } else {
        right.push(colored(&[(format!("  →  Cấp hiện tại Lv{lv} · còn {} cấp", level_c - lv), Tint::C(KEY))]));
    }
    let cleared = int(&ci["cleared"]);
    let diff = |i: i64| s(&c("engine", "DIFFICULTY")[i as usize]);
    right.push(need_row(cleared >= need, "Qua ải", &format!("{need} {}", diff(d)), &format!("ải {cleared}"), ""));
    let gold_c = int(&ci["gold"]);
    right.push(need_row(int(&g["gold"]) >= gold_c, "Vàng", &commas(gold_c), &commas(int(&g["gold"])), "đánh ải, treo máy"));
    let have = g["seals"].get(format!("{tier}:{star}")).map_or(0, int);
    right.push(need_row(
        have >= count,
        &format!("Huy hiệu {} ★{star}", s(&c("ascend", "SEALS")[tier as usize])),
        &count.to_string(),
        &have.to_string(),
        &format!("ải {}–{} · Đền Huy hiệu", tier * 30 + 1, 100.min(tier * 30 + 30)),
    ));
    let mark = int(&ci["mark"]);
    if mark != 0 {
        let have = int(&g["marks"][k as usize]);
        right.push(need_row(have >= mark, &format!("Tinh chất {}", s(&c("ascend", "MARKS")[k as usize])), &mark.to_string(), &have.to_string(), "Boss ngày · Tháp · Đền Huy hiệu"));
    }
    let shards = int(&ci["shards"]);
    if shards != 0 {
        let have = int(&ci["shards_of"]);
        right.push(need_row(have >= shards, "Mảnh", &shards.to_string(), &format!("{have} khả dụng"), "Viễn chinh · Boss ngày"));
    }
    let gems_c = int(&ci["gems"]);
    if gems_c != 0 {
        let st = int(&ci["star"]);
        let gems = g["soul_gems"].get(st.to_string()).map_or(0, int);
        right.push(need_row(gems >= gems_c, &format!("Hồn Tinh ★{st}"), &gems_c.to_string(), &gems.to_string(), "Boss ải 100"));
    }
    right.push(Line::plain(""));
    right.push(colored(&[("NHẬN".into(), Tint::B(KEY, true))]));
    let gain: Vec<String> = if rebirth {
        ["+20% chỉ số gốc", "kỹ năng tối đa +5", "nhánh Thức tỉnh", "hồn cho Cây hồn"].iter().map(|v| v.to_string()).collect()
    } else {
        let mut v = vec![if big(level_c) { "+10% ATK và HP, +3 điểm kỹ năng" } else { "+5% ATK và HP, +1 điểm kỹ năng" }.to_string()];
        v.extend(unlocks_between(x, h, level_c, level_c + 10));
        v
    };
    for text in gain {
        right.push(colored(&[("  ▸ ".into(), Tint::B(GOOD, true)), (text, Tint::C(252))]));
    }
    right.push(Line::plain(""));
    if ready {
        let cap = int(&ci["hold_cap"]);
        let share = if cap != 0 { num(&g["held"][h as usize]) / cap as f64 } else { 0. };
        let n = pyround(share * 20.);
        right.push(colored(&[
            ("EXP CHỜ  ".into(), Tint::B(KEY, true)),
            ("━".repeat(n.max(0) as usize) + &"·".repeat((20 - n).max(0) as usize), Tint::C(117)),
            (format!("  {} · tối đa +1 cấp, dư vào EXP chung", super::text::pct0(share)), Tint::C(DIM)),
        ]));
    }
    let stock = x.call("stock", &[]);
    let all: Vec<String> = [0, 1, 2].iter().flat_map(|&i| strs(&stock[i])).collect();
    right.push(colored(&[("NGUYÊN LIỆU  ".into(), Tint::B(KEY, true)), (if all.is_empty() { "chưa có".into() } else { all.join(" · ") }, Tint::C(252))]));
    let mut lines = vec![Line::plain(format!(" {}    Đột phá & Trùng sinh   ·   {} vàng", s(&x.call("omni_label", &[])), commas(int(&g["gold"]))))];
    let body = (rows.len() + 1).max(right.len()) as i64;
    for y in 0..body.min(height - 2) {
        let y = y as usize;
        let empty = Line::plain("");
        let lt = rows.get(y).unwrap_or(&empty);
        let rt = right.get(y).unwrap_or(&empty);
        let pad = " ".repeat(left.saturating_sub(lt.len()));
        let cut = short(&rt.text, width - left as i64 - 5);
        let text = format!("{}{pad} │ {cut}", lt.text);
        let mut tints = painted(lt);
        tints.extend(vec![Tint::No; pad.chars().count()]);
        tints.extend([Tint::C(DIM); 3]);
        if rt.colors.is_some() {
            tints.extend(painted(rt).into_iter().take(cut.chars().count()));
        }
        tints.resize(text.chars().count().max(tints.len()), Tint::No);
        lines.push(Line::painted(text, tints));
    }
    let action = if rebirth { "Trùng sinh" } else { "Đột phá" };
    let hint = if ready { format!("Enter {action}") } else { format!("Đạt Lv{level_c} để {}", action.to_lowercase()) };
    let mut out = head(&lines, height - 1);
    out.push(Line::plain(format!(" ↑↓ Tướng   {hint}   Esc")));
    out
}

fn skill_of(h: i64, sid: &str) -> Value {
    let kit = super::game::kit_of(h);
    let n: usize = sid[1..].parse().unwrap_or(0);
    kit[if sid.starts_with('a') { "actives" } else { "passives" }][n].clone()
}

/// progress.unlocks_between
fn unlocks_between(x: &Ctx, h: i64, low: i64, high: i64) -> Vec<String> {
    let mut out = vec![];
    let ids = strs(&x.call("skill_info", &[json!(h)])["ids"]);
    for sid in &ids {
        let sk = skill_of(h, sid);
        let unlock = int(&sk["unlock"]);
        if low < unlock && unlock <= high {
            out.push(format!("Lv{unlock}: {} {}", if sid.starts_with('a') { "chiêu" } else { "nội tại" }, s(&sk["name"])));
        }
    }
    for (level, text) in [(60, "ô nội tại thứ 4"), (100, "ô chủ động thứ 3"), (150, "ô nội tại thứ 5")] {
        if low < level && level <= high {
            out.push(format!("Lv{level}: {text}"));
        }
    }
    out.push(format!("kỹ năng tối đa tới Lv{}", (20 + 5 * int(&x.g["reborn"][h as usize])).min(high.div_euclid(5))));
    out
}

/// progress.skill_page
#[allow(clippy::too_many_arguments)]
pub fn skill_page(x: &Ctx, h: i64, j: i64, width: i64, height: i64, page: i64, opts: &[String], title: &str) -> Vec<Line> {
    let g = x.g;
    let info = x.call("skill_info", &[json!(h)]);
    let ids = strs(&info["ids"]);
    let names = strs(&info["names"]);
    let states = strs(&info["states"]);
    let act = strs(&info["act"]);
    let pas = strs(&info["pas"]);
    let room = (int(&info["room"][0]), int(&info["room"][1]));
    let left = 34usize;
    let mut rows: Vec<(String, Option<i64>)> = vec![(format!(" CHỦ ĐỘNG   [{}/{} ô]", act.len(), room.0), None)];
    for (n, sid) in ids.iter().enumerate() {
        if sid == "p0" {
            rows.push((format!(" NỘI TẠI    [{}/{} ô]", pas.len(), room.1), None));
        }
        let worn = act.contains(sid) || pas.contains(sid);
        rows.push((format!("{} {} {}", if worn { "◆" } else { " " }, ljust(&names[n], 17), rjust(&states[n], 9)), Some(n as i64)));
    }
    rows.push((String::new(), None));
    for (n, o) in opts.iter().enumerate().skip(ids.len()) {
        rows.push((o.trim().to_string(), Some(n as i64)));
    }
    let right_src: Vec<String> = if (j as usize) < ids.len() {
        strs(&x.call("skill_detail", &[json!(h), json!(ids[j as usize])]))
    } else {
        vec![
            "Tự cộng: khi lên cấp, điểm trống vào chiêu đang lắp.".into(),
            format!("Hoàn điểm: trả lại mọi điểm của {}, tốn {} bụi.", hero_name(h), py(c("kits", "RESET"))),
        ]
    };
    let rwidth = width - left as i64 - 4;
    let mut right: Vec<String> = right_src
        .iter()
        .flat_map(|l| {
            let w = wrap_indent(l, rwidth, "    ");
            if w.is_empty() {
                vec![String::new()]
            } else {
                w
            }
        })
        .collect();
    let room_h = height - 2;
    let pages = 1.max((right.len() as i64 + room_h - 1).div_euclid(room_h.max(1)));
    let page = page.rem_euclid(pages);
    let from = ((page * room_h) as usize).min(right.len());
    let to = (((page + 1) * room_h) as usize).min(right.len());
    right = right[from..to].to_vec();
    let mut lines = vec![Line::plain(format!(" {title}   ·   sách {}   ngọc {}", py(g.get("books").unwrap_or(&json!(0))), py(g.get("prisms").unwrap_or(&json!(0)))))];
    let body = rows.len().max(right.len()) as i64;
    for y in 0..body.min(height - 2) {
        let y = y as usize;
        let (text, n) = rows.get(y).cloned().unwrap_or((String::new(), None));
        let text = match n {
            Some(n) => format!("{}{text}", if n == j { " › " } else { "   " }),
            None => text,
        };
        let r = right.get(y).cloned().unwrap_or_default();
        let full = format!("{} │ {r}", ljust(&short(&text, left as i64), left));
        let mut colors = vec![Tint::No; full.chars().count()];
        let t = if n == Some(j) {
            Tint::B(KEY, true)
        } else if n.is_none() {
            Tint::C(TITLE)
        } else {
            Tint::No
        };
        for c in colors.iter_mut().take(left) {
            *c = t;
        }
        if ["NÂNG", "NHÁNH", "ĐANG", "CÁCH", "HIỆU"].iter().any(|p| r.starts_with(p)) {
            colors.truncate(left + 3);
            colors.extend(vec![Tint::B(TITLE, true); r.chars().count()]);
        }
        let mut line = Line::painted(full, colors);
        line.choice = Some((n, left as i64));
        lines.push(line);
    }
    let mut footer = " Enter nâng  1–4 nhánh  L lắp/tháo  P xem chiêu  T tập  ←→ tướng  Esc".to_string();
    if j as usize >= ids.len() {
        footer = format!(" Enter {}   T tập   Esc", if j as usize == ids.len() { "đổi tự cộng" } else { "xem phí hoàn điểm" });
    }
    if pages > 1 {
        footer += &format!("  D {}/{pages}", page + 1);
    }
    let mut out = head(&lines, height - 1);
    out.push(Line::plain(footer));
    out
}

/// showcase.page: options on the left, the framed portrait on the right
#[allow(clippy::too_many_arguments)]
fn showcase_page(title: &str, opts: &[String], j: i64, art: &[Row], info: &[String], footer: &str, width: i64, height: i64) -> Vec<Line> {
    let art_w = art.first().map_or(0, |r| r.0.chars().count()) as i64;
    let widest = opts.iter().map(|o| o.chars().count()).max().unwrap_or(0) as i64 + 5;
    let left = 20.max((width - art_w - 4).min(widest));
    let room = 1.max(art.len() as i64 - 1);
    let start = 0.max(j - room.div_euclid(2)).min(0.max(opts.len() as i64 - room));
    let shown: Vec<(i64, String)> = (start..(opts.len() as i64).min(start + room)).map(|n| (n, opts[n as usize].clone())).collect();
    let body: Vec<String> = shown.iter().map(|(n, t)| short(&format!("{}{t}", if *n == j { " › " } else { "   " }), left)).collect();
    let mut out = vec![Line::plain(format!(" {title}"))];
    for (y, (text, tints)) in art.iter().enumerate() {
        let lt = if y >= 1 && y <= body.len() { body[y - 1].clone() } else { String::new() };
        let pad = format!("{lt}{}  ", " ".repeat((left - lt.chars().count() as i64).max(0) as usize));
        let mut colors = vec![Tint::No; pad.chars().count()];
        colors.extend(tints.iter().copied());
        if lt.starts_with(" › ") {
            for c in colors.iter_mut().take(lt.chars().count()) {
                *c = Tint::B(231, true);
            }
        }
        let mut line = Line::painted(format!("{pad}{text}"), colors);
        line.choice = Some((if lt.is_empty() { None } else { Some(start + y as i64 - 1) }, left));
        out.push(line);
    }
    let space = 0.max(height - out.len() as i64 - 1);
    out.extend(info.iter().take(space as usize).map(|t| Line::plain(short(&format!(" {t}"), width - 1))));
    out.push(Line::plain(footer));
    out
}

/// showcase.portrait: the HD renderer draws the chibi beside these rows
fn portrait(lines: &mut [Line], left: i64, x: &Ctx, hero: Option<i64>, skin: Option<i64>, pet: Option<i64>, evolved: bool) {
    portrait_of(lines, left, x.g, x.mono, hero, skin, pet, evolved)
}

/// showcase.portrait with an explicit save and clock
#[allow(clippy::too_many_arguments)]
pub fn portrait_of(lines: &mut [Line], left: i64, g: &Map<String, Value>, mono: f64, hero: Option<i64>, skin: Option<i64>, pet: Option<i64>, evolved: bool) {
    if lines.is_empty() {
        return;
    }
    let equipment = match hero {
        Some(h) => afk_core::mobile::sprite_gear(g, h).unwrap_or(json!({})),
        None => json!({}),
    };
    lines[0].dots = Some(json!({
        "wardrobeLeft": left,
        "clock": pyround(mono * 1000.),
        "portrait": {"hero": hero, "pet": pet, "evolved": evolved, "look": {"skin": skin, "equipment": equipment}},
    }));
    for l in lines.iter_mut() {
        l.dots_area = true;
    }
}

fn skin_bonus(item: Option<&Value>) -> String {
    match item {
        Some(i) => format!("+{}% {}", py(&i["value"]), s(&c("events", "STAT")[s(&i["stat"])])),
        None => "không bonus".into(),
    }
}

fn tint_of(v: &Value) -> Tint {
    Tint::from_json(v)
}

/// showcase.wardrobe
pub fn wardrobe(x: &Ctx, h: i64, j: i64, width: i64, height: i64) -> Vec<Line> {
    let g = x.g;
    let looks: Vec<Value> = c("events", "SKINS").as_array().cloned().unwrap_or_default().into_iter().filter(|sk| s(&sk["hero"]) == hero_name(h)).collect();
    let worn = appearance(g, h);
    let clock = if g.get("_still").is_some_and(truthy) { 0. } else { x.mono };
    let owned_skins = &g["skins"];
    let mut opts = vec![format!("Mặc định{}", if worn.is_none() { "   ✓ đang mặc" } else { "" })];
    for sk in &looks {
        let id = int(&sk["id"]);
        let state = if worn == Some(id) {
            "✓ đang mặc"
        } else if has(owned_skins, id) {
            ""
        } else {
            "· chưa có"
        };
        opts.push(format!("{}  {}  {state}", s(&sk["name"]), s(&c("events", "SKIN_RARITY")[int(&sk["rarity"]) as usize])));
    }
    let j = j.min(opts.len() as i64 - 1);
    let pick = if j > 0 { Some(&looks[j as usize - 1]) } else { None };
    let pick_id = pick.map(|p| int(&p["id"]));
    let rarity = pick.map_or(-1, |p| int(&p["rarity"]));
    let index = super::game::form(g, h);
    let classic = g.get("_classic").is_some_and(truthy);
    let hd = g.get("_hd").is_some_and(truthy) && !classic;
    let art: Vec<Row> = if !classic && h < super::game::form_heroes() {
        let size = 32.min(2 * (height - 8));
        super::chibi::portrait(h, pick_id, clock, size.max(0) as usize, &super::chibi::equipment(g, h), false)
    } else {
        let gt = super::pixel::gear_tints(g, h);
        let gear = super::showcase::Gear { armor: gt[0], helm: gt[1], weapon: gt[2], off: gt[3] };
        let uniform = if pick_id == worn { g.get("uniform").and_then(|u| u.get(h.to_string())).map_or(0, int) } else { 0 };
        super::showcase::hero(h, pick_id, clock, rarity, false, g.get("reborn").map_or(0, |r| int(&r[h as usize])), gear, uniform)
    };
    let mut border = if pick.is_some() { tint_of(&c("showcase", "RARITY_TINT")[rarity as usize]) } else { Tint::C(DIM) };
    if rarity == 2 && ((clock * 2.) as i64) % 2 != 0 {
        border = Tint::C(219);
    }
    let mut label_text = pick.map_or(hero_name(h), |p| s(&p["name"]));
    let owned = pick_id.is_none_or(|id| has(owned_skins, id));
    if !owned && (label_text.chars().count() as i64) + 13 <= int(c("showcase", "W")) {
        label_text += " · chưa có";
    }
    let art = super::showcase::framed(&art, border, &label_text);
    let before = g["skin"][h as usize].as_i64();
    let current = before.map(|b| c("events", "SKINS")[b as usize].clone());
    let mut info = vec![format!("Enter · {} → {}   X · giữ chỉ số", skin_bonus(current.as_ref()), skin_bonus(pick))];
    if !owned {
        let price = x.call("skin_price", &[json!(pick_id)]);
        let mut source = "Vòng quay".to_string();
        if !price.is_null() {
            source += &format!(" / Cửa hàng {} xu · thiếu {} xu", py(&price), 0.max(int(&price) - int(&g["coins"])));
        }
        info.push(format!("Chưa có · {source}"));
    }
    let n = int(&g["stars"][h as usize]);
    let max = int(c("events", "MAX_STARS"));
    info.push(format!("Sao {}{}   Mảnh {}/{}", "★".repeat(n.max(0) as usize), "☆".repeat((max - n).max(0) as usize), py(&g["shards"][h as usize]), py(c("events", "SHARDS"))));
    let mut title = format!("Tủ đồ · {}", hero_name(h));
    if h < super::game::form_heroes() {
        let level = py(&c("forms", "LEVELS")[index as usize]);
        let unlocked = if g.get("reborn").is_some_and(|r| truthy(&r[h as usize])) {
            4
        } else if g.get("breaks").is_some_and(truthy) {
            3.min(int(&g["breaks"][h as usize]) / 5)
        } else {
            0
        };
        let mut status = if g.get("form_pins").and_then(|p| p.get(h.to_string())).is_some_and(|v| v.as_i64() == Some(index) && !v.is_boolean()) { "Ghim" } else { "Mở" }.to_string();
        if index > unlocked {
            status = if index == 4 { "Cần trùng sinh".into() } else { format!("Cần đột phá {level}") };
        }
        let marks = "✦".repeat(0.max(int(&g["reborn"][h as usize]) - 1) as usize);
        title += &format!(" · {} {marks} · {status}", s(&c("forms", "NAMES")[h as usize][index as usize]));
        let strip: Vec<String> = ["Gốc", "50", "100", "150", "200"].iter().enumerate().map(|(i, v)| if i as i64 == index { format!("[{v}]") } else { v.to_string() }).collect();
        info.insert(0, format!("{}   [ ] đổi mốc · G ghim/bỏ", strip.join(" ")));
    }
    let footer = " ↑↓ Skin ←→ Tướng Enter Mặc X Dáng P Xem T Bộ S Sao [ ] Mốc G Ghim Esc";
    let mut lines = showcase_page(&title, &opts, j, &art, &info, footer, width, height);
    if hd {
        let left = lines[1].choice.map_or(0, |c| c.1) + 2;
        let end = (1 + art.len()).min(lines.len());
        portrait(&mut lines[1..end], left, x, Some(h), pick_id, None, false);
        if let Some(Value::Object(d)) = &mut lines[1].dots {
            d.insert("rank".into(), json!(index));
            d.insert("bramSkin".into(), if h == 0 { json!(pick_id) } else { Value::Null });
        }
    }
    lines
}

/// showcase.pets
pub fn pets(x: &Ctx, j: i64, width: i64, height: i64) -> Vec<Line> {
    let g = x.g;
    let count = g["pets"].as_array().map_or(0, Vec::len) as i64;
    let j = j.min(c("engine", "PETS").as_array().map_or(0, Vec::len) as i64 - 1);
    let n = int(&g["pets"][j as usize]);
    let evolved = n >= 10;
    let clock = if g.get("_still").is_some_and(truthy) { 0. } else { x.mono };
    let art = if g.get("_classic").is_some_and(truthy) {
        super::showcase::pet(j, evolved, clock, n > 0)
    } else {
        super::chibi::portrait(j, Some(i64::from(evolved)), clock, 32.min(2 * (height - 7)).max(0) as usize, &Value::Null, true)
    };
    let border = if evolved {
        Tint::C(int(&c("showcase", "EVO_TINT")[j as usize]))
    } else if n != 0 {
        Tint::C(int(&c("showcase", "PET_TINT")[j as usize]))
    } else {
        Tint::C(DIM)
    };
    let pet_name = |k: i64| s(&x.call("pet_name", &[json!(k)]));
    let label_text = format!("{}{}", pet_name(j), if n != 0 { format!(" · Lv{n}") } else { " · chưa có".into() });
    let art = super::showcase::framed(&art, border, &label_text);
    let gains = x.call("pet_gains", &[]);
    let opts: Vec<String> = (0..count)
        .map(|k| {
            format!(
                "{} {} Lv{} +{}% {}",
                if int(&g["pet"]) == k { "◆" } else { " " },
                ljust(&pet_name(k), 14),
                ljust(&py(&g["pets"][k as usize]), 2),
                py(&gains[k as usize]),
                s(&c("engine", "PET_NAME")[k as usize])
            )
        })
        .collect();
    let info = vec![
        format!("Lv10 · {} · tiến hóa ×1,5   ◆ đồng hành ×1,5", s(&c("engine", "EVOLVED")[j as usize])),
        "Lv10 · Hộ chủ hồi 5% HP một lần/trận · P xem trước".to_string(),
    ];
    let footer = format!(" ↑↓ Chọn  {}  P Xem  Esc", pet_action(g, j));
    let mut lines = showcase_page(&format!("Thú đồng hành · {} bụi", py(&g["dust"])), &opts, j, &art, &info, &footer, width, height);
    if g.get("_hd").is_some_and(truthy) {
        let left = lines[1].choice.map_or(0, |c| c.1) + 2;
        let end = (1 + art.len()).min(lines.len());
        portrait(&mut lines[1..end], left, x, None, None, Some(j), evolved);
    }
    lines
}

/// wheel.preview
pub fn wheel_preview(x: &Ctx, j: i64, w: i64, h: i64, options: &[String]) -> Vec<Line> {
    let g = x.g;
    let wide = w >= 76;
    let width = 63.min(if wide { w - 32 } else { w - 4 });
    let mut height = (if h >= 22 { 15 } else { 11 }).min(h - 6);
    if height % 2 == 0 {
        height -= 1;
    }
    let (cx, cy) = (width.div_euclid(2), height.div_euclid(2));
    let (wu, hu) = (width.max(0) as usize, height.max(0) as usize);
    let mut canvas = vec![vec![' '; wu]; hu];
    let mut tints = vec![vec![Tint::No; wu]; hu];
    let mut put = |x: i64, y: i64, text: &str, tint: Tint| {
        let chars: Vec<char> = text.chars().collect();
        let n = chars.len() as i64;
        let start = x - n.div_euclid(2);
        if 0 <= start && start + n <= width && (0..height).contains(&y) {
            for (k, ch) in chars.iter().enumerate() {
                canvas[y as usize][start as usize + k] = *ch;
                tints[y as usize][start as usize + k] = tint;
            }
        }
    };
    let (rx, ry) = (cx - 7, cy);
    for k in 0..360 {
        let a = k as f64 * std::f64::consts::TAU / 360.;
        put(cx + pyround((rx - 3) as f64 * a.cos()), cy + pyround((ry - 1) as f64 * a.sin()), "·", Tint::C(DIM));
    }
    let segments = c("wheel", "SEGMENTS").as_array().cloned().unwrap_or_default();
    for (k, seg) in segments.iter().enumerate() {
        let a = k as f64 * std::f64::consts::TAU / segments.len() as f64 - std::f64::consts::FRAC_PI_2;
        let (px, py_) = (cx + pyround(rx as f64 * a.cos()), cy + pyround(ry as f64 * a.sin()));
        let text = if width >= 44 && height >= 11 { format!("{} {}", s(&seg[0]), s(&seg[1])) } else { s(&seg[0]) };
        put(px, py_, &format!(" {text} "), Tint::B(int(&seg[2]), true));
    }
    put(cx, cy - 1, "▼", Tint::C(TITLE));
    put(cx, cy, "✦  QUAY  ✦", Tint::B(TITLE, true));
    put(cx, cy + 1, if j != 0 { "×10" } else { "×1" }, Tint::C(KEY));
    let odds_list = odds(false);
    let mut lines = vec![Line::plain(format!("  Vòng quay    ·    {} Xu Thiên", py(&g["coins"])))];
    for (k, text) in options.iter().enumerate() {
        lines.push(Line::plain(format!("{}{text}", if k as i64 == j { " › " } else { "   " })));
    }
    lines.push(Line::plain(format!("  {}", "─".repeat((w - 5).max(0) as usize))));
    for (i, (row, tint)) in canvas.iter().zip(&tints).enumerate() {
        let mut text = format!("  {}", row.iter().collect::<String>());
        let mut paint = vec![Tint::No, Tint::No];
        paint.extend(tint.iter().copied());
        if wide {
            let mut legend = vec![];
            if height >= 11 {
                legend.push("TỶ LỆ MỖI LƯỢT".to_string());
                legend.extend(odds_list.iter().cloned());
            }
            let at = i as i64 - (height - legend.len() as i64).div_euclid(2);
            let entry = if at >= 0 && (at as usize) < legend.len() { legend[at as usize].clone() } else { String::new() };
            text += &format!("  │   {entry}");
            paint.extend([Tint::C(DIM); 6]);
            paint.extend(vec![if at == 0 { Tint::B(KEY, true) } else { Tint::C(252) }; entry.chars().count()]);
        }
        lines.push(Line::painted(text, paint));
    }
    let left = int(c("events", "PITY")) - int(&g["pity"]);
    lines.push(Line::plain(short(&format!("  Tướng hiếm trong {left} lượt   ·   0,3%   ·   +10% ATK và HP cơ bản"), w - 1)));
    lines.push(Line::plain(if w >= 45 { " ↑↓ Chọn   Enter Quay   D Chi tiết   Esc" } else { " ↑↓ Chọn  Enter Quay  D Tỷ lệ  Esc" }));
    lines
}

/// The page key m of the activity menu draws as (ui.play's `m in activities` branch)
#[allow(clippy::too_many_arguments)]
pub fn page(x: &Ctx, m: &str, j: i64, hero: i64, w: i64, h: i64, info_page: i64, guide_on: bool) -> Vec<Line> {
    let data = rows(x, m, hero, j);
    if guide_on && m != "m" {
        return guide(x, m, hero, j, w, h, &data);
    }
    panel(x, m, j, hero, h, w, info_page, &data)
}
