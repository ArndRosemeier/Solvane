# Solvane gameplay paths

See [Building beyond Veridia](EXPANSION.md) for map data, public gates and proposed first hours.

## Canonical spine

| Task | Use | Guard |
| --- | --- | --- |
| Connect a room, a well or a post in the Palace of the Thirteenth Hour | Veridia’s `thirteenth_hour.json` → `PalaceSurvey` → `Palace::survey` for lanes, floors, wells and glass. Use `Visit::update` for the arch in a shared world. | `the_palace_has_two_public_wells_and_every_room_connects`, `thirteenth_hour_quay_and_storeys` (slow), `pellas_breakfast_and_both_endings_survive_a_return_to_the_house` |
| Walk the inverted arch in the [Thirteenth Hour calibration](../calibration/thirteenth_hour/README.md) | `Arch::install` → `Arch::step` owns the walker, curved deck, local gravity, camera and spoon task. | `one_arch_owns_its_pull_and_both_turns`, `stopping_and_reversing_on_either_bend`, `walk_upside_down_then_return`, `a_ceiling_jump_cannot_take_the_spoon_in_midair` |
| Inspect or practise a power on request | Right-click or an explicit preview → `AbilityDialog::request`, `preview` or `overview` → `PlayLoop::ability_dialog` → `Dojo::demonstrate`. Starting and newly learned abilities never enqueue a preview. | `having_an_ability_available_does_not_request_a_preview`, `requests_queue_once_each_and_come_one_after_another`, `SOLVANE_DEMO=newcomer`, `SOLVANE_DEMO=dialog` |
| List a class’s powers | `Rules::class_spells` → `Rules::powers_by_level` for both overviews and Augments. Only learned powers on the sheet go in Augments and Action Bars. Resolve teachers with `QuestBook::field_lesson` and previews with `Dojo::demonstrate`. | `every_class_power_appears_once_in_level_order`, `the_manual_and_both_overviews_agree_on_all_powers`, `augments_list_just_the_learned_class_powers`, `a_new_character_can_watch_every_appearance_without_learning_it` (slow) |
| Place wild animals with surveyed homes or by density | `data/wildlife.json` `homes` or `per_km2` → `Wildlife::site` for both streamed groups and `Wildlife::find` (including GM Gate). Check the ground across the roam and escape routes offline. | `a_surveyed_herd_has_one_home_per_cell_and_no_random_spawns`, `starwing_uses_the_beast_book_in_the_meadows` (slow) |
| Turn roaming four-legged wildlife | `Wildlife::ready` hands the existing rig to Engine’s `Herds::add_rigged_animal`. The herd owns both the path and the turn. | `starwings_watch_alone_and_never_fight_back`, `a_dragon_and_a_stag_step_round_a_sound` (slow) |
| Give roaming wildlife the shared creature gestures and falls | Set `shared_moves` in `data/wildlife.json`. `Wildlife::prepare` → `Stands::roaming` → `BlowBook::gestures` and `bodies::falls`. One set of clips serves the herd and the individual graph. | `starwings_watch_alone_and_never_fight_back`, `starwing_uses_the_beast_book_in_the_meadows` (slow) |
| Connect the Indoor Seam to the Low Shift | `continent::holds::SEAM_FACE`, `SEAM_HALF` and `SEAM_Z` set the forge grade, adit and buttress clearance. The matching walk-in survey is in `data/dungeons/low_shift.json`. | `low_shift_adit_walks_from_the_hall_into_the_carved_drift` (slow), `low_shift_keeps_the_haul_road_quiet_and_the_payroll_hidden` |
| Drop a carried stack or pick it up again | `Host::drop_candidate` → `Intent::DropItem` / `PickUp` → `host_ground.rs` → `Inventory::apply`. Read with `Host::ground_loot`. | `a_drop_keeps_wear_and_only_the_host_can_restore_it_once`, `only_the_owner_can_reach_a_drop_before_its_deadline` |
| Choose the forward travel run and time its steps | `run.travel` → `player_rig_as` and `travel_stride`, with `ClipBook::footfalls` for contacts | `travel_run_uses_the_scaled_stride_and_its_own_contacts`, `travel_run_lands_on_alternating_feet_without_bounding`, `every_walk_and_run_steps_once_per_foot_each_loop` |
| Send the initial co-op world or a resync | `HostSide::publish` → `solvane_coop::Host::snapshot` → `snapshot::pack`, then `Guest::poll` in tick order | `one_relay_state_round_trips_and_rejects_bad_data`, `a_full_world_opens_once_and_a_late_guest_keeps_up` |
| Place remote scenery for a town | `Art::outpost` during landmark preparation | `cinderwick_trail_keeps_the_pins_and_return_lane_open`, `outer_isle_on_foot_from_the_first_ring_to_the_last_shift` |
| Add a rock span above ground | `LandLoader::with_chalk_window` → `Land::density` and `Land::solid_above` | `a_rotated_window_keeps_its_opening_and_its_bounds`, `CONT_VIEW=window` |
| Query several terrain levels at one location | Engine `TerrainColumn::new(&land, x, z)` over `Land::density` | `the_same_column_keeps_the_hollow_and_the_land_above_it` |
| Select the patch and dungeon sources | `land::game_continent` → `Warren::for_continent` | `drafts_never_inherit_veridias_dungeons`, `game_land_gets_its_dungeons_only_from_the_loaded_continent` |
| Resolve town and district architecture | `WorldMap::town_recipe` → `town_site` | `town_and_quarter_share_a_validated_palette`, `town_sites_use_the_same_style_for_the_whole_map` |
| Add an inhabited island | `WorldMap::shorelines` → `WorldMap::landmass` and `Host::validate_keepers` | `the_coast_mask_includes_islands_and_keeps_the_channel_open`, `every_inhabited_island_has_a_public_way_there_and_back`, `public_keepers_clear_the_real_stations` |
| Walk or restore a Concord span | `Concord::find` and `Concord::deck` via `MapTowns` | `concord_deck_rises_without_lifting_swimmers`, `cinderwick_working_port_and_concord_approach` |
| Place a neutral public keeper | `Person::station` → `townsfolk::station_spot` → `Host::validate_keepers` | `public_keepers_need_a_neutral_post_at_a_working_home_node`, `public_keepers_clear_the_real_stations` |
| Turn and read the bridge sight | `WorldSites::install` → `Host::install_tide_dial`, then `Host::interact`. `Instrument::sync_sight` limits the glimmer to the tide room on placement and every frame | `the_tide_dial_requires_a_personal_visit_below_the_span`, `tide_hand_aligns_before_the_glimmer_parts_and_never_replays_on_reload`, `the_third_glimmer_is_only_visible_from_the_low_sight` |
| Place a permanent embassy gate, mark it or walk through | `solvane_areas::embassies::markers` → `stations`, `WorldSites::install` → `Host::install_embassies`, `Host::report_motion` → `embassy_step` | `every_embassy_has_one_separate_signed_return`, `every_embassy_is_free_permanent_and_walkable_both_ways`, `the_circle_and_every_return_have_a_level_clear_lane` |
| Draw the globe in the title hall or Cinderwick | `WorldMap::land_mask` → `globe::brass` on a worker | `both_globes_follow_the_coast_and_the_same_city_pins`, `the_brass_globe_lifts_routes_clear_of_the_world` |
| Change what the wizards at the Way-Spires do (a gate to one's gravestone, on credit once per wizard; the one free way to an island without a gate), or find firm ground near any point below, on or under water | `gate_offers` and `serve_gate` in `game/src/host_keepers.rs`, through `Host::desk` and `Intent::Service`. What is owed: `Kit::gate_debts` by wizard, kept in the save. `grave_end` spreads out from the stone as one could walk or swim and never crosses a wall or a shut door | `each_wizard_gives_one_gate_on_credit_until_paid`, `no_gate_leads_behind_a_shut_door_and_none_is_charged_for`, `a_gate_finds_firm_ground_by_graves_all_over_the_world` (slow) |
| Learn a class ability or a trainer's field lesson | `Rules::class_spells` → `QuestBook::field_teacher` for `teaches` → `Host::learn_ability` | `each_calling_keeps_learning_through_the_last_fifty_levels`, `the_hall_lesson_cannot_be_bought_or_scribed_and_the_hand_in_teaches_it` |
| Handle pet attacks, charm time and release | Send orders through `Fight::command_pet`. Record threat with `Fight::record_threat`: the owner gets a share of all a pet earns, and `Fight::leave_quarrels` passes part of a lost pet's threat on (`threat_pet_share`, `threat_pet_lost` in `combat.json`). Read `Fight::charm_remaining` on host and guest. | `a_foe_remembers_the_owner_of_every_pet_it_lost`, `charm_attacks_leave_the_caster_on_every_victims_list`, `a_charmer_does_not_displace_a_tank_or_bypass_aggro_off`, `a_charmed_mob_on_a_guest_fights_on_its_owners_side` |
| Send a mob home after a chase | `Host::leash` → `Fight::reset` clears the encounter. Leave healing to `Fight::regen` at the ordinary rest rate. | `a_retreating_mob_mends_at_rest_rate_and_keeps_its_wounds_at_home` |
| Resolve Charm and Mez | `Sheet::immune_to` → `Fight::status_timing` with `CcRules::control_at` → host `Fight::check_controls`. Only `Fight::charm` and `free_charmed` change the bond | `charm_and_mez_can_break_only_on_their_own_checks`, `an_enchanter_can_root_a_released_pet_without_clearing_its_threat`, `a_druid_keeps_a_rat_four_levels_below_without_break_rolls`, `charm_timing_uses_the_level_gap_at_landing`, `the_first_charms_take_real_allies_at_their_training_levels`, `undead_binding_only_pierces_a_family_charm_ward`, `every_charm_respects_rank_even_far_below_the_caster` |
| List learned powers for augmenting, including rune shortcuts and the first-hour pilot | `augment_ui::abilities` takes the player's live fight sheet for membership and the class definitions for unmodified prices | `the_augment_book_waits_for_the_necromancer_to_buy_bone_spike`, `mastery_prices_and_effects_follow_each_tier_and_leave_on_a_swap` |
| Choose a mastery or award augment points | `Intent::Mastery` → `Host::choose_mastery` → `sheet_for` → `Rules::apply_mastery`. Use `Rules::augment_levels` for points | `mastery_changes_reach_the_guest_and_survive_a_character_save`, `each_mastery_tier_changes_a_character_as_soon_as_it_opens`, `points_come_only_on_levels_without_a_new_ability` |
| Wear a costume or call a harmless procession | A status effect's `StatusDef::pastime` → `Effects::appearance` for preview framing, `Forms::update` and `costume_scale`. Both disguises and followers use `Figure::show` with `FxBody` and `WildElement` for wisps, ghosts and elements | `pastimes_replace_each_other_without_taking_a_pet_slot`, `followers_round_the_corner_and_leave_the_old_trail_at_a_gate`, `every_form_is_a_creature_with_a_body_and_the_bear_is_one` |
| Take a ground jump or spring again with Cloud Step | `Intent::Jump` → `Avatar::request_jump` and `take_jump`, `JumpState::report` → `player_motion::jump` | `cloud_step_needs_a_trained_toggle_and_a_fresh_ground_jump`, `cloud_step_springs_at_the_apex_without_warping_or_shielding_a_fall` |
| Activate **any** ability (including instant skills, toggles, songs, utilities and AI) | Player intents → `Host::use_player_ability` → `Fight::use_ability`. AI calls `Fight::use_ability` directly. | `tools/check_abilities.py`, `abilities_go_through_intents_and_refusals_say_why` |
| Combine ability effects and augments | `Fight::land_part` → `Fight::apply_effects`. Present events through `fx::delivery` and `SpellFx::on_event`. | `unknown_ability_combines_damage_heal_and_real_augments_on_their_recipients`, `renaming_an_ability_keeps_its_delivery_and_plane` |
| Start walking on streamed terrain | arrival::Entry::poll for startup, Arrival::put and Arrival::tick for travel | entry_covers_the_first_physics_step, entry_never_times_out_the_players_ground |
| Prepare world entry | `Backstage::step` (LandLoader::step, camp props, monuments, towns, the start's dungeon), behind the title room and then the loading screen → `Backstage::take_stock`; CombatHud::poll_art with MapUi::poll_art | minimap_preloads_its_own_markers_once, two_caves_share_a_model_but_keep_their_own_places, camp_handoff_requires_loader_props_and_instances_each_material_once, entry_art_uses_the_drawing_paths_on_each_skin |
| Add bounties or parallel objectives | `QuestBook::eligible` checks `Kit::quest_access`. Use stable `objectives` keys, `Active::ready` and `QuestBook::payout` for both preview and payment. | `the_patrol_is_parallel_optional_and_paid_once_per_world_day` |
| Put away an optional quest reminder | `Intent::DismissLead` → `QuestBook::dismiss_lead`. Only `QuestBook::put_lead_away` records a dismissal, including after `abandon`. Read `QuestBook::leads` for journal, HUD and map. The giver still uses `can_take`. | `dismissing_a_lead_survives_reload_and_the_giver_can_still_offer_it`, `a_dismissed_tenant_leaves_the_tracker_and_map_even_when_pinned` |
| Offer and hand in quests | Player dialogue uses `Intent::Converse` → `Host::talk` → `QuestBook`. Preview the same `Rules::loot` (`LootSource::Quest`) as the host. Validate the entire claim before committing bags or progress. | `collect_hand_in_frees_the_last_slot_before_awarding_equipment` |
| Resolve remote town desks | `Host::guest_posts` → `MapTowns::service_posts` uses the renderer’s `town_posts` and floor resolver on a worker. | `guest_can_talk_without_streaming_a_town_on_the_host` |
| Credit personal study of a shared clue | `Host::can_study` and `QuestBook::on_discovery` | `veyn_clues_need_a_visit_but_the_cuff_choice_is_personal` |
| Time ash, flower beds, nave cures or the false sanctuary | `Host::interact` and `Host::hazard_phase` or `Host::votive_phases` | `pyre_clears_ash_for_every_seat_until_the_host_deadline`, `a_wipe_keeps_the_garden_bolt_but_never_refills_the_pyre`, `glasshouse_mist_alternates_and_stops_for_every_seat`, `votives_cleanse_only_the_matrons_plague_in_reach_on_the_host`, `prayer_marks_the_dangerous_half_and_spares_the_approach` |
| Place the abbey and walk its approaches | `Continent::cloister` then `veyn::Plan::prepare` | `only_the_road_frame_sets_the_cut`, `one_road_frame_and_shared_latches`, `veyn_walk` |
| Stream a town landmark | `MapTowns::prepare` → `landmarks::Art::spawn_some` and `SpringWater::bind` for contained pools | `landmark_solids_feed_both_sight_and_movement`, `spring_water_reuses_its_material_and_leaves_no_spray` |
| Fit web anchors at a cave | `Dress::pose` and `webs::Anchors::accept` | `web_pins_turn_with_the_mesh_and_fail_as_one`, `every_web_hollow_has_anchored_silk` |
| Clear the camera at a cave exit | `camera::eye` | `cave_exit_keeps_the_eye_below_the_overhang`, `both_player_cameras_use_the_swept_eye` |
| Carve a river or size a bridge | `Continent::bake_rivers` and `RiverNear::profile` | `rapids_keep_their_grade_and_fixed_levels`, `watch_road_stays_dry_through_the_rapids` |
| Place and animate camp walkers | `CampPlan::fit_spots`, `Host::life_tick`, `MobStride::advance` | `stalled_scout_releases_its_spot_and_resumes_a_real_walk`, `mob_stride_rejects_jitter_and_pushes_but_tracks_walk_and_run` |
| Plant across a dungeon entrance | `Land::excavated` | `excavated_surface_rejects_all_foliage_but_keeps_the_tunnel_roof` |
| Place and route walkers on Keep and abbey stairs | `Site::stair_floor` and `Cloister::crypt_floor` feed `BuiltCover::stepped` and `Host::route_steer` | `both_descents_land_on_the_same_ossuary`, `both_flights_end_at_the_same_restore_height`, `a_guest_routes_around_a_wall_but_respects_wait` |
| Wake a perched mob | `CreatureModels::mob_graph` and `Awakening::show` | `sentry_wakes_once_yields_to_combat_and_resets_only_at_home` |
| Give one cave several walk-in entrances | `Warren::mouths` for terrain, foliage, map pins and travel. `Warren::wing_label` uses the 3D carve underfoot. | `the_two_gates_lead_into_one_connected_network`, `indexing_preserves_the_carve_at_piece_and_cell_boundaries`, `walk_authored_wings` |
| Author a relic encounter | Use bestiary boss sheets and seeded loot, Warren camps, and `dungeon::landmarks` on the land worker. Give a mouth a separate `pin` if its site already marks a survey. | `relic_fights_have_one_live_home_each`, `the_four_expeditions_pay_in_either_order_and_the_hunts_are_optional`, `walk_authored_wings` |
| Generate a starter dungeon | `Warren::hollows` → `EncountersFile::dungeon_camps` | `every_starter_has_distinct_seeded_connected_hollows` |
| Unlock a dungeon gate, pull a sluice or claim a cache | `Intent::Interact` → `Host::interact` | `bars_admit_sight_but_reject_reach_and_open_only_from_inside`, `a_split_party_can_finish_after_the_seal_finder_disconnects`, `a_sluice_survives_rejoin_without_rearming_its_cache` |
| Check cover at spell release | `Fight::finish_cast` and `Ability::caster_pulse` | `malrik_can_be_dodged_behind_the_table_without_an_immediate_recast`, `bell_checks_each_player_at_the_toll` |
| Animate a door | `Doors::request` then `Doors::update` for manual entry, `Travel::step` for latches, `doors::hinged` for both pivots | `hinge_stays_put_and_a_second_walker_holds_the_door`, `opening_travels_but_rejoining_never_replays_it` |
| Reach a named person on the same floor | `interaction_distance` | `the_tree_house_shop_cannot_be_used_from_below` |
| Fit the player's exposed tunic | `Wardrobe::fitted` and `Closet::dress_layered` | `every_player_export_has_a_non_inverting_fit`, `starter_leggings_stay_covered` |
| Compare worn gear with a reward or bag item | `Inventory::is_upgrade` | `upgrade_marker_obeys_budget_and_eligibility` |
| Apply a player action | `Host::apply_intent` | `running_forward_goes_where_the_player_faces` |
| Check party membership or send a guest action | `Host::in_party`, `GuestSide::act` | `party_chat_reaches_the_companion_and_its_reply_returns_through_the_host` |
| Read or change faction standing | `Host::standing_of`, `Host::change_standing` | `faction_updates_stay_in_the_host_and_keep_the_wire_format` |
| Interpret an addressed travel request | `Travel::hear` on the guest | `party_chat_bounds_and_addresses` |
| Teach a local action | `FieldGuide::advance`, `FieldGuide::action` and `FieldGuide::event` persist through `GuideProgress` | `only_a_local_attack_or_deliberate_gear_action_counts` |
| Read primary reserves on player and party frames | `view::primary_pool` | `group_rows_match_each_members_own_primary_pool` |
| Apply kill credit and roll creature drops | `Host::reward_kill` → `Rules::loot` (`LootSource::Kill`, a veteran through `DropContext::veteran`) via `Rules::equipment_roll` | `only_carriers_roll_full_gear_even_when_bonus_armour_and_bags_are_certain`, `equipment_rolls_stay_private_to_the_kill_roller`, `spider_clear_leaves_personal_loot_after_the_finisher_takes_theirs`, `ironmaw_personal_claims_survive_guest_sync_and_reload` |
| Place and claim exploration treasure | `dungeon::delves::treasure::survey` on the land worker, `Rules::loot` (`LootSource::Treasure`), existing fixture latches; a cache opens its loot window through `LootClick::fixture` and is taken thing by thing by `Host::loot_cache` (taken marks ride the opened list). Tune `data/world/treasure.json` and `data/loot.json`. | `wilderness_treasure`, `a_relic_cache_opens_a_loot_window_and_is_shared_thing_by_thing` |
| Add equipment magic | `Rules::item_aspect` checks the base. Use ordered `Proc.effects` for automatic combat actions, `Avatar::disguise` for the visible people and `Rules::gear_motion` for boots. Keep effects derived from equipped gear. | `one_item_trigger_fires_repeated_effects_in_order_and_spends_one_cooldown`, `worn_disguise_covers_a_spell_until_removed_or_broken`, `footwear_changes_only_the_wearers_run_and_ground_jump` |
| Record a first boss pickup | `Host::loot` | `ironmaw_full_bag_does_not_spend_a_guarantee_or_steal_another_pile` |
| Find and order your living summon | `Fight::pet_of`, `Intent::Pet` → `Fight::command_pet` | `pet_orders_are_owned_and_checked_before_the_guest_sees_them` |
| Launch a spell from a tear | Rifts::open binds the cast to its source | rift_origin_is_shared_by_the_lens_and_spell |
| Time combat visuals and share auras | `Stage::push` → `Stage::due` → `SpellFx::on_event` | `breaking_aura_waits_for_the_visually_staged_hit_on_its_owner`, `aura_lifetime_uses_the_recipient_even_for_simultaneous_effects` |
| Price a spell and preview readiness | `Combat::cost_at` and `Fight::ability_states`. Price it with `amount` or `pct_of_base`, never a share of the player's own full pool (`pct_of_max`) | `a_bigger_pool_buys_more_of_every_ability_but_two`, `teaching_a_spell_early_can_preserve_its_later_mana_cost`, `slot_readiness_matches_scaled_cost_and_only_checks_sight_once` |
| Restore an owned summon | `Fight::restore_pet` | `pet_save_restores_only_the_current_living_summon` |
| Checkpoint or close a playable character | `automatic_save` -> Save or Save and Quit | `closing_always_requests_save_and_quit_even_between_checkpoints` |
| Calculate live and predicted class resource recovery | `Recovery::new` | `every_class_spends_reserves_and_passive_pools_slow_down_together`, `meditation_breaks_on_activity_and_empty_mana_never_stalls` |
| Save a visiting character | `Host::character_save` | `guest_keeps_home_and_progress_across_autosave_and_exit` |
| Recruit and save local copies | `companions::Roster` | `roster_round_trip_keeps_originals_and_cancels_exit_on_error` |
| Route window input | Engine `ui.window` | `windows_go_through_ui_window`, `party_chat_keyboard_focus_send_and_cancel` |

## Generated terrain at several levels

The [Suncoast chalk window](../calibration/chalk_window/README.md)
exercises the same rock across near voxels and distant tiles. An optional
placement supplies a bound and a signed density contribution. The exposed
material uses bedded limestone from the palette with the local cliff layer
as a fallback. A seeded triangular lattice keeps each fracture planar until
it meets a joint. Tree and shrub roots use `TerrainColumn` to check the
upper surface and its neighbours before placing any model on a worker.
Calibration opts in explicitly.

## Regional scenery

`areas/src/continent/country.rs` surveys every biome that has a recipe. It
runs once during the continent bake, after the fault blocks have claimed
their ground and before the miniature mesas and watercourses. The result
lives in the existing base heights. Movement, slopes, surface materials,
scatter and distant terrain all use that ground.

- Reserve routes, rivers, lake shores, settlements, authored sites, district
  walls and passages first. The temporary mask feathers into free ground.
- Survey two sizes of feature, with the largest taking priority. Decide all
  sites and bearings before changing a height. The long direction follows
  the fall of the ground or faces the sea. Nearby groups influence the
  choice of profile to break up repeated silhouettes.
- Add a landform in `country/profile.rs` by defining a cross section in
  downhill and transverse coordinates and adding it to the relevant
  habitats. Use rock, exposure, woodland, dryness and altitude. Leave the
  scale, spacing, variation and protection of other features to the
  shared bake. Avoid region IDs, fixed coordinates and per-frame work.
- Set `SOLVANE_LAND_SURVEY=1` on a game or calibration run for the generated
  centres, bearings, radii and nominal relief in metres. A centre describes
  a group. Its highest point may lie well off centre. The ignored test
  `country_is_varied_across_landmasses_and_preserves_routes` isolates the
  sampler on several seeds. Use the continent and game tests for the final
  ground including competing landforms.

## Districts of fault blocks

A region's recipe can carry a `district` (`DistrictSpec`, see
`data/world/veridia/biomes/suncoast_downs.json`): one bedding and two joint
families for the whole country. `District::bake` lays slabs along the
joints, fuses them into unequal plateaus or splits them by clefts, lets rim
slabs fall, stand lower as benches or stand detached, and keeps roads,
places, placed things and the hand-built patch clear. It runs once on the
continent worker and stores rasters, so `Continent::shape` only looks up.

What comes of it, and who reads it:

- **Height and paint** (`DistrictSample`): scarps step down in hard and weak
  beds and run out in talus. Tops are open land. The lip and the foot of a
  wall are painted rock.
- **Rock in the air** (`Continent::rock_at`, `rock_peak`): hard beds jut over
  weak ones, a narrow cleft's lips may close into a roof, and passages run
  through blocks at the level of the land. `Land::density` adds it and
  `Land::solid_above` bounds it, so near voxels and far tiles agree. Its
  spans are measured from the ground itself: where a cliff's blocks stand
  out of the wall the Engine hands the voxels the face's height, and
  `Land::density_on_face` takes that for the land only (measured from the
  face, every bed climbed over its rim as teeth and slivers). A
  point's own rule knows nothing of its neighbours, so the beds that jut
  are laid once (`District::lay_juts`, on the continent's finished land) and
  only what is held stays. Held is judged on the far land's lattice: the
  world's 4 m points, where the Engine draws far rock and the outer voxels,
  joined along the lattice's edges. A bed held through anything thinner came
  out as flakes at the rim. The beds keep their own shape in 2 m cells
  between the points, get a root into the land that holds them, and lose
  what is still loose from close by (again and again, until the lattice
  finds every row it kept). Nothing floats, from far or near. A bed is held
  only at its own level, by a wall or by held rock of that level: the ground
  under it holds nothing. Where the land was cut away after the rule (a
  cleft's mouth, a way up), what was left stood on the ground as needles,
  posts with caps and bars over windows. A row one lattice point thin goes
  too. `RockPeaks` takes the beds cell by cell (a narrow one slips between
  samples, and was then cut off straight along a survey cell's edge).
- **No thin remnants** (`District::thin_cap`, `capped`): two cuts close
  together leave a blade of the block between them. The district's top as the
  sky sees it is opened on the 4 m lattice (less than three nodes across
  goes), and lone nodes and blades of three are taken down after that. The
  land (`sample`) and the passages' roofs take the same ceiling.
- **Ways through** (`district/passage.rs`, recipe `passages`, `passages_made`):
  rock type selects the available natural formations. Each changes the
  chamber, cross section and side passage. Blind branches use the same
  curved excavation sweep as dungeon galleries. The gullies must reach
  open ground. For built tunnels, `district/roads.rs` surveys spurs from
  existing roads to off-road destinations, rejecting shallow barriers,
  wet approaches and excessive grades. Both passage settings are ceilings.
  The selected routes supply the bore, worn ground paint, planting
  clearance and tile-built roadside stones. Keep them out of the modern
  road reservation or the blocks they cross will never form.
  `Continent::roof_top` tells `Land::land_top` where a roof shuts the sky
  out, so a tunnel is dark by day: from its mouth on, rising over the first
  24 m, so the day fades in the same from every camera. The belt lantern
  lights there (`lantern::under_a_roof`) and under any rock overhead
  (`Continent::rock_overhead`): rather once too often.
- **Ways out and up** (`district/cuts.rs`): the wall a cleft splits runs
  across the cleft's end, so each mouth is cut open to the land
  (`open_mouths`). The district is then walked on a grid from its border,
  and the tops no walker comes to get ravines that climb from a wall's foot
  (or from a bench) to the top at a horse's grade (`lay_ramps`, recipe
  `ways_up`), the largest top first. Small tops stay shut: stacks to climb.
- **Broken faces** (`game/src/land/scarps.rs`): courses of flat-faced blocks
  bedded into every sheer run, in the wall's own texture set, one solid mesh
  per tile. Rock is planes and edges, never moulded.
- **Light and shelter** (`shelter_at`, `gorge_shade`): a wall's lee grows
  stands of trees (`hanger_trees`), but a gorge much deeper than it is wide
  is too dark for them and grows ferns (`gorge_ferns`).
- **Fields** keep off cliffs, talus and raised blocks with the whole cell.

Tools without a GPU: `cargo run --release -p solvane_game --example land_grid
-- <cx> <cz> <size> <step> <out>`, then `python3 -B tools/land_view.py
map|eye|tour` for a shaded map with roads and places and eye-level
silhouettes. Cameras, concept views and the paint-over for the Suncoast are
in `calibration/suncoast_district/`.

`Land::height` gives the original ground. A generator can keep using this
for its broad shape. `Land::density` adds any rock and then carves air from the combined solid.
Use `height_with` for one generated surface, or `TerrainColumn` to reuse
the same base sample for a floor, ceiling and roof. Always bound the search.
Missing support stays absent. A crossing alone does not establish walkability.

`Warren::floor_below` serves a narrower purpose. It starts inside excavated
air and refines the cave floor, even when planning a warren before the
continent exists. The slow column test compares both answers under intact
roofs. Live collision also includes voxel edits, cliff detail and placed
objects, so keep contact queries on the live world.

```sh
cargo test --locked -p solvane_game --lib -- --ignored the_same_column_keeps_the_hollow
```

## Ability execution

An active ability is an `Ability` on a unit's sheet. The same contract applies
to a sword skill, a toggle, a song, a portal and a timed spell.

1. Send an intent. `Host::apply_intent` passes normal, portal and illusion
   inputs to `Host::use_player_ability` in `game/src/host_abilities.rs`.
   Extra choices belong in `Aim`. Validate world requirements before use
   and save choices only after acceptance, before draining events.
2. Players and AI meet in `Fight::use_ability`. Read the equipped record via
   `Unit::ability`. `can_use` checks readiness. Instant actions reach
   `finish` immediately. Timed actions reach it through `finish_cast`.
   This is where one use pays once and emits one `Used` event.
3. `land_part` applies the base and accepted augment records through the
   same `apply_effects` loop. A switch turning off skips extra records.
   Area actions split caster and target effects. Triggers, song pulses and
   passive status installation reuse the effect executor. Basic auto-attacks
   have a swing timer and reuse `hit`. Periodic health changes use the
   same damage and healing routines as direct effects.
4. World-only actions such as opening a doorway and raising a player
   consume the accepted ability's events on the host. A choice, a world
   interaction or a UI action must never start a second combat execution.
5. [Presentation](../game/assets/fx/README.md) consumes the staged results.
   A new combination of supported effects needs no ability-specific Rust
   code. For a new primitive, extend the typed rules and its reusable
   presentation, then test it in combination with an existing primitive.

The [source check](../tools/check_abilities.py) runs before fast tests. It checks
known call sites and common hard-coded ID branches. It cannot prove the behaviour
of arbitrary new code. Keep the executable tests for rejection, payment, timing,
recipients and expiry. A future editor must validate targets, augment eligibility
and required world choices before offering a combination.

## Party chat

The host owns the roster. A second seated character forms a party. Each guest
uses the same seat for movement, combat and conversation. The host resolves
the name and seat when it accepts a message. The wire intent contains only text.
The host emits one `Event::PartyChat` for the local HUD and the ordinary co-op
tick. Guests display the event when it arrives. Chat stays out of the replay log
and character saves.

`BotGuest` reads only its guest mirror. A request can change its travel preference.
It sends acknowledgements and steering through `GuestSide::act`. It can defend itself
while waiting. Local movement uses the game's collision and floor queries.
There is no route planner for buildings, cliffs or water. The in-memory relay
uses one guest mirror per companion without another renderer or server.

The loading worker reads `data/world/veridia/companions.json`. Each recruit
has an authored level and a mentor in their class hall. `Folk::posts` reserves
their place beside the mentor or at a separate outpost. A travelling or fallen
recruit keeps that spot vacant. `companions::Roster` checks the visible post,
floor, range, level, party limit and combat state at the time of recruitment.
The relay seats them at that post. Only the local host marks these seats as
companions. They share kill XP and learn new actions as they level.

Format 7 adds the host's difficulty and current local party to the hero save.
Recruits keep their own progress in `companions/<hero>/world`. Earlier menu
copies in `recruits` and `visitors` stay untouched. Leaving voluntarily retains
progress. After a death the host removes the seat before the normal player
release step. The roster saves the starting character and a return deadline
against the hero's active play time. Save errors cancel a requested exit.
See [the test guide](TESTING.md#party-chat-and-bram).

### Party voice

What a player says never touches the world: no intent, no event, no save. A thread of its own reads
Engine's `Microphone`, takes the noise out and packs 20 ms at a time with Opus (`voice/`:
`Speaker`; about 70 bytes a piece, and nothing while nobody speaks). The pieces go to the game
server as datagrams, which are never sent again. The server names the speaker by the connection a
piece came in on and passes it to every other player (`GameServer::listen` and `say`,
`DirectGuest::say` and `take_voices`). A standalone server does the same between its ticks
(`listen_until`), so a voice does not wait for one. Every friend has a `Listener`, which puts
pieces back in order, waits a little longer on an unsteady line and covers what was lost. It plays
through a `LiveSound` on `Bus::Voice`. gamehub carries none of it, and the relay of the local
companions has no voice.

`voice_chat::VoiceChat` holds all of this for the game. Its `Mic` setting is in
[SETTINGS.md](../systems/SETTINGS.md#voice), the signs on the HUD are in `voice_ui.rs`. Silencing a
friend works by name, on this seat alone, until the game is closed.
