//! The high hall of the Iron-Tusks. See homeland_orc.webp and the Red
//! Crags views in calibration/regions. The Engine keep supplies the whole
//! walkable hall, its landing and the twin door towers. Here the mass
//! climbs back from those towers in broad courses of red stone and basalt.
//! The last light catches the drums and the gilt borders of the standards.

use super::{beam, Art};
use crate::land::{add_box, add_cylinder, quad};
use engine::prelude::*;
use engine::settlement::building::building_entrance;
use engine::settlement::town::TownPlan;
use engine::texgen::{layer, MedievalLayer};
use solvane_areas::continent::Continent;
use solvane_base::flat;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

mod crown;
pub(super) mod gong;
mod landing;
mod tents;

/// Mutate only via build. Meshes share the hall's local axes (+Z in,
/// -Z toward the market) and are batched by surface, never by block.
struct Hall {
    basalt: Mesh,
    iron: Mesh,
    hide: Mesh,
    timber: Mesh,
    bronze: Mesh,
    coals: Mesh,
}

impl Hall {
    fn new() -> Self {
        Self {
            basalt: Mesh::new(),
            iron: Mesh::new(),
            hide: Mesh::new(),
            timber: Mesh::new(),
            bronze: Mesh::new(),
            coals: Mesh::new(),
        }
    }

    fn finish(mut self, pose: Place, art: &mut Art) -> EngineResult<()> {
        layer(MedievalLayer::Blockwork).apply_triplanar(&mut self.basalt)?;
        layer(MedievalLayer::Iron).apply_triplanar(&mut self.iron)?;
        layer(MedievalLayer::Hide).apply_triplanar(&mut self.hide)?;
        layer(MedievalLayer::Oak).apply_triplanar(&mut self.timber)?;
        self.bronze.set_surface_material(SurfaceMaterial {
            metallic: 0.62,
            roughness: 0.38,
            ..SurfaceMaterial::DEFAULT
        });
        self.coals.set_surface_material(SurfaceMaterial {
            emission: 4.2,
            ..SurfaceMaterial::DEFAULT
        });
        for mesh in [
            self.basalt,
            self.iron,
            self.hide,
            self.timber,
            self.bronze,
            self.coals,
        ] {
            art.add(mesh, pose);
        }
        Ok(())
    }
}

/// A block course with a load-bearing core and a projecting outer skin.
/// One set of dimensions determines both the collision and the mesh.
#[derive(Clone, Copy)]
struct Tier {
    centre: Vec3,
    half: Vec3,
}

fn tiers(hu: f32, hv: f32, roof: f32) -> [Tier; 3] {
    // The highest redoubt stands off centre. Its stone bears on the tier
    // below with a broad clear ledge for the two beacon baskets.
    [
        Tier {
            centre: Vec3::new(0., roof + 4.5, 0.65),
            half: Vec3::new(hu * 0.90, 4.5, hv * 0.89),
        },
        Tier {
            centre: Vec3::new(0., roof + 12., 1.15),
            half: Vec3::new(hu * 0.72, 3., hv * 0.70),
        },
        Tier {
            centre: Vec3::new(-hu * 0.12, roof + 17.5, 1.45),
            half: Vec3::new(hu * 0.43, 2.5, hv * 0.45),
        },
    ]
}

fn wall_frame(t: Tier, face: usize) -> (Mat4, f32) {
    let (width, depth) = if face % 2 == 0 {
        (t.half.x, t.half.z)
    } else {
        (t.half.z, t.half.x)
    };
    (
        Mat4::from_translation(t.centre)
            * Mat4::from_rotation_y(face as f32 * FRAC_PI_2)
            * Mat4::from_translation(-Vec3::Z * depth),
        width,
    )
}

