//! The play's frame loop: everything the game does each frame once a
//! character is in the world. `prepare_play` (main.rs) builds a `PlayLoop`
//! and calls `PlayLoop::frame` every frame.

use super::*;
use solvane_base::flat;

/// A companion this far under the land's surface walks in a cave dug under
/// it, m: the land's solids above make no map for it.
const COMPANION_UNDER_M: f32 = 3.0;

#[path = "footfall_fx.rs"]
mod footfall_fx;
#[path = "player_motion.rs"]
mod player_motion;

impl MobBody {
    fn matches_mob(&self, mob: &solvane_game::host::Mob) -> bool {
        self.identity.0 == mob.camp
            && self.identity.1 == mob.variant
            && self.identity.2 == mob.creature
            && self.identity.3 == mob.veteran
            && self.identity.4 == mob.arms
    }
}

pub(super) struct PlayLoop {
    pub(super) add_local: Box<dyn Fn(&mut Option<Peer>, &net::Relay, &str, CharacterSave, Host)>,
    pub(super) air_follow: Option<solvane_game::look::AirFollow>,
    pub(super) ambient: solvane_game::ambient::Ambient,
    pub(super) approach: Option<(bool, Option<&'static str>, (Vec3, Vec3, f32))>,
    pub(super) area: Arc<solvane_areas::Area>,
    pub(super) arrival: solvane_game::arrival::Arrival,
    pub(super) arrived: u32,
    pub(super) art_ready: bool,
    pub(super) aug_demo: bool,
    pub(super) aug_demo_from: Option<f32>,
    pub(super) aug_demo_rune: Option<String>,
    pub(super) aug_demo_set: bool,
    pub(super) aug_ui: solvane_game::augment_ui::AugmentUi,
    pub(super) bar_shown: usize,
    pub(super) bar_ui: solvane_game::bar_ui::BarUi,
    pub(super) bard_music: BardMusic,
    pub(super) bars_demo: bool,
    pub(super) bars_demo_from: Option<f32>,
    pub(super) belt_lantern: solvane_game::lantern::BeltLantern,
    pub(super) body: Option<EntityId>,
    pub(super) bot: FightBot,
    pub(super) cam: Cam,
    pub(super) came_out: Option<Vec3>,
    pub(super) camp_acts_seen: BTreeSet<&'static str>,
    pub(super) camp_eye_away: bool,
    pub(super) camp_fires: Vec<Vec3>,
    pub(super) camp_plans: Arc<Vec<solvane_game::camps::CampPlan>>,
    pub(super) camp_shot: Option<(Vec2, Vec3, String)>,
    pub(super) casting: solvane_game::ability_pose::AbilityPose,
    pub(super) cave_cursor: usize,
    pub(super) cave_lamps: usize,
    pub(super) cave_props: usize,
    pub(super) character: Option<CharacterSave>,
    pub(super) charting: Charting,
    pub(super) cheat_gate: bool,
    pub(super) cheat_stats: (f32, Vec<String>),
    pub(super) cheat_ui: CheatUi,
    pub(super) clash_seen: bool,
    pub(super) click: solvane_game::pick::Click,
    pub(super) clicks_right: usize,
    pub(super) clicks_tried: usize,
    pub(super) climb_check: Option<solvane_game::climb_check::ClimbCheck>,
    pub(super) climb_demo: bool,
    pub(super) clock_s: f64,
    /// The window's close button, held for the game menu (Save and quit).
    pub(super) close: solvane_game::close_button::CloseButton,
    pub(super) cloister: Option<solvane_game::dungeon::veyn::Yard>,
    pub(super) code_file: Option<String>,
    pub(super) combat_hud: CombatHud,
    pub(super) companion: bool,
    pub(super) companion_ui: solvane_game::companion_ui::CompanionUi,
    pub(super) continent: Arc<Continent>,
    pub(super) continuing: Vec<CharacterSave>,
    pub(super) controls: Controls,
    pub(super) coop_code: Option<String>,
    /// Host a game and Join game, opened from the game menu.
    pub(super) coop_menu: solvane_game::coop_menu::CoopMenu,
    /// Always on: every rules tick of this world goes through it.
    pub(super) game_server: solvane_game::game_server::GameServer,
    pub(super) coop_demo: bool,
    pub(super) creature_models: CreatureModels,
    /// Creature bodies standing in for units in a form (`StatusDef::form`).
    pub(super) forms: solvane_game::forms::Forms,
    /// What abilities planted, standing for a while (`Effects::object`).
    pub(super) objects: solvane_game::objects::Objects,
    pub(super) crossed: u32,
    pub(super) crossed_at: Option<f32>,
    pub(super) death_check: Option<solvane_game::death_check::DeathCheck>,
    pub(super) death_demo: bool,
    pub(super) death_ui: solvane_game::death_ui::DeathUi,
    pub(super) delve_plan: Option<solvane_game::dungeon::delves::DelveSetPlan>,
    pub(super) rotors: Vec<solvane_game::dungeon::tide::Rotor>,
    pub(super) spills: Vec<solvane_game::dungeon::spill::Spill>,
    pub(super) embers: Vec<solvane_game::dungeon::embers::Embers>,
    pub(super) reveal: Option<solvane_game::dungeon::underways::Reveal>,
    pub(super) grille: Option<solvane_game::dungeon::underways::sluice::Grille>,
    pub(super) slime: Option<solvane_game::dungeon::underways::slime::Warning>,
    pub(super) ladders: Vec<solvane_game::dungeon::ladder::Ladder>,
    pub(super) shafts: Vec<solvane_game::dungeon::hoist::Shaft>,
    pub(super) delve_set: Option<solvane_game::dungeon::delves::DelveSet>,
    pub(super) demo: bool,
    pub(super) demo_spell: &'static str,
    pub(super) demo_to: String,
    pub(super) done_at: Option<f32>,
    pub(super) doorways: Portals,
    pub(super) drawn_scale: f32,
    pub(super) drawn_yaw: f32,
    pub(super) dressing_job: engine::parallel::Job<
        EngineResult<(
            solvane_game::camps::PreparedCamps,
            solvane_game::dungeon::DressingBatch,
        )>,
    >,
    pub(super) dungeon_looks: Vec<solvane_game::dungeon::DungeonLooks>,
    pub(super) dungeon_props: Vec<solvane_game::dungeon::DungeonProps>,
    pub(super) enter_text: String,
    pub(super) entered_at: Option<f32>,
    pub(super) entry: Option<solvane_game::arrival::Entry>,
    pub(super) face: solvane_game::face::Face,
    pub(super) face_shot: bool,
    pub(super) face_weights: Vec<(String, f32)>,
    pub(super) faction_demo: bool,
    pub(super) faction_opened: bool,
    pub(super) far_life: solvane_game::far_life::FarLife,
    pub(super) feet0: Vec3,
    pub(super) field_guide: solvane_game::field_guide::FieldGuide,
    pub(super) fight_s: f32,
    pub(super) fight_started: Option<f32>,
    pub(super) first: bool,
    pub(super) flinch_n: usize,
    pub(super) folk: Folk,
    pub(super) forest_start: bool,
    pub(super) friend_seen: (u32, u32),
    pub(super) friends_joined: u32,
    pub(super) front_check: u32,
    pub(super) front_demo: bool,
    pub(super) gate: Gate,
    pub(super) gate_demo: bool,
    pub(super) gate_sink: f32,
    pub(super) gate_spells: BTreeSet<String>,
    pub(super) gatehouse: Option<solvane_game::dungeon::keep::Gatehouse>,
    pub(super) glade_fog: solvane_game::habitat_pockets::GladeFogFollow,
    pub(super) event_check: Option<solvane_game::events::check::EventCheck>,
    pub(super) events_show: solvane_game::events::EventShow,
    pub(super) volcanoes: solvane_game::volcano::VolcanoShow,
    pub(super) gravestones: solvane_game::gravestone::Gravestones,
    pub(super) ground_waits: u32,
    /// Times the player was taken out of the rock it went into ([`solvane_game::arrival::Arrival::rescue`]).
    pub(super) out_of_rock: u32,
    pub(super) grounded_after_crossing: f32,
    pub(super) guest_aggro_off: bool,
    pub(super) guest_demo: bool,
    pub(super) guest_god: bool,
    pub(super) harbour_walk: Option<harbour_check::Walk>,
    pub(super) headless: BTreeSet<EntityId>,
    pub(super) height_m: f32,
    pub(super) hide_hud: bool,
    pub(super) hinges: solvane_game::doors::Doors,
    pub(super) hits_seen: u32,
    pub(super) hollow_walk: Option<hollow_check::Walk>,
    pub(super) host: Host,
    pub(super) hour: f32,
    pub(super) hud_check: solvane_game::hud_check::HudCheck,
    pub(super) hud_demo: bool,
    pub(super) hud_ms: f32,
    pub(super) hud_pick: Option<MenuPick>,
    pub(super) hud_warm: bool,
    pub(super) humanoids: solvane_game::humanoids::Humanoids,
    pub(super) mob_arms: solvane_game::mob_arms::MobArms,
    pub(super) illusion_body: Option<solvane_game::illusion_body::IllusionBody>,
    pub(super) illusion_menu: Option<String>,
    pub(super) illusion_spells: BTreeSet<String>,
    pub(super) in_hand: Option<Held>,
    pub(super) in_process: bool,
    pub(super) inn_demo: bool,
    pub(super) inn_elapsed: f32,
    pub(super) inn_step: u8,
    pub(super) inv_ui: InventoryUi,
    pub(super) is_banker: Box<dyn Fn(&str) -> bool + Send>,
    pub(super) items_check: ItemsCheck,
    pub(super) items_demo: bool,
    pub(super) keep_plan: Option<solvane_game::dungeon::keep::Plan>,
    pub(super) keep_walk: Option<keep_check::Walk>,
    pub(super) kills: u32,
    pub(super) kit: solvane_game::host::Kit,
    pub(super) known: Vec<String>,
    pub(super) land_gap_told: bool,
    pub(super) land_loader: Option<solvane_game::land::LandLoader>,
    pub(super) landscape: bool,
    pub(super) last_feet: Option<Vec3>,
    pub(super) last_fight: bool,
    pub(super) lens_on: bool,
    pub(super) levels_gained: u32,
    pub(super) library: solvane_game::library::Library,
    pub(super) light: RegionLight,
    pub(super) lights_ab: LightAb,
    pub(super) load_budget: std::time::Duration,
    pub(super) local_friend: Option<(CharacterSave, Host)>,
    pub(super) loot_click: LootClick,
    pub(super) make:
        Box<dyn Fn(&solvane_game::host::WorldSnap, PlayerId) -> Result<Host, String> + Send>,
    pub(super) map_id: String,
    pub(super) map_shot: Option<String>,
    pub(super) map_towns: Arc<solvane_game::towns::MapTowns>,
    pub(super) map_ui: MapUi,
    pub(super) memory_log: memory_log::MemoryLog,
    pub(super) menu_skin: UiSkin,
    pub(super) mob_bodies: BTreeMap<UnitId, MobBody>,
    pub(super) mob_gap_told: bool,
    pub(super) mob_states_seen: BTreeSet<String>,
    pub(super) mob_units: Vec<UnitId>,
    pub(super) moons: Vec<solvane_game::look::MoonLook>,
    pub(super) most_looking: usize,
    pub(super) moved_m: f32,
    pub(super) my_hall: Option<&'static str>,
    pub(super) my_name: String,
    pub(super) my_unit: UnitId,
    pub(super) numbers: Numbers,
    pub(super) numbers_seen: usize,
    pub(super) on_from_door_m: f32,
    pub(super) options: Box<dyn Fn(&str) -> solvane_coop::HostOptions + Send>,
    pub(super) other_drawn: bool,
    pub(super) others: Others,
    pub(super) outdoor_shadows: Option<usize>,
    pub(super) outfit_looks: Option<solvane_game::items_look::ItemLooks>,
    pub(super) over: Option<String>,
    pub(super) overland: Option<solvane_game::host::overland::OverlandStreamer>,
    pub(super) party_ui: solvane_game::party_ui::PartyUi,
    pub(super) passage_demo: bool,
    pub(super) passage_duration: Option<f32>,
    pub(super) patrol_seen_at: Option<Vec2>,
    pub(super) patrol_walk_frames: u32,
    pub(super) patrol_walk_stalls: u32,
    pub(super) paused: bool,
    pub(super) peer: Option<Peer>,
    pub(super) pending_camps:
        Option<Option<BTreeMap<&'static str, Vec<engine::mesh::PreparedMesh>>>>,
    pub(super) persona: solvane_rules::save::Persona,
    pub(super) pet_demo: bool,
    pub(super) pet_ui: solvane_game::pet_ui::PetUi,
    pub(super) pets: pets::Pets,
    /// The ability dialog (right-click an ability, a new one learned) and
    /// the dojo its pane shows.
    pub(super) ability_dialog: solvane_game::ability_dialog::AbilityDialog,
    pub(super) dojo: solvane_game::dojo::Dojo,
    /// `SOLVANE_DEMO=dialog`.
    pub(super) dialog_demo: Option<solvane_game::ability_dialog::DialogDemo>,
    pub(super) planned_camp_count: usize,
    pub(super) planned_clash_count: usize,
    pub(super) planned_pocket_count: usize,
    pub(super) played_s: f64,
    pub(super) player_died: bool,
    pub(super) player_kills: u32,
    pub(super) pocket_inspect: solvane_game::pockets::PocketInspectUi,
    pub(super) pocket_world: Option<solvane_game::pockets::PocketWorld>,
    pub(super) pockets_plan: Arc<solvane_areas::pockets::PocketPlan>,
    pub(super) portal_demo: bool,
    pub(super) portal_from_behind: bool,
    pub(super) portal_menu: Option<String>,
    pub(super) portal_spells: BTreeSet<String>,
    pub(super) portal_step: u32,
    pub(super) portal_stone: Stone,
    pub(super) prefs: Rc<RefCell<Prefs>>,
    pub(super) prepared_caves: Option<solvane_game::dungeon::DressingBatch>,
    pub(super) quest_book: Arc<QuestBook>,
    pub(super) quest_check: solvane_game::quest_check::QuestCheck,
    pub(super) quest_demo: bool,
    /// `SOLVANE_DEMO=newcomer`: a new player's first minutes, with pictures.
    pub(super) newcomer: Option<solvane_game::newcomer_check::NewcomerCheck>,
    pub(super) quest_ui: QuestUi,
    pub(super) recovery_check: Option<solvane_game::recovery_check::RecoveryCheck>,
    pub(super) recovery_demo: bool,
    pub(super) region_airs: BTreeMap<String, solvane_game::look::Air>,
    pub(super) region_grades: BTreeMap<String, solvane_game::look::GradeShift>,
    pub(super) region_mist: solvane_game::look::MistFollow,
    pub(super) region_snow: solvane_game::look::SnowFollow,
    pub(super) region_mists: BTreeMap<String, solvane_game::look::Mist>,
    pub(super) region_waters: BTreeMap<String, solvane_game::look::WaterTint>,
    pub(super) relay: net::Relay,
    pub(super) rifts: Rifts,
    pub(super) rig: PlayerRig,
    pub(super) roster: companions::Roster,
    pub(super) rules: &'static Rules,
    pub(super) saved_at: Option<f32>,
    pub(super) saves: SaveDir,
    pub(super) scale: f32,
    pub(super) service_ui: solvane_game::service_ui::ServiceUi,
    pub(super) services_check: solvane_game::services_check::ServicesCheck,
    pub(super) services_demo: bool,
    pub(super) session: Session,
    pub(super) session_start_played_s: f64,
    pub(super) settings_from_bar: bool,
    pub(super) shot_cat: Option<(bool, usize)>,
    pub(super) shot_herd: Option<(Option<String>, usize)>,
    pub(super) shot_view: Option<(f32, f32)>,
    pub(super) shot_wild: Option<(Option<String>, usize)>,
    pub(super) since_save: f32,
    pub(super) sky_speed: f64,
    pub(super) slot_ids: Vec<String>,
    pub(super) solids_check: Option<solvane_game::solids_check::SolidsCheck>,
    pub(super) solids_demo: bool,
    pub(super) sounds: Sounds,
    pub(super) soundtrack: Soundtrack,
    pub(super) spell_demo: bool,
    pub(super) spell_fx: SpellFx,
    pub(super) spells: Option<spell_check::Review>,
    pub(super) stage: Stage,
    pub(super) start: solvane_areas::data::Start,
    pub(super) states_seen: BTreeSet<String>,
    pub(super) stepped_out: u32,
    pub(super) steps: u32,
    pub(super) summon_demo: bool,
    pub(super) summoning: Option<pets::SummonDemo>,
    pub(super) swim_check: Option<solvane_game::swim_check::SwimCheck>,
    pub(super) swim_demo: bool,
    pub(super) swing_n: usize,
    pub(super) talk_click: solvane_game::talk_click::TalkClick,
    pub(super) talk_near: Option<String>,
    pub(super) target_marks: Option<solvane_game::target_mark::TargetMarks>,
    pub(super) target_marks_seen: usize,
    pub(super) thornwall_plan: Option<solvane_game::dungeon::thornwall::Plan>,
    pub(super) to_menu: ToMenu,
    pub(super) top_bar: TopBar,
    pub(super) tour: Vec<(Vec3, Vec3)>,
    pub(super) towns: solvane_game::towns::NearTowns,
    pub(super) towns_arrive: bool,
    pub(super) towns_left: u32,
    pub(super) towns_near_start: Option<u32>,
    pub(super) trade_check: solvane_game::trade_check::TradeCheck,
    pub(super) trade_demo: bool,
    pub(super) trade_ui: solvane_game::trade_ui::TradeUi,
    pub(super) travel: Option<TravelSong>,
    pub(super) ui_open: bool,
    pub(super) veil_check: Option<solvane_game::veil_check::VeilCheck>,
    /// SOLVANE_DEMO=abilities: every ability of every class on the bench.
    pub(super) sweep: Option<solvane_game::ability_sweep::Sweep>,
    pub(super) look_sweep: Option<solvane_game::look_sweep::LookSweep>,
    pub(super) film: Option<solvane_game::film::Film>,
    pub(super) veil_demo: bool,
    pub(super) veyn_plan: Option<solvane_game::dungeon::veyn::Plan>,
    pub(super) veyn_rules: solvane_game::dungeon::veyn::SiteRules,
    pub(super) veyn_walk: bool,
    pub(super) walk_step: i32,
    pub(super) wardrobe: Option<solvane_game::outfit::Wardrobe>,
    pub(super) was_airborne: bool,
    pub(super) watch_demo: bool,
    pub(super) watch_stood: Option<f32>,
    pub(super) way_in: Option<solvane_game::towns::WayIn>,
    pub(super) weather_sys: solvane_game::weather::WeatherSystem,
    pub(super) who: PlayerId,
    pub(super) wildlife: Wildlife,
    pub(super) wonders: Option<solvane_game::wonders::Wonders>,
    pub(super) wonders_job:
        Option<std::thread::JoinHandle<Result<solvane_game::wonders::PreparedWonders, String>>>,
    pub(super) wonders_ui: solvane_game::wonders_ui::WondersUi,
    pub(super) world_save: WorldSave,
    pub(super) writer: checkpoint::Writer,
}

/// A frame's own values every step reads: the player's body, the time and
/// the hitch log's marks.
pub(super) struct Tick {
    me: EntityId,
    now: f32,
    parts: Parts,
}

/// What the `intents` step of a frame hands to the later steps.
pub(super) struct IntentsOut {
    sim_steps: u32,
    party: bool,
    chatting: bool,
    esc: bool,
    session_played_s: f64,
    frozen: bool,
    show_chat: bool,
}

/// What the `levels` step of a frame hands to the later steps.
pub(super) struct LevelsOut {
    keys: Keys,
    look_speed: f32,
    invert_y: bool,
}

/// What the `ability_bar` step of a frame hands to the later steps.
pub(super) struct AbilityBarOut {
    click_at: Option<Vec2>,
    held: Vec<bool>,
    bar_ids: Vec<Option<String>>,
}

/// What the `move_player` step of a frame hands to the later steps.
pub(super) struct MovePlayerOut {
    ladder: Option<Vec3>,
    feet: Vec3,
    carved_at: Option<usize>,
    order: solvane_game::host::MoveOrder,
}

/// What the `towns` step of a frame hands to the later steps.
pub(super) struct TownsOut {
    near_towns: Vec<Vec3>,
}

/// What the `townsfolk` step of a frame hands to the later steps.
pub(super) struct TownsfolkOut {
    hour: f32,
}

/// What the `mobs` step of a frame hands to the later steps.
pub(super) struct MobsOut {
    mobs_held: u32,
    viewer_level: u32,
}

/// What the `report_motion` step of a frame hands to the later steps.
pub(super) struct ReportMotionOut {
    state: CharacterState,
    speed: f32,
    back: bool,
    in_fight: bool,
    dead: bool,
    me_meditating: bool,
}

/// What the first half of a frame (`move_world`) hands to the second.
pub(super) struct Moved {
    intents_out: IntentsOut,
    levels_out: LevelsOut,
    ability_bar_out: AbilityBarOut,
    move_player_out: MovePlayerOut,
    mobs_out: MobsOut,
    report_motion_out: ReportMotionOut,
}

/// What the `events` step of a frame hands to the later steps.
pub(super) struct EventsOut {
    events: Vec<solvane_game::host::Stamped>,
    guide: solvane_game::field_guide::Context,
    guiding: bool,
}

/// What the `bodies` step of a frame hands to the later steps.
pub(super) struct BodiesOut {
    bodies: Bodies,
}

/// What the `clicks` step of a frame hands to the later steps.
pub(super) struct ClicksOut {
    heard_at: BTreeMap<usize, Vec3>,
    clicked_corpse: Option<usize>,
}

/// What the `marks_numbers_chart` step of a frame hands to the later steps.
pub(super) struct MarksNumbersChartOut {
    peril_enabled: bool,
}

/// What the `loot_and_trade` step of a frame hands to the later steps.
pub(super) struct LootAndTradeOut {
    talking: bool,
    vendor_near: Option<String>,
    exchanging: bool,
    service_near: Option<String>,
    banker_near: Option<String>,
    exchange: Option<item_view::ExchangeView>,
}

impl PlayLoop {
    /// One frame of play: each step in its own method below, in order.
    pub(super) fn frame(&mut self, world: &mut World, frame: &Frame) -> EngineResult<()> {
        let mut parts = Parts::start();
        // A click on the close button waits for the game menu below, which
        // saves and quits; until it turns close handling on again, the
        // button is Engine's (a frame that never reaches it quits at once).
        self.close.play_frame_starts(world);
        let live = frame;
        let covered;
        let frame = if self.doorways.travelling() || self.dojo.practicing() {
            covered = Frame {
                input: Input::default(),
                ..frame.clone()
            };
            &covered
        } else {
            frame
        };
        let loading = self.entry.is_some() || self.doorways.travelling();
        self.far_life.prepare(
            &self.host,
            &mut self.creature_models,
            self.humanoids.spec(),
            self.mob_bodies.values().map(|b| b.model.as_str()),
            frame.time,
            loading,
        )?;
        if world.loading_shown() && !self.doorways.travelling() {
            self.dress_humanoids_ahead()?;
        }
        if !self.start_frame(world, frame, &mut parts)? {
            return Ok(());
        }
        if !self.session_news(world, frame)? {
            return Ok(());
        }
        if !self.saves_and_leaving(frame)? {
            return Ok(());
        }
        if !self.load_world(world, frame, &mut parts)? {
            return Ok(());
        }
        if !self.draw_start_towns(world, &mut parts)? {
            return Ok(());
        }
        if !self.dress_caves(world, frame, &mut parts)? {
            return Ok(());
        }
        if !self.place_player(world, frame, &mut parts)? {
            return Ok(());
        }
        let Some(me) = self.body else { return Ok(()) };
        let mut t = Tick {
            me,
            now: frame.time,
            parts,
        };
        let mut moved = self.move_world(world, frame, &mut t)?;
        self.show_and_report(world, frame, live, &mut t, &mut moved)?;
        if self.doorways.travelling() {
            self.check_destination(world, frame, moved.move_player_out.feet);
        }
        Ok(())
    }

    /// Keep town handover, terrain and actors streaming behind the flight.
    /// The player's collision alone can be ready long before the plaza.
    fn check_destination(&mut self, world: &mut World, frame: &Frame, feet: Vec3) {
        let ready = !self.arrival.waiting()
            && !self.far_life.waiting()
            && self.towns.ready_near(feet)
            && self.folk.ready_near(feet)
            && !(self.humanoids.busy() && self.humanoids_awaited_at(feet));
        if self.doorways.landed(world, feet, ready, frame.dt) {
            // The demo's walk-on checks time from when control comes back.
            self.crossed_at = Some(frame.time);
            self.session
                .act(&mut self.host, self.who, Intent::PortalArrived);
        }
    }

    /// The first half of a frame of play: input and rules, the player, the
    /// towns, the animals and the mobs move.
    fn move_world(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
    ) -> EngineResult<Moved> {
        let mut intents_out = self.intents(world, frame, t)?;
        self.rules_ticks(world, frame, &mut intents_out)?;
        self.clock_and_sites(world, frame, t, &mut intents_out)?;
        self.sky_and_weather(world, frame, t)?;
        let mut levels_out = self.levels(world)?;
        self.controls(world, frame, t, &mut intents_out, &mut levels_out)?;
        let ability_bar_out =
            self.ability_bar(world, frame, t, &mut intents_out, &mut levels_out)?;
        let mut move_player_out = self.move_player(world, frame, t)?;
        let mut towns_out = self.towns(world, frame, t, &mut intents_out, &mut move_player_out)?;
        let mut townsfolk_out = self.townsfolk(
            world,
            frame,
            t,
            &mut intents_out,
            &mut move_player_out,
            &mut towns_out,
        )?;
        self.wildlife(world, frame, t, &mut move_player_out, &mut townsfolk_out)?;
        self.sounds_and_animals(world, frame, t, &mut move_player_out, &mut townsfolk_out)?;
        let mut mobs_out = self.mobs(world, frame, t, &mut intents_out)?;
        self.pets_and_far_life(
            world,
            frame,
            t,
            &mut intents_out,
            &mut move_player_out,
            &mut mobs_out,
        )?;
        let mut report_motion_out = self.report_motion(world, frame, t, &mut move_player_out)?;
        self.demo_walks_and_rig(
            world,
            frame,
            t,
            &mut move_player_out,
            &mut report_motion_out,
        )?;
        Ok(Moved {
            intents_out,
            levels_out,
            ability_bar_out,
            move_player_out,
            mobs_out,
            report_motion_out,
        })
    }

    /// The second half of a frame of play: events, bodies and the camera, the
    /// HUD, the menus and the demo and verify reports.
    fn show_and_report(
        &mut self,
        world: &mut World,
        frame: &Frame,
        live: &Frame,
        t: &mut Tick,
        moved: &mut Moved,
    ) -> EngineResult<()> {
        let Moved {
            ref mut intents_out,
            ref mut levels_out,
            ref mut ability_bar_out,
            ref mut move_player_out,
            ref mut mobs_out,
            ref mut report_motion_out,
        } = *moved;
        let mut events_out = self.events(world, t, report_motion_out)?;
        let mut bodies_out = self.bodies(t, report_motion_out, &mut events_out)?;
        let mut clicks_out = self.clicks(
            world,
            frame,
            t,
            ability_bar_out,
            move_player_out,
            &mut bodies_out,
        )?;
        self.staged_events(
            world,
            t,
            move_player_out,
            report_motion_out,
            &mut bodies_out,
            &mut clicks_out,
        )?;
        self.heard_and_rifts(
            world,
            frame,
            t,
            move_player_out,
            report_motion_out,
            &mut bodies_out,
        )?;
        self.camera(
            world,
            frame,
            t,
            intents_out,
            levels_out,
            move_player_out,
            report_motion_out,
            &mut events_out,
            &mut bodies_out,
        )?;
        self.herd_cat_wild_shots(world, t, move_player_out)?;
        self.camp_shot(world, t, intents_out, move_player_out)?;
        if let Some(slime) = &mut self.slime {
            let trail = self.host.apprentice_trail();
            let snail = trail.and_then(|t| {
                let body = self.mob_bodies.get(&t.unit)?;
                let mob = self.host.mob(t.unit)?;
                (!mob.gone()
                    && self.host.fight().unit(t.unit).alive()
                    && mob.creature == "escaped_apprentice"
                    && body.matches_mob(mob))
                .then_some(body.entity)
            });
            slime.sync(world, trail, snail)?;
        }
        if let Some(grille) = &mut self.grille {
            grille.sync(world, &self.host, frame.dt)?;
        }
        if let Some(reveal) = &mut self.reveal {
            reveal.sync(world, self.host.time_s())?;
            reveal.sync_story(world, &self.host, frame.dt)?;
            let eye = world.camera().eye();
            let direction = (world.camera().target() - eye).normalize_or_zero();
            let feet = move_player_out.feet;
            let seen = !report_motion_out.dead && reveal.sighting(feet, eye, direction);
            let at = seen.then_some([feet.x, feet.z]);
            let back = !report_motion_out.dead && reveal.reverse(feet, eye, direction);
            if let Some(note) = self.quest_ui.note_overlook(
                &mut self.charting,
                at,
                back.then_some([feet.x, feet.z]),
            ) {
                self.combat_hud.say(note, "gold");
            }
        }
        let mut marks_numbers_chart_out = self.marks_numbers_chart(
            world,
            frame,
            t,
            intents_out,
            move_player_out,
            mobs_out,
            &mut bodies_out,
        )?;
        self.hud(
            world,
            frame,
            t,
            intents_out,
            levels_out,
            ability_bar_out,
            &mut events_out,
        )?;
        let map_floor = self.chat_and_map(
            events_out.guide.tracker,
            world,
            frame,
            t,
            intents_out,
            move_player_out,
            &mut marks_numbers_chart_out,
        )?;
        self.gate_and_menus(world, frame, t, intents_out, levels_out)?;
        self.demo_checks(world, frame, t, move_player_out)?;
        self.film(world, frame, t.me, move_player_out.feet)?;
        self.portal_demo(world, frame, t, move_player_out, report_motion_out)?;
        let mut loot_and_trade_out =
            self.loot_and_trade(world, frame, &mut events_out, &mut clicks_out)?;
        self.death_and_quests(
            world,
            frame,
            t,
            levels_out,
            move_player_out,
            &mut events_out,
            &mut loot_and_trade_out,
        )?;
        self.field_guide(
            world,
            frame,
            t,
            intents_out,
            levels_out,
            report_motion_out,
            &mut events_out,
            &mut loot_and_trade_out,
            map_floor.as_ref(),
        )?;
        self.top_bar(world, frame, t, levels_out, move_player_out)?;
        self.dialog_demo(world, t)?;
        self.newcomer(world, t);
        let dojo_frame = if self.paused
            || intents_out.chatting
            || frame.ui.ctx().wants_keyboard_input()
            || self.doorways.travelling()
        {
            frame
        } else {
            live
        };
        self.ability_dialog(world, dojo_frame, &levels_out.keys)?;
        self.cheat_menu(world, frame, t, levels_out)?;
        self.demo_steps(world, t)?;
        self.verify_reports(world, t, move_player_out, report_motion_out)?;
        self.game_menu_and_saves(world, frame, t, move_player_out)?;
        Ok(())
    }

    /// The first frame's setup (light, sky, weather, loading screen), the HUD
    /// art while it loads, and the travel song.
    fn start_frame(
        &mut self,
        world: &mut World,
        frame: &Frame,
        parts: &mut Parts,
    ) -> EngineResult<bool> {
        let PlayLoop {
            ref mut air_follow,
            mut art_ready,
            ref mut combat_hud,
            ref mut continent,
            ref mut enter_text,
            mut first,
            hour,
            ref mut kit,
            ref mut known,
            last_fight,
            ref mut light,
            ref mut lights_ab,
            ref mut map_ui,
            ref mut menu_skin,
            ref mut moons,
            ref mut prefs,
            ref mut sounds,
            feet0,
            ref mut towns,
            ref mut travel,
            ref mut weather_sys,
            ..
        } = *self;
        let go = (|| -> EngineResult<bool> {
            if std::mem::take(&mut first) {
                world.set_view_distance(4000.0)?;
                apply_light(world, &light, hour)?;
                let init_wx = weather_sys.sample(&continent, hour, feet0 + Vec3::Y * 1.7, false);
                self.cam.grade_cover = if init_wx.under_rock { 1. } else { 0. };
                if let Some(mut sky) = world.physical_sky() {
                    sky.weather = init_wx.sky_weather(air_follow.is_some(), light.air);
                    world.set_physical_sky(Some(sky));
                }
                world.set_rain_breaches_rain(init_wx.outdoor_rain);
                world.set_wind(init_wx.wind)?;
                world.set_moons(moons.iter().map(moon_spec).collect())?;
                world.set_eye_adaptation(Some(EyeAdaptation::default()));
                if lights_ab.no_air_glow {
                    world.set_air_glow(0.0)?;
                }
                world.set_weathering(Weathering::new(0.6, 0.7)?.edge_width(0.05)?);
                world.set_camera_lens(FOV_Y, 0.1);
                world.set_sim_rate(Some(TICK_HZ))?;
                sounds.mix(world, &prefs.borrow().opts.sound);
                // The cats' crowds (a far model per coat) are made here, under
                // the loading screen, not when the first town is drawn.
                towns.prepare_animals(world)?;
                // Up already when the front end sent us; a direct start shows it here.
                if !world.loading_shown() {
                    world.show_loading(solvane_game::loading::screen(
                        &menu_skin,
                        enter_text.clone(),
                    ));
                }
                world.set_loading_upload_budget(Some(std::time::Duration::from_millis(32)));
            }
            if !art_ready {
                let combat_ready = combat_hud.poll_art(frame, &menu_skin, &kit.class, &known)?;
                let map_ready = map_ui.poll_art(frame)?;
                art_ready = combat_ready && map_ready;
                parts.mark(world, "HUD art");
            }
            // The travel song plays on under the loading and lingers after it.
            if let Some(t) = travel.as_mut() {
                t.set_level(prefs.borrow().opts.sound.soundtrack);
                t.update(world, world.loading_shown(), last_fight, frame.dt)?;
                world.report("music_travel", t.playing().map_or("over", |t| &t.id));
            }
            Ok(true)
        })();
        self.art_ready = art_ready;
        self.first = first;
        go
    }

    /// Held by a pillar, a trunk or a wall: map the land's solids round the
    /// companion, so it routes round them as the mobs do.
    fn companion_land_map(
        world: &World,
        bg: &mut net::BotGuest,
        map_towns: &solvane_game::towns::MapTowns,
        camp_plans: &[solvane_game::camps::CampPlan],
    ) {
        if let Some(f) = bg.wants_land_map() {
            let f = Vec3::from_array(f);
            let mut map = land::land_walk_map(world, f, |x, z| map_towns.ground_under([x, f.y, z]));
            solvane_game::camps::block(&mut map, camp_plans);
            bg.add_land_map(Arc::new(map));
        }
    }

    /// Is this companion below the land (in a cave dug under it)? There the
    /// land's solids make no map for it to route on.
    fn companion_below_land(bg: &mut net::BotGuest, continent: &Continent) {
        let me = bg
            .side
            .me()
            .and_then(|me| bg.world().player(me))
            .map(|p| p.feet);
        if let Some([x, y, z]) = me {
            bg.set_underground(y < continent.height(x, z) - COMPANION_UNDER_M);
        }
    }

