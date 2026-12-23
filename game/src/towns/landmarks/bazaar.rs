//! Cinderwick auction hoist. The drive is on the left, the fenced load well
//! on the right. All dimensions in metres from the paving, front towards +Z.
use super::{beam, Art, Motion};
use engine::prelude::*;
use engine::settlement::{geom2, town::TownPlan};
use engine::texgen::{layer, MedievalLayer};
use solvane_areas::continent::Continent;
use solvane_base::flat;
use std::f32::consts::TAU;

const LIFT: f32 = 1.65;
const SHEAVE: f32 = 5.22;
const HOOK: f32 = 2.45;
const LOAD_X: f32 = 1.46;
const SITE: &str = "salvage_beach";

pub(super) fn metal(m: &mut Mesh) {
    // Dark iron albedo multiplied into copper hid every rivet in the
    // shade. Preserve the vertex alloys and break up the surface in world space.
    m.set_surface_material(SurfaceMaterial {
        roughness: 0.46,
        metallic: 0.37,
        ..SurfaceMaterial::DEFAULT.with_variation(48., 3.)
    });
}

fn drum(m: &mut Mesh, p: Vec3, axis: Vec3, radius: f32, depth: f32, c: Color) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&[p - axis * depth * 0.5, p + axis * depth * 0.5], radius);
    m.append_translated(&Mesh::cylinder(p, axis, radius, depth, 24, c)?, Vec3::ZERO)
}

pub(super) fn pipe(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, c: Color) -> EngineResult<()> {
    let v = b - a;
    drum(
        m,
        a.lerp(b, 0.5),
        v.normalize(),
        r,
        v.length() + r * 0.42,
        c,
    )?;
    for p in [a.lerp(b, 0.10), a.lerp(b, 0.90)] {
        drum(m, p, v.normalize(), r * 1.22, r * 0.55, rgb(218, 159, 83))?;
    }
    Ok(())
}

fn rotor(r: f32) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let gold = rgb(242, 176, 83);
    let point = |k: f32, f: f32| {
        let a = k * TAU / 40.;
        Vec3::new(a.sin(), a.cos(), 0.) * r * f
    };
    for k in 0..40 {
        let i = k as f32;
        beam(&mut m, point(i, 0.97), point(i + 1., 0.97), r * 0.115, gold)?;
        beam(
            &mut m,
            point(i, 1.05),
            point(i + 1., 1.05),
            r * 0.061,
            rgb(62, 46, 34),
        )?;
        if k % 5 == 0 {
            beam(&mut m, point(i, 0.12), point(i, 0.95), r * 0.126, gold)?;
            for d in [-1., 1.] {
                drum(
                    &mut m,
                    point(i, 0.87) + Vec3::Z * d * r * 0.06,
                    Vec3::Z,
                    r * 0.041,
                    r * 0.066,
                    rgb(102, 65, 41),
                )?;
            }
        }
    }
    drum(&mut m, Vec3::ZERO, Vec3::Z, r * 0.25, 0.28, gold)?;
    drum(
        &mut m,
        Vec3::ZERO,
        Vec3::Z,
        r * 0.16,
        0.34,
        rgb(124, 67, 33),
    )?;
    Ok(m)
}

