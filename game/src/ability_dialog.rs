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
use solvane_rules::data::Ability;
use solvane_rules::{Rules, Sheet};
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
    comparison: Option<Comparison>,
    scroll: f32,
    pet: PetInfo,
    /// The abilities the player had last frame (none before the first).
    known: Option<BTreeSet<String>>,
    /// A new character's first look at its abilities, until the last one closes.
    tour: bool,
}

struct Comparison {
    id: String,
    old: Vec<String>,
    draft: Vec<String>,
    proposed: Option<bool>,
    error: Option<String>,
}

impl Comparison {
    /// Swap only the private host's sheet. The book keeps the uncommitted
    /// draft, and closing the dialog drops this temporary comparison.
    fn draw(&mut self, ui: &SkinUi, pane: Rect, dojo: &mut Dojo, shown: &mut Shown) {
        let Some(d) = dojo.drill() else { return };
        let row = pane.shrink(10.);
        let button = Rect::from_min_size(row.min, vec2(186., 40.));
        let next = !self.proposed.unwrap_or(false);
        let label = if next { "Try proposed" } else { "Try current" };
        if self.proposed.is_none()
            || ui.button("compare", button, label, ButtonKind::Normal, true).clicked
        {
            match d.preview(
                if next { &self.draft } else { &self.old },
                d.practicing() || self.proposed.is_none(),
            ) {
                Ok(()) => {
                    let host = d.host();
                    let me = host.player(d.tester()).expect("dojo player").unit;
                    let caster = host.fight().unit(me);
                    let ab = caster.ability(&self.id).expect("dojo ability");
                    shown.details =
                        crate::spell_text::ability_details(host.rules(), ab, Some(caster.sheet()));
                    self.proposed = Some(next);
                    self.error = None;
                }
                Err(error) => {
                    self.error = Some(error);
                    self.proposed.get_or_insert(false);
                }
            }
        }
        let status = if self.proposed == Some(true) {
            "Proposed · No points spent"
        } else {
            "Current · No points spent"
        };
        ui.paragraph(
            row.min + vec2(198., 6.),
            row.width() - 198.,
            self.error.as_deref().unwrap_or(status),
            "body",
        );
    }
}

/// The ability `id` as the player has it, or as their hall master teaches it
/// (a class utility too) while it is not learned yet.
pub fn ability_of<'a>(rules: &'a Rules, class: &str, sheet: &'a Sheet, id: &str) -> Option<&'a Ability> {
    (sheet.abilities.iter().find(|a| a.id == id).map(|a| a.as_ref()))
        .or_else(|| rules.class_ability(class, id).ok())
}

impl AbilityDialog {
    pub fn preview(&mut self, id: String, old: Vec<String>, draft: Vec<String>) {
        self.request(id.clone());
        self.comparison = Some(Comparison { id, old, draft, proposed: None, error: None });
    }

    /// An overview already has the simulated card, even for a future level.
    pub fn overview(&mut self, shown: Shown) {
        if !self.is_open() {
            self.shown = Some(shown);
            self.scroll = 0.0;
            self.pet.close();
        }
    }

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
            None if new_character => {
                self.tour = true;
                abilities.to_vec()
            }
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

