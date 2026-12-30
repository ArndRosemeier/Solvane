//! The game menu (Escape): a glass panel over the dimmed world, in two
//! columns. What a pick does is the play loop's (`play_loop.rs`, `game_menu`).

use crate::front;
use crate::host::Host;
use crate::intent::PlayerId;
use engine::egui::{pos2, vec2, Align2, Rect};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, SkinUi, Tooltip, Window};
use solvane_rules::Rules;

/// What the game menu's buttons say.
pub enum MenuPick {
    Difficulty(solvane_rules::data::Challenge),
    Recruit,
    /// Part ways with one companion (its orders panel on the HUD).
    Part(String),
    /// Host a game: name the world and list it (opens its window).
    HostGame,
    /// Join game: the list of open games (opens its window).
    JoinGame,
    /// Leave the friend's game and play on at home.
    LeaveGame,
    /// Host under this name (picked in Host a game).
    Hosted(String),
    /// Join the game with this code (picked in Join game).
    Joined { code: String, name: String, direct: Vec<String> },
    Resume,
    Manual,
    Settings,
    Save,
    /// Stuck: be put down in the market of Cinderwick (said yes to it).
    Unstick,
    ToMenu,
    Quit,
}

/// What the game menu offers for playing together.
pub enum CoopLine {
    /// Playing alone: Host a game and Join game.
    Free,
    /// Hosting (or travelling with companions): a line or two about it.
    Busy(Vec<String>),
    /// A guest in a friend's game: a line, and Leave game.
    Guest(String),
}

/// The game menu's co-op rows (`first`, `second`): Host a game and Join game
/// when alone, otherwise a line about the session (and Leave game for a guest).
/// `calm`: out of combat (joining and leaving a game wait for it, as saving does).
fn coop_rows(ui: &SkinUi, coop: &CoopLine, calm: bool, first: Rect, second: Rect) -> Option<MenuPick> {
    let (lines, button): (&[String], _) = match coop {
        CoopLine::Free => (&[], vec![("gm_host", first, "Host a game", MenuPick::HostGame, true), ("gm_join", second, "Join game", MenuPick::JoinGame, calm)]),
        CoopLine::Busy(lines) => (lines, vec![]),
        CoopLine::Guest(line) => (std::slice::from_ref(line), vec![("gm_leave", second, "Leave game", MenuPick::LeaveGame, calm)]),
    };
    for (line, at) in lines.iter().zip([first, second]) {
        ui.label(at.center(), Align2::CENTER_CENTER, line, "body");
    }
    let mut pick = None;
    for (id, at, text, choice, enabled) in button {
        if ui.button(id, at, text, ButtonKind::Normal, enabled).clicked {
            pick = Some(choice);
        }
    }
    pick
}

/// The panel, and where its buttons stand in it.
const PANEL: [f32; 2] = [620., 520.];
const MARGIN: f32 = 40.;
const TOP: f32 = 80.;
const BUTTON: [f32; 2] = [260., 50.];
const PITCH: f32 = 66.;

/// The place of a button: `col` 0 or 1, `row` from the top.
fn place(panel: Rect, col: usize, row: usize) -> Rect {
    let [w, h] = BUTTON;
    let x = if col == 0 { panel.min.x + MARGIN } else { panel.max.x - MARGIN - w };
    Rect::from_min_size(pos2(x, panel.min.y + TOP + row as f32 * PITCH), vec2(w, h))
}

/// What the menu shows this frame.
pub struct Shown<'a> {
    pub host: &'a Host,
    pub who: PlayerId,
    pub rules: &'a Rules,
    /// Host a game and Join game, or what the session is.
    pub coop: &'a CoopLine,
    pub saved_at: Option<f32>,
    pub now: f32,
}

/// The game menu, and whether it asks about Stuck just now.
#[derive(Default)]
pub struct PauseMenu {
    asks: bool,
}

impl PauseMenu {
    /// Opens on the question about Stuck (for a picture of it).
    pub fn asking() -> Self {
        Self { asks: true }
    }

