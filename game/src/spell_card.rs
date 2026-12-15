//! Draws the words of `spell_text.rs`: an ability's full description with an
//! (i) button when it summons a pet, and the pet's own modal window. Shared
//! by every list of spells (the augment book, the hall master's lessons,
//! scroll cards), so they all read the same.
//!
//! ```ignore
//! let out = spell_card::details(&ui, "aug-card", rect, &details, &mut self.scroll);
//! if out.pet_info { self.pet_info.open(rules, pet, level, Some(class)); }
//! self.pet_info.draw(&ui); // after the window it belongs to: it is modal
//! ```

use crate::spell_text::{pet_details, AbilityDetails, PetDetails};
use engine::egui::{pos2, vec2, Align2, Rect};
use engine::ui_skin::{Glyph, SkinUi, Window};
use solvane_rules::Rules;
use std::hash::Hash;

/// One piece of a scrolled column of text.
pub enum Item {
    /// A section title.
    Heading(String),
    /// A label and its value side by side.
    Row(String, String),
    /// A wrapped paragraph in a text style, indented by the bullet.
    Para(String, &'static str, bool),
    /// The pet line with its (i) button.
    Pet(String),
    Gap(f32),
}

/// Line height of the skin's text styles used here (moon-glass sizes × 1.35).
fn line_h(style: &str) -> f32 {
    let size = match style {
        "heading" => 20.0,
        "small" => 12.0,
        "quiet" | "caption" => 13.0,
        _ => 14.0,
    };
    size * 1.35
}

/// The height `text` takes wrapped to `width`, from its width on one line.
fn estimate(ui: &SkinUi, text: &str, style: &str, width: f32) -> f32 {
    let w = ui.text_width(text, style) * 1.06;
    let lines = (w / width.max(1.0)).ceil().max(1.0);
    lines * line_h(style)
}

const LABEL_W: f32 = 96.0;

/// `text` as a sentence: a full stop at the end unless it has one.
pub fn sentence(text: &str) -> String {
    let t = text.trim_end();
    if t.ends_with(['.', '!', '?']) {
        t.to_string()
    } else {
        format!("{t}.")
    }
}
const BULLET: f32 = 14.0;

/// The label column: wide enough for the longest label ("Slashing weapons").
fn label_w(ui: &SkinUi, items: &[Item]) -> f32 {
    items
        .iter()
        .filter_map(|i| match i {
            Item::Row(l, _) => Some(ui.text_width(l, "stat") + 14.0),
            _ => None,
        })
        .fold(LABEL_W, f32::max)
}

fn height(ui: &SkinUi, it: &Item, width: f32, label_w: f32) -> f32 {
    match it {
        Item::Heading(_) => 34.0,
        Item::Row(_, v) => estimate(ui, v, "stat", width - label_w).max(line_h("stat")) + 4.0,
        Item::Para(t, s, b) => estimate(ui, t, s, width - if *b { BULLET } else { 0.0 }) + 6.0,
        Item::Pet(_) => 40.0,
        Item::Gap(g) => *g,
    }
}

/// Draws `items` in `rect`, scrolled by `scroll` (design units, kept in
/// range here) with the wheel when they do not fit. Returns whether the
/// pet line's (i) was clicked.
pub fn column(
    ui: &SkinUi,
    id: impl Hash + Copy,
    rect: Rect,
    items: &[Item],
    scroll: &mut f32,
) -> bool {
    let w = rect.width();
    let lw = label_w(ui, items);
    let hs: Vec<f32> = items.iter().map(|i| height(ui, i, w, lw)).collect();
    let total: f32 = hs.iter().sum();
    let max = (total - rect.height()).max(0.0);
    if max > 0.0 {
        let wheel = ui.wheel_rect(("spell-col", id), rect).wheel.y;
        *scroll -= wheel;
    }
    *scroll = scroll.clamp(0.0, max);
    let mut y = rect.min.y - *scroll;
    let mut clicked = false;
    let gold = ui.skin().color("gold");
    for (it, h) in items.iter().zip(&hs) {
        let top = y;
        y += h;
        // Only what lies wholly inside is drawn: the skin has no clipping.
        if top < rect.min.y - 0.5 || top + h > rect.max.y + 0.5 {
            continue;
        }
        let x = rect.min.x;
        match it {
            Item::Heading(t) => {
                ui.label_colored(pos2(x, top + 18.0), Align2::LEFT_CENTER, t, "caption", gold);
            }
            Item::Row(l, v) => {
                ui.label(
                    pos2(x, top + line_h("stat") * 0.5),
                    Align2::LEFT_CENTER,
                    l,
                    "stat",
                );
                ui.paragraph(pos2(x + lw, top), w - lw, v, "stat");
            }
            Item::Para(t, s, bullet) => {
                if *bullet {
                    ui.label(
                        pos2(x + 2.0, top + line_h(s) * 0.5),
                        Align2::LEFT_CENTER,
                        "•",
                        s,
                    );
                    ui.paragraph(pos2(x + BULLET, top), w - BULLET, t, s);
                } else {
                    ui.paragraph(pos2(x, top), w, t, s);
                }
            }
            Item::Pet(name) => {
                let at = pos2(x + 16.0, top + 20.0);
                let hit = ui.round_button(("spell-pet-info", id), at, 14.0, Glyph::Text("i"), "");
                let label = ui.hit_rect(
                    ("spell-pet-label", id),
                    Rect::from_min_size(pos2(x + 34.0, top + 6.0), vec2(w - 34.0, 28.0)),
                );
                ui.label_colored(
                    pos2(x + 38.0, top + 20.0),
                    Align2::LEFT_CENTER,
                    &format!("{name}: everything about it"),
                    "body",
                    if label.hovered || hit.hovered {
                        gold
                    } else {
                        ui.skin().color("text")
                    },
                );
                clicked |= hit.clicked || label.clicked;
            }
            Item::Gap(_) => {}
        }
    }
    if *scroll > 0.5 {
        ui.label_faded(
            pos2(rect.max.x, rect.min.y - 10.0),
            Align2::RIGHT_CENTER,
            "more above",
            "small",
            0.7,
        );
    }
    if *scroll < max - 0.5 {
        ui.label_faded(
            pos2(rect.max.x, rect.max.y + 10.0),
            Align2::RIGHT_CENTER,
            "more below",
            "small",
            0.7,
        );
    }
    clicked
}

/// What [`details`] did.
#[derive(Clone, Copy, Debug, Default)]
pub struct DetailsOut {
    /// The (i) of the pet the ability summons was clicked: open [`PetInfo`].
    pub pet_info: bool,
}

/// An ability's full description in `rect` (kind, facts, what it does, the
/// note, and the pet with its (i) button), scrolled by the wheel when long.
pub fn details(
    ui: &SkinUi,
    id: impl Hash + Copy,
    rect: Rect,
    d: &AbilityDetails,
    pet_name: Option<&str>,
    scroll: &mut f32,
) -> DetailsOut {
    let mut items = vec![Item::Para(d.kind.clone(), "small", false), Item::Gap(4.0)];
    for (l, v) in &d.facts {
        items.push(Item::Row(l.clone(), v.clone()));
    }
    items.push(Item::Heading("What it does".into()));
    if d.planned {
        items.push(Item::Para(
            "Not in the game yet: using it does nothing for now. This is what it will do:".into(),
            "body",
            false,
        ));
        items.push(Item::Para(d.description.clone(), "body", false));
    }
    for l in &d.lines {
        items.push(Item::Para(sentence(l), "body", true));
    }
    if let (Some(_), Some(n)) = (&d.pet, pet_name) {
        items.push(Item::Gap(4.0));
        items.push(Item::Pet(n.to_string()));
    }
    if !d.description.is_empty() && !d.planned {
        items.push(Item::Gap(8.0));
        items.push(Item::Para(d.description.clone(), "quiet", false));
    }
    DetailsOut {
        pet_info: column(ui, id, rect, &items, scroll),
    }
}

/// The pet's window: a modal over whatever opened it. Keep one in the
/// window state that lists spells; draw it after that window.
#[derive(Default)]
pub struct PetInfo {
    shown: Option<PetDetails>,
    scroll: f32,
}

impl PetInfo {
    /// Opens it on pet `pet` for an owner of `level` (`class`: the owner's).
    /// `boon`: what the pet augments picked on the summoning spell give.
    pub fn open(
        &mut self,
        rules: &Rules,
        pet: &str,
        level: u32,
        class: Option<&str>,
        boon: Option<&solvane_rules::augments::PetBoon>,
    ) {
        self.shown = pet_details(rules, pet, level, class, boon);
        self.scroll = 0.0;
    }

