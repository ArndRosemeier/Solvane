//! How the fight is shown: the moment each event is presented, and the seam
//! where spell effects hook in.
//!
//! The rules settle a blow the instant a swing or an ability goes off. The
//! eye wants the blow when the weapon lands and the bolt when it arrives,
//! so the [`Stage`] holds impact events back: a swing's hit until the
//! swing clip's blow, a spell's hit until it has flown `Used.distance` at
//! [`BOLT_MPS`]. Everything that shows an impact (the log, sounds, flinches,
//! numbers, effects) reads the staged stream; the HUD's bars read the rules.
//!
//! [`on_event`] is the seam for spell effects (owned by the spell-effects
//! thread, `data/fx.json`): it is called once per event, in the order the
//! stage presents them, with each unit's body.

use crate::host::{Event, Stamped};
use engine::prelude::*;
use solvane_rules::fight::{Cause, FightEvent};
use solvane_rules::UnitId;
use std::collections::BTreeMap;

/// How fast spells fly when nothing else says (m/s).
pub const BOLT_MPS: f32 = 25.0;

/// One unit's body, for effects: its entity, whether it is alive, and how
/// tall it stands (metres; the chest is about 0.7 of it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub entity: EntityId,
    pub alive: bool,
    pub height_m: f32,
}

/// Every unit's body this frame.
#[derive(Default)]
pub struct Bodies {
    pub units: BTreeMap<UnitId, Body>,
}

impl Bodies {
    pub fn get(&self, unit: UnitId) -> Option<Body> {
        self.units.get(&unit).copied()
    }
}

/// Spell effects for one event. The spell-effects thread fills this in:
/// launch on `Used` / `CastStarted`, impact on `Hit` / `Healed` /
/// `Missed`, auras on `StatusOn` / `StatusOff`. Keep it one call per event.
pub fn on_event(_world: &mut World, _event: &FightEvent, _bodies: &Bodies) {}

/// Holds impact events until they should be seen.
#[derive(Default)]
pub struct Stage {
    queue: Vec<(f32, u64, Event)>,
    serial: u64,
}

/// What the stage needs to know about a unit to time its blows.
pub trait Timing {
    /// Seconds from the start of `unit`'s swing to the blow.
    fn swing_hit_s(&self, unit: UnitId) -> f32;
    /// Seconds from `unit` using `ability` at `distance_m` to the impact.
    fn ability_hit_s(&self, unit: UnitId, ability: &str, distance_m: f32) -> f32;
}

impl Stage {
    /// Takes this tick's events at `now` (seconds).
    pub fn push(&mut self, events: Vec<Stamped>, now: f32, timing: &impl Timing) {
        // The delay for each (user, cause) set by the swing or use before it.
        let mut delays: BTreeMap<(UnitId, String), f32> = BTreeMap::new();
        for s in events {
            let delay = match &s.event {
                Event::Fight(fe) => match fe {
                    FightEvent::Swing { unit, .. } => {
                        delays.insert((*unit, String::new()), timing.swing_hit_s(*unit));
                        0.0
                    }
                    FightEvent::Used {
                        unit,
                        ability,
                        distance,
                        ..
                    } => {
                        delays.insert(
                            (*unit, ability.clone()),
                            timing.ability_hit_s(*unit, ability, *distance),
                        );
                        0.0
                    }
                    FightEvent::Hit { user, cause, .. }
                    | FightEvent::Missed { user, cause, .. }
                    | FightEvent::Healed { user, cause, .. } => delay_of(&delays, *user, cause),
                    FightEvent::StatusOn { from, .. } => {
                        // A status an ability puts on lands with its blow.
                        delays
                            .iter()
                            .filter(|((u, k), _)| *u == *from && !k.is_empty())
                            .map(|(_, d)| *d)
                            .fold(0.0, f32::max)
                    }
                    // A death waits for the blow that killed.
                    FightEvent::Died { killer, .. } => delays
                        .iter()
                        .filter(|((u, _), _)| u == killer)
                        .map(|(_, d)| *d)
                        .fold(0.0, f32::max),
                    _ => 0.0,
                },
                _ => 0.0,
            };
            self.serial += 1;
            self.queue.push((now + delay, self.serial, s.event));
        }
    }

    /// The events due by `now`, in the order they are seen.
    pub fn due(&mut self, now: f32) -> Vec<Event> {
        self.queue
            .sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let n = self.queue.iter().take_while(|(t, ..)| *t <= now).count();
        self.queue.drain(..n).map(|(.., e)| e).collect()
    }

    pub fn pending(&self) -> usize {
        self.queue.len()
    }
}

fn delay_of(delays: &BTreeMap<(UnitId, String), f32>, user: UnitId, cause: &Cause) -> f32 {
    let key = match cause {
        Cause::Swing => String::new(),
        Cause::Ability(a) => a.clone(),
        Cause::Status(_) => return 0.0,
    };
    delays.get(&(user, key)).copied().unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_rules::fight::MissKind;

    struct T;
    impl Timing for T {
        fn swing_hit_s(&self, _: UnitId) -> f32 {
            0.4
        }
        fn ability_hit_s(&self, _: UnitId, _: &str, d: f32) -> f32 {
            d / BOLT_MPS
        }
    }

    fn st(e: FightEvent) -> Stamped {
        Stamped {
            tick: 0,
            event: Event::Fight(e),
        }
    }

    #[test]
    fn blows_wait_for_the_swing_and_bolts_for_their_flight() {
        let (a, b): (UnitId, UnitId) = (0, 1);
        let mut stage = Stage::default();
        stage.push(
            vec![
                st(FightEvent::Swing { unit: a, target: b }),
                st(FightEvent::Hit {
                    user: a,
                    target: b,
                    amount: 5.0,
                    crit: false,
                    blocked: false,
                    cause: Cause::Swing,
                    dtype: solvane_rules::data::DamageType::Slash,
                }),
                st(FightEvent::Used {
                    unit: b,
                    ability: "bolt".into(),
                    target: a,
                    distance: 20.0,
                }),
                st(FightEvent::Missed {
                    user: b,
                    target: a,
                    kind: MissKind::Resist,
                    cause: Cause::Ability("bolt".into()),
                }),
            ],
            10.0,
            &T,
        );
        let now: Vec<_> = stage.due(10.0);
        assert_eq!(now.len(), 2, "the swing and the use show at once");
        assert!(stage.due(10.39).is_empty());
        assert!(matches!(
            stage.due(10.4)[..],
            [Event::Fight(FightEvent::Hit { .. })]
        ));
        assert!(stage.due(10.7).is_empty());
        assert!(matches!(
            stage.due(10.8)[..],
            [Event::Fight(FightEvent::Missed { .. })]
        ));
        assert_eq!(stage.pending(), 0);
    }
}
