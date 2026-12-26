//! Lower Copper Street. See the fifth view of outer_isle/concept/expedition.
//! +Z leads down the street. The crown broke away on the approach side,
//! which leaves the whole lane open to daylight, even over the bell pull.
use crate::{
    dungeon::landmarks::hewn,
    land::quad,
    title::{lathe, torus, Facing},
    towns::architecture::rib,
};
use engine::prelude::*;
use solvane_base::rng::Rng;
use std::f32::consts::{PI, TAU};

pub(crate) mod ruins;
pub(crate) mod toll;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

/// Where the bell of the drowned street hangs, if this is its world.
pub(crate) fn bell_at(c: &solvane_areas::continent::Continent) -> Option<[f32; 2]> {
    let finds = solvane_rules::quests::dives::finds();
    finds.iter().find(|f| c.map.id == "veridia" && f.kind == "bell").map(|f| f.at)
}
pub(super) fn gold() -> Color {
    rgb(223, 155, 64)
}
pub(super) fn bronze() -> Color {
    rgb(147, 92, 42)
}
pub(super) fn oxide() -> Color {
    rgb(42, 121, 110)
}
fn limestone(i: usize) -> Color {
    [
        rgb(142, 176, 156),
        rgb(156, 188, 166),
        rgb(126, 160, 146),
        rgb(178, 188, 158),
        rgb(136, 158, 142),
    ][i % 5]
}
/// Copper that has lain in the sea: brown where the current scours it.
fn worn_copper(i: usize) -> Color {
    [rgb(158, 96, 58), rgb(92, 134, 112), rgb(134, 88, 60), rgb(74, 126, 110)][i % 4]
}
/// The light of the things that moved into the lanterns.
fn living_light() -> Color {
    rgb(58, 214, 206)
}
pub(super) fn radial(a: f32) -> Vec3 {
    Vec3::new(a.sin(), 0., a.cos())
}
pub(super) fn post(m: &mut Mesh, at: Vec3, r: f32, h: f32, c: Color) -> EngineResult<()> {
    m.append_translated(&Mesh::cylinder(at, Y, r, h, 12, c)?, Vec3::ZERO)
}
pub(super) fn bar(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, c: Color) -> EngineResult<()> {
    m.append_translated(
        &Mesh::cylinder(a.lerp(b, 0.5), (b - a).normalize(), r, a.distance(b), 7, c)?,
        Vec3::ZERO,
    )
}

#[derive(Default)]
struct Mason {
    blocks: Mesh,
    trim: Mesh,
    lights: Mesh,
    /// Arms and tentacles: they glow less than the body and trail in the
    /// current.
    fronds: Mesh,
}

impl Mason {
    fn finish(mut self) -> EngineResult<Mesh> {
        self.blocks.set_surface_material(SurfaceMaterial {
            roughness: 0.92,
            ..SurfaceMaterial::DEFAULT.with_variation(93., 3.75)
        });
        if self.blocks.face_count() > 0 {
            crate::towns::landmarks::limestone(&mut self.blocks)?;
            self.blocks.set_growth(Growth { moss: 0.55, lichen: 0.5, stains: 0.9 })?;
        }
        self.trim.set_surface_material(SurfaceMaterial {
            metallic: 0.54,
            roughness: 0.43,
            ..SurfaceMaterial::DEFAULT.with_variation(27., 4.7)
        });
        self.lights.set_surface_material(SurfaceMaterial {
            emission: 1.05,
            roughness: 0.33,
            ..SurfaceMaterial::DEFAULT
        });
        self.fronds.set_surface_material(SurfaceMaterial {
            emission: 0.55,
            roughness: 0.45,
            ..SurfaceMaterial::DEFAULT
        });
        self.blocks.append_translated(&self.trim, Vec3::ZERO)?;
        self.blocks.append_translated(&self.lights, Vec3::ZERO)?;
        self.blocks.append_translated(&self.fronds, Vec3::ZERO)?;
        Ok(self.blocks)
    }

