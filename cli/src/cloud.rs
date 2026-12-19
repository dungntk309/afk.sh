//! `afk cloud …` without Python: afk_sh/cloud.py (one private save behind a
//! Supabase RPC with revision-checked writes and a local outbox) and
//! afk_sh/mobile_pair.py (the one-time pairing code for the web game).
//!
//! Same files (~/.config/afk-sh/{supabase.env,pair.key}, .cloud, .cloud-cache,
//! .cloud-pending, party-conflict-*.json), same JSON, same messages.
//! AFK_CLOUD_ENDPOINT sends the requests to another base URL (tests run a
//! local server); the configured URL is still checked and used for identity.
use crate::{text, Fail, Game, Res};
use afk_core::pyjson::{dumps, py_str};
use afk_core::store;
use base64::Engine as _;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const CLOUD_SQL: &str = include_str!("../../afk_sh/cloud.sql");
const PAIR_SQL: &str = include_str!("../../afk_sh/pair.sql");

fn err(msg: impl Into<String>) -> Fail {
    Fail::Error(msg.into())
}
fn io(e: std::io::Error, path: &Path) -> Fail {
    match e.kind() {
        std::io::ErrorKind::NotFound => err(format!("[Errno 2] No such file or directory: '{}'", path.display())),
        _ => err(e.to_string()),
    }
}

/// secrets.token_hex(n)
pub fn token_hex(n: usize) -> Res<String> {
    let mut buf = vec![0u8; n];
    getrandom::getrandom(&mut buf).map_err(|e| err(e.to_string()))?;
    Ok(buf.iter().map(|b| format!("{b:02x}")).collect())
}

pub fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// time.time_ns()
fn time_ns() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos())
}

fn config_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).unwrap_or_default()).join(".config/afk-sh")
}

/// cloud.atomic: compact JSON, fsync, replace.
pub fn atomic(path: &Path, data: &Value) -> Res<()> {
    let text = dumps(data, true).ok_or_else(|| err("JSON"))?;
    store::write_synced(path, &text).map_err(|e| io(e, path))
}

fn is_supabase(url: &str) -> bool {
    url.strip_prefix("https://")
        .and_then(|r| r.strip_suffix(".supabase.co"))
        .is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}
fn is_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Python's == on JSON values: 1 == 1.0, and dicts ignore key order.
pub fn py_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => match (x.as_i64(), y.as_i64()) {
            (Some(i), Some(j)) => i == j,
            _ => x.as_f64() == y.as_f64(),
        },
        (Value::Bool(x), Value::Number(y)) | (Value::Number(y), Value::Bool(x)) => y.as_f64() == Some(f64::from(u8::from(*x))),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| py_eq(p, q)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| py_eq(v, w))),
        _ => a == b,
    }
}
fn get_eq(a: &Map<String, Value>, b: &Map<String, Value>, k: &str) -> bool {
    match (a.get(k), b.get(k)) {
        (None, None) => true,
        (Some(x), Some(y)) => py_eq(x, y),
        (None, Some(Value::Null)) | (Some(Value::Null), None) => true, // .get gives None either way
        _ => false,
    }
}

/// engine.log
fn log(g: &mut Map<String, Value>, msg: &Value) {
    let history = g.entry("history").or_insert_with(|| json!([]));
    if let Some(h) = history.as_array_mut() {
        match h.last_mut() {
            Some(last) if last.get(0) == Some(msg) => {
                if let Some(n) = last.get(1).and_then(Value::as_i64) {
                    last[1] = json!(n + 1);
                }
            }
            _ => {
                h.push(json!([msg, 1]));
                if h.len() > 60 {
                    h.drain(..h.len() - 60);
                }
            }
        }
    }
    let mut log: Vec<Value> = g.get("log").and_then(Value::as_array).cloned().unwrap_or_default();
    if log.last() != Some(msg) {
        log.push(msg.clone());
        if log.len() > 5 {
            log.drain(..log.len() - 5);
        }
        g.insert("log".into(), Value::Array(log));
    }
}

