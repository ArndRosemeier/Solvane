//! A puffball in a dungeon's floor. It grows back slowly, swells tight and
//! trembles as a warning, then it bursts: torn skin on the floor and a golden
//! cloud that blinds whoever stands in it, friend and foe. It follows the host's
//! one hazard clock, as [`steam`](super::steam) does.
use crate::dungeon::landmarks::forms::{dimmed, skinned};
use crate::towns::architecture::rib;
use crate::dungeon::weather;
use engine::fx_volumes::{FxVolume, FxVolumeId};
use engine::prelude::*;
use engine::rng::{name_hash, smoothstep};
use solvane_areas::dungeon::HazardPhase;
use solvane_areas::noise::Rng;
use std::f32::consts::{PI, TAU};

const Y: Vec3 = Vec3::Y;
/// The ball swollen, as a share of how far its dust reaches.
const BALL: f32 = 0.27;
/// How big it is while it rests, and right after it burst.
const RESTS: f32 = 0.62;
const TORN: f32 = 0.16;
/// Seconds until it has grown back to rest.
const GROWS_S: f32 = 5.;
const NEAR_M: f32 = 60.;
const SIDES: usize = 22;
const ROWS: usize = 11;

/// One puffball, made off the frame thread.
#[derive(engine_shelf::Keep)]
pub struct Puffball {
    id: String,
    center: Vec3,
    radius_m: f32,
    ball: PreparedMesh,
    torn: PreparedMesh,
    foot: PreparedMesh,
}

fn skin() -> Color {
    rgb(226, 200, 136)
}

/// The whole ball, one metre in half its width, standing on its foot at 0.
fn ball(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let lumps: Vec<[f32; 3]> = (0..5).map(|_| [rng.range([0., TAU]), rng.range([1., 3.]), rng.range([0.01, 0.035])]).collect();
    let tints: Vec<f32> = (0..SIDES).map(|_| rng.range([0.86, 1.04])).collect();
    let r_at = |a: f32, up: f32| 1. + lumps.iter().map(|[p, n, s]| s * (a * n.round() + p + up * 2.).sin()).sum::<f32>();
    skinned(&mut m, [ROWS, SIDES], |k| dimmed(skin(), tints[k]), |i, k| {
        // From under the floor to the small mouth in its crown.
        let up = 0.12 + (PI - 0.17) * i as f32 / (ROWS - 1) as f32;
        let a = TAU * k as f32 / SIDES as f32;
        let r = up.sin() * r_at(a, up) * if up < 1.2 { 0.93 } else { 1. };
        Vec3::new(a.cos() * r, 0.74 - 0.8 * up.cos() - if i == ROWS - 1 { 0.05 } else { 0. }, a.sin() * r)
    })?;
    // Its crown is cracked like old plaster.
    for i in 0..9 {
        let a = TAU * (i as f32 + rng.range([-0.3, 0.3])) / 9.;
        let on = |t: f32, bend: f32| {
            let up = PI - 0.14 - t;
            let a = a + bend;
            Vec3::new(a.cos() * up.sin() * r_at(a, up), 0.742 - 0.8 * up.cos(), a.sin() * up.sin() * r_at(a, up))
        };
        let bend = rng.range([-0.12, 0.12]);
        rib(&mut m, [(on(0., 0.), 0.022), (on(0.3, bend), 0.016), (on(rng.range([0.5, 0.95]), -bend), 0.005)], rgb(112, 74, 40))?;
    }
    Ok(m)
}

/// What is left of it: a cup of torn skin, its rags bent outward.
fn torn(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let rags: Vec<f32> = (0..SIDES).map(|k| if k % 3 == 0 { rng.range([0.5, 0.72]) } else { rng.range([0.16, 0.42]) }).collect();
    skinned(&mut m, [6, SIDES], |k| dimmed(skin(), 0.6 + 0.3 * rags[k]), |i, k| {
        let a = TAU * k as f32 / SIDES as f32;
        // Up the outside to the rim, and down inside again.
        let (r, y) = [(0.5, -0.06), (0.86, 0.1), (0.98 + 0.3 * rags[k], rags[k]), (0.93 + 0.3 * rags[k], rags[k] - 0.02), (0.74, 0.12), (0.3, 0.05)][i];
        Vec3::new(a.cos() * r, y, a.sin() * r)
    })?;
    Ok(m)
}

