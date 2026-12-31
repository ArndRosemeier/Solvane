//! Decorative tidal transmission. Only the access gate has gameplay collision.
//! Its authoritative latch also disengages the upper wheel, even on a late join.
use super::{bad, hoist, weather};
use engine::prelude::*;
use engine::solids::Solid;
use serde::Deserialize;
use solvane_areas::dungeon::{FixtureKind, Warren};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mill {
    chamber: String,
    at: [f32; 2],
    clutch: String,
    height_m: f32,
    radius_m: f32,
    period_s: f32,
}

#[derive(engine_shelf::Keep)]
pub(super) struct Wheel {
    mesh: PreparedMesh,
    at: Place,
    clutch: String,
    period: f32,
    loose: bool,
    moves: Moves,
}

/// How a wheel turns, or that it is none and goes up and down.
#[derive(Clone, Copy, PartialEq, Debug, engine_shelf::Keep)]
enum Moves {
    Upright,
    Axle,
    /// So high (m), from the place it was given and back; `ahead`: its share of a stroke.
    Pumps { reach_m: f32, ahead: f32 },
}

impl Mill {
    pub(super) fn prepare(
        &self,
        w: &Warren,
        surfaces: &mut Vec<(PreparedMesh, Place)>,
        lamps: &mut Vec<Lamp>,
        solids: &mut Vec<(Place, Vec3)>,
    ) -> EngineResult<Vec<Wheel>> {
        let (p, _) = w.chamber_spot(&self.chamber, self.at).map_err(bad)?;
        let base = Vec3::from_array(p);
        if self.period_s < 5.
            || self.height_m < 20.
            || self.radius_m < 4.
            || !w
                .fittings
                .fixtures
                .iter()
                .any(|f| f.id == self.clutch && matches!(f.kind, FixtureKind::ProgressDoor(_)))
        {
            return Err(bad("tide mill needs a working clutch and a clear shaft"));
        }
        let h = self.height_m;
        let origin = Place::new(p[0], p[1], p[2]);
        let mut spindle = Mesh::cylinder(
            Vec3::Y * h * 0.5,
            Vec3::Y,
            1.65,
            h + 2.,
            32,
            rgb(37, 114, 109),
        )?;
        let mut wheels = vec![];
        let mut seams = Mesh::new();
        for (i, t) in [0.16, 0.51, 0.86].into_iter().enumerate() {
            let y = h * t;
            let at = Place::new(p[0], p[1] + y, p[2]).with_roll_deg(90.);
            let mut mesh = hoist::wheel(self.radius_m, i == 0)?;
            bronze(&mut mesh)?;
            wheels.push(Wheel {
                mesh: mesh.prepare(),
                at,
                period: self.period_s,
                loose: i == 2,
                clutch: self.clutch.clone(),
                moves: Moves::Upright,
            });
            for s in [-1., 1.] {
                let b = Vec3::Y * (y + 2.45 * s);
                spindle.append_translated(
                    &Mesh::cylinder(b, Vec3::Y, 1.93, 0.54, 32, rgb(213, 125, 49))?,
                    Vec3::ZERO,
                )?;
                seams.append_translated(
                    &Mesh::cylinder(b, Vec3::Y, 1.96, 0.095, 32, rgb(255, 164, 64))?,
                    Vec3::ZERO,
                )?;
                lamps.push(Lamp::point(
                    base + b + Vec3::Z * s * 5.5 - Vec3::X * 3.,
                    if i == 0 {
                        rgb(67, 205, 202)
                    } else {
                        rgb(255, 154, 66)
                    },
                    310.,
                    23.,
                ));
            }
        }
        for j in 0..12 {
            let a = j as f32 * std::f32::consts::TAU / 12.;
            spindle.add_box(
                Vec3::new(1.63 * a.cos(), h * 0.5, 1.63 * a.sin()),
                Vec3::new(0.13, h, 0.13),
                rgb(191, 133, 81),
            )?;
        }
        lamps.push(Lamp::point(
            base + Vec3::new(8., h * 0.68, -7.),
            rgb(129, 208, 229),
            630.,
            34.,
        ));
        seams.set_surface_material(super::glow(2.1));
        surfaces.push((seams.prepare(), origin));
        bronze(&mut spindle)?;
        surfaces.push((spindle.prepare(), origin));
        solids.push((
            Place::new(p[0], p[1] + h * 0.5, p[2]),
            Vec3::new(1.67, h * 0.5, 1.67),
        ));
        Ok(wheels)
    }
}

fn bronze(mesh: &mut Mesh) -> EngineResult<()> {
    mesh.set_surface_material(SurfaceMaterial {
        metallic: 0.38,
        roughness: 0.53,
        ..Default::default()
    });
    weather::metal().apply_triplanar(mesh)
}

impl Wheel {
    /// A thing that turns about the upright through `at`, once in `period`
    /// seconds (the other way round when negative), and that no latch stops.
    pub(super) fn turning(mesh: PreparedMesh, at: Place, period: f32) -> Self {
        Self { mesh, at, clutch: String::new(), period, loose: false, moves: Moves::Upright }
    }

