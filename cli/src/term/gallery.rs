//! Terminal and animated HTML galleries share the combat drawing code.
use super::{
    bigscene, colors::*, foes, game::*, int, pixel, scenery::Put, showcase, vfx, Row, Tint, DATA,
};
use serde_json::Map;

fn label(text: &str, w: usize, t: Tint) -> Row {
    (center(&slice(text, 0, w), w), vec![t; w])
}
fn heading(text: &str) -> String {
    paint(
        &format!("  {text}  "),
        &vec![Tint::B(TITLE, true); clen(text) + 4],
    )
}
fn groups(out: &mut Vec<String>, blocks: &[Vec<Row>], per: usize, gap: usize) {
    for group in blocks.chunks(per.max(1)) {
        let widths: Vec<_> = group
            .iter()
            .map(|b| b.iter().map(|r| clen(&r.0)).max().unwrap_or(0))
            .collect();
        for y in 0..group.iter().map(Vec::len).max().unwrap_or(0) {
            let mut text = String::new();
            let mut colors = Vec::new();
            for (block, w) in group.iter().zip(&widths) {
                let start = colors.len();
                if let Some((line, tints)) = block.get(y) {
                    text.push_str(&ljust(line, *w));
                    colors.extend_from_slice(tints);
                } else {
                    text.push_str(&" ".repeat(*w))
                }
                text.push_str(&" ".repeat(gap));
                colors.resize(start + w + gap, Tint::No);
            }
            out.push(paint(text.trim_end(), &colors));
        }
        out.push(String::new());
    }
}

/// gallery.skill_panel
pub fn skill_panel(h: usize, n: usize, p: f64) -> Vec<Row> {
    let skill = &kit_of(h as i64)["actives"][n];
    let name = s(&skill["name"]);
    let mut st = bigscene::Stage::new(40, 0);
    let cast = if (0.25..=0.6).contains(&p) { 3 } else { 0 };
    st.blit(
        0,
        0,
        &pixel::rows(&Map::new(), h as i64, 0, None, p, (16, 16), cast, false),
        None,
    );
    let beast = &DATA["monsters"][0];
    for x in [24, 30, 36] {
        for (dy, row) in strs(&beast["sprite"]).iter().enumerate() {
            st.put(
                4 + dy as i64,
                x - 2,
                row,
                Tint::C(beast["color"].as_i64().unwrap_or(180)),
            );
        }
    }
    let count = match s(&skill["target"]).as_str() {
        "one" => 1,
        "two" => 2,
        _ => 3,
    };
    vfx::demo(&mut st, p, &name, count, (h * 7 + n) as i64);
    let mut rows = st.lines();
    rows.truncate(12);
    for (line, tints) in &mut rows {
        *line = ljust(line, 41);
        tints.resize(41, Tint::No)
    }
    rows.push(label(
        &format!("{} · {name}", hero(h as i64)),
        41,
        Tint::B(HERO[h], true),
    ));
    rows
}