pub(super) fn boiler(m: &mut Mesh, at: Vec3, wreck: bool) -> EngineResult<()> {
    let copper = if wreck {
        rgb(165, 84, 48)
    } else {
        rgb(174, 85, 49)
    };
    let band = rgb(86, 62, 47);
    let gold = rgb(231, 167, 84);
    let axis = Vec3::X;
    let r = 0.82;
    for i in 0..4 {
        let a = at + axis * (i as f32 * 0.62 - 0.93);
        drum(
            m,
            a,
            axis,
            r,
            0.625,
            if i % 2 == 0 {
                copper
            } else {
                copper.lerp(band, 0.14)
            },
        )?;
    }
    for k in -2..=2 {
        let ctr = at + axis * (k as f32 * 0.62);
        drum(m, ctr, axis, r + 0.035, 0.098, band)?;
        for j in 0..16 {
            let a = TAU * j as f32 / 16.;
            let n = Vec3::new(0., a.cos(), a.sin());
            drum(m, ctr + n * 0.86, n, 0.034, 0.04, gold)?;
        }
    }
    // Recessed riveted end plate, with the fire tubes visible from shore.
    let cap = at - axis * 1.30;
    drum(m, cap, axis, 0.73, 0.052, rgb(111, 63, 40))?;
    for i in -3..=3 {
        for j in -3..=3 {
            if i * i + j * j <= 11 {
                let t = cap + Vec3::new(-0.031, i as f32 * 0.175, j as f32 * 0.175);
                drum(m, t, axis, 0.072, 0.032, copper)?;
                drum(m, t - axis * 0.019, axis, 0.058, 0.011, rgb(28, 20, 19))?;
            }
        }
    }
    for x in [-0.73, 0.6] {
        let a = at + axis * x;
        pipe(m, a + Vec3::Y * 0.78, a + Vec3::Y * 1.25, 0.085, copper)?;
        let mut valve = rotor(0.23)?;
        if wreck {
            valve.set_surface_material(SurfaceMaterial::METAL);
        }
        // Hand wheel lies in the same vertical plane as the large drive.
        m.append_translated(&valve, a + Vec3::Y * 1.27)?;
    }
    let gauge = at + Vec3::new(0.27, 0.34, 0.79);
    drum(m, gauge, Vec3::Z, 0.238, 0.21, gold)?;
    drum(
        m,
        gauge + Vec3::Z * 0.11,
        Vec3::Z,
        0.196,
        0.025,
        rgb(242, 213, 160),
    )?;
    for i in -4..=4 {
        let a = i as f32 * 0.51;
        let n = Vec3::new(a.sin(), a.cos(), 0.);
        let c = gauge + Vec3::Z * 0.132;
        beam(m, c + n * 0.15, c + n * 0.19, 0.014, band)?;
    }
    let dial = gauge + Vec3::Z * 0.146;
    beam(
        m,
        dial,
        dial + Vec3::new(0.092, 0.094, 0.),
        0.022,
        rgb(132, 29, 16),
    )?;
    Ok(())
}

fn face(p: Place, at: Vec3) -> Place {
    Place {
        position: p.to_matrix().transform_point3(at),
        ..p
    }
}

