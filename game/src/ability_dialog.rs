//! The ability dialog: everything about one ability beside a window into
//! the training dojo, where the player's own character uses it on training
//! dummies again and again (the game draws the dojo, `dojo.rs`, through
//! `World::set_screen_view` into the pane this window leaves clear).
//!
//! It opens on a right click on an ability (the hotbar, the action bars
//! window, the augment book, a hall master's lessons), when an ability is
//! learned, and for a new character once for each starting ability: the
//! requests queue up and come one after another ("Next").
//!
//! ```ignore
//! dialog.request("spark_lance");
//! dialog.next(|id| shown_for(id));             // when none is shown
//! let out = dialog.draw(&ui, rules, &status, &marks, dojo, &frame.input, keys, bar);
//! world.set_screen_view(out.pane.map(|p| view_of(p)))?;
//! ```

use crate::dojo::Dojo;
use crate::options::{self, Action, Keys};
use engine::Input;
use crate::spell_card::{details, PetInfo};
use crate::spell_text::AbilityDetails;
use engine::egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Vec2};
use engine::ui_skin::{ButtonKind, Glyph, SkinUi, Window};
use solvane_rules::Rules;
use std::collections::{BTreeSet, VecDeque};

/// The ability shown: its words, its icon and whose it is.
pub struct Shown {
    pub id: String,
    pub details: AbilityDetails,
    /// The icon under the UI folder (`icons/abilities/<class>/<id>.webp`).
    pub icon: Option<String>,
    /// The owner's level and class (the pet's window reads them).
    pub level: u32,
    pub class: String,
}

/// Something drawn over the dojo's picture: a number, a name, a bar.
pub struct Mark {
    /// Where, in design units (`World::screen_view_point` on the UI's size).
    pub at: Pos2,
    pub text: String,
    pub color: Color32,
    /// 0..1: how much is left (drawn under the text); none for a number.
    pub bar: Option<f32>,
    pub alpha: f32,
}

/// What the dialog shows this frame.
pub struct DialogOut {
    /// The clear pane, as shares of the screen `[x, y, w, h]`, while open.
    pub pane: Option<[f32; 4]>,
}

/// The dialog and its queue.
#[derive(Default)]
pub struct AbilityDialog {
    queue: VecDeque<String>,
    shown: Option<Shown>,
    scroll: f32,
    pet: PetInfo,
    /// The abilities the player had last frame (none before the first).
    known: Option<BTreeSet<String>>,
}

impl AbilityDialog {
    /// Show `id` (after those already waiting); a second request for the
    /// same ability is dropped.
    pub fn request(&mut self, id: impl Into<String>) {
        let id = id.into();
        let showing = self.shown.as_ref().is_some_and(|s| s.id == id);
        if !showing && !self.queue.contains(&id) {
            self.queue.push_back(id);
        }
    }

    /// The abilities the player has now: one learned since last frame is
    /// shown. The first time, a new character's are all shown, one after
    /// another; a character already played shows none. Returns how many
    /// were newly learned (queued to be shown).
    pub fn knows(&mut self, abilities: &[String], new_character: bool) -> usize {
        let now: BTreeSet<String> = abilities.iter().cloned().collect();
        let fresh: Vec<String> = match &self.known {
            Some(was) => abilities
                .iter()
                .filter(|a| !was.contains(*a))
                .cloned()
                .collect(),
            None if new_character => abilities.to_vec(),
            None => vec![],
        };
        let learned = fresh.len();
        for a in fresh {
            self.request(a);
        }
        self.known = Some(now);
        learned
    }

    /// The ability shown now.
    pub fn showing(&self) -> Option<&str> {
        self.shown.as_ref().map(|s| s.id.as_str())
    }

    /// Shown, or about to be.
    pub fn is_open(&self) -> bool {
        self.shown.is_some() || !self.queue.is_empty()
    }

    /// Abilities waiting after the one shown.
    pub fn waiting(&self) -> usize {
        self.queue.len()
    }

    /// When none is shown, the next request: `find` says what it is (none:
    /// the ability is not the player's, it is skipped).
    pub fn next(&mut self, find: impl Fn(&str) -> Option<Shown>) {
        while self.shown.is_none() {
            let Some(id) = self.queue.pop_front() else {
                return;
            };
            self.shown = find(&id);
            self.scroll = 0.0;
            self.pet.close();
        }
    }

    /// The ability shown closed: the next one comes (as "Next" does).
    pub fn close_current(&mut self) {
        self.shown = None;
        self.pet.close();
    }

    /// Everything closed, the queue too.
    pub fn close_all(&mut self) {
        self.queue.clear();
        self.shown = None;
        self.pet.close();
    }

