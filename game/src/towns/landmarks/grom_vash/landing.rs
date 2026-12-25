//! The Warmaster's hall. Emboss the Iron-Tusks' seal into the lintel and
//! repeat it in ochre on the red standards over and under the canopy.
use super::{beam, patch, Hall};
use engine::prelude::*;
use engine::settlement::{
    building::{house_shape, WallSide},
    town::TownBuilding,
};

/// Two carved hooks enclosing the eye of the forge. Work back from the
/// same local vertices for the painted and hammered versions.
fn seal(h: &mut Hall, centre: Vec3, size: f32, metal: bool) -> EngineResult<()> {
    let gold = rgb(232, 166, 83);
    let at = |x, y| centre + Vec3::new(x, y, 0.) * size;
    for side in [-1., 1.] {
        let map = |(x, y): (f32, f32)| at(x * side, y);
        let edges = [
            [(0., -0.64), (0., -0.34)],
            [(0.33, -0.23), (0.17, -0.16)],
            [(0.39, 0.19), (0.27, 0.10)],
            [(0.34, 0.51), (0.32, 0.45)],
        ];
        for pair in edges.windows(2) {
            let [a, b] = pair[0].map(map);
            let [c, d] = pair[1].map(map);
            let mesh = if metal { &mut h.bronze } else { &mut h.hide };
            patch(mesh, [a, c, d, b], rgb(248, 208, 139))?;
        }
        let mesh = if metal { &mut h.iron } else { &mut h.hide };
        patch(
            mesh,
            [
                // (Split from outer to inner corner: the eye stays open.)
                at(0.18 * side, 0.13),
                at(0., -0.12),
                at(0.09 * side, 0.13),
                at(0., 0.39),
            ],
            gold,
        )?;
    }
    patch(
        &mut h.coals,
        [
            at(0., 0.22),
            at(0.048, 0.13),
            at(0., 0.04),
            at(-0.048, 0.13),
        ],
        rgb(249, 125, 23),
    )?;
    Ok(())
}

fn standard(h: &mut Hall, pin: Vec3, length: f32, width: f32) -> EngineResult<()> {
    let at = |x: f32, y: f32, z: f32| pin + Vec3::new(width * x, -y, -z);
    let brass = rgb(210, 133, 61);
    let red = rgb(170, 38, 21);
    beam(
        &mut h.timber,
        at(-0.61, 0., 0.17),
        at(0.61, 0., 0.17),
        0.12,
        rgb(79, 48, 29),
    )?;
    for side in [-1., 1.] {
        beam(
            &mut h.bronze,
            at(0.46 * side, 0., -0.025),
            at(0.46 * side, 0., 0.24),
            0.105,
            brass,
        )?;
        for (i, c) in [red, brass, red, brass, red].into_iter().enumerate() {
            let t = [0., 0.12, 0.155, 0.79, 0.82, 1.];
            let edge = |k: usize, x: f32| {
                let drop = if k == 5 { (1. - 2. * x) * 0.27 } else { 0. };
                at(side * x, t[k] * length + drop, 0.18 + 0.05 * t[k])
            };
            patch(
                &mut h.hide,
                [edge(i, 0.), edge(i, 0.5), edge(i + 1, 0.5), edge(i + 1, 0.)],
                c,
            )?;
        }
        beam(
            &mut h.hide,
            at(0.47 * side, 0.04, 0.194),
            at(0.47 * side, length, 0.244),
            0.046,
            brass,
        )?;
    }
    seal(h, at(0., length * 0.43, 0.22), width, false)
}

/// Set every piece outside the framed opening, with no freestanding
/// posts on the landing. The two high standards hang off the existing
/// seat_of_rule rods, whose locations Engine does not export separately.
pub(super) fn build(h: &mut Hall, b: &TownBuilding, roof: f32) -> EngineResult<()> {
    let shape = house_shape(b);
    let Some(storey) = shape.storeys.first() else {
        return Ok(());
    };
    let Some(wall) = storey.walls.iter().find(|w| w.id == WallSide::Front) else {
        return Ok(());
    };
    let Some(door) = wall.opens.iter().find(|o| o.door) else {
        return Ok(());
    };
    let at = Vec3::new(0., storey.y0 as f32, storey.front as f32);
    let half = (door.s1 - door.s0) as f32 * 0.5;
    let top = door.t1 as f32;
    frame(h, at, half, top)?;
    for side in [-1., 1.] {
        standard(
            h,
            Vec3::new(2.6 * side, roof - 0.6, -b.hv as f32),
            4.26,
            1.22,
        )?;
    }
    Ok(())
}

