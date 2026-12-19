//! afk_sh/panels.py, catalog.py and the plain menus of ui.py (menu, panel):
//! the team list, Kho, gear comparison, the hero card, the forge and the
//! filters, drawn from the save through afk-core's read-only helpers.
use super::colors::{shine, DIM, GOOD, HERO as HERO_TINT, TITLE};
use super::game::{boss_name, consts, hero as hero_name, ljust, rjust, s, strs};
use super::screens::{loot_count, Calc};
use super::text::{commas, duration, fit, head, number, short, wrap, Line};
use super::{int, num, pyround, truthy, Tint, DATA};
use afk_core::view::Views;
use serde_json::{json, Map, Value};
use std::cell::RefCell;

type G = Map<String, Value>;

/// Where the hero card drew its clickable parts (panels.LIST)
#[derive(Clone, Debug, Default)]
pub struct ListInfo {
    pub tabs: Vec<(i64, i64, i64)>,
    pub row: Option<i64>,
    pub col: i64,
    pub first: i64,
    pub hero: i64,
    pub slot: i64,
}
thread_local! {
    pub static LIST: RefCell<ListInfo> = RefCell::new(ListInfo::default());
}

fn c(module: &str, name: &str) -> &'static Value {
    consts(module, name)
}
fn at(v: &Value, i: i64) -> String {
    s(&v[i as usize])
}
fn rarity(r: i64) -> String {
    at(c("engine", "RARITY"), r)
}
fn item_name(slot: i64, h: i64) -> String {
    s(&c("engine", "NAMES")[slot as usize][h as usize])
}
fn short_slot(slot: i64) -> String {
    at(c("engine", "SHORT"), slot)
}
fn py(v: &Value) -> String {
    afk_core::pyjson::py_str(v)
}
fn signed(n: i64) -> String {
    if n >= 0 {
        format!("+{}", commas(n))
    } else {
        format!("-{}", commas(-n))
    }
}
fn plus(n: i64) -> String {
    if n >= 0 {
        format!("+{n}")
    } else {
        n.to_string()
    }
}
fn len_of(v: &Value) -> usize {
    v.as_array().map_or(0, Vec::len)
}
fn affixes(i: &Value) -> usize {
    if len_of(i) > 5 {
        i[5].as_object().map_or(0, Map::len)
    } else {
        0
    }
}

/// forge.meta
pub fn meta(i: &Value) -> Map<String, Value> {
    if truthy(i) && len_of(i) > 7 {
        i[7].as_object().cloned().unwrap_or_default()
    } else {
        Map::new()
    }
}
/// forge.protected
pub fn protected(i: &Value) -> bool {
    let m = meta(i);
    m.contains_key("legend") || ["locked", "unique", "level", "stars", "gems", "rerolled", "ascended"].iter().any(|k| m.get(*k).is_some_and(truthy))
}
/// loot.zone_of
pub fn zone_of(i: &Value) -> i64 {
    let m = meta(i);
    if let Some(z) = m.get("zone") {
        return int(z);
    }
    let lv = m.get("source_level").filter(|v| truthy(v)).map_or(int(&i[4]), int);
    (lv - 1).div_euclid(10).rem_euclid(10)
}

/// arena.Unit fields by name
pub fn field(u: &Value, name: &str) -> f64 {
    let k = match name {
        "hero" => 0,
        "atk" => 1,
        "hp" => 2,
        "speed" => 3,
        "crit" => 4,
        "bonus" => 5,
        "guard" => 6,
        "drain" => 7,
        "boss" => 8,
        "haste" => 9,
        "evade" => 10,
        "echo" => 11,
        "pierce" => 15,
        "block" => 16,
        "regen" => 17,
        "resist" => 18,
        "elem" => 19,
        "element" => 20,
        _ => return 0.,
    };
    match &u[k] {
        Value::Bool(b) => f64::from(u8::from(*b)),
        v => num(v),
    }
}
fn fi(u: &Value, name: &str) -> i64 {
    field(u, name) as i64
}

/// The save and the engine answers one screen reads.
pub struct Ctx<'a> {
    pub calc: &'a Calc,
    pub g: &'a G,
    /// time.monotonic() for glints and the HD clock
    pub mono: f64,
    pub filters: [i64; 4],
}

impl Ctx<'_> {
    pub fn call(&self, name: &str, args: &[Value]) -> Value {
        self.calc.call(self.g, name, args)
    }
    fn views(&self) -> &Views {
        &self.calc.views
    }
    pub fn owned(&self) -> Vec<i64> {
        owned_of(self.g)
    }
    fn is_owned(&self, h: i64) -> bool {
        self.g["owned"].as_array().is_some_and(|a| a.iter().any(|x| int(x) == h))
    }
    fn team(&self) -> Vec<i64> {
        self.g["team"].as_array().map(|a| a.iter().map(int).collect()).unwrap_or_default()
    }
    fn level(&self, h: i64) -> i64 {
        int(&self.g["level"][h as usize])
    }
    pub fn profile(&self, h: i64, item: Option<&Value>) -> Value {
        self.call("profile", &[json!(h), item.cloned().unwrap_or(Value::Null)])
    }
    pub fn cp(u: &Value) -> i64 {
        Views::cp(u).unwrap_or(0)
    }
    pub fn label(&self, i: &Value) -> String {
        self.views().label(i).unwrap_or_default()
    }
    pub fn main_text(&self, i: &Value) -> String {
        self.views().main_text(i).unwrap_or_default()
    }
    pub fn details(&self, i: &Value) -> Vec<String> {
        self.views().details(i).unwrap_or_default()
    }
    pub fn can_wear(&self, i: &Value) -> bool {
        int(&i[4]) <= self.level(int(&i[0])) || meta(i).get("attuned").is_some_and(truthy)
    }
    pub fn better(&self, i: &Value) -> bool {
        truthy(&self.call("better", std::slice::from_ref(i)))
    }
    fn bag(&self) -> &[Value] {
        self.g["bag"].as_array().map(Vec::as_slice).unwrap_or_default()
    }
    fn gear(&self, h: i64, slot: i64) -> Value {
        self.g["gear"][h as usize][slot as usize].clone()
    }
    fn summary(&self, i: &Value) -> Vec<String> {
        strs(&self.call("forge_summary", std::slice::from_ref(i)))
    }
    fn stones(&self) -> Vec<i64> {
        self.g.get("stones").and_then(Value::as_array).map(|a| a.iter().map(int).collect()).unwrap_or(vec![0; 4])
    }
    fn tier(&self, k: &str, v: f64) -> i64 {
        self.views().tier(k, v).unwrap_or(0)
    }
}

/// panels.window
pub fn window(total: i64, j: i64, n: i64) -> std::ops::Range<i64> {
    let start = 0.max((total - n).min(j - n.div_euclid(2)));
    start..total.min(start + n)
}

fn main_stat(x: &Ctx, i: &Value) -> String {
    if truthy(i) {
        x.main_text(i)
    } else {
        "—".into()
    }
}

/// panels.item_line
fn item_line(x: &Ctx, i: &Value, n: i64) -> String {
    let (h, slot, r, lv) = (int(&i[0]), int(&i[1]), int(&i[2]), int(&i[4]));
    let sym = if !x.is_owned(h) {
        "–"
    } else if !x.can_wear(i) {
        "×"
    } else if x.better(i) {
        "↑"
    } else {
        " "
    };
    if n < 36 {
        return format!("{sym} {} {} Lv{lv}", ljust(&hero_name(h), 5), ljust(&item_name(slot, h), 12));
    }
    fit(&format!("{sym} {} {} {} {}", ljust(&hero_name(h), 5), ljust(&item_name(slot, h), 12), ljust(&rarity(r), 11), rjust(&lv.to_string(), 3)), n)
}

/// panels.info
fn info(x: &Ctx, i: &Value) -> Vec<(String, String)> {
    if !truthy(i) {
        return vec![];
    }
    let mut out = vec![("Cấp đồ".to_string(), py(&i[4])), ("Chính".to_string(), main_stat(x, i))];
    if len_of(i) > 5 {
        for (k, v) in i[5].as_object().cloned().unwrap_or_default() {
            let name = s(&c("loot", "AFFIX")[&k][0]);
            let entry = format!("{}% T{}", py(&v), x.tier(&k, num(&v)));
            match out.iter_mut().find(|e| e.0 == name) {
                Some(e) => e.1 = entry,
                None => out.push((name, entry)),
            }
        }
    }
    out
}

fn dps(u: &Value) -> f64 {
    let f = |k| field(u, k);
    f("atk") * f("speed") * (1. + f("crit") / 100. * (0.5 + f("bonus") / 100.)) * if f("echo") != 0. { 1.25 } else { 1. }
}

