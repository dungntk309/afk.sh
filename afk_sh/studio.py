"""Read-only previews and isolated practice fights. Only explicit confirmations commit."""

from copy import deepcopy
from dataclasses import dataclass
from textwrap import wrap

from afk_sh import arena, battle_view, bigscene, events, gallery, kits, progress, scenery, showcase
from afk_sh import colors as c
from afk_sh import engine as e
from afk_sh.replay import Replay

ENTER = ("\r", "\n", " ")


def ink(s, tint):
    return c.Painted(s, [(tint, True)] * len(s))


def costume(h, j):
    return events.every_skin(h)[j - 1]["id"] if j else None


def outfit(g, h, j):
    skin = costume(h, j)
    if skin is not None and skin not in g["skins"]:
        return "Chưa sở hữu · P để thử"
    g.setdefault("appearance", {})[str(h)] = skin
    g.get("uniform", {}).pop(str(h), None)
    return "Đã đổi ngoại hình · giữ nguyên chỉ số"


# Free team palettes layer over owned costumes, never unlocking a paid look.
THEMES = ("Nguyên bản", "Hộ vệ băng", "Thiên giới")


def theme(g, index):
    result = {}
    for h in g["team"]:
        if h == e.EMPTY:
            continue
        if index == 0:
            result[h] = None
            continue
        result[h] = e.appearance(g, h)
        for s in events.skins_for(g, h):
            if s["rarity"] == (0 if index == 1 else 2):
                result[h] = s["id"]
                break
    return result


def preview(g, h, skin, t, width, large, sid="a0"):
    """Stage a single cast, even if the real foe would die in one hit."""
    view = dict(g, appearance={str(h): skin}, uniform={}, boss=True, elapsed=t, pet=-1)
    u = e.profile(view, h)
    team = (u, e.blank(), e.blank())
    start = arena.Frame(0, (u.hp, 0, 0), (1000,), (100, 0, 0), -1, (), "", 1)
    strike = start._replace(
        at=0.55, actor=0, hits=((3, -250, ""),), skill=kits.skill(h, sid)["name"], mobs=(750,)
    )
    fight = dict(team=team, frames=[start, strike], enemy=1000)
    recent = fight["frames"] if t >= strike.at else [start]
    if large:
        return bigscene.scene(view, fight, recent[-1], recent, width, now=t)
    return battle_view.scene(view, fight, recent[-1], recent, width)


def pet_details(g, j):
    trial = dict(g, pets=list(g["pets"]), pet=j)
    if not trial["pets"][j] or (g["pet"] == j and trial["pets"][j] < 10):
        trial["pets"][j] += 1
    out = []
    for k in dict.fromkeys([j, g["pet"]]):
        if k >= 0:
            stat = e.PET_STAT[k]
            out.append(
                f"Đội · {e.PET_NAME[k]} +{e.pet_bonus(g, stat)}% → +{e.pet_bonus(trial, stat)}%"
            )
    trial["pets"][j] = 10
    out.append("Lv10 · Hộ chủ hồi 5% HP một lần/trận")
    return out + [f"Lv10 ◆ {e.EVOLVED[j]} · +{e.pet_gain(trial, j)}% {e.PET_NAME[j]}"]