fn frame(h: &mut Hall, base: Vec3, half: f32, top: f32) -> EngineResult<()> {
    let at = |x: f32, y: f32, d: f32| base + Vec3::new(x, y, -d);
    let iron = rgb(54, 44, 41);
    let gold = rgb(187, 103, 43);
    let red = rgb(155, 66, 47);
    let span = half + 1.14;
    let lintel = top + 0.24;
    let block = |m: &mut Mesh, x, y, d, w, h, b, c| m.add_box(at(x, y, d), Vec3::new(w, h, b), c);
    // Deep iron beam in a stepped stone hood. The crown and cheek
    // returns sit on both jambs, bridging over the actual door frame.
    block(
        &mut h.iron,
        0.,
        lintel + 0.30,
        0.18,
        2. * span + 0.76,
        0.64,
        0.50,
        iron,
    )?;
    block(
        &mut h.basalt,
        0.,
        lintel + 0.73,
        0.21,
        2. * span + 1.02,
        0.24,
        0.68,
        red,
    )?;
    block(
        &mut h.bronze,
        0.,
        lintel + 0.01,
        0.42,
        2. * span + 0.64,
        0.095,
        0.11,
        gold,
    )?;
    let hub = at(0., lintel + 0.62, 0.58);
    block(
        &mut h.iron,
        0.,
        lintel + 0.62,
        0.345,
        1.45,
        1.22,
        0.44,
        iron,
    )?;
    seal(h, hub, 1.12, true)?;
    for side in [-1., 1.] {
        let x = side * (half + 0.61);
        block(
            &mut h.basalt,
            x,
            lintel * 0.5,
            0.046,
            0.61,
            lintel,
            0.19,
            rgb(95, 74, 63),
        )?;
        // (The lower one into the ground, past the jamb's own foot.)
        for y in [0.181, lintel - 0.17] {
            block(&mut h.basalt, x, y, 0.06, 0.85, 0.38, 0.27, red)?;
            block(&mut h.iron, x, y, 0.19, 0.82, 0.12, 0.052, iron)?;
        }
        for dx in [-0.20, 0.20] {
            beam(
                &mut h.bronze,
                at(x + dx, 0.37, 0.14),
                at(x + dx, lintel - 0.37, 0.14),
                0.055,
                gold,
            )?;
        }
        for j in 0..3 {
            block(
                &mut h.bronze,
                x,
                lintel * (j as f32 + 1.) * 0.25,
                0.15,
                0.17,
                0.17,
                0.055,
                gold,
            )?;
        }
        // Curved sockets echo the two tall tusks high on the keep.
        super::crown::tusk(
            h,
            Mat4::from_translation(at(x, lintel + 0.67, 0.33)),
            side,
            1.23,
        )?;
        for j in 0..4 {
            block(
                &mut h.bronze,
                side * (0.89 + j as f32 * 0.32),
                lintel + 0.32,
                0.43,
                0.115,
                0.115,
                0.08,
                gold,
            )?;
        }
        standard(h, at(side * (span + 0.62), lintel + 0.43, 0.), 2.66, 1.09)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn iron_tusk_lintel_spans_the_opening_without_filling_it() {
        for (half, top) in [(0.525, 2.35), (0.79, 3.52)] {
            let mut h = Hall::new();
            frame(&mut h, Vec3::ZERO, half, top).unwrap();
            let mut count = 0;
            for m in [&h.iron, &h.timber, &h.basalt, &h.bronze, &h.coals, &h.hide] {
                count += m.face_count();
                let (lo, hi) = m.bounds().unwrap();
                assert!(lo.y >= -0.01 && hi.y < 6. && lo.z > -0.75);
                for p in &m.build().positions {
                    assert!(p.y > top + 0.1 || p.x.abs() > half + 0.12);
                }
            }
            assert!(count < 700, "{count}");
        }
    }
}
