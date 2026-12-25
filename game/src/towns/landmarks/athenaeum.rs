//! The Grand Athenaeum. One local coordinate system for the survey, the
//! building, its walkable surfaces, the collection and the keeper's desk.
//! +Z looks back down the gap between the consulates towards the globe.
use super::{beam, span, Art, Exposure, Here, Moment, Motion};
use crate::land::{add_box, quad};
use engine::prelude::*;
use solvane_areas::cellars::{
    self as plan, Gallery, FLIGHT, SLICES as N, STOREY_M as H, WALL_M as R,
};
use solvane_areas::embassies::{archive, ARCHIVE_BEARING, ARCHIVE_DISTANCE};
use std::f32::consts::{PI, TAU};

mod cellars;
mod collection;
mod desk;
mod facade;
mod seep;
mod shell;
mod stairs;
pub(super) use desk::Desk;
pub(in crate::towns) use desk::Reader;

const RISE: f32 = 7.6;

// The short shelter probe cannot see the glass from the lower galleries.
pub fn under_dome(land: &solvane_areas::continent::Continent, eye: Vec3) -> bool {
    land.orrery().is_some_and(|centre| {
        let local = eye - Vec3::from_array(archive(centre));
        inside(local)
    })
}

/// What comes from everywhere in the cellars, between their lamps: a breath
/// of the daylight down the well, and the blue of the stone.
pub fn cellar_light() -> UnderLandLight {
    UnderLandLight {
        fill: rgb(150, 188, 205),
        strength: 0.12,
        mist: rgb(70, 104, 118),
        mist_strength: 0.012,
        mist_per_m: 0.006,
    }
}

fn inside(local: Vec3) -> bool {
    let rise = (local.y - 3. * H).max(0.) / RISE;
    // The cellars lie under the same circle.
    local.y > -(plan::FLOORS as f32) * H - 1.
        && (local.x * local.x + local.z * local.z) / (R * R) + rise * rise <= 1.
}

const RIM: f32 = plan::RIM_M;
const INNER: f32 = plan::STAIR_M[0];
const EDGE: f32 = plan::STAIR_M[1];
const STEP: f32 = TAU / N as f32;
const UP: Vec3 = Vec3::Y;
fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn brass() -> Color {
    rgb(227, 166, 78)
}
fn deep() -> Color {
    rgb(22, 57, 65)
}
fn cream() -> Color {
    rgb(205, 179, 141)
}
fn p(a: f32, r: f32, y: f32) -> Vec3 {
    v(r * a.sin(), y, r * a.cos())
}
fn frame(pos: Vec3, a: f32) -> Place {
    Place {
        position: pos,
        ..Place::default()
    }
    .with_yaw_deg(a.to_degrees())
}
fn hoop(m: &mut Mesh, r: f32, y: f32, d: f32, c: Color) -> EngineResult<()> {
    for i in 0..N {
        let a = i as f32 * STEP;
        beam(m, p(a, r, y), p(a + STEP, r, y), d, c)?;
    }
    Ok(())
}

const METAL: SurfaceMaterial = SurfaceMaterial {
    metallic: 0.54,
    roughness: 0.32,
    ..SurfaceMaterial::METAL
};

#[derive(Default)]
struct Fabric {
    stone: Mesh,
    metal: Mesh,
    enamel: Mesh,
    trim: Mesh,
    glass: Mesh,
    light: Mesh,
}
struct Hall<'a> {
    art: &'a mut Art,
    at: Place,
    f: Fabric,
}

fn hall_frame(site: [f32; 3]) -> Place {
    frame(
        Vec3::from_array(site) + UP * plan::SILL_M,
        ARCHIVE_BEARING.to_radians(),
    )
}

/// The town worker adds ground height when the resident arrives.
pub(crate) fn archive_seat(map: &solvane_areas::world::WorldMap) -> Option<Place> {
    let mut at = hall_frame(solvane_areas::embassies::archive_site(map)?);
    at.position = at.to_matrix().transform_point3(desk::SEAT);
    // The retargeted bench pose sits facing -Z. Visitors approach from +Z.
    at.yaw_degrees += 180.;
    Some(at)
}

pub(super) fn build(art: &mut Art, centre: [f32; 3]) -> EngineResult<()> {
    let at = hall_frame(archive(centre));
    let mut hall = Hall {
        art,
        at,
        f: Fabric::default(),
    };
    let collection = collection::load()?;
    hall.approach()?;
    hall.galleries(&collection)?;
    hall.stairs()?;
    let below = Gallery::load(&crate::game_root().join("../data"), "veridia");
    hall.cellars(&below.map_err(EngineError::InvalidValue)?)?;
    hall.dome()?;
    hall.facade()?;
    hall.name()?;
    hall.desk(&collection)?;
    hall.finish()
}

