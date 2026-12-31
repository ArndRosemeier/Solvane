//! The same metre scale drives every stream. UV.x separates the water,
//! torn sky and stones so the complete effect takes one draw.
use super::*;

pub(crate) fn material() -> CustomMaterial {
    CustomMaterial::moving_sheet("Reverse current", include_str!("current.wgsl"))
}

pub(super) fn channels(t: &Terraces, rng: &mut Rng) -> EngineResult<Mesh> {
    let mut mesh = Mesh::new();
    for k in BOTH {
        let mut p = v(-t.radius() - 13., t.foot_y - t.summit[1] - 0.3, k * 29.);
        let mut dist = 0.;
        for j in (0..=t.steps).rev() {
            let r = t.half_m + t.tread_m * j as f32;
            let h = -t.rise_m * j as f32;
            for q in [
                v(-r - 6., p.y + 0.6, k * 29.),
                v(-r - 5.8, h - 1.6, k * 29.),
                v(-r - 4., h + 0.37, k * 29.),
                v(-r, h + 0.42, k * 29.),
            ] {
                strip(&mut mesh, p, q, Z, 6., dist, 0.)?;
                dist += p.distance(q);
                p = q;
            }
        }
    }
    for [dx, dz] in &t.climbs {
        let d = X * *dx as f32 + Z * *dz as f32;
        for k in BOTH {
            let top = d * t.half_m + d.cross(Y) * 5.1 * k + Y * 0.34;
            let b = top + d * t.run() - Y * t.rise_m * t.steps as f32;
            strip(&mut mesh, b, top, d.cross(Y), 1.6, 0., 0.)?;
        }
    }
    let axis = -X * 13.;
    for j in 0..5 {
        let a = j as f32 * TAU / 5.;
        let across = X * a.cos() + Z * a.sin();
        let p = axis + across.cross(Y) * 1.6;
        strip(&mut mesh, p, p + Y * 64., across, 12., 0., 4.)?;
    }
    for i in 0..92 {
        let a = i as f32 * 2.39;
        let d = X * a.cos() + Z * a.sin();
        let p = axis + Y * rng.range([5., 48.]) + d * rng.range([3., 14.]);
        let s = 0.15 + 1.86 * rng.f32().powi(2);
        fragment(&mut mesh, p, d, s, 10. + i as f32)?;
    }
    for k in BOTH {
        fragment(&mut mesh, axis + Z * 7. * k + Y * 8., X, 1.84, 18.)?;
    }
    Ok(mesh)
}

/// The column over a bowl is drawn this high (m), from this far above the floor. Whoever
/// shows it stretches it (rites_shown.rs).
pub(crate) const DRAWN_M: f32 = 16.0;
pub(crate) const FROM_M: f32 = 0.7;

/// A column of the torn sky's light, about as wide as a bowl.
pub(crate) fn column() -> EngineResult<Mesh> {
    let mut mesh = Mesh::new();
    for j in 0..3 {
        let a = j as f32 * TAU / 6.;
        strip(&mut mesh, Vec3::ZERO, Y * DRAWN_M, X * a.cos() + Z * a.sin(), 3.4, 0., 4.)?;
    }
    Ok(mesh)
}

pub(super) fn jet(
    mesh: &mut Mesh,
    origin: Vec3,
    dir: Vec3,
    side: Vec3,
    width: f32,
) -> EngineResult<()> {
    strip(mesh, origin, origin + dir, side, width, 0., 0.)
}

fn strip(
    mesh: &mut Mesh,
    a: Vec3,
    b: Vec3,
    side: Vec3,
    width: f32,
    start: f32,
    band: f32,
) -> EngineResult<()> {
    let dist = a.distance(b);
    let n = (dist / 0.85).ceil().max(1.) as usize;
    let mut last = None::<Vec<PointId>>;
    for i in 0..=n {
        let f = i as f32 / n as f32;
        let mut row = vec![];
        for j in 0..=10 {
            let u = j as f32 * 0.2 - 1.;
            let taper = if band > 2. { 1. - 0.86 * f } else { 1. };
            let p = a.lerp(b, f) + side * (u * 0.5 * width * taper);
            let id = mesh.add_point(p)?;
            mesh.set_point_uv(id, [u + band, start + f * dist])?;
            mesh.set_point_color(id, cold())?;
            row.push(id);
        }
        if let Some(prev) = last {
            for j in 0..10 {
                let (a, b, c, d) = (prev[j], prev[j + 1], row[j + 1], row[j]);
                mesh.add_quad(a, b, c, d)?;
                mesh.add_quad(d, c, b, a)?;
            }
        }
        last = Some(row);
    }
    Ok(())
}

fn fragment(mesh: &mut Mesh, p: Vec3, d: Vec3, s: f32, key: f32) -> EngineResult<()> {
    // Two broken edges of a displaced stone course. Every vertex of
    // a block has the same phase, including its chipped corners.
    let mut rng = Rng::new(key.to_bits() as u64);
    let up = (Y + d * rng.range([-1.3, 1.3])).normalize();
    let side = d.cross(Y);
    let along = up.cross(side);
    let width = rng.range([0.32, 1.05]);
    let height = rng.range([0.41, 1.57]);
    let mut pts = vec![];
    for h in [-1., 1.] {
        for (a, b) in [
            (-0.88, -1.),
            (0.71, -1.),
            (1., -0.58),
            (1., 0.88),
            (-0.68, 1.),
            (-1., 0.52),
        ] {
            let delta = along * (a * rng.range([0.78, 1.16]))
                + side * (b * width)
                + up * (h * height * rng.range([0.7, 1.14]));
            let id = mesh.add_point(p + delta * s)?;
            mesh.set_point_uv(id, [key, 0.])?;
            mesh.set_point_color(
                id,
                if h > 0. {
                    rgb(107, 128, 81)
                } else {
                    rgb(56, 42, 37)
                },
            )?;
            pts.push(id);
        }
    }
    for i in 0..6 {
        let j = (i + 1) % 6;
        mesh.add_quad(pts[i], pts[i + 6], pts[j + 6], pts[j])?;
    }
    for i in 1..5 {
        mesh.add_triangle(pts[0], pts[i], pts[i + 1])?;
        mesh.add_triangle(pts[6], pts[i + 7], pts[i + 6])?;
    }
    Ok(())
}

#[test]
fn validate_reverse_current() {
    material().check().unwrap();
}

#[test]
fn broken_slab_has_two_closed_caps() {
    let mut stone = Mesh::new();
    fragment(&mut stone, Vec3::ZERO, X, 1., 11.).unwrap();
    assert_eq!(stone.face_count(), 14);
}
