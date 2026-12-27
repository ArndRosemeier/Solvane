//! The action bars window (N by default): the character's abilities in a
//! spellbook column on the left, the bar being arranged as an arc of eight
//! sockets at the bottom (Bar I and Bar II on plaques above it), and a card
//! on the right for the ability under the pointer. Drag an ability onto a
//! socket (or click it, then a socket); drag a socket onto another to swap,
//! off the arc to take it off; right-click an ability (in the column or on
//! a socket) for its dialog (`ability_dialog.rs`, [`BarUi::ask`]). Out of a
//! fight only (`host_bars.rs`); every change goes to the host at once.
//! Concept: project files `action-bars/concept/a_arc.webp`.

use crate::host::Event;
use crate::intent::{Intent, PlayerId};
use engine::egui::{pos2, vec2, Align2, Pos2, Rect};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, Window};
use solvane_rules::bars::{ActionBars, BARS, SLOTS};
use solvane_rules::data::Ability;
use std::path::Path;
use std::sync::Arc;

/// What the window shows of the player's own character.
pub struct BarView<'a> {
    pub rules: &'a solvane_rules::Rules,
    pub level: u32,
    /// Every ability the character has (the sheet's, augments priced in), in level order.
    pub abilities: &'a [Arc<Ability>],
    /// Each ability's icon (relative to the ui folder), as the HUD finds it.
    pub icons: &'a [Option<String>],
    pub bars: &'a ActionBars,
    pub fighting: bool,
    /// The key that opens the window, for its title ("N").
    pub key: &'a str,
    /// The ability keys of the eight sockets ("1".."8"), as bound.
    pub slot_keys: &'a [&'a str],
}

/// Where a drag started.
#[derive(Clone, Debug, PartialEq)]
enum From {
    List(String),
    Socket(usize, usize),
}

/// The action bars window.
pub struct BarUi {
    skin: Arc<UiSkin>,
    pub open: bool,
    /// The bar being arranged (0 or 1).
    pub edit_bar: usize,
    /// The bars as arranged here; follows the host's unless an edit is on its way.
    draft: Option<ActionBars>,
    /// The bars when the window opened (Undo goes back to them).
    at_open: Option<ActionBars>,
    /// The ability picked by a click: the next socket clicked gets it.
    picked: Option<String>,
    /// Pointer pressed on something: where and what. A drag once it moves.
    press: Option<(From, Pos2)>,
    dragging: bool,
    notes: Vec<(String, f32)>,
    scroll: f32,
    scroll_shown: f32,
    opened_at: f32,
    last_t: f32,
    /// Steps of `SOLVANE_DEMO=bars` already taken.
    demo_step: u8,
    /// A drag the demo shows: what, from, to, when it began.
    demo_drag: Option<(String, Pos2, Pos2, f32)>,
    pastimes: bool,
    /// The design width last drawn (the height is 900).
    width: f32,
    /// An ability right-clicked: the game opens its dialog (taken once).
    pub ask: Option<String>,
}

/// Where things sit (design units, 900 high).
struct Layout {
    w: f32,
    list_x: f32,
    list_top: f32,
    list_bottom: f32,
    row_h: f32,
    card: Rect,
    /// The arc's circle: centre and radius; sockets every `step` degrees.
    arc_c: Pos2,
    arc_r: f32,
    step: f32,
}

impl Layout {
    fn new(size: engine::egui::Vec2) -> Layout {
        let w = size.x;
        let card = Rect::from_min_max(pos2(w - 420.0, 150.0), pos2(w - 50.0, 600.0));
        let mid = 420.0 + (card.min.x - 30.0 - 420.0) * 0.5;
        Layout {
            w,
            list_x: 110.0,
            list_top: 150.0,
            list_bottom: 860.0,
            row_h: 86.0,
            card,
            // As in the HUD (combat_hud.rs): radius 1500, 1.4° a socket each side.
            arc_c: pos2(mid, 700.0 + 1500.0),
            arc_r: 1500.0,
            step: 2.8,
        }
    }

