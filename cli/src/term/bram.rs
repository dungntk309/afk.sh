//! afk_sh/bram.py: Bram, Northern Star, layered on the shared 48 x 72 rig.
use super::pixel::Grid;
use crate::pp;
use std::f64::consts::PI;

pub const NAVY: i64 = 17;
const FOLD: i64 = 60;
const RED: i64 = 88;
const RUBY: i64 = 161;
const GOLD: i64 = 179;
const SUN: i64 = 229;
const ICE: i64 = 51;
const WHITE: i64 = 231;
const DARK: i64 = 234;

pub fn mantle(g: &mut Grid, phase: i64, cast: i64, cloth: i64) {
    let extra = 12f64.min(0f64.max(g.w as f64 / g.scale - 48.) / 2.);
    let t = phase as f64 * PI / 4.;
    let c0 = cast.max(0) as f64;
    for i in 0..3 {
        let fi = i as f64;
        let top = (23 + i * 3) as f64;
        let edge = (58 + i * 4) as f64;
        let seam = |k: i64| -> (f64, f64) {
            let u = k as f64 / 12.;
            let wave = (t - 5. * u + fi).sin();
            (
                20. + fi * 3. - (16. - fi + extra) * u - (3. + extra * 0.4) * (PI * u).sin() + u * (wave * 2. - c0),
                top + (edge - top) * u + u * (3. * (t - 4. * u + fi).cos() - c0),
            )
        };
        let spine: Vec<(f64, f64)> = (0..13).map(seam).collect();
        let strip = |g: &mut Grid, a: f64, b: f64, color: i64| {
            let mut pts: Vec<(f64, f64)> = spine.iter().map(|&(x, y)| (x + a, y)).collect();
            for (k, &(x, y)) in spine.iter().enumerate().rev() {
                pts.push((x + b, y - 6. * k as f64 / 12.));
            }
            g.fill(color, &pts);
        };
        strip(g, 0., 12., RED);
        strip(g, 0., 9., if i == 1 { cloth } else { NAVY });
        strip(g, 2., 4., if i != 1 { FOLD } else { RUBY });
        if g.scale >= 1. {
            let pts: Vec<(f64, f64)> = spine[5..11].iter().map(|&(x, y)| (x + 1., y)).collect();
            g.line(GOLD, &pts);
            let (x, y) = spine[10];
            g.gem(SUN, x + 2., y, 1.);
        }
    }
    g.arc(GOLD, 25., 22., 17., 184, 357);
    for i in 0..7 {
        let fi = i as f64;
        let a = (198. + 24. * fi + 3. * t.sin()).to_radians();
        let r = 18. + (t + fi).cos() * 1.2;
        let (x, y) = (25. + r * a.cos(), 22. + r * a.sin());
        let size = if i == 3 { 3. } else { 2. };
        g.gem(GOLD, x, y, size);
        g.gem(if (phase + i) % 8 == 0 || cast == 3 { WHITE } else { ICE }, x, y, size - 1.);
    }
    for i in 0..4 {
        let x = if i < 2 { 5. } else { 43. };
        let y = 14. + 10. * (i % 2) as f64 + 2. * (t + i as f64).sin();
        g.gem(117, x, y, 2.);
        let (u, v) = g.point(x, y);
        g.dot(WHITE, u, v);
    }
}

