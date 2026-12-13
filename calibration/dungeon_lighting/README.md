# Dungeon lighting audit (issue #374)

Evidence only. No shader, exposure, content or shared calibration file was changed. Every
picture here is an existing capture; no new GPU run was made. Solvane at `e225543` (0.359),
Engine pinned at `68750ec` (the rev in `Cargo.toml`).

`compare.jpg` puts the captures side by side, each with a stop map (linear luminance against
18% grey). `sheet.py` rebuilds it from the files named below
(`python sheet.py out.jpg "<file>::<label>[::hud][::stop]|..." ...`).

![comparison](compare.jpg)

## Sources

| Id | Capture | Revision | Camera and route | Light |
| --- | --- | --- | --- | --- |
| A1 | `calibration/wonders/shots/game_grotto_pass1.webp` | Solvane 0.264, Engine 0.273 | game camera, `SOLVANE_DEMO=items SOLVANE_AT=654.5,353.0,-3139.6,90` (ooze grotto), verify frame 120, 960x540 | afternoon (HUD: Day 1), under rock: belt lantern lit, region grade, eye adaptation capped at +0.6 stops, two braziers, glow-jellies |
| A2 | `calibration/wonders/reference/po_game_jellies.webp` | Muse paint-over of A1 | same camera | target |
| B1 | `calibration/duskhollow_keep/creatures/frames/d16.png` | Solvane 0.358 (#375) | study scene `duskhollow_creatures`, `STUDY_DIST=16`, fixed eye looking +Z | hour 1.5, rain 0.9, two `Lamp::fire` braziers (6.0, 14 m) and a player torch `Lamp::fire` (6.0, 14 m) 0.45 m from the eye; no eye adaptation |
| B2 | `.../frames/d16_notorch.png` | same | same, `STUDY_TORCH=0` | braziers only |
| C1 | project files `dungeons/shots-v2/kennel.png` | Solvane 0.260, Engine 0.276 | calibration `gnollcrag`, view `kennel` | hour 15.5, eye adaptation +0.6, no belt lantern, no region grade, no region air |
| C2 | `calibration/gnollcrag/reference/po_kennel.webp` | Muse paint-over of the 0.093 frame | kennel view | target |
| C3, C4 | `calibration/wonders/shots/game_cistern_pass1.webp`, `game_shrine_pass1.webp` | as A1 | `SOLVANE_AT` cistern / shrine (systems in `wonders.md`) | as A1 |

Medians below are linear luminance with the HUD cropped from game frames (the middle 70% x 58%).

| Frame | Median | Darker than 1% | 5-95% range |
| --- | --- | --- | --- |
| A1 game grotto | 0.158 | 8% | 6.9 stops |
| A2 its paint-over | 0.002 | 83% | |
| Wonders targets (`po_engine_*`, `po_game_jellies`) | 0.004-0.005 | 64-72% | 9.4-10.4 stops |
| Gnollcrag targets (7 measured `po_*`) | 0.02-0.09 | 9-38% | 5.2-8.3 stops |
| Game frames A1, C3, C4 | 0.08-0.16 | 5-9% | 6.2-7.0 stops |
| Calibration C1 (kennel), hall | 0.0005, 0.0000 | 79%, 95% | |
| B1 torch / B2 braziers only, doorway with the patrol | 0.024 / 0.0026 | | contrast (std/mean) 0.55 / 2.8 |

## Observations (from the captures)

1. **In the game the caves are about 5 stops too bright for their targets.** A1 and its same-camera
   paint-over differ by 6 stops at the median. Every game frame of Gnollcrag puts the median between
   0.08 and 0.16 and leaves under 10% of the frame dark; every target leaves 9-83% dark. The Wonders
   need that dark: in A2 the jellies read because the room round them is near black, and in A1 they
   are pale shapes on an orange wall. The grotto without Wonders (`game_grotto_no_wonders.webp`)
   measures the same (0.150), so the Wonders are not what brightens it.
2. **The calibration scene is too dark, the game too bright, for the same caves.** C1 (no belt
   lantern, no region grade or air) sits 4-5 stops below the game frames and below its own target C2:
   rock between fires is black, which the targets do not want either. The two setups drifted apart, so
   calibration shots cannot be used to judge game lighting.
3. **A light near the eye veils the scene in rain.** B1 against B2: the torch lifts the doorway behind
   the gateway from 0.0026 to 0.024 and cuts its contrast five-fold, so the patrol at 16 m disappears.
   The stop map shows a bright disc in the lower middle and an even lift over the wet floor: lamplight
   scattered by the air (and the rain streaks) between the eye and the patrol, not exposure (the study
   has no eye adaptation).
4. **Readable controls.** B2: with the braziers alone the patrol, both gargoyles and the gateway read
   against near-black. C1: pools of light round each brazier with dark between, the exits as dark
   arches. C3: the daylit exit of the cistern reads at once because it is cool against warm, even
   with the cave too bright. C4: gnolls read as silhouettes against the lit wall, but the wall itself
   is glare.

## Mechanisms (from code at the pins above)

- **The belt lantern outshines the dungeon's own torches.** `game/src/lantern.rs`: 2.2 at 1 m,
  9 m reach, lit by itself under rock. Gnollcrag's torches (`data/looks/dungeons/gnollcrag_warrens.json`)
  are 1.5 and 7 m, braziers 2.6 and 8 m. Engine ranks lamps by intensity x range near the eye
  (`render/lights.rs` `build_frame`): lantern 19.8, torch 10.5, brazier 20.8. The follow camera keeps the
  lantern in every frame, so it lights every wall within 9 m of the player evenly: the opposite of the
  looks file's own note ("a torch lights about one tunnel width, so the rock between two torches stays
  dark").
- **Lamps light outdoor air under the land.** `render/pipeline.rs` `haze()`: haze and aerial
  perspective are scaled by `lit_air` (zero when both eye and point are under the land), but
  `air_light()` is added unscaled. Its density is the outdoor haze x 0.25 plus rain
  (`world_lamps.rs` `air_scatter`), so in a cave every lamp still glows in outdoor-strength haze. In
  Solvane `weather.rs` zeroes rain when sheltered but leaves the haze. Up to four lamps light the air,
  chosen by the same ranking as above; in Gnollcrag the lantern, at the eye, nearly always ranks among them (the Keep's 13-strength braziers can push it out).
- **A carried light glows in the air more than any fixed one.** The glow along a ray is about
  intensity x angle / h, h the ray's closest distance to the lamp. The study torch sits 0.45 m from
  the eye, so every ray passes close to it: estimated 40 against about 4 for a brazier 3 m off the ray.
  The game's belt lantern (2.2, about 4-5 m in front of the follow camera) gives an estimated 3-4
  away from the player and much more right round the player's hip. So B1 overstates what the game
  does today by roughly ten times, except near the player. This is an estimate from the shader's
  formula, not a measurement.
- **Dungeons take the outdoor grade.** `game/src/main.rs` `apply_grade` sets the region's daytime
  grade (Suncoast: exposure 0.77, contrast 1.6, fitted on sunlit land in the saturation work) under rock
  too, and `ROOFED_NIGHT_LIFT` lifts the night grade under any roof, dungeons included. The eye
  adaptation cap for dungeons (`eye_brighter_stops` 0.6) does hold: it is applied after the grade each
  frame.
- **The Keep's lights are on another scale.** `game/src/dungeon/keep.rs`: approach braziers 13 and
  12 m with shadows, sconces 7 and 5 m, tower lamp 20 and 9 m. That is about five times Gnollcrag's
  braziers and twice the study's `Lamp::fire` (6, 14 m). B1 and B2 therefore do not show the real
  courtyard. Recheck there, as Astra asked, before tuning the Keep.
- **Wonder glow against the lantern.** Vein and crystal glow is 0.35-0.9 (`data/wonders.json`). A
  pale wall (albedo about 0.35) under the lantern is about 0.77 / d²: the veins outshine it beyond
  about 1.5 m, so the lantern alone does not hide them. What hides them is the overall level (first
  observation). Neon's `suppress_braziers` (0.359) already takes braziers out of three Starter Hollow
  Wonder chambers; the lantern stays lit there. No Starter Hollow interior has been shot yet.

## Ranked fixes (before the runs; superseded below)

| Rank | Fix | Where | Evidence | Confirm with |
| --- | --- | --- | --- | --- |
| 1 | Make the belt lantern a near fill under rock: well below the torches (about 0.8-1.0 at 1 m, 4-5 m reach), so the dungeon's own fires make the pools. Better as data in the dungeon looks file (`lights.lantern`), so each dungeon can set it. | Solvane scene tuning (`lantern.rs`, looks data) | observation 1; ranking 19.8 vs 10.5 | A/B at A1's camera with the lantern off and dimmed |
| 2 | Give dungeons their own grade instead of the outdoor region grade, and leave the night lift out under rock. | Solvane scene tuning (`apply_grade`, looks data) | observations 1-2 | A/B at A1 with the grade neutral |
| 3 | Scale lamp air glow by `lit_air` under the land (or give caves their own air density, for example a local fog where smoke is wanted). | **Engine** (`pipeline.rs` `air_light`, a general fix) | code; the orange veil in A1, C3 | Engine before/after on `glow_cave` and A1 |
| 4 | Let a lamp say how much it lights the air (`Lamp::air(f32)`), and let carried lamps default low, so a torch at the eye does not veil the view in rain. Until then a carried light should hang low and away from the eye. | **Engine** for the field; Solvane for the value | observation 3 | B1 with the torch's air share 0 / 0.25 |
| 5 | Have calibration scenes take the game's light setup (lantern, grade, air) through one shared entry point, so calibration and game agree. | Solvane (calibration crates share a seam with `game`) | observation 2 | C1 and A1 matched within a stop |
| 6 | After 1-2, set the dungeon eye adaptation to a darker compensation (`EyeAdaptation::compensation`, already in Engine) only if the median is still above the targets (0.005-0.03). | Solvane scene tuning | targets' medians | A1 median against A2 |
| 7 | Keep exits cool against warm interiors; it already works (C3). Check the Keep's gateway the same way. | Solvane scene tuning | observation 4 | Keep courtyard run |

Engine dependencies are ranks 3 and 4. Everything else is Solvane scene tuning in data.


## Runs that test the causes (approved by Arnd 2026-12-13, Solvane 0.360 + `SOLVANE_LIGHT_AB`)

`ab.jpg` (frames in `runs/`), all cloud verify runs: 120 frames, 960x540, mute, own `SOLVANE_SAVES`. The
same frame each time, so only the switch differs (the `items` demo leaves a loot window and a slain
shaman in view). Grotto: `SOLVANE_DEMO=items SOLVANE_AT=654.5,353.0,-3139.6,90`, afternoon. Keep:
`SOLVANE_DEMO=items SOLVANE_AT=2150,1843,180 SOLVANE_HOUR=1.5 SOLVANE_CLOCK=stop SOLVANE_WEATHER=rain`
(the gate passage, facing the bars and the court; `,0` faces out). Run with
`python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 120 --width 960 --height 540`.
A run takes about 7 minutes and does not fit in the cloud's 15 GB without swap (16 GB swap file added).

Grotto, linear luminance, wall left of the player (no HUD) and the eye's opening:

| Switch | Wall median | Change | Eye |
| --- | --- | --- | --- |
| as is | 0.109 | | +0.57 |
| `nolantern` | 0.099 | -0.15 stop | +0.60 |
| `noairglow` | 0.111 | none | +0.60 |
| `neutralgrade` | 0.076 | -0.5 stop (highlights -1 stop) | +0.60 |
| all three | 0.068 | -0.7 stop | +0.60 |
| `dimfires` (fires 0.5x strength, 0.6x reach) | 0.047 | -1.2 stops, dark share 2% -> 10% | +0.60 |
| `darkeye` (dungeon eye compensation -1 stop) | 0.034 | -1.7 stops, dark share 14% | -0.40 |

Keep gate at night in rain: the belt lantern lights the passage walls 5 stops brighter (0.135 against
0.004). Without it the eye opens 0.9 stop further and the court beyond the bars gets brighter
(0.062 -> 0.096), its torches standing out; with it the near walls glare and the court sinks.

**What this changes.** In the cave the belt lantern and the air glow are not the cause: the eye makes up
for the lantern, and sheltered clear air has almost no glow. The levers are the dungeon's own fires (how
far they reach), the eye's opening and the grade. Outdoors at night the lantern is the cause: its light
on walls within a metre or two makes the eye stop down, so what lies beyond gets darker. The 0.360 grotto
is already darker than the 0.264 frames above (median 0.035 against 0.158 from a nearby camera, after the
re-carve and rock paint); the target is still 0.002-0.005 there.

## Ranked fixes after the runs

| Rank | Fix | Where | Measured |
| --- | --- | --- | --- |
| 1 | Shorter reach and less strength for dungeon fires (looks data, per dungeon), so the rock between fires falls dark. | Solvane data | -1.2 stops, dark share x5 |
| 2 | A darker eye in dungeons: a negative `compensation` beside `eye_brighter_stops` in the looks file. | Solvane data + a field | -1.7 stops |
| 3 | A dungeon grade of its own (lower highlights); no night lift under rock. | Solvane data | -0.5 stop |
| 4 | Belt lantern: keep it from lighting nearby walls so brightly at night outdoors (shorter reach or lower, or dim when other lights are near). In caves it barely matters. | Solvane data | outdoors 5 stops on near walls |
| 5 | Calibration scenes use the game's light setup through one shared entry point. | Solvane | |
| 6 | Engine: scale lamp air glow by `lit_air` under the land, and a per-lamp air share for carried lamps. Correct, but small in these frames (sheltered caves have little haze glow); matters in rain outdoors (#375 frame). | **Engine** | no change in the cave |
| 7 | Keep exits cool against warm. | Solvane | |

Combining 1-3 should land the grotto 3 or more stops darker, near the targets; that combined run is
the next step, with paint-over comparison, before any value is committed.

## What was not verified before the runs

- No A/B isolates each mechanism; the game frames combine lantern, grade, air and eye adaptation.
  Confirming needs approved runs (slow, GPU). One verify run per variant, about 8 minutes each on the
  cloud at 960x540, nothing else built meanwhile. A lantern switch does not exist yet
  (`SOLVANE_AIR=off` turns off the physical air only).
- The real Keep courtyard at night in rain, with the belt lantern, has not been shot.
- No Starter Hollow interior capture exists; their Wonder chambers are unmeasured.
- The glow estimates come from the shader formula, not from rendered frames.