    pub fn draw(&mut self, frame: &Frame, skin: &UiSkin, shown: &Shown) -> Option<MenuPick> {
        let &Shown { host, who, rules, coop, saved_at, now } = shown;
        let calm = host.calm();
        let ui = frame.ui.skin(skin, now).design_height(900.0);
        // In the menu's place: glass over its buttons is hard to read.
        if self.asks {
            return self.question(&ui, host, who);
        }
        let panel = Rect::from_center_size((ui.size() * 0.5).to_pos2(), PANEL.into());
        // Escape or the close button resume, like the Resume button.
        let closed = ui.window(Window::titled("game_menu", panel, "Paused (Esc)").modal()).closed;
        let at = |col, row| place(panel, col, row);
        let mut pick = closed.then_some(MenuPick::Resume);
        for (id, at, text, kind, enabled, choice) in [
            ("gm_resume", at(0, 0).union(at(1, 0)), "Resume", ButtonKind::Primary, true, MenuPick::Resume),
            ("gm_settings", at(0, 1), "Settings", ButtonKind::Normal, true, MenuPick::Settings),
            ("gm_manual", at(0, 2), "Player manual", ButtonKind::Normal, true, MenuPick::Manual),
            ("gm_save", at(0, 3), "Save", ButtonKind::Normal, calm, MenuPick::Save),
            ("gm_menu", at(0, 4), "Save and quit to menu", ButtonKind::Normal, true, MenuPick::ToMenu),
            ("gm_quit", at(1, 4), "Save and quit game", ButtonKind::Danger, true, MenuPick::Quit),
        ] {
            if ui.button(id, at, text, kind, enabled).clicked {
                pick = Some(choice);
            }
        }
        pick = coop_rows(&ui, coop, calm, at(1, 1), at(1, 2)).or(pick);
        self.stuck_button(&ui, host, who, at(1, 3));
        let lock = if host.is_mirror() {
            Some("The host chooses difficulty")
        } else if !calm {
            Some("Finish combat to change difficulty")
        } else {
            None
        };
        let current = host.fight().difficulty();
        let mode = front::difficulty_choice(&ui, rules, pos2(panel.center().x, panel.max.y - 88.), current, lock);
        if mode != current {
            pick = Some(MenuPick::Difficulty(mode));
        }
        let when = match saved_at {
            Some(t) if now - t < 60.0 => "Saved just now".to_string(),
            Some(t) => format!("Saved {} min ago", ((now - t) / 60.0).round() as i64),
            None if calm => "Not saved yet this session".to_string(),
            None => "Can't save in a fight".to_string(),
        };
        ui.label(pos2(panel.center().x, panel.max.y - 24.0), Align2::CENTER_CENTER, &when, "caption");
        pick
    }

    /// Stuck, with what it does (or why it cannot) under the pointer.
    fn stuck_button(&mut self, ui: &SkinUi, host: &Host, who: PlayerId, at: Rect) {
        let may = host.may_unstick(who);
        let hit = ui.button("gm_stuck", at, "Stuck", ButtonKind::Normal, may.is_ok());
        self.asks |= hit.clicked;
        if hit.hovered {
            let why = may.err().map(|why| why.message());
            let line = why.unwrap_or("Can't move? This takes you to the market of Cinderwick.");
            let tip = Tooltip { title: "Stuck", title_color: None, lines: &[(line, "quiet")], width: BUTTON[0] };
            ui.tooltip("gm_stuck_tip", at.left_bottom() + vec2(0., 8.), &tip);
        }
    }

    /// A slip of the hand must not cost a long walk back: Stuck asks once.
    fn question(&mut self, ui: &SkinUi, host: &Host, who: PlayerId) -> Option<MenuPick> {
        let line = "You leave this place at once and stand in the market of Cinderwick. The way back is yours to walk.";
        let height = 160. + ui.paragraph_height(480., line, "body");
        let panel = Rect::from_center_size((ui.size() * 0.5).to_pos2(), vec2(536., height));
        let win = ui.window(Window::titled("stuck", panel, "Stuck?").modal());
        ui.paragraph(panel.min + vec2(28., 72.), 480., line, "body");
        let button = |dx| Rect::from_min_size(panel.left_bottom() + vec2(dx, -66.), vec2(230., 44.));
        if win.closed || ui.button("stuck_stay", button(28.), "Stay here", ButtonKind::Normal, true).clicked {
            self.asks = false;
        }
        let may = host.may_unstick(who).is_ok();
        if ui.button("stuck_go", button(278.), "To Cinderwick", ButtonKind::Primary, may).clicked {
            self.asks = false;
            return Some(MenuPick::Unstick);
        }
        None
    }
}
