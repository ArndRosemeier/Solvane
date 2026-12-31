# Grom-Vash and the Red Crags

**Whose water is it today?** Two orc clans, the exiles, the beasts and the thirsty dead hold the wells of the crags in turn, and
hyenas follow whoever wins. By the [principles](PRINCIPLES.md); the region's file is
`data/world/veridia/regions/grom_vash_the_red_crags.json`.

## What one meets

| What | Where (x, z) | How it is made |
| --- | --- | --- |
| **Four named wells**, each with its holder of the day: the Eleventh Cup, the Drum Well, the Widow's Bucket, Old Mudmouth | 4222, -1782 / 2803, -2629 / 2807, -1999 / 2124, -2991 | story pockets with `prop:clan_well`; `holders` with a `place` each; whose it is shows from afar (`sign`: the clans have `war_clan`, a banner and a cook fire) |
| **The Dew Nets**: three nets that catch the sea fog, on the shelf behind the city where nobody goes. The exiles' water | 3856, -2900 | a story pocket with `prop:dew_net`; `holders`; the trail `jar_carriers` leads there |
| Waterholes and cairns without a name, held in the same way | drawn by the world's seed | `holders` with a `kind` |
| **The Lids**: seven roofed air shafts of the old galleries in a dead straight line from the Ash-Well toward the flats, one lifted from below | 4330, -2005 | story pocket, a strip 9 m wide and 100 m long, `prop:shaft_lid`, `prop:shaft_open` |
| **Rings in the scrub**, with a giant scorpion on the bare sand inside. The riders' rule: go round | 4524, -1724 / 2088, -2438 | story pockets with a shallow bowl and `lod:sagebrush`; `story_life.json`, recipe `scrub_ring_scorpion` |
| **Noontide**, a scorpion 4.8 m high, on some clear days; or a warthog trek, or a clan that moves its camp | anywhere in the wild | `great`; its steps are felt from 90 m (`treads` in `data/sounds.json`) |
| Steam vents | by the Ochre Springs | `vents` |
| Seven trails: one to the Dew Nets, three easy or sharp ones to buried water money, a well and Torn-Lip; a scorpion's to its lair; two that a thief alone reads at first | both halves of the region | `trails` |
| Pits by the exiles' camps, a dead horse on the way from the Red-Scrub Flats to Hyena Gulch with two behind it (4531, -2197) | few, 300 m apart | `traps`, `ambushes` |

Vultures circle here instead of crows.

The slope from the city down to the sea stays empty on purpose: it lies in the start town's ring, and it is too steep for a home.
The Dew Nets are what one finds there.

## Who lives here

Almost everybody goes alone or in a pair, with recipes of the region's own (`red_crag_*`, `blood_fang_prowlers`,
`iron_tusk_well_riders`), since the packs of four and the war parties of six belong to the steppe next door, which keeps them. The
Iron Tusk at a well are friends of an orc and enemies of an elf, a dwarf, a halfling, a human or a sylvan.
Quests that hunt war hyenas, scorpions and warthogs or scout Hyena Gulch and the flats are untouched: `at_places` has hyenas at both.

The town, the clan camps of the front, the works between them and the four dungeons are as they were.
