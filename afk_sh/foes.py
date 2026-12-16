"""Named bosses of the daily boss and the dungeons, with their own art.

Each foe has two large idle frames (for tall terminals) and a small sprite. 'e' marks
the eyes. Art faces left, towards the heroes.
"""

FOES = {
    "fire": dict(
        name="Viêm Ma Vương",
        title="Quỷ lửa của vực nham thạch",
        tint=202,
        big=(
            [
                "  ^ ╲▲      ▲╱ ^  ",
                "   ▟██▙▄▄▄▄▟██▙   ",
                "   █▀ e    e ▀█   ",
                "   █   ▄▼▼▄   █   ",
                "  ▄▟█▄▄▄▄▄▄▄▄█▙▄  ",
                " ▐█▌▐▓▓▓▓▓▓▓▓▌▐█▌ ",
                " ^▀ ▐▓▓▓▓▓▓▓▓▌ ▀^ ",
                "    ▐██▌  ▐██▌    ",
                "    ▀▀▀    ▀▀▀    ",
            ],
            [
                " ^  ╲▲      ▲╱  ^ ",
                "   ▟██▙▄▄▄▄▟██▙   ",
                "   █▀ e    e ▀█   ",
                "   █   ▄▼▼▄   █   ",
                "  ▄▟█▄▄▄▄▄▄▄▄█▙▄  ",
                "^▐█▌▐▓▓▓▓▓▓▓▓▌▐█▌^",
                "  ▀ ▐▓▓▓▓▓▓▓▓▌ ▀  ",
                "    ▐██▌  ▐██▌    ",
                "    ▀▀▀    ▀▀▀    ",
            ],
        ),
        small=["╲▲ ^^ ▲╱", "▟█e▼▼e█▙", "▐▓▓▓▓▓▓▌", " ▐▓▓▓▓▌ ", " ▀▀  ▀▀ "],
    ),
    "ice": dict(
        name="Băng Hậu",
        title="Nữ hoàng của vực băng vĩnh cửu",
        tint=153,
        big=(
            [
                "  ✦   ◆ ◇ ◆       ",
                "     ▟▀▀▀▀▀▙      ",
                "     █ e  e █     ",
                "     ▜▄ ▾▾ ▄▛     ",
                "    ▄▟██▓▓██▙▄    ",
                "   ▐▌ ▐▓▓▓▓▌ ▐▌   ",
                "   ◇  ▐▓▓▓▓▌  ◇ ✦ ",
                "     ▟▓▓▓▓▓▓▙     ",
                "    ▀▀▀▀▀▀▀▀▀▀    ",
            ],
            [
                "      ◇ ◆ ◇    ✦  ",
                "     ▟▀▀▀▀▀▙      ",
                "     █ e  e █     ",
                "     ▜▄ ▾▾ ▄▛     ",
                "    ▄▟██▓▓██▙▄    ",
                "   ▐▌ ▐▓▓▓▓▌ ▐▌   ",
                " ✦ ◆  ▐▓▓▓▓▌  ◆   ",
                "     ▟▓▓▓▓▓▓▙     ",
                "    ▀▀▀▀▀▀▀▀▀▀    ",
            ],
        ),
        small=[" ◆ ◇ ◆ ", "▟▀e▾e▀▙", " ▐▓▓▓▌ ", "▐▓▓▓▓▓▌", "▀▀▀▀▀▀▀"],
    ),
    "bolt": dict(
        name="Lôi Thần",
        title="Chúa tể của mây sấm",
        tint=227,
        big=(
            [
                "  ϟ    ▄██▄    ϟ  ",
                "      ▟▀▀▀▀▙      ",
                "  ▄██▄█e  e█      ",
                "  ▀██▀▜▄▀▀▄▛      ",
                "    ║▄▟████▙▄     ",
                "    ╚═█▌████▐█▌   ",
                "       ▐████▌   ϟ ",
                "      ▐█▌  ▐█▌    ",
                "      ▀▀    ▀▀    ",
            ],
            [
                "     ϟ ▄██▄  ϟ    ",
                "      ▟▀▀▀▀▙      ",
                "      █e  e█▄██▄  ",
                "      ▜▄▀▀▄▛▀██▀  ",
                "     ▄▟████▙▄║    ",
                "   ▐█▌████▐█═╝    ",
                " ϟ     ▐████▌     ",
                "      ▐█▌  ▐█▌    ",
                "      ▀▀    ▀▀    ",
            ],
        ),
        small=["ϟ ▄██▄ ϟ", "▄█e▀▀e█", "║▟████▙", "╚▐████▌", " ▀▀  ▀▀"],
    ),
    "holy": dict(
        name="Thiên Kỵ Sa Ngã",
        title="Thiên thần bị trục xuất khỏi tầng mây",
        tint=255,
        big=(
            [
                "╲╲╲    ▄▄▄    ╱╱╱ ",
                " ╲╲╲  ▟▀▀▀▙  ╱╱╱  ",
                "  ╲╲  █e e█  ╱╱   ",
                "   ╲▄▄▜▄▄▄▛▄▄╱    ",
                "     ▐█▓▓▓█▌  †   ",
                "     ▐█▓▓▓█▌  ┃   ",
                "      ▐▓▓▓▌   ┃   ",
                "      ▐▌ ▐▌       ",
                "      ▀▘ ▝▀       ",
            ],
            [
                "       ▄▄▄        ",
                "▁▁▁▁  ▟▀▀▀▙  ▁▁▁▁ ",
                "╲╲╲╲▄ █e e█ ▄╱╱╱╱ ",
                " ╲╲╲╲▄▜▄▄▄▛▄╱╱╱╱  ",
                "     ▐█▓▓▓█▌  †   ",
                "     ▐█▓▓▓█▌  ┃   ",
                "      ▐▓▓▓▌   ┃   ",
                "      ▐▌ ▐▌       ",
                "      ▀▘ ▝▀       ",
            ],
        ),
        small=["╲╲ ▄▄ ╱╱", " ╲█ee█╱ ", "  ▐▓▓▌ †", "  ▐▓▓▌ ┃", "  ▀▘▝▀  "],
    ),
    "rune": dict(
        name="Cự Nhân Rune",
        title="Người khổng lồ khắc rune canh hầm",
        tint=110,
        big=(
            [
                "    ▄▄▄▄▄▄▄▄▄     ",
                "   █▓◈▓▓▓▓▓◈▓█    ",
                "   █▓ e   e ▓█    ",
                "   █▓▓▄▄▄▄▄▓▓█    ",
                " ▟██▙▓▓▓✦▓▓▓▟██▙  ",
                " ███▌▓▓▓▓▓▓▓▐███  ",
                " ▀▀▀ ▐▓▓▓▓▓▌ ▀▀▀  ",
                "     ▐██▌▐██▌     ",
                "     ▀▀▀ ▀▀▀      ",
            ],
            [
                "    ▄▄▄▄▄▄▄▄▄     ",
                "   █▓◆▓▓▓▓▓◆▓█    ",
                "   █▓ e   e ▓█    ",
                "   █▓▓▄▄▄▄▄▓▓█    ",
                " ▟██▙▓▓▓✧▓▓▓▟██▙  ",
                " ███▌▓▓▓▓▓▓▓▐███  ",
                " ▀▀▀ ▐▓▓▓▓▓▌ ▀▀▀  ",
                "     ▐██▌▐██▌     ",
                "     ▀▀▀ ▀▀▀      ",
            ],
        ),
        small=[" ▄▄▄▄▄▄ ", "█◈e▓▓e◈█", "▟█▓✦▓▓█▙", " ▐▓▓▓▓▌ ", " ▀▀  ▀▀ "],
    ),
    "serpent": dict(
        name="Bát Kỳ Xà Vương",
        title="Rắn tám đầu giữ các huy hiệu cổ",
        tint=99,
        big=(
            [
                " ▄e  ▄e  ▄e  ▄e   ",
                " █▀  █▀  █▀  █▀   ",
                "  ╲╲  ╲╲ ╱╱  ╱╱   ",
                "   ╲╲  ██  ╱╱     ",
                " ▄e ╲████╱  e▄    ",
                " ▀█▄▄██████▄▄█▀   ",
                "   ▐████████▌     ",
                "  ≈▀████████▀≈    ",
                " ≈≈≈≈≈≈≈≈≈≈≈≈≈≈   ",
            ],
            [
                "  ▄e  ▄e ▄e  ▄e   ",
                "  █▀  █▀ █▀  █▀   ",
                "   ╲╲ ╲╲ ╱╱ ╱╱    ",
                "    ╲╲  ██ ╱╱     ",
                "▄e  ╲████╱   e▄   ",
                "▀█▄▄▄██████▄▄▄█▀  ",
                "   ▐████████▌     ",
                "   ≈▀██████▀≈     ",
                "≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈   ",
            ],
        ),
        small=["▄e▄e▄e▄e", "╲╲╲██╱╱╱", "e▄████▄e", " ▐████▌ ", "≈≈≈≈≈≈≈≈"],
    ),
}
DAILY = ["holy", "fire", "ice", "bolt"]  # by element seal: Thánh, Lửa, Băng, Sét
DUNGEON = ["rune", "serpent"]  # Hầm Rune, Đền Huy hiệu
WIDTH = 18


def big(key, t, phase=1):
    """(text, colours) rows of a foe's large art at time t."""
    foe = FOES[key]
    frame = foe["big"][int(t * 2.2) % 2]
    blink = t % 3.3 < 0.15
    eye = "─" if blink else "✹" if phase >= 2 else "◉"
    from afk_sh import bigscene

    rows = bigscene.shaded(frame, eye, (foe["tint"], phase >= 2), WIDTH, t, True)
    flare = (214, True) if int(t * 4) % 2 else (229, True)  # flames, sparks and runes flicker
    return [
        (text, [flare if ch in "^ϟ✦✧◈◆◇†" else k for ch, k in zip(text, tints)])
        for text, tints in rows
    ]


def small(key):
    return [r.replace("e", "◉").center(11) for r in FOES[key]["small"]]


def daily_key(g):
    from afk_sh import ascend

    return DAILY[ascend.today_mark(g)[0]]
