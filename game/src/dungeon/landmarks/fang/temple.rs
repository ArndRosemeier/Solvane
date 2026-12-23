//! The incoming channel sinks through the axle house. It comes back up
//! on the other side of the temple, where even the lamps need tying down.
use super::*;
use solvane_base::flat;

pub(super) fn sanctuary(
    m: &mut Casting,
    flow: &mut Mesh,
    w: &Warren,
    origin: Vec3,
    rng: &mut Rng,
) -> EngineResult<()> {
    let room = |name: &str| {
        w.chamber_spot(name, [0., 0.])
            .map(|(p, _)| Vec3::from_array(p) - origin)
            .map_err(bad)
    };
    let vault = room("sluice_vault")?;
    let hall = room("shed_scales")?;
    let fore = room("forecourt")?;
    let wheel = hoist::wheel(6.6, true)?;
    for k in BOTH {
        let axle = vault + v(7. * k, 6., 12. * k);
        m.bronze.append_translated(&wheel, axle)?;
        rib(
            &mut m.bronze,
            [(axle - X * 4., 0.65), (axle + X * 5., 0.65)],
            gold(),
        )?;
        for a in BOTH {
            let foot = axle + X * a * 3. - Y * 6.;
            rib(
                &mut m.stone,
                [(foot - Y, 1.52), (foot + Y * 6., 1.), (foot + Y * 7., 0.63)],
                lava(),
            )?;
            m.stops.push((foot + Y * 3., v(1., 3.4, 1.)));
        }
        m.stops.push((axle, v(2., 6., 6.5)));
        current::jet(flow, axle + Z * k * 6.42 - Y * 6., Y * 17., X, 3.8)?;
        m.lamps.push((
            axle - X * 5. + Y * 3. - Z * k * 2.,
            rgb(255, 176, 81),
            27.,
            17.,
        ));
        m.lamps.push((axle - X * 2. + Z * k * 8., cold(), 23., 15.));
        m.lamps
            .push((vault + v(12. * k, 5., -k * 5.), warm(), 15., 12.));
        if k > 0. {
            for j in -2..=2 {
                let p = vault + v(17., 8., j as f32 * 4.);
                m.stone.add_box(p, v(2., 19., 3.92), lava())?;
                m.enamel.add_box(p - X * 1.05, v(0.6, 17., 1.78), jade())?;
                hoop(&mut m.bronze, p - X * 1.46, Y, Z, 1.68, 0.26, gold())?;
                if j % 2 == 0 {
                    ivy(m, p - X * 1.42 + Y * 8. - Z * 0.5, rng, Z)?;
                }
            }
            m.stops.push((vault + v(17., 8., 0.), v(1.35, 9., 10.)));
        }
        for i in -1..=1 {
            let n = i as f32;
            // Leave a diagonal aisle from the forecourt to the pool.
            let setback = if i == -1 && k > 0. { 16. } else { 11. };
            pillar(m, hall + v(n * 11., 0., k * setback), 20., rng)?;
            if i != 1 {
                pillar(m, fore + v(n * 8., 0., k * 10.), 15., rng)?;
            }
        }
        pillar(m, vault + v(14. * k, 0., -k * 9.), 21., rng)?;
        for room in [hall, fore, vault - X * (5. * k)] {
            let p = room + Z * (7.5 * k);
            bowl(m, p, 1.65)?;
        }
        let a = hall + Z * k * 8. + Y * 6.;
        m.stone.add_box(a, v(8., 0.85, 3.8), jade())?;
        m.bronze
            .add_box(a - Y * 0.52, v(8.15, 0.22, 3.95), gold())?;
        for i in BOTH {
            let b = a + X * i * 3.;
            chain(m, b, b + X * 2. * i - Y * 6.)?;
            bowl(m, b + Y * 0.4, 1.5)?;
        }
        current::jet(flow, hall + v(13. * k, 0., -k * 6.), Y * 19., X, 2.4)?;
        m.lamps
            .push((hall + v(13. * k, 5., -k * 6.), cold(), 5., 11.));
    }
    let lock = room("jade_locks")?;
    for k in BOTH {
        let q = lock + v(7., 0., -5.) * k;
        pillar(m, q, 14., rng)?;
        bowl(m, q - X * 2. * k, 2.4)?;
    }
    altar(m, rng)
}

