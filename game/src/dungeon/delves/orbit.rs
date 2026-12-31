//! Stones that circle a middle on their own beat (`Fitting::Orbit`): lumps of a wall with the mortar
//! still in them, each with a wake of light behind it, so that one sees from afar which way it goes
//! and when it comes. Where they are is `HazardZone::stone_at`, for the host too (`host_orbit.rs`).
use crate::dungeon::add_turned_box;
use engine::prelude::*;
use engine::rng::name_hash;
use solvane_areas::dungeon::HazardZone;
use solvane_areas::noise::Rng;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
/// They move, and shine, only while someone is this near.
const NEAR_M: f32 = 90.;
/// A stone is heard when it has come this near.
const HEARD_M: f32 = 7.5;
/// The wake: how much of the ring it takes (radians), and its points.
const WAKE_RAD: f32 = 0.55;
const WAKE_POINTS: usize = 9;
/// It is laid in sheets that all begin at the stone and end one after the other, so that it fades out.
const SHEETS: usize = 6;

/// One ring of stones, made off the frame thread.
#[derive(engine_shelf::Keep)]
pub struct Ring {
    spec: HazardZone,
    stones: Vec<PreparedMesh>,
}

/// Three courses of cut blocks torn out of a wall, none of them whole.
fn lump(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let half = solvane_areas::dungeon::orbit::STONE_M;
    for course in 0..3 {
        let y = (course as f32 - 1.) * half * 0.62;
        let blocks = if course == 1 { 3 } else { 2 };
        for b in 0..blocks {
            let long = half * 1.7 / blocks as f32;
            let x = (b as f32 - (blocks - 1) as f32 * 0.5) * long * 1.02 + rng.range([-0.06, 0.06]);
            let turn = engine::glam::Quat::from_euler(
                engine::glam::EulerRot::YXZ,
                rng.range([-0.09, 0.09]),
                rng.range([-0.06, 0.06]),
                rng.range([-0.06, 0.06]),
            );
            let size = Vec3::new(long * 0.5, half * 0.315, half * rng.range([0.5, 0.74]));
            let c = rgb(214, 207, 196).lerp(rgb(150, 142, 138), rng.f32());
            add_turned_box(&mut m, Vec3::new(x, y, rng.range([-0.12, 0.12])), [turn * X, turn * Y, turn * Z], size, c)?;
        }
    }
    // The rubble core of the wall, with mortar on it.
    add_turned_box(&mut m, Vec3::ZERO, [X, Y, Z], Vec3::new(half * 0.72, half * 0.8, half * 0.34), rgb(112, 104, 98))?;
    for _ in 0..7 {
        let at = Vec3::new(rng.range([-0.45, 0.45]), rng.range([-0.4, 0.4]), rng.range([-0.45, 0.45])) * half * 1.4;
        let turn = engine::glam::Quat::from_rotation_y(rng.range([0., 6.])) * engine::glam::Quat::from_rotation_x(rng.range([-1., 1.]));
        let size = Vec3::new(rng.range([0.1, 0.24]), rng.range([0.08, 0.17]), rng.range([0.1, 0.22]));
        add_turned_box(&mut m, at, [turn * X, turn * Y, turn * Z], size, rgb(122, 114, 108))?;
    }
    let marble = crate::land::textures_dir().join("marble_face");
    crate::material_assets::layer(marble, 3.2)?.apply_triplanar(&mut m)?;
    m.set_surface_material(SurfaceMaterial::STONE.with_seed(rng.range([0., 900.])));
    Ok(m)
}

fn violet() -> Color {
    rgb(168, 124, 255)
}

impl Ring {
    pub fn prepare(spec: &HazardZone) -> EngineResult<Self> {
        let mut rng = Rng::new(name_hash(0, &spec.id));
        let stones = (0..spec.stones()).map(|_| Ok(lump(&mut rng)?.prepare())).collect::<EngineResult<_>>()?;
        Ok(Self { spec: spec.clone(), stones })
    }

    pub fn place(self, world: &mut World) -> EngineResult<LiveRing> {
        let mut stones = vec![];
        for (k, mesh) in self.stones.into_iter().enumerate() {
            let [x, y, z] = self.spec.stone_at(k, 0.);
            let lamp = Lamp::point(Vec3::new(x, y, z), violet(), 3., 6.).shadows(false);
            stones.push(Flying { body: world.place_prepared(mesh, Place::new(x, y, z))?, lamp: world.add_lamp(lamp)?, wake: vec![], close: false });
        }
        Ok(LiveRing { id: self.spec.id.clone(), spec: self.spec, stones })
    }
}

struct Flying {
    body: EntityId,
    lamp: LampId,
    wake: Vec<FxLineId>,
    close: bool,
}

/// A ring of stones in the world.
pub struct LiveRing {
    pub id: String,
    spec: HazardZone,
    stones: Vec<Flying>,
}

impl LiveRing {
    /// Once a frame. The sound of a stone that comes by now, if one does.
    pub fn sync(&mut self, world: &mut World, time: f32) -> EngineResult<Option<(&'static str, Vec3)>> {
        let eye = world.camera().eye();
        let near = eye.distance(Vec3::from_array(self.spec.center)) < NEAR_M + self.spec.radius_m;
        let mut heard = None;
        for (k, stone) in self.stones.iter_mut().enumerate() {
            if !near {
                for id in stone.wake.drain(..) {
                    world.fx_lines_mut().remove(id);
                }
                continue;
            }
            let at = Vec3::from_array(self.spec.stone_at(k, time));
            let a = self.spec.stone_angle(k, time);
            // It turns over slowly as it flies, each a little differently.
            let roll = (time * (9. + 4. * k as f32)).rem_euclid(360.);
            let place = Place::new(at.x, at.y + 0.08 * (time * 1.3 + k as f32 * 2.).sin(), at.z);
            world.set_place(stone.body, place.with_yaw_deg(a.to_degrees()).with_roll_deg(roll))?;
            world.set_lamp_position(stone.lamp, at)?;
            for sheet in 0..SHEETS {
                let long = (sheet + 1) as f32 / SHEETS as f32;
                let points = wake(&self.spec, a, at.y, long);
                match stone.wake.get(sheet).and_then(|id| world.fx_lines_mut().get_mut(*id)) {
                    Some(line) => line.points = points,
                    None => {
                        let line = FxLine::open(points, violet()).width(0.5 - 0.34 * long).glow(1.1).opacity(0.085);
                        stone.wake.push(world.fx_lines_mut().spawn(line)?);
                    }
                }
            }
            let close = eye.distance(at) < HEARD_M;
            if close && !stone.close {
                heard = Some(("stone_passes", at));
            }
            stone.close = close;
        }
        Ok(heard)
    }
}

/// The way that a stone at angle `a` has just come, as far back as the share `long` of its wake.
fn wake(spec: &HazardZone, a: f32, y: f32, long: f32) -> Vec<Vec3> {
    let c = Vec3::from_array(spec.center);
    (0..WAKE_POINTS)
        .map(|i| {
            let (sin, cos) = (a - 0.02 - WAKE_RAD * long * i as f32 / (WAKE_POINTS - 1) as f32).sin_cos();
            Vec3::new(c.x + sin * spec.radius_m, y, c.z + cos * spec.radius_m)
        })
        .collect()
}
