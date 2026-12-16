# AFK.sh changes

## 1.6.0 · 2026-12-16

- Added a free practice room, elemental combo playback and a report on return from AFK. Preview skill branches and their price before committing.
- Added appearance overrides, two coordinated colour sets, animated costume and evolution previews, companion reactions, and reward cards. An evolved companion heals one surviving ally at or below half health for 5% of maximum HP once per battle.
- Added three effects levels, regional backdrops, telegraphed boss attacks and phase changes, skill captions and super rare costume effects. Large encounters now show companions and fit eight enemies in two rows.
- Fixed mouse selection across skill headings, unintended point refunds and pet purchases, shortcuts past activity unlocks, misleading level hints and cut-off prices. Existing version 8 saves remain readable.

## 1.3.2 · 2026-12-16

- Removed Giả kim (chest fusion) to keep the menu short. Chests are opened as they are.

## 1.3.1 · 2026-12-16

- Activities now open over about five days: stage 5 (Tháp, Boss ngày, Tăng sao), 10 (Thú, Vòng quay, Cửa hàng xu), 20 (Hầm ngục, Rune, Viễn chinh, Săn kho báu), 30 (Sổ quái, Thành tựu, Danh hiệu, Thống kê), 45 (Di tích cổ, Boss tuần) and 60 (Boss Rush, Đấu gương, Chiến thuật, Đội hình lưu).

## 1.3.0 · 2026-12-16

- A seven-step tutorial for new saves runs along the bottom of every screen: each step names the key, says what it does and waits until the player has done it.
- Activities open with stage records (5, 10, 20, 30, 45, 60, about five days of light play) instead of all at once. New ones carry a ✦ mark, a log line announces them, and opening one shows a short guide. The menu shows what opens next.
- The home journey lists the last half hour and the newest events with icons (bosses, chests, levels, keys, badges, unlocks); taller windows show more, and the hidden-battle home has a log section.
- Breakthrough materials are renamed: region seals are Huy hiệu, element seals Tinh chất, and the seal dungeon Đền Huy hiệu. The rune giant is Cự Nhân Rune.
- Gem sockets are gone; gems in old saves turn into ★3 runes of the same stat. Runes are the only thing that sockets into gear.
- Start over from M → Chơi lại từ đầu (Enter twice within 10 s) or `afk reset --yes`, which keeps a backup unless `--purge` is given.

## 1.2.2 · 2026-12-16

- Salvage now removes weaker gear even when its level is ahead of the hero; gear that will beat what a hero wears is still kept until it fits.
- The party-wide upgrades under **R** are called Phù văn, so they no longer share a name with the socketed runes.
- The key help (**?**) is rewritten around the current game: getting started, breakthroughs, runes, dungeons and the store.
- `afk ascend HERO` breaks through (or rebirths) from the shell. Forge messages name what happened (Cường hóa +3/30, Lên ★2, Khảm Ruby 2/3), and a weaker duplicate is now explained when star-up needs the stronger copy.

## 1.2.1 · 2026-12-16

- Fixed a crash on any mouse click (also when picking skill branches): a loop variable shadowed the click handler.
- The breakthrough page has two columns: heroes with progress bars on the left; requirements with what you have and where to farm, rewards, the unlocks of the next ten levels, held EXP and badge stock on the right.

## 1.2.0 · 2026-12-16

