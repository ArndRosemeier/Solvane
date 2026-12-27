//! Optional advice reads the trained kit and the hotbar's resolved recipient.
//! It never rolls resistance, reserves resources or changes combat state.
use super::*;

impl OpeningLesson {
    pub(crate) fn valid_for(&self, class: &ClassDef) -> bool {
        let Some(a) = class
            .abilities
            .iter()
            .find(|a| a.id == self.ability && a.level == 1)
        else {
            return false;
        };
        !self.description.trim().is_empty()
            && match &self.outcome {
                LessonOutcome::Hit => a.effects.damage.is_some(),
                LessonOutcome::Heal => a.effects.heal.is_some(),
                LessonOutcome::Summon => a.effects.summon.is_some(),
                LessonOutcome::Status(id) => a.effects.statuses.iter().any(|s| s.id == *id),
            }
    }

    /// The outcome describes the action, not proof the player understood it.
    pub fn landed(&self, user: UnitId, event: &FightEvent) -> bool {
        match (&self.outcome, event) {
            (
                LessonOutcome::Hit,
                FightEvent::Hit {
                    user: by,
                    cause: Cause::Ability(id),
                    amount,
                    ..
                },
            )
            | (
                LessonOutcome::Heal,
                FightEvent::Healed {
                    user: by,
                    cause: Cause::Ability(id),
                    amount,
                    ..
                },
            ) => *by == user && *amount > 0. && self.ability == *id,
            (LessonOutcome::Status(id), FightEvent::StatusOn { from, status, .. }) => {
                *from == user && id == status
            }
            _ => false,
        }
    }
}

impl Fight<'_> {
    /// A fresh private attempt keeps the preceding fight's random stream.
    /// Resetting positions must not replay the same opening miss forever.
    pub fn continue_rolls(&mut self, previous: &Self) {
        self.rng = previous.rng.clone();
    }

    fn susceptible(&self, user: UnitId, target: UnitId, status: &StatusDef) -> bool {
        let Some(cc) = status.cc else { return false };
        let u = &self.units[target];
        let rules = &self.rules.combat.cc;
        !u.sheet.immune_to(status)
            && !self.above_control_cap(user, target, cc)
            && self.cc_kept(target, cc) > 0.
            && !self.has_cc(target, cc)
            && !(self.diminishes(user, cc)
                && u.dr.get(&cc).is_some_and(|&(start, n)| {
                    self.t - start <= rules.dr_window && n as usize >= rules.dr_steps.len()
                }))
    }

    /// Only call with a ready slot. Count active opponents lazily, up to two.
    pub fn opportunity(
        &self,
        lesson: &OpeningLesson,
        user: UnitId,
        target: UnitId,
        moving: bool,
    ) -> bool {
        let me = &self.units[user];
        let Some(a) = me.ability(&lesson.ability) else {
            return false;
        };
        if (moving && a.cast > 0. && !a.cast_while_moving)
            || (self.foes(user, target) && self.has_cc(target, Cc::Mez))
            || !lesson
                .when
                .iter()
                .all(|c| self.check(user, Some(target), c))
        {
            return false;
        }
        if let LessonOutcome::Status(id) = &lesson.outcome {
            let Some(status) = a.effects.statuses.iter().find(|s| s.id == *id) else {
                return false;
            };
            if self.has_tag(target, id) {
                return false;
            }
            if let Some(cc) = status.cc {
                if !self.susceptible(user, target, status) || (cc == Cc::Mez && me.swings == Swings::On)
                {
                    return false;
                }
            }
        }
        match lesson.pressure {
            Pressure::Any => true,
            Pressure::Pet => self
                .pet_of(user)
                .is_some_and(|p| self.units[target].target == Some(p)),
            Pressure::Single | Pressure::Pair => {
                let mut threats = self.combat_refs.iter().copied().filter(|&i| {
                    let u = &self.units[i];
                    u.alive
                        && u.engaged
                        && u.target == Some(user)
                        && self.foes(user, i)
                        && !self.disabled(i)
                });
                if lesson.pressure == Pressure::Single {
                    threats.by_ref().take(2).count() == 1
                } else {
                    self.units[target].engaged
                        && !self.disabled(target)
                        && threats.any(|i| i != target)
                }
            }
        }
    }
}

impl Unit {
    /// Remaining damage absorption from this status, before the next blow.
    pub fn shield_left(&self, status: &str) -> f32 {
        self.statuses.iter().filter(|s| s.def.id == status).map(|s| s.absorb_left).sum()
    }
}
