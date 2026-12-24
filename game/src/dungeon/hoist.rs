//! An indexed chain hoist in the Great Shaft. All lengths are in metres.
//! Its eight suspended decks stay upright even on the two return wheels.
use super::bad;
use engine::prelude::*;
use serde::Deserialize;
use std::f32::consts::PI;
use std::sync::Arc;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drive {
    shaft: String,
    height_m: f32,
    cycle: Cycle,
}
#[derive(Clone, Copy, Debug, Deserialize, serde::Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Cycle {
    open_s: f32,
    warning_s: f32,
    travel_s: f32,
    gate_s: f32,
    hold_s: f32,
    enabled: bool,
    #[serde(skip)]
    furnace: bool,
}
#[cfg(test)]
mod tests;

pub const PITCH: f32 = 16.;
const R: f32 = PITCH / PI;
const CAGES: usize = 8;
const FREIGHT: usize = 2;
const LOOP: f32 = PITCH * CAGES as f32;
const FURNACE: f32 = -2. * PITCH;
const LEVELS: [f32; 3] = [0., -PITCH, FURNACE];
const RUN: f32 = PITCH * LEVELS.len() as f32;
const LOWER_GEAR: f32 = 12. - RUN;
pub const RELEASE: &str = "khaz_furnace_clutch";

// The straight runs are three pitches and each half-turn is exactly one.
// Phase zero puts a deck at each landing on both runs.
pub fn path(distance: f32) -> Vec3 {
    let s = (distance + PITCH * 0.5).rem_euclid(LOOP);
    let top = PITCH * 0.5;
    let bottom = top - RUN;
    if s < RUN {
        Vec3::new(0., top - s, -R)
    } else if s < RUN + PITCH {
        let (sin, cos) = ((s - RUN) / R).sin_cos();
        Vec3::new(0., bottom - R * sin, -R * cos)
    } else if s < 2. * RUN + PITCH {
        Vec3::new(0., bottom + s - RUN - PITCH, R)
    } else {
        let (sin, cos) = ((s - 2. * RUN - PITCH) / R).sin_cos();
        Vec3::new(0., top + R * sin, R * cos)
    }
}

impl Drive {
    pub fn origin(&self, w: &solvane_areas::dungeon::Warren) -> EngineResult<Vec3> {
        if self.cycle.open_s < 1.
            || self.cycle.warning_s < 1.
            || self.cycle.travel_s < 4.
            || self.cycle.gate_s < 0.4
            || self.cycle.hold_s < 1.
            || self.height_m < RUN + 3.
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
        for i in 0..(LOOP * 2.) as usize {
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
        self.cycle.period()
    }
    pub fn sample(&self, seconds: f32) -> Phase {
        self.cycle.sample(seconds)
    }
}
impl Cycle {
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
            furnace: self.furnace,
            distance: PITCH * (laps + engine::ease::s_curve(f)),
            lift: ((open - 0.3) / 0.7).clamp(0., 1.),
            plate: (open / 0.3).min(1.),
            warning: local >= self.gate_s + self.open_s && local < start,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Phase {
    furnace: bool,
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
        self.serves(p)
            && (0..CAGES).any(|i| i != FREIGHT && self.at(i).distance_squared(p) < 0.00001)
    }
    fn occupied(self, p: Vec3) -> bool {
        crossing(p)
            && LEVELS
                .iter()
                .any(|&y| (p.y - y).abs() < 3.25 && self.admits(v(0., y, R * p.z.signum())))
    }
    fn serves(&self, p: Vec3) -> bool {
        self.furnace || p.y > FURNACE + 0.1
    }
    pub fn docked(self, p: Vec3) -> bool {
        self.serves(p)
            && LEVELS.iter().any(|&y| (p.y - y).abs() < 0.002)
            && (p.z.abs() - R).abs() < 0.002
    }
}

pub mod clock;
mod foundry;
mod hammer;
mod installation;
mod machinery;
pub(super) use installation::strike;
pub(super) use machinery::wheel;
pub(crate) mod party;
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
    water: Option<Arc<WaterfallMaterial>>,
    hammer: Option<hammer::Hammer>,
    elapsed: f32,
}