    /// The collar is still gilded inside the ring of dark bolt heads.
    fn column(&mut self, foot: Vec3, height: f32, n: usize) -> EngineResult<()> {
        let at = |y| foot + Y * y;
        let m = &mut self.blocks;
        m.add_box(at(-0.49), Vec3::new(0.82, 1.43, 0.82), limestone(n))?;
        let tiers = if height > 2. { 4 } else { 1 };
        let dy = (height - 0.31) / tiers as f32;
        for i in 0..tiers {
            post(
                m,
                at(0.25 + (i as f32 + 0.5) * dy),
                0.265 + 0.009 * (i % 2) as f32,
                dy - 0.01,
                limestone(i + n),
            )?;
        }
        let m = &mut self.trim;
        for h in [0.34, height - 0.18] {
            post(m, at(h), 0.313, 0.275, bronze())?;
            for d in [-1., 1.] {
                post(m, at(h + 0.135 * d), 0.354, 0.049, worn_copper(n + (h > 1.) as usize))?;
            }
            for i in 0..8 {
                let d = radial(i as f32 * TAU / 8.);
                bar(m, at(h) + d * 0.27, at(h) + d * 0.335, 0.049, oxide())?;
            }
        }
        post(m, at(height), 0.394, 0.172, oxide())?;
        // Ribbons of weed, longer on one side of each pedestal.
        for i in 0..6 {
            let d = radial(n as f32 + 1.04 * i as f32);
            let root = foot + d * 0.376 + Y * 0.18;
            let h = 0.36 + 0.126 * ((n * 3 + i * 5) % 7) as f32;
            rib(
                &mut self.blocks,
                [
                    (root, 0.059),
                    (root + d * 0.115 + Y * h * 0.33, 0.04),
                    (root + d * 0.055 + Y * h * 0.75, 0.024),
                    (root + d * 0.156 + Y * h, 0.004),
                ],
                if i % 3 == 0 {
                    rgb(142, 147, 65)
                } else {
                    rgb(50, 101, 64)
                },
            )?;
        }
        Ok(())
    }

    /// Hanging cages. The oil burned out when the sea came. Now a lantern
    /// jelly sits in each, and glowing anemones have settled on the frame.
    fn lamp(&mut self, socket: Vec3, dir: Vec3) -> EngineResult<()> {
        let m = &mut self.trim;
        let hook = socket + dir * 0.682;
        bar(m, socket, hook, 0.042, bronze())?;
        bar(m, socket + dir * 0.22 - Y * 0.26, hook - dir * 0.086, 0.029, worn_copper(0))?;
        let c = hook - Y * 0.486;
        post(m, hook - Y * 0.124, 0.018, 0.32, worn_copper(1))?;
        for s in [-1., 1.] {
            post(m, c + Y * s * 0.196, 0.193, 0.058, worn_copper(2))?;
            post(m, c + Y * s * 0.248, 0.097, 0.066, worn_copper(1))?;
        }
        for i in 0..6 {
            let d = radial(i as f32 * TAU / 6.);
            rib(
                m,
                [
                    (c + d * 0.14 - Y * 0.2, 0.014),
                    (c + d * 0.19, 0.017),
                    (c + d * 0.14 + Y * 0.2, 0.014),
                ],
                bronze(),
            )?;
        }
        self.jelly(c)?;
        for (at, r) in [(c + Y * 0.225, 0.15), (hook + Y * 0.03, 0.1), (c - Y * 0.23, 0.13)] {
            self.anemone(at, r, at.y < c.y)?;
        }
        Ok(())
    }

