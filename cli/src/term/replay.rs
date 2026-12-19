//! replay.py: read-only playback of completed activities. Never runs a fight or awards loot.
use super::battle_view::{bar, effect};
use super::fight::Fight;
use super::game::{boss_name, hero, ljust};
use super::screens::Calc;
use super::text::{commas, wrap_indent, Line};
use super::{bigscene, truthy, Tint};
use serde_json::{json, Map, Value};

/// format(x, ">{n},.1f")
fn fixed1(x: f64, n: usize) -> String {
    let s = format!("{:.1}", x.abs());
    let (int_part, frac) = s.split_once('.').unwrap();
    let mut out = commas(int_part.parse::<i64>().unwrap_or(0));
    if x < 0. && s.chars().any(|c| c.is_ascii_digit() && c != '0') {
        out.insert(0, '-');
    }
    super::game::rjust(&format!("{out}.{frac}"), n)
}

fn sum(v: &[i64]) -> i64 {
    v.iter().sum()
}

/// replay.report: advice and the damage table of a finished fight
pub fn report(a: &Fight) -> Vec<String> {
    let frames = &a.frames;
    let mut rows = vec![];
    let mut losses: Vec<(f64, String)> = vec![];
    for (i, u) in a.team.iter().enumerate() {
        if u.blank() {
            continue;
        }
        let i = i as i64;
        let dealt: i64 = frames.iter().filter(|f| f.actor == i).flat_map(|f| f.hits.iter()).filter(|h| h.0 >= 3 && h.1 < 0).map(|h| -h.1).sum();
        let taken: i64 = frames.iter().flat_map(|f| f.hits.iter()).filter(|h| h.0 == i && h.1 < 0).map(|h| -h.1).sum();
        let healed: i64 = frames.iter().filter(|f| f.actor == i).flat_map(|f| f.hits.iter()).filter(|h| h.0 < 3 && h.1 > 0).map(|h| h.1).sum();
        let death = frames.iter().find(|f| f.hp[i as usize] == 0).map(|f| f.at);
        if let Some(d) = death {
            losses.push((d, hero(u.hero)));
        }
        let state = match death {
            Some(d) => format!("gục {d:.1}s"),
            None => format!("{} HP", frames.last().map_or(0, |f| f.hp[i as usize])),
        };
        rows.push(format!(
            "{}  {}  {}  {}  {}  {state}",
            ljust(&hero(u.hero), 6),
            fixed1(dealt as f64 / a.duration, 8),
            super::game::rjust(&commas(dealt), 9),
            super::game::rjust(&commas(taken), 9),
            super::game::rjust(&commas(healed), 9),
        ));
    }
    let advice = if a.win {
        "R xem lại diễn biến · AFK vẫn chạy".to_string()
    } else if a.reason == "Hết giờ" {
        "Hết giờ · Thử tăng ATK hoặc tốc đánh.".into()
    } else if let Some((at, who)) = losses.iter().min_by(|x, y| x.0.total_cmp(&y.0).then_with(|| x.1.cmp(&y.1))) {
        format!("{who} gục lúc {at:.1}s · Thử tăng HP hoặc giảm sát thương nhận.")
    } else {
        a.reason.clone()
    };
    let mut out = vec![advice, String::new(), "Tướng        DPS        Gây       Nhận        Hồi  Cuối trận".into()];
    out.extend(rows);
    out
}

/// One fight of a replay: (name, stage, boss, fight, foe key)
pub type Battle = (String, i64, bool, Fight, Option<String>);

/// replay.Replay
pub struct Replay {
    pub battles: Vec<Battle>,
    pub message: String,
    pub source: String,
    pub party: Map<String, Value>,
    pub start: f64,
    pub speed: f64,
    pub prizes: Vec<String>,
    pub done: bool,
    pub index: usize,
    pub next_floor: i64,
    pub auto: bool,
    pub deadline: f64,
}

