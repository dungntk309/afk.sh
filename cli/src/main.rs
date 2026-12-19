//! `afk` without Python: the commands of afk_sh/cli.py on afk-core.
//!
//! Same arguments, output, exit codes and save files as `python3 -m afk_sh`.
//! Unix terminals use the native client. Mods and AFK_UI=python select
//! the optional reference host (AFK_PYTHON or python3).
//!
//! AFK_NOW (seconds since the epoch) and AFK_SEED fix the clock and the random
//! stream, for tests that compare this binary with the Python one.
use afk_core::host::{Clock, Host, SystemClock};
use afk_core::pyjson::dumps;
use afk_core::view::Views;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod cloud;
#[cfg(unix)]
mod shared;
#[cfg(unix)]
mod realtime;
#[cfg(unix)]
mod tty;
#[cfg(unix)]
mod ui;
#[cfg(unix)]
#[allow(dead_code)] // the bag filter cache of the earlier client; panels::order now serves ui.rs
mod catalog;
use afk_cli::{statusbar, term};

const VERSION: &str = "1.6.0";

struct Fixed(f64);
impl Clock for Fixed {
    fn now(&self) -> f64 {
        self.0
    }
}

/// An error the Python CLI turns into "AFK.sh: …" (or a SystemExit message).
enum Fail {
    /// SystemExit(text): the text, exit 1
    Exit(String),
    /// OSError, ValueError …: "AFK.sh: text", exit 1
    Error(String),
    /// argparse: usage error, exit 2
    Usage(String),
    /// argparse of a subcommand: its own usage block and message, exit 2
    SubUsage(&'static str, String),
}

type Res<T> = Result<T, Fail>;

fn exit(msg: &str) -> Fail {
    Fail::Exit(msg.into())
}

#[derive(Default)]
struct Args {
    hardcore: bool,
    json: bool,
    command: Option<String>,
    rest: Vec<String>,
}

const FLAGS: [&str; 9] = ["--compact", "--minimal", "--ascii", "--no-animation", "--hardcore", "--json", "--chibi", "--hide-battle", "--help"];
const WITH_VALUE: [&str; 3] = ["--theme", "--effects", "--speed"];
const COMMANDS: [&str; 20] = [
    "cloud", "collect", "inventory", "boss", "stats", "tmux", "backup", "status", "gallery", "dots",
    "equip", "open", "upgrade", "reset", "ascend", "bar", "expedition", "restore", "-h", "--version",
];

fn parse(argv: &[String]) -> Res<Args> {
    let mut a = Args::default();
    let mut i = 0;
    let mut battle=None;
    while i < argv.len() {
        let x = argv[i].as_str();
        if a.command.is_some() {
            a.rest.push(x.into());
        } else if x == "--hardcore" {
            a.hardcore = true;
        } else if x == "--json" {
            a.json = true;
        } else if FLAGS.contains(&x) {
            if matches!(x,"--chibi"|"--hide-battle"){
                if let Some(other)=battle.filter(|v|*v!=x){
                    return Err(Fail::Usage(format!("argument {x}: not allowed with argument {other}")));
                }
                battle=Some(x);
            }
        } else if let Some(&flag)=WITH_VALUE.iter().find(|&&k|x==k||x.starts_with(&format!("{k}="))){
            let value=if x==flag{
                i+=1;
                argv.get(i).filter(|arg|!arg.starts_with("--")).ok_or_else(||Fail::Usage(format!("argument {flag}: expected one argument")))?.as_str()
            }else{&x[flag.len()+1..]};
            let choices=match flag{
                "--theme"=>term::DATA["themes"].as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>(),
                "--speed"=>vec!["1","2","4"],
                _=>vec!["low","normal","ultra"],
            };
            if !choices.contains(&value){
                return Err(Fail::Usage(format!("argument {flag}: invalid choice: '{value}'")));
            }
        } else if x.starts_with('-') && x != "--version" {
            return Err(Fail::Usage(format!("unrecognized arguments: {x}")));
        } else if COMMANDS.contains(&x) {
            a.command = Some(x.into());
        } else {
            return Err(Fail::Usage(format!("argument command: invalid choice: '{x}'")));
        }
        i += 1;
    }
    Ok(a)
}

struct Game {
    host: Host,
    clock: Box<dyn Clock + Send>,
    views: Views,
    home: PathBuf,
}

impl Game {
    fn save_path(&self) -> PathBuf {
        self.home.join("party.json")
    }
    fn now(&self) -> f64 {
        self.clock.now()
    }
    fn load(&mut self) -> Res<Map<String, Value>> {
        self.host.load(self.clock.as_ref(), &self.home).map_err(Fail::Error)
    }
    fn save(&self, g: &Map<String, Value>) -> Res<()> {
        Host::save(&self.home, g).map_err(Fail::Error)
    }
    fn act(&mut self, g: &mut Map<String, Value>, name: &str, args: &[Value]) -> Res<Value> {
        self.host.action(self.clock.as_ref(), g, name, args).map(|o| o.message).map_err(Fail::Error)
    }
    fn sync(&mut self, g: &mut Map<String, Value>) -> Res<()> {
        let now = self.now();
        self.host.sync(self.clock.as_ref(), g, now).map_err(Fail::Error)
    }
}

fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => afk_core::pyjson::py_str(other),
    }
}