/// panels.compare
pub fn compare(x: &Ctx, i: &Value, width: i64, detail: bool) -> Vec<String> {
    let (h, slot, r) = (int(&i[0]), int(&i[1]), int(&i[2]));
    let lv = int(&i[4]);
    let current = x.gear(h, slot);
    let before = x.profile(h, None);
    let after = x.profile(h, Some(i));
    let n = 18.min((width - 17).div_euclid(2));
    let pair = |name: &str, v: &str, u: &str| {
        format!("{}{} {}", ljust(&fit(name, 16), 16), rjust(&fit(v, n), n.max(0) as usize), rjust(&fit(u, n), n.max(0) as usize))
    };
    let title = format!("{} Lv{}  /  {}", hero_name(h), x.level(h), item_name(slot, h));
    let state = if !x.is_owned(h) {
        "Chưa mở tướng".to_string()
    } else if !x.can_wear(i) {
        format!("Cần Lv{lv}")
    } else if &current == i {
        "Đang mặc".into()
    } else if !x.team().contains(&h) {
        "Dự bị".into()
    } else {
        "Ra trận".into()
    };
    let mut lines = vec![fit(&title, width - state.chars().count() as i64 - 4) + "  ·  " + &state];
    lines.push(format!("Ô [{} {}]   chính {}   {} dòng phụ", at(c("panels", "ICON"), slot), at(c("engine", "SLOT"), slot), x.main_text(i), affixes(i)));
    if detail {
        for (label, item) in [("MÓN CHỌN", i), ("ĐANG MẶC", &current)] {
            if !truthy(item) {
                continue;
            }
            lines.push(String::new());
            lines.push(format!("{label}    {}  Lv{}", rarity(int(&item[2])), py(&item[4])));
            lines.extend(x.summary(item));
            if len_of(item) > 6 && truthy(&item[6]) {
                lines.extend(wrap(&s(&c("loot", "PASSIVE")[s(&item[6])]), width));
            }
        }
        return lines
            .iter()
            .flat_map(|l| {
                let w = wrap(l, width);
                if w.is_empty() {
                    vec![String::new()]
                } else {
                    w
                }
            })
            .collect();
    }
    let change = |a: i64, b: i64| if a == b { b.to_string() } else { format!("{b} ({})", plus(b - a)) };
    let (cb, ca) = (Ctx::cp(&before), Ctx::cp(&after));
    lines.push(String::new());
    lines.push(pair("TRANG BỊ", "Đang mặc", "Món chọn"));
    lines.push(pair("Phẩm", &if truthy(&current) { rarity(int(&current[2])) } else { "—".into() }, &rarity(r)));
    let (old, new) = (info(x, &current), info(x, i));
    let mut keys: Vec<String> = vec![];
    for k in old.iter().chain(new.iter()).map(|e| e.0.clone()) {
        if !keys.contains(&k) {
            keys.push(k);
        }
    }
    let get = |d: &[(String, String)], k: &str| d.iter().find(|e| e.0 == k).map_or("—".to_string(), |e| e.1.clone());
    for k in keys.iter().take(2) {
        lines.push(pair(k, &get(&old, k), &get(&new, k)));
    }
    lines.push(String::new());
    lines.push(pair("HIỆU QUẢ", "Hiện tại", "Nếu mặc"));
    lines.push(pair("Lực chiến", &cb.to_string(), &format!("{ca} ({})", plus(ca - cb))));
    lines.push(pair("ATK", &fi(&before, "atk").to_string(), &change(fi(&before, "atk"), fi(&after, "atk"))));
    lines.push(pair("HP", &fi(&before, "hp").to_string(), &change(fi(&before, "hp"), fi(&after, "hp"))));
    if x.team().contains(&h) {
        let prev = x.call("trial", &[json!(h), Value::Null]);
        let next = x.call("trial", &[json!(h), i.clone()]);
        let text = if prev == next { py(&next) } else { format!("{} ({})", py(&next), plus(int(&next) - int(&prev))) };
        lines.push(pair("DPS đội/boss", &py(&prev), &text));
    } else {
        lines.push(pair("DPS cơ bản", &pyround(dps(&before)).to_string(), &pyround(dps(&after)).to_string()));
    }
    let durability = |u: &Value| pyround(field(u, "hp") / ((1. - field(u, "guard") / 100.) * (1. - field(u, "evade") / 100.) * (1. - field(u, "block") / 200.)));
    lines.push(pair("HP hiệu dụng", &durability(&before).to_string(), &change(durability(&before), durability(&after))));
    if keys.len() > 2 {
        lines.push(String::new());
        lines.push(pair("DÒNG PHỤ", "Đang mặc", "Món chọn"));
        for k in &keys[2..] {
            lines.push(pair(k, &get(&old, k), &get(&new, k)));
        }
    }
    lines
}

/// panels.gear: the bag or freshly opened items with the comparison
#[allow(clippy::too_many_arguments)]
pub fn gear(x: &Ctx, m: &str, j: i64, results: &[Value], w: i64, h: i64, detail: bool, scroll: i64) -> Vec<Line> {
    let bag = x.bag();
    let items: &[Value] = if m == "g" { bag } else { results };
    let i = &items[j as usize];
    let mut title = format!("{}    {}/{}    ·    {} bụi", if m == "g" { "TRANG BỊ" } else { "ĐÃ MỞ" }, j + 1, items.len(), py(&x.g["dust"]));
    let mut foot = format!("↑↓ Chọn   D Chi tiết   {}   E Tự mặc   S Phân giải", if m == "g" { "Enter Mặc   U Rèn" } else { "G Tới món" });
    if detail {
        foot = foot.replace("D Chi tiết", "D So sánh");
    }
    if w < 72 {
        foot = format!("↑↓ Chọn  D Xem  {}  E", if m == "g" { "Enter Mặc  U Rèn" } else { "G Tới món" });
    }
    if h < 12 {
        let mut out = vec![format!(" {title}"), format!(" {}", fit(&x.label(i), w - 3))];
        let who = int(&i[0]);
        out.push(format!(
            " {}  LC {} → {}",
            if !x.can_wear(i) { format!("Cần Lv{}", py(&i[4])) } else { "Có thể mặc".into() },
            Ctx::cp(&x.profile(who, None)),
            Ctx::cp(&x.profile(who, Some(i)))
        ));
        let more = if detail { x.summary(i) } else { x.details(i) };
        out.extend(head(&more, h - 5).into_iter().map(|v| format!(" {v}")));
        out.push(format!(" {foot}"));
        return out.into_iter().map(Line::plain).collect();
    }
    let width = (w - 3).min(108);
    let split = w >= 82;
    let left = if w >= 91 { 38 } else { 33 };
    let right = if split { 52.min(width - left - 3) } else { width.min(54) };
    let mut table = compare(x, i, right, detail);
    let count = h - 5;
    while table.len() as i64 > count {
        match table.iter().position(String::is_empty) {
            Some(p) => {
                table.remove(p);
            }
            None => break,
        }
    }
    let pages = (table.len() as i64 + count - 1).div_euclid(count);
    let page = scroll.rem_euclid(pages.max(1));
    if pages > 1 {
        title += &format!("  ←→ {}/{pages}", page + 1);
        let first = (page * count) as usize;
        table = table[first.min(table.len())..(first + count as usize).min(table.len())].to_vec();
    }
    let dash = |n: i64| "─".repeat(n.max(0) as usize);
    if split {
        let mut r = vec![
            format!("  {}   {}", ljust(&title, left as usize), if detail { "CHI TIẾT" } else { "SO SÁNH" }),
            format!("  {}   {}", dash(left), dash(right)),
        ];
        let mut a = vec![];
        for k in window(items.len() as i64, j, 5.min(count)) {
            a.push(format!("{}{}", if k == j { "› " } else { "  " }, item_line(x, &items[k as usize], left - 2)));
        }
        a.push("  ↑ mạnh hơn  × chưa đủ cấp  – chưa mở".into());
        a.push(format!("  {}", dash(left - 3)));
        if !detail {
            a.extend([String::new(), format!("  MÓN CHỌN    {}", item_name(int(&i[1]), int(&i[0]))), String::new()]);
            a.extend(x.summary(i).into_iter().map(|v| format!("  {v}")));
            if len_of(i) > 6 && truthy(&i[6]) {
                let text = s(&c("loot", "PASSIVE")[s(&i[6])]);
                let parts: Vec<&str> = text.split(" · ").collect();
                a.push(String::new());
                a.push(format!("  {}", parts[0]));
                a.extend(wrap(parts[parts.len() - 1], left - 2).into_iter().map(|v| format!("  {v}")));
            }
        }
        for y in 0..count.min(table.len().max(a.len()) as i64) {
            let y = y as usize;
            let txt = if y < a.len() { fit(&a[y], left) } else { String::new() };
            r.push(format!(" {}   {}", ljust(&txt, (left + 1) as usize), fit(table.get(y).map_or("", String::as_str), right)));
        }
        r.push(format!("  {}", dash(left + right + 3)));
        r.push(format!("  {foot}"));
        return r.into_iter().map(Line::plain).collect();
    }
    let mut out = vec![format!(" {title}"), format!(" {}", dash(right))];
    out.extend(table.iter().map(|v| format!(" {}", fit(v, right))));
    out.push(format!(" {foot}"));
    out.into_iter().map(Line::plain).collect()
}

/// engine.bonds over engine.lineup
fn bonds(x: &Ctx) -> Vec<String> {
    let team = x.call("lineup", &[]);
    let units: Vec<&Value> = team["team"].as_array().map(|a| a.iter().filter(|u| !(int(&u[1]) == 0 && int(&u[2]) == 0)).collect()).unwrap_or_default();
    let mut out = vec![];
    let elements: Vec<i64> = units.iter().map(|u| int(&u[20])).filter(|&e| e != 0).collect();
    let mut set: Vec<i64> = elements.clone();
    set.sort_unstable();
    set.dedup();
    for &el in &set {
        if elements.iter().filter(|&&e| e == el).count() >= 2 {
            out.push(format!("2 tướng hệ {}: +15% ST nguyên tố", at(c("arena", "ELEMENTS"), el)));
        }
    }
    if set.len() >= 3 {
        out.push("3 hệ khác nhau: cả đội +8% ATK".into());
    }
    let kits: Vec<i64> = units.iter().map(|u| int(&DATA["heroes"][int(&u[0]) as usize]["kit"])).collect();
    if kits.contains(&0) && kits.iter().any(|k| [3, 7].contains(k)) {
        out.push("Tank + hồi máu: cả đội +10% HP".into());
    }
    out
}

