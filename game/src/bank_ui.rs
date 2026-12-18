//! The bank window, on the same skin and in the same three panes as a
//! vendor's: the banker on the left, the vault (or the Heirloom Chest) in
//! the middle, the player's bags on the right.
//!
//! Click a thing in the bags to put it in the open chest's first free
//! cell; click a thing in the chest to take it out into the bags; or drag
//! it from cell to cell. Inner-sanctum cells that take nothing now are
//! shaded (things in them still come out). Draws from [`BankView`];
//! answers with `ItemOp::Move` intents, which the host checks
//! (host_bank.rs).

use super::{rgb32, TradeUi};
use crate::intent::Intent;
use crate::item_view::{rarity_rgb, BankCell, BankView, Card};
use engine::egui::{pos2, vec2, Align2, Color32, Pos2, Rect};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, Glyph, Window};
use solvane_rules::inventory::{ItemOp, Loc};

/// Drag keys of the bank window's cells.
const BANK_KEY: u64 = 40_000;

fn mv(from: Loc, to: Loc) -> Intent {
    Intent::Item(ItemOp::Move { from, to })
}

fn first_free(cells: &[BankCell]) -> Option<Loc> {
    cells
        .iter()
        .find(|c| c.card.is_none() && !c.locked)
        .map(|c| c.at)
}

impl TradeUi {
    /// The banker whose vaults are open.
    pub fn bank_open(&self) -> Option<&str> {
        self.bank.as_deref()
    }

    pub fn open_bank(&mut self, banker: &str) {
        self.bank = Some(banker.to_string());
        self.open = None;
    }

    pub fn close_bank(&mut self) {
        self.bank = None;
    }

    /// The talk key by a banker opens or shuts their vaults; true when it took the key.
    pub fn bank_keys(
        &mut self,
        input: &Input,
        ctx: &engine::egui::Context,
        near: Option<&str>,
        talk: Key,
    ) -> bool {
        if !input.pressed(talk) || ctx.wants_keyboard_input() {
            return false;
        }
        let Some(b) = near else { return false };
        if self.bank.as_deref() == Some(b) {
            self.close_bank();
        } else {
            self.open_bank(b);
        }
        true
    }

    /// The hint over a banker in reach while the window is shut.
    pub fn bank_hint(&self, frame: &Frame, name: &str) {
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        let size = ui.size();
        ui.label(
            pos2(size.x * 0.5, size.y - 190.0),
            Align2::CENTER_CENTER,
            &format!("{}  Open your vault with {name}", self.key),
            "tip",
        );
    }

    /// Draws the open bank window from `v`; returns the moves asked for.
    pub fn draw_bank(&mut self, frame: &Frame, v: &BankView) -> Vec<Intent> {
        let mut out = vec![];
        if self.bank.as_deref() != Some(v.banker.as_str()) {
            return out;
        }
        if v.heirloom.is_empty() {
            self.heirloom_tab = false;
        }
        let chest: &[BankCell] = if self.heirloom_tab {
            &v.heirloom
        } else {
            &v.vault
        };
        // Icons first: the skin borrows the UI for the rest of the frame.
        let chest_icons: Vec<Option<String>> = (chest.iter())
            .map(|c| c.card.as_ref().and_then(|c| self.icon(&c.icon)))
            .collect();
        let bag_icons: Vec<Option<String>> = (v.cells.iter())
            .map(|c| c.card.as_ref().and_then(|c| self.icon(&c.icon)))
            .collect();
        let own = format!("img/portraits/services/{}.webp", v.banker);
        let portrait = if self.dir.join(&own).is_file() {
            own
        } else {
            format!("img/portraits/people/{}.webp", v.people)
        };
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, frame.time).design_height(900.0);
        let size = ui.size();
        let win = ui.window(Window::bare("bank", Rect::from_min_size(Pos2::ZERO, size)).no_close_button());
        if win.closed {
            self.close_bank();
        }
        ui.dim(0.72);
        ui.vignette(0.9);
        let total = 1420.0_f32.min(size.x - 60.0);
        let x0 = (size.x - total) * 0.5;
        let left = Rect::from_min_size(pos2(x0, 96.0), vec2(340.0, 690.0));
        let mid = Rect::from_min_size(pos2(left.max.x + 24.0, 96.0), vec2(600.0, 690.0));
        let right = Rect::from_min_max(pos2(mid.max.x + 24.0, 96.0), pos2(x0 + total, 786.0));

