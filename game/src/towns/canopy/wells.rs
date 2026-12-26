//! An open oculus with a walkable collar. The shader never contributes
//! collision. The stair straddles the original promenade's gold handrail.
use super::*;
use crate::sylvaris::{City, Well, R, REACH, RISE};
use std::f32::consts::TAU;

/// How far one piece stands out of another it is laid on, so that their
/// faces never share a plane.
pub(super) const PROUD: f32 = 0.007;

pub(super) fn build(
    city: &City,
) -> EngineResult<Option<(PreparedMesh, PreparedMesh, PreparedMesh)>> {
    if city.wells.is_empty() {
        return Ok(None);
    }
    let (mut deck, mut glow, mut skin) = (Mesh::new(), Mesh::new(), Mesh::new());
    for w in &city.wells {
        let p = w.lip - city.origin;
        let base = w.foot - city.origin;
        collar(&mut deck, w, p)?;
        crown(&mut glow, w, p)?;
        crown(&mut glow, w, base)?;
        veil(&mut skin, w, base, p)?;
        if w.gallery {
            super::palace::build(&mut deck, &mut glow, p - w.outward * 14.)?;
        }
    }
    cataract(&mut deck, &mut glow)?;
    super::summit::build(&mut deck, &mut glow)?;
    deck.set_surface_material(SurfaceMaterial {
        metallic: 0.31,
        roughness: 0.28,
        ..Default::default()
    });
    glow.set_surface_material(SurfaceMaterial {
        emission: 3.2,
        ..Default::default()
    });
    Ok(Some((deck.prepare(), glow.prepare(), skin.prepare())))
}

fn collar(deck: &mut Mesh, w: &Well, p: Vec3) -> EngineResult<()> {
    let dir = w.outward;
    let side = w.side();
    let ivory = rgb(201, 221, 233);
    let gold = rgb(223, 170, 86);
    let mut slab = |pos: Vec3, width: f32, length: f32, h: f32, col| {
        deck.add_box(
            pos - Vec3::Y * h * 0.5,
            side.abs() * width + dir.abs() * length + Vec3::Y * h,
            col,
        )
    };
    let size = 6.;
    // The walk out starts just inside the collar's flat back side.
    let start = size - 0.6;
    let end = if w.free_standing { 14. } else { REACH + 2. };
    slab(p - dir * (end + start) * 0.5, 6., end - start, 0.44, ivory)?;
    // The handrails wrap the walk's edge and its two ends.
    for s in [-1., 1.] {
        slab(
            p - dir * (end + start) * 0.5 + side * s * (2.88 + PROUD) + Vec3::Y * 0.14,
            0.24,
            end - start + 2. * PROUD,
            0.72,
            gold,
        )?;
    }
    if !w.free_standing {
        for j in 0..10 {
            let step =
                p - dir * (end + 0.25 + j as f32 * 0.5) - Vec3::Y * RISE * ((j + 1) as f32 / 11.);
            slab(step, 5.75, 0.5, 0.23, if j % 3 == 0 { gold } else { ivory })?;
        }
    }
    // Gold posts stand on the four diagonal sides, clear of the walk out.
    for a in [-1., 1.] {
        for b in [-1., 1.] {
            let at = p + Vec3::new(a, 0., b) * 3.9;
            deck.add_box(at + Vec3::Y * (0.96 - 1.2), Vec3::new(0.65, 2.4, 0.65), gold)?;
            deck.add_box(at + Vec3::Y * (1.1 - 0.1), Vec3::new(0.8, 0.2, 0.8), ivory)?;
        }
    }
    if w.loft {
        // Its legs go on below the collar's posts, and two carry the walk's end.
        let corners = [-1., 1.].map(|a| [-1., 1.].map(|b| Vec3::new(a, 0., b) * 3.9));
        let ends = [-1., 1.].map(|s| side * s * 2.4 - dir * (end - 0.6));
        let tall = w.lip.y - w.foot.y + 4.;
        for at in corners.as_flattened().iter().chain(&ends) {
            let top = p + *at - Vec3::Y * 0.3;
            let size = Vec3::new(0.5, tall, 0.5);
            deck.add_box(top - Vec3::Y * tall * 0.5, size, gold)?;
            let shoe = p + *at - Vec3::Y * (w.lip.y - w.foot.y);
            deck.add_box(shoe, Vec3::new(0.9, 0.9, 0.9), ivory)?;
        }
    }
    octagon_ring(deck, p, R - 0.18, size, 0.44, ivory)
}

