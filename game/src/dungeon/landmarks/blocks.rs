//! Big rough building stuff for the castings: hewn blocks with broken edges,
//! clusters of six-sided basalt, heaps and chains.
use super::*;
use solvane_areas::noise::Rng;

/// A hewn block round `c`: `half` along `axes`, its edges cut back by `cut`
/// and its corners knocked about, so no two are alike.
pub(super) fn block(
    m: &mut Mesh,
    c: Vec3,
    axes: [Vec3; 3],
    half: Vec3,
    cut: f32,
    rng: &mut Rng,
    color: Color,
) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(
        &[c - axes[1] * half.y, c + axes[1] * half.y],
        half.x.max(half.z),
    );
    let cut = cut.min(half.min_element() * 0.45);
    // Eight corners, each cut into three points: one on every face.
    let mut held = [[None; 3]; 8];
    for (i, corner) in held.iter_mut().enumerate() {
        let s = Vec3::new(
            if i & 1 == 0 { -1. } else { 1. },
            if i & 2 == 0 { -1. } else { 1. },
            if i & 4 == 0 { -1. } else { 1. },
        );
        let deep = cut * rng.range([0.6, 1.5]);
        for (k, p) in corner.iter_mut().enumerate() {
            let mut at = s * half;
            for j in 0..3 {
                if j != k {
                    at[j] -= s[j] * deep;
                }
            }
            let p3 = c + axes[0] * at.x + axes[1] * at.y + axes[2] * at.z;
            let id = m.add_point(p3)?;
            m.set_point_color(id, color)?;
            *p = Some((id, p3));
        }
    }
    let at = |i: usize, k: usize| held[i][k].expect("every corner is cut");
    // Every face looks away from the middle.
    let mut face = |ring: &[(PointId, Vec3)]| -> EngineResult<()> {
        let middle = ring.iter().map(|p| p.1).sum::<Vec3>() / ring.len() as f32;
        let n = (ring[1].1 - ring[0].1).cross(ring[2].1 - ring[0].1);
        let out = n.dot(middle - c) > 0.;
        for i in 1..ring.len() - 1 {
            let (a, b) = if out { (i, i + 1) } else { (i + 1, i) };
            m.add_triangle(ring[0].0, ring[a].0, ring[b].0)?;
        }
        Ok(())
    };
    for k in 0..3 {
        let (u, v) = (1 << ((k + 1) % 3), 1 << ((k + 2) % 3));
        for side in [0, 1 << k] {
            face(&[
                at(side, k),
                at(side | u, k),
                at(side | u | v, k),
                at(side | v, k),
            ])?;
        }
        // The four edges along axis k.
        let (a, b) = ((k + 1) % 3, (k + 2) % 3);
        for i in [0, u, v, u | v] {
            let j = i | 1 << k;
            face(&[at(i, a), at(j, a), at(j, b), at(i, b)])?;
        }
    }
    for i in 0..8 {
        face(&[at(i, 0), at(i, 1), at(i, 2)])?;
    }
    Ok(())
}

impl Casting {
    /// A hewn block of stone, square to the casting, that stops walkers.
    pub(super) fn stone_block(
        &mut self,
        c: Vec3,
        half: Vec3,
        rng: &mut Rng,
        color: Color,
    ) -> EngineResult<()> {
        block(&mut self.stone, c, [X, Y, Z], half, 0.12, rng, color)?;
        self.stops.push((c, half));
        Ok(())
    }

    /// A timber (or anything else of the enamel's stuff) that stops walkers.
    pub(super) fn timber(
        &mut self,
        c: Vec3,
        half: Vec3,
        rng: &mut Rng,
        color: Color,
    ) -> EngineResult<()> {
        block(&mut self.enamel, c, [X, Y, Z], half, 0.06, rng, color)?;
        self.stops.push((c, half));
        Ok(())
    }

    /// Six-sided basalt standing in a cluster on `foot`: the tallest in the
    /// middle, `r` across, `h` high, leaning out by `lean`.
    pub(super) fn columns(
        &mut self,
        foot: Vec3,
        r: f32,
        h: f32,
        lean: Vec3,
        rng: &mut Rng,
        color: Color,
    ) -> EngineResult<()> {
        let thick = (r * 0.42).clamp(0.45, 1.5);
        let step = thick * 1.74;
        let rows = (r / step).ceil() as i32;
        for i in -rows..=rows {
            for j in -rows..=rows {
                let p =
                    X * (step * (i as f32 + 0.5 * (j & 1) as f32)) + Z * (step * 0.87 * j as f32);
                let far = p.length() / r;
                if far > 1. {
                    continue;
                }
                let tall = h * (1. - 0.62 * far * far) * rng.range([0.78, 1.08]);
                let shade = forms::dimmed(color, rng.range([0.72, 1.12]));
                let (a, b) = (foot + p - Y * 1.2, foot + p + Y * tall + lean * (tall / h));
                hex(
                    &mut self.stone,
                    a,
                    b,
                    thick * rng.range([0.97, 1.05]),
                    rng,
                    shade,
                )?;
            }
        }
        // The block it makes at a walker's height.
        self.stops.push((
            foot + lean * 0.15 + Y * h * 0.3,
            Vec3::new(r * 0.8, h * 0.3, r * 0.8),
        ));
        Ok(())
    }

