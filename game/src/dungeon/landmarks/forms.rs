//! The parts every casting is put together from: chamfered bars, round
//! rings, turned pillars, bosses, broken spikes and glowing shards. A plain
//! square bar has no edge that catches the light, so none is drawn here.
use super::*;

/// Bars thinner than this keep their four sides: a chamfer would not show.
const CHAMFERED_FROM: f32 = 0.07;

/// A bar from `a` to `b`, `size` thick, with its long edges and its ends
/// chamfered.
pub(super) fn beam(m: &mut Mesh, a: Vec3, b: Vec3, size: f32, color: Color) -> EngineResult<()> {
    if size < CHAMFERED_FROM {
        return crate::towns::landmarks::beam(m, a, b, size, color);
    }
    let frame = crate::towns::landmarks::span(a, b, 0.0).to_matrix();
    let axis = |v| frame.transform_vector3(v);
    let (x, y, z) = (axis(X), axis(Y), axis(Z));
    let half = size * 0.5;
    let cut = (size * 0.16).min(0.07);
    let mid = (a + b) * 0.5;
    let long = a.distance(b) * 0.5 + 0.0075;
    #[cfg(test)]
    crate::flicker::note(&[mid - z * long, mid + z * long], half);
    // The eight corners of the section, for a half size of `r`.
    let ring = |m: &mut Mesh, along: f32, r: f32| {
        let s = r - cut;
        [(s, -r), (r, -s), (r, s), (s, r), (-s, r), (-r, s), (-r, -s), (-s, -r)]
            .map(|(u, v)| point(m, mid + x * u + y * v + z * along, color))
    };
    let face = cut.min(long * 0.5);
    let rings = [
        ring(m, -long, half - cut * 0.8),
        ring(m, face - long, half),
        ring(m, long - face, half),
        ring(m, long, half - cut * 0.8),
    ];
    let mut held = Vec::with_capacity(4);
    for ring in rings {
        held.push(ring.into_iter().collect::<EngineResult<Vec<_>>>()?);
    }
    for pair in held.windows(2) {
        for i in 0..8 {
            let j = (i + 1) % 8;
            m.add_quad(pair[0][i], pair[0][j], pair[1][j], pair[1][i])?;
        }
    }
    for (ring, near) in [(&held[0], true), (&held[3], false)] {
        for i in 1..7 {
            let [p, q] = if near { [i + 1, i] } else { [i, i + 1] };
            m.add_triangle(ring[0], ring[p], ring[q])?;
        }
    }
    Ok(())
}

fn point(m: &mut Mesh, p: Vec3, color: Color) -> EngineResult<PointId> {
    let id = m.add_point(p)?;
    m.set_point_color(id, color)?;
    Ok(id)
}

/// `c` with its light cut down to `by`.
pub(super) fn dimmed(c: Color, by: f32) -> Color {
    Color {
        r: c.r * by,
        g: c.g * by,
        b: c.b * by,
        ..c
    }
}

fn smooth_point(m: &mut Mesh, p: Vec3, n: Vec3, color: Color) -> EngineResult<PointId> {
    let id = point(m, p, color)?;
    m.set_point_normal(id, n.normalize())?;
    Ok(id)
}

/// A round ring through `a` and `b` (square to each other, one metre long),
/// `r` out from `p` and `w` thick.
pub(super) fn hoop(
    m: &mut Mesh,
    p: Vec3,
    a: Vec3,
    b: Vec3,
    r: f32,
    w: f32,
    col: Color,
) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&[p - (a + b) * r, p + (a + b) * r], w * 0.5);
    let round = if r > 3. {
        64
    } else if r > 0.6 {
        32
    } else {
        20
    };
    let sides = if w > 0.12 { 10 } else { 6 };
    let across = a.cross(b).normalize();
    let mut rings: Vec<Vec<PointId>> = Vec::with_capacity(round);
    for i in 0..round {
        let out = a * (TAU * i as f32 / round as f32).sin() + b * (TAU * i as f32 / round as f32).cos();
        let ring = (0..sides).map(|k| {
            let n = Vec2::from_angle(TAU * k as f32 / sides as f32);
            let n = out * n.x + across * n.y;
            smooth_point(m, p + out * r + n * w * 0.54, n, col)
        });
        rings.push(ring.collect::<EngineResult<_>>()?);
    }
    for i in 0..round {
        let (one, next) = (&rings[i], &rings[(i + 1) % round]);
        for k in 0..sides {
            let l = (k + 1) % sides;
            m.add_quad(one[k], one[l], next[l], next[k])?;
        }
    }
    Ok(())
}

