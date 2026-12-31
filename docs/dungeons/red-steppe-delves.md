# Redstinger's Hollows and the Caravan Pool Grotto

Two small places on the orcs' side of Veridia ([#923](https://github.com/ArndRosemeier/Solvane/issues/923); first sketched in the [proposals](missing-dungeons-ideas-claude-opus-5.5.md)). Each takes 10 to 20 minutes, has one key, one short way out and one thing worth going for.

Redstinger's Hollows were reworked on 2026-12-31: [what they are now](redstingers_hollows.md). So was the grotto: [what it is now](caravan_pool_grotto.md). The table says how both began.

| | Redstinger's Hollows | Caravan Pool Grotto |
| --- | --- | --- |
| Levels | 7–10 | 17–21 |
| Where | Under Red-Scrub Flats; the scrape at (4440, -1698) | Under the mesa of the Nomad Oasis; the cleft on its north foot at (3988, -65) |
| Rooms | Sand porch, shed skins, nursery, buried caravan, cool cellar, Mica Well, Barb Hall | Camel gate, waterskin store, raiders' camp, Blue Spring, painted shrine, Pride's Den |
| Who lives there | Barblings, mica-stingers, giant scorpions | Blood-Fang raiders, bowmen and bonecallers, steppe lionesses, one drinker who never left |
| Boss | Old Mother Barb, 10 | Urgha Seventh-Cup, 21 |
| Short way out | Pull the cart axle in Barb Hall: the bolt hole opens to the porch | Haul the sluice rope in the den: the dry spring opens to the raiders' camp |
| Wonder | The Mica Well: sand falling through the roof in a shaft of daylight | The Blue Spring: a deep pool with fish, lit through the roof |
| Stone | `scorpion_burrow`: red earth scraped by claws, dry (`damp` 0) | `spring_travertine`: honey-coloured beds, pale flowstone |
| Rooms and ways | Low barrel roofs, round runs | Lens-shaped domes, tall clefts |

Redstinger itself still hunts the flats above, and Scarmane the oasis: they are the regions' rare creatures (`every_alpha_region_has_its_named_rares`), so the places below have bosses of their own.

**Files.** `data/dungeons/<id>.json` and `data/looks/dungeons/<id>.json`; set pieces in `game/src/dungeon/landmarks/lairs.rs` (forms `burrow`, `brood`, `sand_well`, `flowstone`, `spring_rim`, `rim_pools`, `awnings`, `seven_riders`); wonders `mica_fall` and `blue_spring` in `data/wonders.json`. The fish are three rings of the shoals' own fish that turn about the spring (`EntranceStyle::Spring`, `lairs::schools`).

**Pictures.** [calibration](../../calibration/red_steppe_delves/). Shoot them with `WARREN_ID=<id>` in `calibration/gnollcrag`, which shows a dungeon's wonders too.
