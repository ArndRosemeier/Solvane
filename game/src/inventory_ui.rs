//! The inventory screen and the loot window on Engine's moon-glass skin.
//!
//! The screen (I or B): brass orrery rings around the live character (the
//! camera turns to face them, so the paper doll is the real 3D body with its
//! real weapons), the equipment slots riding the rings, the satchel and bags
//! on a glass panel with coin, and the character sheet under them
//! from the player's fight sheet. Drag and drop moves things. Double-click
//! carried gear to wear it or click a worn item to take it off. Right-click
//! a carried stack to set it down, then use On the ground to recover it.
//!
//! The loot window shows when the player stands by their loot (a body or an
//! opened chest): click a thing to take it, or "Take all". What they take
//! shows as a toast on the right.
//!
//! Draws from [`InventoryView`], made only while the screen is open; answers
//! with intents, never edits anything.

use crate::intent::{Intent, PlayerId};
use crate::host::{rest_text, Host};
use crate::item_view::{
    rarity_ink, slot_label, BagNews, Card, DungeonometerView, HomeStoneView, InventoryView, LootView, DUNGEONOMETER_ICON, HOME_STONE_ICON, LOOM_KEY_ICON,
};
use crate::item_icons::ItemIcons;
use crate::items_look::ItemLooks;
use crate::loot_click::LootClick;
use engine::egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Vec2};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, ItemHit, Window};
use solvane_rules::Rules;
use solvane_rules::inventory::{ItemId, ItemOp, Loc, PAPERDOLL};
use solvane_rules::items::Slot;
use std::path::Path;

/// Where the loot toasts start and how far apart they stand (design units):
/// under the tracked quest's note on the right.
pub const LOOT_TOAST_TOP: f32 = 500.0;
pub const LOOT_TOAST_STEP: f32 = 76.0;

/// Seconds between two looks into the bags for the field guide.
const NEWS_EVERY_S: f32 = 0.5;

/// Height of the attribute row over the character sheet.
const ATTR_ROW_H: f32 = 58.0;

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

/// The gold of what is a character's own for good.
const KEPT: Color32 = Color32::from_rgb(214, 178, 104);

fn sheet_header(ui: &SkinUi, v: &InventoryView, at: Pos2) {
    ui.label(at + vec2(568.0, 0.0), Align2::RIGHT_TOP, &v.coin, "quiet");
    if v.enchantments.is_empty() {
        return;
    }
    let text = format!("Enchantments ({})", v.enchantments.len());
    let rect = ui.label(at, Align2::LEFT_TOP, &text, "good");
    if ui.hit_rect("worn-enchantments", rect).hovered {
        let lines: Vec<_> = v.enchantments.iter().map(|s| (s.as_str(), "tip")).collect();
        ui.tooltip("worn-enchantments-tip", rect.left_bottom(), &Tooltip {
            title: "Equipped enchantments", title_color: None, lines: &lines, width: 360.0,
        });
    }
}

/// A slot of its own for a thing that never leaves it: no drag image, no
/// name on it, its picture dimmed while it can do nothing.
fn kept_cell(ui: &SkinUi, id: &str, key: u64, rect: Rect, icon: &str, idle: bool) -> ItemHit {
    let cell = SlotView { image: None, label: "", count: 0, rarity: Some(KEPT), accepts: false };
    let hit = ui.item_cell(id, key, rect, &cell);
    ui.picture(rect.shrink(4.0), icon, if idle { 0.35 } else { 1.0 });
    hit
}

/// What never moves, at the end of the bag row: the home stone with its
/// corner at `at` (a click uses it), the dungeonometer and the Loom-Key left of it. `size` is
/// a cell and the gap between two.
fn kept_slots(ui: &SkinUi, v: &InventoryView, at: Pos2, size: Vec2, out: &mut Vec<Intent>) {
    let cell = |k: f32| Rect::from_min_size(at - vec2(k * (size.x + size.y), 0.0), Vec2::splat(size.x));
    if let Some(stone) = &v.home_stone {
        ui.label(cell(0.0).min - vec2(0.0, 26.0), Align2::LEFT_TOP, "Home", "quiet");
        if home_stone_slot(ui, stone, cell(0.0)) {
            out.push(Intent::HomeStone);
        }
    }
    if let Some(meter) = &v.dungeonometer {
        dungeonometer_slot(ui, meter, cell(1.0));
    }
    if v.loom_key {
        loom_key_slot(ui, cell(2.0));
    }
}

/// The Loom-Key's slot. A click does nothing yet: the door it opens is shut.
fn loom_key_slot(ui: &SkinUi, rect: Rect) {
    if !kept_cell(ui, "loom-key", LOOM_KEY_KEY, rect, LOOM_KEY_ICON, false).hovered {
        return;
    }
    ui.tooltip(
        "loom-key-tip",
        rect.left_top() + vec2(-310.0, 0.0),
        &Tooltip {
            title: "Loom-Key",
            title_color: Some(KEPT),
            lines: &[
                ("Four pieces in one again. It is warm, and it pulls a little to the north", "quiet"),
                ("Yours alone: it cannot be moved, sold or destroyed", "quiet"),
            ],
            width: 300.0,
        },
    );
}

