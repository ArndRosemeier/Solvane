//! The Ironspine builders cut a gate into the seam, then repeat its
//! construction at each crossing. All positions are in the hold frame.
use super::super::stonework::{block, section, Palette, Workshop};
use super::*;
mod founders;
pub(in crate::towns::landmarks) mod mine;
mod mountain;
mod pass;

fn ironspine() -> Palette {
    Palette {
        ash: rgb(147, 154, 164),
        stone: rgb(92, 100, 117),
        shadow: rgb(46, 51, 65),
        bronze: rgb(166, 129, 83),
        cloth: rgb(42, 72, 148),
        light: rgb(247, 164, 85),
    }
}

pub(super) fn build(b: &mut Works<'_>) -> EngineResult<()> {
    let mut shop = Workshop::new(ironspine());
    mountain::build(b)?;
    gate(b, &mut shop)?;
    nave(b, &mut shop)?;
    hearth(b, &mut shop)?;
    pass::build(b, &mut shop)?;
    mine::build(b.art, b.at)?;
    shop.install(b.art, b.at)
}

fn gate(b: &mut Works<'_>, w: &mut Workshop) -> EngineResult<()> {
    let d = w.dye;
    // The full-depth vault runs through the mouth of the cliff. Its
    // opening clears the road all the way to the first cross street.
    w.arch(v(0., 17.8, 94.8), 11., 20.)?;
    b.masonry(v(0., 37., 107.), v(33., 12., 16.), d.shadow)?;
    block(&mut w.cut, v(0., 31.97, 98.), v(32.6, 2.06, 7.), 1., d.stone)?;
    w.arcade(v(0., 33., 96.), 9, 3.3, 1)?;
    for s in SIDES {
        // It ends a hand inside the inner pier, whose side the road passes.
        b.masonry(v(39.05 * s, 17., 109.), v(55.9, 46., 13.), d.shadow)?;
        // The tall inner piers frame the opening, the lower two split
        // the wings into inhabited bays.
        for (x, z, width, h) in [
            (17.2, 99., 12.4, 48.),
            (31., 99., 7.6, 43.),
            (47., 101., 6.2, 36.),
            (61., 102., 6., 32.),
        ] {
            let foot = v(s * x, -4., z);
            b.solid(foot + Vec3::Y * h * 0.5, v(width, h, width));
            w.pier(foot, width, h)?;
            let front = foot - Vec3::Z * (width * 0.5);
            if x > 20. {
                let rod = front + Vec3::Y * (h - 5.);
                w.standard(rod, width * 0.81, h * 0.62)?;
                // A pier's shaft stands back 0.12 of its width under the capital.
                w.brackets(rod, width * 0.62, width * 0.12)?;
                w.sigil(front + Vec3::Y * (h - 1.), width * 0.18)?;
            }
        }
        for (x, count, size) in [(25., 2, 2.4), (39.2, 3, 3.23), (54., 3, 2.76)] {
            let origin = v(s * x, 0., 102.13);
            for j in 0..4 {
                let up = 3.2 + j as f32 * (size * 1.52 + 1.36);
                w.arcade(origin + Vec3::Y * up, count, size, j + count)?;
            }
        }
        let base = v(s * 17.35, 0., 88.);
        b.solid(base + Vec3::Y * 0.15, v(12.4, 9.3, 12.));
        founders::build(w, base, s)?;
    }
    Ok(())
}

