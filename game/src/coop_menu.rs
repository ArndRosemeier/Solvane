//! Host a game and Join game: the two co-op windows of the game menu
//! (Escape), opened with a character already in the world, so it is always
//! clear who hosts and who joins.
//!
//! Host a game names the world and lists it on the co-op server (gamehub);
//! Join game watches that list and joins one of its games with the
//! character in play (the play saves it, then the game reloads it as a guest
//! of that world: main's `ToMenu::switch`).

use crate::coop::Hub;
use engine::egui::{pos2, vec2, Align2, Rect};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, Window};
use solvane_coop::{listings, Listing};

/// The longest name a game may have.
pub const NAME_CHARS: usize = 32;
/// The games shown at once in Join game (the rest are counted).
const ROWS: usize = 6;

/// What the player chose in a co-op window.
#[derive(Clone, Debug, PartialEq)]
pub enum CoopPick {
    /// Open this world to others under this name.
    Host(String),
    /// Join the game with this code (its name for the loading screen, the
    /// addresses it gave on the host's own network).
    Join {
        code: String,
        name: String,
        direct: Vec<String>,
    },
}

enum Screen {
    Host {
        name: String,
        focus: bool,
    },
    Join {
        /// The connection that watches the list of games, or why there is none.
        hub: Result<Hub, String>,
    },
}

/// The open co-op window, if any.
#[derive(Default)]
pub struct CoopMenu {
    screen: Option<Screen>,
}

impl CoopMenu {
    pub fn is_open(&self) -> bool {
        self.screen.is_some()
    }

    /// Host a game, its name offered from the character's.
    pub fn open_host(&mut self, character: &str) {
        self.screen = Some(Screen::Host {
            name: default_name(character),
            focus: true,
        });
    }

    /// Join game, watching the list on `hub` (or saying why it can't).
    pub fn open_join(&mut self, hub: Result<Hub, String>) {
        let hub = hub.map(|mut h| {
            h.watch_lobby(true);
            h
        });
        self.screen = Some(Screen::Join { hub });
    }

    pub fn close(&mut self) {
        if let Some(Screen::Join { hub: Ok(h) }) = self.screen.as_mut() {
            h.close();
        }
        self.screen = None;
    }

    /// Draws the open window. `build` is this game's version, `max_players`
    /// the most a world takes (host included).
    pub fn draw(
        &mut self,
        frame: &Frame,
        skin: &UiSkin,
        now: f32,
        build: &str,
        max_players: u32,
    ) -> Option<CoopPick> {
        let ui = frame.ui.skin(skin, now).design_height(900.0);
        let (pick, back) = match self.screen.as_mut()? {
            Screen::Host { name, focus } => host_window(&ui, name, focus, max_players),
            Screen::Join { hub } => join_window(&ui, hub, build),
        };
        if back || pick.is_some() {
            self.close();
        }
        pick
    }
}

/// The name a game is offered under: "<character>'s game".
pub fn default_name(character: &str) -> String {
    let name = format!("{character}'s game");
    name.chars().take(NAME_CHARS).collect()
}

/// A typed name as the game is listed, or None when there is nothing to list.
pub fn game_name(typed: &str) -> Option<String> {
    let name: String = typed.trim().chars().take(NAME_CHARS).collect();
    (!name.is_empty()).then_some(name)
}

/// Why this game can't be joined, or None when it can.
pub fn join_block(game: &Listing, build: &str) -> Option<String> {
    if !game.compatible {
        return Some(if game.meta.build != build {
            format!("Needs version {}", game.meta.build)
        } else {
            "Another version of the game".to_string()
        });
    }
    if game.meta.open == 0 || game.players >= game.max_players {
        return Some("Full".to_string());
    }
    None
}

