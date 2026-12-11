//! The cheat menu (Ctrl+Shift+F12): every testing power in one window on the
//! moon-glass skin, out of the game menu (Arnd 2026-12-11: "a cheat menu ...
//! that has all the GM functions + Level set. Make aggro off a toggle there
//! ... be able to show logs as well").
//!
//! Three pages: **Player** (Aggro Off, god mode, the GM powers on the bar,
//! the Gate, Windstride, heal, kill the target, set the level, spawn a mob),
//! **World** (time of day, weather, teleport to coordinates, reveal the map,
//! the stats overlay) and **Logs** (the game's console lines, the message
//! feed, this session's `hitch.log`, and the frame and video memory
//! numbers). The menu only draws and reports what was picked
//! ([`CheatPick`]); `main.rs` carries it out, and everything that changes
//! the rules goes to the host as an [`Intent::Cheat`](crate::intent::Intent).
//! See `systems/CHEATS.md`.

use crate::intent::Cheat;
use crate::weather::WeatherOverride;
use engine::egui::{pos2, vec2, Align2, Key, Rect};
use engine::prelude::*;
use engine::ui_skin::ButtonKind;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};

/// What was picked this frame.
#[derive(Clone, Debug, PartialEq)]
pub enum CheatPick {
    /// A cheat for the host.
    Cheat(Cheat),
    /// The GM powers (data/gm.json) on the bar, or off it.
    Gm(bool),
    /// Open the Gate's list of places (switches the GM powers on first).
    Gate,
    /// Use the GM power Windstride (switches the GM powers on first).
    Windstride,
    /// Set the world clock to this hour (0..24) of the day.
    Hour(f32),
    /// One hour later (as F8).
    HourLater,
    /// Force a weather, or `None` for the regions' own.
    Weather(Option<WeatherOverride>),
    /// Put the player at map x, z (on the land there).
    Teleport { x: f32, z: f32 },
    /// Chart the whole map and find every place.
    RevealMap,
    /// The frame and memory numbers on the right edge of the screen, or not.
    Stats(bool),
}

/// What the menu shows of the game (read only).
pub struct CheatView<'a> {
    pub gm: bool,
    pub aggro_off: bool,
    pub god: bool,
    pub level: u32,
    pub level_cap: u32,
    /// The target's name, if there is one.
    pub target: Option<String>,
    /// "Day 3, 21:40".
    pub clock: String,
    pub hour: f32,
    pub weather: Option<WeatherOverride>,
    pub feet: [f32; 3],
    /// The message feed (the HUD's log), oldest first.
    pub messages: &'a [(String, &'static str)],
    /// The frame and memory lines ([`stats_lines`]).
    pub stats: &'a [String],
    /// The Gate's key, by name ("G").
    pub gate_key: &'a str,
    /// Solo or hosting: the world clock and weather are this machine's.
    pub owns_world: bool,
}

const PAGES: [&str; 3] = ["Player", "World", "Logs"];
const LOGS: [&str; 4] = ["Game log", "Messages", "hitch.log", "Frame and memory"];
const WEATHERS: [&str; 6] = ["Regions", "Clear", "Overcast", "Rain", "Squall", "Star-ash"];
/// Log lines on one page.
const ROWS: usize = 22;

/// The cheat menu's own state (see the module docs).
pub struct CheatUi {
    pub open: bool,
    /// The frame and memory overlay is on.
    pub stats: bool,
    page: usize,
    log: usize,
    /// Lines back from the newest.
    back: usize,
    level: f32,
    hour: f32,
    mob_level: f32,
    creature: String,
    x: String,
    z: String,
    hitch_path: PathBuf,
    hitch: Vec<String>,
    hitch_wait: Option<Receiver<Vec<String>>>,
    /// Just opened: the sliders and fields start at where the player is.
    fresh: bool,
    /// The last thing done, shown at the bottom.
    pub said: String,
}

impl CheatUi {
    pub fn new(hitch_path: PathBuf) -> CheatUi {
        CheatUi {
            open: false,
            stats: false,
            page: 0,
            log: 0,
            back: 0,
            level: 1.0,
            hour: 12.0,
            mob_level: 1.0,
            creature: "redjaw_scout".into(),
            x: String::new(),
            z: String::new(),
            hitch_path,
            hitch: vec![],
            hitch_wait: None,
            fresh: true,
            said: String::new(),
        }
    }

