//! `afk bar`: afk_sh/statusbar.py, the two tmux status lines (a mini battle
//! and a stats line) drawn from a projected copy of the save. Segments drop by
//! priority until the line fits the width. Nothing here writes the save.
use afk_core::pyjson::commas;
use afk_core::view::Views;
use serde_json::{Map, Value};

const BLOCKS: [&str; 9] = [" ", "▏", "▎", "▍", "▌", "▋", "▊", "▉", "█"];

type Part = (String, String);
type Seg = (i32, Vec<Part>);

pub struct Bar<'a> {
    t: Value,
    views: &'a Views,
    names: Vec<String>,
    monsters: Vec<String>,
    zones: Vec<String>,
    chests: Vec<String>,
    kits: Vec<i64>,
    cap: i64,
    /// time.time(), for the flashing news
    now: f64,
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().map(s).collect()).unwrap_or_default()
}

impl<'a> Bar<'a> {
    pub fn new(views: &'a Views, now: f64) -> Self {
        let all: Value = serde_json::from_str(afk_core::host::TABLES).unwrap_or(Value::Null);
        let t = all["bar"].clone();
        Bar {
            names: strings(&t["heroes"]),
            monsters: strings(&t["monsters"]),
            zones: strings(&t["zones"]),
            chests: strings(&t["chests"]),
            kits: t["kits"].as_array().map(|a| a.iter().map(i).collect()).unwrap_or_default(),
            cap: i(&t["cap"]),
            t,
            views,
            now,
        }
    }
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}
fn i(v: &Value) -> i64 {
    v.as_i64().unwrap_or_else(|| v.as_f64().map_or(0, |x| x as i64))
}
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.)
}
fn truthy(v: Option<&Value>) -> bool {
    afk_core::party::truthy(v)
}
fn part(text: impl Into<String>, style: &str) -> Part {
    (text.into(), style.to_string())
}

/// unicodedata.east_asian_width(c) in "WF" (Unicode 16 wide and fullwidth ranges)
pub(crate) fn wide(c: char) -> bool {
    let c = c as u32;
    matches!(c,
        0x1100..=0x115F | 0x231A..=0x231B | 0x2329..=0x232A | 0x23E9..=0x23EC | 0x23F0 | 0x23F3
        | 0x25FD..=0x25FE | 0x2614..=0x2615 | 0x2630..=0x2637 | 0x2648..=0x2653 | 0x267F | 0x268A..=0x268F
        | 0x2693 | 0x26A1 | 0x26AA..=0x26AB | 0x26BD..=0x26BE | 0x26C4..=0x26C5 | 0x26CE | 0x26D4
        | 0x26EA | 0x26F2..=0x26F3 | 0x26F5 | 0x26FA | 0x26FD | 0x2705 | 0x270A..=0x270B | 0x2728
        | 0x274C | 0x274E | 0x2753..=0x2755 | 0x2757 | 0x2795..=0x2797 | 0x27B0 | 0x27BF
        | 0x2B1B..=0x2B1C | 0x2B50 | 0x2B55 | 0x2E80..=0x303E | 0x3041..=0x33FF | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF | 0xA000..=0xA4CF | 0xA960..=0xA97F | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF
        | 0xFE10..=0xFE19 | 0xFE30..=0xFE6F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6 | 0x16FE0..=0x18CFF
        | 0x1B000..=0x1B2FF | 0x1F004 | 0x1F0CF | 0x1F18E | 0x1F191..=0x1F19A | 0x1F200..=0x1F251
        | 0x1F300..=0x1F320 | 0x1F32D..=0x1F335 | 0x1F337..=0x1F37C | 0x1F37E..=0x1F393
        | 0x1F3A0..=0x1F3CA | 0x1F3CF..=0x1F3D3 | 0x1F3E0..=0x1F3F0 | 0x1F3F4 | 0x1F3F8..=0x1F43E
        | 0x1F440 | 0x1F442..=0x1F4FC | 0x1F4FF..=0x1F53D | 0x1F54B..=0x1F54E | 0x1F550..=0x1F567
        | 0x1F57A | 0x1F595..=0x1F596 | 0x1F5A4 | 0x1F5FB..=0x1F64F | 0x1F680..=0x1F6C5 | 0x1F6CC
        | 0x1F6D0..=0x1F6D2 | 0x1F6D5..=0x1F6D7 | 0x1F6DC..=0x1F6DF | 0x1F6EB..=0x1F6EC
        | 0x1F6F4..=0x1F6FC | 0x1F7E0..=0x1F7EB | 0x1F7F0 | 0x1F90C..=0x1F93A | 0x1F93C..=0x1F945
        | 0x1F947..=0x1F9FF | 0x1FA70..=0x1FAFF | 0x20000..=0x3FFFD)
}
/// unicodedata.combining(c) != 0 for the marks text here can hold
fn combining(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F)
}
pub fn width(text: &str) -> usize {
    text.chars().filter(|c| !combining(*c)).map(|c| if wide(c) { 2 } else { 1 }).sum()
}

