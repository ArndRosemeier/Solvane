//! The trading window between two players (co-op), on the same skin and in
//! the same three panes as a vendor's: the other player and what they lay
//! on the table on the left, the player's own offer and coin in the middle,
//! their bags on the right.
//!
//! Click a thing in the bags (or drag it onto the middle) to lay it on the
//! table; click it on the table to take it back. Coin is typed in gold,
//! silver and copper. Both press Accept; any change takes both back, so
//! each sees the last word before the swap. While the other has not
//! answered, a small card waits at the top of the screen instead.
//!
//! Draws from [`ExchangeView`]; answers with intents, never edits anything.

use super::{coins_left, first_name, rgb32, TradeUi, CELL_KEY};
use crate::host::{Event, ExchangeOp};
use crate::intent::{Intent, PlayerId};
use crate::item_view::{rarity_rgb, Card, ExchangeView, OfferView};
use crate::view::Tone;
use engine::egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Vec2};
use engine::prelude::*;
use engine::ui_skin::{ButtonKind, Window};

/// Things on one side of the table (host_exchange.rs `OFFER_MAX`).
const SLOTS: usize = crate::host::exchange::OFFER_MAX;

fn x(op: ExchangeOp) -> Intent {
    Intent::Exchange(op)
}

/// Copper from the three coin fields; `None` while one does not read as a number.
fn coin_of(text: &[String; 3]) -> Option<u64> {
    let mut total = 0u64;
    for (t, k) in text.iter().zip([10_000u64, 100, 1]) {
        let t = t.trim();
        if !t.is_empty() {
            total = total.checked_add(t.parse::<u64>().ok()?.checked_mul(k)?)?;
        }
    }
    Some(total)
}

fn coin_text(copper: u64) -> [String; 3] {
    let show = |n: u64| if n == 0 { String::new() } else { n.to_string() };
    [
        show(copper / 10_000),
        show(copper / 100 % 100),
        show(copper % 100),
    ]
}

/// A line for the game log about an exchange, for `me` (`name` gives a
/// player's name).
pub fn exchange_line(
    ev: &Event,
    me: PlayerId,
    name: impl Fn(PlayerId) -> String,
) -> Option<(String, Tone)> {
    match ev {
        Event::ExchangeAsked { from, to } if *to == me => {
            Some((format!("{} would like to trade", name(*from)), Tone::Reward))
        }
        Event::ExchangeAsked { from, to } if *from == me => {
            Some((format!("You ask {} to trade", name(*to)), Tone::Quiet))
        }
        Event::Exchanged { players, gave } if players.contains(&me) => {
            let mine = usize::from(players[1] == me);
            Some((
                format!(
                    "Traded with {}: you gave {}, you got {}",
                    name(players[1 - mine]),
                    gave[mine],
                    gave[1 - mine]
                ),
                Tone::Reward,
            ))
        }
        Event::ExchangeEnded { players, why } if players.contains(&me) => {
            Some((why.message().to_string(), Tone::Quiet))
        }
        _ => None,
    }
}

/// Where the question "trade?" hangs: under the target frame.
pub(crate) fn ask_place(screen: Vec2) -> Rect {
    Rect::from_center_size(pos2(screen.x * 0.5, 364.0), vec2(460.0, 150.0))
}

impl TradeUi {
    /// The exchange key: with a player in reach (`near`) and no trade
    /// under way, ask them. Returns the intent and true when the key was taken.
    pub fn exchange_keys(
        &mut self,
        input: &Input,
        ctx: &engine::egui::Context,
        near: Option<PlayerId>,
        busy: bool,
        talk: Key,
    ) -> Option<Intent> {
        self.key = crate::top_bar::key_name(talk);
        let with = near?;
        (!busy && input.pressed(talk) && !ctx.wants_keyboard_input())
            .then(|| x(ExchangeOp::Ask { with }))
    }

