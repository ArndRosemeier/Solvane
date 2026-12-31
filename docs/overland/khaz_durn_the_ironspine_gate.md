# Khaz-Dûrn & The Ironspine Gate: the hills of the stolen lamps

**By night one sees the stolen lamps climb the hill.** Goblins take the lamps off the Silver Bark Road and carry them up the hill still
lit, because they are afraid of the dark. So a light on a road is a guard, and a light where no road is, is a goblin.

## What is there

| | What | Where it is written |
| --- | --- | --- |
| Lamp runners | One or two goblins with a burning lamp at the belt, from dusk to dawn. Seen from far off | `lamp_runners` |
| Lamp hoarders | Two goblins at a small fire, with snares on the paths round it. | `lamp_hoarders` |
| Crag billies | A billy goat on a rock of his own, by day. He lowers his horns for a second and a half and then sends one flying | `crag_billies`, family `goat` in `mobs.json` |
| Crag goats | Wild goats, 3 to 6. They run from people, and the cart wolves run after them | `crag_goats` in `wildlife.json` |
| Cart wolves | One or two, along the slopes over the road | `cart_wolves` |
| Boars and warthogs | Warthogs alone by day, boars in ones and twos from dusk to dawn | `hill_boars`, `hill_warthogs` |
| The Lamp Tree | A dead tree hung with stolen lamps on a knoll 115 m north of the road, a goblin camp beside it. They burn at night | `lamp_tree` in `pockets.json`; its lamps are `prop:burning_lantern`, which any place may hang up (`sink_m` is minus the height of the hook, divided by the scale) |
| The Cold Beacon | The dwarves' signal beacon on the western crest. By day two guards may be up there, else goblins, wolves, a billy or nobody | `cold_beacon` in `pockets.json`, `holders` |
| Six small places | The Lost Load, Billy's Stone, the Goatherd's Fold, the Windfall, the Toll Wall and the Rattle Rocks, between the town and the western meadows, where there was nothing before. Each is held by somebody else each day and night | the same |
| The high valley | Behind the mountains, through the pass: the land for level 8 to 10, with bears, lynxes and wolves that got the rage | `levels.anchors` |
| Things that cross | Old Lantern-Horn, a black billy as tall as a horse with a lit lamp on his horns, or nine lamp runners in a line. On three days of ten one of the two | `great` |
| Trails | Stolen brass (easy, buried), a billy's path (easy), the wolves' kill (sharp), Seven-Lamp Snib himself (sharp; he is only there while his tracks are), the lamplighter's strongbox (rare, buried in the high valley) | `trails` |

Goat-Crag Meadows with its three small hunts for beginners is as it was.

## How it is made

- The goblins' lamp is the lamp thief's of the Low Shift (`lowshift-thief` in `data/looks/creatures.json`): it gives light of its own.
- The goats are the farm goat's model. It has no blow and no fall of its own, so `moves` in `looks/creatures.json` gives it two of the
  shared ones by name (`butt` and `hook` in `looks/moves.json`), and the falls every other beast has.
- The land was the first thing to mend: 78% of it was too steep to walk, because every hill above 65 m counted as mountain and nearly all of it lies higher.
  Now rock begins at 170 m (`crags_m` in the biome) and fewer slopes break up (`rugged.share`), so 46% can be walked. The crest of the mountains was one wall from
  coast to coast; it has a gap now (`ironspine_crest_west` and `ironspine_crest` in `map.json`), the pass at x 8600, z -1600, and behind it lies the high valley.
- The planner still leaves the ground round the town and the road empty, so the middle has places of its own by hand, each on a levelled pad. Holders stay
  where they are when the land has no room for their round.
- The lamps in the tree are ordinary lantern props hung under its branches (`sink_m` below zero lifts one off the ground).

## Nobody has played it yet

- Whether a billy's butt is fun on a slope or only a nuisance (it throws one 6 m).
- Whether the lights can be told from the guards' lanterns from far away.
