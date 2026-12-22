//! The ability sweep (`SOLVANE_DEMO=abilities`): one game run that tries
//! every ability of every class (or of the classes `SOLVANE_SWEEP_CLASSES`
//! names) on training dummies, photographs each and checks what it did
//! against what its data says it should do.
//!
//! The party: the tester (a level 60 human, `LEVEL`, who takes up each class
//! in turn) and two level 60 warriors who do nothing but stand there to be
//! healed, buffed and raised. Three training dummies (`mobs.json`
//! `training_dummy`: 10% off every blow, no regeneration, 10,000 health)
//! stand in a row ahead. For each ability the bench sets the scene (the
//! dummies' and the tester's statuses gone, the warriors wounded before a
//! heal, one fallen before a resurrection, a chant to interrupt, something
//! to cleanse), puts the tester at the right distance, uses the ability
//! through the host like a key does, photographs the cast, the impact and
//! the moment after, and checks the events against the ability's effects
//! (`expect.rs`). A resisted or missed try is tried again, up to `TRIES`.
//! At the end `report.json` and `report.html` (with the shots) are written
//! to `SOLVANE_SWEEP_OUT` (default `ability-sweep` in the working folder).
//!
//! The driver is free of Engine: the game hands it the host's events and
//! takes its screenshots (`take_shots`); `tests/ability_sweep.rs` runs the
//! same sweep on a bare host, without pictures, as a slow test.
//!
//! ```text
//! SOLVANE_DEMO=abilities SOLVANE_SWEEP_CLASSES=cleric,wizard cargo run --release -p solvane_game --bin solvane
//! ```

#[path = "ability_sweep/drill.rs"]
pub mod drill;
#[path = "ability_sweep/expect.rs"]
mod expect;
#[path = "ability_sweep/report.rs"]
pub mod report;
pub mod show;

use crate::host::{Event, Host, Kit};
use crate::intent::{Intent, PlayerId};
use expect::{Before, Expect};
pub use report::{Check, TrialResult, Verdict};
use solvane_base::flat;
use solvane_rules::data::{Ability, Condition, TargetKind, TravelNetwork};
use solvane_rules::fight::FightEvent;
use solvane_rules::{Rules, UnitId};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The tester's and the warriors' level.
pub const LEVEL: u32 = 60;
/// The tester's people.
pub const PEOPLE: &str = "human";
/// Tries of one ability before its result stands (a resisted status, a miss).
/// An even-level weapon blow misses one time in eight (`combat.json` hit
/// 0.88), so three tries let a sound ability fail about once a sweep (Bash
/// did on the PC run, 0.674); eight make a run of misses one in a few million.
const TRIES: u32 = 8;
/// Seconds the bench gives a new scene to settle before the ability is used.
const SETTLE_S: f32 = 0.7;
/// Seconds a new class gets (its body and weapon are made anew).
const NEW_CLASS_S: f32 = 2.5;
/// Seconds before the first class begins.
const FIRST_CLASS_S: f32 = 12.0;
/// Seconds watched after the ability went off.
const WATCH_S: f32 = 2.6;
/// Seconds to wait for an ability to go off at all.
const NEVER_S: f32 = 4.0;
/// Health share the warriors are wounded to before a heal.
const WOUNDED: f32 = 0.35;
/// How fast a bolt's look flies (the game's default, `Stage`).
const BOLT_MPS: f32 = 25.0;

/// Where the bench puts things, from the tester's first place: metres ahead
/// and to the right.
const DUMMIES: [(f32, f32); 3] = [(9.0, 0.0), (10.0, -2.6), (10.0, 2.6)];
const WARRIORS: [(f32, f32); 2] = [(2.0, -2.2), (2.0, 2.2)];
/// Where the tester's pet waits (ahead, right): behind the tester, on the
/// side away from the camera. A bone servant three times a person's height
/// hid the dummies when it stood in front (PC run, 0.674).
const PET_SPOT: (f32, f32) = (-3.0, 5.0);
/// The camera (ahead, right, metres above the ground) and what it looks at.
/// Behind and left of the tester at about 35 degrees to the row: square
/// from the side, the outer dummies stood one behind the other (PC run, 0.677).
const VIEW_EYE: (f32, f32, f32) = (-4.0, -7.0, 5.5);
const VIEW_AT: (f32, f32, f32) = (6.0, 0.0, 0.8);
const WARRIOR_NAMES: [&str; 2] = ["Bram", "Hild"];

