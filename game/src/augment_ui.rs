//! The augment book (K): the class's abilities on the left page, the chosen
//! one on the right with the augments on it and those that fit. Hovering an
//! augment shows what it does and the ability's new cast time and cost;
//! "Apply" asks once more with the old and new side by side, then the host
//! takes `respec.refund_s` + `respec.apply_s` out of a fight to make the change
//! (`host_augments.rs`, `systems/AUGMENTS.md`).

use crate::host::Event;
use crate::intent::{Intent, PlayerId};
use engine::egui::{pos2, vec2, Align2, Pos2, Rect};
use engine::prelude::*;
use engine::ui_skin::ButtonKind;
use solvane_rules::augments::{ranks, AugmentDef, Picks};
use solvane_rules::data::{Ability, Cost, Resource};
use solvane_rules::Rules;
use std::path::{Path, PathBuf};

/// A pool's name in words ("mana", "ley charge").
pub fn resource_name(r: Resource) -> &'static str {
    match r {
        Resource::Mana => "mana",
        Resource::Endurance => "endurance",
        Resource::Ki => "ki",
        Resource::Focus => "focus",
        Resource::Zeal => "zeal",
        Resource::Dread => "dread",
        Resource::Momentum => "momentum",
        Resource::Edge => "edge",
        Resource::LeyCharge => "ley charge",
        Resource::Hp => "health",
        Resource::Power => "power",
    }
}

fn cost_text(c: &Cost) -> String {
    let name = resource_name(c.resource);
    match (c.amount > 0.0, c.pct_of_max > 0.0) {
        (true, true) => format!("{:.0} + {:.1}% {name}", c.amount, c.pct_of_max * 100.0),
        (false, true) => format!("{:.1}% {name}", c.pct_of_max * 100.0),
        _ => format!("{:.0} {name}", c.amount),
    }
}

/// "Cast 1.5 s, 8.0% mana" ("Instant" without a cast time, "free" without costs).
pub fn price_line(ab: &Ability) -> String {
    let cast = if ab.cast > 0.0 {
        format!("Cast {:.1} s", ab.cast)
    } else {
        "Instant".to_string()
    };
    let costs: Vec<String> = ab.costs.iter().map(cost_text).collect();
    if costs.is_empty() {
        format!("{cast}, free")
    } else {
        format!("{cast}, {}", costs.join(", "))
    }
}

/// The class abilities a character of `level` has, unaugmented, in level order.
pub fn abilities(rules: &Rules, class: &str, level: u32) -> Vec<Ability> {
    rules.class(class).map_or(vec![], |c| {
        let mut v: Vec<Ability> = c
            .abilities
            .iter()
            .filter(|a| a.level <= level)
            .cloned()
            .collect();
        v.sort_by_key(|a| a.level);
        v
    })
}

/// The ability as it would be with `picks` (cast time and costs priced in).
pub fn with_picks(rules: &Rules, class: &str, ab: &Ability, picks: &[String]) -> Option<Ability> {
    let main = rules
        .class(class)
        .ok()
        .and_then(|c| c.pools.first())
        .map(|p| p.resource);
    rules.augmented(class, ab, picks, main).ok().map(|(a, _)| a)
}

/// The augments of the class's pool that fit `ab`.
pub fn fitting<'r>(rules: &'r Rules, class: &str, ab: &Ability) -> Vec<&'r AugmentDef> {
    let pool = rules.augments.pools.get(class).cloned().unwrap_or_default();
    pool.iter()
        .filter(|id| rules.augment_fits(class, ab, id).is_ok())
        .filter_map(|id| rules.augment(id).ok())
        .collect()
}

/// Points not yet spent, with `ability`'s picks replaced by `draft`.
pub fn points_left(
    rules: &Rules,
    class: &str,
    level: u32,
    picks: &Picks,
    ability: &str,
    draft: &[String],
) -> i64 {
    let have = rules.augment_points(class, level).unwrap_or(0) as i64;
    let spent: usize = picks
        .iter()
        .filter(|(a, _)| a.as_str() != ability)
        .map(|(_, v)| v.len())
        .sum();
    have - spent as i64 - draft.len() as i64
}

