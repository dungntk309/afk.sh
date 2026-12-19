//! afk_sh/portraits.py: costume and portrait layers in the battle rig's joint space.
use super::pixel::Grid;
use crate::pp;
use std::f64::consts::PI;

const INK: i64 = 234;
const GOLD: i64 = 221;
const WHITE: i64 = 231;
const HAIR: [[i64; 3]; 10] = [
    [24, 67, 153],
    [130, 215, 229],
    [53, 98, 147],
    [103, 189, 231],
    [17, 60, 141],
    [53, 97, 183],
    [60, 110, 195],
    [125, 211, 224],
    [136, 222, 230],
    [52, 160, 209],
];
const GLOW: [i64; 10] = [51, 121, 215, 219, 203, 141, 159, 217, 229, 208];

/// portraits.ribbons: long secondary motion behind the shoulders
pub fn ribbons(g: &mut Grid, h: i64, n: i64, _cloth: i64, d: i64, cast: i64) {
    let h = super::game::art_id(h);
    let [dark, mid, lit] = HAIR[h as usize];
    let length = [16, 23, 27, 32, 37][n as usize];
    let c3 = i64::from(cast == 3);
    if [0, 4, 6, 9].contains(&h) {
        let (shade, base, rim) = if h != 6 { (52, 160, 203) } else { (24, 39, 159) };
        for k in 0..2 {
            let x = (19 - length + 7 * k) as f64;
            let y = (34 + 8 * k) as f64 + (if k != 0 { d } else { -d }) as f64 * 1.7 - (4 * c3) as f64;
            g.fill(shade, &pp![(20, 24), (9, 27), (x + 5., y - 4.), (x - 3., y + 2.), (x + 9., y), (x + 4., y + 5.), (12, 32), (21, 30)]);
            g.fill(base, &pp![(18, 25), (8, 28), (x + 1., y), (x + 8., y - 1.), (13, 30)]);
            g.line(rim, &pp![(18, 25), (10, 27), (x + 4., y - 3.)]);
        }
    } else if [1, 3, 7, 8].contains(&h) {
        for k in 0..3 {
            let x = 13. - length as f64 * 0.48 - (k * 2) as f64 + d as f64;
            let y = (38 + 5 * k + n * 2 - 7 * c3) as f64;
            g.fill(dark, &pp![(21, 12), (12, 17), (10, 28), (x, y - 6.), (x - 4., y), (x + 5., y - 2.), (18, 32), (22, 24)]);
            g.fill(mid, &pp![(18, 14), (13, 19), (12, 28), (x, y - 3.), (x + 7., y - 8.), (17, 29)]);
            g.line(lit, &pp![(15, 18), (12, 26), (x + 2., y - 6.)]);
        }
    } else {
        for k in 0..2 + n {
            let x = (7 - 2 * k) as f64 + 2. * ((k + d) as f64).cos();
            let y = (23 + 6 * k) as f64 + 3. * ((k + d) as f64).sin();
            g.gem(98, x, y, 3.);
            g.gem(GLOW[h as usize], x, y, 1.6);
        }
    }
}

