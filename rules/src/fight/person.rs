//! Somebody plays this unit: not the rotation, which sees everything at once
//! and never errs, but a person with a rotation in their hands. They take
//! things in a moment late, choose the wrong enemy now and then, keep a second
//! enemy busy, step back from a heavy blow, heal a friend and run when it goes badly.
//!
//! The simulator's groups ([`crate::skirmish`]) are played by people. The game
//! and the duels never make one.
use super::{Fight, UnitId};
use crate::data::{Ability, Cc, Condition, MovementFx, Periodic, Stat, StatusDef, TargetKind, Who};
use crate::fight::pet_orders::PetCommand;
use crate::fight::Side;
use solvane_base::flat;

/// How well somebody plays (`data/simulation.json` `hands`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hands {
    /// Seconds until they act on something new: a cast to interrupt, their
    /// own health running low, a target that died.
    pub reaction_s: f32,
    /// Seconds between the end of one cast and the start of the next.
    pub pause_s: f32,
    /// How often they pick an enemy without thinking, 0 to 1.
    pub wrong_target: f32,
}

impl Hands {
    /// Sees all, at once, and never errs.
    pub const PERFECT: Hands = Hands { reaction_s: 0.0, pause_s: 0.0, wrong_target: 0.0 };
}

/// Whom they mean to fight first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Focus {
    /// Whoever has the least health left: fewer blades soonest.
    #[default]
    Weakest,
    Nearest,
    /// Whoever heals or strengthens the others, then the weakest.
    Helpers,
    Strongest,
}

/// One player's hands and what they have taken in so far.
#[derive(Clone, Debug)]
pub struct Person {
    pub hands: Hands,
    pub focus: Focus,
    /// Runs once their health is below this share, and does not come back.
    pub runs_below: Option<f32>,
    /// The room they fight in: its corners in x and z. Whoever runs leaves it.
    pub room: Option<[[f32; 2]; 2]>,
    /// Which way they walk round their enemies, and until when they keep to it.
    heading: Option<([f32; 3], f32)>,
    /// Since when each step of the rotation was called for.
    seen: Vec<Option<f32>>,
    crowd: Option<f32>,
    danger: Option<f32>,
    friend_hurt: Option<f32>,
    /// Since when a blow is on its way that a few steps back would let miss.
    swung_at: Option<f32>,
    /// Since when they stand on ground that hurts them, or will in a moment.
    burnt: Option<f32>,
    /// Since when a cast at them needs their eyes, or their back.
    eyed: Option<f32>,
    /// When they noticed that they need somebody else to fight.
    turning: Option<f32>,
    was_casting: bool,
    /// The enemies' health when last looked at, and when it last changed.
    foes_hp: f32,
    hurt_at: f32,
    next_at: f32,
    running: bool,
}

impl Person {
    pub fn new(hands: Hands, focus: Focus, runs_below: Option<f32>, room: Option<[[f32; 2]; 2]>) -> Self {
        Person {
            hands,
            focus,
            runs_below,
            room,
            heading: None,
            seen: Vec::new(),
            crowd: None,
            danger: None,
            friend_hurt: None,
            swung_at: None,
            burnt: None,
            eyed: None,
            turning: None,
            was_casting: false,
            foes_hp: f32::INFINITY,
            hurt_at: 0.0,
            next_at: 0.0,
            running: false,
        }
    }

    /// Whether what has been so since `since` was there long enough to be noticed.
    fn noticed(&self, since: Option<f32>, now: f32) -> bool {
        since.is_some_and(|t| now - t >= self.hands.reaction_s)
    }
}

/// An ability somebody would use now, and on whom.
pub(super) type Wish = (String, Option<UnitId>);

/// How far ahead of their chasers somebody walks who fights from afar (s).
const AHEAD_S: f32 = 3.0;

/// When nobody was hurt for so long, somebody in good health stops walking
/// round and finishes it by hand (s).
const SPENT_S: f32 = 6.0;

/// The place in `room` nearest to `at`.
pub(crate) fn within([min, max]: [[f32; 2]; 2], at: [f32; 3]) -> [f32; 3] {
    [at[0].clamp(min[0], max[0]), at[1], at[2].clamp(min[1], max[1])]
}

/// Keeps `since` as long as `so` holds.
fn keep(since: &mut Option<f32>, so: bool, now: f32) {
    *since = so.then(|| since.unwrap_or(now));
}