/// "Searing II, Hobbling" (or "none").
pub fn picks_text(rules: &Rules, picks: &[String]) -> String {
    let v: Vec<String> = ranks(picks)
        .iter()
        .map(|p| {
            let name = rules
                .augment(&p.augment)
                .map_or(p.augment.clone(), |d| d.name.clone());
            if p.rank > 1 {
                format!("{name} {}", roman(p.rank))
            } else {
                name
            }
        })
        .collect();
    if v.is_empty() {
        "none".to_string()
    } else {
        v.join(", ")
    }
}

fn roman(n: u32) -> &'static str {
    [
        "", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X",
    ]
    .get(n as usize)
    .copied()
    .unwrap_or("+")
}

/// "+0.3 s, +20% cost" or "free".
fn price_of(d: &AugmentDef) -> String {
    if d.price.is_free() {
        return "free".to_string();
    }
    let mut v = vec![];
    if d.price.cast_s > 0.0 {
        v.push(format!("+{:.1} s", d.price.cast_s));
    }
    if d.price.cost_pct > 0.0 {
        v.push(format!("+{:.0}%", d.price.cost_pct * 100.0));
    }
    v.join(" ")
}

/// What the player sees of their own character, for the book.
pub struct BookView<'a> {
    pub class: &'a str,
    pub level: u32,
    pub picks: &'a Picks,
    /// The change under way: ability, seconds left, seconds in all.
    pub busy: Option<(&'a str, f32, f32)>,
    pub fighting: bool,
}

/// The augment screens.
pub struct AugmentUi {
    skin: std::sync::Arc<UiSkin>,
    rules: &'static Rules,
    ui_dir: PathBuf,
    pub open: bool,
    picked: Option<String>,
    /// The picks being edited for `picked`.
    draft: Vec<String>,
    /// Showing the old-and-new page before applying.
    confirm: bool,
    notes: Vec<(String, f32)>,
    /// Steps of `SOLVANE_DEMO=augments` already taken.
    demo_step: u8,
}

impl AugmentUi {
    pub fn new(ui_dir: &Path, rules: &'static Rules) -> EngineResult<AugmentUi> {
        Ok(AugmentUi {
            skin: std::sync::Arc::new(UiSkin::load(ui_dir.join("skin.json"))?),
            rules,
            ui_dir: ui_dir.to_path_buf(),
            open: false,
            picked: None,
            draft: vec![],
            confirm: false,
            notes: vec![],
            demo_step: 0,
        })
    }

    /// `SOLVANE_DEMO=augments`, `t` seconds in: the book opens on `ability`
    /// (2 s), `augment` goes on it (3 s), the old-and-new page (4.5 s), confirmed (6 s).
    pub fn demo(&mut self, t: f32, ability: &str, augment: &str) -> Vec<Intent> {
        let steps = [2.0, 3.0, 4.5, 6.0];
        let mut out = vec![];
        while (self.demo_step as usize) < steps.len() && t >= steps[self.demo_step as usize] {
            match self.demo_step {
                0 => {
                    self.open = true;
                    self.picked = Some(ability.to_string());
                    self.draft.clear();
                }
                1 => self.draft.push(augment.to_string()),
                2 => self.confirm = true,
                _ => {
                    out.push(Intent::Augment {
                        ability: ability.to_string(),
                        picks: self.draft.clone(),
                    });
                    self.confirm = false;
                }
            }
            self.demo_step += 1;
        }
        out
    }

    /// K (as bound in Settings) opens and closes the book, Escape closes it.
    pub fn keys(&mut self, input: &Input, ctx: &engine::egui::Context, book: Key) {
        if input.pressed(book) {
            self.open = !self.open;
            self.confirm = false;
        }
        if self.open && ctx.input(|i| i.key_pressed(engine::egui::Key::Escape)) {
            if self.confirm {
                self.confirm = false;
            } else {
                self.open = false;
            }
        }
    }

