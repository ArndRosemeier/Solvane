//! The fallen player's panel (`death.json` release): what was lost, how long
//! until they wake at their bind point on their own, and the Release button.
//! While it shows they may still be raised by a friend's resurrection.

use crate::host::Host;
use crate::intent::{Intent, PlayerId};
use engine::egui::{pos2, vec2, Align2, Rect};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, Window};
use std::path::Path;

pub struct DeathUi {
    skin: std::sync::Arc<UiSkin>,
}

impl DeathUi {
    pub fn new(ui_dir: &Path) -> EngineResult<DeathUi> {
        Ok(DeathUi {
            skin: std::sync::Arc::new(UiSkin::load(ui_dir.join("skin.json"))?),
        })
    }

    /// Draws the panel while `me` lies dead; the Release button (or Enter)
    /// gives [`Intent::Release`].
    pub fn draw(&self, frame: &Frame, host: &Host, me: PlayerId) -> Option<Intent> {
        let p = host.player(me)?;
        let since = p.dead_since?;
        let left = (host.rules().release_wait() - (host.time_s() - since)).max(0.0);
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        let size = ui.size();
        let rect = Rect::from_center_size(pos2(size.x * 0.5, 250.0), vec2(560.0, 230.0));
        // Not shut by hand: only Release (or a resurrection) ends it.
        ui.window(
            Window::titled("death", rect, "You have fallen")
                .no_close_button()
                .no_escape(),
        );
        let coin = p.kit.gravestone.as_ref().map_or(0, |s| s.coin);
        let stone = if coin > 0 {
            format!(
                "Your gravestone holds {}.",
                solvane_rules::inventory::coin_text(coin)
            )
        } else {
            "A gravestone marks where you fell.".to_string()
        };
        let raise = if host.in_party() {
            "A friend's resurrection can still raise you here."
        } else {
            "Release to wake at your bind point."
        };
        let mut y = rect.min.y + 66.0;
        for line in [
            stone,
            raise.to_string(),
            format!(
                "You wake at your bind point by yourself in {}:{:02}.",
                (left / 60.0) as u32,
                (left % 60.0) as u32
            ),
        ] {
            ui.label(pos2(rect.center().x, y), Align2::CENTER_TOP, &line, "body");
            y += 28.0;
        }
        let b = Rect::from_center_size(pos2(rect.center().x, rect.max.y - 34.0), vec2(220.0, 40.0));
        let enter = frame
            .ui
            .ctx()
            .input(|i| i.key_pressed(engine::egui::Key::Enter));
        (ui.button("death-release", b, "Release", ButtonKind::Primary, true)
            .clicked
            || enter)
            .then_some(Intent::Release)
    }
}
