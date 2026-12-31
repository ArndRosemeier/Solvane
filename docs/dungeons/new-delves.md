# New delves of Veridia

Eight small dungeons from [the list of missing dungeons](missing-dungeons-ideas-claude-opus-5.5.md), built together ([#924](https://github.com/ArndRosemeier/Solvane/issues/924), Arnd, 2026-12-23). Each is cleared in twenty to forty minutes, has a shortcut back to its door, and looks like no other place: its own stone, room shapes, light and set pieces.

| Place | Levels | Near | What one remembers | Bosses |
| --- | --- | --- | --- | --- |
| [The Ash-Well Cisterns](ash_well_cisterns.md) | 5 to 9 | Grom-Vash | a round well open to the sky, with a ring of a walk half way down; a carved horse under the waterline | Urzag Twice-Sworn, Old Dry-Tail |
| The Mill-Race | 5 to 8 | Brambleford | the great wheel still turning in its pit, the stones grinding nothing, and a cellar where the rats live in a hill of meal ([more](the_mill_race.md)) | Snagg Fourteen-Sacks, Mother Middlings, Old Grindstone |
| Barrow-Hill | 6 to 9 | Brambleford | two streets of black oak houses for the dead, lit by green flames, and lids that move ([more](barrow_hill.md)) | the Seated Wife, Ulwen Bog-Crowned |
| [The Sea-Cliff Roosts](sea_cliff_roosts.md) | 7 to 10 | Beacon Hill | windows in a white cliff over the sea, driftwood nests on every ledge | Old Pincher, Mother Skerry |
| Split-Tooth Ravine | 9 to 12 | Oakhaven | a cleft roofed with fallen pines and webs, the catch hanging over the way | Old Honeycomb, The Dowager Nettlecoil |
| The Griffin Shelf | 11 to 14 | the Griffin Crags | two ways up a sea cliff to one nest, gusts that lay the grass flat first ([reworked](griffin_shelf.md)) | Corin Halfrope, Not Again |
| The Mist Ferry Cellars | 13 to 16 | Wayfarer's Rest | cellars roofed with whole ferries turned over, and a bell in a well ([the rework](mist_ferry_cellars.md)) | Osk the Ringer, the Last Ferryman |
| The Crocodile Bend Sinkhole | 14 to 18 | the lower Valen | willow roots hanging through a hole in the roof into green water | Twelve Got Away, Old Mother Bend |

## Where things are

- Rooms, passages, fittings and pools: `data/dungeons/<id>.json` ([forms](forms.md)). Lamps, clutter and camera views: `data/looks/dungeons/<id>.json`.
- Set pieces: `game/src/dungeon/landmarks/{ash_well,mill_race,barrow_hill,sea_cliff,split_tooth,griffin_shelf,ferry,croc}.rs`, on the shared builder `works.rs` (nests, webs, fallen trunks, feathers: `wild.rs`), switched on by `entrance_style` in the looks.
- Creatures and bosses in `data/bestiary/<place>.json`, camps in `data/encounters/<place>.json`, finds in `data/loot.json`, errands in Veridia's `quests.json`, histories in [chapter 07](../../world_bible/07_histories_of_places.md).
- Concept pictures: `calibration/<ash_well, mill_race, barrow_hill, sea_cliff, split_tooth, griffin_shelf, mist_ferry, crocodile_bend>/concept`; paint-overs of our own frames in `reference` beside them.

## Checking a layout without Engine

A layout can be tried in seconds without building the game: `cargo run --release -p solvane_areas --example warren_check -- <id>` names everything that is wrong with a warren, and `warren_view -- <id> <eye> <look> <out.ppm>` draws its rock. `ground` prints how high the land lies, so there is enough rock over a roof.

To look at a finished place the way a player walks it: `cargo run --release -p solvane_areas --example warren_walk -- <id> <step_m> <back_m> <name>=<x>,<y>,<z> ...` goes from the first way in over the carved floor to each named spot and prints an eye and a look every `step_m` metres and `back_m` metres before each spot. Give them to the `gnollcrag` scene as `GNOLL_EYE` and `GNOLL_LOOK` (separated by `;`) with one `here`, `here1`, `here2` ... each in `GNOLL_VIEW=tour:`.

What the walk test taught, so the next layout passes sooner:

- The land rises at 0.25 m per metre from 4 m outside a mouth, so a yard lies about 4 m under the ground 21 m further out.
- The first passage is 6.8 m wide or wider, or nobody gets in at all.
- Passages only carve and never fill: one that goes down into a room reaches the floor's level at the room's edge, one that climbs out stays level until it has left the room.
- No pool lies under a way through a room.
- A room open to the sky has walls that lean back above it: ask for them with `Room::under_sky`, or what spans it ends in the air.
- Nobody camps or walks within 76 m of a mouth under the open sky. If a story pocket lies beside a new mouth, the game stops at its title (`story pocket ... does not fit there`) and no fast test says so: run `all_rare_hosts_survive_on_the_native_terrain` (slow, 25 seconds) and move the pocket's people with `off_m` and `bearing_deg` in `story_life.json`.
