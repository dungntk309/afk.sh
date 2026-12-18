"""Mobile adapter. Keep all decisions and reward calculations in the game engine."""

import json
import time

from afk_sh import cloud, events, forge, forms, kits, onboard, pixel, showcase, studio
from afk_sh import engine as e
from afk_sh import progress as pg


def candidate(payload, rev, save, op):
    head, history, previous = cloud.unpack(payload)
    return cloud.prepare_write(json.loads(save), head, rev, history, previous, op)[0]


def restore(payload):
    game, _, op = cloud.unpack(payload)
    e.encounter(game)
    e.team_cp(game)
    return json.dumps([json.dumps(game), op])


def item_at(g, h, index):
    return g["bag"][index] if index >= 0 else g["gear"][h][-index - 1]


def action(g, page, h, cmd, j, idx, sub, battles):
    if cmd == "look":
        return studio.outfit(g, h, idx)
    if cmd == "claim":
        return e.claim(g)
    if cmd == "open":
        items = e.open_boxes(g, j)
        return "\n".join(map(e.label, items)) or "Kho trống"
    if cmd == "best":
        return e.equip_best(g)
    if cmd == "equip":
        return e.equip(g, idx)
    if cmd == "forge":
        msg = forge.apply(g, item_at(g, h, idx), j)
        e.changed(g)
        return msg
    if cmd == "up":
        return e.upgrade(g, h, bool(j))
    if cmd == "boss":
        return e.challenge(g)
    if cmd == "auto":
        g["auto"] = not g["auto"]
        return "Tự đánh boss " + ("bật" if g["auto"] else "tắt")
    if cmd == "swap":
        if g["mission"] and g["mission"][0] == h:
            return "Đang viễn chinh"
        if h in g["team"]:
            g["team"][g["team"].index(h)] = g["team"][j]
        g["team"][j] = h
        e.changed(g)
        return f"{e.HERO[h]} vào vị trí {j + 1}"
    if cmd == "dungeon":
        g["dungeon_tab"] = j
    if cmd in ("place", "branch", "refund"):
        if cmd == "refund":
            msg = kits.reset(g, h)
        elif cmd == "place":
            msg = kits.place(g, h, kits.ids(h)[idx])
        else:
            msg = kits.choose(g, h, kits.ids(h)[idx], j, sub)
        e.changed(g)
        return msg
    if cmd == "act" and page in pg.menu_of(g) and page != "reset":
        if 0 <= j < len(pg.rows(g, page, h)[1]):
            return pg.act(g, page, j, h, battles)
    return ""


def battle(fight):
    return dict(
        frames=fight["frames"],
        duration=fight["duration"],
        win=fight["win"],
        party=[u.hero if u.hp else -1 for u in fight["team"]],
        variants=[
            {
                kits.skill(u.hero, sid)["name"]: int(sid[1:])
                for sid in kits.ids(u.hero)
                if sid.startswith("a")
            }
            for u in fight["team"]
        ],
    )


def palette(g, hero):
    uniform = g.get("uniform", {}).get(str(hero))
    if uniform in showcase.UNIFORMS:
        return showcase.UNIFORMS[uniform][:2]
    skin = e.appearance(g, hero)
    if skin is not None:
        spec = showcase.hero_parts(hero, skin)
        return spec["main"], spec["accent"]


