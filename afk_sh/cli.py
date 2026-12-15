"""CLI entry point. Read commands use a snapshot and never take over a live game."""

import argparse
import json
import os
import sys
import time
from pathlib import Path

from afk_sh import __version__, config, progress, reports
from afk_sh import engine as e


def lock():
    e.HOME.mkdir(parents=True, exist_ok=True)
    handle = (e.HOME / "party.lock").open("a+b")
    try:
        if os.name == "nt":
            import msvcrt

            handle.seek(0)
            msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
        else:
            import fcntl

            fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        handle.close()
        raise SystemExit("Đội đang mở • đóng bằng Q trước khi ghi.")
    return handle


def parse(argv):
    parser = argparse.ArgumentParser(prog="afk", description="AFK.sh • Idle RPG")
    parser.add_argument("--version", action="version", version="AFK.sh " + __version__)
    for option in ["compact", "minimal", "ascii", "no-animation", "hardcore", "json"]:
        parser.add_argument("--" + option, action="store_true")
    parser.add_argument("--theme", choices=config.themes, default="monochrome")
    parser.add_argument("--speed", type=int, choices=[1, 2, 4], default=1)
    sub = parser.add_subparsers(dest="command")
    for name in ["collect", "inventory", "boss", "stats", "tmux", "backup", "status"]:
        sub.add_parser(name)
    sub.add_parser("equip").add_argument("--best", action="store_true", required=True)
    sub.add_parser("open").add_argument("count", nargs="?", default="10")
    u = sub.add_parser("upgrade")
    u.add_argument("hero", type=str.casefold, choices=[name.casefold() for name in e.HERO])
    u.add_argument("--max", action="store_true")
    trip = sub.add_parser("expedition")
    trip.add_argument("route", choices=["5", "30", "120", "claim"], nargs="?")
    restore = sub.add_parser("restore")
    restore.add_argument("file", type=Path)
    restore.add_argument("--yes", action="store_true", required=True)
    return parser.parse_args(argv)


def backup():
    if not e.SAVE.exists():
        raise SystemExit("Chưa có save.")
    target = e.HOME / f"backup-{time.time_ns()}.json"
    target.write_bytes(e.SAVE.read_bytes())
    return target


def status(g):
    p = g["pending"]
    return dict(
        stage=g["stage"],
        best=g["best"],
        power=sum(e.cp(u) for u in e.encounter(g)["team"]),
        gold=g["gold"],
        xp=g["xp"],
        pending_gold=p["gold"],
        pending_xp=p["xp"],
        pending_chests=e.loot_count(p),
        chests=e.loot_count(g),
        seconds=int(p["seconds"]),
        state="Fallen" if g["fallen"] else "Boss" if g["boss"] else "Farming",
        party=[e.HERO[u.hero] for u in e.encounter(g)["team"]],
        heroes={
            e.HERO[h]: dict(
                level=g["level"][h],
                exp=g["personal"][h] / 10,
                needed=e.xp_limit(g["level"][h]) // 10,
            )
            for h in range(e.roster(g))
        },
        expedition=g["mission"],
    )


def main(argv=None):
    args = parse(argv)
    if args.hardcore:
        e.HOME = e.HOME / "hardcore"
        e.SAVE = e.HOME / "party.json"
    cmd = args.command
    if cmd in ("tmux", "status", "stats", "inventory") or (cmd == "expedition" and not args.route):
        if not e.SAVE.exists():
            print("AFK · —" if cmd == "tmux" else "Chạy afk để tạo đội.")
            return
        g = json.loads(e.SAVE.read_text(encoding="utf8"))
        e.migrate(g)
        e.sync(g, time.time())
        if cmd == "tmux":
            print(
                f"AFK {g['stage']:02} | {e.team_cp(g)} LC | +{g['pending']['gold']}G | {e.loot_count(g['pending'])}▣"
            )
            return
        result = status(g)
        if cmd == "inventory":
            result = [e.label(i) + "  " + " · ".join(e.loot.details(i)) for i in g["bag"]]
        if cmd == "stats":
            result = reports.summary(g) if args.json else reports.lines(g, e.HERO)
        if cmd == "expedition":
            result = progress.rows(g, "trip", 0)[1]
        if args.json:
            print(json.dumps(result, ensure_ascii=False))
        elif isinstance(result, dict):
            for k, v in result.items():
                if k == "heroes":
                    for name, x in v.items():
                        print(f"{name:10} Lv{x['level']:<4} {x['exp']:g}/{x['needed']} EXP")
                else:
                    print(f"{k:18} {v}")
        else:
            print("\n".join(result) or "Túi trống")
        return
    with lock():
        if cmd == "backup":
            print(backup())
            return
        if cmd == "restore":
            g = json.loads(args.file.read_text(encoding="utf8"))
            e.migrate(g)
            if bool(g["hardcore"]) != args.hardcore:
                raise SystemExit("Sai chế độ save.")
            e.team_cp(g)
            e.encounter(g)
            status(g)
            for item in g["bag"]:
                e.label(item)
            if e.SAVE.exists():
                print("Backup", backup())
            e.save(g)
            print("Đã khôi phục", e.SAVE)
            return
        g = e.load()
        g["hardcore"] = args.hardcore
        e.sync(g, time.time())
        if g["fallen"]:
            e.save(g)
            print("Hardcore • Đội đã ngã xuống. Xem afk --hardcore stats.")
            return
        if cmd is None:
            from afk_sh import ui

            ui.main(g, args)
            return
        if cmd == "collect":
            msg = e.claim(g)
        elif cmd == "equip":
            msg = e.equip_best(g)
        elif cmd == "open":
            if args.count != "all" and (not args.count.isdecimal() or int(args.count) < 1):
                raise SystemExit("count > 0 or all")
            count = e.loot_count(g) if args.count == "all" else int(args.count)
            msg = f"Mở {len(e.open_boxes(g, count))} rương"
        elif cmd == "boss":
            msg = e.challenge(g)
            if g["boss"]:
                a = e.encounter(g)
                msg += f" • {a['duration'] - g['elapsed']:.1f}s"
        elif cmd == "upgrade":
            h = [n.casefold() for n in e.HERO].index(args.hero)
            if h >= e.roster(g):
                raise SystemExit("Chưa mở tướng.")
            msg = e.upgrade(g, h, args.max)
        elif cmd == "expedition":
            if (args.route == "claim") != bool(g["mission"]):
                raise SystemExit("Kiểm tra afk expedition")
            h = next(h for h in range(e.roster(g)) if h not in g["team"])
            msg = progress.act(g, "trip", ["5", "30", "120", "claim"].index(args.route), h)
        e.save(g)
        print(msg)


def run():
    try:
        main()
    except (OSError, KeyError, ValueError, TypeError, IndexError) as err:
        sys.exit(f"AFK.sh: {err}")
