//! afk_sh/motion.py: key poses for terminal combat and the held props.
//! Coordinates are relative to the torso.
use super::pixel::Grid;
use serde_json::{json, Value};
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub lean: f64,
    pub drop: f64,
    pub left: (f64, f64),
    pub right: (f64, f64),
    pub angle: f64,
    pub draw: f64,
    pub tuck: f64,
    pub turn: f64,
}

impl Pose {
    pub fn json(&self) -> Value {
        json!([self.lean, self.drop, [self.left.0, self.left.1], [self.right.0, self.right.1], self.angle, self.draw, self.tuck, self.turn])
    }
    pub fn from_json(v: &Value) -> Pose {
        let f = |x: &Value| x.as_f64().unwrap_or(0.);
        Pose {
            lean: f(&v[0]),
            drop: f(&v[1]),
            left: (f(&v[2][0]), f(&v[2][1])),
            right: (f(&v[3][0]), f(&v[3][1])),
            angle: f(&v[4]),
            draw: f(&v[5]),
            tuck: f(&v[6]),
            turn: f(&v[7]),
        }
    }
}

// milliseconds from contact, torso x/y, left and right grip, angle, string tension
pub const KEYS: [&[[f64; 9]]; 10] = [
    &[
        [-340.0, 0.0, 0.0, 10.0, 42.0, 41.0, 38.0, 2.42, 0.0],
        [-250.0, -1.0, 1.0, 12.0, 39.0, 42.0, 35.0, 2.68, 0.0],
        [-180.0, -3.0, 3.0, 13.0, 37.0, 39.0, 31.0, 3.18, 0.0],
        [-140.0, -1.0, 1.0, 10.0, 38.0, 41.0, 30.0, 3.02, 0.0],
        [-95.0, 2.0, 0.0, 8.0, 40.0, 45.0, 29.0, 2.43, 0.0],
        [-55.0, 4.0, 2.0, 7.0, 41.0, 46.0, 32.0, 1.84, 0.0],
        [-10.0, 5.0, 3.0, 7.0, 42.0, 45.0, 37.0, 1.12, 0.0],
        [45.0, 3.0, 2.0, 8.0, 42.0, 43.0, 40.0, 0.98, 0.0],
        [105.0, 1.0, 1.0, 9.0, 42.0, 43.0, 40.0, 1.59, 0.0],
        [185.0, 0.0, 0.0, 10.0, 42.0, 41.0, 38.0, 2.42, 0.0],
    ],
    &[
        [-340.0, 0.0, 0.0, 15.0, 39.0, 37.0, 38.0, 0.0, 0.0],
        [-270.0, 0.0, 1.0, 23.0, 32.0, 41.0, 31.0, 0.0, 0.35],
        [-185.0, -2.0, 1.0, 14.0, 29.0, 46.0, 29.0, 0.0, 1.0],
        [-150.0, -2.0, 1.0, 14.0, 29.0, 46.0, 29.0, 0.0, 1.0],
        [-110.0, 1.0, 0.0, 9.0, 30.0, 46.0, 29.0, 0.0, 0.0],
        [-35.0, 2.0, 0.0, 8.0, 32.0, 44.0, 30.0, 0.0, 0.0],
        [145.0, 0.0, 0.0, 15.0, 39.0, 37.0, 38.0, 0.0, 0.0],
    ],
    &[
        [-340.0, 0.0, 0.0, 8.0, 43.0, 37.0, 42.0, 0.0, 0.0],
        [-245.0, -2.0, 2.0, 19.0, 34.0, 36.0, 35.0, -0.12, 0.0],
        [-175.0, -2.0, 0.0, 14.0, 31.0, 39.0, 27.0, 0.06, 0.0],
        [-115.0, 2.0, -1.0, 6.0, 35.0, 44.0, 29.0, 0.65, 0.0],
        [-55.0, 3.0, 0.0, 4.0, 38.0, 45.0, 33.0, 0.98, 0.0],
        [25.0, 2.0, 1.0, 7.0, 39.0, 43.0, 36.0, 0.79, 0.0],
        [165.0, 0.0, 0.0, 8.0, 43.0, 37.0, 42.0, 0.0, 0.0],
    ],
    &[
        [-340.0, 0.0, 0.0, 9.0, 39.0, 42.0, 39.0, 0.68, 0.0],
        [-250.0, -1.0, 2.0, 20.0, 34.0, 38.0, 36.0, 0.03, 0.0],
        [-170.0, 0.0, 0.0, 19.0, 27.0, 39.0, 26.0, 0.06, 0.0],
        [-90.0, 1.0, -1.0, 9.0, 22.0, 42.0, 25.0, 0.37, 0.0],
        [10.0, 2.0, 0.0, 6.0, 31.0, 42.0, 31.0, 0.48, 0.0],
        [160.0, 0.0, 0.0, 9.0, 39.0, 42.0, 39.0, 0.68, 0.0],
    ],
    &[
        [-340.0, 0.0, 0.0, 11.0, 40.0, 40.0, 38.0, 1.13, 0.0],
        [-240.0, -2.0, 4.0, 24.0, 33.0, 23.0, 37.0, 2.2, 0.0],
        [-150.0, 0.0, 5.0, 26.0, 33.0, 24.0, 31.0, 2.48, 0.0],
        [-80.0, 5.0, 2.0, 9.0, 34.0, 46.0, 27.0, 1.74, 0.0],
        [5.0, 6.0, 4.0, 2.0, 38.0, 46.0, 35.0, 0.92, 0.0],
        [165.0, 0.0, 0.0, 11.0, 40.0, 40.0, 38.0, 1.13, 0.0],
    ],
    &[
        [-340.0, 0.0, 0.0, 8.0, 41.0, 38.0, 36.0, 0.18, 0.0],
        [-230.0, -2.0, 2.0, 18.0, 37.0, 30.0, 36.0, -0.2, 0.0],
        [-150.0, -2.0, -1.0, 21.0, 30.0, 36.0, 29.0, 0.05, 0.0],
        [-80.0, 2.0, -2.0, 9.0, 28.0, 44.0, 28.0, 0.54, 0.0],
        [5.0, 3.0, -1.0, 6.0, 38.0, 46.0, 33.0, 0.86, 0.0],
        [175.0, 0.0, 0.0, 8.0, 41.0, 38.0, 36.0, 0.18, 0.0],
    ],
    &[
        [-340.0, 0.0, 0.0, 10.0, 42.0, 40.0, 41.0, 0.4, 0.0],
        [-250.0, -2.0, 3.0, 8.0, 33.0, 38.0, 32.0, -0.14, 0.0],
        [-165.0, -2.0, 1.0, 12.0, 25.0, 36.0, 20.0, -0.21, 0.0],
        [-100.0, 2.0, 1.0, 25.0, 30.0, 41.0, 24.0, 0.48, 0.0],
        [-20.0, 5.0, 5.0, 9.0, 42.0, 45.0, 39.0, 1.91, 0.0],
        [60.0, 3.0, 4.0, 6.0, 42.0, 43.0, 42.0, 1.74, 0.0],
        [175.0, 0.0, 0.0, 10.0, 42.0, 40.0, 41.0, 0.4, 0.0],
    ],
    &[
        [-340.0, 0.0, 0.0, 9.0, 42.0, 41.0, 40.0, 0.59, 0.0],
        [-220.0, -2.0, 1.0, 15.0, 38.0, 34.0, 39.0, 0.86, 0.0],
        [-145.0, -1.0, 2.0, 18.0, 31.0, 40.0, 36.0, 1.04, 0.0],
        [-65.0, 2.0, -1.0, 10.0, 25.0, 44.0, 25.0, 0.32, 0.0],
        [15.0, 1.0, 0.0, 5.0, 30.0, 40.0, 27.0, 0.08, 0.0],
        [170.0, 0.0, 0.0, 9.0, 42.0, 41.0, 40.0, 0.59, 0.0],
    ],
    &[
        [-340.0, 0.0, 0.0, 10.0, 40.0, 42.0, 38.0, 0.73, 0.0],
        [-235.0, -2.0, 4.0, 15.0, 38.0, 38.0, 33.0, 0.08, 0.0],
        [-150.0, -1.0, -1.0, 8.0, 32.0, 40.0, 26.0, 0.36, 0.0],
        [-90.0, 2.0, -2.0, 4.0, 30.0, 44.0, 27.0, 1.04, 0.0],
        [-15.0, 4.0, 2.0, 8.0, 40.0, 45.0, 34.0, 1.9, 0.0],
        [55.0, 2.0, 3.0, 8.0, 42.0, 43.0, 39.0, 1.42, 0.0],
        [175.0, 0.0, 0.0, 10.0, 40.0, 42.0, 38.0, 0.73, 0.0],
    ],
    &[
        [-340.0, 0.0, 0.0, 10.0, 41.0, 40.0, 39.0, 0.65, 0.0],
        [-225.0, -3.0, 3.0, 14.0, 36.0, 33.0, 36.0, 1.17, 0.0],
        [-145.0, -2.0, 4.0, 17.0, 34.0, 32.0, 33.0, 1.42, 0.0],
        [-65.0, 5.0, 2.0, 3.0, 38.0, 46.0, 31.0, 1.51, 0.0],
        [5.0, 6.0, 3.0, 4.0, 38.0, 46.0, 32.0, 1.6, 0.0],
        [80.0, 2.0, 3.0, 9.0, 39.0, 40.0, 35.0, 1.29, 0.0],
        [185.0, 0.0, 0.0, 10.0, 41.0, 40.0, 39.0, 0.65, 0.0],
    ],
];