/// The games in the order they are listed: the joinable ones first, then by name.
pub fn ordered(mut games: Vec<Listing>, build: &str) -> Vec<Listing> {
    games.sort_by(|a, b| {
        let key = |g: &Listing| (join_block(g, build).is_some(), g.name.to_lowercase());
        key(a).cmp(&key(b))
    });
    games
}

/// The line under a game's name: who hosts it and how many are in.
pub fn game_line(game: &Listing) -> String {
    let who = if game.meta.host.is_empty() {
        String::new()
    } else {
        format!("Hosted by {}  ·  ", game.meta.host)
    };
    format!("{who}{} of {} players", game.players, game.max_players)
}

fn host_window(
    ui: &SkinUi,
    name: &mut String,
    focus: &mut bool,
    max_players: u32,
) -> (Option<CoopPick>, bool) {
    let s = ui.size();
    let rect = Rect::from_center_size(pos2(s.x * 0.5, s.y * 0.5), vec2(520.0, 300.0));
    let out = ui.window(Window::titled("coop_host", rect, "Host a game").modal());
    ui.label(
        pos2(rect.min.x + 40.0, rect.min.y + 70.0),
        Align2::LEFT_TOP,
        "Name your game. Everyone sees it under Join game.",
        "quiet",
    );
    if std::mem::take(focus) {
        ui.focus_field("coop_game_name");
    }
    let field = ui.text_field(
        "coop_game_name",
        Rect::from_min_size(
            pos2(rect.min.x + 40.0, rect.min.y + 110.0),
            vec2(440.0, 46.0),
        ),
        name,
        "Name of your game",
        NAME_CHARS,
    );
    ui.label(
        pos2(rect.min.x + 40.0, rect.min.y + 172.0),
        Align2::LEFT_TOP,
        &format!(
            "Up to {} players. Friends join your world with their own characters.",
            max_players
        ),
        "caption",
    );
    let chosen = game_name(name);
    let row = rect.max.y - 66.0;
    let go = ui.button(
        "coop_host_go",
        Rect::from_min_size(pos2(rect.max.x - 220.0, row), vec2(180.0, 46.0)),
        "Host",
        ButtonKind::Primary,
        chosen.is_some(),
    );
    let back = ui
        .button(
            "coop_host_back",
            Rect::from_min_size(pos2(rect.min.x + 40.0, row), vec2(140.0, 46.0)),
            "Back",
            ButtonKind::Normal,
            true,
        )
        .clicked;
    let pick = chosen
        .filter(|_| go.clicked || field.submitted)
        .map(CoopPick::Host);
    (pick, back || out.closed)
}

fn join_window(
    ui: &SkinUi,
    hub: &mut Result<Hub, String>,
    build: &str,
) -> (Option<CoopPick>, bool) {
    let s = ui.size();
    let rect = Rect::from_center_size(pos2(s.x * 0.5, s.y * 0.5), vec2(640.0, 600.0));
    let out = ui.window(Window::titled("coop_join", rect, "Join game").modal());
    let mut pick = None;
    let status = match hub {
        Err(why) => Some(format!("Can't reach the list of games: {why}")),
        Ok(h) => {
            h.poll();
            match h.closed() {
                Some(why) => Some(format!("Lost the list of games: {why}")),
                None if !h.is_open() => Some("Looking for open games...".to_string()),
                None => {
                    let games = ordered(listings(h.lobby(), build), build);
                    if games.is_empty() {
                        Some("No open games right now. A friend opens one with Host a game.".into())
                    } else {
                        pick = game_rows(ui, rect, &games, build);
                        None
                    }
                }
            }
        }
    };
    if let Some(line) = status {
        ui.label(
            rect.center() - vec2(0.0, 40.0),
            Align2::CENTER_CENTER,
            &line,
            "body",
        );
    }
    let back = ui
        .button(
            "coop_join_back",
            Rect::from_min_size(
                pos2(rect.min.x + 40.0, rect.max.y - 66.0),
                vec2(140.0, 46.0),
            ),
            "Back",
            ButtonKind::Normal,
            true,
        )
        .clicked;
    (pick, back || out.closed)
}