fn nave(b: &mut Works<'_>, w: &mut Workshop) -> EngineResult<()> {
    let d = w.dye;
    for z in [151., 200.] {
        w.arch(v(0., 17., z - 4.1), 13.5, 8.2)?;
        for s in SIDES {
            for x in [18. * s, 51. * s] {
                let foot = v(x, -0.65, z);
                b.solid(foot + Vec3::Y * 21., v(9., 42., 9.));
                w.pier(foot, 9., 42.)?;
                let rod = v(x, 28., z - 4.55);
                w.standard(rod, 5.45, 17.4)?;
                w.brackets(rod, 5.45, 1.13)?;
                w.sigil(v(x, 3.2, z - 4.34), 1.3)?;
            }
            w.arcade(v(s * 34.5, 25., z), 6, 4.35, 3)?;
            block(
                &mut w.cut,
                v(s * 34.5, 23.97, z),
                v(27., 2.06, 6.),
                0.7,
                d.stone,
            )?;
            w.arch(v(s * 34.5, 13.2, z - 2.85), 12., 5.7)?;
        }
    }
    for s in SIDES {
        for i in 0..8 {
            let z = 120. + 15. * i as f32;
            if mine::before(s, z) {
                continue;
            }
            let h = 16. + (i % 3) as f32 * 8.;
            b.masonry(v(s * 59., h * 0.5, z), v(7., h, 11.), d.stone)?;
            for k in 0..3 {
                w.light.add_box(
                    [s * 55.45, h - 4., z + k as f32 * 2.5 - 2.5],
                    [0.2, 2.8, 0.52],
                    d.light,
                )?;
            }
        }
        for z in [123., 171., 219.] {
            let p = v(s * 8., 0., z);
            b.solid(p + Vec3::Y, v(2., 3., 2.));
            w.pier(p - Vec3::Y * 0.5, 2., 3.)?;
            b.lamp(p + Vec3::Y * 3.4, d.light)?;
        }
    }
    Ok(())
}

fn hearth(b: &mut Works<'_>, w: &mut Workshop) -> EngineResult<()> {
    let d = w.dye;
    for i in -5i32..=5 {
        let x = i as f32 * 8.;
        let h = 38. - x.abs() * 0.5;
        let foot = v(x, 0., 235.);
        b.masonry(foot + Vec3::Y * h * 0.5, v(7.6, h, 8.), d.stone)?;
        w.arcade(v(x, h - 5., 230.8), 3, 2.5, i.unsigned_abs() as usize)?;
        block(
            &mut w.cut,
            v(x, h - 6., 230.8),
            v(7.88, 1.52, 3.7),
            0.38,
            d.ash,
        )?;
        let p = v(x, 0., 230.82);
        let slit = h - 9.;
        w.cut
            .add_box(p + Vec3::Y * slit * 0.51, v(4., slit, 0.52), d.shadow)?;
        for dx in [-0.74, 0., 0.74] {
            w.light.add_box(
                p + v(dx, slit * 0.52, -0.28),
                v(0.39, slit * 0.84, 0.16),
                rgb(234, 116, 43),
            )?;
        }
        for k in 1..6 {
            w.metal.add_box(
                p + v(0., slit * k as f32 / 6., -0.47),
                v(3.42, 0.42, 0.34),
                d.stone,
            )?;
        }
        if i % 3 == 0 {
            b.illuminate(p - Vec3::Z * 1.2 + Vec3::Y * 4., d.light, 10., 15.);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dressed_arch_respects_the_spring_line_and_span() -> EngineResult<()> {
        for radius in [2.4, 11., 13.5] {
            let at = v(5., 7., 8.);
            let mut w = Workshop::new(ironspine());
            w.arch(at, radius, 6.)?;
            for layer in [&w.cut, &w.metal] {
                let (lo, hi) = layer.bounds().unwrap();
                assert!(lo.is_finite() && hi.is_finite());
                // The feet go a finger into the piers they stand on.
                assert!(lo.y >= at.y - 0.007 * radius && hi.y > at.y + 0.84 * radius);
                assert!(lo.x <= at.x - radius && hi.x >= at.x + radius);
                assert!(lo.z < at.z && hi.z > at.z);
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "slow: imports both actor sculptures through the game model loader"]
    fn stone_founders_stand_on_their_bases_and_clear_the_road() -> EngineResult<()> {
        for file in ["royal.glb", "braids.glb"] {
            let mut w = Workshop::new(ironspine());
            let feet = v(17.35, 4.64, 88.);
            w.statue(file, feet)?;
            let (lo, hi) = w.cut.bounds().unwrap();
            assert!((lo.y - feet.y).abs() < 0.01);
            assert!((hi.y - feet.y - 25.8).abs() < 0.01);
            assert!(lo.x > 11. && hi.x < feet.x + 6.4);
            assert!(lo.z > feet.z - 6.6 && hi.z < feet.z + 4.8);
            assert!((10000..18000).contains(&w.cut.face_count()));
        }
        Ok(())
    }
}