/// A shape turned about the upright through `foot`: `profile` holds
/// (height, radius) from the bottom up, `flutes` grooves run up the parts
/// whose third number is not zero (how deep, in metres).
pub(super) fn turned<const N: usize>(
    m: &mut Mesh,
    foot: Vec3,
    profile: [(f32, f32, f32); N],
    sides: usize,
    color: Color,
) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(
        &[foot + Y * profile[0].0, foot + Y * profile[N - 1].0],
        profile.iter().fold(0., |r, p| p.1.max(r)),
    );
    let ring = |m: &mut Mesh, (h, r, groove): (f32, f32, f32)| {
        (0..sides)
            .map(|k| {
                let d = Vec2::from_angle(TAU * k as f32 / sides as f32);
                let r = r - if k % 2 == 1 { groove } else { 0. };
                point(m, foot + Vec3::new(d.x * r, h, d.y * r), color)
            })
            .collect::<EngineResult<Vec<_>>>()
    };
    let mut under = ring(m, profile[0])?;
    cap(m, &under, false)?;
    for step in &profile[1..] {
        let over = ring(m, *step)?;
        for k in 0..sides {
            let l = (k + 1) % sides;
            m.add_quad(under[l], under[k], over[k], over[l])?;
        }
        under = over;
    }
    cap(m, &under, true)
}

fn cap(m: &mut Mesh, ring: &[PointId], top: bool) -> EngineResult<()> {
    for i in 1..ring.len() - 1 {
        if top {
            m.add_triangle(ring[0], ring[i + 1], ring[i])?;
        } else {
            m.add_triangle(ring[0], ring[i], ring[i + 1])?;
        }
    }
    Ok(())
}

/// A round boss or finial of `r` metres.
pub(super) fn boss(m: &mut Mesh, p: Vec3, r: f32, color: Color) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&[p], r);
    let (sides, rows) = if r > 0.25 { (16, 8) } else { (8, 4) };
    let at = |m: &mut Mesh, row: usize, k: usize| {
        let up = PI * row as f32 / rows as f32;
        let d = Vec2::from_angle(TAU * k as f32 / sides as f32);
        let n = Vec3::new(up.sin() * d.x, -up.cos(), up.sin() * d.y);
        smooth_point(m, p + n * r, n, color)
    };
    let foot = at(m, 0, 0)?;
    let head = at(m, rows, 0)?;
    let mut last: Option<Vec<PointId>> = None;
    for row in 1..rows {
        let ring = (0..sides)
            .map(|k| at(m, row, k))
            .collect::<EngineResult<Vec<_>>>()?;
        for k in 0..sides {
            let l = (k + 1) % sides;
            match &last {
                None => m.add_triangle(foot, ring[k], ring[l])?,
                Some(under) => m.add_quad(under[l], under[k], ring[k], ring[l])?,
            }
        }
        last = Some(ring);
    }
    let ring = last.expect("a boss has rows");
    for k in 0..sides {
        m.add_triangle(head, ring[(k + 1) % sides], ring[k])?;
    }
    Ok(())
}

/// Stone or horn that tapers along `path` (centre, radius), broken in flat
/// faces: no two rings are alike.
pub(super) fn spike(
    m: &mut Mesh,
    path: &[(Vec3, f32)],
    seed: u64,
    color: Color,
) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(
        &path.iter().map(|p| p.0).collect::<Vec<_>>(),
        path.iter().fold(0., |r, p| p.1.max(r)),
    );
    const SIDES: usize = 9;
    const STEPS: usize = 4;
    let mut roll = engine::rng::SplitMix64::new(seed);
    let mut wobble = |by: f32| roll.range(-by, by);
    let turns: [f32; SIDES] = std::array::from_fn(|_| wobble(0.22));
    let mut last: Option<Vec<PointId>> = None;
    let along = (path[path.len() - 1].0 - path[0].0).normalize();
    let side = along.any_orthonormal_vector();
    let other = along.cross(side);
    for (n, pair) in path.windows(2).enumerate() {
        for step in usize::from(n > 0)..=STEPS {
            let t = step as f32 / STEPS as f32;
            let centre = pair[0].0.lerp(pair[1].0, t);
            let r = pair[0].1 + (pair[1].1 - pair[0].1) * t;
            let shelf = 1. + wobble(0.09);
            let ring = (0..SIDES)
                .map(|k| {
                    let a = TAU * (k as f32 + turns[k]) / SIDES as f32;
                    let out = r * shelf * (1. + wobble(0.13));
                    let up = along * wobble(0.24 * r);
                    point(m, centre + (side * a.cos() + other * a.sin()) * out + up, color)
                })
                .collect::<EngineResult<Vec<_>>>()?;
            match &last {
                None => cap_along(m, &ring, false)?,
                Some(under) => {
                    for k in 0..SIDES {
                        let l = (k + 1) % SIDES;
                        m.add_triangle(under[k], under[l], ring[l])?;
                        m.add_triangle(under[k], ring[l], ring[k])?;
                    }
                }
            }
            last = Some(ring);
        }
    }
    cap_along(m, &last.expect("a path has steps"), true)
}