    /// The window and its pane on a canvas of `size` design units.
    pub fn layout(size: Vec2) -> (Rect, Rect) {
        // Between the window buttons at the top and the hotbar at the bottom.
        let (top, bottom) = (TOP_CLEAR, (size.y - BOTTOM_CLEAR).max(TOP_CLEAR + 300.0));
        let w = 1240.0_f32.min(size.x - 60.0);
        let h = 720.0_f32.min(bottom - top);
        let win = Rect::from_center_size(pos2(size.x * 0.5, (top + bottom) * 0.5), vec2(w, h));
        let left = (w * 0.34).clamp(300.0, 420.0);
        let pane = Rect::from_min_max(
            pos2(win.min.x + left + 30.0, win.min.y + 62.0),
            pos2(win.max.x - 26.0, win.max.y - 72.0),
        );
        (win, pane)
    }

    /// Draws the dialog (and the pet's window over it) while one is shown.
    /// `status`: a line under the dojo (what it is doing); `marks`: numbers,
    /// names and bars over its picture.
    pub fn draw(
        &mut self,
        ui: &SkinUi,
        rules: &Rules,
        status: &str,
        marks: &[Mark],
        dojo: &mut Dojo,
        input: &Input,
        keys: &Keys,
        bar: &[Option<String>],
    ) -> DialogOut {
        let Some(s) = &self.shown else {
            return DialogOut { pane: None };
        };
        let size = ui.size();
        let (win, pane) = Self::layout(size);
        let title = s.details.name.clone();
        let w = ui.window(
            Window::titled(("ability-dialog", s.id.as_str()), win, &title)
                .modal()
                .pane(pane),
        );
        // The ability's medallion and kind above its words.
        let col = Rect::from_min_max(
            pos2(win.min.x + 28.0, win.min.y + 62.0),
            pos2(pane.min.x - 26.0, win.max.y - 24.0),
        );
        let glyph = match &s.icon {
            Some(p) => Glyph::Image(p),
            None => Glyph::Text(&s.details.name[..1]),
        };
        let medal = pos2(col.min.x + 30.0, col.min.y + 30.0);
        ui.medallion(
            ("ability-dialog-icon", s.id.as_str()),
            medal,
            28.0,
            glyph,
            "",
            true,
            true,
        );
        ui.label(
            pos2(col.min.x + 72.0, col.min.y + 12.0),
            Align2::LEFT_TOP,
            &title,
            "heading",
        );
        let text = Rect::from_min_max(pos2(col.min.x, col.min.y + 70.0), col.max);
        let pet_name = (s.details.pet.as_deref())
            .and_then(|p| rules.pet(p).ok())
            .map(|p| p.name.clone());
        let words = details(
            ui,
            ("ability-dialog-col", s.id.as_str()),
            text,
            &s.details,
            pet_name.as_deref(),
            &mut self.scroll,
        );
        if words.pet_info {
            if let Some(p) = &s.details.pet {
                self.pet.open(rules, p, s.level, Some(&s.class), None);
            }
        }
        // Over the dojo: numbers, names, bars (only inside the pane).
        for m in marks.iter().filter(|m| pane.shrink(8.0).contains(m.at)) {
            if let Some(v) = m.bar {
                let bar = Rect::from_center_size(m.at + vec2(0.0, 14.0), vec2(64.0, 6.0));
                ui.notched_bar(bar, v.clamp(0.0, 1.0), 0);
            }
            ui.label_colored(
                m.at,
                Align2::CENTER_BOTTOM,
                &m.text,
                "small",
                m.color.gamma_multiply(m.alpha),
            );
        }
        if !self.pet.is_open() && !w.closed {
            practice_controls(ui, pane, s, dojo, input, keys, bar);
        }
        let practicing = dojo.practicing();
        let feedback = practice_feedback(dojo, keys);
        let waiting = !practicing && !self.queue.is_empty();
        let width = if waiting { pane.width() - 390. } else { pane.width() };
        ui.paragraph(
            pos2(pane.min.x, pane.max.y + 12.),
            width.max(80.),
            feedback.as_deref().unwrap_or(status),
            "small",
        );
        // Resume the tour after switching back to the demonstration.
        let mut closed = w.closed;
        if waiting {
            let next =
                Rect::from_min_size(pos2(win.max.x - 226.0, win.max.y - 56.0), vec2(200.0, 38.0));
            let label = format!("Next ({} more)", self.queue.len());
            if ui
                .button(
                    "ability-dialog-next",
                    next,
                    &label,
                    ButtonKind::Primary,
                    true,
                )
                .clicked
            {
                closed = true;
            }
            let skip = Rect::from_min_size(pos2(next.min.x - 176.0, next.min.y), vec2(160.0, 38.0));
            if ui
                .button(
                    "ability-dialog-skip",
                    skip,
                    "Skip the rest",
                    ButtonKind::Normal,
                    true,
                )
                .clicked
            {
                self.queue.clear();
                closed = true;
            }
        }
        let shares = [
            pane.min.x / size.x,
            pane.min.y / size.y,
            pane.width() / size.x,
            pane.height() / size.y,
        ];
        self.pet.draw(ui);
        if closed {
            self.shown = None;
            self.pet.close();
        }
        DialogOut {
            pane: (!closed).then_some(shares),
        }
    }
}

