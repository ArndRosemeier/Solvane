//! The talk key opens a named person's service desk (quests.json).
//! The prices and whether an offer can be had come from the host
//! ([`Host::desk`]); this file only draws them.

use crate::host::{Desk, DeskOffer, Lesson, Lore, ServiceOp};
use crate::intent::Intent;
use engine::egui::{pos2, vec2, Align2, Pos2, Rect};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, Glyph, SkinUi, Window};
use solvane_rules::inventory::coin_text;
use solvane_rules::services::Offer;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub struct ServiceUi {
    skin: Arc<UiSkin>,
    dir: PathBuf,
    portraits: BTreeSet<String>,
    open: Option<String>,
    key: String,
    /// The page of a hall master's lessons.
    page: Option<usize>,
    /// A lesson whose (i) was clicked: the game opens its ability dialog
    /// (taken once).
    pub ask: Option<String>,
}

/// What an offer is called on its button, and what it does, for the player.
pub fn offer_words(o: Offer) -> (&'static str, &'static str) {
    match o {
        Offer::Bind => ("Bind here", "Wake here after you fall and release."),
        Offer::Room => (
            "Rent a room",
            "Sleep until morning: health and power refill, and your gravestone is brought here with its coin.",
        ),
        Offer::Meal => ("Buy a hot meal", "Well-Fed: a little more health and faster recovery for 45 minutes."),
        Offer::Recall => (
            "Recall your gravestone",
            "The grave-keeper brings your gravestone here with its coin, and the tithe eases your Echo.",
        ),
        Offer::Bank => ("Open your vault", ""),
        Offer::Train => ("Train", ""),
        Offer::GraveGate => (
            "Open a gate to your grave",
            "Walk through to your gravestone while the gate is open. Anyone can follow.",
        ),
        Offer::SettleGate => ("Pay what you owe", "For the gate to your grave that you had on credit."),
        Offer::Passage => ("Open the way", "A free gate. Walk through while it is open. Anyone can follow."),
    }
}

/// What an offer is called at this desk.
fn offer_name(o: &DeskOffer) -> String {
    match &o.to {
        Some(to) => format!("To {to}"),
        None => offer_words(o.offer).0.to_string(),
    }
}

/// The words on its button.
fn offer_button(o: &DeskOffer) -> &'static str {
    match o.offer {
        _ if o.not_now.is_some() => "Not now",
        Offer::GraveGate | Offer::Passage => "Open gate",
        Offer::SettleGate => "Pay",
        offer => offer_words(offer).0,
    }
}

/// What the offer does; with a purse too light for it, also that the
/// gravestone's coin makes up the price.
fn offer_line(o: &DeskOffer) -> String {
    let part = coin_text(o.from_stone);
    match o.offer {
        Offer::Recall if o.from_stone > 0 => format!(
            "The grave-keeper brings your gravestone here and takes {part} of the tithe from the coin in it."
        ),
        Offer::Room if o.from_stone > 0 => format!(
            "Sleep until morning and wake healed. Your gravestone is brought here, and {part} of the price comes out of it."
        ),
        Offer::GraveGate if o.on_credit => {
            "Your purse is too light, so you get it on credit. This wizard opens you no other until it is paid.".into()
        }
        _ => offer_words(o.offer).1.to_string(),
    }
}

/// What the hall says of a lesson, and in which colour.
fn lesson_state(l: &Lesson, word: &str, far: bool) -> (String, &'static str) {
    match (l.lore, &l.not_now) {
        (Lore::Known, _) => ("Known".to_string(), "good"),
        (Lore::Quest, hint) => (hint.clone().unwrap_or_default(), "gold"),
        (_, Some(why)) => (why.clone(), "bad"),
        (Lore::Learn, None) => ("Ready to learn".to_string(), "gold"),
        (Lore::Scroll, None) => (format!("{word} for sale"), "text_quiet"),
        (Lore::InBags, None) if far => (format!("{word} in your bags"), "text_quiet"),
        (Lore::InBags, None) => (format!("{word} in your bags: click it to scribe"), "gold"),
    }
}

