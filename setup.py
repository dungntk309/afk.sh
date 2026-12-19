"""AFK_NATIVE_WHEEL=1 builds the platform wheel. Default source installs stay portable."""
import os
import platform
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import setup

commands = {}
if os.getenv("AFK_NATIVE_WHEEL") == "1":
    from setuptools.command.bdist_wheel import bdist_wheel
    from setuptools.command.build_py import build_py

    class NativeBuild(build_py):
        def run(self):
            super().run()
            if sys.platform not in ("linux", "darwin", "win32"):
                raise RuntimeError("Unsupported platform for native wheels")
            dest = Path(self.build_lib) / "afk_sh" / "bin"
            dest.mkdir(parents=True, exist_ok=True)
            lib = "libafk_core." + ("dylib" if sys.platform == "darwin" else "so")
            # Windows uses the Python console host for terminal input and session locking.
            artifacts = (("core", "afk_core.dll"), ("renderer", "afk-render.exe")) if sys.platform == "win32" else (
                ("core", lib), ("cli", "afk"), ("renderer", "afk-render")
            )
            for crate, name in artifacts:
                target = Path(os.environ.get("CARGO_TARGET_DIR", f"{crate}/target")).resolve()
                subprocess.run([
                    "cargo", "build", "--release", "--locked", "--manifest-path",
                    f"{crate}/Cargo.toml", "--target-dir", str(target),
                ], check=True)
                shutil.copy2(target / "release" / name, dest / name)

    class NativeWheel(bdist_wheel):
        def finalize_options(self):
            super().finalize_options()
            self.root_is_pure = False
            # Keep native files out of subsequent portable builds.
            self.distribution.get_command_obj("build").build_lib = "build/native-lib"

        def get_tag(self):
            tag = super().get_tag()[2]
            # A universal2 Python can launch Cargo, which builds only for the host.
            if sys.platform == "darwin" and tag.endswith("_universal2"):
                tag = tag.removesuffix("universal2") + platform.machine()
            return "py3", "none", tag

    commands.update(build_py=NativeBuild, bdist_wheel=NativeWheel)

setup(cmdclass=commands)
