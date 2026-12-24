# Working in Solvane (for coding agents)

Follow the Toolbox agent instructions ([ArndRosemeier/Toolbox](https://github.com/ArndRosemeier/Toolbox),
`scaffold/AGENTS.md.template`): one seam per concern, reuse before creating new, a fixed set of
shaders with looks as data. This file adds what is particular to Solvane.

- **Versions:** `VERSION` goes up by 0.001 with every push to main, with a `CHANGELOG.md` entry.
  Other threads push too: fetch main and renumber before pushing.
- **Data, not prose:** game rules live in `data/` and the `rules` crate; the world bible
  (`world_bible/`) says what and why, the data files say how much.
- **Player text:** use `description` for abilities, utilities, classes and difficulties.
  `note` is internal. Keep numbers in the effects and let the shared spell card format them.
- **Player manual:** after editing game data run `python3 -B tools/build_manual.py` and include
  any changed `website/manual-data.js`. `tools/check.py` checks it. See `website/README.md` for packaging.
- **Engine:** Solvane is pinned to a rev of [ArndRosemeier/Engine](https://github.com/ArndRosemeier/Engine)
  (`Cargo.toml`: the `engine` dependency and the `wgpu`/`wgpu-core`/`gpu-alloc` patches, bumped together).
  When Engine lacks something, add it to Engine as a general feature, not a Solvane workaround.

Before extending loot, equipment magic, gear appearance or treasure placement, read
[the treasure plan](systems/TREASURE_PLAN.md). It distinguishes planned work from current behaviour.

## Canonical spine

| Task | Use | Guard |
| --- | --- | --- |
| Ease, turn the short way, read or convert a colour, hash a name, roll a number | `solvane_base::{ease, angle, srgb, rng}` (Engine's own, usable without Engine; in the game also as `engine::…`). A colour in data is an `Srgb`, never a `String`. A second copy stops the build: `engine_seams::guard` in each crate's `build.rs`, and a new crate gets the same three lines | the build itself |
| Measure a distance over the ground, face a point, find the place ahead of someone, or turn a point by a heading (a room's own frame, a formation, a door) | `solvane_base::flat::{dist, yaw_to, yaw_of, yaw_along_x, toward, ahead, Turn, Frame}` (Engine's own; takes `[x, y, z]`, `[x, z]`, `(x, z)`, `Vec3` and `Vec2`, mixed too; three numbers are always x, y, z). Fields: `farmland::FieldGrid` | the build itself: writing the sum out stops it |
| Read a data file, or write one the player keeps (settings, saves) | `solvane_base::files::{read_json, write_whole}` | the build itself (`base/seams.rs`) |
| Find the checkout's folders in a test, example or tool, or get the rules there | `solvane_base::repo::{data, game, assets, root}`, `solvane_rules::test_rules()` (one shared copy; clone it to change a rule). The game itself starts from `game_root()` | the build itself: `env!` outside `repo.rs` stops it, and a `portable` build has neither |
| Read a switch from the environment, or start a thread, in the game | `engine::env::{flag, number, text, path}`, `engine::parallel::{spawn_background, Job}` | the build itself (`engine_seams::PROGRAM`) |
| Report movement on a moving floor | `player_motion::report` keeps world feet and subtracts Engine’s platform velocity once. Use `Motion::horizontal_speed` for casts and gait. | `riding_is_neither_running_nor_a_fall` |
| Choose the forward travel run and time its steps | `run.travel` → `player_rig_as` and `travel_stride`, with `ClipBook::footfalls` for contacts | `travel_run_uses_the_scaled_stride_and_its_own_contacts`, `travel_run_lands_on_alternating_feet_without_bounding`, `every_walk_and_run_steps_once_per_foot_each_loop` |
| Give a weapon kind moves and a hold of its own, whoever wields it (a long shaft: sword moves drive its foot through the body) | `data/looks/clips.json` `in_hand` (styles asked in turn), `made` (one clip's moves with another's right arm) and `fist` → `ClipBook::way` and `slot_in`; players change over in `PlayerRig::take_up`, mobs bake it in `humanoids::build` | `a_long_shaft_has_moves_of_its_own_in_anyones_hands`, `no_long_shaft_goes_through_the_body` (slow) |
| Send the initial co-op world or a resync | `HostSide::publish` → `solvane_coop::Host::snapshot` → `snapshot::pack`, then `Guest::poll` in tick order | `one_relay_state_round_trips_and_rejects_bad_data`, `a_full_world_opens_once_and_a_late_guest_keeps_up` |
| Show and read the Good Aunt on Salvage Beach | `galley::Logbook` selects scenery and `PocketInspectUi` text from the local character’s completed quests. Keep `Art::outpost` collision the same for everyone. | `the_good_aunt_keeps_one_footprint_and_each_readers_choice`, `both_claims_reopen_the_good_aunt_and_each_spoon_choice_survives_reload` |
| Place remote scenery for a town | `Art::outpost` during landmark preparation | `cinderwick_trail_keeps_the_pins_and_return_lane_open`, `outer_isle_on_foot_from_the_first_ring_to_the_last_shift` |
| Raise a district of plateaus, gorges and tunnels (plateaus at levels of their own: recipe `fuse`, `toe_m`, `rise_m`; how near the hand-built patch: `patch_clear_m`) | recipe `district` → `District::bake` → `Continent::shape`; rock in the air (overhangs, tunnel roofs) through `Continent::rock_at` → `Land::density_on_face` (measured from the ground, not from a face that stands out) and `solid_above` | `scarps_keep_their_feet_off_the_road_and_the_camp`, `a_passage_runs_through_a_block_at_the_level_of_the_land`, `the_suncoast_district_buries_no_road_place_or_patch`, `a_face_that_stands_out_lifts_no_rock_over_the_rim` |
| Draw a district's faces, overhangs and tunnels in its own rock, and no cave elsewhere | `district_rocks` → `GroundLayers::with_rock_of_the_land`, `with_exposed_rock_within` and `with_rock_cap` (turf of the region's floor on that rock's level top) (by the district's box; never `with_exposed_rock` for the whole world) | `a_districts_rock_stays_in_its_own_district`, shots of the Gnollcrag kennel (`gnollcrag` scene) and of a chalk tunnel |
| Keep a district in its own rock where regions blend (wall blocks, wall paint, loose stone), turf on its level rock, and the region's small buttes off its blocks | `Continent::rock_region` (wall blocks in `scarps::stream`), `one_rock` in `Continent::paint`, `stone_region` (loose stone, `STONE_RULES` in `Land::open_share`), `bare_share`, `minis_off_districts`; loose chalk no larger than `fracture::largest` | `a_districts_stone_is_its_own_wherever_regions_blend`, `a_districts_wall_is_painted_in_its_own_rock_where_regions_blend`, `level_rock_of_a_district_is_turf_and_its_lips_are_bare`, `no_small_butte_stands_on_a_districts_blocks`, `no_chalk_lies_about_the_size_of_a_house` |
| Open a gorge onto the land, or lead a way up onto a plateau | `District::open_mouths` and `lay_ramps` (`district/cuts.rs`, recipe `ways_up`; a way is kept only if `walks` finds no step in it, and keeps off the other ways) → `District::sample` | `the_suncoast_gorges_open_onto_the_land_and_ways_lead_up_to_the_tops`, `a_way_up_climbs_from_a_walls_foot_to_its_top_at_a_horses_grade` |
| Lay rock that overhangs so none of it floats | `District::lay_juts` (held on the far land's 4 m lattice, at its own level, by a wall or by held rock) and `loose_roofs_on` (a passage's roof needs land or held roof beside it) → `District::rock` | `no_rock_of_the_suncoast_floats`, `no_rock_of_the_suncoast_flakes_on_the_far_lattice`, `no_rock_of_the_suncoast_is_a_needle_a_post_or_a_bar` |
| Jut rock over a gorge and keep its sky open (never a roof of jutting beds: a way under rock is a passage) | `District::juts_at` → `juts`: the top bed's lips stop short of the middle (`LIPS_REACH`), nothing of a higher wall juts below a lower gorge's rims, a bed's joint to its wall ends at the land's surface (`keep_held`, `cut_to_held`); no tree on a dark gorge floor: `Land::planting_site` over `Continent::gorge_shade` | `the_sky_stays_open_over_the_middle_of_every_suncoast_gorge`, `no_tree_stands_on_a_gorge_floor_the_sun_never_reaches` |
| Cut into a district's blocks (a mouth, a way up, a passage) without leaving blades or needles | `District::sample` → `capped` over `thin_cap` (the top as the sky sees it, opened on the 4 m lattice) | `nothing_of_the_suncoast_stands_as_a_blade_or_a_needle` |
| Cut a natural or a made tunnel, dark inside, with the lantern lit | recipe `passages`, `passages_made` → `passage::trace` (none over a cliff of the land itself: `Passage::keeps_off_cliffs` on `Continent::shored`); `Continent::roof_top` → `Land::land_top`; `lantern::under_a_roof`; portals in `land/tunnel_mouths.rs` | `the_suncoast_tunnels_take_a_rider_where_made_and_a_walker_where_natural`, `a_made_passage_is_one_straight_section_and_a_natural_one_never_the_same`, `every_made_tunnel_has_a_portal_at_each_mouth_facing_out`, `a_portal_stands_at_the_widest_and_lowest_bore` |
| Put broken rock on a sheer face (rock is planes and edges, never moulded) | Engine `CliffFace` (broken unless `worn`) under `scarps::stream`, in a set laid `plain` | `a_sheer_run_is_clad_once_with_blocks_bedded_in_its_face` |
| Lay things on the floor of a tunnel, a side room or a mouth's gully (stone by the walls, a heap under a roof hole, ferns in the light; the middle and every doorway stay clear) | `Continent::passage_floor` → `tunnel_floor::share` in `Land::planting_site`; rules `RUBBLE`, `FALLEN`, sized by `Models::fitted`; the walls' own blocks through `tunnel_floor::wall_depth` in `Land::cliff_face`; rocks beside a mouth through `bars_a_way` | `what_lies_in_a_tunnel_leaves_its_middle_clear`, `every_tunnel_keeps_its_middle_clear_and_has_stone_by_its_walls` |
| Give a region's loose rocks its own stone (chalk and sandstone lie as flat-faced blocks of their walls' rock; chalk never as a boulder) | recipe `scatter.stone` (`recipes::Stone`) → `fracture::loose_stone`, `foot_stone` and `rubble_stone`; the bedded rocks' models from `scarps::fallen` in their walls' set (`land::add_fallen`, `FALLEN_SETS`), untinted (`fracture::of_the_wall`) | `loose_stone_is_predominantly_broken`, `a_sheer_run_is_clad_once_with_blocks_bedded_in_its_face` |
| Lay snow on trees, rocks, roofs and camps of a cold region | `data/looks/light.json` `snow` by region (`amount`, `above_m`) → `look::SnowFollow` → Engine `World::set_snow_cover`. The ground's own snow is the `snow` set in the recipe; grass gives way to it by `Continent::snowed`. What is carried sheds it (`Mesh::set_sheds_snow`) | `the_light_file_loads_and_names_every_biome_we_draw` |
| Mix a region's woods from several trees | recipe `scatter.tree_mix` (`tree` stays the kind of its deadwood) → `land::mixed_tree`; new kinds in `land::more_trees` | `a_mixed_wood_grows_in_stands_of_one_kind` |
| Grow fields only where someone lives to work them (a road alone grows none) | recipe `farmland.home_m` → `Continent::home_share` over `Place::farms`; on the patch `MapFile::homes` → `Area::home_share` | `suncoast_fields_stand_by_the_roads_with_walls_round_them`, `the_patchs_homes_are_farming_places_of_the_continent`, `no_field_of_the_patch_lies_out_of_a_homes_reach` |
| Plant by light and shelter under scarps | `Continent::shelter_at` and `gorge_shade` in `Land::open_share` (`hanger`, the fern rule) | `a_gorge_too_dark_for_trees_grows_none` |
| Add a rock span above ground | `LandLoader::with_chalk_window` → `Land::density` and `Land::solid_above` | `a_rotated_window_keeps_its_opening_and_its_bounds`, `CONT_VIEW=window` |
| Lay something on the open ground (a plant, a stone, a hedge, a prop) | `Land::drawn_height`, `Continent::drawn_height`: the ground as the voxels draw it. `height` lies up to a hand's length (on a bank's rim half a metre) above it, so what stands on that hangs. `height` stays right for rules and for shaping land | `a_rim_between_two_voxels_is_drawn_lower_than_it_is`, `nothing_the_land_lays_hangs_in_the_air_or_flickers` (slow), look sweep `wild` |
| Let something walk on the open ground (an animal, a mob, a pet) | `Remembered::drawn_height` (`MapTowns::body_y` and `ground_under` hold it): the ground as drawn, its corner points remembered on the thread, a seventh of the cost of `height` for walkers | `walking_on_the_drawn_ground_costs_less_than_on_the_exact_one` (slow) |
| Query several terrain levels at one location | Engine `TerrainColumn::new(&land, x, z)` over `Land::density` | `the_same_column_keeps_the_hollow_and_the_land_above_it` |
| Set dungeon rooms and ways under the open sky (ramparts, crags, bridges of rock, a crater) | `open_air` in the dungeon file → `areas/src/dungeon/open_air.rs`: the land is brought to the floor of the named `ledges`, and `gulf_m` cuts it away beside a bridge. How: [the Frozen Crown](docs/dungeons/frozen-crown.md#building-more-of-this) | `sky_roost_walks`, `frost_thane_walks` (slow), `open_air` tests |
| Give a built dungeon its own walls and paving | Set `lining` on the warren. Define its pair in the ground paint’s `linings`. A wing or a room may have its own (`lining` on it). `Warren::linings` gives the boxes, `Palette::with_linings` hands them to Engine `GroundLayers::with_tinted_under_land_within` (256 for the whole world). | `sewer_linings_share_layers_and_leave_natural_caves_alone`, `cinderwick_paving_stays_in_the_drains` |
| Select the patch and dungeon sources | `land::game_continent` → `Warren::for_continent` | `drafts_never_inherit_veridias_dungeons`, `game_land_gets_its_dungeons_only_from_the_loaded_continent` |
| Resolve town and district architecture | `WorldMap::town_recipe` → `town_site` | `town_and_quarter_share_a_validated_palette`, `town_sites_use_the_same_style_for_the_whole_map` |
| Wind an open town around its market | `coiled` in the town recipe → `architecture::coil::plan` → `TownBuilding::bend` before foundations, entrances and occupancy | `coiled_streets_need_the_whole_site`, `solkara_builds_both_kinds_of_crested_front` |
| Add an inhabited island | `WorldMap::shorelines` → `WorldMap::landmass` and `Host::validate_passages` | `the_coast_mask_includes_islands_and_keeps_the_channel_open`, `inhabited_islands_need_a_public_round_trip`, `public_passages_clear_the_real_stations` |
| Sink an open pit with benches, haul roads and stone left standing | `pit` on the warren → `areas/src/dungeon/pit.rs`; painted by `Quarry` in `land.rs` in the warren's lining ([Ur-Korrath](docs/dungeons/undercroft-quarry.md)) | `a_pit_steps_down_by_level_benches_and_never_stands_above_the_land` |
| Set timber, jars, ropes, arches, falling water or lamps in a dungeon, or stand things along its walls as carved | `landmarks/works.rs`: `Works` (one builder for a place: `room`, `feet`, `lay`, `show`, `light`) with `arch`, `decking`, `jar`, `rope`, `drift`, `falling`; a turning wheel on a level axle is `tide::Wheel::rolling` ([the delves of the vale and the crags](docs/dungeons/new-delves.md)) | `nobody_stands_inside_a_set_piece` (slow) |
| Build something of cut or broken stone blocks, or turn a creature to stone | `landmarks/hewn.rs`: `block` (flat breaks, never rounded), `stone_of`, `petrified`, `Hall` for a room's own axes | `a_cut_block_stays_closed_and_inside_its_box` |
| Build a landmark that moves or sounds by the world's clock (hands, carts, whistles on the hour), or look at one alone | `landmarks/machines.rs` (`Bench`, `Train`), `Art::animate` with `Motion::Timed`, `Art::emitter_when`, `Art::strike`, `Art::voice`, all on `towns::Moment`; alone in seconds: [`sights`](calibration/sights/README.md) | `a_strike_sounds_once_as_its_time_begins`, `a_timed_source_runs_only_in_its_time` |
| Let people ride on a landmark (a turning deck, a balloon), or keep houses' plants, stalls and herds off one outside the town's plan | `Art::ride` (a kinematic body on the world's clock, `Motion::Ride`); `landmarks::clears` | `a_rider_goes_round_with_the_deck` (slow) |
| Cut a figure through the turf of a hillside (it brings its own hill) | outlines in `data/world/<world>/figures.json` and a place of the map with the same id → `Continent::figure_bare`, `figure_lawn`; its far look in `land/hill_figure.rs` | `figure` tests, `a_sheet_faces_the_sky_and_keeps_to_the_outline` |
| Let players set off something the whole party sees, again and again (the war gong) | `Host::begin` and `since_begun` (a deadline in `pyre_deadlines`: guests get it, nothing is saved as opened), from an `Action` of a `Mechanism` (the gong) or a quest's step (the needles that stir the last picture) → a field of `Moment` (`gong`, `seep`) for the moving parts and the sound | `everyone_hears_the_war_gong_and_it_is_struck_again_once_it_is_still` |
| Walk or restore a Concord span | `Concord::find` and `Concord::deck` via `MapTowns` | `concord_deck_rises_without_lifting_swimmers`, `cinderwick_working_port_and_concord_approach` |
| Put people with a function in a scholars' camp out on the land | `camp:<spot>` as the person's post → `camps::outposts` (`SURVEY_POSTS`, `keepers`) → `Folk::camps_near` for the bodies, `Books::of` for the talk | `the_people_of_a_camp_stand_clear_of_its_things` |
| Change the Concord span: its iron middle, gallery, wreck or yard, or the rocks beside it | `towns/landmarks/concord/` (`mended`, `storm`, `teeth`); every way one can walk gets its `floor` and a `route` for `refuge::walk`. Shoot the bridge alone in a minute: [`concord_span`](calibration/concord_span/README.md) | `cinderwick_working_port_and_concord_approach` (slow) |
| Place a neutral public keeper | `Person::station` → `townsfolk::station_spot` → `Host::validate_passages` | `public_keepers_need_a_neutral_post_at_a_working_home_node`, `public_passages_clear_the_real_stations` |
| Turn and read the bridge sight | `WorldSites::install` → `Host::install_tide_dial`, then `Host::interact` | `the_tide_dial_requires_a_personal_visit_below_the_span`, `tide_hand_aligns_before_the_glimmer_parts_and_never_replays_on_reload` |
| Give a travel gate its own look | `data/looks/portals.json` → `journeys.styles` by city or `journeys.routes` by destination ID → `Journeys::recipe` for both the local surface and the covered flight. Keep animation in `portals/tunnel.wgsl` on the game clock. The two wrappers supply only the viewpoint and handover. Only caves keep a live view. Preview with `LOADING_PORTAL=sylvaris` in `loading_view`. | `recipes_are_bounded_and_share_one_valid_material`, `first_flight_rays_match_the_doorway_from_either_face`, `short_and_long_flights_both_wait_for_a_stable_view`, `only_caves_show_the_far_side_and_spells_cross_from_either_face` |
| Cover a release with the flight home | `Event::Released` for `me` → `Portals::on_event` → `wake_at_home` (journey style `release`), landing through `check_destination` like a gate | `releasing_flies_home_covered_and_only_for_the_one_released` |
| Write on scenery, signs, scrolls and books | Engine `Inscription` on a worker, `raised` for names and `paragraph().painted` for prose. Set a reading distance with `Art::levels`. Keep the words in data and destination names in `Station::destination_name` | `embassy_letters_cover_every_route`, `both_shores_have_a_readable_name_and_dispatch` |
| Tell the history of a place, or change what a place is like (a town overrun, a dungeon opened, a new master) | `world_bible/07_histories_of_places.md` → `python3 -B tools/build_histories.py` → `histories.json`; Tivik's short answer and `history` link in `quests.json` (`Topic::history` → `Reply::history` → `quest_ui` book). Change both in the same change. | `tivik_knows_every_settlement_and_dungeon_as_it_is_now`, `tivik_links_a_long_history_for_every_place_he_names` |
| Curate the Grand Athenaeum | Six works per floor in `data/world/veridia/athenaeum.json`, with matching `game/assets/props/athenaeum/<id>.jpg`. The same order drives the curved walls and Tivik’s three books. `exit` is where the dungeonometer’s doorway comes out; a city with a consulate needs none. See `calibration/athenaeum` | `each_wall_has_a_different_story`, `from_the_circle_to_the_crown_and_back` |
| Add or change a dungeon's picture in the cellars of the Athenaeum (every dungeon of the bestiary hangs there once) | `data/world/veridia/athenaeum_cellars.json`: four floors of eight, deeper is more dangerous, with `game/assets/props/athenaeum/cellars/<dungeon>.jpg`; `exit` only where the way in has no room to arrive. Shape, floors and walkers' lanes: `areas/src/cellars.rs`, one shaft for land, stairs and light; masonry in `towns/landmarks/athenaeum/cellars.rs`; the last picture leaks, `seep.rs` beside it. Look: `ATHENAEUM_VIEW=cellars` or `seep` in `calibration/athenaeum` | `cellars` tests in `solvane_areas`, `the_deepest_picture_leaks_and_one_can_wade_through_its_snow`, `every_picture_opens_on_firm_ground_at_its_dungeon` (slow) |
| Give the player a tool for good that is no item in the bags (home stone, dungeonometer) | a quest's `keepsake` → `Host::give_keepsake` → `Inventory::grant`, a slot from `inventory_ui.rs` `kept_cell`, an `Intent` of its own; its doorway through `Host::free_to_open` and `host_dungeonometer.rs` | `a_keepsake_is_given_once_and_stays_in_every_save`, `host_dungeonometer` tests |
| Place a permanent embassy gate, mark it or walk through | `solvane_areas::embassies::markers` → `stations`, `WorldSites::install` → `Host::install_embassies`, `Host::report_motion` → `embassy_step` | `every_embassy_has_one_separate_signed_return`, `every_embassy_is_free_permanent_and_walkable_both_ways`, `the_circle_and_every_return_have_a_level_clear_lane` |
| Draw the globe in the title hall or Cinderwick | `WorldMap::land_mask` → `globe::brass` on a worker | `both_globes_follow_the_coast_and_the_same_city_pins`, `the_brass_globe_lifts_routes_clear_of_the_world` |
| Buy a public gate opening | `Host::desk` → `Intent::OpenPassage` → `Host::open_passage` | `one_fare_buys_one_public_opening_and_replicates`, `a_bad_passage_never_takes_money_or_opens_a_door`, `keepers_are_explicit_and_only_the_host_can_issue_passages` |
| Activate **any** ability (including instant skills, toggles, songs, utilities and AI) | Player intents → `Host::use_player_ability` → `Fight::use_ability`. AI calls `Fight::use_ability` directly. | `tools/check_abilities.py`, `abilities_go_through_intents_and_refusals_say_why` |
| Credit a broken cast | `Fight::break_cast` takes the cast once for direct interrupts and control statuses. Read `FightEvent::Interrupted` for credit and `CastStopped.reason` for other endings. | `stun_and_interrupt_credit_one_stop_and_fire_one_proc`, `lost_cast_reports_why_without_crediting_an_interrupt` |
| Record a Field Guide lesson | `FieldGuide::event` and `observe` → `GuideProgress`. Use `quiet` for card selection and `done` for demonstrated actions. `ItemHandled` records successful manual inventory actions. | `only_a_local_result_demonstrates_an_action`, `old_dismissals_stay_quiet_and_new_evidence_survives_reload` |
| Guide a stationary arrival after the power tour | `AbilityDialog::ready_for_guide` → `BadgeLead::sample` → Field Guide. Read the local log, placed quest posts, camera yaw and current Talk target. | `arrival_waits_for_the_tour_and_stays_until_dismissed`, `every_new_character_is_welcome_on_both_sides_of_the_comb_claim` |
| Select an opening for first arrivals | `opening_starts` → `Starts::of` → `Land::start` for solo and dedicated server. Veridia’s `default_from` selects Cinderwick. Keep `Starts::regional` for historical comparisons and the faction demo. Restore saved characters in place. | `every_people_starts_in_cinderwick_market`, `every_new_character_is_welcome_on_both_sides_of_the_comb_claim` |
| Measure new skills in the [first hour](docs/TESTING.md#all-fourteen-callings) | `Route::pilot_break` → `Host::training_lead` and `Host::desk`. Use the real stone, counter and trainer intents. Record learning and use separately from host events. | `the_enchanter_returns_for_paid_lessons_then_calls_a_real_thrall` |
| Show first impressions before creation | `front::arrival` uses `Starts::of`, `Rules::starting_standing` and `embassies::watch_faction`. At the gate use `Host::embassy_hint` with the traveller’s live standing. | `the_creator_keeps_homelands_separate_from_first_arrivals`, `embassy_hint_tracks_the_walkers_own_standing_without_blocking_the_gate` |
| Preview a new character’s weapons | `front::preview::Rack` → `host::starting_inventory`, `held::displayed_items` and `held::worn_grip` on the dressing worker | `the_dais_shows_the_weapon_and_clothes_the_new_character_gets` |
| Vary a lead after another quest is paid | Use `say_after` on a topic or `done_after` on a quest in the catalogue. Use `QuestDef::completion` for both hand-in and journal. | `rissa_only_sends_you_for_a_missing_sounding_in_either_quest_order` |
| Personalise a greeting | Ordered `greetings` in the quest catalogue (`ready` before hand-in, `after` once paid) → `Person::greeting` after hand-ins and talk objectives in `QuestBook::hail_for` | `boro_sends_you_back_in_person_until_rissa_pays`, `ten_welcomes_at_the_scales_leave_the_badge_optional`, `rissa_remembers_each_paid_claim_on_the_next_visit_and_after_reload` |
| Suggest a calling action | Class `first_lessons` → `Fight::ability_states_on` and `opportunity` → `Calling::pulse`. Record outcomes only from world events. | `every_calling_has_a_ready_opening_on_its_first_bar`, `sleep_needs_a_pair_and_credit_needs_the_local_landed_effect` |
| Practise a learned action | `options::combat_intents` on the active bar → `Drill::practice_input` on a private host | `private_practice_waits_for_input_and_restarts_the_same_lesson`, `switch_targets_and_leave_the_other_dummy_asleep` |
| Compare a quest offer | `Rules::loot` → `item_view::gear_card` with `Inventory::replaced_by` | `hand_in_previews_follow_the_real_offer_and_compare_live_gear` |
| Combine ability effects and augments | `Fight::land_part` → `Fight::apply_effects`. Present events through `fx::delivery` and `SpellFx::on_event`. | `unknown_ability_combines_damage_heal_and_real_augments_on_their_recipients`, `renaming_an_ability_keeps_its_delivery_and_plane` |
| Start walking on streamed terrain | arrival::Entry::poll for startup, Arrival::put and Arrival::tick for travel (waits for the land, stands on top of the rock), Arrival::rescue for a body fallen through the floor | entry_covers_the_first_physics_step, entry_never_times_out_the_players_ground, a_player_put_inside_the_rock_stands_on_top_of_it |
| Prepare what is the same for every character while the title shows | `ahead::Stage` (land, built sites, loader, props, wonders, dressing) → `prepare_play`. A new slow part that does not depend on the character starts there as a `Job`. | `SOLVANE_VERBOSE=1` start-up lines |
| Make planning or land faster without changing the world | `areas::spread` (loops over all cores, answers in order), `Remembered::scope` (heights kept while land is made) | `land_cost` example: same fingerprints before and after |
| Prepare world entry | LandLoader::step, camps::prepare, DressingBatch::prepare → spawn_next and CombatHud::poll_art with MapUi::poll_art | minimap_preloads_its_own_markers_once, two_caves_share_a_model_but_keep_their_own_places, camp_handoff_requires_loader_props_and_instances_each_material_once, entry_art_uses_the_drawing_paths_on_each_skin |
| Add bounties or parallel objectives | `QuestBook::eligible` checks `Kit::quest_access`. Use stable `objectives` keys, `Active::ready` and `QuestBook::payout` for both preview and payment. | `the_patrol_is_parallel_optional_and_paid_once_per_world_day` |
| Show progress and a direction | Use `News::Progress` and `QuestBook::destination` with the minimap floor and `view::toward_deg`. Count visible HUD time. Never choose a mob for the player. | `both_shore_crabs_report_progress_before_looting`, `quest_arrows_turn_with_the_view_and_stop_on_arrival` |
| Place shoreline starters | Author separate `starter` patrols in the play area's `encounters.json` list. Include them in the first-hour survey. | `game/tests/shore_crabs.rs` checks spacing and real shoreline routes |
| Decide whether death leaves a stone | `Rules::death_debt_applies` → `Host::bury`. Keep release and durability independent of burial. | `early_death_keeps_coin_and_wears_gear_without_a_gravestone` |
| Mark a speaker in the world and on both maps | Use `QuestBook::quest_mark` with local access. Share `Step::witness` with the conversation list. Keep the signs instanced in `quest_ui::signs`. | `boro_has_priority_over_mili_and_points_back_to_rissa`, `signs_follow_the_local_log_and_clear_on_hide_or_stream_out` (slow) |
| Track an active quest | Share `Pages::preferred` between the HUD and the maps. Use `QuestBook::current_contact` for the speaker and `MapPerson::live` for the placed pin. | `tracking_and_folding_share_the_live_log_without_losing_a_page`, `boro_has_priority_over_mili_and_points_back_to_rissa` |
| List jobs and continue an errand | `quest_ui::offers` uses `QuestBook::can_take` with live access. Use `QuestDef::step_subject` through `Intent::Converse` to distinguish active steps at the same speaker. | `every_job_has_a_direct_preview_without_accepting`, `continue_is_bound_to_the_selected_errand_and_step_at_a_shared_speaker` |
| Offer and hand in quests | Player dialogue uses `Intent::Converse` → `Host::talk` → `QuestBook`. Preview the same `Rules::loot` (`LootSource::Quest`) as the host. Validate the entire claim before committing bags or progress. | `collect_hand_in_frees_the_last_slot_before_awarding_equipment`, `every_badge_choice_can_be_equipped_by_its_recipient` |
| Resolve remote town desks | `Host::guest_posts` → `MapTowns::service_posts` uses the renderer’s `town_posts` and floor resolver on a worker. | `guest_can_talk_without_streaming_a_town_on_the_host` |
| Credit personal study of a shared clue | `Host::can_study` and `QuestBook::on_discovery` | `veyn_clues_need_a_visit_but_the_cuff_choice_is_personal` |
| Choose hostile recipients, including persistent boss hazards | `Fight::can_target_foe` and `Keepers::source` via `Fight::harm_from` | `boss_fields_respect_aggro_off_per_player_and_tick`, `aggro_off_drops_a_summon_without_resetting_the_other_players_fight`, `tools/check_abilities.py` |
| Time ash, flower beds, nave cures or the false sanctuary | `Host::interact` and `Host::hazard_phase` or `Host::votive_phases` | `pyre_clears_ash_for_every_seat_until_the_host_deadline`, `a_wipe_keeps_the_garden_bolt_but_never_refills_the_pyre`, `glasshouse_mist_alternates_and_stops_for_every_seat`, `votives_cleanse_only_the_matrons_plague_in_reach_on_the_host`, `prayer_marks_the_dangerous_half_and_spares_the_approach` |
| Place the abbey and walk its approaches | `Continent::cloister` then `veyn::Plan::prepare` | `only_the_road_frame_sets_the_cut`, `one_road_frame_and_shared_latches`, `veyn_walk` |
| Put still water in a cave, pool or built scene (never a hand-coloured sheet) | `StillWater::fill` → `World::add_still_water`: dungeon `pool_water`, wonders `Basin` (rimstone lip on flat chamber floors), Keep `ossuary::aisle_water` | `saltwick_pool_is_still_water_held_by_its_rim`, `dungeon_pools_are_engine_still_water` |
| Build a walkable canopy | `map.json` canopy and approach landmark → `Grove::survey` → `District::prepare` on the town worker. Use `District::floor` for raised paths. Keep the 3D lanes shared by `Routes::steer` and the atlas baker. | `canopy_towns_keep_the_upper_floor_and_release_the_river` |
| Place services in a raised district | `map.json` venues → `Place::venue_position` for people, map pins and arrivals. Use `venue:<id>` in quests. `gate::venue_stops` derives the travel list. | `canopy_towns_keep_the_upper_floor_and_release_the_river`, `recruit_posts_fit_the_real_towns_and_leave_room_for_guards` |
| Stream a town landmark | `MapTowns::prepare` → `landmarks::Art::spawn_some` and `TownMaterials::bind_spring` for contained pools | `landmark_solids_feed_both_sight_and_movement`, `spring_water_reuses_its_material_and_leaves_no_spray` |
| Connect a cascade to two pools | `Waterfall::join_pool` and `Art::falls` → `TownMaterials::install_fall` after the water is present | `ember_both_processions_and_the_practice_mark_stay_open` |
| Let water fall into a dungeon's pool (a stream half a metre wide or less on a wheel stays `works::falling`) | `Works::pour` in the place's landmark file → `Art::falls` → `dungeon/spill.rs` (foam in the pool, shown only near the eye). Keep its lamp 4 m or more in front of it, or the sheet burns out to white | `falling_water_lands_in_a_pool_or_is_refused` |
| Fit web anchors at a cave | `Dress::pose` and `webs::Anchors::accept` | `web_pins_turn_with_the_mesh_and_fail_as_one`, `every_web_hollow_has_anchored_silk` |
| Clear the camera at a cave exit | `camera::eye` | `cave_exit_keeps_the_eye_below_the_overhang`, `both_player_cameras_use_the_swept_eye` |
| Keep leaves from hiding the player (they dissolve between the eye and the chest; wood and stone stop the eye) | `camera::part_the_leaves` → Engine `World::set_leaf_clearance` | `SOLVANE_DEMO=tree` under a willow (`SOLVANE_AT=2290,-909`) |
| Carve a river or size a bridge | `Continent::bake_rivers` and `RiverNear::profile` | `rapids_keep_their_grade_and_fixed_levels`, `watch_road_stays_dry_through_the_rapids` |
| Vary a river along its course (width, pools, riffles, bends, islands), or put something along running water | `continent/rivers.rs`: `Reach` per point of the line; `RiverNear::from_edge` is the distance to the water's edge, `Continent::river_steps` walks the water of a tile → `land/streams.rs` (stones, shingle, driftwood, ferns). Never the map's `width_m`: it is only the mean. Look: [`rivers`](calibration/rivers/README.md) | `rivers_change_along_their_course_and_brooks_run_to_them`, `every_river_is_held_by_its_banks`, `nothing_along_running_water_hangs_in_the_air_or_flickers` (slow) |
| Add, move or drop a brook | Run `cargo run --release -p solvane_game --example trace_brooks` (after any change to the land, a road or a town site); it follows the rain down the land and writes `brooks.json`. Never edit that file by hand. Then bake the atlas | `every_brook_runs_down_its_own_bed`, `roads_keep_their_grades_and_stay_dry` (slow) |
| Lay out a camp or a station (props, footprints, fires, spots, worn ground) | `camps::layout::Layout`: `put`, `solid`, `fire`, `spot`, `trod`, `done`, in the camp's own metres | only `Layout` can turn a camp's metres into the world; `stations_keep_the_routes_and_arrival_point_clear` |
| Place and animate camp walkers | `CampPlan::fit_spots`, `Host::life_tick`, `MobStride::advance` | `stalled_scout_releases_its_spot_and_resumes_a_real_walk`, `mob_stride_rejects_jitter_and_pushes_but_tracks_walk_and_run` |
| Plant across a dungeon entrance, or paint the ground there (no loose stones over a cut: `land/cut.rs`) | `Land::excavated` | `excavated_surface_rejects_all_foliage_but_keeps_the_tunnel_roof` |
| Open a Thornwall building | `thornwall::houses::layout` → `interior_mesh` and Engine’s `append_open_building_solids` | `the_estate_can_be_entered_and_left_on_foot` |
| Turn a camp with a built site | `Camp::place_in_site` for the whole formation | `thornwall_watch_fire_and_patrol_turn_with_the_estate` |
| Place and route walkers on Keep and abbey stairs | `Site::stair_floor` and `Cloister::crypt_floor` feed `BuiltCover::stepped` and `Host::route_steer` | `both_descents_land_on_the_same_ossuary`, `both_flights_end_at_the_same_restore_height`, `a_guest_routes_around_a_wall_but_respects_wait` |
| Wake a perched mob | `CreatureModels::mob_graph` and `Awakening::show` | `sentry_wakes_once_yields_to_combat_and_resets_only_at_home` |
| Make creatures strike, or give a kind of body another attack (never per mob) | `data/looks/moves.json`: keyed `moves` by body plan, `filmed` blows of the players by what the hands hold → `bodies::blows::BlowBook::teach` in `CreatureModels::load_one`. A model whose own clip must stay: `own_blow` in `creatures.json`. Film them all in step: `BESTIARY_ACT=story` | `the_book_has_blows_for_every_kind_of_body`, `every_creature_strikes_and_dies_in_more_than_one_way` (slow) |
| Change how creatures stand, walk or wait (never per mob) | the same book, `data/looks/moves.json`: `stands` by body plan, `carriage` of the `filmed` line for what the hands hold → `bodies/stands.rs` `BlowBook::carry`. "guard" is the stand while the flag `fighting` is set; "speed" is metres a second over the body's scale. Film: `BESTIARY_ACT=story BESTIARY_STAND=8` | `the_book_has_blows_for_every_kind_of_body`, `every_creature_strikes_and_dies_in_more_than_one_way` (slow) |
| Make a creature recoil, or fall when it dies | `bodies::moves::recoil` for every blow that lands → Engine `World::strike`. Its falls are worked out by Engine's `anim_fall` on loading and picked by the last blow. When a body lies dead is `Stage::down`, never the fight's `alive`: the killing blow is still on its way. `BESTIARY_ACT=deaths` | `a_body_stands_until_the_blow_that_killed_it_lands` |
| Show a creature casting (breath drawn, weapon held high) or in the air | `casting` (`hold`, `release`) and `aloft` clips on its model in `data/looks/creatures.json` → `bodies::moves` (`show_doing` each frame, `blow` for every swing and ability of a mob). A model without them keeps its one attack | `a_cast_holds_its_pose_and_goes_off_as_a_cast` |
| Give one cave several walk-in entrances | `Warren::mouths` for outdoor terrain and foliage. `Warren::discovery_pins` for maps and travel. `Warren::wing_label` uses the 3D carve underfoot. | `the_two_gates_lead_into_one_connected_network`, `indexing_preserves_the_carve_at_piece_and_cell_boundaries`, `walk_authored_wings` |
| Cut from a town deck into a dungeon | `Warren::town_entries` → `MapTowns::cut_floors` and Engine’s `TownBuilding::floor_opening`. Use the same entry for the ladder, discovery and saved host latch. Check old save positions with `MapTowns::safe_arrival`. | `underways_openings_clear_the_town_floors_and_restore_the_right_storey`, `underways_hatch_opens_from_the_rungs_for_the_whole_world` |
| Shape a beach (sand, bays, bars, marram), or keep something off it | `Continent::beach` with the biome's `beach` ground, `strand_relief` in `Continent::shored`, faded round towns by `off_towns`; waves come by themselves from Engine's `Sea::with_surf` | `the_seas_bed_is_sorted_under_water_and_the_strand_stays_sand`, shots in `calibration/surf` |
| Lay what the sea washes up (weed, shells, pebbles, driftwood in two tide lines), or an old hull on Salvage Beach | `land/strand.rs`: `lay` traces the lines as contours of the beach's own height, `finds.rs` makes the meshes. Shoot it alone in a minute: [`strand`](calibration/strand/README.md) | `a_line_crosses_its_cell_where_the_sand_is_as_high_as_the_water_stood`, `the_tide_lines_of_salvage_beach_lie_on_its_sand` (slow) |
| Give corals, kelp or reef rock their surface | `shallows::skin` (`rock`, `coral`, `blades`: the texture set, and the swing in the current) | `corals_and_rock_are_closed_and_clear_of_flicker`, `CONT_VIEW=dive` |
| Extend underwater terrain | Use `land::seabed` for the seeded survey, `Tile::spawn_solid` for shared rock and collision and `shallows::waters` for nearby shoals. Protect the authored dive sites. | `the_swim_lane_has_a_floor_ceiling_and_second_floor`, `swim_through_then_cross_the_roof` and `reef_survey` (slow) |
| Extend Salvage Beach | `shallows::Site` anchors the cover, buoy and reef. Install the book through `WorldSites` for the host and mirrors. `dives.json` and `Expedition::survey` anchor personal finds, air and the two-way siphon. `Ambient` draws the shoals and reef. `quay_rounds.json` supplies town events. | `salvage_beach_dive`, `expedition_round_trip`, `the_diving_society_leads_from_bucket_to_regulator` |
| Add an Underways objective | Use Veridia’s `quests.json`, `data/encounters.json` and `data/dungeons/underways.json`. Install shared fixtures through `Host::install_underways` on hosts and mirrors. Use a discover step at the repaired fixture so late visitors can earn credit. Share `cheese::retired` across spare parts, clicks and key drops. | `each_traveller_can_read_the_bung_repair_then_claim_gear_once`, `underways_host_installs_six_distinct_arrivals` |
| Extend an Underways route | Keep tunnel endpoints on chamber centres. Check both shoulders, unlatched and locked returns, the [surface cuts](docs/dungeons/underways-survey.md) and both views through the keeper’s window. | `the_first_visit_has_two_dry_routes_at_both_splits`, `the_deep_roads_are_dry_and_continuous_in_both_directions`, `read_directions_from_the_floor_in_front_of_each_sign` |
| Telegraph a straight lunge | `Host::hunt_tick` locks the lane once. Use `Fight::sweep_lane` for contact, `ai.json` for timing and `Host::apprentice_trail` for the body, warning and guest view. | `the_host_locks_the_warning_before_any_hit_and_late_guests_see_it`, `a_sweep_hits_once_and_respects_cover_height_and_aggro_off` |
| Author a relic encounter | Use bestiary boss sheets and seeded loot, Warren camps, and `dungeon::landmarks` on the land worker. Give a mouth a separate `pin` if its site already marks a survey. | `relic_fights_have_one_live_home_each`, `the_four_expeditions_pay_in_either_order_and_the_hunts_are_optional`, `walk_authored_wings` |
| Make a dungeon casting's stone stop walkers (facing, copings, kerbs, slabs) | lay each unbroken run into a mesh of its own and `Casting::solid` it (the box round what was laid); a turned or tilted piece goes in `Casting::turned` → `Casting::publish` → `World::add_collider_box` | `the_facing_stops_walkers_below_and_carries_them_above`, `fang_walks` |
| Give a place its own way of building: plan and roof of its rooms, section of its passages, the rock it breaks in, a stone for one room or wing | [Forms](docs/dungeons/forms.md): `build` on the warren, a wing of it, a delve or a hollow; `form`, `way`, `rock`, `lining` on a piece → `areas/src/dungeon/form.rs`. A new place gets a look no other has | `a_built_room_has_its_corners_and_its_roof`, `aisles_open_between_their_piers_and_ledges_carry`, `every_passage_has_room_to_walk_and_a_section_of_its_own`, `a_place_is_built_to_its_forms_and_can_be_walked` |
| Carve branching rooms and passages | [Excavation recipe](docs/dungeons/excavation.md) → Warren pieces. Delves share the spur builder via `delves::vary`. | `hollow_sun_interior`, `walk_authored_wings`, `delve_seed_sweep_records_failures` |
| Generate a starter dungeon | `Warren::hollows` → `EncountersFile::dungeon_camps` | `every_starter_has_distinct_seeded_connected_hollows` |
| Build a moving cage or a dungeon hoist | [Bel-Khaz](docs/dungeons/bel-khaz-implementation.md) → `dungeon::hoist`, shared host checkpoint in `hoist::clock`, Engine kinematic support. Keep the station gates, passenger deck and plate on one sampled phase. | `hoist::tests`, [Great Shaft cameras](calibration/great_shaft/README.md) |
| Unlock a dungeon gate, pull a sluice or claim a cache | `Intent::Interact` → `Host::interact` | `bars_admit_sight_but_reject_reach_and_open_only_from_inside`, `a_split_party_can_finish_after_the_seal_finder_disconnects`, `a_sluice_survives_rejoin_without_rearming_its_cache` |
| Check cover at spell release | `Fight::finish_cast` and `Ability::caster_pulse` | `malrik_can_be_dodged_behind_the_table_without_an_immediate_recast`, `bell_checks_each_player_at_the_toll` |
| Animate a door | `Doors::request` then `Doors::update` for manual entry, `Travel::step` for latches, `doors::hinged` for both pivots | `hinge_stays_put_and_a_second_walker_holds_the_door`, `opening_travels_but_rejoining_never_replays_it` |
| Reach a named person on the same floor | `interaction_distance` | `the_tree_house_shop_cannot_be_used_from_below` |
| Read a character, creature or garment file (once for everyone; a finished copy goes out of RAM with `AnimatedModel::pack`) | `character::model_shelf::load` | `a_file_is_shared_while_used_and_goes_when_idle` |
| Read or change who a unit is angry at | `fight::threat::Threat` (`set`, `add`, `clear`) | `threat_keeps_only_those_it_is_held_against` |
| Make a garment, put it on every people, dye it | `tools/garments/` → `assets/metahuman/tailored/` → `tailored::Carrier::garment` and `Dyes::apply` in `Closet::dress_layered` ([how](docs/GARMENTS.md)) | `a_garment_carried_to_its_own_body_stays_where_it_was` (slow), `every_garment_is_fitted_to_the_player_and_every_base`, the clipping gate |
| Make faces differ (shape, skin, brows), or put something on a head | `character::roll_face` for every random face. `Look::face` holds `feature.NN` weights that `features::shape` works into the head while dressing. What is put on a head later is carried to the head as it is (`outfit/tailored.rs`). `Look::complexion` → `skins::wear`, by `data/looks/skins.json`. Look at them with [`faces`](calibration/faces/README.md) | `random_faces_of_every_base_are_different_people` (slow), `what_sits_on_the_head_goes_along_and_what_hangs_far_off_stays`, `every_skin_offered_is_one_of_a_kind_and_its_files_are_there` |
| Draw hair and beards as strands | `portrait::strands::comb` over `assets/hair/` (`tools/hair/strands.py`) | `a_closed_layer_frays_at_its_edge_and_covers_inside_it` |
| Fit the player's exposed tunic | `Wardrobe::fitted` and `Closet::dress_layered` | `every_player_export_has_a_non_inverting_fit`, `starter_leggings_stay_covered` |
| Compare worn gear with a reward or bag item | `Inventory::is_upgrade` | `upgrade_marker_obeys_budget_and_eligibility` |
| Apply a player action | `Host::apply_intent` | `running_forward_goes_where_the_player_faces` |
| Check party membership or send a guest action | `Host::in_party`, `GuestSide::act` | `party_chat_reaches_the_companion_and_its_reply_returns_through_the_host` |
| Read or change faction standing | `Host::standing_of`, `Host::change_standing` | `faction_updates_stay_in_the_host_and_keep_the_wire_format` |
| Check that guests and saves still hold what the host does, after a change to the fight, the wire or the save | `game/tests/fuzz.rs`, a random party ([how to run it](docs/TESTING.md#a-random-party)) | `a_random_party_stays_the_same_over_the_relay`, `a_random_party_stays_the_same_on_the_game_server` (slow) |
| Interpret an addressed travel request | `Travel::hear` on the guest | `party_chat_bounds_and_addresses` |
| Make any item (kill drops, chests, vendor wares, quest rewards, a new character's weapon, the first-return prize, conjured weapons, named items, test kits) | `Rules::loot(&LootSource, seed)` (`rules/src/loot/source.rs`), the one loot function; each source's rules in its file under `rules/src/loot/`, every item's numbers from the private `build_item`. A new way to find gear is a new `LootSource` variant, never a roll elsewhere. The overview page: `cargo run -p solvane_sim --bin loot-rules` (systems/LOOT.md, Tools) | `every_source_makes_its_loot_and_has_a_section_on_the_rules_page` |
| Apply kill credit and roll creature drops | `Host::reward_kill` → `Rules::loot` (`LootSource::Kill`, a veteran through `DropContext::veteran`) via `Rules::equipment_roll` | `only_carriers_roll_full_gear_even_when_bonus_armour_and_bags_are_certain`, `equipment_rolls_stay_private_to_the_kill_roller`, `ironmaw_personal_claims_survive_guest_sync_and_reload` |
| Let a mob carry a weapon (seen in its hand, left in its loot), or give a kind of fighter others | `data/loot.json` `arms` (kins, creatures) → `LootSource::Carried` → `Host::carried` (a seed per mob, `host_arms.rs`) → `MobArms` (`mob_arms.rs`: ages a Worn one, hangs it) in the fist of `bodies::arms::Hands`, or a humanoid's fingers. Never a weapon that is only drawn | `what_a_mob_holds_lies_in_its_loot_and_the_next_brings_its_own`, `most_carry_worn_weapons_and_higher_levels_carry_better_ones`, `every_creature_can_hold_what_it_may_carry` (slow) |
| Place and claim exploration treasure | `dungeon::delves::treasure::survey` on the land worker, `Rules::loot` (`LootSource::Treasure`), existing fixture latches; a cache opens its loot window through `LootClick::fixture` and is taken thing by thing by `Host::loot_cache` (taken marks ride the opened list). Tune `data/world/treasure.json` and `data/loot.json`. | `wilderness_treasure`, `a_relic_cache_opens_a_loot_window_and_is_shared_thing_by_thing` |
| Give a kind of item its own effect, or make a new item stat count | `items.json` base `property` → `Rules::item_property`; `ItemStat::takes_effect` → `gear::gear_status` (hidden passive `worn_gear`) → `Rules::worn_gear` | `everything_that_drops_does_something_even_when_plain`, `a_plain_reliquary_puts_its_bane_on_the_wearer`, loader refuses `StatUse::Unread` stats |
| Add equipment magic | `Rules::item_aspect` checks the base. Use ordered `Proc.effects` for automatic combat actions, `Avatar::disguise` for the visible people and `Rules::gear_motion` for boots. Keep effects derived from equipped gear. | `one_item_trigger_fires_repeated_effects_in_order_and_spends_one_cooldown`, `worn_disguise_covers_a_spell_until_removed_or_broken`, `footwear_changes_only_the_wearers_run_and_ground_jump` |
| Record a first boss pickup | `Host::loot` | `ironmaw_full_bag_does_not_spend_a_guarantee_or_steal_another_pile` |
| Find and order your living summon | `Fight::pet_of`, `Intent::Pet` → `Fight::command_pet` | `pet_orders_are_owned_and_checked_before_the_guest_sees_them` |
| Launch a spell from a tear | Rifts::open binds the cast to its source | rift_origin_is_shared_by_the_lens_and_spell |
| Time combat visuals and share auras | `Stage::push` → `Stage::due` → `SpellFx::on_event` | `breaking_aura_waits_for_the_visually_staged_hit_on_its_owner`, `aura_lifetime_uses_the_recipient_even_for_simultaneous_effects` |
| Price a spell and preview readiness | `Combat::cost_at` and `Fight::ability_states` | `teaching_a_spell_early_can_preserve_its_later_mana_cost`, `slot_readiness_matches_scaled_cost_and_only_checks_sight_once` |
| Strengthen a pet by augments on its summon | `Rules::pet_boon` → `Sheet::pet_boons` → `Fight::summon_sheet`, `refresh_pet_boon` | `pet_augments_hold_while_the_pet_lives` |
| Restore an owned summon | `Fight::restore_pet` | `pet_save_restores_only_the_current_living_summon` |
| Checkpoint or close a playable character | `automatic_save` → `checkpoint::Snapshot`. Timed saves use `checkpoint::Writer`, explicit writes drain it first. | `closing_always_requests_save_and_quit_even_between_checkpoints`, `autosaves_are_ordered_and_drain_on_exit` |
| Hurt a player who lands from a fall (water, climbing and levitation break it) | `Host::report_motion` → `Host::fall_hurts` → `World::fall_harm` | `falls_hurt_gently_and_only_a_huge_drop_kills`, `water_and_climbing_break_no_bones_but_letting_go_does` |
| Calculate live and predicted mana recovery | `Recovery::new` | `meditation_breaks_on_activity_and_empty_mana_never_stalls` |
| Save a visiting character | `Host::character_save` | `guest_keeps_home_and_progress_across_autosave_and_exit` |
| Recruit a local companion | `Folk::posts` → `companions::Roster` → `Host::mark_companion` | `recruit_posts_fit_the_real_towns_and_leave_room_for_guards`, `roster_round_trip_keeps_originals_and_cancels_exit_on_error` |
| Change difficulty | `Host::choose_difficulty` → `Fight::set_difficulty`, `Rules::power` | `difficulty_follows_host_across_camps_mirrors_and_character_saves` |
| Show everything about one ability with the dojo beside it (right-click an ability, one learned, a new character's) | `AbilityDialog::request` (`ability_dialog.rs`, its queue and `knows`) → `PlayLoop::ability_dialog` → `Dojo::show` / `Dojo::frame` (`dojo.rs`: a named space drawn through `World::set_screen_view` into the window's `pane`) over `ability_sweep::drill::Drill` (a private host, the sweep's plan) | `the_drill_uses_its_ability_again_and_again_on_who_it_needs`, `a_new_character_sees_every_ability_and_then_only_those_it_learns`, `SOLVANE_DEMO=dialog` |
| Describe a class at a chosen level (creation's class overview) | `class_overview::overview`, `spell_card::details` and `PetInfo` | `every_class_overview_grows_with_level_and_names_its_pets` |
| Show a GM what the land is made of on the world map | `world_map::GmSource` (play preparation) → `gm::Surveyor` (samples the window in view on background threads) → `GmMap` (panel, washes, marks; a new wash is a `gm::Layer`, a new land flag a bit on `gm::Sample`) | `reach_stops_at_cliffs_and_finds_shut_in_tops`, `contours_follow_the_interval_and_skip_water` |
| Route window input | Engine `ui.window` | `windows_go_through_ui_window`, `party_chat_keyboard_focus_send_and_cancel` |
| Give a dungeon its own stone, loose stones and faint light | `lining` on the warren → the paint's `linings`; `data/looks/dungeons/stones.json` by lining → `cave_litter::Stones`; a hollow's lamps and air in `hollow_lights.json`; `gloom` in the dungeon's looks → `gloom.rs` → Engine `World::set_under_land_light` | `every_lining_has_a_stone`, `sewer_linings_share_layers_and_leave_natural_caves_alone` |
| Strew a dungeon's floors with things of its own (bricks, ore, potsherds, roots, candle stubs, bones), or add such a thing | `data/looks/dungeons/strewn.json`: `things` (model in `game/assets/props/litter/`, sizes) and, by lining, the share of the floor and which things by weight → `Strewn::load` → `areas::litter::litter` → `cave_litter::prepare_litter`. A new lining needs a line there | `every_lining_is_strewn_and_every_thing_has_its_models`, `a_room_is_strewn_from_its_own_list_by_weight` |
| Clad a wall whose shape is carved (a pillar, a window, a gun port, a rib), or hang a prop from a roof | `landmarks/room.rs` `Room::{wall, air, crest}` finds the wall as carved; `hung`, `up_m`, `roll_deg` on a dressing place | `sheared_spire_interior`, `silver_sovereign_interior` (slow) |
| Raise a tower of rock over a dungeon and show its masonry from afar | `raises` on the warren (`RaiseForm`) with a monument of kind `shell` round it (`areas/src/monuments.rs`, `game/src/monuments/shell.rs`); its `mouth` keeps the way in open | `a_shell_fits_the_rock_a_dungeon_raises` |
| Set groups of props along a dungeon's walls | `dressing.clusters` (and `bare` rooms) in its looks → `hollow::along_walls`, which keeps lamps, landmarks, gates and walks clear | `groups_line_a_hall_and_leave_bare_rooms_bare` |
| Shape a dungeon casting that is not masonry (roots, toadstools, beams, hoops, bosses, crystals) | `dungeon/landmarks/forms.rs`: chamfered, closed, coloured by the point; a fire goes in `Casting::beds` → `light_beds`, never a cone | `forms` tests, `no_face_of_a_forge_casting_flickers` (slow) |
| Stand a prop in a dungeon (new or remade: `python3 tools/prop_feet.py` measures its foot into `data/looks/dungeons/feet.json`) | `DressingBatch::prepare` → `settled` lets it into a slope and moves it back from an edge | `what_stands_in_a_dungeon_stands_on_all_of_its_foot` (slow) |
| Put something on a dungeon's floor, or ask how high that floor is | `Warren::drawn_floor` and `drawn_open`: the floor as the voxels draw it and feet meet it. The carved shape (`open`) can lie half a metre off | `a_floor_is_where_the_voxels_draw_it`, `litter_lies_on_the_floor_never_on_a_shelf_of_the_wall` |
| Add trim, a landmark or furniture to a town | No two faces in one plane: let a piece stand 7 mm proud, sink its foot, or end it inside the other. Blocks of a ring or a course that overlap at a corner or a bend: every other one 12 mm higher, wider or deeper. Collect the drawn meshes with `flicker` (`game/src/flicker.rs`) | `towns::architecture::tests::no_face_of_a_town_flickers` (slow, `FLICKER_TOWN=<id>`), `dungeon::faults::no_face_of_a_dungeon_flickers` (slow, `DUNGEON=<id>`) |
| Tell what happened in the world | `Host::emit` → `Journal::push` (`host_journal.rs`: the game's events, the last lines and the guests' list are private there). A guest's copy that changes itself does so between `Journal::hush` and `unhush` | `a_hushed_change_leaves_no_line_even_when_the_last_lines_are_full` |
| Track awake mobs and sleep distant camps | `Host::awake_mobs`, kept by `Mobs::set_gone` (`host_mobs.rs`: `Mob::gone` and the awake set are private there and change together) and `Host::sleep_tick` (`camp_dist` vertical gating for `camp.y`, 128 m cell index `camp_cells`) | `awake_mobs_stays_synced_across_lifecycle_and_coop`, `underground_camp_uses_vertical_gating_for_wake_and_sleep`, `sleeping_camps_skip_life_and_patrol_ticks` |
| Materialize sleepy camps lazily and recycle unit slots | `Host::register_sleepy_camp` → `Host::materialize_camp` / `Host::dematerialize_camp` (`host_spawner.rs`) over `Host::free_units`, `Host::dead_timers`, `Fight::park_unit` and `Fight::recycle_unit` | `lazy_camps_allocate_zero_units_upfront_and_dematerialize_cleanly`, `sequential_camps_recycle_exact_unit_slots_with_clean_combat_state`, `tombstone_respawn_timers_survive_dematerialize_save_and_restore`, `coop_slot_recycling_makeover_and_late_join_snapshot`, `fixture_actor_unbinds_and_rebinds_across_sleep_and_slot_recycling` |
| Add a war or a stretch of one, or change how a front runs (two camps that fight without end, a line that moves, the side a player takes, whom a side takes: `takes`, a `StandingGate`) | `data/world/veridia/fronts.json`: a war is a chain of `stretches`, each with levels, ground (`field`) and two camps of its own on `map.json`; its `works` (pickets, lookouts, clashes, graves in the country round it) get their ground from the example `front_works` → `areas/src/fronts.rs` (`Front`, `Work`, the ranks, the waves) → `host_front.rs` (`front_tick`, `front_walk`, `front_blow`, `front_fall`, `front_push`); the camps' looks in `camps/war_camp.rs`, the gauge and map mark in `front_ui.rs`. See one alone in a minute with the example `war_front` ([how to look at it](calibration/war_front/README.md)) | `the_war_never_ends_and_stays_between_the_camps`, `a_clash_flares_up_again_and_again` (slow), `a_war_has_a_stretch_for_every_level_on_its_way`, `the_stretches_of_a_war_hang_together`, `helping_a_side_pushes_the_line_and_a_fallen_champion_breaks_it`, `each_people_can_only_stand_with_a_side_that_takes_it`, `a_stranger_is_let_be_until_a_blow_takes_a_side_and_the_oath_fades`, `the_ranks_find_no_solid_thing_in_their_way`, `soldiers_stand_clear_of_the_things_at_a_work` |
| Let two bands fight somewhere on the open land | one recipe with creatures of two feuding factions and no `faction` of its own (`data/areas/camps/skirmish_*.json`), a line in `habitats.json` and in the regions' `life`. How many there are follows from `territory_m` (their spacing) more than from `per_km2`; count them with the census | `every_region_lives_at_every_level_of_its_band`, `a_skirmish_is_two_bands_that_feud` |
| Add a gentle world event (one at a time, a sound and a map mark, nothing lost if ignored) | A `Kind` in `rules/src/happenings.rs` and its lines in `data/events.json`; the place from `host_events.rs` `Planner`; what is seen in `game/src/events/`, from `EventsState` and the world clock alone. See [World events](systems/EVENTS.md), shoot with [`world_events`](calibration/world_events/README.md) | `a_star_falls_leaves_its_crater_and_goes_when_its_time_is_over`, `a_star_is_the_same_for_a_guest_and_after_a_reload` (slow), `nothing_an_event_puts_up_hangs_in_the_air_or_flickers` (slow, `EVENT=<part of its name>` for one) |
| Let the sea fall somewhere for a while | `Happening` → `EventsFile::ebb` → `Continent::tide` (whole near its middle, nothing farther off) → Engine `World::set_tide`; a new beach goes in `tide.shores` of `data/events.json` | `every_shore_falls_dry_at_the_lowest_tide_and_no_harbour_does` (slow) |
| Find a long way for animals over land or through the sea | `host_herd.rs` `Country::{way, stag_way, pod_way}` (the cheapest line over a lattice laid along a heading), then a pose that is a pure function of the way and the clock, so no seat is told anything (`rules/src/happenings/{herd,stag,whales}.rs`) | `events_find_their_places_among_the_real_camps`, `whales_find_deep_water_along_the_real_coasts` (slow), `every_beast_walks_its_way_forward_and_comes_to_rest_on_it` |
| Bring a trader who comes and goes with an event | a person with the post `event:<kind>` in `quests.json` → `Host::keep_captain` (feet on every seat, by the clock), `Folk::captain_near` (the body); odds of a trade's own: `rarity` in `economy.json` | `every_landing_has_deep_water_all_the_way_and_dry_sand` (slow), `the_captain_sells_only_while_the_stall_is_up` |
| Raise a volcano, or lead its lava another way | `data/world/<world>/volcanoes.json` and a place of the map with the same id → `areas/src/continent/volcano.rs` (`Volcano::raise` for the cone, crater and channels, `lava` for the level of the melt); `Continent::lava_near` keeps camps, patrols and events off. Bake the atlas after | `volcano` tests in `areas` |
| Change how lava, its smoke or an eruption looks and sounds | `game/src/volcano.rs` (`VolcanoShow`: all from the land and the world's clock, so nothing is sent to guests): `lava.wgsl` the crust, `sheet.rs` its mesh, `blocks.rs` the broken rock, `plume.rs`, `fire.rs` fountain and bombs. Alone in a minute: `SCENE=volcano` ([how](calibration/volcano/README.md)) | `it_erupts_by_the_clock_and_grumbles_between`, `no_lava_and_no_block_of_it_flickers` (slow) |
| Lead lava through a dungeon (a canal, a moat, a stream from a lip, with bridges) | `lava` on the warren → `areas/src/dungeon/melt.rs` (the bed, the bridges, `Warren::lava_level` for the burning, `by_lava` to keep things out) → `landmarks/melt.rs` (kerb, culverts, melt, stream, lamps) and `dungeon/embers.rs`. Keep it to the walls: mobs do not walk round it. Look: `SOLVANE_FORGE_ROOMS` in [the Great Shaft](calibration/great_shaft/README.md#lava) | `lava_runs_in_its_bed_under_the_bridge_and_into_the_wall`, `forge_interior` (slow) |
| Burn whoever stands in lava | `Space::in_lava` (the land's answer) → `Host::lava_tick`; `lava_pct_per_tick` and `lava_tick_s` in `data/world.json` | `lava_burns_at_the_first_touch_and_kills_who_stays` |
| Change the land while the game runs (a crater) | `Continent::craters` for the height, then Engine `World::refresh_land` over the box | `solvane_base::crater` tests |
| Change how fast characters level in a world (the title's XP drum, ×0.2 to ×2) | `solvane_rules::XpRate` in `Options::xp_rate` (the standalone server: `--xp` in `server_mode.rs`) → `Host::set_xp_rate`, applied once in `Host::grant_xp`; guests get it with the world, and a reward shown is multiplied by `Host::xp_rate`. The curve itself stays in `progression.json`. The drum: `game/src/title/xp_drum.rs` | `the_xp_rate_scales_what_is_earned_and_what_a_quest_tells`, `the_drum_stops_at_every_rate_and_at_both_ends` |
| Add or change a setting of the standalone server | `ServerArgs` in `game/src/server_mode.rs`, and its steps in `server_launcher/choices.json` (the window draws whatever is there). What the window understands of the server's console lines is `Server.hear` in `server_launcher/server.py`: change a line there too | `the_launcher_offers_exactly_what_the_server_takes`, `server_launcher/test_server.py` |
| Tune wilderness density and survey the result | `data/world/veridia/regions/*.json` + `data/areas/habitats.json` → `CellPlanner`. Title switch in `game/src/title/population.rs`, host preference in `Options::population`. See [the census](docs/WILDERNESS.md) before changing weights. | `presets_keep_homes_across_cell_boundaries`, `wilderness_census` (slow) |
| Stream overland packs/patrols on demand per 128 m cell and evict distant cells | `life_camps::fixed_camps` + `CellPlanner::eval_cell` (`areas/src/overland_cells.rs`, `overland_cells/homes.rs`) → `OverlandStreamer::sync` (`host_overland.rs`) → `Host::prepare_camp → Host::install_camp` / `Host::evict_sleepy_camp` (stable `(camp_id, slot)` tombstones in `dead_timers` / `cold_dead`) | `eval_overland_cell_is_deterministic_respects_clearances_and_is_not_a_grid`, `overland_stream_materialize_dematerialize_evict_and_return_stays_bounded`, `overland_tombstone_survives_full_cell_eviction_and_world_save_restore`, `coop_two_player_bubble_union_loads_and_evicts_independently`, `safe_arrival_guard_skips_hostile_packs_on_top_of_teleporting_player` |
| Stream dungeon encounters, patrols, bosses and town watches | Use `Host::population_players` for all observers. Index sources in `host_population.rs` via `OverlandStreamer::with_encounters` / `add_watch`. Keep remote populations static. The worker resolves nearby floors, then the host checks proximity again before installation. Whole-world placement belongs in offline tests. | `distant_and_deep_rooms_never_probe_or_register_until_visited`, `failed_route_is_atomic_and_does_not_block_neighbours`, `all_population_sources_resolve_on_real_floors` (slow) |
| Load creature variants and retire idle rigs | `CreatureLooks::model_for` → `far_life/residency.rs` → `CreatureModels::load_one`. Only surface camps request far crowds. | `underground_models_load_without_a_crowd_and_retire` (slow) |

For new abilities, compose existing `Effects` in data first. Keep activation,
payment and resolution in the [shared ability path](docs/ARCHITECTURE.md#ability-execution).
Keep ability IDs out of gameplay branches, and out of the presentation tables too
(`data/fx.json`, `data/sounds.json`, `data/looks/clips.json`): looks, sounds and clips follow
from the effects an ability combines, never from its id (Arnd, 2026-12-20). An ability that needs
something the rules cannot give it gets a different effect (`school`, `sung`), not an override. Run `python3 tools/check_abilities.py`
and a behavioural test for the combination. The fast test runner checks the
same call sites. A new effect kind should work for any ability that uses it.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for party message flow.

## Short functions

A function longer than 150 lines fails the check (`python3 -B tools/fn_length.py`, a second, no build).
The long functions that were there before the guard (2026-12-16) are listed in
`tools/fn_length_baseline.json`: they may shrink but never grow. When you add to one, put what
you add into a function of its own with a name that says what it does; after shrinking one, run
`python3 -B tools/fn_length.py --update`. Never add an entry to the baseline by hand.
`--top 30` lists the longest. Long functions are merge hotspots when several agents work here.

## Show actions and state graphically

Prefer recognizable icons and visual state cues wherever they convey the meaning.
Give controls a short tooltip with the action and any reason it is unavailable.
Keep text for details a picture cannot convey. Use the existing skin and icon
recipes in `tools/icons/` and preload HUD art during loading.

## Garments and outfits

Before you make or change a garment or an outfit, read [docs/GARMENTS.md](docs/GARMENTS.md): layers,
what dressing cuts and keeps, skirts and rigid pieces in motion, mesh hygiene, and the slow checks
(clipping gate, leg holes) with how to look at the result.

## Running the game in a test

[docs/TESTING.md](docs/TESTING.md) is the guide for any agent that runs the game to check a change:
how a test run steers the character (intents, `Host::put_player`, the `SOLVANE_DEMO` scripts and
how to write a new one), start places and camera switches, verify runs and their reports, logs,
cheats, and the rules for runs on Arnd's PCs. Keep it up to date when you add a demo or a switch.

## The main thread stays clear of heavy work

Standing order for every change, including startup, menus, loading and transitions. Keep work
off the main thread whenever practical. Remove redundant work first, overlap independent
preparation on bounded workers and publish results on the owning thread in small steps.
Poll unfinished jobs without blocking frames. Preserve readiness checks, deterministic
ordering, error handling and safe shutdown. Flag expensive work that still needs the main
thread and explain why.

Arnd (2026-12-07): no hitches. A frame at Oakhaven takes about 8 ms; anything that makes one
take 25 ms shows.

- **Nothing heavy on the main thread while the game plays**: no file reads or decoding, no mesh,
  model or texture building, no town, herd or creature made in one go when the player comes
  near. Prepare it on a background thread before it is needed (Engine: `Mesh::prepare`,
  `World::spawn_lod_prepared`, the stream's own workers; mark your own thread with
  `engine::parallel::background_thread()`), then hand it to the world in small pieces, a few
  per frame. Loops over many things on the main thread go through Engine's frame threads,
  never `rayon` (`par_iter` from the main thread can stall a frame for 15 to 33 ms on Windows).
- **The guard:** the game writes `hitch.log` beside itself (the folder it runs from; this
  session only): every frame of 25 ms or more with its slow steps, the game's own parts by
  name (`Parts` in `game/src/main.rs`: give a new part of the update its own
  `parts.mark(world, "<name>")`), and the main thread's CPU time per phase. Far less CPU time
  than the phase took means it waited (another thread, a lock, the GPU driver, a core); about
  the same means it worked, and that work is the offender.
- After a change that loads or builds anything while the game runs: play through it (or run a
  demo) on a real GPU and read `hitch.log`. After loading it should be empty.

## Test runs start mute

Arnd (2026-12-08): a test run of the game on his computers must not make a sound. A demo
(`SOLVANE_DEMO=...`) or verify run is mute by itself; any other test run of the game sets
`SOLVANE_MUTE=1`. `SOLVANE_MUTE=0` lets a test run be heard, when hearing it is the point and
Arnd knows. The switch is Engine's own mute (`game/src/main.rs` `muted()`): music and sounds
still load and play, unheard, so a missing file still fails. Do not mute in any other place.

## Tests and the check before merging

- **CI runs locally.** GitHub CI delays became a bottleneck. Fetch `origin/main`,
  integrate it into the PR branch and check the version and changelog. Run
  `python3 tools/check.py` from the repository root on the exact revision to merge.
  It checks function length, the player manual and the fast tests. Only exit 0 is green.
  Record the local result in the PR. GitHub's CI workflow is manual only.
- **Merge when the work is ready.** After a green local check, squash-merge the PR
  directly into `main` with `gh pr merge <number> --squash --match-head-commit <tested-sha>`.
  Skip the merge queue. Do not wait for GitHub CI, review or separate permission from Arnd.
  If main advances or the PR changes, integrate the latest changes, recheck the version
  and rerun the local check before merging.
- **Slow runs** in an agent's own cloud container need no approval when expected to finish
  within 30 minutes. Ask first for longer runs and for runs on Arnd's PCs.
- **A fast test finishes in 100 ms or less** (Arnd, 2026-12-11; this rule comes first). Every other
  test is slow: `#[ignore = "slow: <why>"]`. A test that needs a shared fixture taking longer to
  build (a whole continent, the world life plan) is slow too. Run slow tests locally with
  `cargo test -- --ignored` when needed. Verify runs (`tools/verify.py`) are slow too.
  A slow suite never starts on its own.
  The limit keeps the tests from inflating. A really important test may stay over it for a good
  reason (Arnd, 2026-12-22): write `// Over budget: <reason>` in the line above its `#[test]`, and
  the check prints it with the reason instead of failing.
- **Test budget: 2 minutes**, and Arnd counts the whole run. `python tools/fast_tests.py` (part
  of the check) times every test on its own and fails any over 100 ms without a written reason, and the whole run past
  2 minutes. Never raise either limit to fit a test: make it lighter or make it slow.
- **The fast tests build the game's crates at opt-level 0** (dependencies at 3) and skip the
  examples (the slow job builds them). The ci workflow, when started by hand, checks out only
  what the fast tests read (no MetaHuman files, world bible or calibration but its crates'
  sources): a test that reads a new file outside that checkout needs its folder in the sparse
  list in `ci.yml`.

## Never design a 3D scene without a reference

For new land, follow [Building a playable continent](docs/CONTINENT_CREATION.md)
from the first journey through travel, route checks and visual review.

Use the [scene quality bar](docs/SCENE_QUALITY.md) when planning and reviewing
any environment, including generated terrain, roads, caves, rooms and encounters.
Check the ordinary route and the reverse view alongside the hero frame.

Every 3D scene, area, POI recipe or calibration shot is built against a reference picture
**before** it is judged: the everyday views as well as the hero views.

0. Before any blockout or rendering code: draw a few **concept views from the description
   alone** (the bible text, the image model with no input picture, a game camera). They are
   inspiration for composition, not a spec: how the big shapes cross the view, what frames the
   foreground, where the landmark stands, what structures the land. Keep them in
   `calibration/<scene>/concept/` with the prompt and a short list of what they teach, and lay
   out the scene with that list in hand.
1. Block the scene out in Engine and shoot it (`python <Engine>/tools/verify.py <scene>
   --manifest-path Cargo.toml`, see `calibration/README.md`).
2. Paint it over: give that frame to the image model (Meta Muse through OpenRouter, `--ref`)
   with "repaint this same frame, same camera, keep every shape", plus the art direction from
   `world_bible/05_visual_art_and_engine_direction.md`. The result is a target from the same
   camera, so it is reachable and can be measured against the frame.
3. Keep the references beside the scene: `calibration/<scene>/reference/` with a README that
   records the prompt, the model and which frame each picture repaints.
4. Shoot again after every pass and compare side by side with the reference. The difference is
   the work list; what Engine cannot draw becomes an Engine feature.
5. Generated land (areas): besides the hero view, paint over several random player-camera
   frames of the walking audit, so the bulk of the world has a target, not only the postcards.

A paint-over keeps our layout, so it cannot say whether the layout is dull: that is what the
concept views (step 0) and the walking audit are for. A paint-over is a target, not a spec:
check it against chapter 05 and against play (paths stay readable) before chasing it.

A scene without a reference is not ready to be built, only blocked out.

## Almost nothing is smooth

Rock, earth, walls, floors, wood, bark, cloth and metal are broken up at every scale: chips,
cracks, grain, joints, wear, stains, and small things lying about. A smooth surface or a bare floor
is an exception, kept on purpose for things that really are smooth (polished stone, glass, still
water, a magic surface). When a shot looks clean beside its reference, the missing detail is the
work list: relief in the shape, a texture set with a normal map, and dressing and clutter placed by
rules. A reference usually holds many times the detail of a first pass, so look for it, count it,
and close the gap.

(Arnd, 2026-12-11.)
