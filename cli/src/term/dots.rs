//! afk_sh/dots.py: the battle state the native renderer (afk-render) draws
//! as chibi pixels in Ghostty/Kitty, and the graphics-protocol canvas that
//! streams its PNG frames into the terminal.
use super::fight::{Fight, Frame};
use super::game::{appearance, consts, form, s, zone as zone_name};
use super::{int, num, pyround, truthy, DATA};
use serde_json::{json, Map, Value};

fn kit_skill(h: i64, n: usize) -> String {
    let kits = consts("kits", "KITS");
    let len = kits.as_array().map_or(0, Vec::len) as i64;
    let k = if h < len { h } else { int(&DATA["heroes"][h as usize]["kit"]) };
    s(&kits[k as usize]["actives"][n]["name"])
}

/// iris.event: Iris's arrows of frame `index`, or None
fn iris_event(fight: &Fight, index: usize, frame: &Frame) -> Option<Map<String, Value>> {
    let owner = frame.actor;
    if !(0..3).contains(&owner) || fight.team[owner as usize].hero != 1 {
        return None;
    }
    let arrows: Vec<i64> = frame.hits.iter().filter(|h| h.0 >= 3 && h.1 <= 0).map(|h| h.0).collect();
    if arrows.is_empty() {
        return None;
    }
    let raw = fight.raw["casts"].get(index.to_string()).and_then(|c| c[0].as_str()).map(str::to_string).unwrap_or_else(|| frame.skill.clone());
    let name = raw.strip_suffix(" ✦").unwrap_or(&raw).to_string();
    let variant = (0..6).find(|&n| kit_skill(1, n) == name).map_or(-1, |n| n as i64);
    let act = fight.team[owner as usize].raw[22].as_array().and_then(|a| a.iter().find(|x| x[0].as_str() == Some(&name)).cloned());
    let fx: Vec<(String, Value)> = act.as_ref().and_then(|a| a[6].as_array()).map(|v| v.iter().map(|p| (s(&p[0]), p[1].clone())).collect()).unwrap_or_default();
    let get = |k: &str| fx.iter().rev().find(|(x, _)| x == k).map(|(_, v)| v.clone());
    let element = if get("burn").is_some() {
        1
    } else if get("freeze").is_some() {
        2
    } else if get("stun").map_or(0., |v| num(&v)) > if variant == 5 { 4. } else { 0. } {
        3
    } else {
        0
    };
    let mut landed: Vec<i64> = frame.hits.iter().filter(|h| h.0 >= 3 && h.1 < 0).map(|h| h.0).collect();
    landed.sort_unstable();
    landed.dedup();
    let triggers = fight.raw["frames"][index][9].as_array().cloned().unwrap_or_default();
    let flags: Vec<Value> = triggers
        .iter()
        .filter(|t| int(&t[1]) == owner && t[0].as_str().is_some_and(|x| x.starts_with("iris-")))
        .map(|t| json!([t[0].as_str().unwrap_or("").chars().skip(5).collect::<String>(), t[2]]))
        .collect();
    let mut out = Map::new();
    out.insert("actor".into(), json!(owner));
    out.insert("at".into(), fight.raw["frames"][index][0].clone());
    out.insert("target".into(), json!(arrows[0]));
    out.insert("arrows".into(), json!(arrows));
    out.insert("landed".into(), json!(landed));
    out.insert("skill".into(), json!(if variant >= 0 { name } else { String::new() }));
    out.insert("variant".into(), json!(variant.max(0)));
    out.insert("element".into(), json!(element));
    out.insert("dot".into(), json!(["Cháy", "Độc", "Chảy máu"].contains(&frame.skill.as_str())));
    out.insert("flags".into(), json!(flags));
    Some(out)
}

