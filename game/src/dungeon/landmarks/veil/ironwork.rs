//! What the forge city's large things are riveted together from: box girders
//! of plates and straps, cast bodies that flare, chains that sag, posts and
//! tackle. Nothing here is one bare bar.
use super::city::{iron, patina};
use super::*;
use crate::dungeon::landmarks::forms::{beam, hoop, lathe, turned};
use crate::dungeon::landmarks::hewn::{block, SAWN};

/// Bronze that has been handled and heated for ages: brown, going black.
pub(super) fn bronze(rng: &mut Rng) -> Color {
    dimmed(rgb(70, 62, 58), rng.range([0.5, 1.]))
}

/// A box girder from `a` to `b`, `half` across and deep, `back` roughly the
/// way its back looks: plates of their own height and colour, a chord along
/// every edge, and a strap with rivets over every joint and where it begins.
pub(super) fn girder(m: &mut Mesh, a: Vec3, b: Vec3, half: Vec2, back: Vec3, rng: &mut Rng) -> EngineResult<()> {
    const PLATE_M: f32 = 1.5;
    let run = (b - a).normalize();
    let deep = (back - run * back.dot(run)).normalize();
    let side = run.cross(deep);
    let axes = [side, run, deep];
    let long = a.distance(b);
    let n = (long / PLATE_M).round().max(1.);
    let plate = long / n;
    for k in 0..n as usize {
        let mid = a + run * plate * (k as f32 + 0.5);
        let thin = rng.range([0.8, 0.88]);
        block(m, mid, axes, v(half.x * thin, plate * 0.497, half.y * thin), bronze(rng), SAWN, rng)?;
        // A raised field on the faces one sees, now and then a hatch.
        for (n, wide) in [(deep, half.x), (-deep, half.x), (side, half.y), (-side, half.y)] {
            if rng.f32() < 0.55 {
                let out = if n.dot(deep).abs() > 0.5 { half.y } else { half.x };
                let across = n.cross(run);
                let size = v(wide * rng.range([0.34, 0.5]), plate * rng.range([0.2, 0.34]), out * 0.06);
                block(m, mid + n * out * thin, [across, run, n], size, iron(rng), SAWN, rng)?;
            }
        }
        strap(m, a + run * plate * k as f32, axes, half, if k > 0 { 0.13 } else { 0.21 }, rng)?;
    }
    // Two girders that meet end to end have chords of their own thickness.
    let chord = half.min_element() * rng.range([0.27, 0.4]);
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let off = side * x * half.x * 0.86 + deep * z * half.y * 0.86;
        beam(m, a + off, b + off, chord, if rng.f32() < 0.4 { patina(rng) } else { bronze(rng) })?;
    }
    Ok(())
}

/// A band of green bronze round a girder, `tall` up and down from `c`, with its
/// rivets.
fn strap(m: &mut Mesh, c: Vec3, [side, run, deep]: [Vec3; 3], half: Vec2, tall: f32, rng: &mut Rng) -> EngineResult<()> {
    let grow = rng.range([1.1, 1.16]);
    block(m, c, [side, run, deep], v(half.x * grow, tall, half.y * grow), patina(rng), SAWN, rng)?;
    for s in BOTH {
        for x in [-0.55, 0., 0.55] {
            let head = c + deep * s * half.y * grow + side * x * half.x;
            block(m, head, [side, run, deep], Vec3::splat(0.06), iron(rng), SAWN, rng)?;
            let head = c + side * s * half.x * grow + deep * x * half.y;
            block(m, head, [side, run, deep], Vec3::splat(0.06), iron(rng), SAWN, rng)?;
        }
    }
    Ok(())
}

/// A cast body: chamfered rectangles from the bottom up, each (height, half
/// across, half deep) in its colour.
pub(super) fn cast_body(m: &mut Mesh, foot: Vec3, rings: &[([f32; 3], Color)]) -> EngineResult<()> {
    let mut made: Vec<Vec<PointId>> = vec![];
    for &([y, x, z], color) in rings {
        let cut = x.min(z) * 0.22;
        let round = [(x - cut, -z), (x, cut - z), (x, z - cut), (x - cut, z), (cut - x, z), (-x, z - cut), (-x, cut - z), (cut - x, -z)];
        made.push(
            (round.into_iter())
                .map(|(x, z)| {
                    let id = m.add_point(foot + v(x, y, z))?;
                    m.set_point_color(id, color)?;
                    Ok(id)
                })
                .collect::<EngineResult<_>>()?,
        );
    }
    for w in made.windows(2) {
        for k in 0..8 {
            let l = (k + 1) % 8;
            m.add_quad(w[0][l], w[0][k], w[1][k], w[1][l])?;
        }
    }
    for (ring, up) in [(&made[0], false), (&made[made.len() - 1], true)] {
        for k in 1..7 {
            let (a, b) = if up { (k + 1, k) } else { (k, k + 1) };
            m.add_triangle(ring[0], ring[a], ring[b])?;
        }
    }
    Ok(())
}

