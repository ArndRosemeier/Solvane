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
  alpha), its class kit (`Inventory::starting`), standing with every faction.

## Looks: how a made character reaches the world

Actors bakes one base per people and body (20: `PrivateAssets/metahuman/solvane/peoples/<people>-<f|m>/`
with `character.glb`, `look.json`, hair and beard glbs). The game mixes the rest live:
face sliders are morph targets `face:<slider>` (`world.set_morph_weight`), height is a uniform
scale on the entity, hair and beard are attached meshes, colours are vertex tints
(`game/src/character.rs`: `Base`, `dress`, `face_weights`). Until a people's base exists the
Actors stand-in (`actors-player.glb`) is used, scaled to the chosen height. Hair and skin colours come from the base's `palettes` (each colour with the tint that
turns the texture into it); the figure on the dais wears the base outfit (`items.json` `base_outfit`).

## Save files (`rules/src/save.rs`)

- Folder: `SOLVANE_SAVES`, else `%APPDATA%\Solvane` (Windows) or `$XDG_DATA_HOME/solvane`.
  `characters/<name>.json` (one per character) and `worlds/<world>.json`.
- `CharacterSave`: name, people, class, deity, level, xp (into the level), debt (Ashen XP debt) and discovered (places that paid discovery XP; both default when missing), look, inventory, standing, where it stands
  (world, map, feet, yaw), bind point, time played. `WorldSave`: world clock, dead mobs (camp, slot,
  respawn timer), bosses killed. Both carry `format` (now 1) and the game version.
- Old formats are migrated forward on load; a newer format is refused with both versions named.
- Writes go to a temp file and are renamed; the last 3 versions are kept as `.json.1` to `.json.3`.
  Deleting a character renames it to `.json.deleted`.

## In the world (`game/src/main.rs`, `game/src/host_save.rs`)

- `Host::join_saved` puts the character in with its things; `restore_world` lays the dead mobs down
  again. `character_save` / `world_save` write them back.
- Escape (with nothing targeted) opens the game menu: Resume, Save, Save and quit to menu, Save and
  quit game. A solo game pauses under it (`session.json`); saving waits until no one is fighting.
- Autosave every `session.json` `save.autosave_seconds` (120 s) when calm, and on quitting.
- Save and quit to menu starts the game again on its list (Engine has no world reset yet).
- Co-op (M6): the host owns the world file, each guest its own character file.

## Checks

- `cargo test -p solvane_rules --test save` (format, migration, refusals, backups, fixtures in
  `rules/tests/fixtures/`), host tests in `game/src/host_save.rs`.
- `SOLVANE_DEMO=front` verify run (slow, by hand): makes an orc shaman in the front end, enters the
  world, saves after 8 s and loads it back. Checks "the made character saves and loads back the
  same", "is an orc shaman", "the saved place is where the character stands". About 15 minutes on
  the cloud's software GPU for 760 frames:
  `SOLVANE_SAVES=<tmp> SOLVANE_DEMO=front python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 760`
- `SOLVANE_PLAY=<name>` skips the front end and enters with that saved character.