@dataclass
class Dialog:
    mode: str
    hero: int = 0
    row: int = 0
    tier: int = 0
    index: int = 0

    def choices(self):
        return kits.skill(self.hero, kits.ids(self.hero)[self.row])["mods"][self.tier]

    def handle(self, key, g):
        """Return None while open, a message or empty string on close."""
        if key == "\x1b":
            return ""
        if key in ("left", "right", "up", "down"):
            size = (
                len(self.choices()) if self.mode == "branch" else 3 if self.mode == "theme" else 2
            )
            self.index = (self.index + (1 if key in ("right", "down") else -1)) % size
        if key not in ENTER:
            return None
        if self.mode == "reset":
            if g["dust"] < kits.RESET:
                return f"Cần {kits.RESET} bụi"
            msg = kits.reset(g, self.hero)
        elif self.mode == "branch":
            sid = kits.ids(self.hero)[self.row]
            before = progress.picks_of(g, self.hero, sid)[self.tier]
            msg = kits.choose(g, self.hero, sid, self.tier, self.index)
            if progress.picks_of(g, self.hero, sid)[self.tier] == before:
                return msg
        elif self.mode == "theme":
            selected = theme(g, self.index)
            g.setdefault("appearance", {}).update({str(h): v for h, v in selected.items()})
            g.setdefault("uniform", {}).update({str(h): self.index for h in selected})
            return f"{THEMES[self.index]} · đổi dáng {len(selected)} tướng"
        else:
            return ""
        e.changed(g)
        return msg

    def render(self, g, w, height, t):
        h, j = self.hero, self.row
        footer = " Esc trở về"
        title = e.HERO[h]
        body = []
        if self.mode == "reset":
            title += " · HOÀN ĐIỂM"
            body = [
                f" Phí {kits.RESET} bụi · đang có {g['dust']}",
                " Gỡ chiêu và xóa mọi nhánh đã chọn.",
                " Không trả lại sách hay ngọc đã dùng.",
            ]
            footer = " Enter xác nhận   Esc hủy"
        elif self.mode == "branch":
            sid = kits.ids(h)[j]
            opts = self.choices()
            old = progress.picks_of(g, h, sid)[self.tier]
            title = f"{kits.skill(h, sid)['name']} · Lv{kits.TIERS[self.tier]}"
            price = kits.REMOD if old is not None and old != self.index else 0
            cost = f"{price} ngọc · có {g['prisms']}" if price else "Miễn phí"
            body = [
                ink(f" › {opts[self.index]['name']} · {cost}", c.KEY),
                " " + opts[self.index]["desc"],
            ]
            if old is not None:
                body.append(" Đang dùng · " + opts[old]["name"])
            trial = dict(g, kit=deepcopy(g["kit"]))
            picks = progress.picks_of(g, h, sid)
            picks[self.tier] = self.index
            trial["kit"][h]["mods"][sid] = picks
            for heading, source in (("Hiện tại", g), ("Sau đổi", trial)):
                body.extend(
                    " " + p for p in wrap(heading + " · " + kits.describe(source, h, sid), w - 3)
                )
            body += [(" ● " if n == self.index else " ○ ") + x["name"] for n, x in enumerate(opts)]
            footer = " ←→ Xem   Enter chọn   Esc hủy"
        elif self.mode == "theme":
            title = "TRANG PHỤC ĐỘI · " + THEMES[self.index]
            selected = theme(g, self.index)
            for who in g["team"]:
                if who != e.EMPTY:
                    name = (
                        "Giữ nguyên · chưa có"
                        if who not in selected
                        else "Mặc định"
                        if selected[who] is None
                        else events.SKINS[selected[who]]["name"]
                    )
                    body.append(f" {e.HERO[who]:7} {name}")
            body.append(" Chỉ thay dáng, giữ nguyên chỉ số")
            if w >= 54 and height >= 17:
                dressed = dict(
                    g,
                    appearance={str(k): v for k, v in selected.items()},
                    uniform={str(k): self.index for k in selected},
                )
                stage = bigscene.Stage(w - 2)
                for n, who in enumerate(selected):
                    stage.blit(0, n * 17, bigscene.hero_rows(dressed, who, t))
                body.extend(stage.lines()[:9])
            footer = " ←→ Bộ   Enter áp dụng   Esc hủy"
        elif self.mode == "pet":
            title = f"{e.PETS[j]} → {e.EVOLVED[j]}"
            body = [" " + s for s in pet_details(g, j)]
            if height >= 18:
                forms = [False, True] if w >= 55 else [bool(self.index)]
                arts = [showcase.pet(j, form, t) for form in forms]
                for row in zip(*arts):
                    body.append(
                        c.Painted(
                            "  ".join(a for a, _ in row),
                            sum((b + [None, None] for _, b in row), [])[:-2],
                        )
                    )
            else:
                body += [
                    "   " + a + "    →    " + b for a, b in zip(e.PET_SPRITE[j], e.PET_EVOLVED[j])
                ]
            footer = " ←→ Dạng   Esc về" if w < 55 else footer
        elif self.mode == "skin":
            skin = costume(h, j)
            title += " · " + (events.SKINS[skin]["name"] if skin is not None else "Mặc định")
            large = w >= 76 and height >= 17 and not self.index
            body = preview(dict(g, effects="normal"), h, skin, t, w, large)
            footer = " ←→ Cỡ cảnh   Esc về" if w >= 76 and height >= 17 else " Cảnh nhỏ · Esc về"
        else:
            sid = kits.ids(h)[j]
            title += " · " + kits.skill(h, sid)["name"]
            body = [" " + p for p in wrap(kits.describe(g, h, sid), w - 3)]
            if kits.level(g, h, sid) < kits.cap(sid, g, h):
                body += [
                    " " + p for p in wrap("Cấp sau · " + progress.skill_preview(g, h, sid), w - 3)
                ]
            if sid.startswith("a"):
                body += [
                    c.Painted(a, b) for a, b in gallery.skill_panel(h, sid, min(1, t / 1.35))[:-1]
                ]
            else:
                body.append(" Nội tại · hiệu lực khi lắp")
        return [ink("  " + title, c.TITLE), *body[: height - 2], footer]