pub fn helm(g: &mut Grid, metal: i64, phase: i64, cast: i64) {
    g.fill(FOLD, &pp![(19, 20), (28, 20), (28, 27), (23, 29), (17, 25)]);
    g.line(RUBY, &pp![(16, 24), (23, 27), (28, 26)]);
    g.line(GOLD, &pp![(17, 25), (23, 28), (28, 27)]);
    g.fill(DARK, &pp![(17, 16), (20, 12), (26, 11), (32, 15), (32, 23), (29, 26), (19, 23)]);
    g.fill(103, &pp![(18, 16), (21, 13), (26, 12), (31, 15), (28, 21), (18, 20)]);
    g.fill(metal, &pp![(19, 16), (23, 13), (26, 12), (31, 15), (25, 14)]);
    g.fill(WHITE, &pp![(23, 13), (26, 12), (29, 14)]);
    g.fill(DARK, &pp![(20, 18), (26, 15), (32, 16), (31, 21), (25, 21)]);
    g.fill(metal, &pp![(21, 19), (30, 20), (31, 24), (28, 25), (22, 23)]);
    g.line(GOLD, &pp![(18, 18), (26, 15), (31, 16)]);
    if g.scale >= 1. {
        for x in [24, 26, 28, 30] {
            g.line(NAVY, &pp![(x, 21), (x, 22 + i64::from(x >= 26))]);
        }
        g.line(WHITE, &pp![(23, 19), (30, 20), (31, 23)]);
        g.gem(GOLD, 20., 19., 2.);
    }
    if g.h == 40 {
        for x in [25, 29] {
            g.line(NAVY, &pp![(x, 21), (x, 23)]);
        }
    }
    g.line(if cast == 3 || phase == 2 { WHITE } else { ICE }, &pp![(24, 18), (28, 17), (31, 18)]);
}

pub fn shield(g: &mut Grid, metal: i64, cast: i64, phase: i64) {
    let (x, y) = (11., 41.);
    g.fill(metal, &pp![(2, 35), (12, 29), (21, 34), (18, 47), (10, 56), (3, 46)]);
    g.fill(NAVY, &pp![(4, 36), (12, 31), (19, 35), (16, 46), (10, 53), (5, 45)]);
    g.fill(24, &pp![(5, 36), (12, 32), (10, 51), (6, 45)]);
    if g.scale >= 1. {
        g.line(SUN, &pp![(2, 35), (12, 29), (21, 34)]);
        g.line(GOLD, &pp![(5, 37), (9, 35), (11, 36), (15, 34), (18, 36)]);
        g.line(GOLD, &pp![(6, 44), (9, 46), (10, 50), (12, 46), (16, 43)]);
    }
    let r = (5 + cast.max(0) / 2) as f64;
    g.gem(ICE, x, y, r);
    g.line(WHITE, &[(x - r, y), (x + r, y)]);
    g.line(WHITE, &[(x, y - r), (x, y + r)]);
    g.gem(if phase == 3 { WHITE } else { ICE }, 12., 31., 1.5);
}

pub fn blade(g: &mut Grid, metal: i64, cast: i64, phase: i64) {
    let angle: f64 = super::at(&[0., 0.10, 0.19, 0.25, -0.25], cast);
    let (c, s) = (angle.cos(), angle.sin());
    let p = |u: f64, v: f64| (37. + u * c + v * s, 42. + v * c - u * s);
    let shape = |g: &mut Grid, color: i64, pts: &[(f64, f64)]| {
        let v: Vec<(f64, f64)> = pts.iter().map(|&(u, w)| p(u, w)).collect();
        g.fill(color, &v);
    };
    shape(g, 103, &pp![(-2, 5), (2, 5), (2, 21), (0, 27), (-2, 21)]);
    shape(g, WHITE, &pp![(0, 6), (2, 6), (1, 21), (0, 26)]);
    g.line(if cast != 0 { ICE } else { 153 }, &[p(0., 7.), p(0., 23.)]);
    g.line(metal, &[p(0., -2.), p(0., 6.)]);
    shape(g, metal, &pp![(-5, 7), (-4, 5), (0, 4), (4, 5), (5, 7), (0, 6)]);
    let (x, y) = p(0., 5.);
    g.gem(ICE, x, y, 1.5);
    if cast == 3 {
        g.arc(117, 37., 42., 7., 22, 76);
        g.arc(WHITE, 37., 42., 6., 30, 65);
    } else if cast == 0 {
        let (x, y) = p(-1., (8 + phase * 2) as f64);
        g.gem(WHITE, x, y, 1.);
    }
}
