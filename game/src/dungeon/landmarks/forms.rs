//! The parts every casting is put together from: chamfered bars, round
//! rings, turned pillars, bosses, broken spikes and glowing shards. A plain
//! square bar has no edge that catches the light, so none is drawn here.
use super::*;

/// Bars thinner than this keep their four sides: a chamfer would not show.
const CHAMFERED_FROM: f32 = 0.07;

/// A bar from `a` to `b`, `size` thick, with its long edges and its ends
/// chamfered.
pub(crate) fn beam(m: &mut Mesh, a: Vec3, b: Vec3, size: f32, color: Color) -> EngineResult<()> {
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
        [
            (s, -r),
            (r, -s),
            (r, s),
            (s, r),
            (-s, r),
            (-r, s),
            (-r, -s),
            (-s, -r),
        ]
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

pub(crate) fn point(m: &mut Mesh, p: Vec3, color: Color) -> EngineResult<PointId> {
    let id = m.add_point(p)?;
    m.set_point_color(id, color)?;
    Ok(id)
}

/// `c` with its light cut down to `by`.
pub(crate) fn dimmed(c: Color, by: f32) -> Color {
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
pub(crate) fn hoop(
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
        let out =
            a * (TAU * i as f32 / round as f32).sin() + b * (TAU * i as f32 / round as f32).cos();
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
pub(crate) fn turned<const N: usize>(
    m: &mut Mesh,
    foot: Vec3,
    profile: [(f32, f32, f32); N],
    sides: usize,
    color: Color,
) -> EngineResult<()> {
    lathe(m, foot, [Y, X], &profile, sides, |_| color)
}

/// [`turned`] about any axis: `axes` are the axis and a direction square to
/// it, both one metre long, and `color` is asked for every side.
pub(crate) fn lathe(
    m: &mut Mesh,
    foot: Vec3,
    axes: [Vec3; 2],
    profile: &[(f32, f32, f32)],
    sides: usize,
    color: impl Fn(usize) -> Color,
) -> EngineResult<()> {
    let [axis, side] = axes;
    let other = side.cross(axis);
    #[cfg(test)]
    crate::flicker::note(
        &[foot + axis * profile[0].0, foot + axis * profile[profile.len() - 1].0],
        profile.iter().fold(0., |r, p| p.1.max(r)),
    );
    skinned(m, [profile.len(), sides], color, |i, k| {
        let (h, r, groove) = profile[i];
        let d = Vec2::from_angle(TAU * k as f32 / sides as f32);
        let r = r - if k % 2 == 1 { groove } else { 0. };
        foot + side * (d.x * r) + axis * h + other * (d.y * r)
    })
}

/// A closed skin over `rings` rings of `sides` points each, one over the other:
/// `at` is asked where the point of a ring and a side lies, the sides against
/// the clock seen from the last ring's end.
pub(crate) fn skinned(
    m: &mut Mesh,
    [rings, sides]: [usize; 2],
    color: impl Fn(usize) -> Color,
    at: impl Fn(usize, usize) -> Vec3,
) -> EngineResult<()> {
    let ring = |m: &mut Mesh, i: usize| (0..sides).map(|k| point(m, at(i, k), color(k))).collect::<EngineResult<Vec<_>>>();
    let mut under = ring(m, 0)?;
    cap(m, &under, false)?;
    for i in 1..rings {
        let over = ring(m, i)?;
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

/// Points along a half round or pointed arch from one spring to the other:
/// `half` across, `rise` up, `point` 0 for round and 1 for lancet.
pub(crate) fn arc_line(n: usize, half: f32, rise: f32, point: f32) -> Vec<(f32, f32)> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let a = PI * (1. - t);
            let (x, y) = (a.cos(), a.sin());
            // A lancet: each side is a quarter of a wider circle.
            let u = 1. - x.abs();
            let sharp = 1. - (1. - u).powf(1.55);
            (x * half, rise * (y + (sharp - y) * point))
        })
        .collect()
}

/// A living root or a vine along `path` (middle, radius): it bends smoothly
/// through every point and is round. `gnarl` (0 to 1) swells and furrows it,
/// darker in the furrows and mossy on top, as old wood is.
pub(crate) fn root<const N: usize>(
    m: &mut Mesh,
    path: [(Vec3, f32); N],
    gnarl: f32,
    color: Color,
) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&path.map(|p| p.0), path.iter().fold(0., |r, p| p.1.max(r)));
    let thick = path.iter().fold(0f32, |r, p| p.1.max(r));
    let sides = if thick > 0.3 {
        10
    } else if thick > 0.1 {
        6
    } else {
        4
    };
    // Long finely stepped paths need fewer points between their own.
    let parts = if N > 40 { 1 } else { 3 };
    let at = |i: isize| path[i.clamp(0, N as isize - 1) as usize];
    let spots: Vec<(Vec3, f32)> = (0..(N - 1) * parts + 1)
        .map(|k| {
            let (i, t) = ((k / parts) as isize, (k % parts) as f32 / parts as f32);
            let [a, b, c, d] = [i - 1, i, i + 1, i + 2].map(at);
            let bend = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| {
                b + (c - a) * (0.5 * t)
                    + (a * 2. - b * 5. + c * 4. - d) * (0.5 * t * t)
                    + (b * 3. - a - c * 3. + d) * (0.5 * t * t * t)
            };
            (bend(a.0, b.0, c.0, d.0), b.1 + (c.1 - b.1) * t)
        })
        .collect();
    let moss = rgb(94, 118, 62);
    let mut across = (spots[1].0 - spots[0].0)
        .any_orthogonal_vector()
        .normalize();
    let mut along = 0.;
    let mut under: Vec<PointId> = vec![];
    for (k, &(p, r)) in spots.iter().enumerate() {
        let [before, after] =
            [k.saturating_sub(1), (k + 1).min(spots.len() - 1)].map(|k| spots[k].0);
        let way = (after - before).normalize_or(Y);
        across =
            (across - way * across.dot(way)).normalize_or(way.any_orthogonal_vector().normalize());
        let up = way.cross(across);
        along += (p - before).length();
        let ring = (0..sides)
            .map(|j| {
                let a = TAU * j as f32 / sides as f32;
                // Furrows that wind round it, and knots along it.
                let furrow = (3. * a + along * 0.55 / thick.max(0.2)).cos();
                let knot = (along * 1.7 / thick.max(0.2) + a).sin();
                let out = across * a.cos() + up * a.sin();
                let shade = 1. + gnarl * (0.2 * furrow - 0.12);
                let mut c = dimmed(color, shade);
                let green = gnarl * ((out.y - 0.45) * 1.4 + 0.3 * knot).clamp(0., 0.7);
                c = c.lerp(moss, green);
                point(
                    m,
                    p + out * r * (1. + gnarl * (0.13 * furrow + 0.07 * knot)),
                    c,
                )
            })
            .collect::<EngineResult<Vec<_>>>()?;
        if k == 0 {
            cap(m, &ring, true)?;
        } else {
            for j in 0..sides {
                let l = (j + 1) % sides;
                m.add_quad(under[j], under[l], ring[l], ring[j])?;
            }
        }
        under = ring;
    }
    cap(m, &under, false)
}