fn gantry(art: &mut Art, p: Place) -> EngineResult<()> {
    let mut wood = Mesh::new();
    let mut brass = Mesh::new();
    let mut lamps = Mesh::new();
    let iron = rgb(75, 57, 51);
    let gold = rgb(232, 166, 81);
    let oak = rgb(252, 216, 179);
    let mut plinth = Mesh::new();
    for x in -3..=3 {
        plinth.add_box(
            [x as f32, -0.16, 0.],
            [0.989, 0.86, 2.52],
            rgb(227, 204, 173),
        )?;
    }
    layer(MedievalLayer::Blockwork).apply_triplanar(&mut plinth)?;
    art.add(plinth, p);
    // Keep out of the hoisting well. The chain fences explain the collision.
    art.solid(
        face(p, Vec3::new(-1.72, 1.88, 0.)),
        Vec3::new(1.73, 2.1, 1.23),
    );
    art.solid(
        face(p, Vec3::new(1.65, 0.66, 0.)),
        Vec3::new(1.69, 0.83, 1.15),
    );
    for x in [-0.26, 3.18] {
        for z in [-0.86, 0.86] {
            let at = Vec3::new(x, 2.98, z);
            wood.add_box(at, [0.36, 5.55, 0.36], oak)?;
            art.solid(face(p, at), Vec3::new(0.185, 2.78, 0.185));
            for y in [0.41, 1.26, 4.62, 5.54] {
                brass.add_box([x, y, z], [0.418, 0.19, 0.418], iron)?;
                for dx in [-0.105, 0.105] {
                    drum(
                        &mut brass,
                        Vec3::new(x + dx, y, z),
                        Vec3::Z,
                        0.039,
                        0.46,
                        gold,
                    )?;
                }
            }
            let inside = if x < 0. { 1. } else { -1. };
            beam(
                &mut wood,
                Vec3::new(x, 4.13, z),
                Vec3::new(x + inside * 1.29, 5.52, z),
                0.23,
                oak,
            )?;
            let l = Vec3::new(x, 4.18, z * 1.57);
            beam(
                &mut brass,
                Vec3::new(x, 4.59, z),
                l + Vec3::Y * 0.41,
                0.065,
                iron,
            )?;
            drum(&mut lamps, l, Vec3::Y, 0.14, 0.42, rgb(255, 176, 65))?;
            for j in 0..6 {
                let theta = TAU * j as f32 / 6.;
                drum(
                    &mut brass,
                    l + Vec3::new(theta.cos(), 0., theta.sin()) * 0.145,
                    Vec3::Y,
                    0.014,
                    0.44,
                    iron,
                )?;
            }
            for d in [-0.24, 0.24] {
                drum(&mut brass, l + Vec3::Y * d, Vec3::Y, 0.21, 0.07, gold)?;
            }
            if z > 0. {
                art.lanterns.push(face(p, l).position);
            }
        }
        wood.add_box([x, 5.56, 0.], [0.38, 0.41, 2.28], oak)?;
    }
    for z in [-0.86, 0.86] {
        wood.add_box([LOAD_X, 5.57, z], [4.18, 0.4, 0.39], oak)?;
        for i in 0..16 {
            let point = |j: i32| {
                let f = j as f32 / 16.;
                Vec3::new(-0.26 + 3.44 * f, 1.23 - 0.8 * f * (1. - f), z)
            };
            beam(&mut brass, point(i), point(i + 1), 0.045, iron)?;
        }
    }
    let tank = Vec3::new(-1.97, 2.82, -0.09);
    boiler(&mut brass, tank, false)?;
    for x in [-2.82, -1.1] {
        wood.add_box([x, 1.12, -0.12], [0.29, 1.95, 1.36], oak)?;
        brass.add_box([x, 2.04, -0.12], [0.37, 0.16, 1.38], iron)?;
    }
    let flue = tank + Vec3::new(-0.25, 0., -0.23);
    pipe(
        &mut brass,
        flue + Vec3::Y * 0.7,
        flue + Vec3::Y * 2.99,
        0.224,
        rgb(180, 92, 47),
    )?;
    pipe(
        &mut brass,
        flue + Vec3::Y * 2.37,
        Vec3::new(0.07, 5.19, -0.32),
        0.15,
        gold,
    )?;
    art.steam.push(face(p, flue + Vec3::Y * 3.).position);
    // A flat open belt on the external common tangents. Both pulleys
    // have the same belt speed at the tread.
    let a = Vec3::new(-2.51, 1.53, 0.97);
    let b = Vec3::new(-0.99, 1., 0.97);
    let (ra, rb) = (0.91, 0.48);
    for (pt, r) in [(a, ra), (b, rb)] {
        drum(&mut brass, pt - Vec3::Z * 0.55, Vec3::Z, 0.14, 1.22, iron)?;
        let mut drive = rotor(r)?;
        metal(&mut drive);
        art.wheel(drive, face(p, pt), 44. * ra / r);
    }
    let axis = (b - a).normalize();
    let tangent = (ra - rb) * 1.05 / a.distance(b);
    for side in [-1., 1.] {
        let n = axis * tangent + Vec3::Z.cross(axis) * side * (1. - tangent * tangent).sqrt();
        beam(
            &mut brass,
            a + n * ra * 1.05,
            b + n * rb * 1.05,
            0.076,
            rgb(47, 32, 28),
        )?;
    }
    drum(
        &mut brass,
        Vec3::new(LOAD_X, SHEAVE, 0.),
        Vec3::X,
        0.13,
        3.75,
        iron,
    )?;
    for i in -9..=9 {
        drum(
            &mut brass,
            Vec3::new(LOAD_X + i as f32 * 0.054, SHEAVE, 0.),
            Vec3::X,
            0.295,
            0.049,
            if i % 3 == 0 {
                rgb(164, 104, 57)
            } else {
                rgb(202, 141, 82)
            },
        )?;
    }

    layer(MedievalLayer::Oak).apply_triplanar(&mut wood)?;
    // Furnace inspection lights wash across the wheels under the eave.
    for x in [-2.95, -0.75] {
        let lamp = Vec3::new(x, 3.81, 0.76);
        pipe(&mut brass, lamp, lamp - Vec3::Z * 0.88, 0.05, gold)?;
        drum(
            &mut lamps,
            lamp - Vec3::Y * 0.18,
            Vec3::Y,
            0.12,
            0.34,
            rgb(255, 172, 54),
        )?;
        for dy in [0., -0.37] {
            drum(&mut brass, lamp + Vec3::Y * dy, Vec3::Y, 0.17, 0.065, gold)?;
        }
        // One shared pool of light, set back from the tank to preserve
        // the hammered copper and dial under late-day exposure.
        if x < -2. {
            art.lanterns
                .push(face(p, lamp + Vec3::new(-0.2, 0.12, 1.39)).position);
        }
    }
    lamps.set_surface_material(SurfaceMaterial {
        emission: 1.65,
        ..SurfaceMaterial::DEFAULT
    });
    metal(&mut brass);
    art.add(wood, p);
    art.add(brass, p);
    art.add(lamps, p);
    let mut load = Mesh::new();
    let mut cable = Mesh::new();
    for i in -3..=3 {
        load.add_box(
            [i as f32 * 0.184, -1.325, 0.],
            [0.177, 0.88, 0.89],
            if i % 2 == 0 {
                rgb(152, 101, 63)
            } else {
                rgb(174, 123, 78)
            },
        )?;
    }
    for x in [-0.54, 0.54] {
        load.add_box([x, -1.32, 0.], [0.108, 0.99, 0.96], iron)?;
        for z in [-0.46, 0.46] {
            beam(&mut load, Vec3::new(x, -0.89, z), Vec3::ZERO, 0.042, iron)?;
        }
    }
    for y in [-0.88, -1.76] {
        load.add_box([0., y, 0.], [1.35, 0.11, 0.96], iron)?;
    }
    for z in [-0.47, 0.47] {
        beam(
            &mut load,
            Vec3::new(-0.53, -1.72, z),
            Vec3::new(0.53, -0.93, z),
            0.094,
            rgb(199, 146, 101),
        )?;
    }
    drum(&mut load, Vec3::ZERO, Vec3::Z, 0.168, 0.14, gold)?;
    for x in [-0.08, 0.08] {
        drum(&mut cable, Vec3::new(x, -0.5, 0.), Vec3::Y, 0.026, 1., iron)?;
    }
    load.set_surface_material(SurfaceMaterial::DEFAULT.with_variation(45., 2.));
    art.animate(load, face(p, Vec3::new(LOAD_X, HOOK, 0.)), Motion::Cargo);
    art.animate(cable, face(p, Vec3::new(LOAD_X, SHEAVE, 0.)), Motion::Cable);
    Ok(())
}

