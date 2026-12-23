//! The upper dwellings. See the Pineward bough and forest concepts.
//! Coordinates in deck metres, door towards -Z, pine behind the workbench.

use super::cottage::{block, glow, herb_box, lamp, sill, timber, Cottage};
use super::Style;
use crate::land::{add_cylinder, quad};
use engine::prelude::*;
use engine::rng::SplitMix64;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

mod roof;

const HALF: f32 = 2.12;
const DEPTH: f32 = 1.18;
const WALL: f32 = 2.58;
const JAMB: f32 = 0.98;
const HEAD: f32 = 2.38;

// A tapered limb. Carry one axis along the path so even a curling branch
// has continuous grain. Neighbouring segments share rings and normals.
pub(super) fn rib(
    m: &mut Mesh,
    frame: Mat4,
    path: &[Vec3],
    root: f32,
    end: f32,
    hue: Color,
) -> EngineResult<()> {
    const SIDES: usize = 7;
    let last = path.len() - 1;
    let mut previous = Vec::with_capacity(SIDES);
    let mut ring = Vec::with_capacity(SIDES);
    let mut u = Vec3::Z;
    for (i, p) in path.iter().enumerate() {
        let t = i as f32 / last as f32;
        let dir = (path[(i + 1).min(last)] - path[i.saturating_sub(1)]).normalize();
        u = (u - dir * u.dot(dir))
            .try_normalize()
            .unwrap_or_else(|| dir.any_orthonormal_vector());
        let v = dir.cross(u);
        let radius = root + (end - root) * t;
        ring.clear();
        for j in 0..SIDES {
            let (s, c) = (j as f32 * TAU / SIDES as f32).sin_cos();
            let normal = u * c + v * s;
            let at = frame.transform_point3(*p + normal * radius);
            let id = m.add_point(at)?;
            m.set_point_normal(id, frame.transform_vector3(normal))?;
            let streak = if j % 3 == 0 { 0.19 } else { 0.03 };
            m.set_point_color(id, hue.lerp(rgb(49, 31, 20), streak))?;
            ring.push(id);
        }
        if i == 0 || i == last {
            for j in 1..SIDES - 1 {
                if i == 0 {
                    m.add_triangle(ring[0], ring[j + 1], ring[j])?;
                } else {
                    m.add_triangle(ring[0], ring[j], ring[j + 1])?;
                }
            }
        }
        if i > 0 {
            for j in 0..SIDES {
                let k = (j + 1) % SIDES;
                m.add_quad(previous[j], previous[k], ring[k], ring[j])?;
            }
        }
        std::mem::swap(&mut previous, &mut ring);
    }
    Ok(())
}

// A wall's outside plane is local Z=0. Each jamb has its own timber and
// collider, with nothing across the threshold except the high lintel.
fn wall(
    h: &mut Cottage,
    frame: Mat4,
    centre: f32,
    width: f32,
    style: Option<Style>,
    rng: &mut SplitMix64,
) -> EngineResult<()> {
    timber(
        &mut h.lining,
        &mut h.solids,
        frame,
        [centre, WALL / 2., 0.07],
        [width, WALL, 0.14],
        rgb(229, 219, 207),
    )?;
    let count = (width / 0.18).round() as usize;
    let x = |i: usize| centre + width * (i as f32 / count as f32 - 0.5);
    for i in 0..count {
        let z = -rng.range(0.026, 0.056);
        let warp = rng.range(-0.027, 0.027);
        let (shade, light) = match style {
            Some(Style::Crystal) => (rgb(160, 185, 190), rgb(247, 241, 220)),
            Some(Style::Arbor) => (rgb(88, 52, 33), rgb(178, 114, 55)),
            None => (rgb(72, 40, 29), rgb(159, 92, 55)),
        };
        let tone = shade.lerp(light, rng.range(0.16, 0.84));
        let p = |x, t| Vec3::new(x + warp * t, WALL * t, z + 0.013 * t);
        quad(
            &mut h.mesh,
            &frame,
            [p(x(i), 0.), p(x(i + 1), 0.), p(x(i + 1), 1.), p(x(i), 1.)],
            -Vec3::Z,
            tone,
        )?;
        let seam = x(i) + rng.range(0.035, 0.116);
        let line = |x, t| p(x, t) - Vec3::Z * 0.004;
        quad(
            &mut h.mesh,
            &frame,
            [
                line(seam, 0.),
                line(seam + 0.018, 0.37),
                line(seam - 0.014, 0.97),
                line(seam - 0.006, 0.41),
            ],
            -Vec3::Z,
            tone.lerp(rgb(39, 24, 17), 0.55),
        )?;
    }
    for y in [0.14, WALL - 0.08] {
        let a = centre - width / 2.;
        let b = centre + width / 2.;
        rib(
            &mut h.mesh,
            frame,
            &[
                Vec3::new(a, y, -0.05),
                Vec3::new(centre, y + 0.034, -0.064),
                Vec3::new(b, y, -0.05),
            ],
            0.085,
            0.076,
            rgb(110, 69, 41),
        )?;
    }
    Ok(())
}

