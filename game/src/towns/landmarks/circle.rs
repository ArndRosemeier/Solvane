//! The goblin orrery. The gap between pavilions is the approach from town.
//! Only rigid transforms change after preparation, all on the town's existing clock.
use super::{beam, embassy, flywheel, limestone, Art, Motion};
use crate::{
    embassies::{self, HUB},
    land::quad,
};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use std::f32::consts::TAU;

pub(in crate::towns) fn prepare(
    id: &str,
    land: &Continent,
    art: &mut Option<Art>,
) -> EngineResult<()> {
    if id != HUB && !embassies::CITIES.contains(&id) {
        return Ok(());
    }
    let Some(p) = land.orrery() else {
        return Ok(());
    };
    let centre = Vec3::from_array(p);
    let at = Place::new(p[0], p[1], p[2]);
    let art = art.get_or_insert_with(Art::default);
    let mut inlay = Mesh::new();
    for s in embassies::stations(land)
        .into_iter()
        .filter(|s| s.owner() == id)
    {
        art.outpost(|a| embassy::build(a, land, &s))?;
        if s.hub {
            let d = Vec3::from_array(s.feet) - centre;
            spoke(&mut inlay, d.x.atan2(d.z))?;
        }
    }
    if id == HUB {
        art.outpost(|a| instrument(a, land, at))?;
        art.outpost(|a| super::athenaeum::build(a, p))?;
        paving(art, at, &mut inlay)?;
        finish(&mut inlay);
        art.add(inlay, at);
    }
    Ok(())
}

fn gold() -> Color {
    rgb(221, 160, 63)
}
fn bronze() -> Color {
    rgb(130, 72, 37)
}
fn iron() -> Color {
    rgb(53, 61, 64)
}
fn finish(m: &mut Mesh) {
    m.set_surface_material(SurfaceMaterial {
        metallic: 0.56,
        roughness: 0.4,
        ..SurfaceMaterial::METAL.with_variation(42., 2.)
    });
}
fn radial(a: f32) -> Vec3 {
    Vec3::new(a.sin(), 0., a.cos())
}
fn disk(m: &mut Mesh, c: Vec3, n: Vec3, r: f32, h: f32, dye: Color) -> EngineResult<()> {
    let sides = if r > 5. { 72 } else { 16 };
    m.append_translated(&Mesh::cylinder(c, n, r, h, sides, dye)?, Vec3::ZERO)
}

// Inlaid, so no collision obstacle on a spoke.
fn spoke(m: &mut Mesh, a: f32) -> EngineResult<()> {
    let d = radial(a);
    let side = d.cross(Vec3::Y);
    let base = Vec3::Y * 0.056;
    for offset in [-0.29, 0.29] {
        let v = base + side * offset;
        beam(m, v + d * 10.4, v + d * 30., 0.042, gold())?;
    }
    let centre = base + d * 24.;
    for i in 0..8 {
        let b = a + i as f32 * TAU / 8.;
        let axis = radial(b);
        let perp = axis.cross(Vec3::Y);
        let tip = axis * if i % 2 == 0 { 2.1 } else { 1.25 };
        let p = centre + Vec3::Y * 0.031;
        quad(
            m,
            &Mat4::IDENTITY,
            [
                p + axis * 0.1,
                p + axis * 0.52 + perp * 0.24,
                p + tip,
                p + axis * 0.52 - perp * 0.24,
            ],
            Vec3::Y,
            gold(),
        )?;
    }
    disk(m, centre + Vec3::Y * 0.034, Vec3::Y, 0.33, 0.027, bronze())
}

