//! One player or a small party against a group: the simulator's fights that
//! are not duels. Enemies may come at once or one after another, the players
//! are played by people ([`crate::fight::person`]), and may run.

use crate::data::Rank;
use crate::duel::{hero_sheet, new_fight, warm_up, Hero};
use crate::fight::person::{within, Focus, Hands, Person};
use crate::fight::{Fight, Floor, Metrics, Pos, Side, UnitId};
use crate::load::{LoadError, Rules};
use crate::pace::Chase;
use crate::sheet::Sheet;
use serde::Deserialize;
use solvane_base::flat;
use std::collections::BTreeMap;
use std::path::Path;

/// `data/simulation.json`: how the simulated players play and what a check asks.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Simulation {
    pub note: String,
    pub hands: BTreeMap<String, Hands>,
    pub hands_note: String,
    pub check: Check,
    pub check_note: String,
}

/// What a dungeon's check asks of every class alone.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Check {
    /// Who plays, one of `hands`.
    pub hands: String,
    /// The share of fights to win.
    pub wins: f64,
    pub fights: u32,
    pub gap_m: f32,
    pub room_m: f32,
}

impl Simulation {
    /// Reads `simulation.json` in the data folder `dir`.
    pub fn load(dir: &Path) -> Result<Self, LoadError> {
        let s: Self = solvane_base::files::read_json(&dir.join("simulation.json")).map_err(LoadError)?;
        for (id, h) in &s.hands {
            let times = [h.reaction_s, h.pause_s];
            if times.iter().any(|t| !t.is_finite() || *t < 0.0) || !(0.0..=1.0).contains(&h.wrong_target) {
                return Err(LoadError(format!("simulation.json: hands `{id}`: times from 0 and a share from 0 to 1")));
            }
        }
        s.hands(&s.check.hands)?;
        Ok(s)
    }

    pub fn hands(&self, id: &str) -> Result<Hands, LoadError> {
        let known = || self.hands.keys().cloned().collect::<Vec<_>>().join(", ");
        self.hands.get(id).copied().ok_or_else(|| LoadError(format!("unknown hands `{id}` (there are: {})", known())))
    }
}

