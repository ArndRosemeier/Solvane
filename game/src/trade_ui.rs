//! The trading window on Engine's moon-glass skin.
//!
//! Three panes over the dimmed world (the concept views in
//! `calibration/trading/concept/`): the vendor on the left (their portrait
//! in a brass medallion, name and trade, their greeting inked on vellum,
//! how their faction regards the player and what that does to prices); the
//! vendor's table in the middle, a ledger of rows (icon, name in its
//! rarity's colour, what it is, the price in gold, silver and copper coins),
//! with a second page of what the player sold lately to buy back; the
//! player's bags on the right, each thing showing what this vendor pays.
//!
//! Click a row or a cell to pick it and the footer offers the deal ("Buy
//! Iron Dagger · 48 s 20 c"); a right click, or dragging a thing from the
//! bags onto the table, deals at once. A smith mends everything worn from
//! the purse line. Escape, the close button or walking off shuts it.
//!
//! Draws from [`TradeView`]; answers with intents, never edits anything.

use crate::host::TradeOp;
use crate::intent::Intent;
use crate::item_view::{rarity_rgb, Card, TradeView, WareRow};
use crate::items_look::ItemLooks;
use engine::egui::{pos2, vec2, Align2, Color32, Pos2, Rect};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, Window};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Rows on one page of the table.
const ROWS: usize = 7;
/// Drag keys of the bag cells.
const CELL_KEY: u64 = 20_000;

#[path = "bank_ui.rs"]
mod bank_ui;
#[path = "exchange_ui.rs"]
mod exchange_ui;
pub use exchange_ui::exchange_line;

fn rgb32(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Which page of the table shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Wares,
    BuyBack,
}

/// What is picked, for the footer's deal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick {
    Ware(usize),
    Back(usize),
    Cell(usize),
}

/// The window's state between frames.
pub struct TradeUi {
    skin: UiSkin,
    dir: PathBuf,
    looks: Option<ItemLooks>,
    icons: BTreeMap<String, Option<String>>,
    /// The vendor whose window is open (a quests.json person id).
    open: Option<String>,
    tab: Tab,
    page: usize,
    pick: Option<Pick>,
    /// Lines that rise and fade over the window ("Bought ...").
    notes: Vec<(String, &'static str, f32)>,
    /// The talk key's name, for the hint.
    pub key: String,
    /// The exchange's coin fields: gold, silver, copper as typed.
    coin_text: [String; 3],
    /// The banker whose vaults are open (bank_ui.rs), and which shows:
    /// the vault (false) or the Heirloom Chest (true).
    bank: Option<String>,
    heirloom_tab: bool,
}

impl TradeUi {
    pub fn new(ui_dir: &Path, looks: Option<ItemLooks>) -> EngineResult<Self> {
        for coin in ["gold", "silver", "copper"] {
            let p = ui_dir.join(format!("icons/coin/{coin}.webp"));
            if !p.is_file() {
                return Err(EngineError::InvalidValue(format!(
                    "missing UI file: {}",
                    p.display()
                )));
            }
        }
        Ok(TradeUi {
            skin: UiSkin::load(ui_dir.join("skin.json"))?,
            dir: ui_dir.to_path_buf(),
            looks,
            icons: BTreeMap::new(),
            open: None,
            tab: Tab::Wares,
            page: 0,
            pick: None,
            notes: vec![],
            key: "F".into(),
            coin_text: Default::default(),
            bank: None,
            heirloom_tab: false,
        })
    }

    /// The vendor whose window is open.
    pub fn open(&self) -> Option<&str> {
        self.open.as_deref()
    }

    /// Opens the window with `vendor` (fresh: the table's first page).
    pub fn open_with(&mut self, vendor: &str) {
        if self.open.as_deref() != Some(vendor) {
            self.tab = Tab::Wares;
            self.page = 0;
            self.pick = None;
        }
        self.open = Some(vendor.to_string());
    }

    /// Shows a page of the table (the wares, or what can be bought back).
    pub fn show_tab(&mut self, tab: Tab) {
        self.tab = tab;
        self.page = 0;
        self.pick = None;
    }

    pub fn close(&mut self) {
        self.open = None;
        self.pick = None;
    }

    /// A line over the window for a moment (`style`: a skin text style).
    pub fn note(&mut self, text: impl Into<String>, style: &'static str, now: f32) {
        self.notes.push((text.into(), style, now));
    }

