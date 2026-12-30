# The Wreck of the *Silver Sovereign*

A Valenport galleon thrown stern first into a reef south of the city in 602 AS, for levels 34 to 40 ([#905](https://github.com/ArndRosemeier/Solvane/issues/905); first sketched in the [proposals](missing-dungeons-ideas-claude-opus-5.5.md)). One way in: the sea cave under her bow at (-2427, 1738).

| Wing | Levels | Rooms | Boss |
| --- | --- | --- | --- |
| The Reef & Broken Bow | 34–36 | Bow cave with the figurehead, tide garden, forepeak, sick bay | |
| The Sirens’ Bath | 35–37 | A Korrathi bathing hall the hull broke into, its furnace floor | Mother of the Arch, 37 |
| Midships & the Silver Hold | 36–39 | Gun deck, silver hold, bullion room | Bosun Hale Grey-Lung, 38 |
| The Upturned Stern | 38–40 | Chart room, the captain's cabin upside down, the Second Sky | Captain Aurel Severin, 40 |

The ways form two loops: hull or baths down to the stern, and back up through the sally port once its chain is hauled at the bottom.

**What makes it look like nowhere else.** Three materials of its own: `galleon` (tarred oak), `tidal_reef` (star-ash limestone) and `siren_bath` (sea-green tile). Hull rooms are lens-shaped with real ship's frames; the cabin stands on its ceiling with the furniture hanging overhead (`hung` in the looks file); the last room is a keel over black water that holds the wrong stars.

| What | Where |
| --- | --- |
| Rooms, doors, caches | `data/dungeons/wreck_of_the_silver_sovereign.json` |
| Light, props, castings | `data/looks/dungeons/wreck_of_the_silver_sovereign.json`, `game/src/dungeon/landmarks/ship.rs` |
| Monsters and drops | `data/bestiary/<place>.json`, `data/encounters/<place>.json`, `data/loot.json` |
| Props | `game/assets/props/sovereign/`, AssetGenerator `tools/props/wreck.py` |
| Wonders | The Star-Ash Shallows, The Second Sky |
| Pictures | [calibration](../../calibration/silver_sovereign/) |