    /// Notes for `me`: a level that brings a point, a change started, done or refused.
    pub fn on_event(&mut self, ev: &Event, me: PlayerId, class: &str, now: f32) {
        let name = |id: &str| {
            self.rules
                .class(class)
                .ok()
                .and_then(|c| c.abilities.iter().find(|a| a.id == id))
                .map_or(id.to_string(), |a| a.name.clone())
        };
        let text = match ev {
            Event::LevelUp { who, level, .. } if *who == me => {
                let gives = self
                    .rules
                    .augment_levels(class, *level)
                    .is_ok_and(|v| v.contains(level));
                if !gives {
                    return;
                }
                "A new augment point: open the augment book (K)".to_string()
            }
            Event::AugmentStarted {
                who,
                ability,
                seconds,
            } if *who == me => format!("Changing {}: {seconds:.0} s", name(ability)),
            Event::AugmentsSet { who, ability } if *who == me => {
                format!("{} is changed", name(ability))
            }
            Event::AugmentRefused { who, why } if *who == me => why.clone(),
            _ => return,
        };
        self.notes.push((text, now));
    }

    fn icon(&self, class: &str, ability: &str) -> Option<String> {
        let p = format!("icons/abilities/{class}/{ability}.webp");
        self.ui_dir.join(&p).exists().then_some(p)
    }

    /// Draws the book (when open), the change under way and the notes; returns intents.
    pub fn draw(&mut self, frame: &Frame, v: &BookView) -> Vec<Intent> {
        let mut out = vec![];
        let now = frame.time;
        let skin = self.skin.clone();
        let ui = frame.ui.skin(&skin, now).design_height(900.0);
        let size = ui.size();
        if let Some((ability, left, total)) = v.busy {
            let name = self
                .rules
                .class(v.class)
                .ok()
                .and_then(|c| c.abilities.iter().find(|a| a.id == ability))
                .map_or(ability.to_string(), |a| a.name.clone());
            frame.ui.bar(
                Anchor::Bottom,
                &format!("Changing {name}"),
                (total - left).max(0.0),
                total.max(0.01),
                rgb(196, 160, 90),
            );
        }
        if self.open {
            let click = frame.ui.ctx().input(|i| i.pointer.primary_clicked());
            self.book(&ui, v, click, &mut out);
        }
        self.notes.retain(|(_, at)| now - at < 5.0);
        // Above the book while it is open (the newest only), else below the target's frame.
        let (y0, n) = if self.open { (60.0, 1) } else { (150.0, 3) };
        for (i, (text, at)) in self.notes.iter().rev().take(n).enumerate() {
            ui.toast(pos2(size.x * 0.5, y0 + i as f32 * 34.0), text, now - at);
        }
        out
    }