fn render(parts: &[Part], tmux: bool) -> String {
    if !tmux {
        return parts.iter().map(|(t, _)| t.as_str()).collect();
    }
    parts
        .iter()
        .map(|(text, style)| {
            let text = text.replace('#', "##");
            if style.is_empty() { text } else { format!("#[{style}]{text}#[default]") }
        })
        .collect()
}

/// statusbar.fit
fn fit(segments: Vec<Seg>, limit: usize, tmux: bool) -> String {
    let mut keep = segments;
    while !keep.is_empty() {
        let parts: Vec<Part> = keep.iter().flat_map(|(_, p)| p.iter().cloned()).collect();
        let size: usize = parts.iter().map(|(t, _)| width(t)).sum();
        if size <= limit || keep.len() == 1 {
            return render(&parts, tmux);
        }
        // min by (priority, -index): the lowest priority, the last of equals
        let mut drop = 0;
        for (k, seg) in keep.iter().enumerate() {
            if (seg.0, -(k as i64)) < (keep[drop].0, -(drop as i64)) {
                drop = k;
            }
        }
        keep.remove(drop);
    }
    String::new()
}

/// statusbar.hp_bar
fn hp_bar(v: f64, total: f64, size: usize) -> Part {
    let share = if total <= 0. { 0. } else { (v / total).clamp(0., 1.) };
    let n = (share * size as f64 * 8.).round_ties_even() as usize;
    let (full, rest) = (n / 8, n % 8);
    let mut text = "█".repeat(full);
    if rest != 0 && full < size {
        text += BLOCKS[rest];
    }
    let have = text.chars().count();
    if have < size {
        text += &"·".repeat(size - have);
    }
    let colour = if share <= 0.3 { "colour203" } else if share <= 0.6 { "colour221" } else { "colour114" };
    (text, format!("fg={colour}"))
}

/// statusbar.short
fn short(n: f64) -> String {
    for (div, mark) in [(1e9, "B"), (1e6, "M"), (1e3, "k")] {
        if n >= div {
            let x = format!("{:.1}", n / div);
            return x.trim_end_matches('0').trim_end_matches('.').to_string() + mark;
        }
    }
    format!("{n:.0}")
}

