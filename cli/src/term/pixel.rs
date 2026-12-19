//! afk_sh/pixel.py: indexed pixel sprites drawn on a 48 x 72 design grid at
//! the target resolution, then packed two pixel rows to a terminal cell.
use super::colors::{shade_i as shade, MYTHIC, RARITY};
use super::motion::{self, Pose};
use super::{at, bram, portraits, pyround, Tint, DATA};
use serde_json::{json, Map, Value};
use std::f64::consts::PI;

/// Points of a drawing call, each coordinate converted to f64.
#[macro_export]
macro_rules! pp {
    ($(($x:expr, $y:expr)),* $(,)?) => { [$((($x) as f64, ($y) as f64)),*] };
}

pub const DYES: [[i64; 3]; 10] = [
    [153, 160, 51],
    [71, 29, 192],
    [105, 54, 215],
    [255, 80, 229],
    [61, 160, 203],
    [97, 23, 121],
    [110, 24, 159],
    [107, 211, 217],
    [222, 172, 230],
    [60, 88, 209],
];
pub const INK: i64 = 234;
pub const GOLD: i64 = 221;

pub type Pixels = Vec<Vec<Option<i64>>>;

pub struct Grid {
    pub slim: bool,
    pub turn: Option<(f64, f64)>,
    pub tuck: f64,
    pub headroom: i64,
    pub data: Pixels,
    pub scale: f64,
    pub w: i64,
    pub h: i64,
    pub dx: f64,
    pub dy: f64,
}

impl Grid {
    pub fn new(w: i64, h: i64, headroom: i64) -> Grid {
        Grid {
            slim: headroom != 0,
            turn: None,
            tuck: 0.,
            headroom,
            data: vec![vec![None; w as usize]; (h + headroom) as usize],
            scale: h as f64 / 72.,
            w,
            h: h + headroom,
            dx: 0.,
            dy: 0.,
        }
    }

    pub fn point(&self, x: f64, y: f64) -> (i64, i64) {
        let (mut x, mut y) = (x + self.dx - 24., y + self.dy);
        if let Some((co, si)) = self.turn {
            let nx = x * co - (y - 37.) * si;
            let ny = 37. + x * si + (y - 37.) * co - 9. * (1. - co);
            x = nx;
            y = ny;
        }
        (pyround(x * self.scale + (self.w - 1) as f64 / 2.), pyround(y * self.scale + self.headroom as f64))
    }

    pub fn dot(&mut self, color: i64, x: i64, y: i64) {
        if 0 <= x && x < self.w && 0 <= y && y < self.h {
            self.data[y as usize][x as usize] = Some(color);
        }
    }

    pub fn line(&mut self, color: i64, points: &[(f64, f64)]) {
        let (mut x, mut y) = self.point(points[0].0, points[0].1);
        for p in &points[1..] {
            let (u, v) = self.point(p.0, p.1);
            let n = (u - x).abs().max((v - y).abs()).max(1);
            for i in 0..=n {
                let px = pyround(x as f64 + ((u - x) * i) as f64 / n as f64);
                let py = pyround(y as f64 + ((v - y) * i) as f64 / n as f64);
                self.dot(color, px, py);
            }
            x = u;
            y = v;
        }
    }

    pub fn fill(&mut self, color: i64, points: &[(f64, f64)]) {
        let pts: Vec<(i64, i64)> = points.iter().map(|p| self.point(p.0, p.1)).collect();
        let lo = pts.iter().map(|p| p.1).min().unwrap_or(0);
        let hi = pts.iter().map(|p| p.1).max().unwrap_or(0);
        let k = pts.len();
        for y in lo..hi {
            let mut cuts = vec![];
            for e in 0..k {
                let ((x, j), (u, v)) = (pts[e], pts[(e + 1) % k]);
                if j.min(v) <= y && y < j.max(v) {
                    cuts.push(pyround(x as f64 + ((y - j) * (u - x)) as f64 / (v - j) as f64));
                }
            }
            cuts.sort_unstable();
            for pair in cuts.as_chunks::<2>().0 {
                for x in pair[0]..=pair[1] {
                    self.dot(color, x, y);
                }
            }
        }
        let mut closed = points.to_vec();
        closed.push(points[0]);
        self.line(color, &closed);
    }

    pub fn gem(&mut self, color: i64, x: f64, y: f64, r: f64) {
        self.fill(color, &[(x, y - r), (x + r * 0.75, y), (x, y + r), (x - r * 0.75, y)]);
        if r >= 3. && self.scale >= 1. {
            self.line(shade(color, 1), &[(x, y - r + 1.), (x - r * 0.6, y), (x, y)]);
            self.line(231, &[(x - 1., y), (x + 1., y)]);
        }
    }

    pub fn disk(&mut self, color: i64, x: f64, y: f64, r: f64) {
        let pts: Vec<(f64, f64)> = (0..51).map(|a| (x + r * (a as f64 / 8.).cos(), y + r * (a as f64 / 8.).sin())).collect();
        self.fill(color, &pts);
    }

    pub fn arc(&mut self, color: i64, x: f64, y: f64, r: f64, a: i64, b: i64) {
        let pts: Vec<(f64, f64)> = (a..=b)
            .step_by(6)
            .map(|i| {
                let t = (i as f64).to_radians();
                (x + r * t.cos(), y + r * t.sin())
            })
            .collect();
        self.line(color, &pts);
    }
}

/// pixel.field_crest: distinct field gear for the second breakthrough
fn field_crest(g: &mut Grid, h: i64, helm: i64, cloth: i64, light: i64, d: i64) {
    match h {
        1 => {
            for x in [4, 10] {
                g.line(180, &pp![(x, 9), (x + 9, 31)]);
                g.fill(114, &pp![(x, 6), (x + 5, 10), (x + 5, 17), (x, 13)]);
            }
            g.fill(helm, &pp![(19, 15), (10, 3), (18, 6), (24, 13)]);
            g.line(light, &pp![(11, 4), (21, 14)]);
        }
        2 => {
            g.fill(helm, &pp![(2, 16), (14, 8), (24, 10), (35, 9), (45, 13), (28, 15), (12, 20)]);
            g.fill(99, &pp![(10, 13), (20, 4), (30, 5), (24, 14)]);
            g.line(229, &pp![(2, 16), (13, 18), (26, 14), (45, 13)]);
            g.gem(light, 12., 13., 3.);
        }
        3 => {
            for x in [6, 13] {
                g.fill(153, &pp![(x, 6), (x + 5, 17), (x + 3, 31), (x - 3, 24)]);
                g.line(231, &pp![(x, 6), (x + 3, 18), (x + 1, 26)]);
            }
            g.gem(225, 10., 19., 5.);
        }
        4 => {
            g.fill(cloth, &pp![(21, 14), (12, 4), (2, 5 + d), (9, 9), (4, 16 + d), (13, 11)]);
            g.line(203, &pp![(21, 14), (12, 5), (3, 5 + d)]);
            g.fill(helm, &pp![(15, 17), (17, 3), (22, 12), (33, 5), (31, 17), (25, 13)]);
        }
        5 => {
            g.fill(54, &pp![(16, 13), (17, 4), (23, 9), (29, 3), (31, 14), (24, 10)]);
            g.gem(light, 23., 9., 3.);
            for side in [-1, 1] {
                let x = 24 + side * 19;
                g.fill(54, &pp![(24 + side * 6, 22), (x, 5), (x, 15), (24 + side * 10, 28)]);
                g.line(141, &pp![(x, 5), (x, 16), (24 + side * 10, 28)]);
                g.gem(light, x as f64, 12., 2.);
            }
        }
        6 => {
            g.fill(67, &pp![(10, 24), (9, 3), (19, 10), (31, 9), (37, 14), (32, 17), (20, 16), (16, 27)]);
            g.fill(153, &pp![(11, 6), (18, 13), (13, 18)]);
            g.line(231, &pp![(15, 20), (19, 14), (31, 16), (36, 14)]);
            g.gem(51, 26., 12., 2.);
        }
        7 => {
            for (x, y) in [(7, 15), (14, 7), (25, 5), (32, 9)] {
                g.gem(65, x as f64, y as f64, 6.);
                g.gem(211, x as f64, y as f64, 4.);
                g.gem(229, x as f64, y as f64, 1.);
                g.line(107, &pp![(x, y + 4), (20, 17)]);
            }
        }
        8 => {
            g.fill(178, &pp![(19, 17), (13, 3), (23, 9), (28, 2), (30, 14)]);
            g.line(230, &pp![(15, 6), (23, 12), (28, 4)]);
        }
        9 => {
            g.fill(130, &pp![(18, 24), (3, 18), (7, 16), (2, 9), (18, 15)]);
            g.line(208, &pp![(3, 10), (12, 17), (4, 18), (17, 23)]);
        }
        _ => {}
    }
}

