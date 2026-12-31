//! Deep mud on a dungeon's floor: black peat with scum on it, in which bubbles
//! swell and burst, and round it, on firm ground only, tall pale reeds. What it
//! does to whoever wades in it is the host's (`host_mire.rs`).
use crate::dungeon::landmarks::forms::dimmed;
use crate::towns::architecture::rib;
use engine::prelude::*;
use engine::rng::{name_hash, smoothstep};
use solvane_areas::dungeon::{HazardKind, HazardZone, Warren};
use solvane_areas::noise::{fbm2, Rng};
use solvane_base::flat;
use std::f32::consts::TAU;

const Y: Vec3 = Vec3::Y;
/// How high the mud lies over the floor: one stands in it over the ankles.
/// `tools/creatures/mud_blister.py` has the same number.
const MUD_M: f32 = 0.2;
const RINGS: usize = 14;
/// Between one spoke and the next at the rim (m).
const SPOKE_M: f32 = 0.55;
/// Floor that lies farther from the level of the mud than this ends it.
const STEP_M: f32 = 0.5;
/// Between one clump of reeds and the next along the rim (m), and how far they stand back from it.
const CLUMP_M: f32 = 0.3;
const BELT_M: f32 = 1.5;
/// Bubbles rise only while someone is this near.
const NEAR_M: f32 = 45.;

/// One bubble: where it rises, how wide it gets, and its own beat.
#[derive(Clone, Copy, engine_shelf::Keep)]
struct Bubble {
    at: Vec3,
    wide_m: f32,
    every_s: f32,
    late_s: f32,
}

impl Bubble {
    /// Its size now, as wide and high as a share of `wide_m`. It swells slowly, then bursts.
    fn size(&self, time: f32) -> [f32; 2] {
        let t = ((time + self.late_s) / self.every_s).fract();
        let swells = smoothstep(0., 0.86, t);
        if t < 0.86 {
            [0.35 + 0.65 * swells, swells]
        } else {
            // It sinks into a ring that runs out.
            let gone = (t - 0.86) / 0.14;
            [1. + 0.7 * gone, 0.16 * (1. - gone)]
        }
    }
}

/// One stretch of deep mud, made off the frame thread.
#[derive(engine_shelf::Keep)]
pub struct Mud {
    id: String,
    center: Vec3,
    skin: PreparedMesh,
    reeds: PreparedMesh,
    bubbles: Vec<Bubble>,
    bubble: Mesh,
}

/// How far the mud runs from the middle towards `out`: to its rim, into the
/// foot of a wall, or to where the floor steps up or down.
fn reach(floor: &dyn Fn(f32, f32) -> Option<f32>, c: Vec3, out: Vec3, rim: f32) -> (f32, bool) {
    let mut r = 0.5;
    while r < rim {
        let p = c + out * r;
        match floor(p.x, p.z) {
            None => return (r + 0.35, true),
            Some(y) if (y - c.y).abs() > STEP_M => return ((r - 0.35).max(0.4), false),
            _ => r += 0.25,
        }
    }
    (rim, false)
}

/// A clump of reeds a metre and a half high, some of them broken, one or two with a brown head.
fn clump(m: &mut Mesh, foot: Vec3, size: f32, rng: &mut Rng) -> EngineResult<()> {
    let straw = [rgb(214, 200, 160), rgb(178, 168, 128), rgb(232, 224, 196)];
    for i in 0..15 {
        let a = TAU * (i as f32 + rng.f32()) / 15.;
        let out = Vec3::new(a.sin(), 0., a.cos());
        let high = rng.range([0.9, 1.75]) * size;
        let lean = rng.range([0.04, 0.3]);
        let broken = rng.f32() < 0.16;
        let root = foot + out * rng.range([0.02, 0.24]) * size - Y * 0.08;
        let mid = root + Y * high * 0.55 + out * high * lean * 0.3;
        let tip = if broken { mid + out * high * 0.34 - Y * high * 0.16 } else { root + Y * high + out * high * lean };
        let c = dimmed(straw[i % 3], rng.range([0.7, 1.05]));
        let side = out.cross(Y).normalize_or(Vec3::X) * rng.range([0.009, 0.016]) * size.max(0.8);
        let mut blade = Mesh::new();
        let mut at = |p: Vec3, by: f32| -> EngineResult<PointId> {
            let id = blade.add_point(p)?;
            blade.set_point_color(id, dimmed(c, by))?;
            Ok(id)
        };
        let [a, b] = [at(root - side, 0.45)?, at(root + side, 0.45)?];
        let [d, e] = [at(mid + side * 0.8, 0.9)?, at(mid - side * 0.8, 0.9)?];
        let top = at(tip, 1.1)?;
        blade.add_quad(a, b, d, e)?;
        blade.add_quad(e, d, b, a)?;
        blade.add_triangle(e, d, top)?;
        blade.add_triangle(top, d, e)?;
        m.append_translated(&blade, Vec3::ZERO)?;
        if !broken && i % 8 == 3 {
            let up = (tip - mid).normalize_or(Y);
            rib(m, [(tip - up * 0.05, 0.005), (tip + up * 0.01, 0.021 * size), (tip + up * 0.15 * size, 0.019 * size), (tip + up * 0.17 * size, 0.004)], rgb(92, 62, 40))?;
        }
    }
    Ok(())
}