    pub fn is_open(&self) -> bool {
        self.shown.is_some()
    }

    pub fn close(&mut self) {
        self.shown = None;
    }

    /// What it shows (tests and demos).
    pub fn shown(&self) -> Option<&PetDetails> {
        self.shown.as_ref()
    }

    /// Draws the window when open; Escape or its close button shuts it.
    pub fn draw(&mut self, ui: &SkinUi) {
        let Some(p) = &self.shown else { return };
        let size = ui.size();
        let w = 620.0_f32.min(size.x - 40.0);
        let h = 760.0_f32.min(size.y - 60.0);
        let rect = Rect::from_center_size(pos2(size.x * 0.5, size.y * 0.5), vec2(w, h));
        let title = p.name.clone();
        // The panel is glass: darken the page under it well, so its text
        // does not show through (the window's own modal dim is lighter).
        ui.dim(0.9);
        let win = ui.window(Window::titled(("pet-info", p.id.as_str()), rect, &title).modal());
        let mut items = vec![
            Item::Para(
                format!("{}, at your level {}", p.kind, p.level),
                "small",
                false,
            ),
            Item::Heading("Stats".into()),
        ];
        for (l, v) in &p.stats {
            items.push(Item::Row(l.clone(), v.clone()));
        }
        if !p.attacks.is_empty() {
            items.push(Item::Heading("Attacks and abilities".into()));
            for (name, lines) in &p.attacks {
                items.push(Item::Para(name.clone(), "body", false));
                for l in lines {
                    items.push(Item::Para(sentence(l), "quiet", true));
                }
            }
        }
        if !p.specials.is_empty() {
            items.push(Item::Heading("Specials".into()));
            for l in &p.specials {
                items.push(Item::Para(sentence(l), "body", true));
            }
        }
        if !p.boons.is_empty() {
            items.push(Item::Heading("From your augments".into()));
            for l in &p.boons {
                items.push(Item::Para(sentence(l), "body", true));
            }
        }
        if !p.owner.is_empty() {
            items.push(Item::Heading("Your powers over it".into()));
            for l in &p.owner {
                items.push(Item::Para(sentence(l), "body", true));
            }
        }
        items.push(Item::Heading("How pets behave".into()));
        for l in &p.rules {
            items.push(Item::Para(sentence(l), "quiet", true));
        }
        let inner = Rect::from_min_max(rect.min + vec2(34.0, 64.0), rect.max - vec2(34.0, 30.0));
        column(ui, "pet-info-col", inner, &items, &mut self.scroll);
        if win.closed {
            self.shown = None;
        }
    }
}

/// An ability's description in a modal window of its own, for lists with
/// no room for it (the hall master's lessons). Its pet line opens
/// [`PetInfo`] over it. Keep one in the window state; draw it last.
#[derive(Default)]
pub struct SpellInfo {
    shown: Option<AbilityDetails>,
    scroll: f32,
    /// Owner level and class for the pet window.
    owner: (u32, String),
    pet: PetInfo,
}

impl SpellInfo {
    /// Opens it on `d`, read by a player of `level` and `class`.
    pub fn open(&mut self, d: AbilityDetails, level: u32, class: &str) {
        self.shown = Some(d);
        self.scroll = 0.0;
        self.owner = (level, class.to_string());
        self.pet.close();
    }