/// motion.sample: the pose `ms` milliseconds from contact
pub fn sample(hero: usize, ms: f64) -> Pose {
    let hero = super::game::art_id(hero as i64) as usize;
    let keys = KEYS[hero];
    let ms = keys[0][0].max(ms.min(keys[keys.len() - 1][0]));
    for w in keys.windows(2) {
        let (a, b) = (w[0], w[1]);
        if ms <= b[0] {
            let t = (ms - a[0]) / (b[0] - a[0]);
            let t = t * t * (3. - 2. * t);
            let v: Vec<f64> = (1..9).map(|k| a[k] + (b[k] - a[k]) * t).collect();
            return Pose { lean: v[0], drop: v[1], left: (v[2], v[3]), right: (v[4], v[5]), angle: v[6], draw: v[7], tuck: 0., turn: 0. };
        }
    }
    unreachable!("ms is clamped to the keys")
}

/// motion.starblade: Bram's sword and closed gauntlet in one rotating frame
fn starblade(g: &mut Grid, pose: &Pose, phase: i64, cast: i64, n: i64) {
    let (sn, cs) = (pose.angle.sin(), pose.angle.cos());
    let nf = n as f64;
    let point = |u: f64, v: f64| -> (f64, f64) {
        let v = if v > 10. { 10. + (v - 10.) * (0.6 + 0.1 * nf) } else { v };
        (37. + u * cs + v * sn, 42. - u * sn + v * cs)
    };
    let pts = |p: &[(f64, f64)]| -> Vec<(f64, f64)> { p.iter().map(|&(u, v)| point(u, v)).collect() };
    g.fill(17, &pts(&[(-3., 6.), (-3.5, 11.), (-2., 33.), (0., 42.), (2., 33.), (3.5, 11.), (3., 6.)]));
    g.fill(67, &pts(&[(-3., 10.), (-2., 32.), (0., 41.), (0., 7.)]));
    g.fill(189, &pts(&[(0., 7.), (3., 10.), (2., 32.), (0., 41.)]));
    g.line(231, &pts(&[(3., 10.), (2., 32.), (0., 42.)]));
    g.line(153, &pts(&[(-3., 10.), (-2., 32.), (0., 42.)]));
    g.line(24, &pts(&[(0., 10.), (0., 36.)]));
    g.line(if cast != 0 { 51 } else { 117 }, &pts(&[(0., 12.), (0., 30.)]));
    g.fill(231, &pts(&[(0., 12.), (1., 19.), (0., 26.), (-1., 19.)]));
    g.fill(17, &pts(&[(-1., -7.), (-1., 6.), (1., 6.), (1., -7.)]));
    g.line(179, &pts(&[(1., -6.), (1., 4.)]));
    let (x, y) = point(0., -6.);
    g.gem(221, x, y, 2.);
    let (px, py) = g.point(x, y);
    g.dot(51, px, py);
    if n >= 2 {
        for side in [-1., 1.] {
            g.fill(94, &pts(&[(0., 4.), (6. * side, 5.), (8. * side, 10.), (3. * side, 8.), (0., 12.)]));
            g.fill(221, &pts(&[(0., 5.), (6. * side, 6.), (8. * side, 10.), (4. * side, 7.), (0., 11.)]));
            g.line(229, &pts(&[(0., 5.), (6. * side, 5.), (8. * side, 9.)]));
            g.line(221, &pts(&[(3. * side, 8.), (0., 13.)]));
        }
    }
    g.fill(17, &pts(&[(0., 4.), (3., 7.), (0., 11.), (-3., 7.)]));
    g.fill([103, 153, 117, 221, 51][n as usize], &pts(&[(0., 5.), (2., 7.), (0., 10.), (-2., 7.)]));
    g.line(231, &pts(&[(-1., 7.), (1., 7.)]));
    g.fill(234, &pts(&[(-3., -3.), (2., -3.), (3., -1.), (3., 2.), (1., 3.), (-3., 2.)]));
    g.fill(67, &pts(&[(-2., -2.), (2., -2.), (2., 2.), (-2., 2.)]));
    for y in [-1.7, 0., 1.7] {
        g.line(153, &pts(&[(-2., y), (1., y)]));
        g.line(231, &pts(&[(-2., y), (-1., y)]));
    }
    g.line(17, &pts(&[(2., -1.), (2., 2.), (0., 2.)]));
    g.line(189, &pts(&[(2., -1.), (2., 1.), (1., 2.)]));
    if cast == 0 && (phase == 2 || phase == 3) {
        let (x, y) = point(2., if phase == 2 { 21. } else { 30. });
        g.gem(231, x, y, 1.4);
    }
}