#[derive(Clone)]
pub struct Cloud {
    pub sending: Value,
    pub url: String,
    pub key: String,
    pub secret: String,
    pub identity: String,
    pub rev: Value,
    pub head: Option<Map<String, Value>>,
    pub op: Value,
    history: Vec<Value>,
    pub pending: Option<Map<String, Value>>,
    conflicting: Value,
    pub notice: String,
    cache: PathBuf,
    outbox: PathBuf,
}

impl Cloud {
 pub fn stage(&mut self,before:&Map<String,Value>,next:&Map<String,Value>,checkpoint:bool)->Res<()>{
 let mut item=json!({"identity":self.identity,"rev":self.rev,"base":before,"game":next,"op":token_hex(16)?,"checkpoint":checkpoint});
 if let Some(prior)=self.pending.as_ref().filter(|p|p.get("checkpoint")!=Some(&Value::Bool(true))){
 item["rev"]=prior["rev"].clone();
 item["base"]=prior["base"].clone();
 item["parent"]=prior.get("parent").filter(|v|!v.is_null()).unwrap_or(&self.sending).clone();
 }
 atomic(&self.outbox,&item)?;
 self.pending=item.as_object().cloned();
 Ok(())
 }
 pub fn ack(&mut self,mut sent:Cloud,item:&Map<String,Value>)->Res<()>{
 sent.checkpoint()?;
 sent.sending=Value::Null;
 sent.notice.clear();
 let mut newer=self.pending.clone().unwrap();
 if newer["op"]==item["op"]{
 std::fs::remove_file(&self.outbox).map_err(|e|io(e,&self.outbox))?;
 sent.pending=None;
 }else{
 newer.insert("base".into(),item["game"].clone());
 newer.insert("rev".into(),sent.rev.clone());
 newer.insert("parent".into(),Value::Null);
 atomic(&self.outbox,&Value::Object(newer.clone()))?;
 sent.pending=Some(newer);
 }
 *self=sent;
 Ok(())
 }

    pub fn new(home: &Path) -> Res<Cloud> {
        let dir = config_dir();
        let env_path = dir.join("supabase.env");
        let text = std::fs::read_to_string(&env_path).map_err(|e| io(e, &env_path))?;
        let mut env = Map::new();
        for line in text.lines() {
            let (name, value) = line.split_once('=').unwrap_or((line, ""));
            let value = value.trim().trim_matches(|c| c == '\'' || c == '"');
            env.insert(name.trim().to_string(), json!(value));
        }
        let get = |k: &str| env.get(k).and_then(Value::as_str).map(String::from).ok_or_else(|| err(format!("'{k}'")));
        let url = get("SUPABASE_URL")?.trim_end_matches('/').to_string();
        let key = get("SUPABASE_PUBLISHABLE_KEY")?;
        let key_path = dir.join("pair.key");
        let secret = std::fs::read_to_string(&key_path).map_err(|e| io(e, &key_path))?.trim().to_string();
        if !is_supabase(&url) {
            return Err(err("Kiểm tra SUPABASE_URL"));
        }
        if !is_hex64(&secret) {
            return Err(err("Kiểm tra pair.key"));
        }
        let identity = sha256_hex(&(url.clone() + &secret));
        Ok(Cloud { sending:Value::Null,
            url, key, secret, identity, rev: json!(0), head: None, op: Value::Null, history: vec![],
            pending: None, conflicting: Value::Null, notice: String::new(),
            cache: home.join(".cloud-cache"), outbox: home.join(".cloud-pending"),
        })
    }

