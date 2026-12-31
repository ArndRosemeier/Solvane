# The Sundered Fjord made wild: concept views

Drawn from the description alone before anything was built (model `meta/muse-image-2`, 16:9, no input picture). Every prompt began:

> Third-person fantasy role-playing game screenshot, realistic, camera 2 m above the ground. A cold northern fjord: snow, dark granite, black sea water with drifting ice, a few wind-bent spruces, low sun, high contrast, no text, no interface.

| Picture | The rest of its prompt | What it teaches |
| --- | --- | --- |
| `sitting` | eleven boulder-trolls in a half circle facing the water; one breathes and has no snow on its back | The row reads as rocks first. White backs against dark sides; the one dark back is the only thing that is wrong. All look one way, to the water |
| `rises` | dusk, a troll gets up before a traveller with a lantern | It is twice as high standing as sitting. Snow falls off, the breath is the first thing that moves |
| `whale` | a stranded bowhead, half whole, half a hall of ribs, a white bear inside, gulls | The ribs are a room with a way in. Dark skin and pale bone, so both halves read from the top of the way down |
| `boat` | a longboat frozen upright in blue ice, a bowl and a candle, northern lights, a far fire on a point | The ice is the only blue thing, the candle the only warm one. The village's fire is always somewhere in the picture |

The models were made from pictures of single objects by the same image model, turned into shapes with fal and reduced in AssetGenerator
(`creature_stone_sitter`, `prop_stranded_whale`, `prop_iced_longboat`). The dead stones are the troll itself, held in its sitting clip
(`tools/creatures/still_figure.py`).

`shots/` holds the game's own frames of the same three places (picture tool `continent`, by day), for comparison with the concepts.
What still differs: the boat's candle and the village's fire only show by night, and the snow on the dead trolls is thinner than painted.
