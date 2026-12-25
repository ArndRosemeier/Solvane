//! What the weather has done to the southern half since. A ship broke her
//! back against the bridge in some winter gale, and her foremast still lies
//! over the parapet. In this frame Z runs south from pier 12.
use super::*;
use crate::dungeon::landmarks::hewn::{self, SPLIT};

/// The section of bays this stands in.
pub(super) const FROM: usize = 12;
/// Where the foremast came down, and how far along the wall it broke.
const MAST_Z: f32 = 58.;
/// The stretch of road, from the northern foot, whose eastern half it bars.
#[cfg(test)]
pub(super) const LIES: std::ops::Range<f32> =
    FROM as f32 * BAY + MAST_Z - 16. ..FROM as f32 * BAY + MAST_Z + 5.;

/// How much of a five metre length of parapet still stands (1 is all).
pub(super) fn standing(index: usize, k: usize, sign: f32) -> f32 {
    let s = index as f32 * BAY + (k as f32 + 0.5) * BAY / 8.;
    // Under the mast the wall was struck away to its lowest course.
    let struck = (s - (FROM as f32 * BAY + MAST_Z - 3.)).abs();
    if sign > 0. && struck < 5. {
        return 0.3;
    }
    let roll = Rng::new(index as u64 * 31 + k as u64 * 7 + (sign > 0.) as u64 * 131).f32();
    // The northern bays are kept up, the southern ones less each year.
    let decay = if index >= mended::TO {
        0.1 + 0.02 * (index - mended::TO) as f32
    } else {
        0.05
    };
    if roll < decay {
        0.45 + roll / decay * 0.4
    } else {
        1.
    }
}

/// Broken courses on a length of wall that lost its coping, and what fell
/// off it lying at its foot.
pub(super) fn crumble(
    stone: &mut Mesh,
    a: Vec3,
    b: Vec3,
    sign: f32,
    left: f32,
    seed: u64,
) -> EngineResult<()> {
    let mut rng = Rng::new(seed * 97 + 5);
    let n = 7;
    for i in 0..n {
        let p = a.lerp(b, (i as f32 + 0.5) / n as f32);
        let tall = (left * 1.3 + rng.range([-0.12, 0.2])).max(0.2);
        let half = Vec3::new(
            rng.range([0.29, 0.35]),
            0.2,
            a.distance(b) / n as f32 * 0.49,
        );
        let at = p + Vec3::Y * (tall - 0.1);
        hewn::block(
            stone,
            at,
            hewn::axes(rng.range([-7., 7.])),
            half,
            ashlar(),
            SPLIT,
            &mut rng,
        )?;
        if rng.chance(0.6) {
            let size = Vec3::new(
                rng.range([0.14, 0.4]),
                rng.range([0.1, 0.24]),
                rng.range([0.16, 0.44]),
            );
            let lie = p + Vec3::new(
                -sign * rng.range([0.6, 1.7]),
                size.y * 0.8,
                rng.range([-0.3, 0.3]),
            );
            hewn::block(
                stone,
                lie,
                hewn::axes(rng.range([0., 180.])),
                size,
                coping(),
                SPLIT,
                &mut rng,
            )?;
        }
    }
    Ok(())
}

/// The mast, its yard and what is left of the sail, and a harpy's nest on
/// the lamp tower above them.
pub(super) fn wreck(section: &mut Section) -> EngineResult<()> {
    let deck = CLEARANCE;
    let mut wood = Mesh::new();
    let mut sail = Mesh::new();
    // The heel hangs out over the sea and the head lies on the road. The
    // western half of the road stays open.
    let heel = Vec3::new(13.2, deck + 1.9, MAST_Z + 9.);
    let head = Vec3::new(-1.2, deck + 0.36, MAST_Z - 13.);
    let old = rgb(168, 142, 112);
    spar(&mut wood, heel, head, 0.46, 0.27, old)?;
    for t in [0.18, 0.36, 0.55, 0.74] {
        let p = heel.lerp(head, t);
        let d = (head - heel).normalize() * 0.17;
        spar(&mut wood, p - d, p + d, 0.52, 0.5, rgb(92, 78, 68))?;
    }
    // Solid as laid: a walker goes round its head.
    let lie = span(heel, head, 0.);
    section.art.solid(
        Place {
            position: section.at + lie.position,
            ..lie
        },
        Vec3::new(0.42, 0.42, heel.distance(head) * 0.5),
    );
    let cross = heel.lerp(head, 0.66);
    let yard = [
        cross + Vec3::new(-1.2, 0.5, -6.6),
        cross + Vec3::new(1.4, 0.3, 6.),
    ];
    spar(&mut wood, cross, yard[0], 0.2, 0.1, old)?;
    spar(&mut wood, cross, yard[1], 0.2, 0.12, old)?;
    canvas(&mut sail, yard, cross, deck)?;
    for (a, b) in [
        (heel.lerp(head, 0.8), yard[0]),
        (heel.lerp(head, 0.8), yard[1]),
        (heel.lerp(head, 0.3), yard[1]),
    ] {
        beam(&mut wood, a, b, 0.045, rgb(176, 150, 108))?;
    }
    texture_layer(MedievalLayer::Canvas).apply_scaled(&mut sail, 1.4)?;
    let at = Place {
        position: section.at,
        ..Place::default()
    };
    crate::towns::landmarks::valenport::add_oak(section.art, wood, at)?;
    section.art.add(sail, at);
    let root = crate::pockets::props_dir();
    let nest = crate::material_assets::mesh(root.join("sovereign/prop_siren_nest.glb"), &root)?;
    let top = section.at + Vec3::new(5.55, deck + 7.6, 0.);
    section.art.fixed(
        nest,
        Place::new(top.x, top.y, top.z)
            .with_scale(1.5)
            .with_yaw_deg(24.),
        false,
    );
    Ok(())
}