    fn socket(&self, i: usize) -> Pos2 {
        let a = (i as f32 - (SLOTS as f32 - 1.0) * 0.5) * self.step;
        let (s, c) = a.to_radians().sin_cos();
        pos2(self.arc_c.x + self.arc_r * s, self.arc_c.y - self.arc_r * c)
    }

    fn plaque(&self, bar: usize) -> Rect {
        let top = self.socket(SLOTS / 2).y - 120.0;
        let x = self.arc_c.x + if bar == 0 { -95.0 } else { 95.0 };
        Rect::from_center_size(pos2(x, top), vec2(170.0, 46.0))
    }
}

/// How near a socket's centre the pointer counts as on it.
const SOCKET_R: f32 = 44.0;

fn ease_out(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    1.0 - (1.0 - k).powi(3)
}

/// What the help card says of the abilities on no bar: those of the list, then
/// the pastimes, which are on a page of their own.
pub(crate) fn off_the_bars(abilities: &[Arc<Ability>], bars: &ActionBars) -> Vec<String> {
    let names = |pastime: bool| {
        let off: Vec<&str> = (abilities.iter())
            .filter(|a| a.pastime() == pastime && bars.find(&a.id).is_none())
            .map(|a| a.name.as_str())
            .collect();
        (!off.is_empty()).then(|| off.join(", "))
    };
    let mut lines = vec![];
    lines.extend(names(false).map(|n| format!("Not on a bar: {n}")));
    lines.extend(names(true).map(|n| format!("On the Pastimes page: {n}")));
    lines
}

fn numeral(bar: usize) -> &'static str {
    ["I", "II"].get(bar).copied().unwrap_or("?")
}

impl BarUi {
    pub fn new(ui_dir: &Path) -> EngineResult<BarUi> {
        Ok(BarUi {
            skin: Arc::new(UiSkin::load(ui_dir.join("skin.json"))?),
            open: false,
            edit_bar: 0,
            draft: None,
            at_open: None,
            picked: None,
            press: None,
            dragging: false,
            notes: vec![],
            scroll: 0.0,
            scroll_shown: 0.0,
            opened_at: 0.0,
            last_t: 0.0,
            demo_step: 0,
            demo_drag: None,
            pastimes: false,
            width: 1600.0,
            ask: None,
        })
    }

    /// The key (N as bound in Settings) opens and closes it (Escape and the
    /// close button shut its window). `shown` is the bar the HUD shows: the
    /// window opens on it.
    pub fn keys(&mut self, input: &Input, key: Key, shown: usize) {
        if input.pressed(key) {
            self.toggle(shown);
        }
    }

    pub fn toggle(&mut self, shown: usize) {
        self.open = !self.open;
        if self.open {
            self.edit_bar = shown.min(BARS - 1);
            self.at_open = None;
            self.picked = None;
            self.press = None;
            self.dragging = false;
        }
    }

    /// Notes for `me`: a learned ability that found no free slot, a change refused.
    pub fn on_event(&mut self, ev: &Event, me: PlayerId, names: &dyn Fn(&str) -> String, now: f32) {
        match ev {
            Event::BarsSet { who, homeless } if *who == me && !homeless.is_empty() => {
                let list: Vec<String> = homeless.iter().map(|h| names(h)).collect();
                self.notes.push((
                    format!("No free slot for {}: open the action bars", list.join(", ")),
                    now,
                ));
            }
            Event::BarsRefused { who, why } if *who == me => {
                self.draft = None;
                self.notes.push((why.clone(), now));
            }
            _ => {}
        }
    }

