//! Convert a combat timeline into an ordered draw list. Preserve each slot
//! for the whole wave so defeated monsters never shift the surviving line.
use serde_json::{json, Value};
fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_default()
}
fn index(v: &Value) -> usize {
    v.as_u64().unwrap_or(u64::MAX) as usize
}
fn damaged(frame: &Value, i: usize) -> bool {
    list(&frame[5])
        .iter()
        .any(|hit| hit[0] == i && num(&hit[1]) < 0.)
}
fn entrance(left: f64, time: f64) -> f64 {
    let remaining = 296. - left - time.max(0.) * 105.;
    if remaining <= -6. {
        0.
    } else if remaining >= 6. {
        remaining
    } else {
        (remaining + 6.).powi(2) / 24.
    }
}

pub fn plan(r: &Value) -> Value {
    let frames = list(&r["frames"]);
    let time = num(&r["time"]);
    let t = num(&r["t"]);
    let len = frames.partition_point(|f| num(&f[0]) <= time);
    let events = &frames[..len];
    let Some(current) = events.last() else {
        return Value::Null;
    };
    let hp = &current[1];
    let mobs = &current[2];
    let party = &r["party"];
    let boss = r["boss"] == true;
    let low = r["low"] == true;
    let classic = r["mode"] == "classic";
    let count = list(&frames[0][2]).len();
    let gaps = count.saturating_sub(1) as f64;
    let gap = (136. / gaps.max(1.)).min(37.);
    let left = if count == 3 { 276. } else { 286. } - gaps * gap;
    let offset = if boss || low {
        0.
    } else {
        entrance(left, time)
    };
    let region = if r["mode"] == "local" && !boss {
        r["theme"].as_i64().unwrap_or(-1)
    } else {
        -1
    };
    let kind = [0, 8, 9, 6, 7, 1, 4, 2, 3, 5]
        .get(region as usize)
        .copied()
        .unwrap_or_else(|| index(&r["monster"]));
    let mut pos = vec![[109., 102.], [60., 102.], [23., 102.]];
    let mut targets = pos.clone();
    for i in 0..list(mobs).len() {
        let [x, y] = if boss {
            [236., 102.]
        } else {
            [
                left + i as f64 * gap + offset,
                if i % 2 == 0 { 102. } else { 99. },
            ]
        };
        let up = if matches!(kind, 4 | 5 | 7 | 11 | 12 | 13) {
            11. + if low {
                0.
            } else {
                (2. * (t / 320. + (i + 3) as f64).sin()).round()
            }
        } else {
            0.
        };
        pos.push([x, y]);
        targets.push([x, y - up * 0.563]);
    }
    let age = |f: &Value| (time - num(&f[0])) * 1000.;
    let mut halo = Value::Null;
    if let Some(owner) = list(party).iter().position(|h| h == 0) {
        if let Some(at) = events.iter().rposition(|f| {
            num(&f[1][owner]) != 0.
                && list(&f[9])
                    .iter()
                    .any(|a| a[0] == "undying" && a[1] == owner)
        }) {
            let hit = events[at + 1..].iter().find(|f| damaged(f, owner));
            halo = json!({"owner":owner,"age":age(&events[at]),"broken":hit.map(age)});
        }
    }
    let mut triggers = vec![];
    for f in frames {
        let ms = age(f);
        if !(-400.0..510.).contains(&ms) {
            continue;
        }
        for a in list(&f[9]) {
            if party[index(&a[1])] == 0 || a[0] == "block"
                || (party[index(&a[1])] == 3 && matches!(a[0].as_str(), Some("guardian" | "undying"))) {
                let mut row = vec![json!(ms)];
                row.extend_from_slice(list(a));
                triggers.push(row);
            }
        }
    }
    let deaths: Vec<_> = list(hp)
        .iter()
        .enumerate()
        .map(|(i, life)| {
            if num(life) != 0. || num(&party[i]) > 3. {
                return None;
            }
            events
                .windows(2)
                .rev()
                .find(|w| num(&w[0][1][i]) != 0. && num(&w[1][1][i]) == 0.)
                .map(|w| age(&w[1]))
        })
        .collect();
    let iris: Vec<Value> = list(&r["iris"])
        .iter()
        .filter(|a| num(&a["at"]) <= time + 0.45 && num(&a["at"]) > time - 3.25)
        .map(|a| {
            let mut value = a.clone();
            value["age"] = json!((time - num(&a["at"])) * 1000.);
            value
        })
        .collect();
    let mut actors = vec![];
    let mut monsters = vec![];
    for i in (0..pos.len()).rev() {
        let act = frames.iter().enumerate().rev().find(|(_, a)| {
            a[4] == i
                && num(&a[0]) < time + 0.45
                && num(&a[0]) > time - 0.55
                && !(matches!(party[i].as_i64(), Some(0 | 2 | 3)) && matches!(a[6].as_str(), Some("Cháy" | "Độc" | "Chảy máu")))
        });
        let hit = events
            .iter()
            .rev()
            .find(|a| damaged(a, i))
            .map_or(9999., age);
        let [x, y] = pos[i];
        if i >= 3 {
            let life = num(&mobs[i - 3]);
            if life == 0. && hit > 180. {
                continue;
            }
            let d = act.map_or(999., |(_, a)| age(a));
            let base = if classic { targets[i][1] } else { y };
            monsters.push(json!([
                [
                    r["monster"],
                    d,
                    hit,
                    t,
                    i,
                    x,
                    base,
                    boss,
                    offset,
                    low,
                    region
                ],
                y,
                life / num(&frames[0][2][i - 3]).max(1.)
            ]));
            continue;
        }
        let h = party[i].as_i64().unwrap_or(-1);
        if h < 0
            || (h <= 3
                && num(&hp[i]) == 0.
                && deaths.get(i).copied().flatten().unwrap_or(1500.) >= 1500.)
        {
            continue;
        }
        let mut target = 3;
        let mut a = Value::Null;
        if h == 1 {
            if let Some(shot) = iris
                .iter()
                .filter(|a| a["actor"] == i && a["dot"] != true && num(&a["age"]) < 455.)
                .min_by(|l, r| num(&l["age"]).abs().total_cmp(&num(&r["age"]).abs()))
            {
                target = shot["target"].as_u64().unwrap_or(3) as usize;
                a = shot.clone();
            }
        } else if let Some((at, frame)) = act {
            target = frame[5][0][0].as_u64().unwrap_or(3) as usize;
            let skill = frame[6].as_str().unwrap_or("");
            a = json!({"age":age(frame),"skill":frame[6],"target":target,"variant":index_or_zero(&r["variants"][i][skill])});
            if matches!(h, 0 | 2 | 3) {
                let cast = &r["bram_casts"][at.to_string()];
                if cast.is_array() {
                    a["skill"] = cast[0].clone();
                    a["element"] = cast[1].clone();
                }
                let key = a["skill"].as_str().unwrap_or("").trim_end_matches(" ✦");
                let variant = &r["variants"][i][key];
                a["variant"] = variant.clone();
                if variant.is_null() {
                    a["skill"] = json!("")
                }
                if h == 0 && variant == 5 && at > 0 {
                    let revived = list(&frame[1])
                        .iter()
                        .enumerate()
                        .position(|(j, v)| num(v) > 0. && num(&frames[at - 1][1][j]) == 0.);
                    a["revived"] = json!(revived.map_or(-1, |j| j as i64));
                }
                if h == 3 {
                    let mut aid = vec![];
                    for j in 0..3 {
                        let restored = list(&frame[5]).iter().any(|hit| hit[0] == j && num(&hit[1]) > 0.);
                        if restored || (matches!(variant.as_u64(), Some(2 | 5)) && num(&frame[1][j]) > 0.) {
                            aid.push(j);
                        }
                    }
                    a["aid"] = json!(aid);
                }
                let mut ids = vec![];
                for row in list(&frame[5]) {
                    let id = index(&row[0]);
                    if (3..targets.len()).contains(&id) && num(&row[1]) <= 0. && !ids.contains(&id)
                    {
                        ids.push(id)
                    }
                }
                if let Some(&first) = ids.first() {
                    target = first;
                    a["target"] = json!(first)
                }
                a["targets"] = json!(ids
                    .iter()
                    .map(|&id| [
                        targets[id][0],
                        targets[id][1] - if boss { 28. } else { 14. }
                    ])
                    .collect::<Vec<_>>());
            }
        }
        if let Some(pt) = targets.get(target).or_else(|| targets.get(3)) {
            actors.push(json!([h, i, a, hit, pt[0], pt[1], x]));
        }
    }
    let victory = if r["win"] == true && list(mobs).iter().all(|v| num(v) == 0.) {
        age(frames.last().unwrap())
    } else {
        -1.
    };
    json!({"state":{"iris":iris,"actorAnchors":[],"clock":t,"ranks":[0,0,0],"hp":hp,"reduced":low,"victory":victory,"triggers":triggers,"deaths":deaths},
        "targets":targets,"pos":pos,"boss":boss,"mobs":mobs,"party":party,"companion":r["companion"],"halo":halo,
        "bar":(gap*4.).floor().min(110.),"classic":classic,"bramEffects":r["bramEffects"],"ms":time*1000.,
        "monsters":monsters,"actors":actors,"eventCount":len,"floating":labels(events,time,party,&pos,&halo,low)})
}
fn index_or_zero(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0)
}

