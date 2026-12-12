//! The inventory screen and the loot window on Engine's moon-glass skin.
//!
//! The screen (I or B): brass orrery rings around the live character (the
//! camera turns to face them, so the paper doll is the real 3D body with its
//! real weapons), the equipment slots riding the rings, the satchel and bags
//! on a glass panel with coin, and the character sheet under them
//! from the player's fight sheet. Drag and drop moves things; a click wears
//! a thing or takes it off. Tooltips compare with what is worn.
//!
//! The loot window shows when the player stands by their loot: click a thing
//! to take it, or "Take all".
//!
//! Draws from [`InventoryView`]; answers with intents, never edits anything.

use crate::intent::Intent;
use crate::item_view::{rarity_rgb, slot_label, Card, InventoryView, LootView};
use crate::items_look::ItemLooks;
use engine::egui::{pos2, vec2, Align2, Color32, Pos2, Rect};
use engine::prelude::*;
use engine::ui_skin::Window;
use solvane_rules::inventory::{ItemOp, Loc, PAPERDOLL};
use solvane_rules::items::Slot;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Where each paperdoll slot rides: (outer ring, degrees from the top, clockwise).
fn ring_place(slot: Slot, second_ring: bool) -> Option<(bool, f32)> {
    Some(match slot {
        Slot::Head => (false, 0.0),
        Slot::Neck => (false, 36.0),
        Slot::Shoulders => (false, 72.0),
        Slot::Cloak => (false, 108.0),
        Slot::Chest => (false, 144.0),
        Slot::Wrists => (false, 180.0),
        Slot::Hands => (false, 216.0),
        Slot::Waist => (false, 252.0),
        Slot::Legs => (false, 288.0),
        Slot::Feet => (false, 324.0),
        Slot::MainHand => (true, 60.0),
        Slot::OffHand => (true, 90.0),
        Slot::Ranged => (true, 120.0),
        Slot::ClassFocus => (true, 150.0),
        Slot::LightSource => (true, 210.0),
        Slot::Trinket => (true, 240.0),
        Slot::Ring if second_ring => (true, 300.0),
        Slot::Ring => (true, 270.0),
        _ => return None,
    })
}

/// Drag keys: paperdoll indices are 0..19, carrying cells 100 + their order.
const CELL_KEY: u64 = 100;