fn gate(g: &G, h: i64) -> i64 {
    10 * (int(&g["breaks"][h as usize]) + 1)
}
fn xp_limit(n: i64) -> i64 {
    afk_core::progress::afk_xp_limit(n)
}

/// panels.team
pub fn team(x: &Ctx, j: i64, w: i64, h: i64) -> Vec<Line> {
    let g = x.g;
    let owned = x.owned();
    let j = owned[j.rem_euclid(owned.len() as i64) as usize];
    let lv = x.level(j);
    let xp = num(&g["personal"][j as usize]) / 10.;
    let limit = xp_limit(lv).div_euclid(10);
    let size = if w >= 74 { 12 } else { 7 };
    let team_ids = x.team();
    let row = |i: i64| {
        let u = x.profile(i, None);
        let (a, b) = (fi(&u, "atk"), fi(&u, "hp"));
        let progress = num(&x.call("xp_progress", &[json!(i)]));
        let n = (size as f64 * progress) as i64;
        let mut meter = "━".repeat(n.max(0) as usize) + &"·".repeat((size - n).max(0) as usize);
        let mark = team_ids.iter().position(|&t| t == i).map_or("·".to_string(), |p| (p + 1).to_string());
        let cpv = rjust(&Ctx::cp(&u).to_string(), 7);
        let mut line = if x.level(i) >= gate(g, i) {
            meter = ljust(&format!("đột phá Lv{}", gate(g, i)), size as usize).chars().take(size as usize).collect();
            format!("{mark} {} {}   {meter} ●   {cpv}", ljust(&hero_name(i), 6), rjust(&x.level(i).to_string(), 4))
        } else {
            format!("{mark} {} {}   {meter} {}%  {cpv}", ljust(&hero_name(i), 6), rjust(&x.level(i).to_string(), 4), rjust(&((100. * progress) as i64).to_string(), 2))
        };
        if w >= 64 {
            line += &format!("   {} {}", rjust(&a.to_string(), 6), rjust(&b.to_string(), 7));
        }
        format!("{}{line}", if i == j { " › " } else { "   " })
    };
    let top = format!("  ĐỘI    LC {}     {}G   {} EXP chung", commas(x.calc.team_cp(g)), commas(int(&g["gold"])), commas(int(&g["xp"])));
    let foot = if w >= 74 {
        "  P Đột phá  S Sao  Enter +1  X Max  1–3 Xếp đội  K Kỹ năng  D Trang bị"
    } else {
        " P Đột phá  S Sao  Enter +1  X Max  D Đồ"
    };
    let cost = x.call("cost", &[json!(j)]);
    let bonds = bonds(x);
    let element = DATA["heroes"][j as usize].get("element").map_or(0, int);
    let details = vec![
        format!("  {} Lv{lv} · hệ {}    EXP {} / {}", hero_name(j), at(c("arena", "ELEMENTS"), element), afk_core::pyjson::fmt_g(xp), commas(limit)),
        format!("  S Tăng sao    {}★    {}", py(&g["stars"][j as usize]), s(&x.call("star_status", &[json!(j)]))),
        format!("  Nâng thủ công   {}G   {} EXP chung   ·   tối đa Lv{}", commas(int(&cost[0])), commas(int(&cost[1])), gate(g, j)),
        format!("  {}", at(c("engine", "TRAIT"), j)),
        format!("  Phối hợp đội: {}", if bonds.is_empty() { "chưa có".to_string() } else { bonds.join(" · ") }),
    ];
    if h < 11 {
        let mut out = vec![top, row(j)];
        out.extend(head(&details, h - 3));
        out.push(foot.into());
        return out.into_iter().map(Line::plain).collect();
    }
    let header = format!("     TƯỚNG    LV   {}     LC{}", ljust("EXP", (size + 6) as usize), if w >= 64 { "      ATK      HP" } else { "" });
    let mut lines = vec![top, String::new(), header];
    let at_j = owned.iter().position(|&o| o == j).unwrap_or(0) as i64;
    for k in window(owned.len() as i64, at_j, h - 10) {
        lines.push(row(owned[k as usize]));
    }
    lines.push(format!("  {}", "─".repeat(68.min(w - 5).max(0) as usize)));
    lines.extend(details);
    if (lines.len() as i64) + 3 < h {
        let row_k = g.get("orders").and_then(|o| o.get(j.to_string())).and_then(|o| o.get("row")).map_or(0, int);
        lines.push(format!("  Vị trí · {}   M → Chiến thuật để đổi hàng và ưu tiên chiêu", at(c("tactics", "ROWS"), row_k)));
        lines.push(String::new());
    }
    let worn: Vec<String> = g["gear"][j as usize].as_array().cloned().unwrap_or_default().iter().filter(|k| truthy(k)).map(|k| format!("  {}", x.label(k))).collect();
    let room = 0.max(h - lines.len() as i64 - 2);
    lines.extend(head(&worn, room));
    lines.push(foot.into());
    lines.into_iter().map(Line::plain).collect()
}

/// catalog.Catalog: Kho's filters and order
pub fn upgrades(x: &Ctx) -> Vec<i64> {
    x.call("better_set", &[]).as_array().map(|a| a.iter().map(int).collect()).unwrap_or_default()
}

/// catalog.Catalog.order: bag indices in Kho order
pub fn order(x: &Ctx) -> Vec<i64> {
    order_with(x, &upgrades(x))
}

pub fn order_with(x: &Ctx, up: &[i64]) -> Vec<i64> {
    let bag = x.g["bag"].as_array().map(Vec::as_slice).unwrap_or_default();
    let key3 = |i: &Value| (int(&i[0]), int(&i[1]), int(&i[2]));
    let mut counts = std::collections::HashMap::new();
    if x.filters[3] == 1 {
        for i in bag {
            if int(&i[2]) < 5 && !protected(i) {
                *counts.entry(key3(i)).or_insert(0) += 1;
            }
        }
    }
    let count = |i: &Value| counts.get(&key3(i)).copied().unwrap_or(0);
    let owned = x.owned();
    let [hero, rar, slot, criterion] = x.filters;
    let show = |n: i64, i: &Value| {
        (hero < 0 || int(&i[0]) == hero)
            && (rar < 0 || int(&i[2]) == rar)
            && (slot < 0 || int(&i[1]) == slot)
            && (criterion < 0 || (criterion == 0 && up.contains(&n)) || (criterion == 1 && !protected(i) && count(i) >= 3))
    };
    let order_of = c("engine", "ORDER").as_array().cloned().unwrap_or_default();
    let mut out: Vec<i64> = (0..bag.len() as i64).filter(|&n| show(n, &bag[n as usize])).collect();
    out.sort_by_cached_key(|&n| {
        let i = &bag[n as usize];
        (
            !up.contains(&n),
            owned.iter().position(|&o| o == int(&i[0])).map_or(99, |p| p as i64),
            int(&i[0]),
            order_of.iter().position(|v| int(v) == int(&i[1])).unwrap_or(0),
            -int(&i[2]),
            -int(&i[4]),
        )
    });
    out
}

/// catalog.Catalog.labels
pub fn labels(filters: &[i64; 4]) -> Vec<String> {
    let all = c("catalog", "FILTERS");
    filters
        .iter()
        .enumerate()
        .map(|(k, &i)| format!("{} · {}", s(&all[k][0]), if i >= 0 { s(&all[k][1][i as usize]) } else { "Tất cả".into() }))
        .collect()
}

/// catalog.Catalog.cycle
pub fn cycle(filters: &mut [i64; 4], j: usize, step: i64) {
    let n = len_of(&c("catalog", "FILTERS")[j][1]) as i64;
    filters[j] = (filters[j] + 1 + step).rem_euclid(n + 1) - 1;
}

/// catalog.Catalog.panel
pub fn filter_panel(x: &Ctx, j: i64, h: i64) -> Vec<Line> {
    let mut out = vec![format!(" LỌC KHO · {}/{} món", order(x).len(), x.bag().len())];
    for (k, line) in labels(&x.filters).iter().enumerate() {
        if h >= 6 || k as i64 == j {
            out.push(format!("{}{line}", if k as i64 == j { " › " } else { "   " }));
        }
    }
    out.push(" ↑↓ chọn  ←→ đổi  0 xóa  Enter về".into());
    out.into_iter().map(Line::plain).collect()
}

/// catalog.grid
pub fn grid(g: &G, slot: i64, r: i64, h: i64) -> Vec<Line> {
    let album: Vec<i64> = g["album"].as_array().map(|a| a.iter().map(int).collect()).unwrap_or_default();
    let slots = len_of(c("engine", "SLOT")) as i64;
    let rarities = len_of(c("engine", "RARITY")) as i64;
    let own = album.contains(&(slot * 10 + r));
    let first = 0.max(slot - (h - 4).div_euclid(2)).min(0.max(slots - (h - 3)));
    let mut rows = vec![format!(" {} · {} · {}", short_slot(slot), rarity(r), if own { "Đã có" } else { "Thiếu" })];
    for sl in first..(first + h - 3).min(slots) {
        let mut icons = String::new();
        for k in 0..rarities {
            let symbol = if album.contains(&(sl * 10 + k)) { "◆" } else { "·" };
            icons += &if k == r && sl == slot { format!("[{symbol}]") } else { format!(" {symbol} ") };
        }
        rows.push(format!("{}{}{icons}", if sl == slot { " › " } else { "   " }, ljust(&short_slot(sl), 11)));
    }
    rows.push(format!(
        " Nguồn · {}",
        if r == 5 {
            "Kho → ghép / thăng phẩm"
        } else if r >= 3 {
            "Rương Cổ, Thiên và boss"
        } else {
            "Mở rương trong Kho"
        }
    ));
    rows.push(" ↑↓ ô  ←→ phẩm  Enter tới nguồn  Esc".into());
    rows.into_iter().map(Line::plain).collect()
}

