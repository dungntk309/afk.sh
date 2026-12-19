"""Stage a standalone Unix build and optional offline web bundle without publishing."""
import argparse
import hashlib
import os
import platform
import subprocess
import sys
import tarfile
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def stage(out, web):
    out.mkdir(parents=True, exist_ok=False)
    tag = f"{platform.system().lower()}-{platform.machine()}"
    archive = out / f"afk-{tag}.tar.gz"
    with tarfile.open(archive, "w:gz", dereference=True) as tar:
        for crate, name in (("cli", "afk"), ("renderer", "afk-render")):
            tar.add(ROOT / crate / "target/release" / name, arcname=name, recursive=False)
    with tempfile.TemporaryDirectory() as tmp:
        with tarfile.open(archive) as tar:
            tar.extractall(tmp, filter="data")
        env = dict(HOME=tmp, AFK_HOME=tmp, PATH="", AFK_NOW="1800000000", AFK_SEED="7")
        for cmd in (["./afk", "collect"], ["./afk", "gallery"], ["./afk-render"]):
            result = subprocess.run(cmd, cwd=tmp, env=env, check=True, input=b"",
                                    stdout=subprocess.PIPE, timeout=30)
            if "gallery" in cmd and "Chúa Tể Rồng".encode() not in result.stdout:
                raise RuntimeError("Standalone gallery is incomplete")
        if not (Path(tmp) / "party.json").is_file():
            raise RuntimeError("Standalone CLI did not save")
        if web:
            site = Path(tmp) / "site"
            subprocess.run([sys.executable, ROOT / "mobile/build.py", "--out", site], check=True)
            for name in ("afk_core.wasm", "afk_render.wasm"):
                if (site / name).read_bytes()[:4] != b"\0asm":
                    raise RuntimeError(f"Invalid WebAssembly header in {name}")
            with zipfile.ZipFile(out / "afk-web.zip", "x", zipfile.ZIP_DEFLATED) as bundle:
                for entry in sorted(site.iterdir()):
                    if entry.suffix == ".py" or entry.name.startswith(("pyodide", "engine.zip")):
                        raise RuntimeError(f"Unexpected legacy runtime file {entry.name}")
                    bundle.write(entry, entry.name)
    files = sorted(out.iterdir())
    with (out / "SHA256SUMS").open("x", encoding="ascii") as manifest:
        for file in files:
            manifest.write(f"{hashlib.sha256(file.read_bytes()).hexdigest()}  {file.name}\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True, help="new output directory")
    parser.add_argument("--web", action="store_true")
    args = parser.parse_args()
    stage(args.out.resolve(), args.web)
