"""Build both distributions in isolation and verify a portable -> native upgrade."""
import argparse
import base64
import json
import os
import platform
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zipfile


def check(tmp, destination=None):
    root = Path(__file__).resolve().parents[1]
    src = tmp / "src"
    out = tmp / "dist"
    src.mkdir()
    for name in ("core", "cli", "renderer", "afk_sh", "mobile/src"):
        shutil.copytree(root / name, src / name,
                        ignore=shutil.ignore_patterns("target", "__pycache__", "*.wasm", "bin"))
    for name in ("setup.py", "pyproject.toml", "README.md", "MANIFEST.in", "afk", "mobile/build.py"):
        shutil.copy2(root / name, src / name)
    for name in ("tools/export_hud.cjs", "tools/export_term.py", "tools/export_tables.py"):
        (src / "tools").mkdir(exist_ok=True)
        shutil.copy2(root / name, src / name)
    env = dict(os.environ, PYTHONUTF8="1", AFK_HOME=str(tmp / "save"), AFK_NOW="1800000000", AFK_SEED="42")
    for k in ("AFK_MOD", "AFK_CORE", "AFK_UI", "PYTHONPATH", "AFK_NATIVE_WHEEL"):
        env.pop(k, None)

    def run(*args, cwd=tmp, **extra):
        p = subprocess.run(args, env=dict(env, **extra), cwd=cwd,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, encoding="utf-8", errors="replace")
        if p.returncode:
            raise RuntimeError(p.stdout[-3000:])
        return p.stdout.strip()

    py = sys.executable
    run(py, "-m", "venv", tmp / "venv")
    windows = sys.platform == "win32"
    scripts = "Scripts" if windows else "bin"
    exe = ".exe" if windows else ""
    venv = tmp / "venv" / scripts
    cli = venv / ("afk" + exe)
    python = "python" + exe
    renderer_name = "afk-render" + exe
    library = {"win32": "afk_core.dll", "darwin": "libafk_core.dylib"}.get(sys.platform, "libafk_core.so")
    expected = {library, renderer_name}
    if not windows:
        expected.add("afk")
    # Exercise MANIFEST.in. A checkout can hide missing embedded Rust inputs.
    run(py, "-m", "build", "--sdist", "--no-isolation", "--outdir", out, cwd=src)
    archive, = out.glob("*.tar.gz")
    with tarfile.open(archive) as tar:
        tar.extractall(tmp / "unpacked", filter="data")
    src, = (tmp / "unpacked").iterdir()
    for native in ("0", "1"):
        run(py, "-m", "build", "--wheel", "--no-isolation", "--outdir", out, cwd=src,
            AFK_NATIVE_WHEEL=native)
        wheel, = out.glob("*.whl")
        with zipfile.ZipFile(wheel) as z:
            names = z.namelist()
            binaries = {n.split("/")[-1] for n in names if "/bin/" in n}
            assert binaries == (expected if native == "1" else set()), binaries
        run(venv / python, "-m", "pip", "install", "--no-index", "--no-deps", "--force-reinstall", wheel)
        if native == "0":
            run(cli, "collect")
            save = (tmp / "save/party.json").read_bytes()
            status = json.loads(run(cli, "--json", "status"))
        else:
            assert json.loads(run(cli, "--json", "status", PATH="", AFK_PYTHON="/missing")) == status
            assert save == (tmp / "save/party.json").read_bytes()
            assert "Chúa Tể Rồng" in run(cli, "gallery", PATH="", AFK_PYTHON="/missing")
            assert json.loads(run(cli, "--json", "status", AFK_CORE="python")) == status
            package = Path(run(venv / python, "-c",
                               "from afk_sh import native, arena; assert arena.BACKEND == 'rust'; "
                               "native.library(); print(native.LIB.parent)"))
            assert package.name == "bin"
            if sys.platform == "darwin":
                arch = platform.machine()
                assert wheel.name.endswith(f"_{arch}.whl"), wheel.name
                for name in expected:
                    assert arch in run("lipo", "-archs", package / name).split(), name
            if not windows:
                assert json.loads(run(package / "afk", "--json", "status", PATH="")) == status
            renderer = package / renderer_name
            assert os.access(renderer, os.X_OK)
            frame = subprocess.check_output(
                [renderer], input=b'{"wardrobeLeft":40,"clock":400,"rank":4}\n',
                timeout=30, cwd=tmp, env=dict(env, PATH=""),
            )
            png = base64.b64decode(frame.strip(), validate=True)
            assert png.startswith(b"\x89PNG\r\n\x1a\n") and png[-8:-4] == b"IEND"
            assert png[16:24] == (640).to_bytes(4, "big") * 2
            # A native installation must also work without a preceding portable install.
            clean = tmp / "clean"
            run(py, "-m", "venv", clean)
            run(clean / scripts / python, "-m", "pip", "install", "--no-index", "--no-deps", wheel)
            standalone = clean / scripts / ("afk" + exe)
            assert run(standalone, "--version", PATH="") == run(cli, "--version")
            assert json.loads(run(standalone, "--json", "status", PATH="")) == status
            assert save == (tmp / "save/party.json").read_bytes()
        print(wheel.name, run(cli, "--version"))
        wheel.rename(tmp / wheel.name)

    # Roll back the actual installation, including removal of native files.
    portable, = tmp.glob("*-none-any.whl")
    run(venv / python, "-m", "pip", "install", "--no-index", "--no-deps", "--force-reinstall", portable)
    assert not any((package / name).exists() for name in expected)
    assert json.loads(run(cli, "--json", "status")) == status
    assert save == (tmp / "save/party.json").read_bytes()
    print("Portable rollback OK")

    if destination is not None:
        destination.mkdir(parents=True, exist_ok=False)
        for wheel in tmp.glob("*.whl"):
            shutil.copy2(wheel, destination)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, help="new directory for the two tested wheels")
    with tempfile.TemporaryDirectory() as path:
        check(Path(path), parser.parse_args().out)

