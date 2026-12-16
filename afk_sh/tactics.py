"""Optional party orders and permanent branches. Defaults preserve existing builds."""

from afk_sh import kits

ROWS = ["Tự động", "Hàng trước", "Hàng sau"]
RULES = [
    "Luân phiên",
    "Ưu tiên khi sẵn sàng",
    "Khi đồng đội ≤50% HP",
    "Khi địch ≤40% HP",
    "Chỉ đấu boss",
]
BRANCHES = [
    ("Săn đuổi", "ST boss", 5, "boss", "Đòn kết liễu +20% ST khi địch ≤30% HP", "execute", 20),
    ("Hộ vệ", "giảm ST", 2, "guard", "Hồi 25% HP khi nhận đòn chí tử đầu tiên", "undying", 25),
    ("Nhịp độ", "tốc đánh", 3, "speed", "Nhận thêm 20% năng lượng", "focus", 20),
]


def orders(g, h):
    return g.get("orders", {}).get(str(h), {})


def options(g, h):
    from afk_sh import engine as e

    order = orders(g, h)
    opts = ["Vị trí · " + ROWS[order.get("row", 0)]]
    for sid in kits.state(g, h)["act"]:
        opts.append(kits.skill(h, sid)["name"] + " · " + RULES[order.get(sid, 0)])
    return (
        "Chiến thuật · " + e.HERO[h],
        opts,
        [
            "← → đổi tướng · Enter đổi lựa chọn. Áp dụng từ trận sau.",
            "Địch thường nhắm hàng trước. Khiêu khích và đòn xuyên hàng có thể đổi mục tiêu.",
            "Khi đủ năng lượng, chiêu đúng điều kiện được ưu tiên theo thứ tự lắp. Các chiêu luân phiên dùng sau.",
            "Hai hệ khác nhau trong 2 giây trên cùng mục tiêu gây cộng hưởng. Lửa + Băng tăng 35% ST, Lửa + Sét xuyên 20 giáp, Băng + Sét làm chậm.",
            "Bộ 4 món · Sao băng +25% ST khi địch ≤30% HP. Rễ cổ giảm 10% ST cho đồng đội. Gió lốc +25% năng lượng.",
        ],
    )


def change(g, h, j):
    order = g["orders"].setdefault(str(h), {})
    key = kits.state(g, h)["act"][j - 1] if j else "row"
    labels = RULES if j else ROWS
    order[key] = (order.get(key, 0) + 1) % len(labels)
    return labels[order[key]]


def skill_pick(u, policy, rotation, ready, tick, hp, team, mobs, maximum, boss):
    for idx in range(len(u.acts)):
        rule = policy.get(f"rule{idx}", 0)
        if ready[idx] > tick or not rule:
            continue
        if (
            rule == 1
            or (rule == 2 and any(0 < x <= ally.hp * 0.5 for x, ally in zip(hp, team)))
            or (rule == 3 and any(0 < x <= cap * 0.4 for x, cap in zip(mobs, maximum)))
            or (rule == 4 and boss)
        ):
            return idx
    for n in range(len(u.acts)):
        idx = (rotation + n) % len(u.acts)
        if not policy.get(f"rule{idx}") and ready[idx] <= tick:
            return idx
    return None


def tree(g):
    ranks = g["legacy"]
    free = g["souls"] - sum(ranks)
    opts = [
        f"{b[0]} {n}/4 · " + (f"+{b[2]}% {b[1]}" if n < 3 else b[4])
        for b, n in zip(BRANCHES, ranks)
    ]
    return (
        f"Cây hồn · {free}/{g['souls']} điểm trống",
        opts + ["Hoàn điểm miễn phí"],
        [
            "Mỗi hồn cho 1 điểm. Phân bổ không làm mất thưởng gốc +5% ATK, HP và vàng.",
            "Ba bậc đầu cộng dồn. Bậc 4 mở hiệu ứng riêng cho toàn đội.",
            *[
                f"{b[0]} · +{min(3, n) * b[2]}% {b[1]} · "
                + ("Đã mở " if n == 4 else "Bậc 4 · ")
                + b[4]
                for b, n in zip(BRANCHES, ranks)
            ],
            "Chuyển sinh từ ải 20 để nhận thêm hồn.",
        ],
    )


def invest(g, j):
    ranks = g["legacy"]
    if j == len(ranks):
        ranks[:] = [0] * len(ranks)
        return "Đã hoàn điểm"
    if ranks[j] >= 4:
        return "Nhánh đã tối đa"
    if sum(ranks) >= g["souls"]:
        return "Hết điểm · Chuyển sinh hoặc hoàn điểm"
    ranks[j] += 1
    return f"{BRANCHES[j][0]} · bậc {ranks[j]}"


def apply(g, h, sets, mods, perks):
    order = orders(g, h)
    if order.get("row"):
        perks["row"] = order["row"]
    active = [sid for sid in kits.state(g, h)["act"] if kits.level(g, h, sid)]
    for idx, sid in enumerate(active):
        if order.get(sid):
            perks[f"rule{idx}"] = order[sid]
    for b, n in zip(BRANCHES, g.get("legacy", ())):
        mods[b[3]] += b[2] * min(n, 3)
        if n >= 4:
            perks[b[5]] = perks.get(b[5], 0) + b[6]
    for n, (key, value) in zip(sets, [("execute", 25), ("guardian", 10), ("focus", 25)]):
        if n >= 4:
            perks[key] = perks.get(key, 0) + value
