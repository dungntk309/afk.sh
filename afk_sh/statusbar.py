"""Two-line status bar for tmux: a mini battle scene and a stats line.

Pure rendering from a projected snapshot. Nothing here writes the save.
Segments are dropped by priority until the line fits the client width.
"""

import time
import unicodedata

from afk_sh import arena, colors, forms
from afk_sh import engine as e
from afk_sh.battle_view import TINT, beast, boss_art, state

SHOT = ["╱", "─›", "✧", "+", "»", "°", "×", "*"]
BLOCKS = " ▏▎▍▌▋▊▉█"


def width(text):
    n = 0
    for c in text:
        if unicodedata.combining(c):
            continue
        n += 2 if unicodedata.east_asian_width(c) in "WF" else 1
    return n


class Line:
    """A styled line. Plain text and tmux markup are kept side by side."""

    def __init__(self, tmux=True):
        self.tmux = tmux
        self.parts = []

    def add(self, text, style=""):
        self.parts.append((text, style))
        return self

    @property
    def size(self):
        return sum(width(t) for t, _ in self.parts)

    def render(self):
        if not self.tmux:
            return "".join(t for t, _ in self.parts)
        out = []
        for text, style in self.parts:
            text = text.replace("#", "##")
            out.append(f"#[{style}]{text}#[default]" if style else text)
        return "".join(out)


def hp_bar(v, total, size):
    """Smooth bar with eighth blocks, coloured by remaining share."""
    share = 0 if total <= 0 else max(0.0, min(1.0, v / total))
    full, rest = divmod(round(share * size * 8), 8)
    text = "█" * full + (BLOCKS[rest] if rest and full < size else "")
    text = text.ljust(size, "·")
    colour = "colour203" if share <= 0.3 else "colour221" if share <= 0.6 else "colour114"
    return text, f"fg={colour}"


TIER_STYLE = [f"fg=colour{c}" + (",bold" if t >= 2 else "") for t, c in enumerate(colors.TIER)]


def chest_parts(chests):
    """Pending chests by tier, shown only by colour: Gỗ, Bạc, Vàng, Cổ, Thiên."""
    out = [(f"●{n} ", TIER_STYLE[t]) for t, n in enumerate(tiers(chests)) if n]
    return out or [("trống ", "fg=colour240")]


def short(n):
    for div, mark in ((1e9, "B"), (1e6, "M"), (1e3, "k")):
        if n >= div:
            return f"{n / div:.1f}".rstrip("0").rstrip(".") + mark
    return f"{n:.0f}"


def tiers(chests):
    out = [0] * len(e.CHEST)
    for key, n in chests.items():
        out[min(int(key.split(":")[1]), len(out) - 1)] += n
    return out


def events(before, g):
    """What happened between two projections of the same save (a few seconds apart)."""
    if before is None:
        return []
    out = []
    if g["pending"].get("coins", 0) > before["pending"].get("coins", 0):
        out.append("✦ XU THIÊN!")
    if g["best"] > before["best"]:
        out.append(f"★ Thắng boss {g['best']}!")
    elif sum(g.get("keys", {}).values()) > sum(before.get("keys", {}).values()):
        out.append("⚷ CHÌA KHÓA BOSS!")
    elif g["gate"] and not before["gate"]:
        out.append(f"✗ Thua boss {g['frontier']}")
    gained = tiers(g["pending"]["chests"])
    had = tiers(before["pending"]["chests"])
    for t in range(len(gained) - 1, 1, -1):
        if gained[t] > had[t]:
            out.append(f"▣ Rương {e.CHEST[t]}!")
    ups = [
        f"{e.HERO[h]} Lv{g['level'][h]}"
        for h in range(min(len(g["level"]), len(before["level"])))
        if g["level"][h] > before["level"][h]
    ]
    if ups:
        out.append("↑ " + ", ".join(ups[:3]))
    return out


def upgrades(g):
    """Bag items that would beat what a team hero wears now."""
    team = set(g["team"])
    return sum(1 for i in g["bag"] if i[0] in team and e.can_wear(g, i) and e.better(g, i))


def forecast(g):
    """Next boss outcome from the deterministic fight simulation."""
    if g["boss"] or g["best"] >= e.CAP:
        return None
    s = g["frontier"]
    if not e.keys(g):
        return (f"Boss {s} cần ⚷", "fg=colour222")
    a = e.encounter(g, s, True)
    if a["win"]:
        return (f"Boss {s} ✓ ~{a['duration']:.0f}s", "fg=colour114")
    need = "thiếu DPS → nâng ATK" if a["reason"] == "Hết giờ" else "thiếu máu → nâng giáp"
    return (f"Boss {s} ✗ {need}", "fg=colour209")


