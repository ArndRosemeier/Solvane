//! Timber walks for the Pineward concept views. Local +Z leads into town.
//! The road stays open below the bridge, so surface() describes the upper walk only.
use super::PERCHES;
use crate::dungeon::rope_bridge_parts;
use crate::towns::landmarks::{beam, span};
use engine::prelude::*;
use solvane_areas::dungeon::Bridge;

mod bough;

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
pub(super) const ASCENT: f32 = 7.6;
pub(super) const SKY: f32 = -7.9;
pub(super) const RADIUS: f32 = 4.;

type Boxes = Vec<(Place, Vec3)>;

// Tops of the end boards, shared by the mesh, physics and saved positions.
fn bridges() -> [(Bridge, usize); 4] {
    let [a, b, c, d] = PERCHES;
    let link = |from, to, sag_m| Bridge {
        id: String::new(),
        from,
        to,
        width_m: WIDTH,
        sag_m,
    };
    let climb = |a: Vec3, b: Vec3| link([a.x, a.y, a.z - RADIUS], [b.x, b.y, b.z + RADIUS], 0.65);
    // Chord error at the centre of one collision piece = sag / pieces².
    [
        (link([-INNER, Y, CROSS], [INNER, Y, CROSS], 0.32), 4),
        (climb(a, c), 7),
        (climb(b, d), 7),
        (
            link([c.x + RADIUS, c.y, SKY], [d.x - RADIUS, d.y, SKY], 1.64),
            11,
        ),
    ]
}

fn stairs(i: usize, feet: [f32; 2]) -> [(Vec3, Vec3, f32); 2] {
    let p = PERCHES[i];
    let sign = p.x.signum();
    [
        (
            Vec3::new(sign * X, feet[i], FOOT),
            Vec3::new(sign * X, Y, FRONT),
            STAIR,
        ),
        (
            Vec3::new(sign * (X + HALF), Y, ASCENT),
            Vec3::new(p.x - sign * RADIUS, p.y, ASCENT),
            WIDTH * 0.5,
        ),
    ]
}

/// Along the tread centres or the sagging deck at this point on the map.
fn along(x: f32, z: f32, a: Vec3, b: Vec3, half: f32) -> Option<f32> {
    let delta = Vec2::new(b.x - a.x, b.z - a.z);
    let p = Vec2::new(x - a.x, z - a.z);
    let t = p.dot(delta) / delta.length_squared();
    // At a shared end, the projection can be a few ulps past the join.
    ((-0.00001..=1.00001).contains(&t) && (p - t * delta).length_squared() <= half * half)
        .then_some(t.clamp(0., 1.))
}

pub(super) fn surface(x: f32, z: f32, feet: [f32; 2]) -> Option<f32> {
    let side = x.abs();
    if (INNER..=X + HALF).contains(&side) && (FRONT..=Z + HALF).contains(&z) {
        return Some(Y);
    }
    for (a, b, half) in stairs(usize::from(x > 0.), feet) {
        if let Some(t) = along(x, z, a, b, half) {
            return Some(a.lerp(b, t).y);
        }
    }
    if let Some(deck) = PERCHES.into_iter().find(|&p| bough::contains(p, x, z)) {
        return Some(deck.y);
    }
    bridges().into_iter().find_map(|(b, _)| {
        let t = along(x, z, b.from.into(), b.to.into(), WIDTH * 0.5)?;
        Some(b.deck(t)[1])
    })
}

