"""Write core/data/tables.json: every table afk-core gets from Python, for the
Rust CLI and the WASM build that run without Python.

    python3 tools/export_tables.py          # write
    python3 tools/export_tables.py --check  # exit 1 when the file is stale

The week's featured skins and title are left out (afk-core computes them from
the date like events.week). tests/test_native_tables.py checks the file.
"""

import json
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "core" / "data" / "tables.json"


def tables():
    if os.environ.get("AFK_MOD"):
        raise SystemExit("export_tables: unset AFK_MOD (the bundle holds the original data)")
    sys.path.insert(0, str(ROOT))
    from afk_sh import config, engine, events, loot, native, onboard

    ev = native.event_tables()
    ev.pop("featured")
    ev.pop("weekly")
    out = dict(
        data=native.team_data(),
        names=native.wave_names(),
        gear=native.gear_tables(),
        events=ev,
        fights=native.fight_tables(),
        endgame=native.endgame_tables(),
        steps=len(onboard.STEPS),
        view=dict(
            passive=loot.PASSIVE,
            version=__import__("afk_sh").__version__,
            difficulty=engine.DIFFICULTY,
        ),
        week=dict(
            skins=[s["id"] for s in events.SKINS],
            titles=config.cosmetics["weekly_titles"],
        ),
        pages=page_tables(),
        bar=bar_tables(),
    )
    return json.loads(json.dumps(out, ensure_ascii=False))


def bar_tables():
    """What afk_sh/statusbar.py draws with (cli/src/statusbar.rs)."""
    from afk_sh import battle_view, colors, forms, statusbar

    return dict(
        tier=colors.TIER,
        hero=colors.HERO,
        tint=battle_view.TINT,
        boss_art=battle_view.BOSS_ART,
        crown=battle_view.e.BOSS_CROWN,
        packs=[[pack[1] for pack in packs] for packs in battle_view.PACKS],
        sigils=forms.SIGILS,
        shot=statusbar.SHOT,
        forms=len(forms.NAMES),
        heroes=battle_view.e.HERO,
        monsters=battle_view.e.MONSTER,
        zones=battle_view.e.ZONE,
        chests=battle_view.e.CHEST,
        kits=[h["kit"] for h in battle_view.config.heroes],
        cap=battle_view.e.CAP,
    )


def page_tables():
    """What mobile/src/bridge.py's views read: the activity panels of progress.rows,
    the hero, bag and item pages (core/src/actions/pages.rs, core/src/mobile.rs)."""
    from afk_sh import (arena, ascend, chibi, colors, config, daily, endgame, engine, events, foes, forge,
                        journey, kits, loot, onboard, progress, runes, showcase, tactics, talents)

    looks = {}
    for h in range(len(engine.HERO)):
        skins = [None] + [s["id"] for s in events.every_skin(h)]
        looks[str(h)] = {"" if k is None else str(k): [row for row, _ in chibi.hero(h, k, 0, 8)]
                         for k in skins}
    return dict(
        pages=progress.PAGES,
        modes=progress.MODES,
        menu=progress.MENU,
        hints=progress.HINTS,
        stat=progress.STAT,
        routes=progress.ROUTES,
        open_at=onboard.OPEN_AT,
        hero=engine.HERO,
        role=engine.ROLE,
        zone=engine.ZONE,
        monster=engine.MONSTER,
        priority=engine.PRIORITY,
        difficulty=engine.DIFFICULTY,
        rarity=engine.RARITY,
        chest=engine.CHEST,
        book_names=[list(row) for row in engine.NAMES],
        pets=engine.PETS,
        evolved=engine.EVOLVED,
        pet_name=engine.PET_NAME,
        pet_step=engine.PET_STEP,
        pet_wheel=engine.PET_WHEEL,
        pet_sprite=engine.PET_SPRITE,
        pet_evolved=engine.PET_EVOLVED,
        boss_title=engine.BOSS_TITLE,
        traits=arena.TRAITS,
        stone_rate=engine.STONE_RATE,
        stone_from=engine.STONE_FROM,
        stone_icon=forge.STONE_ICON,
        daily_power=[list(x) for x in arena.DAILY],
        events=dict(
            pages=events.PAGES, max_stars=events.MAX_STARS, shards=events.SHARDS,
            skin_rarity=events.SKIN_RARITY, pity=events.PITY, odds=events.odds(True),
            omni_dust=ascend.OMNI_DUST, omni_daily=ascend.OMNI_DAILY,
            skins=[{k: s[k] for k in ("id", "hero", "name", "rarity", "stat", "value")}
                   for s in events.SKINS],
        ),
        endgame=dict(pages=endgame.PAGES, sets=endgame.SETS, buffs=endgame.BUFFS,
                     mods=endgame.MODS, rules=endgame.RULES, season=endgame.SEASON,
                     tower_power=endgame.TOWER_POWER, theme_mark=endgame.THEME_MARK),
        journey=dict(nodes=journey.NODES, events=[list(x) for x in journey.EVENTS]),
        daily=dict(segments=[list(s[:3]) for s in daily.SEGMENTS], prizes=daily.PRIZES,
                   rolls=daily.ROLLS, bonus=[list(b) for b in daily.BONUS], tiers=daily.TIERS),
        kits=dict(
            kits=kits.KITS, tiers=kits.TIERS, reset=kits.RESET, a_max=kits.A_MAX,
            p_max=kits.P_MAX, targets=kits.TARGETS, fx=kits.FX, special=kits.SPECIAL,
            stat=kits.STAT, kit_of=[kits.KITS.index(kits.kit_of(h)) for h in range(len(engine.HERO))],
        ),
        tactics=dict(rows=tactics.ROWS, rules=tactics.RULES,
                     branches=[list(b) for b in tactics.BRANCHES]),
        albums=[[n, s, list(t)] for n, s, t in talents.ALBUMS],
        album_totals=[60, len(config.monsters), 100, 9, len(config.cosmetics["skins"])],
        forge=dict(sets=forge.SETS, ascend=forge.ASCEND, reroll_dust=forge.REROLL_DUST,
                   affixes=config.items["affixes"], legend=[list(x[:2]) for x in loot.LEGEND]),
        runes=dict(dungeons=runes.DUNGEONS, floors=runes.FLOORS, tickets=runes.TICKETS,
                   set_size=runes.SET_SIZE, max_level=runes.MAX_LEVEL),
        foes={k: dict(name=v["name"], title=v["title"]) for k, v in foes.FOES.items()},
        foe_keys=list(foes.FOES),
        daily_foes=foes.DAILY,
        dungeon_foes=foes.DUNGEON,
        ascend=dict(seals=ascend.SEALS, marks=ascend.MARKS, day_mark=ascend.DAY_MARK,
                    rebirths=ascend.REBIRTHS),
        colors=dict(hero=colors.HERO),
        palette=[[colors.HERO[h], showcase.HERO[h].get("accent")]
                 for h in range(len(engine.HERO))],
        skin_palette={str(k): [v.get("main"), v.get("accent")] for k, v in showcase.SKIN.items()},
        uniforms={str(k): list(v[:2]) for k, v in showcase.UNIFORMS.items()},
        looks=looks,
    )


def text():
    return json.dumps(tables(), ensure_ascii=False, indent=1) + "\n"


if __name__ == "__main__":
    new = text()
    if "--check" in sys.argv:
        old = OUT.read_text(encoding="utf8") if OUT.exists() else ""
        sys.exit(0 if old == new else 1)
    OUT.write_text(new, encoding="utf8")
    print(OUT, len(new))