/// pixel.legend: class silhouettes for the legendary tier
fn legend(g: &mut Grid, h: i64, light: i64, d: i64) {
    match h {
        0 => {
            for side in [-1, 1] {
                for i in 0..3 {
                    let x = 24 + side * (16 + i * 3);
                    let y = 2 + i * 7;
                    g.fill(153, &pp![(24 + side * 7, 28), (x, y), (x - side * 2, y + 10), (24 + side * 10, 32)]);
                    g.line(231, &pp![(24 + side * 7, 28), (x, y)]);
                    g.line(GOLD, &pp![(x - side * 2, y + 10), (24 + side * 10, 32)]);
                }
            }
        }
        1 => {
            g.fill(189, &pp![(20, 2), (9, 11), (7, 23), (13, 34), (21, 40), (9, 35), (2, 25), (2, 13), (10, 5)]);
            g.line(231, &pp![(20, 2), (8, 7), (2, 15), (2, 25), (9, 35)]);
            g.gem(229, 12., (18 + d) as f64, 4.);
        }
        2 => {
            for (x, y) in [(6, 18), (16, 7), (31, 6), (42, 13)] {
                g.line(105, &pp![(23, 24), (x, y)]);
                g.gem(147, x as f64, (y + d) as f64, 5.);
                g.gem(231, x as f64, (y + d) as f64, 2.);
            }
        }
        3 => {
            for side in [-1, 1] {
                let x = 24 + side * 19;
                g.fill(225, &pp![(22, 36), (x, 8), (x - side * 2, 23), (x + side * 3, 20), (x, 38)]);
                g.line(231, &pp![(x, 8), (x - side * 2, 23), (x + side * 3, 20)]);
            }
        }
        4 => {
            for i in 0..4 {
                g.fill(if i % 2 != 0 { 61 } else { 98 }, &pp![(22, 34), (2 + i * 4, 6 + i * 3 + d), (5 + i * 4, 25), (1 + i * 4, 23), (8 + i * 4, 38)]);
                g.line(141, &pp![(2 + i * 4, 6 + i * 3 + d), (8 + i * 4, 29)]);
            }
        }
        5 => {
            for (x, y) in [(6, 19), (13, 7), (32, 7), (41, 16)] {
                g.line(141, &pp![(x, y), (24, 32)]);
                g.gem(54, x as f64, (y + d) as f64, 6.);
                g.gem(light, x as f64, (y + d) as f64, 3.);
            }
        }
        6 => {
            for (x, y) in [(4, 15), (10, 4), (17, 10), (34, 6), (41, 13)] {
                g.fill(75, &pp![(x, y), (x + 6, 28), (45.min(x + 10), 40), (x, 34)]);
                g.line(195, &pp![(x, y), (x, 34)]);
            }
        }
        7 => {
            for side in [-1, 1] {
                let x = 24 + side * 18;
                g.fill(29, &pp![(24, 38), (x, 7), (x - side * 2, 20), (x + side * 3, 19), (x, 35)]);
                g.line(113, &pp![(x, 7), (24, 38)]);
                for i in 0..3 {
                    g.gem(218, (x - side * i * 4) as f64, (12 + i * 5 + d) as f64, 4.);
                }
            }
        }
        9 => {
            for side in [-1, 1] {
                let x = 24 + side * 21;
                g.fill(88, &pp![(24, 33), (x - side * 3, 6), (x, 30), (x - side * 6, 24), (x - side * 5, 35)]);
                g.line(208, &pp![(24, 33), (x - side * 3, 6), (x, 30)]);
            }
        }
        _ => {}
    }
}

/// pixel.mantle
#[allow(clippy::too_many_arguments)]
fn mantle(g: &mut Grid, h: i64, n: i64, cloth: i64, light: i64, d: i64, cast: i64, dragon: bool) {
    let shadow = shade(cloth, -1);
    if n == 1 {
        if h == 1 {
            g.fill(29, &pp![(18, 21), (3, 10 + d), (6, 20 + d), (12, 24)]);
            g.line(114, &pp![(4, 12 + d), (16, 22)]);
            g.gem(192, 8., (17 + d) as f64, 2.);
        }
        if h == 4 || h == 5 {
            g.fill(cloth, &pp![(20, 25), (9, 13 + d), (2, 13 + d), (6, 19), (2, 21), (14, 22)]);
            g.line(light, &pp![(3, 14 + d), (10, 15 + d), (15, 20)]);
        }
        g.fill(shadow, &pp![(20, 25), (10, 26), (3, 39 + d), (11, 36), (15, 43)]);
        g.fill(cloth, &pp![(20, 25), (11, 23), (4, 34 + d), (12, 31)]);
        g.line(light, &pp![(5, 34 + d), (11, 31), (15, 32)]);
    } else if n == 2 {
        g.fill(shadow, &pp![(20, 23), (32, 26), (36, 61), (19, 54), (2, 60 + d), (6, 41)]);
        g.fill(cloth, &pp![(18, 24), (19, 40), (2, 58 + d), (7, 39)]);
        g.line(shade(cloth, 1), &pp![(16, 28), (9, 40), (5, 51 + d)]);
        g.line(GOLD, &pp![(2, 58 + d), (18, 52), (31, 57)]);
    } else if n == 3 {
        for side in [-1, 1] {
            let x = 24 + side * 21;
            g.fill(shadow, &pp![(24, 26), (24 + side * 13, 32), (x, 53 + d), (x - side * 5, 50), (x, 63 + d), (24, 47)]);
            g.fill(cloth, &pp![(24 + side * 10, 32), (x, 53 + d), (24 + side * 11, 44)]);
            g.line(GOLD, &pp![(24 + side * 9, 52), (x, 63 + d), (x - side * 5, 50)]);
            g.gem(light, (x - side * 3) as f64, (54 + d) as f64, 2.);
        }
    } else if n == 4 {
        for side in [-1, 1] {
            let x = 24 + side * 20;
            g.fill(shadow, &pp![(24, 33), (x, 24), (x - side * 5, 36), (x, 48 + d), (24, 41)]);
            g.line(light, &pp![(24, 40), (x, 48 + d), (x - side * 5, 36)]);
            g.gem(light, x as f64, (57 - d) as f64, 3.);
        }
    }
    if (h == 8 && n >= 2) || (h == 3 && n == 4) {
        for side in [-1, 1] {
            for i in 0..[1, 2, 3][(n - 2) as usize] {
                let x = 24 + side * (16 + 3 * (n - 2) - i);
                let y = 18 - 7 * (n - 2) + i * 10 + d;
                let base = 24 + side * (if n == 4 { 8 } else { 2 });
                g.fill(if h == 8 { 230 } else { light }, &pp![(base, 33 + i * 3), (x, y), (x - side * 2, y + 9), (base, 40 + i * 3)]);
                g.line(GOLD, &pp![(base, 33 + i * 3), (x, y)]);
                if n == 4 {
                    g.gem(231, x as f64, y as f64, 2.);
                }
            }
        }
    }
    if n == 3 {
        legend(g, h, light, d);
        if h == 2 || h == 3 {
            for side in [-1, 1] {
                g.gem(light, (24 + side * 17) as f64, (5 + d) as f64, 3.);
                g.line(229, &pp![(24 + side * 17, 6 + d), (24 + side * 20, 16)]);
            }
        }
    }
    if h == 9 && n >= 3 {
        g.line(130, &pp![(25, 44), (7, 60), (3, 53), (7, 45)]);
        for i in 0..5 {
            g.gem(208, (5 + i * 3) as f64, (57 - i * 2) as f64, 3.);
        }
    }
    if n < 4 {
        return;
    }
    match h {
        0 => {
            for a in [0, 180] {
                g.arc(GOLD, 24., 25., 21., a + 15, a + 150);
                g.arc(178, 24., 25., 19., a + 35, a + 155);
                g.gem(light, if a != 0 { 5. } else { 43. }, 25., 3.);
                if dragon {
                    for i in 0..4 {
                        let (x, y) = if a != 0 { (6 + i * 3, 19 - i * 3) } else { (42 - i * 3, 31 + i * 3) };
                        g.gem(214, x as f64, y as f64, 2.);
                    }
                }
            }
        }
        1 => {
            for s in [-1, 1] {
                g.line(229, &pp![(24, 19), (24 + s * 11, 12), (24 + s * 14, 3)]);
                g.line(GOLD, &pp![(24 + s * 12, 10), (24 + s * 18, 8), (24 + s * 20, 4)]);
                g.gem(light, (24 + s * 14) as f64, 3., 2.);
            }
        }
        2 => {
            g.arc(208, 29., 11., 10., 0, 360);
            g.arc(227, 29., 11., 9., 0, 360);
            g.disk(INK, 29., 11., 8.);
            g.gem(231, 37., 6., 2.);
        }
        3 => {
            g.arc(GOLD, 24., 22., 20., 0, 360);
            for x in [9, 16, 24, 32, 39] {
                g.gem(225, x as f64, (11 + (24 - x as i64).abs() / 2) as f64, 7.);
            }
        }
        4 => {
            g.fill(54, &pp![(15, 13), (21, 31), (12 + d, 49), (1, 54), (8, 32), (5, 23)]);
            g.fill(98, &pp![(2, 14), (9, 6), (15, 11), (12, 22), (5, 25)]);
            g.fill(INK, &pp![(2, 15), (11, 13), (9, 21), (3, 21)]);
            g.line(203, &pp![(3, 17), (8, 16)]);
            g.line(203, &pp![(6, 23), (10, 24)]);
            g.line(99, &pp![(15, 13), (5, 23), (8, 32), (2, 49)]);
        }
        7 => {
            for x in (5..42).step_by(5) {
                let y = 9 + (18 - x as i64).abs() / 2;
                g.line(94, &pp![(18, 35), (x, y)]);
                g.gem(29, x as f64, (y + 3) as f64, 8.);
                g.gem(107, x as f64, y as f64, 6.);
                g.gem(light, (x - 2) as f64, (y - 1) as f64, 3.);
            }
        }
        9 => {
            g.fill(54, &pp![(14, 37), (8, 27), (1, 24), (7, 16), (3, 4), (14, 15), (20, 10), (16, 29)]);
            g.line(208, &pp![(2, 23), (10, 25), (6, 27)]);
            g.gem(220, 9., 19., 2.);
        }
        _ => {}
    }
    for i in 0..4 {
        g.gem(light, (3 + i * 13) as f64, (10 + super::pymod(i * 17 + d * 2 + cast * 3, 48)) as f64, (1 + i % 2) as f64);
    }
}