/// panels.lock
pub fn lock(x: &Ctx, i: &Value) -> String {
    let h = int(&i[0]);
    if !x.is_owned(h) {
        return format!("Khóa · mở {} ở Thành tựu", hero_name(h));
    }
    if !x.can_wear(i) {
        return format!("Khóa · cần Lv{} (còn {} cấp)", int(&i[4]), int(&i[4]) - x.level(h));
    }
    String::new()
}

fn stone_line(x: &Ctx) -> String {
    let names = strs(c("forge", "STONES"));
    let icons = strs(c("forge", "STONE_ICON"));
    names
        .iter()
        .zip(x.stones())
        .enumerate()
        .map(|(k, (name, n))| format!("{} {} {n}", icons[k], name.strip_prefix("Đá ").unwrap_or(name)))
        .collect::<Vec<_>>()
        .join("   ")
}

/// panels.chests: Kho
pub fn chests(x: &Ctx, w: i64, h: i64, j: i64) -> Vec<Line> {
    let up = upgrades(x);
    chests_with(x, w, h, j, &order_with(x, &up), &up)
}

pub fn chests_with(x: &Ctx, w: i64, h: i64, j: i64, ord: &[i64], up: &[i64]) -> Vec<Line> {
    let g = x.g;
    let bag = x.bag();
    if h < 12 {
        let mut lines = vec![format!(" KHO   {} rương   {} món", super::screens::loot_g(g), ord.len())];
        for k in window(ord.len() as i64, j, h - 3) {
            let item = &bag[ord[k as usize] as usize];
            lines.push(format!("{}{}", if k == j { " › " } else { "   " }, fit(&x.label(item), w - 4)));
        }
        if ord.is_empty() {
            lines.push(" Túi trống".into());
        }
        lines.push(" 1/2/3 Mở  Enter Xem  T Lọc  Esc".into());
        return lines.into_iter().map(Line::plain).collect();
    }
    let chest_names = strs(c("engine", "CHEST"));
    let mut counts = vec![0i64; chest_names.len()];
    for (k, n) in g["chests"].as_object().cloned().unwrap_or_default() {
        let r: usize = k.split(':').nth(1).and_then(|v| v.parse().ok()).unwrap_or(0);
        counts[r] += int(&n);
    }
    let mut keys: Vec<(i64, i64)> = g.get("keys").and_then(Value::as_object).map(|o| o.iter().filter(|(_, n)| truthy(n)).map(|(s, n)| (s.parse().unwrap_or(0), int(n))).collect()).unwrap_or_default();
    keys.sort_unstable_by(|a, b| b.cmp(a));
    let waiting = loot_count(&g["pending"]);
    let mut lines = vec![
        format!(
            "  KHO   Vàng {}   ·   Bụi {}   ·   ✦ Xu Thiên {}   ·   ⚷ Chìa boss {}",
            commas(int(&g["gold"])),
            commas(int(&g["dust"])),
            py(&g["coins"]),
            keys.iter().map(|k| k.1).sum::<i64>()
        ),
        format!(
            "  RƯƠNG  {}{}",
            chest_names.iter().zip(&counts).map(|(n, k)| format!("{n} {k}")).collect::<Vec<_>>().join("   "),
            if waiting != 0 { format!("   (+{waiting} chờ nhận)") } else { String::new() }
        ),
    ];
    let best = int(&g["best"]);
    let tags: Vec<String> = keys.iter().map(|&(st, n)| format!("⚷ Ải {st} {} ×{n} · {}", boss_name(st), if st > best { "boss mới" } else { "đánh lại" })).collect();
    if tags.is_empty() {
        lines.push("  CHÌA  chưa có  ·  quái thường ở mỗi ải rơi chìa của boss ải đó (0,1%)".into());
    } else {
        let mut row = "  CHÌA  ".to_string();
        for t in &tags {
            if (row.chars().count() + t.chars().count() + 3) as i64 > w - 2 && row.trim() != "CHÌA" {
                lines.push(row);
                row = "         ".into();
            }
            row += &format!("{t}   ");
        }
        lines.push(row);
        lines.push("         chìa mở boss đúng ải đó · M → Chọn ải → B đánh · K ghép 3 chìa cũ".into());
    }
    lines.push(format!("  ĐÁ     {}   ·  dùng ở Rèn (U)", stone_line(x)));
    let stock = x.call("stock", &[]);
    let mut owned: Vec<String> = [0, 1, 2].iter().flat_map(|&k| strs(&stock[k])).collect();
    if g.get("omni").is_some_and(truthy) {
        owned.push(format!("vạn năng {}", py(&g["omni"])));
    }
    lines.push(format!("  HUY HIỆU {}   ·  dùng ở Đột phá (H → P)", if owned.is_empty() { "chưa có".into() } else { owned.join("   ") }));
    lines.push(format!("  ─{}", "─".repeat((w - 5).max(0) as usize)));
    let active: Vec<String> = labels(&x.filters).into_iter().zip(x.filters).filter(|(_, f)| *f >= 0).map(|(v, _)| v).collect();
    let active = active.join(" · ");
    if !active.is_empty() {
        lines[0] = format!("  T Lọc · {active}");
    }
    let salvage = if truthy(&g["recycle"]) { format!("Tự phân giải ≤ {}", rarity(int(&g["filter"]))) } else { "Tự phân giải TẮT".into() };
    lines.push(format!(
        "  T Lọc · {}/{} món{}{}   ·   A {salvage}",
        ord.len(),
        bag.len(),
        if ord.is_empty() { String::new() } else { format!("   ·   {}/{}", j + 1, ord.len()) },
        if up.is_empty() { String::new() } else { format!("   ·   ↑ {} mạnh hơn", up.len()) }
    ));
    lines.push(format!("   {} {} {} {} {}  {} DÒNG   TRẠNG THÁI", ljust("TƯỚNG", 6), ljust("Ô", 10), ljust("TÊN", 13), ljust("PHẨM", 11), rjust("LV", 3), ljust("CHÍNH", 16)));
    if lines.len() as i64 > h - 3 {
        let n = lines.len();
        lines = [&lines[..2], &lines[n - 2..]].concat();
    }
    let room = 1.max(h - lines.len() as i64 - 1);
    let j = 0.max(j.min(ord.len() as i64 - 1));
    if !ord.is_empty() {
        for k in window(ord.len() as i64, j, room) {
            let n = ord[k as usize];
            let i = &bag[n as usize];
            let mut mark = lock(x, i);
            if mark.is_empty() && up.contains(&n) {
                mark = "↑ mạnh hơn".into();
            }
            let (hh, sl) = (int(&i[0]), int(&i[1]));
            lines.push(fit(
                &format!(
                    "{}{} {} {} {} {}  {} {}   {mark}",
                    if k == j { " › " } else { "   " },
                    ljust(&hero_name(hh), 6),
                    ljust(&short_slot(sl), 10),
                    ljust(&fit(&item_name(sl, hh), 13), 13),
                    ljust(&rarity(int(&i[2])), 11),
                    rjust(&py(&i[4]), 3),
                    ljust(&fit(&x.main_text(i), 16), 16),
                    rjust(&affixes(i).to_string(), 3)
                ),
                w - 1,
            ));
        }
    }
    if ord.is_empty() {
        lines.push(if active.is_empty() { "   Túi trống" } else { "   Không có món phù hợp · T đổi lọc" }.into());
    }
    let mut foot = "  [1][2][3] Mở rương  Enter Xem  [E] Tự mặc  [S] Phân giải  [F] Ghép 3 món  [K] Ghép chìa  [A] Tự tách";
    if w < 90 {
        foot = " F Ghép 3 món  K Ghép chìa  T Lọc  1/2/3 Mở  Enter Xem  E Mặc  S Tách  A Tự tách";
    }
    if !active.is_empty() {
        foot = " T Lọc  S tách/F ghép theo lọc  E mặc toàn túi";
    }
    let mut out = head(&lines, h - 1);
    out.push(foot.into());
    out.into_iter().map(Line::plain).collect()
}

/// panels.spares: (bag index, item, LC change) for one slot, best first
pub fn spares(x: &Ctx, h: i64, slot: i64) -> Vec<(i64, Value, i64)> {
    let base = Ctx::cp(&x.profile(h, None));
    let mut found: Vec<(i64, Value, i64)> = x
        .bag()
        .iter()
        .enumerate()
        .filter(|(_, i)| int(&i[0]) == h && int(&i[1]) == slot)
        .map(|(n, i)| {
            let d = Ctx::cp(&x.profile(h, Some(i))) - base;
            (n as i64, i.clone(), d)
        })
        .collect();
    // sorted(..., reverse=True) keeps equal keys in their original order
    found.sort_by_key(|a| std::cmp::Reverse((x.can_wear(&a.1), a.2)));
    found
}

fn slots() -> i64 {
    len_of(c("engine", "SLOT")) as i64
}
const COLS: i64 = 5;

/// panels.box_width
pub fn box_width(w: i64) -> i64 {
    14.max(22.min((w - 2 - COLS).div_euclid(COLS)))
}

