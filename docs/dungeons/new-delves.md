# New delves of Veridia

Eight small dungeons from [the list of missing dungeons](missing-dungeons-ideas-claude-opus-5.5.md), built in groups ([#924](https://github.com/ArndRosemeier/Solvane/issues/924), Arnd, 2026-12-23). Each is cleared in twenty to forty minutes, has a shortcut back to its door, and looks like no other place: its own stone, room shapes, light and set pieces.

| Place | Levels | Near | What one remembers | Bosses |
| --- | --- | --- | --- | --- |
| The Ash-Well Cisterns | 5 to 9 | Grom-Vash | a round well open to the sky, with a ring of a walk half way down; a carved horse under the waterline | Urzag Twice-Sworn, Old Dry-Tail |
| The Mill-Race | 5 to 8 | Brambleford | the great wheel still turning in its pit, the stones grinding nothing | Snagg Fourteen-Sacks, Old Grindstone |
| Barrow-Hill | 6 to 9 | Brambleford | a street of black oak houses for the dead, lit by green flames | the Seated Wife, Ulwen Bog-Crowned |

## Where things are

- Rooms, passages, fittings and pools: `data/dungeons/<id>.json` ([forms](forms.md)). Lamps, clutter and camera views: `data/looks/dungeons/<id>.json`.
- Set pieces: `game/src/dungeon/landmarks/{ash_well,mill_race,barrow_hill}.rs`, on the shared builder `works.rs`, switched on by `entrance_style` in the looks.
- Creatures and bosses in `data/bestiary.json`, camps in `data/encounters.json`, finds in `data/loot.json`, errands in Veridia's `quests.json`, histories in [chapter 07](../../world_bible/07_histories_of_places.md).
- Concept pictures: `calibration/<ash_well, mill_race, barrow_hill>/concept`.

## Checking a layout without Engine

A layout can be tried in seconds without building the game: `cargo run --release -p solvane_areas --example warren_check -- <id>` names everything that is wrong with a warren, and `warren_view -- <id> <eye> <look> <out.ppm>` draws its rock. `ground` prints how high the land lies, so there is enough rock over a roof.
