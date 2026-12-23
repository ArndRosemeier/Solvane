//! Steps, paving and the retaining walls built up against the original face.
//! Shallow relief above the continuous walk keeps the collision slope smooth.
use super::*;
use solvane_base::flat;

pub(super) fn road(m: &mut Casting, p: Vec3, rng: &mut Rng) -> EngineResult<()> {
    for j in -2..=10 {
        for i in -5i32..=5 {
            let a = p - X * (j as f32 * 2.35) + Z * (i as f32 * 2.13);
            let c = [
                rgb(155, 132, 90),
                rgb(77, 99, 81),
                rgb(115, 112, 92),
                rgb(129, 89, 61),
            ][(rng.f32() * 3.99) as usize];
            if i.abs() > 3 && rng.f32() < 0.26 {
                continue;
            }
            m.stone
                .add_box(a - Y * rng.range([0.24, 0.34]), v(2.31, 0.72, 2.1), c)?;
        }
    }
    for k in BOTH {
        let side = Z * k;
        let origin = p + side * 42.;
        buttress(m, origin, rng)?;
        let q = origin + side * 36.;
        buttress(m, q, rng)?;
        for j in 0..5 {
            let f = j as f32;
            let a = origin + X * (17. + f * 4.) + Y * (26. + f * 3.9) + side * (19. + f * 2.);
            let half = v(11., 2.2, 36. - f * 4.4);
            m.stone.add_box(
                a,
                half * 2.,
                if j % 2 == 0 { lava() } else { rgb(138, 85, 58) },
            )?;
            m.stops.push((a, half));
            let cap = half + v(0.325, -1.825, 0.325);
            m.enamel.add_box(a + Y * 2.04, cap * 2., jade())?;
            m.stops.push((a + Y * 2.04, cap));
            for i in 0..9 {
                // The four strands of ivy take up the last metre.
                let along = rng.range([-half.z, half.z - 1.05]);
                let edge = a - X * 11.4 + Y * 2.33 + Z * along;
                ivy(m, edge, rng, Z)?;
                if i % 2 == 0 {
                    let size = v(3.2, rng.range([0.6, 3.8]), 3.3);
                    m.stone.add_box(edge + X * 1.6, size, lava())?;
                    m.stops.push((edge + X * 1.6, size * 0.5));
                }
            }
        }
        for _ in 0..20 {
            let a = p + side * (15. + rng.f32() * 23.) - X * (rng.f32() * 22.);
            let h = rng.range([0.4, 2.6]);
            let (s, c) = rng.range([-0.65, 0.65]).sin_cos();
            let up = Y * c + X * s;
            let half = v(h * 1.5, h, h * 0.84);
            add_turned_box(&mut m.stone, a, [X * c - Y * s, up, Z], half, lava())?;
            // Even the smallest stands higher than a stride.
            m.turned.push((
                Place::new(a.x, a.y, a.z).with_roll_deg((-s).atan2(c).to_degrees()),
                half,
            ));
            for _ in 0..8 {
                let d = X * rng.range([-1., 1.]) + Z * rng.range([-1., 1.]);
                let base = a + d * h;
                rib(
                    &mut m.enamel,
                    [
                        (base, 0.22),
                        (base + Y * h, 0.36),
                        (base + Y * (h + 0.38) + d * 0.8, 0.01),
                    ],
                    rgb(88, 136, 51),
                )?;
            }
        }
        let end = p - X * 19.;
        for d in [1.28, 1.52] {
            beam(
                &mut m.bronze,
                p + side * d + Y * 0.12,
                end + side * d + Y * 0.12,
                0.14,
                gold(),
            )?;
        }
    }
    for r in [1.4, 3.2, 3.72] {
        hoop(
            &mut m.bronze,
            p - X * 22. + Y * 0.145,
            X,
            Z,
            r,
            0.12,
            gold(),
        )?;
    }
    Ok(())
}

fn buttress(m: &mut Casting, foot: Vec3, rng: &mut Rng) -> EngineResult<()> {
    for j in 0..8 {
        let f = j as f32;
        let a = foot + X * (1.9 * f - 10.) + Y * (f * 3.45 + 1.4);
        let half = v(5., 1.91, 4.7 - 0.18 * f);
        m.stone.add_box(a, half * 2., lava())?;
        m.stops.push((a, half));
        let face = a - X * 5.;
        m.enamel.add_box(face, v(0.48, 3.4, 3.6), jade())?;
        for k in BOTH {
            beam(
                &mut m.bronze,
                face - X * 0.31 + Z * k * 1.3 - Y * 1.5,
                face - X * 0.31 - Z * k * 1.3 + Y * 1.5,
                0.26,
                gold(),
            )?;
            ivy(
                m,
                face + Y * 1.9 + Z * (k * 0.95 - 0.5 + rng.range([-0.25, 0.25])) - X * 0.3,
                rng,
                Z,
            )?;
        }
    }
    Ok(())
}

pub(super) fn stair(m: &mut Casting, t: &Terraces, rng: &mut Rng) -> EngineResult<()> {
    for [dx, dz] in &t.climbs {
        let d = X * *dx as f32 + Z * *dz as f32;
        let side = d.cross(Y);
        let n = (t.run() / 0.6).ceil() as usize;
        let step = t.run() / n as f32;
        let drop = (t.summit[1] - t.lowest()) / n as f32;
        // The jade kerbs: one box each, tilted down the whole flight.
        let fall = t.summit[1] - t.lowest();
        let pitch = fall.atan2(t.run());
        for k in BOTH {
            let mid = d * (t.half_m + t.run() * 0.5) - Y * (fall * 0.5 + 0.23) + side * 6.28 * k;
            m.turned.push((
                Place::new(mid.x, mid.y, mid.z)
                    .with_yaw_deg(flat::yaw_of(d))
                    .with_pitch_deg(pitch.to_degrees()),
                v(0.38, 0.85 * pitch.cos(), t.run().hypot(fall) * 0.5),
            ));
        }
        for j in 0..n {
            let a = d * (t.half_m + (j as f32 + 0.5) * step) - Y * (j as f32 + 0.5) * drop;
            for i in -2..=2 {
                let p = a + side * i as f32 * 1.8;
                let c = [
                    rgb(129, 139, 112),
                    rgb(110, 133, 117),
                    rgb(86, 110, 88),
                    rgb(153, 138, 99),
                ][(rng.f32() * 3.99) as usize];
                add_turned_box(
                    &mut m.stone,
                    p - Y * rng.range([0.105, 0.17]),
                    [d, Y, side],
                    v(step * 0.495, 0.255, 0.894),
                    c,
                )?;
            }
            for k in BOTH {
                let p = a + side * 6.28 * k;
                add_turned_box(
                    &mut m.enamel,
                    p - Y * 0.23,
                    [d, Y, side],
                    v(step * 0.5, 0.85, 0.38),
                    jade(),
                )?;
                if j % 22 == 8 {
                    let b = p + side * 0.94 * k;
                    let h = rng.range([2.4, 5.1]);
                    temple::bowl(m, b, h)?;
                    rib(
                        &mut m.bronze,
                        [(b - Y * 1.6, 1.32), (b + Y * 0.6, 1.19)],
                        gold(),
                    )?;
                }
            }
        }
    }
    Ok(())
}