/// pixel.relic: the weapon in the main (or, with left, the off) hand
#[allow(clippy::too_many_arguments)]
fn relic(g: &mut Grid, h: i64, n: i64, metal: i64, light: i64, cast: i64, d: i64, left: bool, draw_hand: Option<(f64, f64)>) {
    let x = 38;
    if n == 0 {
        if h == 1 {
            g.line(137, &pp![(31, 26), (36, 38), (31, 51), (31, 26)]);
        } else if [2, 3, 5, 7, 8, 9].contains(&h) {
            g.line(137, &pp![(35, 55), (39, 29)]);
            g.gem(light, 39., 28., 3.);
        } else {
            g.fill(metal, &pp![(35, 43), (39, 41), (43, 53)]);
            g.line(231, &pp![(36, 43), (43, 53)]);
        }
        return;
    }
    if h == 0 && (2..=4).contains(&n) {
        if n == 2 {
            g.fill(metal, &pp![(36, 43), (40, 43), (45, 65), (41, 61)]);
            g.line(231, &pp![(38, 44), (45, 65)]);
        } else {
            g.fill(metal, &pp![(36, 38), (42, 37), (44, 10), (40, 17)]);
            g.line(231, &pp![(36, 38), (44, 10)]);
            g.line(light, &pp![(39, 36), (44, 15)]);
            if n == 4 {
                for y in [17, 25, 33] {
                    g.gem(light, 42., (y + d) as f64, 2.);
                }
            }
        }
        g.line(GOLD, &pp![(34, 40), (44, 40)]);
        g.gem(light, 39., 40., 3.);
        return;
    }
    if h == 1 {
        let hand = draw_hand.unwrap_or((0., 0.));
        if g.h == 40 {
            g.line(INK, &pp![(36, 17), (42, 26), (42, 47), (36, 58)]);
            g.line(GOLD, &pp![(35, 17), (40, 25), (41, 38), (40, 49), (35, 58)]);
            g.line(180, &[(35., 17.), hand, (35., 58.)]);
            g.line(137, &pp![(36, 38), (41, 38)]);
        } else {
            g.line(metal, &pp![(27, 17), (35, 25), (36, 38), (35, 49), (27, 58)]);
            g.line(230, &[(27., 17.), hand, (27., 58.)]);
        }
        g.line(light, &[hand, (44., 38.)]);
        if n >= 3 && g.h != 40 {
            g.arc(light, 16., 38., 21., -54, 54);
        }
    } else if [2, 3, 5, 7, 8, 9].contains(&h) {
        g.line(137, &pp![(x - 3, 65), (x, 20)]);
        g.line(metal, &pp![(x - 2, 65), (x + 1, 20)]);
        if h == 8 || h == 9 {
            g.fill(metal, &pp![(x, 6), (x + 3, 18), (x, 24), (x - 3, 18)]);
            g.line(231, &pp![(x, 7), (x - 2, 18)]);
            if h == 9 {
                g.line(light, &pp![(x - 5, 13), (x - 4, 22), (x, 24), (x + 4, 22), (x + 5, 13)]);
            }
        } else {
            g.arc(metal, x as f64, (18 + d) as f64, 5., 0, 360);
            g.gem(light, x as f64, (18 + d) as f64, (3 + cast) as f64);
            if h == 3 {
                g.line(231, &pp![(x, 10), (x, 26)]);
            }
            if h == 7 {
                for s in [-1, 1] {
                    g.gem(71, (x + 4 * s) as f64, 24., 4.);
                }
            }
        }
    } else if h == 6 {
        let a = if left { 9 } else { x };
        g.line(137, &pp![(a - 2, 50), (a, 27)]);
        g.fill(metal, &pp![(a - 6, 23), (a, 27), (a + 5, 23), (a + 6, 34), (a, 30), (a - 6, 34)]);
        g.line(light, &pp![(a - 6, 24), (a - 6, 34)]);
    } else {
        let (a, s) = if left { (10, -1) } else { (x, 1) };
        let y = if h == 0 { 59 - 5 * cast } else { 30 - 3 * cast };
        g.fill(metal, &pp![(a - 2, 44), (a + 2, 42), (a + 6 * s, y)]);
        g.line(if n >= 3 { light } else { 231 }, &pp![(a, 44), (a + 6 * s, y)]);
        g.line(GOLD, &pp![(a - 4, 45), (a + 4, 41)]);
        g.gem(light, a as f64, 43., 2.);
    }
}