impl Ability {
    /// The hold it puts on an enemy so that somebody can leave it standing:
    /// a sleep or a root, never a charm.
    pub fn parks(&self) -> Option<&StatusDef> {
        // (A fear that may fail is too dear to try on somebody they do not fight.)
        let holds = |s: &&StatusDef| {
            s.on == Who::Target
                && (matches!(s.cc, Some(Cc::Root | Cc::Mez)) || s.cc == Some(Cc::Fear) && s.certain())
        };
        self.effects.statuses.iter().find(holds)
    }

    /// What makes an enemy too slow to follow: a root or a snare.
    fn slows(&self) -> Option<&StatusDef> {
        let slow = |s: &&StatusDef| {
            s.on == Who::Target
                && (s.cc == Some(Cc::Root) || s.mods.iter().any(|m| m.stat == Stat::MoveSpeedPct && m.value <= -0.25))
        };
        self.effects.statuses.iter().find(slow)
    }

    /// Hurts whom it is used on, at once or bit by bit.
    fn harms(&self) -> bool {
        self.effects.damage.is_some()
            || self.effects.statuses.iter().any(|s| matches!(s.periodic, Some(Periodic::Damage { .. })))
    }

    /// Serves others of its side, so that whoever has it is worth killing first.
    fn serves_others(&self) -> bool {
        let others = |w: Who| matches!(w, Who::Party | Who::Allies);
        let fx = &self.effects;
        self.target == TargetKind::Ally
            || fx.heal.as_ref().is_some_and(|h| others(h.on))
            || fx.statuses.iter().any(|s| {
                others(s.on)
                    || matches!(&s.periodic, Some(Periodic::Pulse { effects, .. })
                        if effects.statuses.iter().any(|s| others(s.on)))
            })
    }

    /// Helps whoever runs: faster feet, a step away, an enemy held or slowed,
    /// or a whole fight that forgets them. Read off what it does.
    fn helps_running(&self) -> bool {
        let fx = &self.effects;
        let forget = fx.threat.as_ref().is_some_and(|t| t.wipe);
        let away = fx.movement.as_ref().is_some_and(|m: &MovementFx| m.self_move < 0.0 || m.knockback > 0.0);
        let speeds = |s: &StatusDef, up: bool| {
            s.mods.iter().any(|m| m.stat == Stat::MoveSpeedPct && (m.value > 0.0) == up && m.value != 0.0)
        };
        let status = fx.statuses.iter().any(|s| match s.on {
            Who::Target if self.target == TargetKind::Enemy => {
                speeds(s, false) || matches!(s.cc, Some(Cc::Root | Cc::Mez | Cc::Fear | Cc::Stun))
            }
            _ => speeds(s, true),
        });
        let on_the_run = self.cast <= 0.0 || self.cast_while_moving;
        forget || on_the_run && (away || status)
    }
}