/// What the sweep is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// Waiting for the world (the first seconds of play).
    Start,
    /// A class was taken up: wait for its body.
    NewClass { until: f32 },
    /// The scene for the next try is set: wait for it to settle.
    Settle { fire_at: f32 },
    /// The ability was used at `fired`: wait for it to go off.
    Cast { fired: f32 },
    /// It went off at `used`: watch what follows.
    Watch { used: f32 },
    /// Every class done; the report is written.
    Done,
}

/// One ability to try, in its class's order.
#[derive(Clone)]
struct Trial {
    ability: Arc<Ability>,
}

/// The try in progress.
struct Try {
    trial: Trial,
    number: u32,
    expect: Expect,
    before: Before,
    at_use: Before,
    /// Checks that passed on an earlier try (a roll spoiled a later one).
    landed: Vec<String>,
    events: Vec<Event>,
    refused: Option<String>,
    used: bool,
    shots: Vec<String>,
    cast_shot_at: Option<f32>,
    impact_shot_at: Option<f32>,
    after_shot_at: Option<f32>,
}

/// The whole run.
pub struct Sweep {
    rules: &'static Rules,
    /// Seconds the current ability's effect flies to its target, as the
    /// game's effects say (`set_travel`); None outside the game.
    travel_s: Option<f32>,
    classes: Vec<String>,
    only: Vec<String>,
    out: PathBuf,
    phase: Phase,
    class_i: usize,
    queue: Vec<Trial>,
    current: Option<Try>,
    warriors: Vec<PlayerId>,
    dummies: Vec<UnitId>,
    origin: [f32; 3],
    yaw_deg: f32,
    results: Vec<TrialResult>,
    pending_shots: Vec<PathBuf>,
    /// Abilities of the class's data that were not on the sheet.
    missing: Vec<(String, String)>,
}

