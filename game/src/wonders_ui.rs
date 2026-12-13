//! The Wonders of Veridia book (key U): every wonder there is, the found
//! ones with their page and an ink plate (`ui/img/wonders/<kind>.webp`),
//! the rest as "an unknown wonder" with the place it hides in, so the book
//! itself says there is more to find.

use crate::wonders::Site;
use engine::egui::{pos2, vec2, Align2, Rect};
use engine::prelude::*;
use engine::ui_skin::Window;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Index rows shown per left page of the Wonders book.
pub const INDEX_ROWS_PER_PAGE: usize = 9;

/// Pure geometry of the left-page index, testable without a GPU.
#[derive(Clone, Debug)]
pub struct IndexLayout {
    pub page: usize,
    pub pages: usize,
    pub start: usize,
    pub end: usize,
    pub rows: Vec<Rect>,
    pub prev: Option<Rect>,
    pub next: Option<Rect>,
    pub footer_center: Option<engine::egui::Pos2>,
}

/// Computes non-overlapping left-page row and pager rects strictly inside
/// `left_page` for `total` wonders at zero-based `page`.
pub fn layout_index(left_page: Rect, total: usize, page: usize) -> IndexLayout {
    let pages = total.div_ceil(INDEX_ROWS_PER_PAGE).max(1);
    let page = page.min(pages - 1);
    let start = (page * INDEX_ROWS_PER_PAGE).min(total);
    let end = (start + INDEX_ROWS_PER_PAGE).min(total);
    let l = left_page.min + vec2(56.0, 44.0);
    let lw = left_page.width() - 112.0;
    let mut rows = Vec::with_capacity(end - start);
    let mut y = l.y + 88.0;
    for _ in start..end {
        rows.push(Rect::from_min_size(pos2(l.x, y - 4.0), vec2(lw, 38.0)));
        y += 42.0;
    }
    let (prev, next, footer_center) = if pages > 1 {
        let fy = left_page.max.y - 74.0;
        let btn_w = 110.0;
        let btn_h = 30.0;
        (
            Some(Rect::from_min_size(pos2(l.x, fy), vec2(btn_w, btn_h))),
            Some(Rect::from_min_size(
                pos2(l.x + lw - btn_w, fy),
                vec2(btn_w, btn_h),
            )),
            Some(pos2(l.x + lw * 0.5, fy + 4.0)),
        )
    } else {
        (None, None, None)
    };
    IndexLayout {
        page,
        pages,
        start,
        end,
        rows,
        prev,
        next,
        footer_center,
    }
}

