//! Valenport, looking inland from Sapphire Bay. The Bastion Spire belongs
//! to the seat of rule, the golden dome to the Dawnwarden Basilica.
//! References: game/assets/front/homeland_human.webp, the coastal studies
//! in calibration/regions/valenport and the two skyline briefs in ch. 2–3.

use super::{beam, Art};
use crate::land::{add_box, add_box_on_wall, quad};
use engine::prelude::*;
use engine::settlement::town::{BuildingKind, TownBuilding, TownPlan};
use solvane_areas::continent::Continent;
use std::f32::consts::{FRAC_PI_2, TAU};

mod gate;
mod old_empire;
pub(crate) mod ships;
pub(crate) mod shore;
mod street;
use gate::compass;

/// One finish for ships, cranes, cargo and the timberwork above the shops.
/// The oak map already carries colour, grain and roughness. The procedural
/// wood profile would sample the unwrapped meshes at UV zero and bypass
/// triplanar shading, including its opaque coverage at grazing angles.
pub(super) fn add_oak(art: &mut Art, mesh: Mesh, at: Place) -> EngineResult<()> {
    oak_part(art, mesh, at, false)
}

fn oak_part(art: &mut Art, mut mesh: Mesh, at: Place, detail: bool) -> EngineResult<()> {
    if mesh.face_count() > 0 {
        finish_oak(&mut mesh, &texture_layer(MedievalLayer::Oak))?;
        art.fixed(mesh, at, detail);
    }
    Ok(())
}

/// A merchantman by herself: her planks, and her rigging and canvas.
pub(crate) fn merchantman(furled: bool) -> EngineResult<(Mesh, Mesh)> {
    let (mut planks, canvas) = ships::carrack(ships::FAR_SHORE, furled)?;
    finish_oak(&mut planks, &texture_layer(MedievalLayer::Oak))?;
    Ok((planks, canvas))
}

pub(crate) fn finish_oak(mesh: &mut Mesh, layer: &TextureLayer) -> EngineResult<()> {
    mesh.set_surface_material(SurfaceMaterial {
        roughness: 1.,
        ..SurfaceMaterial::DEFAULT
    });
    layer.apply_triplanar(mesh)
}

pub(super) fn build(plan: &TownPlan, land: &Continent, art: &mut Art) -> EngineResult<()> {
    let temple = plan
        .buildings
        .iter()
        .find(|b| b.kind == BuildingKind::Temple);
    // The generator can fail to fit a seat of rule on steep or crowded sites.
    // Use the largest other hall before combining the two crowns on one roof.
    let seat = plan
        .buildings
        .iter()
        .find(|b| b.trade == "ruler")
        .or_else(|| {
            plan.buildings
                .iter()
                .filter(|b| b.kind == BuildingKind::Hall)
                .max_by(|a, b| (a.hu * a.hv).total_cmp(&(b.hu * b.hv)))
        });
    if let Some(b) = seat.or(temple) {
        let scale = (b.hu.min(b.hv) as f32 / 10.).clamp(0.65, 1.06);
        let roof = roof_frame(b, (b.floor_h * b.floors as f64) as f32);
        spire(scale)?.publish(art, roof)?;
        // These boxes begin above the occupied storeys.
        for (lo, hi, r) in [
            (0., 20., 8.),
            (20., 43., 5.9),
            (43., 67., 3.9),
            (67., 86., 2.2),
        ] {
            let at = Place {
                position: roof.position + Vec3::Y * ((lo + hi) * 0.5),
                ..roof
            };
            art.solid(at, Vec3::new(r * scale, (hi - lo) * 0.5, r * scale));
        }
    }
    if let Some(b) = temple.filter(|_| seat.is_some()) {
        if let Some(s) = b.sanctuary {
            let roof = roof_frame(b, s.h as f32);
            let r = s.r as f32;
            basilica(r)?.publish(art, roof)?;
            art.solid(
                Place {
                    position: roof.position + Vec3::Y * r,
                    ..roof
                },
                Vec3::new(r * 0.85, r, r * 0.85),
            );
        }
    }
    gate::build(plan, art)?;
    old_empire::build(plan, land, art)?;
    port("valenport", plan, land, art, false)
}

/// Both commercial ports use the same street clearances and ship moorings.
pub(super) fn port(
    id: &str,
    plan: &TownPlan,
    land: &Continent,
    art: &mut Art,
    saffron: bool,
) -> EngineResult<()> {
    shore::build(id, plan, land, art)?;
    street::build(plan, land, art, saffron)?;
    ships::build(id, plan, land, art)
}