    /// Notes what a trade did ("Bought Iron Dagger") or why it did not.
    pub fn on_event(&mut self, ev: &crate::host::Event, me: crate::intent::PlayerId, now: f32) {
        use crate::host::Event;
        if self.open.is_none() {
            return;
        }
        match ev {
            Event::Traded {
                who, what, coin, ..
            } if *who == me => {
                let line = match (*coin).cmp(&0) {
                    std::cmp::Ordering::Less if what.is_empty() => {
                        format!("Mended for {}", coin_words(coin.unsigned_abs()))
                    }
                    std::cmp::Ordering::Less => {
                        format!("Bought {what} for {}", coin_words(coin.unsigned_abs()))
                    }
                    _ => format!("Sold {what} for {}", coin_words(*coin as u64)),
                };
                self.note(line, "good", now);
            }
            Event::TradeRefused { who, why } if *who == me => self.note(why.clone(), "bad", now),
            Event::ItemRefused { who, why } if *who == me => self.note(why.message(), "bad", now),
            _ => {}
        }
    }

    /// The talk key (or a click on the vendor: `pressed`) opens or shuts the
    /// window with a vendor in reach (`near`); returns true when it was
    /// taken. Escape and the close button shut its window.
    pub fn keys(&mut self, near: Option<&str>, talk: Key, pressed: bool) -> bool {
        self.key = crate::top_bar::key_name(talk);
        let mut took = false;
        if pressed {
            if let Some(v) = near {
                if self.open.as_deref() == Some(v) {
                    self.close();
                } else {
                    self.open_with(v);
                }
                took = true;
            }
        }
        took
    }

    fn icon(&mut self, base: &str) -> Option<String> {
        let dir = self.dir.clone();
        let made = self.looks.as_ref().map(|l| l.item_icon(base));
        self.icons
            .entry(base.to_string())
            .or_insert_with(|| {
                let own = format!("icons/items/{base}.webp");
                let trophy = crate::item_view::trophy_icon(base);
                crate::item_view::rune_icon(base)
                    .into_iter()
                    .chain(made.and_then(|m| m.strip_prefix("ui/").map(str::to_string)))
                    .chain(Some(own))
                    .chain(trophy)
                    .find(|p| dir.join(p).exists())
            })
            .clone()
    }

    /// The hint over a vendor in reach while the window is shut.
    pub fn hint(&self, frame: &Frame, name: &str) {
        self.action_hint(frame, &self.key, &format!("Trade with {name}"));
    }

    /// The same position and key treatment for the current contextual action.
    pub fn action_hint(&self, frame: &Frame, key: &str, action: &str) {
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        let size = ui.size();
        ui.label(
            pos2(size.x * 0.5, size.y - 190.0),
            Align2::CENTER_CENTER,
            &format!("{key}  {action}"),
            "tip",
        );
    }

    /// Draws the open window from `v`; returns the intents asked for.
    pub fn draw(&mut self, frame: &Frame, v: &TradeView) -> Vec<Intent> {
        let mut out = vec![];
        if self.open.as_deref() != Some(v.vendor.as_str()) {
            return out;
        }
        let now = frame.time;
        // Icons first: the skin borrows the UI for the rest of the frame.
        let ware_icons: Vec<Option<String>> =
            v.wares.iter().map(|w| self.icon(&w.card.icon)).collect();
        let back_icons: Vec<Option<String>> =
            v.buyback.iter().map(|w| self.icon(&w.card.icon)).collect();
        let cell_icons: Vec<Option<String>> = (v.cells.iter())
            .map(|c| c.card.as_ref().and_then(|c| self.icon(&c.icon)))
            .collect();
        let portrait = format!("img/portraits/vendors/{}.webp", v.vendor);
        let portrait = if self.dir.join(&portrait).is_file() {
            portrait
        } else {
            format!("img/portraits/people/{}.webp", v.people)
        };
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, now).design_height(900.0);
        let size = ui.size();
        let pointer = ui.pointer();
        let win = ui
            .window(Window::bare("trade", Rect::from_min_size(Pos2::ZERO, size)).no_close_button());
        if win.closed {
            self.close();
            return out;
        }
        // Dark enough that the HUD and the street stay out of the way.
        ui.dim(0.72);
        ui.vignette(0.9);