/// The corners of an octagon round `centre` with apothem `a`, its flat
/// sides facing the axes, the same shape as the field (`Bounds::holds_octagon`).
pub(super) fn octagon(centre: Vec3, a: f32) -> [Vec3; 8] {
    let r = a / (TAU / 16.).cos();
    std::array::from_fn(|k| {
        let angle = TAU / 16. + k as f32 * TAU / 8.;
        centre + Vec3::new(angle.sin(), 0., angle.cos()) * r
    })
}

/// A flat face from corners in ring order, turned so it shows towards `out`.
fn face(mesh: &mut Mesh, corners: [Vec3; 4], out: Vec3, color: Color) -> EngineResult<()> {
    let [a, b, c, _] = corners;
    let mut ids = corners.map(|q| mesh.add_point(q));
    if (b - a).cross(c - a).dot(out) < 0. {
        ids.reverse();
    }
    let mut points = Vec::with_capacity(4);
    for id in ids {
        let id = id?;
        mesh.set_point_color(id, color)?;
        mesh.set_point_normal(id, out)?;
        points.push(id);
    }
    mesh.add_face(&points)
}

/// A walkable octagonal collar `h` thick, its top at `top`, round an
/// octagonal opening: one shape for the light, the opening and the floor.
fn octagon_ring(
    deck: &mut Mesh,
    top: Vec3,
    inner: f32,
    outer: f32,
    h: f32,
    color: Color,
) -> EngineResult<()> {
    let down = Vec3::Y * h;
    let (hole, rim) = (octagon(top, inner), octagon(top, outer));
    for k in 0..8 {
        let n = (k + 1) % 8;
        let normal = {
            let mid = (rim[k] + rim[n]) * 0.5 - top;
            mid.normalize()
        };
        face(deck, [rim[k], rim[n], hole[n], hole[k]], Vec3::Y, color)?;
        face(deck, [rim[k] - down, rim[n] - down, hole[n] - down, hole[k] - down], -Vec3::Y, color)?;
        face(deck, [rim[k], rim[n], rim[n] - down, rim[k] - down], normal, color)?;
        face(deck, [hole[k], hole[n], hole[n] - down, hole[k] - down], -normal, color)?;
    }
    Ok(())
}

pub(super) fn line(out: &mut Mesh, a: Vec3, b: Vec3, r: f32, c: Color) -> EngineResult<()> {
    let part = Mesh::cylinder((a + b) * 0.5, (b - a).normalize(), r, a.distance(b), 6, c)?;
    out.append_translated(&part, Vec3::ZERO)
}
fn crown(out: &mut Mesh, w: &Well, p: Vec3) -> EngineResult<()> {
    let steps = w.petals * 10;
    let arc = |i: usize, outer: bool| {
        let a = TAU * i as f32 / steps as f32;
        let wave = (a * w.petals as f32).cos() * 0.5 + 0.5;
        let radius = if outer { 3.64 + wave * 1.51 } else { 3.34 };
        let h = if outer {
            0.12 + 0.74 * wave * wave
        } else {
            0.12
        };
        p + Vec3::new(radius * a.sin(), h, radius * a.cos())
    };
    for i in 0..steps {
        for outer in [true, false] {
            line(
                out,
                arc(i, outer),
                arc(i + 1, outer),
                if outer { 0.045 } else { 0.078 },
                w.color,
            )?;
        }
    }
    for a in [-1., 1.] {
        for b in [-1., 1.] {
            let foot = p + Vec3::new(a * 3.05, 0., b * 3.05);
            let dir = Vec3::new(a, 0., b);
            for s in [-1., 1.] {
                let knee = foot + dir * s * 0.38 + Vec3::Y * 2.2;
                line(out, foot - Vec3::Y * 1.5, knee, 0.094, w.color)?;
                line(out, knee, foot + Vec3::Y * 4.1, 0.056, w.color)?;
            }
        }
    }
    Ok(())
}