fn roof_frame(b: &TownBuilding, y: f32) -> Place {
    Place::new(b.cx as f32, b.floor_y as f32 + y, b.cz as f32)
        .with_yaw_deg((-b.angle as f32).to_degrees())
}

#[derive(Default)]
struct Masonry {
    stone: Mesh,
    metal: Mesh,
    glass: Mesh,
    beacon: Mesh,
    foliage: Mesh,
}

impl Masonry {
    fn publish(mut self, art: &mut Art, roof: Place) -> EngineResult<()> {
        crate::towns::landmarks::limestone(&mut self.stone)?;
        art.add(self.stone, roof);
        self.metal.set_surface_material(SurfaceMaterial {
            roughness: 0.42,
            metallic: 0.52,
            ..SurfaceMaterial::METAL
        });
        self.glass.set_surface_material(
            SurfaceMaterial {
                roughness: 0.27,
                emission: engine::settlement::draw::NIGHT_WINDOW_GLOW,
                ..SurfaceMaterial::DEFAULT
            }
            .on_glow_channel(engine::settlement::draw::NIGHT_WINDOW_GLOW_CHANNEL),
        );
        self.beacon.set_surface_material(SurfaceMaterial {
            roughness: 0.26,
            emission: 4.8,
            ..SurfaceMaterial::DEFAULT
        });
        self.metal.append_translated(&self.glass, Vec3::ZERO)?;
        self.metal.append_translated(&self.beacon, Vec3::ZERO)?;
        self.metal.append_translated(&self.foliage, Vec3::ZERO)?;
        art.add(self.metal, roof);
        Ok(())
    }
}

fn offset(frame: Mat4, x: f32, y: f32, z: f32) -> Mat4 {
    frame * Mat4::from_translation(Vec3::new(x, y, z))
}

/// Bougainvillea over the sea gate and merchant sills. Offset strands
/// taper away from the crown. Each leaf catches a different plane of light.
fn blossom(mesh: &mut Mesh, f: Mat4, drop: f32, seed: u32) -> EngineResult<()> {
    let bright = if seed.count_ones() % 2 == 0 {
        rgb(235, 84, 125)
    } else {
        rgb(255, 171, 126)
    };
    for strand in -2_i32..=2 {
        let phase = (seed % 89) as f32 + strand as f32 * 4.17;
        let length = drop * (1. - strand.abs() as f32 * 0.32) * (0.9 + phase.sin() * 0.1);
        let steps = ((length / 0.14).ceil() as usize).clamp(3, 32);
        for j in 0..steps {
            let t = j as f32 / steps as f32;
            let turn = phase + 1.77 * j as f32;
            let p = Vec3::new(
                strand as f32 * 0.25 + 0.11 * (phase + t * 5.).sin(),
                -t * length,
                0.07 + 0.049 * turn.cos(),
            );
            let size = (1. - t * 0.56) * (0.20 + 0.04 * turn.sin());
            let side = Vec3::new(size, size * 0.36 * turn.cos(), size * 0.27 * turn.sin());
            let tip = Vec3::new(0.06 * turn.sin(), -size, size * 0.24);
            let green = [rgb(47, 86, 45), rgb(74, 112, 52), rgb(99, 132, 61)];
            quad(
                mesh,
                &f,
                [p - side, p - tip * 0.6, p + side, p + tip],
                tip.cross(side),
                green[(j + (strand + 2) as usize) % 3],
            )?;
            if (turn * 0.48).sin() > -0.2 {
                let bud = p + Vec3::Z * 0.077 + side * 0.35;
                quad(
                    mesh,
                    &f,
                    [
                        bud - side * 0.44,
                        bud - tip * 0.48,
                        bud + side * 0.42,
                        bud + tip * 0.56,
                    ],
                    Vec3::Z,
                    bright,
                )?;
            }
        }
    }
    Ok(())
}

fn gold() -> Color {
    rgb(228, 166, 68)
}
fn chalk() -> Color {
    rgb(245, 232, 203)
}
fn slate() -> Color {
    rgb(69, 84, 105)
}
fn reveal() -> Color {
    rgb(49, 56, 68)
}

