"""Battle effects for the large scene: every active skill has its own recipe.

A recipe is a list of primitives with their glyphs and colours. Primitives are drawn
from the event time: p runs 0 → 1 over DURATION seconds of battle time. Positions are
deterministic so replays look identical.
"""

import math

DURATION = 0.7
TOP, GROUND = 1, 10  # rows of the stage the effects may use

FIRE = [226, 214, 202, 196]
ICE = [231, 195, 153, 117]
BOLT = [231, 229, 227, 221]
HOLY = [231, 230, 229, 222]
NATURE = [157, 120, 114, 71]
POISON = [156, 120, 77, 64]
SHADOW = [183, 141, 98, 54]
BLOOD = [210, 203, 160, 124]
STEEL = [255, 252, 248, 244]
GOLD = [230, 222, 220, 178]
ARCANE = [225, 219, 177, 135]
DRAGON = [220, 208, 202, 160]


def tone(palette, k):
    return (palette[max(0, min(len(palette) - 1, k))], True)


class Ctx:
    def __init__(self, st, p, caster, targets, allies, area, seed):
        self.st, self.p, self.caster, self.targets = st, p, caster, targets
        self.allies, self.area, self.seed = allies, area, seed

    def put(self, y, x, text, tint):
        if TOP - 1 <= y <= GROUND + 1:
            self.st.put(y, x, text, tint)

    def r(self, k):
        """Deterministic pseudo-random 0..1 for particle k."""
        return ((self.seed * 7919 + k * 104729) % 9973) / 9973


# ------------------------------------------------------------------ primitives
def projectile(cx, glyph="◉", trail="≈", palette=FIRE, until=0.55):
    """Something flies from the caster to each target, leaving a trail."""
    if cx.p > until:
        return
    share = cx.p / until
    sx, sy = cx.caster
    for tx, ty in cx.targets:
        x = round(sx + (tx - sx) * share)
        y = round(sy + (ty - sy) * share)
        for k in range(1, 4):
            cx.put(y, x - k * len(trail), trail, tone(palette, k))
        cx.put(y, x, glyph, tone(palette, 0))


