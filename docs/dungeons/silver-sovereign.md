# The Wreck of the *Silver Sovereign*

A Valenport galleon thrown stern first into a reef south of the city in 602 AS, for levels 34 to 40 ([#905](https://github.com/ArndRosemeier/Solvane/issues/905); first sketched in the [proposals](missing-dungeons-ideas-claude-opus-5.5.md)). One way in: the sea cave under her bow at (-2427, 1738). Made anew on 2026-12-31 by the [principles](PRINCIPLES.md).

**In one sentence:** her drowned crew still stands its watches, and when the ship's bell rings the next watch comes on deck.

| Wing | Levels | Rooms | Boss |
| --- | --- | --- | --- |
| The Reef & Broken Bow | 34–36 | Bow cave with the figurehead, tide garden, forepeak, sick bay, *the boy's berth* | |
| The Sirens’ Bath | 35–37 | A Korrathi bathing hall the hull broke into, its furnace floor, *the hot room* | Mother of the Arch, 37 |
| Midships & the Silver Hold | 36–39 | Gun deck with the ship's bell, silver hold, bullion room, *the purser's venture* | Bosun Hale Grey-Lung, 38 |
| The Upturned Stern | 38–40 | Chart room, the captain's cabin upside down, the Second Sky, *the pilot's cabin and its window* | Captain Aurel Severin, 40 |

The ways form two loops: hull or baths down to the stern, and back up through the sally port once its chain is hauled at the bottom. Rooms in italics are hidden.

## How it plays

- **The bell.** The quartermaster stands beside it on the gun deck and strikes it every three minutes ([`bell_s`](crews.md#a-bell-that-calls-the-next-watch-bell_s)). One pair of the Watch then walks its round: forward to the bow, aft to the captain's door, down to the hold, or round the guns. Two pairs at low density, three at normal, four at high. Beat a pair and one has until the next stroke. Beat the quartermaster, and no watch comes any more.
- **The first room** shows it: standing orders on a board in the bow cave, and the forward watch that turns at the broken bow in plain sight.
- **The sirens.** An *arch-singer* (trade `siren`) sings one across the water to where she and the other voice stand. Break the verse, step behind a column, or come to them along the ledge.
- **The crew.** Hands with boarding axes; gunners (trade `firebrand`) with a match that has not gone out; marines (trade `shield_bearer`); the quartermaster (trade `pack_master`). One or two in a fight. What only magic hurts stands alone, and so do the gunners off watch: a druid and a bard get past one of them, but not past one with a companion.

## The four hidden ways

| Behind | Lies | And it leads |
| --- | --- | --- |
| A tarred hatch in the tide garden's south wall | The berth where Callum Rees hid for eleven days, with his count of the bell | Through a crawl to two loose planks **right beside the bell** |
| The west face of the robing hall that sings along | A warm bathing room of the temple, still tiled | Up a stair to **the ledge over the sirens**, 6 m above their water |
| A bulkhead in the silver hold that the Admiralty never paid for | What the purser carried for himself, and his second set of books | By a sledge way to the sally way, **behind the captain's deck** |
| A panel in the chart room, bolted from outside | The cabin where the captain locked up his pilot, who was sober | To a broken window **over the second sky**: one may look, and one may jump |

Small finds: a loose tile in the robing hall, a false bottom under the purser's straw, two scratched writings, and the pilot's reckoning, which is evidence.

**What makes it look like nowhere else.** Three materials of its own: `galleon` (tarred oak), `tidal_reef` (star-ash limestone) and `siren_bath` (sea-green tile). Hull rooms are lens-shaped with real ship's frames; the cabin stands on its ceiling with the furniture hanging overhead (`hung` in the looks file); the last room is a keel over black water that holds the wrong stars.

| What | Where |
| --- | --- |
| Rooms, doors, caches | `data/dungeons/wreck_of_the_silver_sovereign.json` |
| Light, props, castings | `data/looks/dungeons/wreck_of_the_silver_sovereign.json`, `game/src/dungeon/landmarks/ship.rs`, `ship_rooms.rs` |
| Monsters and drops | `data/bestiary/<place>.json`, `data/encounters/<place>.json`, `data/loot.json` |
| Props | `game/assets/props/sovereign/`, AssetGenerator `tools/props/wreck.py` and `assets/sources/prop_ship_*` |
| The crew's bodies | `tools/creatures/ships_company.py` |
| Wonders | The Star-Ash Shallows, The Second Sky |
| Pictures | [calibration](../../calibration/silver_sovereign/) |

**Traps for whoever changes it.** What lies lower than a pool's level and nearer to its middle than its radius is under water, also behind a hidden wall: the berth stands above the tide garden's -3.62 for that reason. Rounds of the Watch meet at home, so nothing solid may stand within 1.5 m of the gun deck's middle line.