/// bram.enemy_effects(fight, now): Bram's landed elemental casts
fn enemy_effects(fight: &Fight, now: i64) -> Vec<Value> {
    let frames = &fight.frames;
    let mut out = vec![];
    let casts = fight.raw["casts"].as_object().cloned().unwrap_or_default();
    let mut ordered: Vec<(usize, Value)> = casts.iter().filter_map(|(k, v)| k.parse().ok().map(|i| (i, v.clone()))).collect();
    ordered.sort_by_key(|x| x.0);
    for (index, cast) in ordered {
        let (name, element) = (s(&cast[0]), int(&cast[1]));
        if index >= frames.len() || !(0..3).contains(&frames[index].actor) {
            continue;
        }
        let frame = &frames[index];
        let start = pyround(frame.at * 1000.);
        if now < start {
            continue;
        }
        let unit = &fight.team[frame.actor as usize];
        if !matches!(unit.hero, 0 | 2 | 3) {
            continue;
        }
        let Some(act) = unit.raw[22].as_array().and_then(|a| a.iter().find(|x| x[0].as_str() == Some(&name)).cloned()) else { continue };
        let fx: Vec<(String, Value)> = act[6].as_array().map(|v| v.iter().map(|p| (s(&p[0]), p[1].clone())).collect()).unwrap_or_default();
        let get = |k: &str| fx.iter().rev().find(|(x, _)| x == k).map(|(_, v)| v.clone());
        if unit.hero == 3 {
            let shield = get("shield").map_or(0., |v| num(&v));
            if shield > 0. || get("buff").is_some_and(|v| truthy(&v)) {
                let (variant, ticks) = if shield > 0. { (5, pyround(shield)) } else { (2, 30) };
                let end = start + ticks * 100;
                if now < end {
                    out.push(json!([-1, variant, start, end, []]));
                }
            }
        }
        if element == 0 || !truthy(&act[2]) || now >= start + 3140 {
            continue;
        }
        let mut length = 650;
        if element == 1 && get("burn").is_some_and(|v| truthy(&v)) {
            length = 3000;
        } else if element == 2 && get("freeze").is_some_and(|v| truthy(&v)) {
            length = pyround(get("freeze").map_or(0., |v| num(&v))) * 100;
        } else if element == 3 {
            length = 650.max(pyround(get("stun").map_or(0., |v| num(&v))) * 100);
        }
        let mut targets: Vec<i64> = vec![];
        for (j, n, _) in &frame.hits {
            if *j >= 3 && *n < 0 && !targets.contains(j) {
                targets.push(*j);
            }
        }
        for target in targets {
            if now < start + 3000 && get("mark").is_some_and(|v| truthy(&v)) {
                out.push(json!([target, 4, start, start + 3000, []]));
            }
            if unit.hero != 0 && !get(match element { 1 => "burn", 2 => "freeze", _ => "stun" }).is_some_and(|v| truthy(&v)) {
                continue;
            }
            let mut end = start + length;
            let mut pulses = vec![];
            for event in &frames[index + 1..] {
                let at = pyround(event.at * 1000.);
                if at > end {
                    break;
                }
                if !event.hits.iter().any(|h| h.0 == target && h.1 < 0) {
                    continue;
                }
                if element == 1 && event.actor == frame.actor && event.skill == "Cháy" {
                    pulses.push(at);
                    if pulses.len() == 3 {
                        end = at + 140;
                        break;
                    }
                }
                if element == 2
                    && (0..3).contains(&event.actor)
                    && !["Cháy", "Độc", "Chảy máu"].contains(&event.skill.as_str())
                    && [0, 1, 4, 6].contains(&super::game::kit(fight.team[event.actor as usize].hero))
                {
                    end = at;
                    break;
                }
            }
            out.push(json!([target, element, start, end, pulses]));
        }
    }
    out
}

fn palette(g: &Map<String, Value>, h: i64) -> Value {
    if h < 0 {
        return Value::Null;
    }
    if let Some(u) = g.get("uniform").and_then(|u| u.get(h.to_string())) {
        if let Some(p) = consts("showcase", "UNIFORMS").get(int(u).to_string()).filter(|_| u.is_i64()) {
            return json!([p[0], p[1]]);
        }
    }
    match appearance(g, h) {
        Some(skin) => {
            let spec = super::showcase::spec_of(h, Some(skin));
            json!([spec["main"], spec["accent"]])
        }
        None => Value::Null,
    }
}

