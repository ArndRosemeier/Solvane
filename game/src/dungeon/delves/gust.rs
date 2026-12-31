//! A gust over a ledge: dry grass that always leans a little the way the wind
//! blows there, lies down in a wave from the windward side as a warning, and
//! lashes while it blows, with torn grass and feathers flying through. It
//! follows the host's one hazard clock, as [`steam`](super::steam) does.
use crate::dungeon::landmarks::forms::dimmed;
use engine::particles::{ParticleBlend, ParticleMask, ParticleShape, ParticleSilhouette};
use engine::prelude::*;
use engine::rng::{name_hash, smoothstep};
use solvane_areas::dungeon::HazardPhase;
use solvane_areas::noise::Rng;
use solvane_base::flat;
use std::f32::consts::TAU;

const Y: Vec3 = Vec3::Y;
/// It moves only while someone is this near.
const NEAR_M: f32 = 70.;
/// Tufts for each square metre it blows over.
const TUFTS_PER_M2: f32 = 0.9;
/// How far the grass leans in still air, and lying down (degrees).
const LEANS: [f32; 2] = [16., 72.];

/// One tuft: where it stands, its own turn and size, and how far down the wind (0..1).
#[derive(Clone, Copy, engine_shelf::Keep)]
struct Tuft {
    at: Vec3,
    turn_deg: f32,
    size: f32,
    along: f32,
}

/// One windy spot, made off the frame thread.
#[derive(engine_shelf::Keep)]
pub struct Windy {
    id: String,
    center: Vec3,
    radius_m: f32,
    push: Vec3,
    tufts: Vec<Tuft>,
    grass: Mesh,
}

/// A tuft of dry grass, its blades fanned out and seen from both sides.
fn tuft(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for i in 0..11 {
        let a = TAU * (i as f32 + rng.f32() * 0.7) / 11.;
        let out = Vec3::new(a.sin(), 0., a.cos());
        let side = out.cross(Y) * rng.range([0.012, 0.02]);
        let (long, lean) = (rng.range([0.34, 0.68]), rng.range([0.12, 0.42]));
        let foot = out * rng.range([0.01, 0.07]) - Y * 0.04;
        let mid = foot + Y * long * 0.55 + out * long * lean * 0.35;
        let tip = foot + Y * long * (1. - lean * 0.3) + out * long * lean;
        let mut blade = Mesh::new();
        let p = [foot - side, foot + side, mid + side * 0.8, mid - side * 0.8, tip].map(|p| blade.add_point(p));
        let [a, b, c, d, e] = p;
        let (a, b, c, d, e) = (a?, b?, c?, d?, e?);
        blade.add_quad(a, b, c, d)?;
        blade.add_quad(d, c, b, a)?;
        blade.add_triangle(d, c, e)?;
        blade.add_triangle(e, c, d)?;
        blade.paint_all(dimmed([rgb(196, 178, 112), rgb(168, 160, 96), rgb(214, 196, 140)][i % 3], rng.range([0.8, 1.1])));
        m.append_translated(&blade, Vec3::ZERO)?;
    }
    Ok(m)
}

/// How far the grass lies down (0..1) at `along` of the way down the wind.
fn lies(phase: HazardPhase, along: f32, time: f32) -> f32 {
    match phase {
        HazardPhase::Dormant => 0.08 + 0.05 * (time * 1.7 - along * 4.).sin(),
        // The wave runs over the spot once, and the grass stays down behind it.
        HazardPhase::Warning(p) => 0.08 + 0.72 * smoothstep(0., 0.35, p * 1.35 - along),
        HazardPhase::Active(p) => {
            let lash = 0.1 * (time * 17. - along * 9.).sin();
            0.08 + (0.8 + lash) * (1. - smoothstep(0.75, 1., p))
        }
    }
}

impl Windy {
    pub fn prepare(id: &str, center: Vec3, radius_m: f32, push: [f32; 2], floor: &dyn Fn(f32, f32) -> Option<f32>) -> EngineResult<Self> {
        let mut rng = Rng::new(name_hash(0x9057, id));
        let push = Vec3::new(push[0], 0., push[1]);
        let down = push.normalize_or(Vec3::Z);
        let n = (radius_m * radius_m * std::f32::consts::PI * TUFTS_PER_M2) as usize;
        let tufts = (0..n)
            .filter_map(|_| {
                let (a, r) = (rng.range([0., TAU]), radius_m * rng.f32().sqrt());
                let d = Vec3::new(a.sin(), 0., a.cos()) * r;
                let (x, z) = (center.x + d.x, center.z + d.z);
                // Not where the ground has gone: over an edge, in a wall.
                let y = floor(x, z).filter(|y| (y - center.y).abs() < 1.6)?;
                let along = 0.5 + 0.5 * d.dot(down) / radius_m;
                Some(Tuft { at: Vec3::new(x, y, z), turn_deg: rng.range([-35., 35.]), size: rng.range([0.7, 1.35]), along })
            })
            .collect();
        Ok(Self { id: id.into(), center, radius_m, push, tufts, grass: tuft(&mut rng)? })
    }