    /// `SOLVANE_DEMO=bars`, `t` seconds in: the window opens (1 s), the
    /// last ability is dragged onto Bar I's last socket (2..3 s), Bar II
    /// is shown (4 s), the window closes (6 s).
    pub fn demo(&mut self, t: f32, v: &BarView, now: f32) -> Vec<Intent> {
        let steps = [1.0, 2.0, 3.0, 4.0, 6.0];
        let mut out = vec![];
        let lay_w = self.width;
        while (self.demo_step as usize) < steps.len() && t >= steps[self.demo_step as usize] {
            match self.demo_step {
                0 => self.toggle(0),
                1 => {
                    if let Some(a) = v.abilities.last() {
                        let lay = Layout::new(vec2(lay_w, 900.0));
                        let i = v.abilities.len() - 1;
                        let from = pos2(lay.list_x, lay.list_top + lay.row_h * (i as f32 + 0.5));
                        self.demo_drag = Some((a.id.clone(), from, lay.socket(SLOTS - 1), now));
                    }
                }
                2 => {
                    if let Some((id, ..)) = self.demo_drag.take() {
                        let mut d = self.draft.clone().unwrap_or_else(|| v.bars.clone());
                        d.place(&id, 0, SLOTS - 1);
                        out.push(Intent::SetBars(Box::new(d.clone())));
                        self.draft = Some(d);
                    }
                }
                3 => self.edit_bar = 1,
                _ => self.open = false,
            }
            self.demo_step += 1;
        }
        out
    }

