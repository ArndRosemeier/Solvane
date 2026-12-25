//! Crown the existing sea gate. Everything is registered to the two wall
//! towers, including the uneven bases. The Engine arch owns the opening.
use super::*;
use solvane_base::flat;

pub(super) fn compass(mesh: &mut Mesh, frame: &Mat4, radius: f32) -> EngineResult<()> {
    let point =
        |angle: f32, r: f32, z: f32| Vec3::new(angle.sin() * r, angle.cos() * r, z) * radius;
    for i in 0..32 {
        let a = TAU * i as f32 / 32.;
        let b = TAU * (i + 1) as f32 / 32.;
        quad(
            mesh,
            frame,
            [
                point(a, 0.65, 0.005),
                point(a, 0.71, 0.005),
                point(b, 0.71, 0.005),
                point(b, 0.65, 0.005),
            ],
            Vec3::Z,
            gold(),
        )?;
    }
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        let tip = point(a, if i % 2 == 0 { 1. } else { 0.78 }, 0.01);
        let ridge = point(a, 0.24, 0.06);
        for (side, color) in [(-1., rgb(255, 215, 119)), (1., rgb(170, 104, 39))] {
            let edge = point(a + side * TAU / 16., 0.22, 0.012);
            quad(
                mesh,
                frame,
                [point(a, 0., 0.059), edge, tip, ridge],
                Vec3::Z,
                color,
            )?;
        }
    }
    Ok(())
}

fn cap(m: &mut Masonry, base: Vec3, radius: f32, height: f32) -> EngineResult<()> {
    for (low, high, tint) in [
        // Its underside, in to what it stands on.
        ((0., 0.6), (0., 1.), gold()),
        ((0., 1.), (0.06, 1.), gold()),
        ((0.06, 1.), (0.22, 0.78), rgb(52, 104, 101)),
        ((0.22, 0.78), (0.80, 0.10), rgb(45, 93, 89)),
        ((0.80, 0.10), (0.85, 0.16), gold()),
        ((0.85, 0.16), (1., 0.01), rgb(255, 197, 92)),
    ] {
        ring(
            &mut m.metal,
            base,
            8,
            (low.0 * height, low.1 * radius),
            (high.0 * height, high.1 * radius),
            tint,
        )?;
    }
    for j in 0..8 {
        let a = (j as f32 + 0.5) * TAU / 8.;
        let v = Vec3::new(a.sin(), 0., a.cos()) * radius;
        beam(
            &mut m.metal,
            base + Vec3::Y * height * 0.22 + v * 0.78,
            base + Vec3::Y * height * 0.80 + v * 0.10,
            0.024 * radius,
            gold(),
        )?;
    }
    Ok(())
}

fn tower(m: &mut Masonry, top: Vec3, r: f32) -> EngineResult<()> {
    for (y, lift, edge, color) in [
        (-1.27, 0.17, 0.17, chalk()),
        (-0.88, 0.26, 0.32, chalk()),
        (0.93, 0.22, 0.48, chalk()),
        (1.15, 0.10, 0.53, gold()),
    ] {
        let width = (r + edge) * 2.;
        add_box(
            if y > 1. { &mut m.metal } else { &mut m.stone },
            &Mat4::from_translation(top + Vec3::Y * y),
            Vec3::new(width, lift, width),
            color,
        )?;
    }
    for side in 0..4 {
        let f = Mat4::from_translation(top) * Mat4::from_rotation_y(FRAC_PI_2 * side as f32);
        for i in -3i32..=3 {
            if i.abs() < 2 && side == 0 {
                continue;
            }
            let x = i as f32 * r * 0.3;
            for (y, h, d) in [(-1.95, 0.57, 0.16), (-1.38, 0.45, 0.31)] {
                add_box(
                    &mut m.stone,
                    &(f * Mat4::from_translation(Vec3::new(x, y, r + d * 0.5 - 0.02))),
                    Vec3::new(0.34, h, d + 0.05),
                    chalk(),
                )?;
            }
        }
        let foot = f.transform_point3(Vec3::new(r - 0.22, 1.25, r - 0.22));
        ring(&mut m.stone, foot, 8, (0., 0.42), (0.5, 0.38), chalk())?;
        cap(m, foot + Vec3::Y * 0.5, 0.55, 1.65)?;
    }
    let base = top + Vec3::Y * 1.25;
    ring(
        &mut m.stone,
        base,
        8,
        (0., r * 0.88),
        (0.62, r * 0.88),
        chalk(),
    )?;
    cap(m, base + Vec3::Y * 0.62, r, 3.8)?;
    compass(
        &mut m.metal,
        &Mat4::from_translation(top + Vec3::new(0., -2.95, r + 0.14)),
        0.60,
    )
}

