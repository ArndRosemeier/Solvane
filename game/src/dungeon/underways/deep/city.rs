//! The stonework hangs from the cave roof in the towers. The same
//! window bays stand upright on Procession Way under the old toll arch.
use super::*;

pub(super) fn towers(r: &mut Room, w: &Warren) -> EngineResult<()> {
    for (x, z, h, scale) in [(-4.6, -2., 6.2, 1.), (5.2, 3.8, 4.7, 0.72)] {
        let p = v(x, h, z);
        let roof = r.roof(w, p)?;
        let top = p + Y * scale * 8.;
        drum(
            &mut r.stone,
            top.lerp(roof, 0.5),
            Y,
            2.4 * scale,
            top.distance(roof) + 0.4,
            marble(),
        )?;
        for (height, radius) in [(1.74, 0.96), (4.38, 1.77), (7.02, 2.64)] {
            let at = p + Y * height * scale;
            drum(&mut r.stone, at, Y, radius * scale, 2.73 * scale, cream())?;
            drum(
                &mut r.metal,
                at + Y * 1.25 * scale,
                Y,
                (radius + 0.19) * scale,
                0.26 * scale,
                gold(),
            )?;
            for i in 0..8 {
                let d = radial(i, 8);
                let centre = at + d * radius * scale;
                let arch = centre + Y * 0.49 * scale;
                drum(&mut r.light, arch, d, 0.261 * scale, 0.08 * scale, amber())?;
                crate::dungeon::add_turned_box(
                    &mut r.light,
                    centre,
                    [d, Y, d.cross(Y)],
                    v(0.055, 0.51, 0.257) * scale,
                    amber(),
                )?;
                let mullion = centre + d * 0.064 * scale;
                beam(
                    &mut r.metal,
                    mullion - Y * 0.54 * scale,
                    mullion + Y * 0.77 * scale,
                    0.041 * scale,
                    iron(),
                )?;
                let q = at + radial(i * 2 + 1, 16) * radius * scale;
                drum(&mut r.stone, q, Y, 0.13 * scale, 2.57 * scale, marble())?;
            }
        }
        let lamp = p - Y * 0.31;
        drum(&mut r.metal, p + Y * 0.21, Y, 0.48, 0.67, bronze())?;
        r.lantern(lamp, amber(), 0.24)?;
        r.shine(lamp, amber(), 68., 13.);
        for d in [X, -X, Z, -Z] {
            let a = top + d * scale * 2.52;
            let b = r.roof(w, a + d * 2.84)?;
            chain(&mut r.metal, a, b)?;
            for p in [a, b] {
                drum(&mut r.metal, p, b - a, 0.47, 0.51, gold())?;
            }
        }
    }
    Ok(())
}

fn chain(m: &mut Mesh, a: Vec3, b: Vec3) -> EngineResult<()> {
    // The alternate links show their narrow edge from either approach.
    let axis = (b - a).normalize();
    let spans = (a.distance(b) / 0.88).ceil() as usize;
    let u = axis.cross(Z).normalize_or(X);
    let v = axis.cross(u);
    for i in 0..spans {
        let centre = a.lerp(b, (i as f32 + 0.5) / spans as f32);
        let side = if i % 2 == 0 { u } else { v };
        let path: [_; 9] = std::array::from_fn(|j| {
            let d = radial(j, 8);
            (centre + side * d.x * 0.212 + axis * d.z * 0.545, 0.073)
        });
        rib(m, path, if i % 3 == 0 { bronze() } else { iron() })?;
    }
    Ok(())
}

/// Keystone and voussoirs follow a single opening, including at the broken
/// aqueduct. Keep the two springers on the same level above both feet.
pub(super) fn arch(
    r: &mut Room,
    p: Vec3,
    axis: Vec3,
    span: f32,
    thick: f32,
    dye: Color,
) -> EngineResult<()> {
    for i in 0..19 {
        let (s, c) = ((i as f32 + 0.5) * std::f32::consts::PI / 19.).sin_cos();
        let outward = axis * c + Y * s;
        let size = if i == 9 { thick * 0.77 } else { thick * 0.50 };
        // The blocks overlap at the intrados. Step their faces along the arch.
        let depth = thick * if i % 2 == 0 { 0.61 } else { 0.63 };
        crate::dungeon::add_turned_box(
            &mut r.stone,
            p + outward * span,
            [axis * s - Y * c, outward, axis.cross(Y)],
            v((span + thick * 0.38) * 0.083, size, depth),
            if i == 9 {
                cream()
            } else {
                dye.lerp(marble(), (i % 3) as f32 * 0.09)
            },
        )?;
    }
    Ok(())
}

