//! In the open the same steam comes out of a low broken cone of sinter.
//!
//! A valve in a dungeon's floor that blows off steam: an iron grating with a
//! brass collar over a pipe. A wisp hangs over it, it hisses and the wisp grows
//! as a warning, then a white column stands on it as high as it scalds. It
//! follows the host's one hazard clock, as [`fissure`](super::fissure) does.
use crate::dungeon::landmarks::forms::{beam, boss, dimmed, hoop, point, turned};
use crate::dungeon::weather;
use engine::fx_volumes::{FxVolume, FxVolumeId};
use engine::prelude::*;
use engine::rng::{name_hash, smoothstep};
use solvane_areas::dungeon::HazardPhase;
use solvane_areas::noise::Rng;
use std::f32::consts::TAU;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

/// The grating reaches so far out to where the steam does.
const GRATE: f32 = 0.62;
/// Steam only while someone is this near: in a dungeon, and in the open, where it shows from afar.
const NEAR_M: f32 = 60.;
const NEAR_OPEN_M: f32 = 150.;
/// How high the column stands: over the head of whoever it scalds.
const HIGH_M: f32 = 3.4;

/// What the steam comes out of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, engine_shelf::Keep)]
pub enum Mouth {
    /// An iron grating with a brass valve.
    Valve,
    /// A low cone of pale sinter with a wet throat, broken all round.
    Sinter,
}

/// One valve, made off the frame thread.
#[derive(engine_shelf::Keep)]
pub struct Valve {
    id: String,
    center: Vec3,
    radius_m: f32,
    mouth: Mouth,
    made: PreparedMesh,
}

fn cast_iron() -> Color {
    rgb(96, 88, 82)
}
fn brass() -> Color {
    rgb(196, 150, 78)
}

/// The grating and its valve, from the middle of the floor there.
fn grating(id: &str, radius_m: f32) -> EngineResult<Mesh> {
    let mut rng = Rng::new(name_hash(0x57ea, id));
    let mut m = Mesh::new();
    let r = radius_m * GRATE;
    // Bars across, two under them, a flat ring round all of it with its bolts.
    let n = (r * 2. / 0.17) as usize | 1;
    for i in 0..n {
        let x = r * (2. * (i as f32 + 0.5) / n as f32 - 1.);
        let half = (r * r - x * x).max(0.).sqrt() - 0.03;
        if half > 0.1 && x.abs() > 0.2 {
            let lift = 0.022 + rng.range([-0.006, 0.006]);
            beam(&mut m, Vec3::new(x, lift, -half), Vec3::new(x, lift, half), 0.062, dimmed(cast_iron(), rng.range([0.7, 1.05])))?;
        }
    }
    for z in [-0.45, 0.45] {
        let half = r * 0.85;
        beam(&mut m, Vec3::new(-half, -0.012, z * r), Vec3::new(half, -0.012, z * r), 0.07, dimmed(cast_iron(), 0.6))?;
    }
    hoop(&mut m, Y * 0.012, X, Z, r, 0.11, dimmed(cast_iron(), 0.85))?;
    for i in 0..10 {
        let a = TAU * i as f32 / 10.;
        boss(&mut m, Vec3::new(a.cos() * r, 0.065, a.sin() * r), 0.034, dimmed(cast_iron(), 0.6))?;
    }
    // The valve: a bell mouth on a flange, low enough to step over.
    let bell = [(-0.1, 0.17, 0.), (0.03, 0.17, 0.), (0.05, 0.1, 0.), (0.12, 0.09, 0.), (0.2, 0.15, 0.), (0.22, 0.15, 0.), (0.2, 0.12, 0.), (0.1, 0.05, 0.)];
    turned(&mut m, Vec3::ZERO, bell, 20, brass())?;
    for i in 0..6 {
        let a = TAU * i as f32 / 6.;
        boss(&mut m, Vec3::new(a.cos() * 0.14, 0.04, a.sin() * 0.14), 0.018, dimmed(brass(), 0.6))?;
    }
    Ok(m)
}

