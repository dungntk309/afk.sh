"""Compare the reference renderer with a release build using deterministic inputs."""
import argparse
import base64
import hashlib
import json
import os
import random
import statistics
import subprocess
import sys
import time
from contextlib import ExitStack
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from afk_sh import battle_view, dots, engine


def samples():
    random.seed(6102026)
    for k in range(16):
        for frame in (0, 13, 16, 23, 40, 48):
            yield dots.shot((k + 4) % 10, k, frame)
    for n in (17, 57, 102):
        yield dots.showcase_shot(n)
    for zone in range(10):
        game = engine.new()
        game.update(stage=10 * zone + 1, elapsed=1.3)
        state = dots.snapshot(game, *battle_view.state(game))
        for tick in range(9):
            yield dict(state, clock=zone*1000+tick*95)
        yield dict(state, reduced=True, victory=150, companion=[2, True])
    for h in range(10):
        yield dict(portrait=dict(hero=h, pet=None, look=None, dye=None), clock=400)
    for skin in (None, 0, 1):
        for uniform in range(3):
            yield dict(wardrobeLeft=40, clock=400, rank=4, bramSkin=skin, uniform=uniform)
    for pet in range(len(engine.new()["pets"])):
        for evolved in (False, True):
            yield dict(portrait=dict(hero=0, pet=pet, evolved=evolved), clock=875)
    for hero in range(10):
        for variant in range(6):
            for frame in (12, 17, 21):
                state = dots.shot(hero, hero, frame)
                state["actions"][0].update(variant=variant, targets=[3, 4, 5], element=2)
                look = dict(skin=min(17, hero * 2 + variant % 2),
                            equipment=dict(armor=3, weapon=4, helm=2, sets=dict(off=1)))
                yield dict(state, boss=False, mobs=[1, 0.75, 0.5], looks=[look, None, None],
                           palettes=[[81, 222, 245], None, None])
    for stage in (1, 5, 26, 90):
        game = engine.new()
        game.update(stage=stage, team=[0, 1, 2], boss=not stage % 5)
        for tick in range(30):
            game["elapsed"] = tick * 0.185
            yield dots.snapshot(game, *battle_view.state(game))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("reference", type=Path, nargs="?", help="QuickJS binary (defaults to frozen PNG hashes)")
    ap.add_argument("--candidate", type=Path, default=dots.BINARY)
    args = ap.parse_args()
    with ExitStack() as stack:
        def start_renderer(path):
            return stack.enter_context(subprocess.Popen([path, "--frame-clock"], stdin=-1, stdout=-1))

        ref = start_renderer(args.reference) if args.reference else None
        hashes = [] if ref else (ROOT / "tests/render_frames.sha256").read_text().splitlines()
        new = start_renderer(args.candidate)
        try:
            times = []
            for n, state in enumerate(samples(), 1):
                line = json.dumps(state).encode() + b"\n"
                results = []
                for proc in ((ref, new) if ref else (new,)):
                    start = time.perf_counter()
                    proc.stdin.write(line)
                    proc.stdin.flush()
                    results.append(proc.stdout.readline())
                if n > 1:
                    times.append(time.perf_counter() - start)
                if not results[-1].startswith(b"iVBOR"):
                    raise AssertionError(f"Renderer failed at frame {n}")
                if not ref:
                    digest = hashlib.sha256(base64.b64decode(results[0].strip(), validate=True)).hexdigest()
                    if n > len(hashes) or hashes[n - 1] != digest:
                        raise AssertionError(f"Frame {n} differs from QuickJS ({digest})")
                elif results[0] != results[1]:
                    import tempfile
                    dest = Path(tempfile.mkdtemp(prefix="afk-diff-"))
                    (dest / "input.json").write_bytes(line)
                    for label, result in zip(("reference", "candidate"), results):
                        (dest / (label + ".png")).write_bytes(base64.b64decode(result))
                    raise AssertionError(f"Frame {n} differs. See {dest}")
            if not ref and n != len(hashes):
                raise AssertionError(f"Expected {len(hashes)} frames, got {n}")
            print(n, "identical PNGs", "median ms", round(1000 * statistics.median(times), 2),
                  "p95 ms", round(1000 * sorted(times)[int(.95 * len(times))], 2),
                  "fps", round(1 / statistics.mean(times), 2))
            if os.name == "posix":
                try:
                    rss = subprocess.check_output(["ps", "-o", "rss=", "-p", str(new.pid)])
                except (OSError, subprocess.CalledProcessError) as error:
                    print(f"RSS unavailable ({error})", file=sys.stderr)
                else:
                    print("RSS KiB", rss.strip().decode())
        finally:
            for proc in (ref, new):
                if proc is not None:
                    proc.stdin.close()


if __name__ == "__main__":
    main()

