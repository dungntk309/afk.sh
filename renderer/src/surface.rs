//! CPU pixel surfaces owned by the embedded art objects. Dropping a cached
//! sprite releases its bitmap too. No browser, window system or GPU context.
use tiny_skia::{
    BlendMode, Color, FillRule, FilterQuality, GradientStop, IntRect, Mask, Paint, PathBuilder,
    Pixmap, PixmapPaint, Point, RadialGradient, Rect, SpreadMode, Stroke, Transform,
};

pub struct Surface {
    pub pixels: Pixmap,
    canvas: crate::canvas::Canvas,
    transform: Transform,
    clips: Vec<Mask>,
}

fn paint(rgb: f64, alpha: f32, light: bool) -> Paint<'static> {
    let [r, g, b, a] = (rgb as u32).to_be_bytes();
    let mut p = Paint::default();
    p.set_color_rgba8(r, g, b, (alpha.clamp(0., 1.) * a as f32).round() as u8);
    if light {
        p.blend_mode = BlendMode::Plus;
    }
    p
}

impl Surface {
    pub fn new(w: u32, h: u32) -> Self {
        Self {
            pixels: Pixmap::new(w, h).expect("fixed art surface"),
            canvas: Default::default(),
            transform: Transform::identity(),
            clips: Vec::new(),
        }
    }

