//! Cinderwick, the stevedores' upper works. The roof itself determines every
//! support and stovepipe height. See calibration/outer_isle/concept.

use super::{beam, valenport, Art};
use crate::land::add_box;
use engine::prelude::*;
use engine::settlement::building::{house_shape, roof_at};
use engine::settlement::town::{BuildingKind, TownBuilding, TownPlan};
use solvane_areas::continent::Continent;
use solvane_base::flat;
use std::f32::consts::TAU;

pub(super) mod clock;
pub(in crate::towns) mod galley;
pub(in crate::towns) mod quays;
mod roof;
mod trail;
pub(in crate::towns::landmarks) use trail::springs::bowl;

fn iron() -> Color {
    rgb(74, 61, 57)
}
fn brass() -> Color {
    rgb(214, 154, 62)
}
fn copper() -> Color {
    rgb(165, 84, 47)
}
fn patina() -> Color {
    rgb(54, 143, 128)
}
fn block(m: &mut Mesh, p: Vec3, size: Vec3, dye: Color) -> EngineResult<()> {
    add_box(m, &Mat4::from_translation(p), size, dye)
}

fn drum(m: &mut Mesh, p: Vec3, axis: Vec3, r: f32, h: f32, dye: Color) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&[p - axis * h * 0.5, p + axis * h * 0.5], r);
    m.append_translated(&Mesh::cylinder(p, axis, r, h, 12, dye)?, Vec3::ZERO)
}

/// A crane's two pulleys, with the drum between them that the cables run off.
fn sheaves(m: &mut Mesh, head: Vec3) -> EngineResult<()> {
    for sign in [-1., 1.] {
        let sheave = head + Vec3::Z * sign * 0.63;
        drum(m, sheave, Vec3::Z, 1.08, 0.42, iron())?;
        drum(m, sheave, Vec3::Z, 0.71, 0.47, brass())?;
    }
    drum(m, head, Vec3::Z, 0.9, 1.3, brass())
}

fn metal(m: &mut Mesh) {
    m.set_surface_material(SurfaceMaterial {
        roughness: 0.56,
        metallic: 0.49,
        ..SurfaceMaterial::METAL.with_variation(71., 3.5)
    });
}

#[derive(Default)]
struct Works {
    frame: Mesh,
    lit: Mesh,
    oak: Mesh,
}

impl Works {
    fn publish(mut self, art: &mut Art, at: Place) -> EngineResult<()> {
        metal(&mut self.frame);
        self.lit.set_surface_material(SurfaceMaterial {
            emission: 3.3,
            ..SurfaceMaterial::DEFAULT
        });
        self.frame.append_translated(&self.lit, Vec3::ZERO)?;
        art.add(self.frame, at);
        valenport::add_oak(art, self.oak, at)
    }
}

/// A common windlass for the high sheaves and the two powered flywheels.
pub(crate) fn wheel(r: f32) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let at = |i: usize, d: f32| {
        let (s, c) = (TAU * i as f32 / 24.).sin_cos();
        Vec3::new(c, s, 0.) * d * r
    };
    for i in 0..24 {
        beam(&mut m, at(i, 1.), at(i + 1, 1.), r * 0.117, brass())?;
        beam(&mut m, at(i, 0.895), at(i + 1, 0.895), r * 0.052, iron())?;
        if i % 3 == 0 {
            beam(&mut m, at(i, 0.12), at(i, 0.94), r * 0.084, brass())?;
            drum(&mut m, at(i, 0.96), Vec3::Z, 0.049 * r, 0.162 * r, copper())?;
        }
    }
    drum(&mut m, Vec3::ZERO, Vec3::Z, r * 0.21, r * 0.26, brass())?;
    drum(&mut m, Vec3::ZERO, Vec3::Z, r * 0.11, r * 0.31, iron())?;
    metal(&mut m);
    Ok(m)
}

fn rooftop(b: &TownBuilding) -> Vec3 {
    let shape = house_shape(b);
    Vec3::new(
        b.cx as f32,
        (b.floor_y + roof_at(b, &shape, 0., 0.)) as f32,
        b.cz as f32,
    )
}

