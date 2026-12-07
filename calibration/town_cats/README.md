# Town cats: references

The cats of 0.095 (Engine 0.173 `engine::cats`, AssetGenerator `creature_house_cat`), second pass in 0.100 (Engine 0.177, four coats).

| File | What |
| --- | --- |
| `concept/c1_barrel_bench.webp` | Concept from the description alone (Meta Muse `meta/muse-image`, no input picture). Prompt: a tabby sitting on an oak barrel lid by a timber-framed house, another curled asleep on a sunny bench, cobbles, a stone well, split-rail fences, afternoon sun, grounded next-gen high fantasy, cats small in frame. |
| `shots/village_cat1_f480.png` | Engine `examples/village`, `VILLAGE_VIEW=cats VILLAGE_CAT=1 VILLAGE_CATS=<creature_house_cat.glb>`, frame 480 (the cat walking at the town's edge). |
| `shots/village_cat0_f30.png` | Same, `VILLAGE_CAT=0`, frame 30 (sitting behind a washing line). |
| `reference/village_cat1_f480_paintover.webp` | Paint-over of `shots/village_cat1_f480.png` (Muse, `--ref`): "repaint this same frame, same camera, keep every shape and the cat's pose and place", with chapter 05's grounded next-gen high fantasy direction. |

| `shots/pass1/oakhaven_cat<n>_f1199.jpg` | The game, 0.096 on the PC (RTX 5070): `SOLVANE_START=oakhaven SOLVANE_CAT=<n>`, frame 1199 of a verify run, shrunk to 1600 px. All four cats on the ground, none on a perch, two out in the meadow; small dark shapes in tall grass. |
| `shots/pass2/oakhaven_<perched0\|perched1\|cat0>_f<300\|600\|899>.jpg` | The game, 0.102 on the PC (RTX 5070): `SOLVANE_START=oakhaven SOLVANE_CAT=perched`, `perched:1` and `0`, frames 300, 600 and 899, shrunk to 1600 px. A ginger loafing on a bench, a ginger sitting on a fence post; both down again by frame 899. |
| `shots/pass3/oakhaven_<perched0\|perched1\|cat1>_f<700\|1000\|1499>.jpg` | The game, 0.108's code on the PC (RTX 5070): `SOLVANE_CAT=perched`, `perched:1` and `1`, 1500 frames. A black cat on a bench in the square, a tabby on a fence post, a ginger standing and then stalking on the cobbles. |

What the first game shots showed, and what 0.100 does about it:
- No cat on a perch, two of three out in the open meadow: cats now start by their spots (two in five up on one, the rest within 5 m), and a wanderer over 10 m from every spot turns back. Posts are liked a twentieth as much as lids, rims and benches, and are only sat on.
- Cats read as small dark shapes in grass: four coats by share (`data/cats.json`): tabby, silver grey, ginger, black with a white bib.
- Still open: a soft black blot (the contact shadow) drawn on the grass blades in front of a cat; the run clip is slow for a dart (2 m/s); no slow blink (the model has no eyelids).
- `SOLVANE_CAT=perched[:n]` shoots the n-th nearest cat that is up on a spot; the report names its coat.

What the second game shots (0.102) showed, and what 0.108 does about it:
- Cats are up on things and among the houses: a bench and a fence post in three runs. No barrel lid or well rim came into a shot.
- Both perched cats were down within 15 s of the game's start, so a walk through town met few of them up: a cat that starts on a perch now holds it far longer (a sleeper 40 to 120 s, a loaf 30 to 90 s, a sit 20 to 60 s), and settles again more often than it leaves.
- All four cats of the run were ginger and grey (two each): coats are now dealt so a town's cats differ (four cats, four coats).
- The ginger reads clearly, also in shade. No shot had a cat in tall grass, so the black blot is still unjudged.
- From the side the loaf (front legs out, hind legs back) reads as a leap frozen in the air; a cat sitting on a fence post has its front paws in the air ahead of the post. Both are the clips' poses, open for a third pass (a tucked loaf; a narrower sit for posts).
- The game on main stopped with "no free ground for a cat" when a walk reached a second town (Engine 0.177 looked for a start only beside one spot): Engine 0.182 looks wider and leaves a cat out where a town has no dry open ground, and the slow test `every_town_on_the_map_takes_its_cats` plants every town of the map.

What the third game shots (0.108) showed:
- Four cats, four coats (`cat coats`: black ginger grey tabby). Both perched cats were still up at 26 s, the end of the run (`shot cat @NNs`).
- The black cat reads as a clear shape against pale cobbles and loses its body's detail against the dark bench; tabby and ginger read well on grass and stone. No grey cat came into a shot.
- The tabby sits on its post with all four paws on it. The black cat is on its feet with its back raised at frame 1499 while its activity still says sitting (the get-up before it leaves).
- A walk from Oakhaven to Brambleford (`SOLVANE_DEMO=1`, 10000 frames) passes with 12 cats; before 0.108 the game stopped there.
- Still unseen: a cat on a barrel lid or a well rim, and a cat in tall grass (the black blot).
- Letting a town's cats loose cost the main thread 20 ms at Oakhaven and 130 ms at Valenport (finding the fence posts): since 0.109 the places are found with the town's plan, and the frame that lets the cats loose spends under 1 ms on it.

What the concept and paint-over teach (the first work list):
- The concept puts cats where people are: on barrel lids, benches and the well among the houses, not out in the meadow. Cats should start and wander nearer the town's middle (they start anywhere within 0.8 of the radius now).
- The paint-over's tabby is muted grey-brown with a white chest and paws; ours reads orange. A cooler recolour (`ag.py variant --recolour`) and a grey tabby coat would read as a house cat at game distance.
- A soft contact shadow under the cat grounds it; ours floats a little on bright grass.
- The village example's grass is the plain ground; in Solvane the cats walk the real streamed grass, which hides paws: check `SOLVANE_CAT` shots in the game.