/// portraits.head
pub fn head(g: &mut Grid, h: i64, n: i64, metal: i64, _cloth: i64, phase: i64, cast: i64) {
    let h = super::game::art_id(h);
    let [dark, mid, lit] = HAIR[h as usize];
    let aura = GLOW[h as usize];
    let wind = (phase as f64 * PI / 4.).sin() * 2. - (2 * i64::from(cast == 3)) as f64;
    if h == 0 || h == 9 {
        if h == 0 {
            g.fill(52, &pp![(24, 15), (22, 6), (14, 4), (4., 10. + wind), (10., 10. + wind), (4., 17. + wind), (18, 12)]);
            g.fill(160, &pp![(23, 10), (19, 5), (14, 5), (6., 10. + wind), (13., 8. + wind), (20, 11)]);
            g.line(210, &pp![(8., 9. + wind), (15, 5), (20, 6)]);
        } else {
            for k in 0..3 {
                g.fill(88, &pp![(27, 17 + k * 3), (15, 9 + k * 5), ((5 - k * 3) as f64, (5 + k * 6) as f64 + wind), (14, 20 + k * 3)]);
                g.line(208, &pp![(23, 15 + k * 3), ((7 - k * 3) as f64, (6 + k * 6) as f64 + wind)]);
            }
        }
        let base = if h == 0 { metal } else { 60 };
        g.fill(INK, &pp![(15, 15), (20, 9), (28, 9), (34, 15), (33, 24), (28, 28), (17, 24)]);
        g.fill(if h == 0 { 60 } else { 52 }, &pp![(16, 16), (21, 10), (28, 10), (33, 15), (20, 23), (16, 21)]);
        g.fill(base, &pp![(16, 16), (21, 10), (27, 10), (33, 15), (27, 14), (20, 17)]);
        g.line(WHITE, &pp![(18, 14), (22, 10), (27, 10), (30, 12)]);
        g.fill(INK, &pp![(17, 18), (27, 14), (34, 16), (33, 21), (25, 23)]);
        g.fill(base, &pp![(20, 20), (27, 22), (33, 20), (32, 24), (28, 27), (22, 24)]);
        g.line(GOLD, &pp![(16, 17), (27, 14), (33, 15)]);
        for x in [25, 27, 29, 31] {
            g.line(INK, &pp![(x, 23), (x, 24 + i64::from(x == 27 || x == 29))]);
        }
        g.line(aura, &pp![(21, 17), (26, 19), (27, 19)]);
        g.line(WHITE, &pp![(24, 18), (26, 19)]);
        g.line(aura, &pp![(30, 19), (33, 17)]);
        g.fill(GOLD, &pp![(27, 14), (29, 9), (30, 15), (28, 21)]);
        for k in 0..1 + n.min(2) {
            let x = 10 - k * 3;
            g.fill(136, &pp![(19, 19 + k), (x, 14 - k * 3), (x - 2, 7 - k * 2), (18, 14 + k)]);
            g.line(229, &pp![(19, 17 + k), (x + 1, 13 - k * 3), (x - 2, 7 - k * 2)]);
        }
        if h == 9 {
            for x in [21, 30] {
                g.fill(172, &pp![(x - 2, 14), (x - 6, 8), (x - 5, 1), (x + 2, 12)]);
                g.line(229, &pp![(x - 3, 10), (x - 5, 1)]);
            }
            g.line(208, &pp![(22, 22), (28, 25), (33, 21)]);
        }
        g.gem(aura, 17., 19., 2.);
    } else {
        g.fill(dark, &pp![(14, 23), (15, 13), (21, 8), (29, 9), (34, 14), (32, 28), (26, 24), (17, 33)]);
        if h == 1 || h == 7 {
            g.fill(180, &pp![(22, 22), (11, 16), (16, 24), (22, 25)]);
            g.line(229, &pp![(13, 18), (20, 21)]);
        }
        let face = if h == 5 { 17 } else { 223 };
        g.fill(if h != 5 { 173 } else { 54 }, &pp![(19, 16), (30, 13), (33, 18), (32, 24), (27, 28), (19, 24)]);
        g.fill(face, &pp![(21, 15), (30, 13), (32, 18), (32, 23), (28, 26), (23, 25), (21, 22)]);
        for x in [25, 31] {
            g.line(INK, &pp![(x - 2, 19), (x, 20)]);
            if phase != 6 || cast != 0 {
                g.line(INK, &pp![(x, 20), (x, 22)]);
                g.line(if h == 4 || h == 5 { aura } else { dark }, &pp![(x - 1, 20), (x - 1, 22)]);
                let (u, v) = g.point((x - 1) as f64, 20.);
                g.dot(WHITE, u, v);
            } else {
                g.line(INK, &pp![(x - 2, 21), (x, 21)]);
            }
        }
        g.line(173, &pp![(27, 24), (29, 24)]);
        g.fill(mid, &pp![(13, 16), (18, 9), (26, 8), (32, 11), (35, 17), (30, 15), (28, 19), (26, 14), (20, 21), (20, 29), (15, 23)]);
        g.fill(lit, &pp![(14, 16), (19, 10), (27, 9), (31, 12), (24, 11), (18, 17), (21, 12)]);
        g.line(dark, &pp![(24, 12), (18, 21), (18, 26)]);
        g.line(lit, &pp![(20, 19), (24, 14)]);
        if h == 1 {
            g.fill(22, &pp![(11, 26), (14, 12), (24, 6), (31, 10), (35, 16), (27, 12), (18, 16), (14, 28)]);
            g.line(121, &pp![(13, 21), (17, 14), (26, 11), (34, 15)]);
            g.fill(157, &pp![(17, 14), (9., 10. + wind), (5., 3. + wind), (14, 7)]);
        }
        if h == 2 {
            g.fill(17, &pp![(7, 15), (16, 9), (15, 3), (7., 6. + wind), (13, 0), (24, 2), (33, 12), (40, 14), (36, 17), (21, 14)]);
            g.fill(55, &pp![(12, 14), (20, 4), (11., 4. + wind), (16, 1), (24, 3), (31, 12)]);
            g.line(141, &pp![(10, 14), (25, 11), (38, 15)]);
            g.line(GOLD, &pp![(15, 10), (26, 8), (30, 11)]);
            g.gem(215, 24., 10., 2.);
        }
        if h == 3 {
            g.arc(GOLD, 24., 7., 11., 185, 350);
            for k in 0..5 {
                g.gem(229, (14 + 5 * k) as f64, 6. - 3. * (k as f64 * 0.785).sin(), 1.5);
            }
            g.fill(231, &pp![(17, 19), (9, 14), (7, 8), (15, 12)]);
            g.gem(218, 17., 17., 3.);
        }
        if h == 4 {
            g.fill(INK, &pp![(19, 23), (27, 21), (33, 23), (30, 29), (22, 28)]);
            g.line(203, &pp![(21, 23), (27, 22), (32, 23)]);
            for k in 0..3 {
                g.fill(60, &pp![(22, 13), ((10 - 3 * k) as f64, (12 + k * 5) as f64 + wind), (18, 7 + k * 4)]);
                g.line(141, &pp![(18, 9 + k * 4), ((10 - 3 * k) as f64, (12 + k * 5) as f64 + wind)]);
            }
        }
        if h == 5 {
            g.fill(54, &pp![(10, 29), (12, 13), (24, 4), (31, 10), (36, 19), (26, 13), (20, 20), (19, 30)]);
            g.line(141, &pp![(15, 27), (17, 16), (26, 11), (35, 18)]);
            g.arc(183, 22., 9., 6., 110, 310);
            g.gem(121, 26., 12., 2.);
        }
        if h == 6 {
            for k in 0..4 {
                g.fill(103, &pp![(18, 18 + k * 3), (6., (14 + k * 4) as f64 + wind), (11, 21 + k * 4), (15, 24 + k * 3)]);
                g.line(195, &pp![(7., (15 + k * 4) as f64 + wind), (16, 18 + k * 3)]);
            }
            for x in [14, 28] {
                g.fill(153, &pp![(x, 13), (x - 2, 2), (x + 7, 11)]);
                g.fill(60, &pp![(x + 1, 10), (x, 5), (x + 4, 10)]);
            }
            g.line(51, &pp![(23, 22), (24, 24)]);
        }
        if h == 7 {
            for k in 0..5 {
                let a = k as f64 * 1.257;
                g.gem(211, 17. + 4. * a.cos(), 13. + 4. * a.sin(), 3.);
            }
            g.gem(229, 17., 13., 2.);
            g.fill(114, &pp![(18, 11), (13, 2), (19, 5), (21, 11)]);
        }
        if h == 8 {
            for k in 0..4 {
                let x = 6 + k * 2;
                g.fill(229, &pp![(17, 21), (x, 13 - k * 2), (x, 8 - k * 2), (20, 16)]);
                g.line(WHITE, &pp![(x, 8 - k * 2), (18, 17)]);
            }
            g.line(GOLD, &pp![(17, 15), (27, 13), (32, 15)]);
            g.gem(51, 27., 14., 2.);
        }
        g.gem(GOLD, 19., 24., 1.5);
    }
    if n >= 2 {
        g.line(GOLD, &pp![(17, 26), (23, 29), (29, 27)]);
        g.gem(aura, 23., 29., 2.);
    }
    if n >= 3 {
        for k in 0..3 {
            g.gem(229, (19 + 6 * k) as f64, (6 - i64::from(k == 1) * 3) as f64, if n == 3 { 2. } else { 3. });
        }
    }
    if n == 4 {
        for k in [-1, 1] {
            g.line(GOLD, &pp![(24 + k * 9, 6), (24 + k * 16, 0), (24 + k * 14, 7)]);
            g.gem(aura, (24 + k * 16) as f64, 0., 2.);
        }
        g.gem(WHITE, 25., 3., 1.5);
    }
}

