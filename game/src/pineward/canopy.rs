//! The drooping fir fans and ground ferns in calibration/pineward/reference/canopy.
//! Grown once with the town. Lower trees share the rear trestle positions and
//! upper trees share the actual evergreens' axes. No new streamed prototypes.
use super::{bower::rib, walks, SIDES};
use crate::land::quad;
use engine::prelude::*;
use std::f32::consts::TAU;

pub(super) fn ray(a: f32) -> Vec3 {
    Vec3::new(a.sin(), 0., a.cos())
}

// From above a needle spray is a shallow ridge. From below it is a
// dark scalloped silhouette pierced with light between the tips.
pub(super) fn spray(
    m: &mut Mesh,
    a: Vec3,
    tip: Vec3,
    breadth: f32,
    tint: Color,
) -> EngineResult<()> {
    let v = tip - a;
    let across = v.cross(Vec3::Y).normalize() * breadth;
    // Each half is a single plane. Clockwise and anticlockwise quads
    // must meet even if the renderer chooses different diagonals.
    let ridge = Vec3::Y * breadth * 0.27;
    for side in [-1., 1.] {
        let drop = across * side - ridge;
        let points = [a, a + v * 0.36 + drop, a + v * 0.77 + drop * 0.50, tip];
        let normal = v.cross(drop) * -side;
        let hue = if side > 0. {
            tint
        } else {
            tint.lerp(rgb(146, 164, 76), 0.15)
        };
        quad(m, &Mat4::IDENTITY, points, normal, hue)?;
        quad(
            m,
            &Mat4::IDENTITY,
            points,
            -normal,
            hue.lerp(rgb(17, 52, 43), 0.35),
        )?;
    }
    Ok(())
}

// The limbs extend sideways behind the roofs. Sweep the lower ones
// toward the sun and shorten the higher tiers to leave breaks of sky.
pub(super) fn tiers(
    bark: &mut Mesh,
    leaves: &mut Mesh,
    base: Vec3,
    index: usize,
    count: usize,
) -> EngineResult<()> {
    for k in 0..count {
        let seed = k as f32 * 2.4 + index as f32 * 1.71;
        let t = k as f32 / count as f32;
        let along = ray(seed);
        let side = along.cross(Vec3::Y);
        let length = (4.72 + seed.cos() * 0.68) * (1. - 0.68 * t);
        let root = base + Vec3::Y * (t * 3.64);
        let bend = root + along * (length * 0.49) + side * 0.24 - Vec3::Y * 0.28;
        let tip = root + along * length + Vec3::Y * (0.62 * seed.sin());
        rib(
            bark,
            Mat4::IDENTITY,
            &[root, bend, tip],
            0.125,
            0.023,
            rgb(93, 56, 35),
        )?;
        let size = length * 0.27;
        // Pendant tips fan from alternating sides of the limb.
        for j in 0..7 {
            let f = 0.18 + j as f32 * 0.132;
            let at = if f < 0.49 {
                root.lerp(bend, f / 0.49)
            } else {
                bend.lerp(tip, (f - 0.49) / 0.51)
            };
            let sway = (seed * 3. + j as f32 * 4.3).sin();
            let sign = if j % 2 == 0 { 1. } else { -1. };
            let delta = along * (0.79 + 0.18 * sway) + side * (sign * (1.12 - f) * 1.12)
                - Vec3::Y * (0.47 + 0.21 * sway);
            let hue = rgb(33, 79, 64).lerp(rgb(122, 145, 67), 0.24 + 0.17 * sway + 0.16 * t);
            spray(leaves, at, at + delta * size, size * (0.44 - 0.19 * f), hue)?;
            // A second growing tip tucked under the first, turned out into the light.
            if j % 3 != 0 {
                let start = at + delta * size * 0.47;
                let end = at + (delta + side * sign * 0.40 - Vec3::Y * 0.19) * size;
                spray(
                    leaves,
                    start,
                    end,
                    size * 0.21,
                    hue.lerp(rgb(148, 162, 94), 0.18),
                )?;
            }
        }
    }
    Ok(())
}