    /// Co-op news: the session's, then a peer in this process (the co-op
    /// demos), and what each notice means for this screen.
    fn session_news(&mut self, world: &mut World, frame: &Frame) -> EngineResult<bool> {
        let PlayLoop {
            ref mut add_local,
            ref mut camp_plans,
            ref mut cam,
            mut clock_s,
            ref mut code_file,
            ref mut combat_hud,
            companion,
            ref mut continent,
            ref mut continuing,
            ref mut coop_code,
            mut drawn_yaw,
            mut feet0,
            mut friend_seen,
            mut friends_joined,
            ref mut game_server,
            ref mut host,
            ref mut local_friend,
            ref mut make,
            ref mut map_towns,
            mut my_unit,
            ref mut outfit_looks,
            ref mut over,
            paused,
            ref mut peer,
            ref mut relay,
            ref mut roster,
            rules,
            ref mut session,
            ref mut start,
            ref mut towns,
            towns_arrive,
            ref mut wardrobe,
            mut who,
            ..
        } = *self;
        let go = (|| -> EngineResult<bool> {
            // Co-op: the session's news first (a guest's world arrives here, also
            // while loading), then a peer in this process (the co-op demos).
            let mut notices = vec![];
            match session {
                Session::Hosting(hs) => {
                    let lead = who;
                    notices.extend(hs.poll(host, |h, w| {
                        if let Some(at) = roster.pending_at() {
                            return at;
                        }
                        let p = h.player(lead).expect("the host plays");
                        // Guests stand beside the host, left and right in turn.
                        let side = if w.0 % 2 == 1 { 1.0 } else { -1.0 };
                        let off = 2.2 * w.0.div_ceil(2) as f32 * side;
                        let [sin, cos] = flat::toward(p.yaw_deg);
                        let (x, z) = (p.feet[0] - cos * off, p.feet[2] + sin * off);
                        let at = h.guest_landing(lead, [x, z]).unwrap_or_else(|| {
                            [x, map_towns.ground_under([x, p.feet[1], z]) + 0.05, z]
                        });
                        (at, p.yaw_deg)
                    }));
                }
                Session::Guest(g) => {
                    notices.extend(g.poll(host, &*make));
                    if let Some(c) = g.clock_s.take() {
                        clock_s = c;
                    }
                }
                Session::Visiting(g) => {
                    notices.extend(g.poll(host, &*make));
                    if let Some(c) = g.clock_s.take() {
                        clock_s = c;
                    }
                }
                Session::Serving => notices.extend(game_server.take_notices()),
                Session::Solo => {}
            }
            match peer.as_mut() {
                Some(Peer::Host(hh)) => {
                    let steps = frame.sim.steps;
                    for n in hh.step(steps, frame.dt, clock_s, |x, z| continent.height(x, z)) {
                        solvane_game::glog!("solvane: in-process host: {n:?}");
                    }
                }
                Some(Peer::Guests(_)) if companion && paused && rules.session.pause.solo => {}
                Some(Peer::Guests(group)) => {
                    for bg in group.iter_mut() {
                        Self::companion_below_land(bg, continent);
                        for n in bg.walk(
                            frame.dt,
                            |from, velocity, dt| {
                                let (mut at, held) = land::walk_body(
                                    world,
                                    Vec3::from_array(from),
                                    velocity,
                                    dt,
                                    land::BODY_RADIUS_M,
                                );
                                at.y = map_towns.body_y([at.x, from[1], at.z], 1.7);
                                if (at.y - from[1]).abs() > 0.65 {
                                    (from, true)
                                } else {
                                    (at.to_array(), held)
                                }
                            },
                            &*make,
                        ) {
                            solvane_game::glog!("solvane: in-process friend: {n:?}");
                        }
                        Self::companion_land_map(world, bg, map_towns, camp_plans);
                        world.report("friend_mirror", bg.world().is_mirror());
                        world.report("friend_hits_seen", bg.hits_seen);
                        world.report("friend_kills_seen", bg.kills_seen);
                        friend_seen = (bg.hits_seen, bg.kills_seen);
                    }
                }
                None => {}
            }
            for n in notices {
                match n {
                    Notice::Opened { code } => {
                        if matches!(session, Session::Serving) {
                            combat_hud.say(
                                "Your game is listed: friends find it in Join game".into(),
                                "gold",
                            );
                        } else if !companion {
                            combat_hud.say(
                                format!("Friends can join your world with the code {code}"),
                                "gold",
                            );
                        }
                        if let Some(f) = code_file.as_ref().filter(|_| !companion) {
                            if let Err(e) = std::fs::write(f, &code) {
                                return Err(bad(format!("SOLVANE_COOP_CODE_FILE {f}: {e}")));
                            }
                        }
                        for c in continuing.drain(..) {
                            let copy =
                                Host::new(rules, solvane_game::host::OpenGround, "Joining", vec![]);
                            add_local(peer, &relay, &code, c, copy);
                        }
                        if let Some((c, copy)) = local_friend.take() {
                            add_local(peer, &relay, &code, c, copy);
                        }
                        solvane_game::glog!("solvane: the world is open to friends, code {code}");
                        *coop_code = Some(code);
                    }
                    Notice::Failed { reason } => {
                        roster.cancel_pending();
                        solvane_game::glog!("solvane: co-op: {reason}");
                        combat_hud.say(reason, "bad");
                    }
                    Notice::Joined { name, who: seat } => {
                        roster.joined(host, seat, &name);
                        friends_joined += 1;
                        combat_hud.say(format!("{name} joins the world"), "gold");
                    }
                    Notice::Left { name, .. } => {
                        combat_hud.say(format!("{name} went home"), "quiet");
                    }
                    Notice::Welcome { who: me } => {
                        let p = host
                            .player(me)
                            .ok_or_else(|| bad("the host's world has no place for us"))?;
                        who = me;
                        my_unit = p.unit;
                        feet0 = Vec3::from_array(p.feet);
                        if !towns_arrive {
                            towns.prepare_start(feet0)?;
                        }
                        if let (Some(w), Some(looks)) = (wardrobe.as_mut(), outfit_looks.as_ref()) {
                            w.begin(rules, looks, &p.inventory)?;
                        }
                        start.yaw_deg = p.yaw_deg;
                        cam.yaw = p.yaw_deg;
                        drawn_yaw = p.yaw_deg;
                        solvane_game::glog!("solvane: in the host's world as player {}", me.0);
                    }
                    Notice::HostClosing { seconds } => combat_hud.say(
                        format!("The host is leaving: you go home in {seconds:.0} s"),
                        "bad",
                    ),
                    Notice::Over { reason } => {
                        solvane_game::glog!("solvane: co-op over: {reason}");
                        *over = Some(reason);
                    }
                }
            }
            Ok(true)
        })();
        self.clock_s = clock_s;
        self.drawn_yaw = drawn_yaw;
        self.feet0 = feet0;
        self.friend_seen = friend_seen;
        self.friends_joined = friends_joined;
        self.my_unit = my_unit;
        self.who = who;
        go
    }

    /// A finished autosave, and leaving when the host is gone.
    fn saves_and_leaving(&mut self, frame: &Frame) -> EngineResult<bool> {
        let PlayLoop {
            ref mut character,
            ref mut charting,
            ref mut combat_hud,
            ref mut host,
            ref mut map_id,
            ref mut over,
            played_s,
            ref mut roster,
            mut saved_at,
            ref mut saves,
            ref mut session,
            ref mut to_menu,
            who,
            ref mut writer,
            ..
        } = *self;
        let go = (|| -> EngineResult<bool> {
            // Poll without blocking during play. A departing guest must not
            // race a previous autosave when writing their final character.
            if let Some(result) = writer.complete(roster, over.is_some()) {
                match result {
                    Ok(()) => saved_at = Some(frame.time),
                    Err(e) => {
                        saved_at = None;
                        combat_hud.say(format!("Save incomplete: {}", e.0), "bad");
                    }
                }
            }
            // The host is gone (or never let us in): our character is saved as
            // our copy of the host's world has it, and we go home.
            if let Some(reason) = over.take() {
                if let (Some(c), true) = (character.as_ref(), host.is_mirror()) {
                    if let Some(new) = host.character_save(
                        who,
                        c,
                        front::WORLD,
                        &map_id,
                        played_s,
                        now_s(),
                        version(),
                    ) {
                        let mut new = new;
                        new.chart = charting.save();
                        saves.save_character(&new).map_err(|e| bad(e.0))?;
                        *character = Some(new);
                    }
                }
                match session {
                    Session::Guest(g) => g.leave(),
                    Session::Visiting(g) => g.leave(),
                    _ => {}
                }
                if engine::env::verify_run() {
                    return Err(bad(format!("co-op: {reason}")));
                }
                to_menu.ask(Some(format!("Back from co-op: {reason}.")));
                return Ok(false);
            }
            Ok(true)
        })();
        self.saved_at = saved_at;
        go
    }

    /// Covered uploads, HUD warm-up, the land loader and the camps it
    /// dresses; a guest waits for the host's world.
    fn load_world(
        &mut self,
        world: &mut World,
        frame: &Frame,
        parts: &mut Parts,
    ) -> EngineResult<bool> {
        let PlayLoop {
            art_ready,
            ref mut cam,
            ref mut camp_fires,
            ref mut combat_hud,
            ref mut continent,
            ref mut dressing_job,
            ref mut dungeon_props,
            feet0,
            ref mut host,
            mut hud_warm,
            ref mut shafts,
            ref mut kit,
            ref mut land_loader,
            ref mut load_budget,
            ref mut map_ui,
            ref mut over,
            ref mut pending_camps,
            ref mut pocket_world,
            ref mut pockets_plan,
            ref mut prefs,
            ref mut prepared_caves,
            ref mut session,
            ref mut sounds,
            mut towns_near_start,
            ..
        } = *self;
        let go = (|| -> EngineResult<bool> {
            // Keep polling the session and UI above while a covered frame
            // drains. Never publish another slice into a backed-up renderer.
            if world.loading_uploads_pending() {
                return Ok(false);
            }
            // Give the procedural HUD textures their own covered update, separate
            // from the last cave, the avatar and its first physics step.
            if art_ready && !hud_warm {
                if solvane_game::dungeon::hoist::Shaft::warm_falls(shafts, world)? {
                    parts.mark(world, "hoist waterfall material");
                    return Ok(false);
                }
                combat_hud.warm_combat(frame);
                map_ui.warm_minimap(frame, kit.level, prefs.borrow().opts.interface.map_peril);
                hud_warm = true;
                parts.mark(world, "HUD materials");
                return Ok(false);
            }
            if let Some(l) = land_loader.as_mut() {
                let Some(stats) = l.step(world, *load_budget)? else {
                    world.set_loading_progress(0.85 * l.progress());
                    return Ok(false);
                };
                // The engine ticks the new stream at the end of *this* frame.
                // Start at the arrival point, before the avatar and its swept
                // camera exist, so the workers never build the menu's terrain.
                world.look_first_person(feet0, cam.yaw, cam.pitch);
                startup_mark("land complete");
                let pocket_assets = l.take_pocket_assets();
                let camp_props = l.take_camp_props();
                solvane_game::dungeon::DungeonProps::bind_pockets(
                    dungeon_props,
                    pocket_assets.as_ref(),
                    camp_props.as_ref(),
                )?;
                *land_loader = None;
                world.report("piece_meshes", stats.piece_meshes);
                let pw = solvane_game::pockets::PocketWorld::spawn(
                    world,
                    pockets_plan.clone(),
                    pocket_assets.as_ref(),
                    &|x, z| continent.drawn_height(x, z),
                )?;
                for (kind, at) in &pw.audio_emitters {
                    sounds.add_emitter(kind, *at);
                }
                *pocket_world = Some(pw);
                *pending_camps = Some(camp_props);
                world.set_loading_progress(0.85);
                parts.mark(world, "pockets");
                return Ok(false);
            }
            if pending_camps.is_some() {
                let Some(result) = dressing_job.poll() else {
                    return Ok(false);
                };
                let (camps, caves) = result.map_err(bad)??;
                *prepared_caves = Some(caves);
                let dressed = camps.spawn(world, pending_camps.take().expect("pending camps"))?;
                world.report("camp_fires", dressed.fires.len());
                for f in &dressed.fires {
                    sounds.add_emitter("campfire", *f);
                }
                for drum in dressed.drums {
                    sounds.add_emitter("war_drum", drum);
                }
                *camp_fires = dressed.fires;
                towns_near_start = Some(0);
                parts.mark(world, "camp dressing");
                return Ok(false);
            }
            parts.mark(world, "session");
            // A guest waits for the host's world before its ground loads.
            if session.guest() && !host.is_mirror() && over.is_none() {
                world.set_loading_progress(0.85);
                return Ok(false);
            }
            Ok(true)
        })();
        self.hud_warm = hud_warm;
        self.towns_near_start = towns_near_start;
        go
    }

    /// Every town near the start before the world shows, then the built
    /// sites (Keep, Thornwall, Saint Veyn, delves) and the portals.
    fn draw_start_towns(&mut self, world: &mut World, parts: &mut Parts) -> EngineResult<bool> {
        let PlayLoop {
            ref mut cloister,
            ref mut continent,
            ref mut delve_plan,
            ref mut delve_set,
            ref mut doorways,
            feet0,
            ref mut folk,
            ref mut gatehouse,
            ref mut host,
            ref mut keep_plan,
            ref mut load_budget,
            ref mut portal_stone,
            ref mut rifts,
            ref mut sounds,
            ref mut thornwall_plan,
            ref mut towns,
            towns_arrive,
            mut towns_near_start,
            ref mut veyn_plan,
            ref mut wonders_job,
            ..
        } = *self;
        let go = (|| -> EngineResult<bool> {
            // Every town near the start before the world shows (no pop-in on
            // the first frames), as many per frame as the budget allows.
            if let Some(drawn) = towns_near_start.as_mut() {
                // SOLVANE_TOWNS=arrive: none behind the loading screen, so the
                // start's town comes in the way a town does that one walks up to.
                // Else built on the towns' thread and handed over in big slices,
                // the loading screen moving between them.
                if !towns_arrive {
                    let (came, done) = towns.draw_near(world, feet0, *load_budget)?;
                    for id in came {
                        solvane_game::gnote!("solvane: drew the town {id}");
                        town_arrived(folk, sounds, &towns, &id)?;
                        *drawn += 1;
                    }
                    if !done {
                        world.set_loading_progress(0.85);
                        return Ok(false);
                    }
                }
                // The one-shot world handoff below consumes this result. Keep
                // servicing the window and co-op while the worker is unfinished.
                if wonders_job.as_ref().is_some_and(|job| !job.is_finished()) {
                    return Ok(false);
                }
                world.report("towns_near_start", *drawn);
                towns_near_start = None;
                let built = portals::spawn_monuments(
                    world,
                    doorways.looks(),
                    &portal_stone,
                    host.travel_nodes(),
                    |x, z| continent.height(x, z),
                )?;
                world.report("travel_nodes", built);
                // The planes' pocket worlds and the rifts onto them, behind the loading screen.
                rifts.build(world)?;
                for node in host.travel_nodes() {
                    let (x, z) = (node.at[0], node.at[1]);
                    sounds
                        .add_emitter("travel_node", Vec3::new(x, continent.height(x, z) + 1.5, z));
                }
                if let Some(plan) = veyn_plan.take() {
                    *cloister = Some(plan.spawn(world, &host)?);
                }
                if let Some(plan) = thornwall_plan.take() {
                    plan.spawn(world)?;
                }
                if let Some(plan) = keep_plan.take() {
                    for fire in plan.fires() {
                        sounds.add_emitter("campfire", fire);
                    }
                    *gatehouse = Some(plan.spawn(world, &host)?);
                }
                if let Some(plan) = delve_plan.take() {
                    *delve_set = Some(plan.spawn(world, &host)?);
                }
                parts.mark(world, "built sites and portals");
                return Ok(false);
            }
            Ok(true)
        })();
        self.towns_near_start = towns_near_start;
        go
    }

    /// The caves' dressing, a few a frame, then the wonders and the avatar.
    fn dress_caves(
        &mut self,
        world: &mut World,
        frame: &Frame,
        parts: &mut Parts,
    ) -> EngineResult<bool> {
        let PlayLoop {
            mut body,
            ref mut cam,
            mut cave_cursor,
            mut cave_lamps,
            mut cave_props,
            ref mut charting,
            ref mut continent,
            ref mut dungeon_props,
            ref mut entry,
            ref mut face_weights,
            feet0,
            ref mut hinges,
            planned_camp_count,
            planned_clash_count,
            planned_pocket_count,
            ref mut prepared_caves,
            ref mut rig,
            scale,
            ref mut sounds,
            ref mut start,
            ref mut wonders,
            ref mut wonders_job,
            ..
        } = *self;
        let go = (|| -> EngineResult<bool> {
            if let Some(caves) = prepared_caves.as_mut() {
                let began = std::time::Instant::now();
                let count = continent.dungeons.len();
                while cave_cursor < count {
                    let w = &continent.dungeons[cave_cursor];
                    let shown = caves.spawn_next(world, w, &dungeon_props[cave_cursor])?;
                    self.rotors.extend(shown.rotors);
                    self.spills.extend(shown.spills);
                    self.embers.extend(shown.embers);
                    if shown.grille.is_some() {
                        self.grille = shown.grille;
                    }
                    if shown.reveal.is_some() {
                        self.slime = Some(solvane_game::dungeon::underways::slime::Warning::new(
                            world,
                        )?);
                        self.reveal = shown.reveal;
                    }
                    self.ladders.extend(shown.ladders);
                    hinges.install(world, w)?;
                    cave_lamps += shown.lamps.len();
                    cave_props += shown.props;
                    for (kind, at) in shown.fires {
                        sounds.add_emitter(kind, at);
                    }
                    cave_cursor += 1;
                    if began.elapsed() >= std::time::Duration::from_millis(12) {
                        break;
                    }
                }
                parts.mark(world, "cave dressing");
                if cave_cursor < count {
                    world.set_loading_progress(0.85 + 0.05 * cave_cursor as f32 / count as f32);
                    return Ok(false);
                }
                *prepared_caves = None;
                dungeon_props.clear();
                world.report("planned_camps", planned_camp_count);
                world.report("planned_pockets", planned_pocket_count);
                world.report("planned_clashes", planned_clash_count);
                world.report("dungeon_lamps", cave_lamps);
                world.report("dungeon_props", cave_props);
                if let Some(job) = wonders_job.take() {
                    let prepared = job
                        .join()
                        .map_err(|_| bad("the wonders thread panicked"))?
                        .map_err(bad)?;
                    let w = solvane_game::wonders::Wonders::spawn(
                        world,
                        prepared,
                        continent.dungeons.clone(),
                    )?;
                    for (kind, at) in w.sound_emitters() {
                        sounds.add_emitter(kind, *at);
                    }
                    charting.add_places(w.map_places());
                    world.report("wonders", w.sites.len());
                    *wonders = Some(w);
                }
                let b = world.spawn_animated_shared(
                    rig.model.clone(),
                    Place::new(feet0.x, feet0.y, feet0.z)
                        .with_yaw_deg(start.yaw_deg)
                        .with_scale(scale),
                )?;
                for (m, w) in face_weights.iter() {
                    world.set_morph_weight(b, m, *w)?;
                }
                world.set_anim_graph(b, rig.graph())?;
                world.set_foot_ik(b, Some(FootIk::default()))?;
                body = Some(b);
                parts.mark(world, "wonders and avatar");
                // The ground streams in around the camera: aim it first, load
                // the ground there, then let the character stand on it.
                cam.place(world, b, feet0, 0.0);
                startup_mark("world dressed");
                *entry = Some(solvane_game::arrival::Entry::new(
                    world,
                    b,
                    feet0,
                    walker(scale),
                    frame.time,
                ));
                world.set_loading_progress(0.90);
                // Give the renderer at least one covered sync for the avatar
                // and the last cave before the screen may fade.
                return Ok(false);
            }
            Ok(true)
        })();
        self.body = body;
        self.cave_cursor = cave_cursor;
        self.cave_lamps = cave_lamps;
        self.cave_props = cave_props;
        go
    }

    /// The player's arrival: the first physics steps on loaded ground.
    fn place_player(
        &mut self,
        world: &mut World,
        frame: &Frame,
        parts: &mut Parts,
    ) -> EngineResult<bool> {
        let humanoids_awaited = self.entry.is_some() && self.humanoids_awaited_at(self.feet0);
        let PlayLoop {
            art_ready,
            body,
            ref mut entry,
            ref mut face_weights,
            ref mut host,
            ref mut outfit_looks,
            ref mut rig,
            rules,
            ref mut sounds,
            ref mut wardrobe,
            who,
            ..
        } = *self;
        if let (Some(loading), Some(b)) = (entry.as_mut(), body) {
            // The short sounds are decoded by now, or nearly (a worker
            // thread does it while the land loads).
            if !art_ready || sounds.loading()?.is_some() {
                return Ok(false);
            }
            // The player's outfit: dressed on a thread while the land loads
            // (reading the garments and dressing took 260 ms in the first
            // frame after the loading screen).
            if let (Some(w), Some(l), Some(inv)) = (
                wardrobe.as_mut(),
                outfit_looks.as_ref(),
                host.inventory(who),
            ) {
                if w.sync(world, b, rules, l, inv)? {
                    for (m, wt) in face_weights.iter() {
                        let _ = world.set_morph_weight(b, m, *wt);
                    }
                }
                if w.busy() {
                    return Ok(false);
                }
            }
            // The humanoid camps round the player, dressed on threads since
            // the loading began (dress_humanoids_ahead).
            if humanoids_awaited || self.far_life.waiting() {
                return Ok(false);
            }
            // The player's own body and whoever stands near: until a body is
            // on the card, only the staff it holds is drawn.
            if world.bodies_pending(self.feet0, BODIES_READY_M) {
                return Ok(false);
            }
            // No inputs or host movement while the first physics step runs
            // under cover. Next frame still polls co-op and checks uploads.
            let release = loading.poll(world, frame.time, frame.dt)?;
            parts.mark(world, "player arrival");
            let Some(ready) = release else {
                return Ok(false);
            };
            *entry = None;
            world.report("character", rig.kind);
            world.report("combat_clips", rig.baked);
            world.report("clip_bake_s", rig.bake_s);
            world.report("ground_ready", ready);
            // The loading screen fades away over the world.
            world.set_loading_progress(1.0);
            let stats = world.loading_stats();
            world.report("loading_frames", stats.frames);
            world.report("loading_longest_gap_s", stats.longest_gap_s);
            world.hide_loading(solvane_game::loading::FADE_S);
            startup_mark("control");
        }
        Ok(true)
    }

    /// 1. Intents: chat, Escape and the cheat menu; pause; the world's hour.
    fn intents(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
    ) -> EngineResult<IntentsOut> {
        let PlayLoop {
            ref mut character,
            ref mut cheat_ui,
            mut clock_s,
            companion,
            demo,
            ref mut host,
            ref mut inv_ui,
            ref mut map_ui,
            ref mut party_ui,
            mut paused,
            mut played_s,
            ref mut roster,
            rules,
            ref mut session,
            session_start_played_s,
            mut since_save,
            sky_speed,
            ref mut spells,
            who,
            ..
        } = *self;
        let Tick { ref mut parts, .. } = *t;
        if let Some(review) = spells {
            review.begin_frame(frame.dt);
        }

        parts.mark(world, "land and towns loading");
        // 1. Intents: the bot on the rules tick, or the keys once a frame.
        // Escape with nothing targeted opens the game menu; a solo game pauses
        // under it (session.json pause), co-op never does.
        // Escape goes to the topmost window first (it closes itself: loot,
        // trade, a player trade, books, the map, the cheat menu ...); only
        // an Escape no window took is the game's.
        let party = !demo && session.active() && host.in_party();
        // Escape and chat only need two flags. A full combat view evaluates
        // every ability, builds target descriptions and scans for threats.
        let (targeting, meditation) = host.player(who).map_or((false, false), |p| {
            let unit = host.fight().unit(p.unit);
            (unit.target().is_some(), unit.uses_reserves())
        });
        let show_chat = !demo
            && (party || meditation)
            && !paused
            && !inv_ui.open
            && !map_ui.open
            && !cheat_ui.open;
        let chatting = party_ui.keys(
            frame,
            show_chat && host.player(who).is_some_and(|p| p.dead_since.is_none()),
        );
        let esc = !chatting && frame.ui.escape_for_game();
        // Ctrl+Shift+F12 opens the cheat menu.
        if !demo && !chatting {
            cheat_ui.keys(frame);
        }
        if character.is_some() && esc && (paused || !targeting) {
            if roster.open {
                roster.open = false;
            } else {
                paused = !paused;
            }
        }
        // A local companion pauses with its player. Remote friends never pause.
        let frozen = paused && rules.session.pause.solo && (!session.active() || companion);
        let sim_steps = if frozen { 0 } else { frame.sim.steps };
        if !frozen {
            played_s += frame.dt as f64;
            clock_s += frame.dt as f64 * sky_speed;
            since_save += frame.dt;
        }
        // Exclude the loading screen, pauses and time already on a saved character.
        let session_played_s = played_s - session_start_played_s;
        // Camps live by the hour of the day (who sleeps, who keeps watch).
        host.set_hour(SkyClock::sky_of(&rules.world, clock_s).0);
        // Vendors restock by the world's day (host_trade.rs).
        host.set_clock(clock_s);
        self.clock_s = clock_s;
        self.paused = paused;
        self.played_s = played_s;
        self.since_save = since_save;
        Ok(IntentsOut {
            sim_steps,
            party,
            chatting,
            esc,
            session_played_s,
            frozen,
            show_chat,
        })
    }

    /// The rules' ticks: the bot or the keys, the host, the co-op session.
    fn rules_ticks(
        &mut self,
        world: &mut World,
        frame: &Frame,
        intents_out: &mut IntentsOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            aug_demo,
            bars_demo,
            ref mut bot,
            ref mut camp_shot,
            climb_demo,
            clock_s,
            ref mut combat_hud,
            mut companion,
            ref mut coop_code,
            death_demo,
            demo,
            ref event_check,
            faction_demo,
            ref mut game_server,
            ref mut harbour_walk,
            ref mut hollow_walk,
            ref mut host,
            hud_demo,
            inn_demo,
            items_demo,
            ref mut keep_walk,
            ref mut overland,
            ref mut peer,
            played_s,
            portal_demo,
            quest_demo,
            recovery_demo,
            ref mut relay,
            ref mut roster,
            rules,
            services_demo,
            ref mut session,
            solids_demo,
            spell_demo,
            ref mut spells,
            summon_demo,
            ref mut summoning,
            swim_demo,
            ref sweep,
            trade_demo,
            veil_demo,
            watch_demo,
            who,
            ..
        } = *self;
        let IntentsOut { sim_steps, .. } = *intents_out;
        if sim_steps > 0 {
            if let Some(ov) = overland.as_mut() {
                ov.sync(host, solvane_game::host::overland::MAX_CELLS_PER_TICK)
                    .map_err(engine::prelude::EngineError::InvalidValue)?;
            }
        }
        for _ in 0..sim_steps {
            world.begin_sim_step();
            game_server.tick(host, clock_s);
            for (id, name) in host.take_fallen_companions() {
                let delay = rules.session.party.companion_return_s;
                roster.fallen(&name, played_s, delay);
                if let Some(Peer::Guests(group)) = peer.as_mut() {
                    group.retain_mut(|bg| {
                        if bg.side.me() == Some(id) || bg.name == name {
                            bg.side.leave();
                            false
                        } else {
                            true
                        }
                    });
                }
                combat_hud.say(
                    format!(
                        "{name} fell and will return home in {} minutes.",
                        delay / 60
                    ),
                    "bad",
                );
                if matches!(&peer, Some(Peer::Guests(group)) if group.is_empty()) {
                    if let Session::Hosting(hs) = session {
                        hs.leave();
                    }
                    *peer = None;
                    *session = Session::Solo;
                    host.stop_publishing();
                    *relay = net::Relay::new();
                    *coop_code = None;
                    companion = false;
                }
            }
            if let Session::Hosting(hs) = session {
                if let Err(e) = hs.publish(host, clock_s) {
                    combat_hud.say(format!("Friends could not be told: {e}"), "bad");
                }
            }
            if let Some(script) = summoning.as_mut() {
                script.step(host, who, session)?;
            }
            if let Some(review) = spells {
                review.step(host, who, session);
            }
            if demo
                && hollow_walk.is_none()
                && harbour_walk.is_none()
                && keep_walk.is_none()
                && !spell_demo
                && !summon_demo
                && !items_demo
                && !hud_demo
                && !portal_demo
                && !quest_demo
                && !watch_demo
                && !faction_demo
                && !trade_demo
                && !services_demo
                && !aug_demo
                && !bars_demo
                && !inn_demo
                && camp_shot.is_none()
                && !solids_demo
                && !swim_demo
                && event_check.is_none()
                && !climb_demo
                && !death_demo
                && !recovery_demo
                && !veil_demo
                && sweep.is_none()
                && self.dialog_demo.is_none()
                && self.look_sweep.is_none()
                && self.film.is_none()
            {
                if let (Some(p), Some(v)) = (host.player(who).cloned(), view::combat(&host, who)) {
                    let at = v
                        .target
                        .as_ref()
                        .and_then(|t| host.mob(t.unit))
                        .map(|m| m.feet);
                    for i in bot.step(host.time_s(), frame.sim.dt, &p, &v, at) {
                        session.act(host, who, i);
                    }
                }
            }
        }
        self.companion = companion;
        Ok(())
    }