    /// A bell of light with its arms hanging down through the cage.
    fn jelly(&mut self, c: Vec3) -> EngineResult<()> {
        let glow = living_light();
        let pale = glow.lerp(Color::WHITE, 0.2);
        let bell = [(0.004, 0.13), (0.07, 0.115), (0.112, 0.06), (0.118, 0.005), (0.092, -0.03), (0.004, 0.01)];
        let profile: Vec<_> = bell.iter().rev().map(|&(r, y)| (r, y, if y > 0.05 { pale } else { glow })).collect();
        super::reef::turned(&mut self.lights, 12, &profile, |p, a| {
            c + Vec3::new(p.x, p.y + 0.008 * (a * 6.).cos() * p.x.hypot(p.z) * 9., p.z)
        })?;
        for i in 0..7 {
            let a = i as f32 * TAU / 7. + c.x * 3.;
            let d = radial(a);
            let long = 0.3 + 0.16 * (i as f32 * 2.7).sin().abs();
            let root = c + d * 0.075 - Y * 0.02;
            rib(
                &mut self.fronds,
                [
                    (root, 0.011),
                    (root + d * 0.014 - Y * long * 0.35 + X * 0.02, 0.008),
                    (root - d * 0.02 - Y * long * 0.7 - X * 0.012, 0.006),
                    (root + d * 0.02 - Y * long + X * 0.03, 0.002),
                ],
                glow.lerp(rgb(150, 170, 255), 0.4),
            )?;
        }
        Ok(())
    }

    /// A crown of arms round a bare mouth, `under` a ledge or on top of it.
    fn anemone(&mut self, at: Vec3, r: f32, under: bool) -> EngineResult<()> {
        let up = if under { -Y } else { Y };
        for ring in 0..2 {
            let count = 11 - ring * 3;
            for i in 0..count {
                let d = radial((i as f32 + 0.5 * ring as f32) * TAU / count as f32);
                let root = at + d * r * 0.36;
                let out = r * (1. - 0.3 * ring as f32);
                rib(
                    &mut self.fronds,
                    [
                        (root - up * 0.02, 0.013),
                        (root + d * out * 0.45 + up * r * 0.6, 0.011),
                        (root + d * out * 0.8 + up * r * (0.95 + 0.3 * ring as f32) + X * 0.02, 0.006),
                    ],
                    living_light().lerp(if ring == 0 { rgb(70, 150, 236) } else { Color::WHITE }, 0.32),
                )?;
            }
        }
        Ok(())
    }

    // Each arch segment has independent stone faces, a narrow bedding gap
    // and one edge picked out in bronze. A few have lost their keystone.
    fn arch(&mut self, a: Vec3, b: Vec3, break_at: Option<usize>) -> EngineResult<()> {
        let mid = a.lerp(b, 0.5);
        let x = (b - a).normalize();
        let side = x.cross(Y).normalize();
        let r = a.distance(b) * 0.5;
        let point = |u: f32, t: f32, d: f32| {
            mid + x * (u.cos() * (r + t)) + Y * (u.sin() * 0.66 * (r + t)) + side * d
        };
        let first = break_at.unwrap_or(0);
        for i in first..11 {
            // Mortar behind the gap: open, the sea shone through every joint.
            if i > first {
                let u = i as f32 * PI / 11.;
                let ends = [u - 0.04, u + 0.04].map(|u| [-0.12, 0.155].map(|t| point(u, t, 0.) - side * 0.125));
                let [[a, d], [b, c]] = ends;
                let e = side * 0.25;
                let outward = (a + b) * 0.5 - mid + e * 0.5;
                for (p, n) in [
                    ([a, b, c, d], -side),
                    ([a + e, b + e, c + e, d + e], side),
                    ([a, b, b + e, a + e], -outward),
                    ([d, c, c + e, d + e], outward),
                ] {
                    quad(&mut self.blocks, &Mat4::IDENTITY, p, n, rgb(58, 66, 60))?;
                }
            }
            let u = i as f32 * PI / 11. + 0.011;
            let v = (i + 1) as f32 * PI / 11. - 0.011;
            // Alternating recessed blocks. The adjacent span springs from
            // the same pier, with its stones set a little further back.
            let depth = 0.153 + 0.008 * ((i * 3) % 7) as f32 + 0.009 * (r * 7.).fract();
            let a = point(u, -0.149, -depth);
            let b = point(v, -0.149, -depth);
            let c = point(v, 0.184, -depth);
            let d = point(u, 0.184, -depth);
            let e = side * depth * 2.;
            let outward = (a + b) * 0.5 - mid + e * 0.5;
            let dye = limestone(i);
            for (p, n) in [
                ([a, b, c, d], -side),
                ([a + e, b + e, c + e, d + e], side),
                ([a, b, b + e, a + e], -outward),
                ([d, c, c + e, d + e], outward),
                ([a, d, d + e, a + e], a - b),
                ([b, c, c + e, b + e], b - a),
            ] {
                quad(&mut self.blocks, &Mat4::IDENTITY, p, n, dye)?;
            }
            for s in [-1., 1.] {
                bar(
                    &mut self.trim,
                    point(u, -0.084, s * (depth + 0.012)),
                    point(v, -0.084, s * (depth + 0.012)),
                    0.024,
                    worn_copper(i / 2),
                )?;
            }
        }
        Ok(())
    }
}