// The lancet has two faces. Warm lamplight is visible from outside at
// dusk, cool daylight from the bed or workbench in the morning.
fn lancet(room: &mut Mesh, pane: &mut Mesh, frame: Mat4, inside: bool) -> EngineResult<()> {
    let edge = rgb(65, 39, 26);
    let wood = rgb(148, 95, 52);
    let light = if inside {
        rgb(122, 163, 178)
    } else {
        rgb(255, 172, 78)
    };
    let point = |i: usize| {
        let a = PI * i as f32 / 8.;
        Vec3::new(-a.cos() * 0.335, 0.33 + a.sin() * 0.302, -0.088)
    };
    let foot = |x| Vec3::new(x, -0.44, -0.088);
    let mut arch = vec![foot(-0.335)];
    for i in 0..8 {
        let a = point(i);
        let b = point(i + 1);
        quad(pane, &frame, [foot(a.x), foot(b.x), b, a], -Vec3::Z, light)?;
        arch.push(a);
    }
    arch.extend([point(8), foot(0.335)]);
    rib(room, frame, &arch, 0.058, 0.058, wood)?;
    block(room, frame, [0., -0.46, -0.097], [0.84, 0.093, 0.22], wood)?;
    block(room, frame, [0., 0.085, -0.114], [0.042, 1.05, 0.045], edge)?;
    block(room, frame, [0., 0.02, -0.114], [0.72, 0.039, 0.044], edge)?;
    for s in [-1., 1.] {
        rib(
            room,
            frame,
            &[
                Vec3::new(0., 0.14, -0.106),
                Vec3::new(s * 0.105, 0.32, -0.106),
                Vec3::new(s * 0.28, 0.5, -0.106),
            ],
            0.022,
            0.014,
            edge,
        )?;
    }
    Ok(())
}

fn window(room: &mut Mesh, glass: &mut Mesh, day: &mut Mesh, frame: Mat4) -> EngineResult<()> {
    lancet(room, glass, frame, false)?;
    lancet(
        room,
        day,
        frame * Mat4::from_translation(Vec3::Z * 0.14) * Mat4::from_rotation_y(PI),
        true,
    )
}

// Raised inlay: two sloping planes catch the light either side of the vein.
pub(super) fn leaf(
    m: &mut Mesh,
    frame: Mat4,
    root: Vec3,
    tip: Vec3,
    width: f32,
    color: Color,
) -> EngineResult<()> {
    let mid = root.lerp(tip, 0.54);
    let dir = (tip - root).normalize();
    let across = Vec3::Z.cross(dir) * width;
    for s in [-1., 1.] {
        let p = mid + s * across;
        quad(
            m,
            &frame,
            [p, tip, mid - Vec3::Z * 0.043, root],
            -Vec3::Z + s * across.normalize() * 0.6,
            if s > 0. {
                color
            } else {
                color.lerp(rgb(61, 42, 19), 0.28)
            },
        )?;
    }
    Ok(())
}

