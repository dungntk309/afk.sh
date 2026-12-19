"""Mobile adapter. Keep all decisions and reward calculations in the game engine."""

import json
import time

from afk_sh import ascend, bram, cloud, events, forge, iris, kits, onboard, showcase, studio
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
    if cmd == "omni" and page in ("ascend", "stars"):
        return ascend.toggle_omni(g)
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
    if cmd == "continue" and page in ("tower", "dungeon") and page in pg.menu_of(g):
        pg.rows(g, page, h)  # settle a tower season before validating the floor
        if page == "dungeon":
            if sub != g["dungeon_tab"] or j != g["dungeon_best"][sub]:
                return "Tầng đã thay đổi. Hãy chọn lại."
        elif sub != g["tower"] + 1 or j not in (0, 1, 2):
            return "Tầng đã thay đổi. Hãy chọn lại."
        return pg.act(g, page, j, h, battles)
    if cmd == "act" and page in pg.menu_of(g) and page != "reset":
        if 0 <= j < len(pg.rows(g, page, h)[1]):
            return pg.act(g, page, j, h, battles)
    return ""


def battle(fight):
    return dict(
        frames=fight["frames"],
        bramEffects=list(bram.enemy_effects(fight)),
        bram_casts={i: cast for i, cast in fight.get("casts", {}).items()
                    if i < len(fight["frames"]) and fight["frames"][i].actor in range(3)
                    and fight["team"][fight["frames"][i].actor].hero in (0, 2, 3)},
        iris=[shot for i, f in enumerate(fight["frames"]) if (shot := iris.event(fight, i, f))],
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
            equipment=showcase.sprite_gear(g, i),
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
        companion=[g["pet"], g["pets"][g["pet"]] >= 10] if g["pet"] >= 0 else None,
        zone=e.ZONE[z],
        monster=z,
        foe=e.boss_name(g["stage"]) if g["boss"] else e.MONSTER[z],
        pending=e.loot_count(g["pending"]),
        boxes=e.loot_count(g),
        seconds=g["pending"]["seconds"],
        keys=e.keys(g),
        log=[msg + (f" ×{n}" if n > 1 else "") for msg, n in g.get("history", [])[-10:]] or g["log"][-10:],
        pages=[
            [p, pg.label(p), onboard.available(g, p), onboard.OPEN_AT.get(p), pg.ready(g, p)]
            for p in pg.MENU
            if p != "reset"
        ],
    )
    if page in pg.menu_of(g) and page != "reset":
        v["panel"] = pg.rows(g, page, h)
        if page in ("ascend", "stars"):
            v["omni"] = ascend.omni_label(g).replace("[U] ", "")
        if page == "trip":
            v["runner"] = g["mission"][:3] if g["mission"] else [h, None, 0]
        if page == "stars":
            v["canStar"] = [events.can_star(g, k) for k in e.owned(g)]
        if page == "dungeon":
            v["cursor"] = pg.dungeon_cursor(g)
            v["canClimb"] = pg.next_floor(g, page, v["cursor"] - 1, True) > 0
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
        colors = palette(g, h)
        if 0 <= idx <= len(looks):
            colors = None
            if skin is not None:
                spec = showcase.hero_parts(h, skin)
                colors = [spec["main"], spec["accent"]]
        v["preview"] = dict(hero=h, skin=skin, palette=colors)
    if page == "pets" and "panel" in v:
        pet = idx if 0 <= idx < len(e.PETS) else max(0, g["pet"])
        v["petArt"] = [pet, g["pets"][pet] >= 10]
    if page == "heroes":
        v["gear"] = [[-i - 1, e.label(x)] for i, x in enumerate(g["gear"][h]) if x]
    if page == "bag":
        start = max(0, min(start, (len(g["bag"]) - 1) // 20 * 20))
        v.update(
            start=start,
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
    if battles and page in ("tower", "dungeon"):
        choice = r.get("j", 0)
        floor = pg.next_floor(g, page, choice, battles[-1][3]["win"])
        if floor:
            v["climb"] = dict(page=page, floor=floor,
                              j=choice if page == "tower" else floor - 1,
                              sub=floor if page == "tower" else g["dungeon_tab"])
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
