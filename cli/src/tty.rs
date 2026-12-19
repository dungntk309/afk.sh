//! Terminal ownership, input decoding and Kitty transport.
use super::{exit, Fail, Res};
use afk_cli::term::{dots, game::hero};
use serde_json::Value;
use std::{
    io::{self, BufRead, BufReader, IsTerminal, Write},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};
static STOP: AtomicBool = AtomicBool::new(false);
#[cfg(unix)]
extern "C" fn stop(_: libc::c_int) {
    STOP.store(true, Ordering::Relaxed)
}
pub fn error(e: io::Error) -> Fail {
    Fail::Error(e.to_string())
}
pub fn write(data: &str) -> Res<()> {
    let mut out = io::stdout().lock();
    out.write_all(data.as_bytes())
        .and_then(|_| out.flush())
        .map_err(error)
}
#[cfg(windows)]
#[path = "windows_console.rs"]
mod platform;
#[cfg(unix)]
#[path = "unix_console.rs"]
mod platform;
pub use platform::{size, Terminal};
use platform::byte;
/// ui.mouse: an SGR mouse report → up, down, click:x:y or ""
pub fn mouse(seq: &str) -> String {
    let Some(body) = seq.get(..seq.len().saturating_sub(1)) else { return String::new() };
    let parts: Vec<Option<i64>> = body.split(';').map(|v| v.parse().ok()).collect();
    let [Some(b), Some(x), Some(y)] = parts[..] else { return String::new() };
    if b & !28 == 64 {
        return "up".into();
    }
    if b & !28 == 65 {
        return "down".into();
    }
    if b == 0 && seq.ends_with('M') {
        return format!("click:{x}:{y}");
    }
    String::new()
}
/// ui.key: one key name, "" when none came in time
pub fn key(ms: i32) -> String {
    if STOP.load(Ordering::Relaxed) {
        return "q".into();
    }
    let Some(c) = byte(ms) else {
        return String::new();
    };
    if c == 27 {
        let Some(open) = byte(30) else { return "esc".into() };
        if open == b'[' || open == b'O' {
            if let Some(c) = byte(30) {
                if c == b'1' || c == b'[' {
                    let expected: &[u8] = if c == b'1' { b"5~" } else { b"E" };
                    for &e in expected {
                        if byte(50) != Some(e) {
                            return String::new();
                        }
                    }
                    return "f5".into();
                }
                if c == b'<' {
                    let mut seq = String::new();
                    while !seq.ends_with(['M', 'm']) {
                        match byte(30) {
                            Some(b) => seq.push(b as char),
                            None => break,
                        }
                    }
                    return mouse(&seq);
                }
                return match c {
                    b'A' => "up",
                    b'B' => "down",
                    b'C' => "right",
                    b'D' => "left",
                    b'Z' => "backtab",
                    _ => "",
                }
                .into();
            }
        }
        return "esc".into();
    }
    if c.is_ascii() {
        (c as char).to_ascii_lowercase().to_string()
    } else {
        // the rest of a UTF-8 character is dropped, like bytes.decode("ascii", "ignore")
        String::new()
    }
}
fn tmux(args: &[&str]) -> Option<String> {
    let r = Command::new("tmux").args(args).output().ok()?;
    r.status
        .success()
        .then(|| String::from_utf8_lossy(&r.stdout).trim().into())
}
fn mux(on: bool, s: String) -> String {
    if on {
        format!("\x1bPtmux;{}\x1b\\", s.replace('\x1b', "\x1b\x1b"))
    } else {
        s
    }
}
pub struct Canvas {
    proc: Child,
    rx: mpsc::Receiver<String>,
    pending: Option<Instant>,
    discard: bool,
    resume: bool,
    scene: Value,
    ready: Option<String>,
    id: u32,
    visible: bool,
    pane: Option<(String, String)>,
    position: String,
    check: Instant,
}
impl Canvas {
    pub fn new() -> Option<Self> {
        let in_mux = std::env::var_os("TMUX").is_some();
        let term = if in_mux {
            tmux(&["display-message", "-p", "#{client_termname}"])?
        } else {
            std::env::var("TERM").unwrap_or_default()
        };
        if !(matches!(term.as_str(), "xterm-kitty" | "xterm-ghostty")
            || !in_mux && std::env::var("TERM_PROGRAM").as_deref() == Ok("ghostty"))
        {
            return None;
        }
        let path = std::env::current_exe().ok()?;
        let bin = path.with_file_name(format!("afk-render{}", std::env::consts::EXE_SUFFIX));
        let source = path
            .ancestors()
            .map(|p| p.join(format!("renderer/target/release/afk-render{}", std::env::consts::EXE_SUFFIX)))
            .find(|p| p.is_file());
        let mut proc = Command::new(if bin.is_file() {
            bin
        } else {
            source.unwrap_or_else(|| "afk-render".into())
        })
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
        let (tx, rx) = mpsc::sync_channel(1);
        let stdout = proc.stdout.take()?;
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if !line.starts_with("iVBOR") || tx.send(line).is_err() {
                    break;
                }
            }
        });
        let mut canvas = Self {
            proc,
            rx,
            pending: None,
            discard: false,
            resume: false,
            scene: Value::Null,
            ready: None,
            id: 1000000 + 2 * std::process::id(),
            visible: false,
            pane: None,
            position: String::new(),
            check: Instant::now(),
        };
        if in_mux {
            let pane = std::env::var("TMUX_PANE").ok()?;
            let prev = tmux(&["show-options", "-pv", "-t", &pane, "allow-passthrough"])?;
            tmux(&["set-option", "-p", "-t", &pane, "allow-passthrough", "on"])?;
            canvas.pane = Some((pane, prev));
        }
        Some(canvas)
    }
    /// Whether a picture is on screen now
    pub fn visible(&self) -> bool {
        self.visible
    }
    // While revealing the battle, wake on the first image instead of
    // waiting for another full animation interval. Keep input responsive.
    pub fn wait_key(&mut self, ms: i32) -> String {
        if self.visible || self.pending.is_none() {
            return key(ms);
        }
        let start = Instant::now();
        loop {
            let remaining = ms - start.elapsed().as_millis() as i32;
            if remaining <= 0 {
                return String::new();
            }
            let k = key(remaining.min(2));
            if !k.is_empty() {
                return k;
            }
            match self.rx.try_recv() {
                Ok(image) => self.ready = Some(image),
                Err(mpsc::TryRecvError::Empty) => continue,
                Err(mpsc::TryRecvError::Disconnected) => {}
            }
            return String::new();
        }
    }
    // Only a quick J → J on the home screen may reuse an in-flight frame.
    pub fn hide_battle(&mut self) {
        self.resume = self.visible;
    }
    pub fn cancel_resume(&mut self) {
        self.resume = false;
    }
    pub fn clear(&mut self) {
        self.discard = self.pending.is_some();
        if self.visible() {
            let _ = write(&mux(
                self.pane.is_some(),
                format!("\x1b_Ga=d,d=I,i={},q=2\x1b\\", self.id),
            ));
            self.visible = false
        }
    }
    pub fn draw(&mut self, state: &Value, w: i64, rows: i64, mut top: i64) -> Res<()> {
        let err = || exit("Không chạy được afk-render. Kiểm tra bản build Rust.");
        if w < 4 || rows < 1 {
            self.clear();
            return Ok(());
        }
        let mut left = 0;
        let mut ratio = 2.;
        if let Some((pane, _)) = &self.pane {
            if self.check <= Instant::now() {
                self.position=tmux(&["display-message","-p","-t",pane,"#{pane_left} #{pane_top} #{client_cell_width} #{client_cell_height} #{pane_active} #{window_active} #{status-position} #{status}"]).ok_or_else(err)?;
                self.check = Instant::now() + Duration::from_millis(400);
            }
            let pos: Vec<_> = self.position.split_whitespace().collect();
            if pos.len() != 8 || pos[4] != "1" || pos[5] != "1" {
                self.clear();
                return Ok(());
            }
            let n = |i: usize| pos[i].parse::<i64>().unwrap_or(0);
            left = n(0);
            top += n(1);
            if pos[6] == "top" && pos[7] != "off" {
                top += n(7).max(1)
            }
            if n(2) > 0 && n(3) > 0 {
                ratio = n(3) as f64 / n(2) as f64
            }
        } else {
            let win = size();
            if win.ws_xpixel > 0 && win.ws_ypixel > 0 && win.ws_row > 0 && win.ws_col > 0 {
                ratio = win.ws_ypixel as f64 * win.ws_col as f64
                    / (win.ws_xpixel as f64 * win.ws_row as f64)
            }
        }
        if let Some(start) = self.pending {
            if self.discard && self.resume && start.elapsed() < Duration::from_millis(120)
                && state.get("position").is_some()
                && ["position", "stage", "boss", "kind", "heroes", "looks", "name", "duration"]
                    .iter().all(|&k| self.scene.get(k) == state.get(k))
                && state["clock"].as_i64() >= self.scene["clock"].as_i64()
            {
                self.discard = false;
            }
            self.resume = false;
            let image = match self.ready.take().map_or_else(|| self.rx.try_recv(), Ok) {
                Ok(s) => s,
                Err(mpsc::TryRecvError::Empty) if start.elapsed().as_secs() < 10 => return Ok(()),
                _ => return Err(err()),
            };
            if !self.discard {
                let aspect = 304. / 126. * ratio;
                let cols = (w - 2).min((rows as f64 * aspect).round_ties_even() as i64);
                let height = rows.min(((cols as f64 / aspect).round_ties_even() as i64).max(1));
                let x = left + 1 + (w - cols) / 2;
                let y = top + (rows - height) / 2;
                let id = self.id ^ 1;
                let mut data = String::new();
                for (j, chunk) in image.as_bytes().chunks(4096).enumerate() {
                    let header = if j == 0 {
                        format!("a=t,f=100,i={id},")
                    } else {
                        String::new()
                    };
                    let more = usize::from((j + 1) * 4096 < image.len());
                    data += &format!(
                        "\x1b_G{header}q=2,m={more};{}\x1b\\",
                        std::str::from_utf8(chunk).map_err(|_| err())?
                    );
                }
                data += &format!(
                    "\x1b7\x1b[{y};{x}H\x1b_Ga=p,i={id},p=1,c={cols},r={height},C=1,q=2\x1b\\"
                );
                if self.visible {
                    data += &format!("\x1b_Ga=d,d=I,i={},q=2\x1b\\", self.id)
                }
                data += "\x1b8";
                write(&mux(self.pane.is_some(), data))?;
                self.id = id;
                self.visible = true;
            }
        }
        self.discard = false;
        let mut frame = serde_json::to_vec(state).map_err(|_| err())?;
        frame.push(b'\n');
        self.proc.stdin.as_mut().ok_or_else(err)?.write_all(&frame).map_err(error)?;
        self.scene = state.clone();
        self.pending = Some(Instant::now());
        Ok(())
    }
}
impl Drop for Canvas {
    fn drop(&mut self) {
        self.clear();
        let _ = self.proc.kill();
        let _ = self.proc.wait();
        if let Some((p, prev)) = &self.pane {
            let mut args = vec![
                "set-option",
                if prev.is_empty() { "-pu" } else { "-p" },
                "-t",
                p,
                "allow-passthrough",
            ];
            if !prev.is_empty() {
                args.push(prev)
            }
            tmux(&args);
        }
    }
}
pub fn demo() -> Res<std::process::ExitCode> {
    let unsupported = || exit("Mở afk dots trong Ghostty hoặc Kitty.");
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(unsupported());
    }
    let _terminal = Terminal::enter()?;
    let mut canvas = Canvas::new().ok_or_else(unsupported)?;
    let (mut pair, mut frame, mut original, mut paused) = (0, 0, false, false);
    loop {
        let tick = Instant::now();
        let win = size();
        let h = win.ws_row as i64;
        let hero_id = (pair + 4) % 10;
        let scene = dots::shot(hero_id, pair, frame, original);
        canvas.draw(&scene, win.ws_col as i64, h - 3, 2)?;
        let title = if original {
            "Vực Băng · Gấu Thủ Lĩnh".into()
        } else {
            format!(
                "Diễn chiêu   {:02}/16  ·  {}  /  {}",
                pair + 1,
                hero(hero_id),
                scene["name"].as_str().unwrap_or("")
            )
        };
        write(&format!("\x1b[1;1H\x1b[K AFK.sh   /   {title}\x1b[{};1H ← → Đổi cặp    Space Dừng/phát    V Bộ ba    Q Thoát",(h-1).max(1)))?;
        match key((40 - tick.elapsed().as_millis() as i32).max(1)).as_str() {
            "q" | "esc" | "\x03" => break,
            " " => paused = !paused,
            "v" => {
                original = !original;
                frame = 0
            }
            k @ ("left" | "right") => {
                original = false;
                pair = (pair + if k == "right" { 1 } else { 15 }) % 16;
                frame = 0
            }
            _ if !paused => {
                frame = (frame + 1) % if original { 144 } else { 53 };
                if frame == 0 && !original {
                    pair = (pair + 1) % 16
                }
            }
            _ => (),
        }
    }
    Ok(std::process::ExitCode::SUCCESS)
}
