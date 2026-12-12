//! The service window: what an innkeeper or a grave-keeper offers, at what
//! price, and a button for each (`Intent::Service`). Opened by the talk key
//! by a person with `serves` (quests.json), like a vendor's trading window.
//! The prices and whether an offer can be had come from the host
//! ([`Host::desk`]); this file only draws them.

use crate::host::{Desk, ServiceOp};
use crate::intent::Intent;
use engine::egui::{pos2, vec2, Align2, Pos2, Rect};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, Glyph};
use solvane_rules::inventory::coin_text;
use solvane_rules::services::Offer;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub struct ServiceUi {
    skin: Arc<UiSkin>,
    dir: PathBuf,
    open: Option<String>,
    key: String,
    /// The page of a hall master's lessons.
    page: usize,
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
    }
}

impl ServiceUi {
    pub fn new(ui_dir: &Path) -> EngineResult<ServiceUi> {
        Ok(ServiceUi {
            skin: Arc::new(UiSkin::load(ui_dir.join("skin.json"))?),
            dir: ui_dir.to_path_buf(),
            open: None,
            key: "F".into(),
            page: 0,
        })
    }

    pub fn open(&self) -> Option<&str> {
        self.open.as_deref()
    }

    pub fn open_with(&mut self, person: &str) {
        self.open = Some(person.to_string());
        self.page = 0;
    }

    pub fn close(&mut self) {
        self.open = None;
    }

