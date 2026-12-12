//! Timber walks for the Pineward concept views. Local +Z leads into town.
//! The road stays open below the bridge, so surface() describes the upper walk only.
use crate::dungeon::{add_turned_box, rope_bridge};
use engine::prelude::*;
use solvane_areas::dungeon::Bridge;

pub(super) const X: f32 = 6.5;
pub(super) const Z: f32 = 10.0;
pub(super) const Y: f32 = 3.6;
const HALF: f32 = 3.35;
const FRONT: f32 = Z - HALF;
const INNER: f32 = X - HALF;
pub(super) const FOOT: f32 = -1.0;
const STAIR: f32 = 1.1; // half width
const CROSS: f32 = 12.05;
const WIDTH: f32 = 1.8;

type Boxes = Vec<(Place, Vec3)>;

fn crossing() -> Bridge {
    Bridge {
        id: String::new(),
        from: [-INNER, Y, CROSS],
        to: [INNER, Y, CROSS],
        width_m: WIDTH,
        sag_m: 0.32,
    }
}

/// Follow a smooth incline through the tread centres, so the walker and camera
/// needn't pop up at each riser. Both rails and the collision ramp use this line.
fn rise(x: f32, z: f32, feet: [f32; 2]) -> f32 {
    // Measure both ends independently on the hillside. Both stairs must
    // still arrive at exactly Y, even when the grove is lifted for headroom.
    let ground = feet[usize::from(x > 0.0)];
    ground + (Y - ground) * ((z - FOOT) / (FRONT - FOOT))
}

pub(super) fn surface(x: f32, z: f32, feet: [f32; 2]) -> Option<f32> {
    let side = x.abs();
    if (INNER..=X + HALF).contains(&side) && (FRONT..=Z + HALF).contains(&z) {
        Some(Y)
    } else if (side - X).abs() <= STAIR && (FOOT..=FRONT).contains(&z) {
        Some(rise(x, z, feet))
    } else if side <= INNER && (z - CROSS).abs() <= WIDTH * 0.5 {
        Some(crossing().deck((x + INNER) / (2.0 * INNER))[1])
    } else {
        None
    }
}

// One frame for all cross beams, stringers, rail spans and inclined colliders.
// a and b are on the centreline. Lift is measured normal to the span.
fn span(a: Vec3, b: Vec3, lift: f32) -> Place {
    let d = b - a;
    let mut p = Place::default()
        .with_yaw_deg(d.x.atan2(d.z).to_degrees())
        .with_pitch_deg(-d.y.atan2(d.x.hypot(d.z)).to_degrees());
    p.position = (a + b) * 0.5 + p.to_matrix().transform_vector3(Vec3::Y * lift);
    p
}

fn beam(m: &mut Mesh, a: Vec3, b: Vec3, size: f32, color: Color) -> EngineResult<()> {
    let frame = span(a, b, 0.0);
    let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| frame.to_matrix().transform_vector3(v));
    let half = Vec3::new(size, size, a.distance(b) + 0.015) * 0.5;
    add_turned_box(m, frame.position, axes, half, color)
}

/// Top-centred plank. Alternate the cut and sun-bleaching, mark the grain
/// with a narrow darker split and pin the ends down with black iron.
fn plank(m: &mut Mesh, top: Vec3, width: f32, depth: f32, i: usize) -> EngineResult<()> {
    let tint = ((i * 19 + 7) % 29) as u8;
    let color = rgb(113 + tint, 86 + tint, 59 + tint);
    m.add_box(top - Vec3::Y * 0.045, Vec3::new(width, 0.09, depth), color)?;
    let cut = if i % 2 == 0 { 1.0 } else { -1.0 };
    m.add_box(
        top + Vec3::new(cut * width * 0.33, 0.001, depth * 0.26),
        Vec3::new(width * (0.15 + f32::from(tint) * 0.005), 0.003, 0.009),
        rgb(88, 65, 46),
    )?;
    for end in [-1.0, 1.0] {
        m.add_box(
            top + Vec3::X * (end * (width * 0.5 - 0.15)),
            Vec3::new(0.026, 0.009, 0.026),
            rgb(58, 49, 40),
        )?;
    }
    Ok(())
}