pub fn render(width: usize, t: f64) -> String {
    let dim = Tint::C(DIM);
    let mut out = vec![
        heading("BOSS · 10 loài × 10 bậc = 100 boss (ảnh: Chúa Tể của mỗi vùng)"),
        String::new(),
    ];
    let mut blocks = Vec::new();
    for z in 0..10 {
        let stage = z * 10 + 10;
        let color = Tint::B(tint(z), true);
        let top = ljust(
            &format!("     {}", s(&consts("engine", "BOSS_CROWN")[9]).repeat(3)),
            16,
        );
        let mut rows = vec![(top, vec![Tint::B(221, true); 16])];
        rows.extend(bigscene::beast_rows(z, t, 0, color, true, 1));
        while rows.len() < 9 {
            rows.push(label("", 16, Tint::No))
        }
        rows.push(label(&boss_name(stage), 18, color));
        rows.push(label(&zone(z), 18, dim));
        rows.push(label(&format!("ải {}–{stage}", z * 10 + 1), 18, dim));
        blocks.push(rows);
    }
    groups(&mut out, &blocks, width / 20, 4);
    out.push(heading("BOSS RIÊNG · Boss ngày (theo thứ) và Hầm ngục"));
    blocks.clear();
    for key in consts("foes", "FOES").as_object().unwrap().keys() {
        let place = match key.as_str() {
            "fire" => "Boss ngày · T2 Lửa",
            "ice" => "Boss ngày · T3 Băng",
            "bolt" => "Boss ngày · T4 Sét",
            "holy" => "Boss ngày · T5 Thánh",
            "rune" => "Hầm ngục · Hầm Rune",
            _ => "Hầm ngục · Đền Huy hiệu",
        };
        let mut rows = foes::big(key, t, 1);
        rows.push(label(&foes::name(key), 20, Tint::B(foes::tint(key), true)));
        rows.push(label(place, 20, dim));
        blocks.push(rows);
    }
    groups(&mut out, &blocks, width / 24, 4);
    out.push("  Thứ 6, 7, CN: Boss ngày theo hệ bạn chọn bằng ←→ ở trang Boss ngày.".into());
    out.push(String::new());
    out.push(heading(
        "BẬC BOSS · số cuối của ải quyết định bậc và đặc tính",
    ));
    for (k, title) in strs(consts("engine", "BOSS_TITLE")).iter().enumerate() {
        let mut crown = s(&consts("engine", "BOSS_CROWN")[k]);
        if crown.is_empty() {
            crown = "·".into()
        }
        let color = int(&consts("engine", "BOSS_TINT")[k]);
        let text = format!(
            "  ải x{}  {crown}  {title:<12} {}",
            (k + 1) % 10,
            boss_trait(k as i64 + 1)
        );
        let mut colors = vec![Tint::No; 9];
        colors.resize(
            clen(&text),
            Tint::B(if color == 0 { 250 } else { color }, true),
        );
        out.push(paint(&text, &colors));
    }
    out.push(String::new());
    out.push(heading("HÌNH THÁI · Hóa Thần khi trùng sinh lần đầu"));
    let face = |h, n, skin| pixel::rows(&Map::new(), h, n, skin, t, (24, 24), 0, false);
    for h in 0..form_heroes() {
        blocks.clear();
        for (n, name) in strs(&consts("forms", "NAMES")[h as usize])
            .iter()
            .enumerate()
        {
            let title = if n == 0 {
                "Gốc".into()
            } else {
                format!("Lv{}", consts("forms", "LEVELS")[n])
            };
            let mut rows = face(h, n as i64, None);
            rows.push(label(&format!("{} · {title}", hero(h)), 24, Tint::C(KEY)));
            rows.push(label(name, 24, Tint::C(TITLE)));
            blocks.push(rows);
        }
        groups(&mut out, &blocks, width / 26, 2);
    }
    out.push(heading("SKIN TƯỚNG · mặc định và mọi skin"));
    let heroes = DATA["heroes"].as_array().unwrap();
    for (i, h) in heroes.iter().enumerate() {
        blocks.clear();
        let mut rows = face(i as i64, 0, None);
        rows.push(label(&s(&h["name"]), 24, Tint::B(HERO[i], true)));
        rows.push(label("mặc định", 24, dim));
        blocks.push(rows);
        for skin in DATA["cosmetics"]["skins"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|v| v["hero"] == h["name"])
        {
            let r = int(&skin["rarity"]) as usize;
            let mut rows = face(i as i64, 0, skin["id"].as_i64());
            rows.push(label(
                &s(&skin["name"]),
                24,
                Tint::B(showcase::RARITY_TINT[r], true),
            ));
            rows.push(label(["Thường", "Hiếm", "Siêu hiếm"][r], 24, dim));
            blocks.push(rows);
        }
        groups(&mut out, &blocks, width / 26, 2);
    }
    out.push(heading("HIỆU ỨNG CHIÊU · 60 chiêu, mỗi chiêu một hiệu ứng"));
    let p = if t == 0.3 {
        0.5
    } else {
        ((t - 0.3) / (18. * 0.18) * 2.) % 1.
    };
    blocks = (0..heroes.len() * 6)
        .map(|i| skill_panel(i / 6, i % 6, p))
        .collect();
    groups(&mut out, &blocks, width / 43, 2);
    out.push(heading("THÚ ĐỒNG HÀNH · thường và tiến hóa (Lv10)"));
    blocks.clear();
    for k in 0..consts("engine", "PETS").as_array().unwrap().len() {
        for (e, key, palette, suffix) in [
            (false, "PETS", "PET_TINT", ""),
            (true, "EVOLVED", "EVO_TINT", " ✦"),
        ] {
            let mut rows = showcase::pet(k as i64, e, t, true);
            let name = s(&consts("engine", key)[k]) + suffix;
            rows.push(label(
                &name,
                24,
                Tint::B(int(&consts("showcase", palette)[k]), true),
            ));
            blocks.push(rows);
        }
    }
    groups(&mut out, &blocks, width / 26, 2);
    out.join("\n")
}