    /// Draws the window (when open) and the notes; returns the changes to send.
    pub fn draw(&mut self, frame: &Frame, v: &BarView) -> Vec<Intent> {
        let mut out = vec![];
        let now = frame.time;
        if !self.open {
            self.opened_at = now;
            self.draft = None;
        }
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, now).design_height(900.0);
        let size = ui.size();
        self.width = size.x;
        if self.open {
            self.screen(&ui, v, now, &mut out);
        }
        self.notes.retain(|(_, at)| now - at < 6.0);
        let (y0, n) = if self.open { (40.0, 1) } else { (190.0, 2) };
        for (i, (text, at)) in self.notes.iter().rev().take(n).enumerate() {
            ui.toast(pos2(size.x * 0.5, y0 + i as f32 * 34.0), text, now - at);
        }
        self.last_t = now;
        out
    }

    fn screen(
        &mut self,
        ui: &SkinUi,
        v: &BarView,
        now: f32,
        out: &mut Vec<Intent>,
    ) {
        let size = ui.size();
        let lay = Layout::new(size);
        let dt = (now - self.last_t).clamp(0.0, 0.1);
        let age = now - self.opened_at;
        let fade = ease_out(age / 0.35);
        let full = Rect::from_min_size(Pos2::ZERO, size);
        let win = ui.window(Window::bare("action-bars", full).no_close_button());
        let bw = size.x.max(size.y * 16.0 / 9.0);
        let back = Rect::from_center_size(full.center(), vec2(bw, bw * 9.0 / 16.0));
        ui.picture(back, "img/augments/backdrop.webp", fade);
        ui.vignette(0.9);

        // The bars shown here: the host's, unless an edit of ours is on its way.
        if self.draft.as_ref().is_some_and(|d| d == v.bars) {
            self.draft = None;
        }
        let bars = self.draft.clone().unwrap_or_else(|| v.bars.clone());
        if self.at_open.is_none() {
            self.at_open = Some(v.bars.clone());
        }
        let locked = v.fighting;
        let pointer = ui.pointer();
        let icon_of = |id: &str| {
            v.abilities
                .iter()
                .position(|a| a.id == id)
                .and_then(|i| v.icons.get(i).cloned().flatten())
        };

        let list_items = self.pages(ui, &lay, v);
        // Title (with the key that opens it) and what to do.
        ui.label_faded(
            pos2(60.0, 52.0),
            Align2::LEFT_CENTER,
            &format!("Action Bars ({})", v.key),
            "title",
            fade,
        );
        let line = if locked {
            "Your bars are locked while you are fighting".to_string()
        } else if self.pastimes {
            "Pick a pastime to use it here or drag it to a slot".to_string()
        } else if self.picked.is_some() {
            "Now click a slot for it (or drag it there)".to_string()
        } else {
            "Two bars of eight: drag an ability onto a slot".to_string()
        };
        ui.label_colored(
            pos2(62.0, 92.0),
            Align2::LEFT_CENTER,
            &line,
            "heading",
            ui.skin().color(if locked { "bad" } else { "gold" }),
        );

        let mut hovered: Option<String> = None;
        let mut new_bars = bars.clone();
        let mut changed = false;

        // The spellbook: every ability, where it sits, scrolled by the wheel.
        let visible = ((lay.list_bottom - lay.list_top) / lay.row_h)
            .floor()
            .max(1.0);
        let max_scroll = (list_items.len() as f32 - visible).max(0.0);
        let list = Rect::from_min_max(pos2(0.0, lay.list_top), pos2(420.0, lay.list_bottom));
        let wheel = ui.wheel_rect("bars-list", list).wheel.y;
        if wheel.abs() > 0.0 {
            self.scroll = (self.scroll - wheel / 60.0).clamp(0.0, max_scroll);
        }
        self.scroll = self.scroll.clamp(0.0, max_scroll);
        self.scroll_shown += (self.scroll - self.scroll_shown) * (1.0 - (-dt * 12.0).exp());
        for (i, index) in list_items.into_iter().enumerate() {
            let a = &v.abilities[index];
            let y = lay.list_top + lay.row_h * 0.5 + (i as f32 - self.scroll_shown) * lay.row_h;
            if y < lay.list_top + 10.0 || y > lay.list_bottom - 10.0 {
                continue;
            }
            let k = ease_out((age - 0.04 * i as f32) / 0.3);
            if k <= 0.0 {
                continue;
            }
            let at = pos2(lay.list_x - 40.0 * (1.0 - k), y);
            let icon = v.icons.get(index).cloned().flatten();
            let glyph = icon
                .as_deref()
                .map_or(Glyph::Text(&a.name[..1]), Glyph::Image);
            let lifted =
                self.dragging && matches!(&self.press, Some((From::List(id), _)) if id == &a.id);
            let picked = self.picked.as_deref() == Some(a.id.as_str());
            let hit = ui.medallion(
                ("bars-ab", a.id.as_str()),
                at,
                32.0,
                glyph,
                "",
                picked,
                !lifted,
            );
            ui.label_faded(
                at + vec2(50.0, -10.0),
                Align2::LEFT_CENTER,
                &a.name,
                "body",
                k,
            );
            let (place, col) = match bars.find(&a.id) {
                Some((b, s)) => (
                    format!(
                        "Bar {} · slot {}",
                        numeral(b),
                        v.slot_keys.get(s).copied().unwrap_or("")
                    ),
                    ui.skin().color("gold"),
                ),
                None => ("Not on a bar".to_string(), ui.skin().color("moon")),
            };
            ui.label_colored(
                at + vec2(50.0, 13.0),
                Align2::LEFT_CENTER,
                &place,
                "small",
                col.gamma_multiply(k),
            );
            if hit.secondary_clicked {
                self.ask = Some(a.id.clone());
            }
            if hit.hovered {
                hovered = Some(a.id.clone());
            }
            if !locked && self.press.is_none() {
                if hit.drag_started {
                    self.press = Some((From::List(a.id.clone()), pointer.unwrap_or(at)));
                    self.dragging = true;
                } else if hit.clicked {
                    // A click: pick it (again: put it down); the next click
                    // on a socket places it.
                    self.picked = if picked { None } else { Some(a.id.clone()) };
                }
            }
        }
        if self.scroll_shown > 0.05 {
            ui.label_faded(
                pos2(lay.list_x + 60.0, lay.list_top - 6.0),
                Align2::CENTER_CENTER,
                "more above",
                "small",
                0.7,
            );
        }
        if self.scroll_shown < max_scroll - 0.05 {
            ui.label_faded(
                pos2(lay.list_x + 60.0, lay.list_bottom + 6.0),
                Align2::CENTER_CENTER,
                "more below",
                "small",
                0.7,
            );
        }

        // Bar I and Bar II on plaques over the arc.
        for b in 0..BARS {
            let r = lay.plaque(b);
            let kind = if b == self.edit_bar {
                ButtonKind::Primary
            } else {
                ButtonKind::Normal
            };
            if ui
                .button(
                    ("bars-plaque", b),
                    r,
                    &format!("Bar {}", numeral(b)),
                    kind,
                    true,
                )
                .clicked
            {
                self.edit_bar = b;
                self.picked = None;
            }
        }

        // The arc of eight sockets of the bar being arranged.
        let bar = self.edit_bar;
        let drop_at = |p: Option<Pos2>| -> Option<usize> {
            let p = p?;
            (0..SLOTS)
                .map(|i| (i, lay.socket(i).distance(p)))
                .filter(|(_, d)| *d < SOCKET_R)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i)
        };
        let target = if self.dragging || self.demo_drag.is_some() {
            let p = match &self.demo_drag {
                Some((_, a, b, t0)) => Some(*a + (*b - *a) * ease_out((now - t0) / 0.9)),
                None => pointer,
            };
            drop_at(p)
        } else {
            None
        };
        ui.label_faded(
            lay.arc_c - vec2(0.0, lay.arc_r + 72.0),
            Align2::CENTER_CENTER,
            "Drag a slot off the arc to empty it · right-click an ability for all about it",
            "small",
            0.6 * fade,
        );
        // The sockets are the game's own ability arc, drawn the same way: what
        // is arranged here is what the bar looks like while playing.
        let shown: Vec<(Option<String>, Option<String>)> = (0..SLOTS)
            .map(|i| {
                let lifted = self.dragging
                    && matches!(&self.press, Some((From::Socket(b, s), _)) if *b == bar && *s == i);
                let id = bars.get(bar, i).filter(|_| !lifted).map(str::to_string);
                let icon = id.as_deref().and_then(icon_of);
                (id, icon)
            })
            .collect();
        let slots: Vec<AbilitySlot> = shown
            .iter()
            .enumerate()
            .map(|(i, (id, icon))| AbilitySlot {
                image: icon.as_deref(),
                key: v.slot_keys.get(i).copied().unwrap_or(""),
                cooldown_left: 0.0,
                cooldown_total: 0.1,
                usable: id.is_some() && !locked,
                pressed: false,
                active: target == Some(i),
            })
            .collect();
        let arc = ui.hotbar(
            ("bars-arc", bar),
            &Hotbar {
                center: lay.arc_c,
                radius: lay.arc_r,
                spread_deg: lay.step * (SLOTS as f32 - 1.0) * 0.5,
                slots: &slots,
                gcd: 0.0,
                cast: None,
            },
        );
        // Pointing, pressing and right-clicking the sockets (by where they are,
        // so a drag from the list still finds them).
        let over = drop_at(pointer);
        if let Some(i) = over {
            if let Some(id) = bars.get(bar, i) {
                hovered = Some(id.to_string());
            }
        }
        // Clicks, right-clicks and drags on the sockets themselves (the arc
        // reports them only when it is on top under the pointer).
        if let Some(id) = arc.secondary_clicked.and_then(|i| bars.get(bar, i)) {
            self.ask = Some(id.to_string());
        }
        if !locked {
            if let Some(i) = arc.clicked.filter(|_| self.press.is_none()) {
                if let Some(p) = self.picked.take() {
                    // An ability picked by a click goes where the next click lands.
                    new_bars.place(&p, bar, i);
                    changed = true;
                }
            }
            if let Some(i) = arc.drag_started.filter(|_| self.press.is_none()) {
                if bars.get(bar, i).is_some() {
                    self.press = Some((From::Socket(bar, i), pointer.unwrap_or(lay.socket(i))));
                    self.dragging = true;
                }
            }
        }

        // Drags: drop on a socket, or off the arc.
        let drag_id = match &self.press {
            Some((From::List(id), _)) => Some(id.clone()),
            Some((From::Socket(b, s), _)) => bars.get(*b, *s).map(str::to_string),
            None => None,
        };
        if self.dragging {
            if let (Some(id), Some(p)) = (&drag_id, pointer) {
                hovered = Some(id.clone());
                let icon = icon_of(id);
                let glyph = icon.as_deref().map_or(Glyph::Text(&id[..1]), Glyph::Image);
                ui.medallion("bars-drag", p, 36.0, glyph, "", true, true);
            }
        }
        if ui.released_anywhere() {
            if let Some((src, _)) = self.press.take() {
                if self.dragging {
                    match (src, arc.released.or(drop_at(pointer))) {
                        (From::List(id), Some(i)) => {
                            new_bars.place(&id, bar, i);
                            changed = true;
                        }
                        (From::Socket(b, s), Some(i)) => {
                            new_bars.swap((b, s), (bar, i));
                            changed = true;
                        }
                        (From::Socket(b, s), None) => {
                            new_bars.clear(b, s);
                            changed = true;
                        }
                        (From::List(_), None) => {}
                    }
                }
            }
            self.dragging = false;
        }
        if let Some((id, a, b, t0)) = &self.demo_drag {
            let p = *a + (*b - *a) * ease_out((now - t0) / 0.9);
            hovered = Some(id.clone());
            let icon = icon_of(id);
            let glyph = icon.as_deref().map_or(Glyph::Text(&id[..1]), Glyph::Image);
            ui.medallion("bars-demo-drag", p, 36.0, glyph, "", true, true);
        }

        // The card: the ability under the pointer (or the one picked).
        let shown = hovered.or_else(|| self.picked.clone());
        self.card(ui, &lay, v, &bars, shown.as_deref());

        if let Some(intent) = self.perform(ui, &lay, v) {
            out.push(intent);
            self.open = false;
        }
        changed |= self.history(ui, &lay, locked, &bars, &mut new_bars);
        let close = ui.round_button(
            "bars-close",
            pos2(lay.w - 50.0, 52.0),
            20.0,
            Glyph::Close,
            "",
        );
        if close.clicked || win.closed {
            self.open = false;
        }

        if changed && !locked && new_bars != bars {
            out.push(Intent::SetBars(Box::new(new_bars.clone())));
            self.draft = Some(new_bars);
        }
    }

    fn history(&self, ui: &SkinUi, lay: &Layout, locked: bool, bars: &ActionBars, new_bars: &mut ActionBars) -> bool {
        let bar = self.edit_bar;
        let mut changed = false;
        // Undo (back to the bars as they were when the window opened) and Empty bar.
        let by = lay.list_bottom - 4.0;
        let undo = Rect::from_center_size(pos2(lay.arc_c.x - 100.0, by), vec2(180.0, 44.0));
        let can_undo = !locked && self.at_open.as_ref().is_some_and(|o| o != bars);
        if ui
            .button("bars-undo", undo, "Undo", ButtonKind::Normal, can_undo)
            .clicked
        {
            if let Some(o) = &self.at_open {
                *new_bars = o.clone();
                changed = true;
            }
        }
        let empty = Rect::from_center_size(pos2(lay.arc_c.x + 100.0, by), vec2(180.0, 44.0));
        let has_any = (0..SLOTS).any(|i| bars.get(bar, i).is_some());
        if ui
            .button(
                "bars-empty",
                empty,
                &format!("Empty bar {}", numeral(bar)),
                ButtonKind::Danger,
                !locked && has_any,
            )
            .clicked
        {
            for i in 0..SLOTS {
                new_bars.clear(bar, i);
            }
            changed = true;
        }
        changed
    }

    /// Keep the original indices so filtering never puts the wrong picture on a spell.
    fn pages(&mut self, ui: &SkinUi, lay: &Layout, v: &BarView) -> Vec<usize> {
        let count = v.abilities.iter().filter(|a| a.pastime()).count();
        if count == 0 {
            self.pastimes = false;
        } else {
            for (show, label) in [(false, "Abilities".to_string()), (true, format!("Pastimes ({count})"))] {
                let x = lay.arc_c.x + if show { 95.0 } else { -95.0 };
                let rect = Rect::from_center_size(pos2(x, 176.0), vec2(175.0, 44.0));
                let kind = if self.pastimes == show { ButtonKind::Primary } else { ButtonKind::Normal };
                if ui.button(("bars-page", show), rect, &label, kind, true).clicked && show != self.pastimes {
                    self.pastimes = show;
                    self.picked = None;
                    self.scroll = 0.0;
                    self.scroll_shown = 0.0;
                }
            }
        }
        v.abilities.iter().enumerate()
            .filter_map(|(i, a)| (a.pastime() == self.pastimes).then_some(i)).collect()
    }

    fn perform(&self, ui: &SkinUi, lay: &Layout, v: &BarView) -> Option<Intent> {
        if !self.pastimes {
            return None;
        }
        let id = self.picked.as_ref()?;
        let a = v.abilities.iter().find(|a| a.pastime() && &a.id == id)?;
        let at = lay.arc_c.x;
        ui.label(pos2(at, 290.0), Align2::CENTER_CENTER, &a.name, "heading");
        ui.label(pos2(at, 330.0), Align2::CENTER_CENTER, "One pastime at a time", "quiet");
        let rect = Rect::from_center_size(pos2(at, 405.0), vec2(240.0, 50.0));
        ui.button("bars-perform", rect, "Perform / stop", ButtonKind::Primary, !v.fighting)
            .clicked.then(|| Intent::UseAbility(id.clone()))
    }

    /// The card on the right: the ability under the pointer, or a short help.
    fn card(
        &self,
        ui: &SkinUi,
        lay: &Layout,
        v: &BarView,
        bars: &ActionBars,
        shown: Option<&str>,
    ) {
        let r = lay.card;
        ui.titled_panel(r, "");
        let x = r.min.x + 30.0;
        let w = r.width() - 60.0;
        let cx = r.center().x;
        let Some((i, a)) =
            shown.and_then(|id| v.abilities.iter().enumerate().find(|(_, a)| a.id == id))
        else {
            ui.label(
                pos2(cx, r.min.y + 40.0),
                Align2::CENTER_CENTER,
                "Your bars",
                "heading",
            );
            let mut y = r.min.y + 80.0;
            for b in 0..BARS {
                let n = (0..SLOTS).filter(|&s| bars.get(b, s).is_some()).count();
                let t = format!("Bar {}: {n} of {SLOTS} slots filled", numeral(b));
                y += ui.paragraph(pos2(x, y), w, &t, "body") + 8.0;
            }
            y += 10.0;
            for line in off_the_bars(v.abilities, bars) {
                y += ui.paragraph(pos2(x, y), w, &line, "quiet") + 12.0;
            }
            ui.paragraph(
                pos2(x, y),
                w,
                "Only one bar shows at a time: switch with the plaque beside the bar, or its key (Settings, Controls). Bars can be changed only out of a fight.",
                "quiet",
            );
            return;
        };
        if let Some(p) = v.icons.get(i).cloned().flatten() {
            ui.medallion(
                ("bars-card", a.id.as_str()),
                pos2(cx, r.min.y + 80.0),
                52.0,
                Glyph::Image(&p),
                "",
                true,
                true,
            );
        }
        let mut y = r.min.y + 160.0;
        ui.label(pos2(cx, y), Align2::CENTER_CENTER, &a.name, "heading");
        y += 30.0;
        ui.label_colored(
            pos2(cx, y),
            Align2::CENTER_CENTER,
            &crate::augment_ui::price_line(v.rules, a, v.level),
            "small",
            ui.skin().color("gold"),
        );
        y += 26.0;
        let mut facts = vec![match a.target {
            solvane_rules::data::TargetKind::Enemy => "on a foe".to_string(),
            solvane_rules::data::TargetKind::Ally if a.pet_first => {
                "on a friend, your pet or yourself".to_string()
            }
            solvane_rules::data::TargetKind::Ally => "on a friend or yourself".to_string(),
            solvane_rules::data::TargetKind::Caster => "on yourself".to_string(),
        }];
        if a.cooldown > 0.0 {
            facts.push(format!("{:.0} s cooldown", a.cooldown));
        }
        if a.range > 6.0 {
            facts.push(format!("{:.0} m", a.range));
        }
        if a.level > 0 {
            facts.push(format!("learned at level {}", a.level));
        }
        ui.label(
            pos2(cx, y),
            Align2::CENTER_CENTER,
            &facts.join(" · "),
            "quiet",
        );
        y += 34.0;
        let place = match bars.find(&a.id) {
            Some((b, s)) => format!(
                "On bar {}, slot {} (key {})",
                numeral(b),
                s + 1,
                v.slot_keys.get(s).copied().unwrap_or("")
            ),
            None if a.pastime() => "Pick to perform. Use again to stop.".to_string(),
            None => "Not on a bar: drag it onto a slot.".to_string(),
        };
        ui.paragraph(pos2(x, y), w, &place, "quiet");
    }
}
