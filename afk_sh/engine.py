"""Discrete encounters shared by the live game and offline catch-up."""

import json
import os
import random
import shutil
import time
from pathlib import Path

from afk_sh import arena, loot

LEGACY_HOME = Path.home() / ".eclipse-idle"  # the game's old name


def default_home():
    """~/.afk-sh, moving the old ~/.eclipse-idle there the first time."""
    home = Path.home() / ".afk-sh"
    if not home.exists() and LEGACY_HOME.is_dir():
        try:
            LEGACY_HOME.rename(home)
        except OSError:
            return LEGACY_HOME
    return home


HOME = Path(
    os.environ.get("AFK_HOME")
    or os.environ.get("TERMINUS_HOME")
    or os.environ.get("SHELLBOUND_HOME")
    or os.environ.get("ECLIPSE_HOME")
    or default_home()
)
from afk_sh import config, forge, kits, talents

if config.mod and not os.environ.get("AFK_HOME"):
    import hashlib

    HOME = HOME / "mods" / hashlib.sha256(Path(config.mod).read_bytes()).hexdigest()[:12]
SAVE = HOME / "party.json"

HERO = [h["name"] for h in config.heroes]
ROLE = [h["role"] for h in config.heroes]
# Apply the wheel premium once, before level scaling and flat gear bonuses.
BASE = [[v * 1.1 for v in h["base"]] if h.get("rare") else h["base"] for h in config.heroes]
TRAIT = [h["trait"] for h in config.heroes]
SLOT = [
    "Vũ khí chính",
    "Giáp",
    "Nhẫn",
    "Nón",
    "Găng",
    "Giày",
    "Dây chuyền",
    "Vũ khí phụ",
    "Bùa",
    "Bông tai",
]
SHORT = [
    "VK chính",
    "Giáp",
    "Nhẫn",
    "Nón",
    "Găng",
    "Giày",
    "Dây chuyền",
    "VK phụ",
    "Bùa",
    "Bông tai",
]
ORDER = [0, 7, 3, 1, 4, 5, 6, 8, 2, 9]  # paper-doll order on screen
KIND = list(range(10))
PLACES = {}  # every slot has its own item type
# Each item type rolls its main stat from a small pool.
POOL = {
    0: ["atk", "atk", "atk%", "crit%"],
    1: ["hp", "hp", "hp%", "guard%"],
    2: ["atk%", "crit%", "drain%", "bonus%"],
    3: ["hp", "hp%", "guard%", "evade%"],
    4: ["atk", "speed%", "crit%", "atk%"],
    5: ["hp", "speed%", "evade%", "hp%"],
    6: ["atk%", "hp%", "bonus%", "boss%"],
    7: ["atk", "hp", "guard%", "boss%"],
    8: ["drain%", "boss%", "crit%", "hp%"],
    9: ["crit%", "bonus%", "speed%", "evade%"],
}
UNIT = {
    "atk": " ATK",
    "hp": " HP",
    "atk%": "% ATK",
    "hp%": "% HP",
    "speed%": "% tốc đánh",
    "crit%": "% chí mạng",
    "bonus%": "% ST chí mạng",
    "guard%": "% giảm ST",
    "evade%": "% né",
    "drain%": "% hút máu",
    "boss%": "% ST boss",
}
NAMES = list(zip(*((h["items"] + SLOT[len(h["items"]) :])[: len(SLOT)] for h in config.heroes)))
PETS = [
    "Cáo lửa",
    "Gấu trăng",
    "Chim gió",
    "Rồng con",
    "Phượng hoàng",
    "Kỳ lân",
    "Mèo vàng",
    "Cú tuyết",
    "Sóc kho báu",
]
# Every pet you own adds its bonus; the companion in battle gets a further ×1.5.
PET_STAT = ["force", "life", "speed", "crit", "drain", "boss", "gold", "xp", "chest"]
PET_NAME = ["ATK", "HP", "tốc đánh", "chí mạng", "hút máu", "ST boss", "vàng", "EXP", "tỉ lệ rương"]
PET_STEP = [3, 5, 2, 1, 1, 3, 4, 4, 3]
PET_WHEEL = [3, 4, 5, 8]  # only from the event wheel
# Two-row sprites; at Lv10 a pet evolves: new look and name, bonus ×1.5.
PET_SPRITE = [
    [" /\\_/\\ ", "( o.o )~"],
    [" (\\_/) ", " (•ᴥ•) "],
    ["  ,_,  ", " (•v•)>"],
    [" <\\_/> ", " (ᴖ_ᴖ)~"],
    ["  \\|/  ", " ~(◉)> "],
    ["   ⋀   ", " (•ᴗ•)ᐳ"],
    [" /\\_/\\ ", "(=^.^=)"],
    [" {\\_/} ", " (◉v◉) "],
    [" (\\_   ", " (•ᴥ•)◎"],
]
PET_EVOLVED = [
    [" /\\♦/\\ ", "(◕‿◕)≋≋"],
    [" (\\☾/) ", " (◕ᴥ◕) "],
    ["  ✦_✦  ", " (◕v◕)≫"],
    ["<\\♛_/>", " (◕▽◕)≈≈"],
    ["  \\✹/  ", "≈(◉)≫ "],
    ["   ✦   ", " (◕ᴗ◕)ᐳ"],
    [" /\\$/\\ ", "(=◕.◕=)"],
    [" {✧_✧} ", " (◕v◕) "],
    [" (\\_ ✦ ", " (◕ᴥ◕)◎"],
]
EVOLVED = [
    "Hỏa Hồ",
    "Nguyệt Hùng",
    "Phong Điểu",
    "Long Vương",
    "Bất Tử Điểu",
    "Thiên Mã",
    "Kim Miêu",
    "Tuyết Cú",
    "Bảo Thử",
]
PET_ART = [rows[1].strip() for rows in PET_SPRITE]


def appearance(g, h):
    """An explicit None overrides the equipped bonus with the base costume."""
    equipped = g.get("skin", ())
    return g.get("appearance", {}).get(str(h), equipped[h] if h < len(equipped) else None)


def pet_name(g, k):
    return EVOLVED[k] if g["pets"][k] >= 10 else PETS[k]


def pet_look(g, k):
    return PET_EVOLVED[k] if g["pets"][k] >= 10 else PET_SPRITE[k]


def pet_gain(g, k):
    n = g["pets"][k]
    return round(n * PET_STEP[k] * (1.5 if g["pet"] == k else 1) * (1.5 if n >= 10 else 1))


def pet_bonus(g, stat):
    """Percent bonus to one stat from the pet collection."""
    return sum(pet_gain(g, k) for k in range(len(PETS)) if PET_STAT[k] == stat)


def places(i):
    """Slots an item can be worn in."""
    return PLACES.get(KIND[i[1]], [i[1]])


def main_kind(i):
    return loot.main_kind(i)


def shown(i):
    """Main stat as it is applied: HP shows the ×6 HP value."""
    v = forge.value(i)
    return v * 6 if main_kind(i) == "hp" else v


def main_text(i):
    return f"+{shown(i)}{UNIT[main_kind(i)]}" if i else "—"


def main_value(kind, slot, value):
    """Scale a rolled weapon-size value to a main stat."""
    if kind == "atk":
        return value if slot == 0 else max(1, round(value * 0.5))
    if kind == "hp":
        return value if slot == 1 else max(1, round(value * 0.5))
    if kind == "atk%":
        return max(1, round((3 if slot == 2 else 2) * value**0.6))
    if kind == "hp%":
        return max(1, round(2 * value**0.6))
    if kind == "speed%":
        return max(1, round(0.8 * value**0.45))
    if kind == "bonus%":
        return max(1, round(1.5 * value**0.5))
    return max(1, round(0.6 * value**0.4))