fn hex(n: usize) -> String {
    if n < 16 {
        return s(&consts("gallery", "XTERM")[n]);
    }
    if n >= 232 {
        return format!("{:02x}", 8 + 10 * (n - 232)).repeat(3);
    }
    let k = n - 16;
    let steps = [0, 95, 135, 175, 215, 255];
    format!(
        "{:02x}{:02x}{:02x}",
        steps[k / 36],
        steps[k / 6 % 6],
        steps[k % 6]
    )
}

// Decode the SGR subset emitted by colors::paint. Each line starts with a clean palette.
fn html_line(line: &str, out: &mut String) {
    let (mut fg, mut bg, mut bold) = (None, None, false);
    for part in line.split(ESC) {
        let text = if let Some((seq, rest)) = part
            .split_once('m')
            .filter(|(seq, _)| seq.bytes().all(|b| b == b';' || b.is_ascii_digit()))
        {
            bold = false;
            let mut codes = seq.split(';');
            while let Some(code) = codes.next() {
                match code {
                    "0" | "" => {
                        fg = None;
                        bg = None;
                        bold = false
                    }
                    "1" => bold = true,
                    "49" => bg = None,
                    "38" | "48" if codes.next() == Some("5") => {
                        let c = codes.next().and_then(|v| v.parse().ok());
                        if code == "38" {
                            fg = c
                        } else {
                            bg = c
                        }
                    }
                    _ => {}
                }
            }
            rest
        } else {
            part
        };
        if text.is_empty() {
            continue;
        }
        let styled = bold || fg.is_some() || bg.is_some();
        if styled {
            out.push_str("<span style=\"");
            if let Some(c) = fg {
                out.push_str(&format!("color:#{};", hex(c)))
            }
            if bold {
                out.push_str("font-weight:bold;")
            }
            if let Some(c) = bg {
                out.push_str(&format!("background-color:#{};", hex(c)))
            }
            out.push_str("\">");
        }
        out.push_str(
            &text
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;")
                .replace('\'', "&#x27;"),
        );
        if styled {
            out.push_str("</span>")
        }
    }
}

pub fn html(path: &str) -> std::io::Result<()> {
    use std::io::{BufWriter, Write};
    let mut file = BufWriter::new(std::fs::File::create(path)?);
    file.write_all(
        concat!(
            "<!DOCTYPE html><html lang=vi><meta charset=utf-8><title>AFK.sh · Gallery</title>",
            "<style>body{background:#0d0d12;color:#ccc;margin:24px}",
            "pre{font:14px/1.12 Menlo,Consolas,monospace;margin:0}</style>"
        )
        .as_bytes(),
    )?;
    let mut frame = String::new();
    for i in 0..18 {
        frame.clear();
        frame.push_str(if i == 0 {
            "<pre class=\"f\">"
        } else {
            "<pre class=\"f\" hidden>"
        });
        for (j, line) in render(130, 0.3 + i as f64 * 0.18).split('\n').enumerate() {
            if j > 0 {
                frame.push('\n')
            }
            html_line(line, &mut frame);
        }
        frame.push_str("</pre>");
        file.write_all(frame.as_bytes())?;
    }
    file.write_all(
        concat!(
            "<script>const f=document.querySelectorAll('pre.f');let i=0;",
            "setInterval(()=>{f[i].hidden=true;i=(i+1)%f.length;f[i].hidden=false},180);",
            "</script></html>"
        )
        .as_bytes(),
    )?;
    file.flush()
}
