# The Chasm of Falling Roots

**The roots carry every sound, and everybody listens at them.** House Drath listens from below, the Rim-Watch stops its ears from
above, hollow singers come for their note, and the pumas have learned that whoever listens stands still. By the
[principles](PRINCIPLES.md); the region's file is `data/world/veridia/regions/the_chasm_of_falling_roots.json`.

## What one meets

| What | Where (x, z) | How it is made |
| --- | --- | --- |
| **The Long Ear**: a bronze ear trumpet as high as a house, strapped to a root. Who stands at it hears Morrow's bell, a hammer in Vael-Root, a drum. House Drath listens there, or the Rim-Watch has just taken it | 8664, 1108, south of the road east of Morrow | story pocket `long_ear` with `prop:ear_horn`; the sounds are the emitter `long_ear` in `data/sounds.json`; `holders` with a `place`; the trail `by_the_word` |
| **The Choir Stalls**: nine hollow trunks of rising height that hum in the wind, heard from about 100 m. By night and in fog the singers stand before them; by day a bear is after the bees, or a puma waits for listeners | 8752, 1980, on the southern headland | story pocket `hollow_organ` with `prop:organ_trunk`; emitter `hollow_organ` (`ambience/organ_wood`, `ambience/organ_note`); `holders`; the trail `barefoot_choir` |
| **The Lift That Was Cut**: a winch at the lip of the cliff with its rope cut and its cage smashed beside it | 8416, 1536, above the sea | story pocket `cut_lift` with `prop:winch_crane`, `prop:lift_cage`; `holders`; the trail `moss_carriers` |
| Fallen trunks and glades that change hands: listeners, the watch, the choir, crystal-spiders, a bear | drawn by the world's seed | `holders` with a `kind` |
| **Old Answer**, a root worm that comes up where somebody has knocked. One feels it first, and never twice at the same spot. Or a whole choir on its way down a stair it no longer has, or the Rim-Watch and House Drath, who have heard each other | anywhere in the wild, on some days | `great`; `treads` in `data/sounds.json` |
| Six trails: three easy ones to the three sights, a sharp one to **Hush**, the black puma that walks behind the singers, a sharp one to buried money, and one that a thief alone reads at first | round Morrow and on the headland | `trails` |
| **The Ninth Voice** and **The Tenant**, a singer too many and a bear in a hollow trunk | in place of a cantor or a bear | `data/world/veridia/rares.json` |

## Who lives here

Almost everybody goes alone or in a pair, with recipes of the region's own (`chasm_*`). A single crystal-spider that hangs on its thread under
a crown is the only hidden threat; its threads show. The harpies keep to the cloven coast.

House Drath are raiders of the Shadow Houses, so an umbral has less to fear from them, and the Rim-Watch belongs to the elves' side.
Morrow Post is neutral, as it has been for a century, and nobody fights near it. The roads keep their owners
([roads](roads.md)). The Root-Maw is as it was; its assassins and shadow-binders are not the listeners up here.

The region was switched off (`"alpha": false` in `map.json`) and therefore had neither small places nor treasure. It has both now.
