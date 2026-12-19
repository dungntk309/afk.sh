"""In-process adapter for Rust combat, farm projections and progression."""

import ctypes
import json
import sys
from functools import lru_cache

from afk_sh import arena, config

LIB = arena.CORE_LIB


@lru_cache(1)
def library():
    lib = ctypes.CDLL(str(LIB))
    lib.afk_fight.argtypes = [ctypes.c_char_p]
    lib.afk_fight.restype = ctypes.c_void_p
    lib.afk_auto.argtypes = [ctypes.c_char_p]
    lib.afk_auto.restype = ctypes.c_void_p
    lib.afk_unit.argtypes = [ctypes.c_char_p]
    lib.afk_unit.restype = ctypes.c_void_p
    lib.afk_rates.argtypes = [ctypes.c_char_p, Int]
    lib.afk_rates.restype = ctypes.c_void_p
    lib.afk_free.argtypes = [ctypes.c_void_p]
    lib.afk_free.restype = None
    lib.afk_milestone.argtypes = [Int, Int]
    lib.afk_milestone.restype = ctypes.c_void_p
    lib.afk_climb.argtypes = [Int] * 4
    lib.afk_climb.restype = Experience
    lib.afk_reward.argtypes = [Bonuses, Int]
    lib.afk_reward.restype = Reward
    lib.afk_xp_limit.argtypes = [Int]
    lib.afk_xp_limit.restype = Int
    lib.afk_wave.argtypes = (
        [ctypes.c_uint64] * 4 + [Int, Int, ctypes.c_bool] + [ctypes.c_double] * 3
    )
    lib.afk_wave.restype = Drops
    if hasattr(lib, "afk_advance"):
        lib.afk_advance.argtypes = [ctypes.c_char_p]
        lib.afk_advance.restype = ctypes.c_void_p
    if hasattr(lib, "afk_weekend"):
        lib.afk_weekend.argtypes = [ctypes.c_double]
        lib.afk_weekend.restype = ctypes.c_int
    return lib


def request(*args, **kwargs):
    return json.dumps(snapshot(*args, **kwargs), ensure_ascii=False).encode()


