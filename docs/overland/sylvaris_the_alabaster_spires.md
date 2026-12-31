# Sylvaris & The Alabaster Spires: the white wood

**Everybody in this wood hunts the same white deer.** Lynxes lie in wait for them on the fallen giants, poachers catch them in snares, and the
council's guards catch the poachers. A light on the road is the council's. A light among the trees is a poacher's.

## What is there

| | What | Where it is written |
| --- | --- | --- |
| White hinds | A herd that grazes in the clearings and runs. Everything below runs after it | `wildlife.json`, `found` in `data/ai.json` |
| Poachers | One or two on a round from snare to snare by day, two with a lamp at night | `poacher_round`, `poacher_lamps` |
| Snares | Near a poachers' hide, never on a road | `traps` |
| Pine lynx | Alone, on the hunt | `white_wood_lynx` |
| Deadfall spiders | One or two in the gaps under fallen trunks | `deadfall_spiders` |
| Boars | In ones and twos | `birch_boars` |
| Fallen giants | Six of them change hands: a lynx, spiders once it is dark, poachers by day, now and then nobody | `holders` |
| The Dead-Letter Tree | A dead, hollow tree at x 7170, z 1195, 270 m off the Wooden Fish Road, hung with the elves' wooden letter fish. Often empty by day, spiders at night | `dead_letter_tree` in `pockets.json`, `holders` |
| The Hart's Shed | A hollow at x 6605, z 335 where the harts drop their antlers. The poachers have put a rack of hides beside the heap | `harts_shed` in `pockets.json`, `holders` |
| Things that cross | Old Candelabra, a grey hart as high as a house, at dawn, at dusk or in fog; Grandmother Vellum, the mother of the spiders, at night. On one day of four one of the two | `great` |
| Trails | The poachers' larder (easy, buried), the boars' road (easy), the opened letters (sharp, to the Letter Opener), silk and scratches (rare, to the Vellum Widow), the last postrunner (rare, buried) | `trails` |
| A fight one can come upon | Two poachers against a warden of the council, who are enemies now | `skirmish_white_wood` |

The Glade of Fallen Leaves is as it was: three poachers, each alone, for the first hunt of a new elf.

## How it is made

- The white hart is the farm-animal deer in white. It has no blow of its own, so `shares_blow` in `looks/creatures.json` gives it the shared ones of its body.
- The letter fish are cut and hung by a program (`tools/props/letter_fish.py` in AssetGenerator) in the tree's own measure: `letter_tree` and
  `letter_fish_hung` always stand at the same place with the same turn and size. One walks through the fish and not through the tree.
- A poachers' hide is the owner of snares, so it is not in `life` as well: such a hide can be moved off its place by the planner, and its snare would be nobody's.
- The walks before and after are in the pull requests (1.328 and the one after it).

## Nobody has played it yet

- Whether the snares are seen in time in the ferns.
- Whether the hart's charge can be dodged between the trees.
- Whether the two lights, the guards' and the poachers', can be told apart from far away.