fn terrace(h: &mut Hall, tier: Tier, level: usize) -> EngineResult<()> {
    let half = tier.half;
    let stone = &mut h.basalt;
    stone.add_box(tier.centre, half * 2., rgb(87, 73, 67))?;
    let band = rgb(182, 84, 55);
    for side in 0..4 {
        let (f, w) = wall_frame(tier, side);
        let point = |x, y, z| f.transform_point3(Vec3::new(x, y, z));
        let height = half.y;
        let blocks = (w * 2. / 2.7).ceil() as usize;
        let span = 2. * w / blocks as f32;
        let more = 0.008 * (side % 2) as f32;
        // A projecting belt of iron-rich stone ties each tier together.
        // Leave the dark core visible in the joints. Long and short
        // headers alternate at the corners between courses.
        for row in 0..2 {
            let red = (row + level) % 2 == 0;
            let y = if row == 0 {
                -height + 0.6
            } else {
                height - 1.04
            };
            for i in 0..blocks {
                let t = (i * 13 + side * 11 + row * 17 + level) % 23;
                let x = -w + (i as f32 + 0.5) * span;
                let dx = 0.07 + 0.013 * t as f32;
                let color = if red {
                    rgb(169 + t as u8, 77 + t as u8, 51 + t as u8)
                } else {
                    rgb(83 + t as u8, 73 + t as u8, 68 + t as u8)
                };
                add_box(
                    stone,
                    // Two sides' belts cross at the corners: one side's reach
                    // a finger lower and higher than the next one's.
                    &(f * Mat4::from_translation(Vec3::new(x, y - 0.47 - more, -dx))),
                    Vec3::new(span - 0.045, 0.93 + 2. * more, 0.72),
                    color,
                )?;
            }
        }
        // Split the skyline with chunky merlons, each capped in chipped
        // red sandstone. Short bronze rod ends catch the setting sun.
        let count = (w * 0.8).round().max(2.) as usize;
        for i in 0..count {
            let x = -w + 2. * w * (i as f32 + 0.5) / count as f32;
            let f = f * Mat4::from_translation(Vec3::new(x, height - 0.04, 0.43));
            let size = 1.24 + 0.08 * ((i + side) % 3) as f32;
            add_box(stone, &f, Vec3::new(size, 1.08, 1.1), rgb(108, 96, 89))?;
            add_box(
                stone,
                &(f * Mat4::from_translation(Vec3::Y * 1.08)),
                Vec3::new(size + 0.12, 0.21, 1.19),
                band,
            )?;
            beam(
                &mut h.timber,
                point(x, height - 0.36, 0.5),
                point(x, height - 0.36, -0.65),
                0.23,
                rgb(85, 62, 47),
            )?;
        }
        // Heavy stepped shoulders give the whole wall a battered profile.
        for sign in [-1., 1.] {
            for j in 0..3 {
                let t = j as f32;
                let p = f * Mat4::from_translation(Vec3::new(
                    sign * (w - 0.72),
                    // Its foot hangs a little under the core's.
                    -height - 0.03 + t * height * 0.66,
                    -0.5 + t * 0.12,
                ));
                add_box(
                    stone,
                    &p,
                    Vec3::new(1.55 - t * 0.09, height * 0.67, 1.11 - t * 0.09),
                    if j == 1 { band } else { rgb(104, 88, 79) },
                )?;
            }
        }
        // The narrow slit above the drum gallery is framed by iron. The
        // surrounding stone stays dark even beside a lit slot.
        for i in 1..count {
            let x = -w + (i as f32 / count as f32) * 2. * w;
            let bottom = -height * 0.38;
            let len = height * 0.74;
            let p = f * Mat4::from_translation(Vec3::new(x, bottom, -0.055));
            add_box(&mut h.iron, &p, Vec3::new(0.52, len, 0.14), rgb(31, 22, 18))?;
            if (i + side + level) % 3 == 0 {
                add_box(
                    &mut h.coals,
                    &(p * Mat4::from_translation(Vec3::new(0., 0.14, -0.083))),
                    Vec3::new(0.14, len - 0.26, 0.045),
                    rgb(244, 121, 42),
                )?;
            }
        }
    }
    Ok(())
}

/// A two-sided patch. Warp the panels separately, so a hanging banner
/// catches light on a fold and still reads when seen from the back.
fn patch(mesh: &mut Mesh, corners: [Vec3; 4], color: Color) -> EngineResult<()> {
    let n = (corners[1] - corners[0])
        .cross(corners[3] - corners[0])
        .normalize();
    quad(mesh, &Mat4::IDENTITY, corners, n, color)?;
    quad(mesh, &Mat4::IDENTITY, corners, -n, color)
}

