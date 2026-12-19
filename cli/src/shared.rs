//! Single writer for local sessions using the afk_sh.shared line protocol.
//! The mutex spans begin and its reply. A dropped client cancels the edit.
use super::{cloud, lock, Fail, Game, Res};
use serde_json::{json, Map, Value};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
use std::process::ExitCode;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::realtime::Live;
use std::sync::atomic::Ordering::Relaxed;
const OFFLINE: &str = "Chưa gửi được lên cloud • đã lưu trên máy, sẽ thử lại";
impl Party {
    fn stage(&mut self, next: &Map<String, Value>, checkpoint: bool) -> Res<()> {
        if let Some(remote) = &mut self.remote {
            remote.stage(&self.state, next, checkpoint)?;
            self.live.wake.store(true, Relaxed);
        }
        Ok(())
    }
    fn flush(&mut self) -> Res<()> {
        let Some(remote) = &mut self.remote else {
            return Ok(());
        };
        let op = remote.pending.as_ref().and_then(|p| p.get("op")).cloned();
        if let Some(next) = remote.flush(&mut self.game)? {
            if Some(&remote.op) != op.as_ref() || next != self.state {
                self.version += 1
            }
            self.state = next;
            self.notice = remote.notice.clone();
            self.live.changed.store(true, Relaxed);
            self.tick()?;
            self.save()?;
        }
        Ok(())
    }
    fn checkpoint(&mut self) -> String {
        if self.save().is_err() {
            return "⚠ Không lưu được trên máy • kiểm tra ổ đĩa".into();
        }
        let Some(remote) = &self.remote else {
            return "✓ Đã lưu Local".into();
        };
        if remote.pending.is_none() {
            if self.notice.starts_with("Xung đột") {
                return self.notice.clone();
            }
            if self.stage(&self.state.clone(), true).is_err() {
                return "⚠ Đã lưu Local • không ghi được hàng đợi cloud".into();
            }
        }
        if self.flush().is_err() {
            self.notice = OFFLINE.into();
            return "⚠ Đã lưu Local • Chờ đồng bộ Cloud".into();
        }
        if self.notice.is_empty() {
            "✓ Đã lưu Local & Cloud".into()
        } else {
            self.notice.clone()
        }
    }
    fn refresh(&mut self, result: Value) -> Res<()> {
        if !result.is_null() {
            let remote = self.remote.as_mut().unwrap();
            let mut next = remote.accept(&self.game, &result)?;
            remote.checkpoint()?;
            let stamp = next["stamp"]
                .as_f64()
                .unwrap_or_default()
                .max(self.state["stamp"].as_f64().unwrap_or_default());
            for state in [&mut self.state, &mut next] {
                self.game
                    .host
                    .sync(self.game.clock.as_ref(), state, stamp)
                    .map_err(Fail::Error)?;
            }
            if self.state.keys().chain(next.keys()).any(|k| {
                !matches!(k.as_str(), "_when" | "elapsed" | "pending")
                    && !cloud::py_eq(
                        self.state.get(k).unwrap_or(&Value::Null),
                        next.get(k).unwrap_or(&Value::Null),
                    )
            }) {
                self.version += 1
            }
            self.state = next;
            self.save()?;
        }
        if !self.notice.starts_with("Xung đột") {
            self.notice.clear()
        }
        Ok(())
    }
}
fn background(party: Arc<Mutex<Party>>, upload: Arc<Mutex<()>>, live: Arc<Live>) {
    let mut last = Instant::now();
    let mut checked = Instant::now();
    loop {
        std::thread::sleep(Duration::from_millis(100));
        let _upload = upload.lock().unwrap();
        let mut p = party.lock().unwrap();
        if p.stopping {
            return;
        }
        let remote = p.remote.as_mut().unwrap();
        let delay = if remote.pending.is_some() || !live.connected.load(Relaxed) {
            3
        } else {
            30
        };
        if !live.wake.swap(false, Relaxed) && checked.elapsed().as_secs() < delay {
            continue;
        }
        checked = Instant::now();
        if let Some(item) = remote.pending.clone() {
            if remote.head.is_none() || item["rev"] != remote.rev {
                if p.flush().is_err() {
                    p.notice = OFFLINE.into()
                }
                continue;
            }
            remote.sending = item["op"].clone();
            let mut snapshot = remote.clone();
            drop(p);
            let sent = snapshot.write(
                item["game"].as_object().unwrap(),
                item["op"].as_str().map(String::from),
            );
            let mut p = party.lock().unwrap();
            let remote = p.remote.as_mut().unwrap();
            match sent {
                Err(_) => p.notice = OFFLINE.into(),
                Ok(false) => {
                    if p.flush().is_err() {
                        p.notice = OFFLINE.into()
                    }
                }
                Ok(true) => {
                    if remote.ack(snapshot, &item).is_err() {
                        p.notice = OFFLINE.into();
                        continue;
                    }
                    p.notice.clear();
                    live.changed.store(true, Relaxed);
                    if p.remote.as_ref().unwrap().pending.is_some() {
                        live.wake.store(true, Relaxed)
                    }
                    last = Instant::now();
                }
            }
        } else {
            let snapshot = remote.clone();
            drop(p);
            let reply = snapshot.read(&snapshot.rev);
            let mut p = party.lock().unwrap();
            let remote = p.remote.as_ref().unwrap();
            if remote.pending.is_some() || remote.rev != snapshot.rev {
                continue;
            }
            if reply.and_then(|v| p.refresh(v)).is_err() {
                p.notice = "Cloud mất kết nối • đang thử lại".into();
                continue;
            }
            if last.elapsed().as_secs() >= 300 {
                let state = p.state.clone();
                if p.stage(&state, true).is_err() {
                    p.notice = OFFLINE.into()
                }
            }
        }
    }
}