class Practice:
    """Snapshot only the party. All edits live on immutable unit copies."""

    def __init__(self, g):
        self.g = deepcopy({k: v for k, v in g.items() if k not in ("_catalog", "bag", "history")})
        self.g["bag"] = []
        self.g.pop("snapshot", None)
        self.stage = min(100, max(1, g["frontier"]))
        self.row = 0
        self.elements = [None] * 3
        self.skills = [None] * 3
        self.replay = None
        self.result = ""
        self.still = False

    def team(self):
        units = []
        for i, h in enumerate(self.g["team"]):
            if h == e.EMPTY:
                units.append(e.blank())
                continue
            u = e.profile(self.g, h)
            acts = u.acts if self.skills[i] is None else (kits.active(self.g, h, self.skills[i]),)
            el = self.elements[i]
            if el is not None:
                acts = tuple((*a[:5], el, *a[6:]) for a in acts)
                u = u._replace(element=el)
            units.append(u._replace(acts=acts))
        return e.synergy(tuple(units))

    def handle(self, key, now, still):
        if self.replay:
            if key in ENTER or key == "\x1b":
                if self.replay.done:
                    self.replay = None
                else:
                    self.replay.done = True
            elif key == "r" and not still:
                self.replay.restart(now)
            elif key == "f" and not self.replay.done:
                elapsed = (now - self.replay.start) * self.replay.speed
                self.replay.speed = min(32, self.replay.speed * 2)
                self.replay.start = now - elapsed / self.replay.speed
            return None
        if key == "\x1b":
            return ""
        i = self.row
        h = self.g["team"][i]
        if key in ("up", "down"):
            self.row = (i + (1 if key == "down" else -1)) % 3
        elif key in ("left", "right"):
            available = [x for x in e.owned(self.g) if x == h or x not in self.g["team"]]
            if any(x != e.EMPTY for k, x in enumerate(self.g["team"]) if k != i):
                available.append(e.EMPTY)
            self.g["team"][i] = available[
                (available.index(h) + (1 if key == "right" else -1)) % len(available)
            ]
            self.elements[i] = self.skills[i] = None
        elif key == "e" and h != e.EMPTY:
            opts = [None, 1, 2, 3]
            self.elements[i] = opts[(opts.index(self.elements[i]) + 1) % 4]
        elif key == "k" and h != e.EMPTY:
            opts = [None] + [x for x in kits.ids(h) if x.startswith("a")]
            self.skills[i] = opts[(opts.index(self.skills[i]) + 1) % len(opts)]
        elif key in ("[", "]"):
            self.stage = min(100, max(1, self.stage + (1 if key == "]" else -1)))
        elif key in ENTER:
            self.still = still
            fight = arena.fight(self.team(), e.effective(self.g, self.stage), True, 0)
            counts = [f.skill for f in fight["frames"] if f.skill in scenery.COMBOS]
            self.result = (
                " · ".join(f"{s} ×{counts.count(s)}" for s in dict.fromkeys(counts))
                or "Chưa kích hoạt combo"
            )
            self.replay = Replay(
                [("Tập", self.stage, True, fight)],
                self.result,
                "practice",
                self.g,
                now,
                1,
                [],
                still,
            )
        return None

    def render(self, g, w, height, now):
        if self.replay:
            lines = self.replay.render(now, w, height)
            if self.replay.done:
                lines[-1] = (
                    " Enter về tập   Esc" if self.still else " Enter về tập   R xem lại   Esc"
                )
                if not self.replay.battles[-1][3]["win"]:
                    lines[1:1] = [" "+part for part in wrap(self.result, w-3)]
            return lines[: height - 1] + [lines[-1]] if len(lines) > height else lines
        team = self.team()
        lines = [ink(f" PHÒNG TẬP   ·   Boss {self.stage}   ·   Miễn phí", c.TITLE)]
        for i, u in enumerate(team):
            text = (
                "Trống"
                if e.is_blank(u)
                else f"{e.HERO[u.hero]:6}  {arena.ELEMENTS[u.element]:5}  "
                + (u.acts[0][0] if self.skills[i] else "Chiêu đang lắp")
            )
            lines.append(ink(" › " + text, c.KEY) if i == self.row else "   " + text)
        lines += [
            "",
            " ↑↓ Ô  ←→ Tướng  E Hệ  K Chiêu  [ ] Ải",
            " Chỉ mô phỏng · không tiêu đồ hay nhận quà",
            " Chiêu chưa học thử ở Lv1 · hệ thử áp dụng cho mọi đòn",
            "",
        ] + [" ✦ " + b[0] for b in e.bonds(team)]
        if height >= 21 and w >= 57:
            for y in range(4):
                lines.insert(
                    4 + y,
                    "   "
                    + "   ".join(
                        (" " if e.is_blank(u) else battle_view.look(self.g, u.hero)[0][y]).center(
                            13
                        )
                        for u in team
                    ),
                )
            lines.insert(
                8,
                "   "
                + "   ".join(("—" if e.is_blank(u) else e.HERO[u.hero]).center(13) for u in team),
            )
        lines += [ink(" COMBO · 2 hệ khác nhau trong 2 giây", c.TITLE)]
        lines += [f" {name:11} {desc}" for name, desc in scenery.COMBOS.items()]
        return lines[: height - 1] + [" Enter đánh thử   Esc thoát"]