    /// A hanging chain from `top` down to `end`.
    pub(super) fn chain(
        &mut self,
        top: Vec3,
        end: Vec3,
        link: f32,
        color: Color,
    ) -> EngineResult<()> {
        let d = end - top;
        let n = (d.length() / (link * 1.35)).ceil().max(1.) as usize;
        let way = d.normalize();
        let side = way.any_orthonormal_vector();
        for i in 0..n {
            let p = top + d * ((i as f32 + 0.5) / n as f32);
            let across = if i % 2 == 0 { side } else { way.cross(side) };
            hoop(
                &mut self.bronze,
                p,
                across,
                way,
                link * 0.8,
                link * 0.34,
                color,
            )?;
        }
        Ok(())
    }
}

/// One six-sided column, its head broken a little out of level.
pub(super) fn hex(
    m: &mut Mesh,
    a: Vec3,
    b: Vec3,
    r: f32,
    rng: &mut Rng,
    color: Color,
) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&[a, b], r);
    let way = (b - a).normalize();
    let side = (X - way * way.dot(X)).normalize();
    let other = side.cross(way);
    let tilt = Vec2::new(rng.range([-0.3, 0.3]), rng.range([-0.3, 0.3]));
    let ring = |c: Vec3, r: f32, tilt: Vec2| {
        std::array::from_fn::<_, 6, _>(|k| {
            let d = Vec2::from_angle(TAU * k as f32 / 6.);
            c + (side * d.x + other * d.y) * r + way * (d.dot(tilt) * r)
        })
    };
    let (foot, neck, head) = (
        ring(a, r, Vec2::ZERO),
        ring(b - way * r * 0.12, r, tilt),
        ring(b, r * 0.86, tilt),
    );
    // Hard edges: every face has points of its own.
    let mut quad = |p: [Vec3; 4]| -> EngineResult<()> {
        let mut ids = [None; 4];
        for (id, p) in ids.iter_mut().zip(p) {
            let q = m.add_point(p)?;
            m.set_point_color(q, color)?;
            *id = Some(q);
        }
        let [a, b, c, d] = ids.map(|id| id.expect("four points"));
        m.add_quad(a, b, c, d)?;
        Ok(())
    };
    for k in 0..6 {
        let l = (k + 1) % 6;
        quad([foot[l], foot[k], neck[k], neck[l]])?;
        quad([neck[l], neck[k], head[k], head[l]])?;
    }
    quad([head[3], head[2], head[1], head[0]])?;
    quad([head[5], head[4], head[3], head[0]])
}

/// A heap round `foot`, `r` out and `h` high, its slope lumpy and its rim
/// run out flat. Nothing stops a walker wading in, unless it is told to.
pub(super) fn heap(
    m: &mut Mesh,
    foot: Vec3,
    r: f32,
    h: f32,
    seed: u64,
    color: Color,
) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&[foot, foot + Y * h], r);
    const SIDES: usize = 36;
    const ROWS: usize = 12;
    let lumps = |d: Vec2, out: f32| {
        let n = solvane_areas::noise::fbm2(seed, (d.x * out) * 0.55 + 9., (d.y * out) * 0.55, 3);
        n * 0.34 * (1. - (out / r).powi(3))
    };
    let mut last: Option<Vec<PointId>> = None;
    let add = |m: &mut Mesh, p: Vec3, shade: f32| -> EngineResult<PointId> {
        let id = m.add_point(p)?;
        m.set_point_color(id, forms::dimmed(color, shade))?;
        Ok(id)
    };
    let top = add(m, foot + Y * h * (1. + lumps(Vec2::X, 0.)), 1.)?;
    for row in 1..=ROWS {
        let t = row as f32 / ROWS as f32;
        let ring = (0..SIDES)
            .map(|k| {
                let d = Vec2::from_angle(TAU * k as f32 / SIDES as f32);
                let reach =
                    r * (1. + 0.16 * solvane_areas::noise::fbm2(seed ^ 5, d.x * 1.7, d.y * 1.7, 2));
                let out = reach * t;
                // Angle of rest, with a rounded head and a run-out toe.
                let fall = (1. - t).powf(1.25) + lumps(d, out) * (1. - t).min(t * 3.);
                let sink = if row == ROWS { 0.35 } else { 0. };
                let p = foot + Vec3::new(d.x * out, h * fall - sink, d.y * out);
                add(m, p, 0.86 + 0.28 * (1. - t))
            })
            .collect::<EngineResult<Vec<_>>>()?;
        for k in 0..SIDES {
            let l = (k + 1) % SIDES;
            match &last {
                None => m.add_triangle(top, ring[l], ring[k])?,
                Some(over) => m.add_quad(over[k], over[l], ring[l], ring[k])?,
            }
        }
        last = Some(ring);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::forms::volume;
    use super::*;

    #[test]
    fn blocks_columns_and_heaps_face_outward() {
        let mut rng = Rng::new(4);
        let col = rgb(90, 90, 90);
        let mut m = Mesh::new();
        block(
            &mut m,
            X * 3.,
            [X, Y, Z],
            Vec3::new(1., 2., 0.5),
            0.05,
            &mut rng,
            col,
        )
        .unwrap();
        let v = volume(&m);
        assert!((7.4..8.0).contains(&v), "{v}");
        let mut m = Mesh::new();
        hex(&mut m, Vec3::ZERO, Y * 4., 1., &mut rng, col).unwrap();
        let v = volume(&m);
        assert!((9.4..10.8).contains(&v), "{v}");
        let mut m = Mesh::new();
        heap(&mut m, Vec3::ZERO, 4., 2., 3, col).unwrap();
        // A heap has no underside: its slope still looks up.
        let built = m.build_smooth();
        assert!(built.normals.iter().all(|n| n.y > 0.), "a slope looks down");
    }
}
