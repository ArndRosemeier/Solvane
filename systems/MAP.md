# The world map and the minimap

The map starts as what every citizen of Veridia knows, drawn in ink on vellum, and is painted
in colour wherever the player has walked. Press **M** for the world map; the minimap sits in
the top right corner while playing (click it to open the map, + and − zoom it).

On the world map, **Near me** centres a town-sized view on your character (32×).
Roll the wheel over a street to separate nearby pins, up to 512×. Drag to pan.
**World** returns to the whole continent. At 32× and closer, region names and
the symbols of visited settlements give way to the streets and their pins.

## Peril

The atlas starts with a faint wash that compares outdoor threats to the viewing hero's
level. It covers unvisited ground. Hover over the land for a qualitative reading. The
line under the outdoor minimap plaque uses the same scale. The legend switch controls
both and is remembered in the profile. Peril never changes a chart or reveals a pin.

During world preparation, `world_map::Peril` samples the population level field and the
planned outdoor encounters. Tough camps and patrols raise the estimate over a broad
area. Temporary kills, rare substitutes, a start town's part-time roaming boss, town
guards and underground encounters do not drive it. The map worker colours one low-resolution sheet from the combat comparison
table when needed. Panning, zooming and new discoveries reuse it.

## Inside

The dial switches from the atlas to a local floor plan in carved dungeons and rooms with
prepared walking maps. Gold edges outline the walls, ochre marks open ground and blue marks
cave pools. Party members, enemies and quest givers are filtered by height. The underground
view leaves out surface destinations. Its 20, 32 and 48 metre radii are independent of outdoor
zoom. M still opens the world map. The map worker samples a single local window from the
carved air and the same walls and gate state that walking uses.

Each character maps dungeons by sight, including built underground rooms. Within ten metres
the map worker tests the line from the character through the carved air, walking map and
closed doors. It records visible half-metre cells by elevation in the character's chart.
Unseen space is masked before outlining walls or placing pins and goal arrows. Opening a
door refreshes the view even when standing still. A known passage stays mapped after it closes.
The map still records exploration while the HUD is hidden. Town plans keep their full layout.

The dungeon chart is personal, even in a party. Older saves start with blank dungeon plans
and keep all outdoor discoveries.

## What every citizen knows

`data/world/veridia/knowledge.json` lists it: the coast, every region's name, the big ridges,
rivers, lakes and forests, the main roads, and the places everyone has heard of (the cities and
towns, the Way-Spires, the lighthouse, the toll bridge...). Everything else on the map (small
places, dungeons, camps, the land itself in colour) shows only once the player has been near.

## The chart (fog of discovery)

- `rules/src/chart.rs`: `Chart`, a bit grid of 16 m cells over the map, kept in the character's
  save (`CharacterSave.chart`, run lengths) with the names of the places found.
- Charting (`game/src/world_map.rs` `Charting::update`) reveals `sight_m` (190 m) round every
  player each time one moves 8 m, and a place's whole footprint once the player comes within
  `place_m` of it; a toast says "<place> is added to your map."
- **Co-op:** every client charts round every player it sees, so a party walking together fills
  the same map; each player keeps it in their own save. (Default chosen 2026-12-08; one place to
  change it: `Charting::update` takes the list of players.)

## Pointers to things worth exploring

The minimap looks further than it draws: `game/src/attractions.rs` lists the dungeons one can
walk into (the carved ones by their map place, the starter hollows and delves by their own
id) and the discoverable pockets of `pockets.json`. Within `REACH_M` (1000 m) but beyond the
rim, the nearest `MAX_POINTERS` (4) get a brass pointer on the dial (Engine `MapPin::Pointer`)
with the place's symbol just inside; two in nearly the same direction show only the nearer.
Within the rim the symbol is drawn on the minimap itself. Undiscovered ones show too, named only
by kind and distance ("Unexplored dungeon · 420 m"); found ones give their name and are drawn a
little fainter. Map dungeons not built yet (no carved warren) and wonders (inside dungeons) are
not pointed at. The hollows are map places too (found by passing their entrance, drawn as
dungeons on the world map).

A world event under way (`systems/EVENTS.md`) shows as one spot with its name, on the map and the
minimap, from the moment it arrives until nothing is left to find there. It is not kept on the chart.

## What one can use in a town

