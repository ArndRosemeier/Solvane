//! Somebody plays this unit: not the rotation, which sees everything at once
//! and never errs, but a person with a rotation in their hands. They take
//! things in a moment late, choose the wrong enemy now and then, keep a second
//! enemy busy, step back from a heavy blow, heal a friend and run when it goes badly.
//!
//! The simulator's groups ([`crate::skirmish`]) are played by people. The game
//! and the duels never make one.
use super::{Fight, UnitId};
use crate::data::{Ability, Cc, MovementFx, Periodic, Stat, StatusDef, TargetKind, Who};
use crate::fight::pet_orders::PetCommand;
use crate::fight::Side;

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
    /// Since when each step of the rotation was called for.
    seen: Vec<Option<f32>>,
    crowd: Option<f32>,
    danger: Option<f32>,
    friend_hurt: Option<f32>,
    /// Since when a blow is on its way that a few steps back would let miss.
    swung_at: Option<f32>,
    /// When they noticed that they need somebody else to fight.
    turning: Option<f32>,
    was_casting: bool,
    next_at: f32,
    running: bool,
}

impl Person {
    pub fn new(hands: Hands, focus: Focus, runs_below: Option<f32>) -> Self {
        Person {
            hands,
            focus,
            runs_below,
            seen: Vec::new(),
            crowd: None,
            danger: None,
            friend_hurt: None,
            swung_at: None,
            turning: None,
            was_casting: false,
            next_at: 0.0,
            running: false,
        }
    }

    /// Whether what has been so since `since` was there long enough to be noticed.
    fn noticed(&self, since: Option<f32>, now: f32) -> bool {
        since.is_some_and(|t| now - t >= self.hands.reaction_s)
    }
}

/// Keeps `since` as long as `so` holds.
fn keep(since: &mut Option<f32>, so: bool, now: f32) {
    *since = so.then(|| since.unwrap_or(now));
}