    pub fn effect(
        &mut self,
        kind: String,
        rgba: f64,
        scale: f64,
        alpha: f32,
        light: bool,
        args: Vec<f64>,
    ) {
        let mut fx = crate::effects::Effects {
            surface: self,
            scale,
            alpha,
            light,
        };
        let ink = rgba as u32;
        match (kind.as_str(), args.as_slice()) {
            ("box", &[x, y, w, h]) => fx.block((x, y), w, h, ink),
            ("streak", &[x, y, u, v, w]) => fx.streak((x, y), (u, v), w, ink),
            ("poly", points) => fx.polygon(
                &points
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|&[x, y]| (x, y))
                    .collect::<Vec<_>>(),
                ink,
            ),
            ("ring", &[x, y, r, aspect, w]) => fx.ring((x, y), r, aspect, w, ink),
            ("flare", &[x, y, r]) => fx.flare((x, y), r, ink),
            ("cut", &[x, y, r, a]) => fx.cut((x, y), r, a, ink),
            ("spell", &[x, y, style, d]) => fx.spell(style as u8, d, (x, y), ink),
            _ => unreachable!("unknown effect"),
        }
    }
    pub fn floating(&mut self, text: String, pos: Vec<f64>, rgba: f64, alpha: f32) {
        crate::hud::Hud(self, alpha).floating(&text, &pos, (rgba as u32) >> 8);
    }
    pub fn save(&mut self) {
        self.canvas
            .stack
            .push((self.canvas.matrix, self.clips.len()));
    }
    pub fn restore(&mut self) {
        if let Some((m, depth)) = self.canvas.stack.pop() {
            self.canvas.matrix = m;
            self.transform = m.transform();
            self.clips.truncate(depth)
        }
    }
    pub fn matrix(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        self.canvas.matrix = crate::canvas::Matrix([a, b, c, d, e, f]);
        self.transform = self.canvas.matrix.transform()
    }
    pub fn xx(&self) -> f64 {
        self.canvas.matrix.0[0]
    }
    pub fn translate(&mut self, x: f64, y: f64) {
        self.canvas.matrix = self.canvas.matrix.translate(x, y);
        self.transform = self.canvas.matrix.transform()
    }
    pub fn scale(&mut self, x: f64, y: f64) {
        self.canvas.matrix = self.canvas.matrix.scale(x, y);
        self.transform = self.canvas.matrix.transform()
    }
    pub fn rotate(&mut self, t: f64) {
        self.canvas.matrix = self.canvas.matrix.rotate(t);
        self.transform = self.canvas.matrix.transform()
    }
    pub fn begin(&mut self) {
        self.canvas.path.clear();
        self.canvas.closed = false
    }
    pub fn point(&mut self, x: f32, y: f32) {
        self.canvas.path.extend([x, y])
    }
    pub fn close(&mut self) {
        self.canvas.closed = true
    }
    pub fn outline(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.canvas.path = [x, y, x + w, y, x + w, y + h, x, y + h]
            .map(|v| v as f32)
            .to_vec();
        self.canvas.closed = true
    }
    pub fn ellipse(&mut self, x: f64, y: f64, w: f64, h: f64, start: f64, end: f64) {
        self.canvas.ellipse(x, y, w, h, start, end)
    }
    pub fn finish(&mut self, width: f32, color: f64, alpha: f32, light: bool) {
        self.path(
            self.canvas.path.clone(),
            self.canvas.closed,
            width,
            color,
            alpha,
            light,
        )
    }
    pub fn portrait(&mut self, src: &Surface) {
        self.rect(0., 0., 320., 320., 0x10132bffu32 as f64, 1., false);
        self.rect(54., 290., 212., 10., 0x242859ffu32 as f64, 1., false);
        self.image(
            src,
            vec![
                0.,
                0.,
                src.pixels.width() as f32,
                src.pixels.height() as f32,
                16.,
                10.,
                288.,
                288.,
            ],
            1.,
            1.,
            false,
        )
    }
    // Keep the hot fillRect call allocation-free across the JS boundary.
    #[allow(clippy::too_many_arguments)]
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, rgba: f64, alpha: f32, light: bool) {
        let Some(rect) = Rect::from_xywh(x.min(x + w), y.min(y + h), w.abs(), h.abs()) else {
            return;
        };
        let mut p = paint(rgba, alpha, light);
        p.anti_alias = false;
        self.pixels
            .fill_rect(rect, &p, self.transform, self.clips.last());
    }
    pub fn path(
        &mut self,
        points: Vec<f32>,
        closed: bool,
        width: f32,
        rgba: f64,
        alpha: f32,
        light: bool,
    ) {
        let mut points = points.as_chunks::<2>().0.iter();
        let Some(first) = points.next() else { return };
        let mut pb = PathBuilder::new();
        pb.move_to(first[0], first[1]);
        for pt in points {
            pb.line_to(pt[0], pt[1]);
        }
        if closed {
            pb.close();
        }
        let Some(path) = pb.finish() else { return };
        if width < 0. {
            let mask = if let Some(prior) = self.clips.last() {
                let mut mask = prior.clone();
                mask.intersect_path(&path, FillRule::Winding, false, self.transform);
                mask
            } else {
                let mut mask = Mask::new(self.pixels.width(), self.pixels.height()).unwrap();
                mask.fill_path(&path, FillRule::Winding, false, self.transform);
                mask
            };
            self.clips.push(mask);
        } else if width > 0. {
            let stroke = Stroke {
                width,
                ..Stroke::default()
            };
            self.pixels.stroke_path(
                &path,
                &paint(rgba, alpha, light),
                &stroke,
                self.transform,
                self.clips.last(),
            );
        } else {
            self.pixels.fill_path(
                &path,
                &paint(rgba, alpha, light),
                FillRule::Winding,
                self.transform,
                self.clips.last(),
            );
        }
    }
    pub fn image(
        &mut self,
        src: &Surface,
        bounds: Vec<f32>,
        alpha: f32,
        brightness: f32,
        smooth: bool,
    ) {
        let &[sx, sy, sw, sh, x, y, w, h] = bounds.as_slice() else {
            return;
        };
        if sw <= 0. || sh <= 0. || w <= 0. || h <= 0. {
            return;
        }
        let mut img = &src.pixels;
        let crop;
        if sx != 0. || sy != 0. || sw != img.width() as f32 || sh != img.height() as f32 {
            let Some(r) = IntRect::from_xywh(sx as i32, sy as i32, sw as u32, sh as u32) else {
                return;
            };
            let Some(sub) = img.clone_rect(r) else { return };
            crop = sub;
            img = &crop;
        }
        let mut bright;
        if brightness != 1. {
            bright = img.clone();
            for px in bright.data_mut().as_chunks_mut::<4>().0 {
                let a = px[3];
                for v in &mut px[..3] {
                    *v = ((*v as f32 * brightness) as u8).min(a);
                }
            }
            img = &bright;
        }
        let transform = self.transform.pre_translate(x, y).pre_scale(w / sw, h / sh);
        let p = PixmapPaint {
            opacity: alpha.clamp(0., 1.),
            quality: if smooth {
                FilterQuality::Bilinear
            } else {
                FilterQuality::Nearest
            },
            ..Default::default()
        };
        self.pixels
            .draw_pixmap(0, 0, img.as_ref(), &p, transform, self.clips.last());
    }

    pub fn atlas(&mut self) {
        self.pixels =
            Pixmap::decode_png(include_bytes!("../../afk_sh/data/bram-vanguard.png")).unwrap();
    }
    // Discard the translucent matte and optionally outline an equipped costume.
    pub fn cutoff(&mut self, threshold: u8, outline: bool) {
        let stride = self.pixels.width() as usize * 4;
        let src = self.pixels.data().to_vec();
        for (i, p) in self
            .pixels
            .data_mut()
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .enumerate()
        {
            let j = i * 4 + 3;
            if p[3] < threshold {
                if outline
                    && [j.wrapping_sub(4), j + 4, j.wrapping_sub(stride), j + stride]
                        .iter()
                        .any(|&k| src.get(k).is_some_and(|v| *v >= threshold))
                {
                    p.copy_from_slice(&[10, 13, 34, 255]);
                } else {
                    p.fill(0);
                }
            } else if outline {
                let a = p[3] as u16;
                for v in &mut p[..3] {
                    *v = (*v as u16 * 255 / a) as u8;
                }
                p[3] = 255;
            }
        }
    }
    pub fn backdrop(&mut self, center: f64, edge: f64) {
        let color = |rgb: f64| {
            let [r, g, b, a] = (rgb as u32).to_be_bytes();
            Color::from_rgba8(r, g, b, a)
        };
        let shader = RadialGradient::new(
            Point::from_xy(320., 250.),
            Point::from_xy(320., 270.),
            410.,
            vec![
                GradientStop::new(0.049, color(center)),
                GradientStop::new(1., color(edge)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        )
        .unwrap();
        self.pixels.fill_rect(
            Rect::from_xywh(0., 0., 640., 640.).unwrap(),
            &Paint {
                shader,
                ..Paint::default()
            },
            Transform::identity(),
            None,
        );
    }
}
