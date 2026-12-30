# The Undercroft Cisterns and the Quarry of Ur-Korrath

Two majors of Veridia, built together ([#904](https://github.com/ArndRosemeier/Solvane/issues/904), Arnd, 2026-12-23). The ideas are sections 5 and 4 of [the list of missing dungeons](missing-dungeons-ideas-claude-opus-5.5.md). Both are made for one player and read well for a party.

## The Undercroft Cisterns (levels 5 to 13)

The old city of Valenport stands under the new one. The first idea put it at levels 2 to 7. The [Underways](underways.md) and the starter hollows serve those levels now, so it carries on where they stop.

| Wing | Levels | What is there |
| --- | --- | --- |
| The Storm Drains | 5 to 7 | the harbour landing, the culvert, the rat cellar, the settling tank; Grandmother Gutter |
| The Great Cistern | 6 to 9 | a forest of mismatched columns in still water, boardwalks, the silt trap; Mother Silt |
| Quay Street | 8 to 11 | a drowned street with its house fronts, the baths, the market, the smugglers' wharf; Quartermaster Mags |
| The First Ossuary | 10 to 13 | bone galleries, the First Warden, and Aurel, the last Valen king, still in his chair |

The upper city is limestone and tile (`undercroft`). The ossuary is bone-pale plaster over a wave mosaic (`undercroft_ossuary`), and its niches are filled with `undercroft_bones`.

## The Quarry of Ur-Korrath (levels 18 to 24)

The Stoneborn cut the monoliths of the steppe here. Four benches go down round the last stone they began. Exiled orcs under Overseer Gruul have put thralls back to work on it, and a basilisk, the Long Stare, has moved into the galleries below.

| Wing | Levels | What is there |
| --- | --- | --- |
| The Open Pit | 18 to 20 | the haul road, the last stone, the derricks, the giants' gate; Overseer Gruul |
| The Cut Galleries | 19 to 22 | square pillars, the long saw, the tally hall, the brand pens |
| The Giants' Stair | 20 to 22 | the back way in, shut from inside by a windlass; Ridge-Scratch |
| The Deep Pillars | 21 to 24 | Old One-Eye, and the Grey Court with everyone the basilisk looked at |

## How they are built

- The rooms, passages, fittings and pools are in `data/dungeons/<id>.json`. Each place has its own [forms](forms.md).
- **An open pit** is `pit` on the warren (`areas/src/dungeon/pit.rs`): a floor, benches with sheer faces, haul roads and blocks left standing. It shapes the land itself, so walkers, sight and weather need nothing more. `Quarry` in `game/src/land.rs` paints it in the stone of the warren's lining.
- **Cut stone** comes from `game/src/dungeon/landmarks/hewn.rs`. `block` breaks the edges off in flat chips and never rounds one. `stone_of` gives a casting the walls' own texture. `petrified` turns a creature in a pose of one of its clips to stone. `Hall` gives a room's own axes, its pillars and the free stretches of its walls.
- The set pieces are in `landmarks/quarry.rs` and `landmarks/undercroft.rs`, switched on by `entrance_style` in the looks.
- **Daylight through a roof** is a spotlight in a casting; `dust_in` in `game/src/dungeon.rs` lays the dust it shows in. **Cold fire** is a bed in an Undercroft casting (`blue_lights`). **A boat** is a dressing piece with `draught_m`: it floats on the pool over its spot. The water's look is `undercroft_cisterns` in `data/looks/light.json`.
- The camps are in `data/encounters/<place>.json`, the bosses in `data/bestiary/<place>.json`, their finds in `data/loot.json` (`seeded_items`), the errands in Veridia's `quests.json`.

## How to look at it

`cargo run --release -p solvane_game --example undercroft_survey` prints the floors and the paths. For pictures without the game use the `gnollcrag` scene with `WARREN_ID=undercroft_cisterns` or `quarry_of_ur_korrath` and `GNOLL_VIEW=tour:<views>` ([how](../TESTING.md)). The views are in `data/looks/dungeons/<id>.json`. The concept pictures and the repainted frames are in [calibration/undercroft](../../calibration/undercroft) and [calibration/quarry](../../calibration/quarry).
