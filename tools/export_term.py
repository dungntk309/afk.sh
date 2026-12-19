"""Write cli/data/term.json: the static art and text tables the terminal
screens of the Rust `afk` draw with (cli/src/term/). Run after changing
afk_sh/data or a drawing module's constants; --check fails when stale."""

import json
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "cli" / "data" / "term.json"


def tables():
    if os.environ.get("AFK_MOD"):
        raise SystemExit("export_term: unset AFK_MOD (the bundle holds the original data)")
    sys.path.insert(0, str(ROOT))
    import importlib

    from unittest.mock import patch

    from afk_sh import cli, colors, config, onboard, showcase

    with patch.dict(os.environ, COLUMNS="80", NO_COLOR="1"):
        parser, commands = cli.parser_for_cli()
        help_text = {k: v.format_help() for k, v in {"": parser, **commands}.items()}

    def consts(name):
        """Every UPPER_CASE table of a module that JSON can hold."""
        module = importlib.import_module("afk_sh." + name)
        out = {}
        for key, value in vars(module).items():
            if not key.isupper() or key.startswith("_"):
                continue
            try:
                text = json.dumps(value, ensure_ascii=False, sort_keys=False)
            except (TypeError, ValueError):
                continue
            if isinstance(value, dict) and any(not isinstance(k, str) for k in value):
                value = {str(k): v for k, v in value.items()}
                text = json.dumps(value, ensure_ascii=False)
            out[key] = json.loads(text)
        return out

    modules = ["engine", "arena", "battle_view", "foes", "scenery", "choreography", "showcase",
               "bigscene", "vfx", "field_art", "panels", "ui", "progress", "onboard", "events",
               "kits", "forms", "loot", "forge", "runes", "daily", "endgame", "journey", "wheel",
               "catalog", "studio", "tactics", "talents", "ascend", "statusbar", "gallery",
               "replay", "dots", "pixel", "portraits", "motion", "chibi", "reports", "iris"]
    return json.loads(json.dumps(dict(
        help=help_text,
        consts={m: consts(m) for m in modules},
        heroes=config.heroes,
        monsters=config.monsters,
        cosmetics=config.cosmetics,
        skills=config.skills,
        items=config.items,
        themes=config.themes,
        colors=dict(mythic=colors.MYTHIC, title_ramps=colors.TITLE_RAMPS, titles=list(colors.TITLES)),
        showcase=dict(hero=showcase.HERO, skin={str(k): v for k, v in showcase.SKIN.items()},
                      uniforms={str(k): v for k, v in showcase.UNIFORMS.items()}),
        # the tutorial's text; the done checks are lambdas (core/src/actions/onboard.rs)
        steps=[[text, why] for text, why, _ in onboard.STEPS],
    ), ensure_ascii=False))


def main():
    text = json.dumps(tables(), ensure_ascii=False, separators=(",", ":")) + "\n"
    if "--check" in sys.argv:
        if not OUT.exists() or OUT.read_text(encoding="utf8") != text:
            raise SystemExit(f"{OUT} is stale: python3 tools/export_term.py")
        return
    OUT.write_text(text, encoding="utf8")
    print(OUT, len(text))


if __name__ == "__main__":
    main()
