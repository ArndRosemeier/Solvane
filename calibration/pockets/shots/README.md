# Calibration Shots — Veridia Micro-Recipes (`Pockets`)

Captured via `calibration/continent` (`CONT_VIEW=pocket_tour CONT_POCKET=<id> CONT_HOUR=15.5`) at full calibration resolution (`1376×768`, `Quality::High`) using the exact live-game `Continent::with_pockets`, `LandLoader::with_pockets` (background `PocketAssets::prepare_with_looks`), and `PocketWorld` path.

Every pocket has:
- **Hero shot** (`<id>.png`): establishing rim/approach camera framing the foreground human-scale anchor and full centerpiece.
- **Two player-eye-height everyday views** (`<id>_everyday1.png`, `<id>_everyday2.png`, `2.5 m` above ground): verifying close-up PBR materials, grounding, and sightlines from ground walks.
- **Before/After + Paint-Over Comparison Contact Sheet** (`<id>_sheet.png`): Row 1 = `Before (0.203)` (or Step 0 Concept where 0.203 had no shot) | `Final Hero` | `Paint-Over Reference` (`../reference/<id>_paintover.jpg`); Row 2 = `Everyday 1` | `Everyday 2`.

## Shots & Pass 2 Polish Inspection Findings

| Sheet / Hero | Pocket | Coordinates (`[x, z]`) | Region | Overhaul & Pass 2 Visual Polish |
| :--- | :--- | :--- | :--- | :--- |
| `crown_scar_sheet.png` / `crown_scar.png` | **The Crown-Scar** (`crown_scar`) | `[-1150.0, -1450.0]` | Pineward March highland border | Dedicated `scorched_earth` PBR ground (removed bright chalk GPU pebbles from scorched soil/lakebed), real Engine `Water` crater lake with ripples & pine reflections, sharp cool lunar-silver `RockShape::Spire` shard (`emission 0.16`, zero white clipping), orbiting fractured rock chunks, radially felled Engine `log_model` pines, and foreground `prop_timber_warning_post.glb`. |
| `steaming_terraces_sheet.png` / `steaming_terraces.png` | **Ochre Springs** (`steaming_terraces`) | `[2650.0, -2250.0]` | Red Crags foothills | Replaced 0.203 cobblestones & flat basins with dedicated `travertine` PBR ground, watertight sculpted basins filled with real Engine `Water`, pale cream & warm rust-ochre travertine rock shelves (neutral white vertex color before layer apply), rising white steam plumes, Engine `fern_model` & `reed_model` cattails, deeply grounded Red Crags slope boulders, and foreground `prop_plank_footbridge.glb`, `prop_stone_cairn.glb`, & `prop_waypost_lantern.glb`. |
| `pale_rot_grove_sheet.png` / `pale_rot_grove.png` | **The Pale-Rot Hollow** (`pale_rot_grove`) | `[-420.0, -2620.0]` | Pineward March | Dedicated `moss_hollow` PBR ground with GPU mushrooms & twigs, real Engine `Water` hollow pool, true chalk-bleached silver-grey furrowed pine deadwood snags contrasting against dark living pines, amber & violet `prop_shelf_fungi.glb` mounted flush on tapered bark, mathematically anchored broken snag limbs, mossy Engine boulders & ferns sheltering low-lux teal/amber root hollows, and `prop_cart.glb` seated clear of deadfall. |
| `updraft_monoliths_sheet.png` / `updraft_monoliths.png` | **The Sheared Ring** (`updraft_monoliths`) | `[820.0, 420.0]` | Suncoast Downs / Amber ridge | Textured Age II Silver Concord limestone circular terrace (`concord_ashlar` with solid capped stair ends + `masonry_box` `concord_block` stairs/piers + concentric `flagstone` rings, restrained crevice moss `0.08–0.10`), 8 QA-green fluted `prop_concord_column_base.glb` columns + hovering `prop_concord_column_drum.glb` drums, hairline silver-cobalt `FxLine` glints aligned to the exact `.glb` diagonal bevel plane, and `prop_waypost_lantern.glb` seated flush on the pier. |
| `glass_orchard_sheet.png` / `glass_orchard.png` | **The Star-Glass Thicket** (`glass_orchard`) | `[3420.0, -1120.0]` | Eastern Bloodsteppe badlands | Dedicated mud-cracked `alkali_crust` PBR pan with GPU desert pebbles, side-lit NW hero vantage framing red-sandstone `prop_stone_cairn.glb` against distant Bloodsteppe mesas, 5 real Engine `Acacia` & `Juniper` trees vitrified into glossy smoky silver-amethyst volcanic glass (trunks + canopies, zero neon), and 20 outward-tilted glossy obsidian-dark fulgurite `Spire` root clusters. |
| `wildfire_scar_sheet.png` / `wildfire_scar.png` | **The Cinder Swath** (`wildfire_scar`) | `[-1050.0, -2100.0]` | Pineward March ridge | Dedicated `wildfire_ash` charred-soil & wood-ash PBR clearing with GPU twigs, downhill ridge hero framing charred `prop_timber_warning_post.glb` & granite boulder, 12 standing charcoal-grey pine snags (bark grain readable, zero crushed black, zero floating limbs) + fallen charred logs, and lush pioneer magenta-pink fireweed & golden meadow tufts along both sunlit margins. |

## Reproducing

```bash
# Single-startup 3-view tour (hero + 2 everyday 2.5 m eye views)
# Use default CONT_HERO_FRAMES=115 CONT_WALK_FRAMES=20 on a real GPU, or
# CONT_HERO_FRAMES=12..14 CONT_WALK_FRAMES=4..5 under software Vulkan (llvmpipe).
CARGO_BUILD_JOBS=1 SOLVANE_MUTE=1 CONT_VIEW=pocket_tour CONT_POCKET=<id> CONT_HOUR=15.5 \
  python3 /home/antigravity/ArndRosemeier/Engine/tools/verify.py continent \
  --manifest-path Cargo.toml --width 1376 --height 768 --frames 155 --shots 115,135
```
