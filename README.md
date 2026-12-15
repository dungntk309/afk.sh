# AFK.sh

**An idle RPG that fits in one line of your terminal.** Pick three of eight heroes, watch them take on waves of monsters, then close the terminal and come back to a pile of chests. AFK.sh runs locally on Python 3.11+ with no runtime dependencies. The game interface is in Vietnamese.

![A party entering the Ash Forest, then fighting its boss](docs/gameplay.gif)

*Campaign view.* Bram takes the front line while Iris and Sora attack from range. Each hero has an independent health bar, mana pool and attack rhythm. Press **V** to collapse the battle into one line.

[Hướng dẫn tiếng Việt](docs/guide-vi.md) · [Gameplay and CLI](docs/play.md) · [Data packs](docs/mods.md) · [Changes](CHANGELOG.md)

## Start playing

Clone the repository and launch the game from the project root.

```sh
git clone https://github.com/dungntk309/afk.sh.git
cd afk.sh
python3 -m afk_sh
```

To make the `afk` command available from any directory, run `pipx install .` inside the checkout. You can also run `./afk` directly on macOS or Linux. Windows support is experimental. Use a UTF-8 terminal with `py -3 -m afk_sh`.

A 96 × 24 window fits the battle, income, party and controls. Press **I → 3 → E** to open the starter chests and equip upgrades. Press **C → Enter** to collect, **H** to check individual XP and boost heroes, **M** for activities, **?** for help and **Q** to save and leave. Press **V** to switch to one line.

## Choosing an upgrade

![Equipment comparison showing Iris’s two bows, their attributes and the party’s projected damage against the boss](docs/equipment.png)

In this sample fight, Iris trades **8 HP** for **123 more party DPS** against the boss. The left pane shows the loot and the selected bow’s passive. The right pane compares it with the equipped bow. Press **D** for details or **U** in the inventory to upgrade, socket or lock a piece.

## Building a party

- **Level up while away.** Heroes in battle earn full XP. Unlocked reserves earn 30%. Spend shared XP and gold to boost a favorite.
- **Switch strategies.** Unlock specializations at levels 3, 6 and 9. Save different parties for bosses, gold, farming and the tower.
- **Take on bigger challenges.** Pick buffs between dungeon rooms, fight the weekly boss or climb the endless tower. Hardcore uses its own save.

## From the shell

```sh
afk status
afk --json stats
afk collect
afk open all
afk equip --best
afk upgrade iris --max
afk boss
afk --theme nord --speed 2
```

Status, inventory, statistics, expedition queries and `afk tmux` read a projected snapshot without writing to disk. Close the interactive session before running commands that write. No daemon or network account is required.

## Saves and distribution

The original save directory is preserved at `~/.eclipse-idle/`. Set `AFK_HOME` for a separate profile. Back up with `afk backup`. The first write with a pre-1.1 save makes a versioned backup. The current encounter can restart once during migration.

This repository is private. No distribution license has been selected.
