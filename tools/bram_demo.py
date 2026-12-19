"""Export Bram's real wardrobe and combat frames, using a disposable party."""

from unittest.mock import patch

from afk_sh import progress
from tools.demo import e, party, picture, ui


def render(battle=False):
    g = party()
    g["reborn"][0] = 1
    g["effects"] = "ultra"
    w, h = (112, 34) if battle else (120, 44)
    if battle:
        g.update(frontier=65, best=64, record=64, seed=5)
        with patch.object(e, "keys", lambda g, s=None: 1):
            e.challenge(g)
    frames = []
    dt = 0.08 if battle else 0.16
    for tick in range(64 if battle else 16):
        with patch("time.monotonic", return_value=tick * dt):
            if battle:
                e.advance(g, dt)
                lines = ui.combat(g, w, h)
            else:
                lines = progress.panel(g, "wardrobe", 0, 0, h, w)
            im = picture(
                lines,
                w,
                h,
                "AFK.sh   /   BRAM   /   " + ("BOSS" if battle else "TINH QUÂN BẮC ĐẨU"),
            )
            frames.append(im.quantize(128))
    name = "battle" if battle else "wardrobe"
    frames[0].save(
        f"docs/bram-{name}.gif",
        save_all=True,
        append_images=frames[1:],
        duration=round(dt * 1000),
        loop=0,
    )


if __name__ == "__main__":
    render()
    render(True)
