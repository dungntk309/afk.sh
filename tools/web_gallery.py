"""Generate the public Pages preview with python3 -m tools.web_gallery."""

import json
import random
from pathlib import Path
from unittest.mock import patch

from afk_sh import (
    __version__,
    battle_view,
    bigscene,
    colors,
    events,
    foes,
    forms,
    gallery,
    kits,
    pixel,
    showcase,
    studio,
    ui,
)
from afk_sh import engine as e
from tools.form_art import portrait, sheet


def frame(rows):
    return gallery.to_html([gallery.paint(text, tints) for text, tints in rows])


def screen(lines):
    return gallery.to_html(
        [colors.rich(line, y, y == len(lines) - 1) for y, line in enumerate(lines)]
    )


def build():
    # Shared terminal frames, stored once for each distinct pose.
    frames = {}
    cards = []

    def add(section, name, subtitle, info, draw, hero="", tint=111, count=16):
        poses = [frames.setdefault(draw(i * 0.16), len(frames)) for i in range(count)]
        cards.append(
            dict(
                section=section,
                name=name,
                sub=subtitle,
                info=info,
                hero=hero,
                ink="#" + gallery.xterm(tint),
                poses=poses,
            )
        )

    for h, hero in enumerate(e.HERO):
        if h < len(forms.NAMES):
            for n, name in enumerate(forms.NAMES[h]):
                level = forms.LEVELS[n]
                add(
                    "Hình thái",
                    name,
                    hero + (f" · Lv{level}" if n else " · Gốc"),
                    "Hóa Thần · " + forms.signature(h)
                    if n == 4
                    else f"Đột phá Lv{level}"
                    if n
                    else "Diện mạo ban đầu",
                    lambda t: portrait(h, n, t),
                    hero,
                    colors.HERO[h],
                    len(pixel.ACTION),
                )
        for s in [None, *events.every_skin(h)]:
            skin = s["id"] if s else None
            rarity = s["rarity"] if s else -1
            add(
                "Trang phục",
                s["name"] if s else hero,
                hero if s else "Mặc định",
                events.SKIN_RARITY[rarity] + " · " + events.bonus(s["stat"], s["value"])
                if s
                else "Trang phục gốc",
                lambda t: (
                    portrait(h, 3, t, skin)
                    if h < len(forms.NAMES)
                    else frame(showcase.hero(h, skin, t, rarity))
                ),
                hero,
                showcase.RARITY_TINT[rarity] if s else colors.HERO[h],
                len(pixel.ACTION),
            )
        for n in range(6):
            sid = f"a{n}"
            skill = kits.skill(h, sid)
            add(
                "Kỹ năng",
                skill["name"],
                hero,
                skill["desc"],
                lambda t: frame(gallery.skill_panel(h, sid, (t / 1.28) % 1)[:-1]),
                hero,
                colors.HERO[h],
                8,
            )
    for j, name in enumerate(e.PETS):
        for evo in (False, True):
            add(
                "Thú",
                e.EVOLVED[j] if evo else name,
                ("Lv10 · " + name) if evo else "Đồng hành",
                e.PET_NAME[j] + (" · Hộ chủ" if evo else " → " + e.EVOLVED[j]),
                lambda t: frame(showcase.pet(j, evo, t)),
                tint=(showcase.EVO_TINT if evo else showcase.PET_TINT)[j],
            )
    for stage in range(1, 101):
        zone = (stage - 1) // 10
        tint = battle_view.boss_tint(stage)
        crown = (e.BOSS_CROWN[(stage - 1) % 10] or "♛") * 3
        add(
            "Boss",
            e.boss_name(stage),
            e.ZONE[zone],
            f"Ải {stage} · {e.boss_trait(stage)}",
            lambda t: frame(
                [
                    gallery.label(crown, 16, (221, True)),
                    *bigscene.beast_rows(zone, t, 0, (tint, False), True),
                ]
            ),
            tint=tint,
            count=10,
        )
    for key, b in foes.FOES.items():
        add(
            "Boss",
            b["name"],
            "Hầm ngục" if key in ("rune", "serpent") else "Boss ngày",
            b["title"],
            lambda t: frame(foes.big(key, t)),
            tint=b["tint"],
            count=10,
        )

    random.seed(11)
    g = e.new()
    g.update(
        owned=[0, 1, 2],
        team=[0, 1, 2],
        record=64,
        stage=65,
        best=64,
        frontier=65,
        boss=True,
        effects="ultra",
        pet=0,
        skins=[1, 3, 5],
        appearance={"0": 1, "1": 3, "2": 5},
        books=999,
    )
    g["pets"][0] = 10
    for h in g["team"]:
        g["level"][h] = 140
        g["breaks"][h] = 13
        g["sp_bonus"][h] = 80
        for slot in range(len(e.SLOT)):
            item = e.roll(60, 3, target=(h, slot))
            item[4] = 125
            g["gear"][h][slot] = item
        kits.auto(g, h)
    battle = e.encounter(g)
    scenes = []
    mobile = []
    for i in range(min(64, int(battle["duration"] / 0.16))):
        t = i * 0.16
        recent = [f for f in battle["frames"] if f.at <= t]
        scenes.append(
            screen(bigscene.scene(dict(g, elapsed=t), battle, recent[-1], recent, 112, now=t))
        )
        mobile.append(screen(battle_view.scene(dict(g, elapsed=t), battle, recent[-1], recent, 72)))
    with patch("time.monotonic", return_value=0.85):
        screens = {
            "Trận đấu": ui.combat(g, 112, 34),
            "Phòng tập": studio.Practice(g).render(g, 96, 24, 0),
            "Kỹ năng": ui.pg.panel(g, "skill", 0, 0, 24, 100),
            "Tủ đồ": ui.pg.panel(g, "wardrobe", 2, 0, 24, 96),
            "Tiến hóa": studio.Dialog("pet", 0, 0).render(g, 72, 24, 0.85),
        }
        screens = {k: screen(v) for k, v in screens.items()}
    return dict(
        cards=cards,
        frames=list(frames),
        scenes=scenes,
        mobile=mobile,
        screens=screens,
        heroes=e.HERO,
    )


if __name__ == "__main__":
    Path("docs/fantasy-forms.png").write_bytes(sheet())
    Path("docs/form-preview.png").write_bytes(sheet(3))
    data = json.dumps(build(), ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/")
    template = Path(__file__).with_name("gallery-template.html").read_text(encoding="utf8")
    Path("docs/gallery.html").write_text(
        template.replace("@VERSION@", __version__).replace("@DATA@", data), encoding="utf8"
    )
