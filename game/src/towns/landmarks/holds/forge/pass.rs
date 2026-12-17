//! The approach breaks into short open-sided spans with a fire at
//! each landing. Gaps between spans keep the shoulders accessible.
use super::*;

pub(super) fn build(b: &mut Works<'_>, w: &mut Workshop) -> EngineResult<()> {
    let site = b.site;
    for s in SIDES {
        for z in [12., 36., 60., 84.] {
            let at = |t: f32| v(s * 7.58, site.level(t) - site.rise, t);
            let p = at(z);
            b.solid(p + Vec3::Y, v(2.48, 3.8, 2.48));
            brazier(b, w, p)?;
            let a = at(z - 11.);
            let end = at(z - 1.17);
            parapet(b, w, a, end)?;
        }
        // Break up the square outer corners of the vault with a split
        // buttress of slanted rock. The high peaks tuck into the roof.
        for i in 0..8 {
            let t = i as f32;
            let x = (62.8 + 3.1 * t) * s;
            let z = 95. + (t * 3.1 + s).sin() * 6. + (t * 1.7).cos() * 6.;
            let h = 38. + (t * 2.7).sin() * 11. + s * 4.;
            let base = v(x, -9., z);
            let ledge = v(x + 5.4 * s, h * 0.49, z + 4.);
            let colour = rgb(89, 91, 97);
            section(&mut b.rock, base, [9., 20.], ledge, [8., 12.], 2., colour)?;
            section(
                &mut b.rock,
                ledge - Vec3::Y * 3.,
                [9., 16.],
                v(x + 1.6 * s, h, z + 9.),
                [5., 11.],
                1.2,
                colour,
            )?;
        }
    }
    Ok(())
}

fn parapet(b: &mut Works<'_>, w: &mut Workshop, a: Vec3, end: Vec3) -> EngineResult<()> {
    let d = w.dye;
    b.solid((a + end) * 0.5, v(1.28, 5., end.z - a.z));
    for (dy, r) in [(-0.15, 1.3), (0.54, 0.42), (1.54, 0.36)] {
        let off = Vec3::Y * dy;
        beam(&mut w.cut, a + off, end + off, r, d.stone)?;
    }
    let off = Vec3::Y * 1.74;
    beam(&mut w.metal, a + off, end + off, 0.095, d.bronze)?;
    for i in 0..=8 {
        let foot = a.lerp(end, i as f32 / 8.);
        let width = if i == 0 { 0.82 } else { 0.27 };
        block(
            &mut w.cut,
            foot + Vec3::Y * 0.91,
            v(width, 1.73, width),
            width * 0.19,
            d.ash,
        )?;
    }
    Ok(())
}

fn brazier(b: &mut Works<'_>, w: &mut Workshop, p: Vec3) -> EngineResult<()> {
    let d = w.dye;
    w.pier(p - Vec3::Y, 2.48, 3.98)?;
    let bowl = p + Vec3::Y * 2.92;
    let rim = bowl + Vec3::Y * 0.85;
    taper(&mut w.metal, bowl, rim, 0.78, 1.87, d.shadow, 12)?;
    taper(
        &mut w.metal,
        rim,
        rim + Vec3::Y * 0.18,
        1.89,
        1.94,
        d.bronze,
        12,
    )?;
    let coal = rim + Vec3::Y * 0.19;
    taper(
        &mut w.light,
        coal,
        coal + Vec3::Y * 0.12,
        1.69,
        1.42,
        rgb(242, 101, 31),
        12,
    )?;
    for k in 0..12 {
        let a = k as f32 * TAU / 12.;
        let dir = v(a.cos(), 0., a.sin());
        let lip = coal + dir * 1.75;
        beam(&mut w.metal, bowl + dir * 0.7, lip, 0.15, d.bronze)?;
        taper(
            &mut w.metal,
            lip,
            lip + Vec3::Y * 0.51,
            0.126,
            0.046,
            d.shadow,
            5,
        )?;
    }
    let at = b.at.to_matrix().transform_point3(coal);
    let seed = (p.z * 17. + p.x) as u32;
    b.art.emitter(
        ParticleEmitter::flames(at, 2.17)
            .with_rate(35.)
            .with_seed(seed),
    );
    b.illuminate(coal + Vec3::Y * 0.63, d.light, 13., 14.);
    Ok(())
}