pub struct WondersUi {
    skin: std::sync::Arc<UiSkin>,
    pub open: bool,
    /// The key that opens it, as its title names it (follows Settings).
    pub key: String,
    picked: Option<String>,
    page: usize,
    follow_picked: bool,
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
            page: 0,
            follow_picked: false,
            places,
        })
    }

    /// The book's key toggles it (Escape and the close button shut its window).
    pub fn keys(&mut self, input: &Input, ctx: &engine::egui::Context, key: Key) {
        self.key = crate::top_bar::key_name(key);
        if input.pressed(key) && !ctx.wants_keyboard_input() {
            self.open = !self.open;
        }
    }

    /// Opens the book at a wonder just found (jumping to its index page).
    pub fn show(&mut self, id: &str) {
        self.picked = Some(id.to_string());
        self.follow_picked = true;
    }

    pub fn draw(&mut self, frame: &Frame, sites: &[Site], found: &BTreeSet<String>) {
        if !self.open {
            return;
        }
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, frame.time).design_height(900.0);
        let size = ui.size();
        let rect = Rect::from_center_size(pos2(size.x * 0.5, 450.0), vec2(1100.0, 640.0));
        let win = ui.window(Window::book("wonders", rect, true));
        if win.closed {
            self.open = false;
            return;
        }
        let page = win.book.expect("a book window has pages");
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
            self.follow_picked = true;
        }
        if self.follow_picked {
            if let Some(idx) = self
                .picked
                .as_deref()
                .and_then(|p| sites.iter().position(|s| s.id == p))
            {
                self.page = idx / INDEX_ROWS_PER_PAGE;
            }
            self.follow_picked = false;
        }
        let layout = layout_index(page.left, sites.len(), self.page);
        self.page = layout.page;
        for (i, (s, row)) in sites[layout.start..layout.end]
            .iter()
            .zip(&layout.rows)
            .enumerate()
        {
            let y = row.min.y + 4.0;
            let known = found.contains(&s.id);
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
                0.12 + i as f32 * 0.05,
                0.0,
            );
            ui.ink_rule(
                &page,
                pos2(l.x, y + 32.0),
                pos2(l.x + lw, y + 32.0),
                0.16 + i as f32 * 0.05,
            );
            if ui.hit_rect(("wonder-row", &s.id), *row).clicked {
                self.picked = Some(s.id.clone());
            }
        }
        if layout.pages > 1 {
            if let Some(center) = layout.footer_center {
                ui.ink_label(
                    &page,
                    center,
                    Align2::CENTER_TOP,
                    &format!("Page {} of {}", layout.page + 1, layout.pages),
                    "ink_note",
                    0.2,
                    0.0,
                );
            }
            if let Some(prev) = layout.prev {
                let can_prev = layout.page > 0;
                ui.ink_label(
                    &page,
                    pos2(prev.min.x + 4.0, prev.min.y + 4.0),
                    Align2::LEFT_TOP,
                    "< Previous",
                    if can_prev { "ink_label" } else { "ink_note" },
                    0.2,
                    0.0,
                );
                if can_prev && ui.hit_rect("wonders-prev", prev).clicked {
                    self.page -= 1;
                }
            }
            if let Some(next) = layout.next {
                let can_next = layout.page + 1 < layout.pages;
                ui.ink_label(
                    &page,
                    pos2(next.max.x - 4.0, next.min.y + 4.0),
                    Align2::RIGHT_TOP,
                    "Next >",
                    if can_next { "ink_label" } else { "ink_note" },
                    0.2,
                    0.0,
                );
                if can_next && ui.hit_rect("wonders-next", next).clicked {
                    self.page += 1;
                }
            }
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wonders::WondersFile;

    #[test]
    fn wonders_book_fits_twelve_or_more_entries_and_loads_all_ink_plates() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let data = root.join("../data");
        let ui_dir = root.join("ui");
        let file = WondersFile::load(&data).unwrap();
        let total = file.total_places();
        assert!(total >= 12, "expected at least 12 wonders, got {total}");

        // WondersUi::new verifies every kind's ink plate exists on disk.
        let _ui = WondersUi::new(&ui_dir, file.kinds.keys().cloned(), BTreeMap::new()).unwrap();

        // Also check each plate is a valid WebP image header (RIFF..WEBP).
        for kind in file.kinds.keys() {
            let p = ui_dir.join(plate(kind));
            let bytes = std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            assert!(
                bytes.len() > 16 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP",
                "{} is not a valid WebP plate",
                p.display()
            );
        }

        // Book left page (half of the 1100 x 640 spread).
        let left_page = Rect::from_min_size(pos2(0.0, 0.0), vec2(550.0, 640.0));
        let inner = left_page.shrink2(vec2(32.0, 32.0));
        for count in [4usize, total, 12, 24, 37] {
            let first = layout_index(left_page, count, 0);
            let mut covered = 0usize;
            for page_idx in 0..first.pages {
                let lay = layout_index(left_page, count, page_idx);
                assert_eq!(lay.page, page_idx);
                assert_eq!(lay.rows.len(), lay.end - lay.start);
                covered += lay.rows.len();
                for w in lay.rows.windows(2) {
                    assert!(
                        w[0].max.y <= w[1].min.y,
                        "overlapping rows on page {page_idx} for {count} wonders"
                    );
                }
                for r in &lay.rows {
                    assert!(
                        inner.contains_rect(*r),
                        "row {r:?} escapes left page {inner:?} for {count} wonders"
                    );
                }
                if lay.pages > 1 {
                    let prev = lay.prev.expect("pager prev rect");
                    let next = lay.next.expect("pager next rect");
                    assert!(inner.contains_rect(prev), "prev {prev:?} escapes page");
                    assert!(inner.contains_rect(next), "next {next:?} escapes page");
                    assert!(prev.max.x < next.min.x, "prev/next overlap");
                    if let Some(last) = lay.rows.last() {
                        assert!(
                            last.max.y < prev.min.y,
                            "rows collide with pager footer ({} >= {})",
                            last.max.y,
                            prev.min.y
                        );
                    }
                }
            }
            assert_eq!(covered, count, "pagination lost entries for count={count}");
        }
    }
}
