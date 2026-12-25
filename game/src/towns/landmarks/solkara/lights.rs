//! Two sea marks and their small, aligned copies at the proving ground.
use super::*;

pub(super) fn high(s: &mut Site<'_>, fire: Vec3) -> EngineResult<()> {
    let base = fire - Vec3::Y * 32.;
    let wall = base - Vec3::Y * 6.;
    s.solid(wall, v(22., 26., 18.));
    block(&mut s.basalt, wall, v(22., 26., 18.), rgb(99, 99, 112))?;
    // The pair of carvings read in succession from the bridge and stair.
    for normal in [-Vec3::Z, -Vec3::X] {
        let reach = if normal.z == 0. { 11. } else { 9. };
        let face = base + normal * reach + Vec3::Y * 10.;
        relief::dragon(s, face, normal, 7.8)?;
    }
    for dx in [-10.7, 10.7] {
        for dz in [-8.7, 8.7] {
            let corner = base + v(dx, 0., dz);
            for k in 0..12 {
                let w = 2.42 - (k as f32 * 0.12);
                let p = corner + Vec3::Y * (k as f32 * 2. - 4.);
                block(&mut s.basalt, p, v(w, 1.982, w), rgb(154, 143, 142))?;
            }
            garden::cascade(s, corner + Vec3::Y * 20.875, v(dx, 0., dz).normalize())?;
        }
    }
    for (h, w, rise, dye) in [
        (19.8, 24., 1., rgb(230, 143, 86)),
        (20.8, 22.8, 0.36, oxblood()),
        (21.16, 20.2, 1.08, rgb(209, 99, 57)),
        (22.24, 17.6, 0.58, rgb(248, 180, 95)),
        (22.82, 16., 1.06, oxblood()),
    ] {
        let p = base + Vec3::Y * h;
        s.masonry(p, v(w, rise, w - 4.), dye)?;
        block(
            &mut s.bronze,
            p + Vec3::Y * 0.02,
            v(w + 0.12, 0.115, w - 3.88),
            gold(),
        )?;
    }
    drum(
        &mut s.basalt,
        base + Vec3::Y * 25.,
        Vec3::Y,
        5.3,
        2.6,
        rgb(137, 128, 116),
    )?;
    for i in 0..16 {
        let a = TAU * i as f32 / 16.;
        let p = base + v(a.sin() * 5.21, 25., a.cos() * 5.21);
        drum(&mut s.bronze, p, Vec3::Y, 0.29, 2.5, gold())?;
    }
    bowl(s, fire, 8.4, 17)
}

// A fire above the last roof. Broken pillars below the eaves trace the
// street back down under the water, with a gap on the west for the skiff.
pub(super) fn drowned(s: &mut Site<'_>) -> EngineResult<()> {
    let bottom = s.ground(0., 0.).y.min(-12.) - 6.;
    s.masonry(v(0., bottom, 0.), v(14., -4.1 - bottom, 11.), oxblood())?;
    for k in 0..4 {
        let w = 15. - k as f32 * 2.3;
        let p = v(0., -4.11 + 0.55 * k as f32, 0.);
        s.masonry(p, v(w, 0.55, w - 3.), rgb(185, 87, 48))?;
        block(
            &mut s.bronze,
            p + Vec3::Y * 0.015,
            v(w + 0.15, 0.09, w - 2.85),
            rgb(67, 144, 131),
        )?;
    }
    for i in 0..7 {
        let p = v(10.2, 0., -3.2 + i as f32 * 4.5);
        let y = s.ground(p.x, p.z).y.min(-9.) - 2.;
        let tip = -1.5 - i as f32 * 0.78 - ((i * 3) % 4) as f32 * 0.75;
        s.solid(p.with_y(y), v(1.33, tip - y, 1.33));
        drum(
            &mut s.basalt,
            p.with_y((tip + y) * 0.5),
            Vec3::Y,
            0.78,
            tip - y,
            rgb(153, 162, 135),
        )?;
        drum(
            &mut s.bronze,
            p.with_y(tip),
            Vec3::Y,
            0.87,
            0.21,
            rgb(58, 117, 106),
        )?;
    }
    drum(
        &mut s.basalt,
        v(0., -1.78, 0.),
        Vec3::Y,
        1.68,
        0.76,
        rgb(195, 160, 95),
    )?;
    bowl(s, Vec3::ZERO, 2.25, 29)
}