    pub fn request(&self, name: &str, data: &Value) -> Res<Value> {
        let base = std::env::var("AFK_CLOUD_ENDPOINT").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| self.url.clone());
        let body = dumps(data, true).ok_or_else(|| err("JSON"))?;
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(6)))
            .max_redirects(0)
            .http_status_as_error(false)
            .build()
            .into();
        let reply = agent
            .post(&format!("{base}/rest/v1/rpc/{name}"))
            .header("apikey", &self.key)
            .header("Content-Type", "application/json")
            .send(body.as_bytes());
        let mut res = reply.map_err(|e| err(format!("<urlopen error {e}>")))?;
        let status = res.status().as_u16();
        if status >= 300 {
            return Err(err(format!("Supabase HTTP {status} • kiểm tra SQL và pair.key")));
        }
        let text = res.body_mut().read_to_string().map_err(|_| err("Kết nối Supabase bị ngắt"))?;
        afk_core::pyjson::loads(&text).ok_or_else(|| err("Expecting value: line 1 column 1 (char 0)"))
    }

    pub fn rpc(&self, known: &Value, candidate: Value) -> Res<Value> {
        self.request("afk_sync", &json!({"pairing": self.secret, "known": known, "candidate": candidate}))
    }

    pub fn read(&self, known: &Value) -> Res<Value> {
        let result = self.rpc(known, Value::Null)?;
        Ok(if py_eq(&result["revision"], known) { Value::Null } else { result })
    }

    pub fn accept(&mut self, game: &Game, result: &Value) -> Res<Map<String, Value>> {
        let payload = result.get("payload").filter(|p| afk_core::party::truthy(Some(p)));
        let Some(payload) = payload.and_then(Value::as_str) else {
            return Err(err("Cloud trống • chạy afk cloud init trên máy có save"));
        };
        let (mut g, history, op) = store::unpack(payload).map_err(err)?;
        // engine.team_cp and engine.encounter give worn items their rune lists
        afk_core::party::keep_rune_lists(true);
        let built = game.views.team_cp(&g).and_then(|_| game.views.encounter_team(&g));
        afk_core::party::settle_rune_lists(&mut g);
        afk_core::party::keep_rune_lists(false);
        built.map_err(err)?;
        self.head = Some(g.clone());
        self.history = history.as_array().cloned().unwrap_or_default();
        self.op = op;
        self.rev = result["revision"].clone();
        Ok(g)
    }

    pub fn load(&mut self, game: &Game) -> Res<Map<String, Value>> {
        let r = self.read(&json!(-1))?;
        self.accept(game, &r)
    }

    fn send_write(&self, g: &Map<String, Value>, op: Option<String>) -> Res<(Value, Vec<Value>, String)> {
        let op = match op {
            Some(op) => op,
            None => token_hex(16)?,
        };
        let (payload, history, op) = store::prepare_write(g, self.head.as_ref(), &self.rev, &self.history, &self.op, op)
            .ok_or_else(|| err("Save cloud lỗi"))?;
        Ok((self.rpc(&self.rev, json!(payload))?, history, op))
    }

    pub fn write(&mut self, g: &Map<String, Value>, op: Option<String>) -> Res<bool> {
        let (result, history, op) = self.send_write(g, op)?;
        let ok = afk_core::party::truthy(result.get("ok"));
        if ok {
            self.rev = result["revision"].clone();
            self.head = Some(g.clone());
            self.history = history;
            self.op = json!(op);
        } else {
            self.conflicting = result;
        }
        Ok(ok)
    }

    pub fn checkpoint(&self) -> Res<()> {
        let head = self.head.clone().unwrap_or_default();
        let payload = store::pack(&head, &Value::Array(self.history.clone()), &self.op).ok_or_else(|| err("JSON"))?;
        atomic(&self.cache, &json!({"identity": self.identity, "revision": self.rev, "payload": payload}))
    }

    pub fn start(&mut self, game: &mut Game) -> Res<Map<String, Value>> {
        if self.cache.exists() {
            let text = std::fs::read_to_string(&self.cache).map_err(|e| io(e, &self.cache.clone()))?;
            let data = afk_core::pyjson::loads(&text).ok_or_else(|| err("JSON"))?;
            if data["identity"].as_str() == Some(self.identity.as_str()) {
                // the cache stores "revision" where accept reads it
                self.accept(game, &data)?;
            }
        }
        if self.outbox.exists() {
            let text = std::fs::read_to_string(&self.outbox).map_err(|e| io(e, &self.outbox.clone()))?;
            let data = afk_core::pyjson::loads_object(&text).ok_or_else(|| err("JSON"))?;
            if data.get("identity").and_then(Value::as_str) != Some(self.identity.as_str()) {
                return Err(err("Có save chờ đồng bộ của đội khác"));
            }
            if !data.get("game").is_some_and(Value::is_object)|| !data.get("op").is_some_and(Value::is_string)|| !data.contains_key("rev"){return Err(err("Save cloud lỗi"))}
 self.pending = Some(data);
        }
        let attempt = if self.pending.is_some() {
            self.flush(game)
        } else {
            self.load(game).and_then(|g| self.checkpoint().map(|()| Some(g)))
        };
        match attempt {
            Ok(Some(g)) => Ok(g),
            Ok(None) => Err(err("flush")),
            Err(Fail::Error(e)) if e.starts_with("<urlopen") || e.starts_with("Supabase HTTP") || e.starts_with("Kết nối") || e.starts_with("Đang có thay đổi") => {
                self.notice = "Offline • lưu trên máy, đang thử lại".into();
                if let Some(p) = &self.pending {
                    return p.get("game").and_then(Value::as_object).cloned().ok_or_else(|| err("'game'"));
                }
                if let Some(h) = &self.head {
                    return Ok(h.clone());
                }
                if game.save_path().exists() {
                    return game.load();
                }
                Err(err(e))
            }
            Err(e) => Err(e),
        }
    }

    pub fn flush(&mut self, game: &mut Game) -> Res<Option<Map<String, Value>>> {
        let Some(item) = self.pending.clone() else { return Ok(None) };
        if !py_eq(&self.rev, &item["rev"]) || self.head.is_none() {
            self.load(game)?;
        }
        let mut candidate = item.get("game").and_then(Value::as_object).cloned().ok_or_else(|| err("'game'"))?;
        self.notice.clear();
        let mut done = false;
        for _ in 0..3 {
            let committed = std::iter::once(&self.op).chain(self.history.iter().filter_map(|r| r.get(3))).any(|o| o == &item["op"]);
            if committed {
                done = true;
                break; // the server committed before a lost response
            }
            let parent = item.get("parent").cloned().unwrap_or(Value::Null);
            let parent_committed = afk_core::party::truthy(Some(&self.op))
                && self.op == parent
                && self.rev.as_i64().zip(item["rev"].as_i64()).is_some_and(|(a, b)| a == b + 1);
            if !py_eq(&self.rev, &item["rev"]) && !parent_committed {
                if afk_core::party::truthy(item.get("checkpoint")) {
                    done = true;
                    break; // A newer snapshot already includes the same elapsed time.
                }
                let base = item.get("base").and_then(Value::as_object).cloned().ok_or_else(|| err("'base'"))?;
                let local = item.get("game").and_then(Value::as_object).cloned().ok_or_else(|| err("'game'"))?;
                let head = self.head.clone().unwrap_or_default();
                match reconcile(game, &base, &local, &head)? {
                    Some(c) => candidate = c,
                    None => {
                        let path = game.home.join(format!("party-conflict-{}.json", time_ns()));
                        atomic(&path, &Value::Object(local))?;
                        self.notice = format!("Xung đột • giữ bản máy tại {}", path.file_name().and_then(|n| n.to_str()).unwrap_or(""));
                        done = true;
                        break;
                    }
                }
            }
            if self.write(&candidate, item["op"].as_str().map(String::from))? {
                done = true;
                break;
            }
            let conflicting = self.conflicting.clone();
            self.accept(game, &conflicting)?;
        }
        if !done {
            return Err(err("Đang có thay đổi từ máy khác"));
        }
        self.checkpoint()?;
        std::fs::remove_file(&self.outbox).map_err(|e|io(e,&self.outbox))?;
        self.pending = None;
        Ok(self.head.clone())
    }
}