pub(super) fn boulevard(r: &mut Room, w: &Warren) -> EngineResult<()> {
    for s in BOTH {
        let p = r.floor(w, 12.6, 5.4 * s)?;
        let top = v(p.x, 4.16, p.z);
        drum(
            &mut r.stone,
            p.lerp(top, 0.5),
            Y,
            0.69,
            top.y - p.y + 0.4,
            marble(),
        )?;
        r.solid(p.lerp(top, 0.5), v(1.48, top.y - p.y + 0.41, 1.48));
        for h in [0.35, 3.82] {
            let centre = p + Y * h;
            r.stone.add_box(centre, [1.78, 0.61, 1.78], cream())?;
            r.metal
                .add_box(centre + Y * 0.14, [1.86, 0.095, 1.86], gold())?;
        }
        let cloth = top - X * 0.97;
        r.oak
            .add_box(cloth, [0.076, 3.82, 1.16], rgb(28, 107, 169))?;
        for side in BOTH {
            let end = cloth + Z * side * 0.59;
            beam(&mut r.metal, end - Y * 1.91, end + Y * 1.91, 0.06, gold())?;
            beam(
                &mut r.metal,
                end + Y * 1.91,
                top + Y * 0.09,
                0.064,
                bronze(),
            )?;
        }
        let at = cloth - X * 0.44 - Y * 0.48;
        beam(&mut r.metal, top, at + Y * 0.52, 0.064, iron())?;
        beam(&mut r.metal, at, at + Y * 0.53, 0.044, gold())?;
        r.lantern(at, amber(), 0.217)?;
        r.shine(at, amber(), 24., 10.);
    }
    arch(r, v(12.6, 4.16, 0.), Z, 5.4, 1.16, marble())?;
    for (x, z, fingers, order) in [(-5.85, 10.6, 2, 1), (6.55, -8.7, 3, 2), (-5.6, -10.9, 1, 3)] {
        let p = r.floor(w, x, z)?;
        let lamp = super::warder(
            p,
            -z.signum(),
            fingers,
            order,
            &mut r.stone,
            &mut r.metal,
            &mut r.light,
        )?;
        r.solid(p + Y * 0.78, v(2., 1.91, 2.));
        r.shine(lamp, amber(), 23., 11.);
    }
    Ok(())
}

/// Three excise officials hold their count aloft and lanterns below it.
pub(crate) fn warder(
    p: Vec3,
    facing: f32,
    fingers: usize,
    order: usize,
    stone: &mut Mesh,
    metal: &mut Mesh,
    light: &mut Mesh,
) -> EngineResult<Vec3> {
    let towards = Z * facing;
    let left = Y.cross(towards);
    let base = p + Y * 0.78;
    stone.add_box(base, [2., 1.91, 2.], marble())?;
    stone.add_box(base - Y * 0.38, [2.08, 0.22, 2.08], rgb(57, 134, 137))?;
    for i in 0..order {
        let marker =
            base + Y * 0.19 + towards * 1.013 + left * (i as f32 - (order - 1) as f32 * 0.5) * 0.37;
        metal.add_box(marker, [0.164, 0.52, 0.084], gold())?;
    }
    for y in [0.13, 1.64] {
        stone.add_box(p + Y * y, [2.32, 0.31, 2.32], cream())?;
    }
    let head = p + Y * 4.92;
    rib(
        stone,
        [
            (p + Y * 1.74, 0.97),
            (p + Y * 2.56, 0.76),
            (p + Y * 3.68, 0.52),
            (p + Y * 4.3, 0.78),
            (p + Y * 4.62, 0.23),
        ],
        cream(),
    )?;
    stone.append_translated(&Mesh::ball(head, 0.439, marble())?, Vec3::ZERO)?;
    drum(metal, head + Y * 0.21, Y, 0.47, 0.12, gold())?;
    stone.add_box(head + towards * 0.42, [0.094, 0.18, 0.16], cream())?;
    let high = p + Y * 5.31 + left * 1.27 + towards * 0.22;
    let low = p + Y * 3.88 - left * 1.24 + towards * 0.35;
    for (s, hand) in [(1., high), (-1., low)] {
        rib(
            stone,
            [
                (p + Y * 4.27 + left * s * 0.5, 0.31),
                (p + Y * 4.11 + left * s * 1.1, 0.23),
                (hand, 0.143),
            ],
            marble(),
        )?;
        stone.add_box(hand, [0.41, 0.26, 0.32], cream())?;
    }
    for i in 0..fingers {
        let base = high + left * (i as f32 - (fingers - 1) as f32 * 0.5) * 0.157;
        beam(
            stone,
            base,
            base + Y * (0.66 - i as f32 * 0.06),
            0.107,
            cream(),
        )?;
    }
    let lamp = low - Y * 0.88;
    beam(metal, low, lamp, 0.058, gold())?;
    lantern(metal, light, lamp, amber(), 0.244)?;
    Ok(lamp)
}
