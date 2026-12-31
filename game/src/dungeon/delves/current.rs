//! Current in a dungeon's water: cables hang from the roof with their bare ends
//! in it. They spit sparks as a warning, then blue arcs run over the whole
//! surface and light the room from below. It follows the host's one hazard
//! clock, as [`steam`](super::steam) does, and reaches exactly as far as the water.
use crate::dungeon::landmarks::forms::{boss, dimmed, turned};
use crate::dungeon::landmarks::cord;
use engine::fx_lines::{shapes, FxLine, FxLineId};
use engine::prelude::*;
use engine::rng::{name_hash, smoothstep};
use solvane_areas::dungeon::{HazardPhase, HazardZone, Warren};
use solvane_areas::noise::Rng;

const Y: Vec3 = Vec3::Y;
/// Arcs only while someone is this near.
const NEAR_M: f32 = 70.;
/// The surface is asked for water every so many metres.
const GRID_M: f32 = 0.9;
/// An arc jumps this far at least and at most.
const JUMP_M: [f32; 2] = [1.4, 4.6];
/// The arcs find new ways so many times a second.
const FLICKERS: f32 = 13.;
/// How far apart the cables hang.
const APART_M: f32 = 5.5;

/// One stretch of live water, made off the frame thread.
#[derive(engine_shelf::Keep)]
pub struct Bath {
    id: String,
    middle: Vec3,
    reach_m: f32,
    /// Places on the surface.
    wet: Vec<Vec3>,
    /// Where the cables go in.
    ends: Vec<Vec3>,
    cables: PreparedMesh,
}

/// Where water stands in the zone: places on its surface.
fn surface(w: &Warren, h: &HazardZone) -> Vec<Vec3> {
    let n = (h.radius_m / GRID_M) as i32;
    let mut wet = vec![];
    for (i, j) in (-n..=n).flat_map(|i| (-n..=n).map(move |j| (i, j))) {
        let [x, z] = [h.center[0] + i as f32 * GRID_M, h.center[2] + j as f32 * GRID_M];
        let level = w.water_level(x, z).filter(|l| (*l - h.center[1]).abs() < h.height_m + 0.5);
        if let Some(y) = level.filter(|y| h.contains([x, y - 0.1, z]) && w.open([x, y + 0.6, z]) > 0.4) {
            wet.push(Vec3::new(x, y + 0.03, z));
        }
    }
    wet
}

/// The places farthest from each other: where cables hang in.
fn spread(wet: &[Vec3], apart: f32) -> Vec<Vec3> {
    let mut ends: Vec<Vec3> = vec![];
    let off = |p: Vec3, ends: &[Vec3]| ends.iter().map(|e| e.distance(p)).fold(f32::MAX, f32::min);
    while let Some(p) = wet.iter().copied().max_by(|a, b| off(*a, &ends).total_cmp(&off(*b, &ends))) {
        if off(p, &ends) < apart || ends.len() > 6 {
            break;
        }
        ends.push(p);
    }
    ends
}

/// The rock over `p`, if there is any within 30 m.
fn roof(w: &Warren, p: Vec3) -> Option<f32> {
    (4..150).map(|i| p.y + 0.2 * i as f32).find(|y| w.open([p.x, *y, p.z]) <= 0.)
}

impl Bath {
    pub fn prepare(w: &Warren, h: &HazardZone) -> EngineResult<Self> {
        let mut rng = Rng::new(name_hash(0xa3c5, &h.id));
        let wet = surface(w, h);
        if wet.len() < 8 {
            return Err(EngineError::InvalidValue(format!("{}: no water for its current", h.id)));
        }
        let middle = wet.iter().copied().sum::<Vec3>() / wet.len() as f32;
        let ends = spread(&wet, APART_M);
        let mut m = Mesh::new();
        let rubber = rgb(46, 42, 40);
        for end in &ends {
            let foot = *end - middle;
            let up = Vec3::new(end.x + rng.range([-0.7, 0.7]), end.y, end.z + rng.range([-0.7, 0.7]));
            let Some(top) = roof(w, up) else { continue };
            let top = up.with_y(top + 0.15) - middle;
            // Two strands, and a bundle of bare copper where they end.
            for k in [-1., 1.] {
                let aside = Vec3::new(k * 0.07, 0., k * 0.05);
                cord(&mut m, top + aside, foot + aside * 0.6 + Y * 0.16, [0.12, 0.045], rubber)?;
            }
            turned(&mut m, top - Y * 0.42, [(0., 0.05, 0.), (0.05, 0.13, 0.), (0.12, 0.13, 0.), (0.15, 0.07, 0.), (0.2, 0.12, 0.), (0.27, 0.12, 0.), (0.3, 0.06, 0.), (0.45, 0.06, 0.)], 12, rgb(214, 206, 190))?;
            boss(&mut m, foot + Y * 0.17, 0.085, dimmed(rubber, 1.3))?;
            for _ in 0..7 {
                let d = Vec3::new(rng.range([-0.13, 0.13]), -0.16, rng.range([-0.13, 0.13]));
                cord(&mut m, foot + Y * 0.15, foot + d, [0., 0.011], rgb(214, 128, 82))?;
            }
        }
        m.set_surface_material(SurfaceMaterial { roughness: 0.5, ..Default::default() });
        Ok(Self { id: h.id.clone(), middle, reach_m: h.radius_m, wet, ends, cables: m.prepare() })
    }