/// cloud.replay_upgrade
fn replay_upgrade(game: &mut Game, base: &Map<String, Value>, local: &Map<String, Value>, latest: &Map<String, Value>) -> Res<Option<Map<String, Value>>> {
    let levels = |g: &Map<String, Value>| -> Vec<i64> { g.get("level").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default() };
    let (lb, ll, lt) = (levels(base), levels(local), levels(latest));
    let heroes: Vec<usize> = lb.iter().enumerate().filter(|(i, n)| ll.get(*i).is_some_and(|l| l > n)).map(|(i, _)| i).collect();
    if heroes.len() != 1 || !get_eq(local, base, "stamp") {
        return Ok(None);
    }
    let h = heroes[0];
    let owned: Vec<i64> = latest.get("owned").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default();
    if lt.get(h) != lb.get(h) || !owned.contains(&(h as i64)) {
        return Ok(None);
    }
    let mut expected = base.clone();
    let mut result = latest.clone();
    let stamp = |g: &Map<String, Value>| g.get("stamp").and_then(Value::as_f64).unwrap_or(0.);
    let now = stamp(local).max(stamp(latest));
    game.host.sync(game.clock.as_ref(), &mut result, now).map_err(err)?;
    if levels(&result).get(h) != lb.get(h) {
        return Ok(None);
    }
    let count = ll[h] - lb[h];
    if count > 10000 {
        return Ok(None);
    }
    for _ in 0..count {
        game.act(&mut expected, "upgrade", &[json!(h), json!(false)])?;
        game.act(&mut result, "upgrade", &[json!(h), json!(false)])?;
    }
    if levels(&result).get(h) != ll.get(h) {
        return Ok(None);
    }
    for k in expected.keys().chain(local.keys()) {
        if !matches!(k.as_str(), "_when" | "history" | "log") && !get_eq(&expected, local, k) {
            return Ok(None);
        }
    }
    if local.get("log") != base.get("log") {
        if let Some(last) = local.get("log").and_then(Value::as_array).and_then(|l| l.last()) {
            log(&mut result, &last.clone());
        }
    }
    result.shift_remove("_when");
    Ok(Some(result))
}

