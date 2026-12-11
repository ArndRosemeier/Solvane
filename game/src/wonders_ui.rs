//! The Wonders of Veridia book (key U): every wonder there is, the found
//! ones with their page and an ink plate (`ui/img/wonders/<kind>.webp`),
//! the rest as "an unknown wonder" with the place it hides in, so the book
//! itself says there is more to find.

use crate::wonders::Site;
use engine::egui::{pos2, vec2, Align2, Rect};
use engine::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub struct WondersUi {
    skin: std::sync::Arc<UiSkin>,
    pub open: bool,
    /// The key that opens it, as its title names it (follows Settings).
    pub key: String,
    picked: Option<String>,
    /// Dungeon and place names by id.
    places: BTreeMap<String, String>,
}

/// The plate of a kind of wonder, relative to the UI folder.
pub fn plate(kind: &str) -> String {
    format!("img/wonders/{kind}.webp")
}

impl WondersUi {
    /// Every kind's plate must be there: a missing one is an error now,
    /// not a blank page later.
    pub fn new(
        ui_dir: &Path,
        kinds: impl IntoIterator<Item = String>,
        places: BTreeMap<String, String>,
    ) -> EngineResult<WondersUi> {
        for k in kinds {
            let p = ui_dir.join(plate(&k));
            if !p.is_file() {
                return Err(EngineError::InvalidValue(format!(
                    "wonders: no plate for {k:?} ({})",
                    p.display()
                )));
            }
        }
        Ok(WondersUi {
            skin: std::sync::Arc::new(UiSkin::load(ui_dir.join("skin.json"))?),
            open: false,
            key: crate::top_bar::key_name(crate::options::Action::Wonders.default_key()),
            picked: None,
            places,
        })
    }

    /// The book's key toggles it, Escape closes it.
    pub fn keys(&mut self, input: &Input, ctx: &engine::egui::Context, key: Key) {
        self.key = crate::top_bar::key_name(key);
        if input.pressed(key) && !ctx.wants_keyboard_input() {
            self.open = !self.open;
        }
        if ctx.input(|i| i.key_pressed(engine::egui::Key::Escape)) {
            self.open = false;
        }
    }

    /// Opens the book at a wonder just found.
    pub fn show(&mut self, id: &str) {
        self.picked = Some(id.to_string());
    }

    pub fn draw(&mut self, frame: &Frame, sites: &[Site], found: &BTreeSet<String>) {
        if !self.open {
            return;
        }
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, frame.time).design_height(900.0);
        let click = frame.ui.ctx().input(|i| i.pointer.primary_clicked());
        let size = ui.size();
        let rect = Rect::from_center_size(pos2(size.x * 0.5, 450.0), vec2(1100.0, 640.0));
        ui.block("wonders", rect.expand(16.0));
        let page = ui.book("wonders", rect, true);
        let l = page.left.min + vec2(56.0, 44.0);
        let lw = page.left.width() - 112.0;
        let title = crate::top_bar::titled("Wonders of Veridia", &self.key);
        ui.ink_label(&page, l, Align2::LEFT_TOP, &title, "ink_title", 0.0, 0.0);
        let n = sites.iter().filter(|s| found.contains(&s.id)).count();
        ui.ink_label(
            &page,
            l + vec2(0.0, 44.0),
            Align2::LEFT_TOP,
            &format!("{n} of {} found", sites.len()),
            "ink_sub",
            0.1,
            0.0,
        );
        if self
            .picked
            .as_ref()
            .is_none_or(|p| !sites.iter().any(|s| &s.id == p))
        {
            self.picked = sites
                .iter()
                .find(|s| found.contains(&s.id))
                .or(sites.first())
                .map(|s| s.id.clone());
        }
        let mut y = l.y + 96.0;
        for (i, s) in sites.iter().enumerate() {
            let known = found.contains(&s.id);
            let row = Rect::from_min_size(pos2(l.x, y - 4.0), vec2(lw, 40.0));
            let picked = self.picked.as_deref() == Some(s.id.as_str());
            let style = match (picked, known) {
                (true, _) => "ink_label",
                (false, true) => "ink_body",
                (false, false) => "ink_note",
            };
            let name = if known {
                s.name.clone()
            } else {
                "An unknown wonder".to_string()
            };
            ui.ink_label(
                &page,
                pos2(l.x + 8.0, y),
                Align2::LEFT_TOP,
                &name,
                style,
                0.15 + i as f32 * 0.08,
                0.0,
            );
            ui.ink_rule(
                &page,
                pos2(l.x, y + 34.0),
                pos2(l.x + lw, y + 34.0),
                0.2 + i as f32 * 0.08,
            );
            if click && ui.pointer().is_some_and(|p| row.contains(p)) {
                self.picked = Some(s.id.clone());
            }
            y += 46.0;
        }
        // The right page: the plate and the page of the picked wonder.
        let r = page.right.min + vec2(56.0, 44.0);
        let rw = page.right.width() - 112.0;
        if let Some(s) = self
            .picked
            .as_deref()
            .and_then(|p| sites.iter().find(|s| s.id == p))
        {
            let where_ = self
                .places
                .get(&s.dungeon)
                .cloned()
                .unwrap_or_else(|| s.dungeon.clone());
            if found.contains(&s.id) {
                ui.ink_label(&page, r, Align2::LEFT_TOP, &s.name, "ink_title", 0.2, 0.0);
                ui.ink_label(
                    &page,
                    r + vec2(0.0, 44.0),
                    Align2::LEFT_TOP,
                    &format!("{}, in {where_}", s.kind_name),
                    "ink_sub",
                    0.3,
                    0.0,
                );
                let plate_rect =
                    Rect::from_min_size(r + vec2(0.0, 88.0), vec2(rw, rw * 9.0 / 16.0));
                ui.ink_image(&page, plate_rect, &plate(&s.kind), 0.35, 1.2);
                ui.ink_text(
                    &page,
                    pos2(r.x, plate_rect.max.y + 16.0),
                    rw,
                    &s.about,
                    "ink_body",
                    0.8,
                );
            } else {
                ui.ink_label(
                    &page,
                    r,
                    Align2::LEFT_TOP,
                    "Not yet seen",
                    "ink_title",
                    0.2,
                    0.0,
                );
                ui.ink_text(
                    &page,
                    r + vec2(0.0, 56.0),
                    rw,
                    &format!(
                        "Something worth the walk lies somewhere in {where_}. Those who came back speak of it, but none agree on what it is."
                    ),
                    "ink_note",
                    0.3,
                );
            }
        }
        let close = ui.round_button(
            "wonders-close",
            rect.right_top() + vec2(-6.0, 6.0),
            18.0,
            Glyph::Close,
            "",
        );
        if close.clicked {
            self.open = false;
        }
    }
}