    /// F8's hour, the co-op line, verify values and the built sites' ticks.
    fn clock_and_sites(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        intents_out: &mut IntentsOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            mut clock_s,
            ref mut cloister,
            companion,
            ref mut coop_code,
            ref mut delve_set,
            friends_joined,
            ref game_server,
            ref mut gatehouse,
            ref mut host,
            rules,
            ref mut session,
            ..
        } = *self;
        let Tick { ref mut parts, .. } = *t;
        let IntentsOut { party, .. } = *intents_out;
        // F8 skips an hour of the world clock: dusk and night without waiting.
        if frame
            .ui
            .ctx()
            .input(|i| i.key_pressed(engine::egui::Key::F8))
        {
            clock_s = SkyClock::hour_later(&rules.world, clock_s);
        }
        // The day and hour are on the minimap's plaque (world_map.rs).
        // Co-op: the code friends join with, and who is here.
        let chat_hint = if party { "   Enter to chat" } else { "" };
        let coop_line = match &session {
            Session::Hosting(_) if companion => Some(format!("Local party{chat_hint}")),
            Session::Hosting(hs) => hs.code().map(|c| {
                let n = hs.guests().len();
                let max = rules.session.party.max_players.saturating_sub(1);
                format!("Co-op code {c}   {n} of {max} friends here{chat_hint}")
            }),
            Session::Guest(_) | Session::Visiting(_) => {
                Some(format!("Guest in a friend's world{chat_hint}"))
            }
            Session::Serving => Some(match game_server.code() {
                Some(_) => {
                    let n = game_server.guests();
                    let max = rules.session.party.max_players.saturating_sub(1);
                    let name = game_server.listed_name().unwrap_or_default();
                    format!("Hosting {name}   {n} of {max} friends here{chat_hint}")
                }
                None => "Opening your game...".to_string(),
            }),
            Session::Solo => None,
        };
        if let Some(line) = coop_line {
            frame
                .ui
                .text_styled(Anchor::Top, line, 14.0, rgb(150, 210, 255));
        }
        if world.is_verifying() {
            if let Session::Hosting(hs) = &session {
                world.report("coop_guests", hs.guests().len());
                let kb_s = hs.bytes_out() as f32 / 1024.0 / host.time_s().max(1.0);
                world.report("coop_kb_per_s", format!("{kb_s:.2}"));
                let parts: Vec<String> = hs
                    .bytes_by_part()
                    .iter()
                    .map(|(k, b)| format!("{k} {:.1}", *b as f32 / 1024.0))
                    .collect();
                world.report("coop_kb_by_part", parts.join(", "));
            }
            world.report("coop_code", coop_code.clone().unwrap_or_default());
            world.report("friends_joined", friends_joined);
        }
        if let Some(ref mut site) = gatehouse {
            site.sync(world, &host, frame.dt)?;
        }
        if let Some(ref mut delves) = delve_set {
            delves.sync(world, &host, frame.dt)?;
        }
        if let Some(player) = world.character(t.me) {
            let feet = player.feet;
            for rotor in &mut self.rotors {
                rotor.sync(
                    world,
                    feet,
                    host.time_s(),
                    host.mechanism_open(rotor.clutch()),
                )?;
            }
        }
        for spill in &mut self.spills {
            spill.sync(world)?;
        }
        for embers in &mut self.embers {
            embers.sync(world)?;
        }
        for shaft in &mut self.shafts {
            shaft.sync(
                world,
                host,
                t.me,
                if intents_out.frozen { 0. } else { frame.dt },
            )?;
        }
        parts.mark(world, "intents and rules");
        if let Some(ref mut site) = cloister {
            site.sync(world, &host, frame.dt)?;
        }
        parts.mark(world, "Saint Veyn");
        self.clock_s = clock_s;
        Ok(())
    }

    /// The sky and regional weather follow the world clock.
    fn sky_and_weather(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut air_follow,
            ref mut cam,
            clock_s,
            ref mut combat_hud,
            ref mut continent,
            ref mut glade_fog,
            ref mut light,
            ref mut pocket_world,
            ref mut region_airs,
            ref mut region_grades,
            ref mut region_mist,
            ref mut region_mists,
            ref mut region_snow,
            ref mut region_waters,
            rules,
            ref mut weather_sys,
            ..
        } = *self;
        let Tick { ref mut parts, .. } = *t;
        // The sky and regional weather follow the world clock.
        if let Some(mut sky) = world.physical_sky() {
            let (hour, day) = SkyClock::sky_of(&rules.world, clock_s);
            sky.hour = hour;
            sky.day = day;
            world.set_physical_sky(Some(sky));
            let eye = world.camera().eye();
            let forward = (world.camera().target() - eye).normalize_or(Vec3::Z);
            let world_time_hours = day * 24.0 + hour;
            let wx = weather_sys.update(
                world,
                &continent,
                world_time_hours,
                eye,
                forward,
                cam.indoors > 0.5,
                air_follow.is_some(),
                light.air,
                frame.dt,
            )?;
            if let Some(msg) = wx.notice {
                combat_hud.say(msg.into(), "quiet");
            }
            world.report("weather", wx.state.report_label());
            world.report("weather_rain", wx.state.sky.rain);
            world.report("weather_outdoor_rain", wx.state.outdoor_rain);
            world.report(
                "weather_spot",
                wx.state.active_spot.as_deref().unwrap_or("none"),
            );
            world.report("weather_lightning", world.lightning_level());
            world.report("weather_lightning_peak", weather_sys.peak_lightning_level());
            world.report("weather_lightning_strikes", weather_sys.lightning_strikes());
            world.report("weather_wetness", world.wetness());
            world.report("weather_star_ash", wx.state.star_ash_intensity);
            world.report("weather_meteors", wx.active_meteors as u32);
            parts.mark(world, "weather");
            world.report("sky_hour", hour);
            let l = world.light().clone();
            world.report(
                "sky_light",
                format!(
                    "{:.3} {:.3} {:.3} amb {:.3}",
                    l.color.x, l.color.y, l.color.z, l.ambient
                ),
            );
            world.report("sky_exposure", world.bloom().exposure());
            world.report("eye_stops", world.eye_adaptation_stops());
            for (i, v) in sky.moon_views(world.moons()).iter().enumerate() {
                let d = v.moon.dir;
                let bearing = solvane_game::attractions::screen_bearing(d).rem_euclid(360.0);
                world.report(
                    format!("moon_{i}"),
                    format!("el {:.0} bearing {:.0}", d.y.asin().to_degrees(), bearing),
                );
            }
            {
                let eye = world.camera().eye();
                let parts: Vec<(&str, f32)> = continent
                    .regions_at(eye.x, eye.z)
                    .into_iter()
                    .map(|(r, w)| (continent.map.regions[r].biome.as_str(), w))
                    .collect();
                // Keep one continuous grade from a low passage into a high
                // vault. A genuine opening to daylight still fades smoothly.
                cam.grade_cover = wx
                    .state
                    .grade_cover(cam.grade_cover, cam.near_roof, frame.dt);
                let outdoors = 1.0 - cam.grade_cover;
                let shift = solvane_game::look::GradeShift::mix(
                    parts
                        .iter()
                        .map(|(id, w)| (region_grades.get(*id), *w * outdoors))
                        .chain([(None, cam.grade_cover)]),
                );
                apply_grade(world, &light, cam.grade_cover, &shift)?;
                let pocket_water = pocket_world
                    .as_ref()
                    .and_then(|pw| pw.plan().water_tint_at(eye.x, eye.z))
                    .or_else(|| {
                        // A dungeon's water where the light file names it.
                        let here = |w: &&Arc<solvane_areas::dungeon::Warren>| {
                            region_waters.contains_key(w.id()) && w.open(eye.to_array()) > 0.
                        };
                        continent.dungeons.iter().find(here).map(|w| (w.id(), 1.0))
                    });
                solvane_game::look::WaterTint::follow_with_override(
                    world,
                    &region_waters,
                    parts.iter().copied(),
                    pocket_water,
                );
                region_mist.follow(world, &continent, &region_mists, eye)?;
                region_snow.follow(world, &continent, eye)?;
                glade_fog.follow(world, &continent, eye)?;
            }
            if let (Some(follow), Some(base)) = (air_follow.as_mut(), light.atmosphere.as_ref()) {
                let base_want = air_at(&continent, &region_airs, base, eye.x, eye.z);
                let pocket_want = pocket_world
                    .as_ref()
                    .map_or(base_want.clone(), |pw| pw.pocket_air_blend(&base_want, eye));
                let want = wx.state.modulate_air(&pocket_want);
                if let Some(a) = follow.step(&want, frame.dt) {
                    world.set_atmosphere(Some(atmosphere(a)))?;
                }
            }
        }
        Ok(())
    }

    /// The player's settings this frame: keys, mouse, sound levels.
    fn levels(&mut self, world: &mut World) -> EngineResult<LevelsOut> {
        let PlayLoop {
            ref mut bard_music,
            ref mut numbers,
            ref mut prefs,
            ref mut sounds,
            ref mut soundtrack,
            ..
        } = *self;
        // The player's settings this frame: keys, mouse, levels, numbers.
        let (keys, look_speed, invert_y, levels) = {
            let p = prefs.borrow();
            let c = &p.opts.controls;
            numbers.on = match setting("SOLVANE_NUMBERS").as_deref() {
                Some("off") => false,
                Some("on") => true,
                _ => p.opts.interface.combat_numbers,
            };
            (c.keys(), c.look_speed, c.invert_y, p.opts.sound.clone())
        };
        sounds.mix(world, &levels);
        soundtrack.set_level(levels.soundtrack);
        bard_music.set_level(levels.bard);
        Ok(LevelsOut {
            keys,
            look_speed,
            invert_y,
        })
    }

    /// The keys and mouse in play: abilities, targets, windows, the camera.
    fn controls(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        intents_out: &mut IntentsOut,
        levels_out: &mut LevelsOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut aug_ui,
            mut bar_shown,
            ref mut bar_ui,
            ref mut character,
            ref mut combat_hud,
            companion,
            demo,
            front_demo,
            hide_hud,
            ref mut hinges,
            ref mut host,
            ref mut inv_ui,
            ref mut is_banker,
            ref mut loot_click,
            ref mut map_ui,
            mut paused,
            ref mut pocket_inspect,
            ref mut pocket_world,
            ref mut prefs,
            ref mut quest_book,
            ref mut quest_ui,
            ref mut roster,
            ref mut service_ui,
            ref mut session,
            mut settings_from_bar,
            ref mut talk_click,
            ref mut talk_near,
            ref mut trade_ui,
            who,
            ref mut wonders_ui,
            ..
        } = *self;
        let Tick { me, now, .. } = *t;
        let IntentsOut { chatting, .. } = *intents_out;
        let LevelsOut { ref mut keys, .. } = *levels_out;
        // A click on a person last frame stands in for the Talk key once (and
        // is dropped if chat or a menu took the frame).
        let talk_clicked = talk_click.take_press();
        if !demo && !paused && !chatting {
            let me_xz = world.world_transform(me)?.w_axis.truncate();
            map_ui.keys(frame, [me_xz.x, me_xz.z], keys.get(Action::Map));
            inv_ui.keys(
                &frame.input,
                keys.get(Action::Inventory),
                keys.get(Action::Bags),
            );
            aug_ui.keys(&frame.input, keys.get(Action::Augments));
            bar_ui.keys(&frame.input, keys.get(Action::ActionBars), bar_shown);
            if frame.input.pressed(keys.get(Action::SwitchBar)) && !bar_ui.open {
                bar_shown = (bar_shown + 1) % bars::BARS;
            }
            if character.is_some()
                && frame.input.pressed(keys.get(Action::Settings))
                && !frame.ui.ctx().wants_keyboard_input()
            {
                paused = true;
                settings_from_bar = true;
                prefs.borrow_mut().ui.show();
            }
            // The Talk key, or a click on the person in reach (last frame's pick).
            let talk_key = frame.input.pressed(keys.get(Action::Talk))
                && !frame.ui.ctx().wants_keyboard_input();
            let talk_pressed = talk_clicked || talk_key;
            let recruit = talk_near.as_deref().and_then(|id| roster.at(id));
            if let Some(i) = recruit {
                if talk_pressed
                    && !inv_ui.open
                    && !map_ui.open
                    && !quest_ui.open()
                    && trade_ui.open().is_none()
                    && service_ui.open().is_none()
                    && (matches!(session, Session::Solo) || companion)
                {
                    roster.show(i);
                    paused = true;
                }
            }
            // Once Talk is selected at a shop or service desk the dialogue owns the key.
            let talking =
                quest_ui.talking_to().is_some() && quest_ui.talking_to() == talk_near.as_deref();
            let vendor_near = (talk_near.as_deref())
                .filter(|id| quest_book.person(id).is_some_and(|p| p.trade.is_some()))
                .filter(|_| !talking);
            if trade_ui.keys(vendor_near, keys.get(Action::Talk), talk_pressed)
                && trade_ui.open().is_some()
            {
                inv_ui.open = false;
                quest_ui.close_talk();
            }
            // By an innkeeper or a grave-keeper, their services.
            let service_near = (talk_near.as_deref())
                .filter(|id| quest_book.person(id).is_some_and(|p| p.serves.is_some()))
                .filter(|id| !talking && !is_banker(id));
            // By a banker, the vaults.
            let banker_near = (talk_near.as_deref()).filter(|id| is_banker(id));
            if trade_ui.bank_keys(banker_near, talk_pressed) && trade_ui.bank_open().is_some() {
                quest_ui.close_talk();
                service_ui.close();
            }
            if service_ui.keys(service_near, keys.get(Action::Talk), talk_pressed)
                && service_ui.open().is_some()
            {
                inv_ui.open = false;
                trade_ui.close();
                quest_ui.close_talk();
            }
            // A fixed mechanism takes priority over a player trade or pocket inscription.
            let nearby_door = talk_near
                .is_none()
                .then(|| hinges.request(world, me, me_xz, None))
                .flatten();
            let fixture = talk_near.is_none()
                && (nearby_door.is_some() || host.near_mechanism(who).is_some());
            let use_fixture = talk_near.is_none()
                && !inv_ui.open
                && !map_ui.open
                && !quest_ui.open()
                && trade_ui.open().is_none()
                && trade_ui.bank_open().is_none()
                && service_ui.open().is_none()
                && host.exchange(who).is_none()
                && talk_key;
            if use_fixture && fixture {
                if let Some(intent) = nearby_door.or_else(|| {
                    host.near_mechanism(who)
                        .map(|id| Intent::Interact(id.into()))
                }) {
                    if let Some(c) = character
                        .as_mut()
                        .filter(|_| !demo && !front_demo && !hide_hud)
                    {
                        solvane_game::field_guide::FieldGuide::action(&mut c.guide, &intent);
                    }
                    work_fixture(loot_click, combat_hud, host, session, who, intent);
                }
            } else if let Some(id) = use_fixture
                .then(|| host.emptied_cache_near(who).map(str::to_owned))
                .flatten()
            {
                session.act(host, who, Intent::Interact(id)); // the host says there is nothing left
            }
            let note = field_note(&self.towns, self.reveal.as_ref(), host.player(who));
            let player_near =
                (talk_near.is_none() && !fixture && note.is_none() && !pocket_inspect.is_open())
                    .then(|| player_near(&host, who))
                    .flatten();
            if let Some(i) = trade_ui.exchange_keys(
                &frame.input,
                frame.ui.ctx(),
                player_near,
                host.exchange(who).is_some(),
                keys.get(Action::Talk),
            ) {
                session.act(host, who, i);
            }
            let speak_near = talk_near
                .as_deref()
                .filter(|id| roster.at(id).is_none())
                .filter(|_| {
                    (vendor_near.is_none() && service_near.is_none() && banker_near.is_none())
                        || talking
                });
            wonders_ui.keys(&frame.input, frame.ui.ctx(), keys.get(Action::Wonders));
            if !frame.ui.ctx().wants_keyboard_input() {
                for i in quest_ui.keys(
                    &frame.input,
                    speak_near,
                    keys.get(Action::Journal),
                    keys.get(Action::Talk),
                    talk_pressed,
                ) {
                    session.act(host, who, i);
                }
            }
            if !inv_ui.open && !map_ui.open && !quest_ui.open() && host.exchange(who).is_none() {
                let inspect_near = note.or_else(|| {
                    pocket_world
                        .as_ref()
                        .and_then(|pw| pw.inspect_near([me_xz.x, me_xz.z]))
                });
                pocket_inspect.update(
                    &frame.input,
                    [me_xz.x, me_xz.z],
                    inspect_near,
                    talk_near.is_some() || fixture,
                    keys.get(Action::Talk),
                    now,
                );
            } else {
                pocket_inspect.close();
            }
        }
        self.bar_shown = bar_shown;
        self.paused = paused;
        self.settings_from_bar = settings_from_bar;
        Ok(())
    }

    /// The ability bar and its clicks.
    fn ability_bar(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        intents_out: &mut IntentsOut,
        levels_out: &mut LevelsOut,
    ) -> EngineResult<AbilityBarOut> {
        let PlayLoop {
            bar_shown,
            ref mut bar_ui,
            ref mut cam,
            ref mut click,
            ref mut controls,
            demo,
            ref mut host,
            ref mut illusion_menu,
            ref mut illusion_spells,
            my_unit,
            paused,
            ref mut portal_menu,
            ref mut portal_spells,
            ref mut session,
            ref mut slot_ids,
            who,
            ..
        } = *self;
        let Tick { ref mut parts, .. } = *t;
        let IntentsOut { chatting, esc, .. } = *intents_out;
        let LevelsOut {
            ref mut keys,
            look_speed,
            invert_y,
            ..
        } = *levels_out;
        let auto_attack = host.fight().unit(my_unit).auto_attacking();
        // The bar grows as levels bring abilities.
        let sheet = host.fight().unit(my_unit).sheet();
        if sheet.abilities.len() != slot_ids.len() {
            *slot_ids = sheet.abilities.iter().map(|a| a.id.clone()).collect();
        }
        let mut held = vec![];
        // The bar shown: its eight abilities (the player arranges them, N).
        let bar_ids: Vec<Option<String>> = host.player(who).map_or(vec![None; bars::SLOTS], |p| {
            p.kit.bars.slots[bar_shown].to_vec()
        });
        // Where a left click landed this frame (resolved once the bodies are known).
        let mut click_at: Option<Vec2> = None;
        if !demo && !paused {
            // Still send key releases if the player opened chat while moving.
            let empty = chatting.then(Input::default);
            let input = empty.as_ref().unwrap_or(&frame.input);
            let yaw = host.player(who).map_or(0.0, |p| p.yaw_deg);
            for i in controls.intents(input, frame.dt, yaw, cam, &keys, look_speed, invert_y) {
                session.act(host, who, i);
            }
            click_at = click.update(
                input.mouse_clicked(MouseButton::Left),
                input.mouse_down(MouseButton::Left),
                input.mouse_down(MouseButton::Right),
                input.cursor(),
                frame.dt,
            );
            let (fight_keys, h) = options::combat_intents(input, esc, &bar_ids, auto_attack, &keys);
            held = h;
            // While the bars are being arranged, their keys cast nothing.
            let fight_keys: Vec<Intent> = fight_keys
                .into_iter()
                .filter(|i| !(bar_ui.open && matches!(i, Intent::UseAbility(_))))
                .collect();
            for i in fight_keys {
                match i {
                    // A portal spell: first the place it goes to.
                    Intent::UseAbility(id) if portal_spells.contains(&id) => {
                        *portal_menu = Some(id)
                    }
                    Intent::UseAbility(id) if illusion_spells.contains(&id) => {
                        *illusion_menu = Some(id)
                    }
                    i => session.act(host, who, i),
                }
            }
            // The wheel zooms only when no list, map or window is under the pointer.
            let scroll = frame.ui.wheel_for_game();
            cam.distance = (cam.distance * (-scroll * 0.003).exp()).clamp(2.0, 14.0);
        }

        parts.mark(world, "sky and ability bar");
        Ok(AbilityBarOut {
            click_at,
            held,
            bar_ids,
        })
    }

    /// 2. Engine carries out the host's move orders: the player.
    fn move_player(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
    ) -> EngineResult<MovePlayerOut> {
        let PlayLoop {
            ref mut arrival,
            ref mut cam,
            mut crossed,
            mut crossed_at,
            drawn_scale,
            mut drawn_yaw,
            gate_sink,
            mut ground_waits,
            ref mut host,
            mut last_feet,
            ref mut map_towns,
            mut out_of_rock,
            played_s,
            scale,
            ref mut session,
            session_start_played_s,
            ref mut sounds,
            mut stepped_out,
            ref tour,
            veyn_walk,
            who,
            ..
        } = *self;
        let Tick {
            me,
            now,
            ref mut parts,
            ..
        } = *t;
        // 2. Engine carries out the host's move orders: the player...
        let mut order = host.move_order(who).ok_or_else(|| bad("the player left"))?;
        let embassy = order.teleport.and_then(|to| host.embassy_facing(to));
        if let Some(to) = order.teleport {
            if let Some(yaw_deg) = embassy {
                if let Some((door, returning)) = host.embassy_arrival(to) {
                    self.doorways.board(world, door, returning);
                }
                order.yaw_deg = yaw_deg;
                drawn_yaw = yaw_deg;
                cam.yaw = yaw_deg;
                session.act(host, who, Intent::Face { yaw_deg });
            }
            if put_down(world, me, arrival, to, order.yaw_deg, drawn_scale, scale)? {
                ground_waits += 1;
            }
        }
        // A tour's camera looks far off and the ground streams round it:
        // the player waits where it stands until the view comes back.
        if Self::tour_view(tour, veyn_walk, played_s - session_start_played_s).is_some() {
            let at = world.world_transform(me)?.w_axis.truncate();
            arrival.hold_for_view(world, me, at, walker(scale));
        } else {
            arrival.release_view();
        }
        arrival.tick(world, me, frame.dt)?;
        world.report("waits for the ground after being put down", ground_waits);
        if out_of_the_floor(world, me, arrival, drawn_yaw, drawn_scale, scale)? {
            out_of_rock += 1;
        }
        world.report("taken out of the rock", out_of_rock);
        if order.let_go {
            // A slip: the hands lose the wall (host_climb.rs).
            world.let_go(me)?;
        }
        let ladder = solvane_game::dungeon::ladder::drive(
            &mut self.ladders,
            world,
            host,
            me,
            &order,
            walker(scale).height,
            frame.dt,
            !arrival.waiting()
                && !self.doorways.travelling()
                && host.player(who).is_some_and(|p| p.dead_since.is_none()),
        )?;
        if ladder.is_some() {
            if host.player(who).is_some_and(|p| !p.climb.holding()) {
                self.combat_hud.say(
                    "Ladder · Forward climbs, back descends. Release to hold.".into(),
                    "gold",
                );
            }
        } else if !arrival.waiting() && self.doorways.travelling() {
            world.walk(me, Vec3::ZERO)?;
        } else if !arrival.waiting() {
            world.walk(me, Vec3::from_array(order.velocity))?;
            if let Some(ride) = order.ride {
                ride.apply(world, me)?;
            } else if let Some(up) = order.jump_mps {
                world.jump(me, up)?;
            }
        }
        // The body turns smoothly towards the facing (fast, but not a snap).
        let turn = angle_diff(order.yaw_deg, drawn_yaw);
        drawn_yaw += turn.clamp(-720.0 * frame.dt, 720.0 * frame.dt);
        let mut feet = world.world_transform(me)?.w_axis.truncate();
        if let Some(hint) = well_hint(host, who, map_towns, feet) {
            self.combat_hud.say(hint, "gold");
        }
        // Never inside a trunk, a rock or a fence (one that streamed in
        // round the player): out beside it.
        if world.solid_blocks(feet, 0.05) {
            feet = world.free_place(feet, land::BODY_RADIUS_M);
            stepped_out += 1;
        }
        world.report("stepped out of solids", stepped_out);
        // Through an open doorway: Engine moves the walker (chest high, so the
        // sill does not catch the feet) and turns it as the far end faces.
        let mut chest = feet + Vec3::Y;
        let mut turned = drawn_yaw;
        // Refresh Engine's previous position on a host jump, too. Never
        // treat the long jump itself as a step through another opening.
        let travel = (!arrival.waiting() || order.teleport.is_some())
            && self.doorways.travel(
                world,
                &mut chest,
                &mut turned,
                order.teleport.is_some() || self.doorways.travelling(),
            )?;
        if travel {
            let turn = angle_diff(turned, drawn_yaw);
            let moving =
                Quat::from_rotation_y(turn.to_radians()) * Vec3::from_array(order.velocity);
            feet = exit_step(chest, moving, turned, gate_sink);
            // An uphill exit can put the feet inside the hillside (Beacon Hill).
            feet = solvane_game::arrival::out_of_the_ground(
                world,
                me,
                feet,
                map_towns.ground_under(feet.to_array()),
            );
            if self.doorways.travelling() {
                if put_down(
                    world,
                    me,
                    arrival,
                    feet.to_array(),
                    turned,
                    drawn_scale,
                    scale,
                )? {
                    ground_waits += 1;
                }
                feet = world.world_transform(me)?.w_axis.truncate();
            } else {
                world.walk(me, moving)?;
            }
            drawn_yaw = turned;
            cam.yaw += turn;
            session.act(
                host,
                who,
                Intent::Face {
                    yaw_deg: order.yaw_deg + turn,
                },
            );
        }
        if travel || embassy.is_some() {
            last_feet = None;
            crossed += 1;
            crossed_at = Some(now);
            sounds.portal_step(world, feet + Vec3::Y)?;
            solvane_game::gnote!("solvane: through a doorway to {:.0} {:.0}", feet.x, feet.z);
        }
        let carved_at = self.arrival_lighting(world, feet)?;
        parts.mark(world, "moving");
        self.crossed = crossed;
        self.crossed_at = crossed_at;
        self.drawn_yaw = drawn_yaw;
        self.ground_waits = ground_waits;
        self.out_of_rock = out_of_rock;
        self.last_feet = last_feet;
        self.stepped_out = stepped_out;
        Ok(MovePlayerOut {
            feet,
            carved_at,
            order,
            ladder,
        })
    }

    fn arrival_lighting(&mut self, world: &mut World, feet: Vec3) -> EngineResult<Option<usize>> {
        // Inside a dungeon the eye opens up less than outside (its looks
        // file), so the dark between two fires stays dark.
        let carved_at =
            (self.continent.dungeons.iter()).position(|w| w.open((feet + Vec3::Y).to_array()) > 0.);
        let carved = carved_at.map(|i| (&self.continent.dungeons[i], &self.dungeon_looks[i]));
        let inside = carved
            .filter(|_| self.continent.height(feet.x, feet.z) - feet.y > 6.0)
            .map(|(w, looks)| {
                (
                    w.is_walk_in(),
                    (looks.eye_brighter_stops, looks.eye_compensation_stops),
                )
            });
        // A belt lantern and one local fire suffice in a small enclosed cave.
        // Do not pay for distant town lamp shadows through the roof.
        if matches!(inside, Some((true, _))) {
            if self.outdoor_shadows.is_none() {
                let budget = world.lamp_shadow_budget();
                self.outdoor_shadows = Some(budget);
                world.set_lamp_shadow_budget(budget.min(2));
            }
        } else if let Some(budget) = self.outdoor_shadows.take() {
            world.set_lamp_shadow_budget(budget);
        }
        // Its light and air away from the fires. Seen from outside, a mouth
        // keeps what it had; a cave that is no dungeon has none.
        let gloom = match carved_at {
            Some(i) => Some(Some(self.dungeon_looks[i].gloom.light())),
            None if self
                .continent
                .cellars()
                .is_some_and(|c| c.holds((feet + Vec3::Y).to_array())) =>
            {
                Some(Some(solvane_game::towns::cellar_light()))
            }
            None => (self.continent.height(feet.x, feet.z) - feet.y > 6.0).then_some(None),
        };
        if let Some(gloom) = gloom.filter(|g| *g != world.under_land_light()) {
            world.set_under_land_light(gloom)?;
        }
        if let (Some((_, (cap, settle))), Some(eye)) = (inside, world.eye_adaptation()) {
            let (darker, brighter) = eye.range_stops();
            let eye = eye.range(-darker, brighter.min(cap))?;
            let dark = if self.lights_ab.dark_eye {
                -1.0
            } else {
                eye.compensation_stops() + settle
            };
            world.set_eye_adaptation(Some(eye.compensation(dark)?));
        }
        Ok(carved_at)
    }

    /// Towns near the player (and seen through doorways) come and go; doors.
    fn towns(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        intents_out: &mut IntentsOut,
        move_player_out: &mut MovePlayerOut,
    ) -> EngineResult<TownsOut> {
        let PlayLoop {
            ref mut arrival,
            ref mut doorways,
            ref mut folk,
            ref mut gate,
            ref mut hinges,
            ref mut hollow_walk,
            ref mut host,
            inn_demo,
            ref mut memory_log,
            ref mut sounds,
            ref mut towns,
            towns_arrive,
            mut towns_left,
            who,
            ref mut wildlife,
            ..
        } = *self;
        let Tick {
            me,
            now,
            ref mut parts,
            ..
        } = *t;
        let IntentsOut {
            session_played_s, ..
        } = *intents_out;
        let MovePlayerOut { feet, .. } = *move_player_out;
        memory_log.sample(world, now, feet, || memory_log::TownMemory {
            pressure: towns.vram_pressure(),
            posts: folk.givers().len(),
            actors: folk.givers().iter().filter(|g| g.entity.is_some()).count(),
        });
        parts.mark(world, "memory sample");
        // Live cave views and active spell casts can request a second town.
        let mut near_towns = vec![feet];
        near_towns.extend(doorways.far_eyes());
        towns.tune_wells(world, host.time_s())?;
        if let Some(id) = towns.update(world, &near_towns)? {
            let a = towns.arrivals();
            solvane_game::gnote!(
                "solvane: the town {id} came in over {} frames, by {now:.1} s (worst slice {:.1} ms; lights, livestock, cats, smoke {:.1?} ms)",
                a.frames, a.worst_slice_ms, a.last_steps_ms
            );
            town_arrived(folk, sounds, &towns, &id)?;
        }
        // Towns everyone has gone far from leave the world, their folk and
        // sounds with them (they come back when someone returns).
        for id in towns.take_gone() {
            solvane_game::gnote!("solvane: the town {id} left the world, by {now:.1} s");
            folk.town_gone(world, &id);
            if let Some(p) = towns.planned_of(&id) {
                sounds.town_gone(world, &p);
            }
            towns_left += 1;
        }
        parts.mark(world, "town arrivals");
        hinges.update(world, &towns, &host, frame.dt)?;
        // These demos walk through a closed entrance. Use the same request as the talk key.
        if (inn_demo || hollow_walk.is_some()) && !arrival.waiting() {
            if let Some(request) = hinges.request(world, me, feet, None) {
                host.apply_intent(who, request);
            }
        }
        parts.mark(world, "hinged doors");
        world.report("towns that left the world", towns_left);
        world.report("towns in the world", towns.drawn() as u32);
        if world.is_verifying() || towns_arrive {
            let a = towns.arrivals();
            world.report("towns that came in while playing", a.towns);
            world.report("frames that took a slice of a town", a.frames);
            world.report("worst town slice (ms)", format!("{:.1}", a.worst_slice_ms));
            world.report(
                "town last steps: lights, livestock, cats, smoke (ms)",
                format!("{:.1?}", a.last_steps_ms),
            );
            if towns_arrive && session_played_s > 4.6 {
                world.check("the start's town came in while the game ran", a.towns >= 1);
            }
        }
        parts.mark(world, "towns");
        // The GM gate's destinations, as they are worked out.
        gate.poll(host, &wildlife).map_err(bad)?;
        parts.mark(world, "gate");
        self.towns_left = towns_left;
        Ok(TownsOut { near_towns })
    }

    /// The towns' people at their posts, landmarks, animals and daylight.
    fn townsfolk(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        intents_out: &mut IntentsOut,
        move_player_out: &mut MovePlayerOut,
        towns_out: &mut TownsOut,
    ) -> EngineResult<TownsfolkOut> {
        let PlayLoop {
            ref mut overland,
            clock_s,
            companion,
            ref mut continent,
            faction_demo,
            ref mut folk,
            forest_start,
            ref mut host,
            played_s,
            ref mut roster,
            rules,
            ref mut session,
            ref mut sounds,
            ref mut talk_click,
            ref mut talk_near,
            ref mut towns,
            watch_demo,
            mut watch_stood,
            who,
            ..
        } = *self;
        let Tick {
            now, ref mut parts, ..
        } = *t;
        let IntentsOut { frozen, .. } = *intents_out;
        let MovePlayerOut { feet, .. } = *move_player_out;
        let TownsOut {
            ref mut near_towns, ..
        } = *towns_out;
        // The towns' people with a function at their posts, where the host can find them.
        {
            near_towns.push(world.camera().eye());
            if !companion && !matches!(session, Session::Solo) {
                host.guest_posts(who, towns).map_err(bad)?;
            }
            roster.sync(
                folk,
                played_s,
                matches!(session, Session::Solo) || companion,
            );
            folk.camps_near(world, &continent.map, &near_towns)
                .map_err(bad)?;
            folk.captain_near(world, host, &near_towns).map_err(bad)?;
            folk.tick(world, &near_towns, towns.vram_pressure(), &|x, z| {
                continent.height(x, z)
            })?;
            // A drawn town's watch: its guards join the host's world once
            // (a guest's host has them already) and sleep while nobody is near.
            for w in folk.take_watches() {
                if session.guest() || host.is_mirror() {
                    continue;
                }
                if let Some(stream) = overland.as_mut() {
                    match watch_camp(rules, &w) {
                        Ok(camp) => stream.add_watch(camp),
                        Err(e) => {
                            solvane_game::gnote!("population: skipped watch of {}: {e}", w.town)
                        }
                    }
                }
            }
            parts.mark(world, "townsfolk");
            for g in folk.givers().iter().filter(|g| roster.at(&g.id).is_none()) {
                host.set_quest_person(&g.id, g.feet.to_array());
            }
            // The dead talk to nobody.
            // Keep the key with a conversation through its last reply. Between
            // conversations a closer discovery (e.g. Tilda's bucket) can use it.
            let alive = host.player(who).is_some_and(|p| p.dead_since.is_none());
            *talk_near = talk_click.near_before_inspection(
                folk.givers()
                    .iter()
                    .filter(|g| alive && (g.entity.is_some() || roster.at(&g.id).is_none()))
                    .map(|g| {
                        (
                            solvane_game::host::interaction_distance(
                                g.feet.to_array(),
                                feet.to_array(),
                            ),
                            g.id.as_str(),
                        )
                    })
                    .filter(|(d, _)| *d <= solvane_game::host::TALK_M),
                || {
                    if self.quest_ui.talking_to().is_some()
                        || self.service_ui.open().is_some()
                        || self.trade_ui.open().is_some()
                        || self.trade_ui.bank_open().is_some()
                    {
                        return None;
                    }
                    let note = towns.quay_notice(host.player(who)).map(|n| n.at);
                    host.inspection_distance(who, note)
                },
            );
            report_watch(world, host, folk.givers().len());
            if watch_demo || faction_demo {
                // The nearest guard: a short step, on land already streamed in.
                let first = (host.mobs())
                    .filter(|m| !m.gone())
                    .filter(|m| host.camps().get(m.camp).is_some_and(|c| c.watch.is_some()))
                    .min_by(|a, b| {
                        let d =
                            |m: &solvane_game::host::Mob| Vec3::from_array(m.home).distance(feet);
                        d(a).total_cmp(&d(b))
                    })
                    .map(|m| (m.home, m.home_yaw));
                // Its fellow at the same post (within 8 m), if it has one:
                // the player stands before the pair, so both are in view.
                let home = first.map(|(home, _)| {
                    let mate = (host.mobs())
                        .filter(|m| !m.gone() && m.home != home)
                        .filter(|m| host.camps().get(m.camp).is_some_and(|c| c.watch.is_some()))
                        .map(|m| m.home)
                        .find(|h| Vec3::from_array(*h).distance(Vec3::from_array(home)) < 8.0);
                    mate.map_or(home, |h| {
                        [(home[0] + h[0]) / 2.0, home[1], (home[2] + h[2]) / 2.0]
                    })
                });
                if let (None, Some((_, yaw)), Some(home)) = (watch_stood, first, home) {
                    // In front of the post, facing it.
                    let [sin, cos] = flat::toward(yaw);
                    let distance = if faction_demo { 3.0 } else { 8.0 };
                    let (x, z) = (home[0] + sin * distance, home[2] + cos * distance);
                    let at = [x, continent.height(x, z) + 0.05, z];
                    if !forest_start {
                        world.report("watch_player_put", format!("{x:.1} {:.1} {z:.1}", at[1]));
                        host.put_player(who, at, yaw + 180.0);
                    }
                    // A shot of the watch standing: the player is not one
                    // of theirs everywhere (an Iron Tusk guard rightly cuts
                    // down a stranger), so the watch looks past the camera.
                    if watch_demo {
                        host.apply_intent(
                            who,
                            solvane_game::intent::Intent::Cheat(
                                solvane_game::intent::Cheat::AggroOff(true),
                            ),
                        );
                    }
                    watch_stood = Some(now);
                }
                world.check(
                    "a town's watch stands within a minute",
                    now < 60.0 || watch_stood.is_some(),
                );
            }
            if world.is_verifying() {
                world.report(
                    "folk_towns",
                    folk.towns().into_iter().collect::<Vec<_>>().join(" "),
                );
                for (people, s) in &folk.dressed_s {
                    world.report(format!("folk_dressed_s {people}"), format!("{s:.1}"));
                }
            }
        }
        let (hour, day) = SkyClock::sky_of(&rules.world, clock_s);
        let daylight = solvane_game::town_cats::daylight(hour);
        towns.tick_landmarks(
            world,
            if frozen { 0. } else { frame.dt },
            host.mechanism_open(solvane_game::towns::TIDE_DIAL),
            daylight,
            host.player(who),
            solvane_game::towns::Moment {
                gong: host.gong_rings(),
                seep: host.picture_stirs(),
                ..solvane_game::towns::Moment::of(&rules.world, clock_s)
            },
        )?;
        for (name, at) in towns.take_struck() {
            sounds.landmark(world, name, at)?;
        }
        parts.mark(world, "town residents");
        if let Some(call) = towns.tick_quays(
            world,
            day * 24. + hour,
            self.weather_sys.file(),
            host.player(who),
        )? {
            self.combat_hud.say(call, view::Tone::Quiet.style());
        }
        parts.mark(world, "quay rounds");
        towns.tick_animals(world, frame.dt, feet, daylight)?;
        solvane_game::towns::set_window_daylight(world, daylight)?;
        parts.mark(world, "townsfolk");
        self.watch_stood = watch_stood;
        Ok(TownsfolkOut { hour })
    }

    /// Wildlife (the host runs the herds), small life, pockets and wonders.
    fn wildlife(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        move_player_out: &mut MovePlayerOut,
        townsfolk_out: &mut TownsfolkOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut ambient,
            ref mut charting,
            clock_s,
            ref mut combat_hud,
            ref mut host,
            ref mut mob_bodies,
            ref mut pocket_world,
            rules,
            ref mut session,
            ref mut weather_sys,
            who,
            ref mut wildlife,
            ref mut wonders,
            ref mut wonders_ui,
            ..
        } = *self;
        let Tick { ref mut parts, .. } = *t;
        let MovePlayerOut { feet, .. } = *move_player_out;
        let TownsfolkOut { hour, .. } = *townsfolk_out;
        // The host deals herds around the union. Guests draw replicated animals.
        let wild = if session.guest() {
            wildlife.update_guest(world, &host, frame.dt)?
        } else {
            let (all, unnoticed): (Vec<_>, Vec<_>) = host
                .population_players()
                .map(|(id, p)| {
                    let at = if id == who {
                        feet
                    } else {
                        Vec3::from_array(p.feet)
                    };
                    (at, host.fight().unnoticed(p.unit))
                })
                .unzip();
            wildlife.update(world, host, &all, &unnoticed, frame.dt)?
        };
        world.report("wild groups", wild.groups as u32);
        world.report("wild animals", wild.animals as u32);
        world.report("wild units", wild.units as u32);
        world.report("wild alarms", wild.alarms as u32);
        world.report("wild dead", wild.dead as u32);
        parts.mark(world, "wildlife");
        {
            let movers: Vec<Vec3> = std::iter::once(feet)
                .chain(mob_bodies.values().map(|b| b.feet))
                .chain(wildlife.movers())
                .collect();
            let hour = SkyClock::sky_of(&rules.world, clock_s).0;
            let small = ambient.update(world, feet, hour, &movers, frame.dt)?;
            world.report("butterflies", small.butterflies as u32);
            world.report(
                "songbirds",
                (small.birds_on_ground + small.birds_flying) as u32,
            );
            world.report("bird takeoffs", small.takeoffs as u32);
            world.report("fireflies", small.firefly_patches as u32);
            world.report("moths", small.moths as u32);
        }
        parts.mark(world, "small life");
        if let Some(pw) = pocket_world.as_mut() {
            pw.update(
                world,
                world.camera().eye(),
                hour,
                weather_sys.last_state().star_ash_intensity,
                frame.dt,
            )?;
        }
        parts.mark(world, "pockets");
        // Wonders: their living lights near the player, and whether one
        // came into sight (map, the book, a little experience).
        if let Some(w) = wonders.as_mut() {
            // Every player, and the camera (as if feet a metre under it):
            // nothing drifts into the view from up close.
            let movers: Vec<Vec3> = host
                .players()
                .map(|(_, p)| Vec3::from_array(p.feet))
                .chain(std::iter::once(world.camera().eye() - Vec3::Y))
                .collect();
            w.shine(world, host.wonder_shine())?;
            w.update(world, feet, &movers, frame.dt)?;
            let stats = w.stats();
            world.report("wonder_lights_awake", stats.drifters as u32);
            world.report("wonder_lamps", stats.lamps as u32);
            let known = host
                .player(who)
                .map(|p| p.kit.discovered.clone())
                .unwrap_or_default();
            let seen: Vec<_> = w
                .in_sight(feet + Vec3::Y * 1.6, &known)
                .into_iter()
                .cloned()
                .collect();
            for site in seen {
                charting.mark_found(&site.id, [site.centre.x, site.centre.z], 12.0);
                if host.discover_with_xp(who, &site.id, &site.name, site.xp) {
                    wonders_ui.show(&site.id);
                    combat_hud.say(
                        format!(
                            "A wonder: {} ({}). Written into your Wonders book ({}).",
                            site.name, site.kind_name, wonders_ui.key
                        ),
                        "gold",
                    );
                }
            }
            let found = w.sites.iter().filter(|s| known.contains(&s.id)).count();
            world.report("wonders_found", found as u32);
        }
        parts.mark(world, "wonders");
        Ok(())
    }

    /// The air of the place, the animals' checks and the humanoid camps.
    fn sounds_and_animals(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        move_player_out: &mut MovePlayerOut,
        townsfolk_out: &mut TownsfolkOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut ambient,
            ref mut cam,
            ref mut continent,
            ref mut creature_models,
            drawn_scale,
            drawn_yaw,
            ref mut host,
            ref mut humanoids,
            ref mut sounds,
            ref mut towns,
            ref mut wildlife,
            ..
        } = *self;
        let Tick {
            me, ref mut parts, ..
        } = *t;
        let MovePlayerOut { feet, .. } = *move_player_out;
        let TownsfolkOut { hour, .. } = *townsfolk_out;
        // The air of the place (its bed, birds, a forge near) and who calls.
        {
            use engine::critters::Habitat;
            let (town, room) = sounds.town_at(feet);
            let habitat = ambient.habitat(feet.x, feet.z);
            let land = solvane_game::sounds::wild_land(
                habitat == Habitat::Water,
                matches!(habitat, Habitat::Wood | Habitat::WoodEdge),
                continent.lake_distance(feet.x, feet.z),
                continent.coast_distance(feet.x, feet.z),
            );
            let roofed = cam.indoors > 0.5;
            let place = solvane_game::sounds::Place {
                hour,
                roofed,
                town: town || self.map_towns.district_at(feet.to_array()).is_some(),
                room: room.filter(|_| roofed),
                land,
            };
            sounds.update(world, feet, &place, frame.dt)?;
            if sounds.calls_due(frame.dt) {
                let callers = solvane_game::sounds::callers(
                    &host,
                    &towns,
                    &wildlife,
                    sounds.book(),
                    feet,
                    &|x, z| continent.height(x, z),
                );
                sounds.calls(world, feet, &callers)?;
            }
            let st = sounds.stats;
            world.report("sounds_played", st.played);
            world.report("sound_beds", st.beds);
            world.report("sound_calls", st.calls + st.spots);
            world.report("sounds_of_the_fight", st.fight);
            world.report("sound_sources", st.sources);
            world.report("muted", world.audio().muted());
        }
        parts.mark(world, "sounds");
        if world.is_verifying() {
            if let Some(l) = towns.livestock() {
                let (herds, animals) = l.herds().counts();
                world.report("herds", herds);
                world.report("farm animals", animals);
            }
            if let Some(c) = towns.cats() {
                let all: Vec<CatView> = c.cats().cats().collect();
                world.report("cats", all.len());
                let perched = all.iter().filter(|v| v.perched.is_some()).count();
                let asleep = (all.iter())
                    .filter(|v| v.activity == CatActivity::Sleeping)
                    .count();
                world.report("cats perched", perched);
                world.report("cats asleep", asleep);
                let mut coats: Vec<&str> = all.iter().map(|v| c.coat(v)).collect();
                coats.sort_unstable();
                world.report("cat coats", coats.join(" "));
                let on_land = all.iter().all(|v| v.at.is_finite());
                world.check("cats stand on the land", on_land);
            }
        }
        world.set_place(
            me,
            Place::new(feet.x, feet.y, feet.z)
                .with_yaw_deg(drawn_yaw)
                .with_scale(drawn_scale),
        )?;

        parts.mark(world, "animals");
        humanoids.tick(creature_models)?;
        // Humanoid camps a player draws near are dressed on a thread well
        // before they wake (220 m), so waking them costs the frame nothing.
        if self.crossed_at == Some(frame.time) {
            Self::prepare_humanoids_near(host, humanoids, Some(feet))?;
        } else if frame.first
            || (frame.time * 2.0).floor() != ((frame.time - frame.dt) * 2.0).floor()
        {
            Self::prepare_humanoids_near(host, humanoids, None)?;
        }
        if world.is_verifying() {
            world.report("humanoid_looks", humanoids.made);
            let (awake, sleepy) = host.camps_awake();
            world.report("world_camps_awake", format!("{awake} of {sleepy}"));
            // Named rares up in the world now (host_named.rs).
            world.report("named_up", host.named_up().join(", "));
        }
        Ok(())
    }

    /// The creatures of every camp and mob within [`HUMANOID_PREPARE_M`] of
    /// a player or of `also` (the arrival spot).
    fn creatures_near(host: &Host, also: Option<Vec3>) -> BTreeSet<String> {
        let mut near: Vec<[f32; 3]> = host.population_players().map(|(_, a)| a.feet).collect();
        near.extend(also.map(|p| p.to_array()));
        let close = |at: [f32; 3]| near.iter().any(|p| flat::dist(p, at) < HUMANOID_PREPARE_M);
        let mut out = BTreeSet::new();
        for (c, camp) in host.camps().iter().enumerate() {
            let at = host
                .patrol(c)
                .map_or([camp.at[0], 0.0, camp.at[1]], |p| p.at);
            if close(at) {
                out.extend(camp.mobs.iter().map(|m| m.creature.clone()));
            }
        }
        out.extend(
            host.awake_mobs()
                .iter()
                .filter_map(|&u| host.mob(u))
                .filter(|m| close(m.feet))
                .map(|m| m.creature.clone()),
        );
        out
    }

    /// Starts dressing, on threads, the humanoid looks of every camp and mob
    /// within [`HUMANOID_PREPARE_M`] of a player (each faction once).
    fn prepare_humanoids_near(
        host: &Host,
        humanoids: &mut solvane_game::humanoids::Humanoids,
        also: Option<Vec3>,
    ) -> EngineResult<()> {
        for c in Self::creatures_near(host, also) {
            humanoids.prepare(&c)?;
        }
        Ok(())
    }

    /// Whether the loading screen still waits for humanoid looks. A verify
    /// run waits for all it started (every awake body is made in its first
    /// frame of play). A game waits only for those round the arrival spot
    /// and the start town's watch; far camps that never sleep (the
    /// highwaymen, 26 to 39 s to dress) come in later, out of sight.
    fn humanoids_awaited_at(&self, at: Vec3) -> bool {
        if engine::env::verify_run() {
            return self.humanoids.busy();
        }
        Self::creatures_near(&self.host, Some(at))
            .iter()
            .chain(&Self::watches_near(&self.folk, &self.map_towns, at))
            .any(|c| self.humanoids.pending(c))
    }

    /// Under the loading screen: the humanoids round the players and round
    /// where this player arrives (`feet0`: the host may still hold the
    /// player at an older place), every awake one and the start town's
    /// watch are dressed while the land loads, and the screen stays up
    /// until they are. A verify run waited for them in its
    /// first frame of play, 25 to 31 s at Valenport, one faction after
    /// another; a game without verify showed those camps 13 and 32 s late.
    fn dress_humanoids_ahead(&mut self) -> EngineResult<()> {
        let PlayLoop {
            ref mut creature_models,
            feet0,
            ref folk,
            ref host,
            ref mut humanoids,
            ref map_towns,
            ..
        } = *self;
        humanoids.tick(creature_models)?;
        Self::prepare_humanoids_near(host, humanoids, Some(feet0))?;
        // Every mob awake now gets its body in the first frame of play.
        for &u in host.awake_mobs() {
            if let Some(m) = host.mob(u) {
                if m.wild.is_none() {
                    humanoids.prepare(&m.creature)?;
                }
            }
        }
        // A town's watch joins the host in the first frame of play.
        for c in Self::watches_near(folk, map_towns, feet0) {
            humanoids.prepare(&c)?;
        }
        Ok(())
    }

    /// The guards of the town watches near `at` (from the start of the
    /// loading, before the town is drawn: Valenport's watch took 6 to 16 s
    /// to dress when it began only then), and of those drawn and waiting.
    fn watches_near(
        folk: &Folk,
        map_towns: &solvane_game::towns::MapTowns,
        at: Vec3,
    ) -> BTreeSet<String> {
        let places = &map_towns.world_map().places;
        let mut out: BTreeSet<String> = (folk.spec().watch.iter())
            .filter(|(id, _)| {
                places
                    .iter()
                    .any(|p| p.id == **id && flat::dist(p.at, at) < HUMANOID_PREPARE_M)
            })
            .map(|(_, w)| w.creature.clone())
            .collect();
        out.extend(folk.pending_watches().iter().map(|w| w.creature.clone()));
        out
    }

    /// The mobs, on the land (they never fall through it).
    fn mobs(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        intents_out: &mut IntentsOut,
    ) -> EngineResult<MobsOut> {
        let PlayLoop {
            ref mut camp_acts_seen,
            ref mut camp_fires,
            ref mut camp_plans,
            ref mut camp_shot,
            ref mut creature_models,
            demo,
            ref mut host,
            ref mut humanoids,
            ref mut mob_arms,
            ref mut keep_walk,
            ref mut kit,
            ref mut map_towns,
            ref mut mob_bodies,
            ref mut mob_states_seen,
            ref mut mob_units,
            mut patrol_walk_frames,
            mut patrol_walk_stalls,
            rules,
            ref mut stage,
            who,
            ..
        } = *self;
        let Tick { ref mut parts, .. } = *t;
        let IntentsOut { frozen, .. } = *intents_out;
        // ... and the mobs, on the land (they never fall through it).
        let mut mobs_held = 0u32;
        let mut new_bodies = solvane_game::bodies::NewBodies::for_frame(engine::env::verify_run());
        let viewer_level = host.player(who).map_or(kit.level, |p| p.kit.level);
        // Keep only ids across the mutable movement step. Wildlife has its own renderer.
        // Iterate awake mobs plus any existing body whose mob just went gone.
        mob_units.clear();
        mob_units.extend(
            host.awake_mobs()
                .iter()
                .copied()
                .filter(|&u| host.mob(u).is_some_and(|m| m.wild.is_none())),
        );
        for &u in mob_bodies.keys() {
            if !host.awake_mobs().contains(&u) {
                mob_units.push(u);
            }
        }
        if engine::env::verify_run() {
            // A verify run waits for the looks of a humanoid body it is about
            // to make (`Humanoids::want`): start every faction first, so the
            // waits overlap instead of adding up.
            for &u in host.awake_mobs() {
                if let Some(m) = host.mob(u) {
                    if m.wild.is_none() && !mob_bodies.contains_key(&u) {
                        humanoids.prepare(&m.creature)?;
                    }
                }
            }
        }
        for &u in mob_units.iter() {
            let Some(m) = host.mob(u) else {
                Self::despawn_mob_body(world, mob_bodies, u);
                continue;
            };
            if m.gone() {
                Self::despawn_mob_body(world, mob_bodies, u);
                continue;
            }
            if mob_bodies.get(&u).is_some_and(|b| !b.matches_mob(m)) {
                Self::despawn_mob_body(world, mob_bodies, u);
            }
            // A humanoid waits for its faction's looks to be dressed.
            let fresh = !mob_bodies.contains_key(&u);
            if fresh && !humanoids.want(&m.creature, creature_models)? {
                continue;
            }
            if fresh {
                let model = creature_models
                    .looks
                    .model_for(&m.creature, m.variant)
                    .map_err(bad)?;
                if !creature_models.models.contains_key(model) || !new_bodies.admit() {
                    continue;
                }
            }
            Self::spawn_mob_body(
                world,
                mob_bodies,
                u,
                creature_models,
                m,
                map_towns,
                host,
                humanoids,
                mob_arms,
            )?;
            // A visible mob can outlive a level change or a co-op rejoin.
            let body = mob_bodies.get_mut(&u).expect("spawned above");
            mob_arms.hang(world, body.entity, &mut body.coming, &mut body.held)?;
            let (con, grow) = (Con::seen(host, who, viewer_level, u), m.body_scale(rules));
            if body.con != Some(con) {
                let height_m = creature_models.models[&body.model].height_m * grow;
                let label = crate::bodies::mob_label(rules, m, con, height_m);
                world.set_label(body.entity, label)?;
                body.con = Some(con);
            }
            let play_dt = if frozen { 0.0 } else { frame.dt };
            // A guest's mobs run where the host says they are.
            let o = if host.is_mirror() {
                let at = body.feet.to_array();
                host.follow_order(u, at, frame.dt)
            } else {
                host.mob_order(u, play_dt)
            };
            let Some(o) = o else {
                continue;
            };
            let Some(mob) = host.mob(u) else { continue };
            let mb = body;
            // Round trunks, rocks, fences and walls (a guest's mobs go
            // where the host's already went).
            let step = Vec3::new(o.velocity[0], 0.0, o.velocity[2]) * frame.dt;
            let (mut f, held) = match o.teleport {
                Some(t) => (Vec3::from_array(t) + step, false),
                None if host.is_mirror() => (mb.feet + step, false),
                None => land::walk_body(world, mb.feet, o.velocity, frame.dt, land::BODY_RADIUS_M),
            };
            mobs_held += held as u32;
            // A mob that stands still keeps its ground.
            if f.x != mb.feet.x || f.z != mb.feet.z || o.teleport.is_some() {
                let tall = creature_models.models[&mb.model].height_m;
                f.y = map_towns.mob_y(mob, f.to_array(), tall);
            }
            let speed = mb
                .stride
                .advance(f - mb.feet, play_dt, o.velocity, o.teleport.is_some());
            mb.feet = f;
            let scale = creature_models.models[&mb.model].scale * grow;
            world.set_place(
                mb.entity,
                Place::new(f.x, f.y, f.z)
                    .with_yaw_deg(o.yaw_deg)
                    .with_scale(scale),
            )?;
            if !host.is_mirror() {
                host.report_mob(u, f.to_array(), held);
                // Pressed against a hedgerow, a wall, rocks: map the land's
                // solids round it, so it routes round them (to a gate).
                if held && host.wants_land_map(u, f.to_array()) {
                    let mut map =
                        land::land_walk_map(world, f, |x, z| map_towns.ground_under([x, f.y, z]));
                    solvane_game::camps::block(&mut map, &camp_plans);
                    host.add_land_map(Arc::new(map));
                }
            }
            // A bigger body takes longer strides for the same speed.
            world.set_anim_value(mb.entity, "speed", speed / scale)?;
            let unit = host.fight().unit(u);
            let alive = unit.alive();
            world.set_anim_flag(mb.entity, "dead", stage.down(u, alive))?;
            let Some(m) = host.mob(u) else { continue };
            Self::mob_animation(
                world,
                frame,
                creature_models,
                mb,
                m,
                f,
                &o,
                alive,
                u,
                unit,
                demo,
                camp_shot,
                keep_walk,
                camp_acts_seen,
                host,
                &mut patrol_walk_frames,
                &mut patrol_walk_stalls,
                speed,
                camp_fires,
                mob_states_seen,
            )?;
        }

        parts.mark(world, "mobs");
        self.patrol_walk_frames = patrol_walk_frames;
        self.patrol_walk_stalls = patrol_walk_stalls;
        Ok(MobsOut {
            mobs_held,
            viewer_level,
        })
    }

    fn despawn_mob_body(world: &mut World, mob_bodies: &mut BTreeMap<UnitId, MobBody>, u: UnitId) {
        if let Some(mut b) = mob_bodies.remove(&u) {
            for h in b.held {
                world.despawn(h);
            }
            b.fx.remove(world);
            world.despawn(b.entity);
        }
    }

    /// Make a mob's body the first time it is seen: its model, label and place on the ground.
    fn spawn_mob_body(
        world: &mut World,
        mob_bodies: &mut BTreeMap<UnitId, MobBody>,
        u: usize,
        creature_models: &CreatureModels,
        m: &solvane_game::host::Mob,
        map_towns: &Arc<solvane_game::towns::MapTowns>,
        host: &Host,
        humanoids: &solvane_game::humanoids::Humanoids,
        mob_arms: &solvane_game::mob_arms::MobArms,
    ) -> EngineResult<()> {
        if let std::collections::btree_map::Entry::Vacant(slot) = mob_bodies.entry(u) {
            let model = creature_models
                .looks
                .model_for(&m.creature, m.variant)
                .map_err(bad)?
                .to_owned();
            let cm = &creature_models.models[&model];
            // On the land, on a dungeon's floor or afloat, as when it moves.
            let at = Vec3::new(
                m.feet[0],
                map_towns.mob_y(m, m.feet, cm.height_m),
                m.feet[2],
            );
            let bearer = mob_arms.bearer(host, u, m, &model, creature_models, humanoids)?;
            let e = world.spawn_animated_shared(
                bearer.model,
                Place::new(at.x, at.y, at.z)
                    .with_yaw_deg(m.yaw_deg)
                    .with_scale(cm.scale * m.body_scale(host.rules())),
            )?;
            let graph = creature_models.mob_graph(&model, bearer.bare, m, host.fight().unit(u));
            world.set_anim_graph(e, graph)?;
            let held = humanoids.outfit(world, e, &model, bearer.carries.as_ref())?;
            slot.insert(MobBody {
                con: None,
                entity: e,
                model,
                identity: (m.camp, m.variant, m.creature.clone(), m.veteran, m.arms),
                feet: at,
                stride: MobStride::default(),
                held,
                coming: bearer.coming,
                fx: Default::default(),
            });
        }
        Ok(())
    }

    /// One mob's animation this frame: its clip rules from the fight, camp acts and waking, and the verify counts.
    fn mob_animation(
        world: &mut World,
        frame: &Frame,
        creature_models: &CreatureModels,
        mb: &mut MobBody,
        m: &solvane_game::host::Mob,
        f: Vec3,
        o: &solvane_game::host::MobOrder,
        alive: bool,
        u: usize,
        unit: &solvane_rules::fight::Unit,
        demo: bool,
        camp_shot: &Option<(Vec2, Vec3, String)>,
        keep_walk: &mut Option<keep_check::Walk>,
        camp_acts_seen: &mut BTreeSet<&'static str>,
        host: &Host,
        patrol_walk_frames_io: &mut u32,
        patrol_walk_stalls_io: &mut u32,
        speed: f32,
        camp_fires: &Vec<Vec3>,
        mob_states_seen: &mut BTreeSet<String>,
    ) -> EngineResult<()> {
        let mut patrol_walk_frames = *patrol_walk_frames_io;
        let mut patrol_walk_stalls = *patrol_walk_stalls_io;
        let look = &creature_models.looks.models[&mb.model];
        mb.fx.update(
            world,
            mb.entity,
            creature_models.looks.medium_of(&m.creature, &mb.model),
            f,
            o.yaw_deg,
            look.scale,
            alive,
            frame.time,
            frame.dt,
            u as u32,
        )?;
        // What it is doing in its camp (sitting, sleeping, on watch).
        creature_models.show_act(world, mb.entity, &mb.model, o.act)?;
        creature_models.show_doing(
            world,
            mb.entity,
            &mb.model,
            bodies::moves::Doing::of(host.fight(), u),
        )?;
        if let Some(a) = &look.awakening {
            a.show(world, mb.entity, m, unit)?;
        }
        if world.is_verifying() || demo || camp_shot.is_some() || keep_walk.is_some() {
            if !o.act.is_idle() {
                camp_acts_seen.insert(o.act.id());
            }
            let on_patrol = host.patrol(m.camp).is_some();
            if on_patrol && o.act == solvane_rules::world_rules::LifeAct::Walk && alive {
                patrol_walk_frames += 1;
                patrol_walk_stalls += (speed < 0.3) as u32;
            }
            // Nobody walks through a cook fire.
            if host.fight().unit(u).alive() {
                world.check(
                    "mobs keep out of the camp fires",
                    camp_fires.iter().all(|c| c.distance(f) > 0.6),
                );
            }
            if let Some(s) = world.anim_state(mb.entity) {
                mob_states_seen.insert(s.to_string());
                if look.awakening.is_some() {
                    if let Some(walk) = keep_walk {
                        walk.sentry_states.insert(s.to_string());
                    }
                }
            }
        }
        *patrol_walk_frames_io = patrol_walk_frames;
        *patrol_walk_stalls_io = patrol_walk_stalls;
        Ok(())
    }

    /// Pets, far bodies and the other players.
    fn pets_and_far_life(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        intents_out: &mut IntentsOut,
        move_player_out: &mut MovePlayerOut,
        mobs_out: &mut MobsOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut combat_hud,
            ref mut continent,
            ref mut creature_models,
            ref mut far_life,
            ref mut host,
            ref mut map_towns,
            my_unit,
            ref mut others,
            ref mut pets,
            rules,
            ref mut session,
            ref mut spell_fx,
            ref mut summoning,
            ref sweep,
            who,
            ..
        } = *self;
        let Tick { ref mut parts, .. } = *t;
        let IntentsOut { frozen, .. } = *intents_out;
        let MovePlayerOut { feet, .. } = *move_player_out;
        let MobsOut { mobs_held, .. } = *mobs_out;
        let pet_dt = if frozen { 0.0 } else { frame.dt };
        if let Some(line) = pets.draw(
            world,
            &host,
            &creature_models,
            &|p, h| map_towns.body_y(p, h),
            pet_dt,
            my_unit,
            spell_fx,
        )? {
            combat_hud.say(line, "gold");
        }
        if let Some(script) = summoning.as_mut() {
            script.check(world, &host, my_unit, &pets);
        }
        parts.mark(world, "pets");
        world.report("mobs held by solids", mobs_held);
        far_life.tick(
            world,
            &host,
            &creature_models,
            &continent,
            feet.to_array(),
            frame.time,
        )?;
        world.report("far_bodies", far_life.shown() as u32);
        world.report("far_meshes", far_life.crowds() as u32);
        parts.mark(world, "far bodies");

        // ... and the other players (co-op), where the world last saw them.
        if session.active() || others.count() > 0 || sweep.is_some() {
            others.update(world, rules, &host, who, frame.dt)?;
            world.report("other_players_drawn", others.count());
            world.report("other_players_made", others.made);
        }

        parts.mark(world, "other players");
        Ok(())
    }

    /// 3. ... and reports back: the player's motion to the host.
    fn report_motion(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        move_player_out: &mut MovePlayerOut,
    ) -> EngineResult<ReportMotionOut> {
        let PlayLoop {
            ref mut host,
            my_unit,
            ref mut session,
            who,
            ..
        } = *self;
        let Tick { me, now, .. } = *t;
        let MovePlayerOut { feet, .. } = *move_player_out;
        // 3. ... and reports back.
        let mut state = world.character(me).unwrap_or_default();
        if let Some(normal) = move_player_out.ladder {
            state.climbing = true;
            state.wall_normal = normal;
        }
        // On a wall is out of the water (Engine keeps the last swim report).
        if state.climbing || state.mantling {
            state.swimming = false;
            state.head_under = false;
        }
        let sheltered = move_player_out.carved_at.is_some()
            || world.room_at(feet + Vec3::Y).is_some()
            || solvane_game::towns::under_dome(&self.continent, feet + Vec3::Y);
        if host.player(who).is_some_and(|p| p.sheltered != sheltered) {
            session.act(host, who, Intent::Shelter(sheltered));
        }
        host.guest_breath(frame.dt);
        let motion = player_motion::report(feet, state, world.character_platform_velocity(me));
        let speed = motion.horizontal_speed();
        host.report_motion(who, motion);
        match session {
            // A guest says where it went; the host's other players are where they say.
            Session::Guest(g) => g.report(&host, now),
            Session::Visiting(g) => g.report(&host, now),
            Session::Hosting(_) | Session::Serving => {
                let guests: Vec<PlayerId> = host
                    .players()
                    .map(|(w, _)| w)
                    .filter(|w| *w != who)
                    .collect();
                for w in guests {
                    let _ = host.move_order(w);
                }
            }
            Session::Solo => {}
        }
        let back = host.player(who).is_some_and(|p| p.forward < 0.0);
        let me_unit = host.fight().unit(my_unit);
        let (in_fight, dead) = (me_unit.engaged(), !me_unit.alive());
        let me_meditating = me_unit.meditating();
        Ok(ReportMotionOut {
            state,
            speed,
            back,
            in_fight,
            dead,
            me_meditating,
        })
    }

    /// The demos' walks, and the player's rig driven by the motion.
    fn demo_walks_and_rig(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        move_player_out: &mut MovePlayerOut,
        report_motion_out: &mut ReportMotionOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            approach,
            ref mut arrival,
            faction_demo,
            mut faction_opened,
            forest_start,
            ref mut harbour_walk,
            ref mut hollow_walk,
            ref mut host,
            ref mut keep_walk,
            landscape,
            ref mut quest_ui,
            ref mut rig,
            ref mut talk_near,
            mut walk_step,
            watch_stood,
            who,
            ..
        } = *self;
        let Tick {
            me,
            now,
            ref mut parts,
            ..
        } = *t;
        let MovePlayerOut { feet, .. } = *move_player_out;
        let ReportMotionOut {
            state,
            speed,
            back,
            in_fight,
            dead,
            me_meditating,
            ..
        } = *report_motion_out;
        if faction_demo {
            world.check(
                "the starter remains alive and out of combat",
                !in_fight && !dead,
            );
            let id = if forest_start {
                "oakhaven_militia"
            } else {
                "valenport_guard"
            };
            world.report("starter_standing", host.standing_of(who, id));
            if let Some(t) = watch_stood {
                let nearest = host
                    .mobs()
                    .filter(|m| {
                        m.faction.as_deref() == Some(id)
                            && !m.gone()
                            && host.fight().unit(m.unit).alive()
                            && host.camps().get(m.camp).is_some_and(|c| c.watch.is_some())
                    })
                    .map(|m| Vec3::from_array(m.feet).distance(feet))
                    .fold(9999.0_f32, f32::min);
                world.report("nearest_watch_m", nearest);
                world.check(
                    "the starter meets the live watch",
                    now < t + 2.0 || nearest < if forest_start { 50.0 } else { 6.0 },
                );
                world.report("watch_seconds", now - t);
                if let Some((stairs, merchant, (from, to, yaw))) = approach {
                    let elapsed = now - t;
                    if walk_step == 0 && elapsed >= 3.0 {
                        if stairs {
                            host.put_player(who, from.to_array(), yaw);
                        }
                        walk_step = 1;
                    }
                    if walk_step == 1 && elapsed >= 4.0 && !arrival.waiting() {
                        host.apply_intent(
                            who,
                            Intent::Move {
                                forward: 1.0,
                                right: 0.0,
                            },
                        );
                        walk_step = 2;
                    }
                    let remaining = (to - feet).dot((to - from).normalize());
                    if walk_step == 2 && remaining < 0.25 {
                        host.apply_intent(
                            who,
                            Intent::Move {
                                forward: 0.0,
                                right: 0.0,
                            },
                        );
                        walk_step = 3;
                    }
                    if let Some(keeper) = merchant.filter(|_| walk_step == 3) {
                        let stock = host
                            .counter(who, keeper)
                            .ok()
                            .and_then(|_| host.stall(keeper))
                            .map_or(0, |s| s.wares.len());
                        world.report("pineward_stock", stock);
                        world.check(
                            "the resident can trade inside the tree house",
                            elapsed < 12.0 || (stock > 0 && talk_near.as_deref() == Some(keeper)),
                        );
                    }
                    world.report("pineward_remaining_m", remaining);
                    world.report("pineward_height_error_m", feet.y - to.y);
                    world.check(
                        "the starter reaches the end of the Pineward route",
                        elapsed < 12.0_f32.max(5.0 + from.distance(to) / 4.0)
                            || (walk_step == 3 && feet.distance(to) < 1.0),
                    );
                } else if !landscape && !faction_opened && now > t + 6.0 {
                    quest_ui.show_faction(id);
                    faction_opened = true;
                }
            }
        }
        if let Some(walk) = keep_walk {
            if !arrival.waiting() {
                walk.step(world, host, who, frame.dt);
            }
        }
        if let Some(walk) = harbour_walk {
            if !arrival.waiting() {
                walk.step(world, host, who, frame.dt);
            }
        }
        if let Some(walk) = hollow_walk {
            if !arrival.waiting() {
                walk.step(world, host, who, frame.dt);
            }
        }
        self.last_fight = in_fight;
        rig.ride(
            world,
            me,
            host.player(who).map(|p| p.ride).unwrap_or_default(),
            speed,
        )?;
        rig.drive(
            world,
            me,
            if self.doorways.travelling() {
                0.0
            } else if state.grounded {
                speed
            } else {
                speed.max(0.5)
            },
            back,
            in_fight,
            dead,
            bodies::Afloat {
                swimming: state.swimming,
                under: state.head_under,
            },
            bodies::OnWall::of(&state),
            me_meditating,
        )?;

        parts.mark(world, "reports");
        self.faction_opened = faction_opened;
        self.walk_step = walk_step;
        Ok(())
    }

    /// 4. Events: clips start now; the rest goes on stage.
    fn events(
        &mut self,
        world: &mut World,
        t: &mut Tick,
        report_motion_out: &mut ReportMotionOut,
    ) -> EngineResult<EventsOut> {
        let PlayLoop {
            ref mut aug_ui,
            ref mut bar_ui,
            ref mut casting,
            ref mut character,
            mut clock_s,
            ref mut combat_hud,
            ref mut death_check,
            ref mut death_ui,
            demo,
            ref mut doorways,
            ref mut face,
            ref mut field_guide,
            mut fight_started,
            front_demo,
            hide_hud,
            ref mut host,
            ref mut loot_click,
            ref mut mob_bodies,
            my_unit,
            ref mut others,
            ref mut party_ui,
            ref mut pets,
            ref mut quest_book,
            ref mut quest_ui,
            ref mut rig,
            rules,
            ref mut services_check,
            ref mut session,
            ref mut swim_check,
            mut swing_n,
            ref mut sweep,
            ref mut trade_check,
            ref mut trade_ui,
            who,
            ..
        } = *self;
        let Tick { me, now, .. } = *t;
        let ReportMotionOut { speed, .. } = *report_motion_out;
        // 4. Events: clips start now; the rest goes on stage and shows
        // when the blow lands.
        let events = host.take_events();
        for line in death_ui.observe(host, who, &events) {
            combat_hud.say(line, view::Tone::Notice.style());
        }
        let guiding = !demo && !front_demo && !hide_hud;
        let guide = solvane_game::field_guide::Context::default();
        for e in &events {
            if let Some(c) = character.as_mut().filter(|_| guiding) {
                solvane_game::field_guide::calling::Calling::observe(
                    &mut c.guide,
                    host,
                    who,
                    &e.event,
                );
                field_guide.event(&mut c.guide, &e.event, who, my_unit, |id| {
                    host.mob(id).is_some()
                });
            }
            loot_click.on_event(e, who);
            loot_click.toast_event(&host, &e.event, who);
            party_ui.on_event(&e.event, now);
            if let Event::PartyChat { who: speaker, .. } = &e.event {
                if *speaker == who {
                    face.speak();
                } else {
                    others.speak(*speaker);
                }
            }
            if let Some(c) = swim_check.as_mut() {
                c.saw(&e.event, who);
            }
            if let Some(c) = death_check.as_mut() {
                c.saw(&e.event, who);
            }
            if let Some(s) = sweep.as_mut() {
                s.saw(&e.event, who);
            }
            doorways.on_event(world, &e.event, who, now)?;
            if let Some(line) = quest_ui.on_event(&e.event, who, &quest_book, now) {
                combat_hud.say(line, view::Tone::Quiet.style());
            }
            if matches!(&e.event, Event::Quest { who: id, .. } if *id == who)
                && rules
                    .session
                    .save
                    .autosave_events
                    .iter()
                    .any(|key| key == "quest_change")
            {
                self.since_save = rules.session.save.autosave_seconds;
            }
            trade_ui.on_event(&e.event, who, now);
            trade_ui.on_exchange_event(&e.event, who, now);
            if let Some((line, style)) = solvane_game::trade_ui::exchange_line(&e.event, who, |p| {
                host.player(p).map_or("Someone".into(), |a| a.name.clone())
            }) {
                combat_hud.say(line, style);
            }
            trade_check.saw(&e.event, who);
            services_check.saw(&e.event, who);
            // A room at an inn, rented alone: the night passes.
            if let Event::Served {
                who: w,
                morning: true,
                ..
            } = &e.event
            {
                if *w == who && !session.active() {
                    clock_s = SkyClock::next_hour(
                        &rules.world,
                        clock_s,
                        rules.services.room.wake_hour as f64,
                    );
                }
            }
            if let Some(p) = host.player(who) {
                aug_ui.on_event(&e.event, who, &p.inventory.owner.class, now);
                let sheet = host.fight().unit(p.unit).sheet();
                let names = |id: &str| {
                    (sheet.abilities.iter())
                        .find(|a| a.id == id)
                        .map_or(id.to_string(), |a| a.name.clone())
                };
                bar_ui.on_event(&e.event, who, &names, now);
            }
        }
        casting.tick(world, me, rig, host.fight().time())?;
        for e in &events {
            let Event::Fight(fe) = &e.event else { continue };
            others.on_fight_event(world, &host, fe)?;
            match fe {
                FightEvent::Swing { unit, .. } if *unit == my_unit => {
                    let swings = rig.swings_now(host.fight().fights_close(my_unit));
                    if !swings.is_empty() && speed < 0.9 {
                        world.anim_trigger(me, &swings[swing_n % swings.len()])?;
                        swing_n += 1;
                    }
                }
                FightEvent::CastStarted { unit, .. }
                | FightEvent::Used { unit, .. }
                | FightEvent::CastStopped { unit, .. }
                | FightEvent::Interrupted { unit, .. }
                    if *unit == my_unit =>
                {
                    casting.on_event(world, me, rig, fe, host.fight().time())?;
                }
                FightEvent::Swing { unit, .. } | FightEvent::Used { unit, .. } => {
                    if let Some(b) = mob_bodies.get(unit) {
                        self.creature_models.blow(
                            world,
                            b.entity,
                            &b.model,
                            host.fight(),
                            *unit,
                            fe,
                        )?;
                    } else {
                        pets.attack(world, *unit)?;
                    }
                }
                FightEvent::Engaged { .. } => {
                    fight_started.get_or_insert(now);
                }
                _ => {}
            }
        }
        self.clock_s = clock_s;
        self.fight_started = fight_started;
        self.swing_n = swing_n;
        Ok(EventsOut {
            events,
            guide,
            guiding,
        })
    }

    /// Where each body is this frame, and the staged events' timing.
    fn bodies(
        &mut self,
        t: &mut Tick,
        report_motion_out: &mut ReportMotionOut,
        events_out: &mut EventsOut,
    ) -> EngineResult<BodiesOut> {
        let PlayLoop {
            ref mut creature_models,
            height_m,
            ref mut host,
            ref mut mob_bodies,
            my_unit,
            ref mut others,
            ref mut pets,
            ref mut rifts,
            ref mut rig,
            ref mut spell_fx,
            ref mut stage,
            ..
        } = *self;
        let Tick { me, now, .. } = *t;
        let ReportMotionOut { dead, .. } = *report_motion_out;
        let EventsOut { ref mut events, .. } = *events_out;
        let mut swing_times: BTreeMap<UnitId, f32> = mob_bodies
            .iter()
            .map(|(u, b)| (*u, creature_models.models[&b.model].hit_s))
            .collect();
        let mut bodies = Bodies::default();
        pets.add_to(&mut bodies, &mut swing_times, &creature_models);
        swing_times.insert(my_unit, rig.swing_hit_s);
        bodies.units.insert(
            my_unit,
            Body {
                entity: me,
                alive: !dead,
                height_m: height_m + rig.saddle_lift(self.drawn_scale),
            },
        );
        for (u, e, h) in others.units() {
            bodies.units.insert(
                u,
                Body {
                    entity: e,
                    alive: host.fight().unit(u).alive(),
                    height_m: h,
                },
            );
        }
        for (u, b) in mob_bodies.iter() {
            let alive = host.fight().unit(*u).alive();
            bodies.units.insert(
                *u,
                Body {
                    entity: b.entity,
                    alive,
                    height_m: creature_models.models[&b.model].height_m,
                },
            );
        }
        stage.push(
            std::mem::take(events),
            now,
            &Blows {
                host: &host,
                fx: &spell_fx,
                rifts: &rifts,
                bodies: &bodies,
                swing: swing_times,
            },
        );

        Ok(BodiesOut { bodies })
    }

    /// What a click on the world picked (and the demos' clicks).
    fn clicks(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        ability_bar_out: &mut AbilityBarOut,
        move_player_out: &mut MovePlayerOut,
        bodies_out: &mut BodiesOut,
    ) -> EngineResult<ClicksOut> {
        let PlayLoop {
            ref mut character,
            mut clicks_right,
            mut clicks_tried,
            ref mut cloister,
            ref mut combat_hud,
            ref mut delve_set,
            demo,
            ref mut folk,
            front_demo,
            ref mut gatehouse,
            ref mut headless,
            hide_hud,
            ref mut hinges,
            ref mut host,
            ref mut items_check,
            ref mut loot_click,
            mut most_looking,
            my_unit,
            paused,
            ref mut session,
            ref mut talk_click,
            ref mut talk_near,
            who,
            ref mut wildlife,
            ..
        } = *self;
        let Tick { me, .. } = *t;
        let AbilityBarOut { mut click_at, .. } = *ability_bar_out;
        let MovePlayerOut { feet, .. } = *move_player_out;
        let BodiesOut { ref mut bodies, .. } = *bodies_out;
        // A click on a unit: the living become the target; a dead mob is
        // `clicked_corpse` (looting it is the items' side).
        let view_px = Vec2::new(frame.width as f32, frame.height as f32);
        let ppp = frame.ui.ctx().pixels_per_point();
        let mut clicked_corpse: Option<UnitId> = None;
        let fixtures = ClickFixtures {
            hinges,
            cloister,
            gatehouse,
            delve_set,
        };
        // Over something a click works (a person or a fixture in reach), the
        // pointer becomes a hand.
        let hover = (!demo
            && !paused
            && click_at.is_none()
            && !frame.ui.pointer_over_ui()
            && !frame.input.mouse_down(MouseButton::Left)
            && !frame.input.mouse_down(MouseButton::Right))
        .then(|| frame.input.cursor())
        .flatten();
        if let Some(at) = hover {
            let (eye, ray) = world.camera().ray_through(at.x, at.y, view_px.x, view_px.y);
            let hit = world.cast_ray_ignoring(eye, ray, CLICK_RANGE_M, me);
            let usable = hit.as_ref().is_some_and(|hit| {
                fixtures.hit(world, me, feet, hit).is_some()
                    && hit.point.distance(feet) <= HOVER_REACH_M
            }) || click_person(world, view_px, ppp, at, folk, me)
                .is_some_and(|(_, d, _)| d <= solvane_game::host::TALK_M)
                || hit.is_some_and(|hit| {
                    host.mechanism_at(who, hit.point.to_array())
                        .is_some_and(|(_, ok)| ok)
                });
            if usable {
                frame
                    .ui
                    .ctx()
                    .set_cursor_icon(engine::egui::CursorIcon::PointingHand);
            }
        }
        // The actual body identifies the clicked door. Never substitute a
        // neighbouring latch. Progress, reach and side checks stay on the host.
        let mut hit = None;
        if let Some(at) = click_at {
            let (eye, ray) = world.camera().ray_through(at.x, at.y, view_px.x, view_px.y);
            hit = world.cast_ray_ignoring(eye, ray, CLICK_RANGE_M, me);
            if let Some(intent) = hit
                .as_ref()
                .and_then(|hit| fixtures.hit(world, me, feet, hit))
            {
                if let Some(c) = character
                    .as_mut()
                    .filter(|_| !demo && !front_demo && !hide_hud)
                {
                    solvane_game::field_guide::FieldGuide::action(&mut c.guide, &intent);
                }
                work_fixture(loot_click, combat_hud, host, session, who, intent);
                click_at = None;
            }
        }
        if let Some(at) = click_at {
            let targets = click_targets(world, &host, &bodies, &wildlife, my_unit);
            let unit = click_pick(
                world,
                view_px,
                ppp,
                at,
                &targets,
                |u| bodies.get(u).map(|b| b.entity),
                me,
            );
            // A named person in front of the unit wins: the click talks.
            let person = click_person(world, view_px, ppp, at, folk, me)
                .filter(|(ray_m, _, _)| unit.is_none_or(|p| *ray_m < p.distance));
            if let Some((_, reach_m, i)) = person {
                let g = &folk.givers()[i];
                if reach_m <= solvane_game::host::TALK_M {
                    talk_click.clicked(&g.id);
                    *talk_near = Some(g.id.clone());
                } else {
                    combat_hud.say(
                        format!("{} is too far away to talk to.", g.name),
                        view::Tone::Quiet.style(),
                    );
                }
            } else if let Some(p) = unit {
                if p.alive || host.mob(p.unit).is_none() {
                    session.act(host, who, Intent::Target(Some(p.unit as u32)));
                } else {
                    // loot: dead unit clicked
                    clicked_corpse = Some(p.unit);
                }
            } else if let Some((id, _)) =
                hit.and_then(|hit| host.mechanism_at(who, hit.point.to_array()))
            {
                // A lever, a pyre, a cache: as the Talk key by it (the host says if out of reach).
                let intent = Intent::Interact(id.into());
                if let Some(c) = character
                    .as_mut()
                    .filter(|_| !demo && !front_demo && !hide_hud)
                {
                    solvane_game::field_guide::FieldGuide::action(&mut c.guide, &intent);
                }
                work_fixture(loot_click, combat_hud, host, session, who, intent);
            }
        }
        // The items demo clicks its kill the way the mouse does: at the body on
        // the screen, through the same pick.
        if let Some(kill) = items_check.take_click() {
            let targets = click_targets(world, &host, &bodies, &wildlife, my_unit);
            let at = targets
                .iter()
                .find(|p| p.unit == kill)
                .and_then(|p| world.screen_point(p.feet + Vec3::Y * 0.15, view_px.x, view_px.y));
            clicked_corpse = at
                .and_then(|at| {
                    click_pick(
                        world,
                        view_px,
                        ppp,
                        at,
                        &targets,
                        |u| bodies.get(u).map(|b| b.entity),
                        me,
                    )
                })
                .filter(|p| !p.alive)
                .map(|p| p.unit);
            world.report("demo corpse click", format!("{kill} -> {clicked_corpse:?}"));
        }
        // The demo clicks too: now and then on the chest of the bot's target,
        // which must pick that unit.
        if demo && ((frame.time * 60.0) as u64).is_multiple_of(20) {
            let target = host.fight().unit(my_unit).target();
            if let Some(t) = target.filter(|t| host.fight().unit(*t).alive()) {
                let targets = click_targets(world, &host, &bodies, &wildlife, my_unit);
                let chest = targets
                    .iter()
                    .find(|p| p.unit == t)
                    .map(|p| p.feet + Vec3::Y * p.height_m * 0.6);
                let on_screen = chest
                    .filter(|c| c.distance(world.camera().eye()) < CLICK_RANGE_M - 5.0)
                    .and_then(|c| world.screen_point(c, view_px.x, view_px.y))
                    .filter(|p| p.x > 0.0 && p.y > 0.0 && p.x < view_px.x && p.y < view_px.y);
                if let Some(at) = on_screen {
                    clicks_tried += 1;
                    let got = click_pick(
                        world,
                        view_px,
                        ppp,
                        at,
                        &targets,
                        |u| bodies.get(u).map(|b| b.entity),
                        me,
                    );
                    if got.map(|p| p.unit) == Some(t) {
                        clicks_right += 1;
                    }
                }
            }
        }
        let looking = solvane_game::bodies::look_at_targets(world, host.fight(), &bodies, headless);
        most_looking = most_looking.max(looking);
        // Where each unit's body is, for the sounds of this frame's events.
        let heard_at: BTreeMap<UnitId, Vec3> = (bodies.units.iter())
            .filter_map(|(u, b)| {
                let m = world.world_transform(b.entity).ok()?;
                Some((*u, m.w_axis.truncate() + Vec3::Y * b.height_m * 0.6))
            })
            .collect();
        self.clicks_right = clicks_right;
        self.clicks_tried = clicks_tried;
        self.most_looking = most_looking;
        ability_bar_out.click_at = click_at;
        Ok(ClicksOut {
            heard_at,
            clicked_corpse,
        })
    }

    /// Staged events show when the blow lands: effects, numbers, sounds.
    fn staged_events(
        &mut self,
        world: &mut World,
        t: &mut Tick,
        move_player_out: &mut MovePlayerOut,
        report_motion_out: &mut ReportMotionOut,
        bodies_out: &mut BodiesOut,
        clicks_out: &mut ClicksOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut ambient,
            mut arrived,
            ref mut bard_music,
            ref mut cheat_ui,
            ref mut combat_hud,
            ref continent,
            ref creature_models,
            ref mut face,
            mut fight_s,
            mut fight_started,
            mut flinch_n,
            ref mut forms,
            ref mut objects,
            mut hits_seen,
            ref mut host,
            mut kills,
            mut levels_gained,
            my_unit,
            ref mut numbers,
            ref mut others,
            mut player_died,
            mut player_kills,
            ref mut rifts,
            ref mut rig,
            ref mut sounds,
            ref mut spell_fx,
            ref mut spells,
            ref mut stage,
            who,
            ref mut wildlife,
            ..
        } = *self;
        let Tick { me, now, .. } = *t;
        let MovePlayerOut { feet, .. } = *move_player_out;
        let ReportMotionOut { dead, .. } = *report_motion_out;
        let BodiesOut { ref mut bodies, .. } = *bodies_out;
        let ClicksOut {
            ref mut heard_at, ..
        } = *clicks_out;
        forms.update(world, bodies, host.fight(), creature_models, now)?;
        objects.update(world, now);
        let foot = |[x, z]: [f32; 2]| Vec3::new(x, continent.height(x, z), z);
        spell_fx.spire(world, host.spire_sings().map(foot));
        for e in stage.due(now) {
            if let Some((line, tone)) = view::log_line(&host, who, &e) {
                combat_hud.say(line, tone.style());
            }
            sounds.on_event(world, &e, &host, who, &|u| {
                (heard_at.get(&u).copied())
                    .or_else(|| wildlife.body_feet(u).map(|f| f + Vec3::Y * 0.5))
            })?;
            match &e {
                Event::Arrived { .. } => arrived += 1,
                Event::Cheated { who: w, said } if *w == who => cheat_ui.said = said.clone(),
                Event::LevelUp {
                    who: w,
                    level,
                    hp_gain,
                    ..
                } if *w == who => {
                    levels_gained += 1;
                    combat_hud.levels.gained(*level, *hp_gain);
                    if let Some(b) = bodies.get(my_unit) {
                        spell_fx.moment(world, "level_up", b);
                    }
                }
                Event::Fight(fe) => {
                    let played = spell_fx.played;
                    spell_fx.on_event(world, fe, &bodies, host.fight(), rifts, now);
                    crate::bodies::moves::recoil(world, bodies, host.fight(), fe)?;
                    forms.on_event(world, fe)?;
                    objects.on_event(world, fe, bodies, host.fight(), now)?;
                    if let Some(review) = spells {
                        review.event(world, fe, spell_fx.played > played);
                    }
                    bard_music.on_event(fe);
                    wildlife.on_fight_event(world, fe)?;
                    fight_number(numbers, world, &host, (&*bodies, &*wildlife), my_unit, fe);
                    match fe {
                        FightEvent::Hit {
                            target,
                            amount,
                            crit,
                            ..
                        } => {
                            hits_seen += 1;
                            let at = bodies.get(*target).map_or(feet, |b| {
                                world
                                    .world_transform(b.entity)
                                    .map_or(feet, |m| m.w_axis.truncate())
                                    + Vec3::Y * b.height_m * 0.7
                            });
                            ambient.startle(at, 14.0);
                            // A flinch for a heavy blow, added over any stance.
                            let max = host.fight().max_hp(my_unit);
                            if *target == my_unit && !dead {
                                face.hit(*amount, max);
                            } else if others.count() > 0 {
                                others.hit(&host, *target, *amount);
                            }
                            if *target == my_unit
                                && (*crit || *amount > max * 0.06)
                                && !rig.flinches.is_empty()
                                && !dead
                            {
                                world.anim_trigger(
                                    me,
                                    &rig.flinches[flinch_n % rig.flinches.len()],
                                )?;
                                flinch_n += 1;
                            }
                        }
                        FightEvent::Died { unit, killer } => {
                            if *unit == my_unit {
                                player_died = true;
                            } else {
                                kills += 1;
                                // (Not one mob of another faction killed, nor a
                                // friend or a training dummy: neither pays.)
                                let pays = host.mob(*unit).is_some_and(|m| !m.training());
                                if pays && host.mob(*killer).is_none() {
                                    player_kills += 1;
                                }
                                if let Some(b) = bodies.get(*unit) {
                                    world.remove_label(b.entity);
                                }
                            }
                        }
                        FightEvent::Disengaged { unit } if *unit == my_unit => {
                            if let Some(t0) = fight_started.take() {
                                fight_s = now - t0;
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        self.arrived = arrived;
        self.fight_s = fight_s;
        self.fight_started = fight_started;
        self.flinch_n = flinch_n;
        self.hits_seen = hits_seen;
        self.kills = kills;
        self.levels_gained = levels_gained;
        self.player_died = player_died;
        self.player_kills = player_kills;
        Ok(())
    }

    /// Music heard, animation events, the HUD's own sounds, rifts.
    fn heard_and_rifts(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        move_player_out: &mut MovePlayerOut,
        report_motion_out: &mut ReportMotionOut,
        bodies_out: &mut BodiesOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut ambient,
            ref mut area,
            ref mut bard_music,
            ref mut cam,
            clock_s,
            ref mut continent,
            ref mut host,
            my_unit,
            paused,
            ref mut rifts,
            rules,
            ref mut sounds,
            ref mut soundtrack,
            mut steps,
            ref mut swim_check,
            ref mut towns,
            ref mut travel,
            mut ui_open,
            who,
            ..
        } = *self;
        let Tick {
            me,
            now,
            ref mut parts,
            ..
        } = *t;
        let MovePlayerOut { feet, .. } = *move_player_out;
        let ReportMotionOut {
            state,
            in_fight,
            dead,
            ..
        } = *report_motion_out;
        let BodiesOut { ref mut bodies, .. } = *bodies_out;
        let heard: Vec<Heard> = host
            .players()
            .map(|(id, p)| Heard {
                unit: p.unit,
                inventory: &p.inventory,
                body: bodies.get(p.unit).map(|b| b.entity),
                own: id == who,
            })
            .collect();
        bard_music.update(world, host.fight(), &heard, frame.dt);
        world.report("bard_weaves", bard_music.weaves());
        {
            let region = &continent.map.regions[continent.region_index(feet.x, feet.z)].id;
            let now = soundtrack::Now {
                spot: Spot::at(
                    soundtrack.rules(),
                    &continent,
                    region,
                    feet,
                    cam.indoors > 0.5,
                ),
                phase: rules.world.time_of(clock_s).1,
                fight: in_fight,
                dead,
                // A bard's weave is the music while it plays, and so is
                // the travel song while it lingers.
                live_music: f32::max(
                    if bard_music.weaves() > 0 { 1.0 } else { 0.0 },
                    travel.as_ref().map_or(0.0, TravelSong::heard),
                ),
            };
            soundtrack.update(world, &now, frame.dt)?;
            world.report("music", soundtrack.playing().map_or("silence", |t| &t.id));
            world.report("music_battle", soundtrack.in_battle());
        }
        let ground = Ground {
            ambient: &*ambient,
            area: &**area,
            cam: &*cam,
            continent: &**continent,
            towns: &*towns,
        };
        for e in world.take_anim_events() {
            if e.name == "stroke" && e.entity == me {
                sounds.stroke(world, feet + Vec3::Y * 1.3, 1.0)?;
                if let Some(c) = swim_check.as_mut() {
                    c.stroke();
                }
            }
            if e.name == bodies::riding::HOOFBEAT {
                // Any ridden horse, the player's own or a companion's.
                let at = world.world_transform(e.entity)?.w_axis.truncate();
                let ground = ground.under(world, sounds, at);
                sounds.hoof(world, at, ground, &e.state)?;
            }
            if e.name == bodies::RUN_STEP && !paused {
                footfall_fx::contact(world, host, bodies, e.entity, feet)?;
            }
            if matches!(e.name.as_str(), bodies::WALK_STEP | bodies::RUN_STEP)
                && state.grounded
                && e.entity == me
            {
                steps += 1;
                let ground = ground.under(world, sounds, feet);
                let armour = {
                    use solvane_game::sounds::Cast;
                    let cast = solvane_game::sounds::HostCast {
                        host: &host,
                        book: sounds.book(),
                    };
                    cast.voice(my_unit).map_or("none".to_string(), |v| v.armour)
                };
                sounds.step(world, feet, ground, &armour, 1.0)?;
            }
        }

        // The HUD's own sounds: a click on it, a window opening or closing.
        {
            let ctx = frame.ui.ctx();
            // raw pointer: only a sound, for a click the UI took.
            if ctx.input(|i| i.pointer.primary_clicked()) && frame.ui.pointer_over_ui() {
                sounds.ui(world, "click")?;
            }
            // Any window (inventory, books, map, trade, menus ...): one sound
            // when the first opens and when the last closes.
            let open = frame.ui.windows_open() > 0 || paused;
            if open != ui_open {
                sounds.ui(world, if open { "open" } else { "close" })?;
                ui_open = open;
            }
        }

        rifts.update(world, now, host.fight())?;
        parts.mark(world, "events, effects, music");
        self.steps = steps;
        self.ui_open = ui_open;
        Ok(())
    }

    /// 5. Camera, outfit and face.
    fn camera(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        intents_out: &mut IntentsOut,
        levels_out: &mut LevelsOut,
        move_player_out: &mut MovePlayerOut,
        report_motion_out: &mut ReportMotionOut,
        events_out: &mut EventsOut,
        bodies_out: &mut BodiesOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut belt_lantern,
            ref mut cam,
            clock_s,
            ref mut continent,
            ref mut doorways,
            mut drawn_scale,
            drawn_yaw,
            ref mut face,
            face_shot,
            ref mut face_weights,
            ref mut host,
            ref mut illusion_body,
            ref mut in_hand,
            ref mut inv_ui,
            ref mut items_check,
            mut lens_on,
            ref mut lights_ab,
            ref mut outfit_looks,
            paused,
            ref mut persona,
            pet_demo,
            ref mut quest_check,
            quest_demo,
            ref mut quest_ui,
            ref mut rig,
            rules,
            shot_view,
            ref mut spells,
            ref mut summoning,
            ref mut trade_check,
            trade_demo,
            ref mut wardrobe,
            who,
            ..
        } = *self;
        let Tick { me, .. } = *t;
        let IntentsOut {
            chatting, frozen, ..
        } = *intents_out;
        let LevelsOut { ref mut keys, .. } = *levels_out;
        let MovePlayerOut { feet, .. } = *move_player_out;
        let ReportMotionOut {
            state,
            speed,
            in_fight,
            dead,
            me_meditating,
            ..
        } = *report_motion_out;
        let EventsOut { ref mut guide, .. } = *events_out;
        let BodiesOut { ref mut bodies, .. } = *bodies_out;
        // A Racial Illusion began or faded: the other people's body (or
        // the player's own again), made on a thread, takes over whole.
        if let Some(ib) = illusion_body.as_mut() {
            let want = host.player(who).and_then(|p| p.disguise(rules));
            if let Some(made) = ib.update(want)? {
                rig.clear_mount(world);
                *rig = made.rig;
                drawn_scale = made.scale;
                *face_weights = made.face;
                world.set_animated_model(me, rig.model.clone())?;
                world.set_anim_graph(me, rig.graph())?;
                world.set_foot_ik(me, Some(FootIk::default()))?;
                // Garments are fitted to a body: dressed again on this one.
                *wardrobe = rig.wardrobe();
                for (m, w) in face_weights.iter() {
                    let _ = world.set_morph_weight(me, m, *w);
                }
            }
        }
        // 5. Camera and HUD (the inventory screen turns the camera to face the player).
        if let (Some(w), Some(l), Some(inv)) = (
            wardrobe.as_mut(),
            outfit_looks.as_ref(),
            host.inventory(who),
        ) {
            if w.sync(world, me, rules, l, inv)? {
                // A new model: its face sliders again.
                for (m, w) in face_weights.iter() {
                    let _ = world.set_morph_weight(me, m, *w);
                }
            }
        }
        let activity = solvane_game::face::Activity::in_game(
            dead,
            in_fight,
            me_meditating,
            quest_ui.talking_to().is_some(),
        );
        face.update(
            world,
            me,
            if frozen { 0.0 } else { frame.dt },
            *persona,
            activity,
        )?;
        {
            // The belt lantern: lit under the rock and at night, or by its key.
            let feet = world.world_transform(me)?.w_axis.truncate();
            // Tivik keeps the lamps lit in the cellars of the Athenaeum.
            let kept_lit = continent
                .cellars()
                .is_some_and(|c| c.holds(feet.to_array()));
            let under_rock = !kept_lit
                && ((continent.dungeon_at(feet.x, feet.z).is_some()
                    && feet.y < continent.height(feet.x, feet.z) - 1.0)
                    || solvane_game::lantern::under_a_roof(world, feet)
                    || continent.rock_overhead(feet.x, feet.y, feet.z));
            let toggle = !paused
                && !chatting
                && !frame.ui.ctx().wants_keyboard_input()
                && frame.input.pressed(keys.get(Action::Lantern));
            let hour = SkyClock::sky_of(&rules.world, clock_s).0;
            guide.changed_light = toggle;
            if !lights_ab.no_lantern {
                belt_lantern.update(world, me, under_rock, hour, toggle, frame.dt)?;
            }
            world.report("belt_lantern", belt_lantern.lit());
        }
        if let (Some(h), Some(player)) = (in_hand.as_mut(), host.player(who)) {
            rig.take_up(world, me, solvane_game::held::kind_in_hand(&host, player))?;
            let holds = rig.holds_now(host.fight().fights_close(player.unit));
            h.sync(world, me, &rig.model, &host, player, holds)?;
        }
        // SOLVANE_VIEW=turn,pitch holds the camera turned and tilted (sky shots).
        if let Some((turn, pitch)) = shot_view {
            cam.orbit = turn;
            cam.pitch = pitch;
        }
        if let Some(script) = summoning
            .as_ref()
            .filter(|_| pet_demo && shot_view.is_none())
        {
            cam.orbit = script.orbit();
            cam.pitch = -16.0;
        }
        if let Some(turn) = quest_check
            .cam_orbit()
            .filter(|_| quest_demo && shot_view.is_none())
        {
            cam.orbit = turn;
        }
        if let Some(turn) = trade_check
            .cam_orbit()
            .filter(|_| trade_demo && shot_view.is_none())
        {
            cam.orbit = turn;
        }
        cam.follow(drawn_yaw, frame.dt, speed > 0.5);
        if inv_ui.open != lens_on {
            // Behind the inventory screen the world goes soft and the player stays sharp
            // (the doll camera stands 3.2 m off); the near side blurs too, so a corpse
            // between camera and player does not take the eye.
            lens_on = inv_ui.open;
            world.set_depth_of_field(lens_on.then(|| {
                DepthOfField::at(solvane_game::items_check::DOLL_CAM_M)
                    .range(0.7)
                    .falloff(1.5)
                    .max_blur(14.0)
            }))?;
        }
        if face_shot {
            ItemsCheck::face_cam(world, feet, drawn_yaw, 1.64);
        } else if inv_ui.open {
            items_check.doll_cam(world, me, feet, drawn_yaw);
        } else {
            cam.body(feet.y, &state, frame.dt);
            cam.saddle +=
                (rig.saddle_lift(drawn_scale) - cam.saddle) * (1. - (-9. * frame.dt).exp());
            cam.place(world, me, feet, frame.dt);
            world.report("camera under a roof", format!("{:.2}", cam.indoors));
        }
        if let Some(review) = spells {
            review.view(world, &bodies, shot_view.is_none())?;
        }
        // No doorway face and no leaves between the camera and its player.
        doorways.clear_view(world, feet + Vec3::Y)?;
        solvane_game::camera::part_the_leaves(world, feet + Vec3::Y)?;
        if !inv_ui.open && !frozen && !dead {
            doorways.approach(world, frame, feet, t.now);
        }
        self.drawn_scale = drawn_scale;
        self.lens_on = lens_on;
        Ok(())
    }

    /// Shot cameras: a planted herd, a cat, a wild animal.
    fn herd_cat_wild_shots(
        &mut self,
        world: &mut World,
        t: &mut Tick,
        move_player_out: &mut MovePlayerOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut continent,
            shot_cat,
            ref mut shot_herd,
            ref mut shot_wild,
            ref mut towns,
            ref mut wildlife,
            ..
        } = *self;
        let Tick { now, .. } = *t;
        let MovePlayerOut { feet, .. } = *move_player_out;
        // SOLVANE_HERD: a shot of the n-th planted herd (nearest first; of one stock when
        // named), from 7 m off on the player's side and 2.6 m up, aimed at its middle animal.
        if let (Some((stock, n)), Some(l)) = (shot_herd.as_ref(), towns.livestock()) {
            let n = *n;
            let herds = l.herds();
            let mut near: Vec<(f32, Vec3)> = herds
                .herd_ids()
                .filter(|&id| {
                    stock.as_ref().is_none_or(|s| {
                        herds
                            .animals(id)
                            .any(|a| l.stock_of(a.kind).is_some_and(|k| k.key() == s))
                    })
                })
                .filter_map(|id| {
                    // The animal nearest the herd's middle: the camera frames it and its
                    // neighbours.
                    let at: Vec<Vec2> = herds.animals(id).map(|a| a.at).collect();
                    let mid = at.iter().copied().sum::<Vec2>() / at.len().max(1) as f32;
                    let one = at
                        .iter()
                        .copied()
                        .min_by(|a, b| a.distance(mid).total_cmp(&b.distance(mid)))?;
                    let y = continent.height(one.x, one.y);
                    Some((
                        one.distance(Vec2::new(feet.x, feet.z)),
                        Vec3::new(one.x, y, one.y),
                    ))
                })
                .collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            if let Some(&(_, mid)) = near.get(n % near.len().max(1)) {
                let side = (feet - mid).with_y(0.0).normalize_or(Vec3::X);
                let eye = mid + side * 7.0;
                let eye = eye.with_y(continent.height(eye.x, eye.z).max(mid.y) + 2.6);
                world.look_at_up(eye, mid + Vec3::Y * 0.6, Vec3::Y);
            }
        }
        if let (Some((up, n)), Some(c)) = (shot_cat, towns.cats()) {
            let mut near: Vec<CatView> = (c.cats().cats())
                .filter(|v| !up || v.perched.is_some())
                .collect();
            let d = |v: &CatView| (v.at - feet).with_y(0.0).length();
            near.sort_by(|a, b| d(a).total_cmp(&d(b)));
            if let Some(v) = near.get(n % near.len().max(1)) {
                let side = (feet - v.at).with_y(0.0).normalize_or(Vec3::X);
                let eye = v.at + side * 2.4;
                let eye = eye.with_y(continent.height(eye.x, eye.z).max(v.at.y) + 1.1);
                world.look_at_up(eye, v.at + Vec3::Y * 0.2, Vec3::Y);
                let what = format!("{} {:?} perched {:?}", c.coat(v), v.activity, v.perched);
                // What it did second by second, to read beside the shots.
                world.report(format!("shot cat @{:02}s", now as u32), what.clone());
                world.report("shot cat", what);
            }
        }
        if let Some((kind, n)) = &shot_wild {
            let mut near: Vec<(f32, Vec3)> = wildlife
                .groups()
                .into_iter()
                .filter(|(k, _)| kind.as_ref().is_none_or(|w| w == k))
                .map(|(_, mid)| ((mid - feet).with_y(0.0).length(), mid))
                .collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            world.report("wild shot groups", near.len() as u32);
            if let Some(&(_, mid)) = near.get(n % near.len().max(1)) {
                let side = (feet - mid).with_y(0.0).normalize_or(Vec3::X);
                let eye = mid + side * 24.0;
                let eye = eye.with_y(continent.height(eye.x, eye.z).max(mid.y) + 3.0);
                world.look_at_up(eye, mid + Vec3::Y * 0.6, Vec3::Y);
            }
        }
        Ok(())
    }

    /// SOLVANE_CAMP: the camera on a camp.
    fn camp_shot(
        &mut self,
        world: &mut World,
        t: &mut Tick,
        intents_out: &mut IntentsOut,
        move_player_out: &mut MovePlayerOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut camp_acts_seen,
            ref mut camp_shot,
            mut clash_seen,
            ref mut continent,
            ref mut far_life,
            ref mut host,
            mut patrol_seen_at,
            patrol_walk_frames,
            patrol_walk_stalls,
            played_s,
            ref mut tour,
            veyn_walk,
            who,
            ..
        } = *self;
        let Tick { ref mut parts, .. } = *t;
        let IntentsOut {
            session_played_s, ..
        } = *intents_out;
        let MovePlayerOut { feet, .. } = *move_player_out;
        if let Some((site, off, id)) = &camp_shot {
            let off = *off;
            // A camp that is no place (a pack, a patrol) is shot where its
            // mobs are now: the middle of the living ones.
            let ci = host.camps().iter().position(|c| &c.id == id);
            let placed = ci.is_some_and(|c| host.camps()[c].site.is_some());
            let living: Vec<Vec2> = host
                .mobs()
                .filter(|m| Some(m.camp) == ci && !m.gone())
                .map(|m| Vec2::new(m.feet[0], m.feet[2]))
                .collect();
            // Asleep and far, the middle of its far bodies.
            let far_at: Vec<Vec2> = ci
                .map(|c| {
                    far_life
                        .camp_slots(c)
                        .into_iter()
                        .map(|variant| {
                            let p = solvane_game::far_life::spot_slot(&host, c, variant).0;
                            Vec2::new(p[0], p[2])
                        })
                        .collect()
                })
                .unwrap_or_default();
            let camp = if !living.is_empty() && !placed {
                living.iter().copied().sum::<Vec2>() / living.len() as f32
            } else if !far_at.is_empty() && !placed {
                far_at.iter().copied().sum::<Vec2>() / far_at.len() as f32
            } else {
                *site
            };
            // (Out of its hours, a planned camp rightly stays asleep.)
            let out = ci.is_none_or(|c| host.camps()[c].out(host.hour(), host.time_s()));
            let player_off = (feet - Vec3::new(camp.x, feet.y, camp.y)).length();
            // (A camp the shot keeps awake never sleeps.)
            let sleepy = ci.is_some_and(|c| host.camps()[c].sleeps && host.may_sleep(c)) && out;
            if sleepy && played_s > 5.0 && player_off < solvane_game::host::sleep::WAKE_M {
                world.check("the camp in front of the camera woke", !living.is_empty());
            }
            // Shot from afar (past 300 m): it sleeps and shows as far bodies.
            if sleepy
                && played_s > 15.0
                && player_off > solvane_game::host::sleep::WAKE_M + 20.0
                && player_off < solvane_game::far_life::FAR_M - 50.0
            {
                let far = ci.map_or(0, |c| far_life.camp_slots(c).len());
                world.report("far bodies of the shot camp", far as u32);
                world.check("the far camp shows far bodies", far > 0);
            }
            let fire = Vec3::new(camp.x, continent.height(camp.x, camp.y), camp.y);
            let eye = fire + off.with_y(0.0);
            let eye = eye.with_y(continent.height(eye.x, eye.z).max(fire.y) + off.y);
            world.look_at_up(eye, fire + Vec3::Y * 0.9, Vec3::Y);
            // Who of the camp does what, and where (from its fire).
            let people: Vec<String> = host
                .mobs()
                .filter(|m| {
                    !m.gone()
                        && (Some(m.camp) == ci || m.life.is_some())
                        && (Vec2::new(m.feet[0], m.feet[2]) - camp).length() < 30.0
                })
                .map(|m| {
                    format!(
                        "{} {} at {:.1},{:.1}",
                        m.creature,
                        m.act.id(),
                        m.feet[0] - camp.x,
                        m.feet[2] - camp.y
                    )
                })
                .collect();
            world.report("camp_people", people.join("; "));
            // The camp went about its life in front of the camera.
            // A patrol walks its round: the camera goes with it, so say how
            // far it got.
            if let Some(walk) = ci.and_then(|c| host.patrol(c)) {
                let head = Vec2::new(walk.at[0], walk.at[2]);
                let first = *patrol_seen_at.get_or_insert(head);
                let moved = (head - first).length();
                world.report("patrol_moved_m", format!("{moved:.1}"));
                world.report(
                    "patrol_walk_stalls",
                    format!("{patrol_walk_stalls} of {patrol_walk_frames} frames"),
                );
                if patrol_walk_frames > 300 {
                    world.check(
                        "patrol walkers keep their stride",
                        patrol_walk_stalls * 50 <= patrol_walk_frames,
                    );
                }
                if played_s > 25.0 && !living.is_empty() {
                    world.check("the patrol walks its round", moved > 5.0);
                }
            }
            world.report(
                "camp_acts_seen",
                camp_acts_seen.iter().copied().collect::<Vec<_>>().join(" "),
            );
            if played_s > 25.0 {
                world.check(
                    "the camp's people do more than stand",
                    camp_acts_seen.len() >= 2,
                );
                // (A fight between factions' mobs is their own.)
                world.check(
                    "nobody of the camp was pulled",
                    host.player(who)
                        .is_none_or(|p| !host.fight().unit(p.unit).engaged()),
                );
                let clash = host.mobs().any(|m| {
                    host.fight()
                        .unit(m.unit)
                        .target()
                        .is_some_and(|t| host.mob(t).is_some())
                });
                clash_seen |= clash;
                world.report("faction_fight_seen", clash_seen);
            }
        }
        if let Some((eye, focus)) = Self::tour_view(tour, veyn_walk, session_played_s) {
            world.look_at_up(eye, focus, Vec3::Y);
        }
        parts.mark(world, "camera, outfit, face");
        self.clash_seen = clash_seen;
        self.patrol_seen_at = patrol_seen_at;
        Ok(())
    }

    /// Target marks, rising numbers and the chart of discovery.
    fn marks_numbers_chart(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        intents_out: &mut IntentsOut,
        move_player_out: &mut MovePlayerOut,
        mobs_out: &mut MobsOut,
        bodies_out: &mut BodiesOut,
    ) -> EngineResult<MarksNumbersChartOut> {
        let PlayLoop {
            ref mut charting,
            ref mut combat_hud,
            demo,
            hide_hud,
            ref mut host,
            hud_demo,
            ref mut inv_ui,
            ref mut map_shot,
            ref mut map_ui,
            my_unit,
            ref mut numbers,
            mut numbers_seen,
            ref mut pockets_plan,
            ref mut prefs,
            rules,
            ref mut target_marks,
            mut target_marks_seen,
            who,
            ref mut wildlife,
            ..
        } = *self;
        let Tick {
            now, ref mut parts, ..
        } = *t;
        let IntentsOut { frozen, .. } = *intents_out;
        let MovePlayerOut { feet, .. } = *move_player_out;
        let MobsOut { viewer_level, .. } = *mobs_out;
        let BodiesOut { ref mut bodies, .. } = *bodies_out;
        // The sign on whoever the player (and the party) targets.
        {
            if target_marks.is_none() {
                *target_marks = Some(solvane_game::target_mark::TargetMarks::new(world)?);
            }
            let tm = target_marks.as_mut().expect("made above");
            let cfg = &rules.ui.target_marker;
            let marks = solvane_game::target_mark::marked(&host, who);
            let spots = if marks.is_empty() {
                vec![]
            } else {
                click_targets(world, &host, &bodies, &wildlife, my_unit)
            };
            tm.update(world, cfg, &marks, &spots, &bodies)?;
            if !inv_ui.open && !hide_hud {
                tm.draw_loose(frame, world, cfg);
            }
            target_marks_seen = target_marks_seen.max(tm.shown);
            if demo {
                world.report("target marks shown", target_marks_seen);
            }
            if hud_demo && frame.time > 9.0 {
                // Own target and the companion's: two rings (hud_check.rs).
                world.check(
                    "the target and the party's target wear rings",
                    target_marks_seen >= 2,
                );
            }
        }
        parts.mark(world, "target marks");
        // The numbers rising from whoever was hit or healed, under the HUD.
        if !frozen {
            numbers.tick(frame.dt);
        }
        if !inv_ui.open && !hide_hud {
            numbers_seen = numbers_seen.max(combat_hud.numbers(frame, world, &numbers));
        }
        parts.mark(world, "hud: numbers");
        // The HUD (moon-glass skin). The inventory screen has the whole frame: no HUD under it.
        // The chart grows round every player; the map's art arrives from its thread.
        // Detection (worn gear, buffs) widens the circle each player charts.
        let players: Vec<(u8, [f32; 2], f32)> = host
            .players()
            .map(|(p, a)| {
                let detection = host
                    .fight()
                    .status_stat(a.unit, solvane_rules::data::Stat::Detection);
                (p.0, [a.feet[0], a.feet[2]], detection)
            })
            .collect();
        for (id, name) in charting.update_found(&players) {
            combat_hud.say(format!("{name} is added to your map."), "gold");
            let xp = solvane_game::pockets::discovery_xp_for(&pockets_plan, &id);
            if xp > 0.0 {
                host.discover_with_xp(who, &id, &name, xp);
            }
        }
        let peril_enabled = prefs.borrow().opts.interface.map_peril;
        map_ui.upload(frame.ui.ctx(), viewer_level, peril_enabled);
        if let Some(z) = map_shot.as_deref().filter(|_| !map_ui.open) {
            map_ui.set_open(true, now, [feet.x, feet.z]);
            map_ui.zoom_to(z.parse().unwrap_or(1.0));
        }
        if world.is_verifying() {
            world.report("chart_cells", charting.chart.seen_count());
            world.report("chart_places", charting.chart.places.len());
        }
        parts.mark(world, "hud: chart");
        self.numbers_seen = numbers_seen;
        self.target_marks_seen = target_marks_seen;
        Ok(MarksNumbersChartOut { peril_enabled })
    }

    /// The HUD (moon-glass skin).
    fn hud(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        intents_out: &mut IntentsOut,
        levels_out: &mut LevelsOut,
        ability_bar_out: &mut AbilityBarOut,
        events_out: &mut EventsOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut ability_dialog,
            mut bar_shown,
            ref mut cheat_ui,
            ref mut combat_hud,
            ref mut companion_ui,
            hide_hud,
            ref mut host,
            ref mut hud_check,
            hud_demo,
            mut hud_ms,
            ref mut hud_pick,
            ref mut humanoids,
            ref mut illusion_menu,
            ref mut illusion_spells,
            ref mut inv_ui,
            ref mut kit,
            ref mut map_ui,
            ref mut menu_skin,
            ref mut mob_bodies,
            paused,
            ref mut peer,
            ref mut pet_ui,
            ref mut pets,
            played_s,
            ref mut portal_menu,
            ref mut portal_spells,
            ref mut roster,
            rules,
            ref mut session,
            who,
            ref mut wildlife,
            ..
        } = *self;
        let Tick {
            now, ref mut parts, ..
        } = *t;
        let IntentsOut { chatting, .. } = *intents_out;
        let LevelsOut { ref mut keys, .. } = *levels_out;
        let AbilityBarOut {
            ref mut held,
            ref mut bar_ids,
            ..
        } = *ability_bar_out;
        let EventsOut {
            ref mut guide,
            guiding,
            ..
        } = *events_out;
        if let Some(v) = (!inv_ui.open && !hide_hud && !map_ui.open && !cheat_ui.open)
            .then(|| view::combat(&host, who))
            .flatten()
        {
            let mut walk = view::hud(&host, who);
            if !paused
                && !ability_dialog.is_open()
                && !self.quest_ui.open()
                && !self.aug_ui.open
                && self.service_ui.open().is_none()
            {
                if let Some(w) = &mut walk {
                    combat_hud
                        .levels
                        .show(host, who, w, &self.aug_ui.key, frame.dt);
                }
            }
            // The ability dialog covers the place name as one arrives.
            if ability_dialog.is_open() {
                if let Some(w) = walk.as_mut() {
                    w.banner = None;
                }
            }
            let party = view::party(&host, who);
            let target_model = v.target.as_ref().and_then(|t| {
                mob_bodies
                    .get(&t.unit)
                    .map(|b| b.model.as_str())
                    .or_else(|| pets.model(t.unit))
                    .or_else(|| {
                        host.mob(t.unit)?.wild.as_ref()?;
                        wildlife.unit_model(t.unit).map(|(model, _)| model)
                    })
            });
            parts.mark(world, "hud: combat view");
            let hud_t0 = std::time::Instant::now();
            // Each socket of the bar shown, as an index into the view's abilities.
            let bar_at: Vec<Option<usize>> = bar_ids
                .iter()
                .map(|id| {
                    id.as_ref()
                        .and_then(|id| v.slots.iter().position(|s| &s.ability == id))
                })
                .collect();
            let bar_keys: Vec<&str> = keys.abilities().iter().map(|k| k.as_str()).collect();
            // A red target can be a town guard under a quest giver's nameplate.
            // Never replace arrival directions with a prompt to attack it.
            guide.foe = v
                .target
                .as_ref()
                .is_some_and(|t| t.foe && !t.dead && t.con != solvane_game::bodies::Con::Red);
            guide.power = v.power;
            guide.meditating = v.meditation == Some(true);
            guide.pet = v.pet.is_some();
            // Fallen companions keep a dimmed seat until they are back home.
            let away: Vec<solvane_game::combat_hud::AwayView> = roster
                .away(played_s)
                .into_iter()
                .map(|(c, left)| solvane_game::combat_hud::AwayView {
                    name: c.name.clone(),
                    subtitle: format!(
                        "{} {}",
                        rules
                            .class(&c.class)
                            .map_or(c.class.as_str(), |k| k.name.as_str()),
                        c.level
                    ),
                    people: c.people.clone(),
                    returns_in_s: left,
                })
                .collect();
            if companion_ui
                .open()
                .is_some_and(|u| !party.iter().any(|m| m.companion && m.unit == u))
            {
                companion_ui.close();
            }
            let out = combat_hud.draw(
                frame,
                &HudInput {
                    combat: &v,
                    cue: self
                        .character
                        .as_mut()
                        .filter(|_| {
                            guiding
                                && !paused
                                && !chatting
                                && !ability_dialog.is_open()
                                && frame.ui.windows_open() == 0
                                && !self.field_guide.reviewing()
                                && self.prefs.borrow().opts.interface.onboarding_tips
                        })
                        .and_then(|c| {
                            self.field_guide.calling.pulse(
                                &mut c.guide,
                                host,
                                who,
                                &v,
                                &bar_at,
                                now,
                            )
                        }),
                    walk: walk.as_ref(),
                    party: &party,
                    away: &away,
                    companion_open: companion_ui.open(),
                    class_id: &kit.class,
                    held: &held,
                    bar: &bar_at,
                    keys: &bar_keys,
                    bar_no: bar_shown,
                    switch_key: keys.get(Action::SwitchBar).as_str(),
                    auto_key: keys.get(Action::AutoAttack).as_str(),
                    sit_key: keys.get(Action::Sit).as_str(),
                    target_model,
                    target_people: target_model.and_then(|m| humanoids.people_of(m)),
                },
            );
            guide.tracker = out.left_column.filter(|_| {
                guiding
                    && !chatting
                    && !self.quest_ui.open()
                    && host
                        .player(who)
                        .is_some_and(|p| !p.kit.quests.active.is_empty())
            });
            parts.mark(world, "hud: frames and bars");
            Self::hud_actions(
                world,
                frame,
                keys,
                &out,
                paused,
                chatting,
                session,
                host,
                who,
                &v,
                menu_skin,
                pet_ui,
                pets,
                companion_ui,
                hud_demo,
                hud_check,
                now,
                &party,
                peer,
                roster,
                rules,
                hud_pick,
                parts,
            )?;
            // The HUD's own CPU time (building the egui shapes; a running
            // average, so first-use picture loads fade out), for the perf floor.
            hud_ms += (hud_t0.elapsed().as_secs_f32() * 1000.0 - hud_ms) * 0.05;
            world.report("hud_cpu_ms_avg", format!("{hud_ms:.2}"));
            if out.switch_bar {
                bar_shown = (bar_shown + 1) % bars::BARS;
            }
            if let Some(b) = out.cancel_buff.and_then(|i| v.buffs.get(i)) {
                session.act(host, who, Intent::CancelBuff(b.status.clone()));
            }
            if out.auto_attack {
                session.act(host, who, Intent::AutoAttack(!v.auto_attack));
            }
            if let Some(id) = out
                .ability
                .and_then(|i| bar_ids.get(i))
                .and_then(|o| o.as_ref())
            {
                if portal_spells.contains(id) {
                    *portal_menu = Some(id.clone());
                } else if illusion_spells.contains(id) {
                    *illusion_menu = Some(id.clone());
                } else {
                    session.act(host, who, Intent::UseAbility(id.clone()));
                }
            }
            if let Some(id) = out
                .ability_details
                .and_then(|i| bar_ids.get(i))
                .and_then(|o| o.as_ref())
            {
                ability_dialog.request(id.clone());
            }
            if let Some(u) = out.target {
                session.act(host, who, Intent::Target(Some(u as u32)));
            }
            if out.bags {
                inv_ui.open = true;
            }
        }
        self.bar_shown = bar_shown;
        self.hud_ms = hud_ms;
        Ok(())
    }

    /// What the HUD's clicks start: sitting, the pet's orders, a companion's orders panel and the HUD demo's shots.
    fn hud_actions(
        world: &mut World,
        frame: &Frame,
        keys: &mut Keys,
        out: &solvane_game::combat_hud::HudOut,
        paused: bool,
        chatting: bool,
        session: &mut Session,
        host: &mut Host,
        who: PlayerId,
        v: &solvane_game::view::CombatView,
        menu_skin: &UiSkin,
        pet_ui: &mut solvane_game::pet_ui::PetUi,
        pets: &mut pets::Pets,
        companion_ui: &mut solvane_game::companion_ui::CompanionUi,
        hud_demo: bool,
        hud_check: &mut solvane_game::hud_check::HudCheck,
        now: f32,
        party: &Vec<solvane_game::view::PartyView>,
        peer: &Option<Peer>,
        roster: &companions::Roster,
        rules: &'static Rules,
        hud_pick: &mut Option<MenuPick>,
        parts: &mut Parts,
    ) -> EngineResult<()> {
        if !paused
            && !chatting
            && !frame.ui.ctx().wants_keyboard_input()
            && frame.input.pressed(keys.get(Action::Ride))
        {
            session.act(host, who, Intent::Ride);
        }
        let sit_key =
            frame.input.pressed(keys.get(Action::Sit)) && !frame.ui.ctx().wants_keyboard_input();
        if (out.meditate || sit_key) && !paused && !chatting {
            session.act(host, who, Intent::Meditate);
        }
        if v.pet.is_some() && !paused {
            let mut ui = frame.ui.skin(&menu_skin, frame.time).design_height(900.0);
            for intent in pet_ui.draw(&mut ui, &host, who) {
                if intent == Intent::Pet(solvane_rules::fight::PetCommand::Dismiss) {
                    // It vanishes here rather than playing its death.
                    if let Some(pet) = host.player(who).and_then(|p| host.fight().pet_of(p.unit)) {
                        pets.dismiss(pet);
                    }
                }
                session.act(host, who, intent);
            }
        }
        // A companion's orders panel, opened from its party frame.
        if let Some(u) = out.companion {
            companion_ui.toggle(u);
        }
        // SOLVANE_DEMO=hud: open the first companion's orders for the shot.
        if hud_demo && hud_check.orders_due(now) {
            if let Some(m) = party.iter().find(|m| m.companion) {
                companion_ui.toggle(m.unit);
            }
        }
        if hud_demo {
            world.report("companion_orders_open", companion_ui.open().is_some());
            world.check(
                "companion frames offer orders",
                !hud_check.joined() || party.iter().any(|m| m.companion),
            );
        }
        if let Some((row, m)) = party
            .iter()
            .enumerate()
            .find(|(_, m)| Some(m.unit) == companion_ui.open())
        {
            let ui = frame.ui.skin(&menu_skin, frame.time).design_height(900.0);
            let order = match &peer {
                Some(Peer::Guests(group)) => group
                    .iter()
                    .find(|bg| bg.name == m.name)
                    .map(|bg| bg.order()),
                _ => None,
            };
            let falls = roster
                .falls(&m.name, rules.session.party.companion_return_s)
                .unwrap_or_default();
            let blocked = if paused {
                Some("Resume the game first.")
            } else if !host.party_calm() {
                Some("Finish the fight first.")
            } else {
                None
            };
            let card = solvane_game::companion_ui::CompanionCard {
                unit: m.unit,
                name: &m.name,
                subtitle: &m.subtitle,
                order,
                falls: [&falls[0], &falls[1]],
                part_blocked: blocked,
            };
            match companion_ui.draw(&ui, row, &card) {
                Some(solvane_game::companion_ui::CompanionPick::Order(o)) => {
                    session.act(
                        host,
                        who,
                        Intent::PartyChat(format!("{}, {}", m.name, o.phrase())),
                    );
                }
                Some(solvane_game::companion_ui::CompanionPick::Part) => {
                    *hud_pick = Some(MenuPick::Part(m.name.clone()));
                }
                None => {}
            }
        }
        parts.mark(world, "hud: pet and companion");
        Ok(())
    }

    /// Chat, the minimap or the map screen.
    fn chat_and_map(
        &mut self,
        tracker: Option<engine::egui::Rect>,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        intents_out: &mut IntentsOut,
        move_player_out: &mut MovePlayerOut,
        marks_numbers_chart_out: &mut MarksNumbersChartOut,
    ) -> EngineResult<Option<solvane_game::world_map::Floor>> {
        let PlayLoop {
            ref mut cam,
            ref mut charting,
            clock_s,
            ref mut continent,
            drawn_yaw,
            ref mut dungeon_looks,
            ref mut folk,
            hide_hud,
            ref mut host,
            ref mut inv_ui,
            ref mut map_shot,
            ref mut map_ui,
            ref mut menu_skin,
            my_hall,
            ref mut party_ui,
            paused,
            ref mut prefs,
            ref mut quest_book,
            rules,
            ref mut session,
            ref mut sounds,
            ref mut veyn_rules,
            who,
            ..
        } = *self;
        let Tick {
            now, ref mut parts, ..
        } = *t;
        let IntentsOut {
            party, show_chat, ..
        } = *intents_out;
        let MovePlayerOut {
            feet, carved_at, ..
        } = *move_player_out;
        let MarksNumbersChartOut { peril_enabled, .. } = *marks_numbers_chart_out;
        let carved = carved_at.map(|i| (&continent.dungeons[i], &dungeon_looks[i]));
        if show_chat && !paused {
            if let Some(intent) = party_ui.draw(frame, &menu_skin, party, tracker) {
                session.act(host, who, intent);
            }
        }
        parts.mark(world, "hud: chat");
        // The minimap over the HUD, or the map screen instead of it.
        let mut gm_go = None;
        let mut floor = None;
        if !inv_ui.open && !hide_hud {
            floor = if map_ui.open {
                None
            } else {
                let room = veyn_rules.inside(feet)
                    || continent
                        .cellars()
                        .is_some_and(|c| c.holds(feet.to_array()))
                    || world.room_at(feet + Vec3::Y).is_some()
                    || (cam.indoors > 0.5 && sounds.town_at(feet).1.is_some());
                solvane_game::world_map::Floor::at(
                    &host,
                    feet.to_array(),
                    carved.map(|(w, _)| w),
                    room,
                )
            };
            let party: Vec<[f32; 2]> = host
                .players()
                .filter(|(p, a)| *p != who && floor.as_ref().is_none_or(|f| f.shows(a.feet)))
                .map(|(_, a)| [a.feet[0], a.feet[2]])
                .collect();
            let foes: Vec<[f32; 2]> = host
                .mobs()
                .filter(|m| !m.gone() && m.dead_since.is_none())
                .filter(|m| flat::dist(m.feet, feet) < 520.0)
                .filter(|m| floor.as_ref().map_or(!m.underground, |f| f.shows(m.feet)))
                .map(|m| [m.feet[0], m.feet[2]])
                .collect();
            let day = host.trade_day();
            let contact = host
                .player(who)
                .and_then(|p| self.quest_ui.map_contact(quest_book, &p.kit.quests));
            let locked = prefs.borrow().opts.interface.locked_quests;
            let people: Vec<MapPerson> = (folk.givers().iter())
                .filter(|g| flat::dist(g.feet, feet) < 520.0)
                .filter(|g| {
                    floor
                        .as_ref()
                        .map_or(!g.in_underways(), |f| f.shows(g.feet.to_array()))
                })
                .filter_map(|g| {
                    MapPerson::live(
                        rules,
                        &quest_book,
                        &g.id,
                        [g.feet.x, g.feet.z],
                        my_hall,
                        &host.player(who)?.kit,
                        day,
                        contact,
                        locked,
                    )
                })
                .collect();
            let player = host.player(who);
            let (hour, day) = SkyClock::sky_of(&rules.world, clock_s);
            // The GM switch shows the GM layers, with every living mob.
            let gm = player.is_some_and(|p| p.kit.gm);
            let gm_mobs: Vec<solvane_game::world_map::GmMob> = match gm && map_ui.open {
                true => (host.mobs().filter(|m| !m.gone() && m.dead_since.is_none()))
                    .map(|m| ([m.feet[0], m.feet[2]], m.level))
                    .collect(),
                false => Vec::new(),
            };
            let mv = MapView {
                grave: solvane_game::gravestone::Gravestones::location(host, who),
                gm,
                gm_mobs: &gm_mobs,
                people: &people,
                fronts: &solvane_game::front_ui::marks(host, who),
                me: [feet.x, feet.z],
                yaw_deg: drawn_yaw,
                party: &party,
                foes: &foes,
                region: host.region_of(who),
                site: carved
                    .and_then(|(w, _)| w.wing_label((feet + Vec3::Y).to_array()))
                    .or_else(|| player.and_then(|p| p.site.as_deref())),
                hour,
                day: day as u32 + 1,
                event: solvane_game::events::mark(host),
            };
            if map_ui.open {
                map_ui.screen(frame, &charting, &mv);
                gm_go = map_ui.gm.teleport.take().filter(|_| gm);
                if map_ui.peril_enabled != peril_enabled {
                    prefs.borrow_mut().set_map_peril(map_ui.peril_enabled);
                }
                if map_shot.is_some() && now > 0.5 {
                    world.check("the world map shows its land", map_ui.tiles_shown() > 0);
                }
            } else if player.is_some() {
                map_ui.minimap(frame, &charting, &mv, floor.as_ref());
            }
            world.report("map_tiles_shown", map_ui.tiles_shown());
            world.report("map_attractions", map_ui.attractions.len());
        }
        // The GM's Ctrl+click on the map: go there (as the cheat menu's teleport).
        if let Some([x, z]) = gm_go {
            let feet = [x, continent.height(x, z), z];
            session.act(
                host,
                who,
                Intent::Cheat(Cheat::PutAt {
                    feet,
                    yaw_deg: drawn_yaw,
                }),
            );
            map_ui.open = false;
        }

        parts.mark(world, "hud: map");
        Ok(floor)
    }

    /// Doorways, the Gate and the portal and illusion menus.
    fn gate_and_menus(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        intents_out: &mut IntentsOut,
        levels_out: &mut LevelsOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            mut cheat_gate,
            ref mut combat_hud,
            demo,
            ref mut doorways,
            ref mut gate,
            ref mut gate_spells,
            ref mut host,
            ref mut illusion_menu,
            ref mut kit,
            ref mut menu_skin,
            paused,
            ref mut portal_menu,
            rules,
            ref mut session,
            ref mut slot_ids,
            who,
            ..
        } = *self;
        let Tick { now, .. } = *t;
        let IntentsOut { chatting, .. } = *intents_out;
        let LevelsOut { ref mut keys, .. } = *levels_out;
        // Doorways open, turn and close; a portal spell asks where to go.
        doorways.update(world, now)?;
        // The Gate picked in the cheat menu, once the GM powers are on the bar.
        if cheat_gate {
            if let Some(id) = (slot_ids.iter()).find(|id| gate_spells.contains(*id)) {
                *portal_menu = Some(id.clone());
                cheat_gate = false;
            }
        }
        // G opens the GM's Gate, like its place on the bar.
        if !demo && !paused && !chatting && portal_menu.is_none() && frame.ui.windows_open() == 0 {
            let typing = frame.ui.ctx().wants_keyboard_input();
            let gate_on = (slot_ids.iter()).find(|id| gate_spells.contains(*id));
            if let (Some(id), true, false) =
                (gate_on, frame.input.pressed(keys.get(Action::Gate)), typing)
            {
                *portal_menu = Some(id.clone());
            }
        }
        if let Some(ab) = portal_menu.clone().filter(|ab| gate_spells.contains(ab)) {
            // The GM gate: the list of places ready to test.
            if !slot_ids.contains(&ab) {
                *portal_menu = None;
            } else {
                let reachable: Vec<String> = (host.portal_choices(who, &ab).iter())
                    .map(|n| n.id.clone())
                    .collect();
                let title = (rules.gm.abilities.iter())
                    .find(|a| a.id == ab)
                    .map_or("Gate", |a| a.name.as_str());
                let key = top_bar::key_name(keys.get(Action::Gate));
                let title = top_bar::titled(title, &key);
                match gate.menu(frame, &menu_skin, now, &title, &reachable) {
                    Some(GatePick::Go(to)) => {
                        session.act(host, who, Intent::Portal { ability: ab, to });
                        *portal_menu = None;
                    }
                    Some(GatePick::Cancel) => *portal_menu = None,
                    None => {}
                }
            }
        } else if let Some(ab) = portal_menu.clone() {
            let choices: Vec<(String, String)> = host
                .portal_choices(who, &ab)
                .iter()
                .map(|n| (n.id.clone(), n.name.clone()))
                .collect();
            if choices.is_empty() {
                combat_hud.say(
                    "No place this spell can reach: touch a node of its network first".into(),
                    "bad",
                );
                *portal_menu = None;
            } else {
                let title = rules
                    .class(&kit.class)
                    .ok()
                    .and_then(|c| c.abilities.iter().find(|a| a.id == ab))
                    .map_or(ab.clone(), |a| {
                        a.name.split(" / ").next().unwrap_or(&a.name).to_string()
                    });
                let names: Vec<&str> = choices.iter().map(|(_, n)| n.as_str()).collect();
                match place_menu(frame, &menu_skin, now, &title, &names) {
                    Some(Some(i)) => {
                        session.act(
                            host,
                            who,
                            Intent::Portal {
                                ability: ab,
                                to: choices[i].0.clone(),
                            },
                        );
                        *portal_menu = None;
                    }
                    Some(None) => *portal_menu = None,
                    None => {}
                }
            }
        }
        // An illusion spell: the people to look like.
        if let Some(ab) = illusion_menu.clone() {
            let peoples: Vec<(String, String)> = (rules.races.values())
                .filter(|r| r.id != kit.race)
                .map(|r| (r.id.clone(), r.name.clone()))
                .collect();
            let names: Vec<&str> = peoples.iter().map(|(_, n)| n.as_str()).collect();
            match people_menu(frame, &menu_skin, now, "Look like", &names) {
                Some(Some(i)) => {
                    let people = peoples[i].0.clone();
                    session.act(
                        host,
                        who,
                        Intent::Illusion {
                            ability: ab,
                            people,
                        },
                    );
                    *illusion_menu = None;
                }
                Some(None) => *illusion_menu = None,
                None => {}
            }
        }
        self.cheat_gate = cheat_gate;
        Ok(())
    }

    /// SOLVANE_DEMO=film: the film's camera, its clock, weather and HUD.
    fn film(
        &mut self,
        world: &mut World,
        frame: &Frame,
        me: EntityId,
        feet: Vec3,
    ) -> EngineResult<()> {
        let Some(film) = self.film.as_mut() else {
            return Ok(());
        };
        self.towns.hurried = true;
        let missing = (self.arrival.waiting().then(|| "the land".to_owned()))
            .or_else(|| self.towns.missing_near(feet));
        let here = solvane_game::look_sweep::Here {
            continent: &self.continent,
            gate: &self.gate,
            missing,
            feet,
            me,
        };
        let mut stage = solvane_game::film::Stage {
            clock_s: &mut self.clock_s,
            sky_speed: &mut self.sky_speed,
            hide_hud: &mut self.hide_hud,
            weather: &mut self.weather_sys,
            overland: self.overland.as_mut(),
        };
        film.frame(world, frame, &mut self.host, self.who, &here, &mut stage)?;
        Ok(())
    }

    /// The demos' checks (climb, swim, death, veil, recovery, solids, inn).
    fn demo_checks(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        move_player_out: &mut MovePlayerOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut arrival,
            ref mut climb_check,
            ref mut continent,
            ref mut death_check,
            ref mut host,
            inn_demo,
            mut inn_elapsed,
            mut inn_step,
            ref mut recovery_check,
            ref mut session,
            ref mut solids_check,
            ref mut swim_check,
            ref spell_fx,
            ref mut sweep,
            ref mut veil_check,
            ref mut way_in,
            who,
            ..
        } = *self;
        let Tick { me, now, .. } = *t;
        let MovePlayerOut { feet, .. } = *move_player_out;
        if let Some(s) = sweep.as_mut() {
            let ground = |x: f32, z: f32| continent.height(x, z);
            // The impact shot waits for the effect's own flight.
            let travel = (s.aim(host, who))
                .and_then(|(user, ab, d)| spell_fx.travel_s(host.fight(), user, &ab, d));
            s.set_travel(travel);
            solvane_game::ability_sweep::show::frame(world, s, host, who, now, &ground)?;
        }
        if let Some(s) = self.look_sweep.as_mut() {
            self.towns.hurried = true;
            let land = arrival.waiting().then(|| {
                let of = world.stream().and_then(|s| s.waiting_for());
                format!("the land ({})", of.unwrap_or("the body"))
            });
            let missing = land.or_else(|| self.towns.missing_near(feet));
            let here = solvane_game::look_sweep::Here {
                continent,
                gate: &self.gate,
                missing,
                feet,
                me,
            };
            s.frame(world, host, who, &here)?;
        }
        if let Some(c) = climb_check.as_mut() {
            let ground = |x: f32, z: f32| continent.height(x, z);
            for i in c.step(world, host, who, me, feet, &ground, now) {
                host.apply_intent(who, i);
            }
            c.check(world);
        }
        if let Some(c) = swim_check.as_mut() {
            for i in c.step(host, who, feet, &**continent, now) {
                host.apply_intent(who, i);
            }
            c.check(world);
        }
        if let Some(c) = death_check.as_mut() {
            for i in c.step(host, who, feet, now) {
                host.apply_intent(who, i);
            }
            c.check(world);
        }
        if let Some(c) = veil_check.as_mut() {
            for i in c.step(world, &host, who, Some(me), now) {
                session.act(host, who, i);
            }
            c.check(world);
        }
        if let Some(c) = recovery_check.as_mut() {
            for i in c.step(&host, who, now) {
                session.act(host, who, i);
            }
            c.check(world);
        }
        if let Some(c) = solids_check.as_mut() {
            let ground = |x: f32, z: f32| continent.height(x, z);
            for i in c.step(world, host, who, feet, &ground, now) {
                host.apply_intent(who, i);
            }
            c.check(world, feet);
        }
        if let (true, Some(way)) = (inn_demo, way_in.as_ref()) {
            // 2 s in: walk straight at the door, up its steps and inside;
            // stop two and a half metres in (the tables start beyond).
            let past = (feet - Vec3::from_array(way.door)).dot(Vec3::from_array(way.into));
            // The simulation clock includes the loading view. Only count
            // walkable frames, otherwise a slow load spends the whole run.
            if !arrival.waiting() {
                inn_elapsed += frame.dt;
            }
            if inn_step == 0 && inn_elapsed > 2.0 {
                host.apply_intent(
                    who,
                    Intent::Move {
                        forward: 1.0,
                        right: 0.0,
                    },
                );
                inn_step = 1;
            }
            if inn_step == 1 && (past > 2.5 || inn_elapsed > 9.0) {
                host.apply_intent(
                    who,
                    Intent::Move {
                        forward: 0.0,
                        right: 0.0,
                    },
                );
                inn_step = 2;
            }
            world.report("walked in (m past the door)", format!("{past:.2}"));
            world.report(
                "feet over the floor inside (m)",
                format!("{:.2}", feet.y - way.door[1]),
            );
            if inn_step == 2 {
                world.check("the player walked in through the door", past > 1.5);
                world.check(
                    "the player stands on the floor inside",
                    (feet.y - way.door[1]).abs() < 0.2,
                );
            }
        }
        self.inn_elapsed = inn_elapsed;
        self.inn_step = inn_step;
        Ok(())
    }

    /// The portal demo.
    fn portal_demo(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        move_player_out: &mut MovePlayerOut,
        report_motion_out: &mut ReportMotionOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            mut came_out,
            ref mut continent,
            crossed,
            crossed_at,
            demo_spell,
            ref mut demo_to,
            ref mut doorways,
            ref mut gate,
            gate_demo,
            mut grounded_after_crossing,
            ref mut host,
            mut on_from_door_m,
            passage_demo,
            mut passage_duration,
            portal_demo,
            portal_from_behind,
            ref mut portal_menu,
            mut portal_step,
            ref mut session,
            ref mut slot_ids,
            who,
            ..
        } = *self;
        let Tick {
            me,
            now,
            ref mut parts,
            ..
        } = *t;
        let MovePlayerOut {
            ref mut order,
            feet,
            ..
        } = *move_player_out;
        let ReportMotionOut { state, .. } = *report_motion_out;
        if portal_demo && !doorways.travelling() {
            Self::portal_demo_walk(
                world,
                host,
                demo_to,
                gate_demo,
                &mut portal_step,
                portal_menu,
                now,
                demo_spell,
                portal_from_behind,
                order,
                feet,
                continent,
                me,
                session,
                who,
                passage_demo,
                &mut passage_duration,
                crossed,
                crossed_at,
            )?;
            Self::portal_demo_after(
                world,
                crossed,
                &state,
                &mut grounded_after_crossing,
                frame,
                &mut came_out,
                feet,
                &mut on_from_door_m,
                continent,
                host,
                demo_to,
                crossed_at,
                now,
                doorways,
                portal_from_behind,
                gate_demo,
                passage_demo,
                gate,
                slot_ids,
                portal_step,
            )?;
        }
        world.report("doorways_opened", doorways.opened);
        world.report("doorways_open", doorways.open_count());
        world.report("doorway_crossings", crossed);
        world.report("far_views", world.far_views().len());

        parts.mark(world, "doorways and menus");
        self.came_out = came_out;
        self.grounded_after_crossing = grounded_after_crossing;
        self.on_from_door_m = on_from_door_m;
        self.passage_duration = passage_duration;
        self.portal_step = portal_step;
        Ok(())
    }

    /// Before the crossing: open the doorway (by spell or through the Gate), walk round it and in through it.
    fn portal_demo_walk(
        world: &mut World,
        host: &mut Host,
        demo_to: &String,
        gate_demo: bool,
        portal_step: &mut u32,
        portal_menu: &mut Option<String>,
        now: f32,
        demo_spell: &'static str,
        portal_from_behind: bool,
        order: &mut solvane_game::host::MoveOrder,
        feet: Vec3,
        continent: &Arc<Continent>,
        me: EntityId,
        session: &mut Session,
        who: PlayerId,
        passage_demo: bool,
        passage_duration: &mut Option<f32>,
        crossed: u32,
        crossed_at: Option<f32>,
    ) -> EngineResult<()> {
        // 3 s in: cast to the spire; once the doorway stands open, walk
        // through it and on a few steps.
        // (The Gate's destination is there once it has been worked out.)
        let known = host.travel_nodes().iter().any(|n| n.id == *demo_to);
        // The Gate's list is up from second 1 to 3 (for a picture of it).
        if gate_demo && *portal_step == 0 {
            *portal_menu = (now > 1.0 && now <= 3.0).then(|| demo_spell.to_string());
        }
        // From behind: first turn to where the way round the doorway
        // will be free (it opens ahead of the caster, and a field wall
        // may run there).
        if portal_from_behind && *portal_step == 0 && now > 2.0 {
            let free = [180.0, 90.0, 270.0, 135.0, 225.0, 45.0, 315.0, 0.0]
                .into_iter()
                .map(|turn| order.yaw_deg + turn)
                .find(|yaw: &f32| {
                    let [sin, cos] = flat::toward(*yaw);
                    let at = feet + Vec3::new(sin, 0.0, cos) * solvane_game::host::DOOR_AHEAD_M;
                    way_is_free(world, &continent, me, feet, &round_doorway(at, yaw + 180.0))
                });
            world.check("a free way round the doorway", free.is_some());
            if let Some(yaw_deg) = free {
                session.act(host, who, Intent::Face { yaw_deg });
            }
            *portal_step = 20;
        }
        let start = if portal_from_behind { 20 } else { 0 };
        if passage_demo && known && now > 3.0 && *portal_step == 0 {
            let person = "ell_quayside";
            if let Some(at) = host.quest_person(person) {
                let yaw = host
                    .quests()
                    .and_then(|b| b.person(person))
                    .and_then(|p| p.passages.as_ref())
                    .ok_or_else(|| bad("missing keeper"))?
                    .yaw_deg;
                let [dx, dz] = flat::toward(yaw);
                let (x, z) = (at[0] + dx * 1.4, at[2] + dz * 1.4);
                host.put_player(who, [x, continent.height(x, z) + 0.05, z], yaw);
                host.grant_coin(who, 10);
                let fare = host
                    .desk(who, person)
                    .map_err(bad)?
                    .passages
                    .into_iter()
                    .find(|f| f.to == *demo_to)
                    .ok_or_else(|| bad("no passage to Valenport"))?;
                if let Some(why) = fare.not_now {
                    return Err(bad(why));
                }
                *passage_duration = Some(fare.open_s);
                world.report("passage_copper", fare.price);
                session.act(
                    host,
                    who,
                    Intent::OpenPassage {
                        person: person.to_owned(),
                        to: fare.to,
                        price: fare.price,
                    },
                );
                *portal_step = 1;
            }
        }
        if !passage_demo && *portal_step == start && now > 3.0 && known {
            session.act(
                host,
                who,
                Intent::Portal {
                    ability: demo_spell.into(),
                    to: demo_to.clone(),
                },
            );
            *portal_step = 1;
        }
        let open_s = passage_duration.unwrap_or(if gate_demo { 60.0 } else { 30.0 });
        // (Not a dungeon's mouth, which stands for good.)
        let open_since = (host.doorways().iter())
            .find(|d| d.to.as_deref() == Some(demo_to.as_str()))
            .map(|d| d.until.unwrap_or(0.0) - open_s);
        // Round the doorway first (beside it, then behind it), then in
        // through its back face.
        let near = (host.doorways().iter())
            .find(|d| d.to.as_deref() == Some(demo_to.as_str()))
            .map(|d| d.near.clone());
        if let (10..=12, Some(near)) = (*portal_step, &near) {
            let way = round_doorway(Vec3::from_array(near.at), near.yaw_deg);
            let to = way[*portal_step as usize - 10];
            let d = Vec3::new(to.x - feet.x, 0.0, to.z - feet.z);
            if crossed > 0 {
                *portal_step = 2;
            } else if *portal_step < 12 && d.length() < 0.5 {
                *portal_step += 1;
                // Round it at a run, in through its back at a walk.
                if *portal_step == 12 {
                    session.act(host, who, Intent::Walk(true));
                }
            } else if angle_diff(flat::yaw_of(d), order.yaw_deg).abs() > 1.0 {
                session.act(
                    host,
                    who,
                    Intent::Face {
                        yaw_deg: flat::yaw_of(d),
                    },
                );
            }
        }
        if *portal_step == 1 && open_since.is_some_and(|t| host.time_s() > t + 1.5) {
            // (The Gate at a run, as one plays.)
            session.act(host, who, Intent::Walk(!portal_from_behind && !gate_demo));
            session.act(
                host,
                who,
                Intent::Move {
                    forward: 1.0,
                    right: 0.0,
                },
            );
            *portal_step = if portal_from_behind { 10 } else { 2 };
        }
        if *portal_step == 2 && crossed_at.is_some_and(|t| now > t + 4.0) {
            session.act(
                host,
                who,
                Intent::Move {
                    forward: 0.0,
                    right: 0.0,
                },
            );
            *portal_step = 3;
        }
        Ok(())
    }

    /// After the crossing: walking on from the far side, the checks on the passage and the Gate, and the end of the demo.
    fn portal_demo_after(
        world: &mut World,
        crossed: u32,
        state: &CharacterState,
        grounded_after_crossing: &mut f32,
        frame: &Frame,
        came_out: &mut Option<Vec3>,
        feet: Vec3,
        on_from_door_m: &mut f32,
        continent: &Arc<Continent>,
        host: &Host,
        demo_to: &String,
        crossed_at: Option<f32>,
        now: f32,
        doorways: &Portals,
        portal_from_behind: bool,
        gate_demo: bool,
        passage_demo: bool,
        gate: &Gate,
        slot_ids: &Vec<String>,
        portal_step: u32,
    ) -> EngineResult<()> {
        if crossed > 0 && state.grounded {
            *grounded_after_crossing += frame.dt;
        }
        if crossed > 0 {
            let out = *came_out.get_or_insert(feet);
            *on_from_door_m =
                on_from_door_m.max(Vec3::new(feet.x - out.x, 0.0, feet.z - out.z).length());
            world.report(
                "after the crossing: feet, ground, grounded, climbing, mantling, metres on",
                format!(
                    "{:.2} {:.2} {:.2}, {:.2}, {}, {}, {}, {:.1}",
                    feet.x,
                    feet.y,
                    feet.z,
                    ground_at(&continent, feet),
                    state.grounded,
                    state.climbing,
                    state.mantling,
                    on_from_door_m
                ),
            );
        }
        let spire = host.travel_nodes().iter().find(|n| n.id == *demo_to);
        if let (Some(t), Some(n)) = (crossed_at, spire) {
            if now > t + 4.5 {
                world.check("a portal doorway opened", doorways.opened >= 1);
                world.check("the player walked through the doorway", crossed >= 1);
                if portal_from_behind {
                    // In from behind comes out behind the far end.
                    let [sin, cos] = flat::toward(n.door_yaw);
                    let out = Vec3::new(sin, 0.0, cos);
                    world.check(
                        "in from behind the doorway, out behind its far end",
                        (feet - Vec3::from_array(n.door)).dot(out) < -0.5,
                    );
                }
                // (Where it came out: it has walked on since.)
                let out = came_out.unwrap_or(feet);
                let d = Vec3::new(n.door[0], 0.0, n.door[2]).distance(Vec3::new(out.x, 0.0, out.z));
                world.check(
                    if gate_demo {
                        "the player came out at the Gate's destination"
                    } else if passage_demo {
                        "the goblin came out at the Valenport spire"
                    } else {
                        "the player came out at the West Way-Spire"
                    },
                    d < 15.0,
                );
                // Arnd (2026-12-10): out of the Gate onto Beacon Hill's
                // slope the character could not move at all.
                world.check(
                    "the player walked on from the far end of the doorway",
                    *on_from_door_m > 2.0,
                );
                world.check(
                    "solid ground under the player at the far end",
                    *grounded_after_crossing > 1.0 && feet.y > ground_at(&continent, feet) - 0.6,
                );
            }
        }
        if now > 30.0 || (passage_demo && now > 14.0) {
            world.check(
                "the portal opened and was crossed by second 30",
                crossed >= 1,
            );
        }
        if gate_demo {
            let not_ready: Vec<String> = (gate.destinations().destinations.iter())
                .zip(gate.ready())
                .filter_map(|(d, r)| match r {
                    solvane_game::gate::Ready::No(why) => Some(format!("{}: {why}", d.id)),
                    _ => None,
                })
                .collect();
            if now > 20.0 {
                world.check(
                    "the Gate is on the game master's bar",
                    slot_ids.iter().any(|s| s == "gm_gate"),
                );
                world.check(
                    "every destination of the Gate was worked out",
                    gate.waiting() == 0,
                );
                world.check(
                    "every destination of the Gate is ready",
                    not_ready.is_empty(),
                );
            }
            world.report("gate_waiting", gate.waiting());
            world.report("gate_not_ready", not_ready.join("; "));
        }
        world.report("portal_step", portal_step);
        Ok(())
    }

    /// Loot, trading, player trades, the bank and services.
    fn loot_and_trade(
        &mut self,
        world: &mut World,
        frame: &Frame,
        events_out: &mut EventsOut,
        clicks_out: &mut ClicksOut,
    ) -> EngineResult<LootAndTradeOut> {
        let PlayLoop {
            ref mut character,
            ref mut combat_hud,
            companion,
            ref mut host,
            ref mut inv_ui,
            ref mut is_banker,
            ref mut loot_click,
            ref mut quest_book,
            ref mut quest_ui,
            rules,
            ref mut service_ui,
            ref mut session,
            ref mut talk_near,
            ref mut trade_ui,
            who,
            ref mut wonders,
            ref mut wonders_ui,
            ..
        } = *self;
        let EventsOut {
            guiding,
            ref mut guide,
            ..
        } = *events_out;
        let ClicksOut { clicked_corpse, .. } = *clicks_out;
        // Loot: a click on a body (`clicked_corpse`, from the world pick) opens its loot
        // window, and bodies with loot for this player glint.
        if let Some(unit) = clicked_corpse {
            if let Clicked::Said(line) = loot_click.corpse(&host, who, unit) {
                combat_hud.say(line, view::Tone::Quiet.style());
            }
        }
        loot_click.tick(&host, who);
        loot_click.glints(world, &host, who)?;
        world.report("loot glints", loot_click.glinting());
        if host.player(who).is_some() {
            if guiding {
                let news = inv_ui.news(host, who, frame.time);
                guide.rune |= news.rune;
                guide.scroll |= news.scroll;
                guide.upgrade |= news.upgrade;
            }
            for i in inv_ui.draw(frame, host, who, loot_click.open()) {
                if let Some(c) = character.as_mut().filter(|_| guiding) {
                    solvane_game::field_guide::FieldGuide::action(&mut c.guide, &i);
                }
                session.act(host, who, i);
            }
            if inv_ui.loot_closed {
                loot_click.close();
            }
        }
        inv_ui.loot_toasts(frame, &loot_click.toasts(frame.time));
        // The trading window: shut when its vendor is out of reach (or the
        // player died); otherwise their table laid out and drawn.
        let talking =
            quest_ui.talking_to().is_some() && quest_ui.talking_to() == talk_near.as_deref();
        let vendor_near = (talk_near.as_deref())
            .filter(|id| quest_book.person(id).is_some_and(|p| p.trade.is_some()))
            .filter(|_| !talking)
            .map(str::to_string);
        // A trade with another player: the asking card, or the open table
        // (which shuts a vendor's window and the bags).
        let exchange = item_view::exchange(&host, who);
        if let Some(xv) = &exchange {
            if xv.open {
                trade_ui.close();
                inv_ui.open = false;
            }
            world.report("exchange open", xv.open);
            for i in trade_ui.draw_exchange(frame, xv) {
                session.act(host, who, i);
            }
        }
        let exchanging = exchange.as_ref().is_some_and(|x| x.open);
        if let Some(v) = trade_ui.open().map(str::to_string) {
            if let Err(why) = host.counter(who, &v) {
                trade_ui.close();
                combat_hud.say(why, view::Tone::Quiet.style());
                if talk_near.as_deref() == Some(&v) && quest_book.has_talk(&v) {
                    session.act(host, who, Intent::converse(&v, None));
                }
            } else {
                host.stall(&v);
                if let Some(tv) = item_view::trade(&host, who, &v) {
                    world.report("trade wares", tv.wares.len());
                    for i in trade_ui.draw(frame, &tv) {
                        session.act(host, who, i);
                    }
                }
            }
        } else if let (Some(v), false, None) = (vendor_near.as_deref(), inv_ui.open, &exchange) {
            if let Some(p) = quest_book.person(v) {
                trade_ui.hint(frame, &p.name);
            }
        } else if let (Some(p), None, false) = (
            (talk_near.is_none()
                && host.near_mechanism(who).is_none()
                && field_note(&self.towns, self.reveal.as_ref(), host.player(who)).is_none()
                && !self.pocket_inspect.is_open())
            .then(|| player_near(&host, who))
            .flatten(),
            &exchange,
            inv_ui.open,
        ) {
            if let Some(a) = host.player(p) {
                guide.exchange = !companion;
                trade_ui.exchange_hint(frame, &a.name);
            }
        }
        // A service person's window: shut out of reach (or dead), else their desk.
        let service_near = (talk_near.as_deref())
            .filter(|id| quest_book.person(id).is_some_and(|p| p.serves.is_some()))
            .map(str::to_string);
        // A banker's vaults: shut out of reach, else drawn.
        let banker_near = service_near.clone().filter(|id| is_banker(id));
        let service_near = service_near.filter(|id| !talking && !is_banker(id));
        if let Some(b) = trade_ui.bank_open().map(str::to_string) {
            match (host.bank_counter(who, &b), item_view::bank(&host, who, &b)) {
                (Ok(_), Some(bv)) => {
                    inv_ui.open = false;
                    world.report("bank cells", bv.vault.len());
                    for i in trade_ui.draw_bank(frame, &bv) {
                        session.act(host, who, i);
                    }
                }
                (Err(why), _) => {
                    trade_ui.close_bank();
                    combat_hud.say(why, view::Tone::Quiet.style());
                }
                (Ok(_), None) => trade_ui.close_bank(),
            }
        } else if let (Some(b), false, None) = (banker_near.as_deref(), inv_ui.open, &exchange) {
            if let Some(p) = quest_book.person(b) {
                trade_ui.bank_hint(frame, &p.name);
            }
        }
        if let Some(v) = service_ui.open().map(str::to_string) {
            match host.desk(who, &v) {
                Err(why) => {
                    service_ui.close();
                    combat_hud.say(why, view::Tone::Quiet.style());
                }
                Ok(desk) => {
                    world.report("service offers", desk.offers.len() + desk.passages.len());
                    if let Some(i) = service_ui.draw(frame, &desk) {
                        session.act(host, who, i);
                    }
                }
            }
        } else if let (Some(v), false, None, None) = (
            service_near.as_deref(),
            inv_ui.open,
            &exchange,
            trade_ui.open(),
        ) {
            if let Some(p) = quest_book.person(v) {
                let kind = (p.serves.as_deref()).and_then(|k| rules.service(k).ok());
                service_ui.hint(frame, &p.name, kind.map_or("", |k| k.name.as_str()));
            }
        }
        if let (Some(p), Some(w)) = (host.player(who).filter(|_| !inv_ui.open), wonders.as_ref()) {
            wonders_ui.draw(frame, &w.sites, &p.kit.discovered);
        }
        Ok(LootAndTradeOut {
            talking,
            vendor_near,
            exchanging,
            service_near,
            banker_near,
            exchange,
        })
    }

    fn turn_archive_page(
        world: &mut World,
        towns: &mut solvane_game::towns::NearTowns,
        book: &QuestBook,
        intent: &Intent,
    ) -> EngineResult<()> {
        if let Intent::Converse {
            person,
            keyword: Some(topic),
            ..
        } = intent
        {
            if book.person(person).is_some_and(|p| p.post == "archive") {
                towns.consult_archive(world, topic)?;
            }
        }
        Ok(())
    }

    /// Gravestones, death, quests and the action bars window.
    fn death_and_quests(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        levels_out: &mut LevelsOut,
        move_player_out: &mut MovePlayerOut,
        events_out: &mut EventsOut,
        loot_and_trade_out: &mut LootAndTradeOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut death_ui,
            ref mut gravestones,
            hide_hud,
            ref mut hinges,
            ref mut host,
            ref mut inv_ui,
            ref mut map_ui,
            ref mut pocket_inspect,
            ref mut pocket_world,
            ref mut quest_book,
            ref mut quest_ui,
            ref mut roster,
            ref mut service_ui,
            ref mut session,
            ref mut talk_near,
            ref mut trade_ui,
            who,
            ..
        } = *self;
        let Tick { me, now, .. } = *t;
        let LevelsOut { ref mut keys, .. } = *levels_out;
        let MovePlayerOut { feet, .. } = *move_player_out;
        let EventsOut { ref mut guide, .. } = *events_out;
        let LootAndTradeOut {
            talking,
            ref mut vendor_near,
            exchanging,
            ref mut service_near,
            ref mut banker_near,
            ..
        } = *loot_and_trade_out;
        // Surface leads should not follow a player down into the Underways.
        if events_out.guiding && move_player_out.carved_at.is_none() {
            guide.badge = solvane_game::field_guide::BadgeLead::sample(
                host,
                quest_book,
                who,
                self.cam.yaw,
                talk_near.as_deref(),
            );
        }
        quest_ui.world_signs(
            world,
            host,
            who,
            self.folk.givers(),
            me,
            now,
            &self.prefs.borrow().opts.interface,
            hide_hud,
        )?;
        t.parts.mark(world, "quest signs");
        gravestones.sync(world, &host, who)?;
        if let (Some(check), Some(stream)) = (self.event_check.as_mut(), self.overland.as_mut()) {
            check.step(world, host, who, stream, &mut self.clock_s, frame.dt);
        }
        self.events_show.update(
            world,
            host,
            self.towns.livestock(),
            &mut self.sounds,
            self.clock_s,
            frame.dt,
        )?;
        t.parts.mark(world, "world events");
        self.volcanoes
            .update(world, Some(&mut self.sounds), self.clock_s)?;
        t.parts.mark(world, "volcanoes");
        if let Some(i) = death_ui.draw(frame, &host, who) {
            session.act(host, who, i);
        }
        if !inv_ui.open
            && trade_ui.open().is_none()
            && trade_ui.bank_open().is_none()
            && service_ui.open().is_none()
            && !exchanging
            && host.player(who).is_some()
        {
            let speak_near = talk_near
                .as_deref()
                .filter(|id| roster.at(id).is_none())
                .filter(|_| {
                    (vendor_near.is_none() && service_near.is_none() && banker_near.is_none())
                        || talking
                });
            for i in quest_ui.draw(frame, &quest_book, &host, who, speak_near) {
                Self::turn_archive_page(world, &mut self.towns, quest_book, &i)?;
                session.act(host, who, i);
            }
            // The dead reach for nothing: the only thing to do is on the defeat window.
            let alive = host.player(who).is_some_and(|p| p.dead_since.is_none());
            if alive && !map_ui.open && !quest_ui.open() && !hide_hud {
                let inspect_near = field_note(&self.towns, self.reveal.as_ref(), host.player(who))
                    .or_else(|| {
                        pocket_world
                            .as_ref()
                            .and_then(|pw| pw.inspect_near([feet.x, feet.z]))
                    });
                let hint = talk_near
                    .is_none()
                    .then(|| {
                        hinges
                            .request(world, me, feet, None)
                            .map(|_| "Open door")
                            .or_else(|| host.mechanism_hint(who))
                    })
                    .flatten();
                if let Some(i) = talk_near.as_deref().and_then(|id| roster.at(id)) {
                    trade_ui.action_hint(frame, keys.get(Action::Talk).as_str(), &roster.hint(i));
                } else if let Some(action) = hint {
                    guide.mechanism = true;
                    trade_ui.action_hint(frame, keys.get(Action::Talk).as_str(), action);
                }
                let npc_near = talk_near.is_some() || hint.is_some();
                if !npc_near && inspect_near.is_none() && !self.doorways.travelling() {
                    if let Some(text) = host.embassy_hint(who, self.folk.spec()) {
                        trade_ui.action_hint(frame, "Walk through to", &text);
                    }
                }
                pocket_inspect.draw(frame, inspect_near, npc_near, keys.get(Action::Talk));
            }
        }
        self.action_windows(world, frame, keys, now);
        Ok(())
    }

    fn action_windows(&mut self, world: &mut World, frame: &Frame, keys: &Keys, now: f32) {
        let PlayLoop {
            aug_demo,
            mut aug_demo_from,
            ref mut aug_demo_rune,
            mut aug_demo_set,
            ref mut aug_ui,
            mut bar_shown,
            ref mut bar_ui,
            bars_demo,
            mut bars_demo_from,
            ref mut combat_hud,
            ref mut host,
            ref mut inv_ui,
            ref mut kit,
            rules,
            ref mut session,
            who,
            ..
        } = *self;
        // A rune clicked in the bags: the augment book opens on it.
        if let Some(at) = inv_ui.rune_clicked.take() {
            let pick =
                (host.inventory(who).and_then(|inv| inv.get(at))).and_then(|s| match &s.thing {
                    solvane_rules::inventory::Thing::Goods(g) => rules.rune_pick(g),
                    _ => None,
                });
            if let Some(pick) = pick {
                inv_ui.open = false;
                aug_ui.open_on_rune(pick);
            }
        }
        if let Some(p) = host.player(who).filter(|_| !inv_ui.open) {
            let t = host.time_s();
            let runes = solvane_game::augment_ui::carried_runes(rules, &p.inventory);
            let v = solvane_game::augment_ui::BookView {
                class: &p.inventory.owner.class,
                level: p.kit.level,
                picks: &p.kit.augments,
                runes: &runes,
                busy: (p.respec.as_ref())
                    .map(|r| (r.ability.as_str(), (r.done_at - t).max(0.0), r.seconds)),
                fighting: host.fight().unit(p.unit).engaged(),
                sheet: Some(host.fight().unit(p.unit).sheet()),
            };
            let mut intents = aug_ui.draw(frame, &v);
            if !aug_ui.open {
                let sheet = host.fight().unit(p.unit).sheet();
                let icons: Vec<Option<String>> = (sheet.abilities.iter())
                    .map(|a| combat_hud.icon(&kit.class, &a.id))
                    .collect();
                let slot_keys: Vec<&str> = keys.abilities().iter().map(|k| k.as_str()).collect();
                let bv = solvane_game::bar_ui::BarView {
                    rules: host.rules(),
                    level: sheet.level,
                    abilities: &sheet.abilities,
                    icons: &icons,
                    bars: &p.kit.bars,
                    fighting: v.fighting,
                    key: keys.get(Action::ActionBars).as_str(),
                    slot_keys: &slot_keys,
                };
                if bars_demo {
                    let from = *bars_demo_from.get_or_insert(now);
                    intents.extend(bar_ui.demo(now - from, &bv, now));
                    if now - from > 3.5 {
                        world.check(
                            "the demo's last ability is on bar I's last slot",
                            bv.bars.get(0, bars::SLOTS - 1)
                                == sheet.abilities.last().map(|a| a.id.as_str()),
                        );
                    }
                    if (4.0..6.0).contains(&(now - from)) {
                        bar_shown = bar_ui.edit_bar;
                    }
                }
                intents.extend(bar_ui.draw(frame, &bv));
            }
            if aug_demo {
                let from = *aug_demo_from.get_or_insert(now);
                let first = abilities_first(rules, v.class);
                // Priced augments are runes (0.495): a Searing rune goes
                // into the bags, and the book sets it into the first ability.
                let rune = v.runes.iter().find_map(|(g, _)| {
                    (rules.rune_augment(g).is_some_and(|d| d.id == "searing")).then(|| g.id.clone())
                });
                if rune.is_none() && now - from < 1.5 {
                    intents.push(Intent::Cheat(Cheat::Rune("searing".into())));
                }
                if now - from > 1.9 {
                    world.check(
                        "the demo's Searing rune is in the bags by 2 s",
                        rune.is_some() || aug_demo_set,
                    );
                }
                let pick = rune.or_else(|| aug_demo_rune.clone()).unwrap_or_default();
                *aug_demo_rune = Some(pick.clone());
                intents.extend(aug_ui.demo(now - from, &first, &pick));
                aug_demo_set |= v.busy.is_some();
                world.check(
                    "the augment change started by 8 s",
                    aug_demo_set || now - from < 8.0,
                );
                if now - from > 7.2 {
                    world.check(
                        "the demo's pet window shows the Earth Elemental's stats and attacks",
                        aug_ui
                            .pet_shown()
                            .is_some_and(|p| !p.stats.is_empty() && !p.attacks.is_empty()),
                    );
                }
            }
            for i in intents {
                session.act(host, who, i);
            }
        }
        self.aug_demo_from = aug_demo_from;
        self.aug_demo_set = aug_demo_set;
        self.bar_shown = bar_shown;
        self.bars_demo_from = bars_demo_from;
    }

    /// The field guide's progress.
    fn field_guide(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        intents_out: &mut IntentsOut,
        levels_out: &mut LevelsOut,
        report_motion_out: &mut ReportMotionOut,
        events_out: &mut EventsOut,
        loot_and_trade_out: &mut LootAndTradeOut,
        floor: Option<&solvane_game::world_map::Floor>,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut aug_ui,
            ref mut bar_ui,
            ref mut belt_lantern,
            ref mut character,
            ref mut cheat_ui,
            companion,
            ref mut field_guide,
            ref mut gate_spells,
            ref mut host,
            in_process,
            ref mut inv_ui,
            ref mut loot_click,
            ref mut map_ui,
            ref mut menu_skin,
            paused,
            ref mut portal_menu,
            ref mut portal_spells,
            ref mut prefs,
            ref mut quest_book,
            ref mut quest_ui,
            ref mut roster,
            rules,
            ref mut service_ui,
            ref mut slot_ids,
            ref mut talk_near,
            ref mut trade_ui,
            who,
            ref mut wonders_ui,
            ..
        } = *self;
        let Tick { ref mut parts, .. } = *t;
        let IntentsOut {
            party, chatting, ..
        } = *intents_out;
        let LevelsOut {
            ref mut keys,
            look_speed,
            ..
        } = *levels_out;
        let ReportMotionOut { state, .. } = *report_motion_out;
        let EventsOut {
            guiding,
            ref mut guide,
            ..
        } = *events_out;
        let LootAndTradeOut {
            ref mut vendor_near,
            ref mut exchange,
            ref mut service_near,
            ref mut banker_near,
            ..
        } = *loot_and_trade_out;
        // The guide only observes the existing local views. Its progress goes
        // into the same character snapshot as autosave, exit and guest leave.
        if let (Some(c), Some(p)) = (character.as_mut().filter(|_| guiding), host.player(who)) {
            let (dx, dy) = frame.input.look_delta(look_speed);
            guide.level = p.kit.level;
            guide.dead = p.dead_since.is_some();
            guide.fighting = host.fight().unit(p.unit).engaged();
            guide.swimming = state.swimming;
            guide.climbing = state.climbing;
            guide.moving = p.speed_mps > 0.3 && (p.forward != 0. || p.right != 0. || p.auto_run);
            guide.looking = !paused
                && (dx != 0. || dy != 0.)
                && (frame.input.mouse_down(MouseButton::Left)
                    || frame.input.mouse_down(MouseButton::Right));
            guide.lantern = belt_lantern.lit();
            guide.near = talk_near
                .as_deref()
                .is_some_and(|id| roster.at(id).is_none())
                && service_near.is_none()
                && banker_near.is_none();
            guide.vendor = vendor_near.is_some();
            guide.bank = banker_near.is_some();
            guide.inn = service_near
                .as_deref()
                .and_then(|id| quest_book.person(id))
                .is_some_and(|person| person.serves.as_deref() == Some("innkeeper"));
            guide.party = party;
            guide.local_party = companion;
            guide.can_recruit = in_process && !party && p.kit.level > 1;
            guide.chatting = chatting;
            guide.loot = loot_click.glinting() > 0;
            guide.loot_open = loot_click.open().is_some();
            guide.map = map_ui.open;
            guide.journal = quest_ui.journal;
            guide.tracker_end = quest_ui.tracker_end;
            guide.factions = quest_ui.showing_factions();
            guide.talking = quest_ui.talking_to().is_some();
            guide.trading = trade_ui.open().is_some();
            guide.banking = trade_ui.bank_open().is_some();
            guide.bars = bar_ui.open;
            guide.augments = aug_ui.open;
            guide.wonders = wonders_ui.open;
            guide.settings = prefs.borrow().ui.open;
            guide.tips_off = !prefs.borrow().opts.interface.onboarding_tips;
            guide.portal = !p.kit.attuned.is_empty()
                && slot_ids
                    .iter()
                    .any(|id| portal_spells.contains(id) && !gate_spells.contains(id));
            guide.grave = p.kit.gravestone.is_some();
            guide.quests = !p.kit.quests.active.is_empty() || !p.kit.quests.done.is_empty();
            guide.train = !p.kit.untrained.is_empty();
            guide.discovered = !p.kit.discovered.is_empty();
            guide.blocked = !self.ability_dialog.ready_for_guide()
                || paused
                || chatting
                || inv_ui.open
                || guide.loot_open
                || guide.map
                || guide.bars
                || guide.augments
                || guide.wonders
                || guide.trading
                || guide.banking
                || quest_ui.open()
                || cheat_ui.open
                || exchange.is_some()
                || service_ui.open().is_some()
                || portal_menu.is_some()
                || frame.ui.windows_open() > usize::from(field_guide.reviewing());
            field_guide.draw(
                frame,
                &menu_skin,
                &mut c.guide,
                &guide,
                &keys,
                rules,
                &p.kit.class,
                &mut prefs.borrow_mut(),
            );
            // Ordinary HUD for every playing character, independent of tip preferences.
            if !guide.blocked && !guide.dead && !field_guide.reviewing() {
                let compass = solvane_game::quest_ui::Compass {
                    host,
                    floor,
                    givers: self.folk.givers(),
                    feet: p.feet,
                    yaw: self.cam.yaw,
                };
                quest_ui.draw_tracker(frame, quest_book, &p.kit.quests, &compass, guide.tracker);
            }
        }
        parts.mark(world, "screens: loot, trade, death");
        Ok(())
    }

    /// The ability dialog: opened by a right click on an ability (the
    /// hotbar, the action bars, the augment book, a hall master's (i)), by
    /// an ability learned, and for a new character once for each of its
    /// abilities; its pane shows the dojo, where a copy of the player uses
    /// the ability again and again.
    fn ability_dialog(
        &mut self,
        world: &mut World,
        frame: &Frame,
        keys: &Keys,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut ability_dialog,
            ref mut aug_ui,
            ref mut bar_ui,
            ref character,
            ref mut combat_hud,
            ref mut creature_models,
            demo,
            ref mut dojo,
            drawn_scale,
            ref face_weights,
            front_demo,
            height_m,
            hide_hud,
            ref mut host,
            ref mut menu_skin,
            played_s,
            ref rig,
            rules,
            ref mut service_ui,
            ref mut spell_fx,
            ref wardrobe,
            who,
            ..
        } = *self;
        if let Some((id, old, draft)) = aug_ui.preview.take() {
            ability_dialog.preview(id, old, draft);
        }
        for ask in [bar_ui.ask.take(), aug_ui.ask.take(), service_ui.ask.take()]
            .into_iter()
            .flatten()
        {
            ability_dialog.request(ask);
        }
        let Some(p) = host.player(who) else {
            return Ok(());
        };
        let sheet = host.fight().unit(p.unit).sheet();
        // Learned ones open by themselves only in real play (not in the demos).
        if character.is_some() && !demo && !front_demo && !hide_hud {
            let ids: Vec<String> = sheet.abilities.iter().map(|a| a.id.clone()).collect();
            // An ability just learned at a trainer: its window closes, so the
            // dialog does not stand over it (Arnd, 2026-12-20).
            if ability_dialog.knows(&ids, played_s < 5.0) > 0 {
                service_ui.close();
            }
        }
        let class = p.kit.class.clone();
        let level = p.kit.level;
        ability_dialog.next(|id| {
            let ab = (sheet
                .abilities
                .iter()
                .find(|a| a.id == id)
                .map(|a| a.as_ref()))
            .or_else(|| {
                rules
                    .class(&class)
                    .ok()?
                    .abilities
                    .iter()
                    .find(|a| a.id == id)
            })?;
            Some(solvane_game::ability_dialog::Shown {
                id: id.to_string(),
                details: solvane_game::spell_text::ability_details(rules, ab, Some(sheet)),
                icon: combat_hud.icon(&class, id),
                level,
                class: class.clone(),
            })
        });
        let Some(id) = ability_dialog.showing().map(str::to_string) else {
            if dojo.showing().is_some() {
                dojo.hide(world, rules)?;
            }
            return Ok(());
        };
        let ui = frame.ui.skin(menu_skin, frame.time).design_height(900.0);
        let size = ui.size();
        let (_, pane) = solvane_game::ability_dialog::AbilityDialog::layout(size);
        let shares = [
            pane.min.x / size.x,
            pane.min.y / size.y,
            pane.width() / size.x,
            pane.height() / size.y,
        ];
        let avatar = p.clone();
        // The copy wears the player's own drawn body, dressed as it is now
        // (Arnd, 2026-12-21: copied over, not made again and dressed late).
        // Under an illusion the drawn body is the other people's: made anew.
        let disguised = avatar.disguise(rules).is_some();
        let body = || {
            (!disguised).then(|| solvane_game::remote::BodyCopy {
                rig: rig.copy(),
                wardrobe: wardrobe.as_ref().map(|w| w.share()),
                dressed: wardrobe
                    .as_ref()
                    .and_then(|w| w.dressed())
                    .unwrap_or_else(|| rig.model.clone()),
                scale: drawn_scale,
                face: face_weights.clone(),
                height_m,
            })
        };
        let (marks, status) = match dojo.show(world, rules, spell_fx, &avatar, &id, body) {
            Ok(()) => {
                let marks = dojo.frame(
                    world,
                    rules,
                    creature_models,
                    shares,
                    (size.x, size.y),
                    frame.dt,
                )?;
                let status = match dojo.rounds() {
                    (_, Some(why)) => format!("The ability was refused: {why}"),
                    (0, None) => "Your copy steps up to the post...".to_string(),
                    (1, None) => "Used once, and again after a breath".to_string(),
                    (n, None) => format!("Used {n} times, and again after a breath"),
                };
                (marks, status)
            }
            Err(e) => (vec![], format!("The dojo cannot show this ability: {e}")),
        };
        let out = ability_dialog.draw(
            &ui,
            rules,
            &status,
            &marks,
            dojo,
            &frame.input,
            keys,
            &p.kit.bars.slots[self.bar_shown],
        );
        if out.pane.is_none() && ability_dialog.showing().is_none() {
            dojo.hide(world, rules)?;
        }
        world.report("ability_dialog", id);
        world.report("ability_dialog_rounds", dojo.rounds().0);
        Ok(())
    }

    /// `SOLVANE_DEMO=newcomer`: the script's intents, and its pictures.
    fn newcomer(&mut self, world: &mut World, t: &mut Tick) {
        let Some(c) = self.newcomer.as_mut() else {
            return;
        };
        let (host, who) = (&mut self.host, self.who);
        for i in c.step(
            host,
            who,
            &self.folk,
            &mut self.quest_ui,
            &mut self.ability_dialog,
            t.now,
        ) {
            self.session.act(host, who, i);
        }
        if let Some(path) = c.picture() {
            world.take_screenshot(Screenshot::new(path).in_background());
        }
        c.check(world);
        if c.done() {
            world.request_exit();
        }
    }

    /// `SOLVANE_DEMO=dialog`: each ability in turn, a picture of each, the
    /// run ends with a check that the dojo used every one.
    fn dialog_demo(&mut self, world: &mut World, t: &mut Tick) -> EngineResult<()> {
        let PlayLoop {
            ref mut ability_dialog,
            ref mut dialog_demo,
            ref dojo,
            ..
        } = *self;
        let Some(d) = dialog_demo else { return Ok(()) };
        let step = d.step(t.now, ability_dialog, dojo.rounds().0);
        if let Some(path) = step.shot {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)
                    .map_err(|e| EngineError::InvalidValue(format!("{}: {e}", dir.display())))?;
            }
            world.take_screenshot(Screenshot::new(&path).in_background());
        }
        let seen: Vec<String> = d.seen.iter().map(|(a, n)| format!("{a} {n}")).collect();
        world.report("dialog_demo_seen", seen.join(", "));
        if step.finished {
            world.check(
                "the dojo used every ability of the dialog demo",
                d.seen.len() == d.abilities.len() && d.seen.iter().all(|(_, n)| *n > 0),
            );
            world.request_exit();
        }
        Ok(())
    }

    /// The top bar of window buttons.
    fn top_bar(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        levels_out: &mut LevelsOut,
        move_player_out: &mut MovePlayerOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut aug_ui,
            bar_shown,
            ref mut bar_ui,
            ref mut character,
            ref mut gate_spells,
            ref mut inv_ui,
            landscape,
            ref mut map_ui,
            ref mut menu_skin,
            mut paused,
            ref mut portal_menu,
            ref mut prefs,
            ref mut quest_ui,
            mut settings_from_bar,
            ref mut slot_ids,
            ref mut top_bar,
            ref mut wonders_ui,
            ..
        } = *self;
        let Tick { now, .. } = *t;
        let LevelsOut { ref mut keys, .. } = *levels_out;
        let MovePlayerOut { feet, .. } = *move_player_out;
        // The top bar over the HUD and the windows: a button per window, lit
        // while it is open. A click opens that window (and shuts the others)
        // or shuts it again.
        {
            let gate_id = slot_ids
                .iter()
                .find(|id| gate_spells.contains(*id))
                .cloned();
            let settings_open = prefs.borrow().ui.open;
            let mut shown = vec![
                (Window::Inventory, inv_ui.open),
                (Window::Journal, quest_ui.journal),
                (Window::Wonders, wonders_ui.open),
                (Window::Map, map_ui.open),
                (Window::Augments, aug_ui.open),
                (Window::ActionBars, bar_ui.open),
            ];
            if character.is_some() {
                shown.push((Window::Settings, paused && settings_open));
            }
            if gate_id.is_some() {
                let open = portal_menu
                    .as_ref()
                    .is_some_and(|p| gate_spells.contains(p));
                shown.push((Window::Gate, open));
            }
            if character.is_some() {
                shown.push((Window::Menu, paused && !settings_open));
            }
            if let Some(w) = (!landscape)
                .then(|| top_bar.draw(frame, &menu_skin, &keys, &shown))
                .flatten()
            {
                let was_open = shown.iter().any(|(s, open)| *s == w && *open);
                inv_ui.open = false;
                quest_ui.journal = false;
                wonders_ui.open = false;
                map_ui.set_open(false, now, [feet.x, feet.z]);
                aug_ui.set_open(false);
                bar_ui.open = false;
                if portal_menu
                    .as_ref()
                    .is_some_and(|p| gate_spells.contains(p))
                {
                    *portal_menu = None;
                }
                prefs.borrow_mut().ui.open = false;
                paused = false;
                settings_from_bar = false;
                if !was_open {
                    match w {
                        Window::Inventory => inv_ui.open = true,
                        Window::Journal => quest_ui.journal = true,
                        Window::Wonders => wonders_ui.open = true,
                        Window::Map => map_ui.set_open(true, now, [feet.x, feet.z]),
                        Window::Augments => aug_ui.set_open(true),
                        Window::ActionBars => bar_ui.toggle(bar_shown),
                        Window::Settings => {
                            paused = true;
                            settings_from_bar = true;
                            prefs.borrow_mut().ui.show();
                        }
                        Window::Gate => *portal_menu = gate_id,
                        Window::Menu => paused = true,
                    }
                }
            }
            world.report("top_bar_buttons", shown.len());
        }
        self.paused = paused;
        self.settings_from_bar = settings_from_bar;
        Ok(())
    }

    /// The cheat menu (Ctrl+Shift+F12).
    fn cheat_menu(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        levels_out: &mut LevelsOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut charting,
            mut cheat_gate,
            ref mut cheat_stats,
            ref mut cheat_ui,
            mut clock_s,
            ref mut combat_hud,
            ref mut continent,
            mut guest_aggro_off,
            mut guest_god,
            ref mut host,
            ref mut library,
            ref mut menu_skin,
            rules,
            ref mut session,
            ref mut weather_sys,
            who,
            ..
        } = *self;
        let Tick {
            now, ref mut parts, ..
        } = *t;
        let LevelsOut { ref mut keys, .. } = *levels_out;
        // The cheat menu (Ctrl+Shift+F12): drawn over everything, carried
        // out here; rule changes go to the host as intents.
        if cheat_ui.open || cheat_ui.stats {
            // The numbers, twice a second (the census walks the world).
            if now - cheat_stats.0 >= 0.5 || now < cheat_stats.0 {
                *cheat_stats = (now, solvane_game::cheat_ui::stats_lines(world, frame));
            }
        }
        // (Not over the open menu: its Logs page has the same numbers.)
        if cheat_ui.stats && !cheat_ui.open {
            for l in &cheat_stats.1 {
                frame
                    .ui
                    .text_styled(Anchor::Right, l.as_str(), 13.0, rgb(230, 230, 230));
            }
        }
        if cheat_ui.open {
            cheat_ui.watch_event(self.overland.as_mut(), &rules.events);
            let me_now = host.player(who);
            let my_unit = me_now.map(|p| p.unit);
            let target = my_unit
                .and_then(|u| host.fight().unit(u).target())
                .filter(|t| host.fight().unit(*t).alive())
                .map(|t| host.unit_name(t).to_string());
            let gate_key = top_bar::key_name(keys.get(Action::Gate));
            let (hour, _) = SkyClock::sky_of(&rules.world, clock_s);
            let v = CheatView {
                gate: &self.gate,
                gm: me_now.is_some_and(|p| p.kit.gm),
                aggro_off: guest_aggro_off || my_unit.is_some_and(|u| host.fight().aggro_off(u)),
                god: guest_god || my_unit.is_some_and(|u| host.fight().unhurt(u)),
                level: me_now.map_or(1, |p| p.kit.level),
                level_cap: rules.progression.level_cap,
                target,
                clock: SkyClock::label(&rules.world, clock_s),
                hour,
                weather: weather_sys.override_kind(),
                feet: me_now.map_or([0.0; 3], |p| p.feet),
                messages: &combat_hud.log,
                stats: &cheat_stats.1,
                library: &library,
                gate_key: &gate_key,
                owns_world: !matches!(session, Session::Guest(_)),
            };
            let pick = cheat_ui.draw(frame, &menu_skin, now, &v);
            let gm_on = v.gm;
            let yaw = me_now.map_or(0.0, |p| p.yaw_deg);
            match pick {
                Some(CheatPick::Cheat(c)) => {
                    if let Cheat::PutAt { .. } = c {
                        // A named jump faces the entrance even after orbiting the camera.
                        self.cam.orbit = 0.0;
                    }
                    if session.guest() {
                        match c {
                            Cheat::AggroOff(on) => guest_aggro_off = on,
                            Cheat::God(on) => guest_god = on,
                            _ => {}
                        }
                    }
                    session.act(host, who, Intent::Cheat(c))
                }
                Some(CheatPick::Gm(on)) => {
                    session.act(host, who, Intent::Gm(on));
                    cheat_ui.said =
                        format!("GM powers on the bar: {}", if on { "on" } else { "off" });
                }
                Some(CheatPick::Gate) => {
                    if !gm_on {
                        session.act(host, who, Intent::Gm(true));
                    }
                    cheat_gate = true;
                    cheat_ui.open = false;
                }
                Some(CheatPick::Windstride) => {
                    if !gm_on {
                        session.act(host, who, Intent::Gm(true));
                    }
                    session.act(host, who, Intent::UseAbility("gm_windstride".into()));
                    cheat_ui.said = "Windstride".into();
                }
                Some(CheatPick::Hour(h)) => {
                    let day = (clock_s / rules.world.clock.day_s).floor().max(0.0) as u64;
                    clock_s = rules.world.world_s_at(day, h as f64);
                    cheat_ui.said =
                        format!("The time is {}", SkyClock::label(&rules.world, clock_s));
                }
                Some(CheatPick::HourLater) => {
                    clock_s = SkyClock::hour_later(&rules.world, clock_s);
                    cheat_ui.said =
                        format!("The time is {}", SkyClock::label(&rules.world, clock_s));
                }
                Some(CheatPick::Event(kind)) => {
                    cheat_ui.call_event(self.overland.as_mut(), kind, &rules.events);
                }
                Some(CheatPick::Weather(w)) => {
                    weather_sys.set_override(w);
                    cheat_ui.said =
                        format!("Weather: {}", w.map_or("the regions' own", |w| w.as_str()));
                }
                Some(CheatPick::Teleport { x, z }) => {
                    let b = continent.map.bounds;
                    if x < b[0] || z < b[1] || x > b[2] || z > b[3] {
                        cheat_ui.said = format!("{x:.0}, {z:.0} is off the map");
                    } else {
                        let feet = [x, continent.height(x, z), z];
                        session.act(
                            host,
                            who,
                            Intent::Cheat(Cheat::PutAt { feet, yaw_deg: yaw }),
                        );
                        // The body waits there until the land is built (arrival.rs).
                        cheat_ui.said =
                            format!("To {x:.0}, {z:.0}: you stand once the land there is built");
                    }
                }
                Some(CheatPick::RevealMap) => {
                    charting.reveal_all();
                    cheat_ui.said = "The whole map is charted".into();
                }
                Some(CheatPick::Stats(on)) => {
                    cheat_ui.said = format!("Stats overlay: {}", if on { "on" } else { "off" });
                }
                None => {}
            }
        }
        parts.mark(world, "screens: top bar and cheats");
        self.cheat_gate = cheat_gate;
        self.clock_s = clock_s;
        self.guest_aggro_off = guest_aggro_off;
        self.guest_god = guest_god;
        Ok(())
    }

    /// The scripted demos' steps.
    fn demo_steps(&mut self, world: &mut World, t: &mut Tick) -> EngineResult<()> {
        let PlayLoop {
            ref mut bot,
            demo,
            ref mut face,
            ref mut folk,
            ref mut host,
            ref mut hud_check,
            hud_demo,
            ref mut in_hand,
            ref mut inv_ui,
            ref mut items_check,
            items_demo,
            ref mut loot_click,
            ref mut quest_check,
            quest_demo,
            ref mut quest_ui,
            ref mut service_ui,
            ref mut services_check,
            services_demo,
            ref mut session,
            ref mut slot_ids,
            ref mut trade_check,
            trade_demo,
            ref mut trade_ui,
            who,
            ..
        } = *self;
        let Tick {
            now, ref mut parts, ..
        } = *t;
        if quest_demo {
            for i in quest_check.step(host, who, &folk, quest_ui, now) {
                session.act(host, who, i);
            }
            quest_check.check(world, now);
        }
        if trade_demo {
            for i in trade_check.step(world, host, who, &folk, trade_ui, now) {
                session.act(host, who, i);
            }
            trade_check.check(world, now);
        }
        if services_demo {
            for i in services_check.step(world, host, who, &folk, service_ui, trade_ui, now) {
                session.act(host, who, i);
            }
            services_check.check(world, now);
        }
        let mut bot_done = bot.phase() == solvane_game::bot::FightPhase::Done;
        if hud_demo {
            for i in hud_check.step(host, who, &slot_ids, now) {
                session.act(host, who, i);
            }
            hud_check.check(world, &host, who, now);
        }
        if items_demo {
            let (intents, done) = items_check.hunt(host, who, now);
            for i in intents {
                session.act(host, who, i);
            }
            bot_done = done;
        }
        if demo {
            for i in items_check.demo(&host, who, inv_ui, bot_done, loot_click.corpse_open(), now) {
                session.act(host, who, i);
            }
        }
        if world.is_verifying() || demo {
            world.report("face morphs", face.has_faces());
            items_check.check(
                world,
                &host,
                who,
                in_hand.as_ref().map_or(0, Held::count),
                demo && bot_done,
            );
        }
        parts.mark(world, "test runs (demos)");
        Ok(())
    }

    /// The camera of a `SOLVANE_TOUR` this second of the session (eye,
    /// focus), while the tour holds the view.
    fn tour_view(
        tour: &[(Vec3, Vec3)],
        veyn_walk: bool,
        session_played_s: f64,
    ) -> Option<(Vec3, Vec3)> {
        if tour.is_empty() || (veyn_walk && session_played_s >= tour.len() as f64) {
            return None;
        }
        Some(tour[(session_played_s as usize).min(tour.len() - 1)])
    }

    /// Verify runs and demos: values and checks.
    fn verify_reports(
        &mut self,
        world: &mut World,
        t: &mut Tick,
        move_player_out: &mut MovePlayerOut,
        report_motion_out: &mut ReportMotionOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            arrived,
            ref mut bot,
            camp_eye_away,
            clicks_right,
            clicks_tried,
            ref mut combat_hud,
            ref mut continent,
            coop_demo,
            ref mut creature_models,
            demo,
            mut done_at,
            ref mut dungeon_looks,
            fight_s,
            friend_seen,
            friends_joined,
            guest_demo,
            hits_seen,
            ref mut host,
            in_process,
            kills,
            mut land_gap_told,
            mut last_feet,
            levels_gained,
            ref mut map_towns,
            ref mut mob_bodies,
            mut mob_gap_told,
            ref mut mob_states_seen,
            most_looking,
            mut moved_m,
            my_unit,
            ref mut numbers,
            numbers_seen,
            mut other_drawn,
            ref mut others,
            ref mut peer,
            player_died,
            player_kills,
            ref mut rifts,
            ref mut rig,
            rules,
            shot_cat,
            ref mut shot_herd,
            ref mut sounds,
            ref mut spell_fx,
            ref mut states_seen,
            steps,
            mut was_airborne,
            who,
            ..
        } = *self;
        let Tick { me, now, .. } = *t;
        let MovePlayerOut {
            feet, carved_at, ..
        } = *move_player_out;
        let ReportMotionOut {
            state,
            speed,
            in_fight,
            ..
        } = *report_motion_out;
        let carved = carved_at.map(|i| (&continent.dungeons[i], &dungeon_looks[i]));
        if world.is_verifying() || demo {
            // Self-checks for verify runs.
            Self::verify_motion(
                world,
                continent,
                feet,
                shot_herd,
                &shot_cat,
                camp_eye_away,
                &carved,
                &mut land_gap_told,
                &mut last_feet,
                &mut moved_m,
                &mut was_airborne,
                &state,
                me,
                states_seen,
                mob_bodies,
                creature_models,
                map_towns,
                &mut mob_gap_told,
                host,
            )?;
            if bot.phase() == solvane_game::bot::FightPhase::Done {
                done_at.get_or_insert(now);
            }
            // A second after the bot is done, when the last blow has been shown.
            if demo && done_at.is_some_and(|t| now > t + 1.0) {
                world.check("the bot walked to the camp (40 m or more)", moved_m > 40.0);
                world.check("a jump left the ground", was_airborne);
                world.check(
                    "walking and running play their clips",
                    states_seen.contains("run") && states_seen.contains("walk"),
                );
                world.check("footsteps sound", steps > 10);
                world.check(
                    "the bot pulled with its opener",
                    bot.used.first().map(String::as_str) == bot.opener.as_deref(),
                );
                world.check("the gnoll died", kills >= 1);
                world.check("the player lived", !player_died);
                world.check("blows landed", hits_seen > 5);
                world.check("the fight was heard", sounds.stats.fight > 10);
                world.check("the place has its air", sounds.stats.beds >= 1);
                world.check(
                    "the gnoll attacked and died on screen",
                    mob_states_seen.contains("attack") && mob_states_seen.contains("death"),
                );
                if rig.baked > 0 {
                    world.check("the player swung", states_seen.contains("layer:upper"));
                    world.check("fighters looked at their targets", most_looking >= 1);
                    world.check(
                        "the player fought from a fighting stance",
                        states_seen.contains("ready")
                            || states_seen.contains("fwalk")
                            || states_seen.contains("frun"),
                    );
                }
                world.check("the combat log has lines", combat_hud.log.len() >= 5);
                world.check(
                    "damage numbers rose from the fighters",
                    numbers.shown > 5 && numbers_seen >= 1,
                );
                world.check(
                    "a click on the target picks it",
                    clicks_tried >= 3 && clicks_right * 10 >= clicks_tried * 7,
                );
                world.report("numbers shown", numbers.shown);
                world.report(
                    "clicks on the target",
                    format!("{clicks_right} of {clicks_tried}"),
                );
            }
            Self::verify_party_end(
                world,
                coop_demo,
                in_process,
                guest_demo,
                done_at,
                now,
                &mut other_drawn,
                friends_joined,
                peer,
                &friend_seen,
                host,
                who,
                others,
                feet,
                spell_fx,
                rifts,
                speed,
                moved_m,
                me,
                states_seen,
                mob_states_seen,
                arrived,
                steps,
                bot,
                hits_seen,
                kills,
                rules,
                levels_gained,
                player_kills,
                demo,
                fight_s,
                my_unit,
                most_looking,
                in_fight,
                combat_hud,
            )?;
        }
        self.done_at = done_at;
        self.land_gap_told = land_gap_told;
        self.last_feet = last_feet;
        self.mob_gap_told = mob_gap_told;
        self.moved_m = moved_m;
        self.other_drawn = other_drawn;
        self.was_airborne = was_airborne;
        Ok(())
    }

    /// Verify checks on the player's footing, moves, animation layers and the mobs' bodies.
    fn verify_motion(
        world: &mut World,
        continent: &Arc<Continent>,
        feet: Vec3,
        shot_herd: &Option<(Option<String>, usize)>,
        shot_cat: &Option<(bool, usize)>,
        camp_eye_away: bool,
        carved: &Option<(
            &Arc<solvane_areas::dungeon::Warren>,
            &solvane_game::dungeon::DungeonLooks,
        )>,
        land_gap_told_io: &mut bool,
        last_feet_io: &mut Option<Vec3>,
        moved_m_io: &mut f32,
        was_airborne_io: &mut bool,
        state: &CharacterState,
        me: EntityId,
        states_seen: &mut BTreeSet<String>,
        mob_bodies: &BTreeMap<UnitId, MobBody>,
        creature_models: &CreatureModels,
        map_towns: &Arc<solvane_game::towns::MapTowns>,
        mob_gap_told_io: &mut bool,
        host: &Host,
    ) -> EngineResult<()> {
        let mut land_gap_told = *land_gap_told_io;
        let mut last_feet = *last_feet_io;
        let mut moved_m = *moved_m_io;
        let mut was_airborne = *was_airborne_io;
        let mut mob_gap_told = *mob_gap_told_io;
        let ground = continent.height(feet.x, feet.z);
        // (Not while SOLVANE_HERD, a cat shot or a far camp shot holds the camera
        // far off: the land streams round the camera there, not the player.)
        if shot_herd.is_none() && shot_cat.is_none() && !camp_eye_away {
            // (On it, or under it in a dungeon's air.)
            let on_land = feet.y > ground - 0.6 || carved.is_some();
            if !on_land && !land_gap_told {
                // Where it first went wrong, for the verify report.
                land_gap_told = true;
                world.report(
                    "land_gap_first",
                    format!(
                        "feet {:.1} {:.1} {:.1}, ground {ground:.1}",
                        feet.x, feet.y, feet.z
                    ),
                );
            }
            world.check("the player stays on the land", on_land);
        }
        if let Some(last) = last_feet {
            moved_m += Vec3::new(feet.x - last.x, 0.0, feet.z - last.z).length();
        }
        last_feet = Some(feet);
        was_airborne |= !state.grounded && feet.y > ground + 0.3;
        for layer in [solvane_game::bodies::UPPER, solvane_game::bodies::FLINCH] {
            if world.layer_weight(me, layer)? > 0.5 {
                states_seen.insert(format!("layer:{layer}"));
            }
        }
        if let Some(s) = world.anim_state(me) {
            states_seen.insert(s.to_string());
        }
        for (u, b) in mob_bodies.iter() {
            let p = world.world_transform(b.entity)?.w_axis.truncate();
            // Where the land, a dungeon's floor or the water holds it (the
            // height the mob loop puts it at).
            let tall = creature_models.models[&b.model].height_m;
            let Some(mob) = host.mob(*u) else { continue };
            let want = map_towns.mob_y(mob, p.to_array(), tall);
            let on_land = (p.y - want).abs() < 0.3;
            if !on_land && !mob_gap_told {
                // The first one that went wrong, for the verify report.
                mob_gap_told = true;
                let m = host.mob(*u);
                world.report(
                    "mob_land_gap_first",
                    format!(
                        "{} at {:.1} {:.1} {:.1}, belongs at {want:.1} (land {:.1}, water {:?}), alive {}",
                        m.map_or("?", |m| m.creature.as_str()),
                        p.x,
                        p.y,
                        p.z,
                        continent.height(p.x, p.z),
                        continent.water_level(p.x, p.z),
                        host.fight().unit(*u).alive()
                    ),
                );
            }
            world.check("mobs stand on the land", on_land);
        }
        *land_gap_told_io = land_gap_told;
        *last_feet_io = last_feet;
        *moved_m_io = moved_m;
        *was_airborne_io = was_airborne;
        *mob_gap_told_io = mob_gap_told;
        Ok(())
    }

    /// Co-op and guest demos: the party's checks once the fight is over, and when the host may stop.
    fn verify_party_end(
        world: &mut World,
        coop_demo: bool,
        in_process: bool,
        guest_demo: bool,
        done_at: Option<f32>,
        now: f32,
        other_drawn: &mut bool,
        friends_joined: u32,
        peer: &Option<Peer>,
        friend_seen: &(u32, u32),
        host: &Host,
        who: PlayerId,
        others: &Others,
        feet: Vec3,
        spell_fx: &SpellFx,
        rifts: &Rifts,
        speed: f32,
        moved_m: f32,
        me: EntityId,
        states_seen: &BTreeSet<String>,
        mob_states_seen: &BTreeSet<String>,
        arrived: u32,
        steps: u32,
        bot: &FightBot,
        hits_seen: u32,
        kills: u32,
        rules: &'static Rules,
        levels_gained: u32,
        player_kills: u32,
        demo: bool,
        fight_s: f32,
        my_unit: UnitId,
        most_looking: usize,
        in_fight: bool,
        combat_hud: &CombatHud,
    ) -> EngineResult<()> {
        // With another process as the guest, the host stays a while longer,
        // so the guest's own checks run before its host is gone.
        let linger = if coop_demo && !in_process { 8.0 } else { 1.0 };
        if (coop_demo || guest_demo) && done_at.is_some_and(|t| now > t + linger) {
            // (Seen at any time: a guest in another process may be home again by now.)
            world.check("the other player is drawn", *other_drawn);
            if coop_demo {
                world.check("a friend joined", friends_joined >= 1);
                if in_process {
                    world.check("the friend received the world", matches!(&peer, Some(Peer::Guests(group)) if group.iter().any(|g| g.world().is_mirror())));
                    world.check("the friend saw the blows", friend_seen.0 > 5);
                    world.check("the friend saw the kill", friend_seen.1 >= 1);
                }
            } else {
                world.check(
                    "the guest plays in the host's world",
                    host.is_mirror() && who != PlayerId(0),
                );
            }
            // Loading takes a varying number of frames: a co-op verify run
            // asks for plenty and ends here, once its checks have run.
            if engine::env::verify_run() {
                world.request_exit();
            }
        }
        *other_drawn |= others.count() >= 1;
        world.report("others_drawn", others.count());
        world.report("feet", format!("{:.1} {:.1} {:.1}", feet.x, feet.y, feet.z));
        world.report("spell_effects_played", spell_fx.played);
        world.report("rifts_opened", rifts.opened);
        world.report("rift_open_frames", rifts.open_frames);
        world.report("speed", speed);
        world.report("moved_m", moved_m);
        world.report("anim_state", world.anim_state(me).unwrap_or("").to_string());
        world.report(
            "anim_states_seen",
            states_seen.iter().cloned().collect::<Vec<_>>().join(" "),
        );
        world.report(
            "mob_states_seen",
            mob_states_seen
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join(" "),
        );
        world.report("intents", host.log().len());
        world.report(
            "site",
            host.player(who)
                .and_then(|p| p.site.clone())
                .unwrap_or_default(),
        );
        world.report("sites_arrived", arrived);
        world.report("footsteps", steps);
        world.report("bot_phase", format!("{:?}", bot.phase()));
        world.report("bot_used", bot.used.join(" "));
        world.report("hits_seen", hits_seen);
        world.report("kills", kills);
        if let Some(p) = host.player(who) {
            world.report("level", p.kit.level);
            world.report(
                "xp",
                format!("{:.0} / {:.0}", p.kit.xp, rules.xp_to_next(p.kit.level)),
            );
            world.report("xp_debt", format!("{:.0}", p.kit.debt));
            world.report("levels_gained", levels_gained);
            if player_kills > 0 && demo {
                world.check("kills gave experience", p.kit.xp > 0.0 || levels_gained > 0);
            }
        }
        world.report("fight_s", fight_s);
        world.report("player_hp", host.fight().unit(my_unit).hp());
        world.report("most_looking_at_targets", most_looking);
        world.report("in_combat", in_fight);
        world.report(
            "log_tail",
            combat_hud
                .log
                .iter()
                .rev()
                .take(6)
                .map(|(l, _)| l.clone())
                .collect::<Vec<_>>()
                .join(" | "),
        );
        Ok(())
    }

    /// The game menu and saves (alpha M5).
    fn game_menu_and_saves(
        &mut self,
        world: &mut World,
        frame: &Frame,
        t: &mut Tick,
        move_player_out: &mut MovePlayerOut,
    ) -> EngineResult<()> {
        let PlayLoop {
            ref mut add_local,
            ref mut character,
            ref mut charting,
            clock_s,
            ref mut combat_hud,
            mut companion,
            ref mut companion_ui,
            ref mut coop_code,
            ref mut coop_menu,
            demo,
            ref mut close,
            mut entered_at,
            ref mut folk,
            mut front_check,
            front_demo,
            ref mut game_server,
            ref mut host,
            ref mut hud_pick,
            in_process,
            ref mut local_friend,
            ref mut map_id,
            ref mut menu_skin,
            ref mut my_name,
            ref mut options,
            mut paused,
            ref mut peer,
            played_s,
            ref mut prefs,
            ref mut relay,
            ref mut roster,
            rules,
            mut saved_at,
            ref mut saves,
            ref mut session,
            mut settings_from_bar,
            mut since_save,
            ref mut to_menu,
            who,
            ref mut world_save,
            ref mut writer,
            ..
        } = *self;
        let Tick { now, .. } = *t;
        let MovePlayerOut { feet, .. } = *move_player_out;
        // The game menu and saves (alpha M5).
        if character.is_some() {
            // Only intercept close once this character is in the world and can be saved.
            let closing = close.menu(world, !demo && !front_demo);
            let request = automatic_save(closing, since_save, rules.session.save.autosave_seconds);
            // Defer another timer tick if the disk is still busy. A close
            // request always takes priority and writes a fresh snapshot.
            let request = request.filter(|r| !matches!(r, MenuPick::Save) || !writer.pending());
            let autosave = matches!(request, Some(MenuPick::Save));
            // A pick from the HUD (parting with a companion) takes the menu's path.
            let request = request.or(hud_pick.take());
            let GameMenu {
                mut save_now,
                mut leave,
                switch,
            } = Self::game_menu(
                world,
                frame,
                &mut paused,
                &request,
                session,
                &mut companion,
                host,
                in_process,
                coop_code,
                coop_menu,
                game_server,
                roster,
                menu_skin,
                now,
                folk,
                played_s,
                prefs,
                &mut settings_from_bar,
                saved_at,
                rules,
                peer,
                relay,
                local_friend,
                my_name,
                writer,
                map_id,
                companion_ui,
                combat_hud,
                add_local,
                options,
            )?;
            // SOLVANE_DEMO=front: save once the world has run a few seconds.
            if front_demo && now > 8.0 && front_check == 0 {
                save_now = true;
                front_check = 1;
            }
            // SOLVANE_DEMO=menu: then Save and quit to menu, once.
            // Both plays report what the world and the GPU hold 25 s after
            // entering (the second must not hold more: nothing of the first
            // is left), and the first leaves for the menu at 30 s.
            if front_demo && setting("SOLVANE_DEMO").as_deref() == Some("menu") {
                let since = now - *entered_at.get_or_insert(now);
                let trips = MENU_TRIPS.load(std::sync::atomic::Ordering::Relaxed);
                if since > 25.0 && front_check == 2 {
                    world.report(
                        format!("census_play{}", trips + 1),
                        world.resource_census().to_string(),
                    );
                    front_check = 3;
                }
                if since > 30.0 && front_check == 3 && trips == 0 {
                    front_check = 4;
                    save_now = true;
                    leave = Some(true);
                }
            }
            if save_now {
                let c = character.as_ref().expect("checked above");
                match host.character_save(
                    who,
                    c,
                    front::WORLD,
                    &map_id,
                    played_s,
                    now_s(),
                    version(),
                ) {
                    Some(mut new) => {
                        if in_process
                            && !demo
                            && !front_demo
                            && (companion || matches!(session, Session::Solo))
                        {
                            roster.record(&mut new);
                        }
                        let guest = session.guest();
                        let background = autosave && leave.is_none() && !front_demo;
                        if !background {
                            // Even if a prior checkpoint failed, retry the
                            // latest state now, including dirty companions.
                            let _ = writer.complete(roster, true);
                        }
                        // Field guide progress can continue changing during the
                        // write. Never replace the live character on completion.
                        let mut job = checkpoint::Snapshot {
                            hero: new,
                            world: (!guest).then(|| {
                                host.world_save(world_save.clone(), clock_s, now_s(), version())
                            }),
                            chest: if guest { None } else { host.heirloom_of(who) },
                            party: roster.snapshot(&host, &map_id, played_s),
                        };
                        job.hero.chart = charting.chart.clone();
                        since_save = 0.0;
                        let result = if background {
                            writer.submit(job)
                        } else {
                            let wrote = job.finish_save(&saves, roster, &mut leave);
                            *character = Some(job.hero);
                            if wrote.is_ok() {
                                saved_at = Some(now);
                                if !autosave {
                                    combat_hud.say("Saved.".into(), "gold");
                                }
                            }
                            wrote
                        };
                        if let Err(e) = result {
                            saved_at = None;
                            paused = false;
                            combat_hud.say(format!("Save incomplete: {}", e.0), "bad");
                        }
                    }
                    None => {
                        leave = None;
                        since_save = 0.0;
                        paused = false;
                        combat_hud.say("Nothing to save: the character left.".into(), "bad");
                    }
                }
            }
            Self::menu_demo_report(
                world,
                front_demo,
                &mut front_check,
                &character,
                &saves,
                feet,
                &map_id,
            )?;
            // Leaving: friends are told (they save and go home), a guest leaves the host.
            if leave.is_some() {
                match session {
                    Session::Hosting(hs) => {
                        hs.close();
                        hs.leave();
                    }
                    Session::Guest(g) => g.leave(),
                    Session::Visiting(g) => g.leave(),
                    Session::Serving => game_server.leave(),
                    Session::Solo => {}
                }
            }
            match leave {
                // Back to the menu: the game drops this play, resets the
                // world and opens the title room again (main's ToMenu).
                Some(true) => match (switch, character.as_ref()) {
                    // Join game, Leave game: on in another world with the character just saved.
                    (Some((how, text)), Some(c)) => to_menu.switch(c.clone(), how, text),
                    _ => to_menu.ask(None),
                },
                Some(false) => world.request_exit(),
                None => {}
            }
            world.report("paused", paused);
            world.report("played_s", played_s);
        }
        self.companion = companion;
        self.entered_at = entered_at;
        self.front_check = front_check;
        self.paused = paused;
        self.saved_at = saved_at;
        self.settings_from_bar = settings_from_bar;
        self.since_save = since_save;
        Ok(())
    }

    /// The game menu while paused or picked from the HUD: what the player chose, whether to save and whether to leave.
    fn game_menu(
        world: &mut World,
        frame: &Frame,
        paused: &mut bool,
        request: &Option<MenuPick>,
        session: &mut Session,
        companion: &mut bool,
        host: &mut Host,
        in_process: bool,
        coop_code: &mut Option<String>,
        coop_menu: &mut solvane_game::coop_menu::CoopMenu,
        game_server: &mut solvane_game::game_server::GameServer,
        roster: &mut companions::Roster,
        menu_skin: &UiSkin,
        now: f32,
        folk: &Folk,
        played_s: f64,
        prefs: &Rc<RefCell<Prefs>>,
        settings_from_bar: &mut bool,
        saved_at: Option<f32>,
        rules: &'static Rules,
        peer: &mut Option<Peer>,
        relay: &mut net::Relay,
        local_friend: &mut Option<(CharacterSave, Host)>,
        my_name: &String,
        writer: &mut checkpoint::Writer,
        map_id: &String,
        companion_ui: &mut solvane_game::companion_ui::CompanionUi,
        combat_hud: &mut CombatHud,
        add_local: &Box<dyn Fn(&mut Option<Peer>, &net::Relay, &str, CharacterSave, Host)>,
        options: &Box<dyn Fn(&str) -> solvane_coop::HostOptions + Send>,
    ) -> EngineResult<GameMenu> {
        let mut save_now = false;
        let mut leave = None;
        let mut switch = None;
        if *paused || request.is_some() {
            let line = coop_line(session, *companion, host, game_server);
            let local_ready = (matches!(session, Session::Solo) && in_process)
                || (*companion && coop_code.is_some());
            // Settings open over the menu; Done (or Escape) comes back to it.
            let pick = if request.is_some() {
                request
            } else if roster.open {
                &roster.draw(frame, &menu_skin, now, &host, folk.givers(), played_s)
            } else if coop_menu.is_open() {
                &coop_menu
                    .draw(
                        frame,
                        menu_skin,
                        now,
                        version(),
                        rules.session.party.max_players,
                    )
                    .map(coop_pick)
            } else if prefs.borrow().ui.open {
                prefs.borrow_mut().screen(world, frame, &menu_skin)?;
                // Opened from the top bar or its key: done goes back to play.
                if *settings_from_bar && !prefs.borrow().ui.open {
                    *settings_from_bar = false;
                    *paused = false;
                }
                &None
            } else {
                &game_menu(
                    frame,
                    &menu_skin,
                    now,
                    host.calm(),
                    saved_at,
                    &line,
                    rules,
                    &host,
                )
            };
            match pick {
                Some(MenuPick::Recruit) if local_ready => {
                    if let Ok(c) = roster.recruit(&host, folk.givers(), played_s) {
                        let copy =
                            Host::new(rules, solvane_game::host::OpenGround, "Joining", vec![]);
                        if let Some(code) = coop_code.as_deref().filter(|_| *companion) {
                            add_local(peer, &relay, code, c, copy);
                        } else {
                            *companion = true;
                            *local_friend = Some((c, copy));
                            *session = Session::Hosting(Box::new(HostSide::open(
                                net::memory_hub(&relay, &my_name),
                                options(&my_name),
                                host,
                            )));
                        }
                        *paused = false;
                    }
                }
                Some(MenuPick::Part(name)) if host.party_calm() => {
                    let previous = writer.complete(roster, true).unwrap_or(Ok(()));
                    match previous.and_then(|_| roster.save(&host, &map_id, played_s)) {
                        Ok(()) => {
                            if let Some(Peer::Guests(group)) = peer.as_mut() {
                                group.retain_mut(|bg| {
                                    if bg.name != *name {
                                        return true;
                                    }
                                    if let Some(id) = bg.side.me() {
                                        host.leave(id);
                                    }
                                    bg.side.leave();
                                    false
                                });
                            }
                            roster.part_one(&name);
                            companion_ui.close();
                            // The last one gone: back to playing alone.
                            if !matches!(&peer, Some(Peer::Guests(group)) if !group.is_empty()) {
                                *peer = None;
                                if let Session::Hosting(hs) = session {
                                    hs.leave();
                                }
                                *session = Session::Solo;
                                host.stop_publishing();
                                *relay = net::Relay::new();
                                *local_friend = None;
                                *coop_code = None;
                                *companion = false;
                                roster.part();
                            }
                            save_now = true;
                            combat_hud.say(format!("{name} heads home."), "gold");
                        }
                        Err(e) => {
                            combat_hud.say(format!("{name} could not save: {}", e.0), "bad");
                        }
                    }
                }
                Some(MenuPick::Recruit) => roster.open = false,
                Some(MenuPick::Part(name)) => {
                    combat_hud.say(format!("Finish the fight before {name} can leave."), "bad");
                }
                Some(MenuPick::Difficulty(mode)) => {
                    host.choose_difficulty(*mode);
                }
                Some(MenuPick::Manual) => {
                    if let Err(message) = solvane_game::manual::open() {
                        combat_hud.say(message, "bad");
                    }
                }
                Some(MenuPick::Settings) => prefs.borrow_mut().ui.show(),
                Some(
                    p @ (MenuPick::HostGame
                    | MenuPick::JoinGame
                    | MenuPick::LeaveGame
                    | MenuPick::Hosted(_)
                    | MenuPick::Joined { .. }),
                ) => {
                    switch = coop_choice(
                        p,
                        coop_menu,
                        game_server,
                        session,
                        host,
                        my_name,
                        &**options,
                        combat_hud,
                        paused,
                    );
                    // Into another world: save first, then leave this one.
                    if switch.is_some() {
                        save_now = true;
                        leave = Some(true);
                    }
                }
                Some(MenuPick::Resume) => *paused = false,
                Some(MenuPick::Save) => save_now = true,
                Some(MenuPick::ToMenu) => {
                    save_now = true;
                    leave = Some(true);
                }
                Some(MenuPick::Quit) => {
                    save_now = true;
                    leave = Some(false);
                }
                None => {}
            }
        }
        Ok(GameMenu {
            save_now,
            leave,
            switch,
        })
    }

    /// SOLVANE_DEMO=front: the second play checks that the made character saved and loads back the same.
    fn menu_demo_report(
        world: &mut World,
        front_demo: bool,
        front_check: &mut u32,
        character: &Option<CharacterSave>,
        saves: &SaveDir,
        feet: Vec3,
        map_id: &String,
    ) -> EngineResult<()> {
        if front_demo && *front_check == 1 {
            *front_check = 2;
            let c = character.as_ref().expect("checked above");
            let stem = solvane_rules::save::slug(&c.name);
            let back = saves.load_character(&stem, version());
            world.check(
                "the made character saves and loads back the same",
                back.as_ref().is_ok_and(|b| b == c),
            );
            // What differs, when it does: the fields by name.
            match &back {
                Ok(b) if b != c => world.report("front_save_diff", save_diff(c, b)),
                Err(e) => world.report("front_save_diff", e.0.clone()),
                Ok(_) => {}
            }
            world.check(
                "the made character is an orc shaman",
                c.people == "orc" && c.class == "shaman",
            );
            world.check(
                "the saved place is where the character stands",
                c.place.as_ref().is_some_and(|p| {
                    Vec3::from_array(p.feet).distance(feet) < 1.0 && p.map == *map_id
                }),
            );
            world.report("front_demo_character", c.name.clone());
            world.report(
                "front_demo_save",
                saves.character_path(&stem).display().to_string(),
            );
        }
        Ok(())
    }
}