impl Fight<'_> {
    /// From now on `person` plays `id`.
    pub fn play(&mut self, id: UnitId, person: Person) {
        self.people.insert(id, person);
    }

    /// Whether whoever plays `id` has turned to run.
    pub fn runs(&self, id: UnitId) -> bool {
        self.people.get(&id).is_some_and(|p| p.running)
    }

    /// The living enemies in the fight.
    fn attackers(&self, id: UnitId) -> Vec<UnitId> {
        (0..self.units.len())
            .filter(|&o| self.units[o].engaged && self.units[o].side == Side::Mobs && self.can_target_foe(id, o))
            .collect()
    }

    /// It has to come close to strike.
    fn by_hand(&self, foe: UnitId) -> bool {
        self.units[foe].sheet.behaviour.preferred_range <= self.units[foe].sheet.reach + 0.5
    }

    /// Asleep, or rooted where it reaches nobody.
    fn parked(&self, foe: UnitId) -> bool {
        let reach = self.units[foe].sheet.reach + 0.5;
        self.has_cc(foe, Cc::Mez)
            || self.has_cc(foe, Cc::Root)
                && self.by_hand(foe)
                && self.units[foe].target.is_none_or(|t| self.gap(foe, t) > reach)
    }

    /// Whom somebody fights now, chosen a moment after the last one fell.
    pub(super) fn person_turns(&mut self, id: UnitId) {
        let Some(mut p) = self.people.remove(&id) else { return };
        self.turns_round(id, &mut p);
        let foes = self.attackers(id);
        let awake: Vec<_> = foes.iter().copied().filter(|&f| !self.parked(f)).collect();
        let left = if awake.is_empty() { &foes } else { &awake };
        let stays = self.units[id].target.is_some_and(|t| left.contains(&t));
        keep(&mut p.turning, !stays && !left.is_empty(), self.t);
        if p.noticed(p.turning, self.t) && !p.running {
            let blind = p.hands.wrong_target > 0.0 && self.rng.chance(p.hands.wrong_target);
            let next = if blind {
                Some(foes[(self.rng.next_u64() % foes.len() as u64) as usize])
            } else {
                self.first_choice(id, p.focus, left)
            };
            if let Some(t) = next {
                self.set_target(id, t);
            }
            p.turning = None;
        }
        self.people.insert(id, p);
    }

    /// Turns their back on a stare, or their face to whoever comes from
    /// behind, while it lasts. Otherwise they look at whom they fight.
    fn turns_round(&mut self, id: UnitId, p: &mut Person) {
        let turn = self.wants_turned(id);
        keep(&mut p.eyed, turn.is_some(), self.t);
        let yaw = turn.filter(|_| p.noticed(p.eyed, self.t));
        self.set_yaw(id, yaw);
    }

    /// Whom somebody with a clear head takes on first. A party strikes
    /// together: the others help whoever comes first in it.
    fn first_choice(&self, id: UnitId, focus: Focus, foes: &[UnitId]) -> Option<UnitId> {
        let lead = self.people.keys().copied().find(|&o| o < id && self.units[o].alive);
        if let Some(t) = lead.and_then(|l| self.units[l].target).filter(|t| foes.contains(t)) {
            return Some(t);
        }
        let serves = |f: UnitId| self.units[f].sheet.abilities.iter().any(|a| a.serves_others());
        let rank = |f: UnitId| match focus {
            Focus::Weakest => (false, self.units[f].hp),
            Focus::Nearest => (false, self.distance(id, f)),
            Focus::Helpers => (!serves(f), self.units[f].hp),
            Focus::Strongest => (false, -self.units[f].hp),
        };
        foes.iter().copied().min_by(|&a, &b| {
            let ((a0, a1), (b0, b1)) = (rank(a), rank(b));
            a0.cmp(&b0).then(a1.total_cmp(&b1))
        })
    }

    /// One moment of somebody at the keys: what they would use now and on
    /// whom, best first. [`Fight::decide`] uses the first that works.
    pub(super) fn person_wishes(&mut self, id: UnitId) -> Vec<Wish> {
        let Some(mut p) = self.people.get(&id).cloned() else { return Vec::new() };
        self.look_round(id, &mut p);
        let wishes = self.wishes(id, &mut p);
        self.people.insert(id, p);
        wishes
    }

    /// Whether `c` holds, or shows already that it will: somebody who means to
    /// break a cast at its end gets ready from its start.
    fn sees_coming(&self, id: UnitId, target: Option<UnitId>, c: &Condition) -> bool {
        match c {
            Condition::TargetCastEndsWithin { .. } => self.check(id, target, &Condition::TargetCasting),
            Condition::Any { of } => of.iter().any(|c| self.sees_coming(id, target, c)),
            _ => self.check(id, target, c),
        }
    }

    fn look_round(&self, id: UnitId, p: &mut Person) {
        let (u, now) = (&self.units[id], self.t);
        let steps = &u.sheet.rotation;
        p.seen.resize(steps.len(), None);
        for (since, step) in p.seen.iter_mut().zip(steps) {
            keep(since, step.when.iter().all(|c| self.sees_coming(id, u.target, c)), now);
        }
        let share = |o: UnitId| self.units[o].hp / self.max_hp(o);
        let foes_hp = self.attackers(id).iter().map(|&f| self.units[f].hp).sum();
        if foes_hp != p.foes_hp || share(id) < 0.5 {
            (p.foes_hp, p.hurt_at) = (foes_hp, now);
        }
        keep(&mut p.crowd, u.engaged && self.attackers(id).iter().filter(|&&f| !self.parked(f)).count() > 1, now);
        keep(&mut p.danger, p.runs_below.is_some_and(|b| share(id) < b), now);
        let hurt = |o: &UnitId| *o != id && self.units[*o].alive && share(*o) < 0.7;
        keep(&mut p.swung_at, self.steps_back_from(id).is_some(), now);
        keep(&mut p.burnt, self.bad_ground(id).is_some(), now);
        keep(&mut p.friend_hurt, self.people.keys().any(hurt), now);
    }

    fn wishes(&mut self, id: UnitId, p: &mut Person) -> Vec<Wish> {
        if !p.running && p.noticed(p.danger, self.t) {
            p.running = true;
            self.stop_cast(id);
        }
        if self.units[id].cast.is_some() {
            p.was_casting = true;
            return Vec::new();
        }
        if std::mem::take(&mut p.was_casting) {
            p.next_at = self.t + p.hands.pause_s;
        }
        if self.disabled(id) || self.t < p.next_at {
            return Vec::new();
        }
        if p.running {
            return self.ways_to_run(id);
        }
        self.send_pet(id);
        if self.steps_back(id, p) {
            return Vec::new();
        }
        let mut wishes = Vec::new();
        if p.noticed(p.friend_hurt, self.t) {
            self.ways_to_heal(id, &mut wishes);
        }
        if p.noticed(p.crowd, self.t) {
            self.ways_to_park(id, &mut wishes);
            self.ways_to_slow(id, &mut wishes);
        }
        // A blow at a sleeper wakes it: only somebody's mistake, or the last one left.
        let asleep = self.attackers(id).iter().any(|&o| self.has_cc(o, Cc::Mez));
        for (step, since) in self.units[id].sheet.rotation.iter().zip(&p.seen) {
            let wakes = asleep
                && (self.units[id].ability(&step.ability))
                    .is_some_and(|a| a.aoe.as_ref().is_some_and(|a| a.hits_mezzed));
            if p.noticed(*since, self.t) && !wakes {
                if let Some((ability, on)) = self.step_wish(id, step) {
                    wishes.push((ability.to_string(), on));
                }
            }
        }
        wishes
    }

    /// The pet goes for whoever its owner fights.
    fn send_pet(&mut self, id: UnitId) {
        let Some(t) = self.selected_foe(id).filter(|&t| !self.has_cc(t, Cc::Mez)) else { return };
        if self.major_pets(id).any(|pet| self.units[pet].target != Some(t)) {
            self.command_pet(id, PetCommand::Attack);
        }
    }

    /// An enemy they do not fight now put to sleep, or rooted out of reach.
    fn ways_to_park(&self, id: UnitId, wishes: &mut Vec<Wish>) {
        let u = &self.units[id];
        let others = self.attackers(id).into_iter().filter(|&f| Some(f) != u.target && !self.parked(f));
        for f in others {
            let foe = &self.units[f];
            // A root holds nobody who strikes from there, unless they then walk off.
            let far = self.by_hand(f) && (self.kites(id, f) || self.gap(f, foe.target.unwrap_or(id)) > foe.sheet.reach + 1.5);
            for a in &u.sheet.abilities {
                // Sung over a whole room it reaches those who are near enough.
                let reaches = a.target == TargetKind::Enemy
                    || a.aoe.as_ref().is_some_and(|o| self.gap(id, f) <= o.radius);
                let holds = a.parks().is_some_and(|s| self.takes_hold(f, s) && (s.cc != Some(Cc::Root) || far));
                // Who is too slow already is held for the harm it does, or not at all.
                let pays = !(self.kites(id, f) && self.slower(id, f)) || a.harms();
                if holds && reaches && pays {
                    wishes.push((a.id.clone(), Some(f)));
                }
            }
        }
    }

    /// Worth a try on `foe`: it has it not yet, and is neither immune nor so used to this kind of hold
    /// that it shrugs it off soon (`combat.json` cc `dr_steps`).
    fn takes_hold(&self, foe: UnitId, hold: &StatusDef) -> bool {
        let foe = &self.units[foe];
        let used_to_it = hold.cc.and_then(|cc| foe.dr.get(&cc)).is_some_and(|&(since, times)| {
            times >= 2 && self.t - since <= self.rules.combat.cc.dr_window
        });
        let has_it = foe.statuses.iter().any(|on| on.def.id == hold.id);
        !foe.sheet.immune_to(hold) && !used_to_it && !has_it
    }

    /// A root or a sleep (and what little may come with it), on somebody immune to it: a class's rotation that waits
    /// for the hold to stick would cast it for ever.
    pub(super) fn wastes_a_hold(&self, id: UnitId, ability: &str) -> bool {
        let Some(foe) = self.units[id].target else { return false };
        self.units[id].sheet.abilities.iter().find(|a| a.id == ability).is_some_and(|a| {
            a.target == TargetKind::Enemy
                && a.effects.damage.is_none()
                && a.parks().is_some_and(|hold| self.units[foe].sheet.immune_to(hold))
        })
    }

    /// Whoever fights by keeping away needs every chaser slower than they are.
    fn ways_to_slow(&self, id: UnitId, wishes: &mut Vec<Wish>) {
        for f in self.chasers(id).into_iter().filter(|&f| self.kites(id, f) && !self.slower(id, f)) {
            let slows = |a: &&std::sync::Arc<Ability>| a.target == TargetKind::Enemy && a.slows().is_some_and(|s| self.takes_hold(f, s));
            wishes.extend(self.units[id].sheet.abilities.iter().filter(slows).map(|a| (a.id.clone(), Some(f))));
        }
    }

    /// Awake enemies that run after `id` to strike it by hand. Keeping away
    /// from one that shoots or casts helps nobody.
    fn chasers(&self, id: UnitId) -> Vec<UnitId> {
        (self.attackers(id).into_iter())
            .filter(|&f| self.by_hand(f))
            .filter(|&f| self.units[f].target == Some(id) && !self.has_cc(f, Cc::Mez) && !self.has_cc(f, Cc::Fear))
            .collect()
    }

    /// `id` can get away from `f` on foot.
    fn slower(&self, id: UnitId, f: UnitId) -> bool {
        !self.can_move(f) || self.disabled(f) || self.speed(f) < 0.8 * self.speed(id)
    }

    /// All who are after `id` are slower, and it fights by keeping away: seconds
    /// until the first of them can strike.
    fn time_ahead(&self, id: UnitId) -> Option<f32> {
        let chasers = self.chasers(id);
        let ahead = |f: UnitId| {
            let way = (self.gap(id, f) - self.units[f].sheet.reach).max(0.0);
            // One that is held now comes at a slow walk later.
            way / self.speed(f).clamp(2.0, self.speed(id).max(2.0))
        };
        let walks = !chasers.is_empty() && chasers.iter().all(|&f| self.slower(id, f)) && chasers.iter().any(|&f| self.kites(id, f));
        walks.then(|| chasers.into_iter().map(ahead).fold(f32::INFINITY, f32::min))
    }

    /// No time for this cast: whoever comes would arrive before it is done.
    pub(super) fn person_must_move(&self, id: UnitId, ability: &str) -> bool {
        let Some(a) = self.units[id].ability(ability).filter(|a| a.cast > 0.0 && !a.cast_while_moving) else { return false };
        let cast = a.cast / (1.0 + self.haste(id, Stat::SpellHaste));
        self.can_follow(id) && self.time_ahead(id).is_some_and(|t| t < cast + 0.3)
    }

    /// The best way on for somebody who keeps ahead of slower enemies: past
    /// them along the wall rather than into the corner.
    fn way_round(&self, id: UnitId, p: &Person) -> Option<[f32; 3]> {
        if self.t - p.hurt_at > SPENT_S {
            return None;
        }
        self.time_ahead(id).filter(|t| *t < AHEAD_S)?;
        if let Some((way, _)) = p.heading.filter(|(_, until)| self.t < *until) {
            return Some(way);
        }
        let from = self.units[id].pos;
        let chasers = self.chasers(id);
        let nearest = |at: [f32; 3]| {
            let far = |&f: &UnitId| flat::dist(at, self.units[f].pos) - self.units[f].sheet.reach;
            chasers.iter().map(far).fold(f32::INFINITY, f32::min)
        };
        let far = self.speed(id) * 2.5;
        let worth = |way: [f32; 3]| {
            let at = |share: f32| {
                let to = [from[0] + way[0] * far * share, from[1], from[2] + way[2] * far * share];
                p.room.map_or(to, |r| within(r, to))
            };
            // What is passed closely on the way strikes.
            let passed = nearest(at(0.2)).min(nearest(at(0.4))).min(nearest(at(0.6)));
            nearest(at(1.0)) + 4.0 * (passed - 1.0).min(0.0)
        };
        (0..16)
            .map(|i| flat::Turn::deg(i as f32 * 22.5).to_world([0.0, 1.0]))
            .map(|[x, z]| [x, 0.0, z])
            .max_by(|&a, &b| worth(a).total_cmp(&worth(b)))
    }

    /// A heal for the friend who is worst off, with what they have for that.
    fn ways_to_heal(&self, id: UnitId, wishes: &mut Vec<Wish>) {
        let share = |o: UnitId| self.units[o].hp / self.max_hp(o);
        let worst = (self.people.keys().copied())
            .filter(|&o| self.units[o].alive)
            .min_by(|&a, &b| share(a).total_cmp(&share(b)));
        let Some(friend) = worst.filter(|&o| o != id) else { return };
        let heals = |a: &&std::sync::Arc<Ability>| a.target == TargetKind::Ally && a.effects.heal.is_some();
        wishes.extend(self.units[id].sheet.abilities.iter().filter(heals).map(|a| (a.id.clone(), Some(friend))));
    }

    /// On the run they use what gets them away and nothing else.
    fn ways_to_run(&self, id: UnitId) -> Vec<Wish> {
        let near = self.attackers(id).into_iter().min_by(|&a, &b| self.distance(id, a).total_cmp(&self.distance(id, b)));
        let mut wishes = Vec::new();
        for a in self.units[id].sheet.abilities.iter().filter(|a| a.helps_running()) {
            let Some(on) = (if a.target == TargetKind::Enemy { near } else { Some(id) }) else { continue };
            if !a.effects.statuses.iter().any(|s| self.status_remaining(on, &s.id).is_some()) {
                wishes.push((a.id.clone(), Some(on)));
            }
        }
        wishes
    }

    /// Who winds up a blow at `id` that it can still get out of reach of. Out
    /// of sight would do as well, but there is nothing here to stand behind.
    fn steps_back_from(&self, id: UnitId) -> Option<UnitId> {
        (0..self.units.len()).find(|&o| {
            self.units[o].cast.as_ref().is_some_and(|c| {
                let missing = self.cast_range(o, &c.ability) + 1.0 - self.gap(o, id);
                c.target == id && c.ability.dodgeable && missing < self.speed(id) * (c.ends - self.t)
            })
        })
    }

    fn steps_back(&self, id: UnitId, p: &Person) -> bool {
        let away = p.noticed(p.swung_at, self.t) || p.noticed(p.burnt, self.t);
        away && self.units[id].cast.is_none() && self.can_follow(id)
    }

    /// Where somebody goes by their own will: away for good, out of the way of
    /// a blow, or round enemies who are slower. `false`: they go for their
    /// enemy as a rotation does.
    pub(super) fn person_moves(&mut self, id: UnitId) -> bool {
        let Some(p) = self.people.get(&id) else { return false };
        if !self.can_follow(id) {
            return true;
        }
        let mut round = None;
        let dir = if p.running {
            // Back the way they came, which is where nobody waits.
            [-1.0, 0.0, 0.0]
        } else if let Some(patch) = self.bad_ground(id).filter(|_| self.steps_back(id, p)) {
            // Off it by the shortest way.
            let off = self.units[id].pos[0] - patch.at[0];
            [if off > 0.0 { 1.0 } else { -1.0 }, 0.0, 0.0]
        } else if let Some(from) = self.steps_back_from(id).filter(|_| self.steps_back(id, p)) {
            let d = self.toward(id, from);
            [-d[0], 0.0, -d[2]]
        } else if let Some(way) = self.way_round(id, p) {
            round = Some(way);
            way
        } else {
            return false;
        };
        let now = self.t;
        if let Some(p) = self.people.get_mut(&id) {
            if round.is_none() {
                p.heading = None;
            } else if p.heading.is_none_or(|(_, until)| now >= until) {
                p.heading = round.map(|way| (way, now + 0.5));
            }
        }
        let room = self.people.get(&id).filter(|p| !p.running).and_then(|p| p.room);
        self.shift(id, dir, self.speed(id) * self.dt);
        if let Some(room) = room {
            self.units[id].pos = within(room, self.units[id].pos);
        }
        true
    }
}
