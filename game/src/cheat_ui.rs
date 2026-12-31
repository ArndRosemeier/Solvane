//! The cheat menu (Ctrl+Shift+F12): every testing power in one window on the
//! moon-glass skin, out of the game menu (Arnd 2026-12-11: "a cheat menu ...
//! that has all the GM functions + Level set. Make aggro off a toggle there
//! ... be able to show logs as well").
//!
//! Four pages: **Player** (Aggro Off, god mode, the GM powers on the bar,
//! the Gate, Windstride, heal, kill the target, die, set the level, spawn a
//! mob, learn the augments, give a named item, respawn the slain mobs),
//! **World** (time of day, weather, teleport by coordinates or entrance, reveal the map,
//! the stats overlay), **Library** (named items, mobs and abilities, from
//! the rules as loaded: `library.rs`) and **Logs** (the game's console lines, the message
//! feed, this session's `hitch.log`, and the frame and video memory
//! numbers). The menu only draws and reports what was picked
//! ([`CheatPick`]); `main.rs` carries it out, and everything that changes
//! the rules goes to the host as an [`Intent::Cheat`](crate::intent::Intent).
//! See `systems/CHEATS.md`.

use crate::host::overland::OverlandStreamer;
use crate::intent::Cheat;
use crate::weather::WeatherOverride;
use engine::egui::{pos2, vec2, Align2, Key, Rect};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, SkinUi, Window};
use solvane_rules::happenings::{EventsFile, Kind};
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
    /// A world event now (`data/events.json`).
    Event(Kind),
    /// Something big through this region's wild now (`great` in its file).
    Great,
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
    pub messages: &'a [(String, crate::view::Tone)],
    /// The frame and memory lines ([`stats_lines`]).
    pub stats: &'a [String],
    /// The Library's tables (built from the rules at start).
    pub library: &'a crate::library::Library,
    /// The Gate's key, by name ("G").
    pub gate_key: &'a str,
    /// The GM Gate: its Dungeons lines, and the ground checks it uses.
    pub gate: &'a crate::gate::Gate,
    /// Solo or hosting: the world clock and weather are this machine's.
    pub owns_world: bool,
}

const PAGES: [&str; 4] = ["Player", "World", "Library", "Logs"];
const SHELVES: [&str; 3] = ["Items", "Mobs", "Abilities"];
/// Library rows on one page.
const LIB_ROWS: usize = 19;
const LOGS: [&str; 4] = ["Game log", "Messages", "hitch.log", "Frame and memory"];
const WEATHERS: [&str; 9] = ["Regions", "Clear", "Overcast", "Rain", "Squall", "Storm", "Star-ash", "Fog", "Dust"];
/// Log lines on one page.
const ROWS: usize = 22;

