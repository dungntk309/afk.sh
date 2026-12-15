from afk_sh.arena import kit


def bucket(minute):
    return dict(
        minute=minute,
        seconds=0,
        wins=0,
        fights=0,
        damage={},
        heal=0,
        crit=0,
        hits=0,
        gold=0,
        xp=0,
        boxes=0,
    )


def record(g, a, s):
    g["minutes"] += a["duration"] / 60
    minute = int(g["minutes"])
    rows = g["analytics"]
    if not rows or rows[-1]["minute"] != minute:
        rows.append(bucket(minute))
        del rows[:-30]
    row = rows[-1]
    row["seconds"] += a["duration"]
    row["fights"] += 1
    row["wins"] += int(a["win"])
    if a["win"]:
        key = str((s - 1) // 10)
        g["codex"][key] = g["codex"].get(key, 0) + len(a["frames"][0].mobs)
    for f in a["frames"]:
        for idx, v, mark in f.hits:
            if idx >= 3 and v < 0:
                k = str(
                    a["team"][
                        f.actor
                        if f.actor < 3
                        else next(i for i, u in enumerate(a["team"]) if kit(u) == 0)
                    ].hero
                )
                row["damage"][k] = row["damage"].get(k, 0) - v
                row["hits"] += 1
                row["crit"] += int(mark == "!")
            if v > 0:
                row["heal"] += v


def summary(g):
    total = bucket(0)
    for r in g["analytics"]:
        for k, v in r.items():
            if k == "damage":
                for h, n in v.items():
                    total[k][h] = total[k].get(h, 0) + n
            elif k != "minute":
                total[k] += v
    return total


def lines(g, names):
    r = summary(g)
    t = max(0.1, r["seconds"])
    dmg = sum(r["damage"].values())
    return [
        f"Trong {int(t)}s gần nhất • {r['fights']} trận",
        f"DPS {dmg / t:.1f}   Hồi {r['heal']}   Crit {r['crit'] / max(1, r['hits']):.1%}   Thắng {r['wins'] / max(1, r['fights']):.1%}",
        f"Mỗi giờ  {r['gold'] * 3600 / t:,.0f}G   {r['xp'] * 3600 / t:,.0f} EXP   {r['boxes'] * 3600 / t:.1f} rương",
        *[
            f"{names[int(h)]:7}  "
            + ("━" * round(22 * v / max(1, dmg))).ljust(22)
            + f"  {v / max(1, dmg):.1%}"
            for h, v in sorted(r["damage"].items(), key=lambda pair: -pair[1])
        ],
        "Vàng / 1 phút  " + " ".join(str(row["gold"]) for row in g["analytics"][-7:]),
    ]