struct Party {
    endpoint: std::path::PathBuf,
    remote: Option<cloud::Cloud>,
    notice: String,
    live: Arc<Live>,

    game: Game,
    state: Map<String, Value>,
    before: Option<Map<String, Value>>,
    version: u64,
    saved: Instant,
    clients: usize,
    stopping: bool,
}
impl Party {
    fn save(&mut self) -> Res<()> {
        self.game.save(&self.state)?;
        self.saved = Instant::now();
        Ok(())
    }
    fn tick(&mut self) -> Res<()> {
        self.game.sync(&mut self.state)?;
        if self.saved.elapsed() >= Duration::from_secs(10) {
            self.save()?
        }
        Ok(())
    }
}

trait Socket: Read + Write + Send + 'static {
    fn timeout(&self, d: Option<Duration>) -> io::Result<()>;
}
#[cfg(unix)]
impl Socket for UnixStream {
    fn timeout(&self, d: Option<Duration>) -> io::Result<()> {
        self.set_read_timeout(d)?;
        self.set_write_timeout(Some(Duration::from_secs(10)))
    }
}
impl Socket for TcpStream {
    fn timeout(&self, d: Option<Duration>) -> io::Result<()> {
        self.set_read_timeout(d)?;
        self.set_write_timeout(Some(Duration::from_secs(10)))
    }
}
// Buffer one complete message. Formatting Value directly on a socket
// otherwise issues a write for every small JSON fragment.
fn send_line(out: &mut impl Write, value: &impl serde::Serialize) -> io::Result<()> {
    let mut bytes = serde_json::to_vec(value)?;
    bytes.push(b'\n');
    out.write_all(&bytes)
}

