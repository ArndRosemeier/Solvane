//! The jellies that drift over the lane of a night reef and the sparks of
//! plankton round them. All of them go by the clock alone. (Engine's living
//! lights are see-through, and through water nothing see-through is drawn
//! before the far haze: these are solid and glow.)
use super::reef::turned;
use crate::towns::architecture::rib;
use engine::parallel::Job;
use engine::prelude::*;
use solvane_areas::noise::hash3;
use solvane_base::rng::Rng;
use std::f32::consts::TAU;

/// A stretch of open water over the lane: its middle, its half extents along
/// the world's axes, and a seed.
pub(super) type Stretch = (Vec3, Vec3, u64);

/// Jellies in a stretch, how many of those carry a lamp, and clouds of sparks.
const JELLIES: usize = 9;
const LAMPS: usize = 2;
const CLOUDS: usize = 7;
/// How many moments of a stroke there are.
const PHASES: usize = 8;
/// How far off a jelly and a cloud are drawn, m.
const SEEN_M: [f32; 2] = [52., 24.];

#[derive(Default)]
pub(super) struct Jellies {
    loading: Option<Job<EngineResult<Vec<PreparedMesh>>>>,
    /// The moments of a jelly's stroke, and the cloud of sparks last.
    sets: Vec<LodId>,
    lamps: Vec<LampId>,
    stretches: Vec<Stretch>,
    shown: bool,
}

fn radial(a: f32) -> Vec3 {
    Vec3::new(a.sin(), 0., a.cos())
}

/// How far a bell is drawn together at a moment of its stroke: quickly in,
/// slowly out again.
fn squeeze(phase: f32) -> f32 {
    if phase < 0.3 { 0.5 - 0.5 * (phase / 0.3 * TAU * 0.5).cos() } else { (1. - (phase - 0.3) / 0.7).powi(2) }
}

/// A jelly whose bell is a metre wide, its rim at the height 0.
fn jelly(moment: usize) -> EngineResult<Mesh> {
    let phase = moment as f32 / PHASES as f32;
    let tight = squeeze(phase);
    let (wide, high) = (1. - 0.24 * tight, 0.36 * (1. + 0.28 * tight));
    let (rim, crown, pale) = (rgb(214, 30, 92), rgb(255, 74, 118), rgb(255, 170, 186));
    let bow = |t: f32| (0.5 * wide * (t * TAU * 0.25).cos().powf(0.72), high * (t * TAU * 0.25).sin());
    let mut bell = Mesh::new();
    let mut profile = vec![(0.03, 0.55 * high, rim), (0.27 * wide, 0.36 * high, rim), (0.45 * wide, -0.015, rim)];
    profile.extend([0.03, 0.2, 0.42, 0.66, 0.86, 0.985].map(|t| (bow(t).0, bow(t).1, rim.lerp(crown, (t * 2.4).min(1.)))));
    // The rim hangs in sixteen small lobes.
    turned(&mut bell, 32, &profile, |p, a| p - Vec3::Y * 0.022 * (a * 16.).cos() * (1. - p.y / (0.3 * high)).clamp(0., 1.))?;
    let mut lines = Mesh::new();
    for i in 0..8 {
        let d = radial(i as f32 * TAU / 8.);
        let on = |t: f32| d * bow(t).0 * 1.012 + Vec3::Y * bow(t).1 * 1.015;
        rib(&mut lines, [(on(0.06), 0.006), (on(0.34), 0.011), (on(0.62), 0.012), (on(0.9), 0.006)], pale)?;
    }
    // Four frilled arms from the middle and many fine threads from the rim
    // follow the stroke late.
    let trails = |t: f32, a: f32| radial(a) * 0.07 * t * ((t * 5.2 - phase * TAU + a * 2.).sin());
    for i in 0..4 {
        let a = i as f32 * TAU / 4. + 0.4;
        let at = |t: f32| radial(a) * (0.1 + 0.05 * t) + trails(t, a + 1.) - Vec3::Y * (0.75 * t - 0.4 * high);
        rib(&mut lines, [0., 0.25, 0.5, 0.75, 1.].map(|t| (at(t), 0.042 * (1. - 0.8 * t))), crown.lerp(pale, 0.5))?;
    }
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let long = 1.05 + 0.5 * (i as f32 * 2.7).sin().abs();
        let at = |t: f32| radial(a) * wide * (0.47 - 0.12 * t) + trails(t, a) - Vec3::Y * long * t;
        rib(&mut lines, [0., 0.3, 0.6, 1.].map(|t| (at(t), 0.0085 * (1. - 0.7 * t))), crown)?;
    }
    for (part, emission) in [(&mut bell, 0.75), (&mut lines, 1.3)] {
        let glows = SurfaceMaterial { emission, roughness: 0.45, ..SurfaceMaterial::DEFAULT };
        part.set_surface_material(glows.on_glow_channel(crate::glow::NIGHT_REEF));
    }
    bell.append_translated(&lines, Vec3::ZERO)?;
    Ok(bell)
}

/// Sparks strewn through a few metres of water.
fn cloud() -> EngineResult<Mesh> {
    let mut rng = Rng::new(0x5BA2);
    let mut m = Mesh::new();
    for _ in 0..90 {
        let at = Vec3::new(rng.range([-4., 4.]), rng.range([-2.6, 2.6]), rng.range([-4., 4.]));
        let size = 0.008 + 0.017 * rng.f32().powi(2);
        let dye = rgb(60, 210, 255).lerp(rgb(170, 255, 240), rng.f32());
        turned(&mut m, 4, &[(size * 0.3, -size, dye), (size, 0., dye), (size * 0.3, size, dye)], |p, _| at + p)?;
    }
    m.set_surface_material(SurfaceMaterial { emission: 5., ..SurfaceMaterial::DEFAULT });
    Ok(m)
}

