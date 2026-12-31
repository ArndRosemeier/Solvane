# The Sundered Coast: everything comes up over the edge

**The cliffs break off, and whatever lives here comes up over the edge.** Scale-kin climb the rockfalls with ropes, griffins and harpies rise out of the
air below, and wreckers hang lamps where no harbour is. Half of the coast has already fallen into the sea. By night the gilded footmen of its houses
still go up and down with a lamp and look for the guests.

A lamp in the dark is a footman or a wrecker. The footman walks.

## What is there

| | What | Where it is written |
| --- | --- | --- |
| Climbers | A scale-kin spear-guard, often with a rope-scout, on the way round the war | `coast_climbers` |
| Griffins | One alone, after the goats, from dawn to dusk | `coast_griffin` |
| Vineyard goats | White goats, left over from the wine terraces. The griffins live off them | `vine_goats` in `wildlife.json`, `found` in `ai.json` |
| Harpies | A harpy and often a fledgling, by day | `coast_harpies` |
| Gilded footmen | One alone with a lamp, from dusk to dawn and in fog | `coast_footmen` |
| Wreckers | A Red-Sail goblin and the one who holds the lamp. They stay where they are | `coast_wreckers` |
| Spindrift | In rain and storm, never without | `coast_spindrift` |
| Vanguard and climbers | Now and then one comes upon them in a fight | `skirmish_coast` |
| Gusts | Three rings of long grass along the edge. The grass lies down, then the wind carries one along the cliff, never over it | `vents` |
| Places that change hands | Besides the two sights two outcrops and a cairn: wreckers, footmen by night, climbers with a wet rope, a griffin asleep, harpies at home, or nobody | `holders` |
| Two sights | The Half House (x -1926, z 1714): a villa whose back fell into the sea, with the table still laid. By night a footman waits at the door, by day somebody is after the silver. The Ox Larder (x -2424, z 1206): the griffins' nest, built of a ship, with the bells of nine oxen | `half_house` and `ox_larder` in `pockets.json`, both in `holders` |
| Things that pass | The Ox-Thief, an old griffin as big as a barn, flies round by day; a whole spear band comes up at dawn or dusk; by night eight footmen go down the drive together to meet a carriage. On three days of ten one of them | `great` |
| Trails | The wet rope (easy, to the climbers' camp), the lost goat (easy, to a griffin), ships' silver (sharp, buried), after the bull (sharp, to Grand Cru), the third cook (rare, buried) | `trails` |
| Named ones | Two Ropes among the climbers, the Keeper of the List among the footmen, Grand Cru at the end of his trail | `rares.json`, `bosses` in `bestiary.json` |

The war over the three fields (`fronts.json`), the Scholars' camp, the Tidal Causeway and the dungeons are as they were.

## How it is made

- The region was `"alpha": false` in `map.json`, so it had no small places and no treasure. Now it has both.
- The land is level enough. What cannot be used is the war's: it takes the whole east, and nobody else lives within 40 m of it. The wild is the strip between
  the war and the edge, 0.6 km² of 1.7.
- Levels follow four anchors: 36 in the north, 39 in the strip, 43 by Siren's Arch, 47 in the far east.
- Nothing hides here. A pit of the wreckers lay so near to the ambush of the Suncoast that one walk met both, so it went.
- Griffins stand two levels below the land: at the top of the region a wizard alone loses too often against one of the same level.
- The other regions keep the old recipes (`gorge_harpies`, `crag_griffins`, `scale_kin_raiders`).

## Measured

`tools/region_walk.py`, 20 walks of up to ten minutes, a human cleric at the region's level:

| | Before (1.379) | Now |
| --- | --- | --- |
| Walks that break no principle | 6 of 20 | 11 of 20 |
| Groups met a day later that were not there before | 36 to 80% | 22 to 75% |
| At once, at most | 3 | 2, and 3 on one walk near the Suncoast |

What is left: the ways through the middle cross the ground of the war, where nobody else lives, so one is alone there for three to five minutes.

## What nobody has played yet

Everything here. Look first at the two sights (does one see from the land that the house has no back?), at the gusts (is the grass seen in time?), at the footmen, who come from 45 m, and at the Ox-Thief.
