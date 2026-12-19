"""Read-only playback of completed activities. Never run a fight or award loot here."""

from dataclasses import dataclass
from textwrap import wrap

from afk_sh import battle_view as view
from afk_sh import engine as e
from afk_sh.foes import FOES


def report(a):
    team = a["team"]
    frames = a["frames"]
    rows = []
    losses = []
    for i, u in enumerate(team):
        if e.is_blank(u):
            continue
        dealt = sum(
            -v for f in frames if f.actor == i for target, v, _ in f.hits if target >= 3 and v < 0
        )
        taken = sum(-v for f in frames for target, v, _ in f.hits if target == i and v < 0)
        healed = sum(
            v for f in frames if f.actor == i for target, v, _ in f.hits if target < 3 and v > 0
        )
        death = next((f.at for f in frames if not f.hp[i]), None)
        if death is not None:
            losses.append((death, e.HERO[u.hero]))
        state = f"gục {death:.1f}s" if death is not None else f"{frames[-1].hp[i]} HP"
        rows.append(
            f"{e.HERO[u.hero]:6}  {dealt / a['duration']:>8,.1f}  {dealt:>9,}  {taken:>9,}  {healed:>9,}  {state}"
        )
    if a["win"]:
        advice = "R xem lại diễn biến · AFK vẫn chạy"
    elif a["reason"] == "Hết giờ":
        advice = "Hết giờ · Thử tăng ATK hoặc tốc đánh."
    elif losses:
        at, hero = min(losses)
        advice = f"{hero} gục lúc {at:.1f}s · Thử tăng HP hoặc giảm sát thương nhận."
    else:
        advice = a["reason"]
    return [advice, "", "Tướng        DPS        Gây       Nhận        Hồi  Cuối trận", *rows]


@dataclass
class Replay:
    battles: list
    message: str
    source: str
    party: dict
    start: float
    speed: float
    prizes: list
    done: bool = False
    index: int = 0
    next_floor: int = 0
    auto: bool = False
    deadline: float = 0.0

    def restart(self, now):
        self.start, self.index, self.done = now, 0, False

    def render(self, now, w, h):
        while not self.done:
            name, stage, boss, a, *extra = self.battles[self.index]
            key = extra[0] if extra else None
            elapsed = (now - self.start) * self.speed
            if elapsed < a["duration"]:
                recent = [f for f in a["frames"] if f.at <= elapsed]
                f = recent[-1]
                who = (
                    "Tiếp cận"
                    if f.actor < 0
                    else e.HERO[a["team"][f.actor].hero]
                    if f.actor < 3
                    else "Địch"
                )
                foe = (
                    "Bản sao"
                    if self.source == "mirror"
                    else FOES[key]["name"]
                    if key
                    else e.boss_name(stage)
                    if boss
                    else f"Quái ×{sum(bool(v) for v in f.mobs)}"
                )
                lines = [
                    f" {name} · {foe} · {elapsed:.1f}s",
                    f" Đội {sum(f.hp):,} HP   Địch {sum(f.mobs):,} HP",
                ]
                if h >= 12 and w >= 56 and self.source != "mirror":
                    state = dict(self.party, stage=stage, boss=boss, elapsed=elapsed, _foe=key)
                    if (h >= 30 and w >= 100) or (
                        h >= 20 and w >= 80 and not state.get("_classic")
                    ):
                        from afk_sh import bigscene

                        lines.extend(bigscene.scene(state, a, f, recent, w, self.speed, height=h))
                    else:
                        lines.extend(view.scene(state, a, f, recent, w, self.speed))
                elif self.source == "mirror" and h >= 9:
                    for i, u in enumerate(a["team"]):
                        if not e.is_blank(u):
                            lines.append(
                                f" {e.HERO[u.hero]}  {f.hp[i]} HP   ↔   Bản sao {f.mobs[i]} HP"
                            )
                warning = a.get("warning")
                if warning and warning[0] - 3 <= elapsed < warning[0]:
                    lines.append(f" ! {warning[1]} sau {warning[0] - elapsed:.1f}s")
                else:
                    lines.append(f" {who}  {f.skill}  {view.effect(f)}")
                if h > len(lines) + 1:
                    lines.append(
                        f" {view.bar(sum(f.hp), a['hp'], 12)}    {view.bar(sum(f.mobs), a['enemy'], 12)}"
                    )
                return lines + [" Enter bỏ qua  F tua  Esc kết quả"]
            if self.index + 1 == len(self.battles):
                self.done = True
            else:
                self.start += a["duration"] / self.speed
                self.index += 1
        name, stage, boss, a, *_ = self.battles[-1]
        status = "THẮNG" if a["win"] else "THUA"
        left = sum(a["frames"][-1].mobs)
        heading = f" {status} · {name} · {a['duration']:.1f}s"
        detail = self.message if a["win"] else f"{a['reason']} · Địch còn {left:,} HP"
        if self.source == "ruins" and not a["win"]:
            detail += " · Mất buff"
        if self.prizes:
            footer = " Enter xem quà  R xem lại  Esc về"
        else:
            footer = " Enter về  R xem lại  H đội  I kho"
        if self.next_floor:
            if self.auto and not self.deadline:
                self.deadline = now + 1.2
            auto = "Dừng" if self.auto else "Tự đánh"
            footer = f" [N] Đi tiếp {self.next_floor}  [A] {auto}  Esc về"
            if len(footer) + 13 < w:
                footer += "  R xem lại"
        info = report(a)
        if self.source == "rush":
            info.insert(1, self.message)
        if len(self.battles) > 1:
            info.append("Chuỗi " + " · ".join(f"{b[3]['duration']:.1f}s" for b in self.battles))
        if not a["win"] and self.source == "tower":
            counters = [
                "Đổi thế đánh nếu thiếu sát thương.",
                "Gai phản đòn · Thử tăng kháng hoặc hút máu.",
                "Đòn mạnh · Thử Phòng thủ để tuyến trước trụ lâu hơn.",
                "Thiêu đốt cả đội · Tăng kháng hoặc thử Đột kích kết thúc sớm.",
                "Địa chấn sau 6s · Dùng Phòng thủ hoặc xếp tướng nhiều HP hàng trước.",
                "Bóng ma né đòn · Tăng tốc đánh hoặc chọn chiêu nhiều đòn.",
                "Giáp dày · Dùng xuyên giáp hoặc phối hợp Lửa và Sét.",
                "Boss hút máu · Tăng né tránh và giảm sát thương nhận.",
                "Băng giá · Kháng giúp giảm hiệu ứng chậm.",
                "Bão lửa sau 10s · Thử Đột kích để dồn sát thương.",
            ]
            info.insert(1, counters[(stage - 1) % 10])
            info.append(
                "Cùng đội và chiến thuật sẽ cho cùng kết quả. M → Chiến thuật để chỉnh đội."
            )
        body = [part for line in [detail, *info] for part in wrap("• " + line, w - 3, subsequent_indent="  ") or [""]]
        return [heading, *(" " + line for line in body[: h - 2]), footer]