/// Current values on the private sheet, including a builder's second pool.
fn practice_feedback(dojo: &mut Dojo, keys: &Keys) -> Option<String> {
    let d = dojo.drill()?;
    let note = d.feedback()?;
    let host = d.host();
    let unit = host.player(d.tester())?.unit;
    let me = host.fight().unit(unit);
    let mut pools: Vec<_> = me.sheet().pools.iter().map(|p| {
        let name = crate::augment_ui::resource_name(p.resource);
        let current = me.pool(p.resource);
        let limit = host.fight().pool_limit(unit, p.resource);
        format!("{name} {current:.0}/{limit:.0}")
    }).collect();
    if d.cast().foes.len() > 1 {
        pools.push(format!("[{}] Switch target", keys.get(Action::NextTarget).as_str()));
    }
    Some(format!("{note}\n{}", pools.join("   ")))
}

/// Keep the right-click demonstration and offer a hands-on round in its pane.
/// Action keys refer to the current bar. The shown skill is also clickable,
/// so a new lesson can be tried before assigning it a slot.
fn practice_controls(
    ui: &SkinUi,
    pane: Rect,
    shown: &Shown,
    dojo: &mut Dojo,
    input: &Input,
    keys: &Keys,
    bar: &[Option<String>],
) {
    let Some(drill) = dojo.drill().filter(|d| d.can_practice()) else { return };
    let row = pane.shrink(10.);
    let button = |id, x, width, text: &str, kind| {
        let rect = Rect::from_min_size(pos2(x, row.bottom() - 40.), vec2(width, 40.));
        ui.button(("dojo", id), rect, text, kind, true).clicked
    };
    if !drill.practicing() {
        if button("take", row.right() - 132., 132., "Try it", ButtonKind::Primary) {
            drill.restart(true);
        }
        return;
    }
    let bindings = keys.abilities();
    let key = bar.iter().zip(bindings).find_map(|(id, key)| {
        (id.as_deref() == Some(shown.id.as_str())).then_some(key.as_str())
    });
    let label = match key {
        Some(k) => format!("[{k}]  {}", shown.details.name),
        None => shown.details.name.clone(),
    };
    if button("watch", row.right() - 106., 106., "Watch", ButtonKind::Normal) {
        drill.restart(false);
    } else if button("reset", row.right() - 220., 106., "Reset", ButtonKind::Normal) {
        drill.restart(true);
    } else if button("use", row.left(), row.width() - 228., &label, ButtonKind::Primary) {
        drill.practice_input(crate::intent::Intent::UseAbility(shown.id.clone()));
    } else {
        let h = drill.host();
        let auto = h.player(drill.tester()).is_some_and(|p| h.fight().unit(p.unit).auto_attacking());
        for intent in options::combat_intents(input, false, bar, auto, keys).0 {
            drill.practice_input(intent);
        }
    }
}

/// `SOLVANE_DEMO=dialog`: the dialog opened on each ability of
/// `SOLVANE_DIALOG=<class>:<level>:<ability>,<ability>,...` in turn, a
/// picture of it (with the UI) to `SOLVANE_DIALOG_OUT` (default
/// `ability-dialog`) as its second round goes off, then the run ends.
pub struct DialogDemo {
    pub class: String,
    pub level: u32,
    pub abilities: Vec<String>,
    pub out: std::path::PathBuf,
    started: bool,
    shown: Option<(String, f32, bool)>,
    /// Each ability shown and the times the dojo used it.
    pub seen: Vec<(String, u32)>,
}

/// What the demo wants this frame.
#[derive(Default)]
pub struct DemoStep {
    /// A picture to take now.
    pub shot: Option<std::path::PathBuf>,
    /// Every ability was shown.
    pub finished: bool,
}

/// Seconds an ability may take to go off three times before the demo
/// moves on anyway (a slow machine, a refused ability).
const DEMO_GIVE_UP_S: f32 = 150.0;

/// Room the dialog leaves for the window buttons at the top of the screen.
const TOP_CLEAR: f32 = 70.0;
/// Room it leaves for the hotbar at the bottom.
const BOTTOM_CLEAR: f32 = 150.0;

