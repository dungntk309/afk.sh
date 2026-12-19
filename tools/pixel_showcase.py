"""Run PYTHONPATH=. python3 tools/pixel_showcase.py with afk-render and ffmpeg."""
import base64
import json
import math
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

from afk_sh import battle_view, dots, engine

DOCS = Path(__file__).resolve().parents[1] / "docs"


def export():
    renderer = dots.start()

    def frame(state):
        renderer.stdin.write(json.dumps(state).encode() + b"\n")
        renderer.stdin.flush()
        png = base64.b64decode(renderer.stdout.readline())
        if not png.startswith(b"\x89PNG"):
            raise RuntimeError("Renderer returned no PNG")
        return png

    def battle():
        game = dict(engine.new(), stage=6)
        for i in range(math.ceil(engine.encounter(game)["duration"] * 16)):
            game["elapsed"] = i / 16
            png = frame(dots.snapshot(game, *battle_view.state(game)))
            if i == 0:
                (temp / "pixel-stage6.png").write_bytes(png)
            yield png
        (temp / "pixel-victory.png").write_bytes(png)

    def gallery():
        for k in range(16):
            for n in range(52):
                png = frame(dots.shot(k % 10, k, n))
                if n in (0, 40):
                    (temp / f"foe{k}-{n}.png").write_bytes(png)
                yield png

    ff = ["ffmpeg", "-loglevel", "error", "-y"]
    try:
        with TemporaryDirectory(dir=DOCS) as folder:
            temp = Path(folder)
            for name, fps, frames in [("stage6", 16, battle()), ("roster", 25, gallery())]:
                output = temp / f"pixel-{name}.mp4"
                with subprocess.Popen(ff + ["-f", "image2pipe", "-framerate", str(fps),
                        "-i", "-", "-c:v", "libx264", "-crf", "14", "-pix_fmt", "yuv420p",
                        "-movflags", "+faststart", str(output)], stdin=subprocess.PIPE) as encoder:
                    for png in frames:
                        encoder.stdin.write(png)
                if encoder.returncode:
                    raise RuntimeError(f"Encoding failed for {name}")
            for n, name in [(0, "roster"), (40, "attacks")]:
                subprocess.run(ff + ["-i", str(temp / f"foe%d-{n}.png"), "-vf",
                    "scale=608:-1:flags=lanczos,tile=4x4", "-frames:v", "1",
                    str(temp / f"pixel-{name}.png")], check=True)
            for path in temp.glob("pixel-*"):
                path.replace(DOCS / path.name)
    finally:
        renderer.stdin.close()
        renderer.wait()


if __name__ == "__main__":
    export()
