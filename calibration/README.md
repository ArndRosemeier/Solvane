# Calibration scenes

A calibration scene rebuilds one concept plate from `world_bible/art/` in Engine, from the same
camera, so the plate and an Engine screenshot can be put side by side. The difference is the gap
list: what Solvane's art direction asks for that Engine cannot draw yet. Each gap becomes a general
Engine feature; then the scene is shot again.

These scenes are measuring tools, not game content: blockout shapes, stand-in characters and
Engine's own generated textures.

| Scene | Plate | What it tests |
| --- | --- | --- |
| `plate07` | `07_torchlit_dungeon_delve.jpg` | night, rain, wet stone, torch and cold lamps with shadows, the Pale Crown, fog |

## Run

```bash
cargo run --release -p plate07
```

## Screenshot (verify run)

Engine's verify mode runs a fixed number of frames on a fixed time step and writes
`screenshot.png` and `report.json` into the folder `ENGINE_VERIFY` names:

```bash
cargo build --release -p plate07
ENGINE_VERIFY=target/verify/plate07 ENGINE_VERIFY_FRAMES=120 \
  target/release/plate07
```

On Windows PowerShell:

```powershell
cargo build --release -p plate07
$env:ENGINE_VERIFY="target/verify/plate07"; $env:ENGINE_VERIFY_FRAMES="120"
.\target\release\plate07.exe
```

The window is 1376 x 768, the plates' size.