/// White threads that run out from under it, and its young.
fn foot(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for i in 0..13 {
        let a = TAU * i as f32 / 13. + rng.range([-0.2, 0.2]);
        let at = |t: f32, bend: f32| Vec3::new((a + bend).cos() * t, 0.012, (a + bend).sin() * t);
        let bend = rng.range([-0.35, 0.35]);
        rib(&mut m, [(at(0.4, 0.) - Y * 0.02, 0.05), (at(1.1, bend * 0.4), 0.03), (at(rng.range([1.6, 2.5]), bend), 0.008)], rgb(214, 208, 186))?;
    }
    for i in 0..5 {
        let a = TAU * i as f32 / 5. + rng.range([-0.4, 0.4]);
        let (d, r) = (rng.range([1.3, 1.9]), rng.range([0.1, 0.24]));
        let p = Vec3::new(a.cos() * d, 0., a.sin() * d);
        rib(&mut m, [(p - Y * 0.03, r * 0.5), (p + Y * r * 0.55, r), (p + Y * r * 1.35, r * 0.72), (p + Y * r * 1.6, r * 0.16)], dimmed(skin(), rng.range([0.8, 1.])))?;
    }
    Ok(m)
}

impl Puffball {
    pub fn prepare(id: &str, center: Vec3, radius_m: f32, floor: &dyn Fn(f32, f32) -> Option<f32>) -> EngineResult<Self> {
        let center = center.with_y(floor(center.x, center.z).unwrap_or(center.y));
        let mut rng = Rng::new(name_hash(0x9ff, id));
        let mut parts = [ball(&mut rng)?, torn(&mut rng)?, foot(&mut rng)?];
        for m in &mut parts {
            weather::wood().apply_scaled(m, 0.8)?;
        }
        let [ball, torn, foot] = parts.map(|m| m.prepare());
        Ok(Self { id: id.into(), center, radius_m, ball, torn, foot })
    }

    /// It stands in the way while it rests, the torn cup included.
    pub fn body(&self) -> (Place, Vec3) {
        let r = self.radius_m * BALL * RESTS;
        let c = self.center + Y * r * 0.7;
        (Place::new(c.x, c.y, c.z), Vec3::new(r * 0.72, r * 0.7, r * 0.72))
    }

    pub fn place(self, world: &mut World) -> EngineResult<LivePuffball> {
        let r = self.radius_m * BALL;
        let at = Place::new(self.center.x, self.center.y, self.center.z).with_scale(r);
        world.place_prepared(self.foot, at)?;
        let ball = world.place_prepared(self.ball, at.with_scale(r * RESTS))?;
        let torn = world.place_prepared(self.torn, at.with_scale(r * 0.01))?;
        Ok(LivePuffball { id: self.id, center: self.center, radius_m: self.radius_m, ball, torn, size: RESTS, at_s: 0., cloud: vec![], dust: None, stage: 0 })
    }
}

/// How much dust hangs over it (0..1) in the time it blinds.
fn dust(phase: HazardPhase) -> f32 {
    match phase {
        HazardPhase::Active(p) => smoothstep(0., 0.06, p) * (1. - smoothstep(0.78, 1., p)),
        _ => 0.,
    }
}

/// A puffball in the world.
pub struct LivePuffball {
    pub id: String,
    center: Vec3,
    radius_m: f32,
    ball: EntityId,
    torn: EntityId,
    /// The ball now, 1 when it is about to burst.
    size: f32,
    at_s: f32,
    cloud: Vec<FxVolumeId>,
    dust: Option<EmitterId>,
    /// 0 quiet, 1 swelling, 2 burst.
    stage: u8,
}

impl LivePuffball {
    /// Once a frame. The sound that begins now, if one does.
    pub fn sync(&mut self, world: &mut World, phase: HazardPhase, time: f32) -> EngineResult<Option<(&'static str, Vec3)>> {
        let dt = (time - self.at_s).clamp(0., 0.1);
        self.at_s = time;
        let near = world.camera().eye().distance(self.center) < NEAR_M;
        let stage = match phase {
            _ if !near => 0,
            HazardPhase::Dormant => 0,
            HazardPhase::Warning(_) => 1,
            HazardPhase::Active(_) => 2,
        };
        if near {
            self.grow(world, phase, dt, time)?;
        }
        self.cloud(world, if near { dust(phase) } else { 0. }, time)?;
        if stage == self.stage {
            return Ok(None);
        }
        let begun = stage > self.stage;
        self.stage = stage;
        if let Some(id) = self.dust.take() {
            world.particles_mut().stop_all(&[id]);
        }
        if stage == 2 {
            let puffs = ParticleEmitter::smoke(self.center + Y * 0.6, 0.5)
                .with_rate(54.)
                .with_spread(Vec3::new(self.radius_m * 0.3, 0.3, self.radius_m * 0.3))
                .with_velocity(Y * 0.9)
                .with_velocity_jitter(Vec3::new(2.2, 0.9, 2.2))
                .with_color(rgba(214, 170, 82, 90))
                .with_secondary_color(rgba(176, 140, 84, 8))
                .with_lifetime(1.7)
                .with_lighting(0.7)
                .with_emissive_intensity(0.08);
            self.dust = Some(world.particles_mut().start(puffs)?);
        }
        let name = if stage == 2 { "puff_burst" } else { "puff_swell" };
        Ok(begun.then_some((name, self.center + Y)))
    }