/// The party.lock flock of cli.lock: one writer at a time.
struct Lock(#[allow(dead_code)] std::fs::File);

fn lock(home: &Path) -> Res<Lock> {
    std::fs::create_dir_all(home).map_err(|e| Fail::Error(e.to_string()))?;
    let f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .read(true)
        .open(home.join("party.lock"))
        .map_err(|e| Fail::Error(e.to_string()))?;
    #[cfg(unix)]
    {
        use std::os::unix::io::AsRawFd;
        // SAFETY: flock on a descriptor this process owns.
        if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err(exit("Đội đang mở • đóng bằng Q trước khi ghi."));
        }
    }
    Ok(Lock(f))
}

fn home_dir() -> PathBuf {
    for k in ["AFK_HOME", "TERMINUS_HOME", "SHELLBOUND_HOME", "ECLIPSE_HOME"] {
        if let Some(v) = std::env::var_os(k).filter(|v| !v.is_empty()) {
            return PathBuf::from(v);
        }
    }
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let new = home.join(".afk-sh");
    let legacy = home.join(".eclipse-idle");
    if !new.exists() && legacy.is_dir() && std::fs::rename(&legacy, &new).is_err() {
        return legacy;
    }
    new
}

/// Run the Python game for a command this build does not have yet.
fn python(argv: &[String]) -> Res<ExitCode> {
    let exe = std::env::var("AFK_PYTHON").unwrap_or_else(|_| "python3".into());
    let mut cmd = std::process::Command::new(&exe);
    cmd.arg("-m").arg("afk_sh").args(argv);
    if let Some(root) = std::env::current_exe().ok().and_then(|p| package_root(&p)) {
        let old = std::env::var("PYTHONPATH").unwrap_or_default();
        cmd.env("PYTHONPATH", if old.is_empty() { root.display().to_string() } else { format!("{}:{old}", root.display()) });
    }
    match cmd.status() {
        Ok(s) => Ok(ExitCode::from(s.code().unwrap_or(1) as u8)),
        Err(_) => Err(Fail::Exit(
            "Lệnh này chưa có trong bản Rust và không tìm thấy Python (đặt AFK_PYTHON)".into(),
        )),
    }
}

/// The folder holding afk_sh/ above the binary (a checkout: target/release/afk).
fn package_root(exe: &Path) -> Option<PathBuf> {
    exe.ancestors().find(|d| d.join("afk_sh").join("__init__.py").is_file()).map(Path::to_path_buf)
}