/// Half a ball of stretched mud, one metre wide and as high as half of it, open below.
fn bubble() -> EngineResult<Mesh> {
    const SIDES: usize = 12;
    const ROWS: usize = 5;
    let mut m = Mesh::new();
    let mut under: Vec<PointId> = vec![];
    for i in 0..=ROWS {
        let up = i as f32 / ROWS as f32 * TAU / 4.;
        let ring = (0..SIDES)
            .map(|k| {
                let a = TAU * k as f32 / SIDES as f32;
                let id = m.add_point(Vec3::new(a.sin() * up.cos().max(0.02), up.sin(), a.cos() * up.cos().max(0.02)) * 0.5)?;
                m.set_point_color(id, dimmed(rgb(92, 80, 60), 0.6 + 0.4 * up.sin()))?;
                Ok(id)
            })
            .collect::<EngineResult<Vec<_>>>()?;
        for k in 0..SIDES * usize::from(i > 0) {
            let l = (k + 1) % SIDES;
            m.add_quad(under[k], under[l], ring[l], ring[k])?;
        }
        under = ring;
    }
    m.smooth_normals(80.);
    m.set_surface_material(SurfaceMaterial { roughness: 0.12, ..Default::default() });
    Ok(m)
}

impl Mud {
    pub fn prepare(w: &Warren, h: &HazardZone) -> EngineResult<Self> {
        let at = Vec3::from_array(h.center);
        let floor = |x: f32, z: f32| w.drawn_floor(x, at.y, z);
        let Some(level) = floor(at.x, at.z) else {
            return Err(EngineError::InvalidValue(format!("{}: no floor under its mud", h.id)));
        };
        let c = at.with_y(level);
        let seed = name_hash(0x3a1d, &h.id);
        let mut rng = Rng::new(seed);
        let spokes = ((TAU * h.radius_m / SPOKE_M) as usize).max(18);
        let out = |k: usize| {
            let a = TAU * k as f32 / spokes as f32;
            Vec3::new(a.sin(), 0., a.cos())
        };
        // Its rim runs in and out a little, and never beyond where it holds one.
        let rims: Vec<(f32, bool)> = (0..spokes)
            .map(|k| {
                let o = out(k) * h.radius_m * 0.45;
                reach(&floor, c, out(k), h.radius_m * (0.95 + 0.12 * fbm2(seed, o.x, o.z, 3)))
            })
            .collect();
        let mut skin = Mesh::new();
        let mut inner: Vec<PointId> = vec![];
        for i in 0..=RINGS {
            let t = i as f32 / RINGS as f32;
            let ring = (0..spokes)
                .map(|k| {
                    let (rim, walled) = rims[k];
                    let p = c + out(k) * rim * t;
                    let folds = 0.035 * fbm2(seed ^ 7, p.x * 0.9, p.z * 0.9, 3) + 0.012 * fbm2(seed ^ 9, p.x * 4., p.z * 4., 2);
                    // It thins out towards firm ground, and goes under it.
                    let edge = if walled { 0. } else { smoothstep(0.8, 1., t) };
                    let ground = floor(p.x, p.z).unwrap_or(c.y) - c.y - 0.07;
                    let y = (MUD_M + folds) * (1. - edge) + ground.min(MUD_M) * edge;
                    let id = skin.add_point(Vec3::new(p.x - c.x, y, p.z - c.z))?;
                    skin.set_point_uv(id, [p.x, p.z])?;
                    let c = rgb(226, 214, 202).lerp(rgb(128, 118, 112), fbm2(seed ^ 3, p.x * 0.5, p.z * 0.5, 2) * 0.5 + 0.5);
                    skin.set_point_color(id, c)?;
                    Ok(id)
                })
                .collect::<EngineResult<Vec<_>>>()?;
            for k in 0..spokes * usize::from(i > 0) {
                let l = (k + 1) % spokes;
                if i == 1 {
                    skin.add_triangle(inner[k], ring[k], ring[l])?;
                } else {
                    skin.add_quad(inner[k], ring[k], ring[l], inner[l])?;
                }
            }
            inner = ring;
        }
        crate::material_assets::layer(crate::land::textures_dir().join("bog_pool"), 2.6)?.apply_scaled(&mut skin, 2.6)?;
        // Wet: whatever hangs over it shines in it.
        skin.set_surface_material(SurfaceMaterial { roughness: 0.2, ..Default::default() });
        let others: Vec<&HazardZone> = w.fittings.hazards.iter().filter(|o| o.kind == HazardKind::Mire && o.id != h.id).collect();
        let dry = |p: Vec3| others.iter().all(|o| flat::dist(p, o.center) > o.radius_m + 0.2 || (p.y - o.center[1]).abs() > 2.);
        let mut reeds = Mesh::new();
        let clumps = (TAU * h.radius_m / CLUMP_M) as usize;
        for i in 0..clumps {
            let k = (i * spokes / clumps + (rng.f32() * 2.) as usize) % spokes;
            let (rim, walled) = rims[k];
            // Thickest at the edge.
            let foot = c + out(k) * (rim + 0.12 + BELT_M * rng.f32().powi(2));
            let Some(y) = floor(foot.x, foot.z).filter(|y| !walled && (y - c.y).abs() < STEP_M && dry(foot)) else { continue };
            // In drifts: here thick and tall, there nothing.
            let grows = fbm2(seed ^ 11, foot.x * 0.35, foot.z * 0.35, 2);
            if grows > -0.35 {
                clump(&mut reeds, foot.with_y(y) - c, 0.75 + 0.45 * smoothstep(-0.35, 0.4, grows) * rng.range([0.8, 1.2]), &mut rng)?;
            }
        }
        reeds.set_surface_material(SurfaceMaterial { roughness: 0.8, ..Default::default() });
        let bubbles = (0..(h.radius_m * 1.6) as usize + 2)
            .map(|_| {
                let k = (rng.f32() * spokes as f32) as usize % spokes;
                let p = out(k) * (rims[k].0 - 0.7).max(0.) * rng.f32().sqrt() * 0.95;
                Bubble { at: c + p + Y * MUD_M, wide_m: rng.range([0.12, 0.46]), every_s: rng.range([2.6, 7.]), late_s: rng.range([0., 9.]) }
            })
            .collect();
        Ok(Self { id: h.id.clone(), center: c, skin: skin.prepare(), reeds: reeds.prepare(), bubbles, bubble: bubble()? })
    }