/// A round spar, tapered from `a` to `b`.
fn spar(m: &mut Mesh, a: Vec3, b: Vec3, ra: f32, rb: f32, dye: Color) -> EngineResult<()> {
    const SIDES: usize = 12;
    let d = (b - a).normalize();
    let u = d.any_orthonormal_vector();
    let w = d.cross(u);
    let ring = |m: &mut Mesh, p: Vec3, r: f32| -> EngineResult<Vec<engine::mesh::PointId>> {
        (0..SIDES)
            .map(|i| {
                let (s, c) = (std::f32::consts::TAU * i as f32 / SIDES as f32).sin_cos();
                let n = u * c + w * s;
                let id = m.add_point(p + n * r)?;
                m.set_point_color(id, dye)?;
                m.set_point_normal(id, n)?;
                Ok(id)
            })
            .collect()
    };
    let (lo, hi) = (ring(m, a, ra)?, ring(m, b, rb)?);
    for i in 0..SIDES {
        let j = (i + 1) % SIDES;
        m.add_quad(lo[i], lo[j], hi[j], hi[i])?;
    }
    for i in 1..SIDES - 1 {
        m.add_triangle(lo[0], lo[i + 1], lo[i])?;
        m.add_triangle(hi[0], hi[i], hi[i + 1])?;
    }
    Ok(())
}

/// Red canvas that fell with the yard: over the mast, across the road in
/// folds and out through the gap in the wall, torn along its foot.
fn canvas(m: &mut Mesh, yard: [Vec3; 2], cross: Vec3, deck: f32) -> EngineResult<()> {
    const ACROSS: usize = 26;
    const DOWN: usize = 16;
    let mut rng = Rng::new(77);
    let mut at = Vec::with_capacity((ACROSS + 1) * (DOWN + 1));
    for i in 0..=ACROSS {
        let u = i as f32 / ACROSS as f32;
        let long =
            7.4 - 2.6 * ((u * 9.1).sin() * (u * 23.7 + 1.).sin()).abs() - rng.range([0., 1.4]);
        for j in 0..=DOWN {
            let t = j as f32 / DOWN as f32;
            let top = yard[0].lerp(yard[1], u);
            let out = Vec3::new(1., 0., 0.12) * (t * long);
            let mut p = top + out;
            // It lies on the road in folds, and hangs once past the edge.
            let fold = 0.09 + 0.16 * ((u * 31. + t * 5.).sin() * (t * 13. + u * 7.).cos()).abs();
            let rest = deck + fold;
            let ridge = 1. - ((p - cross).z.abs() * 0.5).min(1.);
            let slack = (1. - t * 2.2).max(0.);
            p.y = rest + (top.y - rest).max(0.) * slack + ridge * 0.45 * (1. - t * 0.6);
            if p.x > HALF - 0.2 {
                let past = p.x - (HALF - 0.2);
                p.x = HALF - 0.2 + past * 0.35 + 0.25;
                p.y = deck + 0.55 - past * 0.9 + fold * 0.6;
            }
            at.push(p);
        }
    }
    for flip in [false, true] {
        let mut ids = Vec::with_capacity(at.len());
        for (n, p) in at.iter().enumerate() {
            let k = 0.8 + 0.2 * ((n * 37 % 11) as f32 / 11.);
            let id = m.add_point(*p - if flip { Vec3::ZERO } else { Vec3::Y * 0.012 })?;
            m.set_point_color(id, rgb((186. * k) as u8, (62. * k) as u8, (48. * k) as u8))?;
            ids.push(id);
        }
        for i in 0..ACROSS {
            for j in 0..DOWN {
                // Holes where it chafed.
                if (i * 7 + j * 13) % 41 == 0 && j > 3 {
                    continue;
                }
                let k = i * (DOWN + 1) + j;
                let q = [ids[k], ids[k + 1], ids[k + DOWN + 2], ids[k + DOWN + 1]];
                if flip {
                    m.add_quad(q[0], q[3], q[2], q[1])?;
                } else {
                    m.add_quad(q[0], q[1], q[2], q[3])?;
                }
            }
        }
    }
    Ok(())
}
