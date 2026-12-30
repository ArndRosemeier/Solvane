# Solvane, the game

The Engine program (crate `solvane_game`, binary `solvane`). Milestones M0 and M1 of
[`systems/ALPHA_PLAN.md`](../systems/ALPHA_PLAN.md): walk the generated Suncoast Downs patch as
the MetaHuman Lorenzo, a level 10 paladin, and fight the Redjaw gnolls camped north of the road.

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
| Tab | target the nearest foe in front (again: the next one) |
| left click | target the unit under the cursor (its body or its name) |
| 1 .. 0 | the abilities on the arc (or click them) |
| ` (backtick) | auto-attack on and off |
| Escape | clear the target |
| G | the Gate's list of places to test (with GM powers on: game menu, or `SOLVANE_GM=1`) |

`SOLVANE_HOUR=<0..24>` sets the time of day (default 16.5). `SOLVANE_DEMO=1` lets the demo bot
play (it always does in verify runs). `SOLVANE_NUMBERS=off` hides the damage and healing numbers
(on by default, `data/ui.json`); `SOLVANE_CLIPS=off` skips the combat clips.

The player and the peoples are Epic MetaHuman content in `assets/metahuman/`, marked with their
licence; the combat clips are Mixamo mocap in `assets/mixamo/clips.pack`, encrypted because
Adobe's terms forbid handing them out as files (see `systems/ASSETS.md`). The game does not
start while any of them is missing; there are no stand-ins. `SOLVANE_CLIPS=off` (test runs only)
leaves the clips out on purpose. The clips are baked onto the MetaHuman at start (`clipbake`, a fraction of a second); which clip plays for what is
`data/looks/clips.json`.

## How it is put together

One seam per concern (the plan's table):

| Module | Engine? | Does |
| --- | --- | --- |
| `intent` | no | `Intent`: everything a player does (keys, the bot, later co-op guests) |
| `host` | no | `Host::apply_intent` applies every intent; `move_order` asks Engine to move a player, `report_motion` is how Engine reports back; one event stream (`take_events`) |
| `view` | no | `view::hud`: the view model the HUD draws from (the UI reads, never writes) |
| `bot` | no | the demo bots: `DemoBot` walks a route, `FightBot` pulls a camp's foe and kills it, through intents on the 20 Hz rules tick |
| `encounters` | no | where mobs stand (`data/encounters/<place>.json`, one file per place; small caves by theme in `data/encounters.json`) and how creatures look (`data/looks/creatures.json`) |
| `space` | no | the fight's space on the land: 3D distance, sight over the hills |
| `nav` | no | the walk map: ground blocked by the solid pieces, paths around them (mobs chase and go home on it) |
| `fx` | no* | the stage: impacts shown when the blow lands (swing clip, spell flight at 25 m/s); `fx::on_event`, the seam for spell effects |
| `clips`, `clipbake` | no / yes | which clip for what; library clips baked onto the Engine model |
| `bodies` | yes | the player's and the creatures' models and animation graphs |
| `land` | yes | an `Area` from `data/areas` on Engine's streamed world (shared with `calibration/patch`) |
| `hud`, `combat_hud` | yes | the compass and place names (egui); the fighting HUD on the moon-glass `UiSkin` (`ui/`) |
| `main.rs` | yes | the per-frame closure that wires them |

The host runs one `rules::Fight` in 3D: mobs notice players by `ai.json` aggro radius, pull
their camp, chase, leash home and respawn; the player's abilities are `Intent::UseAbility` and
the fight never moves or decides for a player. Its event stream (`FightEvent`: swings, hits,
casts, statuses, deaths) drives the clips, the log, sounds and effects.

Movement speeds come from the rules (`combat.json` run_speed, `world.json` movement); place
names from the area data (`name` on biomes, POI recipes, landmarks and hand spots).

## Check it

```bash
cargo test -p solvane_game --lib
python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 2700 --width 1376 --height 768
```

The verify run lets the bot walk from the start around the field walls towards the Redjaw
lookout, jump once on the way, target the scout, pull it with Flash of Dawn and fight it with
auto-attack and Sun-Lance Smite (healing below half health) until it dies, about 45 s of play.
Its checks: the player stays on the land, mobs stand on it, the walk and run clips play, the
opener pulled, blows landed, the gnoll attacked and died on screen, the player swung from a
fighting stance and lived, the combat log has lines. On the cloud's software renderer the run
takes about an hour; 900 frames cover the walk and the pull.

Concept views for the game camera are in `calibration/game/concept/`, the paint-over targets of
the game's own frames in `calibration/game/reference/`.