/// panels.slot_box: one 3-line equipment box
fn slot_box(x: &Ctx, hero: i64, sl: i64, on: bool, size: i64) -> Vec<(String, Vec<Tint>)> {
    let i = x.gear(hero, sl);
    let edge = if on { Tint::B(221, true) } else { Tint::C(DIM) };
    let parts: Vec<char> = if on { "┏┓┗┛━┃" } else { "┌┐└┘─│" }.chars().collect();
    let (tl, tr, bl, br, hz, vt) = (parts[0], parts[1], parts[2], parts[3], parts[4], parts[5]);
    let better = spares(x, hero, sl).iter().filter(|(_, it, d)| *d > 0 && x.can_wear(it)).count();
    let mut headtxt = format!(" {} {} {}", at(c("panels", "ICON"), sl), short_slot(sl), if better > 0 { format!("↑{better} ") } else { String::new() });
    headtxt = headtxt.chars().take((size - 3).max(0) as usize).collect();
    let hl = headtxt.chars().count() as i64;
    let rep = |ch: char, n: i64| ch.to_string().repeat(n.max(0) as usize);
    let top = format!("{tl}{hz}{headtxt}{}{tr}", rep(hz, size - 3 - hl));
    let mut top_tint = vec![edge, edge];
    top_tint.extend(std::iter::repeat_n(Tint::B(TITLE, true), hl as usize));
    if better > 0 {
        let k = format!("↑{better} ").chars().count();
        let n = top_tint.len();
        for t in &mut top_tint[n.saturating_sub(k)..] {
            *t = Tint::B(GOOD, true);
        }
    }
    let top_len = top.chars().count();
    top_tint.resize(top_len.max(top_tint.len()), edge);
    let inner = size - 4;
    let (text, tint, mut foot);
    if truthy(&i) {
        let level = meta(&i).get("level").map_or(0, int);
        let lv = if level != 0 { format!("+{level}") } else { String::new() };
        let lvl = lv.chars().count() as i64;
        let name = fit(&item_name(sl, hero), inner - lvl - i64::from(lvl > 0));
        let nl = name.chars().count() as i64;
        text = ljust(&name, (inner - lvl).max(0) as usize) + &lv;
        let mut t: Vec<Tint> = (0..nl).map(|k| shine(int(&i[2]), k, nl, x.mono)).collect();
        t.extend(std::iter::repeat_n(Tint::No, (inner - lvl - nl).max(0) as usize));
        t.extend(std::iter::repeat_n(Tint::C(DIM), lvl as usize));
        tint = t;
        foot = format!(" {} · {} dòng ", x.main_text(&i), affixes(&i));
        if foot.chars().count() as i64 > size - 4 {
            foot = format!(" {} ", x.main_text(&i));
        }
        if foot.chars().count() as i64 > size - 4 {
            foot = format!(" {} ", fit(&x.main_text(&i), size - 6));
        }
    } else {
        text = ljust("— trống —", inner.max(0) as usize);
        tint = vec![Tint::C(DIM); inner.max(0) as usize];
        foot = String::new();
    }
    let mid = format!("{vt} {text} {vt}");
    let mut mid_tint = vec![edge, Tint::No];
    mid_tint.extend(tint);
    mid_tint.extend([Tint::No, edge]);
    foot = foot.chars().take((size - 3).max(0) as usize).collect();
    let fl = foot.chars().count() as i64;
    let bottom = format!("{bl}{}{foot}{hz}{br}", rep(hz, size - 3 - fl));
    let mut bottom_tint = vec![edge; (size - 2 - fl).max(0) as usize];
    bottom_tint.extend(std::iter::repeat_n(Tint::C(252), fl as usize));
    bottom_tint.extend([edge, edge]);
    vec![(top, top_tint), (mid, mid_tint), (bottom, bottom_tint)]
}

/// panels.slot_bar: the equipment grid
pub fn slot_bar(x: &Ctx, hero: i64, slot: i64, w: i64) -> Vec<Line> {
    let size = box_width(w);
    let order_of: Vec<i64> = c("engine", "ORDER").as_array().map(|a| a.iter().map(int).collect()).unwrap_or_default();
    let mut out = vec![];
    for row in (0..slots()).step_by(COLS as usize) {
        let mut lines: Vec<(String, Vec<Tint>)> = (0..3).map(|_| ("  ".to_string(), vec![Tint::No, Tint::No])).collect();
        for &sl in order_of.iter().skip(row as usize).take(COLS as usize) {
            for (n, (text, tint)) in slot_box(x, hero, sl, sl == slot, size).into_iter().enumerate() {
                lines[n].0 += &text;
                lines[n].0.push(' ');
                lines[n].1.extend(tint);
                lines[n].1.push(Tint::No);
            }
        }
        out.extend(lines.into_iter().map(|(t, c)| Line::painted(t, c)));
    }
    out
}

/// panels.slot_at: the equipment box under a click
pub fn slot_at(w: i64, x: i64, y: i64) -> Option<i64> {
    let size = box_width(w);
    let col = (x - 2).div_euclid(size + 1);
    if x < 2 || col >= COLS || (x - 2).rem_euclid(size + 1) == size {
        return None;
    }
    let k = y.div_euclid(3) * COLS + col;
    if (0..6).contains(&y) && k < slots() {
        c("engine", "ORDER").get(k as usize).map(int)
    } else {
        None
    }
}

/// panels.item_detail
fn item_detail(x: &Ctx, i: &Value, width: i64) -> Vec<String> {
    if !truthy(i) {
        return vec!["Ô trống".into()];
    }
    let m = meta(i);
    let get = |k: &str| m.get(k).map_or(0, int);
    let mut out = vec![
        fit(&format!("{}  Lv{}  +{}/30  ★{}", rarity(int(&i[2])), py(&i[4]), get("level"), get("stars")), width),
        fit(&format!("Chính   {}", x.main_text(i)), width),
    ];
    out.extend(x.details(i).iter().map(|d| fit(&format!("  • {d}"), width)));
    if let Some(l) = m.get("legend") {
        let all = c("loot", "LEGEND");
        let e = &all[int(l).rem_euclid(len_of(all) as i64) as usize];
        out.push(fit(&format!("† {}: {}", s(&e[0]), s(&e[1])), width));
    }
    let gems = m.get("gems").map(strs).unwrap_or_default();
    let extra = at(c("forge", "SETS"), get("set")) + &if gems.is_empty() { String::new() } else { format!(" · Ngọc {}", gems.join(" ")) };
    out.push(fit(&format!("Bộ {extra} · Vùng {}", at(c("engine", "ZONE"), zone_of(i))), width));
    out
}

/// panels.stat_sheet
pub fn stat_sheet(x: &Ctx, j: i64, w: i64, h: i64, page: i64) -> Vec<Line> {
    let owned = x.owned();
    let hero = owned[j.div_euclid(slots()).rem_euclid(owned.len() as i64) as usize];
    let u = x.profile(hero, None);
    let caps = c("loot", "CAPS");
    let mut rows = vec![];
    let mut stat = |label: &str, key: &str, suffix: &str, value: Option<String>| {
        let val = value.unwrap_or_else(|| py(&u[match key {
            "atk" => 1,
            "hp" => 2,
            "crit" => 4,
            "boss" => 8,
            "elem" => 19,
            "pierce" => 15,
            "drain" => 7,
            "haste" => 9,
            "guard" => 6,
            "evade" => 10,
            "block" => 16,
            "resist" => 18,
            _ => 17,
        }]));
        let cap = caps.get(key).map_or("—".to_string(), |l| format!("{}{suffix}", py(l)));
        rows.push(format!("  {}  {}   {}", ljust(label, 15), rjust(&(val + suffix), 9), rjust(&cap, 5)));
    };
    stat("ATK", "atk", "", None);
    stat("HP", "hp", "", None);
    // round(x, 2): Rust's {:.2} rounds the exact binary value, as Python does
    let speed: f64 = format!("{:.2}", field(&u, "speed")).parse().unwrap_or(0.);
    stat("Tốc đánh", "speed", "", Some(py(&json!(speed))));
    stat("Chí mạng", "crit", "%", None);
    stat("ST chí mạng", "bonus", "%", Some((150 + fi(&u, "bonus")).to_string()));
    stat("ST boss", "boss", "%", None);
    stat("ST nguyên tố", "elem", "%", None);
    stat("Xuyên giáp", "pierce", "", None);
    stat("Hút máu", "drain", "%", None);
    stat("Giảm hồi chiêu", "haste", "%", None);
    stat("Giảm sát thương", "guard", "%", None);
    stat("Né tránh", "evade", "%", None);
    stat("Chặn đòn", "block", "%", None);
    stat("Kháng", "resist", "%", None);
    stat("Hồi HP / lượt", "regen", "%", None);
    for line in [
        "—  Không có trần tổng trên bảng tướng.",
        "Hút máu tính theo sát thương thực gây ra. Máu hồi không vượt HP tối đa.",
        "Mỗi đòn cách nhau ít nhất 0,3 giây. Xuyên giáp chỉ có tác dụng đến khi giáp địch về 0.",
    ] {
        rows.extend(wrap(line, w - 4).into_iter().map(|p| format!("  {p}")));
    }
    let size = 1.max(h - 3);
    let pages = (rows.len() as i64 + size - 1).div_euclid(size);
    let page = page.rem_euclid(pages);
    let mut out = vec![format!("  {}    ·    CHỈ SỐ    {}/{pages}", hero_name(hero), page + 1), "  Chỉ số              Giá trị    Trần".to_string()];
    let first = (page * size) as usize;
    out.extend(rows[first.min(rows.len())..((page + 1) * size).min(rows.len() as i64) as usize].iter().map(|r| short(r, w - 1)));
    out.push(if pages > 1 { "  D Trang tiếp    Esc Trở lại" } else { "  Esc Trở lại" }.into());
    out.into_iter().map(Line::plain).collect()
}