/// Top-centred plank. Alternate the cut and sun-bleaching, mark the grain
/// with a narrow darker split and pin the ends down with black iron.
fn plank(
    m: &mut Mesh,
    top: Vec3,
    width: f32,
    depth: f32,
    i: usize,
    turned: bool,
) -> EngineResult<()> {
    let xyz = |x, y, z| {
        if turned {
            Vec3::new(z, y, x)
        } else {
            Vec3::new(x, y, z)
        }
    };
    let tint = ((i * 19 + 7) % 29) as u8;
    let color = rgb(113 + tint, 86 + tint, 59 + tint);
    m.add_box(top - Vec3::Y * 0.045, xyz(width, 0.09, depth), color)?;
    let cut = if i % 2 == 0 { 1.0 } else { -1.0 };
    m.add_box(
        top + xyz(cut * width * 0.33, 0.001, depth * 0.26),
        xyz(width * (0.15 + f32::from(tint) * 0.005), 0.003, 0.009),
        rgb(88, 65, 46),
    )?;
    for end in [-1.0, 1.0] {
        m.add_box(
            top + xyz(end * (width * 0.5 - 0.15), 0., 0.),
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

/// A single sloped collider runs through the middle of all the tread tops.
/// The two rough-hewn runners carry the projecting ends of the boards.
fn flight(m: &mut Mesh, boxes: &mut Boxes, a: Vec3, b: Vec3, half: f32) -> EngineResult<()> {
    let turned = a.x != b.x;
    let across = if turned { Vec3::Z } else { Vec3::X };
    let along = if turned { Vec3::X } else { Vec3::Z };
    boxes.push((
        span(a, b, -0.09),
        Vec3::new(half, 0.09, a.distance(b) * 0.5 + 0.01),
    ));
    let steps = 20.max(((b.y - a.y) / 0.22).ceil() as usize);
    let run = (b - a).dot(along).abs() / steps as f32;
    for i in 0..steps {
        let at = a.lerp(b, (i as f32 + 0.5) / steps as f32);
        let spread = 0.07 + (i * 13 % 7) as f32 * 0.012;
        plank(m, at, 2. * half + spread, run - 0.012, i, turned)?;
        if (i * 13 + steps) % 7 < 2 {
            let edge = if i % 2 == 0 { 0.72 } else { -0.72 };
            litter(m, at + across * (edge * half), i)?;
        }
    }
    for dir in [-1., 1.] {
        let shift = across * (dir * half * 0.91) - Vec3::Y * 0.17;
        beam(m, a + shift, b + shift, 0.23, rgb(82, 61, 43))?;
    }
    Ok(())
}

// A beam centre and its two posts. The rooted supports and porch
// geometry share these exact anchors, including the rear living post.
pub(super) fn bents(x: f32) -> [[Vec3; 3]; 2] {
    [-2.64, 2.64].map(|dz| {
        let base = Vec3::new(x, Y - 0.45, Z + dz);
        [base, base - Vec3::X * 2.42, base + Vec3::X * 2.42]
    })
}

pub(super) fn living_post(head: Vec3) -> bool {
    head.z > Z && head.x.abs() > X
}

fn porch(m: &mut Mesh, boxes: &mut Boxes, index: usize, feet: [f32; 2]) -> EngineResult<()> {
    let [(start, end, _), (bottom_step, top_step, half)] = stairs(index, feet);
    let x = start.x;
    let side = x.signum();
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
            plank(m, top, w, spacing - 0.011, i + k * rows, false)?;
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
    for [base, left, right] in bents(x) {
        m.add_box(base, Vec3::new(2.0 * HALF + 0.06, 0.29, 0.25), oak)?;
        for head in [left, right] {
            if !living_post(head) {
                pile(m, boxes, head, bottom, 0.31)?;
            }
            for axis in [
                Vec3::X * (x - head.x).signum(),
                Vec3::Z * (Z - head.z).signum(),
            ] {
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

    flight(m, boxes, start, end, STAIR)?;
    flight(m, boxes, bottom_step, top_step, half)?;
    let inside = Vec3::X * (-side * STAIR);
    let sill = start.lerp(end, 0.5) - Vec3::Y * 0.39;
    m.add_box(sill, Vec3::new(2.0 * STAIR + 0.16, 0.24, 0.21), oak)?;
    for edge in [inside, -inside] {
        pile(m, boxes, sill + edge * 0.91, bottom, 0.21)?;
        // The outside corner of the first tread may overhang falling ground.
        pile(m, boxes, start + edge, start.y - 0.85, 0.15)?;
    }
    let rim = HALF - 0.08;
    let corner = |dx, dz| centre + Vec3::new(side * dx, 0.0, dz);
    for (j, dx) in [-2.64, -2.46, -2.28, 1.94, 2.12, 2.30, 2.60]
        .into_iter()
        .enumerate()
    {
        let tip = corner(dx, -HALF) - Vec3::Y * 0.10;
        bough::ivy(m, tip, -Vec3::Z, j)?;
    }
    // Leaf-shaped joinery ties the pair of porch rails to the carved gables.
    for (j, dx) in [-2.18, 2.18].into_iter().enumerate() {
        let centre = corner(dx, -rim);
        bough::planter(m, centre - Vec3::Y * 0.12, index * 2 + j)?;
        let frame = Mat4::from_translation(centre - Vec3::Z * 0.036);
        for k in -2..=2 {
            let turn = k as f32;
            super::bower::leaf(
                m,
                frame,
                Vec3::Y * 0.42,
                Vec3::new(turn * 0.254, 0.94 - 0.073 * turn.abs(), 0.),
                0.097,
                if k == 0 {
                    rgb(185, 124, 62)
                } else {
                    rgb(127, 79, 46)
                },
            )?;
        }
    }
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
            bottom_step - Vec3::Z * half,
            top_step - Vec3::Z * half,
        ],
    )?;
    rail(
        m,
        boxes,
        &[
            top_step + Vec3::Z * half,
            bottom_step + Vec3::Z * half,
            corner(rim, rim),
            corner(-rim, rim),
            anchor(offset),
        ],
    )?;
    Ok(())
}

/// Local ground heights at (-X, FOOT) and (X, FOOT), in that order.
pub(super) fn walks(feet: [f32; 2]) -> EngineResult<(Mesh, Boxes)> {
    let mut boxes = Vec::new();
    let mut mesh = Mesh::new();
    for (bridge, pieces) in bridges() {
        let (crossing, solids) = rope_bridge_parts(&bridge, pieces)?;
        // The recipe returns local vertices, absolute collision boxes.
        mesh.append_translated(&crossing, Vec3::from_array(bridge.from))?;
        // A little ivy spills over the boards nearest each high landing.
        // Leave the low road crossing and its overhead clearance bare.
        if bridge.from[1] > Y {
            let along = Vec3::from_array(bridge.to) - Vec3::from_array(bridge.from);
            let across = Vec3::Y.cross(along).normalize();
            for out in [across, -across] {
                for t in [0.07, 0.89] {
                    for j in 0..3 {
                        let at = Vec3::from_array(bridge.deck(t + j as f32 * 0.018));
                        let tip = at + out * (bridge.width_m * 0.5 - 0.09) - Vec3::Y * 0.058;
                        bough::ivy(&mut mesh, tip, out, pieces + j)?;
                    }
                }
            }
        }
        boxes.extend(solids);
    }
    for i in 0..2 {
        porch(&mut mesh, &mut boxes, i, feet)?;
    }
    for perch in PERCHES {
        bough::deck(&mut mesh, &mut boxes, perch)?;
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
        let [a, b, _, _] = PERCHES;
        // Walk from the road up to the high crossing, down to the
        // opposite porch and back across the original lower bridge.
        check_walk(
            [-2.11, -3.09],
            &[
                [-X, FOOT],
                [-X, ASCENT],
                [a.x, ASCENT],
                [a.x, SKY],
                [b.x, SKY],
                [b.x, ASCENT],
                [X, ASCENT],
                [X, FOOT],
                [X, ASCENT],
                [3.78, ASCENT],
                [3.78, CROSS],
                [-3.78, CROSS],
                [-3.78, ASCENT],
                [-X, ASCENT],
            ],
        );
    }

    #[test]
    fn both_ground_approaches_support_a_flat_site() {
        check_walk(
            [0., 0.],
            &[
                [-X, FOOT],
                [-X, ASCENT],
                [-3.78, ASCENT],
                [-3.78, CROSS],
                [3.78, CROSS],
                [3.78, ASCENT],
                [X, ASCENT],
                [X, FOOT],
            ],
        );
    }

    #[test]
    fn a_beast_under_the_stairs_and_a_player_beside_them_see_each_other() {
        use crate::space::{cover_hides, eye, TownCover};
        use crate::towns::landmarks::Art;
        let (_, boxes) = walks([0., 0.]).unwrap();
        let cover = TownCover::new(Art::boxes(&boxes).collect());
        let blocks = |p, q| cover.blocks(p, q);
        let mut eyes_hidden = 0;
        // Wherever a wolf pup fits below the flight, up to the porch.
        for i in 0..=26 {
            let z = 1.0 + i as f32 * 0.2;
            // The two piles at mid-flight may hide a beast standing behind one.
            if (z - (FOOT + FRONT) * 0.5).abs() < 0.4 {
                continue;
            }
            let beast = [X, 0., z];
            for side in [-1., 1.] {
                let player = [X + side * (STAIR + 1.4), 0., z];
                assert!(
                    !cover_hides(beast, player, blocks) && !cover_hides(player, beast, blocks),
                    "hidden under the stairs at z={z}"
                );
                eyes_hidden += usize::from(blocks(eye(beast), eye(player)));
            }
        }
        // The railing and treads cut the eye line here: the low line saves it.
        assert!(eyes_hidden > 4, "{eyes_hidden}");
        // A beast up on the porch is still out of sight of one under it.
        assert!(cover_hides([X, Y, Z], [X, 0., Z], blocks));
    }

    fn check_walk(ground: [f32; 2], route: &[[f32; 2]]) {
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
        let mut previous = ground[0];
        for pair in route.windows(2) {
            let from = Vec2::from_array(pair[0]);
            let to = Vec2::from_array(pair[1]);
            let samples = (from.distance(to) / 0.17).ceil() as usize;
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
        assert!(surface(0.0, SKY, ground).unwrap() > 9.0);
        assert!(surface(0.0, SKY + 1.0, ground).is_none());
        assert!(clear(Vec3::new(0.0, 2.4, SKY)));
        for (link, n) in bridges() {
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let at = Vec3::from_array(link.deck(t));
                assert!((surface(at.x, at.z, ground).unwrap() - at.y).abs() < 0.001);
                let axis = if link.from[0] == link.to[0] {
                    Vec3::X
                } else {
                    Vec3::Z
                };
                for dir in [-1., 1.] {
                    // A player's shoulders meet a hand rope on either side.
                    assert!(!clear(at + Vec3::Y * 0.82 + axis * dir * WIDTH * 0.5));
                }
            }
        }
        assert!(surface(0.0, FRONT, ground).is_none());
        for z in 0..30 {
            for x in [-2.0, 0.0, 2.0] {
                assert!(clear(Vec3::new(x, 2.4, z as f32 * 0.5)));
            }
        }
    }
}
