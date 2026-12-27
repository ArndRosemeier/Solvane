//! Monumental districts. Build and batch once on the settlement worker.
//! The stone floor follows the continent's grade, so collision, terrain,
//! route planning and a cold arrival agree before the meshes are streamed.
use super::{beam, stonework::taper, Art};
use crate::land::quad;
use engine::lamps::UnderLandLight;
use engine::prelude::*;
use engine::texgen::{layer, FacadeLayer, MedievalLayer, NaturalLayer};
use solvane_areas::continent::holds::{Hold, Style, END, HALL_HALF, HEART, RAMP_HALF, RUN};
use std::f32::consts::TAU;
mod counters;
mod fittings;
pub(super) mod forge;
mod inlay;
mod moot;
mod underroots;
mod vault;

const SIDES: [f32; 2] = [-1., 1.];
fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// What comes from everywhere inside a buried city, where no lamp reaches:
/// no day gets in, so it is the same at every hour. The Under-Roots have the
/// violet of their fungus, the forge halls the warmth of their hearths. It
/// is there from the start of the way in, so the gate shows what waits.
pub fn hold_light(land: &solvane_areas::continent::Continent, feet: Vec3) -> Option<UnderLandLight> {
    let hold = land.holds.iter().find(|h| h.contains(feet.x, feet.z))?;
    let (fill, strength, mist, mist_strength, mist_per_m) = match hold.style {
        Style::Forge => (rgb(224, 204, 184), 0.36, rgb(128, 104, 84), 0.02, 0.004),
        Style::Underroots => (rgb(178, 168, 226), 0.16, rgb(92, 78, 140), 0.03, 0.006),
        Style::Moot => return None,
    };
    Some(UnderLandLight { fill, strength, mist, mist_strength, mist_per_m })
}

struct Works<'a> {
    site: Hold,
    at: Place,
    art: &'a mut Art,
    carved: Mesh,
    rock: Mesh,
    stone: Mesh,
    metal: Mesh,
    wood: Mesh,
    lights: Mesh,
}

pub(super) fn build(
    site: Hold,
    venues: &[solvane_areas::world::Venue],
    art: &mut Art,
) -> EngineResult<()> {
    art.outpost(|art| {
        let [x, y, z] = site.entry;
        let [u, w] = site.forward;
        let mut b = Works {
            site,
            at: Place::new(x, y + site.rise, z).with_yaw_deg(u.atan2(w).to_degrees()),
            art,
            carved: Mesh::new(),
            rock: Mesh::new(),
            stone: Mesh::new(),
            metal: Mesh::new(),
            wood: Mesh::new(),
            lights: Mesh::new(),
        };
        b.pave()?;
        match site.style {
            Style::Forge => forge::build(&mut b)?,
            Style::Underroots => underroots::build(&mut b)?,
            Style::Moot => moot::build(&mut b)?,
        }
        for address in venues {
            b.station(address)?;
        }
        b.finish()
    })
}