fn doorway(h: &mut Cottage, frame: Mat4, style: Option<Style>) -> EngineResult<()> {
    let warm = if style == Some(Style::Crystal) {
        rgb(222, 225, 214)
    } else {
        rgb(153, 101, 57)
    };
    timber(
        &mut h.lining,
        &mut h.solids,
        frame,
        [0., (WALL + HEAD) * 0.5, 0.07],
        [2. * JAMB, WALL - HEAD, 0.14],
        rgb(204, 182, 154),
    )?;
    // The jamb forks into the arch, the lintel and the first eave brace.
    for s in [-1., 1.] {
        let p = |x: f32, y, z| Vec3::new(x * s, y, z);
        rib(
            &mut h.mesh,
            frame,
            &[
                p(1.05, 0., 0.),
                p(0.985, 0.75, -0.06),
                p(1.01, 1.5, -0.04),
                p(1.01, 1.99, -0.06),
                p(0.95, 2.18, -0.07),
                p(0.83, 2.31, -0.085),
                p(0.56, 2.41, -0.106),
                p(0., 2.47, -0.11),
            ],
            0.122,
            0.085,
            warm,
        )?;
        rib(
            &mut h.mesh,
            frame,
            &[
                p(1.02, 1.94, -0.047),
                p(1.12, 2.28, -0.125),
                p(1.36, 2.53, -0.3),
                p(1.65, 2.66, -0.55),
                p(1.84, 3.21, -0.65),
            ],
            0.086,
            0.055,
            rgb(111, 65, 41),
        )?;
        rib(
            &mut h.mesh,
            frame,
            &[
                p(0., 2.63, -0.12),
                p(0.48, 2.6, -0.12),
                p(1.39, 2.46, -0.105),
                p(2.07, 2.26, -0.08),
            ],
            0.114,
            0.064,
            warm,
        )?;
    }
    let root = Vec3::new(0., 2.68, -0.18);
    for i in -2..=2 {
        let (s, c) = (i as f32 * 0.5).sin_cos();
        leaf(
            &mut h.room,
            frame,
            root,
            root + Vec3::new(s, c, 0.) * (0.62 - 0.14 * s.abs()),
            0.08,
            rgb(209, 161, 79),
        )?;
    }
    Ok(())
}

// A different trade on each workbench. Keep the resident's place on
// the right and the aisle between bed and resident entirely clear.
fn furnish(h: &mut Cottage, seed: u32, cloth: Color) -> EngineResult<()> {
    let frame = Mat4::IDENTITY;
    let pine = rgb(235, 219, 193);
    let parchment = rgb(215, 187, 129);
    let dark = rgb(68, 44, 31);
    let gold = rgb(185, 138, 63);
    let m = &mut h.furniture;
    m.add_box([0., 0.016, -0.20], [1.44, 0.023, 1.67], cloth)?;
    let carpet =
        Mat4::from_translation(Vec3::new(0., 0.031, -0.19)) * Mat4::from_rotation_x(FRAC_PI_2);
    for s in [-1., 1.] {
        for d in [0.575, 0.64] {
            m.add_box([s * d, 0.032, -0.20], [0.021, 0.007, 1.65], parchment)?;
        }
        for i in 0..3 {
            let y = -0.5 + i as f32 * 0.29;
            leaf(
                m,
                carpet,
                Vec3::Y * y,
                Vec3::new(s * 0.38, y + 0.38, 0.),
                0.07,
                gold,
            )?;
        }
    }
    // A built-in cedar bunk with a rolled quilt and a turned footboard.
    timber(
        &mut h.lining,
        &mut h.solids,
        frame,
        [-1.53, 0.205, -0.15],
        [0.81, 0.41, 1.68],
        pine,
    )?;
    m.add_box([-1.53, 0.46, -0.15], [0.78, 0.14, 1.64], parchment)?;
    m.add_box([-1.53, 0.552, -0.36], [0.804, 0.072, 1.21], cloth)?;
    for z in [-0.73, -0.68, 0.057] {
        m.add_box([-1.53, 0.589, z], [0.79, 0.012, 0.023], gold)?;
    }
    m.append_translated(
        &Mesh::cylinder([-1.53, 0.651, 0.44], Vec3::X, 0.127, 0.72, 10, parchment)?,
        Vec3::ZERO,
    )?;
    // A low sideboard against the trunk, and pegged cupboards beneath.
    timber(
        &mut h.lining,
        &mut h.solids,
        frame,
        [0.19, 0.36, 0.84],
        [2.58, 0.72, 0.39],
        pine,
    )?;
    m.add_box([0.19, 0.741, 0.84], [2.65, 0.064, 0.42], rgb(148, 90, 54))?;
    for i in 0..5 {
        let x = -0.825 + i as f32 * 0.51;
        m.add_box([x, 0.366, 0.637], [0.465, 0.568, 0.022], dark)?;
        m.add_box([x, 0.363, 0.622], [0.423, 0.527, 0.019], cloth)?;
        m.add_box([x, 0.517, 0.597], [0.055, 0.057, 0.039], gold)?;
    }
    let top = 0.773;
    if seed % 2 == 0 {
        // A map copied in sections, weights on two corners.
        m.add_box([0.14, top + 0.008, 0.84], [0.83, 0.013, 0.34], parchment)?;
        for s in [-1., 1.] {
            m.append_translated(
                &Mesh::cylinder(
                    [0.14 + s * 0.37, top + 0.057, 0.84],
                    Vec3::Z,
                    0.052,
                    0.35,
                    8,
                    parchment,
                )?,
                Vec3::ZERO,
            )?;
        }
        rib(
            m,
            frame,
            &[
                Vec3::new(-0.2, 0.795, 0.89),
                Vec3::new(0.06, 0.795, 0.75),
                Vec3::new(0.18, 0.795, 0.84),
                Vec3::new(0.42, 0.795, 0.76),
            ],
            0.009,
            0.006,
            cloth,
        )?;
    } else {
        // Folded lengths of cloth, each with a dyed selvedge.
        for (i, color) in [cloth, parchment, rgb(135, 53, 35)].into_iter().enumerate() {
            let y = top + 0.046 + i as f32 * 0.092;
            m.add_box(
                [0.15, y, 0.84],
                [0.62 - i as f32 * 0.04, 0.092, 0.35],
                color,
            )?;
            m.add_box(
                [0.15, y, 0.661],
                [0.57 - i as f32 * 0.04, 0.018, 0.012],
                gold,
            )?;
        }
    }
    for (i, x) in [-0.87, -0.64, -0.43, 0.79, 1.02, 1.23]
        .into_iter()
        .enumerate()
    {
        let r = 0.15 + 0.018 * (i % 3) as f32;
        let y = if seed % 4 < 2 { r * 1.35 } else { r * 0.74 };
        let glaze = [cloth, rgb(153, 81, 44), rgb(57, 106, 82)][i % 3];
        let at = Mat4::from_translation(Vec3::new(x, top, 0.84));
        for (dy, diameter, height, color) in [
            (0., r, y, glaze),
            (y - 0.052, r + 0.008, 0.016, gold),
            (y, r * 0.64, 0.053, dark),
        ] {
            add_cylinder(
                m,
                &(at * Mat4::from_translation(Vec3::Y * dy)),
                Vec3::new(diameter, height, diameter),
                color,
            )?;
        }
        if i == 0 || i == 5 {
            for j in -2..=2 {
                let (s, c) = (j as f32 * 0.48).sin_cos();
                let base = Vec3::new(x, top + y + 0.039, 0.84);
                leaf(
                    m,
                    frame,
                    base,
                    base + Vec3::new(s, c, 0.) * (0.39 - 0.10 * s.abs()),
                    0.044,
                    rgb(91, 130, 56),
                )?;
            }
        }
    }
    Ok(())
}

