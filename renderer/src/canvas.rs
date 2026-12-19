//! Canvas transform and path state kept alongside the pixel surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix(pub [f64; 6]);
impl Default for Matrix {
    fn default() -> Self {
        Self([1., 0., 0., 1., 0., 0.])
    }
}
impl Matrix {
    pub fn translate(self, x: f64, y: f64) -> Self {
        let [a, b, c, d, e, f] = self.0;
        Self([a, b, c, d, e + a * x + c * y, f + b * x + d * y])
    }
    pub fn scale(self, x: f64, y: f64) -> Self {
        let [a, b, c, d, e, f] = self.0;
        Self([a * x, b * x, c * y, d * y, e, f])
    }
    pub fn rotate(self, t: f64) -> Self {
        let [a, b, c, d, e, f] = self.0;
        let (v, u) = t.sin_cos();
        Self([
            a * u + c * v,
            b * u + d * v,
            c * u - a * v,
            d * u - b * v,
            e,
            f,
        ])
    }
    pub fn transform(self) -> tiny_skia::Transform {
        let [a, b, c, d, e, f] = self.0.map(|x| x as f32);
        tiny_skia::Transform::from_row(a, b, c, d, e, f)
    }
}
#[derive(Default)]
pub struct Canvas {
    pub matrix: Matrix,
    pub stack: Vec<(Matrix, usize)>,
    pub path: Vec<f32>,
    pub closed: bool,
}
impl Canvas {
    pub fn ellipse(&mut self, x: f64, y: f64, w: f64, h: f64, start: f64, end: f64) {
        let n = ((end - start) * w.max(h).sqrt() * 1.6).max(8.).ceil() as usize;
        for i in 0..=n {
            let t = start + i as f64 * (end - start) / n as f64;
            self.path
                .extend([(x + w * t.cos()) as f32, (y + h * t.sin()) as f32]);
        }
    }
}
pub fn rgba(s: String) -> f64 {
    if let Some(v) = s.strip_prefix("rgb(").and_then(|s| s.strip_suffix(')')) {
        return v.split(',').fold(0., |acc, x| {
            acc * 256. + x.trim().parse::<f64>().unwrap_or_default().min(255.)
        }) * 256.
            + 255.;
    }
    let hex = if s == "white" {
        "fff"
    } else {
        s.strip_prefix('#').unwrap_or(&s)
    };
    let value = u32::from_str_radix(hex, 16).unwrap_or_default();
    match hex.len() {
        3 => (((value & 0xf00) << 8 | (value & 0xf0) << 4 | value & 15) * 17 * 256 + 255) as f64,
        6 => (value * 256 + 255) as f64,
        _ => value as f64,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palette() {
        for (name, v) in [
            ("#123", 0x112233ffu32),
            ("#aabbcc91", 0xaabbcc91),
            ("white", 0xffffffff),
            ("rgb(300,0,1)", 0xff0001ff),
        ] {
            assert_eq!(rgba(name.into()), v as f64)
        }
    }
    #[test]
    fn local_axes() {
        let m = Matrix::default()
            .translate(10., 20.)
            .scale(2., 3.)
            .translate(-2., 1.);
        assert_eq!(m.0, [2., 0., 0., 3., 6., 23.])
    }
}