/// pixel.crest: helm or hair, face and eyes
#[allow(clippy::too_many_arguments)]
fn crest(g: &mut Grid, h: i64, n: i64, helm: i64, cloth: i64, light: i64, d: i64) {
    let dark = shade(helm, -1);
    if [0, 8, 9].contains(&h) {
        if h == 0 && (n == 1 || n == 3) {
            g.fill(cloth, &pp![(24, 14), (19, 9), (8, 10 + d), (2, 15 + d), (10, 5), (21, 5), (26, 12)]);
            g.line(shade(cloth, 1), &pp![(5, 10 + d), (12, 6), (18, 6), (24, 10)]);
            if n >= 3 {
                g.fill(cloth, &pp![(24, 11), (14, 3), (6, 5), (1, 10 + d), (10, 8), (5, 18 + d), (19, 10)]);
                g.line(shade(cloth, 1), &pp![(2, 10 + d), (9, 5), (15, 4), (23, 10)]);
                g.line(shade(cloth, -1), &pp![(6, 16 + d), (14, 9), (21, 10)]);
            }
        }
        if h == 0 && n == 2 {
            g.fill(cloth, &pp![(20, 15), (18, 6), (24, 2), (28, 8), (26, 15)]);
            g.line(231, &pp![(21, 12), (20, 7), (24, 3)]);
        }
        if n == 4 {
            for x in [18, 24, 30] {
                let y = if x != 24 { 8. } else { 5. };
                g.gem(GOLD, x as f64, y, 4.);
                g.gem(light, x as f64, y, 2.);
            }
        }
        if n == 2 || (h != 0 && n >= 3) {
            for (x, s) in [(19, -1), (30, 1)] {
                g.fill(helm, &pp![(x, 21), (x + 7 * s, 7), (x + 6 * s, 15), (x, 24)]);
                g.line(GOLD, &pp![(x, 20), (x + 7 * s, 7)]);
            }
        }
        g.fill(dark, &pp![(18, 21), (19, 14), (25, 11), (31, 15), (31, 23), (26, 27), (19, 24)]);
        g.fill(helm, &pp![(18, 19), (20, 14), (25, 12), (31, 16), (31, 18)]);
        g.line(231, &pp![(19, 17), (22, 14), (26, 13)]);
        g.fill(INK, &pp![(20, 18), (32, 18), (31, 22), (22, 21)]);
        g.line(light, &pp![(23, 19), (26, 20)]);
        g.line(light, &pp![(30, 20), (31, 19)]);
        g.line(GOLD, &pp![(27, 13), (28, 23)]);
        if g.scale >= 1. {
            g.line(231, &pp![(21, 16), (25, 14), (27, 14)]);
            g.line(dark, &pp![(18, 18), (23, 17), (27, 18)]);
            g.line(light, &pp![(23, 19.5), (26, 20.5)]);
            g.line(helm, &pp![(23, 22), (28, 24), (31, 22)]);
            for x in [25, 27, 29] {
                g.line(INK, &pp![(x, 23), (x, 25)]);
            }
            g.line(231, &pp![(23, 19), (24, 19)]);
        }
        if n >= 3 {
            g.gem(light, 27., 15., 2.);
        }
        return;
    }
    let hair = [180, 179, 98, 230, 60, 54, 153, 211][h as usize];
    let face_ink = if h == 4 || h == 5 { light } else { INK };
    g.fill(hair, &pp![(16, 34), (17, 17), (24, 11), (31, 15), (32, 32), (26, 26), (20, 30)]);
    g.fill(if h == 4 || h == 5 { INK } else { 223 }, &pp![(20, 17), (30, 16), (30, 23), (26, 26), (21, 23)]);
    g.fill(shade(hair, 1), &pp![(17, 20), (21, 13), (31, 15), (24, 20), (25, 16), (19, 25)]);
    g.line(face_ink, &pp![(24, 21), (25, 21)]);
    g.line(face_ink, &pp![(29, 21), (30, 21)]);
    if g.scale >= 1. && h != 4 && h != 5 {
        g.fill(180, &pp![(21, 20), (23, 18), (22, 24), (20, 23)]);
        g.line(229, &pp![(23, 23), (25, 24), (28, 24)]);
        g.line(173, &pp![(26, 24), (27, 24)]);
        g.line(180, &pp![(23, 19), (25, 19.5)]);
        g.line(180, &pp![(28, 19.5), (30, 19)]);
        g.line(180, &pp![(22, 23), (25, 25), (27, 25)]);
        g.line(180, &pp![(27, 23), (28, 23)]);
        for x in [25, 30] {
            let xf = x as f64;
            g.line(INK, &pp![(x - 2, 20), (x, 20), (x, 22)]);
            g.line(231, &pp![(x - 1, 21), (x - 1, 22)]);
            g.line(60, &pp![(x, 21), (x, 22)]);
            g.line(INK, &[(xf - 0.5, 20.5), (xf - 0.5, 21.5)]);
            g.line(231, &pp![(x - 1, 20.5), (x - 1, 20.5)]);
        }
        g.line(shade(hair, -1), &pp![(18, 29), (21, 20), (23, 18)]);
        g.line(shade(hair, 1), &pp![(17, 23), (18, 29)]);
    }
    if h == 2 && [0, 2, 3, 4].contains(&n) {
        if n == 3 {
            g.line(GOLD, &pp![(17, 16), (24, 11), (31, 16)]);
            g.gem(light, 24., 11., 3.);
        }
    } else if h == 2 {
        g.fill(helm, &pp![(10, 18), (18, 13), (15, 3), (27, 8), (32, 15), (37, 17), (24, 16)]);
        g.line(GOLD, &pp![(11, 18), (24, 16), (35, 17)]);
        if n != 0 {
            g.gem(208, 15., 5., 4.);
        }
    } else if [1, 4, 5].contains(&h) {
        g.fill(helm, &pp![(15, 27), (19, 14), (25, 10), (32, 17), (23, 15)]);
        if h == 1 && n >= 2 {
            g.fill(light, &pp![(18, 19), (9, 12), (15, 21)]);
        }
        if h == 4 && n != 0 {
            g.fill(103, &pp![(22, 23), (31, 22), (26, 27)]);
        }
        if h == 5 && n >= 2 {
            g.fill(60, &pp![(12, 18), (20, 26), (31, 25), (36, 20), (30, 32), (16, 30)]);
        }
    } else if h == 3 && n >= 1 {
        g.arc(GOLD, 25., 10., 6., 0, 360);
    } else if h == 6 && n >= 1 {
        for x in [18, 30] {
            g.fill(helm, &pp![(x, 18), (x - 2, 8), (x + 4, 15)]);
        }
    }
    if n != 0 && (h == 3 || h == 7) {
        g.gem(light, 18., 16., 4.);
    }
    if n >= 3 {
        g.gem(GOLD, 21., 16., 2.);
    }
}

/// pixel.regalia: the off-hand item and shoulder pieces
#[allow(clippy::too_many_arguments)]
fn regalia(g: &mut Grid, h: i64, n: i64, off: i64, cloth: i64, light: i64, d: i64, cast: i64, dragon: bool) {
    if h == 0 {
        let x = 12 + cast;
        let split = if n == 4 && cast == 0 { 3 } else { 0 };
        let xf = x as f64;
        if n == 0 {
            g.disk(off, xf, 39., 9.);
            g.disk(24, xf, 39., 7.);
            g.arc(67, xf, 39., 6., 180, 330);
            g.gem(off, xf, 39., 3.);
        } else if n == 2 {
            g.fill(off, &pp![(4, 27), (19, 29), (19, 53), (11, 59), (4, 54)]);
            g.fill(24, &pp![(6, 30), (17, 31), (17, 52), (11, 56), (6, 52)]);
            g.line(GOLD, &pp![(11, 31), (11, 53)]);
            g.line(GOLD, &pp![(6, 37), (17, 37)]);
            g.gem(231, 11., 37., 3.);
        } else if n == 3 {
            for (r, color) in [(11., GOLD), (9., 25), (7., 67)] {
                g.disk(color, 12., 39., r);
            }
            for side in [-1, 1] {
                g.fill(229, &pp![(12, 25), (12 + side * 3, 36), (if side == 1 { 23 } else { 1 }, 39), (12 + side * 3, 42), (12, 53)]);
            }
            g.gem(light, 12., 39., 4.);
        } else {
            for s in [-1, 1] {
                let a = x + s * split;
                g.fill(off, &pp![(a, 29), (a + 8 * s, 33), (a + 7 * s, 43), (a, 52)]);
                g.fill(24, &pp![(a, 31), (a + 6 * s, 34), (a + 5 * s, 42), (a, 49)]);
                g.line(67, &pp![(a, 31), (a + 6 * s, 34), (a + 5 * s, 37)]);
            }
            if dragon {
                g.arc(GOLD, xf, 39., 5., 0, 360);
                g.gem(208, xf, 39., 4.);
            } else {
                g.line(GOLD, &pp![(x - 5, 39), (x + 5, 39)]);
                g.line(GOLD, &pp![(x, 33), (x, 46)]);
                g.gem(if n >= 3 { light } else { 229 }, xf, 39., (3 + cast) as f64);
            }
        }
        if dragon && (n == 2 || n == 3) {
            g.disk(130, xf, 39., 5.);
            g.gem(214, xf, 39., 4.);
        }
    }
    if n == 0 {
        return;
    }
    if h == 1 || h == 4 {
        for i in 0..1 + i64::from(n >= 2) {
            let y = 24 + 8 * i + d;
            g.fill(cloth, &pp![(23, 26), (11, y - 3), (1, y + 3), (10, y), (20, 29)]);
        }
        if h == 4 && n >= 3 {
            for x in [10, 13, 16] {
                g.gem(60, x as f64, 30., 4.);
            }
        }
    }
    if h == 2 && n >= 2 {
        g.fill(130, &pp![(3, 32 + d), (9, 35 + d), (16, 32 + d), (14, 40 + d), (9, 42 + d), (4, 40 + d)]);
        g.line(229, &pp![(3, 32 + d), (9, 35 + d), (16, 32 + d)]);
        g.gem(light, 9., (36 + d) as f64, 2.);
    }
    if h == 3 && n >= 3 {
        for x in [10, 16, 23, 30, 36] {
            g.gem(225, x as f64, (65 - (23 - x as i64).abs() / 3) as f64, 4.);
        }
    }
    if h == 5 {
        g.line(off, &pp![(12, 39), (8, 42), (8, 48)]);
        g.gem(light, 8., 49., 5.);
        if n >= 3 {
            for i in 0..10 {
                g.arc(off, (7 + 3 * i) as f64, (40 + pyround(10. * (i as f64 / 3.).sin())) as f64, 1., 0, 360);
            }
        }
    }
    if h == 6 {
        g.line(230, &pp![(20, 42), (22, 48), (24, 42)]);
        if n >= 2 {
            for i in 0..5 {
                g.gem(153, (11 + i * 2) as f64, (30 + i % 2) as f64, 4.);
            }
        }
        if n == 4 {
            g.fill(110, &pp![(3, 35), (7, 26), (6, 19), (12, 24), (17, 21), (16, 32), (9, 37)]);
            g.line(231, &pp![(3, 35), (9, 32), (14, 33)]);
            g.gem(51, 9., 29., 2.);
        }
    }
    if h == 7 && n >= 3 {
        g.line(71, &pp![(8, 45), (4, 33), (12, 24)]);
        for (x, y) in [(6, 30), (9, 41), (11, 25)] {
            g.gem(light, x as f64, y as f64, 3.);
        }
    }
    if h == 8 {
        g.line(GOLD, &pp![(18, 16), (15, 5), (23, 12)]);
    }
    if h == 9 {
        for i in 0..4 {
            g.gem(208, (18 + 3 * i) as f64, (26 + i % 2) as f64, 2.);
        }
    }
}