    /// The HUD runs before the first call to knows, which queues the tour.
    pub fn ready_for_guide(&self) -> bool {
        self.known.is_some() && !self.is_open()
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
                self.tour = false;
                return;
            };
            self.shown = find(&id);
            if self.shown.is_none() {
                crate::glog!("solvane: ability dialog: nothing known of `{id}`, not shown");
            }
            if self.shown.is_none() && self.comparison.as_ref().is_some_and(|c| c.id == id) {
                self.comparison = None;
            }
            self.scroll = 0.0;
            self.pet.close();
        }
    }

    /// The ability shown closed: the next one comes (as "Next" does).
    pub fn close_current(&mut self) {
        if self.comparison.as_ref().is_some_and(|c| Some(c.id.as_str()) == self.showing()) {
            self.comparison = None;
        }
        self.shown = None;
        self.pet.close();
    }

    /// Everything closed, the queue too.
    pub fn close_all(&mut self) {
        self.queue.clear();
        self.comparison = None;
        self.shown = None;
        self.pet.close();
    }

    /// The window and its pane on a canvas of `size` design units.
    pub fn layout(size: Vec2) -> (Rect, Rect) {
        let win = crate::top_bar::page(size, vec2(1240.0, 760.0));
        let w = win.width();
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
        let Some(s) = &mut self.shown else {
            return DialogOut { pane: None };
        };
        let size = ui.size();
        let (win, pane) = Self::layout(size);
        let title = s.details.name.clone();
        // Its words must read over a sunlit street too (a modal window alone dims by half).
        let w = ui.window(
            Window::titled(("ability-dialog", s.id.as_str()), win, &title)
                .modal()
                .dim(0.82)
                .pane(pane),
        );
        let comparison = self.comparison.as_mut().filter(|c| c.id == s.id);
        let comparing = comparison.is_some();
        if let Some(c) = comparison.filter(|_| !self.pet.is_open() && !w.closed) {
            c.draw(ui, pane, dojo, s);
        }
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
            practice_controls(ui, pane, s, dojo, input, keys, bar, comparing);
        }
        let practicing = dojo.practicing();
        let feedback = practice_feedback(dojo, keys);
        // A way on at the foot of every dialog: the next one, and out.
        let width = if practicing { pane.width() } else { pane.width() - 390. };
        ui.paragraph(
            pos2(pane.min.x, pane.max.y + 12.),
            width.max(80.),
            feedback.as_deref().unwrap_or(status),
            "small",
        );
        let mut closed = w.closed;
        if !practicing {
            let foot = pos2(win.max.x - 26., win.max.y - 56.);
            match way_on(ui, foot, self.queue.len(), self.tour) {
                Some(WayOn::Next) => closed = true,
                Some(WayOn::Out) => {
                    self.queue.clear();
                    closed = true;
                }
                None => {}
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
            self.close_current();
        }
        DialogOut {
            pane: (!closed).then_some(shares),
        }
    }
}

enum WayOn {
    Next,
    Out,
}