fn standard(h: &mut Hall, foot: Vec3, tall: f32, angle: f32, width: f32) -> EngineResult<()> {
    let centre = foot + Vec3::Y * tall;
    let f = Mat4::from_translation(centre) * Mat4::from_rotation_y(angle);
    let at = |x, y, z| f.transform_point3(Vec3::new(x, y, z));
    let dark = rgb(57, 42, 38);
    let brass = rgb(214, 145, 67);
    beam(&mut h.timber, foot, centre + Vec3::Y * 0.66, 0.24, dark)?;
    let spread = width * 0.63;
    beam(
        &mut h.iron,
        at(-spread, 0., -0.18),
        at(spread, 0., -0.18),
        0.17,
        dark,
    )?;
    for side in [-1., 1.] {
        beam(
            &mut h.bronze,
            at(0., 0.68, 0.),
            at(0.26 * side, 1.14, 0.),
            0.105,
            brass,
        )?;
        beam(
            &mut h.bronze,
            at(0.26 * side, 1.14, 0.),
            at(0., 1.98, 0.),
            0.12,
            brass,
        )?;
        beam(
            &mut h.bronze,
            at(spread * side, -0.6, -0.18),
            at(spread * side, 0.22, -0.18),
            0.12,
            brass,
        )?;
        beam(
            &mut h.timber,
            at(0., -2., 0.),
            at(side * spread * 0.82, 0., -0.18),
            0.13,
            dark,
        )?;
    }
    for i in [-2, -1, 0, 1, 2] {
        let x = width * i as f32 * 0.22;
        beam(
            &mut h.bronze,
            at(x, 0.14, -0.24),
            at(x, -0.37, -0.29),
            0.095,
            brass,
        )?;
    }
    let drop = tall * 0.82;
    let cloth = |u: f32, v: f32| {
        let x = (u - 0.5) * width;
        let fold = (u * PI * 5. + v * 1.3).sin() * 0.16;
        let rag = (0.5 - (u - 0.5).abs()) * 1.89 + 0.19 * (u * PI * 16.).cos();
        at(
            x + v * v * 0.57,
            -0.17 - drop * v + rag * v.powi(6),
            -0.38 + v * (fold - 0.28) + 0.1 * (v * 7.).sin(),
        )
    };
    for i in 0..10 {
        let a = i as f32 * 0.1;
        let b = a + 0.1;
        let diamond = |x: f32| (x - 0.5).abs() * 0.51;
        let edge = |x: f32, top: f32, slope: f32| cloth(x, top + slope * diamond(x));
        // Nested downward chevrons, a woven border and a
        // swallowtail. All three are in the fabric, with no decals.
        let mut prev = (0., 0.);
        for (t, s, trim) in [
            (0.065, 0., false),
            (0.088, 0., true),
            (0.139, 0., false),
            (0.375, -0.9, false),
            (0.404, -0.9, true),
            (0.424, -0.73, false),
            (0.454, -0.73, true),
            (0.562, -0.46, false),
            (0.593, -0.46, true),
            (0.625, 0., false),
            (0.775, -0.53, false),
            (0.806, -0.53, true),
            (0.86, 0., false),
            (1., 0., false),
        ] {
            let red = [rgb(132, 31, 23), rgb(155, 41, 23), rgb(148, 39, 25)][i % 3];
            let c = if trim {
                rgb(233, 161, 70)
            } else if i == 0 || i == 9 {
                rgb(87, 30, 22)
            } else {
                red
            };
            patch(
                &mut h.hide,
                [
                    edge(a, prev.0, prev.1),
                    edge(b, prev.0, prev.1),
                    edge(b, t, s),
                    edge(a, t, s),
                ],
                c,
            )?;
            prev = (t, s);
        }
    }
    Ok(())
}

/// The signal fires are bronze baskets braced on iron legs. Slanted
/// strips of white-hot clinker show through the grate from below.
fn beacon(h: &mut Hall, foot: Vec3) -> EngineResult<()> {
    let rim = rgb(164, 99, 51);
    let cage = rgb(61, 46, 43);
    for j in 0..10 {
        let offset = |k: usize, r: f32, y: f32| {
            let (s, c) = (k as f32 * TAU / 10.).sin_cos();
            foot + Vec3::new(r * c, y, r * s)
        };
        let a = offset(j, 1.12, 1.93);
        beam(&mut h.iron, offset(j, 0.34, 0.62), a, 0.13, cage)?;
        beam(&mut h.bronze, a, offset(j + 1, 1.12, 1.93), 0.145, rim)?;
        if j % 2 == 0 {
            beam(
                &mut h.iron,
                offset(j, 0.78, -0.06),
                offset(j, 0.23, 1.12),
                0.16,
                cage,
            )?;
        }
        let hot = if j % 3 == 0 {
            rgb(255, 182, 72)
        } else {
            rgb(249, 91, 16)
        };
        beam(
            &mut h.coals,
            offset(j, 0.23, 0.87),
            offset(j + 1, 0.59, 1.98 + (j * 7 % 5) as f32 * 0.17),
            0.45,
            hot,
        )?;
    }
    Ok(())
}

