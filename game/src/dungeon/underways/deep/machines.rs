//! The works run from a single shaft over the inspection walk. At the
//! bottom of the city the same brass collars feed two pressure drums.
use super::*;
use crate::title::{lathe, Facing};

/// A cast rim and spokes round the shaft. The drive is at rest.
pub(super) fn wheel(r: &mut Room, p: Vec3, radius: f32) -> EngineResult<()> {
    let edge = |i: usize| {
        let d = radial(i, 24);
        p + v(d.x, d.z, 0.) * radius
    };
    for i in 0..24 {
        let a = edge(i);
        let b = edge(i + 1);
        beam(&mut r.metal, a, b, radius * 0.14, bronze())?;
        // Stop the gold trim just short of the bronze end faces.
        beam(
            &mut r.metal,
            a.lerp(b, 0.02) + Z * radius * 0.07,
            b.lerp(a, 0.02) + Z * radius * 0.07,
            radius * 0.036,
            gold(),
        )?;
        if i % 3 == 0 {
            beam(&mut r.metal, p, a, radius * 0.116, bronze())?;
            drum(&mut r.metal, a, Z, radius * 0.049, radius * 0.23, gold())?;
        }
    }
    drum(&mut r.metal, p, Z, radius * 0.23, radius * 0.38, iron())?;
    drum(&mut r.metal, p, Z, radius * 0.131, radius * 0.42, gold())
}

fn pipe(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, dye: Color) -> EngineResult<()> {
    let axis = b - a;
    drum(m, a.lerp(b, 0.5), axis, r, axis.length() + 0.16, dye)?;
    for t in [0.07, 0.93] {
        drum(m, a.lerp(b, t), axis, r * 1.25, 0.19, gold())?;
    }
    Ok(())
}

pub(super) fn drive(r: &mut Room, w: &Warren) -> EngineResult<()> {
    for s in BOTH {
        let p = r.floor(w, 6.6 * s, 6.3)?;
        let size = v(3.42, 1.71, 2.79);
        let base = p + Y * 0.66;
        r.stone.add_box(base, size, marble())?;
        r.solid(base, size);
        for y in [0.24, 1.41] {
            r.stone.add_box(p + Y * y, [3.64, 0.26, 2.94], cream())?;
        }
        let furnace = p + v(0., 0.82, -1.408);
        r.light
            .add_box(furnace, [1.66, 0.74, 0.068], rgb(255, 87, 14))?;
        for i in -3..=3 {
            r.metal.add_box(
                furnace + v(i as f32 * 0.254, 0., -0.049),
                [0.081, 0.79, 0.09],
                iron(),
            )?;
        }
        r.shine(furnace - Z * 0.32, rgb(255, 90, 25), 22., 8.);
        let hub = v(p.x, 5.39, p.z);
        pipe(&mut r.metal, p + Y * 1.48, hub, 0.86, iron())?;
        let roof = r.roof(w, hub)?;
        pipe(&mut r.metal, hub, roof, 0.713, bronze())?;
        for y in [0., 1.24, 3.83] {
            drum(&mut r.metal, hub + Y * y, Y, 0.97, 0.45, iron())?;
            drum(&mut r.metal, hub + Y * (y + 0.14), Y, 0.995, 0.09, gold())?;
        }
        drum(&mut r.metal, hub - Z * 0.73, Z, 0.61, 1.8, bronze())?;
        let wheel_at = hub - Z * 1.58;
        wheel(r, wheel_at, 1.99)?;
        // The two runs of a leather belt follow the rim tangents.
        for side in BOTH {
            r.oak.add_box(
                wheel_at + Y * side * 1.98 - X * s * 3.3,
                [6.6, 0.089, 0.27],
                rgb(95, 65, 57),
            )?;
        }
        let lamp = v(p.x * 0.52, 4.93, p.z);
        beam(&mut r.metal, lamp, lamp + Y * 0.65, 0.071, iron())?;
        r.lantern(lamp, amber(), 0.188)?;
        r.shine(lamp, amber(), 18., 10.);
    }
    pipe(
        &mut r.metal,
        v(-6.6, 5.39, 6.3),
        v(6.6, 5.39, 6.3),
        0.205,
        bronze(),
    )
}

pub(super) fn heart(r: &mut Room, w: &Warren) -> EngineResult<()> {
    for s in BOTH {
        let p = r.floor(w, s * 6.86, -6.72)?;
        let tint = if s < 0. { rgb(255, 75, 27) } else { blue() };
        let base = p + Y * 1.15;
        r.stone.add_box(base, [4.53, 2.72, 4.53], marble())?;
        r.solid(base, v(4.53, 2.72, 4.53));
        for y in [0.28, 2.31] {
            r.stone.add_box(p + Y * y, [4.89, 0.38, 4.89], cream())?;
        }
        drum(&mut r.metal, p + Y * 5.73, Y, 1.98, 6.58, bronze())?;
        let dome = lathe(
            &[
                (2., 8.86),
                (1.96, 9.43),
                (1.54, 10.18),
                (0.85, 10.69),
                (0.35, 10.85),
            ],
            20,
            bronze(),
            Facing::Out,
            &|_, _| true,
        )?;
        r.metal.append_translated(&dome, p)?;
        for (height, radius) in [(2.63, 2.19), (3.1, 2.1), (8.91, 2.13)] {
            let at = p + Y * height;
            drum(&mut r.metal, at, Y, radius, 0.32, gold())?;
            for i in 0..16 {
                let d = radial(i, 16);
                drum(&mut r.metal, at + d * radius, d, 0.078, 0.13, iron())?;
            }
        }
        let vent = p + Y * 10.47;
        let roof = r.roof(w, vent)?;
        pipe(&mut r.metal, vent, roof, 0.51, bronze())?;
        let tap = p + v(0., 4.47, 2.16);
        drum(&mut r.metal, tap, Z, 0.52, 1.34, bronze())?;
        wheel(r, tap + Z * 0.71, 1.35)?;
        let foot = p + v(0., 1.37, 2.31);
        for i in -3..=3 {
            r.light
                .add_box(foot + X * i as f32 * 0.49, [0.29, 1.29, 0.1], tint)?;
        }
        r.shine(foot + Z * 0.26, tint, 42., 11.);
        // The paired colour carries across the two sides of the working
        // aisle. Run the feeds above head height to separate roof intakes.
        let feed = v(p.x, 7.2, p.z + 1.57);
        let elbow = feed + Z * 11.;
        drum(&mut r.light, feed.lerp(elbow, 0.5), Z, 0.46, 11., tint)?;
        for i in 0..6 {
            drum(
                &mut r.metal,
                feed + Z * (0.6 + i as f32 * 2.),
                Z,
                0.59,
                0.33,
                bronze(),
            )?;
        }
        let roof = r.roof(w, elbow)?;
        pipe(&mut r.metal, elbow, roof, 0.57, iron())?;
        r.shine(elbow - Y * 0.48, tint, 61., 13.);
    }
    pipe(
        &mut r.metal,
        v(-5.3, 9., -6.72),
        v(5.3, 9., -6.72),
        0.39,
        gold(),
    )
}