/// cloud.reconcile: replay only independent edits.
pub fn reconcile(game: &mut Game, base: &Map<String, Value>, local: &Map<String, Value>, latest: &Map<String, Value>) -> Res<Option<Map<String, Value>>> {
    if !get_eq(base, latest, "seed") || !get_eq(base, local, "seed") {
        return Ok(None);
    }
    if let Some(r) = replay_upgrade(game, base, local, latest)? {
        return Ok(Some(r));
    }
    let (mut base, mut local, mut latest) = (base.clone(), local.clone(), latest.clone());
    let stamp = |g: &Map<String, Value>| g.get("stamp").and_then(Value::as_f64).unwrap_or(0.);
    let now = stamp(&local).max(stamp(&latest));
    for state in [&mut base, &mut local, &mut latest] {
        game.host.sync(game.clock.as_ref(), state, now).map_err(err)?;
        state.shift_remove("_when");
        if let Some(s) = state.get_mut("pending").and_then(|p| p.get_mut("seconds")) {
            // round(x, 5): an int stays an int
            if let Some(x) = s.as_f64().filter(|_| s.is_f64()) {
                *s = json!(format!("{x:.5}").parse::<f64>().unwrap_or(x));
            }
        }
    }
    const COSMETIC: [&str; 9] = ["compact", "effects", "hide_battle", "priority", "filter", "auto", "gate", "dungeon_tab", "mark_pick"];
    let messages = ["log", "history"];
    let volatile = ["elapsed"];
    let changed = |g: &Map<String, Value>| -> Vec<String> {
        let mut keys: Vec<String> = base.keys().chain(g.keys()).cloned().collect();
        keys.sort();
        keys.dedup();
        keys.into_iter().filter(|k| !get_eq(&base, g, k)).collect()
    };
    let (left, right) = (changed(&local), changed(&latest));
    let real = |set: &[String]| set.iter().any(|k| !COSMETIC.contains(&k.as_str()) && !messages.contains(&k.as_str()) && !volatile.contains(&k.as_str()));
    if real(&left) && real(&right) {
        return Ok(None);
    }
    for k in left.iter().filter(|k| right.contains(k)) {
        if !messages.contains(&k.as_str()) && !volatile.contains(&k.as_str()) && !get_eq(&local, &latest, k) {
            return Ok(None);
        }
    }
    let (source, mut target) = if real(&left) { (latest, local) } else { (local, latest) };
    for k in changed(&source) {
        if COSMETIC.contains(&k.as_str()) {
            match source.get(&k) {
                Some(v) => {
                    target.insert(k.clone(), v.clone());
                }
                None => return Err(err(format!("'{k}'"))),
            }
        }
    }
    if source.get("log") != base.get("log") {
        if let Some(last) = source.get("log").and_then(Value::as_array).and_then(|l| l.last()) {
            log(&mut target, &last.clone());
        }
    }
    Ok(Some(target))
}

fn marker(home: &Path) -> PathBuf {
    home.join(".cloud")
}