/// Follow one unbroken edge from the foot of the stairs to the bridge.
/// Each span owns its first post, the bridge supplies the final anchor.
fn rail(m: &mut Mesh, boxes: &mut Boxes, line: &[Vec3]) -> EngineResult<()> {
    let rope = rgb(171, 138, 91);
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let len = a.distance(b);
        let steps = a.y != b.y;
        let mut wall = span(a, b, 0.0);
        wall.position.y += 0.51;
        boxes.push((wall, Vec3::new(0.065, 0.52, len * 0.5)));
        let n = (len / 2.3).ceil() as usize;
        for i in 0..n {
            let at = a.lerp(b, i as f32 / n as f32);
            let end = a.lerp(b, (i + 1) as f32 / n as f32);
            m.add_box(
                at + Vec3::Y * 0.45,
                Vec3::new(0.14, 1.34, 0.14),
                rgb(90, 68, 47),
            )?;
            for h in [0.87, 0.91, 0.95] {
                m.add_box(at + Vec3::Y * h, Vec3::new(0.168, 0.028, 0.168), rope)?;
            }
            if steps {
                // Three short runs show the hand line dipping between posts.
                let tie = |t: f32| at.lerp(end, t) + Vec3::Y * (0.92 - 0.28 * t * (1.0 - t));
                for j in 0..3 {
                    beam(
                        m,
                        tie(j as f32 / 3.0),
                        tie((j + 1) as f32 / 3.0),
                        0.045,
                        rope,
                    )?;
                }
            } else {
                for (h, size) in [(0.42, 0.066), (0.94, 0.108)] {
                    beam(
                        m,
                        at + Vec3::Y * h,
                        end + Vec3::Y * h,
                        size,
                        rgb(104, 79, 54),
                    )?;
                }
            }
        }
    }
    Ok(())
}

/// Wind catches fallen leaves against the stringers, away from the worn path.
fn litter(m: &mut Mesh, top: Vec3, seed: usize) -> EngineResult<()> {
    let colors = [rgb(161, 121, 51), rgb(184, 146, 75), rgb(114, 118, 54)];
    for (j, color) in colors.into_iter().enumerate() {
        let (s, c) = (seed as f32 * 0.72 + j as f32 * 2.1).sin_cos();
        let tip = Vec3::new(c, 0.12, s) * 0.068;
        let rib = Vec3::new(s, 0.38, -c) * 0.032;
        let centre = top + Vec3::new((j as f32 - 1.0) * 0.10, 0.017, 0.03 * c);
        let mut ids = Vec::with_capacity(4);
        for offset in [-tip, -rib, tip, rib] {
            let id = m.add_point(centre + offset)?;
            m.set_point_color(id, color)?;
            ids.push(id);
        }
        m.add_quad(ids[0], ids[1], ids[2], ids[3])?;
    }
    Ok(())
}

/// A timber pile carries a sill, with an iron collar below the joint.
fn pile(m: &mut Mesh, boxes: &mut Boxes, head: Vec3, bottom: f32, width: f32) -> EngineResult<()> {
    let base = Vec3::new(head.x, bottom, head.z);
    let half = Vec3::new(width, head.y - bottom, width) * 0.5;
    let mid = head.lerp(base, 0.5);
    m.add_box(mid, half * 2.0, rgb(82, 61, 43))?;
    m.add_box(
        head - Vec3::Y * 0.27,
        Vec3::new(width + 0.035, 0.085, width + 0.035),
        rgb(62, 54, 46),
    )?;
    boxes.push((Place::new(mid.x, mid.y, mid.z), half));
    Ok(())
}