/// The cheat menu's own state (see the module docs).
pub struct CheatUi {
    pub open: bool,
    /// The frame and memory overlay is on.
    pub stats: bool,
    page: usize,
    entrance_page: usize,
    log: usize,
    /// Lines back from the newest.
    back: usize,
    level: f32,
    hour: f32,
    mob_level: f32,
    creature: String,
    /// A named item to give (id or name).
    give: String,
    x: String,
    z: String,
    hitch_path: PathBuf,
    hitch: Vec<String>,
    hitch_wait: Option<Receiver<Vec<String>>>,
    /// The Library's shelf (items, mobs, abilities), filter, first row and
    /// first column shown.
    shelf: usize,
    filter: String,
    lib_row: usize,
    lib_col: usize,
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
            entrance_page: 0,
            log: 0,
            back: 0,
            level: 1.0,
            hour: 12.0,
            mob_level: 1.0,
            creature: "redjaw_scout".into(),
            give: String::new(),
            x: String::new(),
            z: String::new(),
            hitch_path,
            hitch: vec![],
            hitch_wait: None,
            shelf: 0,
            filter: String::new(),
            lib_row: 0,
            lib_col: 0,
            fresh: true,
            said: String::new(),
        }
    }

    /// Asks the host's own world for an event.
    pub fn call_event(&mut self, host: Option<&mut OverlandStreamer>, kind: Kind, events: &EventsFile) {
        let name = &events.kinds[&kind].name;
        let Some(host) = host else {
            self.said = format!("{name}: only the host of the game can bring it");
            return;
        };
        host.call_event(kind);
        self.said = format!("{name}: on its way");
    }

    /// Asks the host's own world for the next of this region's great things.
    pub fn call_great(&mut self, own: Option<&mut OverlandStreamer>, host: &mut crate::host::Host) {
        let called = own.and_then(|o| o.call_great(host, None));
        self.said = called.map_or("Nothing big lives in this region".into(), |id| {
            format!("{}: on its way", solvane_base::words::capital(&solvane_base::words::spaced(&id)))
        });
    }

    /// Says so when the event that was asked for has no place near here.
    pub fn watch_event(&mut self, host: Option<&mut OverlandStreamer>, events: &EventsFile) {
        if let Some(kind) = host.and_then(OverlandStreamer::take_event_nowhere) {
            let def = &events.kinds[&kind];
            self.said = format!("{}: no place near here yet. It needs {}.", def.name, def.needs);
        }
    }

    /// Opens the menu on a page by name (`player`, `world`, `logs`), for
    /// pictures of it (`SOLVANE_CHEAT_SHOT`). An unknown name is an error.
    pub fn show(&mut self, page: &str) -> Result<(), String> {
        self.page = match page {
            "player" => 0,
            "world" => 1,
            "library" | "items" => 2,
            "mobs" => {
                self.shelf = 1;
                2
            }
            "abilities" => {
                self.shelf = 2;
                2
            }
            "logs" => 3,
            _ => {
                return Err(format!(
                    "SOLVANE_CHEAT_SHOT={page:?}: use player, world, items, mobs, abilities or logs"
                ))
            }
        };
        self.open = true;
        self.fresh = true;
        Ok(())
    }

    /// Ctrl+Shift+F12 opens and shuts the menu (Escape and the close button
    /// shut it through its window).
    pub fn keys(&mut self, frame: &Frame) {
        let toggle = frame
            .ui
            .ctx()
            .input(|i| i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(Key::F12));
        if toggle {
            self.open = !self.open;
            self.fresh = true;
        }
    }

    /// Reads the tail of `hitch.log` on a background thread (the main
    /// thread never reads files while the game plays).
    fn read_hitch_log(&mut self) {
        let path = self.hitch_path.clone();
        let (tx, rx) = channel();
        engine::parallel::spawn_background("cheat menu log", move || {
            crate::gnote!("solvane: cheat menu reads {}", path.display());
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
        })
        .expect("start the cheat menu log thread");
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
        // Modal: dimmed behind, so the HUD does not show through the glass
        // and takes no clicks while the menu is open.
        let panel = Rect::from_center_size(pos2(s.x * 0.5, s.y * 0.5), vec2(940.0, 700.0));
        if ui
            .window(Window::titled("cheat_menu", panel, "Cheats (Ctrl+Shift+F12)").modal())
            .closed
        {
            self.open = false;
            return None;
        }
        let mut page = self.page;
        let tabs = Rect::from_min_size(
            pos2(panel.min.x + 40.0, panel.min.y + 70.0),
            vec2(860.0, 38.0),
        );
        if ui.choice("cheat_page", tabs, &PAGES, &mut page) {
            self.page = page;
            self.back = 0;
            if page == 3 && self.log == 2 {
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
                self.page_player(&ui, left, v, &mut pick, right, top, &row, &switch);
            }
            1 => {
                self.page_world(v, &ui, left, &mut pick, top, right, &row, &switch);
            }
            2 => self.library(frame, &ui, panel, top, v.library),
            _ => {
                self.page_logs(left, top, &ui, v, &panel);
            }
        }
        if self.page < 2 && !self.said.is_empty() {
            ui.label(
                pos2(panel.center().x, panel.max.y - 34.0),
                Align2::CENTER_CENTER,
                &self.said,
                "value",
            );
        }
        pick
    }

    /// The Player page: aggro, god, GM, Gate, kill and die switches, then the right column.
    #[allow(clippy::too_many_arguments)]
    fn page_player(
        &mut self,
        ui: &SkinUi<'_>,
        left: f32,
        v: &CheatView<'_>,
        pick: &mut Option<CheatPick>,
        right: f32,
        top: f32,
        row: &dyn Fn(f32, f32, f32) -> Rect,
        switch: &dyn Fn(bool) -> ButtonKind,
    ) {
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
            *pick = Some(CheatPick::Cheat(Cheat::AggroOff(!v.aggro_off)));
        }
        if b(
            "god",
            1.0,
            &format!("God mode: {}", on_off(v.god)),
            switch(v.god),
            true,
        ) {
            *pick = Some(CheatPick::Cheat(Cheat::God(!v.god)));
        }
        if b(
            "gm",
            2.0,
            &format!("GM powers on the bar: {}", on_off(v.gm)),
            switch(v.gm),
            true,
        ) {
            *pick = Some(CheatPick::Gm(!v.gm));
        }
        if b(
            "gate",
            3.0,
            &format!("Gate to a test place ({})", v.gate_key),
            ButtonKind::Normal,
            true,
        ) {
            *pick = Some(CheatPick::Gate);
        }
        if b(
            "wind",
            4.0,
            "Windstride (run x3 for an hour)",
            ButtonKind::Normal,
            true,
        ) {
            *pick = Some(CheatPick::Windstride);
        }
        if b(
            "heal",
            5.0,
            "Health and power full",
            ButtonKind::Normal,
            true,
        ) {
            *pick = Some(CheatPick::Cheat(Cheat::Heal));
        }
        // The target, killed or brought to half health, side by side.
        let kill = match &v.target {
            Some(t) => format!("Kill {t}"),
            None => "Kill the target".into(),
        };
        let half = row(left, 6.0, 200.0);
        let halve = half.translate(vec2(210.0, 0.0));
        let (some, danger) = (v.target.is_some(), ButtonKind::Danger);
        if ui.button(("cheat", "kill"), half, &kill, danger, some).clicked {
            *pick = Some(CheatPick::Cheat(Cheat::KillTarget));
        }
        if ui.button(("cheat", "halve"), halve, "Halve its health", danger, some).clicked {
            *pick = Some(CheatPick::Cheat(Cheat::HalveTarget));
        }
        if b("die", 7.0, "Die (try death and the gravestone)", ButtonKind::Danger, true) {
            *pick = Some(CheatPick::Cheat(Cheat::Die));
        }
        let veteran = match &v.target {
            Some(t) => format!("Make {t} a veteran"),
            None => "Make the target a veteran (none)".into(),
        };
        if b("veteran", 8.0, &veteran, ButtonKind::Normal, v.target.is_some()) {
            *pick = Some(CheatPick::Cheat(Cheat::VeteranTarget));
        }
        self.player_right_column(v, ui, right, pick, top, row, &b);
    }

    /// The World page: time of day, weather, named places, the whole map and the stats overlay.
    #[allow(clippy::too_many_arguments)]
    fn page_world(
        &mut self,
        v: &CheatView<'_>,
        ui: &SkinUi<'_>,
        left: f32,
        pick: &mut Option<CheatPick>,
        top: f32,
        right: f32,
        row: &dyn Fn(f32, f32, f32) -> Rect,
        switch: &dyn Fn(bool) -> ButtonKind,
    ) {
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
            *pick = Some(CheatPick::Hour(hour));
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
            *pick = Some(CheatPick::HourLater);
        }
        ui.label(
            pos2(left, top + 2.15 * 58.0),
            Align2::LEFT_TOP,
            "Weather",
            "caption",
        );
        // What the calendar would bring some evening, now.
        for (i, &kind) in Kind::ALL.iter().enumerate() {
            let r = Rect::from_min_size(
                row(right, (i / 3) as f32 * 0.7, 132.0).min + vec2((i % 3) as f32 * 139.0, 0.0),
                vec2(132.0, 34.0),
            );
            let id = kind.id();
            if ui.button(id, r, &solvane_base::words::spaced(id), ButtonKind::Normal, v.owns_world).clicked {
                *pick = Some(CheatPick::Event(kind));
            }
        }
        let i = Kind::ALL.len();
        let r = row(right, (i / 3) as f32 * 0.7, 132.0).min + vec2((i % 3) as f32 * 139.0, 0.0);
        if ui.button("great", Rect::from_min_size(r, vec2(132.0, 34.0)), "Great beast", ButtonKind::Normal, v.owns_world).clicked {
            *pick = Some(CheatPick::Great);
        }
        let mut wx = match v.weather {
            None => 0,
            Some(WeatherOverride::Clear) => 1,
            Some(WeatherOverride::Overcast) => 2,
            Some(WeatherOverride::Rain) => 3,
            Some(WeatherOverride::Squall) => 4,
            Some(WeatherOverride::Storm) => 5,
            Some(WeatherOverride::StarAsh) => 6,
            Some(WeatherOverride::Fog) => 7,
            Some(WeatherOverride::Dust) => 8,
        };
        let wrow = Rect::from_min_size(pos2(left, top + 2.55 * 58.0), vec2(860.0, 40.0));
        if ui.choice("cheat_weather", wrow, &WEATHERS, &mut wx) {
            *pick = Some(CheatPick::Weather(match wx {
                1 => Some(WeatherOverride::Clear),
                2 => Some(WeatherOverride::Overcast),
                3 => Some(WeatherOverride::Rain),
                4 => Some(WeatherOverride::Squall),
                5 => Some(WeatherOverride::Storm),
                6 => Some(WeatherOverride::StarAsh),
                7 => Some(WeatherOverride::Fog),
                8 => Some(WeatherOverride::Dust),
                _ => None,
            }));
        }
        let k = self.teleport_cheat(ui, left, top, v, pick, row);
        ui.label(
            pos2(left + 600.0, top + k * 58.0 + 23.0),
            Align2::LEFT_CENTER,
            &format!("Named places: Gate ({})", v.gate_key),
            "quiet",
        );
        if ui
            .button(
                "cheat_reveal",
                row(left, 5.0, 410.0),
                "Reveal the whole map",
                ButtonKind::Normal,
                true,
            )
            .clicked
        {
            *pick = Some(CheatPick::RevealMap);
        }
        let stats_label =
            format!("Stats overlay: {}", if self.stats { "on" } else { "off" });
        if ui
            .button(
                "cheat_stats",
                row(right, 5.0, 410.0),
                &stats_label,
                switch(self.stats),
                true,
            )
            .clicked
        {
            self.stats = !self.stats;
            *pick = Some(CheatPick::Stats(self.stats));
        }
        let header = Rect::from_min_size(pos2(left, top + 342.0), vec2(860.0, 36.0));
        self.dungeon_shortcuts(ui, v.gate, header, pick);
    }

    /// Jump straight to the Gate's Dungeons lines (ways in and boss rooms),
    /// even before the Gate has finished planning distant towns: none of
    /// them needs a town.
    fn dungeon_shortcuts(
        &mut self,
        ui: &SkinUi<'_>,
        gate: &crate::gate::Gate,
        header: Rect,
        pick: &mut Option<CheatPick>,
    ) {
        const PAGE: usize = 6;
        let lines: Vec<_> = (gate.destinations().of_group("dungeons"))
            .filter(|d| d.spot.spot.is_none() && d.spot.wildlife.is_none())
            .collect();
        let pages = lines.len().div_ceil(PAGE);
        if pages == 0 {
            return;
        }
        self.entrance_page %= pages;
        ui.label(header.left_center(), Align2::LEFT_CENTER, "Teleport into a dungeon", "caption");
        if pages > 1 {
            let back = Rect::from_min_size(header.min + vec2(440.0, 3.0), vec2(200.0, 30.0));
            if ui.button("cheat_back_entrances", back, "Back", ButtonKind::Normal, true).clicked {
                self.entrance_page = (self.entrance_page + pages - 1) % pages;
            }
            let next = Rect::from_min_size(header.min + vec2(650.0, 3.0), vec2(210.0, 30.0));
            let label = format!("More ({}/{pages})", self.entrance_page + 1);
            if ui.button("cheat_more_entrances", next, &label, ButtonKind::Normal, true).clicked {
                self.entrance_page = (self.entrance_page + 1) % pages;
            }
        }
        for (i, d) in lines.iter().skip(self.entrance_page * PAGE).take(PAGE).enumerate() {
            let offset = vec2((i % 2) as f32 * 450.0, (i / 2) as f32 * 46.0);
            let rect = Rect::from_min_size(header.left_bottom() + offset, vec2(410.0, 40.0));
            if ui.button(("cheat_entrance", &d.id), rect, &d.name, ButtonKind::Normal, true).clicked {
                match gate.land().stand(&d.spot) {
                    Ok(crate::gate::Stand::At(end)) => {
                        *pick = Some(CheatPick::Cheat(Cheat::PutAt {
                            feet: end.at,
                            yaw_deg: end.yaw_deg,
                        }));
                        self.open = false;
                    }
                    Ok(crate::gate::Stand::Herd(_)) => self.said = format!("{}: a herd", d.name),
                    Err(why) => self.said = format!("{}: {why}", d.name),
                }
            }
        }
    }

    /// The World page's teleport: x and z fields and the button that jumps there.
    fn teleport_cheat(
        &mut self,
        ui: &SkinUi<'_>,
        left: f32,
        top: f32,
        v: &CheatView<'_>,
        pick: &mut Option<CheatPick>,
        row: &dyn Fn(f32, f32, f32) -> Rect,
    ) -> f32 {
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
                *pick = Some(CheatPick::Teleport { x, z });
            }
        }
        k
    }

    /// The Logs page: the game log, messages, hitch.log and frame and memory numbers, paged.
    fn page_logs(&mut self, left: f32, top: f32, ui: &SkinUi<'_>, v: &CheatView<'_>, panel: &Rect) {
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

    /// The Player page's right column: set the level, spawn a mob ahead, give a named item,
    /// respawn the slain.
    #[allow(clippy::too_many_arguments)]
    fn player_right_column(
        &mut self,
        v: &CheatView<'_>,
        ui: &SkinUi<'_>,
        right: f32,
        pick: &mut Option<CheatPick>,
        top: f32,
        row: &dyn Fn(f32, f32, f32) -> Rect,
        b: &dyn Fn(&str, f32, &str, ButtonKind, bool) -> bool,
    ) {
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
            *pick = Some(CheatPick::Cheat(Cheat::SetLevel(lv)));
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
            *pick = Some(CheatPick::Cheat(Cheat::Spawn {
                creature,
                level: mlv,
            }));
        }
        if ui
            .button(
                "cheat_class_runes",
                row(right, 6.0, 410.0),
                "A rune of every augment of your class",
                ButtonKind::Normal,
                true,
            )
            .clicked
        {
            *pick = Some(CheatPick::Cheat(Cheat::ClassRunes));
        }
        // A named item (the Library's Items) into the bags.
        ui.text_field(
            "cheat_give_item",
            row(right, 7.0, 270.0),
            &mut self.give,
            "named item (id or name)",
            64,
        );
        let give = self.give.trim().to_string();
        if ui
            .button(
                "cheat_give",
                row(right + 280.0, 7.0, 130.0),
                "Give",
                ButtonKind::Normal,
                !give.is_empty(),
            )
            .clicked
        {
            *pick = Some(CheatPick::Cheat(Cheat::Give(give)));
        }
        if b(
            "respawn",
            8.0,
            "Respawn every slain mob now",
            ButtonKind::Normal,
            true,
        ) {
            *pick = Some(CheatPick::Cheat(Cheat::Respawn));
        }
    }
}

