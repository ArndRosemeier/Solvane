//! Tivik's long histories: the link under an answer that names one (`Reply::history`) and the
//! two-page book it opens. The text comes from `QuestBook::history` (histories.json, built from
//! the world bible's chapter 7); the book lays it out once on opening and turns a spread at a time
//! with the buttons or the wheel. Escape or the close button shuts it; the talk stays open below.
use super::*;
use engine::egui::Pos2;
use engine::ui_skin::Book;
use solvane_rules::quests::History;

/// The skin picture beside the link (the journal's book).
const ICON: &str = "icons/menu/journal.webp";
/// Where the text stops above a page's foot (its turn buttons and number).
const FOOT: f32 = 92.0;
const GAP: f32 = 14.0;

/// What a page holds, in reading order.
#[derive(Clone, Debug, PartialEq)]
enum Block {
    Para(String),
    /// Tivik's margin note and signature, last.
    Note(String),
}

/// A history being read.
#[derive(Debug)]
pub(super) struct Reading {
    id: String,
    spread: usize,
    /// Laid out on the first frame (it needs the skin's fonts).
    pages: Vec<Vec<Block>>,
}

impl Reading {
    fn new(id: &str) -> Reading {
        Reading {
            id: id.to_string(),
            spread: 0,
            pages: vec![],
        }
    }
}

/// The page's text column: left edge and width.
fn column(page: Rect) -> (Pos2, f32) {
    (page.min + vec2(56., 44.), page.width() - 112.)
}

fn title_style(ui: &SkinUi, title: &str, w: f32) -> &'static str {
    ["ink_title", "ink_region", "ink_place"]
        .into_iter()
        .find(|s| ui.text_width(title, s) <= w)
        .unwrap_or("ink_label")
}

/// The height of the first page's heading: title, era line and rule.
fn heading_height(ui: &SkinUi, h: &History, w: f32) -> f32 {
    48. + ui.paragraph_height(w, &h.era, "ink_sub") + 26.
}

/// Splits `text` at sentence ends into a part that fits in `room` and the rest.
fn split_to_fit(ui: &SkinUi, text: &str, w: f32, room: f32) -> Option<(String, String)> {
    let mut ends: Vec<usize> = text
        .match_indices(". ")
        .chain(text.match_indices("? "))
        .chain(text.match_indices("! "))
        .map(|(i, _)| i + 1)
        .collect();
    ends.sort_unstable();
    let cut = ends
        .into_iter()
        .take_while(|&i| ui.paragraph_height(w, &text[..i], "ink_body") <= room)
        .last();
    cut.map(|i| (text[..i].to_string(), text[i..].trim_start().to_string()))
}

/// Pages of `h` for a column `w` wide and `tall` high (the first page also holds the heading).
fn lay_out(ui: &SkinUi, h: &History, w: f32, tall: f32) -> Vec<Vec<Block>> {
    let mut pages: Vec<Vec<Block>> = vec![vec![]];
    let mut room = tall - heading_height(ui, h, w);
    let mut queue: std::collections::VecDeque<String> = h.paragraphs.iter().cloned().collect();
    while let Some(p) = queue.pop_front() {
        let need = ui.paragraph_height(w, &p, "ink_body");
        if need <= room {
            room -= need + GAP;
            pages.last_mut().expect("a page").push(Block::Para(p));
            continue;
        }
        // Fill the rest of the page with whole sentences, carry the remainder over.
        let fresh = pages.last().is_some_and(|pg| pg.is_empty());
        match split_to_fit(ui, &p, w, room) {
            Some((head, tail)) if !tail.is_empty() => {
                pages.last_mut().expect("a page").push(Block::Para(head));
                queue.push_front(tail);
            }
            _ if fresh => {
                // Nothing smaller fits an empty page: let it run long rather than loop.
                pages.last_mut().expect("a page").push(Block::Para(p));
                room = 0.;
                continue;
            }
            _ => queue.push_front(p),
        }
        pages.push(vec![]);
        room = tall;
    }
    if !h.note.is_empty() {
        let note = format!("{}\n— Tivik, the Grand Athenaeum", h.note);
        if ui.paragraph_height(w, &note, "ink_note") + 24. > room {
            pages.push(vec![]);
        }
        pages.last_mut().expect("a page").push(Block::Note(note));
    }
    pages.retain(|p| !p.is_empty());
    pages
}