impl Works<'_> {
    fn finish(mut self) -> EngineResult<()> {
        if self.carved.point_count() > 0 {
            layer(FacadeLayer::Plaster).apply_triplanar(&mut self.carved)?;
        }
        if self.rock.point_count() > 0 {
            layer(NaturalLayer::CliffStrata).apply_triplanar(&mut self.rock)?;
        }
        layer(MedievalLayer::Blockwork).apply_triplanar(&mut self.stone)?;
        if self.wood.point_count() > 0 {
            layer(MedievalLayer::Oak).apply_triplanar(&mut self.wood)?;
        }
        self.metal.set_surface_material(SurfaceMaterial {
            metallic: 0.6,
            roughness: 0.34,
            ..SurfaceMaterial::DEFAULT
        });
        self.lights.set_surface_material(SurfaceMaterial {
            emission: 1.65,
            ..SurfaceMaterial::DEFAULT
        });
        for mesh in [
            self.carved,
            self.rock,
            self.stone,
            self.metal,
            self.wood,
            self.lights,
        ] {
            if mesh.point_count() > 0 {
                self.art.add(mesh, self.at);
            }
        }
        Ok(())
    }

    fn solid(&mut self, centre: Vec3, size: Vec3) {
        self.art.solid(
            Place {
                position: self.at.to_matrix().transform_point3(centre),
                ..self.at
            },
            size * 0.5,
        );
    }

    fn masonry(&mut self, centre: Vec3, size: Vec3, c: Color) -> EngineResult<()> {
        self.solid(centre, size);
        #[cfg(test)]
        crate::flicker::note(&[centre - size * 0.5, centre + size * 0.5], 0.);
        self.stone.add_box(centre, size, c)
    }

    // A recessed, open-front desk behind the keeper. Leave the sides of
    // the post free for the recruit and the visitor's approach.
    fn station(&mut self, address: &solvane_areas::world::Venue) -> EngineResult<()> {
        // seam-ok: an angle from +X towards +Z, not a heading.
        let t = address.yaw_deg.to_radians();
        let outward = v(t.cos(), 0., t.sin());
        let side = v(-outward.z, 0., outward.x);
        let origin = Vec3::from_array(address.at) - outward * 2.2;
        let (c, trim, light, height) = match self.site.style {
            Style::Forge => (rgb(67, 78, 100), rgb(205, 154, 73), rgb(255, 163, 53), 4.8),
            Style::Moot => (rgb(99, 64, 43), rgb(221, 184, 121), rgb(253, 146, 69), 6.8),
            Style::Underroots => (rgb(66, 52, 84), rgb(196, 180, 177), rgb(193, 124, 255), 5.2),
        };
        let size = side.abs() * 6.6 + outward.abs() * 1.1 + Vec3::Y * 1.6;
        self.masonry(origin + Vec3::Y * 0.68, size, c)?;
        self.metal
            .add_box(origin + Vec3::Y * 1.47, (size + 0.04).with_y(0.13), trim)?;
        for s in SIDES {
            let foot = origin + s * side * 3.;
            self.masonry(foot + Vec3::Y * height * 0.5, v(0.85, height, 0.85), c)?;
            let corner = foot + Vec3::Y * height;
            beam(
                &mut self.metal,
                corner,
                origin + Vec3::Y * (height + 1.35),
                0.38,
                trim,
            )?;
            beam(&mut self.wood, corner, corner + outward * 3., 0.36, c)?;
            let eave = corner + outward * 2.85;
            beam(
                &mut self.wood,
                corner - Vec3::Y * 1.52,
                eave - outward * 0.97,
                0.22,
                c,
            )?;
            self.lamp(eave - Vec3::Y * 0.89, light)?;
        }
        for d in [0., 1.5, 3.] {
            let a = origin + outward * d + Vec3::Y * height;
            // Out into the eaves of the awning, which lies on them.
            beam(&mut self.wood, a - side * 3.9, a + side * 3.9, 0.35, c)?;
        }
        self.furnish(origin + Vec3::Y * 1.535, side, outward, trim, address.kind)?;
        self.awning(origin + Vec3::Y * height, outward, side, trim, address.kind)
    }

    fn pave(&mut self) -> EngineResult<()> {
        let c = match self.site.style {
            Style::Forge => rgb(120, 116, 112),
            Style::Underroots => rgb(68, 62, 90),
            Style::Moot => rgb(141, 126, 108),
        };
        let y = -self.site.rise;
        let a = v(0., y, 0.);
        let b = v(0., 0., RUN);
        for side in SIDES {
            let d = Vec3::X * side * RAMP_HALF;
            beam(&mut self.stone, a + d, b + d, 0.64, c)?;
            beam(
                &mut self.metal,
                a + d + Vec3::Y * 0.35,
                b + d + Vec3::Y * 0.35,
                0.09,
                rgb(218, 169, 92),
            )?;
        }
        let d = Vec3::X * (RAMP_HALF - 0.02);
        quad(
            &mut self.stone,
            &Mat4::from_translation(Vec3::Y * 0.075),
            [a - d, a + d, b + d, b - d],
            Vec3::Y,
            c,
        )?;
        self.stone
            .add_box([0., -0.44, HEART], [HALL_HALF * 2., 1., END - RUN], c)?;
        for side in SIDES {
            for x in [RAMP_HALF - 0.4, RAMP_HALF + 0.1] {
                // They stand clear of the inlaid paths they cross.
                self.metal
                    .add_box([side * x, 0.095, 118.], [0.14, 0.08, 20.], rgb(184, 144, 82))?;
            }
        }
        self.inlay()
    }

    // The daylight cut stays open between the wings.
    fn enclosure(&mut self, tint: Color) -> EngineResult<()> {
        for s in SIDES {
            if self.site.style == Style::Forge && s == forge::mine::SIDE {
                for (centre, size) in forge::mine::wall_round() {
                    self.masonry(centre, size, tint)?;
                }
                continue;
            }
            self.masonry(v(70. * s, 19., HEART), v(16., 44., 144.), tint)?;
        }
        self.masonry(v(0., 20., END), v(132., 46., 14.), tint)
    }
}