        banker(&ui, v, left, &portrait);
        let talk = Rect::from_min_size(pos2(left.min.x + 24., left.max.y - 64.), vec2(left.width() - 48., 38.));
        if ui.button("bank-talk", talk, "Talk", ButtonKind::Normal, true).clicked {
            self.close_bank();
            out.push(Intent::converse(&v.banker, None));
            return out;
        }
        // The chest: the vault or the Heirloom Chest.
        let title = if self.heirloom_tab {
            "Heirloom Chest"
        } else {
            "Your Vault"
        };
        ui.titled_panel(mid, title);
        let tab_w = 200.0;
        let tabs = Rect::from_min_size(
            pos2(mid.center().x - tab_w - 6.0, mid.min.y + 52.0),
            vec2(tab_w, 34.0),
        );
        if ui
            .button(
                "bank-vault",
                tabs,
                "Vault",
                if self.heirloom_tab {
                    ButtonKind::Normal
                } else {
                    ButtonKind::Primary
                },
                true,
            )
            .clicked
        {
            self.heirloom_tab = false;
        }
        let tab2 = tabs.translate(vec2(tab_w + 12.0, 0.0));
        let has_chest = !v.heirloom.is_empty();
        if ui
            .button(
                "bank-heirloom",
                tab2,
                "Heirloom Chest",
                if self.heirloom_tab {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Normal
                },
                has_chest,
            )
            .clicked
        {
            self.heirloom_tab = true;
        }
        let note = if self.heirloom_tab {
            "Shared by every character on this computer"
        } else if !has_chest {
            "Your Heirloom Chest stays at home, on your own computer"
        } else {
            "Click a thing to take it out, or drag it"
        };
        ui.label(
            pos2(mid.center().x, mid.min.y + 96.0),
            Align2::CENTER_TOP,
            note,
            "quiet",
        );
        let mut tip: Option<(Card, Pos2)> = None;
        let chest_base = if self.heirloom_tab { 500 } else { 0 };
        let grid = Rect::from_min_max(
            pos2(mid.min.x + 22.0, mid.min.y + 128.0),
            pos2(mid.max.x - 22.0, mid.max.y - 20.0),
        );
        let drops = self.bank_grid(
            &ui,
            ("bank-chest", self.heirloom_tab),
            grid,
            chest,
            &chest_icons,
            chest_base,
            8,
            &mut tip,
        );
        for (n, from_key, clicked) in drops {
            let at = chest[n].at;
            if clicked {
                if let Some(to) = first_free(&v.cells) {
                    out.push(mv(at, to));
                }
            } else if let Some(from) = self.bank_loc(v, from_key) {
                out.push(mv(from, at));
            }
        }

        // The bags.
        ui.titled_panel(right, "Your Bags");
        ui.label(
            pos2(right.center().x, right.min.y + 56.0),
            Align2::CENTER_TOP,
            "Click to put it away",
            "quiet",
        );
        let grid = Rect::from_min_max(
            pos2(right.min.x + 22.0, right.min.y + 92.0),
            pos2(right.max.x - 22.0, right.max.y - 20.0),
        );
        let drops = self.bank_grid(
            &ui,
            "bank-bags",
            grid,
            &v.cells,
            &bag_icons,
            1000,
            5,
            &mut tip,
        );
        for (n, from_key, clicked) in drops {
            let at = v.cells[n].at;
            if clicked {
                if let Some(to) = first_free(chest) {
                    out.push(mv(at, to));
                }
            } else if let Some(from) = self.bank_loc(v, from_key) {
                out.push(mv(from, at));
            }
        }

