//! An indexed chain hoist in the Great Shaft. All lengths are in metres.
//! Its six suspended decks stay upright even on the two return wheels.
use super::bad;
use engine::prelude::*;
use serde::Deserialize;
use std::f32::consts::PI;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drive {
    shaft: String,
    height_m: f32,
    open_s: f32,
    warning_s: f32,
    travel_s: f32,
    gate_s: f32,
    enabled: bool,
}
#[cfg(test)]
mod tests;

pub const PITCH: f32 = 16.;
const R: f32 = PITCH / PI;
const CAGES: usize = 6;
const FREIGHT: usize = 2;
const LOOP: f32 = PITCH * CAGES as f32;
const LEVELS: [f32; 2] = [0., -PITCH];

// The straight runs are two pitches and each half-turn is exactly one.
// Phase zero puts a deck at each landing on both runs.
pub fn path(distance: f32) -> Vec3 {
    let s = (distance + PITCH * 0.5).rem_euclid(LOOP);
    let top = PITCH * 0.5;
    let bottom = top - 2. * PITCH;
    if s < 2. * PITCH {
        Vec3::new(0., top - s, -R)
    } else if s < 3. * PITCH {
        let (sin, cos) = ((s - 2. * PITCH) / R).sin_cos();
        Vec3::new(0., bottom - R * sin, -R * cos)
    } else if s < 5. * PITCH {
        Vec3::new(0., bottom + s - 3. * PITCH, R)
    } else {
        let (sin, cos) = ((s - 5. * PITCH) / R).sin_cos();
        Vec3::new(0., top + R * sin, R * cos)
    }
}

