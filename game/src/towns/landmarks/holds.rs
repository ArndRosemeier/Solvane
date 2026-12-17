//! Monumental districts. Build and batch once on the settlement worker.
//! The stone floor follows the continent's grade, so collision, terrain,
//! route planning and a cold arrival agree before the meshes are streamed.
use super::{beam, Art};
use crate::land::quad;
use engine::prelude::*;
use engine::texgen::{layer, FacadeLayer, MedievalLayer, NaturalLayer};
use solvane_areas::continent::holds::{Hold, Style, END, HEART, RUN};
use std::f32::consts::TAU;
mod counters;
mod fittings;
mod forge;
mod inlay;
mod moot;
mod underroots;

const SIDES: [f32; 2] = [-1., 1.];
fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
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

    fn masonry(&mut self, centre: Vec3, size: Vec3, c: Color) -> EngineResult<()> {
        self.art.solid(
            Place {
                position: self.at.to_matrix().transform_point3(centre),
                ..self.at
            },
            size * 0.5,
        );
        self.stone.add_box(centre, size, c)
    }

    // A recessed, open-front desk behind the keeper. Leave the sides of
    // the post free for the recruit and the visitor's approach.
    fn station(&mut self, address: &solvane_areas::world::Venue) -> EngineResult<()> {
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
            .add_box(origin + Vec3::Y * 1.47, size.with_y(0.13), trim)?;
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
            beam(&mut self.wood, a - side * 3.2, a + side * 3.2, 0.35, c)?;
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
            let d = Vec3::X * side * 6.;
            beam(&mut self.stone, a + d, b + d, 0.64, c)?;
            beam(
                &mut self.metal,
                a + d + Vec3::Y * 0.35,
                b + d + Vec3::Y * 0.35,
                0.09,
                rgb(218, 169, 92),
            )?;
        }
        let d = Vec3::X * 5.98;
        quad(
            &mut self.stone,
            &Mat4::from_translation(Vec3::Y * 0.075),
            [a - d, a + d, b + d, b - d],
            Vec3::Y,
            c,
        )?;
        // Bridge the ten metres between the graded ramp and the plaza.
        self.stone.add_box([0., -0.44, 113.], [12., 1., 10.], c)?;
        self.stone
            .add_box([0., -0.44, HEART], [128., 1., END - RUN], c)?;
        for side in SIDES {
            for x in [5.6, 6.1] {
                self.metal
                    .add_box([side * x, 0.08, 118.], [0.14, 0.05, 20.], rgb(184, 144, 82))?;
            }
        }
        self.inlay()
    }

    // Fractured lintel and flanks. Bury the rim beyond the terrain cut.
    fn vault(&mut self, tint: Color) -> EngineResult<()> {
        for s in SIDES {
            self.masonry(v(70. * s, 19., HEART), v(16., 44., 144.), tint)?;
        }
        self.masonry(v(0., 20., END), v(132., 46., 14.), tint)?;
        // A pitched frustum with a wide foot can cut through a hall.
        // Keep the strata level across the nave, break only the outside
        // skyline and spring the side arches from beyond the galleries.
        for i in 0..9 {
            let z = 119. + i as f32 * 15.;
            for j in -2..=2 {
                let t = (i * 17 + j * 31) as f32;
                let x = j as f32 * 28. + 3. * t.cos();
                let h = 72. + (t * 2.7).sin() * 8. - 0.17 * x.abs();
                let foot = if j == 0 { 40. } else { 36. + 3. * t.cos() };
                taper(
                    &mut self.rock,
                    v(x, foot, z),
                    v(x, h, z),
                    24.,
                    8. + t.sin() * 4.,
                    tint,
                    7,
                )?;
            }
            for s in SIDES {
                taper(
                    &mut self.rock,
                    v(69. * s, 18., z),
                    v(69. * s, 48., z),
                    9.,
                    28.,
                    tint,
                    7,
                )?;
            }
        }
        self.rock.add_box([0., 47., HEART], [144., 10., 151.], tint)
    }
}

/// A faceted horn, root or dressed stone shaft, including both end faces.
fn taper(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, t: f32, c: Color, n: usize) -> EngineResult<()> {
    let axis = (b - a).normalize();
    let x = axis.any_orthonormal_vector();
    let z = axis.cross(x);
    let at = |i: usize| {
        let (sin, cos) = (TAU * i as f32 / n as f32).sin_cos();
        x * cos + z * sin
    };
    for i in 0..n {
        let (u, w) = (at(i), at(i + 1));
        let p = [a + u * r, a + w * r, b + w * t, b + u * t];
        let normal = (p[1] - p[0]).cross(p[3] - p[0]).normalize();
        quad(m, &Mat4::IDENTITY, p, normal, c)?;
        if i > 0 && i + 1 < n {
            for (o, r, d) in [(a, r, -axis), (b, t, axis)] {
                let mut ids = Vec::new();
                for radial in [at(0), u, w] {
                    let id = m.add_point(o + radial * r)?;
                    m.set_point_normal(id, d)?;
                    m.set_point_color(id, c)?;
                    ids.push(id);
                }
                if o == a {
                    ids.reverse();
                }
                m.add_face(&ids)?;
            }
        }
    }
    Ok(())
}