fn hero_index(game: &Game, name: &str) -> Res<usize> {
    let names = game.host.heroes();
    let want = name.to_lowercase();
    names.iter().position(|n| n.to_lowercase() == want).ok_or_else(|| {
        let choices: Vec<String> = names.iter().map(|n| format!("'{}'", n.to_lowercase())).collect();
        Fail::Usage(format!("argument hero: invalid choice: '{want}' (choose from {})", choices.join(", ")))
    })
}

fn owned(g: &Map<String, Value>) -> Vec<i64> {
    let mut o: Vec<i64> = g.get("owned").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
    o.sort_unstable();
    o
}

fn read_only(game: &mut Game, cmd: &str, json_out: bool) -> Res<()> {
    let path = game.save_path();
    if !path.exists() {
        println!("{}", if cmd == "tmux" { "AFK · —" } else { "Chạy afk để tạo đội." });
        return Ok(());
    }
    let text = std::fs::read_to_string(&path).map_err(|e| Fail::Error(e.to_string()))?;
    let mut g = afk_core::pyjson::loads_object(&text).ok_or_else(|| Fail::Error("Save hỏng".into()))?;
    let clock = game.clock.as_ref();
    game.host.migrate(clock, &mut g).map_err(Fail::Error)?;
    game.sync(&mut g)?;
    let v = &game.views;
    let fail = |e: &str| Fail::Error(e.to_string());
    if cmd == "tmux" {
        println!("{}", v.tmux(&g).map_err(fail)?);
        return Ok(());
    }
    let result = match cmd {
        "inventory" => {
            let bag = g.get("bag").and_then(Value::as_array).cloned().unwrap_or_default();
            let mut out = vec![];
            for i in &bag {
                out.push(format!("{}  {}", v.label(i).map_err(fail)?, v.details(i).map_err(fail)?.join(" · ")));
            }
            json!(out)
        }
        "stats" if json_out => Views::summary(&g).map_err(fail)?,
        "stats" => json!(v.lines(&g).map_err(fail)?),
        "expedition" => {
            let now = game.now();
            json!(afk_core::mobile::page_rows(&mut g, "trip", 0, now).map_err(Fail::Error)?.1)
        }
        _ => v.status(&g).map_err(fail)?,
    };
    if json_out {
        println!("{}", dumps(&result, false).unwrap_or_default());
    } else if result.is_object() {
        for line in Views::status_lines(&result).map_err(fail)? {
            println!("{line}");
        }
    } else {
        let lines: Vec<String> = result.as_array().map(|a| a.iter().map(self::text).collect()).unwrap_or_default();
        println!("{}", if lines.is_empty() { "Túi trống".to_string() } else { lines.join("\n") });
    }
    Ok(())
}

fn backup(game: &Game) -> Res<PathBuf> {
    let path = game.save_path();
    if !path.exists() {
        return Err(exit("Chưa có save."));
    }
    let ns = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let target = game.home.join(format!("backup-{ns}.json"));
    std::fs::copy(&path, &target).map_err(|e| Fail::Error(e.to_string()))?;
    Ok(target)
}

