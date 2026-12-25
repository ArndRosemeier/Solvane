//! Sweep clipped rectangular sections between courses. The same section
//! makes a chamfer, a splayed footing, or a tapered piece of sculpture.
use super::*;

pub(super) fn cap<const N: usize>(
    m: &mut Mesh,
    rim: [V; N],
    normal: V,
    c: Color,
) -> EngineResult<()> {
    let mut ids = Vec::with_capacity(N);
    for p in rim {
        let id = m.add_point(p)?;
        m.set_point_normal(id, normal)?;
        m.set_point_color(id, c)?;
        ids.push(id);
    }
    if (rim[1] - rim[0]).cross(rim[2] - rim[0]).dot(normal) < 0. {
        ids.reverse();
    }
    for i in 1..N - 1 {
        m.add_triangle(ids[0], ids[i], ids[i + 1])?;
    }
    Ok(())
}

pub(in super::super) fn section(
    m: &mut Mesh,
    a: V,
    bottom: [f32; 2],
    b: V,
    top: [f32; 2],
    bevel: f32,
    c: Color,
) -> EngineResult<()> {
    let rim = |p: V, [width, depth]: [f32; 2]| {
        let x = width * 0.5;
        let z = depth * 0.5;
        let d = bevel.min(x.min(z) * 0.84);
        [
            (-x + d, -z),
            (x - d, -z),
            (x, -z + d),
            (x, z - d),
            (x - d, z),
            (-x + d, z),
            (-x, z - d),
            (-x, -z + d),
        ]
        .map(|(x, z)| p + v(x, 0., z))
    };
    let (mut lo, mut hi) = (rim(a, bottom), rim(b, top));
    if b.y < a.y {
        // Built from the top down, its faces would all look inward.
        std::mem::swap(&mut lo, &mut hi);
    }
    #[cfg(test)]
    crate::flicker::note(&[lo, hi].concat(), 0.);
    for i in 0..8 {
        let j = (i + 1) % 8;
        let n = (hi[i] - lo[i]).cross(lo[j] - lo[i]).normalize();
        quad(m, &Mat4::IDENTITY, [lo[i], hi[i], hi[j], lo[j]], n, c)?;
    }
    cap(m, lo, -V::Y, c)?;
    cap(m, hi, V::Y, c)
}

pub(in super::super) fn block(
    m: &mut Mesh,
    p: V,
    size: V,
    bevel: f32,
    c: Color,
) -> EngineResult<()> {
    let h = V::Y * size.y * 0.5;
    let dims = [size.x, size.z];
    section(m, p - h, dims, p + h, dims, bevel, c)
}

/// A closed faceted shaft between arbitrary points. Share each end's
/// vertices across its triangles, retaining hard edges along the sides.
pub(in super::super) fn taper(
    m: &mut Mesh,
    a: V,
    b: V,
    r: f32,
    t: f32,
    c: Color,
    n: usize,
) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&[a, b], r.max(t));
    let axis = (b - a).normalize();
    let x = axis.any_orthonormal_vector();
    let z = axis.cross(x);
    let at = |i: usize| {
        let (sin, cos) = (TAU * i as f32 / n as f32).sin_cos();
        x * cos + z * sin
    };
    let mut ends = [Vec::with_capacity(n), Vec::with_capacity(n)];
    for i in 0..n {
        let (u, w) = (at(i), at((i + 1) % n));
        let p = [a + u * r, a + w * r, b + w * t, b + u * t];
        let normal = (p[1] - p[0]).cross(p[3] - p[0]).normalize();
        quad(m, &Mat4::IDENTITY, p, normal, c)?;
        for (k, point, normal) in [(0, p[0], -axis), (1, p[3], axis)] {
            let id = m.add_point(point)?;
            m.set_point_normal(id, normal)?;
            m.set_point_color(id, c)?;
            ends[k].push(id);
        }
    }
    ends[0].reverse();
    for ids in ends {
        for i in 1..n - 1 {
            m.add_triangle(ids[0], ids[i], ids[i + 1])?;
        }
    }
    Ok(())
}