/// A ring of cut facets around a vertical axis. The first face looks along
/// +Z, so a bay is mounted at the apothem on that same bearing.
fn ring(
    mesh: &mut Mesh,
    center: Vec3,
    n: usize,
    lower: (f32, f32),
    upper: (f32, f32),
    tint: Color,
) -> EngineResult<()> {
    let (a, r) = lower;
    let (b, s) = upper;
    let half = TAU / (2 * n) as f32;
    let point = |angle: f32, y: f32, radius: f32| {
        center + Vec3::new(radius * angle.sin(), y, radius * angle.cos())
    };
    for i in 0..n {
        let t = i as f32 * half * 2.;
        let normal = Vec3::new(t.sin() * (b - a), (r - s) * half.cos(), t.cos() * (b - a));
        let color = tint.lerp(rgb(103, 91, 83), ((i * 13 + n) % 7) as f32 * 0.012);
        quad(
            mesh,
            &Mat4::IDENTITY,
            [
                point(t - half, a, r),
                point(t + half, a, r),
                point(t + half, b, s),
                point(t - half, b, s),
            ],
            normal,
            color,
        )?;
    }
    Ok(())
}

fn ledge(
    mesh: &mut Mesh,
    center: Vec3,
    n: usize,
    y: f32,
    r: f32,
    depth: f32,
    color: Color,
) -> EngineResult<()> {
    let profile = [
        (y - depth * 0.9, r - depth * 0.3),
        (y - depth * 0.25, r + depth),
        (y + depth * 0.2, r + depth),
        (y + depth * 0.62, r - depth * 0.25),
    ];
    for w in profile.windows(2) {
        ring(mesh, center, n, w[0], w[1], color)?;
    }
    Ok(())
}

/// Deep jambs with a pointed arch, leaded lights and a gilded crown.
/// The face normal of the shaft is +Z in the bay's frame.
fn lancet(m: &mut Masonry, f: Mat4, width: f32, height: f32) -> EngineResult<()> {
    let w = width * 0.5;
    let h = height - width * 0.8;
    let jamb = width * 0.105;
    let p = |x, y, z| f.transform_point3(Vec3::new(x, y, z));
    let rect = |mesh: &mut Mesh, x, y, z, dx, dy, dz, color| {
        add_box(
            mesh,
            &(f * Mat4::from_translation(Vec3::new(x, y, z))),
            Vec3::new(dx, dy, dz),
            color,
        )
    };
    rect(&mut m.metal, 0., 0., 0., width, h, 0.16, reveal())?;
    rect(
        &mut m.stone,
        0.,
        -0.24,
        0.12,
        width + 0.62,
        0.32,
        0.5,
        chalk(),
    )?;
    let tip = Vec3::new(0.0, height, 0.09);
    // Two quadrilaterals leave a slender dark lead joint under the keystone.
    for sign in [-1., 1.] {
        let x = sign * w;
        let shoulder = Vec3::new(x * 0.76, h + width * 0.41, 0.09);
        quad(
            &mut m.metal,
            &f,
            [
                Vec3::new(0., h - 0.1, 0.09),
                Vec3::new(x, h - 0.1, 0.09),
                shoulder,
                tip,
            ],
            Vec3::Z,
            reveal(),
        )?;
        let joint = f.transform_point3(shoulder);
        beam(&mut m.stone, p(x, 0., 0.13), p(x, h, 0.13), jamb, chalk())?;
        beam(&mut m.stone, p(x, h, 0.13), joint, jamb, chalk())?;
        beam(&mut m.stone, joint, f.transform_point3(tip), jamb, chalk())?;
        rect(
            &mut m.glass,
            sign * w * 0.42,
            0.27,
            0.106,
            w * 0.52,
            h - 0.55,
            0.036,
            rgb(86, 79, 71),
        )?;
        rect(
            &mut m.metal,
            sign * w * 0.42,
            h * 0.59,
            0.15,
            w * 0.62,
            0.075,
            0.08,
            gold(),
        )?;
    }
    rect(&mut m.metal, 0., 0., 0.13, 0.1, h + 0.28, 0.12, gold())?;
    let centre = h + width * 0.33;
    let ray = |a: f32| Vec3::new(a.sin() * w * 0.29, centre + a.cos() * w * 0.29, 0.13);
    for k in 0..4 {
        let a = k as f32 * FRAC_PI_2;
        beam(
            &mut m.metal,
            f.transform_point3(ray(a)),
            f.transform_point3(ray(a + FRAC_PI_2)),
            0.085,
            gold(),
        )?;
    }
    Ok(())
}