def clock(t):
    t = int(t)
    return f"{t // 3600:02}:{t // 60 % 60:02}:{t % 60:02}"


def fit(segments, limit, tmux):
    """segments: (priority, [(text, style), ...]); lower priority drops first."""
    keep = list(segments)
    while keep:
        line = Line(tmux)
        for _, parts in keep:
            for text, style in parts:
                line.add(text, style)
        if line.size <= limit or len(keep) == 1:
            return line
        drop = min(range(len(keep)), key=lambda i: (keep[i][0], -i))
        keep.pop(drop)
    return Line(tmux)


def scene(g, w, tmux=True, news=()):
    a, f, recent = state(g)
    t = g["elapsed"]
    s = g["stage"]
    zone = (s - 1) // 10
    team = a["team"]
    hp0 = a["frames"][0].mobs
    roomy = w >= 110
    size = 3 if w >= 80 else 2
    segs = []

    tag = f" BOSS {e.MONSTER[zone]} P{f.phase} " if g["boss"] else f" Ải {s:02} "
    head = [
        (tag, "fg=colour16,bg=colour203,bold" if g["boss"] else "fg=colour16,bg=colour110,bold")
    ]
    segs.append((9, head + [(" ", "")]))
    if news:
        flash = "bg=colour221" if int(time.time()) % 2 else "bg=colour203"
        segs.append((10, [(" " + "  ".join(news) + " ", f"fg=colour16,{flash},bold"), (" ", "")]))
    segs.append((2, [(e.ZONE[zone] + "  ", "fg=colour245")]))

    party = []
    for i, u in enumerate(team):
        if e.is_blank(u):
            continue
        name = e.HERO[u.hero]
        if not f.hp[i]:
            party.append((f"✝{name} ", "fg=colour240"))
            party.append(("·" * size + "  ", "fg=colour240"))
            continue
        acting = any(r.actor == i and t - r.at < 0.6 for r in recent[-6:])
        # A single tmux line can show a hero crest and the form tier.
        rank = forms.current(g, u.hero)
        crest = forms.SIGILS[u.hero] + "▁▂▄▆█"[rank]
        party.append((crest, "fg=colour231,bold" if acting else f"fg=colour{colors.HERO[u.hero]}"))
        if roomy:
            party.append((name, "fg=colour250"))
        party.append((" ", ""))
        party.append(hp_bar(f.hp[i], u.hp, size))
        party.append(("  ", ""))
    segs.append((8, party))

    # Projectile track: the latest attack travels across a short lane.
    lane = 9 if roomy else 5
    last = next((r for r in reversed(recent) if r.actor >= 0 and r.hits), None)
    track = ["·"] * lane
    dmg = ""
    if last:
        pos = min(lane - 1, int((t * 3) % lane))
        hero_side = last.actor < 3
        glyph = SHOT[arena.kit(team[last.actor])] if hero_side else "‹"
        if hero_side and last.skill:
            glyph = "✦"
        idx = pos if hero_side else lane - 1 - pos
        track[idx] = glyph[0]
        total = sum(n for _, n, _ in last.hits if n < 0)
        heal = sum(n for _, n, _ in last.hits if n > 0)
        crit = any(m == "!" for _, _, m in last.hits)
        if total:
            dmg = f"{total:,}{'!' if crit else ''}"
        elif heal:
            dmg = f"+{heal:,}"
        else:
            dmg = "MISS"
    segs.append((5, [("".join(track), "fg=colour221"), (" ", "")]))
    if dmg:
        style = "fg=colour114,bold" if dmg.startswith("+") else "fg=colour203,bold"
        segs.append((4, [(dmg.rjust(7) + "  ", style)]))

    foes = []
    if g["boss"]:
        face = boss_art(g["stage"], f.phase)[1].strip()
        foes.append((face + " ", "fg=colour203,bold"))
        foes.append(hp_bar(f.mobs[0], hp0[0], size * 2))
        if roomy:
            foes.append((f" {f.mobs[0]:,}", "fg=colour245"))
    else:
        alive = [j for j, hp in enumerate(f.mobs) if hp]
        cap = 6 if roomy else 3
        bar_size = 2
        for j in alive[:cap]:
            hit = any(t - r.at < 0.6 and any(x == j + 3 for x, _, _ in r.hits) for r in recent[-6:])
            face = beast(zone, s, j)[1].strip()
            tint = f"fg=colour{TINT[zone % len(TINT)]}"
            foes.append((face, "fg=colour203,bold" if hit else tint))
            foes.append(hp_bar(f.mobs[j], hp0[j], bar_size))
            foes.append((" ", ""))
        if len(alive) > cap:
            foes.append((f"+{len(alive) - cap} ", "fg=colour180"))
        if not alive:
            foes.append(("[¤] ", "fg=colour221,bold"))
        alive = len(alive)
        foes.append((f"{alive}/{len(f.mobs)}", "fg=colour245"))
    segs.append((8, foes))

    if last and last.skill and last.actor < 3 and roomy:
        segs.append(
            (1, [(f"  {e.HERO[team[last.actor].hero]}: {last.skill}", "fg=colour176,italics")])
        )
    return fit(segs, w, tmux)


