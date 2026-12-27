//! A flight: a mob with a status tagged `takes_wing` leaves the fight, flies
//! over its foe to another open place of its lair and lands there to fight on. It is
//! never in the air without getting somewhere. The host alone picks the
//! place and leads the way; guests see the body move and [`Mob::aloft`].
//! Chasing on the wing is only a look (`bodies::wings`).
use super::{Host, Mob, MobOrder, Pos, UnitId, TICK_HZ};
use engine::prelude::Vec2;
use solvane_base::{ease::smoothstep, flat};
use solvane_rules::fight::{Posture, TAKES_WING};
use solvane_rules::world_rules::LifeAct;
use std::collections::BTreeMap;

/// The share of the way in time after which its legs come down.
const LANDS_AT: f32 = 0.72;
/// How often one that found no place looks again.
const LOOK_TICKS: u64 = 10;
/// Its landing place is about as high as its home.
const LEVEL_M: f32 = 2.0;

/// Whoever took wing, until the status that sent it is gone (one flight each).
pub(super) type Flights = BTreeMap<UnitId, Flight>;

pub(super) struct Flight {
    life: u32,
    from: Pos,
    to: Pos,
    at: u64,
    ticks: f32,
    down: bool,
}

impl Flight {
    /// How far it has come at `tick`, in time (0 to 1).
    fn done(&self, tick: u64) -> f32 {
        (tick.saturating_sub(self.at) as f32 / self.ticks).min(1.)
    }

    /// Where it is then: off slowly, down slowly.
    fn place(&self, tick: u64) -> Pos {
        let s = smoothstep(0., 1., self.done(tick));
        [0, 1, 2].map(|i| self.from[i] + (self.to[i] - self.from[i]) * s)
    }
}

impl Host {
    pub(super) fn flight_tick(&mut self) {
        let ids: Vec<UnitId> = self.flights.keys().copied().collect();
        for id in ids {
            self.fly_on(id);
        }
        if self.tick % LOOK_TICKS != 0 {
            return;
        }
        let ready = |id: &UnitId| {
            self.fight.may_take_wing(*id)
                && !self.flights.contains_key(id)
                && self.mobs.get(id).is_some_and(|m| !m.returning && m.wild.is_none())
        };
        let ready: Vec<UnitId> = self.mobs.awake().iter().copied().filter(ready).collect();
        for id in ready {
            let Some(to) = self.mobs.get(&id).and_then(|m| self.landing(m)) else { continue };
            let from = self.mobs[&id].feet;
            let ticks = flat::dist(from, to) / self.rules.ai.flight.speed_mps * TICK_HZ;
            self.routes.clear(id);
            self.fight.hold_posture(id, Some(Posture::Aloft));
            self.flights.insert(
                id,
                Flight { life: self.fight.life(id), from, to, at: self.tick, ticks, down: false },
            );
            self.set_aloft(id, true);
        }
    }

    /// Another open place of its lair, a few steps from its foe: the farthest
    /// from here (so mostly on the foe's far side) that both can see, level
    /// with its home, dry of lava and with room to land.
    fn landing(&self, m: &Mob) -> Option<Pos> {
        let spec = &self.rules.ai.flight;
        let foe = self.fight.unit(self.fight.unit(m.unit).target()?).pos();
        let round = |at: Pos, i: u32, of: u32, by: f32| {
            let (s, c) = (i as f32 / of as f32 * std::f32::consts::TAU).sin_cos();
            [at[0] + s * by, at[1], at[2] + c * by]
        };
        let open = |a, b| self.fight.open_between(a, b);
        let mut best: Option<(f32, Pos)> = None;
        for i in 0..24 {
            let (to, lava) = self.fight.footing(round(foe, i, 24, spec.from_foe_m));
            let way = flat::dist(m.feet, to);
            let [least, most] = spec.way_m;
            let in_lair = flat::dist(m.home, to) <= spec.round_home_m
                && (to[1] - m.home[1]).abs() <= LEVEL_M;
            if way < least || way > most || !in_lair || lava || best.is_some_and(|b| b.0 >= way) {
                continue;
            }
            let room = (0..8).all(|k| open(to, round(to, k, 8, spec.room_m)));
            if room && open(m.feet, to) && open(foe, to) {
                best = Some((way, to));
            }
        }
        best.map(|(_, to)| to)
    }

    /// The next step of a flight, its landing, or its end when something
    /// brings it down or the fight is over.
    fn fly_on(&mut self, id: UnitId) {
        let f = &self.flights[&id];
        let same = self.fight.life(id) == f.life && self.mobs.contains_key(&id);
        let sent = same && self.fight.unit(id).alive() && self.fight.has_tag(id, TAKES_WING);
        let (down, done) = (f.down, f.done(self.tick));
        if !down {
            let u = self.fight.unit(id);
            let goes = sent
                && u.engaged()
                && !u.charmed()
                && self.fight.can_follow(id)
                && !self.mobs[&id].returning;
            if goes && done < 1. {
                let at = f.place(self.tick);
                self.fight.set_pos(id, at);
                if done >= LANDS_AT {
                    self.set_aloft(id, false);
                }
                return;
            }
            if same {
                self.fight.hold_posture(id, None);
                self.set_aloft(id, false);
            }
        }
        if sent {
            self.flights.get_mut(&id).expect("looked up above").down = true;
        } else {
            self.flights.remove(&id);
        }
    }

    fn set_aloft(&mut self, id: UnitId, aloft: bool) {
        if let Some(m) = self.mobs.get_mut(&id) {
            m.aloft = aloft;
        }
    }

    /// Leads the body along its flight, looking where it goes.
    pub(super) fn flight_order(&mut self, unit: UnitId, dt: f32) -> Option<MobOrder> {
        let f = self.flights.get(&unit).filter(|f| !f.down && f.life == self.fight.life(unit))?;
        let m = self.mobs.get_mut(&unit)?;
        let [x, _, z] = self.fight.unit(unit).pos();
        let most = self.rules.ai.flight.speed_mps * 2.;
        let step = Vec2::new(x - m.feet[0], z - m.feet[2]) / dt.max(0.001);
        let v = step.clamp_length_max(most);
        let turn = crate::bot::angle_diff(flat::yaw_to(f.from, f.to), m.yaw_deg);
        m.yaw_deg += turn.clamp(-270. * dt, 270. * dt);
        m.speed_mps = v.length();
        Some(MobOrder {
            velocity: [v.x, 0., v.y],
            yaw_deg: m.yaw_deg,
            teleport: None,
            act: LifeAct::Idle,
            slip: None,
        })
    }
}

#[cfg(test)]
#[path = "host_flight/tests.rs"]
mod tests;