fn veil(out: &mut Mesh, w: &Well, a: Vec3, b: Vec3) -> EngineResult<()> {
    // The octagon of the physical field, without a cap over the eye. U is
    // arc length in metres, so the ribbons climb every face alike.
    let ring = octagon(a, R - 0.08);
    let width = ring[0].distance(ring[1]);
    let shift = if w.resonant { 100. } else { 0. };
    for k in 0..8 {
        let (p, q) = (ring[k], ring[(k + 1) % 8]);
        let n = ((p + q) * 0.5 - a).normalize();
        let mut corner = |at: Vec3, u: f32, h: f32| -> EngineResult<PointId> {
            let id = out.add_point(at + Vec3::Y * h)?;
            out.set_point_color(id, w.color)?;
            out.set_point_normal(id, n)?;
            out.set_point_uv(id, [shift + u, h])?;
            Ok(id)
        };
        let (low, high) = (-1.6, b.y - a.y + 1.85);
        let u = k as f32 * width;
        let ids = [
            corner(p, u, low)?,
            corner(q, u + width, low)?,
            corner(q, u + width, high)?,
            corner(p, u, high)?,
        ];
        out.add_face(&ids)?;
        out.add_face(&[ids[3], ids[2], ids[1], ids[0]])?;
    }
    Ok(())
}

#[test]
fn animated_wells_compile() {
    CustomMaterial::new("Ascension", include_str!("well.wgsl"))
        .see_through()
        .check()
        .unwrap();
}

// The split cataract hides a maintenance stair. Start below the pool
// surface so swimmers can simply walk up onto the landing.
fn cataract(deck: &mut Mesh, glow: &mut Mesh) -> EngineResult<()> {
    let stone = rgb(72, 88, 103);
    let trim = rgb(186, 142, 78);
    let light = rgb(118, 222, 215);
    for j in -5..96 {
        let at = Vec3::new(4., -52. + (j + 1) as f32 / 6., 19. + (j as f32 + 0.5) / 3.);
        deck.add_box(
            at - Vec3::Y * 0.25,
            Vec3::new(4.5, 0.5, 1. / 3.),
            if j % 8 == 0 { trim } else { stone },
        )?;
        if j % 12 == 0 {
            for s in [-1., 1.] {
                let base = at + Vec3::X * s * 2.15;
                deck.add_box(base - Vec3::Y * 14., Vec3::new(0.42, 30., 0.42), trim)?;
                glow.add_box(base + Vec3::Y * 1.1, Vec3::new(0.33, 0.24, 0.33), light)?;
            }
        }
    }
    let center = Vec3::new(4., -36., 57.);
    deck.add_box(center - Vec3::Y * 0.4, Vec3::new(18., 0.8, 12.), stone)?;
    for s in [-1., 1.] {
        for z in [-5., 0., 5.] {
            let at = center + Vec3::new(7. * s, 0., z);
            deck.add_box(at - Vec3::Y * 9., Vec3::new(1.2, 32., 1.2), stone)?;
            for h in [0.35, 5.6] {
                deck.add_box(at + Vec3::Y * h, Vec3::new(1.7, 0.55, 1.7), trim)?;
            }
            glow.add_box(at + Vec3::Y * 3., Vec3::new(1.23, 0.16, 1.23), light)?;
        }
        let hub = center + Vec3::new(5. * s, 2.4, 4.);
        for i in 0..16 {
            let pt =
                |k: f32| hub + Vec3::new((k * TAU / 16.).cos(), (k * TAU / 16.).sin(), 0.) * 2.25;
            line(deck, pt(i as f32), pt((i + 1) as f32), 0.18, trim)?;
            if i % 2 == 0 {
                line(deck, pt(i as f32), hub, 0.12, trim)?;
            }
        }
    }
    deck.add_box(center + Vec3::Y * 6.8, Vec3::new(17., 0.75, 12.), stone)?;
    Ok(())
}
