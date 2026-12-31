# Oakhaven & The Pineward March, made wild

Levels 1 to 12. **Every clearing in the pines belongs to somebody else each day.** The militia hold one, the
Redjaw take it, and when both are gone the wolves and bears have it back.

How a region is made wild: [the principles](PRINCIPLES.md). All of it is data in
`data/world/veridia/regions/oakhaven_the_pineward_march.json` and the camp recipes `pineward_*`.

## What is there

| What | How |
| --- | --- |
| Clearings, fallen giants, tors and thickets that change hands | `holders`: `pineward_pickets` (a militiaman and a ranger, with a lantern at night), `pineward_redjaw_band` (a scout and a bone-cackler), wolves, bears, lynx, spiders by night, spirits by night and in fog |
| Fewer who are always there | The lines of `life` are about half of what they were, so that the change is what one meets |
| Packs of one or two | `pineward_wolves`, `pineward_sick_wolves`, `pineward_spiders`: copies of the recipes other regions share, where they are up to three |
| Pits | `traps`, owned by the Redjaw lookouts (`redjaw_watch`) |
| Two Redjaw behind a felled tree | `ambushes`, `pineward_redjaw_ambush` |
| Something big on some days | `great`: Old Ironhide, a Redjaw war band, the wolves of the whole march |
| Banks of fog | `fog_bank` 0.75 in `weather.json` |

## Trails

| Trail | Cunning | Leads to |
| --- | --- | --- |
| `militia_pay`: Redjaw prints and something dragged | easy | the militia's buried pay chest |
| `dragged_deer`: wolves, blood | easy | a lair of sick wolves |
| `briar_loot`: boots, something dragged | easy | the cutpurses' buried sack |
| `hollowfang_hunt`: one wolf, far too heavy | sharp | Hollowfang |
| `deserter`: one pair of boots | rare | the deserter's buried roll |

A new end needs ground that is not too steep. North-east of the Gnollcrag and between x 600 and 1400 north of
z -2500 most ends find no way: `cargo test -p solvane_areas --test continent every_trail -- --ignored --nocapture`.
