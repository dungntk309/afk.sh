"""An expedition within the ruins. Its party, health and local currency live only in the run."""

import random

from afk_sh import arena
from afk_sh import engine as e

NODES = ["Cửa đá", "Ngã rẽ", "Thương nhân", "Di vật", "Suối cổ", "Người canh cổng"]
EVENTS = [
    ("Bàn thờ sấm", "Tốc đánh +30%", "speed", 1.3),
    ("Mặt nạ đá", "Giảm sát thương +20 điểm", "guard", 20),
    ("Móng rồng", "Sát thương boss +40%", "boss", 40),
]


def start(g, team):
    g["ruin_runs"] += 1
    g["dungeon"] = dict(
        node=0,
        stage=max(1, g["record"]),
        party=team,
        hp=[u.hp for u in team],
        tokens=0,
        relics=[],
        buffs=[],
        event=random.Random(g["seed"] + g["ruin_runs"]).randrange(len(EVENTS)),
    )
    return "Đội và HP được giữ suốt hành trình"


def party(d):
    return tuple(arena.revive_unit(u) for u in d["party"])


def options(d):
    n = d["node"]
    event, bonus, *_ = EVENTS[d["event"]]
    names = [f"{e.HERO[u.hero]} {v}/{u.hp}" for u, v in zip(party(d), d["hp"]) if u.hp]
    choices = [
        ["Vào cổng · đánh quái"],
        ["Đường rừng · quái, 1 đồng", "Hầm sâu · boss, 3 đồng"],
        ["Mua bùa +20% ATK · 1 đồng", "Mua ấn +45% ATK · 3 đồng", "Giữ tiền tới suối"],
        [event + " · " + bonus, "Đổi di vật lấy 2 đồng"],
        ["Nghỉ · hồi 35% HP", "Hồi đầy và hồi sinh · 2 đồng", "Tăng 25% ATK, bỏ hồi máu"],
        ["Đánh " + e.boss_name(d["stage"] + 6)],
    ][n]
    route = " → ".join(("[" + name + "]" if i == n else name) for i, name in enumerate(NODES))
    return choices, [
        " · ".join(names),
        f"{d['tokens']} đồng trong lượt · " + (", ".join(d["relics"]) or "Chưa có di vật"),
        route,
        "Giữ HP giữa phòng. Thua mất di vật và tiền trong lượt. Thắng nhận 1 rương Thiên.",
        e.boss_trait(d["stage"] + 6) if n == 5 else "Esc tạm dừng, vào lại để tiếp tục.",
    ]


def act(g, j, battles):
    d = g["dungeon"]
    n = d["node"]
    team = party(d)
    if j not in range(len(options(d)[0])):
        return "Hãy chọn lại"
    if n in (0, 1, 5):
        boss = n == 5 or (n == 1 and j == 1)
        s = d["stage"] + n + 1
        a = arena.fight(team, s, boss, n, start_hp=tuple(d["hp"]))
        if battles is not None:
            battles.append(("Di tích · " + NODES[n], s, boss, a))
        if not a["win"]:
            g["dungeon"] = None
            return "Đội đã gục · Kết thúc hành trình"
        d["hp"] = list(a["frames"][-1].hp)
        if n == 5:
            g["dungeon"] = None
            e.chest(g, s, 4, boss=True)
            return f"+1 rương Thiên cấp {s}"
        if n == 1:
            d["tokens"] = 3 if j else 1
    elif n == 4 and j < 2:
        if j and d["tokens"] < 2:
            return "Thiếu 2 đồng · Có thể nghỉ miễn phí"
        d["tokens"] -= 2 * j
        d["hp"] = [
            u.hp if j else min(u.hp, v + round(u.hp * 0.35)) if v else 0
            for u, v in zip(team, d["hp"])
        ]
    elif n == 3 and j == 1:
        d["tokens"] += 2
    elif not (n == 2 and j == 2):
        if n == 3:
            name, _, key, m = EVENTS[d["event"]]
        else:
            price = (1, 3, 0)[j]
            if price > d["tokens"]:
                return f"Cần {price} đồng trong lượt"
            d["tokens"] -= price
            key = "atk"
            m = (1.2, 1.45, 1.25)[j]
            name = ("Bùa", "Ngọc bội", "Lửa trại")[j]
        d["relics"].append(name)

        def improve(u):
            value = getattr(u, key)
            if key == "guard":
                value = min(75, value + m)
            else:
                value = value * m if key == "speed" else round(value * m)
            return u._replace(**{key: value})

        d["party"] = tuple(improve(u) if u.hp else u for u in team)
    d["node"] += 1
    return "Tiếp theo · " + NODES[d["node"]]