    fn book(&mut self, ui: &SkinUi, v: &BookView, click: bool, out: &mut Vec<Intent>) {
        let rules = self.rules;
        let size = ui.size();
        let rect = Rect::from_center_size(pos2(size.x * 0.5, 450.0), vec2(1100.0, 640.0));
        ui.block("augments", rect.expand(16.0));
        let page = ui.book("augments", rect, true);
        let abs = abilities(rules, v.class, v.level);
        let none: Vec<String> = vec![];
        let have = |id: &str| v.picks.get(id).unwrap_or(&none).clone();
        if self
            .picked
            .as_ref()
            .is_none_or(|p| !abs.iter().any(|a| &a.id == p))
        {
            self.picked = abs.first().map(|a| a.id.clone());
            self.draft = self.picked.as_deref().map(have).unwrap_or_default();
            self.confirm = false;
        }

        // Left page: every ability, its augments under its name.
        let l = page.left.min + vec2(56.0, 44.0);
        let lw = page.left.width() - 112.0;
        ui.ink_label(
            &page,
            l,
            Align2::LEFT_TOP,
            "Augments",
            "ink_title",
            0.0,
            0.0,
        );
        let free = points_left(rules, v.class, v.level, v.picks, "", &[]);
        ui.ink_label(
            &page,
            l + vec2(0.0, 44.0),
            Align2::LEFT_TOP,
            &format!("{free} points to spend"),
            "ink_sub",
            0.1,
            0.0,
        );
        let row_h = ((page.left.max.y - 40.0 - (l.y + 92.0)) / abs.len().max(1) as f32).min(44.0);
        let mut y = l.y + 92.0;
        for (i, a) in abs.iter().enumerate() {
            let row = Rect::from_min_size(pos2(l.x, y - 2.0), vec2(lw, row_h));
            let picked = self.picked.as_deref() == Some(a.id.as_str());
            let style = if picked { "ink_label" } else { "ink_body" };
            let start = 0.1 + i as f32 * 0.04;
            if let Some(icon) = self.icon(v.class, &a.id) {
                let s = (row_h - 8.0).min(30.0);
                ui.ink_image(
                    &page,
                    Rect::from_min_size(pos2(l.x, y), vec2(s, s)),
                    &icon,
                    start,
                    0.3,
                );
            }
            let n = have(&a.id).len();
            let title = if n > 0 {
                format!("{} ({n})", a.name)
            } else {
                a.name.clone()
            };
            ui.ink_label(
                &page,
                pos2(l.x + 40.0, y + 2.0),
                Align2::LEFT_TOP,
                &title,
                style,
                start,
                0.0,
            );
            if click && ui.pointer().is_some_and(|p| row.contains(p)) && !picked {
                self.picked = Some(a.id.clone());
                self.draft = have(&a.id);
                self.confirm = false;
            }
            y += row_h;
        }

        // Right page: the chosen ability.
        let Some(ab) = self
            .picked
            .as_ref()
            .and_then(|p| abs.iter().find(|a| &a.id == p))
        else {
            return;
        };
        let r = page.right.min + vec2(56.0, 44.0);
        let rw = page.right.width() - 112.0;
        let old = have(&ab.id);
        let now_ab = with_picks(rules, v.class, ab, &old).unwrap_or_else(|| ab.clone());
        let new_ab = with_picks(rules, v.class, ab, &self.draft);
        let left = points_left(rules, v.class, v.level, v.picks, &ab.id, &self.draft);
        ui.ink_label(&page, r, Align2::LEFT_TOP, &ab.name, "ink_title", 0.2, 0.0);
        if self.confirm {
            self.confirm_page(ui, &page, v, ab, &old, &now_ab, new_ab.as_ref(), out);
            return;
        }
        let line = new_ab
            .as_ref()
            .map_or("does not fit".to_string(), price_line);
        ui.ink_label(
            &page,
            r + vec2(0.0, 44.0),
            Align2::LEFT_TOP,
            &line,
            "ink_sub",
            0.25,
            0.0,
        );

        // On it: one row per augment and rank, the cross takes one rank off.
        let mut y = r.y + 92.0;
        ui.ink_label(
            &page,
            pos2(r.x, y),
            Align2::LEFT_TOP,
            "On it",
            "ink_label",
            0.3,
            0.0,
        );
        y += 32.0;
        let placed = ranks(&self.draft);
        if placed.is_empty() {
            ui.ink_label(
                &page,
                pos2(r.x, y),
                Align2::LEFT_TOP,
                "nothing yet",
                "ink_note",
                0.3,
                0.0,
            );
            y += 30.0;
        }
        for p in &placed {
            let name = picks_text(rules, &vec![p.augment.clone(); p.rank as usize]);
            ui.ink_label(
                &page,
                pos2(r.x + 8.0, y),
                Align2::LEFT_TOP,
                &name,
                "ink_body",
                0.3,
                0.0,
            );
            let x = ui.round_button(
                ("aug-off", ab.id.as_str(), p.augment.as_str()),
                pos2(r.x + rw - 14.0, y + 12.0),
                12.0,
                Glyph::Close,
                "",
            );
            if x.clicked {
                if let Some(i) = self.draft.iter().rposition(|d| d == &p.augment) {
                    self.draft.remove(i);
                }
            }
            y += 30.0;
        }

        // Can add: two columns of names with their price; hover shows the new numbers.
        y += 10.0;
        ui.ink_rule(&page, pos2(r.x, y), pos2(r.x + rw, y), 0.35);
        y += 12.0;
        ui.ink_label(
            &page,
            pos2(r.x, y),
            Align2::LEFT_TOP,
            &format!("Add ({left} points left)"),
            "ink_label",
            0.35,
            0.0,
        );
        y += 32.0;
        let fits = fitting(rules, v.class, ab);
        let col_w = rw * 0.5;
        // One line per augment (name, price at the right), as many rows as fit above the buttons.
        let rows = fits.len().div_ceil(2).max(1) as f32;
        let cell_h = ((page.right.max.y - 100.0 - y) / rows).min(34.0);
        let mut hover: Option<(&AugmentDef, Pos2)> = None;
        for (i, d) in fits.iter().enumerate() {
            let at = pos2(r.x + (i % 2) as f32 * col_w, y + (i / 2) as f32 * cell_h);
            let cell = Rect::from_min_size(at, vec2(col_w - 8.0, cell_h - 4.0));
            let can = left > 0;
            let start = 0.4 + i as f32 * 0.02;
            let style = if can { "ink_body" } else { "ink_sub" };
            ui.ink_label(&page, at, Align2::LEFT_TOP, &d.name, style, start, 0.0);
            ui.ink_label(
                &page,
                at + vec2(col_w - 16.0, 2.0),
                Align2::RIGHT_TOP,
                &price_of(d),
                "ink_note",
                start,
                0.0,
            );
            let over = ui.pointer().is_some_and(|p| cell.contains(p));
            if over {
                hover = Some((d, at));
            }
            if over && click && can {
                self.draft.push(d.id.clone());
            }
        }
        let bottom = page.right.max.y - 92.0;
        let changed = self.draft != old;
        let busy = v.busy.is_some();
        let why = if v.fighting {
            Some("Not while you are fighting")
        } else if busy {
            Some("A change is under way")
        } else if left < 0 {
            Some("Not enough points")
        } else {
            None
        };
        if let Some(w) = why.filter(|_| changed) {
            ui.ink_label(
                &page,
                pos2(r.x, bottom + 46.0),
                Align2::LEFT_TOP,
                w,
                "ink_note",
                0.0,
                0.0,
            );
        }
        let apply = Rect::from_min_size(pos2(r.x, bottom), vec2(150.0, 40.0));
        if ui
            .button(
                ("aug-apply", ab.id.as_str()),
                apply,
                "Apply",
                ButtonKind::Primary,
                changed && why.is_none() && new_ab.is_some(),
            )
            .clicked
        {
            self.confirm = true;
        }
        let undo = Rect::from_min_size(pos2(r.x + 166.0, bottom), vec2(150.0, 40.0));
        if ui
            .button(
                ("aug-undo", ab.id.as_str()),
                undo,
                "Undo",
                ButtonKind::Normal,
                changed,
            )
            .clicked
        {
            self.draft = old.clone();
        }
        if let Some((d, at)) = hover {
            let mut next = self.draft.clone();
            next.push(d.id.clone());
            let base = new_ab.clone().unwrap_or_else(|| ab.clone());
            let after = with_picks(rules, v.class, ab, &next)
                .map_or("does not fit".to_string(), |a| price_line(&a));
            let before = price_line(&base);
            let lines: Vec<(&str, &str)> = vec![
                (d.text.as_str(), "tip"),
                ("", "quiet"),
                (before.as_str(), "quiet"),
                (after.as_str(), "good"),
            ];
            ui.tooltip(
                ("aug-tip", d.id.as_str()),
                at + vec2(-280.0, -10.0),
                &Tooltip {
                    title: &d.name,
                    title_color: None,
                    lines: &lines,
                    width: 280.0,
                },
            );
        }
        let close = ui.round_button(
            "augments-close",
            rect.right_top() + vec2(-6.0, 6.0),
            18.0,
            Glyph::Close,
            "",
        );
        if close.clicked {
            self.open = false;
        }
        let _ = out;
    }