/// The buttons at the foot, ending at `right`: on to the next ability while
/// some wait, and out of the dialog at any time (a new character's tour says
/// what comes after it).
fn way_on(ui: &SkinUi, right: Pos2, waiting: usize, tour: bool) -> Option<WayOn> {
    let button = |id: &str, x: f32, w: f32, text: &str, kind| {
        let rect = Rect::from_min_size(pos2(right.x - x, right.y), vec2(w, 38.));
        ui.button(("ability-dialog", id), rect, text, kind, true).clicked
    };
    let out = if tour { "Start playing" } else { "Close" };
    if waiting == 0 {
        return button("out", 200., 200., out, ButtonKind::Primary).then_some(WayOn::Out);
    }
    if button("next", 200., 200., &format!("Next ({waiting} more)"), ButtonKind::Primary) {
        return Some(WayOn::Next);
    }
    button("out", 376., 160., if tour { out } else { "Skip the rest" }, ButtonKind::Normal)
        .then_some(WayOn::Out)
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
#[allow(clippy::too_many_arguments)]
fn practice_controls(
    ui: &SkinUi,
    pane: Rect,
    shown: &Shown,
    dojo: &mut Dojo,
    input: &Input,
    keys: &Keys,
    bar: &[Option<String>],
    comparing: bool,
) {
    let Some(drill) = dojo.drill().filter(|d| d.can_practice()) else { return };
    let row = pane.shrink(10.);
    let button = |id, x, width, text: &str, kind| {
        let rect = Rect::from_min_size(pos2(x, row.bottom() - 40.), vec2(width, 40.));
        ui.button(("dojo", id), rect, text, kind, true).clicked
    };
    if !drill.practicing() {
        if !comparing
            && drill.offered_trial().is_some()
            && button("challenge", row.right() - 295., 155., "Challenge", ButtonKind::Normal)
        {
            drill.challenge();
        } else if button("take", row.right() - 132., 132., "Try it", ButtonKind::Primary) {
            drill.restart(true);
        }
        return;
    }
    let bindings = keys.abilities();
    if let Some(trial) = drill.trial() {
        use crate::intent::Intent;
        use solvane_rules::data::TrialFinish;
        let (done, total) = drill.trial_progress().expect("active challenge");
        let goal = format!("{done}/{total}  ·  {}", trial.description);
        ui.paragraph(row.min, row.width(), &goal, "body");
        // In sheet order, not solution order. Keep a mouse route for
        // actions on another bar. The active bar's keys still work.
        let host = drill.host();
        let unit = host.player(drill.tester()).expect("dojo player").unit;
        let f = host.fight();
        let mut clicked = None;
        let n = trial.actions.len();
        let columns = if n > 2 { 2 } else { n };
        let w = row.width() / columns as f32;
        for (i, ab) in f
            .unit(unit)
            .sheet()
            .abilities
            .iter()
            .filter(|a| trial.actions.contains(&a.id))
            .enumerate()
        {
            let at = pos2(
                row.left() + w * (i % columns) as f32,
                row.bottom() - 86. - 44. * (i / columns) as f32,
            );
            let key = bar
                .iter()
                .zip(bindings.iter())
                .find_map(|(id, k)| (id.as_deref() == Some(&ab.id)).then_some(k.as_str()));
            let label = key.map_or_else(|| ab.name.clone(), |k| format!("[{k}] {}", ab.name));
            if ui
                .button(
                    ("trial", &ab.id),
                    Rect::from_min_size(at, vec2(w - 4., 39.)),
                    &label,
                    ButtonKind::Primary,
                    true,
                )
                .clicked
            {
                clicked = Some(Intent::UseAbility(ab.id.clone()));
            }
        }
        if button("watch", row.right() - 106., 106., "Watch", ButtonKind::Normal) {
            drill.restart(false);
            return;
        }
        if button("reset", row.right() - 220., 106., "Reset", ButtonKind::Normal) {
            drill.reset_attempt();
            return;
        }
        let width = (row.width() - 230.).min(212.);
        if trial.step
            && (input.pressed(keys.get(Action::Back))
                || button(
                    "back",
                    row.left(),
                    width,
                    &format!("[{}] Step back", keys.get(Action::Back).as_str()),
                    ButtonKind::Normal,
                ))
        {
            drill.back_step();
            return;
        }
        if trial.finish == TrialFinish::Separate
            && button("switch", row.left(), width, "Switch target", ButtonKind::Normal)
        {
            clicked = Some(Intent::TabTarget);
        } else if trial.finish == TrialFinish::PetLead
            && button("pet", row.left(), width, "Send pet", ButtonKind::Normal)
        {
            clicked = Some(Intent::Pet(solvane_rules::fight::PetCommand::Attack));
        }
        let auto = f.unit(unit).auto_attacking();
        if let Some(i) = clicked {
            drill.practice_input(i);
        } else {
            for i in options::combat_intents(input, false, bar, auto, keys).0 {
                drill.practice_input(i);
            }
        }
        return;
    }
    let key = bar
        .iter()
        .zip(bindings)
        .find_map(|(id, key)| (id.as_deref() == Some(shown.id.as_str())).then_some(key.as_str()));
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
        let auto =
            h.player(drill.tester()).is_some_and(|p| h.fight().unit(p.unit).auto_attacking());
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

    /// The (i) of a hall master's list: Shroud of the Grave, a class utility,
    /// opened nothing while it was not learned (Arnd, 2026-12-28).
    #[test]
    fn every_lesson_not_learned_yet_can_be_read_and_shown_in_the_dojo() {
        use crate::ability_sweep::drill::Drill;
        use crate::host::{Host, Kit, OpenGround};
        let r = solvane_rules::test_rules();
        let mut world = Host::new(r, OpenGround, "Downs", vec![]);
        let mut kit = Kit::new("necromancer", "human", 10);
        kit.untrained = r.class_spells("necromancer").map(|a| a.id.clone()).collect();
        let me = world.join_as("Ava", kit, [0.0; 3], 0.0).unwrap();
        let p = world.player(me).unwrap();
        let sheet = world.fight().unit(p.unit).sheet();
        for class in r.classes.keys() {
            for a in r.class_spells(class) {
                let found = ability_of(r, class, sheet, &a.id);
                assert_eq!(found.map(|f| f.id.as_str()), Some(a.id.as_str()), "{class}");
            }
        }
        assert!(sheet.abilities.iter().all(|a| a.id != "shroud_of_the_grave"));
        let mut d = Drill::new(r, p, "shroud_of_the_grave", [0.0; 3]).unwrap();
        for _ in 0..200 {
            d.step(0.05);
        }
        assert!(d.rounds() >= 1, "refused: {:?}", d.refused());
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
    fn guide_waits_for_the_whole_starting_queue_or_skip() {
        let mut d = AbilityDialog::default();
        assert!(!d.ready_for_guide());
        d.knows(&["a".into(), "b".into()], true);
        d.next(shown);
        assert!(!d.ready_for_guide());
        d.close_current();
        assert!(!d.ready_for_guide());
        d.next(shown);
        assert!(!d.ready_for_guide());
        d.close_current();
        assert!(d.ready_for_guide());
        d.request("c");
        d.close_all();
        assert!(d.ready_for_guide());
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
        }
    }
}