/// talents.mastery_level
fn mastery_level(xp: f64) -> i64 {
    30.min((xp / 40.).sqrt() as i64)
}

/// panels.card: the hero card
pub fn card(x: &Ctx, j: i64, w: i64, h: i64, pick: i64) -> Vec<Line> {
    let g = x.g;
    let owned = x.owned();
    let hero = owned[j.div_euclid(slots()).rem_euclid(owned.len() as i64) as usize];
    let slot = j.rem_euclid(slots());
    let u = x.profile(hero, None);
    let role = if x.team().contains(&hero) { "Ra trận" } else { "Dự bị" };
    let max_stars = int(c("events", "MAX_STARS"));
    let stars_n = int(&g["stars"][hero as usize]);
    let stars = "★".repeat(stars_n.max(0) as usize) + &"☆".repeat((max_stars - stars_n).max(0) as usize);
    let shard = format!(
        "Mảnh {}/{}{}",
        py(&g["shards"][hero as usize]),
        py(c("events", "SHARDS")),
        if truthy(&x.call("can_star", &[json!(hero)])) { " · S nâng sao" } else { "" }
    );
    let mut tabs = "  TƯỚNG ".to_string();
    let mut spans = vec![];
    let mut cx = 8i64;
    for (n, &k) in owned.iter().enumerate() {
        let name = if k == hero { format!("[{}]", hero_name(k)) } else { format!(" {} ", hero_name(k)) };
        let len = name.chars().count() as i64;
        spans.push((cx, cx + len, n as i64));
        tabs += &name;
        tabs.push(' ');
        cx += len + 1;
    }
    tabs += "  T đổi";
    let tl = tabs.chars().count();
    let mut tint = vec![Tint::No; 2];
    tint.extend([Tint::B(TITLE, true); 5]);
    tint.resize(tl, Tint::No);
    for &(a, b, n) in &spans {
        let k = owned[n as usize];
        for t in &mut tint[a as usize..(b as usize).min(tl)] {
            *t = if k == hero { Tint::B(HERO_TINT[k as usize], true) } else { Tint::C(DIM) };
        }
    }
    LIST.with(|l| l.borrow_mut().tabs = spans.clone());
    let frame = g.get("frame").and_then(Value::as_str).unwrap_or("");
    let frames = c("events", "FRAMES");
    let framed = match frames.get(frame) {
        Some(p) => format!("{}{}{}", s(&p[0]), hero_name(hero).to_uppercase(), s(&p[1])),
        None => hero_name(hero).to_uppercase(),
    };
    let mut lines = vec![
        Line::painted(tabs, tint),
        Line::plain(format!("  {framed}  ·  {}  ·  Lv{}  ·  {stars}  ·  {role}  ·  {shard}", at(c("engine", "ROLE"), hero), x.level(hero))),
    ];
    let pct = num(&x.call("xp_progress", &[json!(hero)]));
    let skin = super::game::appearance(g, hero);
    let look = match skin {
        Some(sk) => s(&c("events", "SKINS")[sk as usize]["name"]),
        None => "Mặc định".into(),
    };
    let pet_k = int(&g["pet"]);
    let pet = if pet_k >= 0 { s(&x.call("pet_name", &[json!(pet_k)])) } else { "—".into() };
    let mastery = mastery_level(num(&g["mastery"][hero as usize]));
    let f = |n: i64| if n < 100000 { commas(n) } else { number(n as f64) };
    let mut info = vec![
        format!("ATK {}    HP {}    LC {}    EXP {}%", f(fi(&u, "atk")), f(fi(&u, "hp")), f(Ctx::cp(&u)), (pct * 100.) as i64),
        format!("Hút máu {}%    Tốc {:.2}    Chí mạng {}%    ST boss +{}%", py(&u[7]), field(&u, "speed"), py(&u[4]), py(&u[8])),
        format!("Giảm ST {}%    Né {}%    Chặn {}%    Kháng {}%    Hồi HP {}%", py(&u[6]), py(&u[10]), py(&u[16]), py(&u[18]), py(&u[17])),
        format!(
            "{} +{}%    VK Lv{mastery}/30    Đột phá {}/3    Điểm KN {}",
            at(c("arena", "ELEMENTS"), fi(&u, "element")),
            py(&u[19]),
            py(&g["breaks"][hero as usize]),
            py(&x.call("kit_free", &[json!(hero)]))
        ),
    ];
    if h >= 21 {
        let acts: Vec<String> = u[22].as_array().map(|a| a.iter().map(|v| s(&v[0])).collect()).unwrap_or_default();
        info.push(format!("Chiêu   {}    ·    Giảm hồi chiêu {}%", if acts.is_empty() { "—".into() } else { acts.join(", ") }, py(&u[9])));
        let title = g.get("title").filter(|t| truthy(t)).map_or("—".to_string(), s);
        info.push(format!("Skin {look}   ·   Danh hiệu {title}   ·   Thú {pet}"));
    }
    let mut zones: Vec<(i64, i64)> = vec![];
    for i in g["gear"][hero as usize].as_array().cloned().unwrap_or_default() {
        if truthy(&i) {
            let z = zone_of(&i);
            match zones.iter_mut().find(|e| e.0 == z) {
                Some(e) => e.1 += 1,
                None => zones.push((z, 1)),
            }
        }
    }
    zones.sort_by_key(|e| -e.1);
    if let Some(&(z, n)) = zones.first() {
        if n >= 2 && h >= 22 {
            let stat = s(&c("panels", "STAT_NAME")[s(&c("loot", "ZONE_STAT")[z as usize])]);
            info.push(format!("Bộ {} {n}/8    ·    4 món +6% ATK/HP    6 món +10% {stat}    8 món +25%", at(c("engine", "ZONE"), z)));
        }
    }
    if g.get("_hd").is_some_and(truthy) {
        let left = w - 2 * info.len() as i64 - 3;
        let mut stats: Vec<Line> = info.iter().map(|st| Line { dots_area: true, ..Line::painted(format!("  {}", fit(st, left - 3)), vec![]) }).collect();
        let colors_fix = |l: &mut Line| l.colors = Some(vec![Tint::No; l.len()]);
        for l in &mut stats {
            colors_fix(l);
        }
        let gear = afk_core::mobile::sprite_gear(g, hero).unwrap_or(json!({}));
        if let Some(first) = stats.first_mut() {
            first.dots = Some(json!({
                "wardrobeLeft": left,
                "clock": pyround(x.mono * 1000.),
                "portrait": {"hero": hero, "pet": null, "evolved": false, "look": {"skin": skin, "equipment": gear}},
            }));
        }
        lines.extend(stats);
    } else if !g.get("_classic").is_some_and(truthy) && hero < super::game::form_heroes() {
        let size = 14.min(2 * info.len() as i64);
        let rows = super::chibi::portrait(hero, skin, 0., size as usize, &super::chibi::equipment(g, hero), false);
        for ((text, tints), stat) in rows.iter().zip(&info) {
            let line = format!("  {text}  {}", fit(stat, w - size - 6));
            let mut colors = vec![Tint::No, Tint::No];
            colors.extend(tints.iter().copied());
            colors.resize(line.chars().count(), Tint::No);
            lines.push(Line::painted(line, colors));
        }
    } else {
        let (art, _) = super::battle_view::look(g, hero);
        for (k, text) in info.iter().enumerate() {
            lines.push(Line::plain(format!("  {}   {}", ljust(art.get(k).map_or("", String::as_str), 7), fit(text, w - 14))));
        }
    }
    lines.extend(slot_bar(x, hero, slot, w));
    let i = x.gear(hero, slot);
    let found = spares(x, hero, slot);
    let pick = 0.max(pick.min(found.len() as i64 - 1));
    let col = 22.max((w - 8) * 3 / 10);
    let list_w = w - 2 * col - 8;
    let mut worn = vec![format!("ĐANG MẶC · {}", short_slot(slot).to_uppercase())];
    worn.extend(item_detail(x, &i, col));
    let picked = if found.is_empty() {
        vec!["MÓN CHỌN".to_string(), "Túi không có món".into(), "cho ô này".into()]
    } else {
        let (_, chosen, delta) = &found[pick as usize];
        let worn_lines: Vec<String> = if truthy(&i) && len_of(&i) > 5 { i[5].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default() } else { vec![] };
        let mut detail = item_detail(x, chosen, col);
        if len_of(chosen) > 5 {
            for (n, k) in chosen[5].as_object().cloned().unwrap_or_default().keys().enumerate() {
                if !worn_lines.contains(k) && n + 2 < detail.len() {
                    detail[n + 2] = fit(&detail[n + 2].replacen("  • ", "  + ", 1), col);
                }
            }
        }
        let mut state = lock(x, chosen);
        if state.is_empty() {
            state = format!("LC {} nếu mặc", signed(*delta));
        }
        let mut p = vec![format!("MÓN CHỌN · {}/{}", pick + 1, found.len())];
        p.extend(detail);
        p.push(fit(&state, col));
        p
    };
    let room = 1.max(h - lines.len() as i64 - 2);
    let shown: Vec<i64> = window(found.len() as i64, pick, room).collect();
    let mut right = vec![format!("ĐỒ DƯ · {} món", found.len())];
    LIST.with(|l| {
        let mut l = l.borrow_mut();
        l.row = Some(lines.len() as i64 + 1);
        l.col = 2 * col + 8;
        l.first = shown.first().copied().unwrap_or(0);
        l.hero = hero;
        l.slot = slot;
    });
    for &n in &shown {
        let (_, it, delta) = &found[n as usize];
        let mark = if !x.can_wear(it) {
            "×"
        } else if *delta > 0 {
            "↑"
        } else {
            " "
        };
        let note = if mark == "×" { format!("Lv{}", py(&it[4])) } else { signed(*delta) };
        right.push(format!(
            "{}{}",
            if n == pick { "›" } else { " " },
            fit(&format!("{mark} {} Lv{} {}d {note}", ljust(&rarity(int(&it[2])), 11), ljust(&py(&it[4]), 3), affixes(it)), list_w)
        ));
    }
    let room = 0.max(h - lines.len() as i64 - 1);
    for k in 0..room as usize {
        let a = worn.get(k).map_or("", String::as_str);
        let b = picked.get(k).map_or("", String::as_str);
        let cc = fit(right.get(k).map_or("", String::as_str), 1.max(w - 2 * col - 9));
        let text = format!("  {} │ {} │ {cc}", ljust(&fit(a, col), col as usize), ljust(&fit(b, col), col as usize));
        if k == 0 {
            let mut t = vec![Tint::No; 2];
            t.extend(vec![Tint::B(TITLE, true); col as usize]);
            t.extend([Tint::No; 3]);
            t.extend(vec![Tint::B(TITLE, true); col as usize]);
            t.extend([Tint::No; 3]);
            t.extend(vec![Tint::B(TITLE, true); cc.chars().count()]);
            lines.push(Line::painted(text, t));
        } else {
            lines.push(Line::plain(text));
        }
    }
    let foot = if w >= 95 {
        "  ? Chỉ số   ←→ Ô   ↑↓ Món   Enter Mặc   E Tự mặc   T Tướng   U Rèn   K Chiêu   S Sao   D Đội"
    } else {
        "  ? Chỉ số   ←→ Ô   ↑↓ Món   Enter Mặc   T Tướng   U Rèn   K Kỹ năng"
    };
    let mut out = head(&lines, h - 1);
    out.push(Line::plain(fit(foot, w - 1)));
    out
}

