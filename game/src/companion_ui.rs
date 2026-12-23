//! A companion's orders panel, opened from its party frame (the "..." button
//! or a right click): its standing order as three medallions, what happens
//! if it falls, and parting ways. Orders go out as the party-chat lines the
//! companion already understands, so its answer shows in chat as before.
//! Only layout lives here; the game says who the companion is and acts on
//! the pick.

use crate::combat_hud::party_row;
use crate::party_chat::Order;
use engine::egui::{pos2, vec2, Align2, Pos2, Rect, Vec2};
use engine::ui_skin::{ButtonKind, Glyph, SkinUi, Tooltip, Window};
use solvane_rules::UnitId;

/// What the panel shows about one companion.
pub struct CompanionCard<'a> {
    pub unit: UnitId,
    pub name: &'a str,
    /// "Cleric 14".
    pub subtitle: &'a str,
    /// The order it follows now, if known.
    pub order: Option<Order>,
    /// What happens when it falls (one or two short lines).
    pub falls: [&'a str; 2],
    /// Why parting is not possible now.
    pub part_blocked: Option<&'a str>,
}

/// What the player chose on the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompanionPick {
    Order(Order),
    Part,
}

#[derive(Default)]
pub struct CompanionUi {
    open: Option<UnitId>,
}

const SIZE: Vec2 = vec2(300., 226.);
const RADIUS: f32 = 25.;

/// The panel beside the `row`th party frame, kept on screen.
fn bounds(screen: Vec2, row: usize) -> Rect {
    let frame = party_row(row);
    let y = (frame.center().y - 60.).clamp(12., (screen.y - SIZE.y - 12.).max(12.));
    Rect::from_min_size(pos2(frame.max.x + 12., y), SIZE)
}

fn medallion_at(rect: Rect, i: usize) -> Pos2 {
    pos2(rect.min.x + 55. + 95. * i as f32, rect.min.y + 92.)
}

fn part_rect(rect: Rect) -> Rect {
    Rect::from_min_size(rect.min + vec2(40., 184.), vec2(SIZE.x - 80., 30.))
}

impl CompanionUi {
    pub fn open(&self) -> Option<UnitId> {
        self.open
    }

    /// The frame's button: open this companion's panel, or close it again.
    pub fn toggle(&mut self, unit: UnitId) {
        self.open = if self.open == Some(unit) {
            None
        } else {
            Some(unit)
        };
    }

    pub fn close(&mut self) {
        self.open = None;
    }

    /// Draws the open panel for `card` (the companion in party frame `row`).
    /// Draw it after the HUD: drawing order is input order.
    pub fn draw(
        &mut self,
        ui: &SkinUi<'_>,
        row: usize,
        card: &CompanionCard,
    ) -> Option<CompanionPick> {
        if self.open != Some(card.unit) {
            return None;
        }
        let rect = bounds(ui.size(), row);
        let w = ui.window(Window::glass(
            ("companion-orders", card.unit),
            rect,
            [12.; 4],
        ));
        if w.closed {
            self.open = None;
            return None;
        }
        ui.label(
            rect.min + vec2(16., 22.),
            Align2::LEFT_CENTER,
            card.name,
            "name",
        );
        ui.label(
            rect.min + vec2(16., 42.),
            Align2::LEFT_CENTER,
            card.subtitle,
            "small",
        );
        let mut pick = None;
        let mut tip: Option<(&str, &str)> = None;
        for (i, order) in Order::ALL.into_iter().enumerate() {
            let hit = ui.medallion(
                ("companion-order", card.unit, i),
                medallion_at(rect, i),
                RADIUS,
                Glyph::Image(order.icon()),
                order.title(),
                card.order == Some(order),
                true,
            );
            if hit.hovered {
                tip = Some((order.title(), order.detail()));
            }
            if hit.clicked {
                pick = Some(CompanionPick::Order(order));
            }
        }
        for (k, line) in card.falls.iter().enumerate() {
            ui.label(
                pos2(rect.center().x, rect.min.y + 150. + 17. * k as f32),
                Align2::CENTER_CENTER,
                line,
                "small",
            );
        }
        let part = part_rect(rect);
        let hit = ui.button(
            ("companion-part", card.unit),
            part,
            "Part ways",
            ButtonKind::Normal,
            card.part_blocked.is_none(),
        );
        if hit.clicked {
            pick = Some(CompanionPick::Part);
        }
        if ui.pointer().is_some_and(|p| part.contains(p)) {
            tip = Some((
                "Part ways",
                card.part_blocked
                    .unwrap_or("They save their progress and head home. Talk to them there to travel together again."),
            ));
        }
        if let (Some((title, text)), Some(p)) = (tip, ui.pointer()) {
            ui.tooltip(
                ("companion-tip", title),
                p + vec2(14., 20.),
                &Tooltip {
                    title,
                    title_color: None,
                    lines: &[(text, "tip")],
                    width: 250.,
                },
            );
        }
        if pick.is_some() {
            self.open = None;
        }
        pick
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat_hud::orders_button;

    #[test]
    fn companion_panel_sits_beside_its_frame_on_screen_with_disjoint_buttons() {
        for screen in [vec2(1600., 900.), vec2(1200., 900.)] {
            for row in 0..3 {
                let rect = bounds(screen, row);
                assert!(rect.min.x > party_row(row).max.x && rect.max.x < screen.x);
                assert!(rect.min.y >= 12. && rect.max.y <= screen.y - 12.);
                assert!(!rect.contains(orders_button(party_row(row))));
                let part = part_rect(rect);
                assert!(rect.contains_rect(part));
                for i in 0..Order::ALL.len() {
                    let c = medallion_at(rect, i);
                    assert!(rect.shrink(RADIUS).contains(c));
                    // The label under the medallion clears the lines below.
                    assert!(c.y + RADIUS + 18. < rect.min.y + 142.);
                    if i > 0 {
                        assert!(medallion_at(rect, i - 1).distance(c) > 2. * RADIUS + 20.);
                    }
                }
            }
        }
    }

    #[test]
    fn the_orders_button_opens_and_closes_one_panel() {
        let mut ui = CompanionUi::default();
        ui.toggle(3);
        assert_eq!(ui.open(), Some(3));
        ui.toggle(4);
        assert_eq!(ui.open(), Some(4));
        ui.toggle(4);
        assert_eq!(ui.open(), None);
    }
}