/// A deep shade over the landing and each clan's side of the hall. Heavy seams run from the wall to
/// the horns. The fringe dips in scallops between the ridge ropes.
fn awning(h: &mut Hall, centre: Vec3, yaw: f32, half: f32, out: f32) -> EngineResult<()> {
    let turn = Quat::from_rotation_y(yaw);
    let wood = rgb(96, 65, 41);
    let fringe = rgb(206, 136, 68);
    let at = |u: f32, v: f32| {
        centre
            + turn
                * Vec3::new(
                    half * u,
                    1.55 * u * u - 1.42 * v + 0.33 * (u * PI * 2.).cos() * v
                        - 0.35 * (v * PI).sin(),
                    -out * v,
                )
    };
    for i in 0..16 {
        let x = i as f32 * 0.125 - 1.;
        let xx = x + 0.125;
        let c = [rgb(134, 54, 31), rgb(166, 84, 48), rgb(150, 72, 48)][i % 3];
        for j in 0..4 {
            let y = j as f32 * 0.25;
            patch(
                &mut h.hide,
                [at(x, y), at(xx, y), at(xx, y + 0.25), at(x, y + 0.25)],
                c,
            )?;
        }
        let a = at(x, 1.);
        let b = at(xx, 1.);
        patch(
            &mut h.hide,
            [
                a,
                b,
                b - Vec3::Y * (0.2 + 0.1 * (i % 3) as f32),
                a - Vec3::Y * 0.31,
            ],
            c,
        )?;
        beam(&mut h.hide, a, b, 0.078, fringe)?;
    }
    for side in [-1., 1.] {
        let a = at(side, 1.);
        let b = at(side, 0.);
        crown::pendant(h, a)?;
        beam(
            &mut h.timber,
            b,
            a + turn * Vec3::new(0., 0.27, -0.42),
            0.23,
            wood,
        )?;
        beam(&mut h.timber, b - Vec3::Y * 3.1, a, 0.2, wood)?;
        let bend = a + turn * Vec3::new(side * 0.42, 0.55, -0.27);
        let tip = bend + turn * Vec3::new(side * 0.12, 0.89, -0.2);
        beam(&mut h.bronze, a, bend, 0.26, fringe)?;
        beam(&mut h.bronze, bend, tip, 0.135, rgb(234, 197, 143))?;
    }
    Ok(())
}

/// Bronze kettledrums hung on each landing tower. The head and the
/// raised rings project toward the square. Cross-lacing follows the rim.
fn drum(h: &mut Hall, centre: Vec3) -> EngineResult<()> {
    let cylinder = |mesh: &mut Mesh, radius: f32, front: f32, depth: f32, c: Color| {
        let f = Mat4::from_translation(centre - Vec3::Z * front) * Mat4::from_rotation_x(FRAC_PI_2);
        add_cylinder(mesh, &f, Vec3::new(radius * 2., depth, radius * 2.), c)
    };
    cylinder(&mut h.bronze, 1.31, 0.94, 1., rgb(134, 78, 42))?;
    cylinder(&mut h.hide, 1.19, 1.015, 0.11, rgb(213, 161, 99))?;
    cylinder(&mut h.bronze, 0.48, 1.07, 0.09, rgb(129, 72, 37))?;
    cylinder(&mut h.iron, 0.34, 1.1, 0.1, rgb(42, 35, 34))?;
    let at = |i: f32, r: f32, d: f32| {
        let (s, c) = (i * TAU / 16.).sin_cos();
        centre + Vec3::new(c * r, s * r, -d)
    };
    for i in 0..16 {
        let i = i as f32;
        let a = at(i, 1.37, 0.98);
        let b = at(i + 1., 1.37, 0.98);
        let back = at(i + 0.5, 1.38, 0.07);
        beam(&mut h.iron, a, b, 0.15, rgb(76, 55, 42))?;
        for end in [a, b] {
            beam(&mut h.hide, back, end, 0.068, rgb(206, 139, 77))?;
        }
        beam(&mut h.bronze, a, at(i, 1.28, 1.13), 0.11, rgb(224, 149, 63))?;
    }
    Ok(())
}