pub(super) fn street() -> EngineResult<Mesh> {
    let mut m = Mason::default();
    let mut rng = Rng::new(0x57_12EE);
    // The shore slopes away south here. Offset each course for the
    // surveyed bed and let the silt swallow the broken outer edge.
    for row in 0..10 {
        for col in 0..6 {
            if [(2, 0), (8, 5), (9, 1), (0, 4), (5, 5), (6, 0)].contains(&(row, col)) {
                continue;
            }
            let n = row * 7 + col * 3;
            // The sea has lifted some and drawn the sand from under others.
            let sunk = if rng.chance(0.24) { rng.range([0.03, 0.13]) } else { 0. };
            let top = 0.746 - 0.041 * row as f32 + 0.013 * (n % 3) as f32 - sunk;
            let p = Vec3::new(
                (col as f32 - 2.5) * 0.777,
                top - 0.41,
                -10.61 + row as f32 * 0.743,
            );
            let tilt = |rng: &mut Rng| rng.range([-0.022, 0.022]);
            let lean = Quat::from_euler(engine::glam::EulerRot::YXZ, tilt(&mut rng), tilt(&mut rng), tilt(&mut rng));
            let half = Vec3::new(0.375, 0.41, 0.354) * rng.range([0.955, 0.99]);
            hewn::block(&mut m.blocks, p, [lean * X, lean * Y, lean * Z], half, limestone(n), hewn::SAWN, &mut rng)?;
        }
    }
    for (i, s) in [-1., 1.].into_iter().enumerate() {
        let foot = |j: usize| {
            Vec3::new(
                s * 2.761,
                0.735 - 0.127 * j as f32,
                -10.38 + 2.07 * j as f32,
            )
        };
        let ruined = if i == 0 { 3 } else { 0 };
        for j in 0..4 {
            let p = foot(j);
            let broken = j == ruined;
            m.column(p, if broken { 1.13 } else { 2.63 }, i * 4 + j)?;
            if !broken {
                m.lamp(p + Y * 2.144, -s * X)?;
            }
        }
        for j in 0..3 {
            let mut a = foot(j) + Y * 2.66;
            let mut b = foot(j + 1) + Y * 2.66;
            let broken = j == ruined || j + 1 == ruined;
            if j == ruined {
                std::mem::swap(&mut a, &mut b);
            }
            m.arch(a, b, broken.then_some(9))?;
        }
    }
    m.finish()
}