    /// The talk key by a service person opens or shuts their window; true
    /// when it took the key.
    pub fn keys(
        &mut self,
        input: &Input,
        ctx: &engine::egui::Context,
        near: Option<&str>,
        talk: Key,
    ) -> bool {
        self.key = crate::top_bar::key_name(talk);
        if !input.pressed(talk) || ctx.wants_keyboard_input() {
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
        let size = ui.size();
        ui.label(
            pos2(size.x * 0.5, size.y - 190.0),
            Align2::CENTER_CENTER,
            &format!("{}  {kind}: {name}", self.key),
            "tip",
        );
    }

    fn portrait(&self, d: &Desk) -> String {
        let own = format!("img/portraits/services/{}.webp", d.person);
        if self.dir.join(&own).is_file() {
            own
        } else {
            format!("img/portraits/people/{}.webp", d.people)
        }
    }

    /// Draws the open window for `d`; returns the service asked for.
    pub fn draw(&mut self, frame: &Frame, d: &Desk) -> Option<Intent> {
        if self.open.as_deref() != Some(d.person.as_str()) {
            return None;
        }
        let portrait = self.portrait(d);
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, frame.time).design_height(900.0);
        let size = ui.size();
        let w = 1040.0_f32.min(size.x - 60.0);
        let r = Rect::from_min_size(pos2((size.x - w) * 0.5, 120.0), vec2(w, 600.0));
        ui.block("service", r.expand(30.0));
        ui.titled_panel(r, &d.kind);
        if ui
            .round_button(
                "service-close",
                pos2(r.max.x - 4.0, r.min.y + 4.0),
                20.0,
                Glyph::Close,
                "",
            )
            .clicked
        {
            self.close();
        }
        // Left: who they are and what they say.
        let left = Rect::from_min_size(r.min + vec2(24.0, 56.0), vec2(330.0, r.height() - 80.0));
        let cx = left.center().x;
        ui.medallion(
            ("service", d.person.as_str()),
            pos2(cx, left.min.y + 84.0),
            70.0,
            Glyph::Image(&portrait),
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
        let page = Rect::from_min_size(
            pos2(left.min.x, t.max.y + 14.0),
            vec2(left.width(), left.max.y - t.max.y - 14.0),
        );
        let book = ui.book(("service-greet", d.person.as_str()), page, false);
        ui.ink_text(
            &book,
            page.min + vec2(22.0, 20.0),
            page.width() - 44.0,
            &d.hail,
            "ink_body",
            0.15,
        );

        // Right: one row per offer.
        let right = Rect::from_min_max(
            pos2(left.max.x + 30.0, left.min.y),
            pos2(r.max.x - 24.0, left.max.y),
        );
        let mut y = right.min.y + 6.0;
        let mut asked = None;
        for (i, o) in d.offers.iter().enumerate() {
            let (name, what) = offer_words(o.offer);
            let row = Rect::from_min_size(pos2(right.min.x, y), vec2(right.width(), 104.0));
            ui.glass_panel(row, [6.0, 6.0, 6.0, 6.0]);
            ui.label(
                row.min + vec2(18.0, 12.0),
                Align2::LEFT_TOP,
                name,
                "heading",
            );
            ui.paragraph(
                row.min + vec2(18.0, 42.0),
                row.width() - 230.0,
                what,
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
            let label = o.not_now.as_deref().map_or(name, |_| "Not now");
            if ui
                .button(
                    ("service-offer", i),
                    b,
                    label,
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
                ui.label(
                    pos2(b.min.x - 12.0, b.center().y),
                    Align2::RIGHT_CENTER,
                    why,
                    "bad",
                );
            }
            y = row.max.y + 12.0;
        }
        // A hall master: the abilities waiting, a page at a time.
        if let Some(hall) = &d.hall {
            ui.label(pos2(right.min.x, y), Align2::LEFT_TOP, hall, "heading");
            y += 36.0;
            if let Some(why) = &d.not_yours {
                ui.paragraph(pos2(right.min.x, y), right.width(), why, "quiet");
            } else if d.lessons.is_empty() {
                let line =
                    "You have learned all there is for your level. Come back when you have grown.";
                ui.paragraph(pos2(right.min.x, y), right.width(), line, "quiet");
            }
            const PAGE: usize = 5;
            let pages = d.lessons.len().div_ceil(PAGE).max(1);
            self.page = self.page.min(pages - 1);
            for (i, l) in d
                .lessons
                .iter()
                .enumerate()
                .skip(self.page * PAGE)
                .take(PAGE)
            {
                let row = Rect::from_min_size(pos2(right.min.x, y), vec2(right.width(), 68.0));
                ui.glass_panel(row, [6.0, 6.0, 6.0, 6.0]);
                ui.label(
                    row.min + vec2(18.0, 10.0),
                    Align2::LEFT_TOP,
                    &l.name,
                    "heading",
                );
                let sub = match &l.not_now {
                    Some(why) => format!("Level {}   {why}", l.level),
                    None => format!("Level {}   {}", l.level, coin_text(l.price)),
                };
                let style = if l.not_now.is_some() { "bad" } else { "quiet" };
                ui.label(row.min + vec2(18.0, 40.0), Align2::LEFT_TOP, &sub, style);
                let b = Rect::from_min_size(
                    pos2(row.max.x - 160.0, row.min.y + 15.0),
                    vec2(142.0, 38.0),
                );
                if ui
                    .button(
                        ("service-learn", i),
                        b,
                        "Learn",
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
                y = row.max.y + 10.0;
            }
            if pages > 1 {
                let b = Rect::from_min_size(pos2(right.min.x, y + 4.0), vec2(120.0, 34.0));
                if ui
                    .button("service-prev", b, "Back", ButtonKind::Normal, self.page > 0)
                    .clicked
                {
                    self.page -= 1;
                }
                let n = format!("{} / {pages}", self.page + 1);
                ui.label(
                    pos2(b.max.x + 60.0, b.center().y),
                    Align2::CENTER_CENTER,
                    &n,
                    "quiet",
                );
                let b2 = b.translate(vec2(240.0, 0.0));
                if ui
                    .button(
                        "service-next",
                        b2,
                        "More",
                        ButtonKind::Normal,
                        self.page + 1 < pages,
                    )
                    .clicked
                {
                    self.page += 1;
                }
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