/// panels.forge_view
pub fn forge_view(x: &Ctx, item: &Value, j: i64, w: i64, h: i64) -> Vec<Line> {
    let _ = w;
    let g = x.g;
    let m = meta(item);
    let get = |k: &str| m.get(k).map_or(0, int);
    let (hero, slot, r) = (int(&item[0]), int(&item[1]), int(&item[2]));
    let options = strs(&x.call("forge_options", std::slice::from_ref(item)));
    let mut lines = vec![
        format!("  RÈN  ·  {}  ·  {}", item_name(slot, hero), hero_name(hero)),
        format!(
            "  {}  Lv{}   {}   +{}/30   ★{}/5   {}{}",
            rarity(r),
            py(&item[4]),
            main_stat(x, item),
            get("level"),
            get("stars"),
            at(c("forge", "SETS"), get("set")),
            if m.get("locked").is_some_and(truthy) { "   KHÓA" } else { "" }
        ),
        if len_of(item) > 5 { format!("  {}", x.details(item).join(" · ")) } else { String::new() },
        format!("  Ngọc: {}      Bụi {}", { let gems = m.get("gems").map(strs).unwrap_or_default(); if gems.is_empty() { "—".to_string() } else { gems.join(" ") } }, py(&g["dust"])),
        format!(
            "  Đá: {}",
            strs(c("forge", "STONES"))
                .iter()
                .zip(x.stones())
                .enumerate()
                .map(|(k, (name, n))| format!("{} {} {n}", at(c("forge", "STONE_ICON"), k as i64), name.strip_prefix("Đá ").unwrap_or(name)))
                .collect::<Vec<_>>()
                .join("   ")
        ),
        String::new(),
        format!("  {}{}", ljust("THAO TÁC", 46), rjust("CHI PHÍ", 18)),
    ];
    let kinds = ["đá đổi", "đá khóa", "đá thăng", "đá tinh"];
    let stones = x.stones();
    let dust = int(&g["dust"]);
    let mut rows = vec![];
    for text in &options {
        let (name, cost) = if text.contains(" • ") {
            let p = text.rfind(" • ").unwrap();
            (&text[..p], &text[p + " • ".len()..])
        } else {
            match text.find("   ") {
                Some(p) => (&text[..p], &text[p + 3..]),
                None => (text.as_str(), ""),
            }
        };
        let price = cost.trim().replace("dùng 1 bản trùng trong túi", "1 bản trùng");
        let mut short_of = "";
        if let Some(n) = kinds.iter().position(|k| price.contains(k)) {
            if stones[n] == 0 && !(n == 0 && dust >= int(c("forge", "REROLL_DUST"))) {
                short_of = "  (thiếu đá)";
            }
        } else if price.chars().next().is_some_and(|ch| ch.is_ascii_digit()) && price.split_whitespace().next().and_then(|v| v.parse::<i64>().ok()).is_some_and(|v| v > dust) {
            short_of = "  (thiếu bụi)";
        }
        rows.push(format!("{}{}{short_of}", ljust(name.trim(), 46), rjust(&price, 18)));
    }
    for k in window(rows.len() as i64, j, 1.max(h - lines.len() as i64 - 1)) {
        lines.push(format!("{}{}", if k == j { " › " } else { "   " }, rows[k as usize]));
    }
    lines.push("  ↑↓ Chọn  Enter Làm  Esc Về  ·  Đá rơi khi đi ải và từ boss".into());
    lines.into_iter().map(Line::plain).collect()
}

const PAGES: [(&str, &str); 9] = [
    ("c", "Chiến lợi phẩm"),
    ("h", "Đội hình"),
    ("i", "Kho rương"),
    ("g", "Trang bị"),
    ("r", "Phù văn"),
    ("f", "Chọn nơi farm"),
    ("?", "AFK.sh · Phím tắt"),
    ("l", "Nhật ký"),
    ("o", "Mở rương"),
];

const HELP: [&str; 36] = [
    "BẮT ĐẦU",
    "  I → 3 → E   mở hết rương rồi tự mặc đồ tốt nhất",
    "  C           nhận rương tích được khi vắng (vàng, EXP tự vào ví)",
    "  H → P       đột phá khi tướng dừng ở Lv10, 20, 30 …",
    "  M           mọi hoạt động · ● có việc  ✓ xong  × khóa",
    "  K → P xem chiêu · K → T phòng tập · Y đổi hiệu ứng",
    "  Tủ đồ: P thử, X đổi dáng, T bộ đội · Thú: P xem tiến hóa",
    "TRẬN ĐẤU",
    "  J ẩn/hiện trận, giữ menu · V một dòng · B đánh boss ngay",
    "  A bật/tắt tự vượt ải · F chọn ải farm",
    "  Boss cần ⚷ chìa: rơi từ quái thường ở chính ải boss",
    "  Thua boss: tự farm, M → Trận thua xem lý do",
    "  Thử thách: Enter bỏ qua · F tua · R xem lại",
    "KHO & TRANG BỊ (I hoặc G)",
    "  1 / 2 / 3 mở 1 / 10 / hết rương · E tự mặc · S phân giải",
    "  A cài tự phân giải · T lọc · F ghép 3 món · K ghép chìa",
    "  Enter xem so sánh · U rèn: cường hóa, sao, ngọc, thăng phẩm,",
    "    đổi / khắc / tinh luyện dòng, khảm Rune",
    "  Cấp đồ theo bậc 0, 10, 25, 50, 75 … · Thần thoại chỉ từ thăng/ghép",
    "ĐỘI (H)",
    "  ↑↓ chọn · Enter +1 cấp · X tối đa · 1–3 xếp đội",
    "  P đột phá · S tăng sao · D đồ đang mặc · K kỹ năng · R phù văn",
    "  Kỹ năng: Enter học/nâng · L lắp/tháo · 1–4 chọn nhánh",
    "MẠNH LÊN (M)",
    "  Đột phá: vàng, Huy hiệu (đúng sao độ khó), Tinh chất và mảnh ở Lv50/100/150",
    "  Lv200: phá ải 100 rồi trùng sinh bằng Hồn Tinh (M → Boss ải 100)",
    "  Rune: khảm vào lỗ đồ (0–4 lỗ theo phẩm), cường hóa tới +10",
    "  Hầm ngục: Hầm Rune và Đền Huy hiệu, 10 tầng, 10 vé mỗi ngày, ←→ đổi hầm",
    "HÔM NAY & SỔ TAY (M)",
    "  Boss ngày theo thứ cho Tinh chất · Tháp theo mùa 14 ngày",
    "  Thành tựu mở tướng · Vòng quay và Cửa hàng xu: skin, thú, Lyra/Vex",
    "  Tủ đồ, Thú, Danh hiệu, Thành tựu, Sưu tập · afk gallery xem hình",
    "KHÁC",
    "  F5 lưu ngay và đồng bộ nếu bật cloud · Q lưu và thoát",
    "  L nhật ký · chuột hoặc Tab chọn nút rồi Enter",
    "",
];