fn porch(m: &mut Mesh, boxes: &mut Boxes, side: f32, feet: [f32; 2]) -> EngineResult<()> {
    let x = X * side;
    let start = Vec3::new(x, rise(x, FOOT, feet), FOOT);
    let end = Vec3::new(x, Y, FRONT);
    let bottom = feet[0].min(feet[1]) - 1.5;
    let centre = Vec3::new(x, Y, Z);
    let oak = rgb(82, 61, 43);
    boxes.push((Place::new(x, Y - 0.1, Z), Vec3::new(HALF, 0.1, HALF)));
    // Two runs of boards meet above the centre joist.
    let rows = 24;
    let spacing = 2.0 * HALF / rows as f32;
    for i in 0..rows {
        let z = FRONT + spacing * (i as f32 + 0.5);
        for k in 0..2 {
            let dir = 2.0 * k as f32 - 1.0;
            let w = HALF + 0.009 * ((i * 3 + k) % 5) as f32;
            let top = Vec3::new(x + dir * (w * 0.5 + 0.005), Y, z);
            plank(m, top, w, spacing - 0.011, i + k * rows)?;
        }
    }
    for dx in [-HALF + 0.13, 0.0, HALF - 0.13] {
        m.add_box(
            centre + Vec3::new(dx, -0.2, 0.0),
            Vec3::new(0.22, 0.23, 2.0 * HALF + 0.06),
            oak,
        )?;
    }
    // Braced bents carry the cantilevered joists. Sink the piles into the slope.
    for dz in [-2.64, 2.64] {
        let base = centre + Vec3::new(0.0, -0.45, dz);
        m.add_box(base, Vec3::new(2.0 * HALF + 0.06, 0.29, 0.25), oak)?;
        for dir in [-1.0, 1.0] {
            let head = base + Vec3::X * (dir * 2.42);
            pile(m, boxes, head, bottom, 0.31)?;
            for axis in [-Vec3::X * dir, -Vec3::Z * dz.signum()] {
                beam(
                    m,
                    head - Vec3::Y * 1.25,
                    head + axis * 1.2,
                    0.17,
                    rgb(98, 72, 48),
                )?;
            }
        }
    }

    boxes.push((
        span(start, end, -0.09),
        Vec3::new(STAIR, 0.09, start.distance(end) * 0.5 + 0.01),
    ));
    // Keep the rise below 22 cm even on the downhill side of the road.
    let steps = 20.max(((Y - start.y) / 0.22).ceil() as usize);
    let run = (FRONT - FOOT) / steps as f32;
    for i in 0..steps {
        let z = FOOT + (i as f32 + 0.5) * run;
        let top = Vec3::new(x, rise(x, z, feet), z);
        plank(m, top, 2.0 * STAIR + 0.08, run - 0.012, i)?;
        if (i * 13 + steps) % 7 < 2 {
            let along = if i % 2 == 0 { side } else { -side };
            litter(m, top + Vec3::X * (along * 0.78), i)?;
        }
    }
    let inside = Vec3::X * (-side * STAIR);
    let sill = start.lerp(end, 0.5) - Vec3::Y * 0.39;
    m.add_box(sill, Vec3::new(2.0 * STAIR + 0.16, 0.24, 0.21), oak)?;
    for edge in [inside, -inside] {
        let shift = edge * 0.91 - Vec3::Y * 0.17;
        beam(m, start + shift, end + shift, 0.23, oak)?;
        pile(m, boxes, sill + edge * 0.91, bottom, 0.21)?;
        // The outside corner of the first tread may overhang falling ground.
        pile(m, boxes, start + edge, start.y - 0.85, 0.15)?;
    }
    let rim = HALF - 0.08;
    let corner = |dx, dz| centre + Vec3::new(side * dx, 0.0, dz);
    let anchor = |dz| Vec3::new(side * (INNER + 0.15), Y, CROSS + dz);
    let offset = WIDTH * 0.5 + 0.12;
    rail(
        m,
        boxes,
        &[
            start + inside,
            end + inside,
            corner(-rim, -rim),
            anchor(-offset),
        ],
    )?;
    rail(
        m,
        boxes,
        &[
            start - inside,
            end - inside,
            corner(rim, -rim),
            corner(rim, rim),
            corner(-rim, rim),
            anchor(offset),
        ],
    )?;
    Ok(())
}

