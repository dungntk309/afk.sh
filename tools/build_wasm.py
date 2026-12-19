"""Build afk-core for the web: core/ for wasm32-unknown-unknown, copied to
mobile/src/afk_core.wasm. Uses the rustup toolchain when the cargo on PATH has
no wasm32 standard library (Homebrew's rust has none)."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = "wasm32-unknown-unknown"


def toolchain():
    """(cargo, rustc) that can build for wasm32."""
    for rustc in [shutil.which("rustc"), *sorted(Path.home().glob(".rustup/toolchains/*/bin/rustc"))]:
        if not rustc:
            continue
        sysroot = subprocess.run([rustc, "--print", "sysroot"], capture_output=True, text=True).stdout.strip()
        if (Path(sysroot) / "lib" / "rustlib" / TARGET).is_dir():
            cargo = Path(rustc).with_name("cargo")
            return str(cargo if cargo.exists() else shutil.which("cargo")), str(rustc)
    sys.exit("No Rust toolchain with wasm32: rustup target add wasm32-unknown-unknown")


def build(out=ROOT / "mobile" / "src" / "afk_core.wasm"):
    cargo, rustc = toolchain()
    target_dir = ROOT / "core" / "target"
    env = dict(os.environ, RUSTC=rustc, CARGO_TARGET_DIR=str(target_dir))
    subprocess.run(
        [cargo, "build", "--release", "--locked", "--target", TARGET,
         "--manifest-path", str(ROOT / "core" / "Cargo.toml")],
        check=True, env=env,
    )
    shutil.copyfile(target_dir / TARGET / "release" / "afk_core.wasm", out)
    target_dir = ROOT / "renderer" / "target"
    env["CARGO_TARGET_DIR"] = str(target_dir)
    subprocess.run(
        [cargo, "build", "--release", "--locked", "--lib", "--target", TARGET,
         "--manifest-path", str(ROOT / "renderer" / "Cargo.toml")],
        check=True, env=env,
    )
    shutil.copyfile(target_dir / TARGET / "release" / "afk_render.wasm", Path(out).with_name("afk_render.wasm"))
    return out


if __name__ == "__main__":
    print(build())
