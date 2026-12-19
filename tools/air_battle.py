"""Render the wide colour encounter using an isolated party and the real combat clock."""

from unittest.mock import patch

from afk_sh import engine as e
from afk_sh import ui
from tools import demo


def render():
    g = demo.party()
    g["reborn"][0] = 1
    g.update(frontier=65, best=64, record=64, seed=5, effects="normal")
    with patch.object(e, "keys", lambda *_: 1):
        e.challenge(g)
    frames = []
    w, h = 166, 46
    with patch.multiple(demo, CELL_W=9, CELL_H=19):
        for i in range(72):
            with patch("time.monotonic", return_value=i * 0.08):
                e.advance(g, 0.08)
                lines = ui.combat(g, w, h)
                im = demo.picture(lines, w, h, "AFK.sh     /     VỰC BĂNG     •     65")
                if not i:
                    im.save("docs/battle-air15.png")
                frames.append(im.quantize(192))
    frames[0].save(
        "docs/battle-air15.gif", save_all=True, append_images=frames[1:], duration=80, loop=0
    )


if __name__ == "__main__":
    render()
