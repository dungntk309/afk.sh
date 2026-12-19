//! Terminal world compositor. Static scenery is baked by tools/export_world.cjs.
use crate::surface::Surface;
use serde_json::Value;
use std::{cell::RefCell, f64::consts::TAU, io::Read};
fn round(x: f64) -> f64 {
    (x + 0.5).floor()
}
fn num(x: &Value) -> f64 {
    x.as_f64().unwrap_or_default()
}
fn coords(v: &Value) -> (f64, f64, i32) {
    (num(&v[0]), num(&v[1]), num(&v[2]) as i32)
}
fn mix(a: u32, b: u32, k: f64) -> u32 {
    [16, 8, 0].into_iter().fold(0, |out, i| {
        let ch = |c: u32| f64::from((c >> i) & 255u32);
        out * 256 + round(ch(a) * (1. - k) + ch(b) * k) as u32
    })
}
fn sheet() -> Surface {
    Surface::new(480, 200)
}
struct Zone {
    data: Value,
    layers: Vec<Surface>,
    p: Vec<u32>,
}
impl Zone {
    fn load(id: usize) -> Self {
        let mut bytes = &include_bytes!("world.bin")[..];
        for _ in 0..id {
            let n = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
            bytes = &bytes[n + 4..];
        }
        let mut data = vec![];
        flate2::read::ZlibDecoder::new(&bytes[4..])
            .read_to_end(&mut data)
            .unwrap();
        let newline = data.iter().position(|b| *b == 10).unwrap();
        let header: Value = serde_json::from_slice(&data[..newline]).unwrap();
        let mut commands = &data[newline + 1..];
        let mut layers = vec![];
        for (index, n) in header["sizes"].as_array().unwrap().iter().enumerate() {
            let (program, rest) = commands.split_at(n.as_u64().unwrap() as usize);
            commands = rest;
            let mut layer = Surface::new(480, if index == 1 { 100 } else { 200 });
            for op in program.as_chunks::<16>().0 {
                let v = |i: usize| i16::from_le_bytes([op[i], op[i + 1]]) as f32;
                let color = u32::from_le_bytes(op[8..12].try_into().unwrap());
                layer.rect(
                    v(0),
                    v(2),
                    v(4),
                    v(6),
                    (color * 256 + 255) as f64,
                    f32::from_le_bytes(op[12..16].try_into().unwrap()),
                    false,
                );
            }
            layers.push(layer);
        }
        let p = serde_json::from_value(header["p"].clone()).unwrap();
        Self {
            data: header,
            layers,
            p,
        }
    }
}
struct Pen<'a> {
    s: &'a mut Surface,
    alpha: f32,
    add: bool,
}
impl<'a> Pen<'a> {
    fn new(s: &'a mut Surface) -> Self {
        Self {
            s,
            alpha: 1.,
            add: false,
        }
    }
    fn blit(&mut self, src: &Surface, x: f64, alpha: f64) {
        let h = src.pixels.height() as f32;
        self.s.image(
            src,
            vec![0., 0., 480., h, x as f32, 0., 480., h],
            alpha as f32,
            1.,
            false,
        )
    }
    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, c: u32) {
        self.s.rect(
            round(x) as f32,
            round(y) as f32,
            round(w) as f32,
            round(h) as f32,
            (c * 256 + 255) as f64,
            self.alpha,
            self.add,
        )
    }
    fn line(&mut self, x: f64, y: f64, u: f64, v: f64, c: u32, w: f64) {
        let n = (u - x).abs().max((v - y).abs()).max(1.);
        for i in 0..=n as i32 {
            self.rect(
                x + (u - x) * i as f64 / n,
                y + (v - y) * i as f64 / n,
                w,
                w,
                c,
            )
        }
    }
    fn oval(&mut self, x: f64, y: f64, w: f64, h: f64, c: u32) {
        for j in -(h as i32)..=h as i32 {
            let j = j as f64;
            let dx = (w * (1. - j * j / h / h).sqrt()).floor();
            self.rect(x - dx, y + j, 2. * dx + 1., 1., c)
        }
    }
    fn light(&mut self, x: f64, y: f64, r: f64, c: u32, alpha: f64) {
        self.add = true;
        for i in (1..=4).rev() {
            self.alpha = (alpha * (5 - i) as f64 / 10.) as f32;
            let d = round(r * i as f64 / 4.);
            self.oval(x, y, d, d.max(1.), c)
        }
        self.alpha = 1.;
        self.add = false;
    }
    fn mist(&mut self, y: f64, speed: f64, t: f64, phase: f64, c: u32) {
        self.alpha = 0.095;
        for i in 0..17 {
            let x = ((i * 43) as f64 + t * speed) % 720. - 120.;
            self.oval(
                x,
                y + ((i * 4) as f64 + phase * 7.).sin() * 6.,
                (45 + i % 6 * 9) as f64,
                (3 + i % 4) as f64,
                c,
            )
        }
        self.alpha = 1.;
    }
    fn paint(&mut self, zone: &Zone, id: usize, t: f64, low: bool) {
        let p = &zone.p;
        let l = &zone.layers;
        let data = &zone.data;
        let phase = t * TAU / 120.;
        let mx = num(&data["mx"]);
        let my = num(&data["my"]);
        self.blit(&l[0], 0., 1.);
        for star in data["stars"].as_array().unwrap() {
            let (x, y, k) = coords(star);
            let a = (k as f64 + phase * (18 + k % 32) as f64).sin();
            if a > 0.78 && k % 6 == 0 {
                self.rect(x - 1., y, 3., 1., p[2]);
                self.rect(x, y - 1., 1., 3., p[2])
            }
            self.rect(
                x,
                y,
                1.,
                1.,
                p[if a > 0.5 {
                    3
                } else if a > -0.45 {
                    2
                } else {
                    1
                }],
            );
        }
        self.light(mx, my, 45., p[3], 0.095 + 0.04 * (phase * 22.).sin());
        if id == 9 {
            self.oval(mx, my, 31., 31., p[0])
        }
        let shift = round(t * if id == 6 { 12. } else { 4. }) % 480.;
        self.blit(&l[1], shift, 0.62);
        self.blit(&l[1], shift - 480., 0.62);
        self.blit(&l[2], 0., 1.);
        self.blit(&l[3], 0., 1.);
        for window in data["windows"].as_array().unwrap() {
            let (x, y, k) = coords(window);
            self.rect(
                x,
                y,
                1.,
                3.,
                if (k as f64 + phase * (28 + k % 130) as f64).sin() > 0.28 {
                    p[11]
                } else {
                    mix(p[11], p[5], 0.45)
                },
            )
        }
        self.mist(106., 6., t, phase, p[3]);
        self.blit(&l[4], 0., 1.);
        self.mist(145., 12., t, phase, p[3]);
        self.blit(&l[5], 0., 1.);
        if matches!(id, 0 | 4 | 7) {
            for i in 0..22 {
                let (x, sign) = if i % 2 != 0 { (8., 1.) } else { (469., -1.) };
                let y = (27 + i * 13 % 52) as f64;
                let dx = round(2. * (i as f64 + phase * 31.).sin());
                let color = p[if id == 4 { 6 } else { 7 }];
                let u = x + sign * (15 + i % 14) as f64 + dx;
                self.line(x, y, u, y - 6. + dx, color, 2.);
                self.oval(u, y - 6. + dx, 4., 2., color)
            }
        }
        let wind = (phase * 36.).sin() + 0.5 * (phase * 95.).sin();
        for grass in data["grass"].as_array().unwrap() {
            let (x, y, h) = coords(grass);
            let h = h as f64;
            let k = num(&grass[3]) as i32;
            if matches!(id, 5 | 2) && k > 2 {
                continue;
            }
            let u = x + round(wind * h * 0.34);
            self.line(
                x,
                y,
                u + (k % 3) as f64 - 1.,
                y - h,
                p[if k % 3 != 0 { 7 } else { 9 }],
                1.,
            );
            if k == 0 {
                self.rect(u - 1., y - h, 2., 1., p[if id == 4 { 10 } else { 6 }])
            }
        }
        for torch in data["torches"].as_array().unwrap() {
            let (x, y, _) = coords(torch);
            let tick = (t * 14.).floor();
            let f = (tick * TAU * 107. / 1680. + x).sin();
            let h = 11. + round(f * 2.);
            self.light(x, y - 4., 31. + round(f * 3.), p[11], 0.46);
            for i in 1..=h as i32 {
                let i = i as f64;
                let dx = round(
                    (i * 0.49 + tick * TAU * 211. / 1680. + x).sin() * i * 0.16 + wind * i * 0.12,
                );
                let w = round((h - i) * 0.28);
                self.rect(
                    x + dx - w,
                    y - i,
                    w * 2. + 1.,
                    1.,
                    if matches!(id, 0 | 1 | 2 | 4 | 5) {
                        0xe65324
                    } else {
                        p[10]
                    },
                );
                if i < h - 2. {
                    self.rect(x + dx - w + 1., y - i, (w * 2. - 1.).max(1.), 1., p[11])
                }
                if i < h * 0.48 {
                    self.rect(x + dx - 1., y - i, 3., 1., 0xfff2ab)
                }
            }
            for i in 0..5 {
                let dy = (t * 18. + (i * 11) as f64) % 30.;
                self.rect(
                    x + (i as f64 + phase * 70.).sin() * 4.,
                    y - 9. - dy,
                    1.,
                    1.,
                    p[11],
                );
            }
        }
        if low {
            return;
        }
        for particle in data["particles"].as_array().unwrap() {
            let (x, y, k) = coords(particle);
            let a = phase * (19 + k % 35) as f64 + k as f64;
            let dx = x + a.sin() * 5.;
            let dy = y + a.cos() * 4.;
            match data["weather"].as_str().unwrap() {
                "rain" => {
                    let rx = (x + 480. - t * 64. % 480.) % 480.;
                    let ry = (y + t * 240.) % 160.;
                    self.line(rx, ry, rx - 2., ry + 6., p[9], 1.)
                }
                "snow" => self.rect(
                    dx,
                    (y + t * if k % 2 != 0 { 16. } else { 24. }) % 160.,
                    if k % 5 != 0 { 1. } else { 2. },
                    1.,
                    p[3],
                ),
                "petals" => {
                    let px = (dx + t * 24. + 480.) % 480.;
                    let py = (y + t * 16.) % 160.;
                    self.rect(px, py, 2., 1., 0xffb2ba);
                    self.rect(px + 1., py + 1., 1., 1., p[10])
                }
                "sand" | "dust" => self.rect(
                    (x + t * if id == 5 { 80. } else { 16. }) % 480.,
                    90. + dy * 0.43,
                    if id == 5 { 5. } else { 1. },
                    1.,
                    p[10],
                ),
                "spores" | "void" | "cinders" => {
                    let py = (y + 160. - (t * if id == 2 { 40. } else { 8. }) % 160.) % 160.;
                    if id == 7 && k % 3 == 0 {
                        self.rect(dx - 1., py, 3., 1., p[10]);
                        self.rect(dx, py - 1., 1., 3., p[10])
                    } else {
                        self.rect(
                            dx,
                            py,
                            1.,
                            if id == 2 { 2. } else { 1. },
                            if k % 2 != 0 { p[11] } else { p[10] },
                        )
                    }
                }
                _ if a.sin() > 0. => {
                    let (dx, dy) = if id == 8 {
                        ((x + t * 8.) % 480., (y + 160. - t * 8. % 160.) % 160.)
                    } else {
                        (dx, 90. + dy * 0.43)
                    };
                    if a.sin() > 0.92 {
                        self.rect(dx - 1., dy, 3., 1., p[10]);
                        self.rect(dx, dy - 1., 1., 3., p[10])
                    }
                    self.rect(dx, dy, 1., 1., p[11])
                }
                _ => (),
            }
        }
        if id == 6 && t % 8. < 0.28 {
            let mut x = 302.;
            for j in 0..8 {
                let dx = round(((j * 38) as f64).sin() * 13.);
                let y = (j * 9) as f64;
                self.line(x, y, x + dx, y + 9., p[3], 1.);
                x += dx
            }
            self.alpha = (0.13 * (1. - t % 8. / 0.28)) as f32;
            self.rect(0., 0., 480., 200., p[3]);
            self.alpha = 1.;
        }
    }
}
struct World {
    zone: Option<(usize, Zone)>,
    last: Option<f64>,
    seconds: f64,
    fade: f64,
    scene: Surface,
    old: Surface,
    frame: Surface,
}
impl World {
    fn new() -> Self {
        Self {
            zone: None,
            last: None,
            seconds: 0.,
            fade: 1.,
            scene: sheet(),
            old: sheet(),
            frame: sheet(),
        }
    }
    fn draw(&mut self, target: &mut Surface, v: &Value) {
        let id = num(&v[0]) as usize % 10;
        let now = num(&v[1]);
        let low = v[2] == true;
        let transition = v[7] != false;
        let dt = ((now - self.last.replace(now).unwrap_or(now)) / 1000.).clamp(0., 0.1);
        if !low {
            self.seconds = (self.seconds + dt) % 120.
        }
        if self.zone.as_ref().map(|z| z.0) != Some(id) {
            if self.zone.is_some() && !low && transition {
                Pen::new(&mut self.old).blit(&self.scene, 0., 1.);
                self.fade = 0.
            }
            self.zone = Some((id, Zone::load(id)));
        }
        self.fade = if low || !transition {
            1.
        } else {
            (self.fade + dt / 0.65).min(1.)
        };
        Pen::new(&mut self.scene).paint(
            &self.zone.as_ref().unwrap().1,
            id,
            if low { 0. } else { self.seconds },
            low,
        );
        let mut frame = Pen::new(&mut self.frame);
        frame.blit(&self.scene, 0., 1.);
        if self.fade < 1. {
            frame.blit(
                &self.old,
                0.,
                1. - self.fade * self.fade * (3. - 2. * self.fade),
            )
        }
        if !low {
            let events = v[3].as_array().map(Vec::as_slice).unwrap_or_default();
            for e in &events[events.len().saturating_sub(5)..] {
                let age = num(&v[4]) - num(&e[0]);
                let actor = num(&e[4]) as i32;
                if !(0.0..=0.32).contains(&age) || actor < 0 {
                    continue;
                }
                let mut color = if actor >= 3 {
                    0xf37862
                } else {
                    let Some(hero) = v[6][actor as usize].as_u64().filter(|h| *h < 10) else {
                        continue;
                    };
                    [
                        0xff9442, 0xffe37e, 0x7dd7ff, 0x7dffae, 0xe5667b, 0xaa74ff, 0xff8034,
                        0x8ae698, 0xffde98, 0xee5b48,
                    ][hero as usize]
                };
                let skill = e[6].as_str().unwrap_or_default();
                if !skill.is_empty() {
                    let hash = skill
                        .chars()
                        .fold(0u32, |n, ch| n.wrapping_mul(31).wrapping_add(ch as u32));
                    color = mix(
                        color,
                        [0xffee85, 0x67eaf7, 0xff8366, 0xb58fff][(hash % 4) as usize],
                        0.3,
                    );
                }
                for hit in e[5].as_array().into_iter().flatten() {
                    let pos = &v[5][num(&hit[0]) as usize];
                    if !pos.is_array() || num(&hit[1]) == 0. {
                        continue;
                    }
                    let x = num(&pos[0]) * 480. / 304.;
                    let y = num(&pos[1]) * 1000. / 563. - 20.;
                    let (r, alpha) = if skill.is_empty() {
                        (32., 0.24)
                    } else {
                        (66., 0.55)
                    };
                    frame.light(x, y, r, color, alpha * (1. - age / 0.32));
                    if age < 0.09 {
                        frame.light(x, y, 16., 0xfff8cd, 0.5 * (1. - age / 0.09))
                    }
                }
            }
        }
        target.image(
            &self.frame,
            vec![
                0.,
                0.,
                480.,
                200.,
                0.,
                0.,
                target.pixels.width() as f32,
                target.pixels.height() as f32,
            ],
            1.,
            1.,
            false,
        )
    }
}
thread_local! {static WORLD:RefCell<World>=RefCell::new(World::new());}
pub fn draw(target: &mut Surface, v: &Value) {
    WORLD.with(|w| w.borrow_mut().draw(target, v));
}

#[cfg(target_arch = "wasm32")]
pub fn preview(target: &mut Surface, v: &Value) {
    let id = num(&v[0]) as usize % 10;
    Pen::new(target).paint(&Zone::load(id), id, num(&v[1]) % 120., false);
}