    /// Opens the menu on a page by name (`player`, `world`, `logs`), for
    /// pictures of it (`SOLVANE_CHEAT_SHOT`). An unknown name is an error.
    pub fn show(&mut self, page: &str) -> Result<(), String> {
        self.page = match page {
            "player" => 0,
            "world" => 1,
            "logs" => 2,
            _ => {
                return Err(format!(
                    "SOLVANE_CHEAT_SHOT={page:?}: use player, world or logs"
                ))
            }
        };
        self.open = true;
        self.fresh = true;
        Ok(())
    }

    /// Ctrl+Shift+F12 opens and shuts the menu, Escape shuts it. Returns
    /// true when this frame's Escape was the menu's.
    pub fn keys(&mut self, frame: &Frame) -> bool {
        let (toggle, esc) = frame.ui.ctx().input(|i| {
            (
                i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(Key::F12),
                i.key_pressed(Key::Escape),
            )
        });
        if toggle {
            self.open = !self.open;
            self.fresh = true;
        }
        if self.open && esc {
            self.open = false;
            return true;
        }
        false
    }

    /// Reads the tail of `hitch.log` on a background thread (the main
    /// thread never reads files while the game plays).
    fn read_hitch_log(&mut self) {
        let path = self.hitch_path.clone();
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            crate::glog!("solvane: cheat menu reads {}", path.display());
            let lines = match std::fs::read(&path) {
                Ok(bytes) => {
                    let tail = &bytes[bytes.len().saturating_sub(256 * 1024)..];
                    let text = String::from_utf8_lossy(tail);
                    let mut v: Vec<String> = text.lines().map(str::to_string).collect();
                    if v.is_empty() {
                        v.push("(no slow frames this session)".into());
                    }
                    v
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    vec!["(no hitch.log: no slow frames this session)".into()]
                }
                Err(e) => vec![format!("cannot read {}: {e}", path.display())],
            };
            let _ = tx.send(lines);
        });
        self.hitch_wait = Some(rx);
    }

    /// Draws the menu (when open) and returns what was picked.
    pub fn draw(
        &mut self,
        frame: &Frame,
        skin: &UiSkin,
        now: f32,
        v: &CheatView,
    ) -> Option<CheatPick> {
        if let Some(rx) = &self.hitch_wait {
            if let Ok(lines) = rx.try_recv() {
                self.hitch = lines;
                self.hitch_wait = None;
            }
        }
        if !self.open {
            return None;
        }
        if self.fresh {
            self.fresh = false;
            self.level = v.level as f32;
            self.mob_level = v.level as f32;
            self.hour = v.hour;
            self.x = format!("{:.0}", v.feet[0]);
            self.z = format!("{:.0}", v.feet[2]);
        }
        let ui = frame.ui.skin(skin, now).design_height(900.0);
        let s = ui.size();
        // Dimmed behind, so the HUD does not show through the glass.
        ui.dim(0.6);
        let panel = Rect::from_center_size(pos2(s.x * 0.5, s.y * 0.5), vec2(940.0, 700.0));
        ui.block("cheat_menu", panel);
        ui.titled_panel(panel, "Cheats (Ctrl+Shift+F12)");
        let mut page = self.page;
        let tabs = Rect::from_min_size(
            pos2(panel.min.x + 40.0, panel.min.y + 70.0),
            vec2(860.0, 38.0),
        );
        if ui.choice("cheat_page", tabs, &PAGES, &mut page) {
            self.page = page;
            self.back = 0;
            if page == 2 && self.log == 2 {
                self.read_hitch_log();
            }
        }
        let top = panel.min.y + 130.0;
        let left = panel.min.x + 40.0;
        let right = panel.min.x + 490.0;
        let row =
            |x: f32, k: f32, w: f32| Rect::from_min_size(pos2(x, top + k * 58.0), vec2(w, 46.0));
        let switch = |on: bool| {
            if on {
                ButtonKind::Primary
            } else {
                ButtonKind::Normal
            }
        };
        let mut pick = None;
        match self.page {
            0 => {
                let on_off = |on: bool| if on { "on" } else { "off" };
                let b = |id: &str, k: f32, label: &str, kind: ButtonKind, enabled: bool| {
                    ui.button(("cheat", id), row(left, k, 410.0), label, kind, enabled)
                        .clicked
                };
                if b(
                    "aggro",
                    0.0,
                    &format!("Aggro off: {}", on_off(v.aggro_off)),
                    switch(v.aggro_off),
                    true,
                ) {
                    pick = Some(CheatPick::Cheat(Cheat::AggroOff(!v.aggro_off)));
                }
                if b(
                    "god",
                    1.0,
                    &format!("God mode: {}", on_off(v.god)),
                    switch(v.god),
                    true,
                ) {
                    pick = Some(CheatPick::Cheat(Cheat::God(!v.god)));
                }
                if b(
                    "gm",
                    2.0,
                    &format!("GM powers on the bar: {}", on_off(v.gm)),
                    switch(v.gm),
                    true,
                ) {
                    pick = Some(CheatPick::Gm(!v.gm));
                }
                if b(
                    "gate",
                    3.0,
                    &format!("Gate to a test place ({})", v.gate_key),
                    ButtonKind::Normal,
                    true,
                ) {
                    pick = Some(CheatPick::Gate);
                }
                if b(
                    "wind",
                    4.0,
                    "Windstride (run x3 for an hour)",
                    ButtonKind::Normal,
                    true,
                ) {
                    pick = Some(CheatPick::Windstride);
                }
                if b(
                    "heal",
                    5.0,
                    "Health and power full",
                    ButtonKind::Normal,
                    true,
                ) {
                    pick = Some(CheatPick::Cheat(Cheat::Heal));
                }
                let kill = match &v.target {
                    Some(t) => format!("Kill {t}"),
                    None => "Kill the target (none)".into(),
                };
                if b("kill", 6.0, &kill, ButtonKind::Danger, v.target.is_some()) {
                    pick = Some(CheatPick::Cheat(Cheat::KillTarget));
                }
                // Level.
                let cap = v.level_cap.max(1) as f32;
                let mut level = self.level.clamp(1.0, cap);
                let lv = level.round() as u32;
                ui.slider(
                    "cheat_level",
                    row(right, 0.0, 410.0),
                    "Level",
                    &format!("{lv} (now {})", v.level),
                    &mut level,
                    1.0..=cap,
                );
                self.level = level;
                if ui
                    .button(
                        "cheat_set_level",
                        row(right, 1.0, 410.0),
                        &format!("Set level {lv}"),
                        ButtonKind::Primary,
                        lv != v.level,
                    )
                    .clicked
                {
                    pick = Some(CheatPick::Cheat(Cheat::SetLevel(lv)));
                }
                // A mob ahead.
                ui.label(
                    pos2(right, top + 2.6 * 58.0),
                    Align2::LEFT_TOP,
                    "Spawn a mob 6 m ahead (bestiary id)",
                    "caption",
                );
                ui.text_field(
                    "cheat_creature",
                    row(right, 3.0, 410.0),
                    &mut self.creature,
                    "redjaw_scout",
                    48,
                );
                let mut ml = self.mob_level.clamp(1.0, cap);
                let mlv = ml.round() as u32;
                ui.slider(
                    "cheat_mob_level",
                    row(right, 4.0, 410.0),
                    "Mob level",
                    &mlv.to_string(),
                    &mut ml,
                    1.0..=cap,
                );
                self.mob_level = ml;
                let creature = self.creature.trim().to_string();
                if ui
                    .button(
                        "cheat_spawn",
                        row(right, 5.0, 410.0),
                        "Spawn",
                        ButtonKind::Normal,
                        !creature.is_empty(),
                    )
                    .clicked
                {
                    pick = Some(CheatPick::Cheat(Cheat::Spawn {
                        creature,
                        level: mlv,
                    }));
                }
            }
            1 => {
                let world_note = if v.owns_world { "" } else { " (the host's)" };
                let mut hour = self.hour.rem_euclid(24.0);
                let minutes = (hour * 60.0).round() as u32 % (24 * 60);
                ui.slider(
                    "cheat_hour",
                    row(left, 0.0, 410.0),
                    &format!("Time of day{world_note}: {}", v.clock),
                    &format!("{:02}:{:02}", minutes / 60, minutes % 60),
                    &mut hour,
                    0.0..=23.99,
                );
                self.hour = hour;
                let half = |k: f32, second: bool| {
                    let r = row(left, k, 200.0);
                    if second {
                        r.translate(vec2(210.0, 0.0))
                    } else {
                        r
                    }
                };
                if ui
                    .button(
                        "cheat_set_hour",
                        half(1.0, false),
                        "Set the time",
                        ButtonKind::Primary,
                        v.owns_world,
                    )
                    .clicked
                {
                    pick = Some(CheatPick::Hour(hour));
                }
                if ui
                    .button(
                        "cheat_hour_on",
                        half(1.0, true),
                        "One hour on (F8)",
                        ButtonKind::Normal,
                        v.owns_world,
                    )
                    .clicked
                {
                    pick = Some(CheatPick::HourLater);
                }
                ui.label(
                    pos2(left, top + 2.15 * 58.0),
                    Align2::LEFT_TOP,
                    "Weather",
                    "caption",
                );
                let mut wx = match v.weather {
                    None => 0,
                    Some(WeatherOverride::Clear) => 1,
                    Some(WeatherOverride::Overcast) => 2,
                    Some(WeatherOverride::Rain) => 3,
                    Some(WeatherOverride::Squall) => 4,
                    Some(WeatherOverride::StarAsh) => 5,
                };
                let wrow = Rect::from_min_size(pos2(left, top + 2.55 * 58.0), vec2(860.0, 40.0));
                if ui.choice("cheat_weather", wrow, &WEATHERS, &mut wx) {
                    pick = Some(CheatPick::Weather(match wx {
                        1 => Some(WeatherOverride::Clear),
                        2 => Some(WeatherOverride::Overcast),
                        3 => Some(WeatherOverride::Rain),
                        4 => Some(WeatherOverride::Squall),
                        5 => Some(WeatherOverride::StarAsh),
                        _ => None,
                    }));
                }
                // Teleport.
                ui.label(
                    pos2(left, top + 3.6 * 58.0),
                    Align2::LEFT_TOP,
                    &format!(
                        "Teleport to map x, z (you are at {:.0}, {:.0}; height {:.0})",
                        v.feet[0], v.feet[2], v.feet[1]
                    ),
                    "caption",
                );
                let k = 4.0;
                ui.text_field(
                    "cheat_x",
                    Rect::from_min_size(pos2(left, top + k * 58.0), vec2(200.0, 46.0)),
                    &mut self.x,
                    "x",
                    12,
                );
                ui.text_field(
                    "cheat_z",
                    Rect::from_min_size(pos2(left + 210.0, top + k * 58.0), vec2(200.0, 46.0)),
                    &mut self.z,
                    "z",
                    12,
                );
                let at = (self.x.trim().parse::<f32>(), self.z.trim().parse::<f32>());
                let ok = matches!(at, (Ok(x), Ok(z)) if x.is_finite() && z.is_finite());
                if ui
                    .button(
                        "cheat_go",
                        row(left + 420.0, k, 160.0),
                        "Go",
                        ButtonKind::Primary,
                        ok,
                    )
                    .clicked
                {
                    if let (Ok(x), Ok(z)) = at {
                        pick = Some(CheatPick::Teleport { x, z });
                    }
                }
                ui.label(
                    pos2(left + 600.0, top + k * 58.0 + 23.0),
                    Align2::LEFT_CENTER,
                    &format!("Named places: Gate ({})", v.gate_key),
                    "quiet",
                );
                if ui
                    .button(
                        "cheat_reveal",
                        row(left, 5.2, 410.0),
                        "Reveal the whole map",
                        ButtonKind::Normal,
                        true,
                    )
                    .clicked
                {
                    pick = Some(CheatPick::RevealMap);
                }
                let stats_label =
                    format!("Stats overlay: {}", if self.stats { "on" } else { "off" });
                if ui
                    .button(
                        "cheat_stats",
                        row(right, 5.2, 410.0),
                        &stats_label,
                        switch(self.stats),
                        true,
                    )
                    .clicked
                {
                    self.stats = !self.stats;
                    pick = Some(CheatPick::Stats(self.stats));
                }
            }
            _ => {
                let mut log = self.log;
                let lrow = Rect::from_min_size(pos2(left, top - 6.0), vec2(860.0, 36.0));
                if ui.choice("cheat_log", lrow, &LOGS, &mut log) {
                    self.log = log;
                    self.back = 0;
                    if log == 2 {
                        self.read_hitch_log();
                    }
                }
                let lines: Vec<String> = match self.log {
                    0 => crate::game_log::lines(),
                    1 => v.messages.iter().map(|(l, _)| l.clone()).collect(),
                    2 if self.hitch_wait.is_some() => vec!["reading hitch.log ...".into()],
                    2 => self.hitch.clone(),
                    _ => v.stats.to_vec(),
                };
                let n = lines.len();
                self.back = self.back.min(n.saturating_sub(ROWS));
                let end = n - self.back;
                let start = end.saturating_sub(ROWS);
                for (k, l) in lines[start..end].iter().enumerate() {
                    let text: String = if l.chars().count() > 130 {
                        l.chars().take(129).chain(std::iter::once('…')).collect()
                    } else {
                        l.clone()
                    };
                    ui.label(
                        pos2(left, top + 42.0 + k as f32 * 19.0),
                        Align2::LEFT_TOP,
                        &text,
                        "log",
                    );
                }
                if n == 0 {
                    ui.label(
                        pos2(left, top + 42.0),
                        Align2::LEFT_TOP,
                        "(nothing yet)",
                        "quiet",
                    );
                }
                let foot = panel.max.y - 66.0;
                let small =
                    |k: f32| Rect::from_min_size(pos2(left + k * 150.0, foot), vec2(140.0, 40.0));
                if ui
                    .button(
                        "cheat_older",
                        small(0.0),
                        "Older",
                        ButtonKind::Normal,
                        start > 0,
                    )
                    .clicked
                {
                    self.back += ROWS;
                }
                if ui
                    .button(
                        "cheat_newer",
                        small(1.0),
                        "Newer",
                        ButtonKind::Normal,
                        self.back > 0,
                    )
                    .clicked
                {
                    self.back = self.back.saturating_sub(ROWS);
                }
                if ui
                    .button(
                        "cheat_newest",
                        small(2.0),
                        "Newest",
                        ButtonKind::Normal,
                        self.back > 0,
                    )
                    .clicked
                {
                    self.back = 0;
                }
                if self.log == 2
                    && ui
                        .button(
                            "cheat_reread",
                            small(3.0),
                            "Read again",
                            ButtonKind::Normal,
                            self.hitch_wait.is_none(),
                        )
                        .clicked
                {
                    self.read_hitch_log();
                }
                ui.label(
                    pos2(left + 620.0, foot + 20.0),
                    Align2::LEFT_CENTER,
                    &format!("{}-{} of {n}", start + (n > 0) as usize, end),
                    "quiet",
                );
            }
        }
        if self.page != 2 && !self.said.is_empty() {
            ui.label(
                pos2(panel.center().x, panel.max.y - 34.0),
                Align2::CENTER_CENTER,
                &self.said,
                "value",
            );
        }
        if ui
            .button(
                "cheat_close",
                Rect::from_min_size(
                    pos2(panel.max.x - 150.0, panel.min.y + 18.0),
                    vec2(110.0, 36.0),
                ),
                "Close",
                ButtonKind::Normal,
                true,
            )
            .clicked
        {
            self.open = false;
        }
        pick
    }
}