impl CheatUi {
    /// The Library page: a shelf, a filter, and the table, scrolled by rows
    /// (wheel, buttons) and by columns (Shift+wheel, buttons).
    fn library(
        &mut self,
        frame: &Frame,
        ui: &SkinUi,
        panel: Rect,
        top: f32,
        lib: &crate::library::Library,
    ) {
        let left = panel.min.x + 40.0;
        let right = panel.max.x - 40.0;
        let mut shelf = self.shelf;
        let srow = Rect::from_min_size(pos2(left, top - 6.0), vec2(520.0, 36.0));
        if ui.choice("cheat_shelf", srow, &SHELVES, &mut shelf) {
            self.shelf = shelf;
            self.lib_row = 0;
            self.lib_col = 0;
        }
        let frow = Rect::from_min_size(
            pos2(left + 540.0, top - 6.0),
            vec2(right - left - 540.0, 36.0),
        );
        if ui
            .text_field("cheat_filter", frow, &mut self.filter, "search", 40)
            .changed
        {
            self.lib_row = 0;
        }
        let t = match self.shelf {
            0 => &lib.items,
            1 => &lib.mobs,
            _ => &lib.abilities,
        };
        let rows = t.matching(&self.filter);
        // Wheel: rows; Shift+wheel (or a sideways wheel): columns.
        let area = Rect::from_min_max(pos2(left, top + 40.0), pos2(right, panel.max.y - 70.0));
        let wheel = ui.wheel_rect("cheat_library", panel).wheel;
        let (dx, dy) = (wheel.x, wheel.y);
        let shift = frame.ui.ctx().input(|i| i.modifiers.shift);
        {
            let (sx, sy) = if shift { (dy, 0.0) } else { (dx, dy) };
            if sy < 0.0 {
                self.lib_row += 3;
            } else if sy > 0.0 {
                self.lib_row = self.lib_row.saturating_sub(3);
            }
            if sx < 0.0 {
                self.lib_col += 1;
            } else if sx > 0.0 {
                self.lib_col = self.lib_col.saturating_sub(1);
            }
        }
        let n = rows.len();
        self.lib_row = self.lib_row.min(n.saturating_sub(LIB_ROWS));
        self.lib_col = self.lib_col.min(t.columns.len().saturating_sub(1));
        // The columns that fit from the first one shown; the last is cut.
        let width = area.width();
        let mut cols = vec![];
        let mut x = 0.0;
        for c in self.lib_col..t.columns.len() {
            if x >= width {
                break;
            }
            let w = t.columns[c].1.min(width - x);
            cols.push((c, area.min.x + x, w));
            x += t.columns[c].1;
        }
        let more_right = x > width || cols.last().is_some_and(|(c, _, _)| c + 1 < t.columns.len());
        let fit = |text: &str, w: f32, style: &str| -> String {
            if ui.text_width(text, style) <= w - 10.0 {
                return text.to_string();
            }
            let mut out: String = text.to_string();
            while !out.is_empty() && ui.text_width(&format!("{out}…"), style) > w - 10.0 {
                out.pop();
            }
            format!("{out}…")
        };
        for (c, cx, w) in &cols {
            ui.label(
                pos2(*cx, area.min.y),
                Align2::LEFT_TOP,
                &fit(t.columns[*c].0, *w, "caption"),
                "caption",
            );
        }
        for (k, i) in rows.iter().skip(self.lib_row).take(LIB_ROWS).enumerate() {
            let y = area.min.y + 24.0 + k as f32 * 21.0;
            for (c, cx, w) in &cols {
                let cell = &t.rows[*i][*c];
                if !cell.is_empty() {
                    ui.label(pos2(*cx, y), Align2::LEFT_TOP, &fit(cell, *w, "log"), "log");
                }
            }
        }
        if n == 0 {
            ui.label(
                pos2(left, area.min.y + 24.0),
                Align2::LEFT_TOP,
                "(nothing matches)",
                "quiet",
            );
        }
        let foot = panel.max.y - 62.0;
        let b = |k: f32, w: f32| Rect::from_min_size(pos2(left + k, foot), vec2(w, 38.0));
        if ui
            .button(
                "lib_up",
                b(0.0, 100.0),
                "Up",
                ButtonKind::Normal,
                self.lib_row > 0,
            )
            .clicked
        {
            self.lib_row = self.lib_row.saturating_sub(LIB_ROWS);
        }
        if ui
            .button(
                "lib_down",
                b(110.0, 100.0),
                "Down",
                ButtonKind::Normal,
                self.lib_row + LIB_ROWS < n,
            )
            .clicked
        {
            self.lib_row += LIB_ROWS;
        }
        if ui
            .button(
                "lib_left",
                b(250.0, 110.0),
                "< Left",
                ButtonKind::Normal,
                self.lib_col > 0,
            )
            .clicked
        {
            self.lib_col -= 1;
        }
        if ui
            .button(
                "lib_right",
                b(370.0, 110.0),
                "Right >",
                ButtonKind::Normal,
                more_right,
            )
            .clicked
        {
            self.lib_col += 1;
        }
        let shown = if n == 0 {
            "0".to_string()
        } else {
            format!("{}-{}", self.lib_row + 1, (self.lib_row + LIB_ROWS).min(n))
        };
        ui.label(
            pos2(left + 500.0, foot + 19.0),
            Align2::LEFT_CENTER,
            &format!(
                "rows {shown} of {n}, columns {}-{} of {}",
                self.lib_col + 1,
                self.lib_col + cols.len(),
                t.columns.len()
            ),
            "quiet",
        );
    }
}

/// The frame and memory numbers: frame rate, frame time, what the world
/// holds, the game's RAM and the video memory (Engine's resource census; its GPU half is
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
    v.extend(ram_lines(&crate::memory_watch::Snapshot::now(), world));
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

/// The game's RAM: what the process holds (Windows counts video memory the
/// driver keeps for it here too), its peak, the Rust heap, the meshes kept
/// in RAM, and what the machine has left (RAM, and the commit limit of RAM
/// plus page file: the game stops with "memory allocation failed" when
/// that runs out).
fn ram_lines(m: &crate::memory_watch::Snapshot, world: &World) -> [String; 2] {
    const MIB: u64 = 1 << 20;
    let meshes = (world.cpu_mesh_bytes() + world.ground_mesh_bytes()) as u64;
    [
        format!(
            "RAM: game {} MiB (peak {}), Rust heap {} MiB, meshes {} MiB",
            m.process / MIB,
            m.peak / MIB,
            m.heap / MIB,
            meshes / MIB
        ),
        format!(
            "RAM: {} of {} MiB free, commit {} of {} MiB free",
            m.ram_free / MIB,
            m.ram / MIB,
            m.commit_free / MIB,
            m.commit_limit / MIB
        ),
    ]
}