fn cap_along(m: &mut Mesh, ring: &[PointId], end: bool) -> EngineResult<()> {
    for i in 1..ring.len() - 1 {
        if end {
            m.add_triangle(ring[0], ring[i], ring[i + 1])?;
        } else {
            m.add_triangle(ring[0], ring[i + 1], ring[i])?;
        }
    }
    Ok(())
}

/// A six-sided crystal that glows: every face has its own depth of colour,
/// so it reads as cut and not as a lit paper bag.
pub(super) fn shard(m: &mut Mesh, foot: Vec3, tip: Vec3, r: f32, color: Color) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&[foot, tip], r);
    let along = (tip - foot).normalize();
    let side = along.any_orthonormal_vector();
    let other = along.cross(side);
    let neck = foot.lerp(tip, 0.74);
    let at = |c: Vec3, r: f32, k: usize| {
        let a = TAU * k as f32 / 6.;
        c + (side * a.cos() + other * a.sin()) * r
    };
    for k in 0..6 {
        let deep = [0.34, 0.92, 0.5, 0.26, 0.7, 0.42][k];
        let shade = |by: f32| dimmed(color, by);
        let (dark, bright) = (shade(deep * 0.45), shade(deep));
        let [a, b] = [k, k + 1].map(|k| at(foot, r * 0.8, k));
        let [c, d] = [k + 1, k].map(|k| at(neck, r, k));
        let ids = [
            point(m, a, dark)?,
            point(m, b, dark)?,
            point(m, c, bright)?,
            point(m, d, bright)?,
        ];
        m.add_quad(ids[0], ids[1], ids[2], ids[3])?;
        let light = shade((deep * 1.2).min(1.));
        let ids = [
            point(m, d, bright)?,
            point(m, c, bright)?,
            point(m, tip, light)?,
        ];
        m.add_triangle(ids[0], ids[1], ids[2])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The volume a closed mesh encloses: positive when its faces look out.
    fn volume(m: &Mesh) -> f32 {
        let built = m.build_smooth();
        (built.indices.chunks_exact(3))
            .map(|t| {
                let [a, b, c] =
                    [t[0], t[1], t[2]].map(|i| built.positions[i as usize]);
                a.dot(b.cross(c)) / 6.
            })
            .sum()
    }

    #[test]
    fn every_part_faces_outward_and_holds_its_size() {
        let col = rgb(200, 200, 200);
        let near = |got: f32, want: f32| assert!((got / want - 1.).abs() < 0.2, "{got} {want}");
        let mut m = Mesh::new();
        beam(&mut m, Vec3::ZERO, X * 2., 0.5, col).unwrap();
        near(volume(&m), 0.5);
        let mut m = Mesh::new();
        beam(&mut m, Y, Y * 3., 0.5, col).unwrap();
        near(volume(&m), 0.5);
        let mut m = Mesh::new();
        hoop(&mut m, Y, X, Z, 2., 0.4, col).unwrap();
        near(volume(&m), TAU * 2. * PI * 0.216 * 0.216);
        let mut m = Mesh::new();
        turned(&mut m, X, [(0., 1., 0.), (2., 1., 0.)], 24, col).unwrap();
        near(volume(&m), PI * 2.);
        let mut m = Mesh::new();
        boss(&mut m, X, 1., col).unwrap();
        near(volume(&m), PI * 4. / 3.);
        let mut m = Mesh::new();
        spike(&mut m, &[(Vec3::ZERO, 1.), (Y * 4., 1.)], 3, col).unwrap();
        assert!(volume(&m) > 8., "{}", volume(&m));
    }
}
