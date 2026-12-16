"""Load bundled data and optional JSON additions without executing mod code."""

import json
import os
from pathlib import Path


def read(name):
    return json.loads((Path(__file__).parent / "data" / f"{name}.json").read_text(encoding="utf8"))


heroes = read("heroes")
monsters = read("monsters")
skills = read("skills")
items = read("items")
themes = read("themes")
cosmetics = read("cosmetics")
mod = os.environ.get("AFK_MOD")
if mod:
    patch = json.loads(Path(mod).read_text(encoding="utf8"))

    def clean(x):
        if isinstance(x, str) and not x.isprintable():
            raise ValueError("Invalid text in mod")
        if isinstance(x, dict):
            for k, v in x.items():
                clean(k)
                clean(v)
        if isinstance(x, list):
            for v in x:
                clean(v)

    clean(patch)
    for extra in patch.get("heroes", []):
        kit = extra["kit"]
        if kit not in range(8):
            raise ValueError("Invalid kit")
        hero = {**heroes[kit], **extra}
        if hero["unlock"] < heroes[-1]["unlock"] or len(hero["items"]) != 3:
            raise ValueError("Invalid hero unlock or items")
        heroes.append(hero)
    for n, values in patch.get("monsters", {}).items():
        if not 0.25 <= values.get("boss", 1) <= 5:
            raise ValueError("Invalid multiplier")
        monsters[int(n)].update(values)
    for n, name in patch.get("skills", {}).items():
        if isinstance(name, dict):
            if not 0.1 <= name["damage"] <= 10:
                raise ValueError("Invalid skill damage")
            skills["damage"][int(n)] = name["damage"]
            name = name["name"]
        skills["names"][int(n)] = name
    for n, names in patch.get("items", {}).items():
        if len(names) != 3:
            raise ValueError("Expected three names")
        heroes[int(n)]["items"] = names