fn paving(art: &mut Art, at: Place, inlay: &mut Mesh) -> EngineResult<()> {
    let mut stone = Mesh::new();
    disk(&mut stone, Vec3::Y * (-0.15), Vec3::Y, 45., 0.34, iron())?;
    for i in 0..18 {
        let r = 9. + 2. * i as f32;
        let n = 36 + (i / 3) * 12;
        let w = TAU / n as f32;
        for k in 0..n {
            let a = (k as f32 + 0.5 * (i % 2) as f32) * w;
            let l = radial(a + 0.014 / r);
            let b = radial(a + w - 0.014 / r);
            let v = Vec3::Y * 0.045;
            let t = ((i * 13 + k * 7 + k * i) % 19) as u8;
            let dye = if i % 5 == 1 {
                rgb(85 + t, 100 + t, 103 + t)
            } else {
                rgb(114 + t, 117 + t, 119 + t)
            };
            quad(
                &mut stone,
                &Mat4::IDENTITY,
                [l * r + v, b * r + v, b * (r + 1.97) + v, l * (r + 1.97) + v],
                Vec3::Y,
                dye,
            )?;
        }
    }
    for radius in [10.5, 11., 21., 27., 29.] {
        let at = |i: usize| radial(i as f32 * TAU / 144.) * radius + Vec3::Y * 0.061;
        for i in 0..144 {
            beam(
                inlay,
                at(i),
                at(i + 1),
                0.045,
                if radius == 11. { bronze() } else { gold() },
            )?;
        }
    }
    limestone(&mut stone)?;
    art.add(stone, at);
    Ok(())
}

fn hoop(r: f32, axis: Vec3, teeth: bool) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let cross = axis.cross(Vec3::Z);
    let point = |i: usize| {
        let a = TAU * i as f32 / 96.;
        Vec3::Z * a.cos() + cross * a.sin()
    };
    for i in 0..96 {
        let (a, b) = (point(i), point(i + 1));
        beam(&mut m, a * r, b * r, 0.145, gold())?;
        beam(&mut m, a * (r + 0.23), b * (r + 0.23), 0.095, bronze())?;
        if i % 2 == 0 {
            beam(
                &mut m,
                a * r,
                a * (r + if teeth && i % 4 == 0 { 0.52 } else { 0.26 }),
                0.09,
                gold(),
            )?;
        }
        if i % 12 == 0 {
            disk(&mut m, a * (r + 0.13), axis, 0.225, 0.28, gold())?;
            disk(&mut m, a * (r + 0.13), axis, 0.145, 0.33, rgb(37, 131, 126))?;
        }
    }
    finish(&mut m);
    Ok(m)
}