/// The leg frame sits in the roof, with the boom yawed out over the bay.
/// Both moving wheels ride the town's existing worker-prepared wheel path.
fn crane(art: &mut Art, b: &TownBuilding, front: bool) -> EngineResult<()> {
    let base = Place {
        position: rooftop(b),
        ..Place::default()
    }
    .with_yaw_deg(if front { -41. } else { -153. });
    let world = |p| Place {
        position: base.to_matrix().transform_point3(p),
        ..base
    };
    let mut w = Works::default();
    let tan = rgb(215, 182, 143);
    let dark = rgb(158, 123, 97);
    let tower = if front { 16. } else { 22. };
    let leg = 2.15;
    let foot = (b.floor_y + b.floor_h * b.floors as f64) as f32 - base.position.y;
    for x in [-leg, leg] {
        for z in [-leg, leg] {
            let at = Vec3::new(x, foot, z);
            let half = Vec3::new(0.27, (tower - foot) * 0.5, 0.27);
            block(&mut w.oak, at, half * 2., tan)?;
            art.solid(world(at + Vec3::Y * half.y), half);
            for k in 0..4 {
                let v = Vec3::new(x, tower * k as f32 * 0.25, z);
                let top = v + Vec3::Y * tower * 0.25;
                beam(&mut w.oak, v, Vec3::new(-x, top.y, z), 0.29, tan)?;
                beam(&mut w.oak, v, Vec3::new(x, top.y, -z), 0.29, tan)?;
                beam(&mut w.oak, v, Vec3::new(-x, v.y, z), 0.35, dark)?;
                block(&mut w.frame, v, Vec3::new(0.68, 0.47, 0.68), iron())?;
            }
        }
    }
    let house = Vec3::Y * tower;
    block(&mut w.oak, house, Vec3::new(9., 0.84, 7.), tan)?;
    art.solid(world(house + Vec3::Y * 0.42), Vec3::new(4.5, 0.42, 3.5));
    // Crane house and counterweight. The bright upper windows read at night.
    let cabin = house + Vec3::new(-2., 0.84, 0.);
    block(&mut w.frame, cabin, Vec3::new(4.5, 4.2, 5.), copper())?;
    block(
        &mut w.frame,
        cabin + Vec3::Y * 4.2,
        Vec3::new(5.3, 0.49, 5.75),
        patina(),
    )?;
    for side in [-1., 1.] {
        for i in -1..=1 {
            let win = cabin + Vec3::new(i as f32 * 1.22, 2.1, side * 2.52);
            block(
                &mut w.lit,
                win,
                Vec3::new(0.88, 1.52, 0.14),
                rgb(255, 171, 65),
            )?;
            block(&mut w.frame, win, Vec3::new(0.08, 1.56, 0.25), iron())?;
        }
        let axle = house + Vec3::new(1.7, 3.7, side * 2.57);
        art.wheel(wheel(2.42)?, world(axle), if front { -8. } else { 6. });
        for i in -4..=4 {
            block(
                &mut w.frame,
                house + Vec3::new(i as f32, 0.83, side * 3.35),
                Vec3::new(0.09, 1.45, 0.09),
                brass(),
            )?;
        }
        beam(
            &mut w.frame,
            house + Vec3::new(-4., 2., side * 3.35),
            house + Vec3::new(4., 2., side * 3.35),
            0.14,
            brass(),
        )?;
    }
    let pivot = house + Vec3::new(1.7, 3.7, 0.);
    drum(&mut w.frame, pivot, Vec3::Z, 0.36, 5.7, iron())?;
    let head = pivot + Vec3::new(if front { 24. } else { 18. }, 12., 0.);
    let mast = house + Vec3::new(-0.2, 9., 0.);
    // Paired tapering lattice trusses and cross-ties on the upper chord.
    for sign in [-1., 1.] {
        let chord = |k: usize, up: f32| {
            let t = k as f32 / 10.;
            pivot.lerp(head, t) + Vec3::new(0., up * (3. - 2.4 * t), sign * (1.9 - 1.42 * t))
        };
        for up in [0., 1.] {
            beam(&mut w.frame, chord(0, up), chord(10, up), 0.34, brass())?;
        }
        for k in 0..10 {
            let up = (k % 2) as f32;
            beam(
                &mut w.frame,
                chord(k, up),
                chord(k + 1, 1. - up),
                0.19,
                copper(),
            )?;
            if sign > 0. {
                let t = chord(k, 1.);
                beam(&mut w.frame, t, Vec3::new(t.x, t.y, -t.z), 0.14, iron())?;
            }
        }
        let peak = mast + Vec3::Z * sign * 1.6;
        beam(
            &mut w.frame,
            cabin + Vec3::new(-2., 2., 2. * sign),
            peak,
            0.24,
            brass(),
        )?;
        beam(&mut w.frame, peak, chord(0, 0.), 0.32, brass())?;
        beam(&mut w.frame, peak, chord(10, 1.), 0.1, iron())?;
    }
    sheaves(&mut w.frame, head)?;
    let hook = head - Vec3::Y * if front { 14. } else { 18. };
    drum(&mut w.frame, hook, Vec3::Z, 0.49, 0.63, brass())?;
    let crate_at = hook - Vec3::Y * 5.45;
    let size = Vec3::new(3.4, 2.8, 2.8);
    block(&mut w.oak, crate_at, size, dark)?;
    art.solid(world(crate_at + Vec3::Y * 1.4), size * 0.5);
    for x in [-1., 1.] {
        beam(
            &mut w.frame,
            head + Vec3::X * 0.86 * x,
            hook + Vec3::X * 0.36 * x,
            0.12,
            iron(),
        )?;
        for z in [-1., 1.] {
            let foot = crate_at + Vec3::new(x * 1.66, 0., z * 1.39);
            beam(&mut w.frame, hook, foot + Vec3::Y * 2.8, 0.087, iron())?;
            block(
                &mut w.oak,
                foot - Vec3::Y * 0.03,
                Vec3::new(0.31, 2.9, 0.32),
                tan,
            )?;
            if x > 0. {
                for h in [0.2, 2.6] {
                    block(
                        &mut w.oak,
                        crate_at + Vec3::new(0., h, 1.43 * z),
                        Vec3::new(3.5, 0.22, 0.11),
                        tan,
                    )?;
                }
            }
        }
        beam(
            &mut w.oak,
            crate_at + Vec3::new(-1.6, 0.22, 1.47 * x),
            crate_at + Vec3::new(1.6, 2.7, 1.47 * x),
            0.19,
            tan,
        )?;
    }
    art.lanterns
        .push(world(house + Vec3::new(-2., 3., 3.1)).position);
    w.publish(art, base)
}