// `fire` is the visual centre. The beaten dish's radial seams support a
// hot emissive bed even beyond the distance at which particles resolve.
fn bowl(s: &mut Site<'_>, fire: Vec3, r: f32, seed: u32) -> EngineResult<()> {
    let axis = |k: usize| {
        let a = TAU * k as f32 / 32.;
        v(a.sin(), 0., a.cos())
    };
    let rim = fire - Vec3::Y * (0.25 * r);
    let heel = rim - Vec3::Y * (0.46 * r);
    for k in 0..32 {
        let (a, b) = (axis(k), axis(k + 1));
        let p = |n: Vec3| heel + n * (0.46 * r);
        let q = |n: Vec3| rim + n * r;
        quad(
            &mut s.bronze,
            &Mat4::IDENTITY,
            [p(a), p(b), q(b), q(a)],
            (a + b) * 0.46 - Vec3::Y * 1.08,
            if k % 2 == 0 {
                rgb(155, 73, 34)
            } else {
                rgb(107, 53, 42)
            },
        )?;
        beam(&mut s.bronze, p(a), q(a), r * 0.017, gold())?;
        beam(&mut s.bronze, q(a), q(b), r * 0.036, gold())?;
        let n = (a + b).normalize();
        let stud = p(n).lerp(q(n), 0.72);
        drum(&mut s.bronze, stud, n, r * 0.036, r * 0.038, gold())?;
    }
    drum(&mut s.bronze, heel, Vec3::Y, 0.48 * r, 0.09 * r, gold())?;
    drum(
        &mut s.lit,
        rim,
        Vec3::Y,
        0.972 * r,
        0.068 * r,
        rgb(255, 91, 13),
    )?;
    for k in 0..9 {
        let n = axis(k * 13);
        let p = rim + n * (r * (k % 3) as f32 * 0.24);
        let tip = p + (Vec3::Y * (0.28 + 0.042 * (k % 5) as f32) + n * 0.16) * r;
        // Tongues that share a foot are not equally stout.
        let stout = (0.27 + 0.014 * (k / 3) as f32) * r;
        for i in 0..6 {
            let a = axis(i * 5);
            let b = axis((i + 1) * 5);
            quad(
                &mut s.lit,
                &Mat4::IDENTITY,
                [
                    p + a * stout,
                    p + b * stout,
                    tip + b * 0.01 * r,
                    tip + a * 0.01 * r,
                ],
                a + b + Vec3::Y,
                if k % 2 == 0 {
                    rgb(255, 121, 13)
                } else {
                    rgb(255, 63, 9)
                },
            )?;
        }
    }
    let at = s.at.position + rim;
    s.art.emitter(
        ParticleEmitter::flames(at, r * 1.48)
            .with_rate(97.)
            .with_seed(seed),
    );
    s.art.lanterns.push(s.at.position + fire);
    Ok(())
}

pub(super) fn lantern(s: &mut Site<'_>, foot: Vec3) -> EngineResult<()> {
    let c = foot + Vec3::Y * 0.41;
    drum(&mut s.lit, c, Vec3::Y, 0.286, 0.61, rgb(255, 154, 51))?;
    for (h, r) in [(0.064, 0.41), (0.744, 0.42), (0.84, 0.32), (0.94, 0.17)] {
        drum(&mut s.bronze, foot + Vec3::Y * h, Vec3::Y, r, 0.14, gold())?;
    }
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        let n = v(a.sin(), 0., a.cos());
        let p = c + 0.29 * n;
        beam(
            &mut s.bronze,
            p - Vec3::Y * 0.34,
            p + Vec3::Y * 0.34,
            0.035,
            rgb(80, 57, 34),
        )?;
    }
    s.art.lanterns.push(s.at.position + c);
    Ok(())
}

// The practice marks deliberately share a bearing, independently of
// the two real navigation lights that line up only out among the reefs.
fn marks(eye: Vec3) -> [Vec3; 3] {
    let axis = v(0., 0.075, -1.);
    [
        eye + axis * 7.,
        eye + axis * 14.,
        eye + axis * 10. - Vec3::Y * 0.61,
    ]
}

pub(super) fn practice(s: &mut Site<'_>) -> EngineResult<()> {
    let foot = s.ground(-10., 0.);
    let eye = foot + Vec3::Y * 1.65;
    let centre = eye + v(0., 0.15, -2.);
    // The witness looks through a bronze fork. No barrier between the
    // main road and the engraved foot mark. The viewer can step sideways.
    for sign in [-1., 1.] {
        let post = centre + Vec3::X * sign * 0.57;
        let base = s.ground(post.x, post.z) - Vec3::Y * 0.25;
        s.masonry(base, v(0.39, post.y - base.y - 0.45, 0.49), oxblood())?;
        beam(
            &mut s.bronze,
            post - Vec3::Y * 0.48,
            post + Vec3::Y * 0.72,
            0.092,
            gold(),
        )?;
        for i in 0..9 {
            let p = post + Vec3::Y * (i as f32 * 0.125 - 0.36);
            beam(&mut s.bronze, p, p - Vec3::X * sign * 0.17, 0.028, gold())?;
        }
    }
    for i in 0..20 {
        let p = |k: i32| {
            let a = TAU * k as f32 / 20.;
            foot + v(0.94 * a.sin(), 0.04, 0.94 * a.cos())
        };
        beam(&mut s.bronze, p(i), p(i + 1), 0.06, gold())?;
    }
    for (i, fire) in marks(eye).into_iter().enumerate() {
        let support = s.ground(fire.x - 0.67, fire.z) - Vec3::Y * 0.45;
        let h = fire.y - support.y;
        s.masonry(support, v(0.39, h, 0.39), oxblood())?;
        beam(&mut s.bronze, support + Vec3::Y * h, fire, 0.05, gold())?;
        let dye = if i == 2 {
            rgb(93, 34, 18)
        } else {
            rgb(255, 157, 36)
        };
        drum(&mut s.lit, fire, Vec3::Z, 0.115, 0.095, dye)?;
        let size = if i == 2 { 0.12 } else { 0.28 };
        s.art
            .emitter(ParticleEmitter::flames(s.at.position + fire, size).with_seed(51 + i as u32));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_pair_overlaps_at_the_mark_and_separates_one_step_away() {
        let eye = v(-10., 33.65, 0.);
        let [a, b, faint] = marks(eye);
        let gap =
            |p: Vec3, q: Vec3, from: Vec3| (p - from).normalize().distance((q - from).normalize());
        assert!(gap(a, b, eye) < 1e-5);
        assert!(gap(a, faint, eye) > 0.05);
        assert!(gap(a, b, eye + Vec3::X) > 0.06);
    }
}