- Saves move from `~/.eclipse-idle` (the game's old name) to `~/.afk-sh`, automatically on first start.
- Item levels use fixed tiers 0, 10, 25, 50, 75, 100, 125 … that follow the breakthrough pace (Normal stage s gives the tier at or below Lv 2(s − 1)), so gear from bosses and deeper stages can wait for the next breakthrough; stats still follow the stage. Fusing reads the source stage. `afk gallery` plays every skill effect.
- Every active skill has its own battle effect in the large scene (meteors, chain lightning, ice prisons, vortexes, dragon breath, light pillars…), basic attacks look different per class, each monster family and named boss has its own attack, boss skills (quake, fire storm, night wave, rage) and element reactions are drawn, and critical hits flash. Weapons, rings and a few other items were renamed to match their heroes.
- Skins have new names (Kim Long Hoàng Đế, Hắc Long Đế Quân, Lục Dực Thiên Sứ…). Portraits take the colour of the worn weapon, armour, helmet and off-hand by rarity (Legendary and Mythic shimmer), heroes swing their weapon every few seconds, and heroes, monsters, bosses and pets are shaded with light from above, bright horns and glowing eyes. `afk gallery --html` writes an animated page.
- Named bosses with their own art: the daily boss changes by weekday (Viêm Ma Vương, Băng Hậu, Lôi Thần, Thiên Kỵ Sa Ngã; Fri–Sun follows the chosen element), the rune dungeon has Cự Nhân Rune and the badge dungeon Bát Kỳ Xà Vương. Replays use the large battle scene on tall terminals. `afk gallery` prints every boss, skin and pet in colour.
- Runes socket into gear (0–4 holes by rarity): one kind per stat, grades ★1–★6 with random main and sub values, +10 enhancement for gold and dust, four-of-a-kind sets, and the rare Ngộ Đạo rune that lifts an active skill past its cap. Socket at **U**; **M → Rune** auto-sockets, enhances and salvages.
- **M → Hầm ngục**: a rune dungeon and a badge dungeon, ten floors each, ten shared tickets a day, sweep once cleared.
- Combat rebalance: bosses resist chain crowd control, enemies scale with a stage-based toughness (rising to ×32 by stage 25, easing towards stage 100), and chests drop about a seventh as often, so bosses are walls again.
- Tall terminals (≥ 100 × 32) show a large battle scene: heroes as their wardrobe portraits, ten large animated monsters, bosses with crowns and phase effects. Reborn heroes wear a star halo. Tower seasons last 14 days.
- Campaign gold grows 4.5% per stage instead of 8.5% (stage 100: about 300 per wave instead of 22,500), so breakthroughs cost hours of farming instead of seconds.
- Heroes stop at every tenth level until the player breaks through (**H → P** or **M → Đột phá**). Breakthroughs need the matching campaign stage, gold and region badges (Đồng, Bạc, Vàng, Bạch kim, starred by difficulty); Lv50/100/150 also need element essences and shards. EXP earned at a gate is held (up to ten levels) and released on the breakthrough; the rest becomes shared EXP. Each breakthrough gives +5% ATK/HP and a skill point (+10% and 3 points at big milestones).
- Lv200 caps Normal. Rebirth (once per difficulty, four in all) keeps the level, raises the cap by 100, adds 20% base stats, five skill levels, the Awakening branch and souls for the soul tree. Soul gems come from the new daily **Boss ải 100** and the weekly boss. The account-wide reset (Chuyển sinh) is gone; old saves keep levels, with past milestones and rebirths granted.
- Skills unlock at breakthrough milestones (actives Lv20/50/100/150, passives Lv20/40/70/120/180), skill level is capped at hero level ÷ 5, and actives get a fourth branch at Lv20. The skill page draws the selected skill as a branch tree beside the list on terminals of 90×22 or more, with a next-level preview.
- Element badges from the daily boss by weekday (Mon fire, Tue ice, Wed lightning, Thu holy, Fri–Sun player's pick) and from every tower floor. Universal shards from the daily boss, tower, milestone bosses, the weekly boss and a dust trade (5 a day); expeditions give the sent hero its own shards.
- Tower floor N now fights like stage N × 1.2, floors under 70% of the campaign record can be swept for their rewards, and every fifth floor pays an element essence, with universal shards and region badges at 10 and 25.
- Gold and EXP go straight to the wallet as they are earned; **C** now claims chests and coins only. Pending gold and EXP in older saves move to the wallet on load. The offline summary lists gold and EXP gained, the home screen and tmux bar show the wallet, and a failed level-up names the missing amount.
- The home screen shows gold, EXP and chests on hand next to pending income, so claiming with **C** is visible. Removed the dust smithing page; Album and signature-gear sources point to the Kho. **G** opens the Kho, which lists gear and opens the comparison on Enter. **A** in the Kho sets automatic salvage (on by default for new saves; the setting left Rune and the menu). **S** on hero, wardrobe and worn-gear screens opens the single Tăng sao page.
- Legendary labels get a sweeping glint and Mythic labels a flowing rainbow in lists, slot boxes and battle weapons. Screens with moving parts redraw faster. Default hero looks gain capes, a quiver, a scarf, a halo, belts and coloured motes.
- Wardrobe and pet pages show a large animated portrait beside the list on terminals of at least 72×19: heroes blink, weapons bob and glint, Super rare skins have an orbiting aura, pets hop and wag or flap, and evolved pets wear a crown and aura.
- Added **M → Tăng sao** with ATK/HP previews and shard sources. Album and signature-gear pages state their current bonus and next milestone. The wheel is drawn as soon as its page opens, beside the per-spin odds. The home dashboard is split into team, AFK income, tips and controls sections.
- Removed the total lifesteal cap. Press **H → D → ?** for the stat sheet and limits. Improved combat spacing and small-screen wheel layouts.
- Reweighted the event wheel, removed dust including duplicate compensation, and kept the 60-spin hero guarantee. Results group identical prizes and log each roll.

- Daily bosses now have tier-specific HP and attack multipliers and enrage after 15 seconds. Each chest has two independent bonus rolls. The menu shows drop rates and the log records every prize.
- Rebalanced campaign difficulty, level growth, forging and percentage stats on both existing and new gear. Aligned manual and automatic EXP thresholds, corrected elite EXP reporting, smoothed difficulty rewards and removed direct Mythic drops from regular chests.

- Assign front and back rows, set skill priorities and conditions, combine elements and spend soul points across three permanent branches.
- Explore a six-stop expedition with persistent HP, themed tower floors, rotating weekly rules and three daily treasure rewards. Rebalanced both five-room ruins routes.
- Filter gear, browse the album grid, review notification history and compare per-hero combat statistics. Cache repeated gear and farming calculations for large inventories and long offline sessions.

- **J** toggles a menu dashboard with AFK income. `--hide-battle` starts a session with battle visuals hidden.
- Replay challenges with **R**, speed up with **F** or skip to the report. Tower stances, milestone attacks, practice fights, branching ruins and zone journals add tactical choices. Campaign time continues during playback.
- The collection tabs link to item and hero sources. Ascending gear now records its rarity. Daily boss selection respects locks and claimed rewards show their reset period.

- `afk bar` renders a two-line tmux status bar: a mini battle with hero and enemy health, the latest hit and skill, plus income, pending chests by tier (★ marks boss chests) and AFK time. It refreshes every second, adapts to the window width and never writes the save. See docs/tmux.conf.
- The bar warns in red when offline time nears the 12 h cap, forecasts the next boss fight from the simulation, shows gold and chests per hour, colours pending chests by tier and flashes boss wins, Gold+ chests and level-ups for a few seconds.

- Clearer interface. **C** collects at once and opens the chest store, which also shows waiting chests (**3** collects and opens them). The main header labels every number (Ải, Boss sau N đợt, Kỷ lục) and drops the duplicate party HP bar. The key bar adds **E** auto-equip and **B** boss, both usable from the main screen. Help is grouped by topic. Activities are grouped into four columns with ● on those that need attention. Bag and opened loot list upgrades first and not-yet-wearable items last, with a symbol legend. One-line mode reads `Ải 55 · LC 55.0k · +6.4kG · 2 rương`.

- Colour by default (`--theme color`; `--theme monochrome` or `NO_COLOR` turns it off): gold headings, cyan keys, a colour per hero, rarity colours, coloured health, damage and loot in the battle. Thiên chests are pastel white-blue. New hero sprites with distinct armour and weapons.
- Mouse and Tab: click any button (`[C] Nhận`, `D Chi tiết`, …), or move between buttons with Tab / Shift+Tab and press Enter. The wheel scrolls lists. Tab no longer cycles screens.

- Save version 6. New games start with Bram and Iris; quests unlock Sora, Elin, Kael, Nox, Runa and Mira in turn (version 5 saves are backed up and their other heroes are locked again, keeping levels and gear). An empty team slot is allowed.
- Xu Thiên drop at 0.01% per defeated enemy (seeded, so offline and the status bar agree). The event wheel (1 coin per spin) awards dust, Ancient/Celestial chests, skins, Thần khí relic weapons, rare titles and two wheel-only heroes, Lyra and Vex (0.5%, guaranteed by spin 60).
- Skins change a hero's sprite and add +3–10% to one stat; titles add a team-wide bonus. Hero card (H → D) shows stats, skin, title, worn gear and spare gear for the selected slot. New forge screen with a cost column. Monsters come in zone packs that vary by stage. Heroes are coloured on their weapon only. Every list accepts mouse clicks.

- Weekly event (3 featured skins, a weekly title, double coin chance on weekends), hero shards and stars (+5% ATK and HP per star, up to 5), a coin shop, and six achievements that award stat titles and name frames. The status bar shows how many bag items beat what the team wears. Hero card shows the three equipment slots as boxes with the selected one framed in gold; the bag comparison names the item's slot. Items for locked heroes sort last.

- Save version 7: ten equipment slots (main and off-hand weapon, helmet, armour, gloves, boots, necklace, charm, ring, earring). Each item rolls its main stat from a pool for its type and carries 2–7 affix lines by rarity; older items are topped up. The hero card shows a 2×5 paper-doll grid, a scrollable spare list with full item detail, and lets you equip any spare. Wheel-only pets: Rồng con, Phượng hoàng, Kỳ lân.

- Stage bosses need a key. Normal enemies on the boss stage drop it at 0.1% (seeded); without a key the team farms that stage, and each attempt uses one key. Kho (I) lists currencies, keys, chests and every unworn item, upgrades first, and Enter opens the item.

- Each boss stage has its own named boss and sprite (zone beast, stage title, crown, phase-2 rage) and its own key; any stage's normal enemies drop that stage's key, keys are spent only on a win, and old bosses can be replayed from the stage page with B. Stage select page. Pets count once collected (companion doubles and follows the team in battle); new gold, EXP and chest pets. Heroes show weapon and helmet rarity colours in battle. Kho shows a key table and why an item is locked. Hero card shows worn and selected items side by side with hero tabs. Wardrobe previews every skin. Fixed salvage keeping items of locked heroes.

- Boss traits in combat (thorns, fury, burn, leader, phantom, ancient, blood moon, frost, overlord), key fusion (3 old keys → next boss key), zone set bonuses (4/6/8 pieces), engraving in the forge, two-row pet sprites with Lv10 evolution, an animated wheel screen, and a clearer salvage message that keeps you on the current screen.

- Save version 8. Each hero has its own skill set: six actives and eight passives, freely mixed in limited slots, with upgrade choices at active levels 5, 10 and 15. Skill points come from levels, breakthroughs and the daily boss chest; actives also need skill books. The talent tree, the attack/defence branches and specialisations are gone, and their points are refunded.
- Harder late game: enemy HP grows faster from stage 60, elite waves with affixes, boss element resistance and a third boss phase. Keys need more kills between drops at higher stages. A defeat report explains each lost boss fight. A summary of offline gains shows at start.
- Upgrade stones drop by stage: reroll, lock (engrave), ascend (rarity up with pity on failure) and refine. Mythic items come only from ascending or fusing.
- The daily boss has three tiers, each opening an animated chest. Legendary item lines change how a hero fights. Team bonds by element and role. Saved builds keep skills and worn items. A "next step" hint line on the main screen.
- Also five new stats (pierce, block, regen, resist, elemental damage) with hero elements, weapon mastery, collection albums and three-item fusion. Fixed a crash when a version 7 save had six pets, and Bram's counter-attack only working against burning bosses.

## 1.1.0 · Local build

- Campaign victories award individual XP immediately. The active party earns 100%, unlocked reserves earn 30%. Shared XP remains available.
- Specializations unlock at hero levels 3, 6 and 9. Old specializations and worn gear remain usable.
- Chest gear rolls within three levels of its source. Boss loot can roll five levels higher. Auto-equip and salvage respect equip requirements.
- Revised gear comparison, party, chests, forge and activities. Save version 5.

## 1.0.0 · Local build

- Added status effects, elemental combinations, specializations, presets and faster visual effects.
- Added forge upgrades, stars, gems, sets, protected items and configurable salvage.
- Added alternate difficulties, timed challenges, a room-based dungeon, bestiary, titles and a separate hardcore profile.
- Added rolling battle reports, CLI, tmux output, offline backups, optional themes and JSON overrides.
- Migrates save versions 1–3 to 4. Existing gear and currency are retained. A partially completed encounter may restart.

## 0.3

Added party power, eight heroes, expeditions, pets, crafting, collection and rebirth.

## 0.2

Added individual combat timelines, enemy packs and item affixes.

## 0.1

Initial idle campaign and offline progression.