/// A chain of common links that hangs `sag` metres down between two points.
pub(super) fn slack(m: &mut Mesh, a: Vec3, b: Vec3, sag: f32, rng: &mut Rng) -> EngineResult<()> {
    const LINK: f32 = 0.42;
    let tint = iron(rng);
    let at = |t: f32| a.lerp(b, t) - Y * sag * 4. * t * (1. - t);
    let n = ((a.distance(b) + sag * sag * 2.7 / a.distance(b).max(1.)) / LINK).max(1.) as usize;
    for k in 0..n {
        let (p, q) = (at(k as f32 / n as f32), at((k + 1) as f32 / n as f32));
        let run = (q - p).normalize();
        let side = if run.y.abs() > 0.95 { X } else { run.cross(Y).normalize() };
        let wide = if k % 2 == 0 { side } else { run.cross(side) };
        let (c, half) = ((p + q) * 0.5, p.distance(q) * 0.66);
        for s in BOTH {
            beam(m, c + wide * s * 0.13 - run * half * 0.8, c + wide * s * 0.13 + run * half * 0.8, 0.075, tint)?;
            beam(m, c - wide * 0.17 + run * s * half * 0.8, c + wide * 0.17 + run * s * half * 0.8, 0.092, dimmed(tint, 0.9))?;
        }
    }
    Ok(())
}

/// A chain straight down from `top` for `long` metres, with a pulley where
/// it hangs and a weight and a hook at its end.
pub(super) fn tackle(m: &mut Mesh, top: Vec3, long: f32, rng: &mut Rng) -> EngineResult<()> {
    let a = rng.range([0., TAU]);
    let (x, z) = (v(a.cos(), 0., a.sin()), v(-a.sin(), 0., a.cos()));
    lathe(m, top - x * 0.2, [x, Y], &[(0., 0.42, 0.), (0.08, 0.5, 0.), (0.15, 0.36, 0.), (0.25, 0.36, 0.), (0.32, 0.5, 0.), (0.4, 0.42, 0.)], 14, |_| rgb(74, 62, 54))?;
    beam(m, top + Y * 0.9, top, 0.16, iron(rng))?;
    let end = top - Y * long;
    slack(m, top - Y * 0.3, end, 0., rng)?;
    block(m, end - Y * 0.3, [x, Y, z], v(0.26, 0.38, 0.2), patina(rng), SAWN, rng)?;
    turned(m, end - Y * 1.25, [(0., 0.14, 0.), (0.18, 0.34, 0.), (0.42, 0.3, 0.), (0.62, 0.1, 0.)], 8, iron(rng))
}

/// A post of cast bronze on a square foot, `tall` metres, its front to +z.
pub(super) fn post(m: &mut Mesh, foot: Vec3, [x, z]: [Vec3; 2], tall: f32, rng: &mut Rng) -> EngineResult<()> {
    let axes = [x, Y, z];
    let w = tall * 0.17;
    for (y, half, h) in [(0.06, 1.7, 0.09), (0.2, 1.35, 0.06), (0.55, 1., 0.32), (0.86, 1.3, 0.05), (0.95, 0.95, 0.06)] {
        block(m, foot + Y * tall * y, axes, v(w * half, tall * h, w * half), patina(rng), SAWN, rng)?;
    }
    // A sunken field with a boss on either face.
    for s in BOTH {
        block(m, foot + Y * tall * 0.55 + z * s * w * 1.02, axes, v(w * 0.55, tall * 0.2, w * 0.1), bronze(rng), SAWN, rng)?;
        block(m, foot + Y * tall * 0.6 + z * s * w * 1.12, axes, Vec3::splat(w * 0.22), iron(rng), SAWN, rng)?;
    }
    hoop(m, foot + Y * tall * 0.8, x, z, w * 1.12, w * 0.24, iron(rng))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ironwork_is_closed_and_looks_out() {
        let mut rng = Rng::new(3);
        let (mut one, mut two) = (Mesh::new(), Mesh::new());
        girder(&mut one, Vec3::ZERO, v(1., 6., 2.), Vec2::new(0.6, 0.5), -Z, &mut rng).unwrap();
        let tint = bronze(&mut rng);
        cast_body(&mut two, Vec3::ZERO, &[([0., 2., 1.], tint), ([1., 1., 0.6], tint), ([2., 2.4, 1.1], tint)]).unwrap();
        for m in [one, two] {
            assert!(volume(&m) > 1.);
            assert!(engine::inside_out::find(&m.build()).is_empty());
        }
    }
}