impl ServiceUi {
    pub fn new(ui_dir: &Path) -> EngineResult<ServiceUi> {
        // Index the art during preparation. A keeper without a custom portrait
        // should never trigger a per-frame filesystem check at the counter.
        let folder = ui_dir.join("img/portraits/services");
        let portraits = std::fs::read_dir(&folder)
            .and_then(|list| list.map(|f| Ok(f?.file_name().to_string_lossy().into_owned())).collect())
            .unwrap_or_else(|e: std::io::Error| {
                crate::glog!("solvane: no portraits from {}: {e}", folder.display());
                Default::default()
            });
        Ok(ServiceUi {
            portraits,
            skin: Arc::new(UiSkin::load(ui_dir.join("skin.json"))?),
            dir: ui_dir.to_path_buf(),
            open: None,
            key: "F".into(),
            page: None,
            ask: None,
        })
    }

    pub fn open(&self) -> Option<&str> {
        self.open.as_deref()
    }

    pub fn open_with(&mut self, person: &str) {
        self.open = Some(person.to_string());
        self.page = None;
    }

    pub fn close(&mut self) {
        self.open = None;
    }

    /// The talk key (or a click on the person: `pressed`) by a service
    /// person opens or shuts their window; true when it was taken.
    pub fn keys(&mut self, near: Option<&str>, talk: Key, pressed: bool) -> bool {
        self.key = crate::top_bar::key_name(talk);
        if !pressed {
            return false;
        }
        let Some(p) = near else { return false };
        if self.open.as_deref() == Some(p) {
            self.close();
        } else {
            self.open_with(p);
        }
        true
    }

    /// The line under the crosshair by a service person.
    pub fn hint(&self, frame: &Frame, name: &str, kind: &str) {
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        crate::key_caps::prompt(&ui, &self.key, &format!("{kind}: {name}"));
    }

    fn portrait(&self, d: &Desk) -> String {
        let own = format!("{}.webp", d.person);
        if self.portraits.contains(&own) {
            format!("img/portraits/services/{own}")
        } else {
            format!("img/portraits/people/{}.webp", d.people)
        }
    }

    /// Keep a full page of rows above the controls even on a short last page.
    fn list_start(
        &mut self,
        ui: &SkinUi,
        panel: Rect,
        rows: usize,
        per_page: usize,
        first: usize,
    ) -> usize {
        let pages = rows.div_ceil(per_page).max(1);
        let mut shown = self.page.unwrap_or(first / per_page).min(pages - 1);
        if pages > 1 {
            let at = pos2(panel.min.x, panel.max.y - 78.);
            let b = Rect::from_min_size(at, vec2(120., 34.));
            let prev = ui.button("service-prev", b, "Back", ButtonKind::Normal, shown > 0);
            let next = ui.button(
                "service-next",
                b.translate(vec2(240., 0.)),
                "More",
                ButtonKind::Normal,
                shown + 1 < pages,
            );
            let wheel = ui.wheel_rect("service-pages", panel).wheel.y;
            if prev.clicked || wheel > 0. {
                shown = shown.saturating_sub(1);
            } else if next.clicked || wheel < 0. {
                shown = (shown + 1).min(pages - 1);
            }
            ui.label(
                pos2(b.max.x + 60., b.center().y),
                Align2::CENTER_CENTER,
                &format!("{} / {pages}", shown + 1),
                "quiet",
            );
        }
        self.page = Some(shown);
        shown * per_page
    }

    fn greeting(&self, ui: &SkinUi, left: Rect, d: &Desk) -> bool {
        let cx = left.center().x;
        ui.medallion(
            ("service", d.person.as_str()),
            pos2(cx, left.min.y + 84.0),
            70.0,
            Glyph::Image(&self.portrait(d)),
            "",
            true,
            true,
        );
        let t = ui.label(
            pos2(cx, left.min.y + 168.0),
            Align2::CENTER_TOP,
            &d.name,
            "title",
        );
        let t = ui.label(
            pos2(cx, t.max.y + 4.0),
            Align2::CENTER_TOP,
            &d.title,
            "quiet",
        );
        let mut page = Rect::from_min_size(
            pos2(left.min.x, t.max.y + 14.0),
            vec2(left.width(), left.max.y - t.max.y - 14.0),
        );
        if d.talk {
            page.max.y -= 50.;
            let button = Rect::from_min_size(left.left_bottom() + vec2(24., -40.), vec2(left.width() - 48., 40.));
            if ui.button("service-talk", button, "Talk", ButtonKind::Normal, true).clicked {
                return true;
            }
        }
        let book = ui.book(("service-greet", d.person.as_str()), page, false);
        ui.ink_text(
            &book,
            page.min + vec2(22.0, 20.0),
            page.width() - 44.0,
            &d.hail,
            "ink_body",
            0.15,
        );
        false
    }

