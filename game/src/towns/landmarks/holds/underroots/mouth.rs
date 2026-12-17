//! Descending causeway and the deep nested ribs at the daylight cut.
use super::*;

pub(super) fn build(b: &mut Works<'_>, w: &mut Workshop) -> EngineResult<()> {
    let d = w.dye;
    for s in SIDES {
        b.masonry(v(39. * s, 20., 109.), v(56., 44., 10.), d.shadow)?;
        approach(b, w, s)?;
        for i in 0..6 {
            let x = 16. + 8. * i as f32;
            let h = [42., 31., 35., 21., 27., 19.][i];
            let p = v(s * x, -1., 99.);
            b.solid(p + Vec3::Y * h * 0.25, v(7., h * 0.5, 8.));
            pinnacle(w, p, 7., h)?;
            for t in SIDES {
                let fin = p + v(3.2 * t, 0., -2.9);
                pinnacle(w, fin, 1.52, h * 0.66)?;
            }
            block(
                &mut w.cut,
                p + v(0., 2.2, -0.5),
                v(8., 4.4, 8.),
                0.78,
                d.stone,
            )?;
        }
    }
    // A real lintel between the two wings. Successive setbacks meet
    // under it and leave a continuous clear sightline to the Needle.
    b.masonry(v(0., 35.6, 108.), v(23., 13., 12.), d.shadow)?;
    for i in 0..5 {
        let span = 10.4 + i as f32 * 0.56;
        let z = 109. - i as f32 * 2.;
        let spring = v(0., 12., z);
        let half = Vec3::X * span;
        let rise = 15. + i as f32 * 0.7;
        if i == 0 {
            spandrels(w, spring, half, rise)?;
        }
        arch(&mut w.cut, spring, half, rise, 2.38, d.stone)?;
        arch(
            &mut w.metal,
            spring - Vec3::Z * 1.21,
            half,
            rise,
            0.22,
            d.bronze,
        )?;
        for s in SIDES {
            let top = spring + half * s;
            block(
                &mut w.cut,
                top - Vec3::Y * 6.,
                v(2.4, 12., 2.4),
                0.38,
                d.stone,
            )?;
            block(&mut w.cut, top, v(2.97, 0.7, 2.97), 0.4, d.ash)?;
            let rib = top - Vec3::Z * 1.21;
            beam(&mut w.metal, rib - Vec3::Y * 11., rib, 0.22, d.bronze)?;
        }
    }
    let crest = v(0., 32., 99.);
    eclipse::halo(w, crest, Vec3::X, 4.7, moon())?;
    for s in SIDES {
        let anchor = crest + v(14. * s, 2., 6.);
        beam(
            &mut w.metal,
            anchor,
            crest + Vec3::X * 5. * s,
            0.33,
            d.bronze,
        )?;
        let pier = v(s * 11.4, 0., 112.);
        pinnacle(w, pier, 3.8, 31.)?;
        b.solid(pier + Vec3::Y * 5., v(3.8, 10., 3.8));
        let p = v(s * 8., 20., 112.);
        beam(&mut w.metal, p, p + Vec3::Y * 14., 0.17, d.bronze)?;
        b.lamp(p, moon())?;
    }
    Ok(())
}

fn approach(b: &mut Works<'_>, w: &mut Workshop, s: f32) -> EngineResult<()> {
    let d = w.dye;
    let site = b.site;
    let point = |z| v(s * RAMP_HALF, site.level(z) - site.rise, z);
    for i in 0..6 {
        let z = 10. + 16. * i as f32;
        let p = point(z) + Vec3::X * 1.7 * s - Vec3::Y * 0.76;
        let h = 6.9 + 1.4 * i as f32;
        pinnacle(w, p, 2.9, h)?;
        b.solid(p + Vec3::Y * 2.7, v(2.9, 5.4, 2.9));
        let arm = p + v(-2.87 * s, 5.3, -0.35);
        beam(&mut w.metal, p + Vec3::Y * 4.2, arm, 0.18, d.bronze)?;
        beam(&mut w.metal, p + Vec3::Y * 5.25, arm, 0.18, d.bronze)?;
        b.lamp(arm - Vec3::Y * 1.07, moon())?;
    }
    for i in 0..50 {
        let z = 5. + i as f32 * 1.94;
        let p = point(z);
        let q = point(z + 1.94);
        let rail = Vec3::Y * 1.33;
        beam(&mut w.metal, p + rail, q + rail, 0.17, d.bronze)?;
        beam(&mut w.cut, p, p + rail, 0.28, d.ash)?;
        arch(
            &mut w.fine,
            (p + q) * 0.5 + Vec3::Y * 0.53,
            Vec3::Z * 0.96,
            0.7,
            0.11,
            d.bronze,
        )?;
    }
    Ok(())
}

// Close the aperture above the innermost rib. Both sides follow the
// moulding exactly and overlap the masonry of the lintel and jambs.
fn spandrels(w: &mut Workshop, spring: Vec3, half: Vec3, rise: f32) -> EngineResult<()> {
    for s in SIDES {
        for face in SIDES {
            let normal = Vec3::Z * face;
            let path = rib(spring + normal * 0.68, half * s, rise);
            for edge in path.windows(2) {
                let (a, b) = (edge[0], edge[1]);
                quad(
                    &mut w.cut,
                    &Mat4::IDENTITY,
                    [a, b, b.with_y(30.), a.with_y(30.)],
                    normal,
                    w.dye.stone,
                )?;
            }
        }
        block(
            &mut w.cut,
            spring + v(10.8 * s, 9., 0.),
            v(1.7, 18., 1.4),
            0.14,
            w.dye.stone,
        )?;
    }
    Ok(())
}
