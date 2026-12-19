# AFK.sh

**An idle RPG that fits in one line of your terminal.** Start with Bram and Iris, unlock a roster of ten heroes, watch them take on waves of monsters, then close the terminal and come back to a pile of chests. The native macOS and Linux build runs offline without Python, Node.js or QuickJS. The game interface is in Vietnamese.

![Bram, Iris and Sora fighting the stage 65 boss in the large battle scene](docs/gameplay.gif)

*The large battle scene (100 × 32 and up).* Bram, Iris and Sora wear gear that colours their portraits, cast skills with their own effects and take on Gấu Thủ Lĩnh, the stage 65 boss. Each hero has an independent health bar, energy and attack rhythm. Press **V** to collapse the battle into one line.

**[▶ Animated gallery](https://dungntk309.github.io/afk.sh/gallery.html)** · Explore the battle preview, game screens, 100 campaign bosses, 6 special bosses, 60 skills, costumes and pet evolutions.

[Hướng dẫn tiếng Việt](docs/guide-vi.md) · [Play on mobile](https://dungntk309.github.io/afk.sh/play/) · [Mobile PWA 1.0](docs/mobile-vi.md) · [Gameplay and CLI](docs/play.md) · [Data packs](docs/mods.md) · [Gallery](https://dungntk309.github.io/afk.sh/gallery.html) · [Changes](CHANGELOG.md)

Press **M** for activities (dungeons, tower, daily boss, breakthroughs, runes and more), **I** for the store and gear, or **J** to hide combat while keeping menus visible. During regular farming, **F** selects the farming objective. Playback controls only appear in challenges.

## New in 1.6.0

- **Y** cycles low, normal and ultra effects. Try `./afk --effects ultra` in a 112 × 34 terminal. Use `--no-animation` for still menus and immediate challenge results.
- **K → P** previews a skill. **K → T** opens a free practice room. Change heroes, skills, elements and the target boss without spending resources or replacing your party.
- **M → Tủ đồ** lets you preview a costume with **P**, wear just its appearance with **X**, or coordinate the party with **T**. **Enter** equips both look and bonus.
- **M → Thú đồng hành → P** compares the base and evolved pet. An evolved companion can heal a wounded ally once per fight.

## Start playing

On macOS or Linux with Homebrew:

```sh
brew tap dungntk309/afk https://github.com/dungntk309/afk.sh
brew install dungntk309/afk/afk
afk
```

`brew upgrade dungntk309/afk/afk` fetches new releases. Or clone the repository and launch the game from the project root.

```sh
git clone https://github.com/dungntk309/afk.sh.git
cd afk.sh
python3 -m afk_sh
```

To make the `afk` command available from any directory, run `pipx install .` inside the checkout. You can also run `./afk` directly on macOS or Linux. Windows support is experimental. Use a UTF-8 terminal with `py -3 -m afk_sh`.

A 96 × 24 window fits the battle, resources, party and controls. At 100 × 32 or more the battle switches to a large scene with detailed, animated heroes and monsters and an effect for every skill. Press **I → 3 → E** to open the starter chests and equip upgrades. Gold and EXP go straight to your wallet; **C** collects the chests found while away. Press **H** to check heroes, **H → P** to break through, **M** for activities, **?** for help and **Q** to save and leave. Press **J** to hide or show the fight while keeping menus and income visible. This choice is saved. Use `./afk --hide-battle` for one session or **V** for one line.

### Native game and CLI

With stable Rust, Cargo and a C compiler, run these commands from the checkout.

```sh
cargo build --release --locked --manifest-path cli/Cargo.toml
cargo build --release --locked --manifest-path renderer/Cargo.toml
./afk
```

For a standalone installation, put `cli/target/release/afk` and `renderer/target/release/afk-render` together in a directory on PATH. The native CLI handles saves, offline play, terminal sessions and cloud sync. Rebuild after editing code or embedded assets. The Homebrew HEAD formula builds both binaries. The stable v1.6.0 archive still uses Python.

The checkout launcher selects the release CLI when available. To use the Python reference, run `AFK_CORE=python ./afk`. For comparisons, build `core/Cargo.toml` in release mode and use `AFK_CORE=verify ./afk`. Mods need the Python package and interpreter. Close existing sessions before switching hosts. Both use the same save directory.

To build a macOS or Linux wheel with both binaries and the core library, run `AFK_NATIVE_WHEEL=1 python3 -m build --wheel` with the Python build package installed. On Windows the platform wheel includes the Rust core and renderer with the Python console host. The default wheel remains portable. See the [migration checks](docs/rust-handoff.md).

### Native terminal chibi

In a source checkout, build once with stable Rust, Cargo and a C compiler. Use Ghostty or Kitty with at least 72 columns and 20 rows.

```sh
cargo build --release --locked --manifest-path renderer/Cargo.toml
./afk --chibi
```

The CLI sends battle snapshots to `afk-render`. Rust draws the scene, sprites, HUD and skill effects, then encodes each PNG. **J** hides the battle and releases the renderer. **V** switches to one line. The tmux status bar never starts the renderer.

Rebuild after changing embedded art. For an installed Python CLI, run `cargo install --locked --path renderer` from this checkout and make sure `afk-render` is on PATH. The text view works without Rust. Set `AFK_NO_DOTS=1` to force it.

## Choosing an upgrade

![Equipment comparison: a Legendary helmet for Iris against the one she wears, with power, HP and effective HP changes](docs/equipment.png)

The left pane lists the loot, upgrades first; the right pane compares the selected piece with what the hero wears, down to power, DPS, HP and every sub-line. Legendary names glint and Mythic names cycle through colours. Press **D** for details or **U** in the store to upgrade, lock a piece or socket runes. Item levels come in tiers (0, 10, 25, 50, 75, 100 …) that follow the breakthrough pace; worn gear colours the hero’s portrait by rarity.

## Looks

![The wardrobe: the Kim Long Hoàng Đế skin for Bram, animated and coloured by his gear](docs/wardrobe.png)

The wardrobe and pet pages draw large animated portraits. Skins, pets and titles come from the wheel and the coin shop; Super rare looks carry an orbiting aura and reborn heroes a ring of stars.

## Building a party

- **Break through every ten levels.** Heroes level while away but stop at Lv10, 20, 30 …; EXP earned meanwhile is held. A breakthrough needs the matching campaign stage, gold and region badges, plus element essences and shards at Lv50/100/150. Lv200 caps Normal: clear stage 100 and rebirth a hero with soul gems to go further, once per difficulty.
- **Build skills as trees.** Each hero has six actives and eight passives. Actives branch at levels 5, 10 and 15, with an Awakening branch at 20 after a rebirth. Skill level is capped at hero level ÷ 5.
- **Socket runes.** Items have 0–4 rune holes by rarity. One rune kind per stat, grades ★1–★6 with random values, +10 enhancement, four-of-a-kind sets and the rare Ngộ Đạo rune that lifts a skill past its cap.
- **Farm the dungeons.** The rune dungeon and the badge dungeon have ten floors each and ten shared tickets a day, guarded by their own bosses. The daily boss changes with the weekday and pays element essences; the tower runs in 14-day seasons.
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
afk ascend iris
afk boss
afk gallery | less -R
afk --theme nord --speed 2
```

Status, inventory, statistics, expedition queries and `afk tmux` read a projected snapshot without writing to disk. Close the interactive session before running commands that write. No daemon or network account is required.

## Saves and distribution

Saves live in `~/.afk-sh/`. A save folder from the game's old name, `~/.eclipse-idle/`, is moved there on first start. Set `AFK_HOME` for a separate profile. Back up with `afk backup`. Loading an older save makes a versioned backup first.

No distribution license has been selected.
