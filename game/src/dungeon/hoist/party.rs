//! Passenger routes for followers. A bot has a party seat and a private
//! copy of the authoritative clock. It never advances the chain itself.
use super::{clock::Run, *};
use crate::intent::PlayerId;

impl Host {
    /// Arriving clients still need to stream the machine. Give them the
    /// same permanent floor as a player loading a mid-ride save.
    pub fn hoist_landing(&self, who: PlayerId) -> Option<[f32; 3]> {
        let feet = self.player(who)?.feet;
        let run = self.hoist_runs.iter().find(|r| r.inside(feet))?;
        Some(
            self.landings
                .get(&who)
                .copied()
                .filter(|&p| run.valid_landing(p))
                .unwrap_or_else(|| run.retreat()),
        )
    }
}

#[derive(Default)]
pub(crate) struct Transfer {
    route: Option<(Vec3, Leg)>,
    destination: Option<f32>,
}

#[derive(Clone, Copy)]
enum Leg {
    Waiting(Vec3),
    Aboard(usize),
}

fn car(phase: Phase, feet: Vec3) -> Option<usize> {
    if feet.x.abs() > 2.45 {
        return None;
    }
    (0..CAGES).filter(|i| *i != FREIGHT).find(|&i| {
        let at = phase.at(i);
        (feet.z - at.z).abs() < 2. && (-0.65..3.2).contains(&(feet.y - at.y))
    })
}

fn station(q: Vec3) -> Option<f32> {
    LEVELS.into_iter().find(|h| (q.y - h).abs() < 0.6)
}

impl Transfer {
    pub(crate) fn follow(
        &mut self,
        host: &Host,
        me: PlayerId,
        following: bool,
    ) -> Option<[f32; 3]> {
        let p = host.player(me)?;
        let leader = host.player(PlayerId(0))?;
        if !host.fight().unit(p.unit).alive() {
            self.route = None;
            return None;
        }
        let follow = following && host.fight().unit(leader.unit).alive();
        let prior = self.route.take();
        if prior.is_none() {
            self.destination = None;
        }
        let run = if let Some((origin, _)) = prior {
            host.hoist_runs.iter().find(|r| r.at(origin))?
        } else {
            if !follow
                || (leader.feet[1] - p.feet[1]).abs() >= 5.
                || host.fight().distance(leader.unit, p.unit) >= 18.
            {
                return None;
            }
            host.hoist_runs.iter().find(|r| r.inside(leader.feet))?
        };
        let tick = host.tick_count();
        let phase = run.phase(tick);
        let origin = Vec3::from_array(run.origin);
        let target = run.local(leader.feet);
        let own = run.local(p.feet);
        let riding = car(phase, target);
        let seat = me.0 as usize;
        let leg = match prior {
            Some((_, leg)) => leg,
            None => {
                let Some(i) = riding else {
                    return run.escort(leader.feet, seat, tick);
                };
                if car(phase, own) == Some(i) {
                    Leg::Aboard(i)
                } else {
                    let y = station(own)?;
                    let side = if target.z < 0. { -R } else { R };
                    Leg::Waiting(v(0., y, side))
                }
            }
        };
        // Once the hero steps off, follow to that landing. An order to
        // stay cancels a queue immediately, or exits at the next safe stop.
        // The hero can leave the shaft while we are still a cage behind.
        if riding.is_some() || !follow {
            self.destination = None;
        } else if run.inside(leader.feet) && target.x < -2.45 {
            self.destination = station(target).or(self.destination);
        }
        let goal = self.destination;
        let cancelled = !follow || (goal.is_none() && !run.inside(leader.feet));
        let wait_point =
            |at: Vec3| (origin + at + v(-4.6, 0., (seat as f32 - 2.) * 1.1)).to_array();
        let i = match leg {
            Leg::Waiting(at) => {
                if cancelled || goal == Some(at.y) {
                    return None;
                }
                if phase.lift < 0.95 || phase.warning || !phase.admits(at) {
                    self.route = Some((origin, leg));
                    return Some(wait_point(at));
                }
                car(phase, at)?
            }
            Leg::Aboard(i) => i,
        };
        let deck = phase.at(i);
        let exit = cancelled || goal.is_some_and(|y| (deck.y - y).abs() < 0.1);
        if exit && phase.docked(deck) && phase.lift > 0.95 {
            return Some(wait_point(deck));
        }
        self.route = Some((origin, Leg::Aboard(i)));
        let anchor = if riding == Some(i) {
            leader.feet
        } else {
            (origin + deck).to_array()
        };
        run.escort(anchor, seat, tick)
    }
}

impl Run {
    pub(crate) fn escort(self, leader: [f32; 3], seat: usize, tick: u64) -> Option<[f32; 3]> {
        let p = self.local(leader);
        let side = if seat % 2 == 1 { -1. } else { 1. };
        let row = (seat.saturating_sub(1) / 2).min(2) as f32;
        let offset = if p.x.abs() < 2.45 && p.z.abs() < R + 2. && (-46.0..=15.).contains(&p.y) {
            let phase = self.phase(tick);
            let deck = phase.at(car(phase, p)?);
            // Three followers use separate corners. Keep the corner
            // closest to the human free, even while turning under the sump.
            let seats = [
                v(-1.15, 0., -0.89),
                v(-1.15, 0., 0.89),
                v(1.15, 0., -0.89),
                v(1.15, 0., 0.89),
            ];
            let taken = usize::from(p.x > 0.) * 2 + usize::from(p.z > deck.z);
            let free = seat.saturating_sub(1) % 3;
            deck + seats[free + usize::from(free >= taken)]
        } else if self.inside(leader)
            && p.x < -2.45
            && p.z.abs() < 7.6
            && LEVELS.iter().any(|y| (p.y - y).abs() < 0.5)
        {
            let width = if p.x < -20. { 3.3 } else { 7. };
            v(
                (p.x - 1. - row).max(-38.),
                p.y,
                (p.z + side * 0.8).clamp(-width, width),
            )
        } else if p.z > 8. && p.z < 16. && self.inside(leader) {
            v(p.x, p.y, (p.z + side * 0.48).clamp(8.5, 15.5))
        } else {
            return None;
        };
        Some((Vec3::from_array(self.origin) + offset).to_array())
    }
}
