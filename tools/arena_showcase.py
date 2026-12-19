"""Offline gallery of cast poses. Uses the same renderer as the live terminal."""

import base64
import json
import subprocess
from pathlib import Path

from afk_sh import dots
from afk_sh import engine as e
from afk_sh.dots import shot


def render():
    target = Path("docs")
    proc = dots.start()
    try:

        def frame(data):
            proc.stdin.write(json.dumps(data).encode() + b"\n")
            proc.stdin.flush()
            image = base64.b64decode(proc.stdout.readline())
            if not image.startswith(b"\x89PNG"):
                raise RuntimeError(data)
            return image

        g = e.new()
        from afk_sh import battle_view

        for stage in [1, 6]:
            g.update(stage=stage, elapsed=0.44)
            (target / f"arena-live-{stage}.png").write_bytes(
                frame(dots.snapshot(g, *battle_view.state(g)))
            )
        (target / "arena-impact.png").write_bytes(frame(shot(8, 9, 13)))
        print("Gallery ready", flush=True)
        with subprocess.Popen(
            [
                "ffmpeg",
                "-v",
                "error",
                "-y",
                "-f",
                "image2pipe",
                "-framerate",
                "25",
                "-i",
                "-",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-crf",
                "15",
                "-movflags",
                "+faststart",
                str(target / "arena-showcase.mp4"),
            ],
            stdin=subprocess.PIPE,
        ) as video:
            for k in range(16):
                for f in range(53):
                    buf = frame(shot((k + 4) % 10, k, f))
                    video.stdin.write(buf)
            video.stdin.close()
            if video.wait():
                raise RuntimeError("Video encode failed")
    finally:
        proc.stdin.close()
        proc.wait()


if __name__ == "__main__":
    render()