    /// The same on a level axle: the mesh's x, turned by the place's yaw.
    pub(super) fn rolling(mesh: PreparedMesh, at: Place, period: f32) -> Self {
        Self { moves: Moves::Axle, ..Self::turning(mesh, at, period) }
    }

    /// A piston: it rises `reach_m` over its place and sinks again, once in `period` seconds.
    pub(super) fn pumping(mesh: PreparedMesh, at: Place, period: f32, reach_m: f32, ahead: f32) -> Self {
        Self { moves: Moves::Pumps { reach_m, ahead }, ..Self::turning(mesh, at, period) }
    }

    /// What stops a walker at it, whichever way it has turned: discs along
    /// its axle. (A wide thing that turns about the upright, an orrery, lets
    /// one between its arms.)
    pub(super) fn discs(&self) -> Vec<Solid> {
        const SLICE_M: f32 = 0.25;
        const LAYER_M: f32 = 0.3;
        const STONE_M: f32 = 1.6;
        let mesh = self.mesh.built();
        let axle = self.moves == Moves::Axle;
        let split = |p: Vec3| if axle { (p.x, p.y.hypot(p.z)) } else { (p.y, p.x.hypot(p.z)) };
        // How far out the wheel reaches in each slice across its axle.
        let mut reach: BTreeMap<i32, f32> = BTreeMap::new();
        for t in mesh.indices.chunks_exact(3) {
            let p = [t[0], t[1], t[2]].map(|i| split(mesh.positions[i as usize]));
            let far = p.iter().map(|p| p.1).fold(0., f32::max);
            let [lo, hi] = [f32::min, f32::max].map(|f| p.iter().map(|p| p.0).reduce(f).unwrap_or(0.));
            for k in (lo / SLICE_M).floor() as i32..(hi / SLICE_M).ceil() as i32 {
                let r = reach.entry(k).or_default();
                *r = r.max(far);
            }
        }
        let (to_world, size) = (self.at.to_matrix(), self.at.scale * self.at.stretch);
        if !axle {
            let post = |(k, r): (i32, f32)| {
                let foot = to_world.transform_point3(Vec3::Y * k as f32 * SLICE_M);
                Solid::post(foot, r * size.x, SLICE_M * size.y)
            };
            return reach.into_iter().filter(|(_, r)| *r <= STONE_M).map(post).collect();
        }
        let slice = |(k, r): (i32, f32)| {
            let layers = (2. * r / LAYER_M).ceil().max(1.) as i32;
            let tall = r / layers as f32;
            (0..layers).map(move |i| {
                let y = (2 * i + 1 - layers) as f32 * tall;
                let half = Vec3::new(SLICE_M * 0.5, tall, (r * r - y * y).sqrt()) * size;
                let mid = Vec3::new((k as f32 + 0.5) * SLICE_M, y, 0.);
                Solid::cuboid(to_world.transform_point3(mid), half, self.at.yaw_degrees)
            })
        };
        reach.into_iter().flat_map(slice).collect()
    }

    /// What turns, and where.
    pub(super) fn part(&self) -> (&PreparedMesh, Place) {
        (&self.mesh, self.at)
    }

    pub(super) fn spawn(self, world: &mut World) -> EngineResult<Rotor> {
        Ok(Rotor {
            entity: world.place_prepared(self.mesh, self.at)?,
            at: self.at,
            clutch: self.clutch,
            loose: self.loose,
            moves: self.moves,
            foot_y: self.at.position.y,
            period: self.period,
        })
    }
}
pub struct Rotor {
    pub(super) entity: EntityId,
    at: Place,
    clutch: String,
    loose: bool,
    moves: Moves,
    foot_y: f32,
    period: f32,
}
impl Rotor {
    pub fn clutch(&self) -> &str {
        &self.clutch
    }
    pub fn sync(
        &mut self,
        world: &mut World,
        eye: Vec3,
        seconds: f32,
        engaged: bool,
    ) -> EngineResult<()> {
        if self.at.position.distance_squared(eye) > 160. * 160. {
            return Ok(());
        }
        if let Moves::Pumps { reach_m, ahead } = self.moves {
            let share = seconds.rem_euclid(self.period) / self.period + ahead;
            self.at.position.y = self.foot_y + reach_m * 0.5 * (1. - (share * std::f32::consts::TAU).cos());
            return world.set_place(self.entity, self.at);
        }
        let turn = if self.loose && engaged {
            0.
        } else {
            seconds.rem_euclid(self.period) * 360. / self.period
        };
        let at = &mut self.at;
        let angle = if self.moves == Moves::Axle { &mut at.pitch_degrees } else { &mut at.yaw_degrees };
        if turn != *angle {
            *angle = turn;
            world.set_place(self.entity, self.at)?;
        }
        Ok(())
    }
}