const COUNTERS: [&str; 10] = [
    "Đổi thế đánh nếu thiếu sát thương.",
    "Gai phản đòn · Thử tăng kháng hoặc hút máu.",
    "Đòn mạnh · Thử Phòng thủ để tuyến trước trụ lâu hơn.",
    "Thiêu đốt cả đội · Tăng kháng hoặc thử Đột kích kết thúc sớm.",
    "Địa chấn sau 6s · Dùng Phòng thủ hoặc xếp tướng nhiều HP hàng trước.",
    "Bóng ma né đòn · Tăng tốc đánh hoặc chọn chiêu nhiều đòn.",
    "Giáp dày · Dùng xuyên giáp hoặc phối hợp Lửa và Sét.",
    "Boss hút máu · Tăng né tránh và giảm sát thương nhận.",
    "Băng giá · Kháng giúp giảm hiệu ứng chậm.",
    "Bão lửa sau 10s · Thử Đột kích để dồn sát thương.",
];

impl Replay {
    #[allow(clippy::too_many_arguments)]
    pub fn new(battles: Vec<Battle>, message: &str, source: &str, party: Map<String, Value>, start: f64, speed: f64, prizes: Vec<String>, done: bool) -> Replay {
        Replay { battles, message: message.into(), source: source.into(), party, start, speed, prizes, done, index: 0, next_floor: 0, auto: false, deadline: 0. }
    }

    pub fn restart(&mut self, now: f64) {
        self.start = now;
        self.index = 0;
        self.done = false;
    }