    /// The ball grows back, swells, and is gone for as long as it is burst.
    fn grow(&mut self, world: &mut World, phase: HazardPhase, dt: f32, time: f32) -> EngineResult<()> {
        let mut shake = 0.;
        self.size = match phase {
            HazardPhase::Dormant => (self.size + dt * (RESTS - TORN) / GROWS_S).min(RESTS),
            HazardPhase::Warning(p) => {
                shake = 0.05 * p * p;
                self.size.max(RESTS + (1. - RESTS) * smoothstep(0., 0.92, p))
            }
            HazardPhase::Active(_) => TORN,
        };
        let r = self.radius_m * BALL;
        let burst = self.size < RESTS;
        let mut ball = Place::new(self.center.x, self.center.y, self.center.z).with_scale(r * self.size);
        ball.position += Vec3::new((time * 41.).sin(), 0., (time * 37.).cos()) * shake * r;
        ball.yaw_degrees += (time * 29.).sin() * shake * 40.;
        let tight = ((self.size - RESTS) / (1. - RESTS)).clamp(0., 1.);
        ball.tint = rgb(255, 255, 255).lerp(rgb(255, 214, 128), tight);
        world.set_place(self.ball, ball)?;
        // The torn cup sinks into the floor as the new ball fills it.
        let left = if burst { 1. - 0.75 * smoothstep(TORN, RESTS, self.size) } else { 0.01 };
        world.set_place(self.torn, Place::new(self.center.x, self.center.y, self.center.z).with_scale(r * left))
    }

    fn cloud(&mut self, world: &mut World, dust: f32, time: f32) -> EngineResult<()> {
        if dust <= 0.01 {
            for id in self.cloud.drain(..) {
                world.fx_volumes_mut().remove(id);
            }
            return Ok(());
        }
        let gold = rgb(206, 164, 84);
        let sway = Vec3::new((time * 1.1).sin(), 0., (time * 1.4).cos()) * 0.08;
        let body = FxVolume::smoke(self.center + sway + Y * 1.05, self.radius_m * (0.5 + 0.36 * dust), gold)
            .flow(Y * 0.7)
            .density(0.2 + 0.4 * dust)
            .detail(2.4)
            .erosion(0.5)
            .opacity(0.78 * dust)
            .seed(7);
        let low = FxVolume::smoke(self.center + Y * 0.3, self.radius_m * (0.7 + 0.28 * dust), dimmed(gold, 0.86)).flow(Y * 0.3).density(0.24 * dust).erosion(0.6).opacity(0.5 * dust).seed(9);
        for (i, v) in [body, low].into_iter().enumerate() {
            match self.cloud.get(i) {
                Some(id) => world.fx_volumes_mut().set(*id, v)?,
                None => self.cloud.push(world.fx_volumes_mut().spawn(v)?),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ball_stands_on_the_floor_and_its_torn_cup_is_lower() {
        let mut rng = Rng::new(3);
        let high = |m: Mesh| m.build().positions.iter().map(|p| p.y).fold(f32::MIN, f32::max);
        let low = |m: Mesh| m.build().positions.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        assert!((1.4..1.7).contains(&high(ball(&mut rng).unwrap())));
        assert!((-0.2..0.).contains(&low(ball(&mut rng).unwrap())));
        assert!(high(torn(&mut rng).unwrap()) < 0.8);
        assert!(high(foot(&mut rng).unwrap()) < 0.45);
    }

    #[test]
    fn dust_hangs_there_only_while_it_blinds() {
        assert_eq!(dust(HazardPhase::Warning(1.)), 0.);
        assert!(dust(HazardPhase::Active(0.4)) > 0.99 && dust(HazardPhase::Active(1.)) < 0.01);
    }
}