/// cloud.active
pub fn active(home: &Path) -> Res<Option<Cloud>> {
    let m = marker(home);
    if !m.exists() {
        return Ok(None);
    }
    let remote = Cloud::new(home)?;
    if std::fs::read_to_string(&m).map_err(|e| io(e, &m))? != remote.identity {
        return Err(err("Sai project hoặc khóa ghép máy"));
    }
    Ok(Some(remote))
}

/// time.strftime("%F %T", time.localtime(t))
fn local_time(t: f64) -> String {
    {
        let secs = t.floor() as _;
        let mut tm = std::mem::MaybeUninit::<libc::tm>::uninit();
        // SAFETY: localtime_r fills the caller-owned tm.
        unsafe {
            #[cfg(unix)]
            let valid = !libc::localtime_r(&secs, tm.as_mut_ptr()).is_null();
            #[cfg(windows)]
            let valid = libc::localtime_s(tm.as_mut_ptr(), &secs) == 0;
            if valid {
                let tm = tm.assume_init();
                return format!(
                    "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
                    tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec
                );
            }
        }
    }
    format!("{t}")
}

/// mobile_pair.issue
fn issue(remote: &Cloud, site: &str) -> Res<String> {
    if !site.is_empty() {
        let ok = site.strip_prefix("https://").is_some_and(|rest| {
            let host = rest.split('/').next().unwrap_or("");
            !host.is_empty() && !host.contains('@') && !site.contains('#') && !site.contains('?')
        });
        if !ok {
            return Err(err("Cần URL HTTPS của bản web tin cậy, không có query hoặc fragment"));
        }
    }
    let ticket = token_hex(32)?;
    let pad = token_hex(32)?;
    let masked: String = remote
        .secret
        .chars()
        .zip(pad.chars())
        .map(|(a, b)| std::char::from_digit(a.to_digit(16).unwrap_or(0) ^ b.to_digit(16).unwrap_or(0), 16).unwrap_or('0'))
        .collect();
    remote.request("afk_issue", &json!({"pairing": remote.secret, "ticket_hash": sha256_hex(&ticket), "masked": masked}))?;
    let host = remote.url.trim_start_matches("https://");
    let project = host.split('.').next().unwrap_or("");
    let data = dumps(&json!([project, remote.key, ticket, pad]), true).ok_or_else(|| err("JSON"))?;
    let code = base64::engine::general_purpose::STANDARD.encode(data.as_bytes());
    Ok(if site.is_empty() { code } else { format!("{}/#pair={code}", site.trim_end_matches('/')) })
}

