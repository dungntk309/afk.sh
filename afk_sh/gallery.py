"""`afk gallery`: every boss, skin and pet in colour, as the game draws them."""

import shutil

from afk_sh import bigscene, config, showcase
from afk_sh import colors as c
from afk_sh import engine as e

T = 0.3  # a fixed moment of the idle animation


def paint(text, tints):
    return c.paint(text, list(tints))


def row_of(blocks, gap=2):
    """Join (text, tints) blocks of equal height side by side."""
    height = max(len(b) for b in blocks)
    out = []
    for y in range(height):
        text, tints = "", []
        for b in blocks:
            width = max(len(t) for t, _ in b)
            t, k = b[y] if y < len(b) else ("", [])
            t = t.ljust(width)
            k = list(k) + [None] * (width - len(k))
            text += t + " " * gap
            tints += k + [None] * gap
        out.append(paint(text.rstrip(), tints[: len(text.rstrip())]))
    return out


def label(text, width, tint):
    text = text[:width].center(width)
    return (text, [tint] * width)


def heading(text):
    return paint(f"  {text}  ", [(c.TITLE, True)] * (len(text) + 4))


def boss_block(zone, t=T):
    from afk_sh import battle_view

    stage = zone * 10 + 10
    tint = battle_view.TINT[zone % len(battle_view.TINT)]  # each beast keeps its colour
    rows = bigscene.beast_rows(zone, t, 0, (tint, True), True, 1)
    crown = e.BOSS_CROWN[9] or "♛"
    top = (" " * 5 + crown * 3).ljust(bigscene.BEAST_W)
    block = [(top, [(221, True)] * len(top)), *rows]
    while len(block) < 9:
        block.append((" " * bigscene.BEAST_W, [None] * bigscene.BEAST_W))
    block.append(label(e.boss_name(stage), bigscene.BEAST_W + 2, (tint, True)))
    block.append(label(e.ZONE[zone], bigscene.BEAST_W + 2, c.DIM))
    block.append(label(f"ải {zone * 10 + 1}–{stage}", bigscene.BEAST_W + 2, c.DIM))
    return block


def portrait(h, skin, rarity, name, tint, sub="", t=T):
    from afk_sh import pixel

    rows = pixel.rows({}, h, 0, skin, t)
    return [*rows, label(name, showcase.W, tint), label(sub, showcase.W, c.DIM)]


def pet_block(k, evolved, t=T):
    rows = showcase.pet(k, evolved, t)
    name = e.EVOLVED[k] if evolved else e.PETS[k]
    tint = showcase.EVO_TINT[k] if evolved else showcase.PET_TINT[k]
    return [*rows, label(name + (" ✦" if evolved else ""), showcase.W, (tint, True))]


PANEL = 40  # width of a skill demo


def skill_panel(h, sid, p):
    """One skill played on a small stage: the hero on the left, its targets on the right."""
    from afk_sh import kits, vfx

    skill = kits.skill(h, sid)
    st = bigscene.Stage(PANEL)
    hero = config.heroes[h]
    from afk_sh import pixel

    st.blit(0, 0, pixel.rows({}, h, 0, None, p, (16, 16), 3 if 0.25 <= p <= 0.6 else 0))
    beast = config.monsters[0]
    count = {"one": 1, "two": 2}.get(skill["target"], 3)
    spots = [(24, 5), (30, 5), (36, 5)][:count]
    for x, y in [(24, 5), (30, 5), (36, 5)]:
        for dy, row in enumerate(beast["sprite"]):
            st.put(y - 1 + dy, x - 2, row, beast.get("color", 180))
    ctx = vfx.Ctx(st, p, (3, 5), spots, [(3, 5)], (19, PANEL - 1), h * 7 + int(sid[1:]))
    for name, params in vfx.SKILLS[skill["name"]]:
        vfx.P[name](ctx, **params)
    rows = [(str(line), list(line.colors)) for line in st.lines()[: vfx.GROUND + 2]]
    rows = [
        (text.ljust(PANEL + 1), tints + [None] * (PANEL + 1 - len(tints))) for text, tints in rows
    ]
    return [*rows, label(f"{hero['name']} · {skill['name']}", PANEL + 1, (c.HERO[h], True))]


