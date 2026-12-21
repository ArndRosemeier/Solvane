# A walk through Shattered Fang

[Concept](concept/README.md) · [Gate paint-over](reference/README.md) · [Walkthrough](../../docs/dungeons/shattered-fang.md)

The six views use the game's dungeon survey, carve, lights, water, props and moving material. The example isolates the temple on a basalt surface with a plain sky. It omits the surrounding landscape, weather, creatures and player. For the approach across the island or a combat check, visit the Third Fire Star-Circle in the game.

| View | What to check |
| --- | --- |
| [Serpent gate](shots/gate.png) | Follow the bronze inlay between the fangs. The amber slits sit under projecting brows. Two broken wings of stairs step back from the entrance. |
| [Siphon vault](shots/vault.png) | Look for the light between the wheel spokes and the scale pattern reflected in the pool. |
| [East climb](shots/climb.png) | The two channels run uphill. The clear lane up the middle leads straight to the rift. |
| [Rift-Altar](shots/rift.png) | Broken stone hangs in the current. Fallen rubble surrounds the altar. |
| [Hall of Shed Scales](shots/scales.png) | The chains on the raised altars lead down into the water. |
| [North descent](shots/return.png) | Trace the steps back across the tiers to the rim. |

From the repository root on Linux with the game assets present, run

```sh
cargo build --locked -p solvane_game --example shattered_fang
mkdir -p /tmp/fang
SOLVANE_MUTE=1 ENGINE_VERIFY=/tmp/fang ENGINE_WIDTH=1280 ENGINE_HEIGHT=720 \
  ENGINE_VERIFY_FRAMES=36 ENGINE_VERIFY_SHOTS=5,11,17,23,29,35 \
  xvfb-run -a "${CARGO_TARGET_DIR:-target}/debug/examples/shattered_fang"
```

The camera order lives in [the example](../../game/examples/shattered_fang.rs). Adjust the [view positions](../../data/looks/dungeons/ziggurat_of_the_shattered_fang.json) to inspect another angle. Each camera holds for six frames. The animation phase depends on frame time.

Compared with the first gate, the revised masonry carries more colour variation, tarnish and plant growth. The painted reference still has finer tooth fractures and heavier growth below the ledges. Judge the silhouette against the volcanic slopes in the live world before changing its proportions.

The high reverse view reveals long, bare treads between the green coping stones. Inspect them on the island, especially beside the north descent. Keep both channels and the playable stair clear if adding broken courses, debris or vegetation.
