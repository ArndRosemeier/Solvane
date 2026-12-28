//! Party conversation and personal commands share the editor. Enter opens it,
//! Enter sends and losing focus (including Escape) cancels.

use crate::host::Event;
use crate::intent::Intent;
use crate::party_chat::{message, MAX_CHARS};
use engine::egui::{self, pos2, vec2, Align2, Key, Rect};
use engine::prelude::{Frame, UiSkin};
use engine::ui_skin::Window;
use std::collections::VecDeque;

/// Lines one can still read when typing.
const KEPT: usize = 40;
/// The skin's colours of the players' lines, by seat.
const COLOURS: [&str; 4] = ["gold", "power_hi", "good", "hit"];

#[derive(Default)]
pub struct PartyUi {
    /// The last lines, each with its speaker's colour.
    lines: VecDeque<(String, &'static str)>,
    until: f32,
    draft: Option<String>,
    opening: bool,
}

impl PartyUi {
    pub fn on_event(&mut self, event: &Event, now: f32) {
        if let Event::PartyChat { who, name, text } = event {
            if self.lines.len() == KEPT {
                self.lines.pop_front();
            }
            let seat = usize::from(who.0);
            self.lines.push_back((format!("{name}: {text}"), COLOURS[seat % COLOURS.len()]));
            self.until = now + 12.0;
        }
    }

    /// Reserve the whole keystroke for chat, including the opening and closing frames.
    pub fn keys(&mut self, frame: &Frame, available: bool) -> bool {
        if !available {
            self.draft = None;
            return false;
        }
        let ctx = frame.ui.ctx();
        if self.draft.is_none()
            && frame.ui.windows_open() == 0
            && !ctx.wants_keyboard_input()
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Enter))
        {
            self.draft = Some(String::new());
            self.opening = true;
        }
        self.draft.is_some()
    }

    /// `others`: how many are in the party besides the player.
    pub fn draw(&mut self, frame: &Frame, skin: &UiSkin, others: usize, tracker: Option<Rect>) -> Option<Intent> {
        let in_party = others > 0;
        let editing = self.draft.is_some();
        if !editing && (self.lines.is_empty() || frame.time > self.until) {
            return None;
        }
        let ui = frame.ui.skin(skin, frame.time).design_height(900.0);
        let rect = transcript(ui.size().x, editing, others, tracker);
        let width = rect.width();
        if !self.lines.is_empty() {
            let rows: Vec<_> = self.lines.iter().map(|(line, colour)| (line.as_str(), *colour)).collect();
            ui.log(rect, &rows);
        }
        let draft = self.draft.as_mut()?;
        let field = Rect::from_min_size(pos2(24.0, 670.0), vec2(width, 48.0));
        let window = ui.window(Window::glass("party", field, [8.0; 4]).no_close_button());
        let (label, hint) = if in_party {
            ("Party", "Enter sends, Escape closes")
        } else {
            ("Action", "/meditate or /sit")
        };
        ui.label(pos2(36.0, 694.0), Align2::LEFT_CENTER, label, "body");
        // The skin's own field, given the keyboard in the frame Enter opened it.
        let editor = Rect::from_min_size(pos2(98.0, 677.0), vec2(width - 84.0, 34.0));
        if std::mem::take(&mut self.opening) {
            ui.focus_field("party-editor");
        }
        let focused = ui
            .text_field("party-editor", editor, draft, hint, MAX_CHARS)
            .focused;
        let ctx = frame.ui.ctx();
        if window.closed || !focused {
            let text = self.draft.take()?;
            if !window.closed && ctx.input(|i| i.key_pressed(Key::Enter)) {
                return submit(&text, in_party);
            }
        }
        None
    }
}

fn transcript(screen_width: f32, editing: bool, others: usize, tracker: Option<Rect>) -> Rect {
    let width = (screen_width - 48.0).clamp(150.0, 460.0);
    let bottom = if editing { 664.0 } else { 718.0 };
    // Keep the entire group visible while typing, even at four seats. With
    // fewer there is room for more of what was said.
    let below_group = others.min(3).checked_sub(1).map(|last| crate::combat_hud::party_row(last).bottom() + 8.0);
    let height = match below_group {
        _ if !editing => 128.0,
        Some(top) => (bottom - top).min(260.0),
        None => 230.0,
    };
    let mut rect = Rect::from_min_size(pos2(24.0, bottom - height), vec2(width, height));
    // Incoming messages sit beside the quest list. While typing, the
    // list is hidden and the conversation stays with the editor.
    if let Some(area) = tracker.filter(|area| !editing && others > 0 && area.intersects(rect)) {
        rect = rect.translate(vec2(area.right() + 12. - rect.left(), 0.));
    }
    rect
}

// Resolve personal commands before the chat reaches the party or companions.
fn submit(raw: &str, in_party: bool) -> Option<Intent> {
    let text = message(raw)?;
    if text.eq_ignore_ascii_case("/meditate") || text.eq_ignore_ascii_case("/sit") {
        return Some(Intent::Meditate);
    }
    in_party.then_some(Intent::PartyChat(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incoming_chat_and_quests_share_the_left_side() {
        for seats in 1..=3 {
            let area = crate::combat_hud::left_column(seats);
            let messages = transcript(1200., false, seats, Some(area));
            assert!(!messages.intersects(area) && messages.right() < 1200.);
            let editor = transcript(1200., true, seats, None);
            assert_eq!(editor.left(), 24.);
            assert!(editor.top() > crate::combat_hud::party_row(seats - 1).bottom());
        }
    }

    #[test]
    fn meditation_commands_stay_personal_in_solo_and_party_play() {
        for party in [false, true] {
            for line in ["/meditate", " /SIT "] {
                assert_eq!(submit(line, party), Some(Intent::Meditate));
            }
        }
        assert_eq!(submit("Bram, wait here", false), None);
        let line = "Try /sit";
        assert_eq!(submit(line, true), Some(Intent::PartyChat(line.into())));
    }

    #[test]
    fn party_chat_keyboard_focus_send_and_cancel() {
        let frame = Frame {
            dt: 0.016,
            time: 1.0,
            fps: 60.0,
            width: 1600,
            height: 900,
            aspect: 16.0 / 9.0,
            first: false,
            input: Default::default(),
            ui: Default::default(),
            sim: Default::default(),
        };
        let skin = UiSkin::default();
        let ctx = frame.ui.ctx();
        let mut chat = PartyUi::default();
        let mut step = |available, events| {
            ctx.begin_pass(egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1600.0, 900.0))),
                events,
                ..Default::default()
            });
            let typing = chat.keys(&frame, available);
            let intent = chat.draw(&frame, &skin, 1, None);
            let focused = ctx.wants_keyboard_input();
            let _ = ctx.end_pass();
            (typing, focused, intent)
        };
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        assert_eq!(step(false, vec![key(Key::Enter)]), (false, false, None));
        assert_eq!(step(true, vec![key(Key::Enter)]), (true, true, None));
        let line = "Bram, wait here";
        assert_eq!(
            step(true, vec![egui::Event::Text(line.into())]),
            (true, true, None)
        );
        assert_eq!(
            step(true, vec![key(Key::Enter)]),
            (true, false, Some(Intent::PartyChat(line.into())))
        );
        assert_eq!(step(true, vec![]), (false, false, None));
        assert_eq!(step(true, vec![key(Key::Enter)]), (true, true, None));
        let cancel = Key::Escape;
        assert_eq!(step(true, vec![key(cancel)]), (true, false, None));
        assert_eq!(step(true, vec![]), (false, false, None));
    }
}