/// A circular gallery articulated by ribs at each corner.
fn tier(m: &mut Masonry, n: usize, bottom: f32, top: f32, r: f32, sill: f32) -> EngineResult<()> {
    let base = Vec3::ZERO;
    let angle = TAU / n as f32;
    ring(
        &mut m.stone,
        base,
        n,
        (bottom, r),
        (top, r),
        rgb(231, 219, 197),
    )?;
    ledge(&mut m.stone, base, n, top - 0.6, r, 0.58, chalk())?;
    ledge(&mut m.metal, base, n, top - 1.6, r, 0.17, gold())?;
    ledge(
        &mut m.stone,
        base,
        n,
        sill - 0.53,
        r,
        0.39,
        rgb(218, 201, 178),
    )?;
    for i in 0..n {
        let t = angle * i as f32;
        let f = Mat4::from_rotation_y(t)
            * Mat4::from_translation(Vec3::new(0., sill, r * (angle * 0.5).cos()));
        lancet(
            m,
            f,
            (r * (angle * 0.5).sin() * 1.14).min(3.),
            top - sill - 2.25,
        )?;
        let rib = Mat4::from_rotation_y(t + angle * 0.5)
            * Mat4::from_translation(Vec3::new(0., bottom - 0.03, r));
        // The foot sinks into what the tier stands on.
        add_box(
            &mut m.stone,
            &rib,
            Vec3::new(0.62, top - bottom + 0.03, 0.59),
            chalk(),
        )?;
    }
    Ok(())
}

/// Clustered narrow turrets end at different heights, leaving daylight
/// between their tips and the narrower shaft behind them.
fn turret(m: &mut Masonry, foot: Vec3, height: f32, r: f32) -> EngineResult<()> {
    let h = height - r * 4.;
    ring(&mut m.stone, foot, 6, (0., r), (h, r * 0.91), chalk())?;
    ledge(&mut m.stone, foot, 6, h, r, 0.22, chalk())?;
    ring(
        &mut m.metal,
        foot,
        6,
        (h, r * 1.12),
        (height, 0.04),
        slate(),
    )?;
    ring(
        &mut m.metal,
        foot,
        6,
        (height - 0.72, 0.23),
        (height + 0.6, 0.02),
        gold(),
    )?;
    for i in 0..6 {
        let f = Mat4::from_rotation_y(TAU * i as f32 / 6.);
        let at = |y, r| foot + f.transform_vector3(Vec3::new(0., y, r));
        beam(
            &mut m.metal,
            at(h - 3.1, r * 0.8),
            at(h - 0.55, r * 0.8),
            r * 0.28,
            reveal(),
        )?;
        beam(
            &mut m.metal,
            at(h + 0.12, r * 0.98),
            at(height, 0.),
            0.07,
            gold(),
        )?;
    }
    Ok(())
}

/// Three diminishing octagonal drums, with the largest shaft sunk into
/// the roof and the summit a lantern with a gold cage and slate cap.
fn spire(scale: f32) -> EngineResult<Masonry> {
    let mut m = Masonry::default();
    let o = Vec3::ZERO;
    let (a, b, c) = (9.5 * scale, 6.86 * scale, 4.62 * scale);
    tier(&mut m, 8, 0., 20., a, 9.3)?;
    ring(
        &mut m.metal,
        o,
        8,
        (20., a + 0.28),
        (23., b - 0.18),
        slate(),
    )?;
    tier(&mut m, 8, 21., 43., b, 24.5)?;
    ring(&mut m.stone, o, 8, (43., b + 0.1), (46., c - 0.2), chalk())?;
    tier(&mut m, 8, 44., 66., c, 47.5)?;
    ring(
        &mut m.metal,
        o,
        8,
        (66., c + 0.1),
        (69., 2.8 * scale),
        slate(),
    )?;
    for i in 0..8 {
        let u = (i as f32 + 0.5) * TAU / 8.;
        let at = |r: f32, y| Vec3::new(u.sin() * r * scale, y, u.cos() * r * scale);
        let high = i % 2 == 0;
        turret(
            &mut m,
            at(9.2, 0.),
            if high { 32. } else { 26. },
            1.65 * scale,
        )?;
        if high {
            turret(&mut m, at(6.6, 22.), 32., 1.08 * scale)?;
        }
        // Slender flying buttresses carry the upper stages to the outer piers.
        for (r0, y0, r1, y1) in [
            (9.3, 20., 6.4, 28.),
            (6.9, 42., 4.5, 50.),
            (4.7, 64., 2.6, 72.),
        ] {
            beam(&mut m.stone, at(r0, y0), at(r1, y1), 0.52, chalk())?;
            beam(
                &mut m.stone,
                at(r0, y0 - 2.6),
                at(r1, y1 - 1.6),
                0.26,
                chalk(),
            )?;
        }
        beam(&mut m.metal, at(3., 68.), at(3., 76.), 0.5, gold())?;
        beam(&mut m.metal, at(3.2, 76.), at(0.06, 90.), 0.13, gold())?;
    }
    ledge(&mut m.metal, o, 8, 69., 2.95 * scale, 0.44, gold())?;
    ring(
        &mut m.beacon,
        o,
        8,
        (68.8, 2.52 * scale),
        (75.8, 2.52 * scale),
        rgb(255, 199, 97),
    )?;
    ledge(&mut m.metal, o, 8, 72.4, 2.68 * scale, 0.13, gold())?;
    ledge(&mut m.metal, o, 8, 75.8, 3. * scale, 0.54, gold())?;
    ring(&mut m.metal, o, 8, (76., 3.2 * scale), (90., 0.07), slate())?;
    ring(&mut m.metal, o, 8, (88.5, 0.53), (92., 0.018), gold())?;
    Ok(m)
}

