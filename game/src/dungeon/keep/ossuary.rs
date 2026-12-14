//! The long aisle and Vane's vault, in metres from the vigil, looking down -Z.
use super::vault::DOOR;
use super::*;
use crate::towns::landmarks::beam;
use std::f32::consts::TAU;

pub(super) struct Stone {
    pub(super) mesh: PreparedMesh,
    pub(super) pool: PreparedMesh,
    pub(super) solids: Vec<(Place, Vec3)>,
    pub(super) lights: Vec<Lamp>,
}

// Mutate only via Hall::masonry and Hall::portal so every obstruction has cover.
#[derive(Default)]
struct Hall {
    mesh: Mesh,
    solids: Vec<(Place, Vec3)>,
    cut: Masonry,
}

impl Hall {
    fn masonry(&mut self, at: [f32; 3], size: [f32; 3]) -> EngineResult<()> {
        let p = Vec3::from_array(at);
        let size = Vec3::from_array(size);
        self.mesh
            .append_translated(&masonry_box(size, &self.cut, self.solids.len() as u32)?, p)?;
        self.solids
            .push((Place::new(p.x, p.y + size.y * 0.5, p.z), size * 0.5));
        Ok(())
    }

    fn portal(&mut self, z: f32, span: f32, spring: f32) -> EngineResult<()> {
        let arch =
            Architecture::pointed(Vec3::new(16., 8., 0.8), span, spring, 2.95, &self.cut, 53)?;
        self.mesh.append_translated(arch.mesh(), Vec3::Z * z)?;
        self.solids.extend(arch.solids().iter().map(|&(mut p, h)| {
            p.position.z += z;
            (p, h)
        }));
        Ok(())
    }
}

