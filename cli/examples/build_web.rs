//! Build a standalone static site with Cargo. No Python or npm installation needed.
use sha2::{Digest, Sha256};
use std::{env, fs, io, path::Path, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let dest = env::args_os()
        .nth(1)
        .ok_or("Supply a new output directory")?;
    let out = Path::new(&dest);
    if out.exists() && fs::read_dir(out)?.next().is_some() {
        return Err("Choose an empty directory for the site".into());
    }
    let target = "wasm32-unknown-unknown";
    let mut assets = vec![];
    for (crate_name, module) in [("core", "afk_core.wasm"), ("renderer", "afk_render.wasm")] {
        let project = root.join(crate_name);
        let mut cmd = Command::new(env!("CARGO"));
        // Homebrew Cargo may have a different sysroot from rustup.
        if let Ok(result) = Command::new("rustup").args(["which", "rustc"]).output() {
            if result.status.success() {
                let compiler = String::from_utf8(result.stdout)?;
                let compiler = Path::new(compiler.trim());
                if compiler
                    .parent()
                    .and_then(Path::parent)
                    .is_some_and(|p| p.join("lib/rustlib").join(target).is_dir())
                {
                    cmd = Command::new(
                        compiler.with_file_name(format!("cargo{}", env::consts::EXE_SUFFIX)),
                    );
                    cmd.env("RUSTC", compiler);
                }
            }
        }
        let status = cmd
            .current_dir(&project)
            .args([
                "build",
                "--release",
                "--locked",
                "--lib",
                "--target",
                target,
                "--target-dir",
                "target",
            ])
            .status()?;
        if !status.success() {
            return Err(format!("Failed to build {crate_name} for {target}").into());
        }
        assets.push((
            module,
            project
                .join("target")
                .join(target)
                .join("release")
                .join(module),
        ));
    }
    let src = root.join("mobile/src");
    for name in [
        "core.js",
        "game.js",
        "render.js",
        "icon192.png",
        "icon512.png",
        "index.html",
        "manifest.webmanifest",
        "style.css",
        "worker.js",
    ] {
        assets.push((name, src.join(name)));
    }
    assets.sort();
    let sw = fs::read_to_string(src.join("sw.js"))?;
    let mut version = Sha256::new();
    version.update(sw.as_bytes());
    fs::create_dir_all(out)?;
    let mut files = vec![];
    for (name, path) in assets {
        let bytes = fs::read(path)?;
        if name.ends_with(".wasm") && !bytes.starts_with(b"\0asm") {
            return Err(io::Error::other("Invalid WASM header").into());
        }
        version.update(name.as_bytes());
        version.update(&bytes);
        fs::write(out.join(name), bytes)?;
        files.push(name);
    }
    let files = serde_json::to_string(&files)?.replace("\",\"", "\", \"");
    fs::write(
        out.join("sw.js"),
        format!(
            "const version=\"{:x}\",files={files};\n{sw}",
            version.finalize()
        ),
    )?;
    println!("{}", out.display());
    Ok(())
}