RARITY = config.items["rarities"]
CHEST = config.items["chests"]
ZONE = [m["zone"] for m in config.monsters]
MONSTER = [m["name"] for m in config.monsters]
UNLOCK = [h["unlock"] for h in config.heroes]
DIFFICULTY = ["Normal", "Hard", "Nightmare", "Hell", "Abyss"]
RUNES = ["Vàng", "EXP", "Rương", "Giới hạn AFK", "Sức mạnh"]
PRIORITY = ["Cân bằng", "Vàng", "EXP", "Rương", "Ải cao nhất"]
CAP = 100
EMPTY = -1  # an empty team slot
COIN = 0.0001  # chance per defeated enemy to find a rare coin (0.01%)
KEY = 0.001  # chance per normal enemy on the boss stage to drop that boss's key (0.1%)
KEY_GAP = 1500  # kills after a key drop before the next can drop, at stage 50


def key_gap(s):
    """Higher stages need longer farming between keys: 650 kills at stage 5, 3200 at 90."""
    return 500 + 30 * min(s, 100)


START = [0, 1]  # Bram and Iris; others come from quests or the wheel


BOSS_TITLE = [
    "Non",
    "Gai",
    "Hung Tợn",
    "Lửa",
    "Thủ Lĩnh",
    "Bóng Ma",
    "Cổ Đại",
    "Huyết Nguyệt",
    "Băng Giá",
    "Chúa Tể",
]
BOSS_CROWN = ["", "ᐞ", "ψ", "≀", "♜", "◌", "⌘", "☾", "❄", "♛"]
BOSS_TINT = [None, 180, 203, 208, 221, 141, 137, 160, 153, 220]


