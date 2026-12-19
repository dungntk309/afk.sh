"""Compare complete uncached timelines, then time the same workload in three modes."""

import argparse
import copy
import os
import random
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))


def cases(n):
    from afk_sh import arena, engine, kits

    rng = random.Random(6102026)
    game = engine.new()
    units = [engine.profile(game, h) for h in range(10)]
    skills = [[kits.active(game, h, f"a{i}") for i in range(6)] for h in range(10)]
    for i in range(n):
        stage = (i * 73) % 520 + 1
        boss = i % 7 >= 3
        variant = i % 6 if i % 4 else 123456789 + i
        power = max(
            1,
            round(
                1.071 ** (min(stage, 100) - 1)
                * arena.hardness(stage)
                * (1 + max(0, stage - 100) * 0.12) ** 2
                * arena.toughness(stage, boss)[0]
            ),
        )
        team = []
        for slot in range(3):
            h = rng.randrange(10)
            perks = [("row", rng.randint(1, 2)), ("rule0", rng.randrange(5))]
            for name in (
                "venom",
                "thorns",
                "focus",
                "undying",
                "pet_aid",
                "double",
                "execute",
                "guardian",
                "onkill",
                "fury",
            ):
                if rng.random() < 0.25:
                    perks.append((name, rng.randint(1, 40)))
            u = units[h]._replace(
                atk=max(1, power * rng.randint(1, 20) // 2),
                hp=power * rng.randint(15, 300),
                crit=rng.randrange(80),
                guard=rng.randrange(60),
                speed=rng.choice([1.25, 0.9, 2.0]),
                regen=i % 4,
                evade=i % 23,
                block=i % 37,
                resist=i % 44,
                drain=i % 20,
                haste=i % 35,
                elem=i % 17,
                pierce=i % 25,
                echo=i % 3 == 0,
                ward=i % 2 == 0,
                rage=i % 5 == 0,
                acts=tuple(rng.sample(skills[h], 3)),
                spec=tuple(perks),
            )
            team.append(engine.blank() if slot == 2 and i % 9 == 0 else u)
        opts = dict(
            tower=5 * (i + 1) if boss and i % 3 == 0 else False,
            daily_tier=i % 3 + 1 if boss and i % 4 == 1 else 0,
            rule=("", "sương", "thép", "đua", "lửa")[(i // 7) % 5],
            start_hp=tuple(u.hp // 2 for u in team) if i % 11 == 0 else (),
        )
        yield (tuple(team), stage, boss, variant), opts


def compare(batch):
    from afk_sh import arena, native

    frames = 0
    for i, (args, kwargs) in enumerate(batch):
        expected = arena.reference_fight(*args, **kwargs)
        result = native.fight(*args, **kwargs)
        if result != expected:
            for k, value in expected.items():
                if value != result[k]:
                    if k == "frames":
                        for j, (a, b) in enumerate(zip(value, result[k])):
                            if a != b:
                                raise AssertionError((i, j, a, b))
                    raise AssertionError((i, k, value, result[k]))
        frames += len(result["frames"])
    print(f"{len(batch)} battles, {frames} frames identical", flush=True)


def benchmark(batch):
    from afk_sh import arena, native

    payload = b"".join(native.request(*a, **kw) + b"\n" for a, kw in batch)
    exe = ROOT / "core/target/release/examples/bench"
    times = {
        "Python": [],
        "Rust + adapter": [],
        "Rust": list(map(float, subprocess.check_output([exe], input=payload).split())),
    }
    modes = [("Python", arena.reference_fight), ("Rust + adapter", native.fight)]
    for _ in range(11):
        for label, fn in modes:
            start = time.perf_counter()
            for a, kw in batch:
                fn(*a, **kw)
            times[label].append(time.perf_counter() - start)
        modes.reverse()
    for name, values in times.items():
        print(
            f"{name}: median {statistics.median(values) * 1000:.2f} ms/batch, "
            f"p95 {statistics.quantiles(values, n=100, method='inclusive')[94] * 1000:.2f} ms/batch"
        )


def offline(seconds, sync=False):
    """Time a catch-up three ways on the same machine and compare the whole state.
    python: reference. rust-wave: Rust helpers called per wave (before afk_advance).
    rust: whole runs of normal waves per afk_advance call."""
    import json
    from unittest import mock

    from afk_sh import arena, engine, native

    original = arena.BACKEND
    base = engine.new()
    base.update(seed=6102026, stamp=1800000000)
    modes = ["python", "rust-wave", "rust"]
    samples = {key: [] for key in modes}
    abi = {}
    try:
        for i in range(12):
            states = {}
            for mode in modes:
                arena.BACKEND = "python" if mode == "python" else "rust"
                arena.fight.cache_clear()
                native._rates.cache_clear()
                game = copy.deepcopy(base)
                native.STATS.update(calls=0, waves=0, stops={})
                with mock.patch.object(native, "has_advance", lambda: mode == "rust"):
                    start = time.perf_counter()
                    if sync:
                        engine.sync(game, game["stamp"] + seconds)
                    else:
                        engine.advance(game, seconds)
                    elapsed = time.perf_counter() - start
                abi[mode] = (native.STATS["calls"], native.STATS["waves"], dict(native.STATS["stops"]))
                if i:
                    samples[mode].append(elapsed * 1000)
                states[mode] = game
            for mode in ("rust-wave", "rust"):
                diff = native.first_difference(states["python"], states[mode])
                if diff or json.dumps(states["python"]) != json.dumps(states[mode]):
                    raise AssertionError(f"{mode}: {diff}")
            modes.reverse()
    finally:
        arena.BACKEND = original
        arena.fight.cache_clear()
    label = "sync" if sync else "offline"
    for mode in ("python", "rust-wave", "rust"):
        times = samples[mode]
        calls, waves, stops = abi[mode]
        extra = f", afk_advance calls {calls}, Rust waves {waves}, stops {stops}" if mode == "rust" else ""
        print(
            f"{label} {seconds}s {mode}: median {statistics.median(times):.2f} ms, "
            f"p95 {statistics.quantiles(times, n=100, method='inclusive')[94]:.2f} ms{extra}",
            flush=True,
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("-n", type=int, default=520)
    parser.add_argument("--verify-only", action="store_true")
    parser.add_argument("--offline", type=int, nargs="+", default=[])
    parser.add_argument("--sync", type=int, nargs="+", default=[], help="sync, with the AFK cap")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as home:
        os.environ["AFK_HOME"] = home
        os.environ["AFK_CORE"] = "python"
        batch = list(cases(args.n))
        compare(batch)
        if not args.verify_only:
            benchmark(batch)
            for seconds in args.offline:
                offline(seconds)
            for seconds in args.sync:
                offline(seconds, sync=True)
