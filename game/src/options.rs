//! The player's settings (the Settings screen, `options_ui`): display,
//! graphics, sound levels per kind of sound, key bindings and interface
//! choices. They are kept in `options.json` beside the saves
//! (`default_save_root()`), so they last between runs.
//!
//! A missing file means the defaults (the first run). A file that cannot be
//! read or holds a bad value is an error that names the file: no silent
//! fallback. Test runs (verify, `SOLVANE_DEMO`) never read or write the
//! player's file: they use the defaults, or `SOLVANE_OPTIONS=<path>`.
//!
//! `ENGINE_*` variables stay debug overrides on top (they beat these, as
//! Engine documents); the game never depends on them.

use crate::intent::Intent;
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use solvane_rules::bars::SLOTS;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The fight keys (as bound in Settings): Tab targets the next foe, 1..9 and 0 (the bar shown)
/// use the abilities on the arc, the auto-attack key (` by default) toggles auto-attack,
/// Escape (when no window took it) clears the target.
pub fn combat_intents(
    input: &Input,
    escape_for_game: bool,
    bar: &[Option<String>],
    auto_attack: bool,
    keys: &Keys,
) -> (Vec<Intent>, Vec<bool>) {
    let mut out = vec![];
    if input.pressed(keys.get(Action::NextTarget)) {
        out.push(Intent::TabTarget);
    }
    // 1..9 and 0 by default (Settings, Controls): the slots of the bar shown.
    let abilities = keys.abilities();
    let mut held = vec![false; bar.len()];
    for (i, k) in abilities.iter().enumerate().take(bar.len()) {
        let Some(id) = &bar[i] else { continue };
        held[i] = input.down(*k);
        if input.pressed(*k) {
            out.push(Intent::UseAbility(id.clone()));
        }
    }
    let esc = escape_for_game;
    if input.pressed(keys.get(Action::AutoAttack)) {
        out.push(Intent::AutoAttack(!auto_attack));
    }
    if esc {
        out.push(Intent::Target(None));
    }
    (out, held)
}

/// The file the settings live in.
pub const FILE: &str = "options.json";

/// Everything the Settings screen sets.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Options {
    pub display: Display,
    pub graphics: Graphics,
    pub sound: Levels,
    pub voice: Voice,
    pub controls: Controls,
    pub interface: Interface,
    #[serde(deserialize_with = "population")]
    pub population: solvane_areas::overland_cells::Population,
    /// How fast characters level in worlds hosted here (the title's drum).
    pub xp_rate: solvane_rules::XpRate,
}

// Before the three-stop switch, settings were tenths of today's Normal.
// Map them to the closest stop. A legacy full wilderness stays Normal.
fn population<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<solvane_areas::overland_cells::Population, D::Error> {
    use solvane_areas::overland_cells::Population;
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Stop(Population),
        Tenths(u8),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Stop(value) => value,
        Saved::Tenths(0..=6) => Population::Low,
        Saved::Tenths(_) => Population::Normal,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Display {
    /// A window instead of borderless full screen at the desktop's resolution
    /// (Arnd, 2026-12-11: the game starts full screen unless the player chose
    /// a window; Ctrl+Enter flips it too).
    pub windowed: bool,
    /// Was "full screen" (off by default) before 0.279: read so older files
    /// still load, never written again, so every player starts full screen
    /// once and keeps what they choose from then on.
    #[serde(skip_serializing)]
    pub fullscreen: bool,
    /// Wait for the screen's refresh (no tearing; caps the frame rate there).
    pub vsync: bool,
}

impl Display {
    pub fn full_screen(&self) -> bool {
        !self.windowed
    }

    pub fn set_full_screen(&mut self, on: bool) {
        self.windowed = !on;
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Graphics {
    /// Engine quality preset: "low", "medium", "high" or "ultra".
    pub quality: String,
    /// The share of the window's width the 3D picture is drawn at (0.5..1);
    /// TAA scales it up. With a target frame rate this is the most it draws at.
    pub render_scale: f32,
    /// Automatic quality adjusts render scale, detail and texture resolution
    /// to hold this frame rate. Zero disables frame-rate tuning. The engine
    /// still manages video memory independently.
    pub target_fps: u32,
    /// The lowest render scale automatic quality may go to (0.5..1).
    pub min_render_scale: f32,
    /// Temporal anti-aliasing (and the upscaling from the render scale).
    pub taa: bool,
    /// Keep the painted ground round the camera in video memory (about
    /// 225 MB, given back by itself while memory is short), instead of
    /// working it out for every frame.
    pub stored_ground: bool,
}

/// Volumes, 0..1 each, on top of the game's own mix (`data/sounds.json`
/// `mix`, `data/soundtrack.json`, `data/music.json`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Levels {
    pub master: f32,
    /// The background music (recorded pieces).
    pub soundtrack: f32,
    /// Bards' songs (yours and your friends').
    pub bard: f32,
    /// Was the town bands' level. No bands play since 0.254 (Arnd's NPC
    /// rule, data/townsfolk.json): read so older options files still load,
    /// never written again.
    #[serde(skip_serializing)]
    pub musicians: f32,
    /// Fights, steps, spells, doors: the world's sounds.
    pub effects: f32,
    /// Wind, birds, water, town life.
    pub ambience: f32,
    /// Clicks and chimes of the interface.
    pub interface: f32,
}

/// When the player's microphone is heard by friends in the same world.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mic {
    /// Never.
    Off,
    /// While the talk key is held.
    #[default]
    Hold,
    /// Whenever they speak.
    Open,
}

/// Talking with friends (`voice_chat.rs`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Voice {
    pub microphone: Mic,
    /// The microphone's name, or the system's choice.
    pub device: Option<String>,
    /// How loud friends' voices are, 0..1.
    pub friends: f32,
}