impl Ability {
    /// The hold it puts on an enemy so that somebody can leave it standing:
    /// a sleep or a root, never a charm.
    pub fn parks(&self) -> Option<&StatusDef> {
        let holds = |s: &&StatusDef| s.on == Who::Target && matches!(s.cc, Some(Cc::Root | Cc::Mez));
        self.effects.statuses.iter().find(holds)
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

    /// Asleep, or rooted where it reaches nobody.
    fn parked(&self, foe: UnitId) -> bool {
        let reach = self.units[foe].sheet.reach + 0.5;
        self.has_cc(foe, Cc::Mez)
            || self.has_cc(foe, Cc::Root)
                && self.units[foe].sheet.behaviour.preferred_range <= reach
                && self.units[foe].target.is_none_or(|t| self.gap(foe, t) > reach)
    }

    /// Whom somebody fights now, chosen a moment after the last one fell.
    pub(super) fn person_turns(&mut self, id: UnitId) {
        let Some(mut p) = self.people.remove(&id) else { return };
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

    /// One moment of somebody at the keys.
    pub(super) fn person_acts(&mut self, id: UnitId) {
        let Some(mut p) = self.people.remove(&id) else { return };
        self.look_round(id, &mut p);
        self.press(id, &mut p);
        self.people.insert(id, p);
    }

    fn look_round(&self, id: UnitId, p: &mut Person) {
        let (u, now) = (&self.units[id], self.t);
        let steps = &u.sheet.rotation;
        p.seen.resize(steps.len(), None);
        for (since, step) in p.seen.iter_mut().zip(steps) {
            keep(since, step.when.iter().all(|c| self.check(id, u.target, c)), now);
        }
        let share = |o: UnitId| self.units[o].hp / self.max_hp(o);
        keep(&mut p.crowd, u.engaged && self.attackers(id).iter().filter(|&&f| !self.parked(f)).count() > 1, now);
        keep(&mut p.danger, p.runs_below.is_some_and(|b| share(id) < b), now);
        let hurt = |o: &UnitId| *o != id && self.units[*o].alive && share(*o) < 0.7;
        keep(&mut p.swung_at, self.steps_back_from(id).is_some(), now);
        keep(&mut p.friend_hurt, self.people.keys().any(hurt), now);
    }

    fn press(&mut self, id: UnitId, p: &mut Person) {
        if !p.running && p.noticed(p.danger, self.t) {
            p.running = true;
            self.stop_cast(id);
        }
        if self.units[id].cast.is_some() {
            p.was_casting = true;
            return;
        }
        if std::mem::take(&mut p.was_casting) {
            p.next_at = self.t + p.hands.pause_s;
        }
        if self.disabled(id) || self.t < p.next_at {
            return;
        }
        if p.running {
            self.press_running(id);
            return;
        }
        self.send_pet(id);
        if self.steps_back(id, p) {
            return;
        }
        if p.noticed(p.friend_hurt, self.t) && self.press_heal(id)
            || p.noticed(p.crowd, self.t) && self.press_park(id)
        {
            return;
        }
        let steps = self.units[id].sheet.rotation.clone();
        let target = self.units[id].target;
        // A blow at a sleeper wakes it: only somebody's mistake, or the last one left.
        let asleep = |f: &Self| f.attackers(id).iter().any(|&o| f.has_cc(o, Cc::Mez));
        for (step, since) in steps.iter().zip(&p.seen) {
            if !p.noticed(*since, self.t) || !self.rotation_allows(id, step) {
                continue;
            }
            let wakes = self.units[id].ability(&step.ability).is_some_and(|a| a.aoe.as_ref().is_some_and(|a| a.hits_mezzed));
            if !(wakes && asleep(self)) && self.use_ability(id, &step.ability, target).is_ok() {
                return;
            }
        }
    }

    /// The pet goes for whoever its owner fights.
    fn send_pet(&mut self, id: UnitId) {
        let Some(t) = self.selected_foe(id).filter(|&t| !self.has_cc(t, Cc::Mez)) else { return };
        if self.pet_of(id).is_some_and(|pet| self.units[pet].target != Some(t)) {
            self.command_pet(id, PetCommand::Attack);
        }
    }

    /// Puts an enemy they do not fight now to sleep, or roots it out of reach.
    fn press_park(&mut self, id: UnitId) -> bool {
        let own = self.units[id].target;
        let others: Vec<_> = self.attackers(id).into_iter().filter(|&f| Some(f) != own && !self.parked(f)).collect();
        let ways: Vec<_> = self.units[id].sheet.abilities.iter().filter(|a| a.parks().is_some()).cloned().collect();
        for f in others {
            for a in &ways {
                let hold = a.parks().expect("only these were kept");
                // A root holds nobody who strikes from there.
                let far = self.gap(f, self.units[f].target.unwrap_or(id)) > self.units[f].sheet.reach + 1.5;
                let use_it = !self.units[f].sheet.immune_to(hold) && (hold.cc == Some(Cc::Mez) || far);
                if use_it && self.use_ability(id, &a.id, Some(f)).is_ok() {
                    return true;
                }
            }
        }
        false
    }

    /// Heals the friend who is worst off, with what they have for that.
    fn press_heal(&mut self, id: UnitId) -> bool {
        let share = |o: UnitId| self.units[o].hp / self.max_hp(o);
        let worst = (self.people.keys().copied())
            .filter(|&o| self.units[o].alive)
            .min_by(|&a, &b| share(a).total_cmp(&share(b)));
        let Some(friend) = worst.filter(|&o| o != id) else { return false };
        let heals: Vec<_> = (self.units[id].sheet.abilities.iter())
            .filter(|a| a.target == TargetKind::Ally && a.effects.heal.is_some())
            .map(|a| a.id.clone())
            .collect();
        heals.iter().any(|a| self.use_ability(id, a, Some(friend)).is_ok())
    }

    /// On the run they use what gets them away and nothing else.
    fn press_running(&mut self, id: UnitId) {
        let near = self.attackers(id).into_iter().min_by(|&a, &b| self.distance(id, a).total_cmp(&self.distance(id, b)));
        let ways: Vec<_> = self.units[id].sheet.abilities.iter().filter(|a| a.helps_running()).cloned().collect();
        for a in ways {
            let on = if a.target == TargetKind::Enemy { near } else { Some(id) };
            let Some(on) = on else { continue };
            let already = a.effects.statuses.iter().any(|s| self.status_remaining(on, &s.id).is_some());
            if !already && self.use_ability(id, &a.id, Some(on)).is_ok() {
                return;
            }
        }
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
        p.noticed(p.swung_at, self.t) && self.units[id].cast.is_none() && self.can_follow(id)
    }

    /// Where somebody goes by their own will: away for good, or out of the way
    /// of a blow. `false`: they go for their enemy as a rotation does.
    pub(super) fn person_moves(&mut self, id: UnitId) -> bool {
        let Some(p) = self.people.get(&id) else { return false };
        let dir = if p.running {
            // Back the way they came, which is where nobody waits.
            [-1.0, 0.0, 0.0]
        } else if let Some(from) = self.steps_back_from(id).filter(|_| self.steps_back(id, p)) {
            let d = self.toward(id, from);
            [-d[0], 0.0, -d[2]]
        } else {
            return false;
        };
        if self.can_follow(id) {
            self.shift(id, dir, self.speed(id) * self.dt);
        }
        true
    }
}