    pub fn is_open(&self) -> bool {
        self.shown.is_some()
    }

    pub fn close(&mut self) {
        self.shown = None;
        self.pet.close();
    }

    /// Draws the window (and the pet's over it) when open.
    pub fn draw(&mut self, ui: &SkinUi, rules: &Rules) {
        let Some(d) = &self.shown else { return };
        let size = ui.size();
        let w = 560.0_f32.min(size.x - 40.0);
        let h = 640.0_f32.min(size.y - 60.0);
        let rect = Rect::from_center_size(pos2(size.x * 0.5, size.y * 0.5), vec2(w, h));
        let title = d.name.clone();
        // The panel is glass: darken the page under it well, so its text
        // does not show through (the window's own modal dim is lighter).
        ui.dim(0.9);
        let win = ui.window(Window::titled(("spell-info", d.id.as_str()), rect, &title).modal());
        let inner = Rect::from_min_max(rect.min + vec2(34.0, 64.0), rect.max - vec2(34.0, 30.0));
        let pet_name = (d.pet.as_deref())
            .and_then(|p| rules.pet(p).ok())
            .map(|p| p.name.clone());
        let pet = d.pet.clone();
        let out = details(
            ui,
            "spell-info-col",
            inner,
            d,
            pet_name.as_deref(),
            &mut self.scroll,
        );
        if out.pet_info {
            if let Some(p) = pet {
                let (lv, class) = self.owner.clone();
                self.pet.open(rules, &p, lv, Some(&class), None);
            }
        }
        if win.closed {
            self.shown = None;
        }
        self.pet.draw(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::sentence;

    #[test]
    fn a_sentence_ends_with_one_full_stop() {
        assert_eq!(
            sentence("Lich-Guard (+40% pet health and threat)."),
            "Lich-Guard (+40% pet health and threat)."
        );
        assert_eq!(sentence("It heals"), "It heals.");
        assert_eq!(sentence("Run!"), "Run!");
    }
}
