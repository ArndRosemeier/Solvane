# Cinderwick in Engine

[Mill](mill.png) · [Loft](loft.png) · [Deck](deck.png) · [Keel](keel.png)

The calibration example uses the [dungeon carve](../../../data/dungeons/cinderwick_under_vaults.json), the [camera positions](../../../data/looks/dungeons/cinderwick_under_vaults.json) and the game’s scenery, lamps, water and moving wheels. It isolates the interior under a solid roof with a basalt surface. It leaves out world streaming, combat, characters and the HUD.

From the root of Solvane on a Linux host with Vulkan and Xvfb, run

```sh
cargo build --locked -p solvane_game --example cinderwick
mkdir -p /tmp/cinderwick
SOLVANE_MUTE=1 ENGINE_VERIFY=/tmp/cinderwick ENGINE_WIDTH=1280 ENGINE_HEIGHT=720 \
  ENGINE_VERIFY_FRAMES=24 ENGINE_VERIFY_SHOTS=5,11,17,23 \
  xvfb-run -a "${CARGO_TARGET_DIR:-target}/debug/examples/cinderwick"
```

Frames 5, 11, 17 and 23 show the mill, loft, keel and deck respectively. The [first pass and paint-over](../reference/README.md) use the loft camera. The [walk notes](../../../docs/dungeons/cinderwick.md) include both entrances and the return route.