def chunks(items, n):
    return [items[i : i + n] for i in range(0, len(items), n)]


def render(width=None, t=T):
    width = width or shutil.get_terminal_size().columns
    out = [heading("BOSS · 10 loài × 10 bậc = 100 boss (ảnh: Chúa Tể của mỗi vùng)"), ""]
    per = max(1, width // (bigscene.BEAST_W + 4))
    for group in chunks([boss_block(z, t) for z in range(10)], per):
        out += row_of(group, 4) + [""]
    from afk_sh import foes

    out.append(heading("BOSS RIÊNG · Boss ngày (theo thứ) và Hầm ngục"))
    where = {
        "fire": "Boss ngày · T2 Lửa",
        "ice": "Boss ngày · T3 Băng",
        "bolt": "Boss ngày · T4 Sét",
        "holy": "Boss ngày · T5 Thánh",
        "rune": "Hầm ngục · Hầm Rune",
        "serpent": "Hầm ngục · Đền Huy hiệu",
    }
    blocks = []
    for key, foe in foes.FOES.items():
        rows = foes.big(key, t)
        tint = (foe["tint"], True)
        blocks.append(
            [
                *rows,
                label(foe["name"], foes.WIDTH + 2, tint),
                label(where[key], foes.WIDTH + 2, c.DIM),
            ]
        )
    for group in chunks(blocks, max(1, width // (foes.WIDTH + 6))):
        out += row_of(group, 4) + [""]
    out.append("  Thứ 6, 7, CN: Boss ngày theo hệ bạn chọn bằng ←→ ở trang Boss ngày.")
    out.append("")
    out.append(heading("BẬC BOSS · số cuối của ải quyết định bậc và đặc tính"))
    for k, title in enumerate(e.BOSS_TITLE):
        tint = e.BOSS_TINT[k] or 250
        crown = e.BOSS_CROWN[k] or "·"
        text = f"  ải x{(k + 1) % 10}  {crown}  {title:<12} {e.boss_trait(k + 1)}"
        out.append(paint(text, [None] * 9 + [(tint, True)] * (len(text) - 9)))
    out.append("")
    from afk_sh import forms, pixel

    out.append(heading("HÌNH THÁI · Hóa Thần khi trùng sinh lần đầu"))
    for h, names in enumerate(forms.NAMES):
        blocks = []
        for n, name in enumerate(names):
            title = e.HERO[h] + (" · Gốc" if not n else f" · Lv{forms.LEVELS[n]}")
            blocks.append(
                [*pixel.rows({}, h, n, None, t), label(title, 24, c.KEY), label(name, 24, c.TITLE)]
            )
        for group in chunks(blocks, max(1, width // 26)):
            out += row_of(group) + [""]
    out.append(heading("SKIN TƯỚNG · mặc định và mọi skin"))
    skins = config.cosmetics["skins"]
    names = ["Thường", "Hiếm", "Siêu hiếm"]
    per = max(1, width // (showcase.W + 2))
    for h, hero in enumerate(config.heroes):
        blocks = [portrait(h, None, -1, hero["name"], (c.HERO[h], True), "mặc định", t)]
        for s in skins:
            if s["hero"] == hero["name"]:
                tint = (showcase.RARITY_TINT[s["rarity"]], True)
                blocks.append(
                    portrait(h, s["id"], s["rarity"], s["name"], tint, names[s["rarity"]], t)
                )
        for group in chunks(blocks, per):
            out += row_of(group) + [""]
    out.append(heading("HIỆU ỨNG CHIÊU · 60 chiêu, mỗi chiêu một hiệu ứng"))
    p = ((t - T) / (FRAMES * STEP) * 2) % 1 if t != T else 0.5
    panels = [skill_panel(h, f"a{n}", p) for h in range(len(config.heroes)) for n in range(6)]
    for group in chunks(panels, max(1, width // (PANEL + 3))):
        out += row_of(group, 2) + [""]
    out.append(heading("THÚ ĐỒNG HÀNH · thường và tiến hóa (Lv10)"))
    blocks = [
        b for k in range(len(e.PETS)) for b in (pet_block(k, False, t), pet_block(k, True, t))
    ]
    for group in chunks(blocks, per):
        out += row_of(group) + [""]
    return out


XTERM = [
    "000000", "800000", "008000", "808000", "000080", "800080", "008080", "c0c0c0",
    "808080", "ff0000", "00ff00", "ffff00", "0000ff", "ff00ff", "00ffff", "ffffff",
]  # fmt: skip


def xterm(n):
    """Hex colour of a 256-colour terminal index."""
    if n < 16:
        return XTERM[n]
    if n < 232:
        n -= 16
        steps = [0, 95, 135, 175, 215, 255]
        return "".join(f"{steps[v]:02x}" for v in (n // 36, n // 6 % 6, n % 6))
    v = 8 + 10 * (n - 232)
    return f"{v:02x}" * 3


def ansi_style(sequence, colour, bg):
    """Decode the SGR sequences emitted by colors.paint, including paired half blocks."""
    codes = iter(sequence.split(";"))
    bold = False
    for code in codes:
        if code in ("0", ""):
            colour, bg, bold = None, None, False
        elif code == "1":
            bold = True
        elif code == "49":
            bg = None
        elif code in ("38", "48") and next(codes, None) == "5":
            tint = xterm(int(next(codes)))
            if code == "38":
                colour = tint
            else:
                bg = tint
    return colour, bold, bg


def to_html(lines):
    """ANSI lines → the inner HTML of one <pre>."""
    import html as escape
    import re

    out = []
    for line in lines:
        parts, colour, bold, bg = [], None, False, None
        for chunk in re.split(r"(\x1b\[[0-9;]*m)", line):
            if chunk.startswith("\x1b["):
                colour, bold, bg = ansi_style(chunk[2:-1], colour, bg)
                continue
            if not chunk:
                continue
            style = (f"color:#{colour};" if colour else "") + ("font-weight:bold;" if bold else "")
            if bg:
                style += f"background-color:#{bg};"
            text = escape.escape(chunk)
            parts.append(f'<span style="{style}">{text}</span>' if style else text)
        out.append("".join(parts))
    return "\n".join(out)


FRAMES = 18
STEP = 0.18  # seconds of game time between frames, also the playback interval


def html(frames):
    """A dark page that plays the rendered frames like a GIF."""
    if frames and isinstance(frames[0], str):
        frames = [frames]
    pres = "".join(
        f'<pre class="f"{"" if n == 0 else " hidden"}>{to_html(lines)}</pre>'
        for n, lines in enumerate(frames)
    )
    script = (
        "<script>const f=document.querySelectorAll('pre.f');let i=0;"
        f"setInterval(()=>{{f[i].hidden=true;i=(i+1)%f.length;f[i].hidden=false}},{int(STEP * 1000)});"
        "</script>"
    )
    return (
        "<!DOCTYPE html><html lang=vi><meta charset=utf-8><title>AFK.sh · Gallery</title>"
        "<style>body{background:#0d0d12;color:#ccc;margin:24px}"
        "pre{font:14px/1.12 Menlo,Consolas,monospace;margin:0}</style>"
        f"{pres}{script}</html>"
    )


def main(path=None):
    if path:
        from pathlib import Path

        frames = [render(130, T + n * STEP) for n in range(FRAMES)]
        Path(path).write_text(html(frames), encoding="utf8")
        print(f"Đã ghi {path} · mở bằng trình duyệt")
        return
    print("\n".join(render()))
