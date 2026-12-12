//! The bole under each upper home follows the hill. The same tree axis
//! seats a streamed evergreen crown above the roof and the walk collider.
use super::{bower::rib, canopy, upper_home, PERCHES};
use engine::prelude::*;
use std::f32::consts::TAU;

fn axis(i: usize) -> Vec3 {
    upper_home(i).to_matrix().transform_point3(Vec3::Z * 2.55)
}

pub(super) fn crown(i: usize) -> Place {
    let c = axis(i);
    // Sink the start of the streamed stem inside the sculpted trunk so
    // the first branches of the ponderosa clear the eaves on either slope.
    Place::new(c.x, c.y - 4.5, c.z)
        .with_stretch(Vec3::new(1.95, 1.26 + 0.06 * i as f32, 1.95))
        .with_yaw_deg(i as f32 * 137.5)
}

pub(super) fn supports(
    fringe: &super::fringe::Fringe,
    boxes: &mut Vec<(Place, Vec3)>,
    ground: impl Fn(Vec3) -> f32,
) -> EngineResult<(Mesh, Mesh)> {
    let mut bark = Mesh::new();
    let mut leaves = Mesh::new();
    fringe.grow(&mut bark, &mut leaves, boxes, &ground)?;
    canopy::porches(&mut bark, &mut leaves, boxes, &ground)?;
    for i in 0..PERCHES.len() {
        let c = axis(i);
        let y = ground(c);
        let foot = Vec3::new(c.x, y - 0.65, c.z);
        let height = c.y - foot.y;
        let tint = rgb(122, 70, 43).lerp(rgb(73, 56, 44), i as f32 * 0.15);
        let mut grow =
            |path: &[Vec3], r, tip, hue| rib(&mut bark, Mat4::IDENTITY, path, r, tip, hue);
        let spine = [
            foot,
            foot.lerp(c, 0.16),
            foot.lerp(c, 0.52),
            c,
            c + Vec3::Y * 2.9,
            c + Vec3::Y * 6.5,
        ];
        grow(&spine, 1.34, 0.43, tint)?;
        let mid = foot.lerp(c, 0.5) + Vec3::Y * 2.0;
        boxes.push((
            Place::new(mid.x, mid.y, mid.z),
            Vec3::new(0.9, height * 0.5 + 2.0, 0.9),
        ));

        // Raised flutes twist up the bark. The longer ones turn out into
        // buttress roots, disappearing into the sampled soil on every side.
        for j in 0..18 {
            let a = TAU * j as f32 / 18. + i as f32;
            let ray = |turn: f32| Vec3::new((a + turn).cos(), 0., (a + turn).sin());
            let shade = tint.lerp(rgb(58, 38, 31), (j * 7 % 13) as f32 / 22.);
            let mut seam = Vec::with_capacity(8);
            for (k, p) in spine.iter().enumerate() {
                let t = k as f32 / 5.;
                seam.push(*p + ray(0.44 * t + 0.06 * (a + k as f32).sin()) * (1.21 - 0.9 * t));
            }
            grow(&seam, 0.22, 0.065, shade)?;
            if j % 2 == 0 {
                let root = |r: f32, turn, lift: f32| {
                    let p = foot + ray(turn) * r;
                    Vec3::new(p.x, ground(p) + lift, p.z)
                };
                grow(
                    &[
                        foot + Vec3::Y * 2.8 + ray(0.) * 0.64,
                        root(1.3, 0.04, 0.7),
                        root(2.1, 0.12, 0.22),
                        root(2.84, 0.17, 0.08),
                        root(3.35 + a.cos() * 0.48, 0.14, -0.3),
                    ],
                    0.58,
                    0.05,
                    shade,
                )?;
            }
        }

        // Load-bearing forks fan from the trunk towards the perimeter
        // beams. Split the main fork below the landing like a tree crotch.
        for (x, z) in [
            (-3., 2.),
            (3., 2.),
            (-3., -0.65),
            (3., -0.65),
            (-2.4, -3.15),
            (2.4, -3.15),
            (0., -3.5),
        ] {
            let end = upper_home(i)
                .to_matrix()
                .transform_point3(Vec3::new(x, -0.26, z));
            let dy = (height * 0.68).min(5.3);
            let root = c - Vec3::Y * dy;
            let fork = root.lerp(end, 0.45) + Vec3::Y * 0.42;
            grow(
                &[
                    root,
                    root.lerp(fork, 0.4) - Vec3::Y * 0.32,
                    fork,
                    fork.lerp(end, 0.7) - Vec3::Y * 0.34,
                    end,
                ],
                0.55,
                0.19,
                tint,
            )?;
            grow(
                &[
                    fork,
                    fork.lerp(end, 0.27) + Vec3::Y * 0.32,
                    c.lerp(end, 0.58) - Vec3::Y * 0.1,
                ],
                0.28,
                0.12,
                tint,
            )?;
        }
        canopy::tiers(&mut bark, &mut leaves, c + Vec3::Y * 6.28, i, 9)?;
    }
    bark.set_growth(Growth {
        moss: 0.42,
        lichen: 0.27,
        stains: 0.31,
    })?;
    engine::texgen::layer(engine::texgen::MedievalLayer::Oak).apply_triplanar(&mut bark)?;
    Ok((bark, leaves))
}
