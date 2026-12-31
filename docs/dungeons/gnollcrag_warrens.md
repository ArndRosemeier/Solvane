# Gnollcrag Warrens (levels 8 to 16)

**Who lives here:** the Redjaw gnolls, three generations of them, in a watch-shaft and a cistern the Concord left behind. Vermin and ooze live in the wet corners.

**The situation:** the clan is arming for a great raid on Oakhaven. The horns, the ram and the packed crates say so without a word.

**The danger:** horns. A horn blower (`redjaw_horn_blower`, trade `horn_blower`) carries a horn as long as itself on its back. It takes breath for 2.5 s, and then its whole crew knows where the visitor is. Interrupt it, stun it, or kill it first.

**Reworked 2026-12-31.** Before, it was 44 enemies who stood in their rooms.

## Its shape

| Part | What it is | Floor |
| --- | --- | --- |
| Yard, bridge, mouth | As before. The first horn stands at the yard's fire | 275.6 |
| `watch_shaft` with its burrows | As before: the spiral down from 394 to 356 | 394 to 356 |
| `cistern_vault` | A Concord hall now, with a barrel vault and aisles on stone piers | 354 |
| `muster` | New: the great hall where the raid gathers, with the ram. By `muster_way` from the brewers' pit | 348 |
| `raid_road` | New: wide enough for the ram, through the raid gate (barred from the hall's side, or seven blows) into the war hall | 348 to 341 |
| `kennel_way`, `deep_kennel`, `hall_way` | The old way to the war hall, past the hyenas | 354 to 341 |
| `war_hall` | War-Chief Ironmaw. One pillar less, where the new gate opens | 341 |

So there are two ways from the brewers to the chief, and one can come back by the other.

**Hidden.** The garrison's way, in cut stone and without a light: from Grizzak's shrine (a clean joint, a draught) to the last watch, down the water stair to the sluice room, where a second wall opens from the ooze grotto. From there the overflow runs to a gallery in the war hall's wall, 6 m over its floor: one looks down on the chief and can jump, but not come back up. The rats have dug a road of their own from their burrow to the muster (gnawed rubble, small footprints). The raid's packed crate has a false bottom.

## Its enemies

Four crews: the yard, Grizzak's watch in the shaft, Snarltooth's brewers and Ironmaw's own. Each has a home and two to four pairs on rounds, by the monster density. The three below the yard call out as they turn for home. The chiefs keep their camps' ids, because the quest "Three calls" counts them.

New: `redjaw_horn_blower`, `redjaw_raider` (a brawler with a shield on its back) and `redjaw_hound_whip` (a pack master who walks with a war-hyena). Their models are the old gnolls with something to carry, made by `tools/creatures/redjaw_trades.py`. The bones in the garrison's way get up as ivory skeletons.

**Is it fair?** `combat-sim --dungeon gnollcrag_warrens`: every class wins at least 8 of 10 in 11 of 25 ordinary fights. Rangers and shamans have the hardest time, against the bone-cackler above all, and the enchanter and shaman lose to the elite guards who stand alone. The guards and the cackler were there before and are as strong as they were.

**Left open:** hyenas that follow a scent. No shared part does that yet.
