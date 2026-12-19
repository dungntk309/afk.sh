//! Terminal combat effects in logical arena coordinates. Keep the choreography
//! in f64 until rasterization so subpixel motion snaps like Canvas Math.round.
use crate::surface::Surface;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

type Point = (f64, f64);
const WHITE: u32 = 0xffffffff;
const TARGET: Point = (235., 75.);

pub struct Effects<'a> {
    pub surface: &'a mut Surface,
    pub scale: f64,
    pub alpha: f32,
    pub light: bool,
}

fn unit(x: f64) -> f64 {
    x.clamp(0., 1.)
}
fn snap(x: f64) -> f32 {
    (x + 0.5).floor() as f32
}

impl Effects<'_> {
    pub fn block(&mut self, (x, y): Point, w: f64, h: f64, color: u32) {
        let s = self.scale;
        self.surface.rect(
            snap(x * s),
            snap(y * s),
            (w * s).ceil() as f32,
            (h * s).ceil() as f32,
            color as f64,
            self.alpha,
            self.light,
        );
    }
    fn path(&mut self, points: Vec<f32>, width: f64, color: u32) {
        self.surface.path(
            points,
            width == 0.,
            (width * self.scale) as f32,
            color as f64,
            self.alpha,
            self.light,
        );
    }
    pub fn polygon(&mut self, points: &[Point], color: u32) {
        let s = self.scale;
        self.path(
            points
                .iter()
                .flat_map(|&(x, y)| [snap(x * s), snap(y * s)])
                .collect(),
            0.,
            color,
        );
    }
    pub fn streak(&mut self, (x, y): Point, (u, v): Point, width: f64, color: u32) {
        let s = self.scale;
        self.path(
            vec![
                (x * s) as f32,
                (y * s) as f32,
                (u * s) as f32,
                (v * s) as f32,
            ],
            width,
            color,
        );
    }
    pub fn ring(&mut self, (x, y): Point, r: f64, aspect: f64, width: f64, color: u32) {
        let s = self.scale;
        let (rx, ry) = (r * s, r * s * aspect);
        let n = (TAU * rx.max(ry).sqrt() * 1.6).max(8.).ceil() as usize;
        let mut points = Vec::with_capacity(2 * (n + 1));
        for i in 0..=n {
            let a = i as f64 * TAU / n as f64;
            points.extend([(x * s + rx * a.cos()) as f32, (y * s + ry * a.sin()) as f32]);
        }
        self.path(points, width, color);
    }
    pub fn flare(&mut self, (x, y): Point, r: f64, color: u32) {
        for k in 0..4 {
            let (v, u) = (k as f64 * FRAC_PI_2).sin_cos();
            self.polygon(
                &[
                    (x - r * v * 0.19, y + r * u * 0.19),
                    (x + u * r, y + v * r),
                    (x + r * v * 0.19, y - r * u * 0.19),
                ],
                color,
            );
        }
        self.block((x - r * 0.12, y - r * 0.12), r * 0.24, r * 0.24, WHITE);
    }
    pub fn cut(&mut self, (x, y): Point, r: f64, angle: f64, color: u32) {
        let (v, u) = angle.sin_cos();
        for (w, ink) in [(0.085, color), (0.029, WHITE)] {
            self.polygon(
                &[
                    (x - r * u, y - r * v),
                    (x + v * r * w, y - u * r * w),
                    (x + r * u, y + r * v),
                    (x - v * r * w, y + u * r * w),
                ],
                ink,
            );
        }
    }

    // The caller translates TARGET to the struck unit. Negative time is wind-up.
    pub fn spell(&mut self, style: u8, d: f64, (x, y): Point, ink: u32) {
        let (tx, ty) = TARGET;
        let p = unit(d / 480.);
        let r = 1. - (1. - p).powi(3);
        let wind = unit(1. + d / 470.);
        self.alpha = if d < 0. { wind } else { 1. - p * p } as f32;
        match style {
            0 if d < 0. => {
                for k in 0..5 {
                    let v = 72. + 6. * k as f64;
                    self.streak((x - 18., v), (x - 20. - 32. * wind.powi(4), v), 0.7, ink);
                }
            }
            0 => {
                self.ring(TARGET, 7. + 18. * r, 1.55, 2., ink);
                for j in 0..6 {
                    let a = j as f64 * 1.047;
                    self.flare((tx + a.cos() * r * 19., ty + a.sin() * r * 29.), 4., ink);
                }
                self.cut(TARGET, 36., 1.4, 0xffce65ff);
            }
            1 => {
                for k in -3..=3 {
                    let k = k as f64;
                    let q = unit((d + 310. - k * 30.) / 310.);
                    let u = x + 17. + (tx + 10. + k * 5. - (x + 17.)) * q;
                    let v = y - 38. + (87. - (y - 38.)) * q - (PI * q).sin() * (44. + 3. * k);
                    if q < 1. {
                        self.streak((u, v), (u - 12., v - 9. * q), 0.8, ink);
                        self.flare((u, v), 2., WHITE);
                    } else {
                        self.cut((u, v), 14. * (1. - p), 1.14, ink);
                    }
                }
            }
            2 => {
                let q = unit((d + 390.) / 390.).powi(2);
                let (u, v) = (tx - 106. * (1. - q), ty - 84. * (1. - q));
                if d < 60. {
                    self.polygon(
                        &[(u - 70., v - 48.), (u - 6., v + 7.), (u + 6., v - 7.)],
                        0xff643eff,
                    );
                    self.polygon(
                        &[(u - 43., v - 37.), (u - 2., v + 6.), (u + 6., v - 4.)],
                        0xffca55ff,
                    );
                    self.flare((u, v), 14., 0xfff4a1ff);
                }
                if d >= 0. {
                    for k in 0..8 {
                        let a = k as f64 * 2.4;
                        self.flare(
                            (tx + r * 34. * a.cos(), ty + r * 27. * a.sin()),
                            12. * (1. - p),
                            if k % 2 != 0 { 0xff6b37ff } else { 0xffe56fff },
                        );
                    }
                }
            }
            3 => {
                let bloom = if d < 0. { wind * 0.35 } else { 0.35 + 0.65 * r };
                self.ring((tx, 100.), 42. * bloom, 0.2, 1., ink);
                for k in -3i32..=3 {
                    let u = tx + k as f64 * 12. * bloom;
                    let v = 100. - (70 - 11 * k.abs()) as f64 * bloom;
                    self.polygon(
                        &[(tx, 102.), (u - 6., v + 13.), (u, v), (u + 6., v + 13.)],
                        if k % 2 != 0 { 0xff7cbdff } else { 0xffd4f1ff },
                    );
                }
                self.flare((tx, 100. - 40. * bloom), 12., WHITE);
            }
            4 if d < 0. => {
                for k in 1..=16 {
                    let k = k as f64;
                    self.block((x - k * 2., y - 30. + (k * 0.2).sin() * 9.), 2., 0.7, ink);
                }
            }
            4 => {
                self.cut((246., 75.), 51. * (1. - 0.4 * p), -0.62, ink);
                if d > 55. {
                    self.cut((246., 75.), 46. * (1. - 0.3 * p), 0.77, 0xff325cff);
                }
                for k in 0..9 {
                    let a = k as f64 * 4.;
                    self.block(
                        (241. + a.sin() * 36. * r, 76. + a.cos() * 31. * r),
                        2.,
                        2.,
                        0xff3759ff,
                    );
                }
            }
            5 => {
                let size = 22. * if d < 0. { wind } else { 1. - r };
                if size > 1. {
                    self.ring(TARGET, size, 1., 0., 0x09041dff);
                    self.ring(TARGET, size, 1., 1.4, ink);
                    for k in 0..54 {
                        let a = d * 0.013 + k as f64 * 0.34;
                        let rad = size + (k % 18) as f64;
                        self.block(
                            (tx + a.cos() * rad, ty + a.sin() * rad * 0.7),
                            1.,
                            1.,
                            if k % 4 != 0 { ink } else { WHITE },
                        );
                    }
                }
                if d >= 0. {
                    self.ring(TARGET, 45. * r, 0.38, 1.6, ink);
                    self.cut(TARGET, 53., 0.04, 0xc2adffff);
                }
            }
            6 if d >= 0. => {
                for k in 0..8 {
                    let q = unit((d + 25. - 24. * k as f64) / 130.);
                    if q == 0. {
                        continue;
                    }
                    let u = 204. + 11. * k as f64;
                    let v = 104. - if k % 2 != 0 { 38. } else { 55. } * q;
                    self.polygon(&[(u - 8., 105.), (u + 9., v), (u + 7., 105.)], 0x427dfdff);
                    self.polygon(&[(u - 8., 105.), (u + 9., v), (u, 97.)], 0xbffbffff);
                    self.streak((u + 9., v), (u + 7., 104.), 1., ink);
                }
            }
            7 => {
                for k in 0..5 {
                    let k = k as f64;
                    let u = 215. + k * 13.;
                    let q = unit((d + 160. - k * 34.) / 290.);
                    for j in 0..(q * 32.).ceil() as usize {
                        let v = 104. - j as f64 * 1.55;
                        let w = u + (j as f64 * 0.24 + k).sin() * 6.;
                        self.block((w, v), 2., 2., ink);
                        if j % 6 == 1 {
                            self.polygon(&[(w, v), (w + 7., v - 6.), (w + 4., v)], 0x39b97eff);
                        }
                    }
                    if q > 0.8 {
                        self.flare((u + 6. * (k + 7.).sin(), 55.), 7., 0xff91c1ff);
                    }
                }
            }
            8 => {
                if d < 10. {
                    for side in [-1., 1.] {
                        for k in 0..5 {
                            let v = y - 40. + k as f64 * 4.;
                            self.polygon(
                                &[
                                    (x, v),
                                    (x + side * (44. - 4. * k as f64), v - 13.),
                                    (x + side * 18., v + 3.),
                                ],
                                if k % 2 != 0 { ink } else { 0xfff4b1ff },
                            );
                        }
                    }
                }
                if d >= 0. {
                    self.cut((tx, 53.), 62., 1.62, ink);
                    self.ring((tx, 103.), 47. * r, 0.21, 2., 0xffd055ff);
                    for k in -2i32..=2 {
                        let u = tx + k as f64 * 13.;
                        self.streak(
                            (u, 102.),
                            (u, 102. - (1. - p) * (92 - 24 * k.abs()) as f64),
                            1.4,
                            0xffecabff,
                        );
                    }
                }
            }
            9 => {
                if d < 125. {
                    let u = x + 33.;
                    for k in 0..4 {
                        let v = 72. + k as f64 * 5.;
                        self.polygon(
                            &[(u, v), (u - 94. + k as f64 * 9., v - 3.), (u - 8., v + 3.)],
                            if k % 2 != 0 { 0xff4c26ff } else { 0xffb33dff },
                        );
                    }
                }
                if d >= 0. {
                    self.cut((236., 75.), 58., 0., 0xff7235ff);
                    for k in 0..4 {
                        let k = k as f64;
                        self.ring(
                            (227. + k * 15. * r, 75.),
                            4. + 5. * r,
                            0.75 + k * 0.58,
                            1.4,
                            ink,
                        );
                    }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snaps_negative_half_pixels_toward_positive_infinity() {
        assert_eq!(snap(-1.5), -1.);
        assert_eq!(snap(1.5), 2.);
    }

    #[test]
    fn every_spell_draws_at_impact_and_fades_out() {
        for style in 0..10 {
            for age in [80., 480.] {
                let mut surface = Surface::new(304, 126);
                Effects {
                    surface: &mut surface,
                    scale: 1.,
                    alpha: 1.,
                    light: false,
                }
                .spell(style, age, (60., 90.), 0x66eaffff);
                let visible = surface.pixels.pixels().iter().any(|p| p.alpha() > 0);
                assert_eq!(visible, age < 480., "style {style} at {age} ms");
            }
        }
    }
}
