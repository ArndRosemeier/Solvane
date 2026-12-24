# The dark galleries under the Grand Athenaeum

Four round floors of eight bays, one picture and one plaque for each of the 32 dungeons, the most
dangerous at the bottom. What hangs where, and what the plaques tell, is in
[athenaeum_cellars.json](../../../data/world/veridia/athenaeum_cellars.json); the pictures are in
[props/athenaeum/cellars](../../../game/assets/props/athenaeum/cellars) (512 pixels wide), their
prompts and model in [pictures.json](pictures.json).

## Look at them

```sh
ATHENAEUM_VIEW=cellars ENGINE_VERIFY=/tmp/cellars ENGINE_VERIFY_FRAMES=44 \
ENGINE_VERIFY_SHOTS=4,8,12,16,20,24,28,32,36,40,44 \
cargo run --release -p solvane_game --example athenaeum
```

On foot: `cargo test -p solvane_game --lib -- down_to_the_last_dark --include-ignored`. Every
doorway of the dungeonometer on the real land:
`cargo test -p solvane_game --lib -- every_picture_opens --include-ignored`.

The last picture, whose snow has come out of it (`game/src/towns/landmarks/athenaeum/seep.rs`):
from the walk, from close by, and twice while it blows because the needles were set.

```sh
ATHENAEUM_VIEW=seep ENGINE_VERIFY=/tmp/seep ENGINE_VERIFY_FRAMES=240 \
ENGINE_VERIFY_SHOTS=40,80,150,240 cargo run --release -p solvane_game --example athenaeum
```

## Concepts

[ring](concept/ring.jpg) and [deep](concept/deep.jpg) were drawn from the description alone
(Muse, `meta/muse-image-2`). They teach:

- dark basalt in broken courses, with buttresses bound in bronze and stone arches from pier to rail
- big oils in heavy bronze frames, each with its own brass lamp over it and a plaque beside it
- an open well with a brass rail, a long pendulum down its middle over a brass dial
- dark flagstones with thin brass lines, worn along the walk
- things a historian leaves lying: crates of rolled maps, a ladder, lanterns, benches
- pools of warm lamplight against a cool, dim shade

[seep](concept/seep.jpg) is the last picture leaking (Muse again, from the description and the oil
itself; prompt: the picture of the Sky-Roost in its bronze frame on the basalt wall, and what it
shows has come out into the gallery). It teaches: one drift, deepest left of the middle and thin
over the flagstones; ice only where the picture has ice, on the right; the gold in one spill from
the lower left corner; warm lamplight on the snow, cold blue in the ice.
