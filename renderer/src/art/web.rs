//! Render a mobile formation from one snapshot, keeping draw closures inside the frame.
use super::*;
use std::io::Read;

thread_local! {
    static ART:Art=Art::new();
    static OUTPUT:RefCell<Vec<u8>>=const {RefCell::new(Vec::new())};
    static SHEETS:RefCell<[Option<Surface>;4]>=RefCell::new(Default::default());
}
fn canvas(a: &Art, w: f64, h: f64) -> V {
    let c = Class("Canvas").call(a, U, vec![]);
    c.put("width".into(), N(w));
    c.put("height".into(), N(h));
    c.method(a, "getContext", vec![])
}
fn classic(c: &V, args: &V) {
    let val = |i| args.at(i).num();
    let k = val(0) as usize;
    if k >= 16 {
        return;
    }
    let d = val(1);
    let hit = val(2);
    let t = val(3);
    let j = val(4);
    let boss = args.at(7).yes();
    let low = args.at(9).yes();
    let flap = matches!(k, 4 | 5 | 7 | 11 | 12 | 13) && !low && (t / 205. + j).floor() % 3. == 1.;
    let pose = if hit < 142. && d.abs() > 65. {
        3
    } else if (-80.0..100.).contains(&d) {
        2
    } else if (-300.0..210.).contains(&d) || flap {
        1
    } else {
        0
    };
    let scale = match (k, boss) {
        (0..=2, true) => [4.8, 4.5, 3.9][k],
        (0..=2, false) => 2.65,
        (_, true) => 2.28,
        _ => 1.12,
    };
    let blit = |src: &Surface, x: f64, y: f64| {
        let snap = |x: f64| (x + 0.5).floor() as f32;
        c.get("surface").bitmap().borrow_mut().image(
            src,
            vec![
                x as f32,
                y as f32,
                192.,
                144.,
                snap((val(5) * 5.).round() - 96. * scale),
                snap((val(6) * 5.).round() - 132. * scale),
                snap(192. * scale),
                snap(144. * scale),
            ],
            1.,
            1.,
            false,
        )
    };
    if k < 3 {
        let atlas = include_bytes!("../classic.bin");
        let frame = if low {
            0
        } else {
            ((t + j * 417.) * 512. / (10000. * std::f64::consts::PI)).round() as usize % 512
        };
        let i = ((k * 4 + pose) * 512 + frame) * 4;
        let start = u32::from_le_bytes(atlas[i..i + 4].try_into().unwrap()) as usize;
        let mut tile = Surface::new(192, 144);
        flate2::read::ZlibDecoder::new(&atlas[start..])
            .read_exact(tile.pixels.data_mut())
            .unwrap();
        blit(&tile, 0., 0.);
    } else {
        let sheets: [&[u8]; 4] = [
            include_bytes!("../../../afk_sh/data/cast-wild.png"),
            include_bytes!("../../../afk_sh/data/cast-night.png"),
            include_bytes!("../../../afk_sh/data/cast-lords.png"),
            include_bytes!("../../../afk_sh/data/cast-myth.png"),
        ];
        SHEETS.with_borrow_mut(|cache| {
            let tile = cache[k / 4].get_or_insert_with(|| {
                let mut s = Surface::new(1, 1);
                s.pixels = tiny_skia::Pixmap::decode_png(sheets[k / 4]).unwrap();
                s
            });
            blit(tile, (pose * 192) as f64, ((k % 4) * 144) as f64)
        })
    }
}