fn foundries(art: &mut Art, plan: &TownPlan, cranes: &[usize]) -> EngineResult<()> {
    let mut roofs: Vec<_> = plan
        .buildings
        .iter()
        .filter(|b| {
            !cranes.contains(&b.id)
                && b.hu.min(b.hv) > 2.35
                && matches!(
                    b.kind,
                    BuildingKind::Workshop
                        | BuildingKind::Smithy
                        | BuildingKind::House
                        | BuildingKind::Bakery
                        | BuildingKind::Hall
                )
        })
        .collect();
    roofs.sort_by_key(|b| (matches!(b.kind, BuildingKind::House), b.seed));
    let base = Place::new(plan.centre[0] as f32, 0., plan.centre[1] as f32);
    art.industrial_roofs.extend_from_slice(cranes);
    let mut used = Vec::<Vec3>::new();
    let mut w = Works::default();
    for b in roofs {
        let roof = rooftop(b) - base.position;
        if used.iter().any(|p| flat::dist(p, roof) < 18.) {
            continue;
        }
        let i = used.len();
        if i == 12 {
            break;
        }
        used.push(roof);
        art.industrial_roofs.push(b.id);
        let (side, _) = crate::towns::architecture::plot_axes(b);
        let low = (b.floor_y + b.floor_h * b.floors as f64) as f32;
        let twin = i % 3 == 0 && b.hu > 3.1;
        let radius = if twin { 0.92 } else { 0.69 };
        for n in 0..=usize::from(twin) {
            let start = Vec3::new(roof.x, low, roof.z)
                + side * if twin { n as f32 * 2.85 - 1.425 } else { 0. };
            let rise =
                roof.y - low + 6.6 + (b.seed % 6) as f32 + (if twin && n == 0 { 7. } else { 0. });
            let top = start + Vec3::Y * rise;
            drum(
                &mut w.frame,
                start + Vec3::Y * rise * 0.5,
                Vec3::Y,
                radius,
                rise,
                iron(),
            )?;
            // Riveted sleeves, rain cap with separated air slots and hot throat.
            for k in 1..5 {
                let at = start + Vec3::Y * rise * k as f32 / 5.;
                drum(&mut w.frame, at, Vec3::Y, radius + 0.12, 0.31, copper())?;
                drum(
                    &mut w.frame,
                    at + Vec3::Y * 0.15,
                    Vec3::Y,
                    radius + 0.15,
                    0.085,
                    brass(),
                )?;
            }
            drum(&mut w.frame, top, Vec3::Y, radius * 1.24, 0.48, copper())?;
            drum(
                &mut w.lit,
                top + Vec3::Y * 0.36,
                Vec3::Y,
                radius * 0.88,
                0.27,
                rgb(255, 126, 37),
            )?;
            drum(
                &mut w.frame,
                top + Vec3::Y * 0.58,
                Vec3::Y,
                radius * 1.27,
                0.18,
                brass(),
            )?;
            for k in 0..8 {
                let (s, c) = (TAU * k as f32 / 8.).sin_cos();
                let foot = top + Vec3::new(c * radius, 0.21, s * radius);
                block(&mut w.frame, foot, Vec3::new(0.21, 0.33, 0.21), iron())?;
            }
            if n == 0 {
                art.steam.push(base.position + top + Vec3::Y * 0.58);
            }
            art.solid(
                Place {
                    position: base.position + start + Vec3::Y * rise * 0.5,
                    ..Place::default()
                },
                Vec3::new(radius, rise * 0.5, radius),
            );
            if twin && n == 0 {
                drum(
                    &mut w.frame,
                    roof + Vec3::Y * 4.,
                    side,
                    0.43,
                    2.85,
                    copper(),
                )?;
                drum(&mut w.frame, roof + Vec3::Y * 4., side, 0.62, 0.27, brass())?;
            }
        }
    }
    for b in &plan.buildings {
        let use_of_roof =
            super::super::architecture::CopperRoof::choose(b, art.industrial_roofs.contains(&b.id));
        roof::dress(&mut w, b, base.position, use_of_roof)?;
    }
    if w.frame.face_count() > 0 {
        w.publish(art, base)?;
    }
    Ok(())
}

pub(super) fn build(plan: &TownPlan, land: &Continent, art: &mut Art) -> EngineResult<()> {
    valenport::port("cinderwick", plan, land, art, true)?;
    let [x, z] = plan.centre;
    let mut cranes = Vec::new();
    // Load-bearing buildings only. Keep the two jib sweeps at opposite ends.
    for (front, dx, dz) in [(true, 22., 78.), (false, -39., -61.)] {
        let distance = |b: &TownBuilding| (b.cx - x - dx).hypot(b.cz - z - dz);
        if let Some(b) = plan
            .buildings
            .iter()
            .filter(|b| {
                b.hu.min(b.hv) > 2.85
                    && b.sanctuary.is_none()
                    && !matches!(b.kind, BuildingKind::Mill | BuildingKind::Temple)
                    && !cranes.contains(&b.id)
            })
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        {
            cranes.push(b.id);
            crane(art, b, front)?;
        }
    }
    foundries(art, plan, &cranes)?;
    let winch = super::bazaar::build(plan, land, art)?;
    quays::build(plan, land, art, winch)?;
    galley::build(land, art)?;
    clock::build(plan, land, art)?;
    trail::build(land, art)
}