pub(super) fn belfry() -> EngineResult<Mesh> {
    let mut m = Mason::default();
    // A lower plinth keeps the handle reachable at the same depth as the
    // other finds. The yoke hangs behind the pull, away from the ascent.
    post(&mut m.blocks, Y * -0.21, 2.964, 1.07, limestone(3))?;
    let hub = |a: f32| radial(a.to_radians()) * 2.421 + Y * 0.308;
    for (i, degrees) in [-145., -100., -60., -21., 21., 60., 100., 145.]
        .into_iter()
        .enumerate()
    {
        let p = hub(degrees);
        let intact = i != 0 && i != 6;
        m.column(p, if intact { 3.38 } else { 1.33 }, i)?;
        if intact && i % 3 != 2 {
            m.lamp(p + Y * 2.532, -radial(degrees.to_radians()))?;
        }
    }
    for (a, b) in [
        (-145., -100.),
        (-100., -60.),
        (-60., -21.),
        (-21., 21.),
        (21., 60.),
        (60., 100.),
        (100., 145.),
    ] {
        let lift = Y * 3.46;
        // Only a few stones still cling to the arches beside the shattered piers.
        if a == -145. || a == 100. {
            continue;
        }
        m.arch(hub(a) + lift, hub(b) + lift, (b == 100.).then_some(9))?;
    }
    let center = Z * 1.2105;
    let beam = center + Y * 3.899;
    m.trim
        .add_box(beam, Vec3::new(4.65, 0.314, 0.27), oxide())?;
    for s in [-1., 1.] {
        bar(
            &mut m.trim,
            hub(s * 60.) + Y * 2.58,
            beam + X * s * 1.291,
            0.085,
            bronze(),
        )?;
    }
    bell(&mut m, center)?;
    m.finish()
}

fn bell(m: &mut Mason, center: Vec3) -> EngineResult<()> {
    let rim = center + Y * 2.134;
    let shell = [
        (0.761, 0.),
        (0.718, 0.09),
        (0.589, 0.219),
        (0.489, 0.53),
        (0.423, 1.14),
        (0.31, 1.29),
        (0.068, 1.335),
    ];
    for (dr, dye, facing) in [(0., gold(), Facing::Out), (-0.058, bronze(), Facing::In)] {
        let profile = shell.map(|(r, y)| (r + dr, y));
        m.trim
            .append_translated(&lathe(&profile, 28, dye, facing, &|_, _| true)?, rim)?;
    }
    for (r, h, t) in [
        (0.737, 0.022, 0.046),
        (0.548, 0.36, 0.04),
        (0.444, 1.023, 0.02),
        (0.405, 1.182, 0.022),
    ] {
        m.trim
            .append_translated(&torus(r, t, 28, 6, bronze())?, rim + Y * h)?;
    }
    for i in 0..14 {
        let d = radial(TAU * i as f32 / 14.);
        bar(
            &mut m.trim,
            rim + d * 0.439 + Y * 0.855,
            rim + d * 0.482 + Y * 0.855,
            0.056,
            oxide(),
        )?;
    }
    post(&mut m.trim, center + Y * 3.599, 0.133, 0.443, bronze())?;
    post(&mut m.trim, center + Y * 2.73, 0.058, 1.772, bronze())?;
    m.trim
        .append_translated(&Mesh::ball(center + Y * 1.87, 0.146, bronze())?, Vec3::ZERO)?;
    let grip = Y * 0.85 + Z * 0.182;
    bar(&mut m.trim, center + Y * 1.84, grip, 0.034, bronze())?;
    bar(
        &mut m.trim,
        grip - X * 0.311,
        grip + X * 0.311,
        0.058,
        gold(),
    )?;
    bar(
        &mut m.trim,
        grip + Z * 0.04,
        grip - Z * 0.066,
        0.142,
        oxide(),
    )?;
    bar(
        &mut m.lights,
        grip - Z * 0.048,
        grip - Z * 0.081,
        0.089,
        living_light(),
    )
}

/// How high the neck of a siphon stands over its floor (m). Who comes through
/// it lands on top.
pub(super) const HATCH_TOP: f32 = 0.34;