fn main_inner(argv: &[String]) -> Res<ExitCode> {
    if argv.first().map(String::as_str) == Some("__art") {
        return Ok(term::serve());
    }
    #[cfg(unix)]
    if let [op, path, mode] = argv {
        if op == "__shared" {
            let game = Game {
                host: Host::new(), clock: Box::new(SystemClock),
                views: Views::bundled().map_err(|e| Fail::Error(e.into()))?,
                home: PathBuf::from(path),
            };
            return shared::run(game, mode == "1");
        }
    }
    #[cfg(unix)]
    if argv.first().map(String::as_str) == Some("__script") {
        let clock: Box<dyn Clock + Send> = match std::env::var("AFK_NOW").ok().and_then(|v| v.parse().ok()) {
            Some(t) => Box::new(Fixed(t)),
            None => Box::new(SystemClock),
        };
        let host = Host::seeded(std::env::var("AFK_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(7));
        let views = Views::bundled().map_err(|e| Fail::Error(e.into()))?;
        let game = Game { host, clock, views, home: home_dir() };
        let mut input = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut input).map_err(|e| Fail::Error(e.to_string()))?;
        return ui::script(game, &input);
    }
    let mut help_key = "";
    for arg in argv {
        if matches!(arg.as_str(), "-h" | "--help") {
            if let Some(help) = term::DATA["help"][help_key].as_str() {
                print!("{help}");
                return Ok(ExitCode::SUCCESS);
            }
        }
        if help_key.is_empty() && COMMANDS.contains(&arg.as_str()) {
            help_key = arg;
        }
    }
    let args = parse(argv)?;
    let cmd = args.command.clone();
    if cmd.as_deref() == Some("--version") {
        println!("AFK.sh {VERSION}");
        return Ok(ExitCode::SUCCESS);
    }
    if std::env::var_os("AFK_MOD").is_some() {
        return python(argv); // mods change the tables this build carries
    }
    if cmd.as_deref() == Some("gallery") {
        let path = match args.rest.as_slice() {
            [] => None,
            [flag, file] if flag == "--html" => Some(file.as_str()),
            [flag] if flag.starts_with("--html=") => flag.strip_prefix("--html="),
            [flag] if flag == "--html" => return Err(Fail::SubUsage("usage: afk gallery [-h] [--html FILE]", "afk gallery: error: argument --html: expected one argument".into())),
            _ => return Err(Fail::Usage(format!("unrecognized arguments: {}", args.rest.join(" ")))),
        };
        if let Some(file) = path.filter(|s| !s.is_empty()) {
            term::gallery::html(file).map_err(|e| Fail::Error(e.to_string()))?;
            println!("Đã ghi {file} · mở bằng trình duyệt");
        } else {
            use std::io::{self, Write};
            let mut out = io::stdout().lock();
            if let Err(e) = writeln!(out, "{}", term::gallery::render(columns(), 0.3)) {
                if e.kind() != io::ErrorKind::BrokenPipe {
                    return Err(Fail::Error(e.to_string()));
                }
            }
        }
        return Ok(ExitCode::SUCCESS);
    }
    #[cfg(unix)]
    if cmd.as_deref()==Some("dots"){return tty::demo()}
    let interactive = cmd.is_none();
    let unported = matches!(cmd.as_deref(), Some("dots" | "-h"));
    if unported || (interactive && !cfg!(unix)) {
        return python(argv);
    }
    if interactive && std::env::var("AFK_UI").as_deref()==Ok("python") {
        return python(argv);
    }
    let mut home = home_dir();
    if args.hardcore {
        home = home.join("hardcore");
    }
    let clock: Box<dyn Clock + Send> = match std::env::var("AFK_NOW").ok().and_then(|v| v.parse().ok()) {
        Some(t) => Box::new(Fixed(t)),
        None => Box::new(SystemClock),
    };
    let host = match std::env::var("AFK_SEED").ok().and_then(|v| v.parse().ok()) {
        Some(seed) => Host::seeded(seed),
        None => Host::new(),
    };
    let views = Views::bundled().map_err(|e| Fail::Error(e.into()))?;
    let mut game = Game { host, clock, views, home: home.clone() };
    #[cfg(unix)]
    if interactive {
        use std::io::IsTerminal;
        if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
            return ui::play(game,args.hardcore,argv);
        }
    }
    let cmd = cmd.unwrap_or_default();
    if cmd == "cloud" {
        return cloud_command(&mut game, &args);
    }
    if cmd == "bar" {
        return bar_command(&mut game, &args);
    }
    if matches!(cmd.as_str(), "tmux" | "status" | "stats" | "inventory") || (cmd == "expedition" && args.rest.is_empty()) {
        read_only(&mut game, &cmd, args.json)?;
        return Ok(ExitCode::SUCCESS);
    }
    if cmd == "reset" {
        if !args.rest.iter().any(|a| a == "--yes") {
            return Err(Fail::Usage("the following arguments are required: --yes".into()));
        }
        let _l = lock(&home)?;
        if home.join(".cloud").exists() {
            return Err(exit("Chạy afk cloud off trước khi reset."));
        }
        let g = game.load()?;
        let purge = args.rest.iter().any(|a| a == "--purge");
        let stamp = local_stamp(game.now());
        let steps = game.host.steps();
        let seed = game.host.random.below(1 << 32);
        let now = game.now();
        let new_game = new_game_request(&game, seed, now, steps);
        let out = afk_core::store::StoreRequest::Reset { home: home.clone(), state: g, purge, stamp, new_game }
            .run()
            .ok_or_else(|| Fail::Error("reset".into()))?;
        println!("{}", text(&out["message"]));
        return Ok(ExitCode::SUCCESS);
    }
    let _l = lock(&home)?;
    if cmd == "backup" {
        println!("{}", backup(&game)?.display());
        return Ok(ExitCode::SUCCESS);
    }
    if home.join(".cloud").exists() {
        return Err(exit("Cloud đang bật • thao tác trong giao diện afk."));
    }
    if cmd == "restore" {
        let file = args.rest.iter().find(|a| !a.starts_with("--")).ok_or_else(|| Fail::Usage("the following arguments are required: file".into()))?;
        if !args.rest.iter().any(|a| a == "--yes") {
            return Err(Fail::Usage("the following arguments are required: --yes".into()));
        }
        let text = std::fs::read_to_string(file).map_err(|e| Fail::Error(e.to_string()))?;
        let mut g = afk_core::pyjson::loads_object(&text).ok_or_else(|| Fail::Error("Save hỏng".into()))?;
        let clock = game.clock.as_ref();
        game.host.migrate(clock, &mut g).map_err(Fail::Error)?;
        if afk_core::party::truthy(g.get("hardcore")) != args.hardcore {
            return Err(exit("Sai chế độ save."));
        }
        game.views.team_cp(&g).map_err(|e| Fail::Error(e.into()))?;
        game.views.status(&g).map_err(|e| Fail::Error(e.into()))?;
        for i in g.get("bag").and_then(Value::as_array).cloned().unwrap_or_default() {
            game.views.label(&i).map_err(|e| Fail::Error(e.into()))?;
        }
        if game.save_path().exists() {
            println!("Backup {}", backup(&game)?.display());
        }
        game.save(&g)?;
        println!("Đã khôi phục {}", game.save_path().display());
        return Ok(ExitCode::SUCCESS);
    }
    let mut g = game.load()?;
    g.insert("hardcore".into(), args.hardcore.into());
    game.sync(&mut g)?;
    if afk_core::party::truthy(g.get("fallen")) {
        game.save(&g)?;
        println!("Hardcore • Đội đã ngã xuống. Xem afk --hardcore stats.");
        return Ok(ExitCode::SUCCESS);
    }
    let msg = match cmd.as_str() {
        ""=>return Err(exit("Chạy afk trong Terminal.")),
        "collect" => text(&game.act(&mut g, "claim", &[])?),
        "equip" => {
            if !args.rest.iter().any(|a| a == "--best") {
                return Err(Fail::Usage("the following arguments are required: --best".into()));
            }
            text(&game.act(&mut g, "equip_best", &[])?)
        }
        "open" => {
            let count = args.rest.first().cloned().unwrap_or_else(|| "10".into());
            let n = if count == "all" {
                Views::loot_count(&Value::Object(g.clone())).map_err(|e| Fail::Error(e.into()))?
            } else {
                match count.parse::<i64>() {
                    Ok(n) if n >= 1 && count.chars().all(|c| c.is_ascii_digit()) => n,
                    _ => return Err(exit("count > 0 or all")),
                }
            };
            let items = game.act(&mut g, "open_boxes", &[json!(n), json!(false)])?;
            format!("Mở {} rương", items.as_array().map_or(0, Vec::len))
        }
        "boss" => {
            let mut msg = text(&game.act(&mut g, "challenge", &[Value::Null])?);
            if afk_core::party::truthy(g.get("boss")) {
                let d = game.views.encounter_duration(&g).map_err(|e| Fail::Error(e.into()))?;
                let elapsed = g.get("elapsed").and_then(Value::as_f64).unwrap_or(0.);
                msg += &format!(" • {:.1}s", d - elapsed);
            }
            msg
        }
        "upgrade" | "ascend" => {
            let name = args.rest.iter().find(|a| !a.starts_with("--")).ok_or_else(|| Fail::Usage("the following arguments are required: hero".into()))?;
            let h = hero_index(&game, name)?;
            if cmd == "upgrade" {
                if !owned(&g).contains(&(h as i64)) {
                    return Err(exit("Chưa mở tướng."));
                }
                let many = args.rest.iter().any(|a| a == "--max");
                text(&game.act(&mut g, "upgrade", &[json!(h), json!(many)])?)
            } else {
                text(&game.act(&mut g, "ascend", &[json!(h)])?)
            }
        }
        "expedition" => {
            let route = args.rest[0].as_str();
            let j = ["5", "30", "120", "claim"].iter().position(|r| *r == route).ok_or_else(|| {
                Fail::Usage(format!("argument route: invalid choice: '{route}' (choose from '5', '30', '120', 'claim')"))
            })?;
            let mission = afk_core::party::truthy(g.get("mission"));
            if (route == "claim") != mission {
                return Err(exit("Kiểm tra afk expedition"));
            }
            let team: Vec<i64> = g.get("team").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
            let h = owned(&g).into_iter().find(|h| !team.contains(h));
            if h.is_none() && route != "claim" {
                return Err(exit("Cần một tướng dự bị • M → Thành tựu để mở thêm tướng"));
            }
            text(&game.act(&mut g, "play", &[json!("trip"), json!(j), json!(h.unwrap_or(0))])?)
        }
        other => return Err(Fail::Usage(format!("argument command: invalid choice: '{other}'"))),
    };
    game.save(&g)?;
    println!("{msg}");
    Ok(ExitCode::SUCCESS)
}

