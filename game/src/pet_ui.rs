//! A persistent HUD control like the minimap. A menu window, even one
//! without Escape, would keep party chat and the Gate shortcut disabled.
//! Only layout lives here. The host supplies the state even for a guest.

use crate::host::Host;
use crate::intent::{Intent, PlayerId};
use engine::egui::{pos2, vec2, Align2, Pos2, Rect, Vec2};
use engine::ui_skin::{ButtonKind, Glyph, SkinUi, Tooltip};
use solvane_rules::fight::{PetCommand, PetStance};
use PetCommand::{Attack, Follow, Stance, Stay};

#[derive(Default)]
pub struct PetUi {
    position: Option<Pos2>,
    grab: Option<Vec2>,
    folded: bool,
    selected: Option<solvane_rules::UnitId>,
    /// The newest major pet when `selected` was picked. A new one takes its place.
    newest: Option<solvane_rules::UnitId>,
}

const WIDTH: f32 = 364.0;
const EDGE: f32 = 12.0;

// Keep each command, image and tooltip together. The same list preloads
// the icons during world setup and determines which intent a click sends.
const BUTTONS: [(PetCommand, &str, &str, &str); 6] = [
    (
        Attack,
        "icons/menu/pet_attack.webp",
        "Attack my target",
        "Send your pet after the selected enemy, even on Passive.",
    ),
    (
        Stay,
        "icons/menu/pet_stay.webp",
        "Stay here",
        "Stop fighting and hold this spot. Travelling out of range recalls your pet.",
    ),
    (
        Follow,
        "icons/menu/pet_follow.webp",
        "Follow",
        "Come back and hold fire until combat ends or you order an attack or a stance.",
    ),
    (
        Stance(PetStance::Aggressive),
        "icons/menu/pet_aggressive.webp",
        "Aggressive",
        "Prioritize enemies threatening you, switching when another turns on you.",
    ),
    (
        Stance(PetStance::Defensive),
        "icons/menu/pet_defensive.webp",
        "Defensive",
        "Stick with the first attacker until it dies or can no longer be attacked.",
    ),
    (
        Stance(PetStance::Passive),
        "icons/menu/pet_passive.webp",
        "Passive",
        "Only attack when you give an order.",
    ),
];

const RADIUS: f32 = 25.0;

fn dismiss_rect(panel: Rect) -> Rect {
    Rect::from_min_size(panel.max - vec2(124., 42.), vec2(112., 34.))
}

fn charm_clock(seconds: f32) -> String {
    if seconds.is_infinite() {
        "Charm · Permanent".into()
    } else {
        format!("Charm · up to {}", crate::host::rest_text(seconds))
    }
}

fn command_name(command: PetCommand) -> &'static str {
    BUTTONS.iter().find(|b| b.0 == command).unwrap().2
}

fn button_center(at: Pos2, i: usize) -> Pos2 {
    // Separate orders from stances by an extra gap.
    at + vec2(
        36.0 + 55.0 * i as f32 + if i >= 3 { 17.0 } else { 0.0 },
        73.0,
    )
}

// At 900 design units the minimap's clock ends at 278. Keep the title
// reachable on a narrower screen and when unfolding at the bottom edge.
pub(crate) fn bounds(screen: Vec2, position: Option<Pos2>, folded: bool) -> Rect {
    let size = vec2(WIDTH, if folded { 88.0 } else { 150.0 });
    let default = pos2(screen.x - WIDTH - 24.0, 298.0);
    let at = position.unwrap_or(default);
    let x = at.x.clamp(EDGE, (screen.x - size.x - EDGE).max(EDGE));
    let top = if x + WIDTH > screen.x - crate::world_map::MINIMAP_LEFT {
        294.0
    } else {
        90.0
    };
    let y = at.y.clamp(top, (screen.y - size.y - EDGE).max(top));
    Rect::from_min_size(pos2(x, y), size)
}