    pub fn place(self, world: &mut World) -> EngineResult<LiveBath> {
        let c = self.middle;
        world.place_prepared(self.cables, Place::new(c.x, c.y, c.z))?;
        let mut lamps = vec![];
        for at in std::iter::once(c + Y * 1.6).chain(self.ends.iter().map(|e| *e + Y * 0.35)) {
            lamps.push((world.add_lamp(blue(at, 0., 3.))?, at));
        }
        Ok(LiveBath { id: self.id, middle: c, reach_m: self.reach_m, wet: self.wet, ends: self.ends, lamps, arcs: vec![], sparks: vec![], stage: 0, step: 0 })
    }
}

fn blue(at: Vec3, strength: f32, reach: f32) -> Lamp {
    Lamp::point(at, rgb(120, 178, 255), strength, reach).shadows(false)
}

/// How strongly it runs (0..1), and how much the ends spit.
fn power(phase: HazardPhase) -> [f32; 2] {
    match phase {
        HazardPhase::Dormant => [0., 0.],
        HazardPhase::Warning(p) => [0., 0.3 + 0.7 * p],
        HazardPhase::Active(p) => [smoothstep(0., 0.05, p) * (1. - smoothstep(0.85, 1., p)), 1.],
    }
}

/// The ways of the arcs at one moment: from one place on the water to the next.
fn arcs(wet: &[Vec3], ends: &[Vec3], step: u64) -> Vec<Vec<Vec3>> {
    let mut rng = Rng::new(0x51a5_0000 ^ step.wrapping_mul(0x9e37_79b9));
    let mut any = |of: &[Vec3]| of[(rng.f32() * of.len() as f32) as usize % of.len()];
    let most = (wet.len() / 14).clamp(5, 16);
    let mut out = vec![];
    for k in 0..most * 3 {
        let from = if k % 3 == 0 && !ends.is_empty() { any(ends) } else { any(wet) };
        let to = any(wet);
        if !(JUMP_M[0]..JUMP_M[1]).contains(&from.distance(to)) {
            continue;
        }
        let mut way = shapes::lightning(from, to, 4, 0.2, (step as u32).wrapping_mul(31).wrapping_add(k as u32));
        for p in &mut way {
            // Over the water, never in it.
            p.y = from.y + (p.y - from.y).abs() * 0.8;
        }
        out.push(way);
        if out.len() == most {
            break;
        }
    }
    out
}

/// Live water in the world.
pub struct LiveBath {
    pub id: String,
    middle: Vec3,
    reach_m: f32,
    wet: Vec<Vec3>,
    ends: Vec<Vec3>,
    lamps: Vec<(LampId, Vec3)>,
    arcs: Vec<FxLineId>,
    sparks: Vec<EmitterId>,
    /// 0 quiet, 1 spitting, 2 running.
    stage: u8,
    step: u64,
}

impl LiveBath {
    /// Once a frame. The sound that begins now, if one does.
    pub fn sync(&mut self, world: &mut World, phase: HazardPhase, time: f32) -> EngineResult<Option<(&'static str, Vec3)>> {
        let near = world.camera().eye().distance(self.middle) < NEAR_M + self.reach_m;
        let phase = if near { phase } else { HazardPhase::Dormant };
        let stage = match phase {
            HazardPhase::Dormant => 0,
            HazardPhase::Warning(_) => 1,
            HazardPhase::Active(_) => 2,
        };
        let step = (time * FLICKERS) as u64;
        if stage > 0 && step != self.step || stage != self.stage {
            self.step = step;
            self.run(world, power(phase))?;
        }
        if stage == self.stage {
            return Ok(None);
        }
        let begun = stage > self.stage;
        self.stage = stage;
        self.spit(world)?;
        let name = if stage == 2 { "current_run" } else { "current_spit" };
        Ok(begun.then_some((name, self.middle + Y)))
    }

