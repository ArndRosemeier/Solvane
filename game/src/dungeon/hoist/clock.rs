//! Send a checkpoint on arrival, brake, release and retirement. Between
//! changes everybody derives the chain's position from the same host tick.
use super::*;
use crate::host::TICK_HZ;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Run {
    pub(super) origin: [f32; 3],
    start: u64,
    cycle: Cycle,
    held: Option<u64>,
    #[serde(default)]
    pub(super) furnace: bool,
}
impl Run {
    pub fn elapsed(self, tick: u64) -> f32 {
        let cycle = (self.cycle.period() * TICK_HZ * CAGES as f32).round() as u64;
        (self.held.unwrap_or(tick).saturating_sub(self.start) % cycle) as f32 / TICK_HZ
    }
    pub(crate) fn at(self, o: Vec3) -> bool {
        self.origin == o.to_array()
    }
    pub(super) fn phase(self, tick: u64) -> Phase {
        Cycle {
            furnace: self.furnace,
            ..self.cycle
        }
        .sample(self.elapsed(tick))
    }
    fn stop(&mut self, tick: u64, blocked: bool) {
        if let Some(t) = self.held {
            if !blocked {
                self.start += tick - t;
                self.held = None;
            }
        } else if blocked {
            let now = self.phase(tick - 1);
            let next = self.phase(tick);
            if now.lift > 0. && next.lift < now.lift {
                self.held = Some(tick - 1);
            }
        }
    }
    pub(super) fn local(self, p: [f32; 3]) -> Vec3 {
        Vec3::from_array(p) - Vec3::from_array(self.origin)
    }
    pub(crate) fn inside(self, p: [f32; 3]) -> bool {
        let q = self.local(p);
        q.x > -39. && q.x < 22. && q.z.abs() < 17. && (-53.0..=18.).contains(&q.y)
    }
    // A disconnected rider has no reservation. Save a point on permanent
    // rock before the lip so even a cold start has a floor underfoot.
    pub(crate) fn retreat(self) -> [f32; 3] {
        (Vec3::from_array(self.origin) - Vec3::X * 43.).to_array()
    }
}
use solvane_rules::passage::Bounds;
impl Run {
    pub(crate) fn bounds(self, tick: u64) -> impl Iterator<Item = Bounds> {
        let origin = Vec3::from_array(self.origin);
        let phase = self.phase(tick);
        let pad = move |p: Vec3, x: f32, z: f32| Bounds {
            low: (origin + p - v(x, 0.65, z)).to_array(),
            high: (origin + p + v(x, 3.2, z)).to_array(),
        };
        LEVELS
            .into_iter()
            .map(move |y| pad(v(-5., y, 0.), 3., 7.7))
            .chain(
                (0..CAGES)
                    .filter(|i| *i != FREIGHT)
                    .map(move |i| pad(phase.at(i), 2.45, 1.9)),
            )
    }
    pub(crate) fn valid_landing(self, p: [f32; 3]) -> bool {
        let q = self.local(p);
        q.x == -43. && q.z == 0. && LEVELS.contains(&q.y) && (q.y != FURNACE || self.furnace)
    }
    fn landing(self, q: Vec3) -> Option<[f32; 3]> {
        if q.x > -3.46 || q.x < -39. || q.z.abs() > if q.x < -22. { 4. } else { 7.7 } {
            return None;
        }
        let y = LEVELS
            .into_iter()
            .find(|y| (q.y - y).abs() < 0.45 && (*y != FURNACE || self.furnace))?;
        Some((Vec3::from_array(self.retreat()) + Vec3::Y * y).to_array())
    }
    // With both leaves raised the sweep is a straight line along a
    // reserved strip of plate. Only the rider and the jambs can obstruct it.
    fn clear_point(self, host: &Host, who: crate::intent::PlayerId, q: Vec3) -> Option<[f32; 3]> {
        let y = LEVELS.into_iter().find(|y| (q.y - y).abs() < 0.5)?;
        if (q.z.abs() - R).abs() > 1.48 {
            return None;
        }
        let x = if q.x < -2.45 { -4.45 } else { -0.9 };
        let dst = Vec3::from_array(self.origin) + v(x, y, q.z);
        for (id, p) in host.population_players() {
            let b = Vec3::from_array(p.feet);
            let near = b.with_x(b.x.clamp(
                dst.x.min(q.x + self.origin[0]),
                dst.x.max(q.x + self.origin[0]),
            ));
            if id != who
                && (near - b).length_squared() + (b.y - dst.y).powi(2) + (b.z - dst.z).powi(2)
                    < 0.85 * 0.85
            {
                return None;
            }
        }
        Some(dst.to_array())
    }
}

/// The Engine carries the rider. The host checks both directions through
/// the aperture, including motion reports skipping over the whole plate.
pub(crate) fn rejected(host: &Host, from: [f32; 3], to: [f32; 3]) -> Option<[f32; 3]> {
    for r in &host.hoist_runs {
        let (a, b) = (r.local(from), r.local(to));
        if !r.inside(from) || !r.inside(to) {
            continue;
        }
        let phase = r.phase(host.tick_count());
        for x in [-2.85, -2.14] {
            if (a.x < x) == (b.x < x) {
                continue;
            }
            let q = a.lerp(b, (x - a.x) / (b.x - a.x));
            if crossing(q) && (phase.lift < 0.7 || !phase.occupied(q)) {
                return Some(from);
            }
        }
    }
    None
}

pub(crate) fn update(host: &mut Host) {
    if host.hoists.is_empty() {
        return;
    }
    let mut landings = Vec::new();
    let mut clears = Vec::new();
    let was_active = !host.hoist_runs.is_empty();
    let tick = host.tick_count();
    let released = host.mechanism_open(RELEASE);
    for i in 0..host.hoists.len() {
        let (o, d) = &host.hoists[i];
        let origin = o.to_array();
        let current = host.hoist_runs.iter().position(|run| run.at(*o));
        let mut active = false;
        let mut blocked = false;
        for (who, p) in host.population_players() {
            let q = Vec3::from_array(p.feet) - *o;
            active |= q.length_squared() < 155. * 155.;
            if let Some(k) = current {
                let r = host.hoist_runs[k];
                if let Some(at) = r.landing(q) {
                    if host.landings.get(&who) != Some(&at) {
                        landings.push((who, at));
                    }
                }
                if crossing(q) && r.phase(tick - 1).occupied(q) {
                    blocked = true;
                    if r.held
                        .is_some_and(|t| (tick - t) as f32 >= r.cycle.hold_s * TICK_HZ)
                    {
                        if let Some(to) = r.clear_point(host, who, q) {
                            clears.push((who, to));
                        }
                    }
                }
            }
        }
        match (active, current) {
            (true, None) => {
                host.hoist_runs.push(Run {
                    origin,
                    start: tick,
                    cycle: d.cycle,
                    held: None,
                    furnace: released,
                });
            }
            (false, Some(k)) => {
                host.hoist_runs.swap_remove(k);
            }
            (true, Some(k)) => {
                let r = &mut host.hoist_runs[k];
                // Arm at a closed gate. A mid-dwell lever pull must never
                // open a barrier before the boarding plate has extended.
                if released && r.phase(tick).plate == 0. {
                    r.furnace = true;
                }
                r.stop(tick, blocked);
            }
            _ => {}
        }
    }

    if was_active || !host.hoist_runs.is_empty() {
        host.update_deck_protection();
        host.landings.extend(landings);
        for (who, to) in clears {
            host.clear_threshold(who, to);
        }
        if host.hoist_runs.is_empty() {
            host.landings.clear();
        }
    }
}