impl Default for Voice {
    fn default() -> Self {
        Voice {
            microphone: Mic::Hold,
            device: None,
            friends: 1.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Controls {
    /// Action id -> key name (Engine `Key::as_str`). Actions left out keep
    /// their default key.
    pub keys: BTreeMap<String, String>,
    /// Mouse look speed: degrees per mouse count.
    pub look_speed: f32,
    /// Mouse up looks down.
    pub invert_y: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Interface {
    /// Damage and healing numbers rising from whoever was hit.
    pub combat_numbers: bool,
    /// The frame rate (and the render scale) in a corner.
    pub show_fps: bool,
    /// Master switch for automatic guide prompts across this profile.
    pub onboarding_tips: bool,
    /// Relative danger on the atlas and the outdoor location plaque.
    pub map_peril: bool,
    /// Animated punctuation over quest contacts.
    pub quest_signs: bool,
    /// Include jobs gated by level or earlier work on the maps and in town.
    pub locked_quests: bool,
}

impl Default for Graphics {
    fn default() -> Self {
        // Target 60 and floor 0.8 (thread "sharp-centre rendering",
        // 2026-12-10): at 0.67 the 4K picture went soft and hair dithered.
        Graphics {
            quality: "high".into(),
            render_scale: 1.0,
            target_fps: 60,
            min_render_scale: 0.8,
            taa: true,
            stored_ground: true,
        }
    }
}

impl Default for Levels {
    fn default() -> Self {
        Levels {
            master: 1.0,
            soundtrack: 1.0,
            bard: 1.0,
            musicians: 1.0,
            effects: 1.0,
            ambience: 1.0,
            interface: 1.0,
        }
    }
}

impl Default for Controls {
    fn default() -> Self {
        Controls {
            keys: BTreeMap::new(),
            look_speed: 0.15,
            invert_y: false,
        }
    }
}

impl Default for Interface {
    fn default() -> Self {
        Interface {
            combat_numbers: true,
            show_fps: false,
            onboarding_tips: true,
            map_peril: true,
            quest_signs: true,
            locked_quests: false,
        }
    }
}

/// The frame rates automatic quality offers (0 = off).
pub const TARGETS: [u32; 6] = [0, 30, 60, 90, 120, 144];
/// The quality presets, in menu order.
pub const QUALITIES: [&str; 4] = ["low", "medium", "high", "ultra"];
/// Look speed range (degrees per count).
pub const LOOK_SPEED: (f32, f32) = (0.04, 0.5);

/// A thing a key does. The ids are what `options.json` stores.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Action {
    Forward,
    Back,
    TurnLeft,
    TurnRight,
    StepLeft,
    StepRight,
    Walk,
    AutoRun,
    Jump,
    Dive,
    NextTarget,
    AutoAttack,
    Talk,
    Voice,
    Inventory,
    Bags,
    Journal,
    Wonders,
    Map,
    Augments,
    Settings,
    Gate,
    ActionBars,
    SwitchBar,
    Ride,
    Sit,
    Lantern,
    Ability(u8),
}

impl Action {
    /// Every action, in the order the Controls page shows them.
    pub fn all() -> Vec<Action> {
        let mut v = vec![
            Action::Forward,
            Action::Back,
            Action::TurnLeft,
            Action::TurnRight,
            Action::StepLeft,
            Action::StepRight,
            Action::Walk,
            Action::AutoRun,
            Action::Jump,
            Action::Dive,
            Action::NextTarget,
            Action::AutoAttack,
            Action::Talk,
            Action::Voice,
            Action::Inventory,
            Action::Bags,
            Action::Journal,
            Action::Wonders,
            Action::Map,
            Action::Augments,
            Action::Settings,
            Action::Gate,
            Action::ActionBars,
            Action::SwitchBar,
            Action::Ride,
            Action::Sit,
            Action::Lantern,
        ];
        v.extend((1..=SLOTS as u8).map(Action::Ability));
        v
    }

    pub fn id(self) -> String {
        match self {
            Action::Forward => "forward".into(),
            Action::Back => "back".into(),
            Action::TurnLeft => "turn_left".into(),
            Action::TurnRight => "turn_right".into(),
            Action::StepLeft => "step_left".into(),
            Action::StepRight => "step_right".into(),
            Action::Walk => "walk".into(),
            Action::AutoRun => "auto_run".into(),
            Action::Jump => "jump".into(),
            Action::Dive => "dive".into(),
            Action::NextTarget => "next_target".into(),
            Action::AutoAttack => "auto_attack".into(),
            Action::Talk => "talk".into(),
            Action::Voice => "voice".into(),
            Action::Inventory => "inventory".into(),
            Action::Bags => "bags".into(),
            Action::Journal => "journal".into(),
            Action::Wonders => "wonders".into(),
            Action::Map => "map".into(),
            Action::Augments => "augments".into(),
            Action::Settings => "settings".into(),
            Action::Gate => "gate".into(),
            Action::ActionBars => "action_bars".into(),
            Action::SwitchBar => "switch_bar".into(),
            Action::Ride => "ride".into(),
            Action::Sit => "sit".into(),
            Action::Lantern => "lantern".into(),
            Action::Ability(n) => format!("ability_{n}"),
        }
    }

    fn binding(self) -> &'static (String, Key) {
        // Tests and calibration programs can use the same defaults without a full host.
        let table = DEFAULTS.get_or_init(|| {
            let ui: solvane_rules::endgame::UiFile =
                serde_json::from_str(include_str!("../../data/ui.json")).expect("data/ui.json");
            bindings(&ui.controls.keyboard_mouse).expect("valid keyboard defaults")
        });
        &table[&self]
    }

    pub fn label(self) -> String {
        self.binding().0.clone()
    }

    pub fn default_key(self) -> Key {
        self.binding().1
    }

    fn from_id(id: &str) -> Option<Action> {
        Action::all().into_iter().find(|a| a.id() == id)
    }
}

type Bindings = BTreeMap<Action, (String, Key)>;
static DEFAULTS: std::sync::OnceLock<Bindings> = std::sync::OnceLock::new();

fn bindings(rows: &BTreeMap<String, (String, String)>) -> Result<Bindings, String> {
    let mut keys = std::collections::HashSet::new();
    let mut result = BTreeMap::new();
    for action in Action::all() {
        let (label, name) = rows
            .get(&action.id())
            .ok_or_else(|| format!("data/ui.json: missing control {action:?}"))?;
        let key =
            Key::from_name(name).ok_or_else(|| format!("data/ui.json: unknown key {name}"))?;
        if label.trim().is_empty() || !keys.insert(key) {
            return Err(format!(
                "data/ui.json: blank label or duplicate key for {action:?}"
            ));
        }
        result.insert(action, (label.clone(), key));
    }
    if rows.len() != result.len() {
        return Err("data/ui.json: unknown keyboard control".into());
    }
    Ok(result)
}

/// Resolve the shipped settings once before reading the player's overrides.
pub fn install_bindings(rules: &solvane_rules::Rules) -> Result<(), String> {
    DEFAULTS
        .set(bindings(&rules.ui.controls.keyboard_mouse)?)
        .map_err(|_| "Keyboard defaults already initialized".into())
}

/// The keys in force: the defaults with the player's changes.
#[derive(Clone, Debug, PartialEq)]
pub struct Keys {
    map: BTreeMap<Action, Key>,
}

impl Keys {
    pub fn get(&self, a: Action) -> Key {
        self.map.get(&a).copied().unwrap_or_else(|| a.default_key())
    }

    /// The ability keys, one per slot of the bar shown.
    pub fn abilities(&self) -> [Key; SLOTS] {
        std::array::from_fn(|i| self.get(Action::Ability(i as u8 + 1)))
    }
}

impl Controls {
    /// The keys in force. The file was checked on load, so every name is known.
    pub fn keys(&self) -> Keys {
        let mut map = BTreeMap::new();
        for (id, name) in &self.keys {
            if let (Some(a), Some(k)) = (Action::from_id(id), Key::from_name(name)) {
                map.insert(a, k);
            }
        }
        Keys { map }
    }

    /// Bind `key` to `action`. An action that had `key` before takes the
    /// key `action` had (a swap), so no key does two things.
    pub fn bind(&mut self, action: Action, key: Key) {
        let keys = self.keys();
        let old = keys.get(action);
        if old == key {
            return;
        }
        if let Some(other) = Action::all()
            .into_iter()
            .find(|&a| a != action && keys.get(a) == key)
        {
            self.set(other, old);
        }
        self.set(action, key);
    }

    /// A file from before `new` was an action may have its default key on
    /// something else. The player's choice stays, and `new` gets a free key.
    fn make_room(&mut self, new: Action) {
        let keys = self.keys();
        let taken = |key: Key| Action::all().into_iter().any(|a| a != new && keys.get(a) == key);
        if self.keys.contains_key(&new.id()) || !taken(new.default_key()) {
            return;
        }
        // (All three taken too: whatever sits on `new`'s key left a default key free.)
        let defaults = Action::all().into_iter().map(Action::default_key);
        let free = [Key::Y, Key::T, Key::P].into_iter().chain(defaults).find(|k| !taken(*k));
        if let Some(key) = free {
            self.set(new, key);
        }
    }

    fn set(&mut self, action: Action, key: Key) {
        if key == action.default_key() {
            self.keys.remove(&action.id());
        } else {
            self.keys.insert(action.id(), key.as_str().to_string());
        }
    }
}

impl Options {
    /// Every value in range and every key known; the message says which is not.
    pub fn check(&self) -> Result<(), String> {
        let g = &self.graphics;
        if !QUALITIES.contains(&g.quality.as_str()) {
            return Err(format!(
                "graphics.quality `{}`: use one of {}",
                g.quality,
                QUALITIES.join(", ")
            ));
        }
        let unit = |name: &str, v: f32, lo: f32, hi: f32| -> Result<(), String> {
            if v.is_finite() && (lo..=hi).contains(&v) {
                Ok(())
            } else {
                Err(format!("{name} {v} must be within {lo}..{hi}"))
            }
        };
        unit("graphics.render_scale", g.render_scale, 0.5, 1.0)?;
        unit("graphics.min_render_scale", g.min_render_scale, 0.5, 1.0)?;
        if !TARGETS.contains(&g.target_fps) {
            return Err(format!(
                "graphics.target_fps {}: use one of {TARGETS:?} (0 is off)",
                g.target_fps
            ));
        }
        let s = &self.sound;
        for (name, v) in s.named() {
            unit(&format!("sound.{name}"), v, 0.0, 1.0)?;
        }
        unit("voice.friends", self.voice.friends, 0.0, 1.0)?;
        let c = &self.controls;
        unit(
            "controls.look_speed",
            c.look_speed,
            LOOK_SPEED.0,
            LOOK_SPEED.1,
        )?;
        let mut used: BTreeMap<String, String> = BTreeMap::new();
        for (id, name) in &c.keys {
            if Action::from_id(id).is_none() {
                return Err(format!("controls.keys: no action `{id}`"));
            }
            if Key::from_name(name).is_none() {
                return Err(format!("controls.keys.{id}: no key `{name}`"));
            }
        }
        let keys = c.keys();
        for a in Action::all() {
            let k = keys.get(a).as_str().to_string();
            if let Some(other) = used.insert(k.clone(), a.id()) {
                return Err(format!(
                    "controls.keys: `{k}` is bound to both {other} and {}",
                    a.id()
                ));
            }
        }
        Ok(())
    }

    /// Reads `path`; a missing file gives the defaults.
    pub fn load(path: &Path) -> Result<Options, String> {
        if !path.try_exists().map_err(|e| format!("{}: {e}", path.display()))? {
            return Ok(Options::default());
        }
        let mut o: Options = solvane_base::files::read_json(path).map_err(|e| {
            format!("{e} (fix it, or delete the file to start from the default settings)")
        })?;
        // The bars had eight slots until 1.408: 9 and 0 may do something else.
        for new in [Action::Voice, Action::Ability(9), Action::Ability(10)] {
            o.controls.make_room(new);
        }
        o.check().map_err(|e| {
            format!(
                "{}: {e} (fix it, or delete the file to start from the default settings)",
                path.display()
            )
        })?;
        Ok(o)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        self.check()?;
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        solvane_base::files::write_whole(path, &text, 0)
    }

    pub fn quality(&self) -> Quality {
        Quality::from_name(&self.graphics.quality).unwrap_or(Quality::High)
    }

    /// Engine's start-up settings with these applied (what can only be set
    /// before the window opens comes from here; the rest again by `apply`).
    pub fn startup(&self, s: Settings) -> Settings {
        let g = &self.graphics;
        let s = s
            .fullscreen(self.display.full_screen())
            .vsync(self.display.vsync)
            .quality(self.quality())
            .taa(g.taa)
            .render_scale(g.render_scale)
            .min_render_scale(g.min_render_scale)
            .ground_store(g.stored_ground);
        if g.target_fps > 0 {
            s.target_fps(g.target_fps as f32)
        } else {
            s
        }
    }

    /// Display and graphics into the world (at the start, and after a change
    /// on the Settings screen). Only what differs is set, so the automatic
    /// resolution keeps its place when nothing of it changed.
    pub fn apply_view(&self, world: &mut World, before: Option<&Options>) -> EngineResult<()> {
        let d = &self.display;
        let g = &self.graphics;
        if world.fullscreen() != d.full_screen() {
            world.set_fullscreen(d.full_screen());
        }
        if world.vsync() != d.vsync {
            world.set_vsync(d.vsync);
        }
        if before.is_none_or(|b| b.graphics.quality != g.quality) {
            world.set_quality(self.quality());
        }
        if world.taa() != g.taa {
            world.set_taa(g.taa);
        }
        if world.ground_store() != g.stored_ground {
            world.set_ground_store(g.stored_ground);
        }
        let tuning = before.is_none_or(|b| {
            b.graphics.render_scale != g.render_scale
                || b.graphics.target_fps != g.target_fps
                || b.graphics.min_render_scale != g.min_render_scale
                || b.graphics.quality != g.quality
        });
        if tuning {
            // The ceiling first: the tuner starts from it.
            world.set_render_scale(g.render_scale);
            world.set_min_render_scale(g.min_render_scale);
            world.set_target_fps((g.target_fps > 0).then_some(g.target_fps as f32))?;
        }
        Ok(())
    }
}

impl Levels {
    /// The levels by name (for checks and the screen).
    pub fn named(&self) -> [(&'static str, f32); 6] {
        [
            ("master", self.master),
            ("soundtrack", self.soundtrack),
            ("bard", self.bard),
            ("effects", self.effects),
            ("ambience", self.ambience),
            ("interface", self.interface),
        ]
    }

    /// The perceived loudness a slider at `k` (0..1) means, as a gain: a
    /// curve, so the middle of the slider sounds about half as loud.
    pub fn gain(k: f32) -> f32 {
        let k = k.clamp(0.0, 1.0);
        k * k
    }
}

/// Where the settings are kept: `SOLVANE_OPTIONS`, else `options.json`
/// beside the saves. `None` in a test run without `SOLVANE_OPTIONS`: it
/// plays on the defaults and keeps nothing.
pub fn path(save_root: &Path, test_run: bool) -> Option<PathBuf> {
    if let Some(p) = engine::env::path("SOLVANE_OPTIONS") {
        return Some(p);
    }
    (!test_run).then(|| save_root.join(FILE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wilderness_presets_read_legacy_options_and_round_trip() {
        use solvane_areas::overland_cells::Population;
        let mut o: Options = serde_json::from_str("{}").unwrap();
        assert_eq!(o.population, Population::Normal);
        for (old, value) in [(1, Population::Low), (6, Population::Low), (7, Population::Normal), (10, Population::Normal)] {
            let legacy = serde_json::json!({"population": old});
            assert_eq!(serde_json::from_value::<Options>(legacy).unwrap().population, value);
        }
        for value in Population::ALL {
            o.population = value;
            let saved = serde_json::to_string(&o).unwrap();
            assert_eq!(serde_json::from_str::<Options>(&saved).unwrap().population, value);
        }
        for value in solvane_rules::XpRate::ALL {
            o.xp_rate = value;
            let saved = serde_json::to_string(&o).unwrap();
            assert_eq!(serde_json::from_str::<Options>(&saved).unwrap().xp_rate, value);
        }
    }

    #[test]
    fn interface_guidance_defaults_on_for_existing_profiles_and_persists_off() {
        let mut o: Options = serde_json::from_str(r#"{"interface":{"show_fps":true}}"#).unwrap();
        assert!(o.interface.onboarding_tips);
        o.interface.onboarding_tips = false;
        assert!(o.interface.map_peril);
        o.interface.map_peril = false;
        assert!(o.interface.quest_signs);
        assert!(!o.interface.locked_quests);
        o.interface.quest_signs = false;
        o.interface.locked_quests = true;
        let saved = serde_json::to_string(&o).unwrap();
        assert_eq!(serde_json::from_str::<Options>(&saved).unwrap(), o);
    }

    #[test]
    fn data_controls_set_defaults_and_reject_conflicts() {
        let ui: solvane_rules::endgame::UiFile =
            serde_json::from_str(include_str!("../../data/ui.json")).unwrap();
        let mut rows = ui.controls.keyboard_mouse;
        rows.get_mut("jump").unwrap().1 = "Y".into();
        assert_eq!(bindings(&rows).unwrap()[&Action::Jump].1, Key::Y);
        let other = rows["forward"].1.clone();
        rows.get_mut("jump").unwrap().1 = other;
        assert!(bindings(&rows).is_err());
    }

    #[test]
    fn default_keys_never_share_and_sit_is_on_x() {
        let ui: serde_json::Value =
            serde_json::from_str(include_str!("../../data/ui.json")).unwrap();
        let bars = &ui["controls"]["hotbars"];
        assert_eq!(bars["bars"], solvane_rules::bars::BARS);
        assert_eq!(bars["slots"], SLOTS);
        let all = Action::all();
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a.default_key(), b.default_key(), "{a:?} and {b:?}");
            }
        }
        assert_eq!(Action::Sit.default_key(), Key::X);
        assert_eq!(Action::Ride.default_key(), Key::H);
    }

    #[test]
    fn defaults_check_and_round_trip() {
        let o = Options::default();
        o.check().unwrap();
        let text = serde_json::to_string(&o).unwrap();
        let back: Options = serde_json::from_str(&text).unwrap();
        assert_eq!(o, back);
        // An empty file of an older game keeps the defaults.
        let empty: Options = serde_json::from_str("{}").unwrap();
        assert_eq!(empty, o);
        // Full screen by default, also for a file from before 0.279 that
        // said "fullscreen": false; a window once chosen is kept.
        assert!(o.display.full_screen());
        let old: Options = serde_json::from_str(r#"{"display":{"fullscreen":false}}"#).unwrap();
        assert!(old.display.full_screen());
        let mut w = Options::default();
        w.display.set_full_screen(false);
        let text = serde_json::to_string(&w).unwrap();
        assert!(!text.contains("\"fullscreen\""), "{text}");
        assert!(!serde_json::from_str::<Options>(&text)
            .unwrap()
            .display
            .full_screen());
    }

    #[test]
    fn bad_values_are_named() {
        let mut o = Options::default();
        o.graphics.render_scale = 0.3;
        assert!(o.check().unwrap_err().contains("render_scale"));
        let mut o = Options::default();
        o.sound.bard = 1.5;
        assert!(o.check().unwrap_err().contains("sound.bard"));
        let mut o = Options::default();
        o.controls.keys.insert("jump".into(), "NoSuchKey".into());
        assert!(o.check().unwrap_err().contains("NoSuchKey"));
        let mut o = Options::default();
        o.controls.keys.insert("jump".into(), "W".into());
        assert!(o.check().unwrap_err().contains("bound to both"));
        assert!(serde_json::from_str::<Options>(r#"{"sound":{"lute":1}}"#).is_err());
    }

    #[test]
    fn auto_attack_is_a_bindable_key_on_backtick() {
        // Every default key is its own (no key does two things).
        let all = Action::all();
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a.default_key(), b.default_key(), "{a:?} and {b:?}");
            }
        }
        assert_eq!(Action::AutoAttack.default_key(), Key::Backtick);
        let mut o = Options::default();
        o.controls.bind(Action::AutoAttack, Key::T);
        o.check().unwrap();
        let back: Options = serde_json::from_str(&serde_json::to_string(&o).unwrap()).unwrap();
        assert_eq!(back.controls.keys().get(Action::AutoAttack), Key::T);
    }

    #[test]
    fn binding_a_used_key_swaps() {
        let mut c = Controls::default();
        c.bind(Action::Jump, Key::W);
        let k = c.keys();
        assert_eq!(k.get(Action::Jump), Key::W);
        assert_eq!(k.get(Action::Forward), Key::Space);
        // Back to the defaults: nothing stored.
        c.bind(Action::Jump, Key::Space);
        assert!(c.keys.is_empty(), "{:?}", c.keys);
        let o = Options {
            controls: c,
            ..Options::default()
        };
        o.check().unwrap();
    }

    #[test]
    fn a_key_chosen_before_voice_came_stays_and_voice_takes_another() {
        let dir = std::env::temp_dir().join(format!("solvane-voice-key-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join(FILE);
        std::fs::write(&p, r#"{"controls":{"keys":{"jump":"V","ride":"Y"}}}"#).unwrap();
        let o = Options::load(&p).unwrap();
        let keys = o.controls.keys();
        assert_eq!((keys.get(Action::Jump), keys.get(Action::Ride)), (Key::V, Key::Y));
        assert_eq!(keys.get(Action::Voice), Key::T);
        assert_eq!((o.voice.microphone, o.voice.device.clone()), (Mic::Hold, None));
        // Written and read again, nothing moves.
        o.save(&p).unwrap();
        assert_eq!(Options::load(&p).unwrap(), o);
        assert!(serde_json::from_str::<Options>(r#"{"voice":{"microphone":"loud"}}"#).is_err());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn keys_chosen_before_ten_slots_came_stay_and_the_new_slots_take_others() {
        let mut c = Controls::default();
        for (action, key) in [("jump", "9"), ("ride", "0"), ("map", "Y"), ("sit", "T"), ("gate", "P")] {
            c.keys.insert(action.into(), key.into());
        }
        let before = c.keys();
        for new in [Action::Ability(9), Action::Ability(10)] {
            c.make_room(new);
        }
        let keys = c.keys();
        for a in Action::all().into_iter().filter(|a| !matches!(a, Action::Ability(9 | 10))) {
            assert_eq!(keys.get(a), before.get(a), "{a:?}");
        }
        Options { controls: c, ..Options::default() }.check().unwrap();
        assert_eq!(Action::Ability(10).default_key(), Key::Digit0);
    }

    #[test]
    fn missing_file_is_defaults_and_save_loads_back() {
        let dir = std::env::temp_dir().join(format!("solvane-options-{}", std::process::id()));
        let p = dir.join(FILE);
        assert_eq!(Options::load(&p).unwrap(), Options::default());
        let mut o = Options::default();
        o.sound.bard = 0.4;
        o.graphics.target_fps = 30;
        o.controls.bind(Action::Map, Key::N);
        o.save(&p).unwrap();
        assert_eq!(Options::load(&p).unwrap(), o);
        std::fs::write(&p, "{ not json").unwrap();
        assert!(Options::load(&p).unwrap_err().contains(FILE));
        std::fs::remove_dir_all(&dir).ok();
    }
}