/// cli.py's cloud branch and cloud.command.
pub fn command(game: &mut Game, action: &str, revision: Option<i64>, yes: bool, url: &str) -> Res<()> {
    let home = game.home.clone();
    let pending = home.join(".cloud-pending");
    match action {
        "pair" => {
            let remote = active(&home)?.ok_or_else(|| err("Cần bật cloud trước khi ghép điện thoại"))?;
            let link = issue(&remote, url)?;
            println!("Mã riêng tư • dùng một lần trong 3 phút • không chia sẻ hoặc chụp màn hình");
            println!("{link}");
            println!("Dán mã vào Cloud trên điện thoại. Cài thêm qrcode để hiện QR.");
            return Ok(());
        }
        "off" => {
            if pending.exists() {
                return Err(err("Còn dữ liệu chưa đồng bộ • chạy afk cloud sync trước"));
            }
            let _ = std::fs::remove_file(marker(&home));
            println!("Đã chuyển về local • giữ nguyên save trên cloud");
            return Ok(());
        }
        "setup" => {
            let dir = config_dir();
            std::fs::create_dir_all(&dir).map_err(|e| io(e, &dir))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
            }
            let path = dir.join("pair.key");
            if !path.exists() {
                let mut options = std::fs::OpenOptions::new();
                options.write(true).create_new(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                use std::io::Write;
                let key = token_hex(32)?;
                options.open(&path).and_then(|mut f| f.write_all(key.as_bytes())).map_err(|e| io(e, &path))?;
            }
            let key = std::fs::read_to_string(&path).map_err(|e| io(e, &path))?;
            let digest = sha256_hex(key.trim());
            println!("{}", CLOUD_SQL.replace("VERIFIER", &digest));
            println!("{PAIR_SQL}");
            return Ok(());
        }
        _ => {}
    }
    let remote = active(&home)?;
    if action == "status" {
        let mut conflicts: Vec<PathBuf> = std::fs::read_dir(&home)
            .map(|d| d.filter_map(|e| e.ok().map(|e| e.path())).collect())
            .unwrap_or_default();
        conflicts.retain(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("party-conflict-") && n.ends_with(".json")));
        conflicts.sort();
        for c in conflicts {
            println!("Bản xung đột {}", c.display());
        }
        println!("{} • {}", if remote.is_some() { "Cloud" } else { "Local" }, if pending.exists() { "Chờ gửi" } else { "Không có hàng đợi" });
        let r = match &remote {
            Some(r) => r.rpc(&json!(-1), Value::Null)?,
            None => Cloud::new(&home)?.rpc(&json!(-1), Value::Null)?,
        };
        println!("Supabase revision {}", py_str(&r["revision"]));
        return Ok(());
    }
    if matches!(action, "history" | "restore" | "sync") {
        let mut remote = remote.ok_or_else(|| err("Cloud chưa bật"))?;
        if action == "sync" {
            let state = remote.start(game)?;
            if remote.pending.is_some() || remote.notice.starts_with("Offline") {
                return Err(err("Chưa đồng bộ được • đã giữ bản local"));
            }
            game.save(&state)?;
            println!("{}", if remote.notice.is_empty() { format!("Đã đồng bộ revision {}", py_str(&remote.rev)) } else { remote.notice.clone() });
            return Ok(());
        }
        let current = remote.load(game)?;
        let versions = store::revisions(&current, &remote.history).ok_or_else(|| err("history"))?;
        if action == "history" {
            let mut rows = vec![(remote.rev.clone(), current.clone())];
            rows.extend(versions);
            for (n, g) in rows {
                let stamp = g.get("stamp").and_then(Value::as_f64).unwrap_or(0.);
                println!(
                    "{} {} • Ải {} • Vàng {}",
                    py_str(&n),
                    local_time(stamp),
                    py_str(g.get("stage").unwrap_or(&Value::Null)),
                    py_str(g.get("gold").unwrap_or(&Value::Null))
                );
            }
            return Ok(());
        }
        // dict(revisions(...)): a later entry with the same revision wins
        let mut found = None;
        for (n, g) in versions {
            if revision.is_some_and(|r| n.as_i64() == Some(r)) {
                found = Some(g);
            }
        }
        let Some(mut state) = found.filter(|_| !pending.exists() && yes) else {
            return Err(err("Cần hàng đợi trống và afk cloud restore REV --yes"));
        };
        atomic(&home.join(format!("party-before-restore-{}.json", time_ns())), &Value::Object(current))?;
        state.insert("stamp".into(), json!(game.now()));
        if !remote.write(&state, None)? {
            return Err(err("Cloud vừa thay đổi • kiểm tra lại lịch sử"));
        }
        remote.checkpoint()?;
        game.save(&state)?;
        println!("Đã khôi phục {} • revision mới {}", revision.unwrap_or_default(), py_str(&remote.rev));
        return Ok(());
    }
    if remote.is_some() || pending.exists() {
        return Err(err("Cloud đã bật hoặc còn bản chờ gửi"));
    }
    let mut remote = Cloud::new(&home)?;
    let save = game.save_path();
    if save.exists() {
        let backup = home.join(format!("party-before-cloud-{}.json", time_ns()));
        std::fs::copy(&save, &backup).map_err(|e| io(e, &save))?;
        println!("Backup {}", backup.display());
    }
    if action == "init" {
        if !save.exists() {
            return Err(err("Chưa có save local"));
        }
        let g = game.load()?;
        if !remote.write(&g, None)? {
            return Err(err("Cloud đã có save • dùng afk cloud join để tải về"));
        }
    } else {
        let g = remote.load(game)?;
        game.save(&g)?;
    }
    remote.checkpoint()?;
    let m = marker(&home);
    std::fs::write(&m, &remote.identity).map_err(|e| io(e, &m))?;
    println!("Đã bật cloud • revision {}", text(&remote.rev));
    Ok(())
}
