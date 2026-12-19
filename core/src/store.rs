//! The save file and the cloud payload: engine.save, load, reset_save and the
//! pure half of cloud.py (encode, pack, prepare_write, unpack, revisions).
//!
//! Every file is written the way Python writes it (pyjson), so a save moves
//! between the Python and Rust games unchanged. Errors are strings for the
//! player; `None` means "let the reference do it".
use crate::actions::{schema_request, Request};
use crate::pyjson::{dumps, loads_object};
use base64::Engine;
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const VERSION: i64 = 8;

/// The fields of a save Python keeps for itself (the shared game's flags).
fn stored(g: &Map<String, Value>) -> Map<String, Value> {
    let mut out = g.clone();
    out.shift_remove("_when");
    out.shift_remove("_away");
    out
}

/// tmp.write_text then tmp.replace(path): the save never exists half written.
pub fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text.as_bytes())?;
    fs::rename(&tmp, path)
}

/// cloud.atomic: a unique temp file, fsync, then replace.
pub fn write_synced(path: &Path, text: &str) -> std::io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let name = format!(".{}.{}.tmp", path.file_name().and_then(|n| n.to_str()).unwrap_or("save"), std::process::id());
    let tmp = dir.join(name);
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)
}

/// engine.save: the JSON json.dumps(g, ensure_ascii=False) gives, written atomically.
pub fn save(home: &Path, g: &Map<String, Value>) -> Result<(), String> {
    let text = dumps(&Value::Object(stored(g)), false).ok_or("save has a value JSON cannot hold")?;
    fs::create_dir_all(home).map_err(|e| e.to_string())?;
    write_atomic(&home.join("party.json"), &text).map_err(|e| e.to_string())
}

/// shutil.copy2: the bytes and the modification time.
fn copy2(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::copy(from, to)?;
    if let Ok(meta) = fs::metadata(from) {
        if let Ok(t) = meta.modified() {
            if let Ok(f) = fs::File::options().write(true).open(to) {
                let _ = f.set_modified(t);
            }
        }
    }
    Ok(())
}

pub enum Loaded {
    /// no save yet: the host makes engine.new()
    Missing,
    /// the migrated save, and the backup written for an old version
    Game(Map<String, Value>, Option<PathBuf>),
}

/// engine.load without the new-game branch. `dry` skips the backup copy (verify).
pub fn load(home: &Path, migrate: impl FnOnce(Map<String, Value>) -> Option<Map<String, Value>>, dry: bool) -> Option<Loaded> {
    let path = home.join("party.json");
    if !path.exists() {
        return Some(Loaded::Missing);
    }
    let mut text = String::new();
    fs::File::open(&path).ok()?.read_to_string(&mut text).ok()?;
    let g = loads_object(&text)?;
    let version = g.get("version")?;
    let mut backup = None;
    if let Some(v) = version.as_i64().filter(|v| (1..=7).contains(v)) {
        if version.is_i64() {
            let to = home.join(format!("party-v{v}.json"));
            if !to.exists() {
                if !dry {
                    copy2(&path, &to).ok()?;
                }
                backup = Some(to);
            }
        }
    }
    Some(Loaded::Game(migrate(g)?, backup))
}

/// cloud.encode
pub fn encode(game: &Value) -> Option<String> {
    dumps(game, true)
}

/// cloud.pack: base64(zlib(encode(game + _afk_sync))).
pub fn pack(game: &Map<String, Value>, history: &Value, op: &Value) -> Option<String> {
    let mut value = game.clone();
    value.insert("_afk_sync".into(), json!({"op": op, "history": history}));
    let raw = encode(&Value::Object(value))?;
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::new(6));
    z.write_all(raw.as_bytes()).ok()?;
    Some(base64::engine::general_purpose::STANDARD.encode(z.finish().ok()?))
}

/// cloud.prepare_write: the history of reverse patches the terminal and mobile share.
pub fn prepare_write(
    game: &Map<String, Value>,
    head: Option<&Map<String, Value>>,
    rev: &Value,
    history: &[Value],
    previous: &Value,
    op: String,
) -> Option<(String, Vec<Value>, String)> {
    let mut history = history.to_vec();
    if let Some(head) = head.filter(|h| !h.is_empty()) {
        let patch: Map<String, Value> =
            head.iter().filter(|(k, v)| game.get(*k) != Some(v)).map(|(k, v)| (k.clone(), v.clone())).collect();
        // list(game.keys() - head.keys()): a set, so Python's order is arbitrary; keep game order
        let added: Vec<Value> = game.keys().filter(|k| !head.contains_key(*k)).map(|k| Value::String(k.clone())).collect();
        history.insert(0, json!([rev, patch, added, previous]));
    }
    history.truncate(12);
    let op_value = Value::String(op.clone());
    let mut payload = pack(game, &Value::Array(history.clone()), &op_value)?;
    while !history.is_empty()
        && (payload.len() > 3_500_000 || encode(&Value::Array(history.clone()))?.len() > 20_000_000)
    {
        history.pop();
        payload = pack(game, &Value::Array(history.clone()), &op_value)?;
    }
    Some((payload, history, op))
}

