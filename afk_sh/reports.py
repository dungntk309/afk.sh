from afk_sh.arena import ELEMENTS


def bucket(minute):
    return dict(
        minute=minute,
        seconds=0,
        wins=0,
        fights=0,
        damage={},
        taken={},
        healing={},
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
        reflected_by = None
        for idx, v, mark in f.hits:
            if idx < 3 and v < 0:
                reflected_by = idx
                hurt = str(a["team"][idx].hero)
                amounts = row.setdefault("taken", {})
                amounts[hurt] = amounts.get(hurt, 0) - v
            if idx >= 3 and v < 0:
                actor = f.actor if 0 <= f.actor < 3 else reflected_by
                if actor is None:
                    continue
                k = str(a["team"][actor].hero)
                row["damage"][k] = row["damage"].get(k, 0) - v
                row["hits"] += 1
                row["crit"] += int(mark == "!")
            if v > 0 and idx < 3:
                row["heal"] += v
                source = str(a["team"][f.actor if 0 <= f.actor < 3 else idx].hero)
                amounts = row.setdefault("healing", {})
                amounts[source] = amounts.get(source, 0) + v


def summary(g):
    total = bucket(0)
    for r in g["analytics"]:
        for k, v in r.items():
            if k in ("damage", "taken", "healing"):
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
            + f"  {v / max(1, dmg):.1%}  {v / t:.1f} DPS"
            for h, v in sorted(r["damage"].items(), key=lambda pair: -pair[1])
        ],
        *[
            f"{names[int(h)]:7}  Nhận {r['taken'].get(h, 0):,} ST · Hồi {r['healing'].get(h, 0):,} HP"
            for h in sorted(set(r["taken"]) | set(r["healing"]))
        ],
        "Vàng / 1 phút  " + " ".join(str(row["gold"]) for row in g["analytics"][-7:]),
    ]


def defeat(a, stage, name, trait):
    """What went wrong in a lost boss fight, and what to raise next time."""
    team = a["team"]
    first = a["frames"][0]
    dealt = [0, 0, 0]
    taken = [0, 0, 0]
    healed = [0, 0, 0]
    died = [None, None, None]
    trait_damage = 0
    resisted = a.get("resist", 0)
    for f in a["frames"][1:]:
        for idx, v, _mark in f.hits:
            if idx >= 3 and v < 0 and f.actor < 3:
                dealt[f.actor] -= v
            elif idx < 3 and v < 0:
                taken[idx] -= v
                if f.skill == "Thiêu đốt" or f.actor < 3:
                    trait_damage -= v
            elif idx < 3 and v > 0:
                healed[idx] += v
        for i in range(3):
            if team[i].hp and died[i] is None and not f.hp[i]:
                died[i] = f.at
    left = sum(a["frames"][-1].mobs) / max(1, sum(first.mobs))
    total = sum(team[i].hp for i in range(3))
    tips = []
    if a["reason"] == "Hết giờ" or left > 0.5:
        tips.append("Thiếu sát thương: tăng ATK, chí mạng, ST boss, xuyên giáp")
    early = [t for t in died if t is not None and t < a["duration"] / 2]
    if early:
        tips.append("Chết sớm: tăng HP, giảm ST, né, chặn đòn; xếp tank (Bram) vào đội")
    if trait_damage > total * 0.3:
        tips.append("Đặc tính boss gây nhiều ST: tăng kháng hiệu ứng")
    if "Cổ đại" in trait:
        tips.append("Boss Cổ đại có giáp dày: tăng xuyên giáp")
    if "Huyết nguyệt" in trait:
        tips.append("Boss hút máu: dồn ST nhanh (chí mạng, chiêu)")
    if "Bóng ma" in trait:
        tips.append("Boss né đòn: tướng đánh nhanh, nhiều đòn")
    clash = [i for i in range(3) if team[i].hp and team[i].element == resisted]
    if resisted and clash:
        tips.append(f"Boss kháng hệ {ELEMENTS[resisted]}: đổi tướng khác hệ")
    if not tips:
        tips.append("Suýt thắng: nâng cấp thêm một chút")
    return dict(
        stage=stage,
        name=name,
        trait=trait,
        reason=a["reason"],
        left=round(left * 100),
        at=round(a["duration"], 1),
        heroes=[
            [team[i].hero, dealt[i], taken[i], healed[i], died[i]] for i in range(3) if team[i].hp
        ],
        tips=tips,
    )