impl QuestUi {
    /// The link under an answer that names a history; returns the height it took.
    pub(super) fn history_link(
        &mut self,
        ui: &SkinUi,
        page: &Book,
        book: &QuestBook,
        t: &Talk,
        at: Pos2,
        start: f32,
    ) -> f32 {
        let Some(h) = t.reply.history.as_deref().and_then(|id| book.history(id)) else {
            return 0.;
        };
        let text = format!("Read Tivik's history of {}", h.title);
        let w = ui.text_width(&text, "ink_note") + 44.;
        let row = Rect::from_min_size(at, vec2(w, 34.));
        let ready = page.age > start;
        let hit = ui.hit_rect(("history-link", h.id.as_str()), row);
        if ready {
            ui.picture(
                Rect::from_center_size(row.left_center() + vec2(14., 0.), vec2(28., 28.)),
                ICON,
                0.9,
            );
        }
        ui.ink_label(
            page,
            row.left_center() + vec2(36., 0.),
            Align2::LEFT_CENTER,
            &text,
            "ink_note",
            start,
            0.,
        );
        if ready && hit.hovered {
            ui.ink_rule(
                page,
                row.left_bottom() + vec2(36., -4.),
                row.right_bottom() + vec2(-8., -4.),
                0.,
            );
            ui.tooltip(
                ("history-tip", h.id.as_str()),
                row.right_top() + vec2(12., -8.),
                &Tooltip {
                    title: &h.title,
                    title_color: None,
                    lines: &[("Open the long history in a book", "quiet")],
                    width: 280.,
                },
            );
        }
        if ready && hit.clicked {
            self.reading = Some(Reading::new(&h.id));
        }
        row.height() + 10.
    }

    /// The open history book, over everything else.
    pub(super) fn history_book(&mut self, ui: &SkinUi, book: &QuestBook) {
        let Some(r) = self.reading.as_mut() else {
            return;
        };
        let Some(h) = book.history(&r.id) else {
            self.reading = None;
            return;
        };
        let size = ui.size();
        let rect = Rect::from_center_size(pos2(size.x * 0.5, 450.), vec2(1120., 700.));
        let win = ui.window(Window::book(("history", h.id.as_str()), rect, true).modal());
        if win.closed {
            self.reading = None;
            return;
        }
        let page = win.book.expect("a book window has pages");
        let (l, w) = column(page.left);
        if r.pages.is_empty() {
            r.pages = lay_out(ui, h, w, page.left.max.y - FOOT - l.y);
        }
        let spreads = r.pages.len().div_ceil(2).max(1);
        let wheel = ui.wheel_rect("history-pages", page.rect).wheel.y;
        let prev = ui.button(
            "history-prev",
            Rect::from_min_size(pos2(l.x, page.left.max.y - 78.), vec2(114., 37.)),
            "Previous",
            ButtonKind::Normal,
            r.spread > 0,
        );
        let (rl, rw) = column(page.right);
        let next = ui.button(
            "history-next",
            Rect::from_min_size(
                pos2(rl.x + rw - 114., page.right.max.y - 78.),
                vec2(114., 37.),
            ),
            "Next",
            ButtonKind::Normal,
            r.spread + 1 < spreads,
        );
        if (prev.clicked || wheel > 0.) && r.spread > 0 {
            r.spread -= 1;
        }
        if (next.clicked || wheel < 0.) && r.spread + 1 < spreads {
            r.spread += 1;
        }
        for side in 0..2 {
            let n = r.spread * 2 + side;
            let leaf = if side == 0 { page.left } else { page.right };
            let (at, w) = column(leaf);
            let mut y = at.y;
            if n == 0 {
                y += heading(ui, &page, h, at, w);
            }
            if let Some(blocks) = r.pages.get(n) {
                for b in blocks {
                    y += draw_block(ui, &page, b, pos2(at.x, y), w);
                }
                let foot = pos2(leaf.center().x, leaf.max.y - 60.);
                ui.ink_label(
                    &page,
                    foot,
                    Align2::CENTER_CENTER,
                    &format!("{} / {}", n + 1, r.pages.len()),
                    "ink_sub",
                    0.,
                    0.,
                );
            }
        }
    }
}

/// Title, era line and rule at the head of the first page; returns their height.
fn heading(ui: &SkinUi, page: &Book, h: &History, at: Pos2, w: f32) -> f32 {
    ui.ink_label(
        page,
        at,
        Align2::LEFT_TOP,
        &h.title,
        title_style(ui, &h.title, w),
        0.,
        0.,
    );
    let era = ui.paragraph(at + vec2(0., 48.), w, &h.era, "ink_sub");
    let y = 48. + era + 12.;
    ui.ink_rule(page, at + vec2(0., y), at + vec2(w, y), 0.15);
    heading_height(ui, h, w)
}

fn draw_block(ui: &SkinUi, page: &Book, b: &Block, at: Pos2, w: f32) -> f32 {
    match b {
        Block::Para(text) => ui.paragraph(at, w, text, "ink_body") + GAP,
        Block::Note(text) => {
            ui.ink_rule(page, at + vec2(w * 0.3, 4.), at + vec2(w * 0.7, 4.), 0.);
            ui.paragraph(at + vec2(0., 18.), w, text, "ink_note") + 24.
        }
    }
}