/// motion.prop: the held item of a posed hero. True when the grip is drawn.
pub fn prop(g: &mut Grid, h: i64, pose: &Pose, _metal: i64, phase: i64, cast: i64, n: i64) -> bool {
    let h = super::game::art_id(h);
    let nf = n as f64;
    if h == 0 {
        starblade(g, pose, phase, cast, n);
        return true;
    } else if h == 1 {
        let (x, y) = (36., 38.);
        let end = x - 8.;
        let span = 16. + 2. * nf;
        let draw = x - 8. + (pose.left.0 - pose.right.0 + 8.) * pose.draw;
        g.line(180, &[(end, y - span), (draw, y), (end, y + span)]);
        for (offset, color) in [(1., 94), (0., 221)] {
            g.line(color, &[(end + offset, y - span), (x + offset, y - 12.), (x + 1. + offset, y), (x + offset, y + 12.), (end + offset, y + span)]);
        }
        if n >= 2 {
            for sign in [-1., 1.] {
                g.gem(192, end, y + sign * span, nf - 1.);
                if n >= 3 {
                    g.line(114, &[(end, y + sign * span), (x + 4., y + sign * 15.), (x + 2., y + sign * 7.)]);
                }
                if n == 4 {
                    g.gem(231, x + 4., y + sign * 15., 2.);
                }
            }
        }
        if pose.draw > 0.1 {
            g.line(230, &[(draw, y), (x + 8., y)]);
            g.gem(192, x + 8., y, 2.);
        }
    } else if h == 4 || h == 6 {
        for side in [-1., 1.] {
            let (x, y) = if side == 1. {
                (37., 42.)
            } else {
                (37. + pose.left.0 - pose.right.0, 42. + pose.left.1 - pose.right.1)
            };
            let mut a = if side == 1. { pose.angle } else { -pose.angle * 0.72 };
            if side < 0. && pose.left.0 > 20. {
                a = 1.1;
            }
            let q = |d: f64, u: f64| (x + d * a.sin() + u * a.cos(), y - d * a.cos() + u * a.sin());
            let rim = if n >= 2 { 221 } else { 103 };
            if h == 4 {
                let tip = 12. + 2. * nf;
                g.fill(103, &[q(3., -2.), q(8., -3.), q(tip, 0.), q(6., 2.)]);
                g.line(231, &[q(3., 2.), q(tip, 0.)]);
                g.line(rim, &[q(3., -4.), q(3., 4.)]);
                g.line(203, &[q(5., 0.), q(tip - 3., 0.)]);
            } else {
                let end = 12. + nf;
                g.line(94, &[q(-5., 0.), q(end, 0.)]);
                g.line(rim, &[q(-5., 1.), q(end, 1.)]);
                for sign in [-1., 1.] {
                    let w = (5. + nf) * sign;
                    g.fill(67, &[q(end - 2., 0.), q(end - 5., w), q(end + 4., w), q(end + 2., 0.)]);
                    g.line(195, &[q(end - 5., w), q(end, w + sign), q(end + 4., w)]);
                }
            }
            if n >= 3 {
                let (u, v) = q(if h == 4 { 4. } else { 12. + nf }, 0.);
                g.gem(if h == 4 { 203 } else { 51 }, u, v, 2.);
            }
        }
    } else {
        let (sn, cs) = (pose.angle.sin(), pose.angle.cos());
        let p = |d: f64, u: f64| (37. + d * sn + u * cs, 42. - d * cs + u * sn);
        let mut tip = 16. + 2. * nf;
        let light = match h {
            2 => 215,
            3 => 225,
            5 => 141,
            7 => 121,
            8 => 229,
            _ => 208,
        };
        let ph = phase as f64;
        if h == 5 {
            tip = 10.;
            let (x, y) = p(tip, 0.);
            g.arc(99, x, y, 5. + nf, phase * 45, phase * 45 + 225);
            g.arc(183, x, y, 4. + nf, phase * 45 + 180, phase * 45 + 310);
            g.gem(54, x, y, 4. + nf);
            g.gem(light, x, y, (2 + n / 2) as f64);
            for i in 0..n {
                let a = ph * PI / 4. + i as f64 * TAU / nf;
                g.gem(231, x + 11. * a.cos(), y + 11. * a.sin(), 1.);
            }
            return false;
        }
        for (u, color) in [(-1., 130), (0., if n != 0 { 221 } else { 180 })] {
            g.line(color, &[p(-21., u), p(tip, u)]);
        }
        if h == 8 || h == 9 {
            let end = tip + 9. + nf;
            g.fill(103, &[p(tip - 3., 0.), p(tip + 2., 4.), p(end, 0.), p(tip + 2., -4.)]);
            g.fill(195, &[p(tip, 0.), p(tip + 2., 3.), p(end, 0.)]);
            g.line(light, &[p(tip, 0.), p(end - 3., 0.)]);
            if n != 0 {
                for sign in [-1., 1.] {
                    if h == 8 {
                        g.fill(229, &[p(tip - 3., 0.), p(tip + 3., sign * 7.), p(tip - 2., sign * 5.)]);
                    } else {
                        g.line(208, &[p(tip - 5., 0.), p(tip, sign * 5.), p(tip + 6., sign * 6.)]);
                    }
                }
            }
            let (x, y) = p(tip - 3., 0.);
            g.gem(light, x, y, (2 + n / 2) as f64);
        } else {
            if h == 3 {
                for side in [-1., 1.] {
                    g.fill(219, &[p(tip - 4., 0.), p(tip + 5., side * 6.), p(tip, side * 7.)]);
                }
                g.line(229, &[p(tip - 4., 0.), p(tip + 7., 0.)]);
            } else if h == 7 {
                for i in 0..4 + n {
                    let a = i as f64 * TAU / (4. + nf) + ph * 0.08;
                    let (x, y) = p(tip, 0.);
                    g.gem(if i % 2 != 0 { 211 } else { 157 }, x + 5. * a.cos(), y + 5. * a.sin(), 3.);
                }
            } else if n != 0 {
                let (x, y) = p(tip, 0.);
                g.arc(221, x, y, 4. + nf, 0, 360);
                if n >= 3 {
                    g.arc(light, x, y, 7. + nf, phase * 45, phase * 45 + 135);
                }
            }
            let (x, y) = p(tip, 0.);
            g.gem(light, x, y, (2 + n / 2 + i64::from(cast != 0)) as f64);
            g.gem(231, x, y, 1.5);
        }
        if n >= 3 {
            let (x, y) = p(tip - 8., 0.);
            g.gem(light, x, y, 2.);
            g.line(229, &[p(tip - 10., -2.), p(tip - 10., 2.)]);
        }
    }
    false
}