/// A mushroom's cap with its rim round `p`: a smooth dome over gills that
/// run up to the stem, both paler towards the rim.
pub(super) fn toadstool(
    dome: &mut Mesh,
    p: Vec3,
    r: f32,
    [heart, rim, gills]: [Color; 3],
) -> EngineResult<()> {
    const SIDES: usize = 20;
    #[cfg(test)]
    crate::flicker::note(&[p, p + Y * r * 0.5], r);
    let ring = |m: &mut Mesh, out: f32, h: f32, c: Color| {
        (0..SIDES)
            .map(|i| {
                let a = i as f32 * TAU / SIDES as f32;
                // The rim waves and is a little torn, the middle is round.
                let wave = out * out * out;
                let reach = out * (1. + 0.08 * wave * (5. * a).sin());
                let d = X * a.cos() + Z * a.sin();
                point(
                    m,
                    p + (d * reach + Y * (h + 0.07 * wave * (3. * a).cos())) * r,
                    c,
                )
            })
            .collect::<EngineResult<Vec<_>>>()
    };
    // From the crown down over the rim and in along the gills.
    let steps = [
        (0.1, 0.46, 0.),
        (0.34, 0.43, 0.1),
        (0.6, 0.34, 0.3),
        (0.82, 0.21, 0.6),
        (0.96, 0.08, 0.9),
        (1., 0., 1.),
        (0.94, -0.05, 1.),
        (0.6, -0.02, 0.45),
        (0.2, -0.16, 0.),
    ];
    let mut over = vec![];
    for (k, (out, h, pale)) in steps.into_iter().enumerate() {
        let c = if k < 6 {
            heart.lerp(rim, pale)
        } else {
            gills.lerp(rim, pale)
        };
        let next = ring(dome, out, h, c)?;
        if k == 0 {
            cap(dome, &next, true)?;
        } else {
            for i in 0..SIDES {
                let j = (i + 1) % SIDES;
                dome.add_quad(over[i], over[j], next[j], next[i])?;
            }
        }
        over = next;
    }
    cap(dome, &over, false)
}

/// A round boss or finial of `r` metres.
pub(crate) fn boss(m: &mut Mesh, p: Vec3, r: f32, color: Color) -> EngineResult<()> {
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
pub(crate) fn spike(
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
                    point(
                        m,
                        centre + (side * a.cos() + other * a.sin()) * out + up,
                        color,
                    )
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
pub(crate) fn shard(m: &mut Mesh, foot: Vec3, tip: Vec3, r: f32, color: Color) -> EngineResult<()> {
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

/// The volume a closed mesh encloses: positive when its faces look out.
#[cfg(test)]
pub(crate) fn volume(m: &Mesh) -> f32 {
    let built = m.build_smooth();
    (built.indices.chunks_exact(3))
        .map(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| built.positions[i as usize]);
            a.dot(b.cross(c)) / 6.
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let mut m = Mesh::new();
        root(
            &mut m,
            [(Vec3::ZERO, 1.), (Y * 2., 1.), (Y * 4., 1.)],
            0.,
            col,
        )
        .unwrap();
        near(volume(&m), PI * 4. * 0.94);
        let mut m = Mesh::new();
        toadstool(&mut m, Y, 1., [col; 3]).unwrap();
        near(volume(&m), 0.92);
    }
}
