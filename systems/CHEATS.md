# The cheat menu (testing)

Arnd (2026-12-11): "Lets have the GM functionality out of the esc menu. Please make a cheat menu,
available with ctrl shift F12 that has all the GM functions + Level set. Make aggro off a toggle
there and take it away from being a power. Have that UI be able to show logs as well".

**Ctrl+Shift+F12** opens and shuts it (a fixed key, like Escape and Ctrl+Enter); Escape shuts it.
It does not pause. Code: `game/src/cheat_ui.rs` (the window, on the moon-glass skin), the host's
side `game/src/host_cheat.rs`, wiring in `main.rs` (search "cheat menu"). Everything that changes
the rules goes to the host as `Intent::Cheat(Cheat::...)`, so a co-op guest's cheats work too and
the replay log shows them; each one answers with `Event::Cheated` (a "Cheat: ..." line in the log).

## Player

- **Aggro off** (switch, was the GM power Aggro Off): mobs and wild animals do not notice the
  player, nobody already after it keeps on, and a mob it attacks takes the blows without fighting
  back (rules `Fight::set_aggro_off`; `Fight::unnoticed` also still honours a status tagged
  `unnoticed`).
- **God mode** (switch): the player takes no damage (`Fight::set_unhurt`; blows land for 0).
- **GM powers on the bar** (the GM switch, saved with the character): Gate and Windstride from
  `data/gm.json` on the bar.
- **Gate to a test place**: the Gate's list (switches the GM powers on first). Named places to
  test are lines of `destinations.json` (gm-gate notes in `SAVES.md`): towns and their gates,
  open houses, the Iron Tusk caravan and the Hanging-Tree watch-camp, the dungeons (Gnollcrag,
  Duskhollow Keep with its yard and Ossuary, Saint Veyn from Blight Road to the nave, Thornwall
  Estate from its gate to the orangery), camps, herds, spires and circles. The land adds the
  rest itself (`gate.rs` `with_found`), so whatever is built is on the list the day it is built:
  under **Dungeons** every built dungeon's ways in (its `entrances`: the Hollow Sun's two gates,
  the Frost-Thane, Sky-Roost, Pale Conclave and Ziggurat) and the room of every boss of its
  camps ("Hollow Sun: Solenne", 6 m inside, beside the dungeon's other lines); **Hollows and
  delves** (every hollow and delve, at its mouth); **Pockets and landmarks** (every pocket of
  `pockets.json`, outside its rim on dry land); and every place of `map.json` no line names yet
  (settlements under Towns, spires and circles under theirs, the rest under Land and landmarks).
- **Windstride**: run speed x3 for an hour (switches the GM powers on first).
- **Health and power full**, **Kill the target** (it dies at once; no XP, nobody killed it), **Die** (the player falls: the release panel, the gravestone and the echo penalty, `death.json`).
- **Set level** 1..`level_cap`: the sheet is rebuilt as at a level-up (abilities of the levels
  gained come on the bar), XP into the level and Ashen debt go to 0, health and pools are refilled.
  Down works too.
- **Spawn a mob** 6 m ahead: a bestiary id (e.g. `redjaw_scout`) and a level. A one-off mob of no
  camp; an unknown id says why.
- **A rune of every augment of your class** (into the bags, one each, Uncommon, of the
  rune level that foes of your level leave).
- **Give a named item**: a `loot.json` seeded item by id or by name (the Library's Items, e.g.
  `rook_briar_sabre` or "Rook's Briar-Hilt Sabre"), rolled as it drops, into the bags.
- **Respawn every slain mob now**: every dead camp mob fades and comes back at home on the next
  tick (wild animals excepted: the game deals new herds), to walk a cleared dungeon again.

## World

- **Time of day** (slider and Set; "One hour on" = F8): the world clock. In co-op only the host's
  clock counts (a guest's buttons are greyed).
- **World events**: brings one now instead of on its day (`data/events.json`, `systems/EVENTS.md`).
  The host's world only. While another is under way it waits for that one to end.
- **Weather**: the regions' own, or forced clear, overcast, rain, squall or star-ash (the same
  override as `SOLVANE_WEATHER`).
- **Teleport** to map x, z: put down on the land there. The body waits out of the physics until
  the ground there and the land in view are built (up to `VIEW_WAIT_S`, 20 s, for the view), then
  stands on top of the rock should the feet be in it (`arrival.rs`, `Arrival::put`). Off the map
  is refused. Anywhere, a player falling in the rock of the land (through the floor) is put
  0.5 m above the ground over it (`Arrival::rescue`, reported as "taken out of the rock").
- **Teleport into a dungeon** closes the menu and puts you at the selected line of the Gate's
  **Dungeons** heading: every dungeon's ways in and its boss rooms (Back and More page through
  them). It works without the GM powers, without discovering the gates first, and before the
  Gate has planned the far towns (no line there needs a town).
- **Reveal the whole map**: every cell charted, every place found (kept in the character's save).
- **Stats overlay**: the frame and memory numbers on the right edge, twice a second (hidden while the menu is open).

## Library

Arnd (2026-12-11): "a library tab ... with sub tabs. Items: listing all non procedural named items
with stats. Mobs: List all mobs. Abilities: List all abilities and spells with their stat row ...
The library tab needs to be automatically up to date."

`game/src/library.rs` builds three tables from the rules the game loaded (`data/*.json`) when it
starts, so they are always what the game plays with; nothing is written by hand.

- **Items**: the named (seeded) items of `loot.json` `seeded_items`, made by the same roll as a
  drop: slot, rarity, item level, required level, weapon numbers, armour, the fixed stats, how many
  random affixes it adds, material, signature, the boss or quest it comes from.
- **Mobs**: every bestiary creature and boss: id, family, rank, levels, health and weapon dps
  (Standard difficulty, at the lowest and highest level), faction, where.
- **Abilities**: every class ability, the GM's, the mob families', the bosses' and the pets', one
  stat row each: level, spell or skill, cast, cooldown, cost, range, target, area, a line of
  effects, id.

A search field filters rows (any cell). The wheel scrolls rows; Shift+wheel and Left/Right scroll
columns (the abilities row is wider than the window). Test
`library::tests::the_library_lists_every_named_item_mob_and_ability`.

## Logs

- **Game log**: the game's own console lines (`glog!`, `game/src/game_log.rs`; the last 2000).
  Write `solvane_game::glog!` / `crate::glog!` instead of `eprintln!` in the game so a line shows
  here too. Engine's own console lines are not in it.
- **Messages**: the HUD's message feed.
- **hitch.log**: this session's slow frames (read on a background thread when shown; "Read again").
- **Frame and memory**: fps, frame time, what the world holds, video memory (Engine's resource
  census).

Pictures: `SOLVANE_CHEAT_SHOT=player|world|items|mobs|abilities|logs` opens the menu on that page (and the overlay) in
any run, e.g. `SOLVANE_DEMO=hud SOLVANE_CHEAT_SHOT=world python <Engine>/tools/verify.py
solvane_game --manifest-path Cargo.toml --frames 150 --shots 120`.

## Ideas not built yet

Toggle far bodies / wildlife / townsfolk / grass, free-flying camera, freeze
the clock, a slow-motion and fast-forward switch, reset a dungeon's levers, doors and caches
(today a fresh save does it), a co-op guest list with "bring to me", a click-to-teleport on the world map.
