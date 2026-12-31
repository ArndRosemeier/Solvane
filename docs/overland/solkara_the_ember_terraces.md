# Solkara and the Ember Terraces (levels 1 to 10)

**What one tells others about it: at dusk the whole island changes tenants.** By day winged things bask on the warm rocks, by night the
ground crawls. One meets it a hundred metres outside the gate, and one can plan by it: go out by day for one kind of hunt and by night
for another.

## What is there

| What | Where it is written | How it plays |
| --- | --- | --- |
| Day and night in the start ring | `starter_rings.json`, `solkara`, lines with `in_turn` | The same spot has a glasswing, a piglet or field rats by day and crickets or a scorpion by night. As many are out at any hour as before. Robbers, bones and dogs are always there; oozes come in the rain |
| Warm rocks | `holders` in the region's file | Outcrops outside the ring: hatchlings or harpies by day, crickets or scorpions by night, or nobody |
| Goats | `terrace_goats` in `wildlife.json` | Prey for hatchlings, harpies and the black scorpions |
| Steam | `vents` | Three at the Warm-Spring Cliffs, beside the glasswings' perches. They burn enemies more than players |
| Something big | `great` | Old Slough (level 15, slow) by day and at dusk, Mother Ashback with her brood or the march of the crickets by night. Nothing at all on most days |
| Trails | `trails` | Easy: the way to the shed skin, robbers' brass, a black scorpion's lair. Sharp: Korr of the Lost Clutch, a salt trader's sack. Rare: a sky-pilot's strongbox |
| The Slough | `slough_of_the_wyrm` in `pockets.json` | The wyrm's shed skin in the black bowl, 27 m long. One walks in at the torn flank and out at the mouth |
| The Lost Clutch | `lost_clutch` in `pockets.json` | A plundered nest above the eastern shore. One of the two ends of Korr's trail is beside it |

Kept as they were: the three hunts of the quests (glasswings at the cliffs, kiln thieves at the watch-camp, dawnscales at the Ash Gate), the dungeons and
the roads. The Vanguard walks the two long roads. The three lanes at the walls have no pairs, because the town's own watch stands there. There are no pits and
no ambushes: nearly the whole island is a start town's ring.

## Measured

`python3 tools/region_walk.py solkara_the_ember_terraces`, normal monster density:

MEASURED

## Nobody has played yet

- Dusk itself: how it looks when one kind goes home and the other comes.
- Whether the steam at the cliffs helps or annoys in a fight with a glasswing.
- Old Slough and Mother Ashback, near and far.
