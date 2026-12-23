//! Palaces line the walls in three setbacks. A second, open gallery
//! bridges each side street above its keeper and lanterns.
use super::*;

pub(super) fn build(b: &mut Works<'_>, w: &mut Workshop) -> EngineResult<()> {
    let d = w.dye;
    for s in SIDES {
        for i in 0..9 {
            let z = 120. + 14. * i as f32;
            let p = v(s * 56., 0., z);
            palace(b, w, p, -Vec3::X * s, 2 + ((i + 1) % 3))?;
        }
        for i in 0..3 {
            let x = (14. + 14. * i as f32) * s;
            palace(b, w, v(x, 0., 232.), -Vec3::Z, 4 - i)?;
            palace(b, w, v(x + 6. * s, 0., 119.), Vec3::Z, 3 - i % 2)?;
        }
        let colour = if s < 0. { moon() } else { d.light };
        let axis = Vec3::X * s;
        let centre = v(s * 39., 0., HEART);
        for t in SIDES {
            for (dx, z, h, width) in [(0., 17., 31., 8.), (-6., 30., 20., 5.), (6., 35., 26., 6.)] {
                let foot = centre + axis * dx + Vec3::Z * (t * z);
                tower(b, w, foot, width, h)?;
            }
        }
        bridge(b, w, centre, colour)?;
        for z in [133., 219.] {
            let p = v(s * 16., 0., z);
            tower(b, w, p, 4., 14.)?;
        }
    }
    // A cold star above the last keeper is visible on both return legs.
    let p = v(0., 0., 233.);
    tower(b, w, p, 8., 30.)?;
    eclipse::halo(w, v(0., 13., 228.), Vec3::X, 3.8, moon())
}

fn tower(b: &mut Works<'_>, w: &mut Workshop, foot: Vec3, width: f32, h: f32) -> EngineResult<()> {
    b.solid(foot + Vec3::Y * h * 0.25, v(width, h * 0.5, width));
    pinnacle(w, foot, width, h)
}

fn palace(
    b: &mut Works<'_>,
    w: &mut Workshop,
    p: Vec3,
    out: Vec3,
    floors: i32,
) -> EngineResult<()> {
    let d = w.dye;
    let side = Vec3::Y.cross(out);
    let at = |x, y, z| p + side * x + Vec3::Y * y + out * z;
    let size = |a, h, c| side.abs() * a + Vec3::Y * h + out.abs() * c;
    let height = floors as f32 * 5.2 + 1.;
    let wall = size(13.9, height + 0.6, 10.);
    b.masonry(at(0., height * 0.5 - 0.3, 0.), wall, d.shadow)?;
    let mut rng = Rng::new(hash3(0xbeef, p.x as i64, p.z as i64));
    for level in 0..floors {
        let y = level as f32 * 5.2 + 0.3;
        let face = at(0., y, 5.);
        block(&mut w.cut, face, size(14., 0.46, 2.), 0.24, d.stone)?;
        w.metal
            .add_box(face + out * 1.01, size(13.9, 0.12, 0.15), d.bronze)?;
        for i in -2i32..=2 {
            let sill = face + side * (i as f32 * 2.6) + Vec3::Y * 0.86;
            let head = sill + Vec3::Y * 2.25;
            w.cut.add_box(
                sill + Vec3::Y * 1.06,
                size(1.7, 2.52, 0.31),
                rgb(23, 18, 40),
            )?;
            let roll = rng.range([0., 1.]);
            // Keep the lowest windows behind each service dark enough
            // to read the keeper's sign against them.
            let behind_desk = (p.z - HEART).abs() < 1. && level < 2 && i.abs() < 2;
            if roll < 0.56 && !behind_desk {
                let lit = if roll < 0.1 {
                    rgb(112, 82, 154)
                } else {
                    rgb(182, 105, 58).lerp(rgb(82, 39, 28), roll * 1.6)
                };
                w.light.add_box(
                    sill + out * 0.16 + Vec3::Y * 1.09,
                    size(0.83, 2.06, 0.08),
                    lit,
                )?;
                beam(
                    &mut w.fine,
                    sill + out * 0.24,
                    head + out * 0.24,
                    0.09,
                    d.shadow,
                )?;
            }
            arch(&mut w.cut, head, side * 0.88, 1.14, 0.26, d.stone)?;
        }
    }
    for t in SIDES {
        let pier = at(t * 6.38, 0., 5.);
        b.solid(pier + Vec3::Y * 2., v(1.4, 4., 1.4));
        pinnacle(w, pier, 1.45, height + 5.)?;
    }
    block(
        &mut w.cut,
        at(0., height, 0.),
        size(14., 0.68, 11.8),
        0.68,
        d.ash,
    )?;
    let top = at(0., height + 0.29, 1.);
    pinnacle(w, top, 5.7, 9. + rng.range([0., 3.]))?;
    Ok(())
}

fn bridge(b: &mut Works<'_>, w: &mut Workshop, p: Vec3, c: Color) -> EngineResult<()> {
    let d = w.dye;
    let span = Vec3::Z * 16.5;
    let deck = p + Vec3::Y * 16.;
    block(&mut w.cut, deck, v(6., 0.86, 34.), 0.45, d.stone)?;
    for s in SIDES {
        let offset = Vec3::X * s * 2.71;
        let spring = p + offset + Vec3::Y * 5.7;
        arch(&mut w.cut, spring, span, 10., 1.43, d.ash)?;
        arch(
            &mut w.metal,
            spring + Vec3::X * s * 0.72,
            span,
            10.,
            0.22,
            d.bronze,
        )?;
        for t in SIDES {
            for (z, h) in [(8., 13.), (12.5, 10.8)] {
                let top = deck + offset + Vec3::Z * t * z;
                beam(&mut w.cut, top, top.with_y(h), 0.78, d.stone)?;
            }
        }
        let rail = deck + offset + Vec3::Y * 1.56;
        beam(&mut w.metal, rail - span, rail + span, 0.23, d.bronze)?;
        for i in -11..=11 {
            let a = rail + Vec3::Z * i as f32 * 1.2;
            beam(&mut w.cut, a, a - Vec3::Y * 1.35, 0.29, d.ash)?;
        }
    }
    let ring = p + Vec3::Y * 11.35;
    // The rod carries the ring and, on through it, the lamp in its middle.
    beam(&mut w.metal, ring + Vec3::Y * 0.9, deck, 0.22, d.bronze)?;
    eclipse::halo(w, ring, Vec3::Z, 3.23, c)?;
    b.lamp(ring, c)?;
    Ok(())
}