impl Sweep {
    /// The sweep `SOLVANE_DEMO=abilities` asks for, with its classes
    /// (`SOLVANE_SWEEP_CLASSES`, default all), abilities (`SOLVANE_SWEEP_ONLY`,
    /// default all) and output folder (`SOLVANE_SWEEP_OUT`).
    pub fn from_settings(rules: &'static Rules) -> Result<Option<Sweep>, String> {
        if engine::env::text("SOLVANE_DEMO").as_deref() != Some("abilities") {
            return Ok(None);
        }
        let list = |key: &str| -> Vec<String> {
            engine::env::text(key)
                .map(|v| {
                    v.split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default()
        };
        let out = engine::env::text("SOLVANE_SWEEP_OUT").unwrap_or_else(|| "ability-sweep".into());
        Sweep::new(
            rules,
            list("SOLVANE_SWEEP_CLASSES"),
            list("SOLVANE_SWEEP_ONLY"),
            out.into(),
        )
        .map(Some)
    }

    /// A sweep over `classes` (all when empty), only the abilities `only`
    /// names (all when empty), writing to `out`.
    pub fn new(
        rules: &'static Rules,
        classes: Vec<String>,
        only: Vec<String>,
        out: PathBuf,
    ) -> Result<Sweep, String> {
        let classes = if classes.is_empty() {
            rules.classes.keys().cloned().collect()
        } else {
            classes
        };
        for c in &classes {
            rules
                .class(c)
                .map_err(|e| format!("SOLVANE_SWEEP_CLASSES: {e}"))?;
        }
        Ok(Sweep {
            rules,
            classes,
            only,
            out,
            phase: Phase::Start,
            class_i: 0,
            queue: vec![],
            current: None,
            warriors: vec![],
            dummies: vec![],
            origin: [0.0; 3],
            travel_s: None,
            yaw_deg: 0.0,
            results: vec![],
            pending_shots: vec![],
            missing: vec![],
        })
    }

    /// The tester's kit at the start: the first class.
    pub fn first_kit(&self) -> Kit {
        Kit::new(self.classes[0].clone(), PEOPLE, LEVEL)
    }

    /// Every class is done and the report written.
    pub fn done(&self) -> bool {
        self.phase == Phase::Done
    }

    /// Where the report goes.
    pub fn out(&self) -> &Path {
        &self.out
    }

    /// The results so far.
    pub fn results(&self) -> &[TrialResult] {
        &self.results
    }

    /// The bench's warriors and dummies (their bodies are drawn).
    pub fn warriors(&self) -> &[PlayerId] {
        &self.warriors
    }

    /// The class being tried and the ability, for the HUD line.
    pub fn status_line(&self) -> String {
        let class = self.classes.get(self.class_i).map_or("", |c| c.as_str());
        match &self.current {
            Some(t) => format!(
                "{class}: {} (try {}) · {} done",
                t.trial.ability.name,
                t.number,
                self.results.len()
            ),
            None => format!("{class} · {} done", self.results.len()),
        }
    }

    /// Screenshots due this frame (the game takes them, without the HUD).
    pub fn take_shots(&mut self) -> Vec<PathBuf> {
        std::mem::take(&mut self.pending_shots)
    }

    /// An event the host sent (the game hands every one over).
    pub fn saw(&mut self, e: &Event, tester: PlayerId) {
        let Some(t) = self.current.as_mut() else {
            return;
        };
        if let Event::Refused { who, why } = e {
            if *who == tester && t.refused.is_none() && !t.used {
                t.refused = Some(format!("{why:?}"));
            }
        }
        t.events.push(e.clone());
    }

    /// One frame of the sweep: `now` in seconds of play, `ground` the height
    /// of the land at x, z.
    pub fn step(
        &mut self,
        host: &mut Host,
        tester: PlayerId,
        now: f32,
        ground: &dyn Fn(f32, f32) -> f32,
    ) -> Result<(), String> {
        match self.phase {
            Phase::Start if now > 2.0 => self.set_up(host, tester, now, ground)?,
            Phase::NewClass { until } if now >= until => self.next_try(host, tester, now, ground),
            Phase::Settle { fire_at } if now >= fire_at => self.fire(host, tester, now),
            Phase::Cast { fired } => self.casting(host, tester, now, fired, ground),
            Phase::Watch { used } => self.watching(host, tester, now, used, ground),
            _ => {}
        }
        self.shots_due(now);
        Ok(())
    }

    /// The bench: warriors join, dummies are put down, the first class.
    fn set_up(
        &mut self,
        host: &mut Host,
        tester: PlayerId,
        now: f32,
        ground: &dyn Fn(f32, f32) -> f32,
    ) -> Result<(), String> {
        let p = host
            .player(tester)
            .ok_or("the tester is not in the world")?
            .clone();
        self.origin = p.feet;
        self.yaw_deg = p.yaw_deg;
        for (i, (a, s)) in WARRIORS.iter().enumerate() {
            let at = self.spot(*a, *s, ground);
            let kit = Kit::new("warrior", PEOPLE, LEVEL);
            let w = host.join_as(WARRIOR_NAMES[i], kit, at, self.yaw_deg)?;
            // Home well behind the bench: Gate and a release go there, and a
            // gravestone left on the bench stays one.
            host.set_home(w, self.spot(-40.0, *s * 4.0, ground));
            self.warriors.push(w);
        }
        // The tester's home is far behind too, so a Gate home shows the
        // tester leave the bench (a home under the feet showed nothing).
        host.set_home(tester, self.spot(-40.0, 0.0, ground));
        for (a, s) in DUMMIES {
            let at = self.spot(a, s, ground);
            let d = host.spawn_training_dummy(at, self.yaw_deg + 180.0, LEVEL)?;
            self.dummies.push(d);
        }
        self.begin_class(host, tester, now)
    }

    /// The point `ahead` metres along the tester's first facing and `right`
    /// metres to its right, on the ground.
    fn spot(&self, ahead: f32, right: f32, ground: &dyn Fn(f32, f32) -> f32) -> [f32; 3] {
        let y = self.yaw_deg.to_radians();
        let x = self.origin[0] + y.sin() * ahead + y.cos() * right;
        let z = self.origin[2] + y.cos() * ahead - y.sin() * right;
        [x, ground(x, z), z]
    }

    /// The tester takes up the next class; the bench is made whole.
    fn begin_class(&mut self, host: &mut Host, tester: PlayerId, now: f32) -> Result<(), String> {
        let class = self.classes[self.class_i].clone();
        host.bench_class(tester, &class)?;
        self.queue = self.trials(host, tester, &class);
        for &d in &self.dummies {
            host.bench_reset_dummy(d, true);
        }
        for &w in &self.warriors {
            host.bench_ready(w, "");
        }
        crate::gnote!(
            "solvane: ability sweep: {class}, {} abilities",
            self.queue.len()
        );
        // The first class waits longer: the warriors' gear and the grass
        // round the bench are still coming in (PC run, 0.677).
        let wait = if self.class_i == 0 {
            FIRST_CLASS_S
        } else {
            NEW_CLASS_S
        };
        self.phase = Phase::NewClass { until: now + wait };
        Ok(())
    }

    /// The abilities of the class as the tester's sheet has them, in the
    /// order that lets each be tried: summons first (pets for the rest),
    /// charms after, the world spells, portals last (their doorway stays).
    fn trials(&mut self, host: &Host, tester: PlayerId, class: &str) -> Vec<Trial> {
        let unit = host.player(tester).expect("tester").unit;
        let sheet = host.fight().unit(unit).sheet();
        let mut list: Vec<Trial> = (sheet.abilities.iter())
            .filter(|a| !a.id.starts_with("gm_"))
            .filter(|a| self.only.is_empty() || self.only.contains(&a.id))
            .map(|a| Trial { ability: a.clone() })
            .collect();
        list.sort_by_key(|t| (expect::order(&t.ability), t.ability.level));
        for a in self.rules.class_spells(class) {
            let on_sheet = sheet.abilities.iter().any(|s| s.id == a.id);
            if !on_sheet && (self.only.is_empty() || self.only.contains(&a.id)) {
                self.missing.push((class.to_string(), a.id.clone()));
            }
        }
        list
    }

    /// The next try: the next ability, or the next class, or the end.
    fn next_try(
        &mut self,
        host: &mut Host,
        tester: PlayerId,
        now: f32,
        ground: &dyn Fn(f32, f32) -> f32,
    ) {
        if self.queue.is_empty() {
            self.class_i += 1;
            if self.class_i >= self.classes.len() {
                self.finish();
                return;
            }
            if let Err(e) = self.begin_class(host, tester, now) {
                crate::glog!("solvane: ability sweep: {e}");
                self.finish();
            }
            return;
        }
        let trial = self.queue.remove(0);
        self.stage(host, tester, trial, 1, now, ground);
    }

    /// Sets the scene for `trial` (try `number`) and waits for it to settle.
    fn stage(
        &mut self,
        host: &mut Host,
        tester: PlayerId,
        trial: Trial,
        number: u32,
        now: f32,
        ground: &dyn Fn(f32, f32) -> f32,
    ) {
        let bench = expect::Bench {
            tester,
            warriors: [self.warriors[0], self.warriors[1]],
            dummies: [self.dummies[0], self.dummies[1], self.dummies[2]],
        };
        self.reset_bench(host, tester, &trial.ability, ground);
        let stand = expect::stand_off(host, &bench, &trial.ability);
        let at = self.spot(DUMMIES[0].0 - stand, 0.0, ground);
        host.put_player(tester, at, self.yaw_deg);
        let mut ex = Expect::plan(host, &bench, &trial.ability);
        self.prepare(host, &bench, &mut ex, ground);
        let delay = ex.fire_delay;
        self.current = Some(Try {
            trial,
            number,
            expect: ex,
            before: Before::default(),
            at_use: Before::default(),
            landed: vec![],
            events: vec![],
            refused: None,
            used: false,
            shots: vec![],
            cast_shot_at: None,
            impact_shot_at: None,
            after_shot_at: None,
        });
        self.phase = Phase::Settle {
            fire_at: now + SETTLE_S + delay,
        };
    }

    /// Everyone as they were: dummies at their places without statuses (and
    /// whole when worn down), warriors whole and back in place, the tester
    /// ready for `ab`.
    fn reset_bench(
        &mut self,
        host: &mut Host,
        tester: PlayerId,
        ab: &Ability,
        ground: &dyn Fn(f32, f32) -> f32,
    ) {
        for &d in &self.dummies {
            let low = host.fight().unit(d).hp() < host.fight().max_hp(d) * 0.25;
            host.bench_reset_dummy(d, low);
        }
        for (i, &w) in self.warriors.clone().iter().enumerate() {
            host.bench_ready(w, "");
            let (ahead, right) = WARRIORS[i];
            let at = self.spot(ahead, right, ground);
            let feet = host.player(w).map_or([f32::MAX; 3], |p| p.feet);
            if flat::dist(feet, at) > 0.5 || (feet[1] - at[1]).abs() > 1.5 {
                host.put_player(w, at, self.yaw_deg);
            }
        }
        host.bench_ready(tester, &ab.id);
        host.apply_intent(tester, Intent::AutoAttack(false));
        // What the last ability left must not stand in the next one's
        // pictures: an open doorway, and a pet in front of the dummies.
        host.bench_close_doors();
        host.bench_park_pet(tester, self.spot(PET_SPOT.0, PET_SPOT.1, ground));
    }

    /// The current ability, its user and how far its target is: what the
    /// game needs to say how long its effect flies (`set_travel`).
    pub fn aim(&self, host: &Host, tester: PlayerId) -> Option<(UnitId, Arc<Ability>, f32)> {
        let t = self.current.as_ref()?;
        let user = host.player(tester)?.unit;
        let dist = t
            .expect
            .target
            .map_or(0.0, |tu| host.fight().distance(user, tu));
        Some((user, t.trial.ability.clone(), dist))
    }

    /// How long the current ability's effect flies, from the game's effects.
    pub fn set_travel(&mut self, seconds: Option<f32>) {
        self.travel_s = seconds;
    }

    /// Where the sweep's camera stands and what it looks at: behind and to
    /// the left of the tester, above, so the warriors, the
    /// tester at any stand-off and all three dummies are in the picture,
    /// over low walls, with the parked pet on the far side.
    pub fn view(&self, ground: &dyn Fn(f32, f32) -> f32) -> Option<([f32; 3], [f32; 3])> {
        if self.dummies.is_empty() {
            return None;
        }
        let [ex, ey, ez] = self.spot(VIEW_EYE.0, VIEW_EYE.1, ground);
        let [tx, ty, tz] = self.spot(VIEW_AT.0, VIEW_AT.1, ground);
        Some(([ex, ey.max(ty) + VIEW_EYE.2, ez], [tx, ty + VIEW_AT.2, tz]))
    }

    /// What the ability needs before it is used: wounds, a fall, a chant,
    /// something to cleanse, a kind its target must be, a fight or none.
    fn prepare(
        &mut self,
        host: &mut Host,
        b: &expect::Bench,
        ex: &mut Expect,
        ground: &dyn Fn(f32, f32) -> f32,
    ) {
        set_scene(host, b, ex, self.spot(-18.0, 0.0, ground));
    }

    /// Uses the ability (the way its key does).
    fn fire(&mut self, host: &mut Host, tester: PlayerId, now: f32) {
        let Some(t) = self.current.as_mut() else {
            return;
        };
        let ab = t.trial.ability.clone();
        host.bench_pools(tester, &ab.id);
        t.before = Before::take(host, &t.expect);
        t.events.clear();
        let intent = match &t.expect.fire {
            expect::Fire::Use => Intent::UseAbility(ab.id.clone()),
            expect::Fire::Illusion(people) => Intent::Illusion {
                ability: ab.id.clone(),
                people: people.clone(),
            },
            expect::Fire::Portal => {
                let to = host
                    .portal_choices(tester, &ab.id)
                    .first()
                    .map(|n| n.id.clone())
                    .unwrap_or_default();
                Intent::Portal {
                    ability: ab.id.clone(),
                    to,
                }
            }
        };
        host.apply_intent(tester, intent);
        if ab.cast >= 0.8 {
            t.cast_shot_at = Some(now + ab.cast * 0.6);
        }
        self.phase = Phase::Cast { fired: now };
    }

    /// Waiting for the ability to go off (its cast), or for its refusal.
    fn casting(
        &mut self,
        host: &mut Host,
        tester: PlayerId,
        now: f32,
        fired: f32,
        ground: &dyn Fn(f32, f32) -> f32,
    ) {
        let travel_s = self.travel_s;
        let Some(t) = self.current.as_mut() else {
            return;
        };
        let unit = host.player(tester).map(|p| p.unit);
        let id = t.trial.ability.id.clone();
        let went = t.events.iter().any(|e| match e {
            Event::Fight(FightEvent::Used {
                unit: u, ability, ..
            }) => Some(*u) == unit && *ability == id,
            _ => false,
        });
        if !went {
            // The bench a tick before it goes off (pools refill meanwhile).
            t.before = Before::take(host, &t.expect);
        }
        if went {
            t.used = true;
            t.at_use = Before::take(host, &t.expect);
            let dist = t
                .expect
                .target
                .map_or(0.0, |tu| unit.map_or(0.0, |u| host.fight().distance(u, tu)));
            // The effect's own flight when the game knows it (slow dark
            // bolts were still flying at a 25 m/s guess), else the guess.
            let flight = travel_s.unwrap_or(dist / BOLT_MPS);
            // The after shot as late as the watch allows: a Feign Death was
            // still falling at 1.6 s.
            let after = (t.expect.watch_s - 0.2).clamp(1.6, 2.4);
            t.impact_shot_at = Some(now + (flight + 0.3).min(after - 0.3));
            t.after_shot_at = Some(now + after);
            self.phase = Phase::Watch { used: now };
            return;
        }
        let stopped = t.events.iter().any(|e| {
            matches!(e, Event::Fight(FightEvent::CastStopped { unit: u, ability, .. }
                | FightEvent::Interrupted { unit: u, ability, .. })
                if Some(*u) == unit && *ability == id)
        });
        let waited = now - fired > t.trial.ability.cast + NEVER_S;
        if t.refused.is_some() || stopped || waited {
            if t.refused.is_none() && stopped {
                t.refused = Some("the cast stopped".into());
            }
            self.conclude(host, tester, now, ground);
        }
    }

    /// Watching what the ability did, then the verdict.
    fn watching(
        &mut self,
        host: &mut Host,
        tester: PlayerId,
        now: f32,
        used: f32,
        ground: &dyn Fn(f32, f32) -> f32,
    ) {
        let watch = self.current.as_ref().map_or(WATCH_S, |t| t.expect.watch_s);
        if now - used >= watch {
            self.conclude(host, tester, now, ground);
        }
    }

    /// Checks the try; tries again when only chance spoiled it; next.
    fn conclude(
        &mut self,
        host: &mut Host,
        tester: PlayerId,
        now: f32,
        ground: &dyn Fn(f32, f32) -> f32,
    ) {
        let Some(t) = self.current.take() else {
            return;
        };
        let class = self.classes[self.class_i].clone();
        let expected_no = t.refused.is_some() && t.refused.as_deref() == t.expect.may_refuse;
        let mut checks = if t.used {
            t.expect.judge(host, &t.before, &t.at_use, &t.events)
        } else {
            vec![]
        };
        let (mut refused, mut used) = (t.refused.clone(), t.used);
        if expected_no {
            checks.push(Check {
                what: "refusal".into(),
                expected: "nothing on the bench to use it on".into(),
                seen: format!("refused: {}", refused.take().unwrap_or_default()),
                verdict: Verdict::Unchecked,
                chance: false,
            });
            used = true;
        }
        let mut landed = t.landed.clone();
        for c in &mut checks {
            if c.verdict == Verdict::Pass {
                landed.push(c.what.clone());
            } else if c.chance && landed.contains(&c.what) {
                c.verdict = Verdict::Pass;
                c.chance = false;
                c.seen = format!("{} this try; landed on an earlier one", c.seen);
            }
        }
        let chance = checks.iter().any(|c| c.chance) && t.used;
        if chance && t.number < TRIES {
            let (trial, n) = (t.trial.clone(), t.number + 1);
            self.stage(host, tester, trial, n, now, ground);
            if let Some(next) = self.current.as_mut() {
                next.landed = landed;
                next.shots = t.shots;
            }
            return;
        }
        let ab = &t.trial.ability;
        let (aimed, scene) = (t.expect.aimed(host), t.expect.scene(host));
        let result = report::result(
            &class,
            ab,
            aimed,
            scene,
            t.number,
            refused,
            used,
            checks,
            t.shots.clone(),
        );
        self.results.push(result);
        // A world spell may have moved a warrior (home, to the tester): back.
        expect::tidy(host, &t.expect);
        self.next_try(host, tester, now, ground);
    }

    /// Shots whose moment came.
    fn shots_due(&mut self, now: f32) {
        let class = self.classes.get(self.class_i).cloned().unwrap_or_default();
        let Some(t) = self.current.as_mut() else {
            return;
        };
        let slots = [
            ("cast", &mut t.cast_shot_at),
            ("impact", &mut t.impact_shot_at),
            ("after", &mut t.after_shot_at),
        ];
        for (name, at) in slots {
            if at.is_some_and(|s| now >= s) {
                *at = None;
                let file = format!("{class}/{}_{}_t{}.png", t.trial.ability.id, name, t.number);
                t.shots.push(file.clone());
                self.pending_shots.push(self.out.join(file));
            }
        }
    }

    /// Writes the report and stops.
    fn finish(&mut self) {
        self.phase = Phase::Done;
        self.current = None;
        if let Err(e) = report::write(&self.out, &self.results, &self.missing) {
            crate::glog!("solvane: ability sweep: the report could not be written: {e}");
        } else {
            crate::glog!(
                "solvane: ability sweep: {} abilities, {} as expected, {} not; report in {}",
                self.results.len(),
                self.results
                    .iter()
                    .filter(|r| r.verdict == Verdict::Pass)
                    .count(),
                self.results
                    .iter()
                    .filter(|r| r.verdict == Verdict::Fail)
                    .count(),
                self.out.join("report.html").display()
            );
        }
    }
}

/// Whether `c` is satisfied by what the bench can set up (used by `expect`).
/// What `ex` needs before its ability is used (wounds, a fall, a chant,
/// something to cleanse, a kind its target must be, a fight or none), set on
/// the bench `b`; `far` is where a friend to be called from afar stands.
fn set_scene(host: &mut Host, b: &expect::Bench, ex: &mut Expect, far: [f32; 3]) {
    for &w in &ex.wound {
        host.bench_wound(w, WOUNDED);
    }
    if let Some(w) = ex.fell {
        host.bench_fell(w);
        if ex.release {
            host.bench_release(w);
        }
    }
    for &u in &ex.wound_units {
        let to = host.fight().max_hp(u) * WOUNDED;
        host.bench_wound_unit(u, to);
    }
    if let Some(w) = ex.far {
        let yaw = host.player(b.tester).map_or(0.0, |p| p.yaw_deg);
        host.put_player(w, far, yaw);
    }
    if ex.release_pet {
        host.bench_release_pet(b.tester);
    }
    for (unit, tags) in &ex.kinds {
        host.bench_mark(*unit, "training_kind", tags, 30.0);
    }
    if let Some((unit, tags)) = &ex.cleanse {
        host.bench_mark(*unit, expect::AFFLICTION, tags, 30.0);
    }
    if let Some((unit, share)) = ex.dummy_low {
        let hp = host.fight().unit(unit).hp();
        let to = host.fight().max_hp(unit) * share;
        if hp > to {
            host.bench_wound_unit(unit, to);
        }
    }
    if ex.calm {
        host.bench_calm();
    }
    for &d in &ex.provoke {
        host.bench_provoke(d, b.tester);
        if ex.threat > 0.0 {
            host.bench_threat(d, b.tester, ex.threat);
        }
    }
    if let Some(d) = ex.chant {
        ex.chanting = host.bench_chant(d);
    }
    for &(u, r) in &ex.drain {
        host.bench_pool(u, r, 0.4);
    }
    if ex.attune {
        host.bench_attune_all(b.tester);
    }
    let target = ex.target;
    host.apply_intent(b.tester, Intent::Target(target.map(|u| u as u32)));
}

pub(crate) fn condition_kinds(c: &Condition, out: &mut Vec<Condition>) {
    match c {
        Condition::Any { of } => {
            if let Some(first) = of.iter().find(|c| expect::can_arrange(c)).or(of.first()) {
                condition_kinds(first, out);
            }
        }
        Condition::All { of } => of.iter().for_each(|c| condition_kinds(c, out)),
        other => out.push(other.clone()),
    }
}

/// Whether an ability's target is a friend.
pub(crate) fn friendly(ab: &Ability) -> bool {
    ab.target == TargetKind::Ally
}

/// The network a portal ability opens onto.
pub(crate) fn portal_network(ab: &Ability) -> Option<TravelNetwork> {
    ab.effects.portal.as_ref().map(|p| p.network)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::OpenGround;
    use std::sync::OnceLock;

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| {
            Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        })
    }