    pub fn place(self, world: &mut World) -> EngineResult<LiveMud> {
        let at = Place::new(self.center.x, self.center.y, self.center.z);
        let skin = world.place_prepared(self.skin, at)?;
        let reeds = world.place_prepared(self.reeds, at)?;
        let bubble = world.spawn_instanced(self.bubble);
        for id in [skin, reeds, bubble] {
            world.set_passable(id, true)?;
        }
        let mut live = LiveMud { id: self.id, center: self.center, bubbles: self.bubbles, bubble, still: false };
        live.swell(world, 0.)?;
        Ok(live)
    }
}

/// Deep mud in the world.
pub struct LiveMud {
    pub id: String,
    center: Vec3,
    bubbles: Vec<Bubble>,
    bubble: EntityId,
    still: bool,
}

impl LiveMud {
    fn swell(&mut self, world: &mut World, time: f32) -> EngineResult<()> {
        let places: Vec<Place> = (self.bubbles.iter())
            .map(|b| {
                let [wide, high] = b.size(time);
                Place::new(b.at.x, b.at.y - 0.02, b.at.z).with_stretch(Vec3::new(wide, high.max(0.02), wide) * b.wide_m)
            })
            .collect();
        world.set_instances(self.bubble, &places)
    }

    /// Once a frame. The mud makes no sound that begins at a moment.
    pub fn sync(&mut self, world: &mut World, time: f32) -> EngineResult<Option<(&'static str, Vec3)>> {
        let still = world.camera().eye().distance(self.center) > NEAR_M;
        if !still || !self.still {
            self.still = still;
            self.swell(world, time)?;
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mud_ends_at_a_step_and_runs_into_a_wall() {
        let floor = |x: f32, _: f32| (x < 5.).then_some(if x < -2. { 1. } else { 0. });
        let (to_wall, walled) = reach(&floor, Vec3::ZERO, Vec3::X, 8.);
        assert!(walled && (5. ..5.8).contains(&to_wall), "{to_wall}");
        let (to_step, walled) = reach(&floor, Vec3::ZERO, Vec3::NEG_X, 8.);
        assert!(!walled && (1.3..2.1).contains(&to_step), "{to_step}");
        assert_eq!(reach(&floor, Vec3::ZERO, Vec3::Z, 4.), (4., false));
    }

    #[test]
    fn a_bubble_swells_and_bursts() {
        let b = Bubble { at: Vec3::ZERO, wide_m: 0.3, every_s: 4., late_s: 0. };
        assert!(b.size(3.)[1] > 0.9 && b.size(3.9)[1] < 0.1 && b.size(0.1)[1] < 0.1);
    }
}