    /// Draw the desk and return the requested service.
    pub fn draw(&mut self, frame: &Frame, d: &Desk) -> Option<Intent> {
        if self.open.as_deref() != Some(d.person.as_str()) {
            return None;
        }
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, frame.time).design_height(900.0);
        let size = ui.size();
        let r = crate::top_bar::page(size, vec2(1040.0, 600.0));
        if ui.window(Window::titled("service", r, &d.kind).margin(30.0)).closed {
            self.close();
            return None;
        }
        // Left: who they are and what they say.
        let left = Rect::from_min_size(r.min + vec2(24.0, 56.0), vec2(330.0, r.height() - 80.0));
        if self.greeting(&ui, left, d) {
            self.close();
            return Some(Intent::converse(&d.person, None));
        }

        // Right: one row per offer.
        let right = Rect::from_min_max(
            pos2(left.max.x + 30.0, left.min.y),
            pos2(r.max.x - 24.0, left.max.y),
        );
        let mut y = right.min.y + 6.0;
        let mut asked = None;
        for (i, o) in d.offers.iter().enumerate() {
            let name = offer_name(o);
            let row = Rect::from_min_size(pos2(right.min.x, y), vec2(right.width(), 104.0));
            ui.glass_panel(row, [6.0, 6.0, 6.0, 6.0]);
            ui.label(
                row.min + vec2(18.0, 12.0),
                Align2::LEFT_TOP,
                &name,
                "heading",
            );
            ui.paragraph(
                row.min + vec2(18.0, 42.0),
                row.width() - 230.0,
                &offer_line(o),
                "quiet",
            );
            let price = if o.price == 0 {
                "Free".to_string()
            } else {
                coin_text(o.price)
            };
            ui.label(
                pos2(row.max.x - 18.0, row.min.y + 14.0),
                Align2::RIGHT_TOP,
                &price,
                "body",
            );
            let b =
                Rect::from_min_size(pos2(row.max.x - 190.0, row.max.y - 52.0), vec2(172.0, 38.0));
            if ui
                .button(
                    ("service-offer", i),
                    b,
                    offer_button(o),
                    ButtonKind::Primary,
                    o.not_now.is_none(),
                )
                .clicked
            {
                asked = Some(Intent::Service(ServiceOp {
                    person: d.person.clone(),
                    offer: o.offer,
                    ability: None,
                }));
            }
            if let Some(why) = &o.not_now {
                ui.label_colored(
                    pos2(b.min.x - 12.0, b.center().y),
                    Align2::RIGHT_CENTER,
                    why,
                    "body",
                    ui.skin().color("bad"),
                );
            }
            y = row.max.y + 12.0;
        }
        // A hall master: every ability of the class, a page at a time; the
        // reached ones are learned here, the far-off ones sold as scrolls.
        if let Some(hall) = &d.hall {
            ui.label(pos2(right.min.x, y), Align2::LEFT_TOP, hall, "heading");
            if d.not_yours.is_none() && !d.lessons.is_empty() {
                let known = (d.lessons.iter()).filter(|l| l.lore == Lore::Known).count();
                let n = format!("{known} of {} known", d.lessons.len());
                ui.label(pos2(right.max.x, y + 6.0), Align2::RIGHT_TOP, &n, "quiet");
            }
            y += 36.0;
            if let Some(why) = &d.not_yours {
                ui.paragraph(pos2(right.min.x, y), right.width(), why, "quiet");
            }
            const PAGE: usize = 6;
            // Opens on the page of the first thing to learn now, else the
            // first scroll for sale.
            let first = (d.lessons.iter().position(|l| l.lore == Lore::Learn))
                .or_else(|| d.lessons.iter().position(|l| l.lore == Lore::Scroll))
                .unwrap_or(0);
            let start = self.list_start(&ui, right, d.lessons.len(), PAGE, first);
            for (i, l) in d.lessons.iter().enumerate().skip(start).take(PAGE) {
                let row = Rect::from_min_size(pos2(right.min.x, y), vec2(right.width(), 60.0));
                ui.glass_panel(row, [6.0, 6.0, 6.0, 6.0]);
                let icon = format!("icons/abilities/{}/{}.webp", d.class, l.ability);
                let glyph = if self.dir.join(&icon).is_file() {
                    Glyph::Image(&icon)
                } else {
                    Glyph::Text(&l.name[..1])
                };
                // Abilities not reached yet are greyed.
                let far = l.level > d.level;
                ui.medallion(
                    ("service-lesson", l.ability.as_str()),
                    pos2(row.min.x + 34.0, row.center().y),
                    22.0,
                    glyph,
                    "",
                    l.lore == Lore::Learn,
                    !far,
                );
                let name_at = pos2(row.min.x + 68.0, row.min.y + 8.0);
                let alpha = if far { 0.6 } else { 1.0 };
                let name_box = ui.label_faded(name_at, Align2::LEFT_TOP, &l.name, "heading", alpha);
                // (i): what the ability does, in full (a pet's window from there).
                let info = ui.round_button(
                    ("service-lesson-info", l.ability.as_str()),
                    pos2(name_box.max.x + 20.0, name_box.center().y),
                    12.0,
                    Glyph::Text("i"),
                    "",
                );
                if info.clicked {
                    self.ask = Some(l.ability.clone());
                }
                let word = &d.scroll_word;
                let (state, color) = lesson_state(l, word, far);
                let sub = format!("Level {}   {state}", l.level);
                ui.label_colored(
                    row.min + vec2(68.0, 36.0),
                    Align2::LEFT_TOP,
                    &sub,
                    "body",
                    ui.skin().color(color),
                );
                let b = Rect::from_min_size(
                    pos2(row.max.x - 160.0, row.min.y + 11.0),
                    vec2(142.0, 38.0),
                );
                let button = match l.lore {
                    Lore::Learn => Some("Learn".to_string()),
                    Lore::Scroll => Some(format!("Buy {}", word.to_lowercase())),
                    Lore::Known | Lore::InBags | Lore::Quest => None,
                };
                if let Some(label) = button {
                    ui.label(
                        pos2(b.min.x - 14.0, b.center().y),
                        Align2::RIGHT_CENTER,
                        &coin_text(l.price),
                        "body",
                    );
                    if ui
                        .button(
                            ("service-learn", i),
                            b,
                            &label,
                            ButtonKind::Primary,
                            l.not_now.is_none(),
                        )
                        .clicked
                    {
                        asked = Some(Intent::Service(ServiceOp {
                            person: d.person.clone(),
                            offer: Offer::Train,
                            ability: Some(l.ability.clone()),
                        }));
                    }
                }
                y = row.max.y + 6.0;
            }
        }
        // The state the player is in, at the foot.
        let mut foot: Vec<String> = vec![format!("Your purse: {}", coin_text(d.purse))];
        if d.bound_here {
            foot.push("You are bound here.".into());
        }
        if let Some(c) = d.stone_coin {
            foot.push(format!("Your gravestone holds {}.", coin_text(c)));
        }
        let at: Pos2 = pos2(right.min.x, right.max.y - 24.0);
        ui.label(at, Align2::LEFT_CENTER, &foot.join("   "), "quiet");
        asked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wizards_rows_say_where_the_way_leads_and_what_is_on_credit() {
        let offer = |offer, on_credit, to: Option<&str>| DeskOffer {
            offer,
            price: 100,
            from_stone: 0,
            on_credit,
            to: to.map(str::to_owned),
            not_now: None,
        };
        assert_eq!(offer_name(&offer(Offer::Passage, false, Some("Far Spire"))), "To Far Spire");
        assert_eq!(offer_name(&offer(Offer::GraveGate, false, None)), "Open a gate to your grave");
        assert!(offer_line(&offer(Offer::GraveGate, true, None)).contains("on credit"));
        assert!(!offer_line(&offer(Offer::GraveGate, false, None)).contains("on credit"));
    }
}
