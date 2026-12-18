"""Build a self-contained static game from the same checkout as the CLI."""

import hashlib
import json
import shutil
import sys
import zipfile
from pathlib import Path

here = Path(__file__).resolve().parent
game = here.parent / "afk_sh"
out = here.parent / "docs/play"
out.mkdir(exist_ok=True)
runtime = here / "node_modules/pyodide"
paths = [
    runtime / name
    for name in (
        "pyodide.js",
        "pyodide.asm.js",
        "pyodide.asm.wasm",
        "pyodide-lock.json",
        "python_stdlib.zip",
    )
]
paths += [game / f"{name}.js" for name in ("arena-art", "cast", "sprites", "pixel-hud")]
paths += list((game / "data").glob("cast-*.png"))
paths += [
    here / "src" / name
    for name in (
        "bridge.py",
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
# An art-only refresh can target an already shipped game without pulling in
# unrelated local Python changes.
if "--keep-engine" not in sys.argv:
    with zipfile.ZipFile(out / "engine.zip", "w", zipfile.ZIP_DEFLATED) as z:
        for pattern in ("*.py", "data/*.py", "data/*.json"):
            for p in sorted(game.glob(pattern)):
                z.writestr(
                    zipfile.ZipInfo(p.relative_to(game.parent).as_posix()),
                    p.read_bytes(),
                    zipfile.ZIP_DEFLATED,
                )
files = sorted([p.name for p in paths] + ["engine.zip"])
sw = (here / "src/sw.js").read_text()
version = hashlib.sha256(sw.encode())
for name in files:
    version.update(name.encode())
    version.update((out / name).read_bytes())
(out / "sw.js").write_text(
    f'const version="{version.hexdigest()}",files={json.dumps(files)};\n' + sw
)
release = here.parent / "dist/afk-mobile-1.0.zip"
release.parent.mkdir(exist_ok=True)
with zipfile.ZipFile(release, "w", zipfile.ZIP_DEFLATED) as z:
    for name in files + ["sw.js"]:
        z.write(out / name, name)
print(out, release)
