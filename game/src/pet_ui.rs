//! A persistent HUD control like the minimap. A menu window, even one
//! without Escape, would keep party chat and the Gate shortcut disabled.
//! Only layout lives here. The host supplies the state even for a guest.

use crate::host::Host;
use crate::intent::{Intent, PlayerId};
use engine::egui::{pos2, vec2, Align2, Pos2, Rect, Vec2};
use engine::ui_skin::{Glyph, SkinUi, Tooltip};
use solvane_rules::fight::{PetCommand, PetStance};
use PetCommand::{Attack, Follow, Stance, Stay};

#[derive(Default)]
pub struct PetUi {
    position: Option<Pos2>,
    grab: Option<Vec2>,
    folded: bool,
}

const WIDTH: f32 = 332.0;
const EDGE: f32 = 12.0;

fn label(command: PetCommand) -> &'static str {
    match command {
        Attack => "Attack my target",
        Stay => "Stay here",
        Follow => "Follow",
        Stance(PetStance::Aggressive) => "Aggressive",
        Stance(PetStance::Defensive) => "Defensive",
        Stance(PetStance::Passive) => "Passive",
    }
}

// At 900 design units the minimap's clock ends at 278. Keep the title
// reachable on a narrower screen and when unfolding at the bottom edge.
fn bounds(screen: Vec2, position: Option<Pos2>, folded: bool) -> Rect {
    let size = vec2(WIDTH, if folded { 65.0 } else { 147.0 });
    let default = pos2(screen.x - WIDTH - 24.0, 298.0);
    let at = position.unwrap_or(default);
    let x = at.x.clamp(EDGE, (screen.x - size.x - EDGE).max(EDGE));
    let top = if x + WIDTH > screen.x - 246.0 {
        294.0
    } else {
        90.0
    };
    let y = at.y.clamp(top, (screen.y - size.y - EDGE).max(top));
    Rect::from_min_size(pos2(x, y), size)
}