/// The dungeonometer's slot: lit while its bearer stands before a picture.
/// It works by being carried, so a click does nothing.
fn dungeonometer_slot(ui: &SkinUi, meter: &DungeonometerView, rect: Rect) {
    if !kept_cell(ui, "dungeonometer", DUNGEONOMETER_KEY, rect, DUNGEONOMETER_ICON, meter.before.is_none()).hovered {
        return;
    }
    let state = match &meter.before {
        Some(name) => format!("The needle points to {name}"),
        None => "The needle hangs still. No picture is near".to_string(),
    };
    ui.tooltip(
        "dungeonometer-tip",
        rect.left_top() + vec2(-310.0, 0.0),
        &Tooltip {
            title: "Dungeonometer",
            title_color: Some(KEPT),
            lines: &[
                ("While you carry it, the pictures under the Grand Athenaeum wake as you come near. Walk into one and you are there. There is no way back through the paint", "quiet"),
                (state.as_str(), if meter.before.is_some() { "good" } else { "quiet" }),
                ("Yours alone: it cannot be moved, sold or destroyed", "quiet"),
            ],
            width: 300.0,
        },
    );
}

/// The home stone's slot in `rect`: its picture (dim while it rests, with
/// the time left on it) and its tooltip. True when clicked.
fn home_stone_slot(ui: &SkinUi, stone: &HomeStoneView, rect: Rect) -> bool {
    let resting = stone.rest_s > 0.0;
    let hit = kept_cell(ui, "home-stone", HOME_STONE_KEY, rect, HOME_STONE_ICON, resting);
    if resting {
        ui.label(rect.center(), Align2::CENTER_CENTER, &rest_text(stone.rest_s), "cooldown");
    }
    if hit.hovered {
        let open = format!(
            "Opens a doorway to your bind point for {} minutes; walk through it either way",
            (stone.open_s / 60.0).round()
        );
        let rests = format!("Rests {} minutes after each use", (stone.rest_total_s / 60.0).round());
        let state = if resting {
            format!("Resting: {} more", rest_text(stone.rest_s))
        } else {
            "Ready: click to use".to_string()
        };
        ui.tooltip(
            "home-stone-tip",
            rect.left_top() + vec2(-310.0, 0.0),
            &Tooltip {
                title: "Home Stone",
                title_color: Some(KEPT),
                lines: &[
                    (open.as_str(), "quiet"),
                    (rests.as_str(), "quiet"),
                    (state.as_str(), if resting { "bad" } else { "good" }),
                    ("Yours alone: it cannot be moved, sold or destroyed", "quiet"),
                ],
                width: 300.0,
            },
        );
    }
    hit.clicked
}

/// Drag keys: paperdoll indices are 0..19, bag slots 90 + their slot,
/// carrying cells 100 + their order, the home stone 89 (never dragged).
const CELL_KEY: u64 = 100;
const BAG_KEY: u64 = 90;
const HOME_STONE_KEY: u64 = 89;
/// The dungeonometer beside it, as little dragged.
const DUNGEONOMETER_KEY: u64 = 88;
/// The Loom-Key left of them.
const LOOM_KEY_KEY: u64 = 87;

/// A cell of the bag row, where the bags' slots and the [kept](kept_slots)
/// ones stand side by side, 10 apart, in the 568 the satchel is wide.
const BAG_ROW_CELL: f32 = 72.0;

/// What the screen keeps between frames.
pub struct InventoryUi {
    skin: UiSkin,
    icons: ItemIcons,
    pub open: bool,
    /// The key that opens it, as its title names it (follows Settings).
    pub key: String,
    /// The loot window was shut this frame (Escape or its close button).
    pub loot_closed: bool,
    /// A rune in the bags was clicked: where it lies. The game opens the
    /// augment book on it (and takes this).
    pub rune_clicked: Option<Loc>,
    /// Which worn bags have their window open, by bag slot.
    bags_open: Vec<bool>,
    clicks: CarryClicks,
    pending_drop: Option<DropChoice>,
    loot_page: usize,
    /// What lay in the bags at the last look, and when to look again.
    news: (BagNews, f32),
    rules: &'static Rules,
    /// The class overview, the same window as on character creation.
    overview: crate::class_overview::ClassOverview,
}

impl InventoryUi {
    pub fn new(ui_dir: &Path, looks: Option<ItemLooks>, rules: &'static Rules) -> EngineResult<Self> {
        Ok(InventoryUi {
            skin: UiSkin::load(ui_dir.join("skin.json"))?,
            icons: ItemIcons::new(ui_dir, looks.clone()),
            open: false,
            loot_closed: false,
            rune_clicked: None,
            bags_open: vec![],
            clicks: CarryClicks::default(),
            pending_drop: None,
            loot_page: 0,
            news: (BagNews::default(), 0.0),
            rules,
            overview: crate::class_overview::ClassOverview::new(ui_dir, looks),
            key: crate::top_bar::key_name(crate::options::Action::Inventory.default_key()),
        })
    }

    pub fn take_preview(&mut self) -> Option<crate::ability_dialog::Shown> {
        self.overview.take_preview()
    }

    /// Opens the window of the bag worn in bag slot `b` (the items demo).
    pub fn open_bag(&mut self, b: usize) {
        if self.bags_open.len() <= b {
            self.bags_open.resize(b + 1, false);
        }
        self.bags_open[b] = true;
    }

    /// Which bag windows are open, by bag slot.
    pub fn bags_open(&self) -> &[bool] {
        &self.bags_open
    }

    /// I or B (as bound in Settings) toggles the screen.
    pub fn keys(&mut self, input: &Input, inventory: Key, bags: Key) {
        self.key = crate::top_bar::key_name(inventory);
        if input.pressed(inventory) || input.pressed(bags) {
            self.open = !self.open;
        }
    }

    /// What the field guide wants to know of the bags, looked up twice a second.
    pub fn news(&mut self, host: &Host, who: PlayerId, now: f32) -> BagNews {
        if now >= self.news.1 {
            let news = crate::item_view::inventory(host, who).map(|v| v.news());
            self.news = (news.unwrap_or_default(), now + NEWS_EVERY_S);
        }
        self.news.0
    }

