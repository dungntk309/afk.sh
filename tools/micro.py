"""Export the 65 encounter to an offline square-dot viewer."""

import base64
import json
from pathlib import Path
from unittest.mock import patch

from afk_sh import battle_view, field_art, forms, gallery, pixel
from afk_sh import engine as e
from afk_sh import motion as micro_rig
from tools import demo


def build():
    g = demo.party()
    g["reborn"][0] = 1
    g.update(frontier=65, best=64, record=64, seed=5, effects="normal")
    with patch.object(e, "keys", lambda *_: 1):
        e.challenge(g)
    poses = {}
    data = []

    def keep(key, draw):
        if key not in poses:
            grid = draw()
            # Crop symmetric empty columns while keeping the body centred.
            if key[0] != "boss":
                border = min(
                    min(x, len(row) - 1 - x)
                    for row in grid
                    for x, v in enumerate(row)
                    if v is not None
                )
                assert border and not any(grid[0]) and not any(grid[-1]), key
                if border > 1:
                    grid = [row[border - 1 : 1 - border] for row in grid]
            buf = bytes(v or 0 for row in grid for v in row)
            poses[key] = len(data)
            # Tiny indexed sprites have long runs of sky and solid colour.
            packed = bytearray()
            for color in buf:
                if packed and packed[-1] == color and packed[-2] < 255:
                    packed[-2] += 1
                else:
                    packed.extend((1, color))
            data.append([len(grid[0]), len(buf), base64.b64encode(packed).decode()])
        return poses[key]

    events = []
    for r in e.encounter(g)["frames"]:
        if r.actor < 0 or r.at > 5.76 or not r.hits:
            continue
        damage = sum(-n for _, n, _ in r.hits if n < 0)
        critical = any(mark == "!" for _, _, mark in r.hits)
        events.append([round(r.at * 1000), r.actor, damage, critical, r.skill.strip(), len(r.hits)])
    # Each slot uses the same event clock. Store each distinct pose only once
    # per costume, independently of the other two selected heroes.
    tracks = []
    frames = []
    for tick in range(144):
        e.advance(g, 0.04)
        a, f, _ = battle_view.state(g)
        phase = tick // 4 % 8
        party = []
        for j in range(4):
            # Start the follow-through at release, before the recorded hit.
            times = [
                (tick + 1) * 40 - at
                for at, i, _, _, skill, _ in events
                if i == j and skill != "Cháy"
            ]
            ms = min(times, key=lambda d: abs(d + 95), default=1000)
            cast = (
                -1
                if -300 <= ms < -145
                else 3
                if -145 <= ms < -20
                else 2
                if -20 <= ms < 65
                else 1
                if 65 <= ms < 135
                else 0
            )
            if j < 3:
                if -340 <= ms <= 180:
                    track = (ms, (ms + 340) // 80 % 8, cast)
                else:
                    track = (1000, phase, 0)
                if track not in tracks:
                    tracks.append(track)
                pose = tracks.index(track)
                hp = f.hp[j] / a["team"][j].hp
            else:
                paw = {
                    -1: (1, -1, 0, 8),
                    3: (-2, 0, -8, 10),
                    2: (-2, 1, -7, 3),
                    1: (-1, 1, -3, 0),
                    0: (0, 0, 0, 0),
                }[cast]
                pose = keep(
                    ("boss", phase, cast, f.phase),
                    lambda: field_art.bear(phase, cast > 0, f.phase >= 2, scale=2, paw=paw),
                )
                hp = f.mobs[0] / a["frames"][0].mobs[0]
            party.append([pose, round(hp, 4), cast])
        frames.append(party)
    specials = []
    bank = []
    trails = {}
    for j, names in enumerate(forms.NAMES):
        row = []
        actions = []
        for n in range(len(names)):
            ids = []
            for ms, phase, cast in tracks:
                rig = micro_rig.sample(j, ms)
                ids.append(
                    keep(
                        (j, n, phase, cast, rig),
                        lambda: pixel.sprite(
                            j,
                            n,
                            196,
                            96,
                            None,
                            0,
                            (None,) * 4,
                            phase,
                            cast,
                            pose=rig,
                            prop=micro_rig.prop,
                        ),
                    )
                )
            for idx, (ms, phase, _) in zip(ids, tracks):
                point = micro_rig.trail_point(j, n, micro_rig.sample(j, ms), phase)
                if point is not None:
                    trails[idx] = point
            row.append(ids)
            sequence = []
            for k, ms in enumerate(range(-540, 141, 40)):
                rig, hop, travel = micro_rig.special(j, ms)
                phase = k // 2 % 8
                cast = -1 if ms < -160 else 3 if ms < 0 else 2 if ms < 60 else 1
                idx = keep(
                    (j, n, phase, cast, rig),
                    lambda: pixel.sprite(
                        j,
                        n,
                        196,
                        96,
                        None,
                        0,
                        (None,) * 4,
                        phase,
                        cast,
                        pose=rig,
                        prop=micro_rig.prop,
                    ),
                )
                sequence.append((idx, hop, travel))
            actions.append(sequence)
        specials.append(actions)
        bank.append(row)
    return dict(
        roster=e.HERO,
        titles=forms.NAMES,
        levels=[1, *forms.LEVELS[1:]],
        bank=bank,
        specials=specials,
        trails=trails,
        spell=[forms.signature(i) for i in range(len(forms.NAMES))],
        events=events,
        poses=data,
        frames=frames,
        colors=["#" + gallery.xterm(i) for i in range(256)],
    )


if __name__ == "__main__":
    spec = build()
    template = Path(__file__).with_name("micro.html").read_text()
    Path("docs/battle-dots.html").write_text(
        template.replace("@DATA@", json.dumps(spec, separators=(",", ":")))
    )