    /// The hint over a player in reach.
    pub fn exchange_hint(&self, frame: &Frame, name: &str) {
        self.hint(frame, name);
    }

    /// Notes over the exchange window ("Bo changed their offer").
    pub fn on_exchange_event(&mut self, ev: &Event, me: PlayerId, now: f32) {
        match ev {
            Event::TradeRefused { who, why } if *who == me && self.open.is_none() => {
                self.note(why.clone(), "bad", now)
            }
            Event::ExchangeOpened { players } if players.contains(&me) => {
                self.coin_text = Default::default();
                self.note("The table is open", "good", now);
            }
            _ => {}
        }
    }

    /// Draws the exchange `v` (the waiting card, or the open window);
    /// returns the intents asked for.
    pub fn draw_exchange(&mut self, frame: &Frame, v: &ExchangeView) -> Vec<Intent> {
        let mut out = vec![];
        let now = frame.time;
        if !v.open {
            self.asking_card(frame, v, &mut out);
            return out;
        }
        let mine_icons: Vec<Option<String>> =
            v.mine.things.iter().map(|c| self.icons.of(&c.icon)).collect();
        let theirs_icons: Vec<Option<String>> =
            v.theirs.things.iter().map(|c| self.icons.of(&c.icon)).collect();
        let cell_icons: Vec<Option<String>> = (v.cells.iter())
            .map(|c| c.card.as_ref().and_then(|c| self.icons.of(&c.icon)))
            .collect();
        let portrait = match &v.people {
            Some(p) => format!("img/portraits/people/{p}.webp"),
            None => "img/portraits/player/actors-player.webp".into(),
        };
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, now).design_height(900.0);
        let size = ui.size();
        let pointer = ui.pointer();
        // Escape or the close button call the trade off.
        let win = ui.window(
            Window::bare("exchange", Rect::from_min_size(Pos2::ZERO, size)).no_close_button(),
        );
        if win.closed {
            out.push(x(ExchangeOp::Cancel));
            return out;
        }
        ui.dim(0.72);
        ui.vignette(0.9);