/// What `game_menu` hands on to the rest of the setup.
struct GameMenu {
    save_now: bool,
    leave: Option<bool>,
    /// Join game, Leave game: the world to play on in, and the loading screen's line.
    switch: Option<(Coop, String)>,
}

/// A pick in a co-op window, as the game menu's.
fn coop_pick(p: solvane_game::coop_menu::CoopPick) -> MenuPick {
    use solvane_game::coop_menu::CoopPick;
    match p {
        CoopPick::Host(name) => MenuPick::Hosted(name),
        CoopPick::Join { code, name, direct } => MenuPick::Joined { code, name, direct },
    }
}

/// Host a game, Join game and Leave game: open their windows, open this world
/// under the chosen name, or say which world to play on in next (the play
/// saves and leaves first).
#[allow(clippy::too_many_arguments)]
fn coop_choice(
    p: &MenuPick,
    coop_menu: &mut solvane_game::coop_menu::CoopMenu,
    game_server: &mut solvane_game::game_server::GameServer,
    session: &mut Session,
    host: &mut Host,
    my_name: &str,
    options: &dyn Fn(&str) -> solvane_coop::HostOptions,
    combat_hud: &mut CombatHud,
    paused: &mut bool,
) -> Option<(Coop, String)> {
    match p {
        MenuPick::HostGame => coop_menu.open_host(my_name),
        MenuPick::JoinGame => {
            coop_menu.open_join(HubConfig::load(&root()).map(|c| c.connect(my_name)))
        }
        MenuPick::Hosted(name) => {
            match HubConfig::load(&root()) {
                Ok(cfg) => {
                    let mut o = options(my_name);
                    o.room_name = name.clone();
                    match game_server.open(host, &cfg, cfg.connect(my_name), o) {
                        Ok(()) => {
                            *session = Session::Serving;
                            combat_hud.say(format!("Opening {name} to others..."), "gold");
                        }
                        Err(e) => combat_hud.say(format!("Could not open your game: {e}"), "bad"),
                    }
                }
                Err(e) => combat_hud.say(format!("Co-op is not set up: {e}"), "bad"),
            }
            *paused = false;
        }
        MenuPick::Joined { code, name, direct } => {
            return Some((
                Coop::Visit {
                    code: code.clone(),
                    direct: direct.clone(),
                },
                format!("{my_name} joins {name}..."),
            ))
        }
        MenuPick::LeaveGame => return Some((Coop::Solo, format!("{my_name} goes home..."))),
        _ => {}
    }
    None
}