/// argparse for `afk cloud ACTION [REVISION] [--url URL] [--yes]`
fn cloud_command(game: &mut Game, args: &Args) -> Res<ExitCode> {
    const USAGE: &str = "usage: afk cloud [-h] [--url URL] [--yes]\n                 {setup,status,init,join,off,sync,history,restore,pair}\n                 [revision]";
    let usage = |m: String| Fail::SubUsage(USAGE, format!("afk cloud: error: {m}"));
    const ACTIONS: [&str; 9] = ["setup", "status", "init", "join", "off", "sync", "history", "restore", "pair"];
    let (mut action, mut revision, mut url, mut yes) = (None, None, String::new(), false);
    let mut i = 0;
    while i < args.rest.len() {
        let x = args.rest[i].as_str();
        if x == "--yes" {
            yes = true;
        } else if x == "--url" {
            i += 1;
            url = args.rest.get(i).cloned().ok_or_else(|| usage("argument --url: expected one argument".into()))?;
        } else if let Some(v) = x.strip_prefix("--url=") {
            url = v.into();
        } else if x.starts_with('-') && x.parse::<i64>().is_err() {
            return Err(usage(format!("unrecognized arguments: {x}")));
        } else if action.is_none() {
            if !ACTIONS.contains(&x) {
                let choices = ACTIONS.iter().map(|a| format!("'{a}'")).collect::<Vec<_>>().join(", ");
                return Err(usage(format!("argument action: invalid choice: '{x}' (choose from {choices})")));
            }
            action = Some(x.to_string());
        } else if revision.is_none() {
            revision = Some(x.parse::<i64>().map_err(|_| usage(format!("argument revision: invalid int value: '{x}'")))?);
        } else {
            return Err(usage(format!("unrecognized arguments: {x}")));
        }
        i += 1;
    }
    let action = action.ok_or_else(|| usage("the following arguments are required: action".into()))?;
    if args.hardcore {
        return Err(exit("Cloud hỗ trợ đội thường."));
    }
    let _l = if matches!(action.as_str(), "setup" | "status" | "history" | "pair") { None } else { Some(lock(&game.home)?) };
    cloud::command(game, &action, revision, yes, &url)?;
    Ok(ExitCode::SUCCESS)
}

