# Prop models

Things that stand in the world and never move: the dressing of dungeons and camps
(`data/looks/dungeons/<id>.json`, `dressing.props`, says which file is which prop). Feet at
the origin, front +z, metres.

They are this project's own: each is built by AssetGenerator
(`python tools/ag.py generate <id>`, spec `assets/specs/<id>.json`, a `prop.assembly` of
turned, cut and bent parts with procedural materials). No outside asset or licence is in them.

Town statues use a separate [actor bake](../../../tools/statues/README.md)
and the source actors’ asset terms. The two founders in `statues/` face local
-Z to match the town stonework workshop. The five `imperial_*` figures (a legate,
a consul and a matron, two of them with a broken arm; `tools/statues/valenport.json`) stand on
Valenport's triumphal arch and its lone columns. (`braids.glb` lost two loose buckles that hung
beside its shoulders: take them out again after a new bake.)

| Folder | Files | From |
| --- | --- | --- |
| `dungeon/prop_boat_jolly` | a clinker rowing boat | AssetGenerator `prop_boat_jolly`, built 2026-12-23 for the Undercroft's wharf |
| `gnoll/` | `banner`, `brazier`, `cage`, `palisade`, `scaffold`, `throne`, `torch`, `totem`, `tunnel_frame`, `vat` | AssetGenerator `prop_gnoll_<name>` (written by `/mnt/project-files/gnollcrag/props/specs.py`), built 2026-12-07 |
| `pockets/` | `plant_fireweed_drift`, `plant_meadow_wildflowers`, `prop_barrel`, `prop_bone_pile`, `prop_camp_banner`, `prop_campfire_ring`, `prop_charred_log_split`, `prop_concord_column_base`, `prop_concord_column_drum`, `prop_concord_milestone`, `prop_crate`, `prop_crown_shard`, `prop_crypt_lantern`, `prop_den_mouth`, `prop_drake_nest`, `prop_fallen_giant_trunk`, `prop_forester_cart`, `prop_plank_footbridge`, `prop_rag_stake`, `prop_roost_nest`, `prop_root_plate`, `prop_shelf_fungi`, `prop_spider_cocoon`, `prop_spider_web_funnel`, `prop_spider_web_span`, `prop_star_glass_cluster`, `prop_stone_cairn`, `prop_tent_canvas`, `prop_termite_mound`, `prop_timber_warning_post`, `prop_travertine_rim`, `prop_waypost_lantern` | AssetGenerator QA-green story pocket, habitat pocket, camp stage & wayfinding props (reuses `gnoll/*.glb` directly), built 2026-12-10 and expanded 2026-12-11 (Issue #223: fireweed drifts, meadow wildflowers, charred split logs, 2 m fallen giant trunk, scalloped travertine rims, spider webs & cocoons, harpy roost & drake nests) |
| `camps/` | `prop_orc_yurt`, `prop_hide_rug`, `prop_pelt`, `prop_firewood_heap`, `prop_cook_spit`, `prop_caravan_cart` plus `prop_hanging_oak`, `prop_wall_tent`, `prop_gibbet_cage`, `prop_watchtower`, `prop_sun_banner`, `prop_stake_palisade`, `prop_supply_crates`, `prop_boardwalk` (Dawnwarden watch-camp, Hanging-Tree Crossroads), `prop_drowned_cottage`, `prop_drowned_cottage_fallen`, `prop_drowned_stone_house`, `prop_chapel_tower_ruin`, `prop_stone_well`, `prop_fallen_cross`, `prop_broken_fence`, `prop_cypress_knees`, `prop_drowned_stump`, `prop_lily_pads`, `prop_floating_debris` (the sunken village of Vane's Crossing, 2026-12-15) | AssetGenerator `mesh.source` models of their review references (`tools/fal3d.py`, recipes in `assets/sources/<id>/`, weathering layers on the spec), 512 px maps, built 2026-12-14 for the Iron Tusk caravan at Nomad Caravan Oasis (`game/src/encampment.rs`); keys in `habitat_pockets.rs` drop the `prop_` |
| `camps/` | `prop_war_drum`, `prop_war_banner`, `prop_war_spears`, `prop_war_shield` (the war front's camps and field, `game/src/camps/war_camp.rs`) | AssetGenerator `prop.assembly` specs written by `tools/props/war.py`, 512 px maps, 2026-12-24; keys in `habitat_pockets.rs` drop the `prop_` |
| `lights/` | `prop_light_<name>`: `sun_torch`, `sun_bowl`, `serpent_torch`, `serpent_bowl`, `frost_rune_lantern`, `giant_fire_bowl`, `dwarf_gas_lamp`, `forge_basket`, `drowned_orb_lamp`, `astrolabe_bowl`, `storm_crystal`, `glowcap_cluster`, `amber_root_lamp`, `barrow_candles` | AssetGenerator specs of the same names: models made by fal.ai from concept pictures (`assets/sources/<id>/`), 7,000 triangles, maps of 512 px. The fires burn at the `fire` seat of the looks file, glass and crystal glow by an emissive map (`glow` in the spec) |
| `litter/` | `sculpt_loose_bone`, `sculpt_loose_skull`, `sculpt_loose_beast_skull`, each with `_lod1` and `_lod2` | AssetGenerator specs of the same names (`python tools/ag.py generate <id>`), built 2026-12-22. The loose bones on dungeon floors (`game/src/cave_litter.rs`) |
| `litter/` | `prop_strewn_<name>`: `brick`, `candle`, `charcoal`, `gear`, `mushrooms`, `ore`, `plank`, `plate`, `potsherd`, `root`, `salt`, `shells`, `slag`, each with `_lod1` and `_lod2` | AssetGenerator specs of the same names, built 2026-12-23: things cut out of three generated sheets (`assets/sources/strewn_sheet_{a,b,c}`), weathered by the specs' patterns. Which lie on which stone: `data/looks/dungeons/strewn.json` |
| `dungeon/` | `prop_dungeon_cell_door`, `prop_dungeon_portcullis`, `prop_dungeon_floor_grate` (+ `_slab`, `_grate`), `prop_dungeon_wall_grille`, `prop_dungeon_chest` (+ `_base`, `_lid`), `prop_shrine_altar`, `prop_shrine_reliquary` (+ `_base`, `_lid`) | AssetGenerator `tools/props/dungeon.py` (issue #373), built 2026-12-13. Ids, sizes, origins and how the moving parts move: `data/looks/dungeon_props.json` (checked against the files by `game/src/dungeon_props.rs`). The `_lid` models have their hinge line at the origin; `_base`, `_slab` and `_grate` are what stays. Player-scale review: `calibration/dungeon_props/` |
| `thornwall/` | `prop_thornwall_urn`, `prop_thornwall_headstone_round`, `prop_thornwall_headstone_shoulder`, `prop_thornwall_grave_cross`, `prop_thornwall_fountain`, `prop_thornwall_orangery`, each with `_lod1` and `_lod2` | AssetGenerator (AssetGenerator PR 280): the stones are `organic.sculpt` specs from `tools/props/thornwall.py`; the fountain and the orangery are `mesh.source` models of Muse concepts (`tools/fal3d.py`, the orangery's door cut by `assets/sources/prop_thornwall_orangery/door.py`). Built 2026-12-15 for Thornwall Estate, placed by `game/src/dungeon/thornwall/ornaments.rs` |
| `valenport/` | `prop_colossus_emperor` (30 m), `prop_colossus_legs` (16 m, the broken one's lower half), `prop_colossus_head` (5 m, his fallen head), each with `_lod1` and `_lod2` | AssetGenerator: `mesh.source` models of Muse concepts (`tools/fal3d.py`, sources in `assets/sources/prop_colossus_*`). Built 2026-12-17 for Valenport's old empire, placed by `game/src/towns/landmarks/valenport/old_empire/colossi.rs` |
| `sovereign/` | The wreck of the *Silver Sovereign*: `prop_ship_cannon`, `prop_ship_cannon_fallen`, `prop_silver_bars`, `prop_figurehead_sovereign`, `prop_siren_nest`, `prop_light_ship_lantern`, `prop_light_star_clam`, `prop_anchor_bower`, `prop_hammock_netting`, `prop_sea_chest`, `prop_ship_wheel`, `prop_ship_bell`, `prop_rope_coil`, `prop_hall_globe`, `prop_hall_chandelier`, `furn_chair`, `furn_bed`, `furn_cupboard` | AssetGenerator specs of the same names. The figurehead, the nest and the two lights are `mesh.source` models of Muse concepts (`tools/fal3d.py`, `assets/sources/<id>/`); cannons and bars are written by `tools/props/wreck.py`. Built 2026-12-23 |
| `spire/` | The Sheared Spire: `prop_hall_bookshelf`, `prop_hall_cabinet`, `prop_hall_orrery`, `prop_hall_telescope`, `prop_console_desk`, `inn_trestle_table` (the wreck's tables too) | AssetGenerator specs of the same names, built 2026-12-23 |
| `crown/` | `prop_thane_throne`, `prop_giant_rune_anvil`, `prop_giant_ballista`, `prop_dragon_skull`, `prop_petrified_titan_kneeling`, `prop_petrified_titan_fallen`, `prop_hoard_longship`, `prop_dragon_egg_nest` | AssetGenerator: `mesh.source` models of Muse concepts (`assets/sources/<id>/recipe.json`), built 2026-12-23, their occlusion and roughness maps halved. The big pieces of the Hall of the Frost-Thane and the Sky-Roost of Vaelryx. No level files: a dungeon draws only the full model |

`pockets/prop_barrel` and `pockets/prop_crate` are AssetGenerator's `prop_weathered_barrel` and
`prop_weathered_crate` (2026-12-23), in the size of the turned ones they replace.

Regenerate the dungeon set: in AssetGenerator run `python tools/props/dungeon.py` (writes the
specs), then `python tools/ag.py generate <id>` for each id above, and copy
`assets/out/<id>.glb` into `dungeon/`. If a size changes, `cargo test -p solvane_game dungeon_props`
names it; update `data/looks/dungeon_props.json` to match.

The Redjaw gnolls build with timber lashed with rope, bone and red-dyed hide, never masonry.
