# The Suncoast Downs (levels 1 to 10)

**What one tells others about it: at sunset the downs change hands.** The harpies fly home to the cliffs, the barrows open, and a horse without a rider
gallops between them. A walk by day and the same walk by night are two different walks.

## What is there

| What | Where it is written | How it plays |
| --- | --- | --- |
| The night changes hands | the recipes `downs_*`, `harpies_home`, `barrow_walkers` with their habitats | By day harpies hunt over the grass and boars root in it. After dusk the harpies sit on their ledges over the sea, and single dead walk the barrows |
| Places that change hands | `holders` in the region's file | The Broken Aqueduct, both new sights, and up to 24 broken walls, tors, copses, thickets, springs and barrows. Robbers, wolves, boars, rats, a Redjaw scout, the dead or nobody. Their signs lie about before one sees them |
| Robbers who hide | `traps` and `ambushes` | A covered pit now and then, and a felled tree across a path. Always the cliff robbers' work, never on a road or near a start town |
| Trails | `trails` | Eight. Easy: the riderless horse back to its barrow, a cart dragged to the cliff, the highwaymen's box, boars to their wallow. Sharp: Old Greymane, a fox that hoards what shines, a Redjaw scout. Rare: a grave-robber who left in a hurry |
| Something big | `great` | Sir Aldric's horse at dusk or by night, his whole company two by two, or a pack of seven wolves at dawn. On most days nothing |
| The Barrow That Opened | `aldrics_barrow` in `pockets.json` | A mound pushed open from the inside, a cold light in the door. By night his dead or the wisps, by day now and then robbers. Where the horse's trail ends |
| The Harpies' Larder | `harpies_larder` in `pockets.json` | A dead tree on the cliff above the sea, a nest in its fork, a stolen cart under it. By day the harpies eat there, at night whoever smells it comes |

Kept as they were: the quests' hunts, the White Griffin on the hill, the roads and their guards, the dungeons. Old Greymane no longer stands in one place: he waits at
the end of his trail.

## Measured

`python3 tools/region_walk.py suncoast_downs`, normal monster density:

| | Before (1.303) | After |
| --- | --- | --- |
| Walks that break no principle | 5 of 20 | 9 of 20 |
| New groups a day later | 0 to 3% | 13 to 39% |
| Groups on a wild walk | 32 to 48 | 13 to 29 |
| The dead by night | almost never met | on every wild walk, seen from 44 m |
| Most enemies at once | 7 | 3 |

What is left: three at once beside the robbers' front lines and where two small groups stand close. With few
monsters the walk west is quiet for up to 209 s.

## Nobody has played yet

- Meeting the horse: how fast it comes, and whether one gets away on foot.
- Dusk itself: harpies on their way home while the dead come out.
- The company of eight crossing: something to hide from at these levels, not to fight.
- Whether the signs tell early enough that robbers are in.

## Fights

`combat-sim --region suncoast_downs`: every ordinary fight, one enemy or a pair, is won by every class alone but one kind. A grave wisp is hurt only by magic, spells and pets,
so a fighter without a magic weapon has to walk away from it. That is meant: it shines from afar, is always alone and stays near its barrow. Three robbers and more, the war
on the causeway and the harpy matriarch are for company.