fn clock(t: f64) -> String {
    let t = t.trunc() as i64;
    format!("{:02}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
}

impl Bar<'_> {
    fn tiers(&self, chests: &Value) -> Vec<i64> {
        let mut out = vec![0; self.chests.len()];
        if let Some(m) = chests.as_object() {
            for (key, n) in m {
                let t: usize = key.split(':').nth(1).and_then(|x| x.parse().ok()).unwrap_or(0);
                let k = t.min(out.len() - 1);
                out[k] += i(n);
            }
        }
        out
    }

    fn chest_parts(&self, chests: &Value) -> Vec<Part> {
        let mut out = vec![];
        for (t, n) in self.tiers(chests).into_iter().enumerate() {
            if n != 0 {
                let colour = i(&self.t["tier"][t]);
                out.push(part(format!("●{n} "), &format!("fg=colour{colour}{}", if t >= 2 { ",bold" } else { "" })));
            }
        }
        if out.is_empty() {
            out.push(part("trống ", "fg=colour240"));
        }
        out
    }

    fn keys(g: &Map<String, Value>, s: Option<i64>) -> i64 {
        let s = s.unwrap_or_else(|| i(&g["frontier"]));
        g.get("keys").and_then(|k| k.get(s.to_string())).map_or(0, i)
    }

    /// statusbar.events
    fn events(&self, before: Option<&Map<String, Value>>, g: &Map<String, Value>) -> Vec<String> {
        let Some(b) = before else { return vec![] };
        let mut out = vec![];
        let coins = |x: &Map<String, Value>| x["pending"].get("coins").map_or(0, i);
        if coins(g) > coins(b) {
            out.push("✦ XU THIÊN!".to_string());
        }
        let keysum = |x: &Map<String, Value>| x.get("keys").and_then(Value::as_object).map_or(0, |m| m.values().map(i).sum::<i64>());
        if i(&g["best"]) > i(&b["best"]) {
            out.push(format!("★ Thắng boss {}!", i(&g["best"])));
        } else if keysum(g) > keysum(b) {
            out.push("⚷ CHÌA KHÓA BOSS!".into());
        } else if truthy(g.get("gate")) && !truthy(b.get("gate")) {
            out.push(format!("✗ Thua boss {}", i(&g["frontier"])));
        }
        let gained = self.tiers(&g["pending"]["chests"]);
        let had = self.tiers(&b["pending"]["chests"]);
        for t in (2..gained.len()).rev() {
            if gained[t] > had[t] {
                out.push(format!("▣ Rương {}!", self.chests[t]));
            }
        }
        let lv = |x: &Map<String, Value>| -> Vec<i64> { x["level"].as_array().map(|a| a.iter().map(i).collect()).unwrap_or_default() };
        let (now, then) = (lv(g), lv(b));
        let ups: Vec<String> = (0..now.len().min(then.len()))
            .filter(|&h| now[h] > then[h])
            .map(|h| format!("{} Lv{}", self.names[h], now[h]))
            .collect();
        if !ups.is_empty() {
            out.push(format!("↑ {}", ups[..ups.len().min(3)].join(", ")));
        }
        out
    }

    /// forms.current
    fn form(g: &Map<String, Value>, h: usize) -> i64 {
        if let Some(v) = g.get("_preview_form") {
            return i(v);
        }
        let top = if g.get("reborn").is_some_and(|r| truthy(r.get(h))) {
            4
        } else if truthy(g.get("breaks")) {
            (i(&g["breaks"][h]) / 5).min(3)
        } else {
            0
        };
        let pin = g.get("form_pins").and_then(|p| p.get(h.to_string()));
        match pin {
            Some(Value::Bool(b)) if i64::from(*b) <= top => i64::from(*b),
            Some(Value::Number(n)) if n.is_i64() && (0..=top).contains(&n.as_i64().unwrap_or(-1)) => n.as_i64().unwrap_or(0),
            _ => top,
        }
    }

    /// battle_view.boss_art(s, phase)[1].strip()
    fn boss_face(&self, s: i64, phase: i64) -> String {
        let arts = self.t["boss_art"].as_array().map_or(0, Vec::len).max(1) as i64;
        let rows = &self.t["boss_art"][((s - 1) / 10).rem_euclid(arts) as usize];
        let row = center(&s_of(&rows[1]), 11);
        let mut row = row;
        if phase >= 2 {
            row = row.replace('◉', "✹").replace(['◣', '◢'], "▲");
            let chars: Vec<char> = row.chars().collect();
            if chars.len() >= 2 {
                row = format!("≋{}≋", chars[1..chars.len() - 1].iter().collect::<String>());
            }
        }
        row.trim().to_string()
    }

    /// battle_view.beast(zone, stage, j)[1].strip()
    fn beast(&self, zone: i64, stage: i64, j: i64) -> String {
        let packs = self.t["packs"].as_array().map_or(1, Vec::len).max(1) as i64;
        let pack = self.t["packs"][zone.rem_euclid(packs) as usize].as_array().cloned().unwrap_or_default();
        let n = pack.len().max(1) as i64;
        s(&pack[((stage + j * (1 + stage % 2)).rem_euclid(n)) as usize]).trim().to_string()
    }

    /// statusbar.scene
    fn scene(&self, g: &Map<String, Value>, w: usize, tmux: bool, news: &[String]) -> Result<String, String> {
        let a = self.views.encounter(g, None, None).map_err(str::to_string)?;
        let t = f(&g["elapsed"]);
        let frames = a["frames"].as_array().cloned().unwrap_or_default();
        let recent: Vec<&Value> = frames.iter().filter(|fr| f(&fr[0]) <= t + 1e-8).collect();
        let fr = *recent.last().ok_or("frames")?;
        let st = i(&g["stage"]);
        let zone = (st - 1).div_euclid(10);
        let team = a["team"].as_array().cloned().unwrap_or_default();
        let hp0: Vec<f64> = frames[0][2].as_array().map(|v| v.iter().map(f).collect()).unwrap_or_default();
        let roomy = w >= 110;
        let size = if w >= 80 { 3 } else { 2 };
        let boss = truthy(g.get("boss"));
        let phase = i(&fr[7]);
        let mut segs: Vec<Seg> = vec![];
        let monster = &self.monsters[zone.rem_euclid(self.monsters.len() as i64) as usize];
        let tag = if boss { format!(" BOSS {monster} P{phase} ") } else { format!(" Ải {st:02} ") };
        segs.push((9, vec![part(tag, if boss { "fg=colour16,bg=colour203,bold" } else { "fg=colour16,bg=colour110,bold" }), part(" ", "")]));
        if !news.is_empty() {
            let flash = if (self.now.trunc() as i64) % 2 != 0 { "bg=colour221" } else { "bg=colour203" };
            segs.push((10, vec![part(format!(" {} ", news.join("  ")), &format!("fg=colour16,{flash},bold")), part(" ", "")]));
        }
        let zname = &self.zones[zone.rem_euclid(self.zones.len() as i64) as usize];
        segs.push((2, vec![part(format!("{zname}  "), "fg=colour245")]));
        let tail = &recent[recent.len().saturating_sub(6)..];
        let mut party = vec![];
        let sigils: Vec<char> = s(&self.t["sigils"]).chars().collect();
        for (k, u) in team.iter().enumerate() {
            if f(&u[2]) == 0. && f(&u[1]) == 0. {
                continue; // engine.is_blank
            }
            let hero = i(&u[0]) as usize;
            let name = &self.names[hero];
            if f(&fr[1][k]) == 0. {
                party.push(part(format!("✝{name} "), "fg=colour240"));
                party.push(part(format!("{}  ", "·".repeat(size)), "fg=colour240"));
                continue;
            }
            let acting = tail.iter().any(|r| i(&r[4]) == k as i64 && t - f(&r[0]) < 0.6);
            let rank = Self::form(g, hero);
            let crest = format!("{}{}", sigils.get(hero).copied().unwrap_or(' '), "▁▂▄▆█".chars().nth(rank as usize).unwrap_or('▁'));
            let colour = format!("fg=colour{}", i(&self.t["hero"][hero]));
            party.push(part(crest, if acting { "fg=colour231,bold" } else { &colour }));
            if roomy {
                party.push(part(name.clone(), "fg=colour250"));
            }
            party.push(part(" ", ""));
            party.push(hp_bar(f(&fr[1][k]), f(&u[2]), size));
            party.push(part("  ", ""));
        }
        segs.push((8, party));
        let lane: usize = if roomy { 9 } else { 5 };
        let last = recent.iter().rev().find(|r| i(&r[4]) >= 0 && r[5].as_array().is_some_and(|h| !h.is_empty()));
        let mut track = vec!["·".to_string(); lane];
        let mut dmg = String::new();
        if let Some(last) = last {
            let pos = (lane - 1).min(((t * 3.) % lane as f64).trunc() as usize);
            let actor = i(&last[4]);
            let hero_side = actor < 3;
            let mut glyph = if hero_side {
                let hero = i(&team[actor as usize][0]) as usize;
                s(&self.t["shot"][self.kits[hero] as usize])
            } else {
                "‹".to_string()
            };
            if hero_side && !s(&last[6]).is_empty() {
                glyph = "✦".into();
            }
            let idx = if hero_side { pos } else { lane - 1 - pos };
            track[idx] = glyph.chars().next().map(String::from).unwrap_or_default();
            let hits = last[5].as_array().cloned().unwrap_or_default();
            let total: i64 = hits.iter().map(|h| i(&h[1])).filter(|&n| n < 0).sum();
            let heal: i64 = hits.iter().map(|h| i(&h[1])).filter(|&n| n > 0).sum();
            let crit = hits.iter().any(|h| h[2].as_str() == Some("!"));
            dmg = if total != 0 {
                format!("{}{}", commas(total), if crit { "!" } else { "" })
            } else if heal != 0 {
                format!("+{}", commas(heal))
            } else {
                "MISS".into()
            };
        }
        segs.push((5, vec![part(track.concat(), "fg=colour221"), part(" ", "")]));
        if !dmg.is_empty() {
            let style = if dmg.starts_with('+') { "fg=colour114,bold" } else { "fg=colour203,bold" };
            let pad = 7usize.saturating_sub(dmg.chars().count());
            segs.push((4, vec![part(format!("{}{dmg}  ", " ".repeat(pad)), style)]));
        }
        let mut foes = vec![];
        let mobs: Vec<f64> = fr[2].as_array().map(|v| v.iter().map(f).collect()).unwrap_or_default();
        if boss {
            foes.push(part(format!("{} ", self.boss_face(st, phase)), "fg=colour203,bold"));
            foes.push(hp_bar(mobs[0], hp0[0], size * 2));
            if roomy {
                foes.push(part(format!(" {}", commas(mobs[0] as i64)), "fg=colour245"));
            }
        } else {
            let alive: Vec<usize> = (0..mobs.len()).filter(|&j| mobs[j] != 0.).collect();
            let cap = if roomy { 6 } else { 3 };
            for &j in alive.iter().take(cap) {
                let hit = tail.iter().any(|r| {
                    t - f(&r[0]) < 0.6 && r[5].as_array().is_some_and(|hs| hs.iter().any(|x| i(&x[0]) == j as i64 + 3))
                });
                let face = self.beast(zone, st, j as i64);
                let tints = self.t["tint"].as_array().map_or(1, Vec::len).max(1) as i64;
                let tint = format!("fg=colour{}", i(&self.t["tint"][zone.rem_euclid(tints) as usize]));
                foes.push(part(face, if hit { "fg=colour203,bold" } else { &tint }));
                foes.push(hp_bar(mobs[j], hp0[j], 2));
                foes.push(part(" ", ""));
            }
            if alive.len() > cap {
                foes.push(part(format!("+{} ", alive.len() - cap), "fg=colour180"));
            }
            if alive.is_empty() {
                foes.push(part("[¤] ", "fg=colour221,bold"));
            }
            foes.push(part(format!("{}/{}", alive.len(), mobs.len()), "fg=colour245"));
        }
        segs.push((8, foes));
        if let Some(last) = last {
            let actor = i(&last[4]);
            if !s(&last[6]).is_empty() && actor < 3 && roomy {
                let hero = i(&team[actor as usize][0]) as usize;
                segs.push((1, vec![part(format!("  {}: {}", self.names[hero], s(&last[6])), "fg=colour176,italics")]));
            }
        }
        Ok(fit(segs, w, tmux))
    }

    /// statusbar.forecast
    fn forecast(&self, g: &Map<String, Value>) -> Result<Option<Part>, String> {
        if truthy(g.get("boss")) || i(&g["best"]) >= self.cap {
            return Ok(None);
        }
        let s = i(&g["frontier"]);
        if Self::keys(g, None) == 0 {
            return Ok(Some(part(format!("Boss {s} cần ⚷"), "fg=colour222")));
        }
        let a = self.views.encounter(g, Some(s), Some(true)).map_err(str::to_string)?;
        if a["win"].as_bool() == Some(true) {
            return Ok(Some(part(format!("Boss {s} ✓ ~{:.0}s", f(&a["duration"])), "fg=colour114")));
        }
        let need = if a["reason"].as_str() == Some("Hết giờ") { "thiếu DPS → nâng ATK" } else { "thiếu máu → nâng giáp" };
        Ok(Some(part(format!("Boss {s} ✗ {need}"), "fg=colour209")))
    }

    /// statusbar.stats
    fn stats(&self, g: &mut Map<String, Value>, w: usize, tmux: bool, away: f64) -> Result<String, String> {
        let p = g["pending"].clone();
        let a = self.views.encounter(g, None, None).map_err(str::to_string)?;
        let mut segs: Vec<Seg> = vec![];
        let state_tag = if truthy(g.get("fallen")) {
            part("HARDCORE ✝", "fg=colour203,bold")
        } else if truthy(g.get("boss")) {
            part(format!("BOSS {:4.1}s", f(&a["duration"]) - f(&g["elapsed"])), "fg=colour203,bold")
        } else if truthy(g.get("gate")) || !truthy(g.get("auto")) {
            part("FARM", "fg=colour245")
        } else if Self::keys(g, None) == 0 {
            part(format!("SĂN ⚷ ải {}", i(&g["frontier"])), "fg=colour222")
        } else if i(&g["waves"]) >= 5 {
            part("Đủ lượt · có chìa boss", "fg=colour222")
        } else {
            part(format!("⚷{} Boss sau {} lượt thắng", Self::keys(g, None), 5 - i(&g["waves"])), "fg=colour245")
        };
        let cap = 3600 * (12 + g["runes"].get(3).map_or(0, i));
        if away >= (cap - 7200) as f64 {
            let text = if away >= cap as f64 {
                " ⚠ ĐẦY AFK · mở game để tính tiếp ".to_string()
            } else {
                format!(" ⚠ AFK {}/{}h · mở game để tính tiếp ", clock(away), cap / 3600)
            };
            segs.push((10, vec![part(text, "fg=colour231,bg=colour160,bold"), part(" ", "")]));
        } else {
            segs.push((9, vec![part(" AFK.sh ", "fg=colour16,bg=colour221,bold"), part(" ", "")]));
        }
        let mut cp = 0;
        for u in a["team"].as_array().cloned().unwrap_or_default() {
            cp += Views::cp(&u).map_err(str::to_string)?;
        }
        segs.push((6, vec![part(format!("LC {}", commas(cp)), "fg=colour117,bold"), part("  ", "")]));
        segs.push((8, vec![part(format!("{}G", short(f(&g["gold"]))), "fg=colour221,bold"), part("  ", "")]));
        segs.push((4, vec![part(format!("{} EXP", short(f(&g["xp"]))), "fg=colour176"), part("  ", "")]));
        let count = Views::loot_count(&p).map_err(str::to_string)?;
        segs.push((8, vec![part(format!("▣ {count}"), "fg=colour180,bold"), part(" ", "")]));
        let mut chest = self.chest_parts(&p["chests"]);
        chest.push(part(" ", ""));
        segs.push((6, chest));
        let seconds = f(&p["seconds"]);
        segs.push((7, vec![part(format!("⏱ {}", clock(seconds)), "fg=colour250"), part("  ", "")]));
        let coins = g.get("coins").map_or(0, i) + p.get("coins").map_or(0, i);
        if coins != 0 {
            segs.push((7, vec![part(format!("✦ {coins} xu"), "fg=colour195,bold"), part("  ", "")]));
        }
        let stage = i(&g["stage"]);
        let r = afk_core::mobile::rates(g, stage, self.now)?;
        let (gold, boxes) = if seconds >= 120. { (r[0] * 60., count as f64 * 3600. / seconds) } else { (r[0] * 60., r[2] * 60.) };
        if gold != 0. {
            segs.push((3, vec![part(format!("{}G/h · {}▣/h", short(gold), short(boxes)), "fg=colour180"), part("  ", "")]));
        }
        segs.push((4, vec![state_tag, part("  ", "")]));
        let better = afk_core::mobile::upgrades(g, self.now)?;
        if better != 0 {
            segs.push((7, vec![part(format!("↑ {better} món tốt hơn"), "fg=colour114,bold"), part("  ", "")]));
        }
        if let Some(tip) = self.forecast(g)? {
            segs.push((6, vec![tip, part("  ", "")]));
        }
        segs.push((2, vec![part(format!("Kỷ lục {}/100", i(&g["best"])), "fg=colour245"), part("  ", "")]));
        if truthy(g.get("mission")) {
            let left = f(&g["mission"][1]);
            let text = if left <= 0. { "Thám hiểm xong ✓".to_string() } else { format!("Thám hiểm {}", clock(left)) };
            segs.push((5, vec![part(text, "fg=colour114"), part("  ", "")]));
        }
        segs.push((1, vec![part(format!("Vàng {}", commas(i(&g["gold"]))), "fg=colour245")]));
        Ok(fit(segs, w, tmux))
    }

    /// statusbar.render
    pub fn render(&self, g: &mut Map<String, Value>, w: i64, line: i64, tmux: bool, away: f64, before: Option<&Map<String, Value>>) -> Result<String, String> {
        let w = w.max(20) as usize;
        if line != 0 {
            return self.stats(g, w, tmux, away);
        }
        if truthy(g.get("fallen")) {
            return Ok(" ✝ Đội đã ngã xuống (hardcore)".into());
        }
        let news = self.events(before, g);
        self.scene(g, w, tmux, &news)
    }
}

fn s_of(v: &Value) -> String {
    s(v)
}

/// str.center(n) as Python pads (the extra space goes right when the gap is odd
/// and the text is even, left otherwise).
fn center(text: &str, n: usize) -> String {
    let len = text.chars().count();
    if len >= n {
        return text.to_string();
    }
    let gap = n - len;
    let left = gap / 2 + (gap & n & 1);
    format!("{}{text}{}", " ".repeat(left), " ".repeat(gap - left))
}
