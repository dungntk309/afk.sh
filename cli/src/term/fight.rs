//! A fight as the screens read it: arena.fight's result (frames, team, totals)
//! parsed from afk-core's encounter, and battle_view.state.
use super::{int, num};
use afk_core::view::Views;
use serde_json::{Map, Value};

/// arena.Unit, by field name
#[derive(Clone, Debug)]
pub struct Unit {
    pub raw: Value,
    pub hero: i64,
    pub atk: i64,
    pub hp: i64,
    pub speed: f64,
    pub crit: i64,
    pub element: i64,
}

impl Unit {
    pub fn from(v: &Value) -> Unit {
        Unit { raw: v.clone(), hero: int(&v[0]), atk: int(&v[1]), hp: int(&v[2]), speed: num(&v[3]), crit: int(&v[4]), element: int(&v[20]) }
    }
    /// engine.is_blank
    pub fn blank(&self) -> bool {
        self.hp == 0 && self.atk == 0
    }
    /// dict(u.spec).get(key)
    pub fn spec(&self, key: &str) -> Option<f64> {
        self.raw[23].as_array()?.iter().rev().find(|p| p[0].as_str() == Some(key)).map(|p| num(&p[1]))
    }
}

/// arena.Frame
#[derive(Clone, Debug)]
pub struct Frame {
    pub at: f64,
    pub hp: Vec<i64>,
    pub mobs: Vec<i64>,
    pub mana: Vec<i64>,
    pub actor: i64,
    pub hits: Vec<(i64, i64, String)>,
    pub skill: String,
    pub phase: i64,
    pub effects: Vec<i64>,
}

fn ints(v: &Value) -> Vec<i64> {
    v.as_array().map(|a| a.iter().map(int).collect()).unwrap_or_default()
}

impl Frame {
    pub fn from(v: &Value) -> Frame {
        Frame {
            at: num(&v[0]),
            hp: ints(&v[1]),
            mobs: ints(&v[2]),
            mana: ints(&v[3]),
            actor: int(&v[4]),
            hits: v[5].as_array().map(|a| a.iter().map(|h| (int(&h[0]), int(&h[1]), h[2].as_str().unwrap_or("").to_string())).collect()).unwrap_or_default(),
            skill: v[6].as_str().unwrap_or("").to_string(),
            phase: int(&v[7]),
            effects: ints(&v[8]),
        }
    }
    /// (f.hp + f.mobs)[i]
    pub fn alive(&self, i: i64) -> i64 {
        let i = i as usize;
        if i < self.hp.len() { self.hp[i] } else { self.mobs.get(i - self.hp.len()).copied().unwrap_or(0) }
    }
}

/// The result of arena.fight
pub struct Fight {
    pub raw: Value,
    pub frames: Vec<Frame>,
    pub team: Vec<Unit>,
    pub duration: f64,
    pub hp: i64,
    pub enemy: i64,
    pub elite: i64,
    pub win: bool,
    pub reason: String,
}

impl Fight {
    pub fn from(v: Value) -> Fight {
        Fight {
            frames: v["frames"].as_array().map(|a| a.iter().map(Frame::from).collect()).unwrap_or_default(),
            team: v["team"].as_array().map(|a| a.iter().map(Unit::from).collect()).unwrap_or_default(),
            duration: num(&v["duration"]),
            hp: int(&v["hp"]),
            enemy: int(&v["enemy"]),
            elite: v["elite"].as_i64().unwrap_or(-1),
            win: v["win"].as_bool().unwrap_or(false),
            reason: v["reason"].as_str().unwrap_or("").to_string(),
            raw: v,
        }
    }

    /// engine.encounter(g, s, boss)
    pub fn of(views: &Views, g: &Map<String, Value>, s: Option<i64>, boss: Option<bool>) -> Result<Fight, String> {
        Ok(Fight::from(views.encounter(g, s, boss).map_err(str::to_string)?))
    }

    /// battle_view.state: the frame at g["elapsed"] and how many have played
    pub fn recent(&self, t: f64) -> usize {
        self.frames.iter().filter(|f| f.at <= t + 1e-8).count()
    }
}
