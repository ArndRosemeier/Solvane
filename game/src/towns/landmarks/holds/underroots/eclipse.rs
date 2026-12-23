//! An occulted moon seen from either end of the processional way.
//! Repeat the same construction at the gate and in the two side courts.
use super::*;

pub(super) fn halo(
    w: &mut Workshop,
    p: Vec3,
    across: Vec3,
    r: f32,
    lit: Color,
) -> EngineResult<()> {
    let edge = |i: usize, radius: f32| {
        let (x, y) = (TAU * i as f32 / 64.).sin_cos();
        p + (across * x + Vec3::Y * y) * (radius * r)
    };
    for i in 0..64 {
        beam(&mut w.light, edge(i, 1.), edge(i + 1, 1.), r * 0.042, lit)?;
        beam(
            &mut w.metal,
            edge(i, 1.08),
            edge(i + 1, 1.08),
            r * 0.049,
            w.dye.bronze,
        )?;
        if i % 2 == 0 {
            let outer = if i % 8 == 0 { 1.38 } else { 1.17 };
            taper(
                &mut w.metal,
                // From inside the shining ring: the rays hold both together.
                edge(i, 0.99),
                edge(i, outer),
                r * 0.046,
                r * 0.006,
                w.dye.bronze,
                4,
            )?;
        }
    }
    Ok(())
}

pub(super) fn needle(b: &mut Works<'_>, w: &mut Workshop) -> EngineResult<()> {
    let d = w.dye;
    let centre = v(0., 0., HEART);
    let at = |y| centre + Vec3::Y * y;
    // The foundation doubles as the barrier around the garden.
    let size = v(19., 1.4, 46.);
    b.solid(at(0.6), size);
    block(&mut w.cut, at(0.6), size, 1.2, d.shadow)?;
    for (y, width, depth) in [
        (1.26, 19.1, 46.1),
        (1.54, 16., 42.),
        (2.1, 12., 21.),
        (3.2, 11., 17.),
    ] {
        block(&mut w.cut, at(y), v(width, 1.1, depth), 1.25, d.stone)?;
        block(
            &mut w.metal,
            at(y + 0.46),
            v(width + 0.1, 0.12, depth + 0.1),
            1.25,
            d.bronze,
        )?;
    }
    // A solid blade with deeply recessed flutes. The eclipse is threaded
    // through the tip, leaving the space over its shoulders open.
    let glass = rgb(31, 23, 48);
    section(
        &mut b.metal,
        at(3.6),
        [9., 10.],
        at(26.),
        [4.4, 4.4],
        0.88,
        glass,
    )?;
    section(
        &mut b.metal,
        at(26.),
        [4.4, 4.4],
        at(34.),
        [0.12, 0.12],
        0.88,
        glass,
    )?;
    halo(w, at(25.), Vec3::X, 8.35, rgb(255, 208, 141))?;
    for s in SIDES {
        let z = Vec3::Z * s;
        for t in SIDES {
            let low = at(3.6) + v(3.65 * t, 0., 4.18 * s);
            let high = at(25.8) + v(1.43 * t, 0., 1.45 * s);
            taper(&mut w.metal, low, high, 0.59, 0.09, d.bronze, 6)?;
            let corner = centre + v(t * 7., 1.72, s * 19.);
            pinnacle(w, corner, 1.6, 7.)?;
            let flame = corner + z * 1.14 + Vec3::Y * 2.35;
            taper(
                &mut w.metal,
                flame - Vec3::Y * 2.,
                flame,
                0.26,
                0.62,
                d.bronze,
                8,
            )?;
            taper(
                &mut w.light,
                flame,
                flame + Vec3::Y * 1.28,
                0.48,
                0.035,
                d.light,
                7,
            )?;
            b.illuminate(flame + Vec3::Y * 0.3, d.light, 14., 10.);
        }
        let eye = at(17.) + z * 3.43;
        for t in SIDES {
            let lip = at(11.) + z * 4.27 + Vec3::X * t * 1.18;
            let foot = at(3.6) + z * 5.1;
            beam(&mut w.metal, foot, lip, 0.29, d.bronze)?;
            beam(&mut w.metal, lip, eye, 0.29, d.bronze)?;
        }
        taper(
            &mut w.light,
            at(5.) + z * 4.94,
            at(15.) + z * 3.7,
            0.23,
            0.035,
            moon(),
            6,
        )?;
        for j in -2..=2 {
            let p = at(2.6) + v(s * 6., 0., j as f32 * 3.7);
            pinnacle(w, p, 1.5, 13. - (j as f32).abs() * 3.)?;
        }
    }
    Ok(())
}