/// Eight breathing poses and a short action.
const ACTION: [i64; 16] = [0, 0, 0, 0, 0, 0, 0, 0, -1, -1, 2, 3, 3, 2, 1, 0];

/// pixel.preview_pose
pub fn preview_pose(t: f64, h: i64) -> (i64, i64) {
    let tick = ((t / 0.16 + 1e-6) as i64).rem_euclid(16);
    (tick % 8, ACTION[((tick + 3 * h) % 16) as usize])
}

/// pixel.limb: a tapered sleeve or greave
#[allow(clippy::too_many_arguments)]
fn limb(g: &mut Grid, a: (f64, f64), b: (f64, f64), wide: f64, narrow: f64, base: i64, edge: i64) {
    let (x, y) = a;
    let (u, v) = b;
    let length = 1f64.max((u - x).hypot(v - y));
    let (nx, ny) = ((v - y) / length, (x - u) / length);
    let rim = |r: f64| [(x - nx * r, y - ny * r), (u - nx * r * narrow / wide, v - ny * r * narrow / wide)];
    let (outer, inner) = (rim(wide), rim(-wide));
    g.fill(INK, &[outer[0], outer[1], inner[1], inner[0]]);
    let (p, q) = (rim(wide - 0.6), rim(0.6 - wide));
    g.fill(base, &[p[0], p[1], q[1], q[0]]);
    g.line(edge, &rim(wide - 1.));
}

#[allow(clippy::too_many_arguments)]
fn legs(g: &mut Grid, n: i64, armor: i64, trim: i64, lift: f64, lean: f64, cast: i64, kneel: bool) {
    let shade_ = shade(armor, -1);
    let half = (lift / 2.).floor();
    for side in [-1i64, 1] {
        let front = side > 0;
        let home = (23 + side * [6, 7, 8, 7, 9][n as usize]) as f64;
        let stride = if front { at(&[0, 1, 3, 4, -1], cast) } else { 0 } as f64;
        let up = if front && (cast == -1 || cast == 1) { 2. } else { 0. };
        let mut ankle = home + stride;
        let mut floor = 68. - up;
        let mut knee = home + if front { 2. } else { 1. } + lean + 0f64.max(half);
        let mut y = 54. + half;
        if kneel && !front {
            knee = 18.;
            y = 64.;
            ankle = 10.;
        }
        if kneel && front {
            knee = 35.;
            ankle = 34.;
        }
        let hip = ((23 + side * 4) as f64 + lean, 43. + lift);
        if g.slim {
            let tuck = g.tuck;
            knee += if front { 6. } else { 1. } * tuck;
            y -= if front { 12. } else { 6. } * tuck;
            ankle -= if front { 6. } else { 9. } * tuck;
            floor -= if front { 14. } else { 12. } * tuck;
            limb(g, hip, (knee, y), 3.05, 2.1, if !front { 60 } else { 103 }, shade_);
            limb(g, (knee, y), (ankle, floor - 3.), 2.64, 1.72, shade_, armor);
            g.fill(INK, &[(ankle - 2.6, floor - 5.), (ankle + 1.8, floor - 5.), (ankle + 5., floor - 2.), (ankle + 5., floor + 1.), (ankle - 2.6, floor + 1.)]);
            g.fill(shade_, &[(ankle - 1.8, floor - 4.), (ankle + 1.3, floor - 4.), (ankle + 4.2, floor - 1.), (ankle - 1.8, floor - 1.)]);
            g.line(armor, &[(ankle - 1., floor - 4.), (ankle + 1., floor - 4.), (ankle + 3.6, floor - 2.)]);
            g.line(trim, &[(ankle - 2., floor - 5.), (ankle + 1.6, floor - 5.)]);
            g.gem(INK, knee, y, 3.15);
            g.gem(armor, knee, y, 2.4);
            g.line(231, &[(knee - 1.4, y), (knee, y - 1.6)]);
            continue;
        }
        limb(g, hip, (knee, y), 4., 3., if !front { 60 } else { 103 }, shade_);
        limb(g, (knee, y + 1.), (ankle, floor - 4.), 3.7, 2.6, shade_, armor);
        g.fill(INK, &[(ankle - 3., floor - 5.), (ankle + 2., floor - 5.), (ankle + 7., floor - 2.), (ankle + 7., floor + 1.), (ankle - 4., floor + 1.)]);
        g.fill(shade_, &[(ankle - 3., floor - 5.), (ankle + 2., floor - 5.), (ankle + 6., floor - 2.), (ankle + 6., floor), (ankle - 3., floor)]);
        g.line(armor, &[(ankle - 2., floor - 4.), (ankle + 1., floor - 4.), (ankle + 5., floor - 2.)]);
        g.line(trim, &[(ankle - 3., floor - 5.), (ankle + 2., floor - 5.)]);
        if g.scale >= 1. {
            g.line(INK, &[(ankle - 3., floor - 7.), (ankle + 2., floor - 7.)]);
            g.line(trim, &[(ankle - 2., floor - 6.), (ankle, floor - 6.)]);
            g.line(INK, &[(ankle + 3., floor - 3.), (ankle + 2., floor - 1.)]);
            g.line(armor, &[(ankle + 3., floor - 1.), (ankle + 6., floor - 1.)]);
        }
        g.gem(INK, knee, y, 4.7);
        g.gem(armor, knee, y, 3.6);
        if g.scale >= 1. {
            g.line(231, &[(ankle + 3., floor - 2.), (ankle + 5., floor - 2.)]);
            g.line(INK, &[(ankle - 3., floor), (ankle + 6., floor)]);
            g.line(trim, &[(knee - 3., y), (knee, y + 2.), (knee + 3., y)]);
            g.line(231, &[(knee - 2., y - 1.), (knee, y - 3.)]);
        }
    }
}

