"""Reproduce the starter-route sweep and measure hot menu redraws without touching a save."""

from itertools import product
from random import Random
from time import perf_counter
from timeit import timeit

from afk_sh import arena, catalog, daily, endgame, kits, panels, ui
from afk_sh import engine as e


def sweep(g, hard):
    s = endgame.ruin_base(g, hard)
    team = e.activity_team(g, 1)
    wins = risky = total = 0
    for path in product(range(3), range(4), range(4), range(4), range(4)):
        total += 1
        for n, pick in enumerate(path, 1):
            boss = endgame.ruin_boss({"hard": hard}, n, pick)
            if not arena.fight(endgame.boosted(team, path[:n]), s + n, boss, n)["win"]:
                break
        else:
            wins += 1
            risky += path[1] == 3
    return total, wins, risky


def daily_comparison():
    """Compare one fixed two-hero build against ten combat variants, no save writes."""
    for chest in (1, 4):
        g = e.new()
        g.update(level=[50] * len(e.HERO), record=50)
        rng = Random(13)
        for h in (0, 1):
            for slot in range(len(e.SLOT)):
                g["gear"][h][slot] = e.roll(50, chest, target=(h, slot), rng=rng)
        team = e.activity_team(g, 1)
        wins = []
        for n, offset in enumerate([0, *daily.TIERS]):
            wins.append(
                sum(arena.fight(team, 50 + offset, True, v, daily_tier=n)["win"] for v in range(10))
            )
        print(f"Lv50 {e.CHEST[chest]} · wins per 10 variants (campaign / daily 1–3): {wins}")


def main():
    daily_comparison()
    g = e.new()
    for hard in (False, True):
        total, wins, risky = sweep(g, hard)
        print(f"hard={hard} starter wins {wins}/{total} (forest {wins - risky}, risky {risky})")
    # A separate fixture for the actual unlock stage. Keep the original control.
    g = e.new()
    g.update(
        record=45,
        level=[90] * len(e.HERO),
        breaks=[8] * len(e.HERO),
        team=[0, 1, 2],
        owned=[0, 1, 2],
        books=1000,
    )
    rng = Random(13)
    for hero in g["team"]:
        kits.auto(g, hero)
        for slot in range(len(e.SLOT)):
            g["gear"][hero][slot] = e.roll(45, 3, target=(hero, slot), rng=rng)
    for hard in (False, True):
        total, wins, risky = sweep(g, hard)
        print(f"hard={hard} stage 45 fixture Lv90 wins {wins}/{total} (risky {risky})")
    g = e.new()
    rng = Random(3)
    for n in (299, 300, 2000):
        g["bag"] = [e.roll(1, 2, target=(0, 0), rng=rng) for _ in range(n)]
        c = catalog.Catalog()

        def home():
            ui.dashboard(c.view(g), 96, 24)

        def inventory():
            panels.chests(c.view(g), 96, 24)

        cold = timeit(home, number=1) * 1000
        inventory()
        print(
            f"{n} items · first home {cold:.2f}ms · warm home {timeit(home, number=100) * 10:.2f}ms · warm bag {timeit(inventory, number=100) * 10:.2f}ms"
        )
    for level in (1, 10**7):
        arena.fight.cache_clear()
        g = e.new()
        g.update(seed=13, stamp=1780272000)
        if level > 1:
            g.update(
                level=[level] * len(e.HERO),
                best=100,
                frontier=100,
                stage=100,
                difficulty=1,
                auto=False,
            )
        start = perf_counter()
        e.advance(g, 43200)
        print(
            f"Lv{level} · 12h catch-up {perf_counter() - start:.2f}s · {g['count']} wins · stage {g['stage']} · hero Lv{g['level'][0]}"
        )


if __name__ == "__main__":
    main()