pub(super) fn build(plan: &TownPlan, land: &Continent, art: &mut Art) -> EngineResult<()> {
    gong::build(land, art)?;
    let Some(b) = plan.buildings.iter().find(|b| b.trade == "ruler") else {
        return Ok(());
    };
    let hu = b.hu as f32;
    let hv = b.hv as f32;
    let roof = (b.floor_h * b.floors as f64) as f32;
    let anchor = Place::new(b.cx as f32, b.floor_y as f32, b.cz as f32)
        .with_yaw_deg(flat::yaw_of([b.vx, b.vz]) as f32);
    let mut h = Hall::new();
    let steps = tiers(hu, hv, roof);
    for (level, tier) in steps.into_iter().enumerate() {
        terrace(&mut h, tier, level)?;
        crown::shoulders(&mut h, tier, level)?;
        let p = anchor.to_matrix().transform_point3(tier.centre);
        art.solid(
            Place {
                position: p,
                ..anchor
            },
            tier.half,
        );
    }

    // Centre the signal baskets on the broad ledges between the
    // battlements and the next step up. Their feet sit in the stone.
    let ledge = steps[1];
    let cap = steps[2];
    crown::crest(&mut h, cap)?;
    let cap_y = cap.centre.y + cap.half.y;
    for side in [-1., 1.] {
        beacon(
            &mut h,
            cap.centre + Vec3::new(side * (cap.half.x - 2.), cap.half.y, -cap.half.z + 1.86),
        )?;
    }
    let post = Vec3::new(
        0.55 * (cap.centre.x + cap.half.x + ledge.half.x),
        ledge.centre.y + ledge.half.y,
        ledge.centre.z,
    );
    standard(&mut h, post, 10.6, FRAC_PI_2, 3.8)?;
    standard(
        &mut h,
        Vec3::new(cap.centre.x - 0.8, cap_y, cap.centre.z + 0.65),
        11.2,
        0.15,
        4.1,
    )?;

    // The entrance recipe also owns the tower positions. Leave its
    // brazier cages in the middle clear, hanging cloth on their outer side.
    for tower in building_entrance(b).posts {
        let x = ((tower.u0 + tower.u1) * 0.5) as f32;
        let z = tower.v0 as f32;
        let top = tower.top as f32;
        let centre = Vec3::new(x, 5.25, z);
        crown::drum_mount(&mut h, centre)?;
        drum(&mut h, centre)?;
        standard(
            &mut h,
            Vec3::new(x + x.signum() * 1.36, top - 0.2, z + 0.84),
            11.3,
            -x.signum() * 0.22,
            3.55,
        )?;
        for y in [3.36, 7.27, top - 1.42] {
            h.basalt.add_box(
                Vec3::new(x, y, (tower.v0 + tower.v1) as f32 * 0.5),
                Vec3::new(
                    (tower.u1 - tower.u0) as f32 + 0.42,
                    0.68,
                    (tower.v1 - tower.v0) as f32 + 0.5,
                ),
                rgb(185, 84, 50),
            )?;
        }
    }
    awning(&mut h, Vec3::new(0., 7.1, -hv + 0.16), 0., hu * 0.52, 4.45)?;
    for side in [-1., 1.] {
        let wall = Vec3::new(side * (hu - 0.16), 5.45, side * 0.58);
        awning(&mut h, wall, -side * FRAC_PI_2, hv * 0.43, 3.65)?;
    }
    landing::build(&mut h, b, roof)?;
    tents::build(plan, b, land, art, &mut h, anchor)?;
    h.finish(anchor, art)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iron_tusk_steps_are_supported_and_never_reach_the_landing() {
        for (u, v) in [(10.5, 7.5), (16.5, 11.25)] {
            let roof = 13.;
            let mut half = Vec3::new(u, roof * 0.5, v);
            let mut below = Vec3::Y * half.y;
            for step in tiers(u, v, roof) {
                let d = (step.centre - below).abs();
                assert!((d.y - half.y - step.half.y).abs() < 0.001);
                assert!(d.x + step.half.x <= half.x && d.z + step.half.z <= half.z);
                assert!(step.centre.y - step.half.y >= roof);
                below = step.centre;
                half = step.half;
            }
        }
    }
}