/// One card per game, a Join button on each that can be joined.
fn game_rows(ui: &SkinUi, rect: Rect, games: &[Listing], build: &str) -> Option<CoopPick> {
    let mut pick = None;
    for (i, g) in games.iter().take(ROWS).enumerate() {
        let row = Rect::from_min_size(
            pos2(rect.min.x + 32.0, rect.min.y + 64.0 + i as f32 * 74.0),
            vec2(rect.width() - 64.0, 64.0),
        );
        ui.card(("coop_game", &g.code), row, false);
        ui.label(
            row.min + vec2(18.0, 10.0),
            Align2::LEFT_TOP,
            &g.name,
            "heading",
        );
        ui.label(
            row.min + vec2(18.0, 38.0),
            Align2::LEFT_TOP,
            &game_line(g),
            "quiet",
        );
        let at = Rect::from_min_size(pos2(row.max.x - 130.0, row.min.y + 10.0), vec2(112.0, 44.0));
        match join_block(g, build) {
            Some(why) => {
                ui.label(at.right_center(), Align2::RIGHT_CENTER, &why, "caption");
            }
            None => {
                if ui
                    .button(
                        ("coop_join_go", &g.code),
                        at,
                        "Join",
                        ButtonKind::Primary,
                        true,
                    )
                    .clicked
                {
                    pick = Some(CoopPick::Join {
                        code: g.code.clone(),
                        name: g.name.clone(),
                        direct: g.meta.direct.clone(),
                    });
                }
            }
        }
    }
    if games.len() > ROWS {
        ui.label(
            pos2(
                rect.center().x,
                rect.min.y + 64.0 + ROWS as f32 * 74.0 + 6.0,
            ),
            Align2::CENTER_TOP,
            &format!("and {} more", games.len() - ROWS),
            "caption",
        );
    }
    pick
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_coop::RoomMeta;

    fn game(name: &str, build: &str, players: u32, open: u8) -> Listing {
        Listing {
            code: name.to_uppercase(),
            name: name.into(),
            meta: RoomMeta {
                game: "solvane".into(),
                proto: 1,
                build: build.into(),
                world: "Veridia".into(),
                open,
                host: "Arn".into(),
                direct: vec![],
                players: 0,
            },
            players,
            max_players: 4,
            compatible: build == "0.628",
        }
    }

    #[test]
    fn open_games_come_first_and_full_or_other_versions_say_why() {
        let games = vec![
            game("zeta", "0.628", 2, 2),
            game("full", "0.628", 4, 0),
            game("old", "0.600", 1, 3),
            game("Alpha", "0.628", 1, 3),
        ];
        let names: Vec<_> = ordered(games, "0.628")
            .into_iter()
            .map(|g| g.name)
            .collect();
        assert_eq!(names, ["Alpha", "zeta", "full", "old"]);
        assert_eq!(
            join_block(&game("full", "0.628", 4, 0), "0.628").as_deref(),
            Some("Full")
        );
        assert_eq!(
            join_block(&game("old", "0.600", 1, 3), "0.628").as_deref(),
            Some("Needs version 0.600")
        );
        assert_eq!(join_block(&game("zeta", "0.628", 2, 2), "0.628"), None);
        assert_eq!(
            game_line(&game("zeta", "0.628", 2, 2)),
            "Hosted by Arn  ·  2 of 4 players"
        );
    }

    #[test]
    fn a_game_needs_a_name_and_keeps_it_short() {
        assert_eq!(game_name("   "), None);
        assert_eq!(game_name("  Night ride ").as_deref(), Some("Night ride"));
        assert_eq!(
            game_name(&"x".repeat(50)).unwrap().chars().count(),
            NAME_CHARS
        );
        assert_eq!(default_name("Arn"), "Arn's game");
    }
}