/// What a foot or a hoof comes down on: the town, the land and the camera
/// as this frame sees them.
struct Ground<'a> {
    ambient: &'a solvane_game::ambient::Ambient,
    area: &'a solvane_areas::Area,
    cam: &'a Cam,
    continent: &'a Continent,
    towns: &'a solvane_game::towns::NearTowns,
}

impl Ground<'_> {
    /// A floor, water, a street, a road, else the land's own cover
    /// (`sounds::GROUNDS`) at `feet`.
    fn under(&self, world: &World, sounds: &Sounds, feet: Vec3) -> &'static str {
        let Self {
            ambient,
            area,
            cam,
            continent,
            towns,
        } = self;
        let on_road = match continent.patch_at(feet.x, feet.z) {
            Some(_) => area
                .road(feet.x, feet.z)
                .is_some_and(|(d, w, _)| d < w * 0.5),
            None => continent
                .road_at(feet.x, feet.z)
                .is_some_and(|r| r.distance < r.width_m * 0.5),
        };
        use engine::critters::Habitat;
        let paint = towns.map().paint(feet.x, feet.z);
        // As the swimmer sees it: a pond overhead leaves a vault dry.
        let wet = world
            .water_level_at(feet.x, feet.y, feet.z)
            .is_some_and(|l| l > feet.y + 0.03);
        if cam.indoors > 0.5 && sounds.town_at(feet).1.is_some() {
            "wood"
        } else if cam.indoors > 0.5 {
            "stone"
        } else if wet {
            "water"
        } else if paint.as_ref().is_some_and(|p| p.paved > 0.5) {
            "stone"
        } else if paint.as_ref().is_some_and(|p| p.gravel > 0.5) || on_road {
            "gravel"
        } else if paint.as_ref().is_some_and(|p| p.earth > 0.5) {
            "dirt"
        } else {
            match ambient.habitat(feet.x, feet.z) {
                Habitat::Wood => "leaves",
                Habitat::Bare => "dirt",
                _ if continent.coast_distance(feet.x, feet.z).abs() < 12.0 => "sand",
                _ => "grass",
            }
        }
    }
}