/// The one material of all falls of an owner, registered with the first.
pub(super) fn water_for<'a>(
    slot: &'a mut Option<Arc<WaterfallMaterial>>,
    world: &mut World,
) -> EngineResult<&'a Arc<WaterfallMaterial>> {
    if slot.is_none() {
        *slot = Some(Arc::new(WaterfallMaterial::register(world)?));
    }
    Ok(slot.as_ref().unwrap())
}

impl Shaft {
    /// Validate the shared waterfall shader in one covered loading frame.
    /// No meshes, lights or physics are installed until someone is nearby.
    pub fn warm_falls(sites: &mut [Self], world: &mut World) -> EngineResult<bool> {
        let Some((first, rest)) = sites.split_first_mut() else {
            return Ok(false);
        };
        let cold = first.water.is_none();
        let water = water_for(&mut first.water, world)?;
        for site in rest {
            site.water.get_or_insert_with(|| Arc::clone(water));
        }
        Ok(cold)
    }

    pub fn new(
        w: &solvane_areas::dungeon::Warren,
        look: &super::DungeonLooks,
    ) -> EngineResult<Self> {
        let drive = look
            .hoist
            .as_ref()
            .ok_or_else(|| bad("missing hoist recipe"))?;
        let anvil = look.landmarks.iter().find_map(|s| s.anvil(w)).transpose()?;
        Ok(Self {
            origin: drive.origin(w)?,
            drive: drive.clone(),
            job: None,
            active: None,
            water: None,
            hammer: anvil.map(hammer::Hammer::new),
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
        let water = water_for(&mut self.water, world)?;
        self.active =
            Some(parts.install(world, self.origin, self.drive.sample(self.elapsed), water)?);
        Ok(())
    }
    pub fn calibrate_hammer(&mut self, world: &mut World, eye: Vec3, dt: f32) -> EngineResult<()> {
        if let Some(h) = &mut self.hammer {
            h.sync(world, eye, dt, &mut self.water, true)?;
        }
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
        if let (Some(h), Some(eye)) = (&mut self.hammer, here) {
            h.sync(world, eye, dt, &mut self.water, false)?;
        }
        let run = host.hoist_runs.iter().find(|r| r.at(self.origin));
        let Some(run) =
            run.filter(|_| here.is_some_and(|p| p.distance_squared(self.origin) < 155. * 155.))
        else {
            if let Some(active) = self.active.take() {
                active.remove(world);
            }
            return Ok(());
        };
        self.drive.cycle.furnace = run.furnace;
        let goal = run.elapsed(host.tick_count());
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
        let step = self.display_step(goal, dt);
        if step.abs() > 0.00001 {
            self.advance(
                world,
                step,
                here.is_some_and(|p| self.drive.sample(self.elapsed).occupied(p - self.origin)),
            )?;
        }
        Ok(())
    }
    /// How far to move the shown chain this frame. It runs on the frame's
    /// own clock, so riders glide every frame; the host's ticks (20 a
    /// second) only steer it. The true time lies up to one tick past the
    /// last tick heard, so the chain may lead it by that much and no more:
    /// a held gate (the same goal every frame) stops it within a tick. Far
    /// behind or ahead (a late joiner, a restarted run) it jumps.
    fn display_step(&self, goal: f32, dt: f32) -> f32 {
        let tick = 1. / crate::host::TICK_HZ;
        let cycle = self.drive.period() * CAGES as f32;
        let behind = (goal - self.elapsed + cycle * 0.5).rem_euclid(cycle) - cycle * 0.5;
        if behind.abs() > 1. {
            return behind;
        }
        if dt <= 0. {
            return 0.;
        }
        let catch_up = behind.max(0.) * (dt * 8.).min(1.);
        (dt + catch_up).min(behind + tick).max(0.)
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