impl PetUi {
    pub fn draw(&mut self, ui: &mut SkinUi<'_>, host: &Host, who: PlayerId) -> Vec<Intent> {
        let fight = host.fight();
        let Some((owner, id)) = host
            .player(who)
            .and_then(|p| fight.pet_of(p.unit).map(|id| (p.unit, id)))
        else {
            self.grab = None;
            return Vec::new();
        };
        let pet = fight.unit(id);
        let target = pet.target().map(|t| fight.unit(t)).filter(|u| u.alive());
        let staying = fight.pet_staying(owner);
        let stance = fight.pet_stance(owner);
        let rect = bounds(ui.size(), self.position, self.folded);
        let at = rect.min;
        // The entire pane takes wheel and pointer input. Buttons are registered
        // afterwards, so a press on a command cannot also drag the pane.
        ui.wheel_rect("pet-wheel", rect);
        let drag = ui.hit_rect(("pet-move", id), rect);
        if let Some(p) = ui.pointer().filter(|_| drag.pressed) {
            let offset = *self.grab.get_or_insert(p - at);
            self.position = Some(p - offset);
        } else {
            self.grab = None;
        }
        ui.glass_panel(rect, [12.0; 4]);
        let fold = ui.round_button(
            "pet-fold",
            at + vec2(WIDTH - 21.0, 19.0),
            12.0,
            Glyph::Text(if self.folded { "+" } else { "-" }),
            "",
        );
        ui.label(
            at + vec2(15.0, 18.0),
            Align2::LEFT_CENTER,
            &pet.sheet().name,
            "name",
        );
        let (hp, max) = (pet.hp(), fight.max_hp(id));
        ui.label(
            at + vec2(WIDTH - 43.0, 18.0),
            Align2::RIGHT_CENTER,
            &format!("{:.0} / {:.0} HP", hp.ceil(), max.ceil()),
            "number",
        );
        ui.notched_bar(
            Rect::from_min_size(at + vec2(14.0, 31.0), vec2(WIDTH - 28.0, 7.0)),
            (hp / max.max(1.0)).clamp(0.0, 1.0),
            10,
        );
        let status = match target {
            Some(t) => format!("Attacking · {}", t.sheet().name),
            None if staying => "Staying here".into(),
            None => "Following you".into(),
        };
        let visible = if ui.text_width(&status, "number") <= WIDTH - 118.0 {
            &status
        } else {
            "Attacking"
        };
        ui.label(
            at + vec2(15.0, 51.0),
            Align2::LEFT_CENTER,
            visible,
            "number",
        );
        ui.label(
            at + vec2(WIDTH - 15.0, 51.0),
            Align2::RIGHT_CENTER,
            label(Stance(stance)),
            "key",
        );
        let mut out = Vec::new();
        let mut tip = None;
        if drag.hovered && !drag.pressed {
            tip = Some((pet.sheet().name.as_str(), "Drag to move the pet controls."));
        }
        if fold.hovered {
            tip = Some((
                "Pet controls",
                if self.folded {
                    "Show orders and stances."
                } else {
                    "Keep only health and status."
                },
            ));
        }
        if !self.folded {
            // Reuse the host's targeting, range and sight check, including the
            // precise refusal. Never order an attack merely by changing targets.
            let blocked = host.pet_attack_check(who).err().map(|e| e.message());
            let commands = [
                (Attack, "Send your pet after the enemy you selected.", 128.0),
                (Stay, "Stop and hold this spot.", 84.0),
                (Follow, "Recall your pet. It ignores attacks until combat ends or you order an attack or a new stance.", 84.0),
                (Stance(PetStance::Aggressive), "Respond to enemies threatening you.", 102.0),
                (Stance(PetStance::Defensive), "Stay on the first attacker until it dies or can no longer be attacked.", 101.0),
                (Stance(PetStance::Passive), "Only attack when you give an order.", 93.0),
            ];
            let mut x = EDGE;
            for (i, (command, detail, width)) in commands.into_iter().enumerate() {
                let title = label(command);
                if i == 3 {
                    x = EDGE;
                }
                let row = if i < 3 { 65.0 } else { 103.0 };
                let button = Rect::from_min_size(at + vec2(x, row), vec2(width, 32.0));
                x += width + 6.0;
                let active = match command {
                    Attack => target.is_some() && pet.target() == fight.unit(owner).target(),
                    Stay => staying,
                    Follow => !staying && target.is_none(),
                    Stance(s) => s == stance,
                };
                let disabled = if command == Attack { blocked } else { None };
                let hit = ui.card(("pet-order", id, i), button, active);
                let caption = if active { "key" } else { "number" };
                if active {
                    ui.label(
                        button.left_center() + vec2(11.0, 0.0),
                        Align2::CENTER_CENTER,
                        "•",
                        "key",
                    );
                }
                ui.label_faded(
                    button.center() + vec2(if active { 3.0 } else { 0.0 }, 0.0),
                    Align2::CENTER_CENTER,
                    title,
                    caption,
                    if disabled.is_some() { 0.45 } else { 1.0 },
                );
                if hit.hovered {
                    tip = Some((title, disabled.unwrap_or(detail)));
                }
                if hit.clicked && disabled.is_none() {
                    out.push(Intent::Pet(command));
                }
            }
        }
        if fold.clicked {
            self.folded = !self.folded;
        }
        if let (Some((title, text)), Some(p)) = (tip, ui.pointer()) {
            ui.tooltip(
                ("pet-help", title),
                p + vec2(14.0, 20.0),
                &Tooltip {
                    title,
                    title_color: None,
                    lines: &[(text, "tip")],
                    width: 260.0,
                },
            );
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pet_controls_clear_the_map_and_unfold_onscreen_after_a_resize() {
        let screen = vec2(1600.0, 900.0);
        let start = bounds(screen, None, false);
        assert!(start.top() > 278.0 && start.right() < screen.x);
        let folded = bounds(screen, Some(pos2(1500.0, 890.0)), true);
        let smaller = vec2(1200.0, 900.0);
        let open = bounds(smaller, Some(folded.min), false);
        assert!(open.right() < smaller.x && open.bottom() < smaller.y);
        assert_eq!(open.size(), start.size());
        assert!(bounds(smaller, Some(pos2(-40.0, -25.0)), false).left() >= 0.0);
    }
}