/// Local ground heights at (-X, FOOT) and (X, FOOT), in that order.
pub(super) fn walks(feet: [f32; 2]) -> EngineResult<(Mesh, Boxes)> {
    let bridge = crossing();
    let (crossing, mut boxes) = rope_bridge(&bridge)?;
    let mut mesh = Mesh::new();
    // The dungeon recipe already places collision in the bridge's world,
    // but returns its vertices relative to the first anchor.
    mesh.append_translated(&crossing, Vec3::from_array(bridge.from))?;
    for side in [-1.0, 1.0] {
        porch(&mut mesh, &mut boxes, side, feet)?;
    }
    mesh.set_surface_material(SurfaceMaterial {
        roughness: 0.9,
        ..SurfaceMaterial::DEFAULT
    });
    Ok((mesh, boxes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stair_to_stair_walk_matches_collision_and_leaves_the_road_open() {
        check_walk([0.0, 0.0]);
        check_walk([-2.11, -3.09]);
    }

    fn check_walk(ground: [f32; 2]) {
        let (_, boxes) = walks(ground).unwrap();
        for (x, y) in [(-X, ground[0]), (X, ground[1])] {
            assert_eq!(surface(x, FOOT, ground), Some(y));
            assert_eq!(surface(x, FRONT, ground), Some(Y));
            assert!(
                (Y - y) / (FRONT - FOOT) < 1.0,
                "exceeds the walker's 45° limit"
            );
        }
        let local: Vec<_> = boxes
            .iter()
            .map(|(p, half)| (p.to_matrix().inverse(), *half))
            .collect();
        let clear = |at: Vec3| {
            local
                .iter()
                .all(|(inv, half)| (inv.transform_point3(at).abs() - *half).max_element() > 0.35)
        };
        // Both porches, around the inside walls of both cabins, over the sag.
        let route = [
            [-X, FOOT],
            [-X, 7.5],
            [-3.78, 7.5],
            [-3.78, CROSS],
            [3.78, CROSS],
            [3.78, 7.5],
            [X, 7.5],
            [X, FOOT],
        ];
        let mut previous = ground[0];
        for pair in route.windows(2) {
            let from = Vec2::from_array(pair[0]);
            let to = Vec2::from_array(pair[1]);
            let samples = (from.distance(to) / 0.08).ceil() as usize;
            for k in 0..=samples {
                let p = from.lerp(to, k as f32 / samples as f32);
                let height = surface(p.x, p.y, ground).expect("continuous floor");
                assert!((height - previous).abs() < 0.35, "step at {p:?}");
                previous = height;
                let feet = Vec3::new(p.x, height, p.y);
                assert!(
                    local.iter().any(|(inv, half)| {
                        let pos = inv.transform_point3(feet);
                        pos.x.abs() <= half.x + 0.001
                            && pos.z.abs() <= half.z + 0.001
                            && (pos.y - half.y).abs() < 0.04
                    }),
                    "unsupported at {feet:?}"
                );
                assert!(clear(feet + Vec3::Y * 0.75), "rail blocks {feet:?}");
            }
        }
        assert!(surface(0.0, CROSS, ground).unwrap() > 3.0);
        assert!(surface(0.0, FRONT, ground).is_none());
        for z in 0..30 {
            for x in [-2.0, 0.0, 2.0] {
                assert!(clear(Vec3::new(x, 2.4, z as f32 * 0.5)));
            }
        }
    }
}