        let total = 1520.0_f32.min(size.x - 60.0);
        let x0 = (size.x - total) * 0.5;
        let left = Rect::from_min_size(pos2(x0, 96.0), vec2(420.0, 690.0));
        let mid = Rect::from_min_size(pos2(left.max.x + 24.0, 96.0), vec2(540.0, 690.0));
        let right = Rect::from_min_size(
            pos2(mid.max.x + 24.0, 96.0),
            vec2((x0 + total - mid.max.x - 24.0).max(420.0), 690.0),
        );
        let mut tip: Option<(Card, Pos2, Vec<(String, &'static str)>)> = None;

        // Theirs: who, and what they lay down.
        ui.glass_panel(left, [8.0, 40.0, 8.0, 8.0]);
        ui.medallion(
            ("exchange-them", v.other.0),
            pos2(left.min.x + 70.0, left.min.y + 70.0),
            46.0,
            Glyph::Image(&portrait),
            "",
            true,
            v.theirs.accepted,
        );
        ui.label(
            pos2(left.min.x + 132.0, left.min.y + 46.0),
            Align2::LEFT_TOP,
            &v.name,
            "title",
        );
        ui.label(
            pos2(left.min.x + 132.0, left.min.y + 82.0),
            Align2::LEFT_TOP,
            &v.subtitle,
            "quiet",
        );
        let them = first_name(&v.name).to_string();
        self.offer_rows(
            &ui,
            ("theirs", 0),
            Rect::from_min_max(pos2(left.min.x, left.min.y + 136.0), left.max),
            &format!("{them} offers"),
            &v.theirs,
            &theirs_icons,
            None,
            &mut tip,
        );

        // Mine: what I lay down, and my coin.
        ui.titled_panel(mid, "Your Offer");
        let mut take_back = None;
        self.offer_rows(
            &ui,
            ("mine", 1),
            Rect::from_min_max(
                pos2(mid.min.x, mid.min.y + 40.0),
                pos2(mid.max.x, mid.max.y - 150.0),
            ),
            "Click a thing to take it back",
            &v.mine,
            &mine_icons,
            Some(&mut take_back),
            &mut tip,
        );
        if let Some(i) = take_back {
            out.push(x(ExchangeOp::Remove { index: i as u32 }));
        }
        self.coin_fields(&ui, v, mid, &mut out);
        self.accept_row(&ui, v, mid, &them, &mut out);

        // My bags.
        let dragged = self.offer_bags(&ui, v, right, &cell_icons, &mut tip, &mut out);
        if let (Some(n), true, Some(p)) = (dragged, ui.released_anywhere(), pointer) {
            if mid.contains(p) {
                if let Some(c) = v.cells.get(n).filter(|c| c.tradable && c.offered.is_none()) {
                    out.push(x(ExchangeOp::Put {
                        from: c.at,
                        count: c.card.as_ref().map_or(1, |c| c.count),
                    }));
                }
            }
        }

        // The purse.
        let purse = Rect::from_min_max(pos2(x0, 800.0), pos2(x0 + total, 856.0));
        ui.glass_panel(purse, [8.0; 4]);
        let t = ui.label(
            pos2(purse.min.x + 24.0, purse.center().y),
            Align2::LEFT_CENTER,
            "Purse",
            "heading",
        );
        coins_left(&ui, pos2(t.max.x + 18.0, purse.center().y), v.coin, "value");
        ui.label(
            pos2(purse.max.x - 24.0, purse.center().y),
            Align2::RIGHT_CENTER,
            "Nothing changes hands until both accept",
            "quiet",
        );

        if let Some((c, at, extra)) = tip {
            let mut lines: Vec<(&str, &str)> =
                c.lines.iter().map(|(t, s)| (t.as_str(), *s)).collect();
            lines.extend(extra.iter().map(|(t, s)| (t.as_str(), *s)));
            let at = pos2(at.x.min(size.x - 320.0).max(10.0), at.y.min(size.y - 300.0));
            ui.tooltip(
                ("exchange-tip", c.id.0, c.name.as_str()),
                at,
                &Tooltip {
                    title: &c.name,
                    title_color: c.rarity.map(|r| rgb32(rarity_rgb(r))),
                    lines: &lines,
                    width: 290.0,
                },
            );
        }
        self.notes.retain(|(_, _, at)| now - at < 3.0);
        for (i, (text, _, at)) in self.notes.iter().rev().take(3).enumerate() {
            ui.toast(pos2(mid.center().x, 70.0 + i as f32 * 34.0), text, now - at);
        }
        if ui
            .round_button(
                "exchange-close",
                pos2(x0 + total - 4.0, 70.0),
                20.0,
                Glyph::Close,
                "",
            )
            .clicked
        {
            out.push(x(ExchangeOp::Cancel));
        }
        out
    }

    /// Before the table opens: "Bo would like to trade" with an answer, or
    /// "Waiting for Bo" with a way to call it off.
    fn asking_card(&mut self, frame: &Frame, v: &ExchangeView, out: &mut Vec<Intent>) {
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, frame.time).design_height(900.0);
        let size = ui.size();
        let r = ask_place(size);
        // Escape calls it off, like the card's own answer.
        if ui
            .window(Window::glass("exchange-ask", r, [8.0; 4]).no_close_button())
            .closed
        {
            out.push(x(ExchangeOp::Cancel));
            return;
        }
        let them = first_name(&v.name);
        let line = if v.asked {
            format!("Waiting for {them} to answer")
        } else {
            format!("{} would like to trade", v.name)
        };
        ui.label(
            pos2(r.center().x, r.min.y + 26.0),
            Align2::CENTER_TOP,
            &line,
            "heading",
        );
        ui.label(
            pos2(r.center().x, r.min.y + 58.0),
            Align2::CENTER_TOP,
            &v.subtitle,
            "quiet",
        );
        let y = r.max.y - 44.0;
        if v.asked {
            let b = Rect::from_center_size(pos2(r.center().x, y), vec2(200.0, 40.0));
            if ui
                .button("exchange-unask", b, "Call it off", ButtonKind::Normal, true)
                .clicked
            {
                out.push(x(ExchangeOp::Cancel));
            }
        } else {
            let yes = Rect::from_center_size(pos2(r.center().x - 105.0, y), vec2(190.0, 40.0));
            let no = Rect::from_center_size(pos2(r.center().x + 105.0, y), vec2(190.0, 40.0));
            if ui
                .button("exchange-yes", yes, "Trade", ButtonKind::Primary, true)
                .clicked
            {
                out.push(x(ExchangeOp::Answer { accept: true }));
            }
            if ui
                .button("exchange-no", no, "Not now", ButtonKind::Normal, true)
                .clicked
            {
                out.push(x(ExchangeOp::Answer { accept: false }));
            }
        }
    }

