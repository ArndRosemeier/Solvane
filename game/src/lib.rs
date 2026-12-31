//! Solvane, the game (milestone M0: the skeleton).
//!
//! How it is put together (systems/ALPHA_PLAN.md):
//!
//! - [`intent`]: everything a player does is one [`intent::Intent`] value
//!   (keys, clicks, the demo bot, later co-op guests).
//! - [`host`]: applies intents in one place, owns the players, and writes
//!   one event stream; Engine carries out its move orders and reports back.
//! - [`view`]: the view model the HUD draws from (the UI reads, never writes).
//! - [`bot`]: the demo bot that plays through intents in verify runs.
//! - [`pick`]: which unit a click lands on; [`numbers`]: the damage and healing
//!   numbers that rise from whoever was hit.
//!
//! Those are Engine-free (tested without a GPU; a guest runs the same
//! code). The Engine side is [`land`] (the area drawn on the streamed world,
//! shared with `calibration/patch`) and [`combat_hud`] (the HUD on the moon-glass skin);
//! `main.rs` wires them into one per-frame closure.

pub mod ability_pose;
pub mod ability_sweep;
pub mod ability_dialog;
pub mod ambient;
pub mod carrion;
pub mod arrival;
mod close_bark;
pub mod close_button;
pub mod atlas;
pub mod embassies;
pub mod events;
mod globe;
pub mod death_check;
pub mod death_ui;
pub mod service_ui;
pub mod services_check;
pub mod gravestone;
pub mod attractions;
pub mod augment_ui;
pub mod bar_ui;
pub mod bard_music;
pub mod class_overview;
pub mod bodies;
pub mod bot;
pub mod camera;
pub mod camps;
pub mod cave_litter;
pub mod character;
pub mod cheat_ui;
pub mod element_body;
pub mod element_mobs;
pub mod climb_check;
pub mod clipbake;
pub mod cliplib;
pub mod clips;
pub mod combat_hud;
pub mod field_guide;
pub mod film;
pub mod companion_ui;
pub mod coop;
pub mod coop_menu;
pub mod doors;
pub mod dojo;
pub mod dojo_room;
pub mod dungeon;
pub mod dungeon_props;
pub mod encounters;
pub mod face;
pub mod far_life;
#[cfg(test)]
mod faults;
#[cfg(test)]
mod flicker;
pub mod front;
pub mod front_ui;
pub mod fx;
pub mod fx_bodies;
pub mod game_log;
pub mod main_stack;
pub mod memory_watch;
pub mod direct;
pub mod game_server;
pub mod standalone;
pub mod game_menu;
pub mod gate;
pub mod glow;
pub mod habitat_pockets;
pub mod hauls;
pub mod held;
pub mod host;
pub mod hud_check;
pub mod humanoids;
pub mod intent;
pub mod inventory_ui;
pub mod item_icons;
pub mod item_view;
pub mod items_check;
pub mod items_look;
mod material_assets;
pub mod materials_ahead;
pub mod key_caps;
pub mod land;
pub mod lantern;
pub mod library;
pub mod life_camps;
pub mod livestock;
pub mod loading;
pub mod look;
pub mod look_sweep;
pub mod loot_click;
pub mod mob_arms;
pub mod monuments;
pub mod nav;
pub mod nests_shown;
pub mod rites_shown;
pub mod noticing;
pub mod numbers;
pub mod manual;
pub mod options;
pub mod options_ui;
pub mod outfit;
pub mod party_chat;
pub mod party_ui;
pub mod pet_bodies;
mod prints;
pub mod trails;
pub mod pet_ui;
pub mod physique;
pub mod pick;
mod pineward;
pub mod picture_check;
pub mod pictures;
pub mod pieces;
pub mod pockets;
pub mod prop_bodies;
pub mod signs;
pub mod shelf;
pub mod portals;
pub mod portrait;
pub mod newcomer_check;
pub mod quest_check;
pub mod rng;
pub mod quest_ui;
pub mod illusion_body;
pub mod forms;
pub mod objects;
pub mod realm;
pub mod recovery_check;
pub mod kill_check;
pub mod veil_check;
pub mod recovery_view;
pub mod remote;
pub mod rifts;
#[cfg(test)]
mod roaming;
pub mod screenshots;
pub mod scrying;
pub mod shallows;
pub mod sky_clock;
pub mod solids_check;
pub mod sounds;
pub mod soundtrack;
pub mod space;
pub mod spell_card;
pub mod spell_text;
pub mod swim_check;
mod sylvaris;
pub mod talk_click;
pub mod target_mark;
pub mod title;
pub mod top_bar;
pub mod town_cats;
pub mod town_uses;
pub mod towns;
pub mod townsfolk;
pub mod trade_check;
pub mod trade_ui;
pub mod transit;
pub mod tremble;
pub mod view;
pub mod voice_chat;
pub mod voice_ui;
pub mod volcano;
pub mod weather;
pub mod wildlife;
pub mod wonders;
pub mod wonders_ui;
pub mod world_map;
#[cfg(test)]
mod click_rule;

/// The game directory used by every runtime loader. A portable build must
/// never pick up files from a checkout on the machine that compiled it.
pub fn game_root() -> std::path::PathBuf {
    #[cfg(feature = "portable")]
    {
        static ROOT: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
        ROOT.get_or_init(|| {
            std::env::current_exe()
                .expect("cannot locate the Solvane executable")
                .with_file_name("game")
        })
        .clone()
    }
    #[cfg(not(feature = "portable"))]
    solvane_base::repo::game().to_path_buf()
}