def stats(g, w, tmux=True, away=0.0):
    p = g["pending"]
    a = e.encounter(g)
    segs = []
    state_tag = (
        ("HARDCORE ✝", "fg=colour203,bold")
        if g["fallen"]
        else (f"BOSS {a['duration'] - g['elapsed']:4.1f}s", "fg=colour203,bold")
        if g["boss"]
        else ("FARM", "fg=colour245")
        if g["gate"] or not g["auto"]
        else (f"SĂN ⚷ ải {g['frontier']}", "fg=colour222")
        if not e.keys(g)
        else ("Đủ lượt · có chìa boss", "fg=colour222")
        if g["waves"] >= 5
        else (f"⚷{e.keys(g)} Boss sau {5 - g['waves']} lượt thắng", "fg=colour245")
    )
    cap = 3600 * (12 + g["runes"][3])
    if away >= cap - 7200:
        full = away >= cap
        text = (
            " ⚠ ĐẦY AFK · mở game để tính tiếp "
            if full
            else f" ⚠ AFK {clock(away)}/{cap // 3600}h · mở game để tính tiếp "
        )
        segs.append((10, [(text, "fg=colour231,bg=colour160,bold"), (" ", "")]))
    else:
        segs.append((9, [(" AFK.sh ", "fg=colour16,bg=colour221,bold"), (" ", "")]))
    segs.append((6, [(f"LC {sum(e.cp(u) for u in a['team']):,}", "fg=colour117,bold"), ("  ", "")]))
    segs.append((8, [(f"{short(g['gold'])}G", "fg=colour221,bold"), ("  ", "")]))
    segs.append((4, [(f"{short(g['xp'])} EXP", "fg=colour176"), ("  ", "")]))
    segs.append((8, [(f"▣ {e.loot_count(p)}", "fg=colour180,bold"), (" ", "")]))
    segs.append((6, chest_parts(p["chests"]) + [(" ", "")]))
    segs.append((7, [(f"⏱ {clock(p['seconds'])}", "fg=colour250"), ("  ", "")]))
    coins = g.get("coins", 0) + p.get("coins", 0)
    if coins:
        segs.append((7, [(f"✦ {coins} xu", "fg=colour195,bold"), ("  ", "")]))
    if p["seconds"] >= 120:
        boxes = e.loot_count(p) * 3600 / p["seconds"]
        gold = e.rates(g, g["stage"])[0] * 60
    else:
        gold, _, boxes = (v * 60 for v in e.rates(g, g["stage"]))
    if gold:
        rate = f"{short(gold)}G/h · {short(boxes)}▣/h"
        segs.append((3, [(rate, "fg=colour180"), ("  ", "")]))

    segs.append((4, [state_tag, ("  ", "")]))
    better = upgrades(g)
    if better:
        segs.append((7, [(f"↑ {better} món tốt hơn", "fg=colour114,bold"), ("  ", "")]))
    tip = forecast(g)
    if tip:
        segs.append((6, [tip, ("  ", "")]))
    segs.append((2, [(f"Kỷ lục {g['best']}/100", "fg=colour245"), ("  ", "")]))
    if g["mission"]:
        left = g["mission"][1]
        text = "Thám hiểm xong ✓" if left <= 0 else f"Thám hiểm {clock(left)}"
        segs.append((5, [(text, "fg=colour114"), ("  ", "")]))
    segs.append((1, [(f"Vàng {g['gold']:,}", "fg=colour245")]))
    return fit(segs, w, tmux)


def render(g, w=120, line=0, tmux=True, away=0.0, before=None):
    """away: seconds since the save was last written (offline cap warning).
    before: the same save projected a few seconds earlier (event flash)."""
    w = max(20, w)
    if line:
        return stats(g, w, tmux, away).render()
    if g["fallen"]:
        return " ✝ Đội đã ngã xuống (hardcore)"
    return scene(g, w, tmux, events(before, g)).render()


def demo(g, w=120, seconds=6, step=0.5):
    """Preview several ticks in a plain terminal."""
    for _ in range(int(seconds / step)):
        print("\033[2J\033[H" + render(g, w, 0, False) + "\n" + render(g, w, 1, False), flush=True)
        e.advance(g, step)
        time.sleep(step)
