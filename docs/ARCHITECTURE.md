# Solvane gameplay paths

See [Building beyond Veridia](EXPANSION.md) for map data, public gates and proposed first hours.

Which function to use for which task, and what guards it, is in the canonical spine table of
[AGENTS.md](../AGENTS.md#canonical-spine). This page describes how the larger parts work.

## Generated terrain at several levels

The [Suncoast chalk window](../calibration/chalk_window/README.md)
exercises the same rock across near voxels and distant tiles. An optional
placement supplies a bound and a signed density contribution. The exposed
material uses bedded limestone from the palette with the local cliff layer
as a fallback. A seeded triangular lattice keeps each fracture planar until
it meets a joint. Tree and shrub roots use `TerrainColumn` to check the
upper surface and its neighbours before placing any model on a worker.
Calibration opts in explicitly.

## Regional scenery

`areas/src/continent/country.rs` surveys every biome that has a recipe. It
runs once during the continent bake, after the fault blocks have claimed
their ground and before the miniature mesas and watercourses. The result
lives in the existing base heights. Movement, slopes, surface materials,
scatter and distant terrain all use that ground.

- Reserve routes, rivers, lake shores, settlements, authored sites, district
  walls and passages first. The temporary mask feathers into free ground.
- Survey two sizes of feature, with the largest taking priority. Decide all
  sites and bearings before changing a height. The long direction follows
  the fall of the ground or faces the sea. Nearby groups influence the
  choice of profile to break up repeated silhouettes.
- Add a landform in `country/profile.rs` by defining a cross section in
  downhill and transverse coordinates and adding it to the relevant
  habitats. Use rock, exposure, woodland, dryness and altitude. Leave the
  scale, spacing, variation and protection of other features to the
  shared bake. Avoid region IDs, fixed coordinates and per-frame work.
- Set `SOLVANE_LAND_SURVEY=1` on a game or calibration run for the generated
  centres, bearings, radii and nominal relief in metres. A centre describes
  a group. Its highest point may lie well off centre. The ignored test
  `country_is_varied_across_landmasses_and_preserves_routes` isolates the
  sampler on several seeds. Use the continent and game tests for the final
  ground including competing landforms.

## Districts of fault blocks

A region's recipe can carry a `district` (`DistrictSpec`, see
`data/world/veridia/biomes/suncoast_downs.json`): one bedding and two joint
families for the whole country. `District::bake` lays slabs along the
joints, fuses them into unequal plateaus or splits them by clefts, lets rim
slabs fall, stand lower as benches or stand detached, and keeps roads,
places, placed things and the hand-built patch clear. It runs once on the
continent worker and stores rasters, so `Continent::shape` only looks up.

What comes of it, and who reads it:

- **Height and paint** (`DistrictSample`): scarps step down in hard and weak
  beds and run out in talus. Tops are open land. The lip and the foot of a
  wall are painted rock.