    /// Draws the inventory, nearby ground drops and the current loot window.
    pub fn draw(&mut self, frame: &Frame, host: &Host, who: PlayerId, world: &World, loot: &mut LootClick) -> Vec<Intent> {
        let mut out = vec![];
        self.loot_closed = false;
        if let Some(v) = self.open.then(|| crate::item_view::inventory(host, who)).flatten() {
            self.screen(frame, &v, &mut out);
            if self.overview.is_open() {
                let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
                let ui = if ui.size().x < 1380.0 { ui.design_fit(1380.0, 900.0) } else { ui };
                self.overview.draw(&ui, self.rules, host.quests(), &|npc| {
                    host.quest_home(&npc.id).map(|home| home.place.clone())
                });
            }
        }
        if !self.open {
            self.clicks = CarryClicks::default();
            self.pending_drop = None;
            self.overview.close();
        }
        if self.pending_drop.is_none() && !self.overview.is_open() && loot.open().is_none() {
            self.loot_page = 0;
            if let Some((_, feet)) = host.ground_loot(who, true).next() {
                if self.ground_button(frame, world, feet) {
                    loot.ground(host, who);
                }
            }
        }
        if let Some(l) = loot.open().and_then(|from| crate::item_view::loot(host, who, from)) {
            self.loot_window(frame, &l, self.open, &mut out);
        }
        if let Some(choice) = self.pending_drop {
            let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
            match choice.prompt(&ui, host, who) {
                DropAnswer::Wait => {}
                DropAnswer::Cancel => self.pending_drop = None,
                DropAnswer::Confirm => {
                    self.pending_drop = None;
                    out.push(choice.intent());
                }
            }
        }
        out
    }

    fn ground_button(&self, frame: &Frame, world: &World, feet: [f32; 3]) -> bool {
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        let size = ui.size();
        let at = if self.open {
            pos2(128.0, 130.0)
        } else {
            // Still reachable in first person, when our feet are below the picture.
            world.screen_point(Vec3::from(feet) + Vec3::Y * 0.55, size.x, size.y)
                .map(|p| pos2(p.x.clamp(105., size.x.max(210.)-105.), p.y.clamp(135., 690.)))
                .unwrap_or(pos2(size.x * 0.5, 680.))
        };
        let rect = Rect::from_center_size(at, vec2(192., 40.));
        ui.window(Window::bare("ground-loot", rect).beside().no_close_button().no_escape());
        let hit = ui.button("ground-open", rect, "On the ground", ButtonKind::Normal, true);
        if hit.hovered {
            ui.tooltip("ground-tip", rect.left_bottom(), &Tooltip {
                title: "Pick up nearby items", title_color: None,
                lines: &[("Only you can collect your drops.", "quiet")], width: 260.,
            });
        }
        hit.clicked
    }