/// dots.snapshot: what the renderer needs to draw this moment of the fight
pub fn snapshot(calc: &super::screens::Calc, g: &Map<String, Value>, a: &Fight, f: &Frame) -> Value {
    let t = num(&g["elapsed"]);
    let heroes: Vec<i64> = a.team.iter().map(|u| if u.blank() { -1 } else { u.hero }).collect();
    let hero_at = |i: i64| heroes.get(i as usize).copied().unwrap_or(-1);
    let mut shots: Vec<Value> = vec![];
    let mut actions: Vec<Value> = vec![];
    let mut hits: Vec<Value> = vec![];
    let mut triggers: Vec<Value> = vec![];
    let mut halo: Option<(i64, i64, Option<i64>)> = None;
    let mut deaths: Vec<Option<i64>> = vec![None; 3];
    let casts = &a.raw["casts"];
    for (index, event) in a.frames.iter().enumerate() {
        let age = pyround((t - event.at) * 1000.);
        if age < -540 {
            break;
        }
        if age >= 0 && index > 0 {
            for slot in 0..3 {
                if event.hp[slot] == 0 && a.frames[index - 1].hp[slot] != 0 {
                    deaths[slot] = Some(age);
                }
            }
        }
        let raw_triggers = a.raw["frames"][index][9].as_array().cloned().unwrap_or_default();
        if age >= 0 && event.actor >= 0 {
            if let Some((owner, _, broken @ None)) = &mut halo {
                if event.hits.iter().any(|h| h.0 == *owner && h.1 < 0) {
                    *broken = Some(age);
                }
            }
            for tr in &raw_triggers {
                let owner = int(&tr[1]);
                if tr[0].as_str() == Some("undying") && hero_at(owner) == 0 && event.hp[owner as usize] != 0 {
                    halo = Some((owner, age, None));
                }
            }
        }
        if age < 3250 {
            if let Some(mut shot) = iris_event(a, index, event) {
                shot.insert("age".into(), json!(age));
                let dot = shot["dot"].as_bool().unwrap_or(false);
                let shot = Value::Object(shot);
                shots.push(shot.clone());
                if age < 430 {
                    for (j, n, mark) in &event.hits {
                        hits.push(json!([age, j, n, event.actor, mark == "!"]));
                    }
                }
                if !dot && (-450..455).contains(&age) {
                    actions.push(shot);
                }
                continue;
            }
        }
        if age >= 510 || event.actor < 0 {
            continue;
        }
        let src = event.actor;
        for tr in &raw_triggers {
            if hero_at(int(&tr[1])) == 0 || tr[0] == "block"
                || (hero_at(int(&tr[1])) == 3 && matches!(tr[0].as_str(), Some("guardian" | "undying"))) {
                triggers.push(json!([age, tr[0], tr[1], tr[2]]));
            }
        }
        if age < 430 {
            for (j, n, mark) in &event.hits {
                hits.push(json!([age, j, n, src, mark == "!"]));
            }
        }
        if src < 3 && matches!(hero_at(src), 0 | 2 | 3) && ["Cháy", "Độc", "Chảy máu"].contains(&event.skill.as_str()) {
            continue;
        }
        let cast = if src < 3 && [0, 2, 3].contains(&hero_at(src)) { casts.get(index.to_string()).cloned() } else { None };
        let raw_skill = cast.as_ref().map_or(event.skill.clone(), |c| s(&c[0]));
        let mut skill = raw_skill.strip_suffix(" ✦").unwrap_or(&raw_skill).to_string();
        if ["Tê cóng", "Sốc nhiệt", "Phá giáp", "Vỡ băng", "Thiêu đốt"].contains(&skill.as_str()) {
            skill.clear();
        }
        let window = if src < 3 && matches!(hero_at(src), 0 | 2 | 3) { (-500..500).contains(&age) } else { (-300..310).contains(&age) };
        if skill.is_empty() && !window {
            continue;
        }
        let target = match event.hits.iter().find(|h| h.1 <= 0 && (h.0 < 3) != (src < 3)) {
            Some(h) => h.0,
            None => {
                if skill.is_empty() {
                    continue;
                }
                event.hits.iter().find(|h| h.1 > 0).map_or(src, |h| h.0)
            }
        };
        let mut variant = 0;
        if src < 3 && !skill.is_empty() && hero_at(src) >= 0 {
            variant = (0..6).find(|&n| kit_skill(hero_at(src), n) == skill).unwrap_or(0) as i64;
        }
        let mut targets: Vec<i64> = vec![];
        for (j, n, _) in &event.hits {
            if *j >= 3 && *n <= 0 && !targets.contains(j) {
                targets.push(*j);
            }
        }
        let mut action = Map::new();
        action.insert("age".into(), json!(age));
        action.insert("actor".into(), json!(src));
        action.insert("target".into(), json!(target));
        action.insert("targets".into(), json!(targets));
        action.insert("skill".into(), json!(skill));
        action.insert("variant".into(), json!(variant));
        if src < 3 && hero_at(src) == 3 {
            let aid: Vec<_> = (0..3).filter(|&j| {
                event.hits.iter().any(|hit| hit.0 == j as i64 && hit.1 > 0)
                    || (!skill.is_empty() && matches!(variant, 2 | 5) && event.hp[j] > 0)
            }).collect();
            action.insert("aid".into(), json!(aid));
        }
        if let Some(c) = &cast {
            if hero_at(src) != 0 || variant < 3 {
                action.insert("element".into(), c[1].clone());
            }
        }
        if src < 3 && hero_at(src) == 0 && variant == 5 && index > 0 {
            let before = &a.frames[index - 1].hp;
            let revived = (0..3).find(|&j| before[j] == 0 && event.hp[j] != 0);
            action.insert("revived".into(), json!(revived));
        }
        if src < 3 && hero_at(src) == 2 && !skill.is_empty() && variant == 4 {
            let element = match &cast {
                Some(c) => c[1].clone(),
                None => calc.call(g, "active", &[json!(2), json!("a4")])[5].clone(),
            };
            action.insert("element".into(), element);
        }
        actions.push(Value::Object(action));
    }
    let special = g.get("_foe").and_then(Value::as_str).map(str::to_string);
    let stage = int(&g["stage"]);
    let zone = (stage - 1).div_euclid(10).rem_euclid(10);
    let kind = special.as_deref().and_then(|k| ["fire", "ice", "bolt", "holy", "rune", "serpent"].iter().position(|x| *x == k)).map(|i| i as i64 + 10);
    let position = if g.contains_key("_foe") || truthy(&g["boss"]) {
        Value::Null
    } else {
        let w = int(&g["waves"]);
        json!([w.div_euclid(5) + 1, w.rem_euclid(5) + 1])
    };
    let first = &a.frames[0].mobs;
    let mobs_sum: i64 = f.mobs.iter().sum();
    let enemy = if a.raw.get("enemy").is_some() { a.enemy } else { first.iter().sum() };
    let name = match &special {
        Some(k) if consts("foes", "FOES").get(k).is_some() => s(&consts("foes", "FOES")[k]["name"]),
        _ if truthy(&g["boss"]) => super::game::boss_name(stage),
        _ => format!("Quái {}/{}", f.mobs.iter().filter(|&&v| v > 0).count(), f.mobs.len()),
    };
    let victory = if f.mobs.iter().all(|&m| m == 0) && a.win { pyround((t - a.frames.last().map_or(0., |l| l.at)) * 1000.) } else { -1 };
    let pet = g.get("pet").map_or(-1, int);
    let looks: Vec<Value> = heroes
        .iter()
        .map(|&h| if h >= 0 { json!({"skin": appearance(g, h), "equipment": afk_core::mobile::sprite_gear(g, h).unwrap_or(Value::Null)}) } else { Value::Null })
        .collect();
    json!({
        "clock": pyround(t * 1000.),
        "duration": if a.raw.get("duration").is_some_and(|d| !d.is_null()) { json!(pyround(a.duration * 1000.)) } else { Value::Null },
        "position": position,
        "zoneName": zone_name(zone),
        "reduced": g.get("effects").and_then(Value::as_str) == Some("low"),
        "victory": victory,
        "phase": f.phase,
        "stage": stage,
        "mana": f.mana.iter().map(|&v| v as f64 / 100.).collect::<Vec<_>>(),
        "kind": kind,
        "heroes": heroes.iter().copied().map(super::game::art_id).collect::<Vec<_>>(),
        "palettes": heroes.iter().map(|&h| palette(g, h)).collect::<Vec<_>>(),
        "looks": looks,
        "companion": if pet >= 0 { json!([pet, int(&g["pets"][pet as usize]) >= 10]) } else { Value::Null },
        "bramSkin": appearance(g, 0),
        "uniform": g.get("uniform").and_then(|u| u.get("0")).cloned().unwrap_or(json!(0)),
        "levels": heroes.iter().map(|&h| if h >= 0 { int(&g["level"][h as usize]) } else { 0 }).collect::<Vec<_>>(),
        "ranks": heroes.iter().map(|&h| if h >= 0 { form(g, h) } else { 0 }).collect::<Vec<_>>(),
        "hp": a.team.iter().zip(&f.hp).map(|(u, &v)| v as f64 / u.hp.max(1) as f64).collect::<Vec<_>>(),
        "mobs": f.mobs.iter().zip(first).map(|(&v, &m)| v as f64 / m.max(1) as f64).collect::<Vec<_>>(),
        "enemy": mobs_sum as f64 / enemy.max(1) as f64,
        "zone": zone,
        "boss": g["boss"],
        "name": name,
        "triggers": triggers,
        "bramEffects": enemy_effects(a, pyround(t * 1000.)),
        "iris": shots,
        "halo": halo.map(|(owner, age, broken)| json!({"owner": owner, "age": age, "broken": broken})),
        "deaths": deaths,
        "actions": actions,
        "hits": hits,
    })
}