fn arm(g: &mut Grid, shoulder: (f64, f64), hand: (f64, f64), armor: i64, trim: i64) {
    let (x, y) = shoulder;
    let (u, v) = hand;
    let (dx, dy) = (u - x, v - y);
    let dist = dx.hypot(dy).max(1.);
    let bend = 0f64.max(7.6f64.powf(2.) - dist.powf(2.) / 4.).sqrt();
    let elbow = ((x + u) / 2. - dy * bend / dist, (y + v) / 2. + dx * bend / dist);
    let shade_ = shade(armor, -1);
    if g.slim {
        limb(g, shoulder, elbow, 2.45, 1.85, shade_, armor);
        g.disk(INK, elbow.0, elbow.1, 2.1);
        limb(g, elbow, hand, 2.4, 1.65, armor, shade(armor, 1));
        g.line(trim, &[(u - 1.5, v - 1.7), (u + 1.5, v - 1.7)]);
        return;
    }
    limb(g, shoulder, elbow, 3.4, 2.6, shade_, armor);
    g.disk(INK, elbow.0, elbow.1, 2.9);
    g.disk(103, elbow.0, elbow.1, 1.8);
    limb(g, elbow, hand, 3.3, 2.4, armor, shade(armor, 1));
    g.line(trim, &[(u - 2., v - 2.), (u + 2., v - 2.)]);
}

fn glove(g: &mut Grid, x: f64, y: f64, armor: i64) {
    if g.slim {
        g.fill(INK, &[(x - 2.3, y - 1.8), (x + 1.7, y - 2.), (x + 2.2, y + 1.6), (x, y + 2.7), (x - 2.2, y + 1.5)]);
        g.fill(shade(armor, -1), &[(x - 1.4, y - 1.), (x + 1., y - 1.), (x + 1., y + 1.3), (x - 1., y + 1.)]);
        g.line(armor, &[(x - 1., y), (x + 1., y)]);
        let (u, v) = g.point(x - 1., y - 1.);
        g.dot(231, u, v);
        return;
    }
    g.fill(INK, &[(x - 3., y - 2.), (x + 2., y - 2.), (x + 3., y + 2.), (x + 1., y + 4.), (x - 2., y + 3.)]);
    g.fill(shade(armor, -1), &[(x - 2., y - 1.), (x + 1., y - 1.), (x + 2., y + 2.), (x - 1., y + 2.)]);
    if g.scale >= 1. {
        g.line(armor, &[(x - 2., y), (x + 1., y)]);
        g.line(armor, &[(x - 1., y + 1.5), (x + 1., y + 1.5)]);
        g.line(231, &[(x - 2., y - 1.), (x - 1., y - 1.)]);
        g.line(armor, &[(x + 2., y - 1.), (x + 2., y + 1.)]);
        if g.scale >= 2. {
            for offset in [-1.5, 0., 1.5] {
                let (u, v) = g.point(x + offset, y - 0.5);
                g.dot(231, u, v);
                let (u, v) = g.point(x + offset, y + 0.5);
                g.dot(INK, u, v);
            }
            g.line(INK, &[(x + 1., y + 1.), (x + 2., y)]);
            g.line(armor, &[(x + 1.5, y + 1.5), (x + 2.5, y + 0.5)]);
        }
    }
}

/// showcase.hero_parts(h, skin)["main"], ["accent"]
fn hero_parts(h: i64, skin: Option<i64>) -> (i64, i64) {
    let base = &DATA["showcase"]["hero"][h as usize];
    let mut main = super::colors::HERO[h as usize];
    let mut accent = super::int(&base["accent"]);
    if let Some(s) = skin.and_then(|s| DATA["showcase"]["skin"].get(s.to_string())) {
        if let Some(m) = s.get("main") {
            main = super::int(m);
        }
        if let Some(a) = s.get("accent") {
            accent = super::int(a);
        }
    }
    (main, accent)
}

fn skin_rarity(skin: i64) -> i64 {
    super::int(&DATA["cosmetics"]["skins"][skin as usize]["rarity"])
}

/// showcase.UNIFORMS: (cloth, trim)
fn uniform(u: i64) -> Option<(i64, i64)> {
    match u {
        1 => Some((81, 153)),
        2 => Some((177, 222)),
        _ => None,
    }
}