    fn screen(&mut self, frame: &Frame, v: &InventoryView, out: &mut Vec<Intent>) {
        // Icons first: the skin borrows the UI for the rest of the frame.
        let worn_icons: Vec<Option<String>> = v
            .worn
            .iter()
            .map(|c| c.as_ref().and_then(|c| self.icons.of(&c.icon)))
            .collect();
        let cell_icons: Vec<Option<String>> = v
            .cells
            .iter()
            .map(|(_, c)| c.as_ref().and_then(|c| self.icons.of(&c.icon)))
            .collect();
        let bag_icons: Vec<Option<String>> = v
            .bags
            .iter()
            .map(|b| b.card.as_ref().and_then(|c| self.icons.of(&c.icon)))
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

        let mut clicked = CarryHit::default();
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
                    rarity: c.and_then(|c| c.rarity).map(|r| rarity_ink(r)),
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

        // The satchel: its cells, then the bag slots under it.
        let cols = 6usize;
        let cell = 86.0;
        let gap = 10.0;
        let satchel: Vec<usize> = (0..v.cells.len())
            .filter(|n| matches!(v.cells[*n].0, Loc::Pack(_)))
            .collect();
        let rows = satchel.len().div_ceil(cols);
        let px = (size.x - 620.0 - 60.0).max(centre.x + 360.0);
        let stats_rows = v.stats.len().div_ceil(3);
        let bags_y = 200.0 + rows as f32 * (cell + gap) + 30.0;
        let sy = bags_y + BAG_ROW_CELL + 24.0;
        // The attributes in a row of their own over the sheet's numbers.
        let attr_h = if v.attributes.is_empty() {
            0.0
        } else {
            ATTR_ROW_H
        };
        let height = sy - 110.0 + attr_h + stats_rows as f32 * 25.0 + 24.0;
        let panel = Rect::from_min_size(pos2(px, 110.0), vec2(620.0, height));
        ui.glass_panel(panel, [6.0, 40.0, 6.0, 6.0]);
        let x0 = px + 26.0;
        ui.label(
            pos2(x0, 128.0),
            Align2::LEFT_TOP,
            &crate::top_bar::titled("Inventory", &self.key),
            "title",
        );
        sheet_header(&ui, v, pos2(x0, 170.0));
        // Everything about the calling, at the character's level.
        let more = Rect::from_min_size(pos2(px + 404.0, 124.0), vec2(190.0, 34.0));
        let hit = ui.button(
            "inventory-class-overview",
            more,
            "Class overview",
            ButtonKind::Normal,
            true,
        );
        if hit.clicked {
            let (class, race, level, mode) = &v.calling;
            self.overview.open(self.rules, class, race, *mode);
            self.overview.set_level(*level);
        }
        if hit.hovered && !self.overview.is_open() {
            ui.tooltip(
                "inventory-class-overview-tip",
                more.left_bottom() + vec2(0.0, 8.0),
                &Tooltip {
                    title: "Class overview",
                    title_color: None,
                    lines: &[(
                        "Browse powers, find their teachers and watch a demonstration at any level.",
                        "quiet",
                    )],
                    width: 280.0,
                },
            );
        }
        for (k, n) in satchel.iter().enumerate() {
            let (r, col) = (k / cols, k % cols);
            let rect = Rect::from_min_size(
                pos2(
                    x0 + col as f32 * (cell + gap),
                    200.0 + r as f32 * (cell + gap),
                ),
                vec2(cell, cell),
            );
            carry_cell(
                &ui, v, *n, rect, &cell_icons, dragged, &mut clicked, &mut drop, &mut tip, -300.0,
            );
        }

        // The bag slots: a bag worn here adds its cells; a click opens it.
        ui.label(pos2(x0, bags_y - 26.0), Align2::LEFT_TOP, "Bags", "quiet");
        self.bags_open.resize(v.bags.len(), false);
        for (b, bag) in v.bags.iter().enumerate() {
            let rect = Rect::from_min_size(
                pos2(x0 + b as f32 * (BAG_ROW_CELL + gap), bags_y),
                Vec2::splat(BAG_ROW_CELL),
            );
            let c = bag.card.as_ref();
            if c.is_none() {
                self.bags_open[b] = false;
            }
            let hit = ui.item_cell(
                ("bag-slot", b),
                BAG_KEY + b as u64,
                rect,
                &SlotView {
                    image: bag_icons[b].as_deref(),
                    label: "Bag",
                    count: 0,
                    rarity: c.and_then(|c| c.rarity).map(|r| rarity_ink(r)),
                    accepts: dragged.is_some(),
                },
            );
            if c.is_some() {
                // How full it is, at a glance.
                ui.label(
                    rect.right_bottom() + vec2(-6.0, -2.0),
                    Align2::RIGHT_BOTTOM,
                    &format!("{}/{}", bag.used, bag.cells.len()),
                    if bag.used == bag.cells.len() { "bad" } else { "quiet" },
                );
                if self.bags_open[b] {
                    ui.label(rect.left_top() + vec2(6.0, 2.0), Align2::LEFT_TOP, "●", "good");
                }
            }
            if let Some(from) = hit.dropped_from {
                drop = Some((from, BAG_KEY + b as u64));
            }
            if hit.clicked && c.is_some() {
                self.bags_open[b] = !self.bags_open[b];
            }
            if hit.hovered {
                if let Some(c) = c {
                    tip = Some((c, rect.left_top() + vec2(-300.0, 0.0)));
                }
            }
        }

        kept_slots(&ui, v, pos2(px + 620.0 - 26.0 - BAG_ROW_CELL, bags_y), vec2(BAG_ROW_CELL, gap), out);

        // The character sheet, as the fight sees it (an open bag lies over it).
        let any_open = (v.bags.iter().zip(&self.bags_open)).any(|(b, o)| *o && b.card.is_some());
        if !any_open {
            for (k, a) in v.attributes.iter().enumerate() {
                let at = pos2(x0 + k as f32 * 194.0, sy);
                ui.label(at, Align2::LEFT_TOP, &a.name.to_uppercase(), "caption");
                let r = ui.label(
                    at + vec2(0.0, 17.0),
                    Align2::LEFT_TOP,
                    &format!("{:.0}", a.value),
                    "heading",
                );
                let gear = a.value - a.natural;
                if gear.abs() >= 0.5 {
                    ui.label(
                        pos2(r.max.x + 8.0, r.max.y - 18.0),
                        Align2::LEFT_TOP,
                        &format!("{gear:+.0} from gear"),
                        if gear > 0.0 { "good" } else { "bad" },
                    );
                }
                let area = Rect::from_min_size(at, vec2(180.0, ATTR_ROW_H - 10.0));
                if ui.hit_rect(("inventory-attribute", k), area).hovered {
                    let title = format!("{} {:.0}", a.name, a.value);
                    let born = if gear.abs() >= 0.5 {
                        format!("{:.0} of your own, {gear:+.0} from gear", a.natural)
                    } else {
                        "All of it your own: gear can add more".to_string()
                    };
                    let every = format!(
                        "Every 10 points above {:.0} give you {}",
                        a.baseline,
                        if a.per_ten.is_empty() {
                            "nothing your class uses".to_string()
                        } else {
                            a.per_ten.join(", ")
                        }
                    );
                    ui.tooltip(
                        ("inventory-attribute-tip", k),
                        area.left_bottom() + vec2(0.0, 6.0),
                        &Tooltip {
                            title: &title,
                            title_color: None,
                            lines: &[(&born, "quiet"), (&every, "tip")],
                            width: 300.0,
                        },
                    );
                }
            }
            for (k, (name, val)) in v.stats.iter().enumerate() {
                let x = x0 + (k % 3) as f32 * 194.0;
                let y = sy + attr_h + (k / 3) as f32 * 25.0;
                let r = ui.label(pos2(x, y), Align2::LEFT_TOP, &format!("{name} "), "stat");
                ui.label(pos2(r.max.x, y), Align2::LEFT_TOP, val, "stat_value");
            }
        }

        // Each open bag in its own window: first over the character sheet,
        // under the bag slots, so the gear rings stay clear; more open bags
        // than fit there go in a column left of the panel.
        let (bcols, bcell, bgap) = (8usize, 56.0, 6.0);
        let bw = 2.0 * 22.0 + bcols as f32 * bcell + (bcols - 1) as f32 * bgap;
        let floor = 892.0;
        let (mut wx, mut wy, mut top) = (x0 - 4.0, bags_y + BAG_ROW_CELL + 12.0, bags_y + BAG_ROW_CELL + 12.0);
        for (b, bag) in v.bags.iter().enumerate() {
            let Some(c) = bag.card.as_ref().filter(|_| self.bags_open[b]) else {
                continue;
            };
            let brows = bag.cells.len().div_ceil(bcols).max(1);
            let bh = 60.0 + brows as f32 * (bcell + bgap) + 8.0;
            if wy + bh > floor && wy > top {
                (wx, wy, top) = (wx.min(px) - 12.0 - bw, 110.0, 110.0);
            }
            let r = Rect::from_min_size(pos2(wx, wy), vec2(bw, bh));
            wy += bh + 10.0;
            if ui
                .window(Window::glass(("bag-window", b), r, [6.0, 30.0, 6.0, 6.0]))
                .closed
            {
                self.bags_open[b] = false;
                continue;
            }
            ui.label_colored(
                r.min + vec2(22.0, 16.0),
                Align2::LEFT_TOP,
                &c.name,
                "body",
                c.rarity
                    .map_or(Color32::from_rgb(0xD8, 0xD4, 0xCC), |r| rarity_ink(r)),
            );
            for (k, n) in bag.cells.clone().enumerate() {
                let rect = Rect::from_min_size(
                    r.min
                        + vec2(
                            22.0 + (k % bcols) as f32 * (bcell + bgap),
                            52.0 + (k / bcols) as f32 * (bcell + bgap),
                        ),
                    vec2(bcell, bcell),
                );
                let side = if r.min.x > 320.0 { -300.0 } else { bcell + 10.0 };
                carry_cell(
                    &ui, v, n, rect, &cell_icons, dragged, &mut clicked, &mut drop, &mut tip, side,
                );
            }
        }

        // A release anywhere else (including a drag or the loot window)
        // cancels the pair. Only Engine's topmost cell can supply a click.
        if let Some(choice) = clicked.secondary {
            self.pending_drop = Some(choice);
            self.clicks = CarryClicks::default();
        } else if ui.released_anywhere() {
            let ctx = frame.ui.ctx();
            let now = ctx.input(|i| i.time);
            let delay = ctx.options(|o| o.input_options.max_double_click_delay);
            if let Some(intent) = self.clicks.release(clicked.primary, now, delay, free_bag_slot(v)) {
                out.push(intent);
            }
            self.rune_clicked = self.clicks.rune.take().or(self.rune_clicked);
        }
        if let Some((from, to)) = drop {
            let from = loc_of(v, from);
            if let (Some(from), Some(to)) = (from, from.and_then(|f| drop_target(v, f, to))) {
                if from != to {
                    out.push(Intent::Item(ItemOp::Move { from, to }));
                }
            }
        }
        if let Some((c, at)) = tip.filter(|_| self.pending_drop.is_none()) {
            item_tip(&ui, ("item", c.id.0), at, c, 280.0);
        }
        let close = ui.at(Anchor::TopRight, vec2(42.0, 38.0));
        if ui.round_button("inventory-close", close, 22.0, Glyph::Close, "").clicked {
            self.open = false;
        }
    }