/// Re-sheath the temple drum above the hall in gold, with a bright
/// lantern, a raised gallery and seams following the curved copper gores.
fn basilica(radius: f32) -> EngineResult<Masonry> {
    let mut m = Masonry::default();
    let r = radius + 0.32;
    let o = Vec3::ZERO;
    let base = r * 1.6;
    tier(&mut m, 12, 0., base, r, 1.15)?;
    let shell = |i: usize| {
        let t = i as f32 * 1.42 / 9.;
        (base + t.sin() * r * 1.22, t.cos() * r * 1.04)
    };
    for i in 0..9 {
        let (p, q) = (shell(i), shell(i + 1));
        ring(&mut m.metal, o, 24, p, q, rgb(202, 132 + i as u8 * 4, 48))?;
        for j in 0..12 {
            let t = j as f32 * TAU / 12.;
            let rib = |(y, d): (f32, f32)| Vec3::new(d * t.sin(), y, d * t.cos());
            beam(&mut m.metal, rib(p), rib(q), 0.16, rgb(254, 207, 105))?;
        }
    }
    let y = shell(9).0;
    ledge(&mut m.metal, o, 8, y, 1.24, 0.34, gold())?;
    ring(
        &mut m.beacon,
        o,
        8,
        (y, 1.04),
        (y + 2.25, 1.04),
        rgb(253, 172, 78),
    )?;
    ring(&mut m.metal, o, 8, (y + 2.2, 1.55), (y + 5.9, 0.03), gold())?;
    for i in 0..8 {
        let t = i as f32 * TAU / 8.;
        let p = Vec3::new(1.05 * t.sin(), y, 1.05 * t.cos());
        beam(&mut m.metal, p, p + Vec3::Y * 2.35, 0.23, gold())?;
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn port_oak_keeps_opaque_triplanar_grain_on_unmapped_faces() {
        let mut mesh = Mesh::new();
        add_box(&mut mesh, &Mat4::IDENTITY, Vec3::ONE, Color::WHITE).unwrap();
        mesh.set_surface_material(SurfaceMaterial::WOOD);
        // Any wood will do: oak itself is a picture, and unpacking it takes 150 ms.
        let wood = engine::texgen::FacadeLayer::WoodSiding.generate(16);
        finish_oak(&mut mesh, &wood).unwrap();
        let maps = mesh.material_maps().unwrap();
        assert_eq!(mesh.surface_material().profile, 0.);
        assert_eq!(mesh.surface_material().roughness, 1.);
        assert!(maps.triplanar > 0. && maps.normal.is_some() && maps.orm.is_some());
        assert!(mesh
            .albedo()
            .unwrap()
            .rgba
            .chunks_exact(4)
            .all(|p| p[3] == 255));
        for recipe in [
            include_str!("valenport/ships.rs"),
            include_str!("valenport/street.rs"),
        ] {
            assert!(recipe.contains("super::add_oak("));
            assert!(!recipe.contains("SurfaceMaterial::WOOD"));
            assert!(!recipe.contains("MedievalLayer::Oak"));
        }
    }

    #[test]
    fn bastion_turret_rises_from_its_roof_and_finishes_above_the_stone() {
        let mut m = Masonry::default();
        let roof = Vec3::new(7., 13., -2.);
        turret(&mut m, roof, 32., 1.4).unwrap();
        let (base, eaves) = m.stone.bounds().unwrap();
        let (_, finial) = m.metal.bounds().unwrap();
        assert_eq!(base.y, roof.y);
        assert!(eaves.y > roof.y + 26.);
        assert!(finial.y > eaves.y + 5.);
    }
}