// Mossy roots at the same piers that hold the porch. The outside rear
// pier continues through the deck. It has a solid bole above the boards.
pub(super) fn porches(
    bark: &mut Mesh,
    leaves: &mut Mesh,
    boxes: &mut Vec<(Place, Vec3)>,
    ground: &impl Fn(Vec3) -> f32,
) -> EngineResult<()> {
    for (i, x) in SIDES.into_iter().enumerate() {
        let side = x.signum();
        for [_, left, right] in walks::bents(x) {
            for head in [left, right] {
                let y = ground(head);
                let foot = head + Vec3::Y * (y - head.y - 0.35);
                let tall = walks::living_post(head);
                let r = if tall { 0.52 } else { 0.24 };
                let tint = rgb(115, 66, 39);
                rib(
                    bark,
                    Mat4::IDENTITY,
                    &[foot, foot.lerp(head, 0.36), head],
                    r * 1.35,
                    r,
                    tint,
                )?;
                for j in 0..5 {
                    let a = j as f32 * TAU / 5. + head.z;
                    let root = |d: f32, turn: f32, h: f32| {
                        let mut p = foot + ray(a + turn) * d;
                        p.y = ground(p) + h;
                        p
                    };
                    let end = root(0.82, 0.28, -0.09);
                    rib(
                        bark,
                        Mat4::IDENTITY,
                        &[
                            head - Vec3::Y * 0.2,
                            foot.lerp(head, 0.4) + ray(a) * r,
                            root(0.46, 0.1, 0.13),
                            end,
                        ],
                        0.13,
                        0.045,
                        rgb(74, 54, 34),
                    )?;
                }
                // Root the knees of the cantilever into the old timbers.
                for (axis, d) in [
                    (Vec3::X, (head.x - x).signum()),
                    (Vec3::Z, (head.z - walks::Z).signum()),
                ] {
                    rib(
                        bark,
                        Mat4::IDENTITY,
                        &[
                            foot.lerp(head, 0.32),
                            head - Vec3::Y * 1.08 - axis * d * 0.31,
                            head - Vec3::Y * 0.30 - axis * d * 1.05,
                            head + Vec3::Y * 0.12 - axis * d * 1.78,
                        ],
                        0.24,
                        0.075,
                        tint,
                    )?;
                }
                if tall {
                    let base = head + Vec3::Y * (6.35 + i as f32 * 0.68);
                    let middle = head.lerp(base, 0.5);
                    let tip = base + Vec3::Y * 3.64;
                    rib(
                        bark,
                        Mat4::IDENTITY,
                        &[head, middle, base, tip],
                        r,
                        0.072,
                        tint,
                    )?;
                    let height = tip.y - foot.y;
                    boxes.push((
                        Place::new(head.x, foot.y + height * 0.5, head.z),
                        Vec3::new(r, height * 0.5, r),
                    ));
                    tiers(bark, leaves, base, i + 4, 13)?;
                }
            }
        }

        // Two separate banks leave the carriageway and the stairs bare.
        for k in 0..16 {
            let angle = k as f32 * 1.78 + side;
            let mut at = Vec3::new(
                side * if k % 3 == 0 {
                    8.86 + angle.sin() * 0.32
                } else {
                    3.98 + angle.cos() * 0.39
                },
                0.,
                -3.1 + k as f32 * 0.85 + 0.32 * angle.sin(),
            );
            at.y = ground(at) - 0.055;
            let size = 0.48 + 0.15 * angle.sin();
            for j in 0..6 {
                let dir = ray(angle + j as f32 * 2.4);
                let across = dir.cross(Vec3::Y);
                let reach = size * (1. - 0.056 * j as f32);
                let hue = rgb(71, 108, 43)
                    .lerp(rgb(180, 172, 73), 0.28 + 0.18 * (angle + j as f32).cos());
                let arc = |t: f32| at + dir * (t * reach) + Vec3::Y * size * t * (1.98 - 1.42 * t);
                spray(leaves, at, arc(0.55), 0.092 * size, hue)?;
                spray(leaves, arc(0.50), arc(1.), 0.12 * size, hue)?;
                // Split leaves at the crest of each arch.
                for sign in [-1., 1.] {
                    let end = arc(0.8) + across * sign * size * 0.27;
                    spray(leaves, arc(0.48), end, 0.068 * size, hue)?;
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn living_firs_share_the_trestles_and_leave_the_lane_open() {
        let ground = |p: Vec3| 0.04 * p.z - 0.06 * p.x;
        let mut bark = Mesh::new();
        let mut leaves = Mesh::new();
        let mut boxes = Vec::new();
        porches(&mut bark, &mut leaves, &mut boxes, &ground).unwrap();
        assert_eq!(boxes.len(), SIDES.len());
        for (x, (place, half)) in SIDES.into_iter().zip(boxes) {
            let at = place.position;
            let mut firs = walks::bents(x)
                .into_iter()
                .flat_map(|[_, l, r]| [l, r])
                .filter(|&p| walks::living_post(p));
            let head = firs.next().unwrap();
            assert!(firs.next().is_none());
            assert_eq!((at.x, at.z), (head.x, head.z));
            assert!(at.y - half.y < ground(at) && at.y + half.y > walks::Y + 2.);
            assert!(at.x.abs() - half.x > walks::X + 1.5);
            assert!(at.z - half.z > walks::ASCENT + 1.4);
        }
        // Both sides of the lower crowns and verge in a single batch.
        assert!((3000..4600).contains(&leaves.face_count()));
        let porch = include_str!("walks.rs");
        assert!(porch.contains("in bents(x)") && porch.contains("if !living_post(head)"));
    }
}