/// ui.menu: (rows, footer) of the plain pages
pub fn menu(x: &Ctx, m: &str, j: i64, results: &[Value], window_n: i64) -> (Vec<String>, String) {
    let g = x.g;
    let mut rows: Vec<String> = vec![];
    let mut footer = "↑↓ chọn   Enter xác nhận   Esc trở lại".to_string();
    let p = &g["pending"];
    let offline = 12 + int(&g["runes"][3]);
    match m {
        "c" => {
            rows = vec![
                format!("Thời gian   {}    •    {} quái", duration(num(&p["seconds"])), py(&p["kills"])),
                format!("Rương       +{}", loot_count(p)),
                String::new(),
                "Vàng và EXP đã tự vào ví.".into(),
                "Enter nhận rương → Kho".into(),
            ];
            footer = format!("Offline tối đa {offline}h   Esc quay lại");
        }
        "h" => {
            let owned = x.owned();
            let team = x.team();
            for &i in &owned {
                let u = x.profile(i, None);
                let mark = team.iter().position(|&t| t == i).map_or("·".to_string(), |p| (p + 1).to_string());
                rows.push(format!(
                    "{mark} {} LC {}  Lv{}  {} {} ATK  {} HP",
                    ljust(&hero_name(i), 5),
                    rjust(&Ctx::cp(&u).to_string(), 5),
                    rjust(&x.level(i).to_string(), 3),
                    ljust(&at(c("engine", "ROLE"), i), 8),
                    fi(&u, "atk"),
                    fi(&u, "hp")
                ));
            }
            let sel = owned[j as usize];
            let cost = x.call("cost", &[json!(sel)]);
            rows.extend([String::new(), at(c("engine", "TRAIT"), sel), format!("Nâng 1 cấp   {}G   {} EXP", py(&cost[0]), py(&cost[1]))]);
            for (n, i) in g["gear"][sel as usize].as_array().cloned().unwrap_or_default().iter().enumerate() {
                rows.push(if truthy(i) { x.label(i) } else { format!("{}   —", at(c("engine", "SLOT"), n as i64)) });
            }
            rows.push("Chọn tướng, bấm 1/2/3 để đổi vào vị trí đó.".into());
            footer = "K kỹ năng   D xem đồ   ↑↓ tướng   Enter +1   X tối đa   1–3 đổi".into();
        }
        "i" => {
            let mut counts = [0i64; 5];
            for (k, n) in g["chests"].as_object().cloned().unwrap_or_default() {
                let r: usize = k.split(':').nth(1).and_then(|v| v.parse().ok()).unwrap_or(0);
                counts[r] += int(&n);
            }
            rows = strs(c("engine", "CHEST")).iter().zip(counts).map(|(n, k)| format!("Rương {}  ×{k}", ljust(n, 10))).collect();
            rows.extend([
                String::new(),
                format!("Túi  {} món   •   {} bụi", x.bag().len(), py(&g["dust"])),
                "Mở rương hiếm trước. C nhận rương AFK.".into(),
                "1 mở một   2 mở mười   3 mở hết".into(),
                "G xem đồ   E mặc tốt nhất   S phân giải".into(),
            ]);
            footer = "Enter mở 10   G trang bị   Esc trở lại".into();
        }
        "g" | "o" => {
            let bag = x.bag();
            let items: &[Value] = if m == "g" { bag } else { results };
            let start = 0.max(j - window_n) as usize;
            let end = ((j + window_n + 1).max(0) as usize).min(items.len());
            rows = items[start.min(end)..end].iter().map(|i| format!("{}{}", if x.better(i) { "↑ " } else { "  " }, x.label(i))).collect();
            if rows.is_empty() {
                rows = vec!["Túi trống • I mở rương".into()];
            }
            footer = format!("{}E mặc tốt nhất   S phân giải   Esc", if m == "g" { "Enter mặc   " } else { "G xem túi   " });
        }
        "r" => {
            let stages = c("engine", "RUNE_STAGES");
            let cap = len_of(stages) as i64;
            let reach = int(&g["record"]).max(int(&g["best"]) + int(&g["difficulty"]) * 100 + int(&g["depth"]) * 100);
            for (name, n) in strs(c("engine", "RUNES")).iter().zip(g["runes"].as_array().cloned().unwrap_or_default()) {
                let n = int(&n);
                let mut cost = "MAX".to_string();
                if n < cap {
                    cost = format!("{} bụi", commas(6 * (n + 1) + 4 * n * n));
                    let stage = int(&stages[n as usize]);
                    if reach < stage {
                        cost += &format!(" · cần qua ải {stage}");
                    }
                }
                rows.push(format!("{} {}/{cap}   {cost}", ljust(name, 15), rjust(&n.to_string(), 2)));
            }
            let each = ["12% vàng", "12% EXP", "10% xác suất rương", "1 giờ offline", "6% ATK và HP"];
            rows.extend([
                String::new(),
                format!("Mỗi cấp tăng {}", each[j as usize]),
                format!("Kho bụi   {}", py(&g["dust"])),
                "Cộng chung cho cả đội và giữ mãi, mua bằng bụi. Không gắn với tướng nào.".into(),
            ]);
            footer = "↑↓ chọn   Enter nâng   Esc".into();
        }
        "f" => {
            let pr = int(&g["priority"]);
            rows = strs(c("engine", "PRIORITY")).iter().enumerate().map(|(i, v)| format!("{}{v}", if pr == i as i64 { "◆ " } else { "  " })).collect();
            rows.extend([String::new(), "Ải     Vàng/phút   EXP/phút   Rương/phút".into()]);
            let stage = int(&g["stage"]);
            let mut all: Vec<i64> = (1..=int(&g["frontier"])).collect();
            all.sort_by_key(|s| (s - stage).abs());
            for st in all.into_iter().take(6) {
                let [a, b, cc] = x.calc.rates(g, st);
                rows.push(format!("{}   {:>9.0}   {:>8.0}   {:>8.2}{}", rjust(&st.to_string(), 3), a, b, cc, if st == stage { "   ←" } else { "" }));
            }
            footer = "Enter áp dụng sau boss   A tự vượt   Esc".into();
        }
        "l" => {
            let history = g["history"].as_array().cloned().unwrap_or_default();
            rows = history.iter().rev().take(10).map(|e| { let n = int(&e[1]); format!("{}{}", s(&e[0]), if n > 1 { format!(" ×{n}") } else { String::new() }) }).collect();
            if rows.is_empty() {
                rows = g["log"].as_array().cloned().unwrap_or_default().iter().rev().take(10).map(s).collect();
            }
            rows.push(format!("Tổng quái   {}", commas(int(&g["kills"]))));
            footer = "↑↓ lịch sử gần nhất  Esc".into();
        }
        "?" => {
            rows = HELP[..35].iter().map(|v| v.to_string()).collect();
            rows.push(format!("  Đóng game vẫn tích thưởng, tối đa {offline}h kể từ lần lưu cuối."));
            rows.push("  LC = lực chiến · ↑ mạnh hơn · × chưa đủ cấp".into());
            footer = "↑↓ cuộn  Esc trở lại".into();
        }
        _ => {}
    }
    (rows, footer)
}

/// engine.owned: the sorted roster
pub fn owned_of(g: &Map<String, Value>) -> Vec<i64> {
    let mut o: Vec<i64> = g["owned"].as_array().map(|a| a.iter().map(int).collect()).unwrap_or_default();
    o.sort_unstable();
    o
}

/// ui.panel: the page for key m
#[allow(clippy::too_many_arguments)]
pub fn panel(x: &Ctx, m: &str, j: i64, results: &[Value], w: i64, h: i64, detail: bool, scroll: i64) -> Vec<Line> {
    let g = x.g;
    match m {
        "h" => return team(x, j, w, h),
        "i" => return chests(x, w, h, j),
        "worn" => return card(x, j, w, h, scroll),
        "g" | "o" if if m == "g" { !x.bag().is_empty() } else { !results.is_empty() } => return gear(x, m, j, results, w, h, detail, scroll),
        _ => {}
    }
    let (mut rows, footer) = menu(x, m, j, results, h);
    let mut j = j;
    if m == "o" || m == "g" {
        j = j.min(h);
    }
    let mut title = PAGES.iter().find(|p| p.0 == m).map_or("", |p| p.1).to_string();
    if m == "o" {
        title += &format!(" ×{}", results.len());
    }
    if m == "g" {
        title += &format!(" ×{}", x.bag().len());
    }
    let header = format!(" {title}   {}G   {} EXP   {} bụi", number(num(&g["gold"])), number(num(&g["xp"])), number(num(&g["dust"])));
    let size = h - 3;
    let mut start = 0.max(j - size.div_euclid(2)).min(0.max(rows.len() as i64 - size));
    if m == "c" && size < rows.len() as i64 {
        rows = vec![format!("+{} rương", loot_count(&g["pending"])), "Enter nhận vào Kho".into()];
    }
    if m == "i" && size < rows.len() as i64 {
        rows = vec![
            format!("{} rương   {} món", super::screens::loot_g(g), x.bag().len()),
            "1 mở 1   2 mở 10   3 mở hết".into(),
            "G túi   E mặc   S phân giải".into(),
        ];
    }
    if m == "f" && size < 5 {
        rows = vec![rows[j as usize].clone()];
        j = 0;
        start = 0;
    }
    if m == "r" && size < rows.len() as i64 {
        let mut r = vec![rows[j as usize].clone()];
        r.extend(rows[6..].iter().cloned());
        rows = r;
        j = 0;
        start = 0;
    }
    let mut out = vec![Line::plain(header)];
    for (i, line) in rows.iter().enumerate() {
        let i = i as i64;
        if start <= i && i < start + size {
            out.push(Line::plain(format!("{}{line}", if i == j && ["h", "g", "o", "r", "f"].contains(&m) { " › " } else { "   " })));
        }
    }
    out.push(Line::plain(format!(" {footer}")));
    out
}
