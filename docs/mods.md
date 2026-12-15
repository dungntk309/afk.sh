# Local data packs

Run the example from a source checkout.

```sh
AFK_MOD="$PWD/docs/example.json" ./afk
```

The default mod save directory is a separate subdirectory keyed by the pack contents. An explicit AFK_HOME takes precedence. Use a fresh directory for each mod. Only use trusted JSON files. No Python loading hooks are used for mods.

See [example.json](example.json). Integer references are zero based. A new hero inherits one of the eight combat kits (0–7), can supply a name, base attack and HP, three item names and a four-row sprite. Place new unlock milestones after the base heroes, in ascending order up to stage 100. Each monster override can change the zone enemy name, sprite or boss HP and damage multiplier (0.25–5). Skill overrides rename a kit's base cast and can change its damage multiplier. Item overrides set weapon, armor and ring names for a hero. New behavior beyond these hooks requires Python changes.

The packaged defaults live under afk_sh/data. Keep hero IDs stable in future updates. Existing saves check the ordered hero names.