- **Rock in the air** (`Continent::rock_at`, `rock_peak`): hard beds jut over
  weak ones, a narrow cleft's lips may close into a roof, and passages run
  through blocks at the level of the land. `Land::density` adds it and
  `Land::solid_above` bounds it, so near voxels and far tiles agree. Its
  spans are measured from the ground itself: where a cliff's blocks stand
  out of the wall the Engine hands the voxels the face's height, and
  `Land::density_on_face` takes that for the land only (measured from the
  face, every bed climbed over its rim as teeth and slivers). A
  point's own rule knows nothing of its neighbours, so the beds that jut
  are laid once (`District::lay_juts`, on the continent's finished land) and
  only what is held stays. Held is judged on the far land's lattice: the
  world's 4 m points, where the Engine draws far rock and the outer voxels,
  joined along the lattice's edges. A bed held through anything thinner came
  out as flakes at the rim. The beds keep their own shape in 2 m cells
  between the points, get a root into the land that holds them, and lose
  what is still loose from close by (again and again, until the lattice
  finds every row it kept). Nothing floats, from far or near. A bed is held
  only at its own level, by a wall or by held rock of that level: the ground
  under it holds nothing. Where the land was cut away after the rule (a
  cleft's mouth, a way up), what was left stood on the ground as needles,
  posts with caps and bars over windows. A row one lattice point thin goes
  too. `RockPeaks` takes the beds cell by cell (a narrow one slips between
  samples, and was then cut off straight along a survey cell's edge).
- **No thin remnants** (`District::thin_cap`, `capped`): two cuts close
  together leave a blade of the block between them. The district's top as the
  sky sees it is opened on the 4 m lattice (less than three nodes across
  goes), and lone nodes and blades of three are taken down after that. The
  land (`sample`) and the passages' roofs take the same ceiling.
- **Ways through** (`district/passage.rs`, recipe `passages`, `passages_made`):
  rock type selects the available natural formations. Each changes the
  chamber, cross section and side passage. Blind branches use the same
  curved excavation sweep as dungeon galleries. The gullies must reach
  open ground. For built tunnels, `district/roads.rs` surveys spurs from
  existing roads to off-road destinations, rejecting shallow barriers,
  wet approaches and excessive grades. Both passage settings are ceilings.
  The selected routes supply the bore, worn ground paint, planting
  clearance and tile-built roadside stones. Keep them out of the modern
  road reservation or the blocks they cross will never form.
  `Continent::roof_top` tells `Land::land_top` where a roof shuts the sky
  out, so a tunnel is dark by day: from its mouth on, rising over the first
  24 m, so the day fades in the same from every camera. The belt lantern
  lights there (`lantern::under_a_roof`) and under any rock overhead
  (`Continent::rock_overhead`): rather once too often.
- **Ways out and up** (`district/cuts.rs`): the wall a cleft splits runs
  across the cleft's end, so each mouth is cut open to the land
  (`open_mouths`). The district is then walked on a grid from its border,
  and the tops no walker comes to get ravines that climb from a wall's foot
  (or from a bench) to the top at a horse's grade (`lay_ramps`, recipe
  `ways_up`), the largest top first. Small tops stay shut: stacks to climb.
- **Broken faces** (`game/src/land/scarps.rs`): courses of flat-faced blocks
  bedded into every sheer run, in the wall's own texture set, one solid mesh
  per tile. Rock is planes and edges, never moulded.
- **Light and shelter** (`shelter_at`, `gorge_shade`): a wall's lee grows
  stands of trees (`hanger_trees`), but a gorge much deeper than it is wide
  is too dark for them and grows ferns (`gorge_ferns`).
- **Fields** keep off cliffs, talus and raised blocks with the whole cell.

Tools without a GPU: `cargo run --release -p solvane_game --example land_grid
-- <cx> <cz> <size> <step> <out>`, then `python3 -B tools/land_view.py
map|eye|tour` for a shaded map with roads and places and eye-level
silhouettes. Cameras, concept views and the paint-over for the Suncoast are
in `calibration/suncoast_district/`.

`Land::height` gives the original ground. A generator can keep using this
for its broad shape. `Land::density` adds any rock and then carves air from the combined solid.
Use `height_with` for one generated surface, or `TerrainColumn` to reuse
the same base sample for a floor, ceiling and roof. Always bound the search.
Missing support stays absent. A crossing alone does not establish walkability.

`Warren::floor_below` serves a narrower purpose. It starts inside excavated
air and refines the cave floor, even when planning a warren before the
continent exists. The slow column test compares both answers under intact
roofs. Live collision also includes voxel edits, cliff detail and placed
objects, so keep contact queries on the live world.

```sh
cargo test --locked -p solvane_game --lib -- --ignored the_same_column_keeps_the_hollow
```

## Ability execution

An active ability is an `Ability` on a unit's sheet. The same contract applies
to a sword skill, a toggle, a song, a portal and a timed spell.

1. Send an intent. `Host::apply_intent` passes normal, portal and illusion
   inputs to `Host::use_player_ability` in `game/src/host_abilities.rs`.
   Extra choices belong in `Aim`. Validate world requirements before use
   and save choices only after acceptance, before draining events.
2. Players and AI meet in `Fight::use_ability`. Read the equipped record via
   `Unit::ability`. `can_use` checks readiness. Instant actions reach
   `finish` immediately. Timed actions reach it through `finish_cast`.
   This is where one use pays once and emits one `Used` event.
3. `land_part` applies the base and accepted augment records through the
   same `apply_effects` loop. A switch turning off skips extra records.
   Area actions split caster and target effects. Triggers, song pulses and
   passive status installation reuse the effect executor. Basic auto-attacks
   have a swing timer and reuse `hit`. Periodic health changes use the
   same damage and healing routines as direct effects.
4. World-only actions such as opening a doorway and raising a player
   consume the accepted ability's events on the host. A choice, a world
   interaction or a UI action must never start a second combat execution.
5. [Presentation](../game/assets/fx/README.md) consumes the staged results.
   A new combination of supported effects needs no ability-specific Rust
   code. For a new primitive, extend the typed rules and its reusable
   presentation, then test it in combination with an existing primitive.

The [source check](../tools/check_abilities.py) runs before fast tests. It checks
known call sites and common hard-coded ID branches. It cannot prove the behaviour
of arbitrary new code. Keep the executable tests for rejection, payment, timing,
recipients and expiry. A future editor must validate targets, augment eligibility
and required world choices before offering a combination.

## Party chat

The host owns the roster. A second seated character forms a party. Each guest
uses the same seat for movement, combat and conversation. The host resolves
the name and seat when it accepts a message. The wire intent contains only text.
The host emits one `Event::PartyChat` for the local HUD and the ordinary co-op
tick. Guests display the event when it arrives. Chat stays out of the replay log
and character saves.

`BotGuest` reads only its guest mirror. A request can change its travel preference.
It sends acknowledgements and steering through `GuestSide::act`. It can defend itself
while waiting. Local movement uses the game's collision and floor queries.
There is no route planner for buildings, cliffs or water. The in-memory relay
uses one guest mirror per companion without another renderer or server.

The loading worker reads `data/world/veridia/companions.json`. Each recruit
has an authored level and a mentor in their class hall. `Folk::posts` reserves
their place beside the mentor or at a separate outpost. A travelling or fallen
recruit keeps that spot vacant. `companions::Roster` checks the visible post,
floor, range, level, party limit and combat state at the time of recruitment.
The relay seats them at that post. Only the local host marks these seats as
companions. They share kill XP and learn new actions as they level.

Format 7 adds the host's difficulty and current local party to the hero save.
Recruits keep their own progress in `companions/<hero>/world`. Earlier menu
copies in `recruits` and `visitors` stay untouched. Leaving voluntarily retains
progress. After a death the host removes the seat before the normal player
release step. The roster saves the starting character and a return deadline
against the hero's active play time. Save errors cancel a requested exit.
See [the test guide](TESTING.md#party-chat-and-bram).

### Party voice

What a player says never touches the world: no intent, no event, no save. A thread of its own reads
Engine's `Microphone`, takes the noise out and packs 20 ms at a time with Opus (`voice/`:
`Speaker`; about 70 bytes a piece, and nothing while nobody speaks). The pieces go to the game
server as datagrams, which are never sent again. The server names the speaker by the connection a
piece came in on and passes it to every other player (`GameServer::listen` and `say`,
`DirectGuest::say` and `take_voices`). A standalone server does the same between its ticks
(`listen_until`), so a voice does not wait for one. Every friend has a `Listener`, which puts
pieces back in order, waits a little longer on an unsteady line and covers what was lost. It plays
through a `LiveSound` on `Bus::Voice`. gamehub carries none of it, and the relay of the local
companions has no voice.

`voice_chat::VoiceChat` holds all of this for the game. Its `Mic` setting is in
[SETTINGS.md](../systems/SETTINGS.md#voice), the signs on the HUD are in `voice_ui.rs`. Silencing a
friend works by name, on this seat alone, until the game is closed.
