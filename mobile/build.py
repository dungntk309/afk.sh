"""Build a self-contained static game from the same checkout as the CLI.

The game logic is afk-core (core/) built for WebAssembly: the worker loads
afk_core.wasm through core.js, so no Python runtime ships with the page.
  python3 mobile/build.py [--keep-engine] [--out DIR]
--keep-engine reuses mobile/src/afk_core.wasm instead of rebuilding it (an
art-only refresh); --out writes somewhere other than docs/play (and skips the
release zip)."""

import hashlib
import json
import shutil
import sys
import zipfile
from pathlib import Path

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent))
game = here.parent / "afk_sh"
args = sys.argv[1:]
custom = "--out" in args
out = Path(args[args.index("--out") + 1]).resolve() if custom else here.parent / "docs/play"
out.mkdir(parents=True, exist_ok=True)
if "--keep-engine" not in args:
    from tools.build_wasm import build

    build()
paths = [game / f"{name}.js" for name in ("arena-art", "bram-data", "bram", "iris-data", "iris", "cast", "sprites", "pixel-hud")]
paths += list((game / "data").glob("cast-*.png"))
paths += [
    here / "src" / name
    for name in (
        "afk_core.wasm",
        "core.js",
        "game.js",
        "world.js",
        "chibi.js",
        "icon192.png",
        "icon512.png",
        "index.html",
        "manifest.webmanifest",
        "style.css",
        "worker.js",
    )
]
for p in paths:
    shutil.copyfile(p, out / p.name)
# The Pyodide build shipped these; a rebuilt game no longer needs them.
for old in ("engine.zip", "bridge.py", "pyodide.js", "pyodide.asm.js", "pyodide.asm.wasm",
            "pyodide-lock.json", "python_stdlib.zip"):
    (out / old).unlink(missing_ok=True)
files = sorted(p.name for p in paths)
sw = (here / "src/sw.js").read_text()
version = hashlib.sha256(sw.encode())
for name in files:
    version.update(name.encode())
    version.update((out / name).read_bytes())
(out / "sw.js").write_text(
    f'const version="{version.hexdigest()}",files={json.dumps(files)};\n' + sw
)
if custom:
    print(out)
    sys.exit()
release = here.parent / "dist/afk-mobile-1.0.zip"
release.parent.mkdir(exist_ok=True)
with zipfile.ZipFile(release, "w", zipfile.ZIP_DEFLATED) as z:
    for name in files + ["sw.js"]:
        z.write(out / name, name)
print(out, release)
