//! Half-block portraits and expedition trails from the shared mobile sheets.
use super::{int, Row, Tint};
use serde_json::Value;
use std::sync::LazyLock;

struct Sheet {
    data: Value,
    palette: Vec<i64>,
}
impl Sheet {
    fn read(src: &str) -> Self {
        let data: Value = serde_json::from_str(src).unwrap();
        let palette = data["palette"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                let rgb = c.as_str().unwrap();
                [1, 3, 5].into_iter().fold(0, |n, i| {
                    let v = i64::from_str_radix(&rgb[i..i + 2], 16).unwrap();
                    6 * n
                        + (0..6)
                            .min_by_key(|&j| (v - [0, 95, 135, 175, 215, 255][j]).abs())
                            .unwrap() as i64
                }) + 16
            })
            .collect();
        Self { data, palette }
    }
    fn color(&self, c: char) -> Option<i64> {
        self.palette.get((c as usize).checked_sub(65)?).copied()
    }
    fn blocks(&self, size: usize, pixel: impl Fn(usize, usize) -> char) -> Vec<Row> {
        (0..size)
            .step_by(2)
            .map(|y| {
                (0..size)
                    .map(
                        |x| match (self.color(pixel(x, y)), self.color(pixel(x, y + 1))) {
                            (Some(a), Some(b)) => ('▀', Tint::Bg(a, false, b)),
                            (Some(a), _) => ('▀', Tint::C(a)),
                            (_, Some(b)) => ('▄', Tint::C(b)),
                            _ => (' ', Tint::No),
                        },
                    )
                    .unzip()
            })
            .collect()
    }
}
static ATLAS: LazyLock<Sheet> =
    LazyLock::new(|| Sheet::read(include_str!("../../../afk_sh/data/chibi.json")));
static FOX: LazyLock<Sheet> =
    LazyLock::new(|| Sheet::read(include_str!("../../../afk_sh/data/fire-fox.json")));

fn frame(name: &str, step: usize, gear: &Value) -> Vec<char> {
    let d = &ATLAS.data["bram"];
    let seq = d["sequences"][name].as_array().unwrap();
    let mut out = Vec::new();
    for line in seq[step % seq.len()].as_array().unwrap() {
        let mut n = 0;
        for mut c in d["lines"][int(line) as usize].as_str().unwrap().chars() {
            if c.is_ascii_digit() {
                n = n * 10 + (c as usize - 48);
                continue;
            }
            if !name.starts_with("road") && c as usize >= 256 {
                let entry = d["dictionary"][c as usize - 256].as_array().unwrap();
                c = entry[0].as_str().unwrap().chars().next().unwrap();
                for change in &entry[1..] {
                    if let Some(i) = gear[int(&change[0]) as usize].as_u64() {
                        if let Some(ink) = change[1].as_str().unwrap().chars().nth(i as usize) {
                            c = ink
                        }
                    }
                }
            }
            out.extend(std::iter::repeat_n(c, n.max(1)));
            n = 0;
        }
    }
    out
}

fn sprite(h: i64, skin: Option<i64>, step: usize, gear: &Value, trail: bool) -> Vec<char> {
    let skin = skin
        .filter(|&s| h > 1 || s == 2 * h || s == 2 * h + 1)
        .map(|s| s.to_string())
        .unwrap_or_default();
    if h < 2 {
        let prefix = if trail { "trail" } else { "face" };
        let iris = if h == 1 { "I" } else { "" };
        return frame(&format!("{prefix}{iris}{skin}"), step, gear);
    }
    let key = if trail { "r" } else { "h" };
    let tiles = &ATLAS.data["tiles"];
    tiles[format!("{key}{h}:{skin}:{step}")]
        .as_str()
        .or_else(|| tiles[format!("{key}{h}::{step}")].as_str())
        .unwrap()
        .chars()
        .collect()
}

pub fn equipment(g: &serde_json::Map<String, Value>, h: i64) -> Value {
    let gear = afk_core::mobile::sprite_gear(g, h).unwrap_or(Value::Null);
    Value::Array(
        ATLAS.data["bram"]["slots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|slot| {
                let k = slot.as_str().unwrap();
                gear[k]
                    .as_i64()
                    .map(|v| Value::from(v * 3 + int(&gear["sets"][k])))
                    .unwrap_or(Value::Null)
            })
            .collect(),
    )
}

pub fn portrait(
    h: i64,
    skin: Option<i64>,
    t: f64,
    size: usize,
    gear: &Value,
    pet: bool,
) -> Vec<Row> {
    let beat = ((t / 0.4) as i64).rem_euclid(2) as usize;
    let (sheet, width, pixels) = if pet && h == 0 && skin == Some(0) {
        let frames = FOX.data["frames"].as_array().unwrap();
        let idx = ((t * super::num(&FOX.data["fps"])) as i64).rem_euclid(frames.len() as i64);
        let pixels = frames[idx as usize]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|i| FOX.data["lines"][int(i) as usize].as_str().unwrap().chars())
            .collect();
        (&*FOX, 24, pixels)
    } else if pet {
        let key = format!("p{h}:{}:{beat}", skin.unwrap_or_default());
        (
            &*ATLAS,
            32,
            ATLAS.data["tiles"][key].as_str().unwrap().chars().collect(),
        )
    } else {
        let step = if h < 2 {
            ((t * 24.) as i64).rem_euclid(64) as usize
        } else {
            beat
        };
        (&*ATLAS, 32, sprite(h, skin, step, gear, false))
    };
    let at = |x| (2 * x + 1) * width / (size * 2);
    sheet.blocks(size, |x, y| pixels[at(y) * width + at(x)])
}

pub fn trail(
    h: i64,
    skin: Option<i64>,
    route: usize,
    step: usize,
    w: usize,
    height: usize,
    gear: &Value,
) -> Vec<Row> {
    let runner = sprite(h, skin, step, gear, true);
    let (top, sky) = if h < 2 {
        (3, frame(&format!("road{route}"), step, &Value::Null))
    } else {
        (
            4,
            ATLAS.data["tiles"][format!("trail{route}")]
                .as_str()
                .unwrap()
                .chars()
                .collect(),
        )
    };
    let mut sky = sky;
    if sky.contains(&' ') {
        for (ink, base) in sky.iter_mut().zip(
            ATLAS.data["tiles"][format!("trail{route}")]
                .as_str()
                .unwrap()
                .chars(),
        ) {
            if *ink == ' ' {
                *ink = base;
            }
        }
    }
    let scale = (height as f64 / 19.).min(1.);
    let scan = |x: usize, y: usize| {
        let x = ((64. + (x as f64 + 0.5 - w as f64 / 2.) / scale) as usize).min(127);
        let y = (20. + (y as f64 + 0.5 - height as f64) / scale) as usize;
        if (top..top + 32).contains(&y) && (48..80).contains(&x) {
            let ink = runner[(y - top) * 32 + x - 48];
            if ink != ' ' {
                return ink;
            }
        }
        if h >= 2 && y == 36 && (x + step * 3) % 24 < 5 {
            sky[25 * 128]
        } else {
            sky[y * 128 + x]
        }
    };
    (0..height)
        .map(|y| {
            (
                "▀".repeat(w),
                (0..w)
                    .map(|x| {
                        Tint::Bg(
                            ATLAS.color(scan(x, y * 2)).unwrap(),
                            false,
                            ATLAS.color(scan(x, y * 2 + 1)).unwrap(),
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}