/// portraits.cuirass
pub fn cuirass(g: &mut Grid, h: i64, n: i64, armor: i64, trim: i64, cloth: i64) {
    let h = super::game::art_id(h);
    let gem = GLOW[h as usize];
    let broad = [0, 6, 9].contains(&h);
    g.fill(INK, &pp![(16, 30), (31, 30), (28, 40), (22, 43), (18, 38)]);
    for k in 0..3 {
        let y = 30 + k * 3;
        let w = (if broad { 8 } else { 6 }) - k;
        g.fill(if k != 1 { armor } else { cloth }, &pp![(24 - w, y), (24, y + 2), (24 + w, y), (24 + w - 1, y + 3), (24, y + 5), (25 - w, y + 3)]);
        g.line(trim, &pp![(24 - w, y), (24, y + 3), (24 + w, y)]);
    }
    if [1, 4, 6].contains(&h) {
        g.fill(94, &pp![(14, 27), (17, 27), (30, 40), (28, 41)]);
        g.line(180, &pp![(16, 28), (29, 41)]);
    }
    if [2, 3, 5, 7].contains(&h) {
        for k in 0..3 {
            g.gem(gem, 24., (33 + 3 * k) as f64, 1.3);
        }
        g.line(GOLD, &pp![(18, 38), (23, 41), (29, 38)]);
    }
    if h == 8 || h == 9 {
        for k in [-1, 1] {
            g.fill(trim, &pp![(24, 34), (24 + 10 * k, 27), (24 + 7 * k, 34), (24, 38)]);
        }
    }
    for s in [-1i64, 1] {
        let x = (24 + s * 9) as f64;
        let sf = s as f64;
        let w = 4. + n as f64 * 0.6 + f64::from(u8::from(broad));
        g.fill(INK, &[(x - sf * 4., 31.), (x, 25.), (x + sf * w, 28.), (x + sf * w, 33.), (x, 35.)]);
        g.fill(armor, &[(x - sf * 3., 31.), (x, 26.), (x + sf * w, 28.), (x + sf * (w - 1.), 31.), (x, 34.)]);
        g.line(WHITE, &[(x - sf * 2., 29.), (x, 26.), (x + sf * (w - 1.), 28.)]);
        g.line(trim, &[(x, 34.), (x + sf * (w - 1.), 31.)]);
        if n >= 1 {
            g.gem(gem, x + sf * 2., 30., 1.8);
        }
    }
    g.gem(INK, 24., 32., 3.4);
    g.gem(gem, 24., 32., 2.3);
    g.gem(WHITE, 24., 31., 1.);
}
