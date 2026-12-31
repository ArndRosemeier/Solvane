# The Whispering Deepwood: where white moths sit, a thread is near

**The wood weaves lines nobody sees, and the white moths show them.** Giants stand far apart and their crowns close, so it is evening
below at noon. Something hangs, lies or waits between the trunks, and the wood always says so first: moths on a stump, a light where no
warden walks, fresh orange chips on dark ground.

## What is there

| | What | Where it is written |
| --- | --- | --- |
| Giants | Dark green trees 75 m high, 60 m apart, with small trees between them only here and there | `giants` in the biome, kind `deep_giant` in `game/src/land/giants.rs` |
| Stag beetles | Large as a cow, slow, hard. What stands between the antlers for 1.7 s flies. One can walk away from them. By day | `deep_stag_beetle`, family `beetle` in `mobs.json` |
| Moth-weavers | A pale spider that sits still beside her thread | `deep_moth_weaver` |
| Sick wolves | One or two, day and night. They also go for other beasts | `deep_sick_wolves` |
| Silver husks | Trees that walk at night. By day one cannot tell which it was | `deep_silver_husk` |
| Clan Deep-Vein | Dwarves who fell living giants under a charter for fallen wood. By day at a trunk, at night on the way out with a lantern | faction `clan_deep_vein`, `deep_vein_*` |
| The Glass-Dew Clearing | Ferns of glass round a splinter from the sky, and moss that glows on the path to it. Wisps at night | `glass_dew_clearing` in `pockets.json` (`lod:glass_fern`, `lod:glow_moss` for any place) |
| The Bone-Loom | A hollow stump as large as a house, laced shut from the inside, with a light in it | `bone_loom_hollow` |
| The Charred Spur | The clan's saw pit, 60 m off the road. At night the husks or the wolves have it | `charred_spur`, `holders` |
| Things that cross | A stag beetle as large as a wagon, a sick pack of seven, or five husks in a line, on three days of ten | `great` |
| Trails | The cart with the false bottom (easy, buried), a boar's run (easy), the straight furrow of Crosscut (sharp), the dragged bride of Mother Damask (sharp), narrow heels by the sea (rare, buried) | `trails` |

Named ones: Crosscut (beetle, 15) and Mother Damask (moth-weaver, 17) at the end of their trails, Foreman Halfcord (14) now and then
in a feller's camp.

## How it was made

- Levels go by anchors: 9 on the road from Sylvaris, 11 where the forest roads meet, 15 in the south, 17 in the old wood by the sea.
- The region was `"alpha": false` and so had no small places at all. It has them now.
- A picture of a plant can become another plant: `glazed` in `game/src/pockets.rs` turns fern into glass and moss into light.

## Nobody has played it yet

- Whether it is too dark under the giants by day.
- Whether the beetle's toss reads in time, with its antlers so low.
