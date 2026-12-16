"""Shared stage dressing. Only read the timeline, never change battle outcomes."""

from afk_sh import colors as c
from afk_sh import engine as e

# distant outline, drifting particle, ground, dim foreground ink
LAND = [
    ("╭──╮", "˙", "₋˄₋", 66),
    ("╱╲╱╲", "·", "╱▔╲", 95),
    ("♠ ♠", "⁕", "ˎ˄ˏ", 65),
    ("⋆ ˚", "✧", "≈∿≈", 67),
    ("╥╦╥", "▪", "┴─┴", 60),
    ("☾  ˚", "✧", "∿∿", 61),
    ("◢◣", "❄", "▁▔▁", 67),
    ("╭∩╮", "˚", "∿", 66),
    ("◇ ◇", "·", "└─┘", 96),
    ("◐", "✦", "▂▃▁", 95),
]
COMBOS = {
    "Sốc nhiệt": "Lửa + Băng · ×1,35 ST",
    "Phá giáp": "Lửa + Sét · xuyên 20 giáp",
    "Tê cóng": "Băng + Sét · hoãn 0,4s",
}


def ground(put, width, zone, t, quality, floor):
    if quality == "low":
        return
    outline, fleck, base, color = LAND[zone % len(LAND)]
    for x in range(1, width - 3, 5):
        put(floor, x, base if x % 3 == 0 else "▁▁", color if x % 3 == 0 else 238)
    for x in range(width // 2 - 7, width - 4, 19):
        put(floor - 2 - x % 2, x, outline, 238)
    if quality == "ultra":
        for i in range(width // 8):
            y = 1 + (i * 7 + int(t * 3)) % (floor - 1)
            put(y, (i * 29 + int(t * 2)) % width, fleck, color)


def cue(g, a, recent):
    t = g["elapsed"]
    for f in reversed(recent):
        if t - f.at > 0.65:
            break
        for i, n, mark in f.hits:
            if mark == "♥":
                return f"♥ Hộ chủ +{n}", c.GOOD
    if g["boss"]:
        for event in a["frames"][len(recent) :]:
            if event.at - t > 1.1:
                break
            if event.actor >= 3 and event.skill:
                return f"⚠ {event.skill} · {event.at - t:.1f}s", c.BAD
        if t < 0.42:
            if g.get("_foe"):
                from afk_sh.foes import FOES

                return "♛ " + FOES[g["_foe"]]["name"], c.TITLE
            return "♛ " + e.boss_name(g["stage"]), c.TITLE
        for i in range(len(recent) - 1, 0, -1):
            if t - recent[i].at > 0.7:
                break
            if recent[i].phase > recent[i - 1].phase:
                return f"◆ GIAI ĐOẠN {recent[i].phase} ◆", c.BAD
    for event in reversed(recent):
        if t - event.at > 0.65:
            break
        if event.skill and 0 <= event.actor < 3:
            h = a["team"][event.actor].hero
            if event.skill in COMBOS:
                return "✦ " + event.skill, c.TITLE
            return event.skill, c.HERO[h]
    return "", c.DIM


def companion(put, g, recent, x, floor, t):
    from afk_sh.showcase import PET_TINT

    k = g.get("pet", -1)
    if k < 0 or not g["pets"][k]:
        return
    tint = PET_TINT[k]
    rows = e.pet_look(g, k)
    # Use the same collection bonus as the stat sheet. The pulse is cosmetic.
    hit = next(
        (
            i
            for f in reversed(recent[-4:])
            if g["elapsed"] - f.at < 0.45
            for i, n, _ in f.hits
            if i < 3 and n < 0
        ),
        None,
    )
    resting = hit is None and not g["boss"] and t % 8 > 6.4
    hop = 1 if hit is not None else int(not resting and t * 4 % 4 < 1)
    if resting:
        rows = [s.translate(str.maketrans("o•◕◉", "────")) for s in rows]
    elif hit is None:
        x += int(t * 3) % 2
    for y, row in enumerate(rows):
        put(floor - 2 - hop + y, x, row, (tint, True))
    if hit is not None:
        aid = any(mark == "♥" for f in recent[-4:] for _, _, mark in f.hits)
        put(floor - 4, x, "♥ Hộ chủ" if aid else "!", (c.GOOD if aid else tint, True))
    elif resting:
        put(floor - 3, x + 4, "zZ", c.DIM)
    else:
        put(floor, x + 2, "ˎˏ" if int(t * 5) % 2 else "ˏˎ", tint)


def dissolve(put, y, x, age):
    for i, sign in enumerate("·✧✦✧·"):
        dx = round((i - 2) * (1 + age * 4))
        put(y - int(age * (4 + i % 2)), x + dx, sign if age < 0.24 else "·", 221)


# Distant landmarks occupy the free strip between the two sides.
HORIZON = [
    ("     ◌", "   ╭──╮", " ╭─╯  ╰─╮", "╱   ╱╲  ╰"),
    ("  ╲   ╱", "   ╲ ╱", "    ╳", "  ╱ ▾ ╲"),
    ("  ♠   ♠", " ▟█▙ ▟█▙", "▟███▙▟█▙", "  ║   ║"),
    ("     ✦", "  ·    ˚", "  ──≈──", "≈≋≈──≈≋≈"),
    ("   ╥╥╥", "   ║┊║", "  ▟█ █▙", " ▟█   █▙"),
    ("   ☾", "      ˙", "  ╱▔╲", "≈╱   ╲≈≈"),
    ("    ◢◣", " ◢◣◢██◣", "◢██◣░▒▓◣", "▒░▓▓░░▒▒▓"),
    ("   ╭─╮", " ╭─╯ ╰╮", "╭╯    ╰─╮", "╰───────╯"),
    ("    ◇", "  ◇ ║ ◇", "  ║ ║ ║", " ─╨─╨─╨─"),
    ("   ▄▄▄", "  ▐ ◐ ▌", "   ▀▀▀", " ──╱╲──"),
]


def landmark(put, x, zone, t, floor=10):
    for i, row in enumerate(HORIZON[zone % len(HORIZON)]):
        put(floor - 4 + i, x, row, (LAND[zone % 10][3] if i == 0 else 241 - i))