    /// The old and new side by side, and how long the change takes.
    #[allow(clippy::too_many_arguments)]
    fn confirm_page(
        &mut self,
        ui: &SkinUi,
        page: &engine::ui_skin::Book,
        v: &BookView,
        ab: &Ability,
        old: &[String],
        now_ab: &Ability,
        new_ab: Option<&Ability>,
        out: &mut Vec<Intent>,
    ) {
        let rules = self.rules;
        let r = page.right.min + vec2(56.0, 44.0);
        let rw = page.right.width() - 112.0;
        let Some(new_ab) = new_ab else {
            self.confirm = false;
            return;
        };
        let mut y = r.y + 60.0;
        for (title, ab_now, picks, start) in [
            ("Now", now_ab, old.to_vec(), 0.0),
            ("After the change", new_ab, self.draft.clone(), 0.2),
        ] {
            ui.ink_label(
                &page.clone(),
                pos2(r.x, y),
                Align2::LEFT_TOP,
                title,
                "ink_label",
                start,
                0.0,
            );
            y += 30.0;
            let (h, _) = ui.ink_text(
                page,
                pos2(r.x + 8.0, y),
                rw - 8.0,
                &price_line(ab_now),
                "ink_body",
                start,
            );
            y += h + 4.0;
            let (h, _) = ui.ink_text(
                page,
                pos2(r.x + 8.0, y),
                rw - 8.0,
                &format!("Augments: {}", picks_text(rules, &picks)),
                "ink_body",
                start,
            );
            y += h + 20.0;
        }
        let rs = &rules.augments.respec;
        let secs = if old.is_empty() { 0.0 } else { rs.refund_s }
            + if self.draft.is_empty() {
                0.0
            } else {
                rs.apply_s
            };
        ui.ink_text(
            page,
            pos2(r.x, y),
            rw,
            &format!("The change takes {secs:.0} s out of a fight; a fight breaks it off."),
            "ink_note",
            0.4,
        );
        let bottom = page.right.max.y - 92.0;
        let ok = Rect::from_min_size(pos2(r.x, bottom), vec2(150.0, 40.0));
        let ready = page.age > 0.3 && !v.fighting && v.busy.is_none();
        if ui
            .button(
                ("aug-confirm", ab.id.as_str()),
                ok,
                "Confirm",
                ButtonKind::Primary,
                ready,
            )
            .clicked
        {
            out.push(Intent::Augment {
                ability: ab.id.clone(),
                picks: self.draft.clone(),
            });
            self.confirm = false;
        }
        let back = Rect::from_min_size(pos2(r.x + 166.0, bottom), vec2(150.0, 40.0));
        if ui
            .button(
                ("aug-back", ab.id.as_str()),
                back,
                "Back",
                ButtonKind::Normal,
                true,
            )
            .clicked
        {
            self.confirm = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> &'static Rules {
        Box::leak(Box::new(
            Rules::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap(),
        ))
    }

    #[test]
    fn the_book_prices_and_counts_like_the_rules() {
        let r = rules();
        let abs = abilities(r, "paladin", 10);
        assert!(abs.iter().all(|a| a.level <= 10) && abs.len() >= 4);
        let smite = abs.iter().find(|a| a.id == "sun_lance_smite").unwrap();
        let fits = fitting(r, "paladin", smite);
        assert!(fits.iter().any(|d| d.id == "searing"));
        let with = with_picks(r, "paladin", smite, &["searing".into()]).unwrap();
        assert!(with.cast > smite.cast, "a priced augment adds cast time");
        assert_ne!(price_line(&with), price_line(smite));
        let have = r.augment_points("paladin", 10).unwrap() as i64;
        let mut picks = Picks::new();
        picks.insert("flash_of_dawn".into(), vec!["hobbling".into()]);
        assert_eq!(
            points_left(
                r,
                "paladin",
                10,
                &picks,
                "sun_lance_smite",
                &["searing".into()]
            ),
            have - 2
        );
        assert_eq!(
            points_left(r, "paladin", 10, &picks, "flash_of_dawn", &[]),
            have
        );
        assert_eq!(
            picks_text(r, &["searing".into(), "searing".into(), "hobbling".into()]),
            format!(
                "{} II, {}",
                r.augment("searing").unwrap().name,
                r.augment("hobbling").unwrap().name
            )
        );
    }
}