    /// The loot toasts: what the player just took (title, where from, age
    /// in seconds), in glass panes on the right, over the rest of the UI.
    pub fn loot_toasts(&self, frame: &Frame, toasts: &[(&str, &str, f32)]) {
        if toasts.is_empty() || frame.ui.page_open() {
            return;
        }
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        let top = ui.above();
        for (i, (title, detail, age)) in toasts.iter().enumerate() {
            // A long name keeps its pane on the screen.
            let half = ui.text_width(title, "tip_title").max(ui.text_width(detail, "small")) * 0.5 + 24.0;
            let x = (ui.size().x - 250.0).min(ui.size().x - half - 16.0);
            let at = pos2(x, LOOT_TOAST_TOP + i as f32 * LOOT_TOAST_STEP);
            top.notice(at, title, detail, *age, crate::loot_click::TOAST_S);
        }
    }

    fn loot_window(
        &mut self,
        frame: &Frame,
        l: &LootView,
        beside_inventory: bool,
        out: &mut Vec<Intent>,
    ) {
        const PAGE: usize = 5;
        let pages = l.things.len().div_ceil(PAGE).max(1);
        self.loot_page = self.loot_page.min(pages - 1);
        let start = self.loot_page * PAGE;
        let visible = &l.things[start..(start + PAGE).min(l.things.len())];
        let icons: Vec<Option<String>> = visible.iter().map(|c| self.icons.of(&c.icon)).collect();
        let ui = frame.ui.skin(&self.skin, frame.time).design_height(900.0);
        let size = ui.size();
        // Long names wrap, and their rows grow to fit (Arnd, 2026-12-21).
        let rows: Vec<(f32, f32, f32)> = visible.iter().map(|c| loot_row(&ui, c)).collect();
        let h = 92.0 + rows.iter().map(|r| r.2).sum::<f32>() + 70.0;
        let panel = if beside_inventory {
            Rect::from_min_size(pos2(size.x * 0.29 - 160.0, 900.0 - h - 30.0), vec2(320.0, h))
        } else {
            loot_place(size, h)
        };
        let (x, y) = (panel.min.x, panel.min.y);
        // A click on the window is not a click on the world behind it;
        // Escape or its close button shut it.
        if ui
            .window(Window::glass(("loot", l.from.key()), panel, [6.0, 30.0, 6.0, 6.0]))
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
        if pages > 1 {
            let page = format!("{} / {pages}", self.loot_page + 1);
            ui.label(pos2(x + 160., y + 61.), Align2::CENTER_CENTER, &page, "quiet");
            let button = |dx| Rect::from_center_size(pos2(x + dx, y + 61.), vec2(98., 32.));
            if ui.button("loot-prev", button(68.), "Previous", ButtonKind::Normal, start > 0).clicked {
                self.loot_page -= 1;
            }
            if ui.button("loot-next", button(252.), "Next", ButtonKind::Normal, self.loot_page + 1 < pages).clicked {
                self.loot_page += 1;
            }
        } else {
            ui.label(pos2(x + 20.0, y + 54.0), Align2::LEFT_TOP, "Loot", "quiet");
        }
        let mut tip = None;
        let mut top = y + 84.0;
        for (i, c) in visible.iter().enumerate() {
            let (name_h, note_h, row_h) = rows[i];
            let row_top = top;
            top += row_h;
            let top = row_top;
            let rect = Rect::from_min_size(pos2(x + 20.0, top), vec2(54.0, 54.0));
            let hit = ui.item_cell(
                ("loot", l.from.key(), l.places[start + i]),
                10_000 + i as u64,
                rect,
                &SlotView {
                    image: icons[i].as_deref(),
                    label: "",
                    count: c.count,
                    rarity: c.rarity.map(|r| rarity_ink(r)),
                    accepts: false,
                },
            );
            let colour = card_colour(c);
            upgrade_mark(&ui, rect, c);
            // The name and its note, centred beside the icon when they fit it.
            let text_y = top + ((54.0 - name_h - note_h) * 0.5).max(0.0);
            ui.paragraph_colored(pos2(x + 86.0, text_y), LOOT_TEXT_W, &c.name, "body", colour);
            if let Some((text, style)) = loot_note(c) {
                ui.paragraph(pos2(x + 86.0, text_y + name_h), LOOT_TEXT_W, text, style);
            }
            if hit.clicked {
                out.push(l.from.take(Some(l.places[start + i])));
            }
            if hit.hovered {
                tip = Some((c, rect.right_top() + vec2(250.0, 0.0)));
            }
        }
        let b = ui.round_button(
            ("take_all", l.from.key()),
            pos2(x + 160.0, y + h - 40.0),
            22.0,
            Glyph::Bag,
            "Take all",
        );
        if b.clicked {
            out.push(l.from.take(None));
        }
        if let Some((c, at)) = tip {
            item_tip(&ui, ("loot-tip", c.id.0), at, c, 280.0);
        }
    }
}