fn well_hint(
    host: &Host,
    who: PlayerId,
    map_towns: &solvane_game::towns::MapTowns,
    feet: Vec3,
) -> Option<String> {
    let fields = host.fight().passages();
    if fields.ceiling(feet.to_array()).is_some()
        && host
            .player(who)
            .is_some_and(|p| fields.ceiling(p.feet).is_none())
    {
        if let Some(name) = map_towns.well_name(feet.to_array()) {
            let hint = if fields.can_rise(feet.to_array(), host.time_s()) {
                "Jump to rise, hold to climb. Release to drift down. Steer onto the rim."
            } else {
                "The palace opens during the Eclipse. Watch for the amber rings."
            };
            return Some(format!("{name} · {hint}"));
        }
    }
    None
}

/// Leave a spell or cave doorway a step clear of its plane, still moving
/// as before, turned with the door. Engine sets no step back in one space.
fn exit_step(chest: Vec3, moving: Vec3, yaw: f32, sink: f32) -> Vec3 {
    let [sin, cos] = flat::toward(yaw);
    let away = Vec3::new(moving.x, 0., moving.z)
        .try_normalize()
        .unwrap_or(Vec3::new(sin, 0., cos));
    chest - Vec3::Y * (1. + sink) + away * 0.5
}

/// A body put down at once at `to` (got up at home after dying, the cheat
/// menu's teleport, a guest put where the host says), beside the trunk or
/// rock should the way end inside one. Far away its ground may not be
/// loaded yet, and a character there would fall through the world: it
/// waits for the land, then stands on top of the rock should the feet be in
/// it (arrival.rs). Whether it waits.
fn put_down(
    world: &mut World,
    me: EntityId,
    arrival: &mut solvane_game::arrival::Arrival,
    to: [f32; 3],
    yaw_deg: f32,
    drawn_scale: f32,
    scale: f32,
) -> EngineResult<bool> {
    let to = world.free_place(Vec3::from_array(to), land::BODY_RADIUS_M);
    let place = Place::new(to.x, to.y + 0.05, to.z)
        .with_yaw_deg(yaw_deg)
        .with_scale(drawn_scale);
    world.set_place(me, place)?;
    arrival.put(world, me, place, walker(scale))?;
    if arrival.waiting() {
        solvane_game::gnote!(
            "solvane: put down at {:.0} {:.0}: waiting for the land there",
            to.x,
            to.z
        );
    }
    Ok(arrival.waiting())
}

