# Solkara and the Ember Terraces (levels 1 to 10)

**What one tells others about it: at dusk the whole island changes tenants.** By day winged things bask on the warm rocks, by night the
ground crawls. One meets it a hundred metres outside the gate, and one can plan by it: go out by day for one kind of hunt and by night
for another.

## What is there

| What | Where it is written | How it plays |
| --- | --- | --- |
| Day and night in the start ring | `starter_rings.json`, `solkara`, lines with `in_turn` | The same spot has a glasswing, a piglet or field rats by day and crickets or a scorpion by night. As many are out at any hour as before. Robbers, bones and dogs are always there; oozes come in the rain |
| Places that change hands | `holders` in the region's file | The plundered nest: a hatchling or harpies by day, a black scorpion by night. The shed skin: a glasswing by day, crickets by night. Now and then nobody. The outcrops have no room for two groups, which is why it is these two |
| Goats | `terrace_goats` in `wildlife.json` | Prey for hatchlings, harpies and the black scorpions |
| Steam | `vents` | Three at the Warm-Spring Cliffs, beside the glasswings' perches. They burn enemies more than players |
| Something big | `great` | Old Slough (level 15, slow) by day and at dusk, Mother Ashback with her brood or the march of the crickets by night. Nothing at all on most days |
| Trails | `trails` | Easy: the way to the shed skin, robbers' brass, a black scorpion's lair. Sharp: Korr of the Lost Clutch, a salt trader's sack. Rare: a sky-pilot's strongbox |
| The Slough | `slough_of_the_wyrm` in `pockets.json` | The wyrm's shed skin in the black bowl, 27 m long. One walks in at the torn flank and out at the mouth |
| The Lost Clutch | `lost_clutch` in `pockets.json` | A plundered nest on a shelf above the eastern shore, three cold eggs and two empty hollows, with the thief's cart beside it. One of the two ends of Korr's trail is near it |

Kept as they were: the three hunts of the quests (glasswings at the cliffs, kiln thieves at the watch-camp, dawnscales at the Ash Gate), the dungeons and
the roads. The Vanguard walks the two long roads. The three lanes at the walls have no pairs, because the town's own watch stands there. There are no pits and
no ambushes: nearly the whole island is a start town's ring.

A drake hatchling sits alone on its ledge here (`terrace_hatchling`): two at once beat a third of the classes at these levels. Korr is no rare of
`rares.json` any more, because a named beast at the end of a trail may stand nowhere else.

Targets for both sights: `calibration/solkara_sights/`.

## Measured

`python3 tools/region_walk.py solkara_the_ember_terraces`, normal monster density:

| | Before (1.299) | After |
| --- | --- | --- |
| Walks that break no principle | 1 of 16 | 6 of 16 |
| Hidden threats on a walk | 2 to 4, by day too | none |
| Most enemies at once | 3 (boars) | 2 |
| Crickets and scorpions by day | on every walk | none |
| New groups a day later | 0 to 12% | 17 to 35% by day, 0 to 31% by night |

The night is the rougher half: four or five come for whoever crosses the ring in the dark, one after the other, against one or two by day. Crickets and
scorpions keep to rounds of 12 to 28 m (`starter_crickets`, `starter_scorpions`; Oakhaven and Grom-Vash use them too): on longer ones they walked into each
other, and up to five came together.

Fights of all 14 classes, alone (`combat-sim --region`): every single enemy is fair. Three or more at once are not, and no walk met them.

What is left: two at once here and there in the ring, whose groups stand 28 m apart by a rule for all start towns, and the ring's own groups, which stand
at the same spots every day: the change from day to day comes from the land outside it.

## Nobody has played yet

- Dusk itself: how it looks when one kind goes home and the other comes.
- Whether the steam at the cliffs helps or annoys in a fight with a glasswing.
- Old Slough and Mother Ashback, near and far.
