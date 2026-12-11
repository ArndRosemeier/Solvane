# Calibration Shots — Veridia Micro-Recipes (`Pockets`)

Captured via `calibration/continent` (`CONT_VIEW=pocket_tour CONT_POCKET=<id> CONT_HOUR=15.5`) at full calibration resolution (`1376×768`, `Quality::High`) using the exact live-game `Continent::with_pockets`, `LandLoader::with_pockets` (background `PocketAssets::prepare_with_looks`), `WaterTint::follow_with_override`, and `PocketWorld` path.

Every pocket has:
- **Hero shot** (`<id>.png`): establishing rim/approach camera framing the foreground human-scale anchor and full centerpiece.
- **Two player-eye-height everyday views** (`<id>_everyday1.png`, `<id>_everyday2.png`, `2.5 m` above ground): verifying close-up PBR materials, grounding, and sightlines from ground walks.
- **Before/After + Paint-Over Comparison Contact Sheet** (`<id>_sheet.png`): Row 1 = `Before (0.249)` | `After Hero (1376×768, 15:30)` | `Fresh Paint-Over Reference` (`../reference/<id>_paintover.jpg`); Row 2 = `Everyday 1 (2.5 m)` | `Everyday 2 (2.5 m)` | `Step-0 Concept Target` (`../concept/<id>.jpg`).

## Issue #191 Part 2 — Story Pockets Overhaul & Independent Visual Critic Sign-Off (6/6 PASS)

| Sheet / Hero | Pocket | Coordinates (`[x, z]`) | Region | Overhaul & Independent Critic Verification |
| :--- | :--- | :--- | :--- | :--- |
| `glass_orchard_sheet.png` / `glass_orchard.png` | **The Star-Glass Thicket** (`glass_orchard`) | `[3420.0, -1120.0]` | Eastern Bloodsteppe badlands | **PASS (Hero + E1 + E2).** Replaced lavender puffball trees with bare gnarled sun-bleached smoky-silver `Acacia`/`Juniper` snags (`tree_model_decayed`, `Decay::dead()`); replaced matte black tyre capsules with faceted smoky-amethyst `prop_star_glass_cluster.glb` clusters; excluded `alkali_crust` from pale GPU pebbles (zero yellow dots) and raised `alkali_crust` `tile_m` to `8.0 m` with organic FBM rim blending; seated weathered `prop_stone_cairn.glb` on red-sandstone rim slabs. |
| `wildfire_scar_sheet.png` / `wildfire_scar.png` | **The Cinder Swath** (`wildfire_scar`) | `[-1050.0, -2100.0]` | Pineward March ridge | **PASS (Hero + E1 + E2).** Replaced uniform black sticks with Engine 0.267 `Decay::char_m` standing charred snags and obstacle/curvature-checked cross-slope `deadwood_model_charred` logs & stumps; deleted all red/pink blob shrubs in favor of subtle low margin ferns & meadow/fireweed sprigs; broke up periodic ash tiling with 6.8 m `wildfire_ash` + multi-scale FBM blend across `scorched_earth`, `wildfire_ash`, and `ash_floor`. |
| `updraft_monoliths_sheet.png` / `updraft_monoliths.png` | **The Sheared Ring** (`updraft_monoliths`) | `[820.0, 420.0]` | Suncoast Downs / Amber ridge | **PASS (Hero + E1 + E2).** Upgraded hovering segments to deep-fluted chipped mossy `prop_concord_column_drum.glb` at matching shaft diameter (removed halo rings); replaced flat painted rings with individual 3D `concord_ashlar` cut-stone blocks with recessed joints on both the 3-tier amphitheatre and concentric court rings; replaced `Growth::moss` blotch decals with real 3D `LedgeGrowth` joint grass tufts; refined Hero & E2 framing for clean sky/horizon silhouettes with zero SSR drum ghosts. |
| `pale_rot_grove_sheet.png` / `pale_rot_grove.png` | **The Pale-Rot Hollow** (`pale_rot_grove`) | `[-420.0, -2620.0]` | Pineward March | **PASS (Hero + E1 + E2).** Replaced clean white poles with gnarled Oak/Birch `tree_model_decayed` snags draped in olive-grey moss beards & lichen plus Fen `deadwood_model_mossy` logs/stumps and flush `prop_shelf_fungi.glb`; added murky dark-brown still peat water (`pale_rot_grove` in `data/looks/light.json` via `PocketPlan::water_tint_at`); muted angular granite boulder moss; sheltered teal & amber fungal alcoves cleanly; swapped untextured `prop_cart.glb` for textured 2.9 MB `prop_forester_cart.glb`. |
| `crown_scar_sheet.png` / `crown_scar.png` | **The Crown-Scar** (`crown_scar`) | `[-1150.0, -1450.0]` | Pineward March highland border | **PASS (Hero + E1 + E2).** Replaced smooth central spire blob with razor-sharp flat-faceted 5.56 m lunar-silver `prop_crown_shard.glb` (explicit mineral PBR override bypassing Engine's `"crown"` foliage heuristic, cool slate tint & softened lamp for zero white clipping); replaced smooth rim lumps and orbiting stones with angular jointed `granite` `RockShape::Block`/`Slab` stonework around the reflective deep teal crater lake. |
| `steaming_terraces_sheet.png` / `steaming_terraces.png` | **Ochre Springs** (`steaming_terraces`) | `[2650.0, -2250.0]` | Red Crags foothills | **PASS (Hero + E1 + E2).** Replaced flat circular disc terrace steps with organically overlapping crusted `travertine` `RockShape::Slab`/`Boulder` rim lips & warm rust-ochre spillover aprons flush around scalloped turquoise Engine `Water` pools, backed by angular red-crag outcrops, ferns/reeds, steam, timber footbridge, cairn, and lantern. |

## Reproducing

```bash
# Single-startup 3-view tour (hero + 2 everyday 2.5 m eye views)
# Use default CONT_HERO_FRAMES=115 CONT_WALK_FRAMES=20 on a real GPU, or
# CONT_HERO_FRAMES=10..12 CONT_WALK_FRAMES=3..4 (52/5 for updraft_monoliths) under llvmpipe.
CARGO_BUILD_JOBS=1 SOLVANE_MUTE=1 CONT_VIEW=pocket_tour CONT_POCKET=<id> CONT_HOUR=15.5 \
  python3 /home/antigravity/ArndRosemeier/Engine/tools/verify.py continent \
  --manifest-path Cargo.toml --width 1376 --height 768 --frames 155 --shots 115,135
```