// The moving rope ends at the hook. Stretch it about the axle, never the crate.
pub(super) fn travel(t: f32) -> (f32, f32) {
    let lift = LIFT * 0.5 * (1. - (TAU * t / 11.).cos());
    (lift, SHEAVE - HOOK - lift)
}

// Keep a working berth in view from the harbour approach.
fn curb(plan: &TownPlan) -> Option<Place> {
    use engine::settlement::fixtures::fixture_solid;
    let h = plan.harbour.as_ref()?;
    let [lx, lz] = h.landing();
    let mut best = None;
    let mut score = f64::MAX;
    // Load freight along the edge, facing inland. Leave the ramp, every pier
    // approach and a continuous walking lane behind the load well clear.
    for (edge, out) in h.edge.chunks_exact(2).zip(h.out.chunks_exact(2)) {
        let (dx, dz) = (-out[0], -out[1]);
        for offset in [-1., 0., 1., 2.] {
            for depth in [2.4, 3.4, 4.4, 5.4, 7.8, 8.8] {
                let x = edge[0] + dx * depth + dz * offset;
                let z = edge[1] + dz * depth - dx * offset;
                let rank = (x - lx).hypot(z - lz) + depth;
                if rank >= score
                    || !(-4..=4).all(|i| {
                        let u = x + dz * i as f64 * 0.9;
                        let v = z - dx * i as f64 * 0.9;
                        !h.blocks_approach(u, v)
                            && geom2::point_in_poly(&h.quay, u, v)
                            && geom2::dist_point_poly_edge(&h.quay, u, v) > 1.65
                            && [-1.4, 0., 1.4]
                                .into_iter()
                                .all(|d| h.floor(u + d * dx, v + d * dz) == Some(h.quay_y))
                    })
                {
                    continue;
                }
                if plan.fixtures.iter().any(|f| {
                    let a = f.x - x;
                    let b = f.z - z;
                    let gap = ((a * dz - b * dx).abs() - 3.62)
                        .max(0.)
                        .hypot(((a * dx + b * dz).abs() - 1.45).max(0.));
                    gap < fixture_solid(f.kind).map_or(0.9, |(w, h)| w.hypot(h) + 0.6)
                }) {
                    continue;
                }
                score = rank;
                best = Some(
                    Place::new(x as f32, h.quay_y as f32, z as f32)
                        .with_yaw_deg(flat::yaw_of([dx, dz]) as f32),
                );
            }
        }
    }
    best
}