impl Drive {
    pub fn origin(&self, w: &solvane_areas::dungeon::Warren) -> EngineResult<Vec3> {
        if self.open_s < 1.
            || self.warning_s < 1.
            || self.travel_s < 4.
            || self.gate_s < 0.4
            || self.height_m < 33.
        {
            return Err(bad("unsafe hoist timing or sump clearance"));
        }
        use solvane_areas::dungeon::PieceKind;
        let Some(PieceKind::Chamber { at: base, .. }) = w
            .file()
            .pieces
            .iter()
            .find(|p| p.id == self.shaft)
            .map(|p| &p.kind)
        else {
            return Err(bad("hoist requires a chamber"));
        };
        let origin = Vec3::from_array(*base) + Vec3::Y * self.height_m;
        for i in 0..192 {
            let at = origin + path(i as f32 * 0.5);
            for h in [-0.5, 5.5] {
                if w.open((at + Vec3::Y * h).to_array()) < 3.5 {
                    return Err(bad(format!("hoist fouls rock at {at:?}")));
                }
            }
        }
        Ok(origin)
    }
    pub fn period(&self) -> f32 {
        self.open_s + self.warning_s + 2. * self.gate_s + self.travel_s
    }
    pub fn sample(&self, seconds: f32) -> Phase {
        let t = if self.enabled {
            seconds.rem_euclid(self.period() * CAGES as f32)
        } else {
            0.
        };
        let laps = (t / self.period()).floor();
        let local = t - laps * self.period();
        let start = self.period() - self.travel_s;
        let f = ((local - start) / self.travel_s).clamp(0., 1.);
        let open = (local.min(start - local) / self.gate_s).clamp(0., 1.);
        Phase {
            distance: PITCH * (laps + f * f * (3. - 2. * f)),
            lift: ((open - 0.3) / 0.7).clamp(0., 1.),
            plate: (open / 0.3).min(1.),
            warning: local >= self.gate_s + self.open_s && local < start,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Phase {
    pub distance: f32,
    pub lift: f32,
    pub plate: f32,
    pub warning: bool,
}

impl Phase {
    pub fn at(self, i: usize) -> Vec3 {
        path(self.distance + i as f32 * PITCH)
    }
    fn admits(self, p: Vec3) -> bool {
        (0..CAGES).any(|i| i != FREIGHT && self.at(i).distance_squared(p) < 0.00001)
    }
    fn occupied(self, p: Vec3) -> bool {
        crossing(p)
            && LEVELS
                .iter()
                .any(|&y| (p.y - y).abs() < 3.25 && self.admits(v(0., y, R * p.z.signum())))
    }
    pub fn docked(self, p: Vec3) -> bool {
        LEVELS.iter().any(|&y| (p.y - y).abs() < 0.002) && (p.z.abs() - R).abs() < 0.002
    }
}

pub mod clock;
mod foundry;
mod installation;
mod machinery;
use crate::host::Host;
use engine::parallel::Job;
use engine_waterfalls::{Waterfall, WaterfallMaterial};
use foundry::{v, BOTH, Y};
use installation::Installation;

fn place(p: Vec3) -> Place {
    Place::new(p.x, p.y, p.z)
}

pub struct Shaft {
    pub origin: Vec3,
    drive: Drive,
    job: Option<Job<EngineResult<installation::Parts>>>,
    active: Option<Installation>,
    water: Option<WaterfallMaterial>,
    elapsed: f32,
}

impl Shaft {
    pub fn new(w: &solvane_areas::dungeon::Warren, drive: &Drive) -> EngineResult<Self> {
        Ok(Self {
            origin: drive.origin(w)?,
            drive: drive.clone(),
            job: None,
            active: None,
            water: None,
            elapsed: 0.,
        })
    }
    /// Synchronous installation for calibration. Play prepares the castings on approach.
    pub fn draw_now(&mut self, world: &mut World) -> EngineResult<()> {
        if self.active.is_none() {
            self.install(world, installation::Parts::make(self.origin)?)?;
        }
        Ok(())
    }
    fn install(&mut self, world: &mut World, parts: installation::Parts) -> EngineResult<()> {
        if self.water.is_none() {
            self.water = Some(WaterfallMaterial::register(world)?);
        }
        self.active = Some(parts.install(
            world,
            self.origin,
            self.drive.sample(self.elapsed),
            self.water.as_ref().unwrap(),
        )?);
        Ok(())
    }
    pub fn register(&self, host: &mut Host) {
        host.hoists.push((self.origin, self.drive.clone()));
    }
    pub fn sync(
        &mut self,
        world: &mut World,
        host: &Host,
        me: EntityId,
        dt: f32,
    ) -> EngineResult<()> {
        let here = world
            .character(me)
            .map(|p| p.feet)
            .or_else(|| world.world_transform(me).ok().map(|m| m.w_axis.truncate()));
        let run = host.hoist_runs.iter().find(|r| r.at(self.origin));
        let Some(run) =
            run.filter(|_| here.is_some_and(|p| p.distance_squared(self.origin) < 155. * 155.))
        else {
            if let Some(active) = self.active.take() {
                active.remove(world);
            }
            return Ok(());
        };
        let goal = run.elapsed(host.tick_count(), &self.drive);
        if self.active.is_none() {
            self.elapsed = goal;
            if let Some(job) = &self.job {
                if let Some(result) = job.poll() {
                    self.job = None;
                    self.install(world, result.map_err(bad)??)?;
                }
            } else {
                let origin = self.origin;
                self.job = Some(
                    Job::start("cast hoist", move || installation::Parts::make(origin))
                        .map_err(bad)?,
                );
            }
            return Ok(());
        }
        // Interpolate at frame rate, at most one host tick behind. A stalled
        // gate supplies the same goal every frame, including to a late joiner.
        let cycle = self.drive.period() * CAGES as f32;
        let delta = (goal - self.elapsed).rem_euclid(cycle);
        if delta > 0.00001 && delta < cycle * 0.5 && dt > 0. {
            let step = delta.min((dt + (delta - 0.05).max(0.) * 0.2).min(0.1));
            self.advance(
                world,
                step,
                here.is_some_and(|p| self.drive.sample(self.elapsed).occupied(p - self.origin)),
            )?;
        }
        Ok(())
    }
    pub fn advance(&mut self, world: &mut World, dt: f32, blocked: bool) -> EngineResult<()> {
        let Some(active) = self.active.as_mut() else {
            return Ok(());
        };
        let now = self.drive.sample(self.elapsed);
        let t = (self.elapsed + dt).rem_euclid(self.drive.period() * CAGES as f32);
        let next = self.drive.sample(t);
        if blocked && now.lift > 0. && next.lift < now.lift {
            return Ok(());
        }
        active.move_to(world, self.origin, now, next, dt)?;
        self.elapsed = t;
        Ok(())
    }
}
fn crossing(p: Vec3) -> bool {
    (-3.46..=-1.63).contains(&p.x)
        && (p.z.abs() - R).abs() < 2.1
        && LEVELS.iter().any(|y| (-0.45..3.25).contains(&(p.y - y)))
}