/// Where a jelly of a stretch is, and the moment of its stroke.
fn drift(&(mid, half, seed): &Stretch, n: usize, time: f32) -> (Place, usize) {
    let mut rng = Rng::new(hash3(seed, n as i64, 1));
    let [a, b, c] = [0; 3].map(|_| rng.range([0., TAU]));
    let pace = rng.range([0.008, 0.014]);
    let size = rng.range([0.5, 1.15]);
    let stroke = time / (2.4 + 1.3 * size) + a;
    let way = |t: f32| {
        // It sways through its stretch, and climbs a little with each stroke.
        let lift = 0.11 * (stroke + (t - time) / (2.4 + 1.3 * size)) * TAU;
        Vec3::new((t * pace * 1.3 + a).sin(), 0.88 * (t * pace * 2.1 + b).sin(), (t * pace + c).sin()) * half
            + Vec3::Y * 0.05 * lift.sin()
    };
    let go = way(time + 0.5) - way(time - 0.5);
    let at = mid + way(time);
    let lean = Quat::from_rotation_arc(Vec3::Y, (Vec3::Y + Vec3::new(go.x, 0., go.z) * 1.6).normalize());
    let moment = (stroke.rem_euclid(1.) * PHASES as f32) as usize % PHASES;
    (Place::new(at.x, at.y, at.z).with_rotation(lean).with_scale(size), moment)
}

/// Where a cloud of sparks is: it turns and drifts very slowly.
fn cloud_at(&(mid, half, seed): &Stretch, n: usize, time: f32) -> Place {
    let mut rng = Rng::new(hash3(seed, n as i64, 2));
    let from = Vec3::new(rng.range([-1., 1.]), rng.range([-1., 0.6]), rng.range([-1., 1.])) * half * 1.1;
    let sway = Vec3::new((time * 0.05 + from.x).sin(), 0.5 * (time * 0.07 + from.z).sin(), (time * 0.04 + from.y).cos());
    let at = mid + from + sway * 0.8;
    Place::new(at.x, at.y, at.z).with_yaw_deg(time * 0.6 + from.x * 40.)
}

impl Jellies {
    pub(super) fn settle(&mut self, world: &mut World, stretches: Vec<Stretch>) -> EngineResult<()> {
        self.stretches = stretches;
        for id in self.lamps.drain(..) {
            world.remove_lamp(id);
        }
        for _ in 0..self.stretches.len() * LAMPS {
            self.lamps.push(world.add_lamp(lamp(Vec3::ZERO, 0.))?);
        }
        if self.sets.is_empty() && self.loading.is_none() && !self.stretches.is_empty() {
            let make = || (0..PHASES).map(jelly).chain([cloud()]).map(|m| Ok(m?.prepare())).collect();
            self.loading = Some(Job::start("jellies", make)?);
        }
        Ok(())
    }

    /// `dark`: 0 by day to 1 by night.
    pub(super) fn update(&mut self, world: &mut World, focus: Vec3, time: f32, dark: f32) -> EngineResult<()> {
        if let Some(made) = self.loading.as_ref().and_then(Job::poll) {
            self.loading = None;
            for (n, mesh) in made.map_err(EngineError::InvalidValue)??.into_iter().enumerate() {
                let id = super::instance(world, mesh, &[], 2. * SEEN_M[n / PHASES])?;
                for level in world.lod_levels(id)? {
                    world.set_airborne(level, true)?;
                }
                self.sets.push(id);
            }
        }
        if self.sets.is_empty() || (self.stretches.is_empty() && !self.shown) {
            return Ok(());
        }
        let mut places = vec![vec![]; self.sets.len()];
        for (k, stretch) in self.stretches.iter().enumerate() {
            for n in 0..JELLIES {
                let (place, moment) = drift(stretch, n, time);
                if n < LAMPS {
                    world.set_lamp(self.lamps[k * LAMPS + n], lamp(place.position, dark))?;
                }
                if place.position.distance(focus) < SEEN_M[0] {
                    places[moment].push(place);
                }
            }
            for n in (0..CLOUDS).filter(|_| dark > 0.2) {
                let place = cloud_at(stretch, n, time);
                if place.position.distance(focus) < SEEN_M[1] {
                    places[PHASES].push(place);
                }
            }
        }
        self.shown = places.iter().any(|p| !p.is_empty());
        self.sets.iter().zip(&places).try_for_each(|(id, at)| world.set_lod_places(*id, at))
    }
}

fn lamp(at: Vec3, dark: f32) -> Lamp {
    Lamp::point(at, rgb(255, 84, 120), 5. * dark, 5.).shadows(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_jelly_faces_out_at_every_moment_and_drifts_without_a_jump() {
        for moment in [0, 2] {
            let mesh = jelly(moment).unwrap();
            assert!(mesh.face_count() < 2400, "{} faces", mesh.face_count());
            assert!(engine::inside_out::find(&mesh.build()).is_empty(), "a face looks in");
        }
        let stretch = (Vec3::new(5., -7., 3.), Vec3::new(14., 3., 7.), 9);
        for n in 0..JELLIES {
            let at = |i: i32| drift(&stretch, n, i as f32 / 30.).0.position;
            for i in 0..600 {
                assert!(at(i).distance(at(i + 1)) < 0.02, "it jumps");
                assert!((at(i) - stretch.0).abs().cmple(stretch.1 + 0.1).all(), "it leaves its water");
            }
        }
    }
}