def snapshot(team, stage, boss, variant, *, tower=False, start_hp=(), rule="", daily_tier=0):
    return dict(
        team=[u._replace(echo=bool(u.echo), ward=bool(u.ward), rage=bool(u.rage)) for u in team],
        kits=[arena.kit(u) for u in team],
        stage=stage,
        boss=bool(boss),
        variant=variant,
        floor=stage if tower is True else int(tower),
        rule=rule,
        daily=daily_tier,
        start=start_hp or None,
        boss_scale=config.monsters[((stage - 1) // 10) % 10]["boss"] if boss else 1,
        override_stats=None if arena.HP_MULT is None else (arena.HP_MULT, arena.ATK_MULT),
    )


def fight(team, stage, boss, variant, **kwargs):
    # Python saves can hold arbitrary-size integers. Only the fast path uses i64.
    if (
        not 1 <= stage <= 10_000
        or abs(variant) > 2**62
        or any(max(abs(u.hp), abs(u.atk)) > 10**14 for u in team)
        or any(abs(n) > 10**14 for n in kwargs.get("start_hp", ()))
    ):
        return arena.reference_fight(team, stage, boss, variant, **kwargs)
    lib = library()
    ptr = lib.afk_fight(request(team, stage, boss, variant, **kwargs))
    if not ptr:
        raise ValueError("afk-core rejected the battle snapshot")
    try:
        result = json.loads(ctypes.string_at(ptr))
    finally:
        lib.afk_free(ptr)
    return decode_fight(result, team, kwargs.get("rule"))


def decode_fight(result, team, rule=None):
    """An afk-core battle log as arena.fight returns it."""
    if result["warning"]:
        result["warning"] = tuple(result["warning"])
    result["casts"] = {int(k): tuple(v) for k, v in result["casts"].items()}
    result["frames"] = [
        arena.Frame(
            0 if src == -1 else t,
            tuple(hp),
            tuple(mobs),
            tuple(mana),
            src,
            tuple(map(tuple, hits)),
            skill,
            phase,
            tuple(ice),
            tuple(map(tuple, extra[0])) if extra else (),
        )
        for t, hp, mobs, mana, src, hits, skill, phase, ice, *extra in result["frames"]
    ]
    if result["duration"] == 2:
        result["duration"] = 2
    if rule == "sương":
        team = tuple(u._replace(speed=u.speed * 0.85) for u in team)
    result["team"] = team
    return result


Int = ctypes.c_int64


class Experience(ctypes.Structure):
    _fields_ = [(k, Int) for k in ("level", "personal", "held", "overflow")]


class Reward(ctypes.Structure):
    _fields_ = [("gold", Int), ("xp", Int), ("chance", ctypes.c_double)]


class Bonuses(ctypes.Structure):
    _fields_ = [
        ("tier", Int),
        ("runes", Int * 3),
        ("souls", Int),
        ("books", Int),
        ("codex", Int),
        ("pets", Int * 3),
        ("companion", Int),
    ]


def bonuses(g):
    # ctypes silently wraps oversized integers. Preserve old saves exactly.
    values = (g["difficulty"], g["depth"], g["souls"], g["pet"], *g["runes"][:3], *g["pets"][6:9])
    if any(type(v) is not int or abs(v) > 10**6 for v in values):
        return None
    return (
        g["difficulty"] + g["depth"],
        tuple(g["runes"][:3]),
        g["souls"],
        len(g["book"]),
        sum(n >= 100 for n in g["codex"].values()),
        tuple(g["pets"][6:9]),
        g["pet"],
    )


def reward(g, stage):
    values = bonuses(g)
    if values is None:
        from afk_sh.engine import reference_reward

        return reference_reward(g, stage)
    params = Bonuses(*values)
    result = library().afk_reward(params, stage)
    if max(abs(result.gold), abs(result.xp)) >= 2**62:
        from afk_sh.engine import reference_reward

        return reference_reward(g, stage)
    return result.gold, result.xp, result.chance


def climb(g, h, reference):
    from afk_sh.ascend import share_exp

    args = tuple(g[k][h] for k in ("level", "personal", "held", "breaks"))
    if not 1 <= args[0] <= 100000 or any(type(v) is not int or not 0 <= v <= 10**15 for v in args):
        return reference(g, h)
    if arena.BACKEND == "verify":
        expected = dict(g, **{k: g[k].copy() for k in ("level", "personal", "held")})
        reference(expected, h)
    result = library().afk_climb(*args)
    g["level"][h], g["personal"][h], g["held"][h] = result.level, result.personal, result.held
    if result.held != args[2] or result.overflow:
        share_exp(g, result.overflow)
    if arena.BACKEND == "verify" and expected != g:
        raise AssertionError(f"afk-core XP mismatch for hero {h}")
    return result.level - args[0]


class Drops(ctypes.Structure):
    _fields_ = [("coins", Int), ("key", Int), ("stones", Int * 4), ("seal", Int), ("chest", Int)]


def wave(g, stage, killed, coin_chance, key_chance, chest_chance):
    ids = tuple(g[k] for k in ("seed", "kills", "count", "cycles"))
    if any(type(v) is not int or not 0 <= v < 2**62 for v in ids):
        return None
    result = library().afk_wave(
        *ids, stage, killed, g.get("key_gap", 0) <= killed, coin_chance, key_chance, chest_chance
    )
    return result.coins, result.key, list(result.stones), bool(result.seal), result.chest


def rates(g, stage, team):
    values = bonuses(g)
    if (
        values is None
        or not 1 <= stage <= 100
        or not 0 <= values[0] < 100
        or any(max(abs(u.hp), abs(u.atk)) > 10**14 for u in team)
    ):
        return None
    return list(_rates(team, stage, values, arena.HP_MULT, arena.ATK_MULT))


@lru_cache(1024)
def _rates(team, stage, values, hp_override, atk_override):
    lib = library()
    payload = dict(
        battle=snapshot(team, stage, False, 0),
        bonuses=values,
        compensated=sys.version_info >= (3, 12),
    )
    ptr = lib.afk_rates(json.dumps(payload, ensure_ascii=False).encode(), stage)
    if not ptr:
        raise ValueError("afk-core rejected the forecast")
    try:
        rates = json.loads(ctypes.string_at(ptr))
        return tuple(rates) if any(rates) else (0, 0, 0)
    finally:
        lib.afk_free(ptr)


def unit(g, h, base, replace, at):
    from afk_sh import kits, loot, runes, tactics, talents

    gear = g["gear"][h].copy()
    if replace is not None:
        gear[replace[1] if at is None else at] = replace
    sockets = runes.hero_runes(g, h) if "rune_bag" in g else []
    loadout = kits.state(g, h)
    training = dict(
        mastery=g["mastery"][h] if h < len(g.get("mastery", ())) else 0,
        albums=talents.album_progress(g),
        breaks=g["breaks"][h] if "reborn" in g else 0,
        reborn=g["reborn"][h] if "reborn" in g else 0,
    )
    skin = g["skin"][h] if h < len(g.get("skin", ())) else None
    if skin is not None:
        look = config.cosmetics["skins"][skin]
        skin = look["stat"], look["value"]
    order = tactics.orders(g, h)
    hero = config.heroes[h]
    payload = dict(
        hero=h,
        base=base[h],
        kit=hero["kit"],
        element=hero.get("element", 0),
        level=g["level"][h],
        rune=g["runes"][4],
        souls=g["souls"],
        gear=gear,
        sockets=sockets,
        loadout=loadout,
        training=training,
        stars=g["stars"][h] if h < len(g.get("stars", ())) else 0,
        skin=skin,
        title=config.cosmetics["titles"].get(g.get("title", "")),
        pets=g["pets"],
        pet=g["pet"],
        legacy=g.get("legacy", ()),
        orders=order,
    )
    lib = library()
    ptr = lib.afk_unit(json.dumps(payload, ensure_ascii=False).encode())
    if not ptr:
        return loot.reference_unit(g, h, base, replace, at)
    try:
        values = json.loads(ctypes.string_at(ptr))
    finally:
        lib.afk_free(ptr)
    return arena.revive_unit(values)


@lru_cache(256)
def milestone(breaks, reborn):
    if not 0 <= breaks <= 1000000 or not 0 <= reborn <= 4:
        return None
    lib = library()
    ptr = lib.afk_milestone(breaks, reborn)
    if not ptr:
        return None
    try:
        data = json.loads(ctypes.string_at(ptr))
        data["seal"] = tuple(data["seal"])
        data["stage"] = tuple(data["stage"])
        return data
    finally:
        lib.afk_free(ptr)


def auto(g, h, state):
    from afk_sh import kits

    bonus = g.get("sp_bonus", ())
    payload = dict(
        state=state,
        level=g["level"][h],
        breaks=g["breaks"][h] if "reborn" in g else 0,
        reborn=kits.reborn(g, h),
        extra=bonus[h] if h < len(bonus) else 0,
        books=g.get("books", 0),
    )
    lib = library()
    ptr = lib.afk_auto(json.dumps(payload).encode())
    if not ptr:
        return kits.reference_auto(g, h)
    try:
        learned, act, pas, books = json.loads(ctypes.string_at(ptr))
    finally:
        lib.afk_free(ptr)
    if arena.BACKEND == "verify":
        import copy

        expected = dict(g, kit=copy.deepcopy(g["kit"]))
        n = kits.reference_auto(expected, h)
    state["act"][:] = act
    state["pas"][:] = pas
    for sid in learned:
        state["lv"][sid] = state["lv"].get(sid, 0) + 1
    if learned:
        g["books"] = books
    if arena.BACKEND == "verify" and (expected != g or n != len(learned)):
        raise AssertionError(f"afk-core skill allocation mismatch for hero {h}")
    return len(learned)


# ---------------------------------------------------------------- engine.advance

# Fields one normal wave reads or writes. Sent in save order; the core appends
# new keys in the order the Python engine would create them.
WAVE_FIELDS = frozenset(
    """stamp elapsed _when snapshot stage next_stage boss auto gate best frontier waves
    count kills cycles seed key_gap keys gold xp xp_tenths level personal held breaks
    owned team mastery pending tally analytics minutes codex history log tasks
    week_tasks stones seals hardcore fallen difficulty depth runes souls book pets pet
    peak kit books unlocked album record fresh omni loss""".split()
)
# Read while building teams (engine.activity_team); never written by a normal wave.
TEAM_FIELDS = frozenset(
    """gear presets auto_sets priority mission orders skins skin stars title legacy reborn
    sp_bonus kit_auto pin""".split()
)
STATS = dict(calls=0, waves=0, bosses=0, stops={})


def has_advance():
    try:
        lib = library()
    except OSError:
        return False
    return hasattr(lib, "afk_advance")


def _stop(reason):
    STATS["stops"][reason] = STATS["stops"].get(reason, 0) + 1


def plain(v):
    """True when JSON keeps v exactly: no tuples, int keys or numbers past i64."""
    t = type(v)
    if t is int:
        return -(2**62) < v < 2**62
    if t is float:
        return v == v and abs(v) != float("inf")
    if t is str or t is bool or v is None:
        return True
    if t is list:
        return all(plain(x) for x in v)
    if t is dict:
        return all(type(k) is str and plain(x) for k, x in v.items())
    return False


@lru_cache(1)
def team_data():
    from afk_sh import engine, forms

    return dict(
        base=engine.BASE,
        kit=[h["kit"] for h in config.heroes],
        element=[h.get("element", 0) for h in config.heroes],
        skins=[(s["stat"], s["value"]) for s in config.cosmetics["skins"]],
        titles=config.cosmetics["titles"],
        monsters=len(config.monsters),
        skin_count=len(config.cosmetics["skins"]),
        boss=[m["boss"] for m in config.monsters],
        names=list(engine.HERO),
        bosses=[engine.boss_name(s) for s in range(1, engine.CAP + 1)],
        items=[list(row) for row in engine.NAMES],
        rarity=list(engine.RARITY),
        units=dict(engine.UNIT),
        tables=item_tables(),
        forms=[list(row) for row in forms.NAMES],
        difficulty=list(engine.DIFFICULTY),
    )


def item_tables():
    from afk_sh import engine, loot

    return dict(
        affixes=loot.AFFIX,
        offense=loot.OFFENSE,
        defense=loot.DEFENSE,
        guardian=list(loot.GUARDIAN),
        lines=loot.LINES,
        passives=list(loot.PASSIVE),
        chests=list(engine.CHEST),
        zones=list(engine.ZONE),
        pool=[list(engine.POOL[s]) for s in range(len(engine.SLOT))],
    )


@lru_cache(1)
def wave_names():
    from afk_sh import ascend, engine, forge, onboard, progress

    def label(page):
        try:
            return progress.label(page)
        except (ValueError, IndexError):
            return None  # the core then leaves that record to Python

    return dict(
        seal=list(ascend.SEALS),
        boss=[engine.boss_name(s) for s in range(1, engine.CAP + 1)],
        chest=list(engine.CHEST),
        stone=forge.STONES[2],
        monster=list(engine.MONSTER),
        traits=list(arena.TRAITS),
        elements=list(arena.ELEMENTS),
        open_at=[(p, n, label(p)) for p, n in onboard.OPEN_AT.items()],
    )


def _mirrored():
    """Python functions the core reproduces. If one is replaced (a mod or a test
    double), the core would not see it, so those waves stay in Python."""
    from afk_sh import ascend, daily, engine, forge, loot, onboard, progress, reports, talents

    return (
        (engine, "keys"), (engine, "reward"), (engine, "award"), (engine, "coins"),
        (engine, "find_stones"), (engine, "_apply_keys"), (engine, "challenge"),
        (engine, "log"), (engine, "effective"), (engine, "chest"), (engine, "item_level"),
        (engine, "weekend"), (engine, "key_gap"), (engine, "boss_name"), (engine, "owned"),
        (engine, "is_blank"), (engine, "xp_limit"), (ascend, "climb"), (ascend, "share_exp"),
        (ascend, "wave_chance"), (ascend, "award_wave_seal"), (ascend, "add_seal"),
        (ascend, "region"), (ascend, "star_now"), (daily, "record_task"), (daily, "monday"),
        (reports, "record"), (reports, "bucket"), (talents, "mastery_level"), (forge, "stones"),
        # boss waves
        (engine, "roll"), (engine, "drop_level"), (engine, "main_value"), (engine, "need_level"),
        (engine, "discover"), (engine, "encounter"), (engine, "activity_team"),
        (engine, "group"), (engine, "lineup"), (engine, "reset"), (engine, "best_stage"),
        (engine, "_team_rates"), (engine, "rates"), (ascend, "on_boss"), (ascend, "add_omni"),
        (ascend, "seal_name"), (onboard, "announce"), (onboard, "newly_open"),
        (progress, "label"), (forge, "meta"), (forge, "attach"), (loot, "enrich"),
        (reports, "defeat"), (engine, "boss_trait"),
    )


def _patched():
    for m, name in _mirrored():
        f = getattr(m, name)
        if getattr(f, "__module__", None) != m.__name__ or getattr(f, "__qualname__", None) != name:
            return True
    return False


def advance_waves(g, party, spent, limit=None):
    """Resolve whole waves in afk-core: normal waves and won bosses. Returns
    (spent, stop, waves, bosses) or None. Waves are committed whole; the wave that
    stopped the core is left for Python. party is None when the call starts on a boss."""
    if _patched():
        _stop("patched")
        return None
    big = party is not None and any(max(abs(u.hp), abs(u.atk)) > 10**14 for u in party)
    if g.get("snapshot") is not None or big:
        _stop("input")
        return None
    state = {k: v for k, v in g.items() if k in WAVE_FIELDS}
    context = {k: v for k, v in g.items() if k in TEAM_FIELDS}
    if g.get("auto_sets"):
        context["bag"] = g["bag"]  # saved sets may pick items from the bag
    if "rune_bag" in g:
        context["rune_bag"] = None  # only its presence matters here
    if not plain(state) or not plain(spent) or not plain(context):
        _stop("input")
        return None
    payload = dict(
        state=state,
        context=context,
        party=None if party is None else snapshot(party, 1, False, 0),
        spent=spent,
        names=wave_names(),
        data=team_data(),
        overrides=None if arena.HP_MULT is None else (arena.HP_MULT, arena.ATK_MULT),
        limit=LIMIT if limit is None else limit,
        stamp_day=forge_day(),
        compensated=sys.version_info >= (3, 12),
    )
    lib = library()
    if not hasattr(lib, "afk_advance"):
        _stop("library")
        return None
    STATS["calls"] += 1
    ptr = lib.afk_advance(json.dumps(payload, ensure_ascii=False).encode())
    if not ptr:
        _stop("rejected")
        return None
    try:
        out = json.loads(ctypes.string_at(ptr))
    finally:
        lib.afk_free(ptr)
    _stop(out["stop"])
    if out["waves"]:
        STATS["waves"] += out["waves"]
        STATS["bosses"] += out["bosses"]
        new = out["state"]
        for k in state:
            if k not in new:
                del g[k]
        for k, v in new.items():
            g[k] = merge(g[k], v) if k in g else v
        g["bag"].extend(out["prizes"])  # unique boss items, in the order they fell
    return out["spent"], out["stop"], out["waves"], out["bosses"]


FULL = True  # tests: False exercises the wave-by-wave hand-off (advance_waves)


def has_full():
    if not FULL:
        return False
    try:
        return hasattr(library(), "afk_advance_full")
    except OSError:
        return False


FULL_LIMIT = None  # tests: make afk_advance_full give up after this many waves


def advance_full(g, seconds):
    """engine.advance(g, seconds) whole in afk-core (advance::Full): the clock,
    every wave, bosses and the snapshot of the fight still running. False (and
    g untouched) when afk-core declines; then the caller runs it here."""
    lib = library()
    if not hasattr(lib, "afk_advance_full"):
        _stop("full-library")
        return False
    if _patched():
        _stop("full-patched")
        return False
    state = _jsonable({k: v for k, v in g.items() if not k.startswith("_")})
    if not plain(state) or not plain(seconds) or type(seconds) is bool:
        _stop("full-input")
        return False
    payload = dict(
        state=state,
        seconds=seconds,
        names=wave_names(),
        data=team_data(),
        overrides=None if arena.HP_MULT is None else (arena.HP_MULT, arena.ATK_MULT),
        stamp_day=forge_day(),
        compensated=sys.version_info >= (3, 12),
        limit=FULL_LIMIT,
    )
    lib.afk_advance_full.argtypes = [ctypes.c_char_p]
    lib.afk_advance_full.restype = ctypes.c_void_p
    ptr = lib.afk_advance_full(json.dumps(payload, ensure_ascii=False).encode())
    if not ptr:
        _stop("full-rejected")
        return False
    try:
        out = json.loads(ctypes.string_at(ptr))
    finally:
        lib.afk_free(ptr)
    new = out["state"]
    snap = g.get("snapshot")
    for k in [k for k in state if k not in new]:
        del g[k]
    for k, v in new.items():
        if k == "snapshot":
            if v is None or type(snap) is not tuple or _jsonable(snap) != v:
                g[k] = None if v is None else tuple(arena.revive_unit(u) for u in v)
            else:
                g[k] = snap  # the same fight: keep the units the UI holds
        elif k == "bag" and type(g.get(k)) is list and g[k] == v[: len(g[k])]:
            g[k].extend(v[len(g[k]):])  # boss prizes; the items before stay the same objects
        else:
            g[k] = merge(g[k], v) if k in g else v
    STATS["full"] = STATS.get("full", 0) + 1
    STATS["waves"] += out["waves"]
    STATS["bosses"] += out["bosses"]
    _stop("full-" + out["stop"])
    return True


def forge_day():
    from afk_sh import forge

    return forge.date.today().isoformat()


LIMIT = None  # tests may cap waves per call to exercise the hand-off


def merge(old, new):
    """Write new into old in place so references held by the UI stay live."""
    if type(old) is dict and type(new) is dict:
        for k in [k for k in old if k not in new]:
            del old[k]
        for k, v in new.items():
            old[k] = merge(old[k], v) if k in old else v
        if list(old) != list(new):
            items = list(old.items())
            old.clear()
            old.update(sorted(items, key=lambda kv: list(new).index(kv[0])))
        return old
    if type(old) is list and type(new) is list:
        if len(old) == len(new):  # keep untouched items as the same objects
            for i, v in enumerate(new):
                old[i] = merge(old[i], v)
        else:
            old[:] = new
        return old
    return new


def clone(g):
    """A deep copy, except values under the save's "_" keys (caches the UI hangs
    on a view of the save, such as _catalog): Rust never sees them, so the copy
    shares them and compare finds the same object on both sides."""
    import copy

    saves = g if isinstance(g, dict) else [x for x in g if isinstance(x, dict)][:1]
    memo = {
        id(v): v
        for s in ([saves] if isinstance(saves, dict) else saves)
        for k, v in s.items()
        if type(k) is str and k.startswith("_")
    }
    return copy.deepcopy(g, memo)


class python_backend:
    """Run the reference with every helper in Python, then restore the mode."""

    def __enter__(self):
        self.mode = arena.BACKEND
        arena.BACKEND = "python"

    def __exit__(self, *exc):
        arena.BACKEND = self.mode


def first_difference(a, b, path="g"):
    if type(a) is not type(b):
        return f"{path}: {type(a).__name__} {a!r} != {type(b).__name__} {b!r}"
    if isinstance(a, dict):
        if list(a) != list(b):
            return f"{path} keys: {list(a)} != {list(b)}"
        for k in a:
            d = first_difference(a[k], b[k], f"{path}[{k!r}]")
            if d:
                return d
        return None
    if isinstance(a, (list, tuple)):
        if len(a) != len(b):
            return f"{path} length: {len(a)} != {len(b)}"
        for i, (x, y) in enumerate(zip(a, b)):
            d = first_difference(x, y, f"{path}[{i}]")
            if d:
                return d
        return None
    if a != b or (isinstance(a, float) and repr(a) != repr(b)):
        return f"{path}: {a!r} != {b!r}"
    return None


def compare(expected, actual, what):
    d = first_difference(expected, actual)
    if d:
        raise AssertionError(f"afk-core {what} mismatch at {d}")


# ---------------------------------------------------------------- player actions

KEEP = "\u0000keep"  # stands for a value only Python holds (the fight snapshot)


# Actions that draw from Python's global random stream.
RANDOM = {"open_boxes", "spins"}
# Actions that write today's date (forge.attach, daily.record_task).
DATED = RANDOM | {"fuse_items", "forge", "spin", "claim_task", "daily_fight", "play"}
# Activities with a fight (core/src/actions/fights.rs): afk-core fights with
# engine.activity_team(g, 1) and returns each fight for the replay.
FIGHTS = {"daily_fight", "apex", "rune_run", "endgame", "play"}
# Actions whose Python result is a tuple.
TUPLES = {"daily_fight"}
# Activity actions with no fight (core/src/actions/events.rs): they get the
# events.py and daily.py tables and this week's featured skins.
EVENTS = {"star_up", "finish_quest", "spin", "spins", "buy", "feat", "wardrobe", "claim_task"}
# Actions on gear and runes (core/src/actions/gear.rs): they get forge and rune
# constants, keep the worked item as the same object and relink moved runes.
GEAR = {
    "forge", "forge_ascend", "rune_put_in", "rune_take_out", "rune_enhance", "rune_auto",
    "rune_salvage", "rune_run",
}


def gear_tables():
    from afk_sh import ascend, forge, runes

    return dict(
        stones=forge.STONES,
        ascend=forge.ASCEND,
        pity=forge.PITY,
        reroll_dust=forge.REROLL_DUST,
        kinds=[(k, label, v) for k, (label, v) in runes.KINDS.items()],
        stat=runes.STAT_NAME,
        grade=runes.GRADE,
        sockets=runes.SOCKETS,
        max_level=runes.MAX_LEVEL,
        tickets=runes.TICKETS,
        floors=runes.FLOORS,
        skill=runes.SKILL,
        seals=ascend.SEALS,
        marks=ascend.MARKS,
    )


def event_tables():
    from afk_sh import daily, engine, events

    _, featured, weekly = events.week()
    same = len(events.FEATS) == len(events.MEASURES) and all(
        f[1] is m for f, m in zip(events.FEATS, events.MEASURES)
    )
    return dict(
        skins=[
            {k: s[k] for k in ("id", "hero", "name", "rarity", "stat", "value")}
            for s in events.SKINS
        ],
        titles=events.TITLES,
        wheel_titles=config.cosmetics["wheel_titles"],
        frames=events.FRAMES,
        stat=events.STAT,
        rare=events.RARE,
        quests=events.QUESTS,
        prizes=events.PRIZES,
        # a feat whose measure a mod replaced is not followed (Rust declines)
        feats=[(t, goal, title) for t, _, goal, title in events.FEATS] if same else [],
        pets=engine.PETS,
        pet_art=engine.PET_ART,
        evolved=engine.EVOLVED,
        pet_wheel=engine.PET_WHEEL,
        chest=engine.CHEST,
        featured=featured,
        weekly=weekly,
        tasks=daily.TASKS,
        week_tasks=daily.WEEKLY,
        milestones=daily.MILESTONES,
    )


def fight_tables():
    from afk_sh import ascend, daily, engine, foes, loot, runes

    return dict(
        tiers=daily.TIERS,
        rolls=daily.ROLLS,
        bonus=[list(b) for b in daily.BONUS],
        title=daily.TITLE,
        prizes=daily.PRIZES,
        day_mark=ascend.DAY_MARK,
        marks=ascend.MARKS,
        daily_foes=foes.DAILY,
        dungeon_foes=foes.DUNGEON,
        dungeons=runes.DUNGEONS,
        legends=[row[0] for row in loot.LEGEND],
        pets=engine.PETS,
        pet_wheel=engine.PET_WHEEL,
        slots=len(engine.SLOT),
        seals=ascend.SEALS,
    )


def endgame_tables():
    from afk_sh import ascend, endgame, engine, journey, onboard, progress, tactics

    return dict(
        pages=endgame.PAGES,
        sets=endgame.SETS,
        rules=endgame.RULES,
        ruin_offset=endgame.RUIN_OFFSET,
        normal_offset=endgame.NORMAL_OFFSET,
        tower_power=endgame.TOWER_POWER,
        theme_mark=endgame.THEME_MARK,
        season=endgame.SEASON,
        nodes=journey.NODES,
        events=journey.EVENTS,
        routes=progress.ROUTES,
        rows=tactics.ROWS,
        orders=tactics.RULES,
        branches=[b[0] for b in tactics.BRANCHES],
        pets_open=onboard.OPEN_AT.get("pets", 0),
        traits=arena.TRAITS,
        monsters=engine.MONSTER,
        boss_titles=engine.BOSS_TITLE,
        chest=list(engine.CHEST),
        pets=engine.PETS,
        evolved=engine.EVOLVED,
        pet_wheel=engine.PET_WHEEL,
        seals=ascend.SEALS,
        marks=ascend.MARKS,
    )


def battles_from(entries):
    """(title, stage, boss, fight[, key]) tuples from afk-core's fights, as the
    reference appends them for the replay."""
    out = []
    for f in entries:
        team = tuple(arena.revive_unit(u) for u in f["team"])
        if "mirror" in f:  # endgame.mirror's own log
            m = f["mirror"]
            frames = [
                arena.Frame(at, tuple(hp), tuple(mobs), tuple(mana), actor,
                            tuple(map(tuple, hits)), skill, phase)
                for at, hp, mobs, mana, actor, hits, skill, phase in m["frames"]
            ]
            a = dict(team=team, hp=m["hp"], enemy=m["enemy"], frames=frames, win=m["win"],
                     duration=m["duration"], reason=m["reason"])
        else:
            a = decode_fight(f["result"], team, f["rule"])
        entry = (f["title"], f["stage"], f["boss"], a)
        out.append(entry + ((f["key"],) if "key" in f else ()))
    return out


def locate(g, item):
    """Where an item object sits: ["gear", h, s] or ["bag", n], or None when it is
    not in the save exactly once."""
    if type(item) is not list:
        return None
    found = []
    rows = g.get("gear") if type(g.get("gear")) is list else []
    for h, row in enumerate(rows):
        if type(row) is list:
            found += [["gear", h, s] for s, i in enumerate(row) if i is item]
    bag = g.get("bag") if type(g.get("bag")) is list else []
    found += [["bag", n] for n, i in enumerate(bag) if i is item]
    return found[0] if len(found) == 1 else None


def _rune_lists(g):
    """(owner spot or None, list) for the rune bag and every item's sockets."""
    if type(g.get("rune_bag")) is list:
        yield None, g["rune_bag"]
    rows = g.get("gear") if type(g.get("gear")) is list else []
    for h, row in enumerate(rows):
        if type(row) is list:
            for s, i in enumerate(row):
                if type(i) is list and len(i) > 7 and type(i[7]) is dict and type(i[7].get("runes")) is list:
                    yield ["gear", h, s], i[7]["runes"]
    bag = g.get("bag") if type(g.get("bag")) is list else []
    for n, i in enumerate(bag):
        if type(i) is list and len(i) > 7 and type(i[7]) is dict and type(i[7].get("runes")) is list:
            yield ["bag", n], i[7]["runes"]


def locate_rune(g, rune):
    """(path, owner spot) of a rune object, or None when not held exactly once."""
    found = []
    for owner, runes in _rune_lists(g):
        for k, r in enumerate(runes):
            if r is rune:
                found.append((["rune_bag", k] if owner is None else [*owner, k], owner))
    return found[0] if len(found) == 1 else None


def _relink_runes(g, before):
    """Runes that moved are the objects Python held before, as in the reference."""
    old = {id(r) for r, _ in before}
    placed = set()
    pending = []
    for _, runes in _rune_lists(g):
        for k, r in enumerate(runes):
            if id(r) in old:
                placed.add(id(r))
            elif type(r) is dict:
                pending.append((runes, k))
    pool = {}
    for r, text in before:
        if id(r) not in placed:
            pool.setdefault(text, []).append(r)
    for runes, k in pending:
        objs = pool.get(json.dumps(runes[k], ensure_ascii=False))
        if objs:
            runes[k] = objs.pop(0)


def _action_mirrored():
    from afk_sh import (
        ascend, daily, endgame, engine, events, foes, forge, forms, journey, kits, loot, onboard,
        progress, runes, talents, tactics,
    )

    return (
        (engine, "best_stage"), (engine, "_team_rates"), (engine, "reference_rates"),
        (engine, "activity_team"), (engine, "group"), (engine, "virtual_gear"),
        (engine, "lineup"), (engine, "synergy"), (engine, "bonds"), (engine, "profile"),
        (engine, "cost"), (engine, "xp_limit"), (engine, "keys"), (engine, "effective"),
        (engine, "boss_name"), (engine, "empty"), (engine, "loot_count"), (engine, "rune_gate"),
        (engine, "rune_price"), (engine, "is_blank"), (engine, "blank"), (ascend, "gate"),
        (kits, "auto"), (kits, "state"), (loot, "unit"), (talents, "album_progress"),
        (tactics, "orders"), (engine, "can_wear"), (engine, "unwear"), (engine, "target"),
        (engine, "places"), (engine, "label"), (engine, "main_text"), (engine, "shown"),
        (engine, "main_kind"), (engine, "equip_pass"), (engine, "better"), (engine, "later"),
        (engine, "improves"), (engine, "keep_item"), (engine, "power"), (loot, "rating"),
        (loot, "dps"), (loot, "main_kind"), (engine, "roll"), (engine, "drop_level"),
        (engine, "need_level"), (engine, "gear_tier"), (engine, "main_value"),
        (engine, "discover"), (loot, "enrich"), (loot, "add_line"), (forge, "attach"),
        (forge, "meta"), (forge, "protected"), (forge, "value"), (daily, "record_task"),
        (engine, "stage_of"), (engine, "log"), (engine, "reference_changed"),
        (engine, "reference_xp_limit"),
        # kits, forms and ascend actions (core/src/actions/heroes.rs)
        (kits, "skill"), (kits, "kit_of"), (kits, "slots"), (kits, "points"), (kits, "spent"),
        (kits, "free"), (kits, "level"), (kits, "cap"), (kits, "books_for"), (kits, "reborn"),
        (kits, "reference_learn"), (kits, "reference_place"), (kits, "reference_choose"),
        (kits, "reference_reset"), (kits, "reference_auto"), (forms, "unlocked"),
        (forms, "reference_pin"), (ascend, "cost"), (ascend, "reference_cost"),
        (ascend, "missing"), (ascend, "cleared"), (ascend, "shards_of"),
        (ascend, "spend_shards"), (ascend, "release"), (ascend, "climb"),
        (ascend, "reference_climb"), (ascend, "share_exp"), (ascend, "hold_cap"),
        (ascend, "waiting"), (ascend, "limit"), (ascend, "element"), (ascend, "seal_name"),
        (ascend, "skill_points"), (ascend, "big"), (ascend, "omni_left"),
        (ascend, "omni_label"), (ascend, "reference_advance"),
        (ascend, "reference_toggle_omni"), (ascend, "reference_trade_dust"),
        # gear and rune actions (core/src/actions/gear.rs)
        (forge, "stones"), (forge, "ascend_chance"), (forge, "tier"), (forge, "reference_apply"),
        (forge, "reference_ascend"), (forge, "reference_line_work"), (runes, "main_value"),
        (runes, "name"), (runes, "score"), (runes, "upgrade_cost"), (runes, "salvage_value"),
        (runes, "sockets"), (runes, "socketed"), (runes, "reference_put_in"),
        (runes, "reference_take_out"), (runes, "reference_auto"), (runes, "reference_salvage_low"),
        (runes, "reference_enhance"), (runes, "roll"), (runes, "rune_drop"), (runes, "seal_drop"),
        (runes, "tickets_left"), (runes, "use_ticket"), (runes, "reference_run"),
        (ascend, "add_seal"), (ascend, "add_mark"), (ascend, "star_now"),
        # activity actions with no fight (core/src/actions/events.rs)
        (engine, "chest"), (engine, "item_level"), (engine, "owned"), (events, "bonus"),
        (events, "quest"), (events, "unlock"), (events, "add_shards"), (events, "can_star"),
        (events, "shop"), (events, "forged"), (events, "framed"), (events, "every_skin"),
        (events, "reference_star_up"), (events, "reference_finish_quest"),
        (events, "reference_spin"), (events, "reference_spins"), (events, "reference_buy"),
        (events, "reference_feat"), (events, "reference_wardrobe"), (daily, "current"),
        (daily, "objectives"), (daily, "score"), (daily, "reference_claim_task"),
        # activities with a fight (core/src/actions/fights.rs)
        (arena, "fight"), (arena, "reference_fight"), (daily, "done"), (daily, "stage"),
        (daily, "prize"), (daily, "legendary"), (daily, "open_chest"),
        (daily, "reference_fight"), (ascend, "today_mark"), (ascend, "add_omni"),
        (ascend, "add_gems"), (ascend, "apex_open"), (ascend, "apex_done"),
        (ascend, "reference_apex"), (forge, "ascend"), (runes, "floor_stage"),
        (foes, "daily_key"),
        # endgame pages, the ruins journey, progress.play (core/src/actions/endgame.rs)
        (endgame, "period"), (endgame, "claimed"), (endgame, "mirror"), (endgame, "tower_stage"),
        (endgame, "tower_sweep"), (endgame, "tower_reward"), (endgame, "vault_choices"),
        (endgame, "ruin_base"), (endgame, "ruin_boss"), (endgame, "ruin_choices"),
        (endgame, "boosted"), (endgame, "badges"), (endgame, "weekly_rule"),
        (endgame, "tower_rule"), (endgame, "reference_act"), (endgame, "reference_tower_season"),
        (journey, "start"), (journey, "party"), (journey, "options"), (journey, "act"),
        (progress, "stages"), (progress, "reference_play"), (tactics, "change"),
        (tactics, "invest"), (engine, "reset"), (engine, "challenge"), (engine, "gear_ids"),
        (engine, "wear_ids"),
        # the tutorial and new-page marks (core/src/actions/onboard.rs)
        (onboard, "step"), (onboard, "reference_check"), (onboard, "reference_seen"),
        # the save schema (core/src/actions/save.rs)
        (engine, "extras"), (engine, "additions"), (engine, "v6"), (engine, "tally"),
        (engine, "reference_new"), (engine, "_reference_new_into"),
        (engine, "reference_migrate"), (engine, "_reference_migrate_steps"),
        (engine, "upgrade_v7"), (engine, "upgrade_old"), (engine, "upgrade_v1"),
        (talents, "defaults"), (talents, "normalise"), (ascend, "defaults"),
        (ascend, "normalise"), (runes, "defaults"), (runes, "normalise"),
        (onboard, "normalise"), (kits, "blank"), (loot, "top_up"),
        (engine, "reference_challenge"), (engine, "boss_trait"),
    )


def _action_patched():
    for m, name in _action_mirrored():
        f = getattr(m, name)
        if getattr(f, "__module__", None) != m.__name__ or getattr(f, "__qualname__", None) != name:
            return True
    return False


STREAM = ("random", "randint", "randrange", "choice", "choices", "uniform", "sample", "shuffle",
          "getstate", "setstate")


def _stream_patched(rng):
    """True when a test or mod replaced a draw afk-core would make itself."""
    import random

    if rng is random:
        return any(getattr(random, n, None) != getattr(random._inst, n) for n in STREAM)
    if type(rng) is not random.Random:
        return True
    return any(callable(v) for v in vars(rng).values())


def has_action():
    try:
        return hasattr(library(), "afk_action")
    except OSError:
        return False


def action(g, name, *args, rng=None, pin=None, battles=None):
    """Run an engine action in afk-core. Returns (True, message) after writing the
    result into g, or (False, None) when Python must run it (nothing written).
    rng is the random stream the action draws from (the global one for RANDOM);
    pin is (item, spot) for the item a gear action works on, kept as that object."""
    lib = library()
    if not hasattr(lib, "afk_action") or _action_patched():
        _stop("action:" + name)
        return False, None
    lib.afk_action.argtypes = [ctypes.c_char_p]
    lib.afk_action.restype = ctypes.c_void_p
    snap = g.get("snapshot")
    state = {k: v for k, v in g.items() if not k.startswith("_")}
    if snap is not None:
        state["snapshot"] = KEEP
    journey = state.get("dungeon")
    if type(journey) is dict and type(journey.get("party")) is tuple:
        # the ruins journey holds its party as arena units: send them as lists
        state["dungeon"] = dict(journey, party=listed(journey["party"]))
    if not plain(state) or not plain(list(args)):
        _stop("action-input:" + name)
        return False, None
    payload = dict(
        state=state,
        data=team_data(),
        action=name,
        args=list(args),
        overrides=None if arena.HP_MULT is None else (arena.HP_MULT, arena.ATK_MULT),
        compensated=sys.version_info >= (3, 12),
    )
    if name in DATED:
        from afk_sh import daily, forge

        today = daily.today()
        payload.update(
            today=today, monday=daily.monday(today), stamp_day=forge.date.today().isoformat()
        )
    if name == "trade_dust":
        from afk_sh import ascend

        payload["day"] = ascend.datetime.date.today().isoformat()
    if name in GEAR:
        payload["gear"] = gear_tables()
    if name in EVENTS:
        payload["events"] = event_tables()
    if name == "rune_run":
        from afk_sh import runes

        payload["day"] = runes.datetime.date.today().isoformat()
    if name in ("daily_fight", "apex"):
        from afk_sh import ascend

        payload["day"] = ascend.datetime.date.today().isoformat()
    if name in ("endgame", "play"):
        from afk_sh import endgame

        payload["day"] = endgame.date.today().isoformat()
        payload["endgame"] = endgame_tables()
    if name in FIGHTS:
        payload["fights"] = fight_tables()
        if name in ("daily_fight", "apex"):
            payload["gear"] = gear_tables()
            payload["events"] = event_tables()
    if rng is None and name in RANDOM:
        import random as rng
    if rng is not None and _stream_patched(rng):
        _stop("action-random:" + name)
        return False, None
    if rng is not None:
        version, words, gauss = rng.getstate()
        if version != 3 or gauss is not None:
            _stop("action-random:" + name)
            return False, None
        payload["random"] = (list(words[:-1]), words[-1])
    ptr = lib.afk_action(json.dumps(payload, ensure_ascii=False).encode())
    if not ptr:
        _stop("action-rejected:" + name)
        return False, None
    try:
        out = json.loads(ctypes.string_at(ptr))
    finally:
        lib.afk_free(ptr)
    if rng is not None:
        words, pos = out["random"]
        rng.setstate((3, (*words, pos), None))
    runes_before = (
        [(r, json.dumps(r, ensure_ascii=False)) for _, rs in _rune_lists(g) for r in rs]
        if name in GEAR else None
    )
    new = out["state"]
    if new.get("snapshot") == KEEP:
        new["snapshot"] = snap
    pinned = ()
    if pin is not None:
        pinned = ((pin[0], out.get("at") or pin[1]),)
    rehome(g, new, pinned)
    for k in [k for k in state if k not in new]:
        del g[k]
    old_journey = g.get("dungeon")
    for k, v in new.items():
        if k == "snapshot" and v is snap:
            g[k] = snap
        elif k == "dungeon" and type(v) is dict and type(old_journey) is dict:
            _journey(old_journey, v, state["dungeon"])
        elif k == "dungeon" and type(v) is dict and type(v.get("party")) is list:
            g[k] = dict(v, party=tuple(arena.revive_unit(u) for u in v["party"]))
        elif k == "bag" and type(g.get(k)) is list:
            g[k][:] = v
        elif k == "gear" and type(g.get(k)) is list and len(g[k]) == len(v):
            for row, items in zip(g[k], v):
                row[:] = items
        else:
            g[k] = merge(g[k], v) if k in g else v
    if runes_before:
        _relink_runes(g, runes_before)
    STATS["actions"] = STATS.get("actions", 0) + 1
    fought = out.get("battles") or []
    STATS["fights"] = STATS.get("fights", 0) + len(fought)
    if battles is not None:
        battles.extend(battles_from(fought))
    message = out["message"]
    if name in TUPLES:
        message = tuple(message)
    return True, message


def listed(x):
    """x with every tuple a list, as JSON keeps it."""
    if isinstance(x, (list, tuple)):
        return [listed(v) for v in x]
    return x


def _journey(d, new, sent):
    """The ruins state after an action, as the reference leaves it: the same dict,
    lists the action appends to kept, and a new hp list and party when they changed."""
    old_party = d.get("party")
    # journey.act rewrites the party, always as a tuple of units, exactly when it
    # adds a relic; otherwise the party is the object that was there before
    relics = new.get("relics"), sent.get("relics")
    rewritten = all(type(r) is list for r in relics) and len(relics[0]) > len(relics[1])
    for k in [k for k in d if k not in new]:
        del d[k]
    for k, v in new.items():
        if k == "party":
            if k in d and not rewritten and v == sent.get("party"):
                continue  # untouched: the same object as before
            keep = k in d and not rewritten and type(old_party) is not tuple
            d[k] = v if keep else tuple(arena.revive_unit(u) for u in v)
        elif k == "hp":
            if d.get(k) != v:
                d[k] = v
        else:
            d[k] = merge(d[k], v) if k in d else v


def _items(g):
    rows = g.get("gear") if type(g.get("gear")) is list else []
    worn = [i for row in rows if type(row) is list for i in row if type(i) is list]
    bag = g.get("bag") if type(g.get("bag")) is list else []
    return worn + [i for i in bag if type(i) is list]


def rehome(g, new, pinned=()):
    """Items keep their identity when they move between bag and gear: put the
    original list objects back into the new bag and gear, updated in place.
    pinned holds (object, spot) for an item known to sit at spot afterwards."""
    pool = _items(g)
    used = {id(obj) for obj, _ in pinned}
    pins = {tuple(spot): obj for obj, spot in pinned}
    exact = {}
    for obj in pool:
        exact.setdefault(json.dumps(obj, ensure_ascii=False), []).append(obj)

    def at(spot):
        kind, *where = spot
        try:
            if kind == "gear":
                return g["gear"][where[0]][where[1]]
            return g["bag"][where[0]]
        except (KeyError, IndexError, TypeError):
            return None

    def take(item, spot):
        if spot in pins:
            return merge(pins[spot], item)
        for obj in exact.get(json.dumps(item, ensure_ascii=False), ()):
            if id(obj) not in used:
                used.add(id(obj))
                return obj
        for obj in pool:  # the same item with meta the action added
            if id(obj) in used or obj[:7] != item[:7] or len(obj) > len(item):
                continue
            if len(obj) > 7 and not all(item[7].get(k) == v for k, v in obj[7].items()):
                continue
            used.add(id(obj))
            return merge(obj, item)
        old = at(spot)  # changed where it sits (sockets, forge work)
        if type(old) is list and id(old) not in used and old[:5] == item[:5]:
            used.add(id(old))
            return merge(old, item)
        return item

    rows = new.get("gear")
    if type(rows) is list:
        for h, row in enumerate(rows):
            if type(row) is list:
                for n, i in enumerate(row):
                    if type(i) is list:
                        row[n] = take(i, ("gear", h, n))
    if type(new.get("bag")) is list:
        new["bag"] = [take(i, ("bag", n)) if type(i) is list else i for n, i in enumerate(new["bag"])]


def relink(g, before, items):
    """Dropped items that went to the bag are the bag's own objects, as in Python."""
    bag = g.get("bag") if type(g.get("bag")) is list else []
    fresh = [i for i in bag if id(i) not in before]
    held = {id(i) for i in fresh}
    used = set()
    out = []
    for item in items:
        if id(item) in held:
            used.add(id(item))
            out.append(item)
            continue
        for obj in fresh:
            if id(obj) not in used and obj == item:
                used.add(id(obj))
                item = obj
                break
        out.append(item)
    return out


def dispatch(name, reference, g, *args, wire=None, rng=None, pin=None, battles=None):
    """python: reference. rust: afk-core, Python when it declines. verify: both on
    separate copies, compared, one result kept. reference(g, *args) runs the
    Python rule; wire is what afk-core gets instead of args (item spots instead of
    item objects); rng is the random stream the action draws from; battles is the
    replay list among args that the fights of the action go to."""
    send = args if wire is None else wire
    extra = {k: v for k, v in (("rng", rng), ("pin", pin), ("battles", battles)) if v is not None}
    if arena.BACKEND == "python" or not has_action():
        return reference(g, *args)
    if arena.BACKEND == "verify":
        import random

        stream = random if rng is None else rng
        start = stream.getstate()
        expected, copied = clone((g, args))
        with python_backend():
            want = reference(expected, *copied)
        after = stream.getstate()
        stream.setstate(start)
        mark = None if battles is None else len(battles)
        done, got = action(g, name, *send, **extra)
        if not done:
            stream.setstate(start)
            return reference(g, *args)
        compare(expected, g, f"{name}{send!r}")
        if stream.getstate() != after:
            raise AssertionError(f"afk-core {name}{send!r} left the random stream elsewhere")
        if want != got:
            raise AssertionError(f"afk-core {name}{send!r} message {got!r} != {want!r}")
        if battles is not None:
            ref = next(c for a, c in zip(args, copied) if a is battles)
            if ref[mark:] != battles[mark:]:
                raise AssertionError(f"afk-core {name}{send!r} fights differ from the reference")
        return got
    done, got = action(g, name, *send, **extra)
    return got if done else reference(g, *args)


# ------------------------------------------------------------------ save file
def has_store():
    try:
        return hasattr(library(), "afk_store")
    except OSError:
        return False


def store(request):
    """One afk_store call (core/src/store.rs). None when afk-core declines."""
    lib = library()
    if not hasattr(lib, "afk_store"):
        _stop("store:" + request.get("do", ""))
        return None
    lib.afk_store.argtypes = [ctypes.c_char_p]
    lib.afk_store.restype = ctypes.c_void_p
    ptr = lib.afk_store(json.dumps(request, ensure_ascii=False).encode())
    if not ptr:
        _stop("store-rejected:" + request.get("do", ""))
        return None
    try:
        out = json.loads(ctypes.string_at(ptr))
    finally:
        lib.afk_free(ptr)
    STATS["stores"] = STATS.get("stores", 0) + 1
    return out


def _schema_request(name, args):
    return dict(
        data=team_data(),
        action=name,
        args=list(args),
        overrides=None if arena.HP_MULT is None else (arena.HP_MULT, arena.ATK_MULT),
        compensated=sys.version_info >= (3, 12),
    )


def _steps():
    from afk_sh import onboard

    return len(onboard.STEPS)


def dumps(g, compact=False):
    """json.dumps as afk-core writes it, or None."""
    if not plain(g):
        return None
    out = store(dict(do="dumps", value=g, compact=compact))
    return None if out is None else out["text"]


def save(g, home):
    """engine.save through afk-core. False when Python must write it."""
    state = _jsonable({k: v for k, v in g.items() if k not in ("_when", "_away")})
    if not plain(state) or _action_patched():
        _stop("store-input:save")
        return False
    if arena.BACKEND == "verify":
        got = dumps(state)
        want = json.dumps(state, ensure_ascii=False)
        if got != want:
            raise AssertionError(f"afk-core save bytes differ at {_first_byte(want, got)}")
    out = store(dict(do="save", home=str(home), state=state))
    if out is None or out.get("error"):
        return False
    return True


def _jsonable(v):
    """v as json.dumps sees it: tuples (and the units in a fight snapshot) as lists."""
    if isinstance(v, tuple):
        return [_jsonable(x) for x in v]
    if type(v) is list:
        return [_jsonable(x) for x in v]
    if type(v) is dict:
        return {k: _jsonable(x) for k, x in v.items()}
    return v


def _first_byte(a, b):
    b = b or ""
    n = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
    return f"{n}: {a[n - 20:n + 20]!r} != {b[n - 20:n + 20]!r}"


def load(home, dry=False):
    """engine.load through afk-core: (state, backup path) or None to run Python.
    state is None when there is no save yet."""
    if _action_patched():
        _stop("store-input:load")
        return None
    out = store(dict(do="load", home=str(home), dry=dry, migrate=_schema_request("migrate", [_steps()])))
    if out is None:
        return None
    if out.get("missing"):
        return None, None
    return out["state"], out.get("backup")


def reset(g, home, purge, stamp, seed, now):
    """engine.reset_save through afk-core: (fresh save, message) or None."""
    if not plain({k: v for k, v in g.items()}) or _action_patched():
        _stop("store-input:reset")
        return None
    out = store(dict(
        do="reset", home=str(home), state=g, purge=purge, stamp=stamp,
        new_game=_schema_request("new_game", [seed, now, _steps()]),
    ))
    if out is None:
        return None
    return out["state"], out["message"]


# ---------------------------------------------------------------- web adapter

def has_mobile():
    try:
        return hasattr(library(), "afk_mobile")
    except OSError:
        return False


def mobile(request):
    """One afk_mobile call (core/src/mobile.rs): mobile/src/bridge.py on afk-core,
    as the browser build runs it through WebAssembly. None when afk-core declines."""
    lib = library()
    if not hasattr(lib, "afk_mobile"):
        return None
    lib.afk_mobile.argtypes = [ctypes.c_char_p]
    lib.afk_mobile.restype = ctypes.c_void_p
    ptr = lib.afk_mobile(json.dumps(request, ensure_ascii=False).encode())
    if not ptr:
        return None
    try:
        return json.loads(ctypes.string_at(ptr))
    finally:
        lib.afk_free(ptr)


def mobile_call(do, **fields):
    """bridge.candidate / bridge.restore in afk-core: the text the bridge returns."""
    out = mobile(dict(do=do, **fields))
    return None if out is None else out["out"]