pub(super) fn build(
    plan: &TownPlan,
    land: &Continent,
    art: &mut Art,
) -> EngineResult<Option<Place>> {
    let winch = curb(plan);
    if let Some(p) = winch {
        gantry(art, p)?;
    }
    if let Some(beach) = land.map.places.iter().find(|f| f.id == SITE) {
        let [x, z] = beach.at;
        // Leave the marker and quest pickup unoccupied.
        let x = x - 5.;
        let p = Place::new(x, land.height(x, z) + 0.57, z)
            .with_yaw_deg(125.)
            .with_roll_deg(-9.);
        let mut m = Mesh::new();
        boiler(&mut m, Vec3::ZERO, true)?;
        for k in 0..11 {
            let d = Vec3::new(0., 0.74, 0.38).lerp(Vec3::new(0., 0.36, 0.77), k as f32 / 10.);
            let c = Vec3::new(-1.3 + k as f32 * 0.23, d.y, d.z);
            beam(&mut m, c, c + Vec3::X * 0.28, 0.066, rgb(62, 117, 107))?;
        }
        metal(&mut m);
        art.add(m, p);
        art.solid(
            Place::new(x, p.position.y, z).with_yaw_deg(p.yaw_degrees),
            Vec3::new(1.33, 0.84, 0.84),
        );
    }
    Ok(winch)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn winch_load_never_stretches_or_detaches() {
        for n in 0..=220 {
            let (lift, len) = travel(n as f32 / 20.);
            assert!(len > 0. && (SHEAVE - len - HOOK - lift).abs() < 0.0001);
            assert!(HOOK + lift - 1.82 > 0.27 && HOOK + lift + 0.17 < SHEAVE - 0.30);
        }
        assert_eq!(travel(0.).0, 0.);
        assert!((travel(5.5).0 - LIFT).abs() < 0.001);
    }
}