/// PixelHUD uses a six-column monospace grid. Reserve text boxes in that
/// grid so hit labels do not depend on the device's installed system font.
fn labels(
    events: &[Value],
    time: f64,
    party: &Value,
    pos: &[[f64; 2]],
    halo: &Value,
    low: bool,
) -> Vec<Value> {
    let mut taken = Vec::<(f64, f64, f64)>::new();
    if !low && halo["broken"].as_f64().is_none_or(|age| age < 320.) {
        if let Some([x, y]) = pos.get(index(&halo["owner"])) {
            taken.push((x * 5., (y - 32.) * 5., 90.))
        }
    }
    let mut output = vec![];
    let mut label = |text: &str, x: f64, y: f64, color: u32| {
        let half = (text.chars().count() as f64 * 15. + 6.).min(756.);
        let x = x.clamp(half, 1520. - half);
        let y = [0., -52., 52., -104., 104., -156., 156., -208.]
            .into_iter()
            .map(|dy| y + dy)
            .find(|&row| {
                (126.0..=335.).contains(&row)
                    && taken
                        .iter()
                        .all(|&(u, v, w)| (u - x).abs() >= half + w || (row - v).abs() >= 50.)
            })
            .unwrap_or(y);
        taken.push((x, y, half));
        output.push(json!([text, x, y, 5, color, half * 2.]));
    };
    for f in &events[events.len().saturating_sub(6)..] {
        let age = time - num(&f[0]);
        if age > 0.55 {
            continue;
        }
        let actor = index(&f[4]);
        if let (Some(pt), Some(name)) = (
            pos.get(actor),
            f[6].as_str().filter(|name| !name.is_empty()),
        ) {
            label(name, (pt[0] * 5.).max(125.), 155., 0xffe89a);
        }
        let mut hits: Vec<(usize, i64, &str)> = vec![];
        for hit in list(&f[5]) {
            let id = index(&hit[0]);
            let amount = num(&hit[1]) as i64;
            let mark = hit[2].as_str().unwrap_or("");
            if party[actor] != 1 || id < 3 || amount > 0 {
                hits.push((id, amount, mark));
                continue;
            }
            if let Some(row) = hits.iter_mut().find(|row| row.0 == id && row.1 <= 0) {
                row.1 += amount;
                if amount < 0 && row.2 != "!" {
                    row.2 = mark
                }
            } else {
                hits.push((id, amount, if amount == 0 { "MISS" } else { mark }))
            }
        }
        for (id, amount, mark) in hits {
            if let Some(pt) = pos.get(id) {
                label(
                    &format!("{amount}{mark}"),
                    pt[0] * 5.,
                    235. - age * 120.,
                    if amount > 0 {
                        0x79ffbb
                    } else if mark.is_empty() {
                        0xffffff
                    } else {
                        0xffe17a
                    },
                )
            }
        }
    }
    output
}
