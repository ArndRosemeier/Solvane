# Town cats: references

The cats of 0.095 (Engine 0.173 `engine::cats`, AssetGenerator `creature_house_cat`), second pass in 0.100 (Engine 0.177, four coats).

| File | What |
| --- | --- |
| `concept/c1_barrel_bench.webp` | Concept from the description alone (Meta Muse `meta/muse-image`, no input picture). Prompt: a tabby sitting on an oak barrel lid by a timber-framed house, another curled asleep on a sunny bench, cobbles, a stone well, split-rail fences, afternoon sun, grounded next-gen high fantasy, cats small in frame. |
| `shots/village_cat1_f480.png` | Engine `examples/village`, `VILLAGE_VIEW=cats VILLAGE_CAT=1 VILLAGE_CATS=<creature_house_cat.glb>`, frame 480 (the cat walking at the town's edge). |
| `shots/village_cat0_f30.png` | Same, `VILLAGE_CAT=0`, frame 30 (sitting behind a washing line). |
| `reference/village_cat1_f480_paintover.webp` | Paint-over of `shots/village_cat1_f480.png` (Muse, `--ref`): "repaint this same frame, same camera, keep every shape and the cat's pose and place", with chapter 05's grounded next-gen high fantasy direction. |

| `shots/pass1/oakhaven_cat<n>_f1199.jpg` | The game, 0.096 on the PC (RTX 5070): `SOLVANE_START=oakhaven SOLVANE_CAT=<n>`, frame 1199 of a verify run, shrunk to 1600 px. All four cats on the ground, none on a perch, two out in the meadow; small dark shapes in tall grass. |

What the first game shots showed, and what 0.100 does about it:
- No cat on a perch, two of three out in the open meadow: cats now start by their spots (two in five up on one, the rest within 5 m), and a wanderer over 10 m from every spot turns back. Posts are liked a twentieth as much as lids, rims and benches, and are only sat on.
- Cats read as small dark shapes in grass: four coats by share (`data/cats.json`): tabby, silver grey, ginger, black with a white bib.
- Still open: a soft black blot (the contact shadow) drawn on the grass blades in front of a cat; the run clip is slow for a dart (2 m/s); no slow blink (the model has no eyelids).
- `SOLVANE_CAT=perched[:n]` shoots the n-th nearest cat that is up on a spot; the report names its coat.

What the concept and paint-over teach (the first work list):
- The concept puts cats where people are: on barrel lids, benches and the well among the houses, not out in the meadow. Cats should start and wander nearer the town's middle (they start anywhere within 0.8 of the radius now).
- The paint-over's tabby is muted grey-brown with a white chest and paws; ours reads orange. A cooler recolour (`ag.py variant --recolour`) and a grey tabby coat would read as a house cat at game distance.
- A soft contact shadow under the cat grounds it; ours floats a little on bright grass.
- The village example's grass is the plain ground; in Solvane the cats walk the real streamed grass, which hides paws: check `SOLVANE_CAT` shots in the game.