def burst(cx, ring="✹*·", palette=FIRE, start=0.4, size=3):
    """An explosion that grows and fades at every target."""
    if cx.p < start:
        return
    share = (cx.p - start) / (1 - start)
    radius = 1 + int(share * size)
    for tx, ty in cx.targets:
        cx.put(ty, tx, ring[0], tone(palette, 0))
        for k in range(8):
            dx, dy = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)][k]
            glyph = ring[min(len(ring) - 1, 1 + int(share * 2))]
            cx.put(ty + dy * radius // 2, tx + dx * radius, glyph, tone(palette, 1 + int(share * 2)))


def rain(cx, glyphs="'", palette=FIRE, slant=0, density=10, over="area"):
    """Particles fall over the foes (or over the allies)."""
    x0, x1 = cx.area if over == "area" else (min(a[0] for a in cx.allies) - 6, max(a[0] for a in cx.allies) + 6)
    for k in range(density):
        x = round(x0 + cx.r(k) * (x1 - x0))
        y = TOP + int((cx.p * 1.6 + cx.r(k + 50)) * (GROUND - TOP)) % (GROUND - TOP + 1)
        cx.put(y, x + round(slant * y), glyphs[k % len(glyphs)], tone(palette, k % len(palette)))


def pillar(cx, glyph="┃", cap="✦", palette=HOLY, on="targets"):
    """A column of light from the sky down to each target."""
    if cx.p > 0.85:
        return
    spots = cx.targets if on == "targets" else cx.allies
    reach = int(min(1, cx.p * 2.5) * (GROUND - TOP))
    for tx, ty in spots:
        for y in range(TOP, TOP + reach):
            cx.put(y, tx, glyph, tone(palette, 1 + (y % 2)))
        cx.put(TOP + reach, tx, cap, tone(palette, 0))


def bolt(cx, palette=BOLT, cap="ϟ"):
    """A zigzag strike from the sky to each target, flickering."""
    if cx.p > 0.6 or int(cx.p * 20) % 3 == 2:
        return
    for n, (tx, ty) in enumerate(cx.targets):
        x = tx + 2
        for y in range(TOP, ty + 1):
            x += -1 if (y + n) % 2 else 1
            cx.put(y, x, "╲" if (y + n) % 2 else "╱", tone(palette, y % 3))
        cx.put(ty, tx, cap, tone(palette, 0))


def chain(cx, palette=BOLT, glyph="ϟ"):
    """Lightning jumps from target to target, one hop at a time."""
    hops = [cx.caster, *cx.targets]
    shown = min(len(hops) - 1, int(cx.p * 1.5 * len(hops)))
    for k in range(shown):
        (ax, ay), (bx, by) = hops[k], hops[k + 1]
        steps = max(1, abs(bx - ax))
        for s in range(0, steps, 2):
            x = ax + (bx - ax) * s // steps
            y = ay + (by - ay) * s // steps + (1 if s % 4 else -1)
            cx.put(y, x, "~" if s % 4 else glyph, tone(palette, s % 3))


def slashes(cx, glyphs="╲╱─", palette=STEEL, count=3, size=3):
    """Cuts appear one after another over each target."""
    shown = min(count, 1 + int(cx.p * count * 1.4))
    for tx, ty in cx.targets:
        for k in range(shown):
            g = glyphs[k % len(glyphs)]
            for d in range(-size // 2, size // 2 + 1):
                if g == "╲":
                    cx.put(ty + d, tx + d * 2 + k - 1, "╲", tone(palette, abs(d)))
                elif g == "╱":
                    cx.put(ty + d, tx - d * 2 + k - 1, "╱", tone(palette, abs(d)))
                else:
                    cx.put(ty + k - 1, tx + d * 2, "─", tone(palette, abs(d)))


def beam(cx, glyph="═", head="►", palette=BOLT, row=0):
    """A straight beam from the caster across the field."""
    if cx.p > 0.75:
        return
    sx, sy = cx.caster
    end = cx.area[1] if cx.p > 0.3 else sx + int((cx.area[1] - sx) * cx.p / 0.3)
    for x in range(sx + 2, end):
        cx.put(sy + row, x, glyph, tone(palette, (x // 2) % 3))
    cx.put(sy + row, end, head, tone(palette, 0))


def wave(cx, glyph="≋", palette=SHADOW, rows=(3, 8), reverse=False):
    """A wall sweeping across the foes (or from the foes to the heroes)."""
    x0, x1 = cx.area
    if reverse:
        x0, x1 = x1, min(a[0] for a in cx.allies) - 4
    x = round(x0 + (x1 - x0) * cx.p)
    for y in range(rows[0], rows[1] + 1):
        for d in range(3):
            cx.put(y, x - d * (1 if x1 > x0 else -1), glyph, tone(palette, d))


def guard(cx, left="(", right=")", palette=ICE, top="⌒"):
    """A shell around every ally."""
    if cx.p > 0.9:
        return
    for ax, _ in cx.allies:
        for y in range(2, 9):
            cx.put(y, ax - 8, left, tone(palette, 1 + y % 2))
            cx.put(y, ax + 8, right, tone(palette, 1 + y % 2))
        cx.put(1, ax - 2, top * 5, tone(palette, 0))


def rise(cx, glyphs="+", palette=NATURE, on="allies", count=6):
    """Particles float up from allies (heal, buff) or from targets."""
    spots = cx.allies if on == "allies" else cx.targets
    for n, (ax, ay) in enumerate(spots):
        for k in range(count):
            x = ax - 6 + int(cx.r(n * 10 + k) * 12)
            y = GROUND - 1 - int((cx.p + cx.r(k + 30) * 0.5) * 9) % 9
            cx.put(y, x, glyphs[k % len(glyphs)], tone(palette, k % len(palette)))


def cloud(cx, glyphs="∴∵", palette=POISON, spread=5):
    """A drifting cloud over each target."""
    for n, (tx, ty) in enumerate(cx.targets):
        for k in range(10):
            dx = int((cx.r(n * 20 + k) - 0.5) * spread * 2 + cx.p * 2)
            dy = int((cx.r(n * 20 + k + 9) - 0.5) * 4 - cx.p * 2)
            cx.put(ty + dy, tx + dx, glyphs[k % len(glyphs)], tone(palette, k % 4))


def vortex(cx, palette=ARCANE, core="@"):
    """A spiral at the middle of the foes; particles are pulled in."""
    x0, x1 = cx.area
    mx, my = (x0 + x1) // 2, 5
    cx.put(my, mx, core, tone(palette, 0))
    for k in range(14):
        ang = k * 0.9 + cx.p * 9
        dist = (1 - ((cx.p + cx.r(k)) % 1)) * 9
        x = mx + round(math.cos(ang) * dist * 2)
        y = my + round(math.sin(ang) * dist * 0.5)
        cx.put(y, x, "·∘°"[k % 3], tone(palette, 1 + k % 3))


def drain(cx, glyph="•", palette=BLOOD):
    """Motes stream from each target back to the caster."""
    sx, sy = cx.caster
    for n, (tx, ty) in enumerate(cx.targets):
        for k in range(5):
            share = (cx.p * 1.5 + k * 0.2) % 1
            x = round(tx + (sx - tx) * share)
            y = round(ty + (sy - ty) * share + (1 if k % 2 else -1))
            cx.put(y, x, glyph, tone(palette, k % 4))


def cage(cx, palette=ICE, box="╔═╗║╚╝", fill=""):
    """A frame (ice block, target reticle) around every target."""
    if cx.p > 0.9:
        return
    tl, h, tr, v, bl, br = box
    for tx, ty in cx.targets:
        cx.put(ty - 3, tx - 5, tl + h * 9 + tr, tone(palette, 1))
        cx.put(ty + 3, tx - 5, bl + h * 9 + br, tone(palette, 2))
        for y in range(ty - 2, ty + 3):
            cx.put(y, tx - 5, v, tone(palette, 1))
            cx.put(y, tx + 5, v, tone(palette, 2))
            if fill and (y + int(cx.p * 6)) % 2:
                cx.put(y, tx - 3, fill * 7, tone(palette, 3))


def spikes(cx, glyph="▲", palette=NATURE, stem="┃"):
    """Spikes (vines, bones, rock) burst up from the ground under each target."""
    height = int(min(1, cx.p * 3) * 5) if cx.p < 0.7 else int((1 - cx.p) / 0.3 * 5)
    for n, (tx, _) in enumerate(cx.targets):
        for dx in (-3, 0, 3):
            top = GROUND - height + (dx != 0)
            for y in range(top + 1, GROUND + 1):
                cx.put(y, tx + dx, stem, tone(palette, 2))
            cx.put(top, tx + dx, glyph, tone(palette, 0))


def cone(cx, glyphs="≈~", palette=DRAGON):
    """A breath that widens as it crosses the field."""
    sx, sy = cx.caster
    reach = cx.area[1] if cx.p > 0.4 else sx + int((cx.area[1] - sx) * cx.p / 0.4)
    if cx.p > 0.85:
        return
    flicker = int(cx.p * 12)
    for x in range(sx + 3, reach, 2):
        spread = min(3, (x - sx) // 14)
        for dy in range(-spread, spread + 1):
            if (x + dy * 3 + flicker) % 3:
                cx.put(sy + dy, x, glyphs[(x + dy) % len(glyphs)], tone(palette, abs(dy)))


def dash(cx, glyph="≫", palette=STEEL, ghost="░"):
    """The caster blurs towards the target, leaving after-images."""
    if cx.p > 0.5 or not cx.targets:
        return
    sx, sy = cx.caster
    tx, ty = cx.targets[0]
    for k in range(5):
        share = min(1, cx.p * 2) * (k + 1) / 5
        x = round(sx + (tx - sx) * share)
        cx.put(sy, x, glyph if k == 4 else ghost, tone(palette, 4 - k))


def orbit(cx, glyph="✦", palette=GOLD, on="targets", count=3, radius=4):
    """Glyphs circle above each spot (stun stars, marks, buffs)."""
    spots = cx.targets if on == "targets" else cx.allies
    for tx, ty in spots:
        for k in range(count):
            ang = cx.p * 8 + k * 2 * math.pi / count
            cx.put(ty - 3 + round(math.sin(ang)), tx + round(math.cos(ang) * radius), glyph, tone(palette, k))


def shock(cx, glyph=")", palette=STEEL, rings=3):
    """Rings of a roar or blast expanding from the caster."""
    sx, sy = cx.caster
    for k in range(rings):
        dist = int((cx.p * 1.4 - k * 0.15) * (cx.area[1] - sx))
        if dist <= 2:
            continue
        for dy in range(-2, 3):
            cx.put(sy + dy, sx + dist - abs(dy), glyph, tone(palette, k))


def flash(cx, glyph="✦", palette=GOLD):
    """A short sparkle around the caster as the skill starts."""
    if cx.p > 0.3:
        return
    sx, sy = cx.caster
    for dx, dy in ((-7, -3), (7, -3), (-8, 1), (8, 1), (0, -4)):
        cx.put(sy + dy, sx + dx, glyph, tone(palette, 0))


P = dict(
    projectile=projectile, burst=burst, rain=rain, pillar=pillar, bolt=bolt, chain=chain,
    slashes=slashes, beam=beam, wave=wave, guard=guard, rise=rise, cloud=cloud, vortex=vortex,
    drain=drain, cage=cage, spikes=spikes, cone=cone, dash=dash, orbit=orbit, shock=shock,
    flash=flash,
)  # fmt: skip


def R(*steps):
    return list(steps)


# ------------------------------------------------------------------ hero skills
SKILLS = {
    # Bram
    "Địa chấn": R(("shock", dict(glyph="▃", palette=STEEL)), ("spikes", dict(glyph="◢", stem="▓", palette=[252, 248, 244, 240])), ("orbit", dict(glyph="✦", palette=GOLD))),
    "Khiên xung kích": R(("dash", dict(glyph="▣", palette=[117, 75, 33, 25])), ("burst", dict(ring="◘▪·", palette=[117, 75, 33, 25], start=0.45))),
    "Phán quyết": R(("slashes", dict(glyphs="╲╱╲", palette=GOLD, count=3)), ("flash", dict(glyph="†", palette=GOLD))),
    "Trường bảo hộ": R(("guard", dict(left="▐", right="▌", palette=[117, 111, 75, 69], top="▔")), ("flash", dict(glyph="◆", palette=ICE))),
    "Kiếm thánh": R(("pillar", dict(glyph="│", cap="†", palette=GOLD, on="allies")), ("rise", dict(glyphs="+✦", palette=GOLD))),
    "Ý chí bất khuất": R(("pillar", dict(glyph="║", cap="✧", palette=HOLY, on="allies")), ("rise", dict(glyphs="✚+", palette=NATURE))),
    # Iris
    "Liên tiễn": R(("projectile", dict(glyph="›", trail="─", palette=[223, 180, 137, 94], until=0.4)), ("burst", dict(ring="✕··", palette=STEEL, start=0.4, size=1))),
    "Tên xuyên thấu": R(("beam", dict(glyph="━", head="➤", palette=[230, 223, 180, 137])), ("burst", dict(ring="✕··", palette=STEEL, start=0.3, size=1))),
    "Mưa tên": R(("rain", dict(glyphs="↓↓╽", palette=[223, 180, 137, 94], density=18))),
    "Đánh dấu": R(("cage", dict(box="┌─┐│└┘", palette=BLOOD)), ("orbit", dict(glyph="◎", palette=BLOOD, count=1, radius=0))),
    "Phát bắn tử thần": R(("beam", dict(glyph="·", head="›", palette=BLOOD)), ("burst", dict(ring="✸✦·", palette=BLOOD, start=0.5, size=4))),
    "Mũi tên sét": R(("projectile", dict(glyph="➤", trail="~", palette=BOLT, until=0.3)), ("chain", dict(palette=BOLT))),
    # Sora
    "Bão sao": R(("rain", dict(glyphs="★✦✧", palette=ARCANE, density=16, slant=-0.4))),
    "Cầu lửa": R(("projectile", dict(glyph="●", trail="≈", palette=FIRE)), ("burst", dict(ring="✹*·", palette=FIRE, size=4))),
    "Băng ngục": R(("cage", dict(box="╔═╗║╚╝", palette=ICE, fill="░")), ("rise", dict(glyphs="✲·", palette=ICE, on="targets", count=4))),
    "Sét lan": R(("bolt", dict(palette=BOLT)), ("chain", dict(palette=[231, 195, 159, 123]))),
    "Thiên thạch": R(("rain", dict(glyphs="●◦", palette=FIRE, slant=-0.8, density=6)), ("burst", dict(ring="✹▓░", palette=FIRE, start=0.55, size=5))),
    "Hố đen": R(("vortex", dict(palette=SHADOW, core="◉")),),
    # Elin
    "Suối lành": R(("rise", dict(glyphs="✚+·", palette=NATURE, count=8)),),
    "Ánh thánh": R(("pillar", dict(glyph="┃", cap="✧", palette=HOLY)), ("drain", dict(glyph="✧", palette=HOLY))),
    "Chúc phúc": R(("rise", dict(glyphs="↑✦", palette=GOLD, count=6)), ("orbit", dict(glyph="✧", palette=GOLD, on="allies"))),
    "Hồi sinh": R(("pillar", dict(glyph="║", cap="✚", palette=HOLY, on="allies")), ("flash", dict(glyph="✚", palette=NATURE))),
    "Cột sáng": R(("pillar", dict(glyph="█", cap="✦", palette=HOLY)), ("rise", dict(glyphs="+", palette=NATURE, count=3))),
    "Thiên ân": R(("guard", dict(left="(", right=")", palette=HOLY, top="◠")), ("rise", dict(glyphs="✚✧", palette=HOLY))),
    # Kael
    "Tử ấn": R(("cage", dict(box="◤▔◥▏◣◢", palette=SHADOW)), ("slashes", dict(glyphs="╳", palette=SHADOW, count=1, size=5))),
    "Độc dược": R(("projectile", dict(glyph="◍", trail="·", palette=POISON)), ("cloud", dict(glyphs="∴∵◦", palette=POISON))),
    "Phân thân": R(("dash", dict(glyph="◣", palette=SHADOW, ghost="▒")), ("slashes", dict(glyphs="╱╲╱", palette=SHADOW, count=3))),
    "Ám sát": R(("cloud", dict(glyphs="░▒", palette=[248, 244, 240, 236], spread=2)), ("slashes", dict(glyphs="╲", palette=BLOOD, count=1, size=7))),
    "Bom khói": R(("cloud", dict(glyphs="▒░▓", palette=[250, 246, 242, 238], spread=7)), ("orbit", dict(glyph="✦", palette=GOLD))),
    "Vũ điệu tử thần": R(("chain", dict(palette=SHADOW, glyph="◆")), ("cloud", dict(glyphs="∴", palette=POISON, spread=3))),
    # Nox
    "Gọi hồn": R(("projectile", dict(glyph="◌", trail="˚", palette=SHADOW, until=0.6)), ("burst", dict(ring="◎°·", palette=SHADOW, start=0.6, size=2))),
    "Nguyền rủa": R(("orbit", dict(glyph="‡", palette=SHADOW, count=4, radius=6)), ("cloud", dict(glyphs="˚·", palette=SHADOW))),
    "Hút hồn": R(("drain", dict(glyph="◦", palette=SHADOW)), ("flash", dict(glyph="◦", palette=SHADOW))),
    "Dịch bệnh": R(("wave", dict(glyph="∷", palette=POISON)), ("cloud", dict(glyphs="∴∵", palette=POISON, spread=6))),
    "Đội quân xương": R(("spikes", dict(glyph="╋", stem="┃", palette=[255, 252, 250, 246])), ("cloud", dict(glyphs="˚", palette=SHADOW, spread=3))),
    "Lưỡi hái": R(("wave", dict(glyph=")", palette=SHADOW, rows=(2, 9))), ("slashes", dict(glyphs="─", palette=[183, 141, 98, 54], count=1, size=7))),
    # Runa
    "Cuồng phong": R(("orbit", dict(glyph="◆", palette=BLOOD, count=4, radius=7)), ("wave", dict(glyph="⟳", palette=STEEL))),
    "Xé toạc": R(("slashes", dict(glyphs="╲╲╲", palette=BLOOD, count=3)), ("rain", dict(glyphs="·", palette=BLOOD, density=6))),
    "Nộ khí": R(("rise", dict(glyphs="^▲", palette=BLOOD, count=6)), ("flash", dict(glyph="!", palette=BLOOD))),
    "Chém liên hoàn": R(("slashes", dict(glyphs="╲╱─╲", palette=STEEL, count=4)),),
    "Gầm thét": R(("shock", dict(glyph=")", palette=BLOOD, rings=4)), ("orbit", dict(glyph="✦", palette=GOLD))),
    "Bất khuất": R(("guard", dict(left="[", right="]", palette=BLOOD, top="▀")), ("rise", dict(glyphs="+", palette=NATURE))),
    # Mira
    "Nở hoa": R(("rise", dict(glyphs="✿❀+", palette=[225, 218, 211, 157], count=7)),),
    "Hóa gấu": R(("dash", dict(glyph="▚", palette=[180, 137, 94, 58])), ("slashes", dict(glyphs="╲╲╲", palette=[223, 180, 137, 94], count=3, size=5))),
    "Dây leo": R(("spikes", dict(glyph="§", stem="╿", palette=NATURE)),),
    "Gai độc": R(("projectile", dict(glyph="✴", trail="·", palette=POISON, until=0.45)), ("cloud", dict(glyphs="∴", palette=POISON, spread=2))),
    "Bão tuyết": R(("rain", dict(glyphs="*✲·", palette=ICE, slant=-0.6, density=22)),),
    "Rừng thiêng": R(("rise", dict(glyphs="❦♣", palette=NATURE, count=8)), ("guard", dict(left="⟨", right="⟩", palette=NATURE, top="~"))),
    # Lyra
    "Thiên thương": R(("beam", dict(glyph="━", head="▶", palette=BOLT)), ("bolt", dict(palette=BOLT))),
    "Cánh thần": R(("guard", dict(left="╲", right="╱", palette=HOLY, top="ˇ")), ("rise", dict(glyphs="✧", palette=HOLY, count=4))),
    "Phán xét": R(("pillar", dict(glyph="┃", cap="†", palette=GOLD)), ("burst", dict(ring="✦·", palette=GOLD, start=0.55, size=2))),
    "Sấm truy kích": R(("bolt", dict(palette=BOLT)), ("chain", dict(palette=BOLT))),
    "Lao thánh": R(("projectile", dict(glyph="▶", trail="═", palette=GOLD, until=0.4)), ("burst", dict(ring="✸✦·", palette=GOLD, start=0.4, size=4))),
    "Valhalla": R(("pillar", dict(glyph="║", cap="♛", palette=GOLD, on="allies")), ("rise", dict(glyphs="✦↑", palette=GOLD))),
    # Vex
    "Long hỏa": R(("cone", dict(glyphs="≈~^", palette=DRAGON)),),
    "Long trảo": R(("slashes", dict(glyphs="╲╲╲", palette=DRAGON, count=3, size=5)), ("burst", dict(ring="✸·", palette=DRAGON, start=0.5, size=2))),
    "Long lân": R(("guard", dict(left="◆", right="◆", palette=[141, 135, 98, 92], top="◇")),),
    "Long hống": R(("shock", dict(glyph="❯", palette=DRAGON, rings=4)),),
    "Long hồn": R(("projectile", dict(glyph="◉", trail="≋", palette=[213, 177, 141, 99])), ("drain", dict(glyph="•", palette=BLOOD))),
    "Thiên long giáng": R(("rain", dict(glyphs="◉≋", palette=DRAGON, slant=-1.0, density=5)), ("burst", dict(ring="✹▓░", palette=DRAGON, start=0.5, size=6))),
    # Reactions between elements
    "Sốc nhiệt": R(("burst", dict(ring="≋~·", palette=[231, 225, 217, 210], start=0.0, size=4)),),
    "Phá giáp": R(("burst", dict(ring="◆◇·", palette=STEEL, start=0.0, size=4)),),
    "Tê cóng": R(("cage", dict(box="┌┄┐┆└┘", palette=[231, 195, 159, 123])), ("orbit", dict(glyph="ϟ", palette=BOLT))),
    "Bất tử": R(("pillar", dict(glyph="║", cap="✧", palette=GOLD, on="targets")),),
}

# Basic attacks by class: knight, ranger, mage, priest, assassin, warlock, berserker, druid
BASIC = [
    R(("slashes", dict(glyphs="╲", palette=STEEL, count=1))),
    R(("burst", dict(ring="✕·", palette=STEEL, start=0.0, size=1))),
    R(("burst", dict(ring="*·", palette=ARCANE, start=0.0, size=1))),
    R(("burst", dict(ring="+·", palette=HOLY, start=0.0, size=1))),
    R(("slashes", dict(glyphs="╱", palette=SHADOW, count=1, size=2))),
    R(("burst", dict(ring="°·", palette=SHADOW, start=0.0, size=1))),
    R(("slashes", dict(glyphs="─", palette=BLOOD, count=1, size=5))),
    R(("burst", dict(ring="❦·", palette=NATURE, start=0.0, size=1))),
]

# Monster attacks by zone: wolf, rock beetle, treant, water beast, bat, shadow, bear,
# eagle, knight, dragon.
BEAST = [
    R(("slashes", dict(glyphs="╲╲", palette=BLOOD, count=2, size=2))),
    R(("projectile", dict(glyph="●", trail="·", palette=[250, 246, 242, 238], until=0.4))),
    R(("spikes", dict(glyph="§", stem="╿", palette=NATURE))),
    R(("projectile", dict(glyph="≈", trail="~", palette=[159, 117, 75, 33], until=0.4))),
    R(("shock", dict(glyph=")", palette=SHADOW, rings=2))),
    R(("cloud", dict(glyphs="░▒", palette=SHADOW, spread=3))),
    R(("slashes", dict(glyphs="╲╲╲", palette=BLOOD, count=3, size=3))),
    R(("dash", dict(glyph="↙", palette=[230, 223, 180, 137]))),
    R(("slashes", dict(glyphs="╱", palette=STEEL, count=1, size=5))),
    R(("cone", dict(glyphs="^~", palette=FIRE))),
]

BOSS = {
    "Địa chấn": R(("spikes", dict(glyph="◢", stem="▓", palette=[180, 137, 94, 58])), ("shock", dict(glyph="▃", palette=[180, 137, 94, 58]))),
    "Bão lửa": R(("rain", dict(glyphs="^'*", palette=FIRE, density=24, slant=0.5, over="allies")),),
    "Sóng đêm": R(("wave", dict(glyph="≋", palette=SHADOW, reverse=True)),),
    "Cuồng nộ": R(("orbit", dict(glyph="≋", palette=BLOOD, count=6, radius=10)),),
}
FOES = {
    "fire": R(("cone", dict(glyphs="≈^~", palette=FIRE)),),
    "ice": R(("projectile", dict(glyph="◆", trail="·", palette=ICE)), ("cage", dict(box="╔═╗║╚╝", palette=ICE))),
    "bolt": R(("bolt", dict(palette=BOLT)),),
    "holy": R(("pillar", dict(glyph="┃", cap="†", palette=[189, 183, 141, 98])),),
    "rune": R(("projectile", dict(glyph="◈", trail="▪", palette=[117, 110, 67, 24])), ("burst", dict(ring="◈▪·", palette=[117, 110, 67, 24], size=3))),
    "serpent": R(("dash", dict(glyph="◀", palette=[141, 99, 98, 54])), ("slashes", dict(glyphs="╲╱", palette=POISON, count=2))),
}


def recipe(event, team, zone, boss, foe, kit_of):
    """The effect recipe of a battle event, or None."""
    skill = event.skill
    if skill.startswith("Cuồng nộ"):
        return BOSS["Cuồng nộ"]
    if event.actor >= 3 and boss and skill in BOSS:
        return BOSS[skill]
    if skill in SKILLS:
        return SKILLS[skill]
    if event.actor < 0:
        return None
    if event.actor < 3:
        return BASIC[kit_of(team[event.actor]) % len(BASIC)]
    if boss and skill in BOSS:
        return BOSS[skill]
    if foe in FOES:
        return FOES[foe]
    if boss:
        return R(("burst", dict(ring="✸✦·", palette=BLOOD, start=0.1, size=4)),)
    return BEAST[zone % len(BEAST)]


def divine(cx, h):
    """Each final form adds a motif to one signature cast."""
    x, y = cx.caster
    phase = int(cx.p * 3)
    if h == 0:
        space = abs(round(6 - 12 * cx.p))
        for sign in (-1, 1):
            cx.put(y, x + sign * space, "◈" if space else "✦", tone(GOLD, phase))
        cx.put(y - space // 2, x, "✦", tone(ICE, 0))
    elif h == 1:
        orbit(cx, "☾", ICE, count=1)
        rain(cx, "♣·", NATURE, density=8)
    elif h == 2:
        vortex(cx, FIRE, "◉")
        burst(cx, "◉✧·", FIRE, start=0.55)
    elif h in (3, 7):
        for ax, ay in cx.allies:
            cx.put(
                ay + 3,
                ax - 1,
                (" ˚ ", "(✿)", "❀✿❀")[phase] if h == 3 else (" ♣ ", "❀✿❀", " ● ")[phase],
                tone(HOLY if h == 3 else NATURE, phase),
            )
    elif h == 4:
        for side in (-1, 1):
            cx.put(
                y, x + side * round(6 - 12 * cx.p), "◢" if side == 1 else "◣", tone(BLOOD, phase)
            )
    elif h == 5:
        rise(cx, "◉◇", SHADOW, on="targets")
        cx.put(y + 2 - phase, x, "☠", tone(SHADOW, phase))
    elif h == 6:
        orbit(cx, "∴", ICE, count=6)
    elif h == 8:
        for i in range(6):
            cx.put(y + round((i - 2.5) * (1 - cx.p)), x + round(12 * cx.p), "✧", tone(GOLD, i))
    elif h == 9:
        for tx, ty in cx.targets:
            for side in (-1, 1):
                cx.put(
                    ty + side * round(3 - 6 * cx.p),
                    round(x + (tx - x) * cx.p),
                    "♆≈",
                    tone(DRAGON, phase),
                )


def draw(st, a, recent, t, team, coords, area, zone, boss, foe=None, game=None):
    """Paint every effect still running at battle time t."""
    from afk_sh import arena

    allies = [coords[i] for i in range(3) if i in coords]
    for n, event in enumerate(recent):
        age = t - event.at
        if not 0 <= age < DURATION:
            continue
        steps = recipe(event, team, zone, boss, foe, arena.kit)
        if not steps or event.actor not in coords:
            continue
        hit = [coords[j] for j, amount, _ in event.hits if j in coords and j != event.actor]
        if event.actor < 3:
            targets = [p for j, p in ((j, coords.get(j)) for j, *_ in event.hits) if p and j >= 3]
        else:
            targets = [p for j, p in ((j, coords.get(j)) for j, *_ in event.hits) if p and j < 3]
        targets = targets or hit
        if not targets and not allies:
            continue
        ctx = Ctx(st, age / DURATION, coords[event.actor], targets or allies, allies, area, n + 1)
        signature = None
        awakened = False
        if game and event.skill and 0 <= event.actor < 3:
            from afk_sh import engine, events, forms

            h = team[event.actor].hero
            awakened = (
                h < len(forms.NAMES)
                and forms.current(game, h) == 4
                and event.skill == forms.signature(h)
            )
            skin = engine.appearance(game, h)
            if skin is not None and events.SKINS[skin]["rarity"] == 2:
                signature = [GOLD, ICE, ARCANE, HOLY, BLOOD, SHADOW, FIRE, NATURE, BOLT, DRAGON][h]
        for name, params in steps:
            if signature and "palette" in params:
                params = dict(params, palette=signature)
            P[name](ctx, **params)
        if awakened:
            divine(ctx, h)
        if signature:
            burst(ctx, ring="♛✦·" if h % 2 == 0 else "◇✧·", palette=signature, size=3, start=0)
        for j, amount, mark in event.hits:
            if mark == "!" and j in coords and age < 0.25:  # critical: a four-point star
                x, y = coords[j]
                for dx, dy, ch in ((0, -2, "│"), (0, 2, "│"), (-4, 0, "─"), (4, 0, "─")):
                    st.put(y + dy, x + dx, ch, (231, True))
                st.put(y, x, "✸", (214, True))