impl PetUi {
    pub(crate) fn images() -> impl Iterator<Item = &'static str> {
        BUTTONS.into_iter().map(|(_, image, ..)| image)
    }

    fn selector(&mut self, ui: &SkinUi<'_>, at: Pos2, pets: &[solvane_rules::UnitId], index: usize) -> bool {
        if pets.len() < 2 { return false; }
        let label = format!("{}/{} >", index + 1, pets.len());
        let next = ui.button("pet-next", Rect::from_min_size(at + vec2(5., 3.), vec2(74., 27.)),
            &label, ButtonKind::Normal, true);
        if next.clicked {
            self.selected = Some(pets[(index + 1) % pets.len()]);
        }
        next.hovered
    }

    /// The follower on the panel: the one picked here, else the one that spells
    /// on "your pet" reach. A new major pet takes its place.
    fn shown(&mut self, fight: &solvane_rules::fight::Fight<'_>, owner: solvane_rules::UnitId) -> Option<solvane_rules::UnitId> {
        let newest = fight.pet_of(owner);
        if self.newest != newest {
            (self.newest, self.selected) = (newest, None);
        }
        self.selected.or_else(|| fight.cared_pet(owner))
    }

    pub fn draw(&mut self, ui: &mut SkinUi<'_>, host: &Host, who: PlayerId) -> Vec<Intent> {
        let fight = host.fight();
        let owner = match host.player(who) { Some(p) => p.unit, None => return Vec::new() };
        let pets: Vec<_> = fight.pets_of(owner).collect();
        let Some(last) = pets.len().checked_sub(1) else {
            self.grab = None;
            self.selected = None;
            return Vec::new();
        };
        let shown = self.shown(fight, owner);
        let index = pets.iter().position(|&id| Some(id) == shown).unwrap_or(last);
        let id = pets[index];
        let pet = fight.unit(id);
        let target = pet.target().map(|t| fight.unit(t)).filter(|u| u.alive());
        let staying = fight.pet_staying(owner);
        let stance = fight.pet_stance(owner);
        let folded = self.folded || pet.minion();
        let rect = bounds(ui.size(), self.position, folded);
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
        let before = self.selected;
        let next = self.selector(ui, at, &pets, index);
        // Spells on "your pet" go to the one shown here.
        let picked = self.selected.filter(|&id| self.selected != before && !fight.unit(id).minion());
        let fold = (!pet.minion()).then(|| ui.round_button(
            "pet-fold", at + vec2(WIDTH - 21.0, 19.0), 12.0,
            Glyph::Text(if folded { "+" } else { "-" }), "",
        ));
        let button = dismiss_rect(rect);
        let dismiss = ui.button(("pet-dismiss", id), button, "Dismiss", ButtonKind::Danger, true);
        let charm = fight.charm_remaining(id).map(charm_clock);
        ui.label(
            pos2(at.x + 15., button.center().y),
            Align2::LEFT_CENTER,
            charm.as_deref().unwrap_or_else(|| if pet.minion() { "Minion - defends you" } else { command_name(Stance(stance)) }),
            "number",
        );
        let (hp, max) = (pet.hp(), fight.max_hp(id));
        let health = format!("{:.0} / {:.0} HP", hp.ceil(), max.ceil());
        let offset = if pets.len() > 1 { 68. } else { 0. };
        let room = WIDTH - offset - 69. - ui.text_width(&health, "number");
        let name = crate::combat_hud::hud_name(ui, &pet.sheet().name, room);
        ui.label(at + vec2(15. + offset, 18.), Align2::LEFT_CENTER, &name, "name");
        ui.label(at + vec2(WIDTH - 43., 18.), Align2::RIGHT_CENTER, &health, "number");
        ui.notched_bar(
            Rect::from_min_size(at + vec2(14.0, 31.0), vec2(WIDTH - 28.0, 7.0)),
            (hp / max.max(1.0)).clamp(0.0, 1.0),
            10,
        );
        let activity = if target.is_some() { Attack } else if staying { Stay } else { Follow };
        let mut out: Vec<_> = picked.map(|id| Intent::Pet(PetCommand::Choose(id))).into_iter().collect();
        let mut tip = None;
        let status;
        if drag.hovered && !drag.pressed {
            let action = target.map_or(command_name(activity), |t| t.sheet().name.as_str());
            status = format!(
                "{} · {}\nDrag to move the panel.",
                action,
                command_name(Stance(stance))
            );
            tip = Some((pet.sheet().name.as_str(), status.as_str()));
        }
        if next {
            tip = Some(("Next follower", "Cycle followers. Spells on your pet, such as healing, go to the one shown. Orders apply to all major pets. Dismiss affects only this one."));
        }
        if fold.as_ref().is_some_and(|hit| hit.hovered) {
            tip = Some((
                "Pet controls",
                if self.folded {
                    "Show orders and stances."
                } else {
                    "Hide orders and stances."
                },
            ));
        }
        if !folded {
            // Reuse the host's targeting, range and sight check, including the
            // precise refusal. Never order an attack merely by changing targets.
            let blocked = host.pet_attack_check(who).err().map(|e| e.message());
            for (i, (command, image, title, detail)) in BUTTONS.into_iter().enumerate() {
                let center = button_center(at, i);
                let active = command == activity || command == Stance(stance);
                let disabled = if command == Attack { blocked } else { None };
                // A pet may be fighting a different target even if a new
                // Attack is unavailable. The jewel always shows actual state.
                let hit = ui.medallion(
                    ("pet-order", id, i),
                    center,
                    RADIUS,
                    Glyph::Image(image),
                    "",
                    active,
                    disabled.is_none(),
                );
                if active {
                    ui.pips(center + vec2(0., RADIUS), 1, 1);
                }
                // A disabled medallion suppresses its hit, including hover.
                if hit.hovered
                    || (disabled.is_some()
                        && ui.pointer().is_some_and(|p| p.distance(center) <= RADIUS))
                {
                    tip = Some((title, disabled.unwrap_or(detail)));
                }
                if hit.clicked {
                    out.push(Intent::Pet(command));
                }
            }
        }
        if dismiss.hovered {
            tip = Some((
                "Dismiss",
                if pet.charmed() {
                    "Break the charm now. The freed creature will attack you."
                } else {
                    "Send your pet away. You can summon it again."
                },
            ));
        }
        if dismiss.clicked {
            out.push(Intent::Pet(PetCommand::DismissOne(id)));
        }
        if fold.is_some_and(|hit| hit.clicked) {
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
    fn pet_buttons_have_distinct_art_and_disjoint_hit_areas() {
        let rect = bounds(vec2(1600., 900.), None, false);
        for (i, (cmd, icon, title, detail)) in BUTTONS.into_iter().enumerate() {
            assert!(solvane_base::repo::game().join("ui")
                .join(icon)
                .is_file());
            assert!(!title.is_empty() && !detail.is_empty());
            let center = button_center(rect.min, i);
            assert!(rect.shrink(RADIUS).contains(center));
            assert!(center.y - RADIUS > rect.top() + 38.);
            assert!(dismiss_rect(rect).top() > center.y + RADIUS);
            for (j, other) in BUTTONS[..i].iter().enumerate() {
                assert_ne!(other.0, cmd);
                assert_ne!(other.1, icon);
                assert!(button_center(rect.min, j).distance(center) > RADIUS * 2.);
            }
        }
    }

    #[test]
    fn dismiss_and_the_charm_clock_stay_clear_even_when_folded() {
        for folded in [true, false] {
            let rect = bounds(vec2(1600., 900.), None, folded);
            let button = dismiss_rect(rect);
            assert!(rect.contains_rect(button));
            assert!(button.top() > rect.top() + 38. && button.left() - rect.left() > 225.);
        }
        assert_eq!(charm_clock(f32::INFINITY), "Charm · Permanent");
        assert_eq!(charm_clock(60.01), "Charm · up to 1:01");
        assert_eq!(charm_clock(0.01), "Charm · up to 0:01");
    }

    #[test]
    fn pet_controls_clear_the_map_and_unfold_onscreen_after_a_resize() {
        let screen = vec2(1600.0, 900.0);
        let start = bounds(screen, None, false);
        assert!(start.top() > 278.0 && start.right() < screen.x);
        for width in [1200., 1600., 2100.] {
            for folded in [true, false] {
                let pet = bounds(vec2(width, 900.), None, folded);
                assert!(!pet.intersects(crate::combat_hud::left_column(0)));
            }
        }
        let folded = bounds(screen, Some(pos2(1500.0, 890.0)), true);
        let smaller = vec2(1200.0, 900.0);
        let open = bounds(smaller, Some(folded.min), false);
        assert!(open.right() < smaller.x && open.bottom() < smaller.y);
        assert_eq!(open.size(), start.size());
        assert!(bounds(smaller, Some(pos2(-40.0, -25.0)), false).left() >= 0.0);
    }
}