fn lantern(m: &mut Masonry, frame: Mat4) -> EngineResult<Vec3> {
    let point = |y, z| frame.transform_point3(Vec3::new(0., y, z));
    for (a, b) in [
        ((0., -0.1), (0., 1.22)),
        ((-0.72, 0.), (0., 0.82)),
        ((0., 1.), (-0.37, 1.)),
    ] {
        beam(
            &mut m.metal,
            point(a.0, a.1),
            point(b.0, b.1),
            0.076,
            reveal(),
        )?;
    }
    let bulb = point(-0.91, 1.);
    ring(
        &mut m.glass,
        bulb,
        6,
        (-0.31, 0.18),
        (0.28, 0.29),
        rgb(255, 189, 90),
    )?;
    ring(&mut m.metal, bulb, 6, (0.28, 0.37), (0.57, 0.055), gold())?;
    ring(&mut m.metal, bulb, 6, (-0.51, 0.045), (-0.31, 0.25), gold())?;
    for j in 0..6 {
        let a = (j as f32 + 0.5) * TAU / 6.;
        let v = Vec3::new(a.sin(), 0., a.cos());
        beam(
            &mut m.metal,
            bulb - Vec3::Y * 0.31 + v * 0.18,
            bulb + Vec3::Y * 0.28 + v * 0.29,
            0.04,
            reveal(),
        )?;
    }
    Ok(bulb)
}