/// `afk bar`: statusbar.render of a projected copy of the save.
fn bar_command(game: &mut Game, args: &Args) -> Res<ExitCode> {
    const USAGE: &str = "usage: afk bar [-h] [--width WIDTH] [--line {0,1}] [--plain] [--watch]";
    let usage = |m: String| Fail::SubUsage(USAGE, format!("afk bar: error: {m}"));
    let (mut width, mut line, mut plain, mut watch) = (120i64, 0i64, false, false);
    let mut k = 0;
    while k < args.rest.len() {
        let x = args.rest[k].as_str();
        let (flag, inline) = match x.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f, Some(v.to_string())),
            _ => (x, None),
        };
        match flag {
            "--plain" if inline.is_none() => plain = true,
            "--watch" if inline.is_none() => watch = true,
            "--width" | "--line" => {
                let value = match inline {
                    Some(v) => v,
                    None => {
                        k += 1;
                        match args.rest.get(k) {
                            Some(v) if !(v.starts_with('-') && v.parse::<f64>().is_err()) => v.clone(),
                            _ => return Err(usage(format!("argument {flag}: expected one argument"))),
                        }
                    }
                };
                if flag == "--width" {
                    width = value.parse().map_err(|_| usage(format!("argument --width: invalid int value: '{value}'")))?;
                } else {
                    line = match value.parse::<i64>() {
                        Ok(n @ (0 | 1)) => n,
                        _ => return Err(usage(format!("argument --line: invalid choice: '{value}' (choose from '0', '1')"))),
                    };
                }
            }
            _ => return Err(Fail::Usage(format!("unrecognized arguments: {}", args.rest[k..].join(" ")))),
        }
        k += 1;
    }
    let path = game.save_path();
    if !path.exists() {
        println!("AFK · —");
        return Ok(ExitCode::SUCCESS);
    }
    let text = std::fs::read_to_string(&path).map_err(|e| Fail::Error(e.to_string()))?;
    let mut g = afk_core::pyjson::loads_object(&text).ok_or_else(|| Fail::Error("Save hỏng".into()))?;
    game.host.migrate(game.clock.as_ref(), &mut g).map_err(Fail::Error)?;
    let now = game.now();
    let away = now - g.get("stamp").and_then(Value::as_f64).unwrap_or(now);
    let mut before = None;
    if line == 0 && !watch {
        // project 6 s earlier as well, so recent events can flash
        game.host.sync(game.clock.as_ref(), &mut g, now - 6.).map_err(Fail::Error)?;
        before = Some(g.clone());
    }
    game.host.sync(game.clock.as_ref(), &mut g, now).map_err(Fail::Error)?;
    let bar = statusbar::Bar::new(&game.views, now);
    if !watch {
        println!("{}", bar.render(&mut g, width, line, !plain, away, before.as_ref()).map_err(Fail::Error)?);
        return Ok(ExitCode::SUCCESS);
    }
    // statusbar.demo: preview several ticks in a plain terminal
    let step = 0.5;
    for _ in 0..12 {
        let top = bar.render(&mut g, width, 0, false, 0., None).map_err(Fail::Error)?;
        let bottom = bar.render(&mut g, width, 1, false, 0., None).map_err(Fail::Error)?;
        println!("\x1b[2J\x1b[H{top}\n{bottom}");
        game.host.advance(game.clock.as_ref(), &mut g, step).map_err(Fail::Error)?;
        std::thread::sleep(std::time::Duration::from_secs_f64(step));
    }
    Ok(ExitCode::SUCCESS)
}

