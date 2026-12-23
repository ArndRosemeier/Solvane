//! Two guardians of the same order, distinguished by helm and beard.
//! Carve the large shadow lines first. Hands rest one above the other on
//! the haft, in front of the beard. Dimensions relative to the pedestal.
use super::*;

pub(super) fn build(w: &mut Workshop, p: Vec3, side: f32) -> EngineResult<()> {
    let d = w.dye;
    block(&mut w.cut, p, v(12.4, 8.6, 12.), 1.24, d.shadow)?;
    for (h, width, tall) in [(0.8, 12.85, 0.64), (3.8, 12.94, 0.48), (4.36, 13.2, 0.59)] {
        block(
            &mut w.cut,
            p + Vec3::Y * h,
            v(width, tall, width),
            1.3,
            d.stone,
        )?;
        block(
            &mut w.metal,
            p + Vec3::Y * (h + tall * 0.5),
            v(width + 0.12, 0.12, width + 0.12),
            1.32,
            d.bronze,
        )?;
    }
    for i in -2..=2 {
        w.sigil(p + v(i as f32 * 1.77, 2.38, -6.08), 0.84)?;
    }
    let royal = side > 0.;
    let file = if royal { "royal.glb" } else { "braids.glb" };
    w.statue(file, p + Vec3::Y * 4.64)?;
    regalia(w, p)?;
    crown(w, p + v(0., 29.18, -0.56), royal)?;
    hammer(w, p)
}

/// Keep the ceremonial plate and the deeply fluted robes in the same
/// courses as the great piers, even where an actor wears ordinary mail.
fn regalia(w: &mut Workshop, p: Vec3) -> EngineResult<()> {
    let d = w.dye;
    let at = |x, y, z| p + v(x, y, z);
    let belt = at(0., 17.46, -0.18);
    section(
        &mut w.cut,
        at(0., 7.65, -0.06),
        [10.6, 6.7],
        belt,
        [9.25, 7.28],
        1.56,
        d.stone,
    )?;
    for s in SIDES {
        for i in 0..4 {
            let t = i as f32;
            let x = 0.53 + t * 1.04;
            let z = if i == 3 { -2.92 } else { -3.51 };
            let bottom = at(s * x * 1.16, 7.51 + t * 0.19, z + 0.32);
            let top = at(s * x, 17.67, z - 0.09);
            section(
                &mut w.cut,
                bottom,
                [1.32, 1.08],
                top,
                [1.05, 0.87],
                0.37,
                d.ash,
            )?;
            if i == 2 {
                let edge = v(0., 0., -0.51);
                beam(&mut w.metal, bottom + edge, top + edge, 0.16, d.bronze)?;
            }
        }
        // Three overlapping lames, with a matching chased cuff.
        for i in 0..3 {
            let t = i as f32;
            let q = at((4.83 - t * 0.37) * s, 22.56 + t * 0.98, 0.);
            let width = 4.52 - t * 0.57;
            let depth = 6.53 - t * 0.67;
            section(
                &mut w.cut,
                q,
                [width, depth],
                q + Vec3::Y * 1.36,
                [width - 0.7, depth - 0.8],
                0.89,
                d.stone,
            )?;
            block(
                &mut w.metal,
                q,
                v(width + 0.07, 0.19, depth + 0.07),
                0.9,
                d.bronze,
            )?;
        }
        let (elbow, wrist) = if s < 0. {
            (at(-4.87, 20.91, -1.87), at(-1.33, 20.8, -4.67))
        } else {
            (at(4.85, 21.15, -2.25), at(1.45, 19.38, -4.39))
        };
        let arm = |t| elbow.lerp(wrist, t);
        // The elbow of the mail shirt flares out beneath the plate.
        // Cut the bands from the same taper so they follow the cuff.
        let radius = |t: f32| 1.95 - t * 0.87;
        taper(
            &mut w.cut,
            arm(-0.02),
            arm(0.77),
            radius(-0.02),
            radius(0.77),
            d.stone,
            12,
        )?;
        for t in [0.04, 0.57, 0.71] {
            let r = radius(t) + 0.086;
            taper(&mut w.metal, arm(t), arm(t + 0.04), r, r, d.bronze, 12)?;
        }
    }
    block(&mut w.metal, belt, v(9.56, 0.87, 7.88), 1.62, d.bronze)
}

fn crown(w: &mut Workshop, p: Vec3, royal: bool) -> EngineResult<()> {
    let d = w.dye;
    let height = if royal { 2.45 } else { 1.65 };
    let top = p + Vec3::Y * height;
    taper(&mut w.cut, p, top, 2.76, 2.41, d.stone, 12)?;
    for (q, r) in [(p, 2.79), (top, 2.47)] {
        taper(
            &mut w.metal,
            q - Vec3::Y * 0.03,
            q + Vec3::Y * 0.22,
            r,
            r,
            d.bronze,
            12,
        )?;
    }
    for i in 0..12 {
        let angle = i as f32 * TAU / 12.;
        let ray = v(angle.sin(), 0., -angle.cos());
        let finial = if royal && i % 3 == 0 { 1.88 } else { 0.72 };
        let peak = top + ray * 2.42 + Vec3::Y * finial;
        let foot = p + ray * 2.72;
        taper(&mut w.metal, foot, peak, 0.21, 0.07, d.bronze, 6)?;
    }
    w.sigil(p + v(0., height * 0.55, -2.95), height * 0.64)
}

fn hammer(w: &mut Workshop, p: Vec3) -> EngineResult<()> {
    let d = w.dye;
    let head = p + v(0., 6.87, -4.49);
    let top = head + Vec3::Y * 15.05;
    taper(&mut w.metal, head, top, 0.52, 0.52, d.bronze, 8)?;
    for h in [2., 2.52, 8.55, 9.12, 14.62, 14.94] {
        let a = head + Vec3::Y * h;
        taper(&mut w.metal, a, a + Vec3::Y * 0.26, 0.77, 0.77, d.stone, 8)?;
    }
    block(&mut w.cut, head, v(7.74, 3.6, 3.44), 0.59, d.shadow)?;
    for s in SIDES {
        block(
            &mut w.cut,
            head + Vec3::X * s * 3.54,
            v(1.72, 4.46, 4.05),
            0.38,
            d.stone,
        )?;
        for x in [1.71, 2.53] {
            block(
                &mut w.metal,
                head + Vec3::X * s * x,
                v(0.29, 3.87, 3.83),
                0.13,
                d.bronze,
            )?;
        }
    }
    w.sigil(head - Vec3::Z * 1.81, 1.61)
}