// Short projecting piers along the inner face of the harbour road.
// Fit the standing stretches, allowing for mitres, doors and tower plinths.
fn buttresses(plan: &TownPlan, at: Place, m: &mut Masonry, art: &mut Art) -> EngineResult<()> {
    use engine::settlement::{town::dist_to_line, town_wall::stretch_stands};
    let (Some(w), Some(lane)) = (&plan.wall, plan.harbour_way()) else {
        return Ok(());
    };
    let local = at.to_matrix().inverse();
    let n = w.ring.len() / 2;
    let corner = |i: usize| Vec2::new(w.ring[i * 2] as f32, w.ring[i * 2 + 1] as f32);
    let mut count = 0;
    for i in 0..n {
        let j = (i + 1) % n;
        let a = corner(i);
        let edge = corner(j) - a;
        let length = edge.length();
        if length < 4. || !stretch_stands(w, i) {
            continue;
        }
        let u = edge / length;
        let yaw = flat::yaw_along_x(u);
        let top = ((w.ring_y[i] + w.ring_y[j]) * 0.5 + w.height) as f32;
        let bays = (length / 5.8).round().max(1.) as usize;
        for k in 0..bays {
            let at_wall = a + edge * ((k as f32 + 0.5) / bays as f32);
            let p = at_wall + u.perp() * (w.thick as f32 * 0.5);
            let x = p.x as f64;
            let z = p.y as f64;
            if p.distance(Vec2::new(at.position.x, at.position.z)) > 72.
                || dist_to_line(&lane.pts, x, z) > 18.
                || w.towers
                    .iter()
                    .any(|t| (t.x - x).hypot(t.z - z) < w.tower_half * 1.5 + 1.)
                || plan
                    .streets
                    .iter()
                    .any(|s| dist_to_line(&s.pts, x, z) < s.width * 0.5 + 1.6)
                || plan
                    .buildings
                    .iter()
                    .any(|b| (b.cx - x).hypot(b.cz - z) < b.hu.hypot(b.hv) + 2.8)
            {
                continue;
            }
            let foot = Place::new(p.x, top - w.height as f32, p.y).with_yaw_deg(yaw);
            let f = foot.to_matrix();
            let h = w.height as f32;
            // Root flowering ivy in the lip of an occasional buttress.
            // Start above the wall base and never project beyond its foot.
            if count % 3 != 1 && h >= 6. {
                let left = count % 2 == 0;
                let tip = Vec3::new(if left { -0.32 } else { 0.32 }, h - 0.22, 0.48);
                blossom(
                    &mut m.foliage,
                    local * f * Mat4::from_translation(tip),
                    (h - 4.5).min(5.1),
                    93 * i as u32 + k as u32,
                )?;
            }
            // Each projecting course contributes the same profile to the
            // prepared stone and to the player's and NPCs' collision.
            for (lo, hi, width, reach, tint) in [
                (-1.6, 1.3, 1.45, 0.87, rgb(205, 183, 148)),
                (1.3, 4.35, 1.18, 0.66, chalk()),
                (4.35, h - 0.18, 0.90, 0.42, chalk()),
            ] {
                let centre = Vec3::new(0., lo, (reach - 0.14) * 0.5);
                let dims = Vec3::new(width, hi - lo, reach + 0.14);
                add_box(
                    &mut m.stone,
                    &(local * f * Mat4::from_translation(centre)),
                    dims,
                    tint,
                )?;
                art.solid(
                    Place {
                        position: f.transform_point3(centre + Vec3::Y * dims.y * 0.5),
                        ..foot
                    },
                    dims * 0.5,
                );
                for (y, rise, lip) in [(hi - 0.33, 0.12, 0.085), (hi - 0.18, 0.18, 0.15)] {
                    add_box(
                        &mut m.stone,
                        &(local * f * Mat4::from_translation(Vec3::new(0., y, reach - 0.10))),
                        Vec3::new(
                            width + lip * 2.,
                            rise + if lip > 0.1 { 0.012 } else { 0. },
                            0.20 + lip,
                        ),
                        chalk(),
                    )?;
                }
            }
            count += 1;
            if count == 18 {
                return Ok(());
            }
        }
    }
    Ok(())
}
pub(super) fn build(plan: &TownPlan, art: &mut Art) -> EngineResult<()> {
    let (Some(w), Some(lane)) = (&plan.wall, plan.harbour_way()) else {
        return Ok(());
    };
    let Some((index, g)) = w
        .gates
        .iter()
        .enumerate()
        .find(|(_, g)| std::ptr::eq(&plan.streets[g.road], lane))
    else {
        return Ok(());
    };
    let at = Place::new(g.x as f32, g.y as f32, g.z as f32)
        .with_yaw_deg((FRAC_PI_2 - g.angle as f32).to_degrees());
    let mut m = Masonry::default();
    buttresses(plan, at, &mut m, art)?;
    let r = w.tower_half as f32;
    for t in &w.towers[2 * index..2 * index + 2] {
        let pos = Vec3::new(t.x as f32, (t.y + w.tower_h) as f32, t.z as f32);
        tower(&mut m, at.to_matrix().inverse().transform_point3(pos), r)?;
        art.solid(
            Place {
                position: pos + Vec3::Y * 1.9,
                ..at
            },
            Vec3::new(r * 0.81, 1.9, r * 0.81),
        );
    }
    let top = w.height as f32 + 1.2;
    let face = w.thick as f32 * 0.5 + 0.6;
    for yaw in [0., 2. * FRAC_PI_2] {
        let f = Mat4::from_rotation_y(yaw);
        let centre = f * Mat4::from_translation(Vec3::new(0., top - 1.82, face + 0.06));
        compass(&mut m.metal, &centre, 1.48)?;
        for side in [-1., 1.] {
            for j in 0..3 {
                let p = |x, y| centre.transform_point3(Vec3::new(x * side, y, 0.));
                let y = (j as f32 - 1.) * 0.25;
                beam(
                    &mut m.metal,
                    p(1.6, y),
                    p(3.28 - y.abs() * 1.8, y * 2.7),
                    0.085,
                    gold(),
                )?;
            }
            let hook =
                f * Mat4::from_translation(Vec3::new(side * (g.half as f32 + 0.65), 5.65, r));
            let pos = lantern(&mut m, hook)?;
            art.lanterns.push(at.to_matrix().transform_point3(pos));
        }
    }
    m.publish(art, at)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gate_details_clear_the_road_and_share_the_market_rose() {
        let mut m = Masonry::default();
        tower(&mut m, Vec3::new(7., 11., 0.), 3.).unwrap();
        lantern(&mut m, Mat4::from_translation(Vec3::new(4.65, 5.65, 3.))).unwrap();
        for mesh in [&m.stone, &m.metal, &m.glass] {
            assert!(mesh.bounds().unwrap().0.y > 4.);
        }
        let mut rose = Mesh::new();
        compass(&mut rose, &Mat4::IDENTITY, 1.).unwrap();
        let (lo, hi) = rose.bounds().unwrap();
        assert!(lo.z >= 0. && hi.z <= 0.061 && rose.face_count() <= 96);
        assert!(include_str!("street.rs").contains("compass(&mut self.canvas"));
    }
}