fn receive(s: &mut impl BufRead) -> io::Result<Value> {
    let mut line = String::new();
    s.take(8 << 20).read_line(&mut line)?;
    if !line.ends_with('\n') {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(serde_json::from_str(&line)?)
}
fn exchange<S: Socket>(
    s: &mut BufReader<S>,
    party: &Mutex<Party>,
    upload: &Mutex<()>,
) -> io::Result<bool> {
    loop {
        let req = receive(s)?;
        let Some(op) = req[0].as_str() else {
            return Ok(false);
        };
        let _upload = (op == "save").then(|| upload.lock().unwrap());
        let mut p = party.lock().unwrap();
        p.tick().map_err(|_| io::Error::other("sync"))?;
        match op {
            "close" => return Ok(true),
            "save" => {
                let msg = p.checkpoint();
                writeln!(s.get_mut(), "{}", json!(msg))?;
                continue;
            }
            "begin" | "get" => {}
            _ => return Ok(false),
        }
        let (version, length) = if req[1].as_array().is_some_and(|a| a.len() == 2) {
            (&req[1][0], req[1][1].as_u64())
        } else {
            (&req[1], None)
        };
        let same = version.as_u64() == Some(p.version);
        let conflict = op == "begin" && !same;
        let omit_bag = same && length.is_some() && length == p.state["bag"].as_array().map(|b| b.len() as u64);
        let state: Map<String, Value> = p.state.iter()
            .filter(|(k, _)| !omit_bag || *k != "bag")
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        send_line(s.get_mut(), &Value::Array(vec![
            json!(p.version), Value::Object(state), json!(p.before), json!(p.notice), json!(conflict),
        ]))?;
        p.before = None;
        if op == "begin" && !conflict {
            s.get_ref().timeout(Some(Duration::from_secs(10)))?;
            let change = receive(s)?;
            s.get_ref().timeout(None)?;
            let mut error = "";
            match change {
                Value::Null => {}
                Value::Object(mut candidate) => {
                    candidate.remove("_when");
                    candidate.remove("_away");
                    if !candidate.get("bag").is_some_and(Value::is_array)
                        || candidate.get("hardcore") != p.state.get("hardcore")
                        || !candidate.get("stamp").is_some_and(Value::is_number)
                    {
                        return Ok(false);
                    }
                    if p.stage(&candidate, false).is_err() {
                        error = "⚠ Không ghi được hàng đợi cloud"
                    } else if p.game.save(&candidate).is_err() {
                        if p.remote.is_some() {
                            p.state = candidate;
                            p.version += 1;
                        }
                        error = "⚠ Không lưu được trên máy • kiểm tra ổ đĩa";
                    } else {
                        p.state = candidate;
                        p.version += 1;
                        p.saved = Instant::now();
                    }
                }
                _ => return Ok(false),
            }
            writeln!(s.get_mut(), "{}", json!([p.version, error]))?;
        }
    }
}
fn attach<S: Socket>(
    stream: S,
    party: Arc<Mutex<Party>>,
    token: Option<String>,
    upload: Arc<Mutex<()>>,
) {
    // Reserve the connection before spawning, so a simultaneous close cannot
    // retire the writer while this socket is already connected.
    {
        let mut p = party.lock().unwrap();
        if p.stopping {
            return;
        }
        p.clients += 1;
    }
    std::thread::spawn(move || {
        let mut s = BufReader::new(stream);
        let authorized = token.is_none_or(|key| {
            s.get_ref().timeout(Some(Duration::from_secs(3))).is_ok()
                && receive(&mut s).ok() == Some(Value::String(key))
        });
        let ack = authorized
            && s.get_ref().timeout(None).is_ok()
            && exchange(&mut s, &party, &upload).unwrap_or(false);
        let _upload = upload.lock().unwrap();
        let mut p = party.lock().unwrap();
        p.clients -= 1;
        let mut notice = String::new();
        if authorized && p.clients == 0 {
            p.stopping = true;
            // A client may reopen as soon as it receives the close acknowledgement.
            // Retire the address while this writer still owns the save lock.
            let _ = std::fs::remove_file(&p.endpoint);
            let result = p.checkpoint();
            if !result.starts_with('✓') {
                notice = result
            }
        }
        if ack {
            let _ = writeln!(s.get_mut(), "{}", json!(notice));
        }
    });
}
fn io_error(e: io::Error) -> Fail {
    Fail::Error(e.to_string())
}
pub fn run(mut game: Game, hardcore: bool) -> Res<ExitCode> {
    // SAFETY: process-wide, set before opening files or spawning workers.
    #[cfg(unix)]
    unsafe {
        libc::umask(0o077);
    }
    let _guard = match lock(&game.home) {
        Ok(g) => g,
        Err(Fail::Exit(_)) => return Ok(ExitCode::from(75)),
        Err(e) => return Err(e),
    };
    let mut remote = cloud::active(&game.home)?;
    let upload = Arc::new(Mutex::new(()));
    let tcp = cfg!(windows) || std::env::var("AFK_TRANSPORT").as_deref() == Ok("tcp");
    let path = game
        .home
        .join(if tcp { "party.port" } else { "party.sock" });
    let mut state = match &mut remote {
        Some(r) => r.start(&mut game)?,
        None => game.load()?,
    };
    let live = remote.as_ref().map(Live::start).unwrap_or_default();
    let notice = remote
        .as_ref()
        .map(|r| r.notice.clone())
        .unwrap_or_default();
    let online = remote.is_some();
    state.insert("hardcore".into(), json!(hardcore));
    let mut before = afk_core::mobile::snapshot(&state).map_err(Fail::Error)?;
    before.insert("unopened".into(), state["pending"]["chests"].clone());
    before.insert("levels".into(), state["level"].clone());
    before.insert(
        "bag".into(),
        json!(state["bag"].as_array().map_or(0, Vec::len)),
    );
    let party = Arc::new(Mutex::new(Party {
        endpoint: path.clone(),
        remote,
        notice,
        live: live.clone(),
        game,
        state,
        before: Some(before),
        version: 0,
        saved: Instant::now(),
        clients: 0,
        stopping: false,
    }));
    if let Err(e) = std::fs::remove_file(&path) {
        if e.kind() != io::ErrorKind::NotFound {
            return Err(io_error(e));
        }
    }
    if online {
        let (p, u) = (party.clone(), upload.clone());
        std::thread::spawn(move || background(p, u, live));
    }
    let accept: Box<dyn Fn() -> io::Result<()>> = if tcp {
        let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(io_error)?;
        listener.set_nonblocking(true).map_err(io_error)?;
        let token = cloud::token_hex(32)?;
        cloud::atomic(
            &path,
            &json!([listener.local_addr().map_err(io_error)?.port(), token]),
        )?;
        let party = party.clone();
        Box::new(move || {
            let stream = listener.accept()?.0;
            stream.set_nonblocking(false)?;
            attach(stream, party.clone(), Some(token.clone()), upload.clone());
            Ok(())
        })
    } else {
        #[cfg(windows)]
        unreachable!();
        #[cfg(unix)]
        {
            let listener = UnixListener::bind(&path).map_err(io_error)?;
            listener.set_nonblocking(true).map_err(io_error)?;
            let party = party.clone();
            Box::new(move || {
                let stream = listener.accept()?.0;
                stream.set_nonblocking(false)?;
                attach(stream, party.clone(), None, upload.clone());
                Ok(())
            })
        }
    };
    let started = Instant::now();
    loop {
        match accept() {
            Ok(()) => continue,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(io_error(e)),
        }
        {
            let p = party.lock().unwrap();
            if p.stopping || (p.clients == 0 && started.elapsed() >= Duration::from_secs(30)) {
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    drop(accept);
    if let Err(e) = std::fs::remove_file(path) {
        if e.kind() != io::ErrorKind::NotFound {
            return Err(io_error(e));
        }
    }
    Ok(ExitCode::SUCCESS)
}

// A terminal holds one connection. The daemon alone advances time and writes saves.
pub struct Session {
    stream: BufReader<Box<dyn Socket>>,
    version: i64,
    compact: bool,
    pub state: Map<String, Value>,
    pub notice: String,
    /// the state as of the last begin; the next frame sends what changed since
    pending: Option<Map<String, Value>>,
    /// a catch-up since the last frame: (summary, snapshot before)
    pub away: Option<(String, Map<String, Value>)>,
}
fn connect(home: &std::path::Path) -> io::Result<Box<dyn Socket>> {
    if cfg!(windows) || std::env::var("AFK_TRANSPORT").as_deref() == Ok("tcp") {
        let addr: Value = serde_json::from_slice(&std::fs::read(home.join("party.port"))?)?;
        let port = addr[0]
            .as_u64()
            .and_then(|v| u16::try_from(v).ok())
            .ok_or(io::ErrorKind::InvalidData)?;
        let mut socket = TcpStream::connect(("127.0.0.1", port))?;
        socket.set_nodelay(true)?;
        writeln!(socket, "{}", addr[1])?;
        Ok(Box::new(socket))
    } else {
        #[cfg(windows)]
        unreachable!();
        #[cfg(unix)]
        Ok(Box::new(UnixStream::connect(home.join("party.sock"))?))
    }
}
impl Session {
    pub fn open(home: &std::path::Path, hardcore: bool) -> Res<Self> {
        #[cfg(unix)]
        use std::os::unix::process::CommandExt;
        #[cfg(windows)]
        use std::os::windows::process::CommandExt;
        use std::process::{Child, Command, Stdio};
        let mut child: Option<Child> = None;
        let start = Instant::now();
        let stream = loop {
            if let Ok(socket) = connect(home) {
                break socket;
            }
            if start.elapsed().as_secs() > 30 {
                return Err(super::exit("Không kết nối được AFK daemon"));
            }
            if let Some(proc) = &mut child {
                if let Some(code) = proc.try_wait().map_err(io_error)? {
                    if !matches!(code.code(), Some(0 | 75)) {
                        return Err(super::exit("Daemon chưa sẵn sàng"));
                    }
                    child = None;
                }
            }
            if child.is_none() {
                let mut daemon = Command::new(std::env::current_exe().map_err(io_error)?);
                daemon
                    .arg("__shared")
                    .arg(home)
                    .arg(if hardcore { "1" } else { "0" })
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    // The daemon may outlive its first client. Never keep a reader of that client’s stderr waiting for EOF.
                    .stderr(Stdio::null());
                #[cfg(unix)]
                daemon.process_group(0);
                #[cfg(windows)]
                daemon.creation_flags(0x08000000); // CREATE_NO_WINDOW
                child = Some(daemon.spawn().map_err(io_error)?);
            }
            std::thread::sleep(Duration::from_millis(45));
        };
        if let Some(mut proc) = child {
            std::thread::spawn(move || {
                let _ = proc.wait();
            });
        }
        stream
            .timeout(Some(Duration::from_secs(45)))
            .map_err(io_error)?;
        let mut session = Self {
            stream: BufReader::new(stream),
            version: -1,
            compact: false,
            state: Map::new(),
            notice: String::new(),
            pending: None,
            away: None,
        };
        session.frame("get")?;
        Ok(session)
    }
    fn call(&mut self, v: &Value) -> Res<Value> {
        send_line(self.stream.get_mut(), v).map_err(io_error)?;
        receive(&mut self.stream).map_err(io_error)
    }
    /// shared.Session.frame: commit edits since begin, then fetch the state.
    /// True when another client changed the party (or a conflict was reported).
    pub fn frame(&mut self, op: &str) -> Res<bool> {
        let mut previous = self.version;
        let mut error = String::new();
        let committed = self.pending.is_some();
        if let Some(pending) = self.pending.take() {
            let changed = pending != self.state;
            if changed {
                send_line(self.stream.get_mut(), &self.state).map_err(io_error)?;
            } else {
                send_line(self.stream.get_mut(), &Value::Null).map_err(io_error)?;
            }
            let reply = receive(&mut self.stream).map_err(io_error)?;
            self.version = reply[0].as_i64().unwrap_or(-1);
            error = super::text(&reply[1]);
            previous = self.version;
        }
        let len = self
            .state
            .get("bag")
            .and_then(Value::as_array)
            .map(Vec::len);
        let ver = if (op == "get" || self.compact) && len.is_some() && (!committed || error.is_empty()) {
            json!([self.version, len])
        } else {
            json!(self.version)
        };
        let mut reply = self.call(&json!([op, ver]))?;
        self.version = reply[0]
            .as_i64()
            .ok_or_else(|| super::exit("Daemon đã đóng • mở lại afk"))?;
        let Value::Object(mut next) = reply[1].take() else {
            return Err(super::exit("Thiếu trạng thái"));
        };
        if !next.contains_key("bag") {
            // Older Python daemons require a scalar version on begin.
            self.compact = true;
            if let Some(v) = self.state.remove("bag") {
                next.insert("bag".into(), v);
            }
        }
        self.state = next;
        if let Some(before) = reply[2].as_object() {
            if let Ok(summary) = afk_core::mobile::away(before, &self.state) {
                if !summary.is_empty() {
                    self.away = Some((summary, before.clone()));
                }
            }
        }
        let conflict = reply[4] == true;
        if op == "begin" && !conflict {
            self.pending = Some(self.state.clone());
        }
        self.notice = if !error.is_empty() {
            error.clone()
        } else if conflict {
            "Đội vừa thay đổi • thử lại".into()
        } else {
            super::text(&reply[3])
        };
        Ok(conflict || self.version != previous || error.starts_with("Xung đột"))
    }
    pub fn edit(&mut self, f: impl FnOnce(&mut Map<String, Value>) -> Res<String>) -> Res<String> {
        self.frame("begin")?;
        if self.pending.take().is_none() {
            return Ok(self.notice.clone());
        }
        let mut g = self.state.clone();
        let result = f(&mut g);
        let changed = result.is_ok() && g != self.state;
        let candidate = if changed {
            Value::Object(g)
        } else {
            Value::Null
        };
        let reply = self.call(&candidate)?;
        self.version = reply[0].as_i64().unwrap_or(-1);
        if reply[1] != "" {
            self.version = -1;
            return Ok(super::text(&reply[1]));
        }
        // A get at this revision can omit the bag even when an equip or
        // forge replaced a row without changing its length.
        if let Value::Object(state) = candidate {
            self.state = state;
        }
        result
    }
    pub fn save_now(&mut self) -> Res<String> {
        Ok(super::text(&self.call(&json!(["save", self.version]))?))
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        if self.pending.take().is_some() {
            let _ = self.call(&Value::Null);
        }
        match self.call(&json!(["close", self.version])) {
            Ok(v) if v != "" => eprintln!("{}", super::text(&v)),
            Err(_) => eprintln!("Không xác nhận được lần lưu cuối • kiểm tra afk cloud status"),
            _ => (),
        }
    }
}
