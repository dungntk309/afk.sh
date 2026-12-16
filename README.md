# AFK.sh

**An idle RPG that fits in one line of your terminal.** Start with Bram and Iris, unlock a roster of ten heroes, watch them take on waves of monsters, then close the terminal and come back to a pile of chests. AFK.sh runs locally on Python 3.11+ with no runtime dependencies. The game interface is in Vietnamese.

![A party entering the Ash Forest, then fighting its boss](docs/gameplay.gif)

*Campaign view.* Bram takes the front line while Iris and Sora attack from range. Each hero has an independent health bar, mana pool and attack rhythm. Press **V** to collapse the battle into one line.

[Hướng dẫn tiếng Việt](docs/guide-vi.md) · [Gameplay and CLI](docs/play.md) · [Data packs](docs/mods.md) · [Changes](CHANGELOG.md)

Press **M** for activities (dungeons, tower, daily boss, breakthroughs, runes and more), **I** for the store and gear, or **J** to hide combat while keeping menus visible. During regular farming, **F** selects the farming objective. Playback controls only appear in challenges.

## Start playing

Clone the repository and launch the game from the project root.

```sh
git clone https://github.com/dungntk309/afk.sh.git
cd afk.sh
python3 -m afk_sh
```

To make the `afk` command available from any directory, run `pipx install .` inside the checkout. You can also run `./afk` directly on macOS or Linux. Windows support is experimental. Use a UTF-8 terminal with `py -3 -m afk_sh`.

A 96 × 24 window fits the battle, resources, party and controls. At 100 × 32 or more the battle switches to a large scene with detailed, animated heroes and monsters and an effect for every skill. Press **I → 3 → E** to open the starter chests and equip upgrades. Gold and EXP go straight to your wallet; **C** collects the chests found while away. Press **H** to check heroes, **H → P** to break through, **M** for activities, **?** for help and **Q** to save and leave. Press **J** to hide or show the fight while keeping menus and income visible. This choice is saved. Use `./afk --hide-battle` for one session or **V** for one line.

## Choosing an upgrade

![Equipment comparison showing Iris’s two bows, their attributes and the party’s projected damage against the boss](docs/equipment.png)

In this sample fight, Iris trades **8 HP** for **123 more party DPS** against the boss. The left pane shows the loot and the selected bow’s passive. The right pane compares it with the equipped bow. Press **D** for details or **U** in the store to upgrade, lock a piece or socket runes. Item levels come in tiers (0, 10, 25, 50, 75, 100 …) that follow the breakthrough pace; worn gear colours the hero’s portrait by rarity.

## Building a party

- **Break through every ten levels.** Heroes level while away but stop at Lv10, 20, 30 …; EXP earned meanwhile is held. A breakthrough needs the matching campaign stage, gold and region seals, plus element seals and shards at Lv50/100/150. Lv200 caps Normal: clear stage 100 and rebirth a hero with soul gems to go further, once per difficulty.
- **Build skills as trees.** Each hero has six actives and eight passives. Actives branch at levels 5, 10 and 15, with an Awakening branch at 20 after a rebirth. Skill level is capped at hero level ÷ 5.
- **Socket runes.** Items have 0–4 rune holes by rarity. One rune kind per stat, grades ★1–★6 with random values, +10 enhancement, four-of-a-kind sets and the rare Ngộ Đạo rune that lifts a skill past its cap.
- **Farm the dungeons.** The rune dungeon and the seal dungeon have ten floors each and ten shared tickets a day, guarded by their own bosses. The daily boss changes with the weekday and pays element seals; the tower runs in 14-day seasons.
- **Switch strategies.** Save different parties for bosses, gold, farming and the tower, and set rows and skill priorities. Hardcore uses its own save.
- **Collect looks.** Skins, pets and titles come from the wheel and the coin shop. Run `afk gallery` to see every boss, skin, pet and skill effect in colour, or `afk gallery --html FILE` for an animated page.

## From the shell

```sh
afk status
afk --json stats
afk collect
afk open all
afk equip --best
afk upgrade iris --max
afk boss
afk gallery | less -R
afk --theme nord --speed 2
```

Status, inventory, statistics, expedition queries and `afk tmux` read a projected snapshot without writing to disk. Close the interactive session before running commands that write. No daemon or network account is required.

## Saves and distribution

The original save directory is preserved at `~/.eclipse-idle/`. Set `AFK_HOME` for a separate profile. Back up with `afk backup`. The first write with a pre-1.1 save makes a versioned backup. The current encounter can restart once during migration.

This repository is private. No distribution license has been selected.