impl Art {
    fn scene(&self, r: &V) -> Bitmap {
        let chibi = self.var(0, "Chibi");
        let cast = self.var(0, "pixelCast");
        let bram = self.var(0, "Bram");
        let iris = self.var(0, "Iris");
        let c = canvas(self, 960., 400.);
        c.method(
            self,
            "setTransform",
            vec![N(960. / 1520.), N(0.), N(0.), N(400. / 563.), N(0.), N(0.)],
        );
        let s = r.get("state");
        let t = s.get("clock");
        let low = s.get("reduced");
        let pos = r.get("pos");
        let targets = r.get("targets");
        let boss = r.get("boss");
        let mobs = r.get("mobs");
        let party = r.get("party");
        let fx = arr(vec![]);
        let front = arr(vec![]);
        s.put("paintHero".into(), chibi.get("actor"));
        chibi.method(
            self,
            "follow",
            vec![c.clone(), r.get("companion"), t.clone(), low.clone()],
        );
        for row in r.get("monsters").items() {
            let args = row.at(0);
            if r.get("classic").yes() {
                classic(&c, &args)
            } else {
                let mut a = vec![c.clone()];
                a.extend(args.items());
                chibi.method(self, "monster", a);
            }
            let x = args.at(5).num() * 5.;
            let y = row.at(1).num() * 5.;
            let bar = r.get("bar").num();
            for (color, dx, dy, w, h) in [
                ("#200f24", -2., 16., bar + 4., 12.),
                ("#ff776d", 0., 18., bar * row.at(2).num(), 8.),
            ] {
                c.put("fillStyle".into(), st(color));
                c.method(
                    self,
                    "fillRect",
                    vec![N(x - bar / 2. + dx), N(y + dy), N(w), N(h)],
                );
            }
        }
        for a in r.get("actors").items() {
            let h = a.at(0);
            let melee = matches!(h.num() as i32, 0 | 4 | 6 | 8 | 9);
            cast.method(
                self,
                "actor",
                vec![
                    c.clone(),
                    h,
                    a.at(1),
                    a.at(2),
                    a.at(3),
                    s.clone(),
                    a.at(4),
                    a.at(5),
                    a.at(6),
                    st("#ffd57d"),
                    B(melee),
                    N(5.),
                    pos.clone(),
                    fx.clone(),
                    front.clone(),
                ],
            );
        }
        for f in front.items() {
            f.call(self, U, vec![]);
        }
        if !low.yes() {
            let lift = if boss.yes() { 28. } else { 14. };
            let centers = arr(targets
                .items()
                .iter()
                .map(|p| arr(vec![p.at(0), N(p.at(1).num() - lift)]))
                .collect());
            if !r.get("bramEffects").items().is_empty() {
                bram.method(
                    self,
                    "enemyFX",
                    vec![
                        c.clone(),
                        r.get("bramEffects"),
                        centers.clone(),
                        mobs.clone(),
                        boss.clone(),
                        N(5.),
                        r.get("ms"),
                        s.get("actorAnchors"),
                        s.get("hp"),
                    ],
                );
            }
            for row in fx.items() {
                let a = row.at(1);
                let x = row.at(2).num();
                let y = row.at(3).num();
                let u = row.at(4).num();
                let w = row.at(5).num();
                if row.at(0).num() == 0. && a.get("skill").yes() {
                    let allies = arr((0..3)
                        .filter(|&i| s.get("hp").at(i).yes() && party.at(i).num() >= 0.)
                        .map(|i| {
                            let p = pos.at(i);
                            arr(vec![p.at(0), p.at(1), B(size(i).eq(&a.get("revived")))])
                        })
                        .collect());
                    cast.method(
                        self,
                        "bramFX",
                        vec![c.clone(), a, N(x), N(y), N(u), N(w - lift), allies, N(5.)],
                    );
                } else {
                    let age = a.get("age").num();
                    if !(-240.0..=0.).contains(&age) || x > u - 40. {
                        continue;
                    }
                    let q = 1. + age / 240.;
                    let skill = a.get("skill").yes();
                    c.put(
                        "fillStyle".into(),
                        st(if skill { "#ad95ff" } else { "#ffe085" }),
                    );
                    c.method(
                        self,
                        "fillRect",
                        vec![
                            N(5. * (x + (u - x) * q)),
                            N(5. * (y - 18.) - (q * std::f64::consts::PI).sin() * 38.),
                            N(62.),
                            N(if skill { 17. } else { 6. }),
                        ],
                    );
                }
            }
            let anchors = s.get("actorAnchors");
            if !s.get("iris").items().is_empty() {
                iris.method(
                    self,
                    "effects",
                    vec![
                        c.clone(),
                        s.get("iris"),
                        anchors.clone(),
                        centers,
                        mobs,
                        boss,
                        N(5.),
                        N(563. / 5.),
                    ],
                );
            }
            if !s.get("triggers").items().is_empty() {
                let points = arr(targets
                    .items()
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        anchors.at(i).otherwise(|| {
                            arr(vec![
                                p.at(0),
                                N(p.at(1).num() - if i < 3 { 15. } else { lift }),
                            ])
                        })
                    })
                    .collect());
                bram.method(
                    self,
                    "passive",
                    vec![c.clone(), s.get("triggers"), points, N(5.)],
                );
            }
            let halo = r.get("halo");
            if halo.yes() {
                bram.method(
                    self,
                    "halo",
                    vec![
                        c.clone(),
                        halo.clone(),
                        anchors.at(halo.get("owner").num() as usize),
                        N(5.),
                    ],
                );
            }
        }
        c.get("surface").bitmap()
    }
    fn mobile(&self, request: Value) -> Option<Bitmap> {
        self.clock.set(Some(0.));
        let op = request[0].as_str()?;
        let args = V::from_json(request[1].clone());
        let chibi = self.var(0, "Chibi");
        let cast = self.var(0, "pixelCast");
        let image = match op {
            "equip" => {
                chibi.method(self, "equip", args.items());
                for h in args.at(1).items() {
                    cast.method(self, "dress", vec![h.get("id"), h.get("palette")]);
                }
                return None;
            }
            "scene" => return Some(self.scene(&args)),
            "expedition" => {
                let ctx = canvas(self, 128., 40.);
                let mut a = vec![ctx.clone()];
                a.extend(args.items());
                chibi.method(self, op, a);
                return Some(ctx.get("surface").bitmap());
            }
            "Bram" | "Iris" | "Sora" | "Elin" => self.var(0, op).method(self, "cell", args.items()),
            "portrait" | "hero" | "pet" | "beast" => chibi.method(self, op, args.items()),
            _ => return None,
        };
        Some(image.get("surface").bitmap())
    }
}

#[no_mangle]
pub extern "C" fn sprite() -> u32 {
    let Ok(request) = crate::REQUEST.with_borrow(|v| serde_json::from_slice(v)) else {
        return 0;
    };
    ART.with(|a| {
        let mark = a.scopes.borrow().len();
        let image = a.mobile(request);
        a.scopes.borrow_mut().truncate(mark);
        let Some(img) = image else { return 0 };
        let img = img.borrow();
        let pixels = &img.pixels;
        OUTPUT.with_borrow_mut(|out| {
            out.clear();
            out.extend_from_slice(pixels.data());
            // tiny-skia stores premultiplied colors. ImageData uses straight RGBA.
            for p in out.as_chunks_mut::<4>().0 {
                let alpha = p[3] as u32;
                if alpha != 0 && alpha != 255 {
                    for c in &mut p[..3] {
                        *c = ((*c as u32 * 255 + alpha / 2) / alpha).min(255) as u8;
                    }
                }
            }
        });
        pixels.width() << 16 | pixels.height()
    })
}
#[no_mangle]
pub extern "C" fn pixels() -> *const u8 {
    OUTPUT.with_borrow(|v| v.as_ptr())
}
