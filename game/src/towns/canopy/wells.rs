//! An open oculus with a walkable collar. The shader never contributes
//! collision. The stair straddles the original promenade's gold handrail.
use super::*;
use crate::sylvaris::{City, Well, R, REACH, RISE};
use std::f32::consts::TAU;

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
    let rim = R - 0.18;
    let size = 6.;
    for sign in [-1., 1.] {
        slab(
            p + side * sign * (size + rim) * 0.5,
            size - rim,
            2. * size,
            0.44,
            ivory,
        )?;
        slab(
            p + dir * sign * (size + rim) * 0.5,
            2. * rim,
            size - rim,
            0.44,
            ivory,
        )?;
        for cross in [-1., 1.] {
            let at = p + side * sign * 5.42 + dir * cross * 5.42;
            slab(at + Vec3::Y * 0.96, 0.65, 0.65, 2.4, gold)?;
            slab(at + Vec3::Y * 1.1, 0.8, 0.8, 0.2, ivory)?;
        }
    }
    let end = if w.free_standing { 14. } else { REACH + 2. };
    slab(p - dir * (end + size) * 0.5, 6., end - size, 0.44, ivory)?;
    for s in [-1., 1.] {
        slab(
            p - dir * (end + size) * 0.5 + side * s * 2.88 + Vec3::Y * 0.14,
            0.24,
            end - size,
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
            let foot = p + Vec3::new(a * 4.44, 0., b * 4.44);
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
    // Rounded square following the physical field, without a cap over the eye.
    let mut prev: Option<[PointId; 2]> = None;
    for i in 0..=32 {
        let angle = i as f32 * TAU / 32.;
        let n = Vec3::new(angle.sin(), 0., angle.cos());
        let d = n * ((R - 0.08) / n.x.abs().max(n.z.abs()));
        let mut edge = vec![];
        for h in [-1.6, b.y - a.y + 1.85] {
            let id = out.add_point(a + d + Vec3::Y * h)?;
            out.set_point_color(id, w.color)?;
            out.set_point_normal(id, n)?;
            out.set_point_uv(
                id,
                [i as f32 * 0.725 + if w.resonant { 100. } else { 0. }, h],
            )?;
            edge.push(id);
        }
        if let Some([l, r]) = prev {
            out.add_face(&[l, edge[0], edge[1], r])?;
            out.add_face(&[r, edge[1], edge[0], l])?;
        }
        prev = Some([edge[0], edge[1]]);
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
