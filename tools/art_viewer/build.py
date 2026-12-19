"""Run python3 -m tools.art_viewer.build, then deploy the printed directory."""
import json
import shutil
import tempfile
from pathlib import Path

from afk_sh import __version__, events, foes, showcase
from afk_sh import engine as e
from tools.web_gallery import build
from tools.art_viewer.replay import renderer, replays

docs = Path("docs")
out = Path(tempfile.mkdtemp(prefix="afk-art-"))
print(out, flush=True)
for f in Path(__file__).parent.glob("*.html"):
    shutil.copy(f, out)
for pattern in ["cast-*.png", "sprites.js", "cast.js", "chibi.js", "world.js", "pixel-hud.js"]:
    for f in (docs / "play").glob(pattern):
        shutil.copy(f, out)

media = {
    "battle-worlds/march.mp4": "Hành quân",
    "mist-hill.mp4": "Đồi Sương",
    "hero-skills.mp4": "Kỹ năng tướng",
    "terminal-skills.mp4": "Kỹ năng terminal",
    "duo-stage6.mp4": "Đội hình ải 6",
    "bram-hd.mp4": "Bram",
    "fantasy-forms.png": "Hình thái",
    "equipment.png": "Trang bị",
    "wardrobe.png": "Tủ đồ",
    "bram-ascended-hd.png": "Bram Hóa Thần",
}
for path in media:
    shutil.copy(docs / path, out)
skins = []
for h, hero in enumerate(e.HERO):
    for s in events.every_skin(h):
        spec = showcase.hero_parts(h, s["id"])
        skins.append(dict(h=h, skin=s["id"], name=s["name"], palette=[spec["main"], spec["accent"]]))
data = dict(heroes=e.HERO, pets=e.PETS, evolved=e.EVOLVED, skins=skins, monsters=e.MONSTER,
            bosses=[foes.FOES[k]["name"] for k in ("fire","ice","bolt","holy","rune","serpent")],
            media={Path(k).name:v for k,v in media.items()})
data["fights"] = list(replays(data["bosses"]))
(out / "replay.js").write_text(renderer((docs / "play/game.js").read_text()))
(out / "data.js").write_text("const library = " + json.dumps(data, ensure_ascii=False))
template = Path("tools/gallery-template.html").read_text()
template = template.replace('https://github.com/dungntk309/afk.sh#start-playing','/').replace('Cài game ↗','← Thư viện pixel')
terminal = json.dumps(build(), ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/")
(out / "terminal.html").write_text(template.replace("@VERSION@",__version__).replace("@DATA@",terminal))