/// Width of a loot row's text beside its icon (design units).
const LOOT_TEXT_W: f32 = 214.0;

/// The line under a loot row's name: a quest item's mark or a rune's power.
fn loot_note(c: &Card) -> Option<(&str, &'static str)> {
    if c.quest {
        Some(("Quest item", "key"))
    } else if c.is_rune() {
        c.lines.first().map(|(text, style)| (text.as_str(), *style))
    } else {
        None
    }
}

/// Where the loot window hangs while one plays: under the target frame, left of
/// the pet's window and the minimap, above the hotbar.
pub(crate) fn loot_place(screen: Vec2, height: f32) -> Rect {
    let x = (screen.x * 0.62).min(screen.x - 720.0);
    let y = (720.0 - height).clamp(90.0, 284.0);
    Rect::from_min_size(pos2(x, y), vec2(320.0, height))
}

/// A loot row's wrapped name height, note height and row height.
fn loot_row(ui: &engine::ui_skin::SkinUi, c: &Card) -> (f32, f32, f32) {
    let name_h = ui.paragraph_height(LOOT_TEXT_W, &c.name, "body");
    let note_h = loot_note(c).map_or(0.0, |(text, style)| ui.paragraph_height(LOOT_TEXT_W, text, style));
    (name_h, note_h, (name_h + note_h + 14.0).max(64.0))
}

fn card_at(v: &InventoryView, key: u64) -> Option<&Card> {
    if key >= CELL_KEY {
        v.cells.get((key - CELL_KEY) as usize)?.1.as_ref()
    } else if key >= BAG_KEY {
        v.bags.get((key - BAG_KEY) as usize)?.card.as_ref()
    } else {
        v.worn.get(key as usize)?.as_ref()
    }
}

fn loc_of(v: &InventoryView, key: u64) -> Option<Loc> {
    if key >= CELL_KEY {
        v.cells.get((key - CELL_KEY) as usize).map(|c| c.0)
    } else if key >= BAG_KEY {
        ((key - BAG_KEY) < v.bags.len() as u64).then_some(Loc::BagSlot((key - BAG_KEY) as u8))
    } else {
        (key < PAPERDOLL.len() as u64).then_some(Loc::Worn(key as u8))
    }
}

/// Where a thing dragged from `from` and dropped on `key` goes. A thing that
/// is not a bag dropped on a worn bag goes into that bag's first free cell
/// (or onto the slot, which the rules refuse with their reason when it is full).
fn drop_target(v: &InventoryView, from: Loc, key: u64) -> Option<Loc> {
    let to = loc_of(v, key)?;
    let Loc::BagSlot(b) = to else {
        return Some(to);
    };
    let bag = v.bags.get(b as usize)?;
    let is_bag = |l: Loc| match l {
        Loc::BagSlot(_) => true,
        _ => v
            .cells
            .iter()
            .find(|(c, _)| *c == l)
            .and_then(|(_, c)| c.as_ref())
            .is_some_and(|c| c.icon == "bag"),
    };
    if bag.card.is_none() || is_bag(from) {
        return Some(to);
    }
    Some(
        v.cells[bag.cells.clone()]
            .iter()
            .find(|(_, c)| c.is_none())
            .map_or(to, |(l, _)| *l),
    )
}