/// motion.trail_point: the leading edge relative to the centreline and ground
pub fn trail_point(h: i64, n: i64, rig: &Pose, phase: i64) -> Option<[i64; 2]> {
    let h = super::game::art_id(h);
    let nf = n as f64;
    let distance = match h {
        0 => 29.2 + 3.2 * nf,
        4 => 12. + 2. * nf,
        6 => 12. + nf,
        8 | 9 => 25. + 3. * nf,
        _ => return None,
    };
    let breath = [0., -0.5, -1., -0.5, 0., 0.5, 1., 0.5][phase as usize];
    let x = rig.lean + rig.right.0 - 24. + distance * rig.angle.sin();
    let y = rig.drop + breath + rig.right.1 - 72. + distance * rig.angle.cos() * if h == 0 { 1. } else { -1. };
    Some([super::pyround(x * 4. / 3.), super::pyround(y * 4. / 3.)])
}

/// round(x, 2)
fn round2(x: f64) -> f64 {
    format!("{x:.2}").parse().unwrap_or(x)
}

/// motion.special: coil, takeoff, airborne pose and landing around the hit
pub fn special(hero: usize, ms: f64) -> (Pose, f64, f64) {
    let hero = super::game::art_id(hero as i64) as usize;
    let p = ((ms + 460.) / 440.).clamp(0., 1.);
    let p = if (ms + 460.) / 440. < 0. { 0. } else { p };
    let jump = 4. * p * (1. - p);
    let compress = 0f64.max(1. - (ms + 480.).abs() / 80.) + 0f64.max(1. - (ms - 20.).abs() / 80.);
    let roll = p * p * (3. - 2. * p);
    let height = [4., 19., 9., 14., 25., 11., 18., 7., 27., 6.][hero];
    let mut rig = sample(hero, ms);
    rig.drop += if [1, 4, 6, 8].contains(&hero) { 4. } else { 2. } * compress;
    rig.tuck = jump * [0.2, 0.65, 0.18, 0.24, 1., 0., 0.68, 0.25, 0.76, 0.33][hero];
    if hero == 4 && jump != 0. {
        let fold = (PI * p).sin().powi(2);
        let blend = |a: (f64, f64), b: (f64, f64)| (a.0 + (b.0 - a.0) * fold, a.1 + (b.1 - a.1) * fold);
        rig.left = blend(rig.left, (16., 36.));
        rig.right = blend(rig.right, (30., 36.));
        rig.angle = rig.angle * (1. - fold) + 2.8 * fold;
        rig.turn = TAU * roll;
    } else if hero == 1 {
        rig.lean -= 2. * jump;
    } else if hero == 6 {
        rig.lean += 2. * jump;
    } else if hero == 8 {
        rig.angle += 0.34 * jump;
    }
    let dx = [7., -7., 0., 0., 10., -2., 6., 0., 8., 11.][hero];
    let travel = dx * if ms < -20. { roll } else { 0f64.max(1. - (ms + 20.) / 160.) };
    (rig, round2(height * jump), round2(travel))
}
