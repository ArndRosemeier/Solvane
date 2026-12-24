# The Grand Athenaeum

Follow the lamps between the Khaz-Dûrn and Kraghold gates in Cinderwick. The hall is 74 metres northwest of the Circle of Nations. The first stair starts to the right as you enter. At the desk, use Talk (default F) with Tivik. Pick a volume and then a painting in his dialogue. The matching book opens to that painting. Choose the volume again to return to its index. Leaving the streamed town resets the reading session.

The gallery and books share one ordered collection in [athenaeum.json](../../data/world/veridia/athenaeum.json). Each group of six starts beside the entrance axis, one floor above the previous group. Each `id` names a painting in [the collection](../../game/assets/props/athenaeum). Use a landscape JPEG, about 3:2, at most 512 pixels wide. Check the caption from the centre of its plaque at standing height. The oils are original ImageGen illustrations of the places in the collection. Tivik’s stories live in his [dialogue](../../data/world/veridia/quests.json). Keep his topic keys in sync with the lowercase painting titles.

## Camera tour

Run from the Solvane checkout with the usual graphics environment.

```sh
ENGINE_VERIFY=/tmp/athenaeum ENGINE_VERIFY_FRAMES=48 \
ENGINE_VERIFY_SHOTS=4,8,12,16,20,24,28,32,36,40,44 \
cargo run -p solvane_game --example athenaeum
```

This loads the Veridia plan and Cinderwick town batch in isolation, using the real meshes, materials, lights, animation and desk interaction. The terrain, portal effects, weather and player HUD are absent. Daylight is fixed. The exterior has open sky below the ground plane in this view.

| Frame | Check |
| --- | --- |
| 4 | Sightline from the Circle through the gates |
| 8 | Desk, stair and upper balcony visible on entry |
| 12 | Reflections and the curve of the upper gallery |
| 16, 20 | Tivik seated behind the desk, then the Solkara page in his middle book |
| 24, 36, 44 | Oil, frame and close reading of a plaque |
| 28, 32, 40 | View across the middle balcony, reverse walk and suspended orrery |
| 48 | Approach along the lamps |

The floors under the hall have [a page of their own](cellars/README.md).

The [concepts](concept/) set the scale and the [exterior paintover](reference/) guides the approach. For the physical route, run `cargo test -p solvane_game --lib -- athenaeum:: --include-ignored`. It drives the Engine controller in both directions and checks all three books.