fn new_game_request(game: &Game, seed: u64, now: f64, steps: i64) -> Value {
    json!({
        "data": game.host.tables["data"], "action": "new_game", "args": [seed, now, steps],
        "overrides": null, "compensated": true,
    })
}

/// time.strftime("%H:%M:%S") for a timestamp, local time
fn local_clock(t: f64) -> String {
    let s = local_stamp(t);
    match s.split_once('-') {
        Some((_, hms)) if hms.len() == 6 => format!("{}:{}:{}", &hms[0..2], &hms[2..4], &hms[4..6]),
        _ => s,
    }
}

/// format(n, ",")
fn commas(n: i64) -> String {
    afk_core::actions::commas(n)
}

/// format(n, "+,")
fn signed_commas(n: i64) -> String {
    if n >= 0 { format!("+{}", commas(n)) } else { commas(n) }
}

/// A JSON list of strings
fn strs_of(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().map(text).collect()).unwrap_or_default()
}

/// datetime.now().strftime("%Y%m%d-%H%M%S") for a timestamp, local time.
fn local_stamp(t: f64) -> String {
    #[cfg(unix)]
    {
        let secs = t.floor() as _;
        let mut tm = std::mem::MaybeUninit::<libc::tm>::uninit();
        // SAFETY: localtime_r fills the caller-owned tm.
        unsafe {
            if !libc::localtime_r(&secs, tm.as_mut_ptr()).is_null() {
                let tm = tm.assume_init();
                return format!(
                    "{:04}{:02}{:02}-{:02}{:02}{:02}",
                    tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec
                );
            }
        }
    }
    format!("{}", t as i64)
}