/// How high the lip of a cone stands: over the knee, whoever it scalds.
const LIP_M: f32 = 0.58;

/// The cone round the throat, from the middle of the ground there: the crusts that the water left,
/// one step under the other, each plate a little out of true, and the sheet of sinter it runs off
/// over. Iron and sulphur colour the few runs it takes. `ground` is the height at (x, z) from the middle.
fn cone(id: &str, radius_m: f32, ground: &dyn Fn(f32, f32) -> f32) -> EngineResult<Mesh> {
    const SIDES: usize = 26;
    // How far out (m from the middle; from 1 on in shares of the radius), how high (of the lip), how light:
    // down the throat, the lip, steep and flat by turns down the crusts, the sheet, under the ground.
    const RINGS: [(f32, f32, f32); 12] = [
        (0.10, -0.6, 0.10), (0.15, 0.55, 0.30), (0.21, 1.0, 0.92), (0.29, 0.93, 1.0), (0.36, 0.66, 0.84), (0.47, 0.60, 0.98),
        (0.54, 0.34, 0.78), (0.68, 0.29, 0.94), (0.75, 0.13, 0.70), (1.02, 0.08, 0.80), (1.10, 0.03, 0.62), (1.45, -0.12, 0.5),
    ];
    let mut rng = Rng::new(name_hash(0x51a7, id));
    let wide = radius_m / 1.6;
    // Where the water runs off, and how broad.
    let runs: Vec<[f32; 2]> = (0..4).map(|i| [TAU * (i as f32 + rng.range([0.1, 0.8])) / 4., rng.range([0.16, 0.42])]).collect();
    // A side that broke out, and one that grew higher.
    let (low, grown) = (rng.range([0., TAU]), rng.range([0.12, 0.2]));
    let mut at = [[Vec3::ZERO; SIDES]; RINGS.len()];
    for (k, (ring, (out, high, _))) in at.iter_mut().zip(RINGS).enumerate() {
        for (i, p) in ring.iter_mut().enumerate() {
            let turn = TAU * (i as f32 + rng.range([-0.3, 0.3])) / SIDES as f32;
            let ragged = if k < 3 { 0.08 } else { 0.14 };
            let r = wide * out * (1. + rng.range([-ragged, ragged]));
            let lean = 1. + grown * (turn - low).cos();
            let (x, z) = (r * turn.sin(), r * turn.cos());
            *p = Vec3::new(x, ground(x, z) + LIP_M * high * lean + rng.range([-0.02, 0.03]), z);
        }
    }
    let mut m = Mesh::new();
    for k in 0..RINGS.len() - 1 {
        for i in 0..SIDES {
            let j = (i + 1) % SIDES;
            let light = (RINGS[k].2 + RINGS[k + 1].2) * 0.5 * rng.range([0.84, 1.06]);
            let turn = TAU * (i as f32 + 0.5) / SIDES as f32;
            // The farther down a run, the more it left there: sulphur first, then iron.
            let run = runs.iter().map(|[to, broad]| 1. - smoothstep(broad * 0.5, *broad * 1.3, engine::angle::wrap_rad(turn - to).abs())).fold(0., f32::max);
            let down = k as f32 / (RINGS.len() - 2) as f32;
            let stain = (run * (0.45 + 0.8 * down) + rng.range([-0.12, 0.12])).clamp(0., 1.);
            let left = blend(rgb(226, 178, 84), rgb(166, 82, 38), down * rng.range([0.7, 1.2]));
            let crust = blend(rgb(232, 224, 206), rgb(176, 164, 146), down * rng.range([0.5, 1.]));
            let color = blend(crust, left, stain);
            // Every plate has points of its own: its edges stay sharp.
            for tri in [[at[k][i], at[k + 1][i], at[k + 1][j]], [at[k][i], at[k + 1][j], at[k][j]]] {
                let [a, b, c] = tri.map(|p| point(&mut m, p, dimmed(color, light)));
                m.add_triangle(a?, b?, c?)?;
            }
        }
    }
    Ok(m)
}