/// cloud.unpack: the game, its history and the op of the write that made it.
pub fn unpack(payload: &str) -> Result<(Map<String, Value>, Value, Value), String> {
    let raw = base64::engine::general_purpose::STANDARD
        .decode(payload.as_bytes())
        .map_err(|_| "Save cloud lỗi".to_string())?;
    let mut text = Vec::new();
    let mut z = flate2::read::ZlibDecoder::new(&raw[..]).take(32 << 20);
    z.read_to_end(&mut text).map_err(|_| "Save cloud lỗi".to_string())?;
    if text.len() >= 32 << 20 {
        return Err("Save cloud quá lớn hoặc bị cắt".into());
    }
    let text = String::from_utf8(text).map_err(|_| "Save cloud lỗi".to_string())?;
    let mut game = loads_object(&text).ok_or("Save cloud lỗi")?;
    let meta = game.shift_remove("_afk_sync").unwrap_or_else(|| json!({}));
    let hardcore = crate::party::truthy(Some(game.get("hardcore").ok_or("Save cloud lỗi")?));
    if hardcore || game.get("version") != Some(&json!(VERSION)) {
        return Err("Save khác phiên bản hoặc chế độ".into());
    }
    let history = meta.get("history").cloned().unwrap_or_else(|| json!([]));
    let op = meta.get("op").cloned().unwrap_or(Value::Null);
    Ok((game, history, op))
}

/// cloud.revisions: every older revision rebuilt from the reverse patches.
pub fn revisions(game: &Map<String, Value>, history: &[Value]) -> Option<Vec<(Value, Map<String, Value>)>> {
    let mut out = vec![];
    let mut game = game.clone();
    for row in history {
        let row = row.as_array()?;
        let (rev, patch, added) = (row.first()?, row.get(1)?.as_object()?, row.get(2)?.as_array()?);
        for (k, v) in patch {
            game.insert(k.clone(), v.clone());
        }
        for k in added {
            game.shift_remove(k.as_str()?);
        }
        out.push((rev.clone(), game.clone()));
    }
    Some(out)
}

/// A request through afk_store.
#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum StoreRequest {
    Dumps { value: Value, #[serde(default)] compact: bool },
    Save { home: PathBuf, state: Map<String, Value> },
    /// load, migrating through an afk_action request built from these fields
    Load { home: PathBuf, migrate: Value, #[serde(default)] dry: bool },
    /// reset_save: back up (or purge), then the fresh save from new_game
    Reset { home: PathBuf, state: Map<String, Value>, purge: bool, stamp: String, new_game: Value },
    Pack { game: Map<String, Value>, history: Value, op: Value },
    PrepareWrite { game: Map<String, Value>, head: Option<Map<String, Value>>, rev: Value, history: Vec<Value>, previous: Value, op: String },
    Unpack { payload: String },
    Revisions { game: Map<String, Value>, history: Vec<Value> },
}

fn migrated(request: Value, g: Map<String, Value>) -> Option<Map<String, Value>> {
    let request: Request = schema_request(request, g)?;
    Some(request.run()?.into_state())
}

impl StoreRequest {
    pub fn run(self) -> Option<Value> {
        Some(match self {
            StoreRequest::Dumps { value, compact } => json!({"text": dumps(&value, compact)?}),
            StoreRequest::Save { home, state } => match save(&home, &state) {
                Ok(()) => json!({}),
                Err(e) => json!({"error": e}),
            },
            StoreRequest::Load { home, migrate, dry } => match load(&home, |g| migrated(migrate, g), dry)? {
                Loaded::Missing => json!({"missing": true}),
                Loaded::Game(g, backup) => json!({"state": g, "backup": backup}),
            },
            StoreRequest::Reset { home, state, purge, stamp, new_game } => {
                fs::create_dir_all(&home).ok()?;
                let fresh = migrated(new_game, Map::new())?;
                let mut kept = None;
                if purge {
                    for entry in fs::read_dir(&home).ok()? {
                        let p = entry.ok()?.path();
                        if p.extension().is_some_and(|e| e == "json") && p.is_file() {
                            fs::remove_file(&p).ok()?;
                        }
                    }
                } else {
                    let path = home.join(format!("party-before-reset-{stamp}.json"));
                    let text = dumps(&Value::Object(state), false)?;
                    fs::write(&path, text).ok()?;
                    kept = Some(path);
                }
                save(&home, &fresh).ok()?;
                let message = match &kept {
                    Some(p) => format!("Đã xóa và tạo đội mới · bản sao lưu: {}", p.display()),
                    None => "Đã xóa hết dữ liệu và tạo đội mới".into(),
                };
                json!({"state": fresh, "message": message})
            }
            StoreRequest::Pack { game, history, op } => json!({"payload": pack(&game, &history, &op)?}),
            StoreRequest::PrepareWrite { game, head, rev, history, previous, op } => {
                let (payload, history, op) = prepare_write(&game, head.as_ref(), &rev, &history, &previous, op)?;
                json!({"payload": payload, "history": history, "op": op})
            }
            StoreRequest::Unpack { payload } => match unpack(&payload) {
                Ok((game, history, op)) => json!({"game": game, "history": history, "op": op}),
                Err(e) => json!({"error": e}),
            },
            StoreRequest::Revisions { game, history } => {
                let out: Vec<Value> = revisions(&game, &history)?.into_iter().map(|(r, g)| json!([r, g])).collect();
                json!({"revisions": out})
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_round_trip() {
        let g: Map<String, Value> = serde_json::from_str(r#"{"version": 8, "hardcore": false, "gold": 5, "x": 1.5}"#).unwrap();
        let p = pack(&g, &json!([[3, {"gold": 4}, [], "aa"]]), &json!("bb")).unwrap();
        let (back, history, op) = unpack(&p).unwrap();
        assert_eq!(back, g);
        assert_eq!(op, json!("bb"));
        let revs = revisions(&back, history.as_array().unwrap()).unwrap();
        assert_eq!(revs[0].1["gold"], json!(4));
        assert!(unpack("%%").is_err());
    }
}