pub(super) fn bower(seed: u32, style: Option<Style>) -> EngineResult<Cottage> {
    let front = Mat4::from_translation(-Vec3::Z * DEPTH);
    let mut h = Cottage {
        door: sill(front, JAMB, HEAD),
        mesh: Mesh::new(),
        room: Mesh::new(),
        furniture: Mesh::new(),
        space: Room::new(Vec3::Y * WALL * 0.5, Vec3::new(HALF, WALL * 0.5, DEPTH)).walled(),
        lining: Mesh::new(),
        solids: Vec::with_capacity(9),
        lamps: [Vec3::ZERO; 2],
    };
    let mut glass = Mesh::new();
    let mut day = Mesh::new();
    let mut rng = SplitMix64::new(u64::from(seed));
    let cloth = [
        rgb(43, 83, 70),
        rgb(95, 50, 73),
        rgb(49, 83, 111),
        rgb(140, 72, 48),
    ][(seed % 4) as usize];
    let back = Mat4::from_translation(Vec3::Z * DEPTH) * Mat4::from_rotation_y(PI);
    // Above the flat loft the gables and flared eaves are decorative.
    timber(
        &mut h.lining,
        &mut h.solids,
        Mat4::IDENTITY,
        [0., WALL - 0.033, 0.],
        [2. * HALF, 0.103, 2. * DEPTH],
        rgb(208, 196, 175),
    )?;
    wall(&mut h, back, 0., HALF * 2., style, &mut rng)?;
    doorway(&mut h, front, style)?;
    for s in [-1., 1.] {
        let middle = (HALF + JAMB) * 0.5;
        wall(&mut h, front, s * middle, HALF - JAMB, style, &mut rng)?;
        let side =
            Mat4::from_translation(Vec3::X * (HALF * s)) * Mat4::from_rotation_y(-s * FRAC_PI_2);
        wall(&mut h, side, 0., DEPTH * 2., style, &mut rng)?;
        for (face, x) in [(front, s * middle), (side, 0.), (back, s * 1.25)] {
            window(
                &mut h.room,
                &mut glass,
                &mut day,
                face * Mat4::from_translation(Vec3::new(x, 1.49, 0.)),
            )?;
        }
        herb_box(
            &mut h.room,
            front * Mat4::from_translation(Vec3::new(s * middle, 0.86, 0.)),
            &mut rng,
        )?;
        // Bowed corner trees split and cradle the overhang.
        for z in [-1., 1.] {
            let p = |x: f32, y, d: f32| Vec3::new(s * x, y, z * d);
            rib(
                &mut h.mesh,
                Mat4::IDENTITY,
                &[
                    p(2.07, 0., 1.16),
                    p(2.135, 0.61, 1.19),
                    p(2.17, 1.25, 1.21),
                    p(2.13, 1.84, 1.19),
                    p(2.15, 2.15, 1.24),
                    p(2.23, 2.43, 1.38),
                    p(2.51, 2.68, 1.57),
                    p(2.95, 2.96, 1.89),
                ],
                0.15,
                0.078,
                rgb(115, 76, 45),
            )?;
            rib(
                &mut h.mesh,
                Mat4::IDENTITY,
                &[
                    p(2.14, 1.79, 1.2),
                    p(2.18, 2.18, 1.08),
                    p(2.25, 2.41, 0.87),
                    p(2.51, 2.85, 0.54),
                ],
                0.087,
                0.061,
                rgb(139, 91, 51),
            )?;
        }
    }
    if style.is_none() {
        roof::roof(&mut h.mesh, seed, &mut rng)?;
    }
    furnish(&mut h, seed, cloth)?;
    let outside = Vec3::new(if seed % 2 == 0 { -1.105 } else { 1.105 }, 1.82, -1.513);
    let inside = Vec3::new(-1.16, 2.12, 0.43);
    h.room.add_box(
        outside + Vec3::new(0., 0.302, 0.133),
        [0.065, 0.056, 0.362],
        rgb(70, 49, 32),
    )?;
    h.lining
        .add_box([0., 2.474, 0.43], [3.99, 0.134, 0.169], rgb(208, 186, 149))?;
    h.lamps = [
        lamp(&mut h.room, &mut glass, outside)?,
        lamp(&mut h.room, &mut glass, inside)?,
    ];
    h.mesh.set_growth(Growth {
        moss: if style == Some(Style::Crystal) {
            0.02
        } else {
            0.19
        },
        lichen: 0.047,
        stains: 0.19,
    })?;
    glow(&mut h.room, &mut glass, &mut day)?;
    Ok(h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bower_open_aisle_and_resident_fit_below_the_eaves() {
        let house = bower(0, None).unwrap();
        for style in [Style::Arbor, Style::Crystal] {
            let covered = bower(0, Some(style)).unwrap();
            assert_eq!(covered.door.at, house.door.at);
            assert_eq!(covered.space, house.space);
            assert_eq!(covered.solids.len(), house.solids.len());
            for ((p, h), (q, k)) in covered.solids.iter().zip(&house.solids) {
                assert_eq!((p.to_matrix(), h), (q.to_matrix(), k));
            }
        }
        assert!(house.solids.len() <= 10);
        let clear = |at: Vec3, r: f32| {
            house.solids.iter().all(|(p, half)| {
                let local = p.to_matrix().inverse().transform_point3(at);
                (local.abs() - *half).max_element() > r
            })
        };
        for (p, half) in &house.solids {
            let matrix = p.to_matrix();
            let extent = matrix.x_axis.truncate().abs() * half.x
                + matrix.y_axis.truncate().abs() * half.y
                + matrix.z_axis.truncate().abs() * half.z;
            assert!(p.position.x.abs() + extent.x <= 2.4 && p.position.z.abs() + extent.z <= 1.65);
        }
        for y in [0.43, 1., 1.78] {
            assert!(clear(Vec3::new(1., y, 0.1), 0.4));
            for x in [-0.425, 0., 0.425] {
                for z in [-1.6, -1.18, -0.7, -0.2, 0.15] {
                    assert!(clear(Vec3::new(x, y, z), 0.4));
                }
            }
        }
        assert!(!clear(Vec3::new(0., 1.5, DEPTH), 0.02));
        assert!(!clear(Vec3::new(0., WALL, 0.), 0.02));
        let (_, high) = house.mesh.bounds().unwrap();
        assert!(high.y > 4.5 && high.x > 3.);
    }
}
