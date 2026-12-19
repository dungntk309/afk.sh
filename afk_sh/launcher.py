"""Select the CLI shipped with a platform wheel, preserving the Python escape hatch."""
import os
import sys
from pathlib import Path


def run():
    name = "afk.exe" if os.name == "nt" else "afk"
    binary = Path(__file__).resolve().parent / "bin" / name
    if not binary.is_file() and (binary.parents[2] / "cli/Cargo.toml").is_file():
        binary = binary.parents[2] / "cli/target/release" / name
    if binary.is_file() and os.getenv("AFK_CORE") not in ("python", "verify"):
        os.environ.setdefault("AFK_PYTHON", sys.executable)
        os.execv(binary, [str(binary), *sys.argv[1:]])
    from afk_sh.cli import run as python_cli

    python_cli()