pub(super) fn build(origin: Vec3) -> EngineResult<Stone> {
    let mut hall = Hall {
        cut: Masonry {
            depth: 0.16,
            chipped: 0.54,
            missing: 0.,
            variation: 0.41,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut lights = vec![];
    let mut fittings = Mesh::new();
    let mut glow = Mesh::new();
    hall.portal(-3., 5., 3.)?;
    hall.portal(DOOR.at.z, DOOR.width, DOOR.height)?;
    // Solid tympanum above the moving square door. The grille carries its seal up to the point.
    hall.masonry([0., DOOR.height, DOOR.at.z], [DOOR.width, 3., 0.38])?;
    for i in -5i32..=5 {
        let h = 2.92 - 0.075 * i.pow(2) as f32;
        fittings.add_box(
            [i as f32 * 0.34, DOOR.height + h * 0.5, DOOR.at.z + 0.28],
            [0.06, h, 0.12],
            rgb(78, 68, 72),
        )?;
    }
    hall.masonry([0., 0., -47.35], [16., 8., 0.7])?;
    hall.masonry([-8.35, 0., -25.], [0.7, 8., 44.])?;
    for (a, b) in [(3., 10.), (16., 47.)] {
        hall.masonry([8.35, 0., -(a + b) * 0.5], [0.7, 8., b - a])?;
    }
    hall.masonry([8.35, 4., -13.], [0.7, 4., 6.])?;

    // Nominal top at zero. Keep the floor collider continuous across the wet and dry ways.
    let paving = masonry_box(Vec3::new(16., 0.38, 44.), &hall.cut, 74)?;
    hall.mesh
        .append_translated(&paving, Vec3::new(0., -0.38, -25.))?;
    vault(&mut hall.mesh)?;
    for s in [-1., 1.] {
        for z in [-33., -41.] {
            let x = 3.8 * s;
            hall.masonry([x, 0., z], [1.4, 6.2, 1.4])?;
            // A stepped capital carries the rib above the playable shaft.
            hall.mesh
                .add_box([x, 6.69, z], [1.18, 1.12, 1.18], rgb(152, 144, 136))?;
            for y in [0.18, 0.48, 5.78, 6.12] {
                hall.mesh
                    .add_box([x, y, z], [1.52, 0.18, 1.52], rgb(164, 155, 146))?;
            }
        }
        for z in [-8., -18.] {
            let x = 5.35 * s;
            hall.masonry([x, 0., z], [1.32, 1., 2.8])?;
            for (y, w, l) in [
                (0.16, 1.44, 2.9),
                (0.85, 1.43, 2.92),
                (1.04, 1.14, 2.64),
                (1.18, 0.85, 2.34),
            ] {
                hall.mesh
                    .add_box([x, y, z], [w, 0.16, l], rgb(156, 159, 153))?;
            }
            for dz in [-0.86, 0.86] {
                fittings.add_box([x, 1.27, z + dz], [0.86, 0.044, 0.09], rgb(108, 91, 64))?;
            }
            skulls(&mut fittings, s, Vec3::new(x, 1.26, z - 0.48), 2)?;
        }
        for z in [-5.8, -8.7, -13., -18., -22., -29., -36., -39., -44.] {
            if s > 0. && z == -13. {
                continue;
            }
            let p = Vec3::new(s * 7.7, 0., z);
            hall.masonry([p.x, 0., z], [0.64, 0.64, 2.3])?;
            niche(&mut hall.mesh, &mut fittings, p, s)?;
        }
        for z in [-7.5, -20., -33., -41.] {
            let fire = Vec3::new(s * 6.92, 2.78, z);
            beam(
                &mut fittings,
                fire + Vec3::new(s * 1.1, -0.94, 0.),
                fire,
                0.1,
                rgb(75, 58, 44),
            )?;
            fittings.add_box(fire, [0.39, 0.2, 0.39], rgb(108, 81, 56))?;
            for i in -1..=1 {
                let p = fire + Vec3::Z * (i as f32 * 0.11) + Vec3::Y * 0.12;
                beam(
                    &mut glow,
                    p,
                    p + Vec3::new(0.06, if i == 0 { 0.43 } else { 0.21 }, 0.04),
                    0.105,
                    rgb(255, 169, 61),
                )?;
            }
            lights.push(
                Lamp::fire(origin + fire + Vec3::Y * 0.32)
                    .range(7.)
                    .intensity(10.)
                    .shadows(false),
            );
        }
    }
    for (p, c) in [
        ([0., 2.3, DOOR.at.z + 1.4], rgb(172, 113, 255)),
        ([0., 5.8, -13.], rgb(171, 209, 255)),
        ([0., 4.7, -37.], rgb(180, 147, 255)),
    ] {
        lights.push(Lamp::point(origin + Vec3::from_array(p), c, 17., 10.).shadows(false));
    }
    glow.set_surface_material(SurfaceMaterial {
        emission: 4.,
        ..SurfaceMaterial::GLOWING
    });
    fittings.append_translated(&glow, Vec3::ZERO)?;
    let pool = still_aisle(&mut fittings)?;
    hall.mesh.append_translated(&fittings, Vec3::ZERO)?;
    crate::material_assets::layer(crate::land::textures_dir().join("concord_face"), 1.4)?
        .apply_triplanar(&mut hall.mesh)?;
    hall.mesh.set_growth(Growth {
        moss: 0.22,
        lichen: 0.19,
        stains: 0.65,
    })?;
    Ok(Stone {
        mesh: hall.mesh.prepare(),
        pool,
        solids: hall.solids,
        lights,
    })
}

// A shallow ribbed vault. Each chord carries both its roof strip and the ribs below it.
fn vault(mesh: &mut Mesh) -> EngineResult<()> {
    for s in [-1., 1.] {
        let arc = |i: f32| {
            let a = i * TAU / 32.;
            Vec3::new(s * 8. * a.cos(), 3.65 + 4.22 * a.sin(), -25.)
        };
        for i in 0..8 {
            let a = arc(i as f32);
            let b = arc(i as f32 + 1.);
            let tangent = (b - a).normalize();
            crate::dungeon::add_turned_box(
                mesh,
                (a + b) * 0.5,
                [tangent, Vec3::Z.cross(tangent), Vec3::Z],
                Vec3::new(a.distance(b) * 0.5 + 0.07, 0.2, 22.),
                rgb(130, 125, 124),
            )?;
            for z in [-5., -10., -16., -22., -28., -33., -41., -46.] {
                let drop = Vec3::new(-s * 0.17, -0.27, z + 25.);
                beam(mesh, a + drop, b + drop, 0.42, rgb(158, 147, 129))?;
                for dz in [-0.27, 0.27] {
                    let trim = drop + Vec3::Z * dz;
                    beam(mesh, a + trim, b + trim, 0.14, rgb(199, 180, 158))?;
                }
            }
        }
    }
    // A cold well of light above the middle of the water, with a few bars sheared off.
    let mut grate = Mesh::box_at([0., 7.53, -13.], [2.5, 0.1, 2.1], rgb(151, 192, 226))?;
    grate.set_surface_material(SurfaceMaterial::GLOWING);
    mesh.append_translated(&grate, Vec3::ZERO)?;
    for i in -4i32..=4 {
        let size = if i.abs() < 2 { 0.52 } else { 2.32 };
        mesh.add_box(
            [i as f32 * 0.29, 7.43, -14.16 + size * 0.5],
            [0.085, 0.14, size],
            rgb(52, 48, 41),
        )?;
    }
    for z in [-14., -12.] {
        mesh.add_box([0., 7.36, z], [2.7, 0.13, 0.13], rgb(62, 50, 45))?;
    }
    Ok(())
}

fn niche(mesh: &mut Mesh, bones: &mut Mesh, p: Vec3, s: f32) -> EngineResult<()> {
    let edge = rgb(176, 157, 138);
    mesh.add_box(
        p + Vec3::new(s * 0.22, 1.67, 0.),
        [0.13, 2.17, 1.97],
        rgb(22, 16, 16),
    )?;
    for dz in [-1., 1.] {
        mesh.add_box(p + Vec3::new(0., 1.43, dz), [0.53, 1.63, 0.26], edge)?;
    }
    let rim = |i: f32| p + Vec3::new(0., 2.22 + (i * TAU / 16.).sin(), (i * TAU / 16.).cos());
    for i in 0..8 {
        beam(mesh, rim(i as f32), rim(i as f32 + 1.), 0.41, edge)?;
    }
    skulls(bones, s, p + Vec3::Y * 0.64, 6)
}

// Staggered ranks of bone, each with a faceted cranium, paired sockets and a narrow jaw.
fn skulls(mesh: &mut Mesh, s: f32, base: Vec3, count: usize) -> EngineResult<()> {
    let bone = rgb(222, 202, 166);
    let dark = rgb(31, 20, 16);
    let mut skull = Mesh::cylinder(Vec3::Y * 0.17, Vec3::X, 0.126, 0.2, 8, bone)?;
    skull.add_box([-s * 0.05, 0.064, 0.], [0.17, 0.12, 0.146], bone)?;
    for z in [-0.056, 0.056] {
        skull.add_box([-s * 0.102, 0.157, z], [0.028, 0.064, 0.063], dark)?;
    }
    skull.add_box([-s * 0.14, 0.09, 0.], [0.02, 0.041, 0.025], dark)?;
    for row in 0..count {
        let n = count - row;
        for i in 0..n {
            let j = (i + row * 3) as f32 + base.z;
            let dz = (i as f32 - (n - 1) as f32 * 0.5) * 0.278;
            mesh.append_translated(
                &skull,
                base + Vec3::new(0.055 * j.sin(), row as f32 * 0.277, dz),
            )?;
        }
    }
    Ok(())
}

// The same opaque, glassy surface as dungeon pools. Break the door's violet
// streak into narrow crosswise glints that fade on the approach.
fn still_aisle(trim: &mut Mesh) -> EngineResult<PreparedMesh> {
    let mut water = Mesh::new();
    let mut rows = vec![];
    for i in 0..=176 {
        let mut row = vec![];
        let d = i as f32 * 0.125;
        let ripple = (d * 15.3).sin() * 0.22 + (d * 4.8).cos() * 0.18;
        for x in [-3.4f32, -2.14, -0.78, -0.32, 0., 0.32, 0.78, 2.14, 3.4] {
            let k = (1. - x.abs()).max(0.) * (d / 22.).powi(2) * (0.58 + ripple);
            let id = water.add_point([x, 0.1, -3. - d])?;
            water.set_point_color(
                id,
                rgb(
                    11 + (88. * k) as u8,
                    15 + (49. * k) as u8,
                    21 + (147. * k) as u8,
                ),
            )?;
            row.push(id);
        }
        rows.push(row);
    }
    for pair in rows.windows(2) {
        for j in 1..pair[0].len() {
            water.add_quad(pair[0][j - 1], pair[0][j], pair[1][j], pair[1][j - 1])?;
        }
    }
    for s in [-1., 1.] {
        for i in 0..22 {
            let z = -3.5 - i as f32;
            trim.add_box(
                [s * 3.48, 0.054, z],
                [0.16, 0.117, 0.986],
                rgb(153, 144, 122),
            )?;
            if i % 3 == 1 {
                trim.add_box(
                    [s * 3.48, 0.116, z],
                    [0.162, 0.016, 0.12],
                    rgb(218, 182, 104),
                )?;
            }
        }
    }
    water.set_surface_material(SurfaceMaterial {
        roughness: 0.04,
        ..SurfaceMaterial::DEFAULT
    });
    Ok(water.prepare())
}

// The whole seal, including its light, travels with the centred iron leaf.
pub(super) fn door() -> EngineResult<PreparedMesh> {
    Ok(leaf()?.prepare())
}

fn leaf() -> EngineResult<Mesh> {
    let mut iron = Mesh::box_at(
        [0., 0., -0.021],
        [DOOR.width, DOOR.height, 0.158],
        rgb(48, 40, 59),
    )?;
    let mut veins = Mesh::new();
    let gilt = rgb(165, 126, 82);
    let violet = rgb(178, 108, 255);
    for s in [-1., 1.] {
        for (axis, extent, length) in [
            (Vec3::X, DOOR.width, DOOR.height),
            (Vec3::Y, DOOR.height, DOOR.width),
        ] {
            let across = Vec3::Z.cross(axis);
            let strip = |d: f32, z: f32| s * d * axis + Vec3::Z * z;
            for d in [0., extent * 0.5 - 0.22] {
                if d == 0. && s < 0. {
                    continue;
                }
                iron.add_box(
                    strip(d, 0.069),
                    axis * 0.13 + across.abs() * (length - 0.08) + Vec3::Z * 0.035,
                    gilt,
                )?;
                for i in -4..=4 {
                    if d == 0. && axis == Vec3::Y && i == 0 {
                        continue;
                    }
                    iron.add_box(
                        strip(d, 0.09) + across * (i as f32 * 0.41),
                        [0.063, 0.063, 0.02],
                        rgb(207, 173, 127),
                    )?;
                }
            }
            veins.add_box(
                strip(extent * 0.5 - 0.07, 0.064),
                axis * 0.041 + across.abs() * (length - 0.1) + Vec3::Z * 0.025,
                violet,
            )?;
            for k in [-1., 1.] {
                let mut a = strip(extent * 0.5 - 0.07, 0.069) + across * (k * 1.35);
                for (d, u) in [
                    (1.57, 1.26),
                    (1.39, 1.41),
                    (1.12, 0.99),
                    (0.96, 1.06),
                    (0.48, 0.36),
                ] {
                    let b = strip(d, 0.069) + across * (k * u);
                    beam(&mut veins, a, b, 0.022, violet)?;
                    a = b;
                }
            }
        }
    }
    for (r, w, z, lit) in [
        (0.65, 0.046, 0.076, false),
        (0.49, 0.027, 0.081, true),
        (0.24, 0.041, 0.079, false),
    ] {
        let rim = |i: f32| {
            let (sin, cos) = (i * TAU / 24.).sin_cos();
            Vec3::new(r * cos, r * sin, z)
        };
        for i in 0..24 {
            beam(
                if lit { &mut veins } else { &mut iron },
                rim(i as f32),
                rim(i as f32 + 1.),
                w,
                if lit { violet } else { gilt },
            )?;
        }
    }
    iron.set_surface_material(SurfaceMaterial {
        roughness: 0.39,
        ..SurfaceMaterial::METAL
    });
    veins.set_surface_material(SurfaceMaterial {
        emission: 2.2,
        ..SurfaceMaterial::GLOWING
    });
    iron.append_translated(&veins, Vec3::ZERO)?;
    Ok(iron)
}

#[test]
fn seal_fits_the_moving_leaf_including_its_fittings() {
    let (lo, hi) = leaf().unwrap().bounds().unwrap();
    let half = Vec3::new(DOOR.width * 0.5, DOOR.height * 0.5, 0.1);
    assert!((lo + half).length() < 0.0001 && (hi - half).length() < 0.0001);
}