impl DialogDemo {
    pub fn from_settings() -> Result<Option<DialogDemo>, String> {
        if engine::env::text("SOLVANE_DEMO").as_deref() != Some("dialog") {
            return Ok(None);
        }
        let spec = engine::env::text("SOLVANE_DIALOG")
            .ok_or("SOLVANE_DEMO=dialog needs SOLVANE_DIALOG=<class>:<level>:<ability>,...")?;
        let mut parts = spec.splitn(3, ':');
        let class = parts.next().unwrap_or_default().to_string();
        let level = (parts.next().unwrap_or_default().parse::<u32>())
            .map_err(|e| format!("SOLVANE_DIALOG={spec}: the level: {e}"))?;
        let abilities: Vec<String> = (parts.next().unwrap_or_default().split(','))
            .map(|a| a.trim().to_string())
            .filter(|a| !a.is_empty())
            .collect();
        if abilities.is_empty() {
            return Err(format!("SOLVANE_DIALOG={spec} names no ability"));
        }
        let out =
            engine::env::text("SOLVANE_DIALOG_OUT").unwrap_or_else(|| "ability-dialog".into());
        Ok(Some(DialogDemo {
            class,
            level,
            abilities,
            out: out.into(),
            started: false,
            shown: None,
            seen: vec![],
        }))
    }

    /// Once a frame, at `now` seconds, with the dojo's rounds so far: the
    /// picture as the second round goes off, the next ability after the
    /// third (or when it takes too long).
    pub fn step(&mut self, now: f32, dialog: &mut AbilityDialog, rounds: u32) -> DemoStep {
        let mut out = DemoStep::default();
        if !self.started {
            self.started = true;
            for a in &self.abilities {
                dialog.request(a.clone());
            }
            return out;
        }
        let Some(id) = dialog.showing().map(str::to_string) else {
            out.finished = !dialog.is_open();
            return out;
        };
        let (shown, since, shot) = match self.shown.take() {
            Some((s, t, shot)) if s == id => (s, t, shot),
            _ => (id.clone(), now, false),
        };
        let late = now - since >= DEMO_GIVE_UP_S;
        let mut shot_taken = shot;
        if !shot && (rounds >= 2 || late) {
            out.shot = Some(self.out.join(format!("{id}.png")));
            shot_taken = true;
        }
        // The picture is taken a frame after it is asked for: move on later.
        if shot && (rounds >= 3 || late) {
            self.seen.push((shown, rounds));
            dialog.close_current();
        } else {
            self.shown = Some((shown, since, shot_taken));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(id: &str) -> Option<Shown> {
        Some(Shown {
            id: id.into(),
            details: AbilityDetails::default(),
            icon: None,
            level: 1,
            class: "wizard".into(),
        })
    }

    #[test]
    fn requests_queue_once_each_and_come_one_after_another() {
        let mut d = AbilityDialog::default();
        for id in ["a", "b", "a", "c"] {
            d.request(id);
        }
        assert_eq!(d.waiting(), 3);
        d.next(|id| if id == "b" { None } else { shown(id) });
        assert_eq!(d.showing(), Some("a"));
        d.request("a");
        assert_eq!(d.waiting(), 2, "the one shown is not queued again");
        d.shown = None;
        d.next(|id| if id == "b" { None } else { shown(id) });
        assert_eq!(d.showing(), Some("c"), "an ability not found is skipped");
        d.close_all();
        assert!(!d.is_open());
    }

    #[test]
    fn a_new_character_sees_every_ability_and_then_only_those_it_learns() {
        let ids = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let mut d = AbilityDialog::default();
        assert_eq!(d.knows(&ids(&["a", "b"]), true), 2);
        assert_eq!(d.waiting(), 2);
        d.close_all();
        assert_eq!(d.knows(&ids(&["a", "b"]), true), 0);
        assert_eq!(d.waiting(), 0, "nothing new");
        assert_eq!(d.knows(&ids(&["a", "b", "c"]), true), 1);
        assert_eq!(d.waiting(), 1, "the one learned");
        let mut old = AbilityDialog::default();
        old.knows(&ids(&["a", "b"]), false);
        assert_eq!(
            old.waiting(),
            0,
            "a character already played sees none at first"
        );
    }

    #[test]
    fn the_pane_lies_inside_the_window_on_any_screen() {
        for size in [
            vec2(1600.0, 900.0),
            vec2(1200.0, 900.0),
            vec2(2400.0, 900.0),
        ] {
            let (win, pane) = AbilityDialog::layout(size);
            assert!(win.contains_rect(pane), "{size:?}");
            assert!(
                pane.width() > 400.0 && pane.height() > 400.0,
                "{size:?}: {pane:?}"
            );
            assert!(win.min.x >= 0.0 && win.max.x <= size.x);
            assert!(
                win.min.y >= TOP_CLEAR && win.max.y <= size.y - BOTTOM_CLEAR,
                "{size:?}: {win:?}"
            );
        }
    }
}