@dataclass
class Reveal:
    page: str
    name: str
    tint: int
    end: float
    rare: bool = False
    pet: int = -1
    detail: str = ""

    def draw(self, lines, w, h, now, still):
        """Rare equipment gets a short card. Ordinary drops keep the list visible."""
        phase = 3 if still else int((self.end - now) * 6) % 4
        star = "✦✧✶✧"[phase] if self.rare else "◇"
        label = f"{star}  {self.name}  {star}"
        lines[0] = ink(label.center(min(92, w - 1)), self.tint)
        if self.page in ("o", "i", "forge") and self.rare and h >= 10 and w >= 48:
            size = min(w - 5, 64)
            left = " " * ((w - size - 2) // 2)
            border = "─" * size
            gap = 3 + phase
            sparkle = "✦".center(gap) + "◇" + "✦".center(gap)
            chest = ["╭───────╮", "╞═══◆═══╡", "╰───────╯"]
            if phase < 2:
                chest[0] = "╱───────╲"
            action = "E tự mặc   Enter xem đồ" if self.page == "o" else "Enter xem đồ"
            card = [sparkle, *chest, self.name, self.detail, action]
            lines[:] = [ink(left + "╭" + border + "╮", self.tint)]
            for n, text in enumerate(card):
                row = left + "│" + text[:size].center(size) + "│"
                paint = [self.tint] * len(row)
                if n == 4:
                    paint = [
                        c.shine(5 if self.tint == c.RARITY[5] else 4, i, len(row), now)
                        for i in range(len(row))
                    ]
                lines.append(c.Painted(row, paint))
            lines.append(ink(left + "╰" + border + "╯", self.tint))
            return
        if self.pet >= 0 and w >= 72 and h >= 19:
            import time

            evolved = self.rare and (still or self.end - now < 1.45)
            art = showcase.pet(self.pet, evolved, 0.8 if still else time.monotonic())
            for y, (text, tints) in enumerate(art, 2):
                line = lines[y]
                if not hasattr(line, "choice"):
                    continue
                x = line.choice[1] + 3
                new = c.Painted(
                    line[:x] + text + line[x + len(text) :],
                    line.colors[:x] + tints + line.colors[x + len(text) :],
                )
                new.choice = line.choice
                lines[y] = new
        if self.rare and len(lines) + 2 <= h:
            width = min(64, w - 3)
            lines.append(
                ink(
                    (
                        "─" * phase + " ✧ " + "━" * (width - 9 - 2 * phase) + " ✧ " + "─" * phase
                    ).center(width),
                    self.tint,
                )
            )


def acquired(g, page, before, skins, now):
    if len(g["skins"]) > skins:
        skin = events.SKINS[g["skins"][-1]]
        return Reveal(page, "SKIN MỚI · " + skin["name"], 213, now + 2.6, True)
    for i, n in enumerate(g["pets"]):
        if n > before[i] and n in (1, 10):
            title = "TIẾN HÓA" if n == 10 else "BẠN MỚI"
            return Reveal(
                page, title + " · " + e.pet_name(g, i), showcase.PET_TINT[i], now + 2.6, n == 10, i
            )
    return None


def loot_card(items, now):
    item = max(items, key=lambda x: x[2])
    h, slot, r = item[:3]
    title = f"{e.RARITY[r].upper()} · {e.NAMES[slot][h]} · {e.HERO[h]}"
    return Reveal(
        "o",
        title,
        c.RARITY[r],
        now + (3 if r >= 4 else 1.2),
        r >= 4,
        detail=f"Lv{item[4]}   {e.main_text(item)}" if len(item) > 4 else "",
    )


def welcome(g, before):
    from afk_sh import onboard
    from afk_sh.ui import duration

    now = e.snapshot(g)
    delta = {
        k: now[k] - before[k] for k in ("gold", "xp", "kills", "bosses", "coins", "keys", "chests")
    }
    lines = [
        ink("  ✦  TRỞ VỀ  ·  " + duration(now["stamp"] - before["stamp"]), c.TITLE),
        "",
        ink("  ĐÃ VÀO VÍ", c.KEY),
        f"  +{delta['gold']:,} vàng   +{delta['xp']:,} EXP",
        f"  {delta['kills']:,} quái   {delta['bosses']} boss   +{delta['keys']} chìa",
        ink(f"  CHỜ NHẬN   {delta['chests']} rương mới · {delta['coins']} xu mới", c.KEY),
    ]
    tiers = [0] * len(e.CHEST)
    for key, n in now["unopened"].items():
        tiers[int(key.split(":")[1])] += n - before["unopened"].get(key, 0)
    for tier in reversed(range(len(tiers))):
        if tiers[tier]:
            lines.append(ink(f"  ◇ Rương {e.CHEST[tier]} ×{tiers[tier]}", c.TIER[tier]))
    if now["record"] > before["record"]:
        lines.append(ink(f"  Kỷ lục ải {before['record']} → {now['record']}", c.GOOD))
        for page in onboard.newly_open(g, before["record"], now["record"]):
            lines.append("  Mở · " + progress.label(page))
    for i in e.owned(g):
        if now["levels"][i] > before["levels"][i]:
            lines.append(f"  {e.HERO[i]} Lv{before['levels'][i]} → {now['levels'][i]}")
    return lines