        // Three panes, centred on wide screens.
        let total = 1520.0_f32.min(size.x - 60.0);
        let x0 = (size.x - total) * 0.5;
        let left = Rect::from_min_size(pos2(x0, 96.0), vec2(360.0, 690.0));
        let mid = Rect::from_min_size(pos2(left.max.x + 24.0, 96.0), vec2(600.0, 690.0));
        let right = Rect::from_min_size(
            pos2(mid.max.x + 24.0, 96.0),
            vec2((x0 + total - mid.max.x - 24.0).max(420.0), 690.0),
        );

        self.vendor_pane(&ui, v, left, &portrait);
        // A vendor with work or topics too: talk to them instead.
        if v.talk {
            let b = Rect::from_min_size(
                pos2(left.min.x + 24.0, left.max.y - 92.0),
                vec2(left.width() - 48.0, 40.0),
            );
            if ui
                .button(
                    "trade-talk",
                    b,
                    &format!("Talk to {}", first_name(&v.name)),
                    ButtonKind::Normal,
                    true,
                )
                .clicked
            {
                out.push(Intent::converse(&v.vendor, None));
                self.close();
            }
        }
        let mut tip: Option<(Card, Pos2, Vec<(String, &'static str)>)> = None;
        self.table_pane(&ui, v, mid, &ware_icons, &back_icons, &mut tip, &mut out);
        let sell_drop = self.bags_pane(&ui, v, right, &cell_icons, &mut tip, &mut out);
        // A thing dragged from the bags and let go over the table is sold.
        if let (Some(n), true, Some(p)) = (sell_drop, ui.released_anywhere(), pointer) {
            if mid.contains(p) {
                if let Some(c) = v.cells.get(n).filter(|c| c.pays.is_some()) {
                    out.push(sell(v, c.at, c.card.as_ref().map_or(1, |c| c.count)));
                    self.pick = None;
                }
            }
        }
        self.footer(&ui, v, mid, &mut out);
        self.purse_line(
            &ui,
            v,
            Rect::from_min_max(pos2(x0, 800.0), pos2(x0 + total, 856.0)),
            &mut out,
        );

        if let Some((c, at, extra)) = tip {
            let mut lines: Vec<(&str, &str)> =
                c.lines.iter().map(|(t, s)| (t.as_str(), *s)).collect();
            lines.extend(extra.iter().map(|(t, s)| (t.as_str(), *s)));
            let at = pos2(at.x.min(size.x - 320.0).max(10.0), at.y.min(size.y - 300.0));
            ui.tooltip(
                ("trade-tip", c.id.0, c.name.as_str()),
                at,
                &Tooltip {
                    title: &c.name,
                    title_color: c.rarity.map(|r| rgb32(rarity_rgb(r))),
                    lines: &lines,
                    width: 290.0,
                },
            );
        }
        // What just happened, rising over the table.
        self.notes.retain(|(_, _, at)| now - at < 3.0);
        for (i, (text, _, at)) in self.notes.iter().rev().take(3).enumerate() {
            ui.toast(
                pos2(mid.center().x, 70.0 - i as f32 * 0.0 + i as f32 * 34.0),
                text,
                now - at,
            );
        }
        if ui
            .round_button(
                "trade-close",
                pos2(x0 + total - 4.0, 70.0),
                20.0,
                Glyph::Close,
                "",
            )
            .clicked
        {
            self.close();
        }
        out
    }

    fn vendor_pane(&self, ui: &SkinUi, v: &TradeView, r: Rect, portrait: &str) {
        ui.glass_panel(r, [8.0, 40.0, 8.0, 8.0]);
        let cx = r.center().x;
        ui.medallion(
            ("vendor", v.vendor.as_str()),
            pos2(cx, r.min.y + 112.0),
            78.0,
            Glyph::Image(portrait),
            "",
            true,
            true,
        );
        let mut y = r.min.y + 206.0;
        let t = ui.label(pos2(cx, y), Align2::CENTER_TOP, &v.name, "title");
        y = t.max.y + 4.0;
        let sub = if v.title.is_empty() {
            v.trade.clone()
        } else {
            v.title.clone()
        };
        let t = ui.label(pos2(cx, y), Align2::CENTER_TOP, &sub, "quiet");
        y = t.max.y + 16.0;
        // Their greeting, inked on a leaf of vellum.
        let page = Rect::from_min_size(pos2(r.min.x + 22.0, y), vec2(r.width() - 44.0, 250.0));
        let book = ui.book(("trade-greet", v.vendor.as_str()), page, false);
        ui.ink_text(
            &book,
            page.min + vec2(26.0, 24.0),
            page.width() - 52.0,
            &v.greeting,
            "ink_body",
            0.15,
        );
        y = page.max.y + 18.0;
        if let Some(s) = &v.standing {
            ui.paragraph(pos2(r.min.x + 26.0, y), r.width() - 52.0, s, "quiet");
            y += 46.0;
        }
        let pct = (v.price_mod * 100.0).round() as i32;
        let (line, style) = match pct {
            0 => ("Fair prices".to_string(), "quiet"),
            p if p < 0 => (format!("Prices {p} %, better sales"), "good"),
            p => (format!("Prices +{p} %, poorer sales"), "bad"),
        };
        ui.label(pos2(r.min.x + 26.0, y), Align2::LEFT_TOP, &line, style);
        let mins = (v.restock_in_s / 60.0).ceil() as u32;
        ui.label(
            pos2(cx, r.max.y - 22.0),
            Align2::CENTER_BOTTOM,
            &format!("New wares in {mins} min"),
            "quiet",
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn table_pane(
        &mut self,
        ui: &SkinUi,
        v: &TradeView,
        r: Rect,
        ware_icons: &[Option<String>],
        back_icons: &[Option<String>],
        tip: &mut Option<(Card, Pos2, Vec<(String, &'static str)>)>,
        out: &mut Vec<Intent>,
    ) {
        ui.titled_panel(r, &format!("{}'s Wares", first_name(&v.name)));
        // Two pages: the table and what was sold here lately.
        let tabs = [
            (Tab::Wares, format!("Wares ({})", v.wares.len())),
            (Tab::BuyBack, format!("Buy back ({})", v.buyback.len())),
        ];
        for (i, (tab, label)) in tabs.iter().enumerate() {
            let b = Rect::from_min_size(
                pos2(r.center().x - 200.0 + i as f32 * 204.0, r.min.y + 54.0),
                vec2(196.0, 34.0),
            );
            let kind = if self.tab == *tab {
                ButtonKind::Primary
            } else {
                ButtonKind::Normal
            };
            if ui.button(("trade-tab", i), b, label, kind, true).clicked && self.tab != *tab {
                self.tab = *tab;
                self.page = 0;
                self.pick = None;
            }
        }
        let rows: &[WareRow] = match self.tab {
            Tab::Wares => &v.wares,
            Tab::BuyBack => &v.buyback,
        };
        let icons = match self.tab {
            Tab::Wares => ware_icons,
            Tab::BuyBack => back_icons,
        };
        let pages = rows.len().div_ceil(ROWS).max(1);
        self.page = self.page.min(pages - 1);
        if rows.is_empty() {
            let line = match self.tab {
                Tab::Wares => "Sold out until the new wares come",
                Tab::BuyBack => "Things you sell here can be bought back for what you were paid",
            };
            ui.paragraph(
                pos2(r.min.x + 40.0, r.min.y + 130.0),
                r.width() - 80.0,
                line,
                "quiet",
            );
        }
        let row_h = 60.0;
        let top = r.min.y + 104.0;
        for (k, (i, w)) in rows
            .iter()
            .enumerate()
            .skip(self.page * ROWS)
            .take(ROWS)
            .enumerate()
        {
            let rect = Rect::from_min_size(
                pos2(r.min.x + 18.0, top + k as f32 * (row_h + 6.0)),
                vec2(r.width() - 36.0, row_h),
            );
            let pick = match self.tab {
                Tab::Wares => Pick::Ware(i),
                Tab::BuyBack => Pick::Back(i),
            };
            let hit = ui.card(
                ("trade-row", self.tab as u8, i),
                rect,
                self.pick == Some(pick),
            );
            let cell = Rect::from_min_size(rect.min + vec2(5.0, 5.0), vec2(50.0, 50.0));
            ui.item_cell(
                ("trade-row-icon", self.tab as u8, i),
                u64::MAX - i as u64,
                cell,
                &SlotView {
                    image: icons.get(i).and_then(|x| x.as_deref()),
                    label: "",
                    count: w.card.count,
                    rarity: w.card.rarity.map(|r| rgb32(rarity_rgb(r))),
                    accepts: false,
                },
            );
            crate::inventory_ui::upgrade_mark(ui, cell, &w.card);
            let colour = w
                .card
                .rarity
                .map_or(Color32::from_rgb(0xD8, 0xD4, 0xCC), |r| {
                    rgb32(rarity_rgb(r))
                });
            ui.label_colored(
                pos2(cell.max.x + 14.0, rect.min.y + 9.0),
                Align2::LEFT_TOP,
                &w.card.name,
                "body",
                colour,
            );
            let (what, style) = row_note(w);
            ui.label(
                pos2(cell.max.x + 14.0, rect.min.y + 34.0),
                Align2::LEFT_TOP,
                &what,
                style,
            );
            coins(
                ui,
                pos2(rect.max.x - 14.0, rect.center().y),
                w.price,
                if w.afford { "value" } else { "bad" },
            );
            if hit.clicked {
                self.pick = Some(pick);
            }
            // Double-click (or right-click) buys at once.
            if hit.double_clicked || hit.secondary_clicked {
                out.push(deal(v, pick, self.tab, w));
                self.pick = None;
            }
            if hit.hovered {
                *tip = Some((
                    w.card.clone(),
                    rect.right_top() + vec2(14.0, 0.0),
                    vec![(
                        if w.afford {
                            "Double-click to buy".to_string()
                        } else {
                            "You cannot afford this".to_string()
                        },
                        if w.afford { "quiet" } else { "bad" },
                    )],
                ));
            }
        }
        if pages > 1 {
            let y = r.max.y - 92.0;
            ui.label(
                pos2(r.center().x, y),
                Align2::CENTER_CENTER,
                &format!("{} / {pages}", self.page + 1),
                "quiet",
            );
            let prev = Rect::from_center_size(pos2(r.center().x - 70.0, y), vec2(44.0, 30.0));
            let next = Rect::from_center_size(pos2(r.center().x + 70.0, y), vec2(44.0, 30.0));
            if ui
                .button("trade-prev", prev, "<", ButtonKind::Normal, self.page > 0)
                .clicked
            {
                self.page -= 1;
            }
            if ui
                .button(
                    "trade-next",
                    next,
                    ">",
                    ButtonKind::Normal,
                    self.page + 1 < pages,
                )
                .clicked
            {
                self.page += 1;
            }
        }
    }

    /// The player's bags; returns the cell being dragged, if any.
    #[allow(clippy::too_many_arguments)]
    fn bags_pane(
        &mut self,
        ui: &SkinUi,
        v: &TradeView,
        r: Rect,
        icons: &[Option<String>],
        tip: &mut Option<(Card, Pos2, Vec<(String, &'static str)>)>,
        out: &mut Vec<Intent>,
    ) -> Option<usize> {
        ui.titled_panel(r, "Your Bags");
        ui.label(
            pos2(r.center().x, r.min.y + 56.0),
            Align2::CENTER_TOP,
            "Double-click to sell, or drag onto the wares",
            "quiet",
        );
        let gap = 8.0;
        let (cols, cell) = crate::item_view::fit_grid(
            v.cells.len(),
            r.width() - 44.0,
            r.height() - 120.0 - gap,
            gap,
            5,
            76.0,
        );
        let grid_w = cols as f32 * cell + (cols - 1) as f32 * gap;
        let gx = r.center().x - grid_w * 0.5;
        let dragging = ui.dragging();
        for (n, c) in v.cells.iter().enumerate() {
            let (row, col) = (n / cols, n % cols);
            let rect = Rect::from_min_size(
                pos2(
                    gx + col as f32 * (cell + gap),
                    r.min.y + 92.0 + row as f32 * (cell + gap),
                ),
                vec2(cell, cell),
            );
            let picked = self.pick == Some(Pick::Cell(n));
            let hit = ui.item_cell(
                ("trade-bag", n),
                CELL_KEY + n as u64,
                rect,
                &SlotView {
                    image: icons[n].as_deref(),
                    label: "",
                    count: c.card.as_ref().map_or(0, |c| c.count),
                    rarity: if picked {
                        Some(Color32::from_rgb(0xF2, 0xD9, 0x8A))
                    } else {
                        c.card
                            .as_ref()
                            .and_then(|c| c.rarity)
                            .map(|r| rgb32(rarity_rgb(r)))
                    },
                    accepts: false,
                },
            );
            let Some(card) = &c.card else { continue };
            if card.quest {
                ui.label(
                    rect.left_top() + vec2(5.0, 2.0),
                    Align2::LEFT_TOP,
                    "quest",
                    "key",
                );
            }
            if hit.clicked {
                self.pick = Some(Pick::Cell(n));
            }
            // Double-click (or right-click) sells at once.
            if (hit.double_clicked || hit.secondary_clicked) && c.pays.is_some() {
                out.push(sell(v, c.at, card.count));
                self.pick = None;
            }
            if hit.hovered {
                let mut extra = vec![];
                match c.pays {
                    Some(p) => {
                        extra.push((
                            format!("{} pays {}", first_name(&v.name), coin_words(p)),
                            "gold",
                        ));
                        extra.push(("Double-click to sell".into(), "quiet"));
                    }
                    None => extra.push(("No vendor buys this".into(), "quiet")),
                }
                *tip = Some((card.clone(), rect.left_top() + vec2(-310.0, 0.0), extra));
            }
        }
        dragging
            .filter(|k| *k >= CELL_KEY)
            .map(|k| (k - CELL_KEY) as usize)
    }

    /// The deal on offer for what is picked.
    fn footer(&mut self, ui: &SkinUi, v: &TradeView, mid: Rect, out: &mut Vec<Intent>) {
        let y = mid.max.y - 44.0;
        let Some(pick) = self.pick else {
            ui.label(
                pos2(mid.center().x, y),
                Align2::CENTER_CENTER,
                "Pick something to buy or sell",
                "quiet",
            );
            return;
        };
        let (label, price, ok, intent) = match pick {
            Pick::Ware(i) | Pick::Back(i) => {
                let rows = if matches!(pick, Pick::Ware(_)) {
                    &v.wares
                } else {
                    &v.buyback
                };
                let Some(w) = rows.get(i) else {
                    self.pick = None;
                    return;
                };
                let verb = if matches!(pick, Pick::Ware(_)) {
                    "Buy"
                } else {
                    "Buy back"
                };
                (
                    format!("{verb} {}", w.card.name),
                    w.price,
                    w.afford,
                    deal(v, pick, self.tab, w),
                )
            }
            Pick::Cell(n) => {
                let Some((c, card)) = v.cells.get(n).and_then(|c| Some((c, c.card.as_ref()?)))
                else {
                    self.pick = None;
                    return;
                };
                let Some(p) = c.pays else {
                    ui.label(
                        pos2(mid.center().x, y),
                        Align2::CENTER_CENTER,
                        "No vendor buys this",
                        "quiet",
                    );
                    return;
                };
                let n = if card.count > 1 {
                    format!("Sell {} × {}", card.count, card.name)
                } else {
                    format!("Sell {}", card.name)
                };
                (n, p, true, sell(v, c.at, card.count))
            }
        };
        let w = (ui.text_width(&label, "button") + 150.0).clamp(260.0, mid.width() - 40.0);
        let b = Rect::from_center_size(pos2(mid.center().x, y), vec2(w, 46.0));
        if ui
            .button(
                ("trade-deal", label.as_str()),
                b,
                "",
                ButtonKind::Primary,
                ok,
            )
            .clicked
        {
            out.push(intent);
            self.pick = None;
        }
        ui.label(
            pos2(b.min.x + 22.0, y),
            Align2::LEFT_CENTER,
            &label,
            "button",
        );
        coins(
            ui,
            pos2(b.max.x - 20.0, y),
            price,
            if ok { "value" } else { "bad" },
        );
    }

    fn purse_line(&self, ui: &SkinUi, v: &TradeView, r: Rect, out: &mut Vec<Intent>) {
        ui.glass_panel(r, [8.0; 4]);
        let y = r.center().y;
        let t = ui.label(
            pos2(r.min.x + 24.0, y),
            Align2::LEFT_CENTER,
            "Purse",
            "heading",
        );
        coins_left(ui, pos2(t.max.x + 18.0, y), v.coin, "value");
        if let Some(cost) = v.repair_all {
            let b = Rect::from_min_size(
                pos2(r.max.x - 330.0, r.min.y + 7.0),
                vec2(310.0, r.height() - 14.0),
            );
            let ok = cost > 0 && cost <= v.coin;
            if ui
                .button("trade-repair", b, "", ButtonKind::Normal, ok)
                .clicked
            {
                out.push(Intent::Trade(TradeOp::Repair {
                    vendor: v.vendor.clone(),
                    at: None,
                }));
            }
            if cost == 0 {
                ui.label(
                    b.center(),
                    Align2::CENTER_CENTER,
                    "Nothing worn needs mending",
                    "quiet",
                );
            } else {
                ui.label(
                    pos2(b.min.x + 18.0, y),
                    Align2::LEFT_CENTER,
                    "Mend all worn",
                    "button",
                );
                coins(
                    ui,
                    pos2(b.max.x - 16.0, y),
                    cost,
                    if ok { "value" } else { "bad" },
                );
            }
        }
    }
}

fn first_name(name: &str) -> &str {
    name.split_whitespace()
        .find(|w| !matches!(*w, "Old" | "Young" | "Mother" | "Father"))
        .unwrap_or(name)
}

/// The small line under a row's name: what it is, or why it will not do.
fn row_note(w: &WareRow) -> (String, &'static str) {
    if let Some(l) = w
        .card
        .lines
        .iter()
        .find(|(l, s)| *s == "bad" && l.starts_with("Requires"))
    {
        return (l.0.clone(), "bad");
    }
    if !w.usable {
        if let Some(l) = w.card.lines.iter().find(|(_, s)| *s == "bad") {
            return (l.0.clone(), "bad");
        }
    }
    let head = w.card.lines.first().map_or(String::new(), |l| l.0.clone());
    if w.loom_forged {
        (format!("Loom-Forged · {head}"), "gold")
    } else {
        (head, "quiet")
    }
}

fn deal(v: &TradeView, pick: Pick, tab: Tab, w: &WareRow) -> Intent {
    if w.horse {
        return Intent::Trade(TradeOp::Horse {
            vendor: v.vendor.clone(),
        });
    }
    let index = w.card.id.0 as u32;
    let _ = (pick, tab);
    match pick {
        Pick::Back(_) => Intent::Trade(TradeOp::BuyBack {
            vendor: v.vendor.clone(),
            index,
        }),
        _ => Intent::Trade(TradeOp::Buy {
            vendor: v.vendor.clone(),
            ware: index,
            count: 1,
        }),
    }
}

fn sell(v: &TradeView, at: solvane_rules::inventory::Loc, count: u32) -> Intent {
    Intent::Trade(TradeOp::Sell {
        vendor: v.vendor.clone(),
        from: at,
        count: count.max(1),
    })
}

/// "2 gold 40 silver" in words (tooltips).
pub fn coin_words(copper: u64) -> String {
    solvane_rules::inventory::coin_text(copper)
}

/// Gold, silver and copper of `copper`, the zero ones left out (all copper when 0).
fn coin_parts(copper: u64) -> Vec<(u64, &'static str)> {
    let parts = [
        (copper / 10_000, "gold"),
        (copper / 100 % 100, "silver"),
        (copper % 100, "copper"),
    ];
    let mut v: Vec<(u64, &'static str)> = parts.into_iter().filter(|p| p.0 > 0).collect();
    if v.is_empty() {
        v.push((0, "copper"));
    }
    v
}

const COIN: f32 = 20.0;

/// A price drawn right-aligned at `right` (its vertical centre): each
/// figure followed by its coin.
fn coins(ui: &SkinUi, right: Pos2, copper: u64, style: &str) {
    let parts = coin_parts(copper);
    let width: f32 = parts
        .iter()
        .map(|(n, _)| ui.text_width(&n.to_string(), style) + 4.0 + COIN + 8.0)
        .sum::<f32>()
        - 8.0;
    coins_left(ui, pos2(right.x - width, right.y), copper, style);
}

/// A price drawn from `left` (its vertical centre).
fn coins_left(ui: &SkinUi, left: Pos2, copper: u64, style: &str) {
    let mut x = left.x;
    for (n, coin) in coin_parts(copper) {
        let t = ui.label(pos2(x, left.y), Align2::LEFT_CENTER, &n.to_string(), style);
        x = t.max.x + 4.0;
        ui.picture(
            Rect::from_min_size(pos2(x, left.y - COIN * 0.5), vec2(COIN, COIN)),
            &format!("icons/coin/{coin}.webp"),
            1.0,
        );
        x += COIN + 8.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prices_read_in_gold_silver_and_copper() {
        assert_eq!(coin_parts(0), vec![(0, "copper")]);
        assert_eq!(coin_parts(4_820), vec![(48, "silver"), (20, "copper")]);
        assert_eq!(coin_parts(25_000), vec![(2, "gold"), (50, "silver")]);
        assert_eq!(first_name("Old Tobin Marsh"), "Tobin");
    }
}