/// A body falling in the rock of the land went through the floor: a bit
/// above sure ground over it (Arnd, 2026-12-19). Whether it was.
fn out_of_the_floor(
    world: &mut World,
    me: EntityId,
    arrival: &mut solvane_game::arrival::Arrival,
    yaw_deg: f32,
    drawn_scale: f32,
    scale: f32,
) -> EngineResult<bool> {
    let here = world.world_transform(me)?.w_axis.truncate();
    let place = Place::new(here.x, here.y, here.z)
        .with_yaw_deg(yaw_deg)
        .with_scale(drawn_scale);
    let rescued = arrival.rescue(world, me, place, walker(scale))?;
    if rescued {
        solvane_game::glog!(
            "solvane: fell through the floor at {:.0} {:.1} {:.0}: put back on the ground over it",
            here.x,
            here.y,
            here.z
        );
    }
    Ok(rescued)
}

/// A pointer over a fixture this near the player's feet becomes a hand, metres.
const HOVER_REACH_M: f32 = 3.5;
/// Bodies this near the player are on the card before the loading screen opens.
const BODIES_READY_M: f32 = 40.0;

/// The fixtures a click names by the body it hits: a door's leaf, a
/// dungeon's fittings, a delve's chest (or the plain box it stands on).
struct ClickFixtures<'a> {
    hinges: &'a solvane_game::doors::Doors,
    cloister: &'a Option<solvane_game::dungeon::veyn::Yard>,
    gatehouse: &'a Option<solvane_game::dungeon::keep::Gatehouse>,
    delve_set: &'a Option<solvane_game::dungeon::delves::DelveSet>,
}