    pub fn place(self, world: &mut World) -> EngineResult<LiveWind> {
        let grass = world.spawn_instanced(self.grass);
        world.set_passable(grass, true)?;
        let mut live = LiveWind {
            id: self.id,
            center: self.center,
            radius_m: self.radius_m,
            push: self.push,
            tufts: self.tufts,
            grass,
            flying: vec![],
            stage: 0,
            near: true,
        };
        live.bend(world, HazardPhase::Dormant, 0.)?;
        Ok(live)
    }
}

/// A windy spot in the world.
pub struct LiveWind {
    pub id: String,
    center: Vec3,
    radius_m: f32,
    push: Vec3,
    tufts: Vec<Tuft>,
    grass: EntityId,
    flying: Vec<EmitterId>,
    /// 0 quiet, 1 rising, 2 blowing.
    stage: u8,
    near: bool,
}

impl LiveWind {
    fn bend(&mut self, world: &mut World, phase: HazardPhase, time: f32) -> EngineResult<()> {
        let yaw = flat::yaw_of(self.push);
        let places: Vec<Place> = (self.tufts.iter())
            .map(|t| {
                let lean = LEANS[0] + (LEANS[1] - LEANS[0]) * lies(phase, t.along, time);
                Place::new(t.at.x, t.at.y, t.at.z).with_yaw_deg(yaw + t.turn_deg * 0.4).with_pitch_deg(lean).with_scale(t.size)
            })
            .collect();
        world.set_instances(self.grass, &places)
    }

    /// Once a frame. The sound that begins now, if one does.
    pub fn sync(&mut self, world: &mut World, phase: HazardPhase, time: f32) -> EngineResult<Option<(&'static str, Vec3)>> {
        let near = world.camera().eye().distance(self.center) < NEAR_M;
        let stage = match phase {
            _ if !near => 0,
            HazardPhase::Dormant => 0,
            HazardPhase::Warning(_) => 1,
            HazardPhase::Active(_) => 2,
        };
        if near || self.near {
            self.bend(world, if near { phase } else { HazardPhase::Dormant }, time)?;
        }
        self.near = near;
        if stage == self.stage {
            return Ok(None);
        }
        let begun = stage > self.stage;
        self.stage = stage;
        world.particles_mut().stop_all(&std::mem::take(&mut self.flying));
        if stage > 0 {
            for e in self.streaks(stage == 2) {
                self.flying.push(world.particles_mut().start(e)?);
            }
        }
        let name = if stage == 2 { "gust_blows" } else { "gust_rises" };
        Ok(begun.then_some((name, self.center + Y)))
    }

    /// What the wind carries: a little of it before, much of it while it blows.
    fn streaks(&self, blows: bool) -> [ParticleEmitter; 3] {
        let down = self.push.normalize_or(Vec3::Z);
        let speed = if blows { 13. } else { 6. };
        let from = self.center - down * self.radius_m * 0.8 + Y * 0.7;
        let wide = Vec3::new(self.radius_m * 0.75, if blows { 0.75 } else { 0.4 }, 1.2);
        let life = self.radius_m * 2. / speed;
        let more = if blows { 1. } else { 0.35 };
        let flying = |mask, size, rate: f32, color: Color| {
            ParticleEmitter::new(from)
                .with_silhouette(ParticleSilhouette::Animated(mask))
                .with_blend(ParticleBlend::Alpha)
                .with_shape(ParticleShape::Plane)
                .with_orientation_xz(Vec2::new(down.x, down.z))
                .with_spread(wide)
                .with_velocity(down * speed + Y * 0.3)
                .with_velocity_jitter(Vec3::new(1.6, 0.7, 1.6))
                .with_turbulence(1.2)
                .with_lifetime(life)
                .with_rate(rate * more)
                .with_size(size)
                .with_size_variation(0.5)
                .with_spin(7.)
                .with_lighting(0.8)
                .with_color(color)
                .with_secondary_color(color)
        };
        [
            flying(ParticleMask::Leaf, 0.06, 46., rgba(206, 188, 126, 235)),
            flying(ParticleMask::Feather, 0.13, 9., rgba(226, 206, 170, 235)),
            // Dust along the ground, stretched the way it goes.
            flying(ParticleMask::Wisp, 0.5, 30., rgba(214, 206, 186, 46)).with_velocity_stretch(0.12).with_spin(0.),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grass_lies_down_before_the_wind_comes_windward_first() {
        let at = |p, along| lies(p, along, 0.);
        assert!(at(HazardPhase::Dormant, 0.5) < 0.15);
        let half = HazardPhase::Warning(0.4);
        assert!(at(half, 0.) > 3. * at(half, 1.), "a wave runs over it");
        assert!(at(HazardPhase::Warning(1.), 1.) > 0.7, "all of it is down when the wind comes");
        assert!(at(HazardPhase::Active(0.5), 0.5) > 0.6 && at(HazardPhase::Active(1.), 0.5) < 0.1);
    }

    #[test]
    fn no_grass_stands_over_the_edge() {
        let floor = |x: f32, _: f32| (x < 2.).then_some(406.);
        let w = Windy::prepare("ledge", Vec3::Y * 406., 6., [0., -4.], &floor).unwrap();
        assert!(w.tufts.len() > 40 && w.tufts.iter().all(|t| t.at.x < 2.), "{}", w.tufts.len());
    }
}