impl Hall<'_> {
    fn place(&self, mut local: Place) -> Place {
        local.position = self.at.to_matrix().transform_point3(local.position);
        local.yaw_degrees += self.at.yaw_degrees;
        local
    }
    fn solid(&mut self, local: Place, half: Vec3) {
        self.art.solid(self.place(local), half);
    }
    fn lamp(&mut self, pos: Vec3, radius: f32, power: f32) {
        let at = self.at.to_matrix().transform_point3(pos);
        self.art.fixtures.push((
            Lamp::point(at, rgb(255, 208, 141), radius, power),
            Exposure::Sheltered,
        ));
    }
    fn finish(mut self) -> EngineResult<()> {
        let fabric = std::mem::take(&mut self.f);
        self.publish(fabric, None)
    }
    /// The masonry of the hall, or what is drawn only within `reach`.
    fn publish(&mut self, mut f: Fabric, reach: Option<f32>) -> EngineResult<()> {
        f.metal.set_surface_material(METAL);
        f.light.set_surface_material(SurfaceMaterial {
            emission: 3.5,
            ..SurfaceMaterial::DEFAULT
        });
        f.enamel.set_surface_material(SurfaceMaterial {
            roughness: 0.23,
            ..SurfaceMaterial::DEFAULT
        });
        super::limestone(&mut f.stone)?;
        if let Some(reach) = reach {
            // Down there nobody has polished anything for a while.
            for m in [&mut f.metal, &mut f.trim] {
                super::machines::dyed_metal(m)?;
            }
            for m in [f.stone, f.enamel, f.metal, f.trim, f.light] {
                if m.face_count() > 0 {
                    self.art.levels(vec![(m, reach)], self.at);
                }
            }
            return Ok(());
        }
        self.art.add(f.stone, self.at);
        self.art.add(f.enamel, self.at);
        self.art.add(f.metal, self.at);
        self.art.levels(vec![(f.trim, 72.)], self.at);
        self.art.levels(vec![(f.light, 180.)], self.at);
        self.art.glass(f.glass, self.at);
        Ok(())
    }
    fn approach(&mut self) -> EngineResult<()> {
        let end = ARCHIVE_DISTANCE - 28.;
        let len = end - R + 0.5;
        let c = v(0., -0.18, end - len * 0.5);
        self.solid(frame(c, 0.), v(3.35, 0.16, len * 0.5));
        self.f.stone.add_box(c, v(6.7, 0.32, len), cream())?;
        for s in [-1., 1.] {
            for x in [2.83, 3.05] {
                beam(
                    &mut self.f.metal,
                    v(x * s, -0.01, R),
                    v(x * s, -0.01, end),
                    0.04,
                    brass(),
                )?;
            }
            for z in [19., 26., 33.] {
                let b = v(3.56 * s, 0., z);
                self.f.enamel.add_box(b, v(0.65, 1.8, 0.65), deep())?;
                self.solid(frame(b, 0.), Vec3::new(0.32, 0.9, 0.32));
                self.f
                    .metal
                    .add_box(b + UP * 0.91, v(0.75, 0.12, 0.75), brass())?;
                self.f.light.append_translated(
                    &Mesh::ball(b + UP * 1.25, 0.28, rgb(255, 187, 78))?,
                    Vec3::ZERO,
                )?;
            }
        }
        Ok(())
    }
    fn name(&mut self) -> EngineResult<()> {
        let r = R + 0.95;
        let sign = Inscription::new(SignFont::Noble, 19.5, 2.38).curved(-r);
        for (h, z, dye) in [(2.6, -0.08, brass()), (2.46, 0., deep())] {
            let at = self.place(frame(v(0., 8.4, r + z), 0.));
            self.art.add(
                Inscription::new(SignFont::Roman, 20.4, h)
                    .curved(-r)
                    .panel(dye)?,
                at,
            );
        }
        let mut text = sign.raised("The Grand Athenaeum", 0.14, rgb(255, 211, 118))?;
        text.set_surface_material(SurfaceMaterial {
            metallic: 0.35,
            emission: 0.6,
            roughness: 0.29,
            ..SurfaceMaterial::METAL
        });
        self.art.animate(
            text,
            self.place(frame(v(0., 8.4, r + 0.055), 0.)),
            Motion::Float,
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests;
