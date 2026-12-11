# Prop models

Things that stand in the world and never move: the dressing of dungeons and camps
(`data/looks/dungeons/<id>.json`, `dressing.props`, says which file is which prop). Feet at
the origin, front +z, metres.

They are this project's own: each is built by AssetGenerator
(`python tools/ag.py generate <id>`, spec `assets/specs/<id>.json`, a `prop.assembly` of
turned, cut and bent parts with procedural materials). No outside asset or licence is in them.

| Folder | Files | From |
| --- | --- | --- |
| `gnoll/` | `banner`, `brazier`, `cage`, `palisade`, `scaffold`, `throne`, `torch`, `totem`, `tunnel_frame`, `vat` | AssetGenerator `prop_gnoll_<name>` (written by `/mnt/project-files/gnollcrag/props/specs.py`), built 2026-12-07 |
| `pockets/` | `prop_barrel`, `prop_bone_pile`, `prop_camp_banner`, `prop_campfire_ring`, `prop_concord_column_base`, `prop_concord_column_drum`, `prop_concord_milestone`, `prop_crate`, `prop_crown_shard`, `prop_crypt_lantern`, `prop_den_mouth`, `prop_forester_cart`, `prop_plank_footbridge`, `prop_rag_stake`, `prop_road_signpost`, `prop_root_plate`, `prop_shelf_fungi`, `prop_star_glass_cluster`, `prop_stone_cairn`, `prop_tent_canvas`, `prop_termite_mound`, `prop_timber_warning_post`, `prop_waypost_lantern` | AssetGenerator QA-green story pocket, habitat pocket, camp stage & wayfinding props (reuses `gnoll/*.glb` directly), built 2026-12-10 and upgraded 2026-12-11 (`prop_forester_cart`, `prop_star_glass_cluster`, `prop_crown_shard`, fluted chipped `prop_concord_column_drum`) |

The Redjaw gnolls build with timber lashed with rope, bone and red-dyed hide, never masonry.