    /// One side's things as ledger rows in `r`, its coin under them.
    /// `take_back` makes the rows clickable (the player's own side).
    #[allow(clippy::too_many_arguments)]
    fn offer_rows(
        &self,
        ui: &SkinUi,
        id: (&str, u8),
        r: Rect,
        heading: &str,
        o: &OfferView,
        icons: &[Option<String>],
        mut take_back: Option<&mut Option<usize>>,
        tip: &mut Option<(Card, Pos2, Vec<(String, &'static str)>)>,
    ) {
        let heading = format!("{heading} · {} of {SLOTS} places", o.things.len());
        ui.label(
            pos2(r.center().x, r.min.y + 18.0),
            Align2::CENTER_TOP,
            &heading,
            "quiet",
        );
        let row_h = 50.0;
        let top = r.min.y + 50.0;
        for i in 0..SLOTS {
            let rect = Rect::from_min_size(
                pos2(r.min.x + 18.0, top + i as f32 * (row_h + 5.0)),
                vec2(r.width() - 36.0, row_h),
            );
            let Some(c) = o.things.get(i) else {
                if i == 0 {
                    ui.paragraph(
                        rect.min + vec2(8.0, 12.0),
                        rect.width() - 16.0,
                        "Nothing on the table yet",
                        "quiet",
                    );
                }
                break;
            };
            let hit = ui.card((id.0, "row", i), rect, false);
            let cell = Rect::from_min_size(rect.min + vec2(5.0, 5.0), vec2(40.0, 40.0));
            ui.item_cell(
                (id.0, "icon", i),
                u64::MAX - 1000 - id.1 as u64 * 50 - i as u64,
                cell,
                &SlotView {
                    image: icons.get(i).and_then(|x| x.as_deref()),
                    label: "",
                    count: c.count,
                    rarity: c.rarity.map(|r| rgb32(rarity_rgb(r))),
                    accepts: false,
                },
            );
            let colour = c.rarity.map_or(Color32::from_rgb(0xD8, 0xD4, 0xCC), |r| {
                rgb32(rarity_rgb(r))
            });
            ui.label_colored(
                pos2(cell.max.x + 12.0, rect.min.y + 6.0),
                Align2::LEFT_TOP,
                &c.name,
                "body",
                colour,
            );
            let head = c.lines.first().map_or("", |l| l.0.as_str());
            ui.label(
                pos2(cell.max.x + 12.0, rect.min.y + 29.0),
                Align2::LEFT_TOP,
                head,
                "quiet",
            );
            if hit.hovered {
                let extra = if take_back.is_some() {
                    vec![("Click to take it back".to_string(), "quiet")]
                } else {
                    vec![]
                };
                *tip = Some((c.clone(), rect.right_top() + vec2(14.0, 0.0), extra));
            }
            if hit.clicked {
                if let Some(t) = take_back.as_deref_mut() {
                    *t = Some(i);
                }
            }
        }
        if take_back.is_none() {
            // Their coin and whether they have accepted, under their rows.
            let y = top + SLOTS as f32 * (row_h + 5.0) + 16.0;
            let t = ui.label(
                pos2(r.min.x + 26.0, y),
                Align2::LEFT_CENTER,
                "Coin",
                "heading",
            );
            coins_left(ui, pos2(t.max.x + 16.0, y), o.coin, "value");
            let (line, style) = if o.accepted {
                ("Has accepted", "good")
            } else {
                ("Has not accepted", "quiet")
            };
            ui.label(pos2(r.max.x - 26.0, y), Align2::RIGHT_CENTER, line, style);
        }
    }

    /// Coin to give, typed in gold, silver and copper.
    fn coin_fields(&mut self, ui: &SkinUi, v: &ExchangeView, mid: Rect, out: &mut Vec<Intent>) {
        let y = mid.max.y - 128.0;
        let t = ui.label(
            pos2(mid.min.x + 26.0, y + 19.0),
            Align2::LEFT_CENTER,
            "Coin",
            "heading",
        );
        let mut x0 = t.max.x + 18.0;
        let mut focused = false;
        let mut changed = false;
        for (k, coin) in ["gold", "silver", "copper"].into_iter().enumerate() {
            let f = Rect::from_min_size(pos2(x0, y), vec2(92.0, 38.0));
            let hit = ui.text_field(("exchange-coin", k), f, &mut self.coin_text[k], "0", 6);
            focused |= hit.focused;
            changed |= hit.changed;
            ui.picture(
                Rect::from_min_size(pos2(f.max.x + 6.0, y + 9.0), vec2(20.0, 20.0)),
                &format!("icons/coin/{coin}.webp"),
                1.0,
            );
            x0 = f.max.x + 40.0;
        }
        if changed {
            if let Some(c) = coin_of(&self.coin_text) {
                if c != v.mine.coin {
                    out.push(x(ExchangeOp::Coin(c)));
                }
            }
        }
        if !focused {
            // The host's word: more than the purse holds is cut to it.
            self.coin_text = coin_text(v.mine.coin);
        }
        if coin_of(&self.coin_text).is_some_and(|c| c > v.coin) {
            ui.label(
                pos2(mid.max.x - 26.0, y + 19.0),
                Align2::RIGHT_CENTER,
                "More than you have",
                "bad",
            );
        }
    }

    /// Accept (or take it back) and call it off.
    fn accept_row(
        &mut self,
        ui: &SkinUi,
        v: &ExchangeView,
        mid: Rect,
        them: &str,
        out: &mut Vec<Intent>,
    ) {
        let y = mid.max.y - 44.0;
        let accept = Rect::from_min_size(pos2(mid.min.x + 24.0, y - 23.0), vec2(300.0, 46.0));
        let off = Rect::from_min_size(
            pos2(accept.max.x + 14.0, y - 23.0),
            vec2(mid.max.x - 24.0 - accept.max.x - 14.0, 46.0),
        );
        let empty = v.mine.things.is_empty()
            && v.mine.coin == 0
            && v.theirs.things.is_empty()
            && v.theirs.coin == 0;
        let (label, kind) = if v.mine.accepted {
            ("Take back acceptance".to_string(), ButtonKind::Normal)
        } else if v.theirs.accepted {
            ("Accept trade".to_string(), ButtonKind::Primary)
        } else {
            ("Accept trade".to_string(), ButtonKind::Primary)
        };
        if ui
            .button("exchange-accept", accept, &label, kind, !empty)
            .clicked
        {
            out.push(x(ExchangeOp::Accept(!v.mine.accepted)));
        }
        if ui
            .button("exchange-off", off, "Call it off", ButtonKind::Normal, true)
            .clicked
        {
            out.push(x(ExchangeOp::Cancel));
        }
        let (line, colour) = match (v.mine.accepted, v.theirs.accepted) {
            (true, true) => (String::new(), "good"),
            (true, false) => (format!("Waiting for {them} to accept"), "good"),
            (false, true) => (format!("{them} has accepted this table"), "gold"),
            (false, false) => (String::new(), "text_quiet"),
        };
        if !line.is_empty() {
            let at = pos2(mid.center().x, y - 40.0);
            ui.label_colored(at, Align2::CENTER_BOTTOM, &line, "quiet", ui.skin().color(colour));
        }
    }

    /// The bags: click or drag a thing to lay it down. Returns the cell dragged.
    fn offer_bags(
        &mut self,
        ui: &SkinUi,
        v: &ExchangeView,
        r: Rect,
        icons: &[Option<String>],
        tip: &mut Option<(Card, Pos2, Vec<(String, &'static str)>)>,
        out: &mut Vec<Intent>,
    ) -> Option<usize> {
        ui.titled_panel(r, "Your Bags");
        ui.label(
            pos2(r.center().x, r.min.y + 56.0),
            Align2::CENTER_TOP,
            "Click to offer, or drag onto your offer",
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
        let full = v.mine.things.len() >= SLOTS;
        for (n, c) in v.cells.iter().enumerate() {
            let (row, col) = (n / cols, n % cols);
            let rect = Rect::from_min_size(
                pos2(
                    gx + col as f32 * (cell + gap),
                    r.min.y + 92.0 + row as f32 * (cell + gap),
                ),
                vec2(cell, cell),
            );
            let hit = ui.item_cell(
                ("exchange-bag", n),
                CELL_KEY + n as u64,
                rect,
                &SlotView {
                    image: icons[n].as_deref(),
                    label: "",
                    count: c.card.as_ref().map_or(0, |c| c.count),
                    rarity: if c.offered.is_some() {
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
            if c.offered.is_some() {
                ui.label(
                    rect.left_top() + vec2(5.0, 2.0),
                    Align2::LEFT_TOP,
                    "offered",
                    "key",
                );
            } else if card.quest {
                ui.label(
                    rect.left_top() + vec2(5.0, 2.0),
                    Align2::LEFT_TOP,
                    "quest",
                    "key",
                );
            }
            if hit.clicked {
                match c.offered {
                    Some(i) => out.push(x(ExchangeOp::Remove { index: i })),
                    None if c.tradable && !full => out.push(x(ExchangeOp::Put {
                        from: c.at,
                        count: card.count,
                    })),
                    None => {}
                }
            }
            if hit.hovered {
                let extra = match (c.offered, c.tradable) {
                    (Some(_), _) => ("On the table: click to take it back".to_string(), "gold"),
                    (None, false) => ("A quest thing cannot be traded".to_string(), "bad"),
                    (None, true) if full => ("The table is full".to_string(), "bad"),
                    (None, true) => ("Click to offer".to_string(), "quiet"),
                };
                *tip = Some((
                    card.clone(),
                    rect.left_top() + vec2(-310.0, 0.0),
                    vec![extra],
                ));
            }
        }
        dragging
            .filter(|k| *k >= CELL_KEY && *k < CELL_KEY + 10_000)
            .map(|k| (k - CELL_KEY) as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coin_reads_from_gold_silver_and_copper_fields() {
        let t = ["2".to_string(), "".to_string(), "5".to_string()];
        assert_eq!(coin_of(&t), Some(20_005));
        assert_eq!(coin_of(&["x".into(), "".into(), "".into()]), None);
        assert_eq!(coin_text(20_005), ["2".to_string(), "".into(), "5".into()]);
        assert_eq!(coin_of(&coin_text(123_456)), Some(123_456));
    }
}