    /// The sweep without a window: the host's own ticks, flat ground, no
    /// pictures. Classes from `SOLVANE_SWEEP_CLASSES` (default all), the
    /// report in `SOLVANE_SWEEP_OUT` (default target/ability-sweep).
    fn run(classes: Vec<String>, only: Vec<String>, out: PathBuf) -> Sweep {
        let r = rules();
        let mut sweep = Sweep::new(r, classes, only, out).unwrap();
        let mut host = Host::new(r, OpenGround, "Downs", vec![]);
        let tester = host
            .join_as("Tester", sweep.first_kit(), [0.0; 3], 0.0)
            .unwrap();
        // A node of each network far off, for the portals to open onto.
        let node = |id: &str, network, x: f32| crate::host::TravelNode {
            id: id.into(),
            name: id.into(),
            network,
            at: [x, 400.0],
            door: [x, 0.0, 396.0],
            door_yaw: 0.0,
            broken: false,
        };
        host.set_travel_nodes(vec![
            node(
                "bench_spire",
                solvane_rules::data::TravelNetwork::WaySpires,
                300.0,
            ),
            node(
                "bench_circle",
                solvane_rules::data::TravelNetwork::StarCircles,
                -300.0,
            ),
        ])
        .unwrap();
        let ground = |_: f32, _: f32| 0.0;
        let mut now = 0.0f32;
        while !sweep.done() {
            host.tick();
            for e in host.take_events() {
                sweep.saw(&e.event, tester);
            }
            now += 0.05;
            sweep.step(&mut host, tester, now, &ground).unwrap();
            sweep.take_shots();
            assert!(
                now < 4.0 * 3600.0,
                "the sweep never ended: {}",
                sweep.status_line()
            );
        }
        sweep
    }

    #[test]
    #[ignore = "slow: uses every ability of every class on the bench"]
    fn every_ability_does_what_its_data_says_on_the_bench() {
        let list = |key: &str| -> Vec<String> {
            std::env::var(key)
                .map(|v| {
                    v.split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default()
        };
        let out = std::env::var("SOLVANE_SWEEP_OUT")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/ability-sweep")
            });
        let sweep = run(
            list("SOLVANE_SWEEP_CLASSES"),
            list("SOLVANE_SWEEP_ONLY"),
            out,
        );
        let failed: Vec<String> = (sweep.results().iter())
            .filter(|r| r.verdict == Verdict::Fail)
            .map(|r| format!("{}: {}", r.class, r.ability))
            .collect();
        assert!(
            failed.is_empty(),
            "{} not as expected (see {}): {failed:?}",
            failed.len(),
            sweep.out().display()
        );
    }
}
