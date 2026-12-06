# Solvane, the game

The Engine program (crate `solvane_game`, binary `solvane`). Milestone M0 of
[`systems/ALPHA_PLAN.md`](../systems/ALPHA_PLAN.md): walk the generated Suncoast Downs patch as
the MetaHuman Lorenzo.

```bash
cargo run --release -p solvane_game
```

| Keys | |
| --- | --- |
| W / S, arrows | run forward, back up |
| A / D | turn (step aside while the right mouse button is held) |
| Q / E | step aside |
| Space | jump |
| R | auto-run |
| Shift (held) | walk |
| right mouse drag | turn and look up and down; both buttons run forward |
| left mouse drag | look around the player |
| mouse wheel | camera nearer or further |

`SOLVANE_HOUR=<0..24>` sets the time of day (default 16.5). `SOLVANE_DEMO=1` lets the demo bot
play (it always does in verify runs).

The player is Epic MetaHuman content, so it is **not in this repository**: it is read from the
private PrivateAssets repo (`metahuman/solvane/lorenzo.glb`), checked out next to this one or
wherever `PRIVATE_ASSETS` points. `SOLVANE_CHARACTER=celeste.glb` picks another file there.
Without it the game uses the Actors stand-in from `calibration/assets/`.

## How it is put together

One seam per concern (the plan's table):

| Module | Engine? | Does |
| --- | --- | --- |
| `intent` | no | `Intent`: everything a player does (keys, the bot, later co-op guests) |
| `host` | no | `Host::apply_intent` applies every intent; `move_order` asks Engine to move a player, `report_motion` is how Engine reports back; one event stream (`take_events`) |
| `view` | no | `view::hud`: the view model the HUD draws from (the UI reads, never writes) |
| `bot` | no | the demo bot: plays through intents on the 20 Hz rules tick |
| `land` | yes | an `Area` from `data/areas` on Engine's streamed world (shared with `calibration/patch`) |
| `hud` | yes | draws the view model with egui |
| `main.rs` | yes | the per-frame closure that wires them |

Movement speeds come from the rules (`combat.json` run_speed, `world.json` movement); place
names from the area data (`name` on biomes, POI recipes, landmarks and hand spots).

## Check it

```bash
cargo test -p solvane_game --lib
python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 1080 --width 1376 --height 768
```

The verify run lets the bot walk 66 m along the Valenport road, jump once and walk the last
metres; its checks: the player stays on the land, walks the route, leaves the ground, plays the
walk and jog clips and makes footsteps.

Concept views for the game camera are in `calibration/game/concept/`, the paint-over targets of
the game's own frames in `calibration/game/reference/`.