    /// New ways for the arcs, and the light that they give.
    fn run(&mut self, world: &mut World, [runs, spits]: [f32; 2]) -> EngineResult<()> {
        for id in self.arcs.drain(..) {
            world.fx_lines_mut().remove(id);
        }
        let mut rng = Rng::new(self.step);
        if runs > 0.02 {
            for way in arcs(&self.wet, &self.ends, self.step) {
                for (width, glow, opacity) in [(0.022, 9., runs), (0.11, 2.2, 0.35 * runs)] {
                    let mut line = FxLine::open(way.clone(), rgb(150, 200, 255));
                    (line.width, line.glow, line.opacity) = (width, glow, opacity);
                    self.arcs.push(world.fx_lines_mut().spawn(line)?);
                }
            }
        }
        for (i, (id, at)) in self.lamps.iter().enumerate() {
            let flicker = rng.range([0.45, 1.]);
            let lamp = if i == 0 {
                blue(*at, 16. * runs * flicker, self.reach_m * 1.5 + 4.)
            } else {
                blue(*at, (2.2 * spits + 5. * runs) * flicker, 7.)
            };
            world.set_lamp(*id, lamp)?;
        }
        Ok(())
    }

    /// Sparks at the bare ends while it is not quiet.
    fn spit(&mut self, world: &mut World) -> EngineResult<()> {
        world.particles_mut().stop_all(&self.sparks);
        self.sparks.clear();
        for end in self.ends.iter().filter(|_| self.stage > 0) {
            let sparks = ParticleEmitter::embers(*end + Y * 0.12, 1.)
                .with_rate(if self.stage == 2 { 40. } else { 24. })
                .with_spread(Vec3::new(0.12, 0.05, 0.12))
                .with_velocity(Y * 1.6)
                .with_velocity_jitter(Vec3::new(1.7, 1.3, 1.7))
                .with_color(rgba(196, 224, 255, 255))
                .with_secondary_color(rgba(96, 150, 255, 0))
                .with_lifetime(0.7);
            self.sparks.push(world.particles_mut().start(sparks)?);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pond() -> Vec<Vec3> {
        (0..400).map(|i| Vec3::new((i % 20) as f32 * 0.9, 5., (i / 20) as f32 * 0.9)).collect()
    }

    #[test]
    fn arcs_stay_on_the_water_and_find_new_ways() {
        let (wet, ends) = (pond(), spread(&pond(), APART_M));
        assert!(ends.len() > 3, "{ends:?}");
        let now = arcs(&wet, &ends, 7);
        assert!(now.len() >= 5);
        for p in now.iter().flatten() {
            assert!((5. ..6.5).contains(&p.y) && p.x > -1.5 && p.x < 19. && p.z > -1.5 && p.z < 19., "{p}");
        }
        assert_ne!(now, arcs(&wet, &ends, 8));
    }

    /// Water that ends at a step is no longer the pool one thinks of, and the
    /// game would stop at its loading screen.
    #[test]
    fn every_current_finds_its_water() {
        let dir = solvane_base::repo::data().join("dungeons");
        let mut seen = 0;
        for file in std::fs::read_dir(&dir).unwrap().map(|f| f.unwrap().path()) {
            if !std::fs::read_to_string(&file).unwrap().contains("\"of\": \"current\"") {
                continue;
            }
            let w = Warren::load(&dir, file.file_stem().unwrap().to_str().unwrap()).unwrap();
            for h in w.fittings.hazards.iter().filter(|h| h.kind == solvane_areas::dungeon::HazardKind::Current) {
                seen += 1;
                assert!(surface(&w, h).len() >= 8, "{}: no water for its current", h.id);
            }
        }
        assert!(seen > 0);
    }

    #[test]
    fn it_runs_only_while_it_harms() {
        assert_eq!(power(HazardPhase::Dormant), [0., 0.]);
        assert_eq!(power(HazardPhase::Warning(1.))[0], 0.);
        assert!(power(HazardPhase::Active(0.4))[0] > 0.99 && power(HazardPhase::Active(1.))[0] < 0.01);
    }
}