/// Scripted demo snapshots, with the same timeline as the live gallery.
pub fn shot(mut h:i64,mut k:i64,frame:i64,trio:bool)->Value{
 if trio{h=9;k=6}
 let t=frame*40;
 let (d,b)=(t-640,t-1600);
 let variant=[4,2,4,4,2,5,3,5,4,5][h as usize];
 let monster=if k<10{super::game::monster(k)}else{super::foes::name(["fire","ice","bolt","holy","rune","serpent"][(k-10)as usize])};
 let skill=["Nanh trăng","Đá lở","Rễ gai","Thủy triều","Siêu âm","Hút hồn","Băng chấn","Bão cánh","Phán xét","Long tức","Hỏa ngục","Bão tuyết","Sét lan","Thiên phạt","Cổ ấn","Nọc độc"][k as usize];
 let mut hits=vec![];
 let mut actions=vec![];
 let mut life=if d<0{0.84}else{0.53};
 if trio{
 let mut count=0;
 for (actor,(at,name)) in [(2280,"Long ảnh"),(680,"Lộn nhào"),(4080,"Hoa nở")].into_iter().enumerate(){
 let age=t-at;
 if age>=0{count+=1}
 if (-540..510).contains(&age){actions.push(json!({"actor":actor,"age":age,"skill":name,"target":3,"variant":0,"targets":[3]}))}
 if (0..430).contains(&age){hits.push(json!([age,3,-2486,actor,true]))}
 }
 life=1.-count as f64*0.3;
 }else{
 for (age,actor,target,n,name,v) in [(d,0,3,-2486,kit_skill(h,variant),variant),(b,3,0,-316,skill.into(),0)]{
 if (0..=430).contains(&age){hits.push(json!([age,target,n,actor,actor==0]))}
 if (-530..510).contains(&age){actions.push(json!({"actor":actor,"age":age,"skill":name,"target":target,"variant":v}))}
 }
 }
 let mut result=json!({"heroes":[h,(h+1)%10,(h+3)%10],"levels":[200,150,100],"ranks":[4,3,2],"hp":[if b<0{json!(1)}else{json!(0.68)},0.7,0.91],"mana":[if d<0{0.96}else{0.08},0.61,0.24],"clock":t,"duration":2120,"stage":if k<10{10*k+5}else{100},"zone":k%10,"boss":true,"name":monster,"mobs":[life],"enemy":life,"phase":2,"kind":k,"hits":hits,"actions":actions});
 if trio{
 result["heroes"]=json!([9,4,7]);result["ranks"]=json!([4,4,4]);result["hp"]=json!([1,1,1]);result["duration"]=json!(5760);result["name"]=json!("Gấu Thủ Lĩnh");
 }
 result
}
