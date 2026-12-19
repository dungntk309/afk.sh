//! Fixed-pixel battle overlay. The caller supplies the live portrait tiles.
use crate::surface::Surface;
use serde_json::Value;
use std::sync::LazyLock;
static ART: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("hud.json")).unwrap());
const BLACK: u32 = 0x0b0b19;
const EDGE: u32 = 0x504057;
const GOLD: u32 = 0xffc968;
const PAPER: u32 = 0xfff0ce;
const DIM: u32 = 0xb6b4cb;
fn round(n: f64) -> i32 {
    (n + 0.5).floor() as i32
}
fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_default()
}
fn pct(n: f64) -> String {
    format!("{}%", if n > 0. { round(n * 100.).max(1) } else { 0 })
}

pub struct Hud<'a>(pub &'a mut Surface, pub f32);
impl Hud<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        self.0.rect(
            x as f32,
            y as f32,
            w as f32,
            h as f32,
            ((c << 8) | 255) as f64,
            self.1,
            false,
        )
    }
    fn icon(&mut self, key: &str, x: i32, y: i32, z: i32) {
        for (j, line) in ART["icons"][key].as_str().unwrap().split('/').enumerate() {
            for (i, k) in line.chars().enumerate() {
                if let Some(c) = ART["colors"][k.to_string()].as_str() {
                    self.rect(
                        x + i as i32 * z,
                        y + j as i32 * z,
                        z,
                        z,
                        u32::from_str_radix(&c[1..], 16).unwrap(),
                    )
                }
            }
        }
    }
    fn letters(&mut self, s: &str, (x, y): (i32, i32), z: i32, color: u32, pad: i32) {
        for (i, ch) in s.chars().enumerate() {
            let dots = ART["glyphs"]
                .get(ch.to_string())
                .unwrap_or(&ART["glyphs"]["?"]);
            for pt in dots.as_array().unwrap() {
                let u = pt[0].as_i64().unwrap() as i32;
                let v = pt[1].as_i64().unwrap() as i32;
                self.rect(
                    x + (6 * i as i32 + u) * z - pad,
                    y + v * z - pad,
                    z + 2 * pad,
                    z + 2 * pad,
                    color,
                );
            }
        }
    }
    pub fn floating(&mut self, s: &str, pos: &[f64], color: u32) {
        let &[cx, cy, size, width] = pos else { return };
        let units = (s.chars().count() as i32 * 6 - 1).max(1);
        let z = round(size)
            .min((width / units as f64).floor() as i32)
            .max(1);
        let w = units * z;
        let x = round(cx - w as f64 / 2.)
            .min(self.0.pixels.width() as i32 - w - 4)
            .max(4);
        let y = round(cy - 3.5 * z as f64);
        self.letters(s, (x, y), z, BLACK, (z - 1).max(2));
        self.letters(s, (x, y), z, color, 0)
    }
    fn text(&mut self, s: &str, x: i32, y: i32, c: u32, width: i32) {
        let s = s.to_uppercase();
        let units = (s.chars().count() as i32 * 6 - 1).max(1);
        let z = (width.abs() / units).clamp(1, 3);
        let x = if width < 0 {
            x - units * z
        } else if (x, y) == (781, 24) {
            x - units * z / 2
        } else {
            x
        };
        self.letters(&s, (x, y), z, c, 0)
    }
    fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, trim: u32) {
        for (d, col) in [(0, BLACK), (3, trim), (6, 0x1e1a30)] {
            self.rect(x + d + 6, y + d, w - 2 * d - 12, h - 2 * d, col);
            self.rect(x + d, y + d + 6, w - 2 * d, h - 2 * d - 12, col);
            self.rect(x + d + 3, y + d + 3, w - 2 * d - 6, h - 2 * d - 6, col);
        }
        self.rect(x + 9, y + 6, w - 18, 3, 0x352b44);
        self.rect(x + 9, y + h - 10, w - 18, 4, 0x151224);
        for a in [x + 6, x + w - 12] {
            for b in [y + 6, y + h - 12] {
                self.rect(a, b, 6, 6, 0x855134);
                self.rect(a, b, 4, 4, GOLD)
            }
        }
    }
    fn bar(&mut self, x: i32, y: i32, w: i32, h: i32, value: f64, colors: [u32; 3]) {
        self.rect(x - 3, y - 3, w + 6, h + 6, BLACK);
        self.rect(x, y, w, h, 0x353049);
        let n = round(value * w as f64).clamp(0, w);
        self.rect(x, y, n, h, colors[0]);
        self.rect(x, y, n, h - 3, colors[1]);
        self.rect(x, y, n, 3, colors[2]);
        for i in 1..10 {
            self.rect(x + w * i / 10, y, 2, h, BLACK)
        }
    }
    pub fn draw(&mut self, data: &Value) {
        let s = &data[0];
        let featured = &data[1];
        let names = &data[2];
        self.frame(9, 8, 449, 93, 0x977049);
        self.icon("flag", 27, 26, 5);
        self.text(
            &format!("ẢI {:02}", s["stage"].as_i64().unwrap_or_default()),
            95,
            32,
            GOLD,
            114,
        );
        self.text(
            s["zoneName"]
                .as_str()
                .filter(|s| !s.is_empty())
                .or(data[3].as_str())
                .unwrap_or(""),
            222,
            33,
            PAPER,
            220,
        );
        self.rect(94, 58, 346, 2, EDGE);
        self.rect(210, 31, 2, 22, EDGE);
        let boss = s["boss"] == true;
        if let Some(pos) = s["position"].as_array().filter(|a| a.len() >= 2) {
            let turn = number(&pos[1]) as i32;
            self.text(&format!("VÒNG {}", pos[0]), 95, 71, DIM, 120);
            self.text(&format!("TURN {turn}/5"), 235, 71, PAPER, 144);
            for i in 1..=5 {
                let x = 378 + i * 11;
                self.rect(x, 74, 8, 16, if i <= turn { GOLD } else { EDGE });
                if i == turn {
                    self.rect(x + 2, 77, 4, 10, BLACK)
                }
            }
        } else {
            let label = if boss {
                format!("BOSS · PHA {}", s["phase"])
            } else {
                "PHÁT LẠI".into()
            };
            self.text(&label, 95, 72, DIM, 330)
        }
        self.frame(1062, 8, 449, 93, 0x95505a);
        self.icon("skull", 1081, 29, 3);
        let mobs = s["mobs"].as_array().map(Vec::as_slice).unwrap_or_default();
        let label = if boss {
            s["name"].as_str().unwrap_or("").to_owned()
        } else {
            format!(
                "QUÁI {}/{}",
                mobs.iter().filter(|m| number(m) > 0.).count(),
                mobs.len()
            )
        };
        self.text(&label, 1120, 31, PAPER, 269);
        let enemy = number(&s["enemy"]);
        self.text(&pct(enemy), 1488, 31, 0xff9581, -85);
        self.bar(1083, 69, 405, 13, enemy, [0x98263d, 0xe64949, 0xff986a]);
        let duration = s["duration"].as_f64();
        let elapsed = number(&s["clock"])
            .min(duration.unwrap_or(f64::INFINITY))
            .max(0.);
        let seconds = |v: f64| format!("{:.1}", (v / 100.).floor() / 10.);
        let timer = match duration {
            Some(d) if d != 0. => format!("{} / {}S", seconds(elapsed), seconds(d)),
            _ => format!("{}S", seconds(elapsed)),
        };
        self.frame(606, 8, 308, 53, EDGE);
        self.icon("clock", 625, 18, 3);
        self.text(&timer, 781, 24, PAPER, 230);
        let won = number(&s["victory"]) >= 120.;
        if let Some(skill) = if won {
            Some("CHIẾN THẮNG")
        } else {
            featured["skill"].as_str()
        } {
            self.floating(&skill.to_uppercase(), &[760., 98., 3., 493.], GOLD)
        }
        self.rect(0, 530, 1520, 100, BLACK);
        for slot in 0..3 {
            let i = 2 - slot;
            let x = 4 + slot as i32 * 505;
            self.frame(
                x,
                531,
                502,
                98,
                if !won && featured["actor"] == i {
                    0xefaf54
                } else {
                    EDGE
                },
            );
            self.rect(x + 99, 546, 3, 68, EDGE);
            self.rect(x + 98, 575, 5, 8, GOLD);
            if number(&s["heroes"][i]) < 0. {
                self.icon("lock", x + 34, 562, 4);
                self.text("Ô TRỐNG", x + 115, 572, DIM, 180);
                self.text("MỞ TƯỚNG", x + 478, 572, 0x93839e, -186);
                continue;
            }
            let hp = number(&s["hp"][i]);
            let mp = number(&s["mana"][i]);
            self.text(
                names[i].as_str().unwrap_or(""),
                x + 110,
                546,
                if hp != 0. { PAPER } else { DIM },
                195,
            );
            self.text(&format!("LV.{}", s["levels"][i]), x + 480, 546, GOLD, -160);
            self.icon("heart", x + 110, 575, 2);
            self.icon("gem", x + 110, 599, 2);
            self.bar(
                x + 138,
                577,
                254,
                13,
                hp,
                [
                    0x90203b,
                    if hp < 0.24 { 0xcc334b } else { 0xee5447 },
                    0xff9b70,
                ],
            );
            self.bar(
                x + 138,
                601,
                254,
                12,
                mp,
                if mp >= 1. {
                    [0x284d97, GOLD, PAPER]
                } else {
                    [0x284d97, 0x488ada, 0x8eddff]
                },
            );
            self.text(&pct(hp), x + 480, 572, PAPER, -76);
            self.text(
                &format!("{}", (mp * 100. + 0.0001).floor() as i32),
                x + 480,
                598,
                0x94cdff,
                -76,
            )
        }
    }
}