pub(super) fn hatch() -> EngineResult<Mesh> {
    let mut m = Mason::default();
    // The neck is raised above both the pier boards and the sloped sand.
    // Successive copper rims, descending into a dark throat, mark both ends.
    post(&mut m.blocks, Y * 0.021, 1.223, 0.296, limestone(2))?;
    post(&mut m.trim, Y * 0.191, 0.969, 0.084, bronze())?;
    post(&mut m.blocks, Y * 0.228, 0.836, 0.046, rgb(12, 29, 39))?;
    for (r, h, thick, c) in [
        (1.078, 0.204, 0.082, oxide()),
        (0.889, 0.26, 0.044, gold()),
        (0.724, 0.262, 0.023, bronze()),
    ] {
        m.trim
            .append_translated(&torus(r, thick, 24, 7, c)?, Y * h)?;
    }
    for i in 0..12 {
        let d = radial(TAU * i as f32 / 12.);
        post(&mut m.trim, d * 1.073 + Y * 0.292, 0.059, 0.092, gold())?;
        post(
            &mut m.lights,
            d * 0.619 + Y * 0.267,
            0.031,
            0.055,
            rgb(68, 204, 217),
        )?;
    }
    // A pull ring on the far lip leaves clear footing for an arriving guest.
    let at = Z * 0.708 + Y * 0.859;
    post(&mut m.trim, Z * 0.708 + Y * 0.424, 0.08, 0.448, bronze())?;
    for i in 0..18 {
        let p = |i: usize| {
            let a = TAU * i as f32 / 18.;
            at + (X * a.sin() + Y * a.cos()) * 0.272
        };
        bar(&mut m.trim, p(i), p(i + 1), 0.049, gold())?;
    }
    m.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_base::flat;

    #[test]
    #[ignore = "slow: paints its stone with the town's limestone"]
    fn the_belfry_leaves_its_ascent_clear() {
        let tower = belfry().unwrap().build();
        for p in &tower.positions {
            let r = flat::dist(*p, [0., 0.]);
            assert!(r < 3.12 && p.y < 5., "tower bounds {p:?}");
            if p.y > 1.5 {
                assert!(r > 0.38, "ascent {p:?}");
            }
        }
    }

    #[test]
    #[ignore = "slow: lays every stone of Lower Copper Street"]
    fn drowned_quarter_leaves_daylight_over_the_street() {
        let road = street().unwrap().build();
        for p in &road.positions {
            assert!(
                p.x.abs() <= 3.4 && p.z >= -11. && p.z <= -3.5,
                "street bounds {p:?}"
            );
            if p.y > 0.81 {
                assert!(p.x.abs() > 1.8, "road {p:?}");
            }
        }
    }

    #[test]
    #[ignore = "slow: paints its stone with the town's limestone"]
    fn the_pull_keeps_its_landing_clear() {
        let passage = hatch().unwrap().build();
        for p in &passage.positions {
            assert!(flat::dist(*p, [0., 0.]) < 1.3, "hatch {p:?}");
            if p.y > 0.35 {
                assert!(p.z > 0.6, "landing {p:?}");
            }
        }
    }

    #[test]
    #[ignore = "slow: scans all of Lower Copper Street including both rings"]
    fn submerged_belfry_and_both_hatches_are_free_of_flicker() {
        let mut scan = engine::zfight::ZFightCheck::new();
        scan.add("belfry", &belfry().unwrap(), Place::default());
        scan.add("street", &street().unwrap(), Place::default());
        scan.add("ruins", &ruins::masonry(&|_, _| 0., Vec3::ZERO).unwrap(), Place::default());
        scan.add("siphon", &hatch().unwrap(), Place::new(6., 0.28, 3.));
        scan.add("return", &hatch().unwrap(), Place::new(24., -35., 0.));
        scan.run().assert_clean();
    }
}