/// pixel.sprite: the hero at grid width w and design height `height`
#[allow(clippy::too_many_arguments)]
pub fn sprite(h: i64, n: i64, w: i64, height: i64, skin: Option<i64>, uniform_: i64, gear: [Option<i64>; 4], phase: i64, cast: i64, kneel: bool, pose: Option<&Pose>, prop: bool) -> Pixels {
    let mut g = Grid::new(w, height, if pose.is_some() { 48 } else { 0 });
    if let Some(pose) = pose {
        for _ in 0..12 {
            g.data.push(vec![None; w as usize]);
        }
        g.h += 12;
        g.tuck = pose.tuck;
        if pose.turn != 0. {
            g.turn = Some((pose.turn.cos(), pose.turn.sin()));
        }
    }
    let [mut body, mut cloth, light] = DYES[h as usize];
    if n == 0 {
        body = shade(body, -1);
    } else if n == 3 {
        cloth = [124, 61, 57, 183, 88, 54, 25, 29, 130, 52][h as usize];
    } else if n == 4 {
        body = [195, 157, 208, 230, 160, 99, 117, 218, 229, 130][h as usize];
        cloth = [24, 30, 52, 80, 53, 23, 25, 71, 94, 54][h as usize];
    }
    let mut trim = if n >= 2 { GOLD } else { shade(body, 1) };
    if let Some(s) = skin {
        let (main, accent) = hero_parts(h, Some(s));
        body = main;
        trim = accent;
        if skin_rarity(s) == 2 {
            cloth = shade(trim, -1);
        }
    }
    if let Some((c, t)) = uniform(uniform_) {
        cloth = c;
        trim = t;
    }
    let pick = |r: Option<i64>, base: i64| r.map_or(base, |r| RARITY[r as usize]);
    let (mut armor, mut helm, weapon, off) = (pick(gear[0], body), pick(gear[1], body), pick(gear[2], trim), pick(gear[3], trim));
    let north_star = h == 0 && n == 4 && skin.is_none();
    if north_star {
        trim = if gear[0].is_some() && uniform_ == 0 { armor } else { trim };
        armor = 153;
        helm = 189;
    }
    let shade_ = shade(armor, -1);
    let d = [0, 1, 2, 2, 1, 0, -1, -1][phase as usize];
    let breath = [0., -0.5, -1., -0.5, 0., 0.5, 1., 0.5][phase as usize];
    let mut lean = at(&[0., 0., 1., 2., -1.], cast);
    let mut lift = if kneel { 6. } else { breath + at(&[0., 0., 1., 1., 2.], cast) - if h == 5 && n == 4 { 2. } else { 0. } };
    if let Some(p) = pose {
        lean = p.lean;
        lift = breath + p.drop;
    }
    g.dy = lift;
    if north_star {
        bram::mantle(&mut g, phase, cast, if uniform_ != 0 { cloth } else { bram::NAVY });
    } else {
        mantle(&mut g, h, n, cloth, light, d, cast.max(0), skin == Some(1));
    }
    if g.slim {
        portraits::ribbons(&mut g, h, n, cloth, d, cast);
    }
    g.dy = 0.;
    if h == 5 && n == 4 {
        for i in 0..3 {
            let x = 16 + 8 * i;
            g.fill(97, &pp![(x - 5, 42), (x + 5, 42), (x + 4, 55), (x - 6 + d, 68), (x, 54)]);
            g.line(light, &pp![(x + 2, 51), (x + 1, 56), (x - 5 + d, 65)]);
        }
    } else {
        legs(&mut g, n, armor, trim, lift, lean, cast, kneel);
    }
    g.dx = lean;
    g.dy = lift;
    let robe = [2, 3, 5, 7].contains(&h);
    let hem = if robe { [49, 51, 54, 52, 54] } else { [45, 46, 48, 46, 49] }[n as usize];
    if robe {
        g.fill(shade_, &pp![(17, 39), (30, 39), (35, hem + 6), (28, hem - 3), (23, 47), (17, hem + 7), (11, hem + 5)]);
        g.line(trim, &pp![(11, hem + 4), (16, hem + 5), (20, hem - 3)]);
    } else {
        g.fill(shade_, &pp![(17, 39), (30, 39), (33, hem), (25, hem - 3), (14, hem)]);
    }
    g.fill(armor, &pp![(19, 41), (25, 41), (21, hem - 3), (13, hem - 1)]);
    g.fill(cloth, &pp![(22, 41), (28, 41), (29, hem + 2), (24, hem + 5), (20, hem + 1)]);
    g.line(trim, &pp![(20, hem), (24, hem + 4), (29, hem + 1)]);
    if height >= 72 {
        g.fill(shade(cloth, -1), &pp![(23, 44), (24, hem + 3), (28, hem + 1), (27, 45)]);
        g.line(trim, &pp![(22, 44), (20, hem), (24, hem + 4), (29, hem + 1), (28, 46)]);
        g.line(trim, &pp![(13, hem - 2), (18, hem - 3)]);
        for i in 0..3 {
            g.line(shade_, &pp![(15 + i, hem - 4), (19 + i, 44)]);
        }
    }
    if h == 7 && n >= 2 {
        for x in (14..36).step_by(5) {
            g.gem(71, x as f64, 51., 7.);
        }
    }
    if n >= 3 {
        let mut y = 47;
        while y < hem {
            g.gem(light, 24., y as f64, 2.);
            y += 5;
        }
    }
    g.fill(shade_, &pp![(14, 27), (32, 26), (29, 43), (18, 43)]);
    g.fill(armor, &pp![(15, 28), (31, 27), (29, 33), (25, 36), (16, 33)]);
    if height >= 72 {
        g.fill(shade(armor, 1), &pp![(17, 28), (24, 27), (22, 32), (19, 31)]);
        g.fill(shade_, &pp![(25, 35), (29, 28), (30, 32)]);
        for y in [34, 38] {
            g.fill(armor, &pp![(19, y - 1), (24, y + 2), (24, y + 4), (20, y + 2)]);
        }
        g.line(INK, &pp![(18, 41), (30, 41)]);
        g.line(INK, &pp![(18, 43), (30, 43)]);
    }
    if n == 0 {
        g.fill(cloth, &pp![(15, 27), (20, 26), (30, 39), (28, 42)]);
        g.line(180, &pp![(15, 27), (28, 42)]);
    }
    if n == 2 {
        g.fill(cloth, &pp![(17, 28), (29, 28), (27, 42), (20, 42)]);
        g.line(trim, &pp![(17, 28), (25, 34), (29, 28)]);
    }
    if n >= 3 {
        for y in [31, 35, 39] {
            g.line(trim, &pp![(18, y), (25, y + 3), (30, y)]);
        }
    }
    g.line(94, &pp![(17, 42), (30, 42)]);
    g.gem(GOLD, 24., 42., 2.);
    let df = d as f64;
    let mut hands = [(0., 0.); 2];
    for s in [-1i64, 1] {
        let x = (23 + s * 9) as f64;
        let (mut reach, mut wrist);
        if s > 0 {
            reach = at(&[37., 37., 38., 39., 35.], cast) - lean;
            wrist = at(&[42., 41., 38., 34., 39.], cast) + df * 0.6;
            if h == 1 {
                reach = at(&[36., 36., 37., 38., 33.], cast) - lean;
                wrist = at(&[38., 37., 35., 33., 39.], cast) + df * 0.5;
            }
        } else {
            reach = 10. + at(&[0., 1., 2., 3., -1.], cast);
            wrist = at(&[42., 42., 39., 36., 39.], cast) - df * 0.6;
            if [2, 3, 5, 7].contains(&h) {
                reach = at(&[8., 8., 7., 6., 10.], cast);
                wrist = at(&[43., 41., 37., 32., 40.], cast) - df * 0.6;
            }
            if h == 1 && n != 0 {
                reach = at(&[12., 14., 20., 24., 10.], cast);
                wrist = at(&[42., 41., 37., 33., 40.], cast);
            }
        }
        if let Some(p) = pose {
            (reach, wrist) = if s > 0 { p.right } else { p.left };
        }
        let a = reach;
        hands[usize::from(s > 0)] = (reach, wrist);
        arm(&mut g, (x, 30.), (reach, wrist), armor, trim);
        if n == 0 {
            continue;
        }
        let mut r = ([0, 4, 6, 7, 5][n as usize] + i64::from(h == 6)) as f64;
        if g.slim {
            r *= 0.8;
        }
        g.fill(armor, &[(x - r, 32.), (x - 3., 26.), (x + 2., 25.), (x + r, 31.), (x, 34.)]);
        g.line(trim, &[(x - r, 32.), (x, 34.), (x + r, 31.)]);
        g.line(shade(armor, 1), &[(x - 3., 27.), (x + 1., 26.)]);
        if height >= 72 {
            g.fill(shade_, &[(x - r, 31.), (x + 2., 29.), (x + r, 31.), (x, 33.)]);
            g.line(231, &[(x - 3., 27.), (x + 1., 26.)]);
            g.line(INK, &[(x - r, 33.), (x, 35.), (x + r, 32.)]);
        }
        if n >= 3 {
            g.gem(light, x, 30., 2.);
        }
        if h == 3 && n >= 2 {
            g.gem(225, a, wrist + 3., 6.);
        }
    }
    if n >= 1 {
        g.gem(light, 25., 31., (2 + i64::from(n >= 3)) as f64);
    }
    if height >= 72 {
        g.fill(cloth, &pp![(17, 23), (23, 25), (31, 23), (30, 28), (25, 30), (19, 28)]);
        g.line(trim, &pp![(17, 25), (24, 29), (30, 27)]);
        if n >= 3 {
            for side in [-1, 1] {
                for i in 0..5 {
                    g.gem(GOLD, (24 + side * (4 + 2 * i)) as f64, 34. - (i * i) as f64 / 3., 1.);
                }
            }
        }
    }
    if g.slim {
        portraits::cuirass(&mut g, h, n, armor, trim, cloth);
    }
    g.fill(INK, &pp![(20, 21), (28, 21), (28, 26), (24, 28), (19, 26)]);
    g.line(trim, &pp![(20, 26), (24, 28), (28, 26)]);
    g.dx = lean + [0., 0.5, 0.5, 0., 0., -0.5, -0.5, 0.][phase as usize];
    g.dy = (-1f64).max(lift - 1. + [0.5, 0., -0.5, 0., 0.5, 0., -0.5, 0.][phase as usize] + if cast == -1 { 0.5 } else { 0. });
    if g.slim {
        portraits::head(&mut g, h, n, helm, cloth, phase, cast);
    } else if north_star {
        bram::helm(&mut g, helm, phase, cast);
    } else {
        crest(&mut g, h, n, helm, cloth, light, d);
    }
    if n == 2 && !g.slim {
        field_crest(&mut g, h, helm, cloth, light, d);
    }
    if !g.slim && ![0, 8, 9].contains(&h) && phase == 6 && cast == 0 {
        let face = if h == 4 || h == 5 { INK } else { 223 };
        for x in [25, 30] {
            g.fill(face, &pp![(x - 2, 20), (x, 20), (x, 22), (x - 2, 22)]);
            g.line(if h == 4 || h == 5 { 103 } else { 94 }, &pp![(x - 2, 21), (x, 21)]);
        }
    }
    let (rx, ry) = hands[1];
    g.dx = lean + rx - if h == 1 { 36. } else { 37. };
    g.dy = lift + ry - if h == 1 { 38. } else { 42. };
    if !prop && n != 0 && (h == 8 || h == 9) {
        g.dy = (-4f64).max(g.dy);
    }
    let (lx, ly) = hands[0];
    let draw_hand = (36. + lx - rx, 38. + ly - ry);
    let mut hand_drawn = false;
    if prop {
        hand_drawn = motion::prop(&mut g, h, pose.expect("prop needs a pose"), weapon, phase, cast, n);
    } else if north_star {
        bram::blade(&mut g, weapon, cast, phase);
    } else {
        relic(&mut g, h, n, weapon, light, cast.max(0), d, false, Some(draw_hand));
    }
    g.dx = lean;
    g.dy = lift;
    if !prop && (h == 4 || h == 6) && n != 0 {
        g.dx += lx - 10.;
        g.dy += ly - 42.;
        relic(&mut g, h, n, weapon, light, cast.max(0), d, true, None);
        g.dx = lean;
        g.dy = lift;
    }
    if h == 5 {
        g.dx += lx - 8.;
        g.dy += ly - 42.;
    }
    if h == 0 {
        g.dx += lx - 10.;
        g.dy += ly - 42.;
    }
    if north_star {
        bram::shield(&mut g, off, cast, phase);
    } else {
        regalia(&mut g, h, n, off, cloth, light, d, i64::from(cast > 1), skin == Some(1));
    }
    g.dx = lean;
    g.dy = lift;
    if [2, 3, 5, 7].contains(&h) && cast > 1 {
        g.gem(light, lx, ly - 6., (cast + 1) as f64);
        g.line(231, &[(lx - 2., ly - 6.), (lx + 2., ly - 6.)]);
    }
    if !hand_drawn {
        glove(&mut g, rx, ry, armor);
    }
    if h != 0 {
        glove(&mut g, lx, ly, armor);
    }
    g.dx = 0.;
    if let Some(s) = skin {
        g.gem(trim, 20., 25., 2.);
        if skin_rarity(s) == 2 {
            for i in 0..4 {
                let a = (i as f64 + phase as f64 / 4.) * PI / 2.;
                g.gem(trim, 24. + 20. * a.cos(), 32. + 26. * a.sin(), 1.5);
            }
        }
    }
    for (rarity, (x, y)) in gear.iter().zip([(38., 38.), (25., 31.), (24., 15.), (12., 38.)]) {
        if let Some(r) = *rarity {
            if r >= 4 {
                let color = if phase == 1 {
                    231
                } else if r == 5 {
                    MYTHIC[(phase * 3 % MYTHIC.len() as i64) as usize]
                } else {
                    GOLD
                };
                g.gem(color, x, y, (1 + i64::from(phase == 1)) as f64);
            }
        }
    }
    if height <= 24 {
        g.dx = lean;
        g.line(INK, &pp![(20, 25), (28, 25)]);
        g.line(if [0, 4, 5, 8, 9].contains(&h) { light } else { INK }, &pp![(24, 19), (26, 19)]);
        if !(h == 5 && n == 4) {
            for side in [-1, 1] {
                let mut k = 23 + side * [6, 7, 8, 7, 9][n as usize];
                if side > 0 {
                    k += at(&[0, 1, 3, 4, -1], cast);
                }
                g.dx = 0.;
                g.dy = 0.;
                g.line(shade_, &pp![(k - 2, 59), (k + 2, 59)]);
                g.line(trim, &pp![(k - 2, 63), (k + 2, 63)]);
            }
            g.dx = lean;
            g.dy = lift;
        }
        if n >= 1 {
            g.gem(GOLD, 24., 31., 1.);
        }
        if n >= 2 {
            g.line(trim, &pp![(10, 31), (16, 29)]);
        }
        if n >= 3 {
            g.gem(light, 24., 42., 1.);
        }
        if n == 4 {
            g.gem(231, 24., 5., 2.);
        }
    }
    if height >= 72 {
        let raw = &g.data;
        let mut result = raw.clone();
        let keys = [armor, helm, cloth, trim, shade_];
        let rows = raw.len();
        for y in 1..rows.saturating_sub(1) {
            let row = &raw[y];
            for x in 1..row.len().saturating_sub(1) {
                let ink = row[x];
                let (above, below, left, right) = (raw[y - 1][x], raw[y + 1][x], row[x - 1], row[x + 1]);
                match ink {
                    None => {
                        if [above, below, left, right].iter().any(Option::is_some) {
                            result[y][x] = Some(INK);
                        }
                    }
                    Some(k) => {
                        if !g.slim && keys.contains(&k) && ((ink != below && ink == above) || (ink != right && ink == left)) {
                            result[y][x] = Some(shade(k, -1));
                        }
                    }
                }
            }
        }
        return result;
    }
    g.data
}