fn instrument(art: &mut Art, land: &Continent, at: Place) -> EngineResult<()> {
    let mut granite = Mesh::new();
    let mut metal = Mesh::new();
    for (i, r) in [9.5, 9.1, 8.7, 8.3].into_iter().enumerate() {
        let y = i as f32 * 0.32;
        disk(
            &mut granite,
            Vec3::Y * (0.14 + y),
            Vec3::Y,
            r,
            0.36,
            if i % 2 == 0 { iron() } else { rgb(77, 83, 82) },
        )?;
        disk(
            &mut metal,
            Vec3::Y * (y + 0.28),
            Vec3::Y,
            r + 0.025,
            0.047,
            gold(),
        )?;
    }
    // Overlapping inscribed boxes give a round walk boundary with no square corners.
    for i in 0..8 {
        art.solid(
            Place {
                position: at.position + Vec3::Y * 0.64,
                ..at
            }
            .with_yaw_deg(i as f32 * 22.5),
            Vec3::new(1.82, 0.64, 9.13),
        );
    }
    limestone(&mut granite)?;
    art.add(granite, at);
    let height = 9.6;
    let pivot = Place {
        position: at.position + Vec3::Y * height,
        ..at
    };
    for sign in [-1., 1.] {
        let foot = Vec3::new(0., 1.26, 7.54 * sign);
        let pin = Vec3::new(0., height, 7.54 * sign);
        for side in [-1., 1.] {
            let base = foot + Vec3::X * side * 2.35;
            beam(&mut metal, base, pin, 0.59, bronze())?;
            beam(
                &mut metal,
                base + Vec3::Z * 0.31 * sign,
                pin + Vec3::Z * 0.31 * sign,
                0.14,
                gold(),
            )?;
            disk(&mut metal, base, Vec3::Y, 0.82, 0.59, iron())?;
            art.steam.push(at.position + base + Vec3::Y * 0.4);
        }
        disk(&mut metal, pin, Vec3::Z, 0.53, 1.58, bronze())?;
        disk(&mut metal, pin, Vec3::Z, 0.38, 1.75, gold())?;
        let axle = foot + Vec3::Y * 1.53;
        disk(&mut metal, axle, Vec3::Z, 0.24, 1.52, iron())?;
        art.wheel(
            flywheel(1.46)?,
            Place {
                position: at.position + axle + Vec3::Z * 0.54 * sign,
                ..at
            },
            sign * 11.,
        );
        art.lanterns.push(at.position + pin + Vec3::Z * sign);
    }
    finish(&mut metal);
    art.add(metal, at);
    art.add(hoop(7.21, Vec3::X, true)?, pivot);
    art.animate(
        hoop(6.76, Vec3::new(0.39, 0.921, 0.).normalize(), false)?,
        pivot,
        Motion::Revolve(-1.85),
    );
    art.animate(
        crate::globe::brass(&land.map, 6.)?,
        pivot.with_yaw_deg(solvane_areas::embassies::TOWN_BEARING),
        Motion::Revolve(2.4),
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use solvane_areas::{pockets::PocketPlan, Area};
    use std::sync::Arc;
    #[test]
    #[ignore = "slow: build real terrain, all eighteen embassy halls and the moving instrument"]
    fn the_circle_and_every_return_have_a_level_clear_lane() {
        let data = solvane_base::repo::data();
        let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
        let land = crate::land::game_continent(&data, patch, 8.).unwrap();
        let pockets = PocketPlan::load(&data, "veridia", &land).unwrap();
        let land = land.with_pockets(Arc::new(pockets));
        let gates = embassies::stations(&land);
        assert_eq!(gates.len(), 18);
        for id in std::iter::once(HUB).chain(embassies::CITIES) {
            let mut art = None;
            prepare(id, &land, &mut art).unwrap();
            let art = art.unwrap();
            let cover = crate::space::TownCover::new(art.cover().collect());
            for p in gates.iter().filter(|s| s.owner() == id) {
                let f = Vec3::from_array(p.feet);
                let d = radial(p.yaw.to_radians());
                let end = if p.hub { 28 } else { 10 };
                if !p.hub {
                    // The painting of the city opens beside the lane.
                    let door = Vec3::from_array(crate::host::beside_consulate(p).at);
                    for turn in 0..8 {
                        let around = radial(turn as f32 * std::f32::consts::FRAC_PI_4) * 2.;
                        for y in [0.4, 1.5] {
                            assert!(
                                !cover.blocks(door + Vec3::Y * y, door + around + Vec3::Y * y),
                                "{p:?}"
                            );
                        }
                        let rim = door + around;
                        assert!(
                            (rim.y - land.height(rim.x, rim.z) - 0.12).abs() < 0.3,
                            "{p:?} at {rim:?}"
                        );
                    }
                }
                for side in [-0.9, 0., 0.9] {
                    let at = f + side * d.cross(Vec3::Y);
                    for y in [0.2, 1.5] {
                        let v = at + Vec3::Y * y;
                        assert!(!cover.blocks(v - d, v + d * end as f32), "{p:?}");
                    }
                    for i in -1..=end {
                        let v = at + d * i as f32;
                        let h = land.height(v.x, v.z);
                        assert!((v.y - h - 0.12).abs() < 0.02, "{p:?} at {v:?} ground={h}");
                        assert!(land.water_level(v.x, v.z).is_none(), "{p:?}");
                        assert!(land.embassy_clearance(v.x, v.z, 0.));
                    }
                }
            }
        }
    }
}
