# Oakhaven & The Pineward March, made wild

Levels 1 to 12. **Every clearing in the pines belongs to somebody else each day.** The militia hold one, the
Redjaw take it, and when both are gone the wolves and bears have it back.

How a region is made wild: [the principles](PRINCIPLES.md). All of it is data in
`data/world/veridia/regions/oakhaven_the_pineward_march.json` and the camp recipes `pineward_*`.

## What is there

| What | How |
| --- | --- |
| Clearings, fallen giants and tors that change hands (about 15) | `holders`: `pineward_pickets` (a militiaman and a ranger, with a lantern at night), `pineward_redjaw_band` (a scout and a bone-cackler), two Red Briar cutpurses in the lower pines (`pineward_briar_pair`), wolves, bears, spiders by night, spirits by night and in fog. The signs `militia` and `redjaw` say from afar who is there |
| Redjaw prowlers, two at a time, in the steep pines | `pineward_redjaw_prowl`, a copy with habits for deep wood on slopes |
| Fewer who are always there | The lines of `life` are about half of what they were, so that the change is what one meets |
| Packs of one or two | `pineward_wolves` in ones and twos, `pineward_sick_wolves` and `pineward_spiders` alone: copies of the recipes other regions share, where they are up to three |
| Pits | `traps`, owned by the Redjaw lookouts (`redjaw_watch`) |
| Two Redjaw behind a felled tree | `ambushes`, `pineward_redjaw_ambush` |
| Something big on some days | `great`: Old Ironhide, a Redjaw war band, the wolves of the whole march |
| Banks of fog | `fog_bank` 0.55 in `weather.json` |

## Trails

| Trail | Cunning | Leads to |
| --- | --- | --- |
| `militia_pay`: Redjaw prints and something dragged | easy | the militia's buried pay chest |
| `dragged_deer`: wolves, blood | easy | a lair of sick wolves |
| `briar_loot`: boots, something dragged | easy | the cutpurses' buried sack |
| `hollowfang_hunt`: one wolf, far too heavy | sharp | Hollowfang, who is only there while his trail is |
| `deserter`: one pair of boots | rare | the deserter's buried roll |

A new end needs ground that is not too steep. North-east of the Gnollcrag and between x 600 and 1400 north of
z -2500 most ends find no way: `cargo test -p solvane_game --test world_life every_trail -- --ignored --nocapture`.

## Sights off the road

Story pockets in `pockets.json`; the models are AssetGenerator's `prop_tally_pine`, `prop_burnt_watch` and
`prop_rubbing_pine`, the pictures they were made from are in `calibration/pineward/concept/wild`.

| Sight | Where | What it tells |
| --- | --- | --- |
| The Tally Pine | 580, -2650, south of the Gnollcrag | Militia and Redjaw both keep score on a dead pine: shields and helmets on one side, hyena skulls and red hands on the other |
| The Burnt Watch | -800, -1840, by the Watch-Road | A tower the Redjaw burned. Militia, cutpurses or wolves sleep there now, never the same for long (`holders`, `place`) |
| Ironhide's Pine | 1100, -3170, on a knoll above the Gnollcrag | Claw marks higher than a man can reach, before one ever sees the bear |

## Not played yet

Nobody has played any of it. A Redjaw band does not fit at the Burnt Watch: the land there is about level 5, and
Redjaw begin at 8. Their prowlers (`pineward_redjaw_prowl`) keep to the steep pines round the Gnollcrag.
Measured with `region_walk.py`: across the wild 20 to 60% of the groups are new a day later (before: hardly any).
On the short Watch-Road hardly anybody changes, and by night one may walk five minutes alone in the high east.
Who runs from the two Redjaw at the felled tree (671, -2823) toward the Gnollcrag may have a wolf on top: three or
four at once, the hardest spot of the wild part.