/// The frame and memory numbers: frame rate, frame time, what the world
/// holds and the video memory (Engine's resource census; its GPU half is
/// counted about twice a second). For the overlay and the Logs page.
pub fn stats_lines(world: &World, frame: &Frame) -> Vec<String> {
    let c = world.resource_census();
    let g = &c.gpu;
    let mut v = vec![
        format!(
            "{:.0} fps, {:.1} ms this frame",
            frame.fps,
            frame.dt * 1000.0
        ),
        format!(
            "{} entities, {} animated, {} bodies, {} lamps, {} sounds playing",
            c.entities, c.animated, c.bodies, c.lamps, c.sound_voices
        ),
    ];
    if g.vram_budget_mib > 0 {
        v.push(format!(
            "video memory: {} of {} MiB the driver allows",
            g.vram_used_mib, g.vram_budget_mib
        ));
    }
    v.push(format!(
        "GPU: meshes {} MiB, textures {} MiB, characters {} MiB, all buffers {} MiB, all textures {} MiB",
        g.mesh_mib, g.texture_mib, g.character_mib, g.buffer_mib, g.all_texture_mib
    ));
    v.push(format!(
        "GPU: {} meshes, {} batches, {} textures, {} skinned, {} geometry pages",
        g.meshes, g.batches, g.textures, g.skinned, g.geometry_pages
    ));
    v
}