fn blend(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0., 1.);
    Color { r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t, ..a }
}

impl Valve {
    pub fn prepare(id: &str, center: Vec3, radius_m: f32, mouth: Mouth, floor: &dyn Fn(f32, f32) -> Option<f32>) -> EngineResult<Self> {
        let center = center.with_y(floor(center.x, center.z).unwrap_or(center.y));
        let made = match mouth {
            Mouth::Valve => {
                let mut iron = grating(id, radius_m)?;
                weather::metal().apply_scaled(&mut iron, 1.2)?;
                iron
            }
            Mouth::Sinter => {
                let ground = |x: f32, z: f32| floor(center.x + x, center.z + z).map_or(0., |y| y - center.y);
                let mut stone = cone(id, radius_m, &ground)?;
                texture_layer(NaturalLayer::Limestone).apply_scaled(&mut stone, 1.1)?;
                stone
            }
        };
        Ok(Self { id: id.into(), center, radius_m, mouth, made: made.prepare() })
    }

    /// What one cannot walk through: the crusts of a cone. A grating one steps over.
    pub fn body(&self) -> Option<(Place, Vec3)> {
        let half = Vec3::new(self.radius_m * 0.26, LIP_M * 0.4, self.radius_m * 0.26);
        let c = self.center;
        (self.mouth == Mouth::Sinter).then(|| (Place::new(c.x, c.y + half.y, c.z), half))
    }

    pub fn place(self, world: &mut World) -> EngineResult<LiveValve> {
        let c = self.center;
        world.place_prepared(self.made, Place::new(c.x, c.y, c.z))?;
        Ok(LiveValve { id: self.id, center: c, radius_m: self.radius_m, near_m: if self.mouth == Mouth::Sinter { NEAR_OPEN_M } else { NEAR_M }, lip_m: if self.mouth == Mouth::Sinter { LIP_M * 0.75 } else { 0. }, steam: vec![], drops: None, stage: 0 })
    }
}

/// How much steam stands on it (0..1), and how much creeps out of it.
fn head(phase: HazardPhase) -> [f32; 2] {
    match phase {
        HazardPhase::Dormant => [0., 0.12],
        HazardPhase::Warning(p) => [0., 0.2 + 0.8 * p],
        HazardPhase::Active(p) => [smoothstep(0., 0.08, p) * (1. - smoothstep(0.8, 1., p)), 1. - 0.88 * p],
    }
}

/// A valve in the world.
pub struct LiveValve {
    pub id: String,
    center: Vec3,
    radius_m: f32,
    near_m: f32,
    /// How high over the floor the steam comes out, m.
    lip_m: f32,
    steam: Vec<FxVolumeId>,
    drops: Option<EmitterId>,
    /// 0 quiet, 1 hissing, 2 blowing.
    stage: u8,
}

impl LiveValve {
    /// Once a frame. The sound that begins now, if one does.
    pub fn sync(&mut self, world: &mut World, phase: HazardPhase, time: f32) -> EngineResult<Option<(&'static str, Vec3)>> {
        let near = world.camera().eye().distance(self.center) < self.near_m;
        let stage = match phase {
            _ if !near => 0,
            HazardPhase::Dormant => 0,
            HazardPhase::Warning(_) => 1,
            HazardPhase::Active(_) => 2,
        };
        self.cloud(world, if near { head(phase) } else { [0.; 2] }, time)?;
        if stage == self.stage {
            return Ok(None);
        }
        let begun = stage > self.stage;
        self.stage = stage;
        if let Some(id) = self.drops.take() {
            // It ran out by itself, or it goes now: either is right.
            world.particles_mut().stop_all(&[id]);
        }
        if stage == 2 {
            let puffs = ParticleEmitter::smoke(self.center + Y * (0.3 + self.lip_m), 0.5)
                .with_rate(46.)
                .with_spread(Vec3::new(self.radius_m * 0.5, 0.1, self.radius_m * 0.5))
                .with_velocity(Y * 3.4)
                .with_velocity_jitter(Vec3::new(1.1, 1.0, 1.1))
                .with_color(rgba(214, 218, 220, 80))
                .with_secondary_color(rgba(222, 226, 232, 10))
                .with_lifetime(1.5)
                .with_lighting(0.6)
                .with_emissive_intensity(0.12);
            self.drops = Some(world.particles_mut().start(puffs)?);
        }
        let name = if stage == 2 { "steam_blow" } else { "steam_hiss" };
        Ok(begun.then_some((name, self.center + Y)))
    }

