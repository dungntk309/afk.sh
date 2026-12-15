"""Run from the project root. Uses an installed setuptools backend, no publisher."""

import hashlib
import zipfile
from pathlib import Path

from setuptools import build_meta

out = Path("dist")
out.mkdir(exist_ok=True)
wheel = out / build_meta.build_wheel(str(out.resolve()))
archive = out / "afk-sh-1.1.0-source.zip"
roots = [
    "afk_sh",
    "tests",
    "docs",
    "tools",
    ".github",
    "afk",
    "README.md",
    "CONTRIBUTING.md",
    "CHANGELOG.md",
    ".gitignore",
    "pyproject.toml",
    "MANIFEST.in",
]
with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as z:
    for name in roots:
        root = Path(name)
        for p in sorted(root.rglob("*")) if root.is_dir() else [root]:
            if p.is_file() and "__pycache__" not in p.parts and p.name != ".DS_Store":
                z.write(p, Path("afk.sh") / p)
(out / "SHA256SUMS").write_text(
    "".join(f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}\n" for p in [wheel, archive])
)