impl ClickFixtures<'_> {
    fn hit(&self, world: &World, me: EntityId, feet: Vec3, hit: &RayHit) -> Option<Intent> {
        let by_body = hit.entity.and_then(|entity| {
            self.hinges
                .request(world, me, feet, Some(entity))
                .or_else(|| {
                    (self.cloister.as_ref().and_then(|s| s.clicked(entity)))
                        .or_else(|| self.gatehouse.as_ref().and_then(|s| s.clicked(entity)))
                        .or_else(|| self.delve_set.as_ref().and_then(|s| s.clicked(entity)))
                        .map(|id| Intent::Interact(id.into()))
                })
        });
        by_body.or_else(|| {
            (self.delve_set.as_ref())
                .and_then(|s| s.clicked_at(hit.point))
                .map(|id| Intent::Interact(id.into()))
        })
    }
}

/// The named person a click at `at` lands on: metres along the ray, metres
/// from the player (as the Talk key measures), and their place in
/// `Folk::givers`.
fn click_person(
    world: &World,
    view_px: Vec2,
    ppp: f32,
    at: Vec2,
    folk: &solvane_game::townsfolk::Folk,
    me: EntityId,
) -> Option<(f32, f32, usize)> {
    let people = person_targets(world, folk);
    if people.is_empty() {
        return None;
    }
    let givers = folk.givers();
    let p = click_pick(
        world,
        view_px,
        ppp,
        at,
        &people,
        |i| givers.get(i)?.entity,
        me,
    )?;
    let feet = world.world_transform(me).ok()?.w_axis.truncate();
    let g = givers.get(p.unit)?;
    Some((
        p.distance,
        solvane_game::host::interaction_distance(g.feet.to_array(), feet.to_array()),
        p.unit,
    ))
}

/// A fixture worked by key or click: a chest or reliquary opens its loot
/// window to pick from; anything else goes to the host.
fn work_fixture(
    loot_click: &mut LootClick,
    combat_hud: &mut CombatHud,
    host: &mut Host,
    session: &mut Session,
    who: PlayerId,
    intent: Intent,
) {
    match loot_click.fixture(host, who, intent) {
        solvane_game::loot_click::Fixture::Send(i) => session.act(host, who, i),
        solvane_game::loot_click::Fixture::Window(Clicked::Said(line)) => {
            combat_hud.say(line, view::Tone::Quiet.style())
        }
        solvane_game::loot_click::Fixture::Window(Clicked::Opened) => {}
    }
}

/// Keep the Talk key, its hint and the player trade check in agreement.
fn field_note<'a>(
    towns: &'a solvane_game::towns::NearTowns,
    reveal: Option<&'a solvane_game::dungeon::underways::Reveal>,
    observer: Option<&solvane_game::host::Avatar>,
) -> Option<&'a solvane_game::pockets::Inspectable> {
    towns
        .galley_log(observer)
        .or_else(|| towns.quay_notice(observer))
        .or_else(|| reveal?.notice(observer))
}

/// For a verify run: how many people have something to give, and how many
/// guards of the towns' watches are up.
fn report_watch(world: &mut World, host: &Host, givers: usize) {
    if !world.is_verifying() {
        return;
    }
    world.report("quest_givers", givers);
    let (guards, up) = (host.mobs())
        .filter(|m| host.camps().get(m.camp).is_some_and(|c| c.watch.is_some()))
        .fold((0u32, 0u32), |(n, up), m| {
            (n + 1, up + u32::from(!m.gone()))
        });
    world.report("watch_guards", format!("{up} up of {guards}"));
}