        if ui
            .round_button(
                "bank-close",
                pos2(x0 + total - 4.0, 70.0),
                20.0,
                Glyph::Close,
                "",
            )
            .clicked
        {
            self.close_bank();
        }
        ui.label(
            pos2(mid.center().x, mid.max.y - 18.0),
            Align2::CENTER_BOTTOM,
            "One vault is yours in all of Veridia: any banker opens it",
            "quiet",
        );
        if let Some((c, at)) = tip {
            let lines: Vec<(&str, &str)> = c.lines.iter().map(|(t, s)| (t.as_str(), *s)).collect();
            let at = pos2(at.x.min(size.x - 320.0).max(10.0), at.y.min(size.y - 300.0));
            ui.tooltip(
                ("bank-tip", c.id.0, c.name.as_str()),
                at,
                &engine::ui_skin::Tooltip {
                    title: &c.name,
                    title_color: c.rarity.map(|r| rgb32(rarity_rgb(r))),
                    lines: &lines,
                    width: 290.0,
                },
            );
        }
        out
    }

    /// Where the cell with drag key `key` is.
    fn bank_loc(&self, v: &BankView, key: u64) -> Option<Loc> {
        let k = key.checked_sub(BANK_KEY)? as usize;
        match k {
            0..500 => v.vault.get(k).map(|c| c.at),
            500..1000 => v.heirloom.get(k - 500).map(|c| c.at),
            _ => v.cells.get(k - 1000).map(|c| c.at),
        }
    }

    /// One grid of cells; returns (cell, dragged-from key, clicked) for each
    /// cell clicked or dropped on.
    #[allow(clippy::too_many_arguments)]
    fn bank_grid(
        &self,
        ui: &SkinUi,
        id: impl std::hash::Hash + Copy,
        r: Rect,
        cells: &[BankCell],
        icons: &[Option<String>],
        key_base: u64,
        cols: usize,
        tip: &mut Option<(Card, Pos2)>,
    ) -> Vec<(usize, u64, bool)> {
        let mut out = vec![];
        let gap = 8.0;
        let (cols, cell) =
            crate::item_view::fit_grid(cells.len(), r.width(), r.height(), gap, cols, 76.0);
        let grid_w = cols as f32 * cell + (cols - 1) as f32 * gap;
        let gx = r.center().x - grid_w * 0.5;
        for (n, c) in cells.iter().enumerate() {
            let rect = Rect::from_min_size(
                pos2(
                    gx + (n % cols) as f32 * (cell + gap),
                    r.min.y + (n / cols) as f32 * (cell + gap),
                ),
                vec2(cell, cell),
            );
            let hit = ui.item_cell(
                (id, n),
                BANK_KEY + key_base + n as u64,
                rect,
                &engine::ui_skin::SlotView {
                    image: icons[n].as_deref(),
                    label: if c.locked { "Sanctum" } else { "" },
                    count: c.card.as_ref().map_or(0, |c| c.count),
                    rarity: if c.locked {
                        Some(Color32::from_rgb(0x55, 0x4A, 0x3A))
                    } else {
                        c.card
                            .as_ref()
                            .and_then(|c| c.rarity)
                            .map(|r| rgb32(rarity_rgb(r)))
                    },
                    accepts: !c.locked,
                },
            );
            // An inner-sanctum cell that takes nothing now says so.
            if c.locked && c.card.is_none() {
                ui.label(rect.center(), Align2::CENTER_CENTER, "Sanctum", "quiet");
            }
            if let Some(k) = hit.dropped_from {
                out.push((n, k, false));
            } else if hit.clicked && c.card.is_some() {
                out.push((n, 0, true));
            }
            if let (true, Some(card)) = (hit.hovered, &c.card) {
                *tip = Some((card.clone(), rect.left_top() + vec2(-310.0, 0.0)));
            }
        }
        out
    }
}

fn banker(ui: &SkinUi, v: &BankView, left: Rect, portrait: &str) {
    // The banker.
    ui.glass_panel(left, [8.0, 40.0, 8.0, 8.0]);
    let cx = left.center().x;
    ui.medallion(
        ("banker", v.banker.as_str()),
        pos2(cx, left.min.y + 112.0),
        78.0,
        Glyph::Image(portrait),
        "",
        true,
        true,
    );
    let t = ui.label(
        pos2(cx, left.min.y + 206.0),
        Align2::CENTER_TOP,
        &v.name,
        "title",
    );
    let t = ui.label(
        pos2(cx, t.max.y + 4.0),
        Align2::CENTER_TOP,
        &v.title,
        "quiet",
    );
    let page = Rect::from_min_size(
        pos2(left.min.x + 22.0, t.max.y + 16.0),
        vec2(left.width() - 44.0, 250.0),
    );
    let book = ui.book(("bank-greet", v.banker.as_str()), page, false);
    ui.ink_text(
        &book,
        page.min + vec2(26.0, 24.0),
        page.width() - 52.0,
        &v.greeting,
        "ink_body",
        0.15,
    );
    let style = if v.sanctum_open { "good" } else { "quiet" };
    ui.paragraph(
        pos2(left.min.x + 26.0, page.max.y + 18.0),
        left.width() - 52.0,
        &v.sanctum_line,
        style,
    );

}
