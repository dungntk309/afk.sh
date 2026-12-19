//! JSON data packs. Build both sets of tables before exposing either to the game.
use crate::term;
use afk_core::host;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

type Result<T> = std::result::Result<T, &'static str>;
fn text(v: &Value) -> Result<&str> {
    v.as_str()
        .filter(|s| !s.trim().is_empty() && !s.chars().any(char::is_control))
        .ok_or("Invalid text in mod")
}
fn rows(v: &Value, n: usize) -> Result<()> {
    let list = v
        .as_array()
        .filter(|a| a.len() == n)
        .ok_or("Invalid list in mod")?;
    for s in list {
        text(s)?;
    }
    Ok(())
}
fn push(v: &mut Value, x: Value) {
    v.as_array_mut().expect("bundled array").push(x)
}
fn copy(v: &mut Value, i: usize) {
    let x = v[i].clone();
    push(v, x)
}
fn index(s: &str, v: &Value) -> Result<usize> {
    s.parse::<usize>()
        .ok()
        .filter(|&i| v.get(i).is_some())
        .ok_or("Invalid mod index")
}
fn apply(p: &Value) -> Result<(Value, Value)> {
    let mut t = term::defaults();
    let mut c: Value = serde_json::from_str(host::TABLES).unwrap();
    let obj = p.as_object().ok_or("Expected a JSON object")?;
    for (key, v) in obj {
        match key.as_str() {
            "heroes" if v.is_array() => (),
            "items" | "skills" | "monsters" if v.is_object() => (),
            _ => return Err("Invalid mod section"),
        }
    }
    c["mod_unlocks"] = json!([]);
    let mut last = t["heroes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|h| h["unlock"].as_u64())
        .filter(|&n| n <= 100)
        .max()
        .unwrap_or(0);
    for extra in p["heroes"].as_array().into_iter().flatten() {
        let k = extra["kit"]
            .as_u64()
            .filter(|&k| k < 8)
            .ok_or("Invalid kit")? as usize;
        let name = text(&extra["name"])?;
        if t["heroes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|h| h["name"].as_str().unwrap().to_lowercase() == name.to_lowercase())
        {
            return Err("Duplicate hero");
        }
        last = extra["unlock"]
            .as_u64()
            .filter(|&s| (last..=100).contains(&s))
            .ok_or("Invalid hero unlock")?;
        rows(&extra["items"], 3)?;
        let mut h = t["heroes"][k].clone();
        for key in [
            "name", "role", "trait", "base", "items", "unlock", "sprite", "element", "color",
            "weapon",
        ] {
            if let Some(x) = extra.get(key) {
                h[key] = x.clone()
            }
        }
        for field in ["role", "trait", "weapon"] {
            text(&h[field])?;
        }
        rows(&h["sprite"], 4)?;
        if !h["base"].as_array().is_some_and(|a| {
            a.len() == 2
                && a.iter()
                    .all(|n| n.as_f64().is_some_and(|x| x > 0. && x.is_finite()))
        }) || !h["color"].as_u64().is_some_and(|n| n <= 255)
            || !h["element"].as_u64().is_some_and(|n| n < 4)
        {
            return Err("Invalid hero stats");
        }
        let id = t["heroes"].as_array().unwrap().len();
        push(&mut c["mod_unlocks"], json!([id, last]));
        for (key, field) in [
            ("HERO", "name"),
            ("ROLE", "role"),
            ("BASE", "base"),
            ("TRAIT", "trait"),
            ("UNLOCK", "unlock"),
        ] {
            push(&mut t["consts"]["engine"][key], h[field].clone())
        }
        push(
            &mut t["consts"]["battle_view"]["HEROES"],
            h["sprite"].clone(),
        );
        push(
            &mut t["consts"]["catalog"]["FILTERS"][0][1],
            h["name"].clone(),
        );
        for path in [
            "/consts/showcase/HERO",
            "/showcase/hero",
            "/consts/forms/NAMES",
            "/consts/forms/SIGNATURE",
        ] {
            if let Some(v) = t.pointer_mut(path).filter(|v| v.is_array()) {
                copy(v, k)
            }
        }
        for (path, field) in [
            ("/data/names", "name"),
            ("/data/base", "base"),
            ("/data/element", "element"),
            ("/data/kit", "kit"),
            ("/pages/hero", "name"),
            ("/pages/role", "role"),
            ("/pages/colors/hero", "color"),
            ("/pages/kits/kit_of", "kit"),
            ("/bar/hero", "color"),
            ("/bar/heroes", "name"),
            ("/bar/kits", "kit"),
        ] {
            push(c.pointer_mut(path).unwrap(), h[field].clone())
        }
        copy(&mut c["data"]["forms"], k);
        copy(&mut c["pages"]["palette"], k);
        c["pages"]["looks"][id.to_string()] = json!({"":c["pages"]["looks"][k.to_string()][""]});
        push(&mut t["heroes"], h);
    }
    for (s, names) in p["items"].as_object().into_iter().flatten() {
        let i = index(s, &t["heroes"])?;
        rows(names, 3)?;
        t["heroes"][i]["items"] = names.clone();
    }
    let items: Vec<Vec<Value>> = t["consts"]["engine"]["SLOT"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(i, slot)| {
            t["heroes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|h| h["items"].get(i).unwrap_or(slot).clone())
                .collect()
        })
        .collect();
    for v in [&mut t["consts"]["engine"]["NAMES"], &mut c["data"]["items"]] {
        *v = json!(items)
    }
    c["pages"]["book_names"] = json!(items);
    for (s, m) in p["monsters"].as_object().into_iter().flatten() {
        let i = index(s, &t["monsters"])?;
        if !m.is_object() {
            return Err("Invalid monster");
        }
        if let Some(b) = m.get("boss") {
            if !b.as_f64().is_some_and(|x| (0.25..=5.).contains(&x)) {
                return Err("Invalid multiplier");
            }
            t["monsters"][i]["boss"] = b.clone();
            c["data"]["boss"][i] = b.clone();
        }
        if let Some(sprite) = m.get("sprite") {
            rows(sprite, 3)?;
            t["monsters"][i]["sprite"] = sprite.clone();
            t["consts"]["battle_view"]["BEASTS"][i] = sprite.clone();
        }
        for (key, table, paths) in [
            (
                "name",
                "MONSTER",
                &[
                    "/names/monster",
                    "/endgame/monsters",
                    "/pages/monster",
                    "/bar/monsters",
                ][..],
            ),
            ("zone", "ZONE", &["/pages/zone", "/bar/zones"][..]),
        ] {
            if let Some(v) = m.get(key) {
                let name = text(v)?;
                if key == "name" {
                    let old = text(&t["monsters"][i][key])?;
                    for n in i * 10..i * 10 + 10 {
                        let boss = json!(text(&c["data"]["bosses"][n])?.replace(old, name));
                        c["data"]["bosses"][n] = boss.clone();
                        c["names"]["boss"][n] = boss;
                    }
                }
                for path in paths {
                    c.pointer_mut(path).unwrap()[i] = v.clone()
                }
                t["consts"]["engine"][table][i] = v.clone();
                t["monsters"][i][key] = v.clone();
            }
        }
    }
    for (s, v) in p["skills"].as_object().into_iter().flatten() {
        let i = index(s, &t["skills"]["names"])?;
        let name = text(if v.is_string() { v } else { &v["name"] })?;
        let original = text(&t["consts"]["kits"]["KITS"][i]["actives"][0]["name"])?;
        let effect = t["consts"]["vfx"]["SKILLS"][original].clone();
        t["consts"]["vfx"]["SKILLS"][name] = effect;
        t["skills"]["names"][i] = json!(name);
        if !v.is_string() {
            if !v["damage"]
                .as_f64()
                .is_some_and(|x| (0.1..=10.).contains(&x))
            {
                return Err("Invalid skill damage");
            }
            t["skills"]["damage"][i] = v["damage"].clone();
        }
        for kit in [
            &mut t["consts"]["kits"]["KITS"][i],
            &mut c["pages"]["kits"]["kits"][i],
        ] {
            let active = &mut kit["actives"][0];
            active["name"] = json!(name);
            if !v.is_string() {
                active["mult"] = v["damage"].clone()
            }
        }
    }
    Ok((t, c))
}
pub fn load() -> std::result::Result<Option<String>, String> {
    let Some(path) = std::env::var_os("AFK_MOD").filter(|p| !p.is_empty()) else {
        return Ok(None);
    };
    let bytes = std::fs::read(path).map_err(|e| format!("AFK_MOD: {e}"))?;
    let patch = serde_json::from_slice(&bytes).map_err(|e| format!("AFK_MOD: {e}"))?;
    let (term, core) = apply(&patch)?;
    host::install_pack(core)?;
    term::PACK.set(term).map_err(|_| "AFK_MOD already loaded")?;
    Ok(Some(
        format!("{:x}", Sha256::digest(&bytes))[..12].to_owned(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pack_tables_and_unlock() {
        let patch = json!({
            "heroes":[{"name":"Vega","kit":3,"unlock":50,"items":["Aurora","Mooncloth","Star"]}],
            "skills":{"3":{"name":"Northern light","damage":1.3}},
            "monsters":{"2":{"name":"Ash wisp","boss":1.12}},
            "items":{"0":["Granite","Stone","Flint"]}
        });
        let (t, c) = apply(&patch).unwrap();
        assert_eq!(c["data"]["items"][0][0], "Granite");
        assert_eq!(c["data"]["items"][0][10], "Aurora");
        assert_eq!(c["data"]["bosses"][29], "Chúa Tể Ash wisp");
        assert_eq!(c["pages"]["kits"]["kits"][3]["actives"][0]["mult"], 1.3);
        assert_eq!(t["consts"]["engine"]["HERO"][10], "Vega");
        host::install_pack(c).unwrap();
        term::PACK.set(t).unwrap();
        let mut host = host::Host::seeded(7);
        let clock = host::SystemClock;
        let mut g = host.new_game(&clock).unwrap();
        assert!(!g["owned"].as_array().unwrap().contains(&json!(10)));
        g.insert("best".into(), json!(50));
        host.advance(&clock, &mut g, 0.).unwrap();
        assert!(g["owned"].as_array().unwrap().contains(&json!(10)));
        g.insert("team".into(), json!([0, 1, 10]));
        host.advance(&clock, &mut g, 20.).unwrap();
        assert!(term::gallery::render(100, 0.3).contains("Vega"));
    }

    #[test]
    fn invalid_pack() {
        for patch in [
            json!({"items":{"999":["a","b","c"]}}),
            json!({"monsters":{"0":{"boss":0}}}),
            json!({"skills":{"1":"\u{1b}[2J"}}),
            json!({"heroes":[{"kit":99}]}),
        ] {
            assert!(apply(&patch).is_err())
        }
    }
}
