//! Optional scenarios on the private host. No demonstration setup, scripted
//! player actions, world credit or free charges. Only landed outcomes count.
use super::*;
use solvane_rules::data::{LessonOutcome, OpeningTrial, TrialFinish};
use solvane_rules::fight::Cause;

pub(super) struct Trial {
    spec: &'static OpeningTrial,
    next: usize,
    pet_first: bool,
    withdrew: bool,
    echo: bool,
    shield: f32,
    verdict: Option<Result<String, String>>,
}

impl Drill {
    pub(crate) fn trial(&self) -> Option<&'static OpeningTrial> {
        self.trial.as_ref().map(|t| t.spec)
    }

    pub(crate) fn offered_trial(&self) -> Option<&'static OpeningTrial> {
        let class = &self.original.as_ref()?.kit.class;
        let s = self
            .host
            .rules()
            .class(class)
            .ok()?
            .opening_trial
            .as_ref()?;
        let me = self.host.player(self.tester)?.unit;
        let knows = |id: &String| self.host.fight().unit(me).ability(id).is_some();
        (s.actions.contains(&self.ability.id) && s.actions.iter().all(knows)).then_some(s)
    }

    pub(crate) fn challenge(&mut self) {
        let Some(spec) = self.offered_trial() else {
            return;
        };
        self.restart(false);
        if self.refused.is_some() || self.practicing() {
            return;
        }
        let me = self.host.player(self.tester).unwrap().unit;
        let count = if spec.finish == TrialFinish::Separate {
            2
        } else {
            1
        };
        self.cast.foes = self.bench.dummies[..count].to_vec();
        self.cast.friends.clear();
        for w in self.bench.warriors {
            self.host.put_player(w, self.at(AWAY, 0.), 0.);
        }
        self.host
            .put_player(self.tester, self.at(DUMMIES[0].0 - spec.gap_m, 0.), 0.);
        for (i, d) in self.bench.dummies.into_iter().enumerate() {
            let (z, x) = if i < count { DUMMIES[i] } else { (AWAY, 0.) };
            self.host.bench_move_dummy(d, self.at(z, x));
            if i < count && !spec.calm {
                self.host.bench_face(d, self.tester, false);
            }
        }
        if spec.wounded {
            self.host.bench_wound(self.tester, 0.42);
        }
        self.host
            .apply_intent(self.tester, Intent::Target(Some(self.cast.foes[0] as u32)));
        self.host
            .apply_intent(self.tester, Intent::AutoAttack(false));
        // A new sheet starts its counted pools empty. Never use bench_ready
        // here: that supplies the resources for a Watch demonstration.
        debug_assert!(self.host.fight().unit(me).alive());
        self.host.take_events();
        self.practice = Some("Your turn".into());
        self.trial = Some(Trial {
            spec,
            next: 0,
            pet_first: false,
            withdrew: false,
            echo: false,
            shield: 0.,
            verdict: None,
        });
    }

    pub(crate) fn reset_attempt(&mut self) {
        if self.trial.is_some() {
            self.challenge();
        } else {
            self.restart(true);
        }
    }

    pub(super) fn verdict(&self) -> Option<String> {
        Some(match self.trial.as_ref()?.verdict.as_ref()? {
            Ok(note) => format!("Challenge complete · {note}"),
            Err(note) => note.clone(),
        })
    }

    pub(crate) fn trial_progress(&self) -> Option<(usize, usize)> {
        let t = self.trial.as_ref()?;
        let extra = usize::from(matches!(
            t.spec.finish,
            TrialFinish::Withdraw | TrialFinish::Absorb | TrialFinish::Drain
        ));
        let total = t.spec.actions.len() + extra;
        let done = if t.verdict.as_ref().is_some_and(Result::is_ok) {
            total
        } else {
            t.next
        };
        Some((done, total))
    }

    pub(crate) fn back_step(&mut self) {
        let Some(t) = self.trial.as_mut().filter(|t| t.spec.step) else {
            return;
        };
        let Some(p) = self.host.player(self.tester) else {
            return;
        };
        let fight = self.host.fight();
        let d = self.cast.foes[0];
        let mut feet = p.feet;
        if fight.unit(p.unit).casting()
            || (fight.distance(p.unit, d) >= 9. && t.next < t.spec.actions.len())
            || feet[2] - 4. < self.origin[2] - 5.
        {
            return;
        }
        feet[2] -= 4.;
        t.withdrew = t.next > 0;
        if t.spec.finish == TrialFinish::Withdraw
            && t.next == t.spec.actions.len()
            && fight
                .unit(d)
                .statuses(fight.time())
                .any(|(s, _, _, from)| from == p.unit && s.cc == Some(Cc::Root))
        {
            t.verdict = Some(Ok("You gained room before the root broke.".into()));
        }
        self.host.put_player(self.tester, feet, 0.);
    }

    pub(super) fn trial_tick(&mut self) {
        let Some(t) = self.trial.as_mut().filter(|t| t.verdict.is_none()) else {
            return;
        };
        let Some(p) = self.host.player(self.tester) else {
            return;
        };
        let fight = self.host.fight();
        let d = self.cast.foes[0];
        if t.spec.finish == TrialFinish::Withdraw && t.next == 1 && fight.distance(p.unit, d) > 2. {
            let mut at = fight.unit(d).pos();
            at[2] -= 3.0 * TICK_S;
            self.host.bench_move_dummy(d, at);
        } else if t.spec.finish == TrialFinish::Absorb
            && self.ticked >= 4.
            && self.ticked < 4. + TICK_S
        {
            self.host.bench_face(d, self.tester, true);
        }
    }

    pub(super) fn trial_event(&mut self, event: &Event) {
        let Event::Fight(e) = event else { return };
        let Some(t) = self.trial.as_mut().filter(|t| t.verdict.is_none()) else {
            return;
        };
        let Some(p) = self.host.player(self.tester) else {
            return;
        };
        let me = p.unit;
        let fight = self.host.fight();
        let spec = t.spec;
        let class = self.host.rules().class(&p.kit.class).unwrap();
        let foe = self.cast.foes[0];
        let status = |id: &str| {
            class.first_lessons.iter().find_map(|l| match &l.outcome {
                LessonOutcome::Status(s) if l.ability == id => Some(s.as_str()),
                _ => None,
            })
        };
        if spec.finish == TrialFinish::PetLead {
            if let FightEvent::Hit {
                user,
                target,
                amount,
                ..
            } = e
            {
                if *target == foe && *amount > 0. {
                    if Some(*user) == fight.pet_of(me) && fight.unit(foe).target() == Some(*user) {
                        t.pet_first = true;
                    } else if *user == me && !t.pet_first {
                        t.verdict = Some(Err(
                            "You drew the first blow. Reset and send your pet first.".into(),
                        ));
                    }
                }
            }
        }
        let Some(action) = spec.actions.get(t.next) else {
            match spec.finish {
                TrialFinish::Absorb => {
                    let Some(id) = status(&spec.actions[0]) else {
                        return;
                    };
                    if matches!(e,FightEvent::Hit {user,target,..} if *user==foe && *target==me) {
                        let blocked = t.shield - fight.unit(me).shield_left(id);
                        if blocked > 0. {
                            t.verdict =
                                Some(Ok(format!("Your shield absorbed {blocked:.1} damage.")));
                        }
                    }
                }
                TrialFinish::Drain
                    if matches!(e,FightEvent::Healed {user,target,cause:Cause::Status(id),amount,..}
                    if *user==me && *target==me && *amount>0. && status(&spec.actions[1])==Some(id.as_str())) =>
                {
                    t.verdict = Some(Ok("Your next blow restored health.".into()));
                }
                _ => {}
            }
            return;
        };
        // A missed opener consumes stealth and commits the player to combat.
        // Another Hide needs a fresh encounter, unlike a missed builder.
        if spec.calm
            && spec.finish == TrialFinish::Sequence
            && t.next == 1
            && matches!(e, FightEvent::Missed { user, cause: Cause::Ability(id), status: None, .. }
                if *user == me && id == action)
        {
            t.verdict = Some(Err(
                "Your opener missed. Reset to try again from hiding.".into()
            ));
            return;
        }
        let lesson = class.first_lessons.iter().find(|l| l.ability == *action);
        if let FightEvent::CastStarted {
            unit,
            ability,
            target,
            ..
        } = e
        {
            if *unit == me && *ability == *action {
                t.echo = lesson
                    .is_some_and(|l| l.when.iter().all(|c| fight.check(me, Some(*target), c)));
            }
        }
        let last = t.next + 1 == spec.actions.len();
        let landed = match spec.finish {
            TrialFinish::Song => match e {
                FightEvent::Hit {
                    user,
                    target,
                    cause: Cause::Status(id),
                    amount,
                    ..
                } if !last => {
                    *user == me
                        && *target == foe
                        && *amount > 0.
                        && status(action) == Some(id.as_str())
                }
                FightEvent::Healed {
                    user,
                    target,
                    cause: Cause::Status(id),
                    amount,
                    ..
                } if last => {
                    *user == me
                        && *target == me
                        && *amount > 0.
                        && status(action) == Some(id.as_str())
                }
                _ => false,
            },
            TrialFinish::PetLead if last && spec.wounded => {
                matches!(e,FightEvent::Healed {user,target,cause:Cause::Ability(id),amount,..} if *user==me && *target==me && id==action && *amount>0.)
            }
            _ => match lesson {
                Some(l) if l.outcome == LessonOutcome::Summon => {
                    matches!(e,FightEvent::Used{unit,ability,..} if *unit==me && ability==action && fight.pet_of(me).is_some())
                }
                Some(l) => l.landed(me, e),
                None => {
                    matches!(e,FightEvent::Hit{user,cause:Cause::Ability(id),amount,..} if *user==me && id==action && *amount>0.)
                }
            },
        };
        if !landed {
            return;
        }
        let spare = || {
            matches!(e, FightEvent::Hit { target, .. } if self.cast.foes.iter().any(|&u|
            u != *target && fight.unit(u).statuses(fight.time())
                .any(|(s,_,_,from)| from == me && s.cc == Some(Cc::Mez))))
        };
        if last
            && ((spec.step && spec.finish == TrialFinish::Sequence && !t.withdrew)
                || spec.hold.as_ref().is_some_and(|id| !fight.has_tag(foe, id))
                || (spec.finish == TrialFinish::Separate && !spare())
                || (spec.finish == TrialFinish::PetLead && !t.pet_first)
                || (lesson.is_some_and(|l| l.outcome == LessonOutcome::Heal)
                    && fight.unit(me).ability(action).is_some_and(|a| a.cast > 0.)
                    && !t.echo))
        {
            t.verdict = Some(Err(
                "The opening passed. Reset to try a different timing.".into()
            ));
            return;
        }
        t.next += 1;
        if !last && spec.finish == TrialFinish::Song {
            self.host.bench_wound(self.tester, 0.42);
        } else if last {
            match spec.finish {
                TrialFinish::Absorb => {
                    t.shield = fight
                        .unit(me)
                        .shield_left(status(action).unwrap_or_default())
                }
                TrialFinish::Drain | TrialFinish::Withdraw => {}
                _ => t.verdict = Some(Ok("Reset to try another approach.".into())),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::drill;
    use super::*;
    use solvane_rules::fight::PetCommand;
    use solvane_rules::test_rules as rules;

    // Drive only the public controls. Wait for a landed effect before advancing
    // and repeat a builder when the spender isn't affordable yet.
    fn attempt(d: &mut Drill, spec: &OpeningTrial) -> bool {
        let me = d.host.player(d.tester).unwrap().unit;
        let mut moved = false;
        for i in 0..600 {
            let t = d.trial.as_ref().unwrap();
            if t.verdict.is_some() {
                break;
            }
            let f = d.host.fight();
            if i % 6 == 0 && !f.unit(me).casting() {
                let n = t.next;
                if !moved
                    && spec.step
                    && (n == spec.actions.len() || (n == 1 && spec.finish != TrialFinish::Withdraw))
                {
                    d.back_step();
                    moved = true;
                } else if !moved && spec.finish == TrialFinish::Separate && n == 1 {
                    d.practice_input(Intent::TabTarget);
                    moved = true;
                } else if spec.finish == TrialFinish::PetLead && n > 0 && !t.pet_first {
                    if !moved {
                        d.practice_input(Intent::Pet(PetCommand::Attack));
                        moved = true;
                    }
                } else if n < spec.actions.len() || spec.finish == TrialFinish::Drain {
                    let ready = |id: &&String| {
                        f.ability_states(me)
                            .any(|(a, s)| a.id == **id && s.usable && !s.active)
                    };
                    if let Some(action) = spec
                        .actions
                        .get(n)
                        .filter(ready)
                        .or_else(|| {
                            spec.actions
                                .get(n.saturating_sub(1))
                                .filter(ready)
                                .filter(|_| {
                                    n > 0
                                        && !matches!(
                                            spec.finish,
                                            TrialFinish::Song | TrialFinish::PetLead
                                        )
                                })
                        })
                        .or_else(|| {
                            (n == spec.actions.len())
                                .then_some(&spec.actions[0])
                                .filter(ready)
                        })
                    {
                        d.practice_input(Intent::UseAbility(action.clone()));
                    }
                }
            }
            d.step(TICK_S);
        }
        d.trial_progress()
            .is_some_and(|(done, total)| done == total)
    }

    #[test]
    fn waking_the_only_sleeper_cannot_pass_the_pair_challenge() {
        let mut d = drill("enchanter", 1, "mesmerize");
        d.challenge();
        for action in ["mesmerize", "mind_fracture"] {
            d.practice_input(Intent::UseAbility(action.into()));
            for _ in 0..40 {
                d.step(TICK_S);
            }
        }
        assert!(
            d.verdict().is_some_and(|s| s.contains("Reset")),
            "{:?}",
            d.feedback()
        );
        assert_eq!(d.trial.as_ref().unwrap().next, 1);
        d.reset_attempt();
        assert_eq!(d.trial.as_ref().unwrap().next, 0);
        assert!(d.verdict().is_none());
    }

    #[test]
    #[ignore = "slow: exercise all fourteen private fights"]
    fn every_opening_trial_is_solvable_on_a_fresh_character() {
        assert_eq!(rules().classes.len(), 14);
        for (class, def) in &rules().classes {
            let spec = def.opening_trial.as_ref().unwrap();
            let mut d = drill(class, 1, &spec.actions[0]);
            d.challenge();
            for _ in 0..8 {
                if attempt(&mut d, spec) {
                    break;
                }
                d.reset_attempt();
                assert_eq!(d.trial.as_ref().unwrap().next, 0);
                assert!(d.verdict().is_none());
                assert_eq!(d.rounds(), 0);
            }
            assert!(
                d.trial_progress()
                    .is_some_and(|(done, total)| done == total),
                "{class}: {:?}",
                d.feedback()
            );
        }
    }
}