def view(g, page, h, idx, start):
    z = (g["stage"] - 1) // 10
    heroes = [
        dict(
            id=i,
            name=e.HERO[i],
            level=g["level"][i],
            stats=e.stats(g, i),
            cost=e.cost(g, i),
            skin=e.appearance(g, i),
            palette=palette(g, i),
        )
        for i in e.owned(g)
    ]
    v = {
        k: g[k]
        for k in (
            "gold",
            "xp",
            "coins",
            "dust",
            "stage",
            "boss",
            "best",
            "auto",
            "frontier",
            "team",
            "elapsed",
            "kills",
            "pin",
            "record",
            "count",
            "waves",
        )
    }
    v.update(
        battle(e.encounter(g)),
        heroes=heroes,
        zone=e.ZONE[z],
        monster=z,
        foe=e.boss_name(g["stage"]) if g["boss"] else e.MONSTER[z],
        pending=e.loot_count(g["pending"]),
        boxes=e.loot_count(g),
        seconds=g["pending"]["seconds"],
        keys=e.keys(g),
        log=g["log"][-30:],
        pages=[
            [p, pg.label(p), onboard.available(g, p), onboard.OPEN_AT.get(p), pg.ready(g, p)]
            for p in pg.MENU
            if p != "reset"
        ],
    )
    if page in pg.menu_of(g) and page != "reset":
        v["panel"] = pg.rows(g, page, h)
        if page == "skill":
            v.update(refund=kits.RESET, skills=len(kits.ids(h)))
            if 0 <= idx < v["skills"]:
                sid = kits.ids(h)[idx]
                v.update(detail=pg.skill_detail(g, h, sid), mods=kits.skill(h, sid).get("mods", []))
    if page == "training":
        v["moves"] = [kits.skill(h, sid)["name"] for sid in kits.ids(h) if sid.startswith("a")]
    if page == "wardrobe":
        looks = events.every_skin(h)
        skin = studio.costume(h, idx) if 0 <= idx <= len(looks) else e.appearance(g, h)
        gear = showcase.gear_tints(g, h)
        parts = tuple(gear.get(k) for k in ("armor", "helm", "weapon", "off"))
        v["preview"] = pixel.portrait(h, forms.current(g, h), 92, 96, skin, 0, parts, 0, 0)
    if page == "pets" and "panel" in v:
        pet = idx if idx >= 0 else max(0, g["pet"])
        v["petArt"] = [showcase.pet(pet, g["pets"][pet] >= 10, t / 2.5) for t in range(2)]
    if page == "heroes":
        v["gear"] = [[-i - 1, e.label(x)] for i, x in enumerate(g["gear"][h]) if x]
    if page == "bag":
        v.update(
            size=len(g["bag"]),
            bag=[
                [i, e.label(x), e.better(g, x)]
                for i, x in enumerate(g["bag"][start : start + 20], start)
            ],
        )
    if page == "item":
        item = item_at(g, h, idx)
        old = g["gear"][item[0]][e.target(g, item)]
        v.update(
            item=e.label(item),
            info=forge.summary(item),
            options=forge.options(item),
            old=e.label(old) if old and idx >= 0 else "",
        )
    return v


def run(save, request):
    r = json.loads(request)
    g = json.loads(save) if save else e.new()
    before = e.snapshot(g)
    e.sync(g, time.time())
    away = e.away(before, g)
    page, h, idx = r["page"], r["hero"], r["idx"]
    if h not in e.owned(g):
        h = e.owned(g)[0]
    selected = g["bag"][idx] if r.get("cmd") == "forge" and idx >= 0 else None
    battles = []
    msg = action(g, page, h, r.get("cmd"), r.get("j", 0), idx, r.get("sub", 0), battles)
    if r.get("cmd") == "equip":
        page = "bag"
    # A star upgrade may consume an earlier item in the inventory.
    if selected is not None:
        idx = next(i for i, x in enumerate(g["bag"]) if x is selected)
    v = view(g, page, h, idx, r["start"])
    v["idx"] = idx
    if r.get("cmd") == "practice":
        practice = studio.Practice(g)
        practice.g["team"] = [h, -1, -1]
        if r["sub"]:
            practice.skills[0] = f"a{r['sub'] - 1}"
        practice.elements[0] = r.get("element") or None
        stage = max(1, min(100, r["j"]))
        fight = e.arena.fight(practice.team(), e.effective(g, stage), True, 0)
        battles.append(("Luyện tập", stage, True, fight))
    special = {"fire": 10, "ice": 11, "bolt": 12, "holy": 13, "rune": 14, "serpent": 15}
    v["replays"] = []
    for name, stage, boss, fight, *key in battles:
        zone = (stage - 1) // 10 % 10
        v["replays"].append(
            dict(
                battle(fight),
                zone=zone,
                stage=stage,
                zoneName=e.ZONE[zone],
                boss=boss,
                label=name,
                monster=special.get(key[0], zone) if key else zone,
            )
        )
    return json.dumps(dict(save=json.dumps(g, separators=(",", ":")), view=v, msg=msg, away=away))
