//! Send a checkpoint on arrival, brake, release and retirement. Between
//! changes everybody derives the chain's position from the same host tick.
use super::*;
use crate::host::TICK_HZ;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Run {
    origin: [f32; 3],
    start: u64,
    held: Option<u64>,
}
impl Run {
    pub(super) fn elapsed(self, tick: u64, d: &Drive) -> f32 {
        let cycle = (d.period() * TICK_HZ * CAGES as f32).round() as u64;
        (self.held.unwrap_or(tick).saturating_sub(self.start) % cycle) as f32 / TICK_HZ
    }
    pub(super) fn at(self, o: Vec3) -> bool {
        self.origin == o.to_array()
    }
    fn stop(&mut self, tick: u64, d: &Drive, blocked: bool) {
        if let Some(t) = self.held {
            if !blocked {
                self.start += tick - t;
                self.held = None;
            }
        } else if blocked {
            let now = d.sample(self.elapsed(tick - 1, d));
            let next = d.sample(self.elapsed(tick, d));
            if now.lift > 0. && next.lift < now.lift {
                self.held = Some(tick - 1);
            }
        }
    }
    fn local(self, p: [f32; 3]) -> Vec3 {
        Vec3::from_array(p) - Vec3::from_array(self.origin)
    }
    pub(crate) fn inside(self, p: [f32; 3]) -> bool {
        let q = self.local(p);
        q.x > -39. && q.x < 22. && q.z.abs() < 17. && (-37.0..=18.).contains(&q.y)
    }
    // A disconnected rider has no reservation. Save a point on permanent
    // rock before the lip so even a cold start has a floor underfoot.
    pub(crate) fn retreat(self) -> [f32; 3] {
        (Vec3::from_array(self.origin) - Vec3::X * 43.).to_array()
    }
    pub(crate) fn escort(self, leader: [f32; 3], seat: usize) -> Option<[f32; 3]> {
        let p = self.local(leader);
        let side = if seat % 2 == 1 { -1. } else { 1. };
        let row = (seat.saturating_sub(1) / 2).min(2) as f32;
        let offset = if p.x.abs() < 2.45 && p.z.abs() < R + 2. && (-30.0..=15.).contains(&p.y) {
            v(
                -1.2 + 1.15 * row,
                p.y,
                p.z + if p.z.abs() > R + 0.6 {
                    -p.z.signum() * 0.9
                } else {
                    side * 0.68
                },
            )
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
pub(crate) fn update(host: &mut Host) {
    let tick = host.tick_count();
    for i in 0..host.hoists.len() {
        let (o, d) = &host.hoists[i];
        let current = host.hoist_runs.iter().position(|run| run.at(*o));
        let mut active = false;
        let mut blocked = false;
        for (_, p) in host.population_players() {
            let q = Vec3::from_array(p.feet) - *o;
            active |= q.length_squared() < 155. * 155.;
            if crossing(q) {
                if let Some(k) = current {
                    blocked |= d
                        .sample(host.hoist_runs[k].elapsed(tick - 1, d))
                        .occupied(q);
                }
            }
        }
        match (active, current) {
            (true, None) => host.hoist_runs.push(Run {
                origin: o.to_array(),
                start: tick,
                held: None,
            }),
            (false, Some(k)) => {
                host.hoist_runs.swap_remove(k);
            }
            (true, Some(k)) => host.hoist_runs[k].stop(tick, d, blocked),
            _ => {}
        }
    }
}