/// pixel.portrait: the battle rig and its props framed in a terminal panel
#[allow(clippy::too_many_arguments)]
pub fn portrait(h: i64, n: i64, w: i64, height: i64, skin: Option<i64>, uniform_: i64, gear: [Option<i64>; 4], phase: i64, cast: i64, kneel: bool) -> Pixels {
    let ms = match cast {
        -1 => -160.,
        0 => 1000.,
        1 => 125.,
        2 => 65.,
        _ => -30.,
    };
    let mut rig = motion::sample(h as usize, ms);
    if kneel {
        rig.drop = 6.;
        rig.tuck = 0.7;
    }
    let scale = match height {
        18 => 16,
        40 => 36,
        x => x,
    };
    let full = w.max(scale * 2 + 8);
    let grid = sprite(h, n, full, scale, skin, uniform_, gear, phase, cast, kneel, Some(&rig), true);
    let end = (48 + scale) as usize;
    let top = grid.iter().position(|row| row.iter().any(Option::is_some)).unwrap_or(48);
    let start = top.min(end - height as usize);
    let mut rows: Vec<Vec<Option<i64>>> = grid[start..end.min(grid.len())].to_vec();
    let height_u = height as usize;
    if rows.len() > height_u {
        let len = rows.len();
        rows = (0..height_u).map(|i| rows[pyround((i * (len - 1)) as f64 / (height_u - 1) as f64) as usize].clone()).collect();
    }
    let wu = w as usize;
    let cols: Vec<usize> = (0..full as usize).filter(|&x| rows.iter().any(|r| r[x].is_some())).collect();
    if cols.is_empty() {
        return vec![vec![None; wu]; height_u];
    }
    let (left, right) = (cols[0] as i64, *cols.last().unwrap_or(&0) as i64 + 1);
    let origin = left.min((right - w).max((full - w) / 2)) as usize;
    if right - left <= w {
        return rows.iter().map(|r| r[origin..origin + wu].to_vec()).collect();
    }
    let mid = full / 2;
    let half = w / 2;
    let indices: Vec<usize> = (0..w)
        .map(|x| {
            let v = if x < half {
                pyround(left as f64 + ((mid - left) * x) as f64 / half as f64)
            } else {
                pyround(mid as f64 + ((right - 1 - mid) * (x - half)) as f64 / (w - 1 - half).max(1) as f64)
            };
            v as usize
        })
        .collect();
    rows.iter().map(|r| indices.iter().map(|&x| r[x]).collect()).collect()
}

/// showcase.gear_tints: rarity of the worn weapon, armour, helmet and off-hand
pub fn gear_tints(g: &Map<String, Value>, h: i64) -> [Option<i64>; 4] {
    let worn = g.get("gear").and_then(|x| x.get(h as usize)).and_then(Value::as_array).cloned().unwrap_or_default();
    let pick = |slot: usize| worn.get(slot).filter(|i| super::truthy(i)).and_then(|i| i.get(2)).and_then(Value::as_i64);
    // (armor, helm, weapon, off) as pixel.rows reads them
    [pick(1), pick(3), pick(0), pick(7)]
}

/// pixel.rows: a hero portrait as (text, colours) cell rows
#[allow(clippy::too_many_arguments)]
pub fn rows(g: &Map<String, Value>, h: i64, n: i64, skin: Option<i64>, t: f64, size: (i64, i64), cast: i64, kneel: bool) -> Vec<super::Row> {
    let parts = gear_tints(g, h);
    let uniform_ = g.get("uniform").and_then(|u| u.get(h.to_string())).map_or(0, super::int);
    let (phase, cast) = if super::truthy(g.get("_still").unwrap_or(&Value::Null)) {
        (0, 0)
    } else if super::truthy(g.get("_motion_preview").unwrap_or(&Value::Null)) && g.get("effects").and_then(Value::as_str) != Some("low") {
        preview_pose(t, h)
    } else {
        (((t / 0.16) as i64).rem_euclid(8), cast)
    };
    blocks(&portrait(h, n, size.0, size.1, skin, uniform_, parts, phase, cast, kneel))
}

/// pixel.blocks: two pixel rows to one row of half blocks
pub fn blocks(grid: &Pixels) -> Vec<super::Row> {
    let mut out = vec![];
    for pair in grid.as_chunks::<2>().0 {
        let (upper, lower) = (&pair[0], &pair[1]);
        let mut chars = String::new();
        let mut colors = vec![];
        for (a, b) in upper.iter().zip(lower) {
            match (a, b) {
                (None, None) => {
                    chars.push(' ');
                    colors.push(Tint::No);
                }
                (None, Some(b)) => {
                    chars.push('▄');
                    colors.push(Tint::C(*b));
                }
                (Some(a), None) => {
                    chars.push('▀');
                    colors.push(Tint::C(*a));
                }
                (Some(a), Some(b)) if a == b => {
                    chars.push('█');
                    colors.push(Tint::C(*a));
                }
                (Some(a), Some(b)) => {
                    chars.push('▀');
                    colors.push(Tint::Bg(*a, false, *b));
                }
            }
        }
        out.push((chars, colors));
    }
    out
}

pub fn grid_json(grid: &Pixels) -> Value {
    json!(grid)
}