/// The usage block of cli.parse's argparse parser
const USAGE: &str = "usage: afk [-h] [--version] [--chibi | --hide-battle] [--compact] [--minimal]
           [--ascii] [--no-animation] [--hardcore] [--json]
           [--theme {color,monochrome,dracula,tokyo-night,catppuccin,nord,gruvbox,game-boy}]
           [--effects {low,normal,ultra}] [--speed {1,2,4}]
           {cloud,collect,inventory,boss,stats,tmux,backup,status,gallery,dots,equip,open,upgrade,reset,ascend,bar,expedition,restore} ...";

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match main_inner(&argv) {
        Ok(code) => code,
        Err(Fail::Exit(msg)) => {
            eprintln!("{msg}");
            ExitCode::from(1)
        }
        Err(Fail::Error(msg)) => {
            eprintln!("AFK.sh: {msg}");
            ExitCode::from(1)
        }
        Err(Fail::SubUsage(usage, msg)) => {
            eprintln!("{usage}\n{msg}");
            ExitCode::from(2)
        }
        Err(Fail::Usage(msg)) => {
            eprintln!("{USAGE}\nafk: error: {msg}");
            ExitCode::from(2)
        }
    }
}

fn columns() -> usize {
    if let Some(n)=std::env::var("COLUMNS").ok().and_then(|v|v.parse::<usize>().ok()).filter(|v|*v>0){return n}
    #[cfg(unix)]
    {
        let mut size=libc::winsize{ws_row:0,ws_col:0,ws_xpixel:0,ws_ypixel:0};
        // SAFETY: ioctl writes a winsize to the supplied local buffer.
        if unsafe {libc::ioctl(libc::STDOUT_FILENO,libc::TIOCGWINSZ,&mut size)}==0 && size.ws_col>0{return size.ws_col.into()}
    }
    80
}
