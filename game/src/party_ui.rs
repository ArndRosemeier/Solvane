//! Party conversation stays above the combat log. Enter opens the editor,
//! Enter sends and losing focus (including Escape) cancels.

use crate::host::Event;
use crate::intent::Intent;
use crate::party_chat::{message, MAX_CHARS};
use engine::egui::{self, pos2, vec2, Align2, Key, Rect};
use engine::prelude::{Frame, UiSkin};
use engine::ui_skin::Window;
use std::collections::VecDeque;

#[derive(Default)]
pub struct PartyUi {
    lines: VecDeque<String>,
    until: f32,
    draft: Option<String>,
    opening: bool,
}

impl PartyUi {
    pub fn on_event(&mut self, event: &Event, now: f32) {
        if let Event::PartyChat { who, name, text } = event {
            if self.lines.len() == 8 {
                self.lines.pop_front();
            }
            self.lines
                .push_back(format!("[{}] {name}  {text}", usize::from(who.0) + 1));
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

    pub fn draw(&mut self, frame: &Frame, skin: &UiSkin) -> Option<Intent> {
        let editing = self.draft.is_some();
        if !editing && (self.lines.is_empty() || frame.time > self.until) {
            return None;
        }
        let ui = frame.ui.skin(skin, frame.time).design_height(900.0);
        let width = (ui.size().x - 48.0).clamp(150.0, 460.0);
        let bottom = if editing { 664.0 } else { 718.0 };
        let height = if editing { 230.0 } else { 128.0 };
        let rect = Rect::from_min_size(pos2(24.0, bottom - height), vec2(width, height));
        if !self.lines.is_empty() {
            let rows: Vec<_> = self
                .lines
                .iter()
                .map(|line| (line.as_str(), "gold"))
                .collect();
            ui.log(rect, &rows);
        }
        let draft = self.draft.as_mut()?;
        let field = Rect::from_min_size(pos2(24.0, 670.0), vec2(width, 48.0));
        let window = ui.window(Window::glass("party", field, [8.0; 4]).no_close_button());
        ui.label(pos2(36.0, 694.0), Align2::LEFT_CENTER, "Party", "body");
        let opening = std::mem::take(&mut self.opening);
        let ctx = frame.ui.ctx();
        let scale = ctx.screen_rect().height() / 900.0;
        let editor = Rect::from_min_size(
            ctx.screen_rect().min + vec2(98.0, 677.0) * scale,
            vec2(width - 84.0, 34.0) * scale,
        );
        let focused = edit(ctx, editor, draft, opening);
        if window.closed || !focused {
            let text = self.draft.take()?;
            if !window.closed && ctx.input(|i| i.key_pressed(Key::Enter)) {
                return message(&text).map(Intent::PartyChat);
            }
        }
        None
    }
}

// The skin's text_field has no keyboard-focus request. Give the editor
// focus on Enter without reaching into the skin's private widget IDs.
fn edit(ctx: &egui::Context, rect: Rect, draft: &mut String, opening: bool) -> bool {
    egui::Area::new(egui::Id::new("party-editor"))
        .order(egui::Order::Tooltip)
        .fixed_pos(rect.min)
        .fade_in(false)
        .show(ctx, |ui| {
            let response = ui.add_sized(
                rect.size(),
                egui::TextEdit::singleline(draft)
                    .font(egui::FontId::proportional(rect.height() * 0.55))
                    .char_limit(MAX_CHARS)
                    .hint_text("Message the group"),
            );
            if opening {
                response.request_focus();
            }
            response.has_focus()
        })
        .inner
}

#[cfg(test)]
mod tests {
    use super::*;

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
            let intent = chat.draw(&frame, &skin);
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