    /// The column, and what creeps over the floor round it.
    fn cloud(&mut self, world: &mut World, [column, creep]: [f32; 2], time: f32) -> EngineResult<()> {
        if column.max(creep) <= 0.01 {
            for id in self.steam.drain(..) {
                world.fx_volumes_mut().remove(id);
            }
            return Ok(());
        }
        // Never white: it is lit by the lamps, and a dark room would glow with it.
        let white = rgb(186, 192, 196);
        let sway = Vec3::new((time * 1.3).sin(), 0., (time * 1.7).cos()) * 0.06;
        let high = 0.5 + 0.9 * creep + (HIGH_M - 1.) * column;
        let wide = 0.16 + 0.12 * creep + (self.radius_m * 0.55) * column;
        let up = FxVolume::smoke(self.center + sway + Y * (high * 0.5 + 0.1 + self.lip_m), wide, white)
            .capsule(Vec3::NEG_Y, high)
            .taper(0.35)
            .flow(Y * (1.2 + 2. * creep + 4. * column))
            .density(0.3 + 0.25 * creep + 0.25 * column)
            .detail(2.2)
            .erosion(0.6 - 0.08 * column)
            .opacity((0.22 + 0.33 * creep + 0.4 * column).min(0.72))
            .seed(3);
        // It spreads over the ring that it scalds.
        let low = FxVolume::smoke(self.center + Y * 0.3, self.radius_m * (0.5 + 0.45 * creep.max(column)), white)
            .flow(Y * 0.8)
            .density(0.1 + 0.14 * column)
            .erosion(0.6)
            .opacity((0.35 * (creep - 0.15).max(0.) + 0.3 * column).min(0.6))
            .seed(5);
        for (i, v) in [up, low].into_iter().enumerate() {
            match self.steam.get(i) {
                Some(id) => world.fx_volumes_mut().set(*id, v)?,
                None => self.steam.push(world.fx_volumes_mut().spawn(v)?),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_valve_lies_in_its_ring_and_low_enough_to_step_over() {
        for radius_m in [1.6, 2.4] {
            for p in grating("valve", radius_m).unwrap().build().positions {
                assert!(p.x.hypot(p.z) < radius_m * 0.75 && p.y < 0.26, "{p}");
            }
        }
    }

    #[test]
    fn a_cone_stands_on_its_slope_and_stays_inside_what_it_scalds() {
        let slope = |x: f32, _: f32| x * 0.3;
        for (id, radius_m) in [("a", 1.8), ("b", 2.4)] {
            let made = cone(id, radius_m, &slope).unwrap().build().positions;
            let over = |p: &Vec3| p.y - slope(p.x, p.z);
            assert!(made.iter().all(|p| p.x.hypot(p.z) < radius_m * 1.05 && over(p) < 0.8));
            assert!(made.iter().map(over).fold(0., f32::max) > 0.5);
        }
    }

    #[test]
    fn the_column_stands_only_while_it_scalds_and_the_hiss_grows() {
        assert_eq!(head(HazardPhase::Dormant)[0], 0.);
        assert_eq!(head(HazardPhase::Warning(1.))[0], 0.);
        assert!(head(HazardPhase::Warning(0.9))[1] > 2. * head(HazardPhase::Warning(0.2))[1]);
        assert!(head(HazardPhase::Active(0.4))[0] > 0.99 && head(HazardPhase::Active(1.))[0] < 0.01);
    }
}