/// The first free bag slot (a click on a carried bag wears it there).
fn free_bag_slot(v: &InventoryView) -> Option<Loc> {
    (v.bags.iter().position(|b| b.card.is_none())).map(|b| Loc::BagSlot(b as u8))
}

#[derive(Default)]
struct CarryHit<'a> {
    primary: Option<(Loc, &'a Card)>,
    secondary: Option<DropChoice>,
}

impl<'a> CarryHit<'a> {
    fn record(&mut self, from: Loc, card: Option<&'a Card>, hit: ItemHit) {
        let Some(card) = card else { return };
        if hit.secondary_clicked {
            self.secondary = Some(DropChoice { from, id: card.id, count: card.count });
        } else if hit.clicked {
            self.primary = Some((from, card));
        }
    }
}

#[derive(Clone, Copy)]
struct DropChoice {
    from: Loc,
    id: ItemId,
    count: u32,
}

enum DropAnswer {
    Wait,
    Cancel,
    Confirm,
}

impl DropChoice {
    fn intent(self) -> Intent {
        Intent::DropItem { from: self.from, id: self.id, count: self.count }
    }

    fn prompt(self, ui: &SkinUi, host: &Host, who: PlayerId) -> DropAnswer {
        let Some(s) = host.inventory(who).and_then(|inv| inv.get(self.from))
            .filter(|s| s.id == self.id && s.count == self.count)
        else {
            return DropAnswer::Cancel;
        };
        let allowed = host.drop_candidate(who, self.from).is_some();
        let name = if self.count > 1 {
            format!("{} ×{}", s.thing.name(), self.count)
        } else {
            s.thing.name().to_owned()
        };
        let line = if allowed {
            format!("Only you can pick this up. It disappears after {:.0} minutes or when you leave the game.",
                crate::host::CORPSE_LOOT_S / 60.)
        } else {
            "This quest item must stay in your bags.".to_owned()
        };
        let height = 152. + ui.paragraph_height(420., &name, "heading")
            + ui.paragraph_height(420., &line, "body");
        let panel = Rect::from_center_size((ui.size() * 0.5).to_pos2(), vec2(476., height));
        let title = if self.count > 1 { "Drop stack?" } else { "Drop item?" };
        let win = ui.window(Window::titled(("drop-item", self.id.0), panel, title).modal().over_page());
        let at = panel.min + vec2(28., 60.);
        let h = ui.paragraph(at, 420., &name, "heading");
        ui.paragraph(at + vec2(0., h + 10.), 420., &line, "body");
        let button = |dx| Rect::from_min_size(panel.left_bottom() + vec2(dx, -62.), vec2(200., 40.));
        if win.closed || ui.button("drop-cancel", button(28.), "Cancel", ButtonKind::Normal, true).clicked {
            return DropAnswer::Cancel;
        }
        let action = if self.count > 1 { "Drop stack" } else { "Drop" };
        if ui.button(("drop-confirm", self.id.0), button(248.), action, ButtonKind::Danger, allowed).clicked {
            return DropAnswer::Confirm;
        }
        DropAnswer::Wait
    }
}

/// A cell may contain the swapped-out item after equipping. Pair clicks
/// on the same stack in the same place and consume each pair exactly once.
/// Mutate only via CarryClicks::release or reset when the inventory closes.
#[derive(Default)]
struct CarryClicks {
    first: Option<(Loc, ItemId, f64)>,
    /// A rune clicked: the augment book opens on it (no intent of its own).
    rune: Option<Loc>,
}

impl CarryClicks {
    fn release(
        &mut self,
        clicked: Option<(Loc, &Card)>,
        now: f64,
        delay: f64,
        bag_slot: Option<Loc>,
    ) -> Option<Intent> {
        let first = self.first.take();
        let (from, card) = clicked?;
        if !card.wear.is_empty() {
            if first.is_some_and(|(loc, id, then)| {
                loc == from && id == card.id && (0.0..delay).contains(&(now - then))
            }) {
                // Inventory::apply owns slot choice, swaps and eligibility.
                return Some(Intent::Item(ItemOp::Equip { from }));
            }
            self.first = Some((from, card.id, now));
        } else if card.set_rune {
            self.rune = Some(from);
        } else if card.scribe {
            return Some(Intent::Scribe { from });
        } else if card.icon == "bag" {
            return Some(Intent::Item(ItemOp::Move {
                from,
                to: bag_slot?,
            }));
        }
        None
    }
}

/// The same item card for a quest offer, carried gear and a loot drop.
pub(crate) fn item_tip(ui: &SkinUi, id: impl std::hash::Hash, at: Pos2, c: &Card, width: f32) {
    let lines: Vec<(&str, &str)> = c.lines.iter().map(|(t, s)| (t.as_str(), *s)).collect();
    ui.tooltip(
        id,
        at,
        &Tooltip {
            title: &c.name,
            title_color: c.rarity.map(|r| rarity_ink(r)),
            lines: &lines,
            width,
        },
    );
}

/// The same upgrade marker in a bag, a loot window and a vendor row.
/// The colour an item's name is written in: its rarity's.
pub(crate) fn card_colour(c: &Card) -> Color32 {
    c.rarity.map_or(Color32::from_rgb(0xD8, 0xD4, 0xCC), |r| rarity_ink(r))
}

pub(crate) fn upgrade_mark(ui: &SkinUi, rect: Rect, card: &Card) {
    if card.upgrade {
        ui.label(rect.left_top() + vec2(6.0, 2.0), Align2::LEFT_TOP, "▲", "good");
    }
}