/// What an enemy is.
#[derive(Clone, Debug, PartialEq)]
pub enum FoeKind {
    /// A family of `mobs.json` at a rank, with a trade of `mob_trades.json` or without one.
    Family { family: String, trade: Option<String>, rank: Rank },
    /// A creature or a boss of `bestiary.json`.
    Creature(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Foe {
    pub kind: FoeKind,
    /// A boss has its own.
    pub level: u32,
    /// Joins this many seconds after the pull, from as far away as the first ones.
    pub after_s: f32,
}

impl Foe {
    pub fn sheet(&self, rules: &Rules, difficulty: &str) -> Result<Sheet, LoadError> {
        match &self.kind {
            FoeKind::Family { family, trade, rank } => {
                rules.trade_sheet(family, trade.as_deref(), *rank, self.level, difficulty)
            }
            FoeKind::Creature(id) if rules.boss(id).is_ok() => rules.boss_sheet(id, difficulty),
            FoeKind::Creature(id) => {
                let def = rules.creature(id)?;
                rules.creature_sheet(def, def.rank, self.level, difficulty)
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Skirmish {
    /// The first one leads: the others strike whom they strike, and the
    /// enemies come for them first.
    pub party: Vec<Hero>,
    pub foes: Vec<Foe>,
    pub difficulty: String,
    pub hands: Hands,
    pub focus: Focus,
    /// Everybody runs once below this share of their health.
    pub runs_below: Option<f32>,
    /// Metres between the two sides when the fight starts.
    pub gap_m: f32,
    /// The sides of the room, a square; `None` is open ground. Whoever runs leaves it.
    pub room_m: Option<f32>,
    pub seed: u64,
    pub log: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Every enemy is dead and somebody lives.
    Won,
    /// The enemies that are left gave up.
    Escaped,
    Lost,
    /// Still at it when the time ran out.
    Undecided,
}

#[derive(Clone, Debug)]
pub struct Fighter {
    pub alive: bool,
    /// Share of their health left, 0 when dead.
    pub health: f32,
    /// Metres they ran, and seconds, from the moment they turned.
    pub ran_m: f32,
    pub ran_s: f32,
    pub metrics: Metrics,
}

#[derive(Clone, Debug)]
pub struct SkirmishResult {
    pub outcome: Outcome,
    pub seconds: f32,
    pub party: Vec<Fighter>,
    /// Enemies killed.
    pub killed: usize,
    pub log: Vec<String>,
}

impl SkirmishResult {
    pub fn won(&self) -> bool {
        self.outcome == Outcome::Won
    }
    /// The party's health left, as a share of all of it.
    pub fn health(&self) -> f32 {
        self.party.iter().map(|f| f.health).sum::<f32>() / self.party.len().max(1) as f32
    }
}

/// An enemy in the fight, and when it was last hurt.
struct Chaser {
    unit: UnitId,
    /// Where it stood when somebody turned to run: that far from its place it
    /// gives up, as the host's do (`ai.json` `leash`). Until then nobody left
    /// the place: who steps back all the time goes round in it.
    home: Pos,
    hp: f32,
    hurt_at: f32,
    gone: bool,
}

struct Runner {
    unit: UnitId,
    turned: Option<(Pos, f32)>,
}

/// Fights it out. The same seed gives the same fight.
pub fn skirmish(rules: &Rules, spec: &Skirmish) -> Result<SkirmishResult, LoadError> {
    if spec.party.is_empty() || spec.foes.is_empty() {
        return Err(LoadError("a skirmish needs somebody on both sides".into()));
    }
    if spec.room_m.is_some_and(|r| r < spec.gap_m) {
        return Err(LoadError(format!("the room is shorter than the {} m between the two sides", spec.gap_m)));
    }
    let mut waiting = Vec::with_capacity(spec.foes.len());
    for foe in &spec.foes {
        if !(foe.after_s >= 0.0 && foe.after_s.is_finite()) {
            return Err(LoadError(format!("an enemy joins after 0 or more seconds, not {}", foe.after_s)));
        }
        waiting.push((foe.after_s, foe.sheet(rules, &spec.difficulty)?));
    }
    waiting.sort_by(|a, b| b.0.total_cmp(&a.0));

    let mut f = new_fight(rules, spec.seed, &spec.difficulty, spec.log);
    f.set_space(Floor);
    let mut runners = Vec::new();
    for hero in &spec.party {
        let gear = rules.model_gear(&hero.class, hero.level, hero.gear)?;
        let unit = f.add_unit(hero_sheet(rules, hero, &gear, &spec.difficulty)?, Side::Players, 0.0);
        runners.push(Runner { unit, turned: None });
    }
    let heroes: Vec<UnitId> = runners.iter().map(|r| r.unit).collect();
    warm_up(&mut f, &heroes);
    let room = spec.room_m.map(|m| {
        let spare = (m - spec.gap_m) / 2.0;
        [[-spare, -m / 2.0], [spec.gap_m + spare, m / 2.0]]
    });
    for &h in &heroes {
        f.play(h, Person::new(spec.hands, spec.focus, spec.runs_below, room));
    }

    let start = f.time();
    f.engage();
    let mut chasers: Vec<Chaser> = Vec::new();
    // As long as so many duels may last.
    let limit = rules.combat.max_fight * spec.foes.len() as f32;
    let outcome = loop {
        let now = f.time() - start;
        while waiting.last().is_some_and(|(after, _)| *after <= now) {
            let (_, sheet) = waiting.pop().expect("looked at just now");
            join(&mut f, &heroes, sheet, spec.gap_m, &mut chasers);
        }
        if !heroes.iter().any(|&h| f.unit(h).alive()) {
            break Outcome::Lost;
        }
        if waiting.is_empty() && chasers.iter().all(|c| c.gone || !f.unit(c.unit).alive()) {
            break if chasers.iter().any(|c| c.gone) { Outcome::Escaped } else { Outcome::Won };
        }
        if now >= limit {
            break Outcome::Undecided;
        }
        f.step();
        // Nobody comes after somebody who is on the way out.
        if follow_runners(&f, &mut runners) {
            waiting.clear();
        } else {
            chasers.iter_mut().for_each(|c| c.home = f.unit(c.unit).pos());
            if let Some(room) = room {
                stay_in(&mut f, room);
            }
        }
        give_up(rules, &mut f, &mut chasers, room.is_none());
    };
    let end = f.time();
    Ok(SkirmishResult {
        outcome,
        seconds: end - start,
        killed: chasers.iter().filter(|c| !f.unit(c.unit).alive()).count(),
        party: runners.iter().map(|r| fighter(&f, r, end)).collect(),
        log: f.log().to_vec(),
    })
}

/// An enemy comes in from the far side and goes for the first who stands.
fn join(f: &mut Fight, heroes: &[UnitId], sheet: Sheet, gap_m: f32, chasers: &mut Vec<Chaser>) {
    let Some(&lead) = heroes.iter().find(|&&h| f.unit(h).alive()) else { return };
    // Side by side, not in one another.
    let side = [0.0, 2.0, -2.0][chasers.len() % 3];
    let at = f.unit(lead).pos();
    let home = [at[0] + gap_m, at[1], at[2] + side];
    let unit = f.add_unit(sheet, Side::Mobs, home[0]);
    f.set_pos(unit, home);
    f.aggro(unit, lead);
    chasers.push(Chaser { unit, home, hp: f.unit(unit).hp(), hurt_at: f.time(), gone: false });
}

/// Nobody goes through a wall, whatever pushed or carried them.
fn stay_in(f: &mut Fight, room: [[f32; 2]; 2]) {
    for id in 0..f.units().len() {
        let at = f.unit(id).pos();
        if within(room, at) != at {
            f.set_pos(id, within(room, at));
        }
    }
}

/// Marks where somebody turned to run.
fn follow_runners(f: &Fight, runners: &mut [Runner]) -> bool {
    let mut any = false;
    for r in runners {
        if f.runs(r.unit) {
            any = true;
            if r.turned.is_none() {
                r.turned = Some((f.unit(r.unit).pos(), f.time()));
            }
        }
    }
    any
}

/// Enemies too far from home that nobody hurt for a while turn back, and so
/// do those who have lost everybody. In a room it is the dungeon's leash.
fn give_up(rules: &Rules, f: &mut Fight, chasers: &mut [Chaser], open: bool) {
    let leash = &rules.ai.leash;
    let now = f.time();
    for c in chasers.iter_mut().filter(|c| !c.gone) {
        let u = f.unit(c.unit);
        if !u.alive() {
            continue;
        }
        if u.hp() < c.hp {
            c.hurt_at = now;
        }
        c.hp = u.hp();
        let ran = flat::dist(u.pos(), c.home);
        let from_fight = open.then_some(ran);
        let chase = Chase { from_home: ran, from_fight, unhurt_s: now - c.hurt_at };
        if leash.lets_go(u.sheet().pace.as_ref(), chase) || !f.has_opponent(c.unit) {
            f.reset(c.unit);
            c.gone = true;
        }
    }
}

fn fighter(f: &Fight, r: &Runner, end: f32) -> Fighter {
    let u = f.unit(r.unit);
    let (ran_m, ran_s) = r.turned.map_or((0.0, 0.0), |(x, t)| (flat::dist(u.pos(), x), end - t));
    Fighter {
        alive: u.alive(),
        health: if u.alive() { u.hp() / f.max_hp(r.unit) } else { 0.0 },
        ran_m,
        ran_s,
        metrics: u.metrics.clone(),
    }
}