The minimap shows each town's inn, smithy, bakery, temple, town hall, market, stable and the
workshops one can walk into as small engraved tokens (at its widest zoom only inn, temple, market,
smithy and hall). Gold pins mark offers, current contacts and hand-ins. Hover to read a name. The world map shows the same when
zoomed in (zoom 3 and closer), where the player has been. `game/src/town_uses.rs` finds them in
the same town plans the game draws, on a thread of its own, nearest town first. Icons:
`game/ui/img/map/use/` (README there).

The active quest list and the journal share a tracking choice. In automatic mode the badge
quest comes first, then the first active journal entry. Folding the list leaves tracking on.
`QuestBook::current_contact` selects the next speaker or the person waiting for a hand-in.
For a nearby contact on the current floor the maps draw that destination last, above other
posts. The dial names the person, gives a distance and compass direction, and adds a pointer
past the rim. It uses live posts, so it only reaches nearby people. For objectives without a
speaker the list still shows the journal directions.

### Quest signs

Both maps and the overhead signs use `QuestBook::quest_mark` for the local character.
A gold question mark means a reward is ready. It takes precedence over a blue question
mark for a conversation, including a class-specific way of completing a step. Both
take precedence over an exclamation mark for new work. Its colour is that of a creature's name
(`Con`), by the open quest nearest to the character's own level: grey is far below, white is the
same level, yellow to red is above. A grey one keeps still and unlit, lies under the others on the
maps, and there a shop shows its own pin instead. The maps' tooltip names that quest's level, and
the giver's list has the nearest work first, its levels in the same colours. With **Show locked quests**
enabled, an exclamation mark of dark iron means the list has only locked offers (a level or a standing is missing; follow-ups
whose earlier quest is not done count for nothing). Service pins
still win over iron on the maps. **Overhead quest signs** switches off just the 3D signs.
The tracked contact keeps its priority on the dial regardless of these settings.

## GM layers

With the GM switch on (cheat menu, Ctrl+Shift+F12) the map screen gets a **GM layers** panel left
of the page and reads the land itself rather than the baked atlas (Arnd,
2026-12-18: "everything that helps to understand the areas").

- **Land** (one wash at a time): relief (height tint and hillshade, roads, water), slope (15°,
  30°, 45°), regions, landforms (cliff, talus, flat top; rock overhead; natural ways and made
  tunnels), fields and homes (`field_at`, `home_share`), woods (`land::tree_cover`), mob levels
  (the level field), reach on foot (level ground one cannot walk to from a road or a place in
  view; only at 6 m samples or finer).
- **Overlays** (any): contours, coordinate grid, region borders with level ranges, camps and
  patrols (colour by level, size by rank, gold ring a rare, hollow underground; hover for the
  camp), live mobs, tunnels and ways up with the districts' boxes, and *reveal everything*
  (the land painted and every place shown as if charted; the save keeps its own chart).
- Under the pointer the panel reads x, z, height, slope, region, mob level, landform, field,
  homes and wood. **Ctrl+click** the map to go there (the cheat menu's teleport).
- Code: `game/src/world_map/gm.rs` (`GmSource` gathered in play preparation, the `Surveyor`
  thread sampling the window in view, a coarse pass then a fine one of at most 160,000 samples,
  all washes coloured there) and `gm_ui.rs` (`GmMap`: the panel, the marks, the reading). The
  main thread only uploads the shown wash and reads the finished grid. A new kind of land
  feature gets a flag on `gm::Sample` and a colour in `landform`; a new wash a `Layer`.

## The art

- Two baked layers in 512 px JPEG tiles, `assets/map/veridia/{painted,ink}/z<level>_<c>_<r>.jpg`,
  two levels (2 and 4 m per pixel), and `atlas.json`. The baker is
  `cargo run --release -p solvane_game --example atlas` (about 25 s; `--preview` also writes
  whole-map JPEGs to `target/atlas/`). Colours are data: `data/looks/atlas.json`.
- A test (`the_map_art_is_baked_from_the_current_map`) fails when map.json, knowledge.json or
  atlas.json changed since the bake: rebake and commit the tiles.
- The game blends the two by the chart with a ragged, drying watercolour edge, on a background
  thread (`MapArt`), and uploads at most two textures a frame.
- Place symbols are engraved icons, `game/ui/img/map/*.webp` (made with the image model; prompt
  in the README there). Widgets (round window, brass dial, compass rose, pins, page edges) are
  Engine's UiSkin (`ui_skin/maps.rs`, Engine 0.214).
- Concept views and shots: `calibration/worldmap/`.

## Checking it

`SOLVANE_MAP=open` (or a zoom 1..512, e.g. `SOLVANE_MAP=32`) opens the map at once in a verify run;
the check "the world map shows its land" needs tiles drawn.
