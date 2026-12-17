//! Fractures, taproots and the fungus that feeds on their light.
use super::*;
use crate::land::fracture::split;

pub(super) fn build(b: &mut Works<'_>, w: &mut Workshop) -> EngineResult<()> {
    b.enclosure(w.dye.shadow)?;
    let mut rock = Mesh::new();
    for row in 0..5 {
        for col in -6..=6 {
            let mut rng = Rng::new(hash3(0x1ce, row, col));
            let x = 11. * col as f32;
            let z = 116. + row as f32 * 27.;
            let h = rng.range([14., 33.]) + 9. * (x * 0.08 + z * 0.04).sin();
            let slab = split(&mut rng, v(x, 42., z), v(11., h, 19.), v(5., 0., 4.));
            slab.draw(&mut rock)?;
        }
    }
    for s in SIDES {
        // Continue the beds down the exposed wall behind the roofs.
        for i in 0..13 {
            let mut rng = Rng::new(hash3(0x24af, i, s as i64));
            let x = s * (4. + i as f32 * 4.8);
            for (p, drift) in [
                (v(x, 0., 239.), v(-s, 0., -4.)),
                (v(s * 64., 0., 118. + 9. * i as f32), v(-s * 4., 0., 1.)),
            ] {
                let foot = p.with_y(rng.range([19., 29.]));
                split(&mut rng, foot, v(6., 48. - foot.y, 6.), drift).draw(&mut rock)?;
            }
        }
        for i in 0..6 {
            let mut rng = Rng::new(hash3(0xbeda, i, s as i64));
            let z = 122. + i as f32 * 21. + rng.range([-3., 3.]);
            let p = v(s * rng.range([28., 46.]), 44., z);
            root(b, w, p, &mut rng, s)?;
        }
        for z in [137., 215.] {
            let p = v(30. * s, 0., z);
            garden(b, w, p)?;
        }
        for z in [161., 191.] {
            garden(b, w, v(13. * s, 0., z))?;
        }
    }
    b.seal_vault(rock)
}

fn root(b: &mut Works<'_>, w: &mut Workshop, p: Vec3, rng: &mut Rng, s: f32) -> EngineResult<()> {
    let length = rng.range([17., 31.]);
    let bend = rng.range([6., 14.]);
    let phase = rng.range([0., TAU]);
    let axis = |t: f32| {
        p + v(
            -s * bend * t + 2.6 * (phase + t * 6.).sin(),
            -length * t,
            3.9 * (phase + t * 5.).cos(),
        )
    };
    let r = |t: f32| 0.19 + 5.9 * (1. - t).powi(2);
    let bark = rgb(89, 64, 87);
    for j in 0..8 {
        let t = j as f32 / 8.;
        let u = t + 0.125;
        let (a, c) = (axis(t), axis(u));
        taper(&mut b.wood, a, c, r(t) * 1.12, r(u), bark, 9)?;
        for k in 0..3 {
            let offset = |q: f32| {
                let angle = phase + k as f32 * TAU / 3. + q * 3.4;
                v(angle.sin(), 0., angle.cos()) * r(q) * 0.92
            };
            let (start, end) = (a + offset(t), c + offset(u));
            taper(
                &mut b.wood,
                start,
                end,
                r(t) * 0.26,
                r(u) * 0.25,
                rgb(116, 84, 108),
                6,
            )?;
            if k == j % 3 {
                let tip = end
                    + v(
                        rng.range([-4., 4.]),
                        -rng.range([2., 6.]),
                        rng.range([-3., 3.]),
                    );
                taper(&mut b.wood, end, tip, r(u) * 0.24, 0.036, bark, 6)?;
                for i in 1..=4 {
                    let cap = end.lerp(tip, i as f32 * 0.16);
                    mushroom(w, cap, rng.range([0.24, 0.59]), moon())?;
                }
            }
        }
    }
    Ok(())
}

fn garden(b: &mut Works<'_>, w: &mut Workshop, p: Vec3) -> EngineResult<()> {
    let d = w.dye;
    let size = v(4., 1.22, 8.);
    let at = p + Vec3::Y * 0.56;
    block(&mut w.cut, at, size, 0.83, d.shadow)?;
    b.solid(at, size);
    block(
        &mut w.metal,
        at + Vec3::Y * 0.51,
        v(4.13, 0.13, 8.13),
        0.83,
        d.bronze,
    )?;
    let mut rng = Rng::new(hash3(0x888, p.x as i64, p.z as i64));
    let c = if p.x < 0. { moon() } else { rgb(255, 154, 89) };
    for _ in 0..33 {
        let base = p + v(rng.range([-1.43, 1.43]), 1.11, rng.range([-3.39, 3.39]));
        let r = rng.range([0.17, 0.69]);
        let cap = base + v(rng.range([-0.25, 0.25]), r * rng.range([1., 3.]), 0.);
        taper(&mut w.cut, base, cap, r * 0.2, r * 0.12, d.ash, 5)?;
        mushroom(w, cap, r, c)?;
    }
    b.illuminate(p + Vec3::Y * 2.6, c, 6., 8.);
    Ok(())
}

fn mushroom(w: &mut Workshop, p: Vec3, r: f32, c: Color) -> EngineResult<()> {
    let h = Vec3::Y * r;
    taper(&mut w.light, p - h * 0.14, p, r * 0.67, r, c, 7)?;
    taper(&mut w.fine, p, p + h * 0.56, r, r * 0.29, w.dye.cloth, 7)
}