    /// Replay.render at monotonic time now
    pub fn render(&mut self, calc: &Calc, now: f64, w: i64, h: i64) -> Vec<Line> {
        while !self.done {
            let (name, stage, boss, a, key) = &self.battles[self.index];
            let elapsed = (now - self.start) * self.speed;
            if elapsed < a.duration {
                let recent = a.frames.iter().filter(|f| f.at <= elapsed).count().max(1);
                let f = &a.frames[recent - 1];
                let who = if f.actor < 0 {
                    "Tiếp cận".to_string()
                } else if f.actor < 3 {
                    hero(a.team[f.actor as usize].hero)
                } else {
                    "Địch".into()
                };
                let foe = if self.source == "mirror" {
                    "Bản sao".to_string()
                } else if let Some(k) = key {
                    super::foes::name(k)
                } else if *boss {
                    boss_name(*stage)
                } else {
                    format!("Quái ×{}", f.mobs.iter().filter(|&&v| v != 0).count())
                };
                let mut lines = vec![
                    Line::plain(format!(" {name} · {foe} · {elapsed:.1}s")),
                    Line::plain(format!(" Đội {} HP   Địch {} HP", commas(sum(&f.hp)), commas(sum(&f.mobs)))),
                ];
                if h >= 12 && w >= 56 && self.source != "mirror" {
                    let mut state = self.party.clone();
                    state.insert("stage".into(), json!(stage));
                    state.insert("boss".into(), json!(boss));
                    state.insert("elapsed".into(), json!(elapsed));
                    state.insert("_foe".into(), json!(key));
                    let classic = state.get("_classic").is_some_and(truthy);
                    if (h >= 30 && w >= 100) || (h >= 20 && w >= 80 && !classic) {
                        lines.extend(scene_lines(calc, &state, a, recent, w, self.speed, now, h));
                    } else {
                        lines.extend(super::battle_view::scene(&state, a, f, recent, w, self.speed, now).into_iter().map(|(t, c)| Line::painted(t, c)));
                    }
                } else if self.source == "mirror" && h >= 9 {
                    for (i, u) in a.team.iter().enumerate() {
                        if !u.blank() {
                            lines.push(Line::plain(format!(" {}  {} HP   ↔   Bản sao {} HP", hero(u.hero), f.hp[i], f.mobs[i])));
                        }
                    }
                }
                let warning = &a.raw["warning"];
                let at = super::num(&warning[0]);
                if truthy(warning) && at - 3. <= elapsed && elapsed < at {
                    lines.push(Line::plain(format!(" ! {} sau {:.1}s", warning[1].as_str().unwrap_or(""), at - elapsed)));
                } else {
                    lines.push(Line::plain(format!(" {who}  {}  {}", f.skill, effect(f))));
                }
                if h > lines.len() as i64 + 1 {
                    lines.push(Line::plain(format!(" {}    {}", bar(sum(&f.hp), a.hp, 12), bar(sum(&f.mobs), a.enemy, 12))));
                }
                lines.push(Line::plain(" Enter bỏ qua  F tua  Esc kết quả"));
                return lines;
            }
            if self.index + 1 == self.battles.len() {
                self.done = true;
            } else {
                self.start += a.duration / self.speed;
                self.index += 1;
            }
        }
        let (name, stage, _, a, _) = self.battles.last().unwrap();
        let status = if a.win { "THẮNG" } else { "THUA" };
        let left = a.frames.last().map_or(0, |f| sum(&f.mobs));
        let heading = format!(" {status} · {name} · {:.1}s", a.duration);
        let mut detail = if a.win { self.message.clone() } else { format!("{} · Địch còn {} HP", a.reason, commas(left)) };
        if self.source == "ruins" && !a.win {
            detail += " · Mất buff";
        }
        let mut footer = if self.prizes.is_empty() { " Enter về  R xem lại  H đội  I kho".to_string() } else { " Enter xem quà  R xem lại  Esc về".into() };
        if self.next_floor != 0 {
            if self.auto && self.deadline == 0. {
                self.deadline = now + 1.2;
            }
            let auto = if self.auto { "Dừng" } else { "Tự đánh" };
            footer = format!(" [N] Đi tiếp {}  [A] {auto}  Esc về", self.next_floor);
            if footer.chars().count() as i64 + 13 < w {
                footer += "  R xem lại";
            }
        }
        let mut info = report(a);
        if self.source == "rush" {
            info.insert(1, self.message.clone());
        }
        if self.battles.len() > 1 {
            info.push(format!("Chuỗi {}", self.battles.iter().map(|b| format!("{:.1}s", b.3.duration)).collect::<Vec<_>>().join(" · ")));
        }
        if !a.win && self.source == "tower" {
            info.insert(1, COUNTERS[(stage - 1).rem_euclid(10) as usize].into());
            info.push("Cùng đội và chiến thuật sẽ cho cùng kết quả. M → Chiến thuật để chỉnh đội.".into());
        }
        let mut body = vec![];
        for line in std::iter::once(&detail).chain(info.iter()) {
            let parts = wrap_indent(&format!("• {line}"), w - 3, "  ");
            if parts.is_empty() {
                body.push(String::new());
            } else {
                body.extend(parts);
            }
        }
        let mut out = vec![Line::plain(heading)];
        out.extend(body.iter().take((h - 2).max(0) as usize).map(|l| Line::plain(format!(" {l}"))));
        out.push(Line::plain(footer));
        out
    }
}

/// bigscene.scene as lines; the HD renderer draws over blank rows
#[allow(clippy::too_many_arguments)]
pub fn scene_lines(calc: &Calc, g: &Map<String, Value>, a: &Fight, recent: usize, w: i64, speed: f64, now: f64, height: i64) -> Vec<Line> {
    let f = &a.frames[recent - 1];
    if g.get("_hd").is_some_and(truthy) {
        let large = height >= 44 && w >= 160 && !g.get("_classic").is_some_and(truthy);
        let n = bigscene::ROWS + if large { 12 } else { 0 };
        let mut rows: Vec<Line> = (0..n).map(|_| Line { dots_area: true, ..Line::painted(" ", vec![Tint::No]) }).collect();
        rows[0].dots = Some(super::dots::snapshot(calc, g, a, f));
        return rows;
    }
    bigscene::scene(g, a, f, recent, w, speed, now, height).into_iter().map(|(t, c)| Line::painted(t, c)).collect()
}