pub(super) fn bowl(m: &mut Casting, p: Vec3, h: f32) -> EngineResult<()> {
    let a = p + Y * h;
    rib(
        &mut m.stone,
        [(p - Y * 0.48, 1.04), (p + Y * 0.36, 0.9), (a, 0.62)],
        lava(),
    )?;
    m.stops.push((p + Y * h * 0.5, v(0.82, h * 0.5, 0.82)));
    rib(
        &mut m.bronze,
        [(a - Y * 0.4, 0.6), (a, 1.14), (a + Y * 0.21, 1.18)],
        gold(),
    )?;
    hoop(&mut m.bronze, a + Y * 0.24, X, Z, 1.08, 0.12, iron())?;
    for i in 0..7 {
        let f = i as f32;
        let d = X * f.cos() + Z * f.sin();
        rib(
            &mut m.light,
            [
                (a + d * 0.48, 0.34),
                (a + d * 0.55 + Y * 0.48, 0.27),
                (
                    a + d * 0.32 + X * 0.1 + Y * (0.72 + 0.42 * (f * 7.8).sin()),
                    0.01,
                ),
            ],
            warm(),
        )?;
    }
    m.lamps.push((a + Y * 1.35, warm(), 7.5, 11.));
    Ok(())
}

fn chain(m: &mut Casting, a: Vec3, b: Vec3) -> EngineResult<()> {
    let d = (b - a).normalize();
    for i in 0..14 {
        let p = a.lerp(b, i as f32 / 13.);
        hoop(
            &mut m.bronze,
            p,
            d * 1.95,
            if i % 2 == 0 { Z } else { Z.cross(d) },
            0.15,
            0.088,
            iron(),
        )?;
    }
    Ok(())
}

fn pillar(m: &mut Casting, p: Vec3, h: f32, rng: &mut Rng) -> EngineResult<()> {
    m.stops.push((p + Y * h * 0.5, v(1.7, h * 0.5, 1.7)));
    rib(
        &mut m.stone,
        [
            (p - Y, 2.19),
            (p + Y * 1.5, 1.97),
            (p + Y * 2., 1.4),
            (p + Y * (h - 2.), 1.4),
            (p + Y * h, 2.53),
        ],
        rgb(51, 105, 90),
    )?;
    for f in [1.32, 2.3, h - 2.6, h - 1.6] {
        let a = p + Y * f;
        rib(
            &mut m.bronze,
            [(a - Y * 0.23, 1.9), (a + Y * 0.23, 1.9)],
            gold(),
        )?;
        hoop(&mut m.bronze, a, X, Z, 1.8, 0.14, iron())?;
    }
    let rows = (h - 4.) as i32;
    for j in 0..rows {
        for i in 0..10 {
            if rng.f32() < 0.08 {
                continue;
            }
            let t = (i as f32 + 0.5 * (j % 2) as f32) * TAU / 10.;
            let d = X * t.cos() + Z * t.sin();
            let a = p + Y * (2.85 + j as f32) + d * 1.35;
            let tip = a + d * 0.39 - Y * 0.89;
            rib(
                &mut m.enamel,
                [(a + Y * 0.6, 0.42), (a, 0.57), (tip, 0.04)],
                if rng.f32() < 0.32 {
                    rgb(87, 136, 97)
                } else {
                    jade()
                },
            )?;
            for k in BOTH {
                beam(
                    &mut m.bronze,
                    tip,
                    a + Y.cross(d) * 0.46 * k + d * 0.32,
                    0.057,
                    gold(),
                )?;
            }
        }
    }
    Ok(())
}

fn altar(m: &mut Casting, rng: &mut Rng) -> EngineResult<()> {
    for r in [7., 13., 13.6, 20.] {
        // Half sunk: the drawn floor lies a hand below the summit in places.
        hoop(&mut m.bronze, Vec3::ZERO, X, Z, r, 0.17, gold())?;
    }
    for i in 0..26 {
        let a = TAU * i as f32 / 26.;
        let d = X * a.cos() + Z * a.sin();
        if d.x > 0.95 || d.z < -0.95 || rng.f32() < 0.14 {
            continue;
        }
        let p = d * 25.;
        let h = rng.range([1., 4.]) + 11. * (-d.x).max(0.).powi(5);
        let side = d.cross(Y);
        add_turned_box(
            &mut m.stone,
            p + Y * h * 0.47,
            [d, Y, side],
            v(1.6, h * 0.54, 2.84),
            lava(),
        )?;
        // The slab and the jade post on its inner face, turned with them.
        let at = p - d * 0.455 + Y * h * 0.47;
        m.turned.push((
            Place::new(at.x, at.y, at.z).with_yaw_deg(flat::yaw_of(side)),
            v(2.055, h * 0.54, 2.84),
        ));
        let b = p - d * 1.7;
        beam(&mut m.enamel, b, b + Y * h, 0.81, jade())?;
        for k in BOTH {
            let q = b + side * k * 0.68;
            beam(&mut m.bronze, q, q + Y * h, 0.18, gold())?;
        }
        if h > 7. {
            ivy(m, b + Y * h, rng, side)?;
        }
    }
    for k in BOTH {
        let a = -X * 8. + Z * k * 7.;
        bowl(m, a, 2.3)?;
        chain(m, a + Y * 1.7, a - X * 5. + Y * 8.)?;
    }
    m.lamps.push((-X * 5. + Y * 6., cold(), 9., 19.));
    Ok(())
}
