# Characters and saves (alpha M5)

What the game does when a player makes a character, enters the world, saves and comes back. The
rules for saving (when, who owns what, backups) are in `data/session.json` and
[`WORLD.md`](WORLD.md); this file says where they live in code.

## The front end (`game/src/front.rs`)

- The game opens on the **character list** (cards: crest, name, "People Class, level N"; Enter
  world, New character, Delete with a confirm, Quit). With no characters it opens on **creation**.
- **Creation**: the ten peoples as a ring of crests (left), Woman or Man, the calling (14 sigils,
  only those the people may take are lit, `Rules::classes_of`), the deity (`Rules::deities_of`),
  then appearance on the right (height within the people's range, up to seven face sliders with a
  value word, skin tone, hair and beard, hair colour), Random face, Surprise me, the people's lore,
  and the name with Begin at the bottom. Names: 3 to 16 letters, capital first, at most one ' or -
  (`check_name`), unique per save folder.
- The figure stands on a bronze dais in a misty night showroom and turns when dragged. Layout and
  look from `calibration/front_end/` (concept views, paint-over and its work list).
- `Rules::new_character` makes the character: level `character.json` `start.level` (10 in the
  alpha), a plain weapon of its class and nothing else (`Inventory::new_character`, Arnd 2026-12-12: armour comes from hunting), standing with every faction.

## Looks: how a made character reaches the world

Actors bakes one base per people and body (20: `assets/metahuman/peoples/<people>-<f|m>/`, see `systems/ASSETS.md`
with `character.glb`, `look.json`, hair and beard glbs). The game mixes the rest live:
face sliders are morph targets `face:<slider>` (`world.set_morph_weight`), height is a uniform
scale on the entity, hair and beard are attached meshes, colours are vertex tints
(`game/src/character.rs`: `Base`, `dress`, `face_weights`). There is no stand-in: the game does
not start while a base, hair piece or garment is missing. Hair and skin colours come from the base's `palettes` (each colour with the tint that
turns the texture into it); the figure on the dais wears the base outfit (`items.json` `base_outfit`).

## Save files (`rules/src/save.rs`)

- Folder: `SOLVANE_SAVES`, else `%APPDATA%\Solvane` (Windows) or `$XDG_DATA_HOME/solvane`.
  `characters/<name>.json` (one per character) and `worlds/<world>.json`.
- `CharacterSave`: name, people, class, deity, level, xp (into the level), debt (Ashen XP debt) and discovered (places that paid discovery XP; both default when missing), look, inventory, standing, where it stands
  (world, map, feet, yaw), bind point, time played. `WorldSave`: world clock, dead mobs (camp, slot,
  respawn timer), bosses killed. Both carry `format` (now 3) and the game version.
- Format 3 stores the living summon kind on its owner. Format 2 characters start without one.
  The host checks the learned spells and rebuilds the summon at full health beside its owner.
  The world file shares the format number and has no separate pet data.
- Each character keeps its own `boss_rewards` across worlds, including when playing as a guest.
  Format 1 had no personal history, so it migrates with no rewards claimed. A full bag or a
  reward left behind does not consume the guarantee. Only taking the seeded item does.
- Old formats are migrated forward on load; a newer format is refused with both versions named.
- Writes go to a temp file and are renamed; the last 3 versions are kept as `.json.1` to `.json.3`.
  Deleting a character renames it to `.json.deleted`.

## In the world (`game/src/main.rs`, `game/src/host_save.rs`)

- `Host::join_saved` puts the character in with its things; `restore_world` lays the dead mobs down
  again. `character_save` / `world_save` write them back.
- Escape (with nothing targeted) opens the game menu (`game/src/game_menu.rs`): Resume, Save, Stuck (put down in the
  market of Cinderwick, `host_stuck.rs`), Save and quit to menu, Save and quit game. A solo game pauses under it. The standalone Save button requires calm.
- Checkpoint every `session.json` `save.autosave_seconds` of play, even during combat.
  Closing the window during play invokes Save and Quit, including for a paused game.
  A write failure cancels the exit. A forced process kill cannot request a final save.
- Save and quit to menu starts the game again on its list (Engine has no world reset yet).
- Co-op (M6): the host owns the world file, each guest its own character file.
- **New characters arrive and bind at Cinderwick market** in solo play and on dedicated
  servers. Hosted guests join near their host. `data/world/veridia/starts.json` selects
  the shared spot and `Land::start` resolves it. Saved characters keep their position and
  bind. Old positions or binds over a new opening move onto safe ground. Saved climbers
  stay on the ladder. Development runs can override the start with `SOLVANE_START` or
  `SOLVANE_WILD`. Runs without a character use the Suncoast patch’s start.
- **The GM switch** (the cheat menu, Ctrl+Shift+F12: "GM powers on the bar", or `SOLVANE_GM=1`;
  saved with the character as `gm`): the game master's powers of `data/gm.json` come onto the bar
  after the class's own, at any level. **Gate** (also the G key) lists the places of
  `destinations.json` that are ready to test and opens the real see-through doorway to the one
  picked (the `portal` effect on the `destinations` network, so every use tests the portals);
  **Windstride** triples the run speed. The destinations are worked out on a background thread once
  a game master is in the world (a town's spots need its plan), a few seconds for all of them. A new
  GM power is an entry in `gm.json` (id `gm_...`, no cost) with an icon at
  `game/ui/icons/abilities/gm/<id>.webp`. Switches that are not abilities (Aggro Off, god mode,
  level set and the rest) are in the cheat menu: [CHEATS.md](CHEATS.md).

## Checks

- `cargo test -p solvane_rules --test save` (format, migration, refusals, backups, fixtures in
  `rules/tests/fixtures/`), host tests in `game/src/host_save.rs`.
- `SOLVANE_DEMO=gate` verify run (slow, by hand): a game master opens the Gate to a destination
  (`SOLVANE_GATE_TO=<destination id>`, else Oakhaven's market), the far town is drawn during the
  cast, and the player walks through. Checks the portal demo's four ("a portal doorway opened",
  "walked through", "came out at the Gate's destination", "solid ground at the far end") and "the
  Gate is on the game master's bar", "every destination of the Gate was worked out" and "is ready".
  The list is on screen from second 1 to 3 (`--shots 150`).
- `SOLVANE_DEMO=front` verify run (slow, by hand): makes an orc shaman in the front end, enters the
  world, saves after 8 s and loads it back. Checks "the made character saves and loads back the
  same", "is an orc shaman", "the saved place is where the character stands". About 15 minutes on
  the cloud's software GPU for 760 frames:
  `SOLVANE_SAVES=<tmp> SOLVANE_DEMO=front python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 760`
- `SOLVANE_PLAY=<name>` skips the front end and enters with that saved character.