def boss_name(s):
    """Every boss stage has its own boss: the zone's beast with a stage title."""
    base, k = MONSTER[(s - 1) // 10 % 10], (s - 1) % 10
    return f"Chúa Tể {base}" if k == 9 else f"{base} {BOSS_TITLE[k]}"


def additions():
    return dict(
        paths=[0] * len(HERO),
        presets=[None] * 4,
        auto_sets=False,
        difficulty=0,
        unlocked=0,
        depth=0,
        filter=3,
        records={},
        analytics=[],
        minutes=0.0,
        codex={},
        weekly="",
        dungeon=None,
        achievements=[],
        title="",
        vault="",
        rush=0,
        mirror="",
        hardcore=False,
        fallen=False,
        party_mode="manual",
        modheroes=HERO.copy(),
    )


def effective(g, s):
    return s + g["difficulty"] * 100 + g["depth"] * 100


def group(g, mode):
    if mode == 0 and g["priority"] == 1:
        mode = 2
    preset = g["presets"][mode] if g["auto_sets"] else None
    if preset and not (g["mission"] and g["mission"][0] in preset["team"]):
        view = dict(g, **{k: v for k, v in preset.items() if k != "gear"})
        view.pop("_catalog", None)
        if preset.get("gear"):
            view["gear"] = virtual_gear(g, preset["gear"])
        return view
    return g


def virtual_gear(g, saved):
    """Gear rows as a build remembers them, without moving anything: for fights only."""
    pool = {}
    for i in [x for row in g["gear"] for x in row if x] + g["bag"]:
        if "uid" in forge.meta(i):
            pool[forge.meta(i)["uid"]] = i
    rows = [list(row) for row in g["gear"]]
    for key, row in saved.items():
        h = int(key)
        for slot, want in enumerate(row):
            if want in pool and pool[want][0] == h and slot < len(rows[h]):
                rows[h][slot] = pool[want]
    return rows


def activity_team(g, mode):
    return lineup(group(g, mode))


def extras():
    return dict(
        skills=[[0, 0] for _ in HERO],
        pets=[0] * len(PETS),
        pet=-1,
        mission=None,
        book=[],
        tower=0,
        daily="",
        souls=0,
        record=0,
        cycles=0,
    )


def owned(g):
    """Heroes the player can use, in roster order."""
    return sorted(g["owned"])


def roster(g):
    return len(g["owned"])


def blank():
    return arena.Unit(0, 0, 0, 1.0, 0, 0, 0, 0, 0, 0, 0, False, False, False)


def is_blank(u):
    return u.hp == 0 and u.atk == 0


def tally():
    return dict(kills=0, bosses=0, chests=0, forges=0)


def v6():
    return dict(
        orders={},
        legacy=[0, 0, 0],
        guides=[],
        history=[],
        ruin_runs=0,
        owned=list(START),
        quest=dict(step=0, base=tally()),
        tally=tally(),
        coins=0,
        pity=0,
        spins=0,
        skins=[],
        skin=[None] * len(HERO),
        appearance={},
        titles=[],
        keys={},
        pin=None,
        stones=[0, 0, 0, 0],
        **talents.defaults(),
        kit=[kits.blank() for _ in HERO],
        stars=[0] * len(HERO),
        shards=[0] * len(HERO),
        claimed=[],
        frame="",
    )


def cp(u):
    return round(10 * loot.rating(u))


def team_cp(g):
    return sum(cp(u) for u in lineup(g))


def discover(g, items):
    seen = set(g.get("album", []))
    for item in items:
        if item:
            seen.add(item[1] * 10 + item[2])
    g["album"] = sorted(seen)
    found = set(g["book"])
    for item in items:
        if item:
            if item[1] < 3:  # the collection tracks each hero's three signature items
                found.add(item[0] * 3 + item[1])
    g["book"] = sorted(found)


def _schema_dispatch(name, reference, g, *args):
    if arena.BACKEND == "python":
        return reference(g, *args)
    from afk_sh import native, onboard

    return native.dispatch(name, reference, g, *args, len(onboard.STEPS))


def new():
    """A fresh save. afk-core builds it in rust and verify (core/src/actions/save.rs)."""
    stamp = time.time()
    seed = random.randrange(2**32)
    g = {}
    _schema_dispatch("new_game", _reference_new_into, g, seed, stamp)
    return g


def _reference_new_into(g, seed, stamp, steps=None):
    g.update(reference_new(seed, stamp))


def reference_new(seed=None, stamp=None):
    g = dict(
        **extras(),
        **additions(),
        **v6(),
        version=8,
        personal=[0] * len(HERO),
        peak=[1] * len(HERO),
        stamp=time.time() if stamp is None else stamp,
        gold=160,
        xp=90,
        dust=0,
        level=[1] * len(HERO),
        team=[0, 1, EMPTY],
        gear=[[None] * len(SLOT) for _ in HERO],
        bag=[],
        chests={"1:0": 4, "1:1": 1},
        pending=empty(),
        runes=[0] * 5,
        frontier=1,
        stage=1,
        boss=False,
        auto=True,
        priority=0,
        waves=0,
        elapsed=0.0,
        kills=0,
        best=0,
        compact=False,
        recycle=True,
        gate=False,
        log=["Quà đầu game • 5 rương trong kho [I]"],
        seed=random.randrange(2**32) if seed is None else seed,
        count=0,
    )
    g.pop("skills")
    g.pop("paths")
    from afk_sh import ascend, onboard, runes

    ascend.normalise(g)
    runes.normalise(g)
    onboard.normalise(g, new=True)
    for h in START:
        kits.learn(g, h, "a0")  # the starting point goes to the first active
    return g


def empty():
    return dict(gold=0, xp=0, kills=0, chests={}, seconds=0, coins=0)


def save(g):
    if getattr(g, "shared", False):
        return  # the daemon commits a complete key action, including any nested saves
    g.pop("_when", None)
    g.pop("_away", None)
    if arena.BACKEND != "python":
        from afk_sh import native

        if SAVE == HOME / "party.json" and native.has_store() and native.save(g, HOME):
            return
    reference_save(g)


def reference_save(g):
    g.pop("_when", None)
    g.pop("_away", None)
    HOME.mkdir(parents=True, exist_ok=True)
    tmp = SAVE.with_suffix(".tmp")
    tmp.write_text(json.dumps(g, ensure_ascii=False), encoding="utf8")
    tmp.replace(SAVE)


def load():
    """The save on disk, migrated; a new game when there is none. afk-core reads,
    backs up and migrates it in rust (core/src/store.rs)."""
    if arena.BACKEND != "python" and SAVE == HOME / "party.json":
        from afk_sh import native

        if native.has_store():
            if arena.BACKEND == "verify":
                got = native.load(HOME, dry=True)
                want = reference_load()
                if got is not None and got[0] is not None:
                    native.compare(want, got[0], "load")
                return want
            got = native.load(HOME)
            if got is not None:
                return new() if got[0] is None else got[0]
    return reference_load()


def reference_load():
    if not SAVE.exists():
        return new()
    g = json.loads(SAVE.read_text(encoding="utf8"))
    if g["version"] in (1, 2, 3, 4, 5, 6, 7):
        backup = SAVE.with_name(f"party-v{g['version']}.json")
        if not backup.exists():
            shutil.copy2(SAVE, backup)
    migrate(g)
    return g


def migrate(g):
    """Bring an older save up to date. afk-core runs it in rust and verify."""
    return _schema_dispatch("migrate", _reference_migrate_steps, g)


def _reference_migrate_steps(g, steps=None):
    reference_migrate(g)


def reference_migrate(g):
    # Gold and EXP no longer wait for C; move anything still pending into the wallet.
    pend = g.get("pending") or {}
    g["gold"] = g.get("gold", 0) + pend.get("gold", 0)
    g["xp"] = g.get("xp", 0) + pend.get("xp", 0)
    if pend:
        pend["gold"] = pend["xp"] = 0
    if g["version"] in (1, 2):
        upgrade_old(g)
    if g["version"] == 3:
        g.update(additions())
        if g.get("snapshot"):
            g["snapshot"] = None
            g["elapsed"] = 0.0
        g["version"] = 4
        if g["best"] == 100:
            g["unlocked"] = 1
    if g["version"] == 4:
        g["personal"] = [0] * len(HERO)
        g["peak"] = list(g["level"])
        # Preserve specializations learned before level requirements existed.
        for preset in [g] + [p for p in g["presets"] if p]:
            for h, path in enumerate(preset["paths"]):
                if path:
                    g["peak"][h] = max(g["peak"][h], path * 3)
        g["version"] = 5
    if g["version"] == 5:
        if HERO[: len(g["modheroes"])] == g["modheroes"]:
            g["modheroes"] = HERO.copy()
        g.update(v6())
        # Heroes beyond Bram and Iris are earned again through quests.
        # Levels, gear and skills stay; the current fight restarts.
        g["team"] = [h if h in START else EMPTY for h in g["team"]]
        for h in START:
            if h not in g["team"]:
                g["team"][g["team"].index(EMPTY)] = h
        for preset in g["presets"]:
            if preset:
                preset["team"] = [h if h in START else EMPTY for h in preset["team"]]
        if g["mission"] and g["mission"][0] not in START:
            g["mission"] = None
        g["snapshot"] = None
        g["elapsed"] = 0.0
        g["pending"].setdefault("coins", 0)
        g["version"] = 6
    for key, value in v6().items():
        g.setdefault(key, value)
    if g["version"] == 6:
        # Ten equipment slots, rolled main stats, more affix lines, wheel pets.
        for row in g["gear"]:
            row.extend([None] * (len(SLOT) - len(row)))
        for preset in g["presets"]:
            if preset and "gear" in preset:
                for row in preset["gear"]:
                    row.extend([None] * (len(SLOT) - len(row)))
        for i in [x for row in g["gear"] for x in row if x] + g["bag"]:
            loot.top_up(i)
        g["pets"].extend([0] * (len(PETS) - len(g["pets"])))
        g["version"] = 7
    for row in g["gear"]:
        row.extend([None] * (len(SLOT) - len(row)))
    g["pets"].extend([0] * (len(PETS) - len(g["pets"])))  # pets added within version 7
    talents.normalise(g)
    from afk_sh import ascend, onboard, runes

    ascend.normalise(g)
    runes.normalise(g)
    onboard.normalise(g)
    # Older saves may be missing rarities earned by ascending gear.
    discover(g, [i for row in g["gear"] for i in row if i] + g["bag"])
    g.setdefault("keys", {})
    g.setdefault("pin", None)
    g.setdefault("stones", [0, 0, 0, 0])
    if g["version"] == 7:
        upgrade_v7(g)
    if g["version"] != 8:
        raise ValueError("Unsupported save version")
    if g["modheroes"] != HERO:
        raise ValueError("Use the original mod and save profile")
    while len(g["level"]) < len(HERO):
        g["level"].append(1)
        g["gear"].append([None] * len(SLOT))
    for key, fill in (
        ("personal", 0),
        ("peak", 1),
        ("skin", None),
        ("stars", 0),
        ("shards", 0),
    ):
        g[key].extend([fill] * (len(HERO) - len(g[key])))
    g.setdefault("appearance", {})
    kits.state(g, 0)  # pads the per-hero skill list


def upgrade_v7(g):
    """Skill sets replace talents, the two stat branches and specialisations. Every point
    comes back as a skill point; the old ultimate level carries over to the first active."""
    old = g.get("skill_lv", [])
    g["kit"] = []
    for h in range(len(HERO)):
        st = kits.blank()
        if h in g["owned"]:
            st["lv"]["a0"] = max(1, old[h][0] if h < len(old) else 1)
            st["act"].append("a0")
        g["kit"].append(st)
    for key in ("talents", "skill_lv", "skills", "paths"):
        g.pop(key, None)
    for preset in g["presets"]:
        if preset:
            preset.pop("skills", None)
            preset.pop("paths", None)
    g["snapshot"] = None
    g["elapsed"] = 0.0
    g["version"] = 8
    for h in g["owned"]:
        kits.auto(g, h)


def upgrade_old(g):
    if g["version"] == 1:
        upgrade_v1(g)
    if g["version"] != 2:
        return
    g.update(extras())
    g["record"] = g["best"]
    while len(g["gear"]) < len(HERO):
        g["gear"].append([None] * 3)
    g["level"].extend([1] * (len(HERO) - len(g["level"])))
    for row in g["gear"] + [g["bag"]]:
        discover(g, row)
    g["version"] = 3


def upgrade_v1(g):
    if g["version"] != 1:
        return
    rng = random.Random(g["seed"])
    for row in g["gear"] + [g["bag"]]:
        for item in row:
            loot.enrich(item, rng)
    g.update(version=2, elapsed=0.0, gate=False, waves=0)
    log(g, "Đã thêm dòng phụ • trận dở bắt đầu lại")


def log(g, msg):
    history = g.setdefault("history", [])
    if history and history[-1][0] == msg:
        history[-1][1] += 1
    else:
        history.append([msg, 1])
        del history[:-60]
    if not g["log"] or g["log"][-1] != msg:
        g["log"] = (g["log"] + [msg])[-5:]


def loot_count(p):
    return sum(p["chests"].values())


def chest(p, s, t, n=1, boss=False):
    k = f"{s}:{t}" + (":1" if boss else "")
    p["chests"][k] = p["chests"].get(k, 0) + n


def xp_limit(n):
    if arena.BACKEND in ("rust", "verify") and type(n) is int and 1 <= n <= 100000:
        from afk_sh.native import library

        result = library().afk_xp_limit(n)
        if arena.BACKEND == "verify" and result != reference_xp_limit(n):
            raise AssertionError(f"afk-core EXP limit mismatch at level {n}")
        return result
    return reference_xp_limit(n)


def reference_xp_limit(n):
    # Integer tenths allow a 30% share even for a single point of EXP.
    return 10 * max(
        15, round(15 * n**1.4 * (1 + max(0, min(n, 100) - 4) / 28) * max(1, n / 100) ** 1.6)
    )


def xp_progress(g, h):
    return g["personal"][h] / xp_limit(g["level"][h])


def award(g, team, amount):
    from afk_sh import ascend

    active = {u.hero for u in team if not is_blank(u)}
    gained = []
    for h in owned(g):
        g["personal"][h] += amount * (10 if h in active else 3)
        old = g["level"][h]
        ascend.climb(g, h)  # stops at the next breakthrough; the rest is held
        if old != g["level"][h]:
            g["peak"][h] = max(g["peak"][h], g["level"][h])
            gained.append(f"{HERO[h]} Lv{g['level'][h]}")
            kits.auto(g, h)
    if gained:
        log(g, "Lên cấp • " + ", ".join(gained))
        if g["gate"] and g["auto"] and encounter(g, g["frontier"], True)["win"]:
            g["gate"] = False


def can_wear(g, i):
    return i[4] <= g["level"][i[0]] or forge.meta(i).get("attuned", False)


def unwear(g, i):
    if i:
        if not can_wear(g, i):
            forge.attach(i)
            forge.meta(i)["attuned"] = True
        g["bag"].append(i)


def cost(g, h):
    n = g["level"][h]
    return int(32 * n**1.42), xp_limit(n) // 10


def target(g, i):
    """Slot an item would go to: an empty matching slot first, else the one it improves most."""
    h = i[0]
    spots = places(i)
    free = [p for p in spots if g["gear"][h][p] is None]
    if free:
        return free[0]
    return max(spots, key=lambda p: loot.rating(loot.unit(g, h, BASE, i, p)))


def profile(g, h, item=None, at=None):
    cache = g.get("_catalog")
    if item is None and cache is not None:
        if h not in cache.profiles:
            cache.profiles[h] = loot.unit(g, h, BASE)
        return cache.profiles[h]
    if item is not None and at is None:
        spots = places(item)
        at = next((p for p in spots if g["gear"][h][p] is None), None)
        if at is None:
            return max((loot.unit(g, h, BASE, item, p) for p in spots), key=loot.rating)
    return loot.unit(g, h, BASE, item, at)


def stats(g, h):
    u = profile(g, h)
    return u.atk, u.hp


def power(item):
    return forge.value(item)


def lineup(g):
    return synergy(tuple(blank() if h == EMPTY else profile(g, h) for h in g["team"]))


HEALERS = (3, 7)  # priest and druid kits


def bonds(team):
    """Team bonuses: [(text, which units, field, % or points)]."""
    units = [u for u in team if not is_blank(u)]
    out = []
    elements = [u.element for u in units if u.element]
    for el in sorted(set(elements)):
        if elements.count(el) >= 2:
            out.append((f"2 tướng hệ {arena.ELEMENTS[el]}: +15% ST nguyên tố", el, "elem", 15))
    if len(set(elements)) >= 3:
        out.append(("3 hệ khác nhau: cả đội +8% ATK", None, "atk", 8))
    kits_ = [config.heroes[u.hero]["kit"] for u in units]
    if 0 in kits_ and any(k in HEALERS for k in kits_):
        out.append(("Tank + hồi máu: cả đội +10% HP", None, "hp", 10))
    return out


def synergy(team):
    for _text, el, field, value in bonds(team):
        new = []
        for u in team:
            if is_blank(u) or (el is not None and u.element != el):
                new.append(u)
            elif field == "elem":
                new.append(u._replace(elem=u.elem + value))
            else:
                new.append(u._replace(**{field: round(getattr(u, field) * (1 + value / 100))}))
        team = tuple(new)
    return team


def encounter(g, s=None, boss=None):
    active = s is None and boss is None
    s = g["stage"] if s is None else s
    boss = g["boss"] if boss is None else boss
    if active and g.get("snapshot"):
        team = tuple(arena.revive_unit(u) for u in g["snapshot"])
    else:
        team = activity_team(g, 1 if boss else 0)
    return arena.fight(team, effective(g, s), boss, 0 if boss else g["count"] % 6)


def item_level(g, s):
    return effective(g, s)


def reward(g, s):
    if arena.BACKEND in ("rust", "verify") and 1 <= s <= CAP and g["depth"] < 10000:
        from afk_sh import native

        result = native.reward(g, s)
        if arena.BACKEND == "verify" and result != reference_reward(g, s):
            raise AssertionError(f"afk-core reward mismatch at stage {s}")
        return result
    return reference_reward(g, s)


def reference_reward(g, s):
    a, b, c = g["runes"][:3]
    tier = g["difficulty"] + g["depth"]
    # Gold grows slowly enough that each big breakthrough costs a few hours of farming.
    gold = 4 * (1.045 ** (s - 1) if not tier else 1.045**99 * (tier + s / 100) ** 1.7)
    return (
        round(
            gold
            * (1 + 0.12 * a + 0.05 * g["souls"] + 0.02 * (len(g["book"]) // 3))
            * (1 + pet_bonus(g, "gold") / 100)
        ),
        round(
            4
            * 1.075 ** (s - 1 if not tier else 99)
            * (1 if not tier else (tier + s / 100) ** 1.7)
            * (1 + 0.12 * b + 0.01 * sum(n >= 100 for n in g["codex"].values()))
            * (1 + pet_bonus(g, "xp") / 100)
        ),
        # About 25–60 chests an hour: gear quality, not quantity, should carry progress.
        min(0.1, (0.012 + 0.0004 * s) * (1 + 0.10 * c) * (1 + pet_bonus(g, "chest") / 100)),
    )


def rates(g, s):
    cache = g.get("_catalog")
    if cache is None:
        return _rates(g, s)
    if s not in cache.rates:
        cache.rates[s] = _rates(g, s)
    return cache.rates[s]


def _rates(g, s):
    return _team_rates(g, s, activity_team(g, 0))


def _team_rates(g, s, team):
    if arena.BACKEND in ("rust", "verify"):
        from afk_sh import native

        result = native.rates(g, s, team)
        if result is not None:
            if arena.BACKEND == "verify" and result != reference_rates(g, s, team):
                raise AssertionError(f"afk-core rates mismatch at stage {s}")
            return result
    return reference_rates(g, s, team)


def reference_rates(g, s, team):
    trials = [arena.fight(team, effective(g, s), False, k) for k in range(6)]
    if not all(t["win"] for t in trials):
        return [0, 0, 0]
    gold, xp, chance = reward(g, s)
    bonus = sum(2 if t.get("elite", -1) >= 0 else 1 for t in trials) / len(trials)
    time = sum(t["duration"] for t in trials)
    return [v * 360 * bonus / time for v in (gold, xp, chance * 0.95 + 0.05)]


def best_stage(g):
    top = g["frontier"]
    p = g["priority"]

    def score(s):
        a, b, c = top_rates if s == top else _team_rates(g, s, team)
        if not a:
            return (-1, s)
        return [(a * b * c) ** (1 / 3), a, b, c, s][p], s

    pin = g.get("pin")
    if pin and pin <= top:
        return pin
    team = activity_team(g, 0)
    top_rates = _team_rates(g, top, team)
    if g["best"] < CAP and not keys(g) and top_rates[0]:
        return top  # hunt for the boss key on its own stage
    return max(range(1, top + 1), key=score)


def reset(g):
    g.pop("next_stage", None)
    g.update(snapshot=None, elapsed=0.0, waves=0, boss=False, stage=best_stage(g))


def keys(g, s=None):
    return g.get("keys", {}).get(str(g["frontier"] if s is None else s), 0)


def find_keys(g, rolls, s):
    _apply_keys(g, rolls, s)


def _apply_keys(g, rolls, s, found=None):
    """Normal enemies on a stage drop that stage's boss key at 0.1%. Seeded like coins.
    A key opens only its own stage's boss."""
    g["key_gap"] = max(0, g.get("key_gap", 0) - rolls)
    if g["key_gap"]:
        return 0
    if found is None:
        rng = random.Random(f"{g['seed']}/key/{g['kills']}/{g['count']}/{g['cycles']}")
        found = min(1, sum(rng.random() < KEY for _ in range(rolls)))
    if found:
        g["key_gap"] = key_gap(s)
        g["keys"][str(s)] = keys(g, s) + found
        log(g, f"⚷ Nhặt chìa {boss_name(s)} (ải {s})!")
    return found


STONE_RATE = [0.004, 0.0015, 0.0004, 0.0]  # per normal wave at stage 50
STONE_FROM = [1, 30, 50, 999]  # first stage where each stone drops from waves


def stone_odds(s):
    """Chance per won wave for each stone on stage s; higher stages drop more."""
    return [
        rate * (0.5 + s / 100) if s >= start else 0 for rate, start in zip(STONE_RATE, STONE_FROM)
    ]


def find_stones(g, s, boss=False, gain=None):
    """Seeded like coins, so offline catch-up and the status bar agree."""
    have = forge.stones(g)
    if gain is None:
        rng = random.Random(f"{g['seed']}/stone/{g['kills']}/{g['count']}/{g['cycles']}/{boss}")
        if boss:
            gain = [
                1 + s // 25,
                int(s >= 30 and rng.random() < 0.5),
                int(s >= 50 and rng.random() < 0.2),
                int(s % 10 == 0),
            ]
        else:
            gain = [int(rng.random() < p) for p in stone_odds(s)]
    for k, n in enumerate(gain):
        have[k] += n
    if not boss and gain[2]:
        log(g, f"⬙ Nhặt {forge.STONES[2]} ở ải {s}!")
    return gain


def boss_trait(s):
    return arena.TRAITS[(s - 1) % 10]


def uid(g, i):
    """A stable id for an item, given the first time a build remembers it."""
    m = forge.meta(i)
    if "uid" not in m:
        g["uids"] = g.get("uids", 0) + 1
        m["uid"] = g["uids"]
    return m["uid"]


def gear_ids(g):
    """{hero: [uid or None per slot]} for every hero, to restore with wear_ids."""
    out = {}
    for h in owned(g):
        row = []
        for i in g["gear"][h]:
            if i:
                forge.attach(i)
                row.append(uid(g, i))
            else:
                row.append(None)
        out[str(h)] = row
    return out


def wear_ids(g, saved):
    """Put back the items a build remembers, from the bag. Missing items are skipped."""
    moved = 0
    for key, row in saved.items():
        h = int(key)
        for slot, want in enumerate(row):
            if not want or slot >= len(g["gear"][h]):
                continue
            now = g["gear"][h][slot]
            if now and forge.meta(now).get("uid") == want:
                continue
            found = next(
                (n for n, i in enumerate(g["bag"]) if forge.meta(i).get("uid") == want), None
            )
            if found is None:
                continue
            item = g["bag"].pop(found)
            if now:
                g["bag"].append(now)
            g["gear"][h][slot] = item
            moved += 1
    return moved


def fuse_items(g, index, indices=None):
    if arena.BACKEND == "python":
        return reference_fuse_items(g, index, indices)
    from afk_sh import native

    return native.dispatch(
        "fuse_items", reference_fuse_items, g, index, None if indices is None else sorted(indices)
    )


def reference_fuse_items(g, index, indices=None):
    """Three items of one hero, slot and rarity become one item a rarity higher."""
    i = g["bag"][index]
    if i[2] >= 5:
        return "Đã là phẩm cao nhất"
    if forge.protected(i):
        return "Món này đã khóa hoặc nâng • không ghép"
    same = [
        n
        for n, x in enumerate(g["bag"])
        if n != index
        and (indices is None or n in indices)
        and x[:3] == i[:3]
        and not forge.protected(x)
    ][:2]
    if len(same) < 2:
        return f"Cần 3 món {NAMES[i[1]][i[0]]} {RARITY[i[2]]} chưa khóa • đang có {len(same) + 1}"
    parts = [g["bag"][n] for n in [index] + same]
    level = max(forge.meta(x).get("source_level") or stage_of(x[4]) for x in parts)
    rng = random.Random(f"{g['seed']}/fuse/{g['kills']}/{len(g['bag'])}")
    new = roll(level, 0, target=(i[0], i[1]), rng=rng)
    rarity = i[2] + 1
    # rebuild the rolled item at the fused rarity: value and affix lines follow rarity
    base = [i[0], i[1], rarity, max(1, round(new[3] * (2 + rarity * 2) / (2 + new[2] * 2))), level]
    meta = forge.meta(new)
    new = loot.enrich(base, rng)
    new.append(meta)
    for x in parts:
        g["bag"].remove(x)
    forge.meta(new)["origin"] = "Ghép đồ"
    g["bag"].insert(0, new)
    discover(g, [new])
    return f"Ghép 3 → {NAMES[new[1]][new[0]]} {RARITY[new[2]]} Lv{new[4]}"


def fuse_keys(g):
    if arena.BACKEND == "python":
        return reference_fuse_keys(g)
    from afk_sh import native

    return native.dispatch("fuse_keys", reference_fuse_keys, g)


def reference_fuse_keys(g):
    """Three keys of cleared stages become one key for the next boss."""
    old = sorted(
        (int(k) for k, n in g.get("keys", {}).items() for _ in range(n) if int(k) < g["frontier"])
    )
    if len(old) < 3:
        return f"Cần 3 chìa ải cũ để ghép • đang có {len(old)}"
    for k in old[:3]:
        g["keys"][str(k)] -= 1
        if not g["keys"][str(k)]:
            del g["keys"][str(k)]
    s = g["frontier"]
    g["keys"][str(s)] = keys(g, s) + 1
    return f"Ghép chìa ải {', '.join(map(str, old[:3]))} → ⚷ chìa ải {s} ({boss_name(s)})"


def challenge(g, s=None):
    """Fight the boss of stage s (default: the next one) with that stage's key."""
    if arena.BACKEND == "python":
        return reference_challenge(g, s)
    from afk_sh import native

    return native.dispatch("challenge", reference_challenge, g, s)


def reference_challenge(g, s=None):
    if s is None and g["best"] == CAP:
        return "Đã chinh phục 100 ải!"
    if g["boss"]:
        return "Đang đấu boss"
    s = g["frontier"] if s is None else s
    if not keys(g, s):
        return f"Cần ⚷ chìa ải {s} ({boss_name(s)}) • rơi 0,1% mỗi quái thường ở ải {s}"
    g.pop("next_stage", None)
    g.update(snapshot=None, stage=s, boss=True, elapsed=0.0, waves=0)
    if s == g["frontier"]:
        g["gate"] = False
    trait = boss_trait(s).split(":")[0]
    if s == g["frontier"]:
        return f"Đấu {boss_name(s)} • {trait}"
    return f"Đánh lại {boss_name(s)} bằng chìa ải {s} • {trait}"


def farm_stats_key(g):
    return (
        tuple(g["level"]),
        tuple(talents.mastery_level(n) for n in g["mastery"]),
        sum(v >= 500 for v in g["codex"].values()),
    )


def _wave_calendar(when):
    """Bound reuse by local date, including short and long days at DST changes."""
    from datetime import date

    day = date.fromtimestamp(when)
    # Never extrapolate a fixed 24-hour day. Shrink windows spanning midnight.
    # Leave the last second uncached because weekend() rounds to microseconds
    # while date.fromtimestamp floors to whole seconds.
    span = 900
    while span and date.fromtimestamp(when + span) != day:
        span //= 2
    return when + span - 1, day.isoformat(), day.weekday() >= 5


def advance(g, seconds):
    """Dispatch by AFK_CORE. python: reference only. rust: whole runs of normal
    waves in afk-core, the rest here. verify: both, compared, one result kept."""
    mode = arena.BACKEND
    if mode == "python" or seconds <= 0 or g["fallen"]:
        return reference_advance(g, seconds)
    from afk_sh import native

    if not native.has_advance():
        return reference_advance(g, seconds)
    if mode == "verify":
        expected = native.clone(g)
        with native.python_backend():
            reference_advance(expected, seconds)
        if not (native.has_full() and native.advance_full(g, seconds)):
            _advance(g, seconds, native.advance_waves)
        native.compare(expected, g, f"advance({seconds!r})")
        return
    if native.has_full() and native.advance_full(g, seconds):
        return
    return _advance(g, seconds, native.advance_waves)


def reference_advance(g, seconds):
    return _advance(g, seconds, None)


def _advance(g, seconds, segment):
    if seconds <= 0 or g["fallen"]:
        return
    p = g["pending"]
    p["seconds"] += seconds
    if g["mission"]:
        g["mission"][1] = max(0, g["mission"][1] - seconds)
    from afk_sh import daily

    start = g["elapsed"]
    g["elapsed"] += seconds
    e = encounter(g)
    # A catch-up may resolve thousands of waves. Loadouts can change at boss
    # rewards, levels, mastery thresholds or a codex milestone during this call.
    farm_key = None
    calendar_until = None
    spent = -start
    # True once e is built here rather than from a snapshot: then the core can
    # take over, from a farm wave or from a boss.
    handoff = False
    party = None
    while g["elapsed"] + 1e-7 >= e["duration"]:
        if segment is not None and handoff:
            done = segment(g, party, spent)
            if done is not None and done[2]:
                spent, stop, _, bosses = done
                if stop == "fallen":
                    return
                if bosses:
                    farm_key = None  # as after a boss here: rebuild the farm team
                if not g["boss"]:
                    signature = farm_stats_key(g)
                    if signature != farm_key:
                        party = activity_team(g, 0)
                        farm_key = signature
                    e = arena.fight(party, effective(g, g["stage"]), False, g["count"] % 6)
                else:
                    e = encounter(g)
                continue
        spent += e["duration"]
        g["_when"] = g["stamp"] + spent
        left = max(0.0, g["elapsed"] - e["duration"])
        g["snapshot"] = None
        s = g["stage"]
        from afk_sh import reports

        reports.record(g, e, s)
        if e["win"]:
            stat = g["analytics"][-1]
            multiplier = 6 if g["boss"] else 2 if e.get("elite", -1) >= 0 else 1
            gain = reward(g, s)
            stat["gold"] += gain[0] * multiplier
            stat["xp"] += gain[1] * multiplier
            stat["boxes"] += int(g["boss"])
            award(g, e["team"], gain[1] * multiplier)
        if not e["win"] and g["hardcore"]:
            g.update(fallen=True, elapsed=0.0)
            log(g, "Hardcore • Đội đã ngã xuống")
            return
        if g["boss"]:
            if e["win"]:
                if s == CAP:
                    g["unlocked"] = max(g["unlocked"], min(4, g["difficulty"] + 1))
                if s % 10 == 0:
                    prize = roll(
                        item_level(g, s),
                        4,
                        owned(g),
                        boss=True,
                        rng=random.Random(
                            f"{g['seed']}/{g['count']}/{g['cycles']}/{item_level(g, s)}"
                        ),
                    )
                    forge.meta(prize).update(unique=True, origin="Boss " + MONSTER[(s - 1) // 10])
                    g["bag"].append(prize)
                    discover(g, [prize])
                spare = keys(g, s) - 1  # a key is used only when the boss falls
                if spare > 0:
                    g["keys"][str(s)] = spare
                else:
                    g.get("keys", {}).pop(str(s), None)
                g["best"] = max(g["best"], s)
                if s > g["record"]:
                    from afk_sh import onboard

                    onboard.announce(g, g["record"], s)
                g["record"] = max(s, g["record"])
                g["frontier"] = max(g["frontier"], min(CAP, s + 1))
                chest(p, item_level(g, s), 4 if s % 10 == 0 else 3 if s % 5 == 0 else 1, boss=True)
                g["gold"] += gain[0] * 6  # gold and EXP go straight to the wallet
                g["xp"] += gain[1] * 6
                p["kills"] += 1
                g["kills"] += 1
                daily.record_task(g, "bosses", 1, g["_when"])
                g["tally"]["bosses"] += 1
                g["books"] = g.get("books", 0) + (3 if s % 10 == 0 else 1)
                from afk_sh import ascend

                ascend.on_boss(g, s)
                find_stones(g, s, boss=True)
                for h in g["team"]:
                    if h >= 0:
                        g["mastery"][h] += 5
                daily.record_task(g, "kills", 1, g["_when"])
                g["tally"]["kills"] += 1
                coins(g, 1)
                log(
                    g,
                    f"Thắng {boss_name(s)} (ải {s}) • +1 rương"
                    + (" • Phá đảo!" if s == CAP else ""),
                )
            else:
                if s == g["frontier"]:
                    g["gate"] = True
                g["loss"] = reports.defeat(e, s, boss_name(s), boss_trait(s))
                log(
                    g,
                    f"{boss_name(s)} • {e['reason']} • {g['loss']['tips'][0]} • M → Trận thua",
                )
            if g["best"] == CAP and g["difficulty"] == 4:
                g.update(depth=g["depth"] + 1, best=0, frontier=1)
            reset(g)
            farm_key = None
        elif e["win"]:
            a, b, c = gain
            if e.get("elite", -1) >= 0:  # elites pay double
                a, b, c = a * 2, b * 2, min(0.9, c * 2)
            g["gold"] += a
            g["xp"] += b
            killed = len(e["frames"][0].mobs)
            p["kills"] += killed
            g["kills"] += killed
            when = g["_when"]
            day = is_weekend = None
            if seconds >= 60 and arena.BACKEND != "verify":
                if calendar_until is None or when >= calendar_until:
                    calendar_until, cached_day, cached_weekend = _wave_calendar(when)
                if when < calendar_until:
                    day, is_weekend = cached_day, cached_weekend
            daily.record_task(g, "kills", killed, when, day=day)
            g["tally"]["kills"] += killed
            drops = None
            if arena.BACKEND in ("rust", "verify"):
                from afk_sh import native

                if is_weekend is None:
                    is_weekend = weekend(when)
                chance = COIN * (2 if is_weekend else 1)
                drops = native.wave(g, s, killed, chance, KEY, c)
            check = arena.BACKEND == "verify" and drops is not None
            if check:
                before = p.get("coins", 0)
            use = drops if not check else None
            coins(g, killed, use[0] if use else None, is_weekend=is_weekend)
            key_drop = _apply_keys(g, killed, s, use[1] if use else None)
            stones = find_stones(g, s, gain=use[2] if use else None)
            for h in g["team"]:
                if h >= 0:
                    g["mastery"][h] += 1
            g["waves"] += 1
            g["count"] += 1
            from afk_sh import ascend

            if use:
                seal, tier = use[3:]
            else:
                rng = random.Random(g["seed"] + g["count"])
                seed = f"{g['seed']}/seal/{g['count']}"
                seal = random.Random(seed).random() < ascend.wave_chance(s)
                tier = -1
                if rng.random() < c or g["count"] % 150 == 0:
                    tier = rng.choices(range(5), [740, 210, 43, 6, 1])[0]
            if check:
                actual = (p.get("coins", 0) - before, key_drop, stones, seal, tier)
                if actual != drops:
                    raise AssertionError(f"afk-core drops mismatch {actual} != {drops}")
            if seal:
                ascend.award_wave_seal(g, s)
            if tier >= 0:
                chest(p, item_level(g, s), tier)
                stat["boxes"] += 1
                if tier >= 2:
                    log(g, f"Nhặt rương {CHEST[tier]} ở ải {s}")
            g["stage"] = g.pop("next_stage", s)
            if g["auto"] and not g["gate"] and g["best"] < CAP and g["waves"] >= 5 and keys(g):
                challenge(g)
        else:
            g.update(stage=g.pop("next_stage", max(1, s - 1)), waves=0)
        if not g["boss"]:
            signature = farm_stats_key(g)
            if signature != farm_key:
                party = activity_team(g, 0)
                farm_key = signature
            e = arena.fight(party, effective(g, g["stage"]), False, g["count"] % 6)
        else:
            e = encounter(g)  # the snapshot is gone, so this is the saved boss team
        handoff = True
        g["elapsed"] = left
    if g["elapsed"] > 0:
        g["snapshot"] = e["team"]


def weekend(t):
    import datetime

    if arena.BACKEND in ("rust", "verify") and os.name == "posix":
        from afk_sh.native import library

        day = library().afk_weekend(t)
        if day >= 0:
            if arena.BACKEND == "verify" and bool(day) != (datetime.datetime.fromtimestamp(t).weekday() >= 5):
                raise AssertionError(f"afk-core weekend mismatch for {t}")
            return bool(day)
    return datetime.datetime.fromtimestamp(t).weekday() >= 5


def coins(g, rolls, found=None, *, is_weekend=None):
    """Rare coins: each defeated enemy has a 0.01% chance, doubled on weekends.
    Seeded, so the status bar, offline catch-up and the live game always agree."""
    if found is None:
        rng = random.Random(f"{g['seed']}/coin/{g['kills']}/{g['count']}/{g['cycles']}")
        if is_weekend is None:
            is_weekend = weekend(g.get("_when", g["stamp"]))
        chance = COIN * (2 if is_weekend else 1)
        found = sum(rng.random() < chance for _ in range(rolls))
    if found:
        g["pending"]["coins"] = g["pending"].get("coins", 0) + found
        log(g, "✦ Nhặt được Xu Thiên!")


def snapshot(g):
    """A few numbers to compare after an offline catch-up."""
    return dict(
        stamp=g["stamp"],
        gold=g["gold"],
        xp=g["xp"],
        best=g["best"],
        keys=sum(g.get("keys", {}).values()),
        stones=sum(g.get("stones", [])),
        coins=g["pending"].get("coins", 0),
        chests=loot_count(g["pending"]),
        unopened=g["pending"]["chests"].copy(),
        record=g["record"],
        levels=list(g["level"]),
        bag=len(g["bag"]),
        bosses=g["tally"]["bosses"],
        kills=g["tally"]["kills"],
    )


def offline_limit(g):
    return 3600 * (12 + g["runes"][3])


def offline_notice(before, g):
    limit = offline_limit(g)
    if g["stamp"] - before["stamp"] > limit:
        return f"Giới hạn AFK {limit // 3600} giờ"
    return ""


def away(before, g):
    """Short 'while you were away' line, or '' if little time passed."""
    gone = g["stamp"] - before["stamp"]
    if gone < 300:
        return ""
    now = snapshot(g)
    parts = [f"Vắng {int(gone // 3600)}g{int(gone % 3600 // 60):02}p"]
    if notice := offline_notice(before, g):
        parts.append(notice)
    labels = [
        ("gold", "+{:,} vàng"),
        ("xp", "+{:,} EXP"),
        ("kills", "{:,} quái"),
        ("bosses", "{} boss"),
        ("best", "kỷ lục +{}"),
        ("keys", "+{} chìa"),
        ("stones", "+{} đá"),
        ("chests", "+{} rương"),
        ("coins", "+{} xu"),
    ]
    for k, text in labels:
        gain = now[k] - before[k]
        if gain > 0:
            parts.append(text.format(gain))
    if g.get("gate"):
        parts.append(f"kẹt boss ải {g['frontier']} • M → Trận thua")
    return " • ".join(parts) + (" • C nhận rương" if loot_count(g["pending"]) else "")


def sync(g, now):
    dt = max(0, now - g["stamp"])
    advance(g, min(dt, offline_limit(g)))
    g["stamp"] = max(g["stamp"], now)


def reference_sync(g, now):
    """sync with every step in Python, for comparisons."""
    dt = max(0, now - g["stamp"])
    reference_advance(g, min(dt, offline_limit(g)))
    g["stamp"] = max(g["stamp"], now)


def reset_save(g, purge=False):
    """Start over: back the save up (unless purge), then replace it with a new game in
    place. purge also deletes every earlier backup in the save folder."""
    import datetime

    if arena.BACKEND == "rust" and SAVE == HOME / "party.json":
        from afk_sh import native

        stamp = datetime.datetime.now().strftime("%Y%m%d-%H%M%S")
        now = time.time()
        seed = random.randrange(2**32)
        out = native.reset(g, HOME, purge, stamp, seed, now) if native.has_store() else None
        if out is not None:
            g.clear()
            g.update(out[0])
            return out[1]
    HOME.mkdir(parents=True, exist_ok=True)
    kept = ""
    if purge:
        for old in HOME.glob("*.json"):
            old.unlink()
    else:
        stamp = datetime.datetime.now().strftime("%Y%m%d-%H%M%S")
        kept = HOME / f"party-before-reset-{stamp}.json"
        kept.write_text(json.dumps(g, ensure_ascii=False), encoding="utf8")
    fresh = new()
    g.clear()
    g.update(fresh)
    save(g)
    return f"Đã xóa và tạo đội mới · bản sao lưu: {kept}" if kept else "Đã xóa hết dữ liệu và tạo đội mới"


def claim(g):
    if arena.BACKEND == "python":
        return reference_claim(g)
    from afk_sh import native

    return native.dispatch("claim", reference_claim, g)


def reference_claim(g):
    p = g["pending"]
    g["gold"] += p["gold"]
    g["xp"] += p["xp"]
    g["coins"] += p.get("coins", 0)
    for k, n in p["chests"].items():
        g["chests"][k] = g["chests"].get(k, 0) + n
    g["pending"] = empty()
    coin = f"   +{p['coins']} Xu Thiên" if p.get("coins") else ""
    return f"+{loot_count(p)} rương vào Kho" + coin


def changed(g):
    if arena.BACKEND == "python":
        return reference_changed(g)
    from afk_sh import native

    return native.dispatch("changed", reference_changed, g)


def reference_changed(g):
    g["gate"] = False
    if not g["boss"]:
        selected = best_stage(g)
        if selected != g["stage"]:
            if g["elapsed"] > 0:
                g["next_stage"] = selected
            else:
                g.pop("next_stage", None)
                g.update(snapshot=None, elapsed=0.0, waves=0, boss=False, stage=selected)
        else:
            g.pop("next_stage", None)


def upgrade(g, h, many=False):
    if arena.BACKEND == "python":
        return reference_upgrade(g, h, many)
    from afk_sh import native

    return native.dispatch("upgrade", reference_upgrade, g, h, many)


def reference_upgrade(g, h, many=False):
    from afk_sh import ascend

    n = 0
    while True:
        if g["level"][h] >= ascend.gate(g, h):
            break
        a, b = cost(g, h)
        if g["gold"] < a or g["xp"] < b:
            break
        g["gold"] -= a
        g["xp"] -= b
        g["level"][h] += 1
        n += 1
        if not many:
            break
    if n:
        g["peak"][h] = max(g["peak"][h], g["level"][h])
        kits.auto(g, h)
        changed(g)
    if n:
        return f"{HERO[h]} +{n} cấp"
    if g["level"][h] >= ascend.gate(g, h):
        return f"{HERO[h]} cần đột phá Lv{ascend.gate(g, h)} · H → P (hoặc afk ascend {HERO[h].lower()})"
    a, b = cost(g, h)
    return f"Thiếu: cần {a:,}G và {b:,} EXP chung · đang có {g['gold']:,}G, {g['xp']:,} EXP"


# Minimum campaign clear for each purchase. Existing ranks are permanent.
RUNE_STAGES = (0, 0, 0, 3, 5, 8, 10, 12, 15, 18, 21, 25, 30, 40, 50, 60, 70, 80, 90, 100)


def rune_price(n):
    return 6 * (n + 1) + 4 * n * n


def rune_gate(g, n):
    stage = RUNE_STAGES[n]
    return stage if max(g["record"], effective(g, g["best"])) < stage else 0


def rune(g, i):
    if arena.BACKEND == "python":
        return reference_rune(g, i)
    from afk_sh import native

    return native.dispatch("rune", reference_rune, g, i)


def reference_rune(g, i):
    n = g["runes"][i]
    if n >= len(RUNE_STAGES):
        return "Đã tối đa"
    gate = rune_gate(g, n)
    if gate:
        return f"Cần vượt ải {gate} để nâng cấp {n + 1}"
    price = rune_price(n)
    if g["dust"] < price:
        return f"Thiếu bụi • cần thêm {price - g['dust']:,} • S trong túi để phân giải đồ yếu"
    g["dust"] -= price
    g["runes"][i] += 1
    changed(g)
    return f"Phù văn {RUNES[i]} +1"


GEAR_TIERS = [0, 10, 25]  # then every 25 levels: 50, 75, 100, 125, 150 …


def gear_tier(level):
    """The gear level tier at or below a hero level."""
    if level < 25:
        return max(t for t in GEAR_TIERS if t <= max(0, level))
    return 25 * (level // 25)


def need_level(s):
    """Hero level an item from stage s asks for, on the fixed tiers 0, 10, 25, 50, 75 …

    A Normal stage s hero sits near Lv 2s after its breakthrough; harder stages add one
    level each. Stats still follow the stage the item dropped on."""
    return gear_tier(2 * (s - 1) if s <= 100 else s + 98)


def stage_of(level):
    """Rough stage of an item level, for items without a recorded source stage."""
    return level // 2 + 1 if level <= 198 else level - 98


def drop_level(s, boss=False, rng=random):
    if boss and rng.random() < 0.2:
        return s + 5
    if s == 1 and not boss:
        return 1
    return rng.randint(max(1, s - 3), s + 3)


def roll(s, t, heroes=4, target=None, boss=False, rng=random):
    source = s
    if target is None:
        s = drop_level(s, boss, rng)
    pick = rng.choice(heroes) if isinstance(heroes, list) else rng.randrange(heroes)
    h, slot = target if target is not None else (pick, KIND[rng.randrange(len(SLOT))])
    slot = KIND[slot]
    rarity = rng.choices(
        range(6),
        [
            [60, 28, 10, 2, 0, 0],
            [15, 42, 31, 10, 2, 0],
            [0, 10, 45, 35, 10, 0],
            [0, 0, 10, 50, 40, 0],
            [0, 0, 0, 20, 80, 0],  # Thần thoại only from ascending or fusing
        ][t],
    )[0]
    scale = 1.062 ** (min(s, 100) - 1) * (1 + max(0, s - 100) * 0.11) ** 1.3
    value = max(1, round((2 + rarity * 2) * scale * rng.uniform(0.8, 1.2)))
    kind = rng.choice(POOL[slot])
    value = main_value(kind, slot, value)
    i = loot.enrich([h, slot, rarity, value, need_level(s)], rng)
    forge.attach(i, CHEST[t] + " • " + ZONE[((source - 1) // 10) % 10])
    forge.meta(i)["main"] = kind
    forge.meta(i)["source_level"] = source
    forge.meta(i)["zone"] = ((source - 1) // 10) % 10
    if boss:
        forge.meta(i)["origin"] = "Boss " + forge.meta(i)["origin"]
    return i


def label(i):
    h, slot, r, v, s = i[:5]
    return (
        "◇" if forge.protected(i) else ""
    ) + f"{HERO[h]:5} Lv{s:<3} {NAMES[slot][h]:13} {RARITY[r]:12} {main_text(i)}"


def open_boxes(g, n, *, ranked=False):
    if arena.BACKEND == "python":
        return reference_open_boxes(g, n, ranked=ranked)
    from afk_sh import native

    bag = g.get("bag")
    before = {id(i) for i in bag} if type(bag) is list else set()
    out = native.dispatch(
        "open_boxes", lambda g, n, ranked: reference_open_boxes(g, n, ranked=ranked), g, n, ranked
    )
    return native.relink(g, before, out)


def reference_open_boxes(g, n, *, ranked=False):
    from afk_sh.catalog import Catalog

    result = []
    heroes = owned(g)
    for k in sorted(
        list(g["chests"]),
        key=lambda k: (int(k.split(":")[1]), int(k.split(":")[0]), len(k)),
        reverse=True,
    ):
        s, t, *boss = map(int, k.split(":"))
        count = min(g["chests"][k], n)
        for _ in range(count):
            result.append(roll(s, t, heroes, boss=bool(boss)))
        g["chests"][k] -= count
        if not g["chests"][k]:
            del g["chests"][k]
        n -= count
        if not n:
            break
    discover(g, result)
    from afk_sh import daily

    daily.record_task(g, "chests", len(result))
    g["tally"]["chests"] += len(result)
    # Compare each drop at most once for recycling and the results screen.
    view = Catalog().view(g)
    ranks = {}
    for i in result:
        wearable = i[0] in heroes and can_wear(g, i)
        recycle = g["recycle"] and not forge.protected(i) and i[2] <= g["filter"]
        upgrade = (recycle or (ranked and wearable)) and improves(view, i)
        if recycle and not upgrade:
            g["dust"] += 1 + i[2] * 2
        else:
            g["bag"].append(i)
        if ranked:
            ranks[id(i)] = 3 if i[0] not in heroes else 2 if not wearable else 0 if upgrade else 1
    g["bag"].sort(key=lambda i: (i[2], power(i)), reverse=True)
    if ranked:
        return sorted(result, key=lambda i: (ranks[id(i)], -i[2]))
    return sorted(result, key=lambda i: i[2], reverse=True)


def improves(g, i):
    return i[0] in g["owned"] and loot.rating(profile(g, i[0], i)) > loot.rating(profile(g, i[0])) + 1e-9


def keep_item(g, i):
    """Keep locked or worked items, rarities above the salvage filter and upgrades, including
    upgrades a hero cannot wear yet. Weaker gear goes even if its level is ahead."""
    return forge.protected(i) or i[2] > g["filter"] or improves(g, i)


def later(g, i):
    """An item the hero cannot wear yet but that beats what it wears now."""
    return (
        i[0] in g["owned"]
        and not can_wear(g, i)
        and loot.rating(profile(g, i[0], i)) > loot.rating(profile(g, i[0])) + 1e-9
    )


def better(g, i):
    return (
        i[0] in g["owned"]
        and can_wear(g, i)
        and loot.rating(profile(g, i[0], i)) > loot.rating(profile(g, i[0])) + 1e-9
    )


def equip(g, index):
    if arena.BACKEND == "python":
        return reference_equip(g, index)
    from afk_sh import native

    return native.dispatch("equip", reference_equip, g, index)


def reference_equip(g, index):
    i = g["bag"][index]
    if not can_wear(g, i):
        return f"{HERO[i[0]]} cần Lv{i[4]} • hiện Lv{g['level'][i[0]]}"
    g["bag"].pop(index)
    h, s = i[0], target(g, i)
    old = g["gear"][h][s]
    unwear(g, old)
    g["gear"][h][s] = i
    changed(g)
    return label(i) + " • áp dụng trận sau"


def equip_best(g):
    if arena.BACKEND == "python":
        return reference_equip_best(g)
    from afk_sh import native

    return native.dispatch("equip_best", reference_equip_best, g)


def reference_equip_best(g):
    total = 0
    for _ in range(3):  # rings and necklaces fill a second slot on the next pass
        n = equip_pass(g)
        total += n
        if not n:
            break
    if total:
        changed(g)
    return f"Đã thay {total} món • áp dụng trận sau"


def equip_pass(g):
    keep = []
    n = 0
    # Select once per slot. Passive effects of identical types do not stack.
    choices = {}
    best = {}
    for i in g["bag"]:
        h, s = i[:2]
        if not can_wear(g, i) or h not in g["owned"]:
            continue
        value = loot.rating(profile(g, h, i))
        if value > best.get((h, s), 0):
            best[h, s] = value
            choices[h, s] = i
    for i in g["bag"]:
        if choices.get(tuple(i[:2])) is not i:
            keep.append(i)
            continue
        h, s = i[0], target(g, i)
        if better(g, i):
            old = g["gear"][h][s]
            if old:
                if not can_wear(g, old):
                    forge.attach(old)
                    forge.meta(old)["attuned"] = True
                keep.append(old)
            g["gear"][h][s] = i
            n += 1
        else:
            keep.append(i)
    g["bag"] = keep
    return n


def salvage(g, indices=None):
    if arena.BACKEND == "python":
        return reference_salvage(g, indices)
    from afk_sh import native

    return native.dispatch(
        "salvage", reference_salvage, g, None if indices is None else sorted(indices)
    )


def reference_salvage(g, indices=None):
    keep = []
    dust = 0
    why = dict(level=0, guard=0, rare=0, up=0)
    for n, i in enumerate(g["bag"]):
        if indices is not None and n not in indices:
            keep.append(i)
            continue
        if keep_item(g, i):
            keep.append(i)
            why[
                "guard"
                if forge.protected(i)
                else "up"
                if better(g, i)
                else "level"
                if later(g, i)
                else "rare"
            ] += 1
        else:
            dust += 1 + i[2] * 2
    gone = len(g["bag"]) - len(keep)
    g["bag"] = keep
    g["dust"] += dust
    kept = ", ".join(
        f"{n} {label}"
        for n, label in [
            (why["up"], "mạnh hơn"),
            (why["level"], "mạnh hơn khi đủ cấp"),
            (why["guard"], "đã khóa/nâng"),
            (why["rare"], f"phẩm trên {RARITY[g['filter']]}"),
        ]
        if n
    )
    return f"Phân giải {gone} món • +{dust} bụi" + (f" • giữ {len(keep)}: {kept}" if kept else "")
