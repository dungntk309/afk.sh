---
permalink: /playing.html
---

# Playing AFK.sh

The three heroes share a formation. HP, mana, cooldowns, attacks and status effects are separate. Bram draws attacks and Iris specializes in bosses. Sora hits packs. Elin heals. Start with Bram and Iris. Claim quest rewards to unlock Sora, Elin, Kael, Nox, Runa and Mira. Lyra and Vex come from the wheel. Character changes take effect on the next fight. An automatic challenge follows five clears until the party loses. It then farms a stage selected by the objective in F.

| Input | Action |
| --- | --- |
| C | Collect pending chests and coins. Gold and XP enter the wallet automatically. |
| Y | Switch battle effects between low, normal and ultra |
| K, P / T | Preview the selected skill / try a practice party |
| K, 1–4 | Inspect a branch, choose with arrows, Enter to commit or Esc to cancel |
| M, Tủ đồ | P preview, X appearance only, T team outfits, Enter appearance and stats |
| M, Thú đồng hành | P compare evolution, Enter perform the priced action |
| I, 1 / 2 / 3 | Open one, ten or all chests |
| G, arrows | Compare gear, team power and simulated boss DPS |
| E / S in inventory | Equip upgrades / permanently salvage eligible items |
| U on an item | Lock, enhance, merge, socket or reroll |
| H | Choose hero, Enter to level, X for max, 1–3 to swap |
| H, D | Inspect worn items, then U for upgrades |
| K / R | Hero skills / Phù văn (permanent upgrades shared by the whole party) |
| M | Activities, skills, presets, collections and challenges |
| A / B / F | Auto challenge / fight now / farming objective |
| J | Toggle battle visuals while keeping menus and income visible. Start with `afk --hide-battle` for one session. |
| V / Q | Compact view / save and exit |

Offline income uses the same event simulation, capped at 12–24 hours per absence. One item set improves attack, another maximum health and another speed. The first two matching pieces grant 10% and three grant 22%. The auto-equip score estimates effective health and damage. It does not search every set combination. The comparison against the current boss uses a fresh simulation with the manually selected party.

## Commands

Put global flags before the command. Without a command the interactive game starts. Choose any of monochrome, dracula, tokyo-night, catppuccin, nord, gruvbox, game-boy. Speed affects visual travel and hit effects only.

```sh
afk --compact
afk --minimal
afk --ascii --no-animation
afk --theme tokyo-night --speed 4
afk --json status
afk inventory
afk stats
afk expedition
afk expedition 30
afk expedition claim
afk collect
afk open 10
afk equip --best
afk upgrade iris --max
afk boss
afk backup
afk restore /path/to/backup.json --yes
afk --hardcore
```

A boss command starts a fight. Wait for the displayed duration before checking status. Expeditions last 5, 30 or 120 minutes and use the first available reserve. Hardcore stops after a campaign defeat. Only use backups you trust, with the same mod and profile. To display a snapshot in tmux, or the realtime two-line `afk bar` with a mini battle, see [tmux.conf](tmux.conf). No shell or tmux settings are changed by installation.