fn rgb32(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// What the screen keeps between frames.
pub struct InventoryUi {
    skin: UiSkin,
    dir: PathBuf,
    looks: Option<ItemLooks>,
    icons: BTreeMap<String, Option<String>>,
    pub open: bool,
    /// The key that opens it, as its title names it (follows Settings).
    pub key: String,
    /// The loot window was shut this frame (Escape or its close button).
    pub loot_closed: bool,
}

impl InventoryUi {
    pub fn new(ui_dir: &Path, looks: Option<ItemLooks>) -> EngineResult<Self> {
        Ok(InventoryUi {
            skin: UiSkin::load(ui_dir.join("skin.json"))?,
            dir: ui_dir.to_path_buf(),
            looks,
            icons: BTreeMap::new(),
            open: false,
            loot_closed: false,
            key: crate::top_bar::key_name(crate::options::Action::Inventory.default_key()),
        })
    }

    /// The icon of an item base or goods id, relative to the skin folder.
    fn icon(&mut self, base: &str) -> Option<String> {
        let dir = self.dir.clone();
        let made = self.looks.as_ref().map(|l| l.item_icon(base));
        self.icons
            .entry(base.to_string())
            .or_insert_with(|| {
                let trophy = base
                    .starts_with("trophy_")
                    .then(|| "icons/items/trophy.webp".to_string());
                crate::item_view::rune_icon(base)
                    .into_iter()
                    .chain(made.and_then(|m| m.strip_prefix("ui/").map(str::to_string)))
                    .chain(trophy)
                    .find(|p| dir.join(p).exists())
            })
            .clone()
    }

    /// I or B (as bound in Settings) toggles the screen.
    pub fn keys(&mut self, input: &Input, inventory: Key, bags: Key) {
        self.key = crate::top_bar::key_name(inventory);
        if input.pressed(inventory) || input.pressed(bags) {
            self.open = !self.open;
        }
    }

    /// Draws the open screen (or nothing) and the loot window; returns the intents asked for.
    pub fn draw(&mut self, frame: &Frame, v: &InventoryView) -> Vec<Intent> {
        let mut out = vec![];
        self.loot_closed = false;
        if self.open {
            self.screen(frame, v, &mut out);
        }
        if let Some(l) = &v.loot {
            self.loot_window(frame, l, self.open, &mut out);
        }
        out
    }

    fn screen(&mut self, frame: &Frame, v: &InventoryView, out: &mut Vec<Intent>) {
        // Icons first: the skin borrows the UI for the rest of the frame.
        let worn_icons: Vec<Option<String>> = v
            .worn
            .iter()
            .map(|c| c.as_ref().and_then(|c| self.icon(&c.icon)))
            .collect();
        let cell_icons: Vec<Option<String>> = v
            .cells
            .iter()
            .map(|(_, c)| c.as_ref().and_then(|c| self.icon(&c.icon)))
            .collect();
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        let size = ui.size();
        let win = ui.window(
            Window::bare("inventory", Rect::from_min_size(pos2(0.0, 0.0), size)).no_close_button(),
        );
        if win.closed {
            self.open = false;
            return;
        }
        ui.vignette(0.85);
        let centre = pos2(size.x * 0.29, 450.0);
        let orr = ui.orrery("orrery", centre, 232.0, 340.0);
        ui.label(pos2(centre.x, 52.0), Align2::CENTER_TOP, &v.name, "title");
        ui.label(
            pos2(centre.x, 92.0),
            Align2::CENTER_TOP,
            &v.subtitle,
            "quiet",
        );

        let dragging = ui.dragging();
        let dragged: Option<&Card> = dragging.and_then(|k| card_at(v, k));
        let mut drop: Option<(u64, u64)> = None;
        let mut tip: Option<(&Card, Pos2)> = None;
        let mut second_ring = false;
        for (i, slot) in PAPERDOLL.iter().enumerate() {
            let ring2 = *slot == Slot::Ring && second_ring;
            if *slot == Slot::Ring {
                second_ring = true;
            }
            let Some((outer, deg)) = ring_place(*slot, ring2) else {
                continue;
            };
            let at = orr.on_ring(outer, deg);
            let c = v.worn[i].as_ref();
            let hit = ui.hex_slot(
                ("eq", i),
                i as u64,
                at,
                vec2(72.0, 64.0),
                &SlotView {
                    image: worn_icons[i].as_deref(),
                    label: slot_label(i),
                    count: 0,
                    rarity: c.and_then(|c| c.rarity).map(|r| rgb32(rarity_rgb(r))),
                    accepts: dragged.is_some_and(|d| d.wear.contains(&(i as u8))),
                },
            );
            if let Some(from) = hit.dropped_from {
                drop = Some((from, i as u64));
            }
            if hit.clicked && c.is_some() {
                out.push(Intent::Item(ItemOp::Unequip { slot: i as u8 }));
            }
            if hit.hovered {
                if let Some(c) = c {
                    let side = if at.x < centre.x { -300.0 } else { 44.0 };
                    tip = Some((c, at + vec2(side, -30.0)));
                }
            }
        }

        // The satchel and bags.
        let cols = 6usize;
        let cell = 86.0;
        let gap = 10.0;
        let rows = v.cells.len().div_ceil(cols);
        let px = (size.x - 620.0 - 60.0).max(centre.x + 360.0);
        let stats_rows = v.stats.len().div_ceil(3);
        let height = 110.0 + rows as f32 * (cell + gap) + 30.0 + stats_rows as f32 * 25.0 + 24.0;
        let panel = Rect::from_min_size(pos2(px, 110.0), vec2(620.0, height));
        ui.glass_panel(panel, [6.0, 40.0, 6.0, 6.0]);
        let x0 = px + 26.0;
        ui.label(
            pos2(x0, 128.0),
            Align2::LEFT_TOP,
            &crate::top_bar::titled("Inventory", &self.key),
            "title",
        );
        ui.label(pos2(px + 594.0, 170.0), Align2::RIGHT_TOP, &v.coin, "quiet");
        for (n, (loc, c)) in v.cells.iter().enumerate() {
            let (r, col) = (n / cols, n % cols);
            let rect = Rect::from_min_size(
                pos2(
                    x0 + col as f32 * (cell + gap),
                    200.0 + r as f32 * (cell + gap),
                ),
                vec2(cell, cell),
            );
            let key = CELL_KEY + n as u64;
            let hit = ui.item_cell(
                ("bag", n),
                key,
                rect,
                &SlotView {
                    image: cell_icons[n].as_deref(),
                    label: "",
                    count: c.as_ref().map_or(0, |c| c.count),
                    rarity: c
                        .as_ref()
                        .and_then(|c| c.rarity)
                        .map(|r| rgb32(rarity_rgb(r))),
                    accepts: dragged.is_some(),
                },
            );
            if let Some(c) = c {
                if c.upgrade {
                    // A small gold mark: better than what is worn.
                    ui.label(
                        rect.left_top() + vec2(6.0, 2.0),
                        Align2::LEFT_TOP,
                        "▲",
                        "good",
                    );
                }
                if c.quest {
                    // A quest takes these: think of its giver before selling.
                    ui.label(
                        rect.left_top() + vec2(5.0, 2.0),
                        Align2::LEFT_TOP,
                        "quest",
                        "key",
                    );
                }
                if c.broken {
                    ui.label(
                        rect.left_bottom() + vec2(6.0, -2.0),
                        Align2::LEFT_BOTTOM,
                        "broken",
                        "bad",
                    );
                }
            }
            if let Some(from) = hit.dropped_from {
                drop = Some((from, key));
            }
            if hit.clicked && c.as_ref().is_some_and(|c| !c.wear.is_empty()) {
                out.push(Intent::Item(ItemOp::Equip { from: *loc }));
            }
            if hit.clicked && c.as_ref().is_some_and(|c| c.learn) {
                out.push(Intent::LearnAugment { from: *loc });
            }
            if hit.clicked && c.as_ref().is_some_and(|c| c.scribe) {
                out.push(Intent::Scribe { from: *loc });
            }
            if hit.hovered {
                if let Some(c) = c {
                    tip = Some((c, rect.left_top() + vec2(-300.0, 0.0)));
                }
            }
        }

        // The character sheet, as the fight sees it.
        let sy = 200.0 + rows as f32 * (cell + gap) + 18.0;
        for (k, (name, val)) in v.stats.iter().enumerate() {
            let x = x0 + (k % 3) as f32 * 194.0;
            let y = sy + (k / 3) as f32 * 25.0;
            let r = ui.label(pos2(x, y), Align2::LEFT_TOP, &format!("{name} "), "stat");
            ui.label(pos2(r.max.x, y), Align2::LEFT_TOP, val, "stat_value");
        }

        if let Some((from, to)) = drop {
            if let (Some(from), Some(to)) = (loc_of(v, from), loc_of(v, to)) {
                out.push(Intent::Item(ItemOp::Move { from, to }));
            }
        }
        if let Some((c, at)) = tip {
            let lines: Vec<(&str, &str)> = c.lines.iter().map(|(t, s)| (t.as_str(), *s)).collect();
            ui.tooltip(
                ("item", c.id.0),
                at,
                &Tooltip {
                    title: &c.name,
                    title_color: c.rarity.map(|r| rgb32(rarity_rgb(r))),
                    lines: &lines,
                    width: 280.0,
                },
            );
        }
        if ui
            .round_button(
                "inventory-close",
                ui.at(Anchor::TopRight, vec2(42.0, 38.0)),
                22.0,
                Glyph::Close,
                "",
            )
            .clicked
        {
            self.open = false;
        }
    }

    fn loot_window(
        &mut self,
        frame: &Frame,
        l: &LootView,
        beside_inventory: bool,
        out: &mut Vec<Intent>,
    ) {
        let icons: Vec<Option<String>> = l.things.iter().map(|c| self.icon(&c.icon)).collect();
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        let size = ui.size();
        let row = 64.0;
        let h = 92.0 + l.things.len() as f32 * row + 70.0;
        let x = if beside_inventory {
            size.x * 0.29 - 160.0
        } else {
            size.x * 0.62
        };
        let y = if beside_inventory {
            900.0 - h - 30.0
        } else {
            260.0
        };
        let panel = Rect::from_min_size(pos2(x, y), vec2(320.0, h));
        // A click on the window is not a click on the world behind it;
        // Escape or its close button shut it.
        if ui
            .window(Window::glass(("loot", l.corpse), panel, [6.0, 30.0, 6.0, 6.0]))
            .closed
        {
            self.loot_closed = true;
            return;
        }
        ui.label(
            pos2(x + 20.0, y + 16.0),
            Align2::LEFT_TOP,
            &l.title,
            "title",
        );
        ui.label(pos2(x + 20.0, y + 54.0), Align2::LEFT_TOP, "Loot", "quiet");
        let mut tip = None;
        for (i, c) in l.things.iter().enumerate() {
            let top = y + 84.0 + i as f32 * row;
            let rect = Rect::from_min_size(pos2(x + 20.0, top), vec2(54.0, 54.0));
            let hit = ui.item_cell(
                ("loot", l.corpse, i),
                10_000 + i as u64,
                rect,
                &SlotView {
                    image: icons[i].as_deref(),
                    label: "",
                    count: c.count,
                    rarity: c.rarity.map(|r| rgb32(rarity_rgb(r))),
                    accepts: false,
                },
            );
            let colour = c.rarity.map_or(Color32::from_rgb(0xD8, 0xD4, 0xCC), |r| {
                rgb32(rarity_rgb(r))
            });
            let name_y = if c.quest { top + 18.0 } else { top + 27.0 };
            ui.label_colored(
                pos2(x + 86.0, name_y),
                Align2::LEFT_CENTER,
                &c.name,
                "body",
                colour,
            );
            if c.quest {
                ui.label(
                    pos2(x + 86.0, top + 38.0),
                    Align2::LEFT_CENTER,
                    "Quest item",
                    "key",
                );
            }
            if hit.clicked {
                out.push(Intent::Loot {
                    corpse: l.corpse,
                    index: Some(i as u32),
                });
            }
            if hit.hovered {
                tip = Some((c, rect.right_top() + vec2(250.0, 0.0)));
            }
        }
        let b = ui.round_button(
            ("take_all", l.corpse),
            pos2(x + 160.0, y + h - 40.0),
            22.0,
            Glyph::Bag,
            "Take all",
        );
        if b.clicked {
            out.push(Intent::Loot {
                corpse: l.corpse,
                index: None,
            });
        }
        if let Some((c, at)) = tip {
            let lines: Vec<(&str, &str)> = c.lines.iter().map(|(t, s)| (t.as_str(), *s)).collect();
            ui.tooltip(
                ("loot-tip", c.id.0),
                at,
                &Tooltip {
                    title: &c.name,
                    title_color: c.rarity.map(|r| rgb32(rarity_rgb(r))),
                    lines: &lines,
                    width: 280.0,
                },
            );
        }
    }
}

fn card_at(v: &InventoryView, key: u64) -> Option<&Card> {
    if key < CELL_KEY {
        v.worn.get(key as usize)?.as_ref()
    } else {
        v.cells.get((key - CELL_KEY) as usize)?.1.as_ref()
    }
}

fn loc_of(v: &InventoryView, key: u64) -> Option<Loc> {
    if key < CELL_KEY {
        (key < PAPERDOLL.len() as u64).then_some(Loc::Worn(key as u8))
    } else {
        v.cells.get((key - CELL_KEY) as usize).map(|c| c.0)
    }
}
