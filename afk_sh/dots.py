"""Stream the offline battle-dots canvas into the active terminal pane."""

import json
import os
import select
import shutil
import struct
import subprocess
import sys
import time
from pathlib import Path

from afk_sh import engine as e
from afk_sh import foes, forms, kits

ROOT = Path(__file__).resolve().parents[1]
HTML = ROOT / "docs/battle-dots.html"
NODE_MODULES = ROOT / ".dev/dots/node_modules"
ESC = "\x1b"


def snapshot(g, a, f, recent):
    from afk_sh import showcase
    from afk_sh.battle_view import wave_position

    def palette(h):
        if h < 0:
            return None
        uniform = g.get("uniform", {}).get(str(h))
        if uniform in showcase.UNIFORMS:
            return showcase.UNIFORMS[uniform][:2]
        skin = e.appearance(g, h)
        if skin is not None:
            spec = showcase.hero_parts(h, skin)
            return spec["main"], spec["accent"]

    t = g["elapsed"]
    heroes = [-1 if e.is_blank(u) else u.hero for u in a["team"]]
    actions = []
    hits = []
    casts = a.get("casts", {})
    for index, event in enumerate(a["frames"]):
        age = round((t - event.at) * 1000)
        if age < -540:
            break
        if age >= 510 or event.actor < 0:
            continue
        src = event.actor
        if age < 430:
            hits.extend((age, j, n, src, mark == "!") for j, n, mark in event.hits)
        cast = casts.get(index) if src < 3 and heroes[src] == 2 else None
        skill = (cast[0] if cast else event.skill).removesuffix(" ✦")
        if skill in ("Tê cóng", "Sốc nhiệt", "Phá giáp", "Vỡ băng", "Thiêu đốt"):
            skill = ""
        if not skill and not -300 <= age < 310:
            continue
        target = next((j for j, n, _ in event.hits if n <= 0 and (j < 3) != (src < 3)), None)
        if target is None:
            if not skill:
                continue
            target = next((j for j, n, _ in event.hits if n > 0), src)
        variant = 0
        if src < 3 and skill and heroes[src] >= 0:
            variant = next(
                (n for n in range(6) if kits.skill(heroes[src], "a" + str(n))["name"] == skill), 0
            )
        targets = list(dict.fromkeys(j for j, n, _ in event.hits if j >= 3 and n <= 0))
        actions.append(dict(age=age, actor=src, target=target, targets=targets, skill=skill, variant=variant))
        if src < 3 and heroes[src] == 2 and skill and variant == 4:
            actions[-1]["element"] = cast[1] if cast else kits.active(g, 2, "a4")[5]
    special = g.get("_foe")
    zone = ((g["stage"] - 1) // 10) % 10
    return dict(
        clock=round(t * 1000),
        duration=round(a["duration"] * 1000) if "duration" in a else None,
        position=None if "_foe" in g else wave_position(g),
        zoneName=e.ZONE[zone],
        reduced=g.get("effects") == "low",
        victory=round((t - a["frames"][-1].at) * 1000) if not any(f.mobs) and a.get("win") else -1,
        phase=f.phase,
        stage=g["stage"],
        mana=[v / 100 for v in f.mana],
        kind={"fire": 10, "ice": 11, "bolt": 12, "holy": 13, "rune": 14, "serpent": 15}.get(
            special
        ),
        heroes=heroes,
        palettes=[palette(h) for h in heroes],
        bramSkin=e.appearance(g, 0),
        uniform=g.get("uniform", {}).get("0", 0),
        levels=[g["level"][h] if h >= 0 else 0 for h in heroes],
        ranks=[forms.current(g, h) if h >= 0 else 0 for h in heroes],
        hp=[v / max(1, u.hp) for u, v in zip(a["team"], f.hp)],
        mobs=[v / max(1, m) for v, m in zip(f.mobs, a["frames"][0].mobs)],
        enemy=sum(f.mobs) / max(1, a.get("enemy", sum(a["frames"][0].mobs))),
        zone=zone,
        boss=g["boss"],
        name=foes.FOES[special]["name"]
        if special in foes.FOES
        else e.boss_name(g["stage"])
        if g["boss"]
        else f"Quái {sum(v > 0 for v in f.mobs)}/{len(f.mobs)}",
        actions=actions,
        hits=hits,
    )


def tmux(*args):
    return subprocess.check_output(
        ["tmux", *args], stderr=subprocess.DEVNULL, timeout=1, text=True
    ).strip()


def supported():
    if not sys.stdout.isatty() or os.name == "nt":
        return False
    term = os.getenv("TERM", "")
    if os.getenv("TMUX"):
        term = tmux("display-message", "-p", "#{client_termname}")
    return term in ("xterm-ghostty", "xterm-kitty") or (
        not os.getenv("TMUX") and os.getenv("TERM_PROGRAM") == "ghostty"
    )


def start():
    env = dict(os.environ, NODE_PATH=str(NODE_MODULES))
    return subprocess.Popen(
        ["node", str(Path(__file__).with_name("dots.cjs")), str(HTML)],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        env=env,
    )


def packet(command, payload="", mux=False):
    data = ESC + "_G" + command + (";" + payload if payload else "") + ESC + "\\"
    if mux:
        return ESC + "Ptmux;" + data.replace(ESC, ESC + ESC) + ESC + "\\"
    return data


class Canvas:
    def __init__(self):
        self.proc = None
        self.pane = os.getenv("TMUX_PANE") if os.getenv("TMUX") else None
        self.previous = None
        self.pos = None
        self.check = 0
        self.ratio = 2
        self.id = 1000000 + 2 * os.getpid()
        self.failed = False
        self.visible = False

    def setup(self):
        if not HTML.exists() or not shutil.which("node") or not supported():
            return False
        if self.pane:
            self.previous = tmux("show-options", "-pv", "-t", self.pane, "allow-passthrough")
            tmux("set-option", "-p", "-t", self.pane, "allow-passthrough", "on")
        self.proc = start()
        return True

    def clear(self):
        if self.visible:
            sys.stdout.write(packet(f"a=d,d=I,i={self.id},q=2", mux=bool(self.pane)))
            sys.stdout.flush()
            self.visible = False

    def close(self):
        self.clear()
        if self.pane and self.previous is not None:
            try:
                tmux(
                    "set-option",
                    "-p" if self.previous else "-pu",
                    "-t",
                    self.pane,
                    "allow-passthrough",
                    *([self.previous] if self.previous else []),
                )
            except (OSError, subprocess.SubprocessError):
                pass
            self.previous = None
        if self.proc:
            self.proc.stdin.close()
            try:
                self.proc.wait(timeout=2)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait()
            self.proc.stdout.close()
            self.proc = None

    def place(self, w, rows, top, offset=0):
        left = 0
        if self.pane:
            if time.monotonic() > self.check:
                vals = tmux(
                    "display-message",
                    "-p",
                    "-t",
                    self.pane,
                    "#{pane_left} #{pane_top} #{client_cell_width} #{client_cell_height} #{pane_active} #{window_active} #{status-position} #{status}",
                ).split()
                self.check = time.monotonic() + 0.4
                self.pos = vals
            x, y, cw, ch, active, window, position, status = self.pos
            if active != "1" or window != "1":
                return None
            left = int(x)
            top += int(y)
            if position == "top" and status != "off":
                top += int(status) if status.isdigit() else 1
            if int(cw) > 0 and int(ch) > 0:
                self.ratio = int(ch) / int(cw)
        else:
            import fcntl
            import termios

            nr, nc, px, py = struct.unpack("HHHH", fcntl.ioctl(1, termios.TIOCGWINSZ, bytes(8)))
            if px and py and nr and nc:
                self.ratio = py * nc / (px * nr)
        w -= offset
        left += offset
        aspect = (1 if offset else 304 / 126) * self.ratio
        cols = min(w - 2, round(rows * aspect))
        height = min(rows, max(1, round(cols / aspect)))
        return left + 1 + (w - cols) // 2, top + (rows - height) // 2, cols, height

    def transfer(self, image, pos):
        """Upload offscreen, then place in one write at a fixed terminal position."""
        x, y, cols, height = pos
        next_id = self.id ^ 1
        seq = []
        for j in range(0, len(image), 4096):
            header = f"a=t,f=100,i={next_id}," if not j else ""
            more = int(j + 4096 < len(image))
            seq.append(packet(header + f"q=2,m={more}", image[j : j + 4096], bool(self.pane)))
        # tmux may redraw the status bar or move the cursor between PNG chunks.
        # Never leave the cursor parked at the image origin across chunks.
        swap = f"{ESC}7{ESC}[{y};{x}H"
        swap += packet(f"a=p,i={next_id},p=1,c={cols},r={height},C=1,q=2")
        if self.visible:
            swap += packet(f"a=d,d=I,i={self.id},q=2")
        swap += ESC + "8"
        if self.pane:
            swap = ESC + "Ptmux;" + swap.replace(ESC, ESC + ESC) + ESC + "\\"
        self.id = next_id
        self.visible = True
        return "".join(seq) + swap

    def frame(self, state, w, rows, top):
        if self.failed:
            return ""
        try:
            if not self.proc and not self.setup():
                self.failed = True
                return ""
            pos = self.place(w, rows, top, state.get("wardrobeLeft", 0))
            if not pos:
                self.clear()
                return ""
            self.proc.stdin.write(json.dumps(state).encode() + b"\n")
            self.proc.stdin.flush()
            if not select.select([self.proc.stdout], [], [], 6)[0]:
                raise TimeoutError
            image = self.proc.stdout.readline().decode().strip()
            if not image.startswith("iVBOR"):
                raise ValueError("No PNG")
            return self.transfer(image, pos)
        except (OSError, ValueError, subprocess.SubprocessError):
            self.failed = True
            self.close()
            return ""


def shot(h, k, frame):
    t = frame * 40
    d = t - 640
    b = t - 1600
    variant = [4, 2, 4, 4, 2, 5, 3, 5, 4, 5][h]
    name = kits.skill(h, "a" + str(variant))["name"]
    monster = e.MONSTER[k] if k < 10 else list(foes.FOES.values())[k - 10]["name"]
    skill = [
        "Nanh trăng",
        "Đá lở",
        "Rễ gai",
        "Thủy triều",
        "Siêu âm",
        "Hút hồn",
        "Băng chấn",
        "Bão cánh",
        "Phán xét",
        "Long tức",
        "Hỏa ngục",
        "Bão tuyết",
        "Sét lan",
        "Thiên phạt",
        "Cổ ấn",
        "Nọc độc",
    ][k]
    hit = [(d, 3, -2486, 0, True), (b, 0, -316, 3, False)]
    actions = [
        dict(actor=0, age=d, skill=name, target=3, variant=variant),
        dict(actor=3, age=b, skill=skill, target=0, variant=0),
    ]
    hp = 0.84 if d < 0 else 0.53
    return dict(
        heroes=[h, (h + 1) % 10, (h + 3) % 10],
        levels=[200, 150, 100],
        ranks=[4, 3, 2],
        hp=[1 if b < 0 else 0.68, 0.7, 0.91],
        mana=[0.96 if d < 0 else 0.08, 0.61, 0.24],
        clock=t,
        duration=2120,
        stage=10 * k + 5 if k < 10 else 100,
        zone=k % 10,
        boss=True,
        name=monster,
        mobs=[hp],
        enemy=hp,
        phase=2,
        kind=k,
        hits=[z for z in hit if 0 <= z[0] <= 430],
        actions=[a for a in actions if -530 <= a["age"] < 510],
    )


def demo():
    if not sys.stdin.isatty() or not supported():
        raise SystemExit("Mở afk dots trong Ghostty hoặc Kitty.")
    import termios
    import tty

    from afk_sh.ui import key

    tty_state = termios.tcgetattr(0)
    canvas = Canvas()
    try:
        tty.setcbreak(0)
        sys.stdout.write(ESC + "[?1049h" + ESC + "[?25l")
        frame = 0
        paused = False
        pair = 0
        original = False
        while True:
            w, h = shutil.get_terminal_size()
            tick = time.monotonic()
            scene = (
                dict(demo=True, time=frame * 40) if original else shot((pair + 4) % 10, pair, frame)
            )
            data = canvas.frame(scene, w, h - 3, 2)
            title = (
                "Vực Băng · Gấu Thủ Lĩnh"
                if original
                else f"Diễn chiêu   {pair + 1:02}/16  ·  {e.HERO[(pair + 4) % 10]}  /  {scene['name']}"
            )
            if canvas.failed:
                raise SystemExit(
                    "Không tải được battle-dots.html. Kiểm tra Chrome và playwright-core."
                )
            sys.stdout.write(
                data
                + ESC
                + f"[1;1H{ESC}[K AFK.sh   /   {title}"
                + f"{ESC}[{h - 1};1H ← → Đổi cặp    Space Dừng/phát    V Bản web    Q Thoát"
            )
            sys.stdout.flush()
            k = key(max(0.001, 0.04 - (time.monotonic() - tick)))
            if k in ("q", "\x1b", "\x03"):
                break
            if k == " ":
                paused = not paused
            if k in ("left", "right", "v"):
                if k == "v":
                    original = not original
                else:
                    original = False
                    pair = (pair + (1 if k == "right" else -1)) % 16
                frame = 0
            elif not paused:
                frame = (frame + 1) % (144 if original else 53)
                if not frame and not original:
                    pair = (pair + 1) % 16
    finally:
        canvas.close()
        termios.tcsetattr(0, termios.TCSADRAIN, tty_state)
        sys.stdout.write(ESC + "[?25h" + ESC + "[?1049l")
        sys.stdout.flush()