/// One carrying cell (the satchel's or an open bag's): the item, its marks,
/// clicks (wear, learn, put a bag on), drags and its tooltip.
#[allow(clippy::too_many_arguments)]
fn carry_cell<'v>(
    ui: &SkinUi<'_>,
    v: &'v InventoryView,
    n: usize,
    rect: Rect,
    icons: &[Option<String>],
    dragged: Option<&Card>,
    clicked: &mut CarryHit<'v>,
    drop: &mut Option<(u64, u64)>,
    tip: &mut Option<(&'v Card, Pos2)>,
    tip_dx: f32,
) {
    let (loc, c) = &v.cells[n];
    let key = CELL_KEY + n as u64;
    let hit = ui.item_cell(
        ("bag", *loc, c.as_ref().map(|c| c.id)),
        key,
        rect,
        &SlotView {
            image: icons[n].as_deref(),
            label: "",
            count: c.as_ref().map_or(0, |c| c.count),
            rarity: c
                .as_ref()
                .and_then(|c| c.rarity)
                .map(|r| rarity_ink(r)),
            accepts: dragged.is_some(),
        },
    );
    if let Some(c) = c {
        upgrade_mark(ui, rect, c);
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
        *drop = Some((from, key));
    }
    clicked.record(*loc, c.as_ref(), hit);
    if hit.hovered {
        if let Some(c) = c {
            *tip = Some((c, rect.left_top() + vec2(tip_dx, 0.0)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_kept_has_its_icon_no_drag_key_of_a_place_and_room_beside_the_bags() {
        let ui = solvane_base::repo::game().join("ui");
        assert!(ui.join(HOME_STONE_ICON).exists());
        assert!(HOME_STONE_KEY < BAG_KEY && HOME_STONE_KEY >= PAPERDOLL.len() as u64);
        assert!(ui.join(DUNGEONOMETER_ICON).exists());
        assert!(DUNGEONOMETER_KEY < HOME_STONE_KEY && DUNGEONOMETER_KEY >= PAPERDOLL.len() as u64);
        assert!(ui.join(LOOM_KEY_ICON).exists());
        assert!(LOOM_KEY_KEY < DUNGEONOMETER_KEY && LOOM_KEY_KEY >= PAPERDOLL.len() as u64);
        // The three of them fit beside the bags.
        let cells = solvane_rules::test_rules().economy.inventory.bag_slots + 3;
        assert!(cells as f32 * (BAG_ROW_CELL + 10.0) - 10.0 <= 568.0);
    }

    fn gear(id: u64) -> Card {
        Card {
            id: ItemId(id),
            name: "Ring".into(),
            icon: "ring".into(),
            count: 1,
            rarity: None,
            wear: vec![1, 2],
            lines: vec![],
            broken: false,
            upgrade: false,
            quest: false,
            set_rune: false,
            scribe: false,
        }
    }

    #[test]
    fn right_click_requests_a_drop_without_using_the_item() {
        let mut item = gear(47);
        item.count = 3;
        item.wear.clear();
        item.scribe = true;
        let right = ItemHit { secondary_clicked: true, ..Default::default() };
        for from in [Loc::Pack(0), Loc::Bag { bag: 1, cell: 4 }] {
            let mut hit = CarryHit::default();
            hit.record(from, None, right);
            assert!(hit.secondary.is_none());
            hit.record(from, Some(&item), right);
            assert!(hit.primary.is_none());
            assert_eq!(hit.secondary.unwrap().intent(), Intent::DropItem {
                from, id: ItemId(47), count: 3,
            });
        }
    }

    #[test]
    fn double_click_equips_the_same_carried_item_once() {
        let mut clicks = CarryClicks::default();
        let ring = gear(7);
        let pack = Loc::Pack(3);
        let bag = Loc::Bag { bag: 1, cell: 4 };
        let other = gear(8);
        let mut release = |at, when| clicks.release(at, when, 0.3, None);
        for from in [pack, bag] {
            assert_eq!(release(Some((from, &ring)), 1.0), None);
            assert_eq!(
                release(Some((from, &ring)), 1.1),
                Some(Intent::Item(ItemOp::Equip { from }))
            );
            assert_eq!(release(Some((from, &ring)), 1.2), None);
            assert_eq!(release(None, 1.3), None);
        }
        assert_eq!(release(Some((pack, &ring)), 2.0), None);
        assert_eq!(release(Some((pack, &other)), 2.1), None);
        assert_eq!(release(Some((bag, &other)), 2.2), None);
        assert_eq!(release(Some((bag, &other)), 3.0), None);
        assert_eq!(release(None, 3.1), None);
        assert_eq!(release(Some((bag, &other)), 3.2), None);

        let ui = include_str!("inventory_ui.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert_eq!(ui.matches("ItemOp::Equip").count(), 1);
        assert!(ui.contains("self.clicks.release("));
    }

    #[test]
    fn double_click_does_not_change_single_click_goods() {
        let mut clicks = CarryClicks::default();
        let from = Loc::Pack(0);
        let mut item = gear(1);
        item.wear.clear();
        item.set_rune = true;
        assert_eq!(clicks.release(Some((from, &item)), 1.0, 0.3, None), None);
        assert_eq!(clicks.rune.take(), Some(from), "a rune opens the augment book");
        item.set_rune = false;
        item.scribe = true;
        assert_eq!(
            clicks.release(Some((from, &item)), 1.1, 0.3, None),
            Some(Intent::Scribe { from })
        );
        item.scribe = false;
        item.icon = "bag".into();
        let to = Loc::BagSlot(0);
        assert_eq!(
            clicks.release(Some((from, &item)), 1.2, 0.3, Some(to)),
            Some(Intent::Item(ItemOp::Move { from, to }))
        );
    }
}
