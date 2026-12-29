//! A small workshop: one thing at a time, its parts sorted by what they are
//! made of. Things stand on y 0 and show their front to +Z.
use super::{at, brass, Files, Made, Make};
use engine::architecture::{sweep, Section};
use engine::prelude::*;
use engine::rng::lowbias32;
use std::f32::consts::TAU;

/// The texture sets her furniture shares.
pub(super) struct Sets {
    pub parquet: TextureLayer,
    pub tiles: TextureLayer,
    wood: TextureLayer,
    metal: TextureLayer,
    cloth: TextureLayer,
}

impl Sets {
    pub fn load(files: Files<'_>) -> EngineResult<Self> {
        let set = |name: &str, side: u32| -> EngineResult<TextureLayer> {
            let mut layer = TextureLayer::load(files.textures.join(name), 1.)?;
            layer.limit_texture_size(side);
            Ok(layer)
        };
        Ok(Self {
            parquet: set("ada_parquet", 1024)?,
            tiles: set("alabaster_flags", 1024)?,
            wood: set("library_oak", 512)?,
            metal: set("aged_brass", 512)?,
            cloth: set("relic_cloth", 512)?,
        })
    }
}

#[derive(Default)]
pub(super) struct Kit {
    pub wood: Mesh,
    /// Lacquer, stone, porcelain, paper: smooth, in its own colour.
    pub fine: Mesh,
    pub gilt: Mesh,
    pub cloth: Mesh,
    pub glow: Mesh,
    pub glass: Mesh,
}

impl Kit {
    pub fn parts(&self) -> [&Mesh; 6] {
        [&self.wood, &self.fine, &self.gilt, &self.cloth, &self.glow, &self.glass]
    }

    pub fn parts_mut(&mut self) -> [&mut Mesh; 6] {
        [&mut self.wood, &mut self.fine, &mut self.gilt, &mut self.cloth, &mut self.glow, &mut self.glass]
    }

    /// Its meshes with their surfaces on.
    pub fn finish(mut self, sets: &Sets) -> EngineResult<Vec<(Mesh, Make)>> {
        let rough = |roughness: f32, metallic: f32, emission: f32| SurfaceMaterial {
            roughness,
            metallic,
            emission,
            ..Default::default()
        };
        self.wood.set_surface_material(rough(0.75, 0., 0.));
        self.fine.set_surface_material(rough(0.32, 0., 0.));
        self.gilt.set_surface_material(rough(0.45, 0.35, 0.));
        self.cloth.set_surface_material(rough(0.95, 0., 0.));
        self.glow.set_surface_material(rough(0.6, 0., 1.5));
        for (mesh, set, tile) in [
            (&mut self.wood, &sets.wood, 1.3),
            (&mut self.gilt, &sets.metal, 1.1),
            (&mut self.cloth, &sets.cloth, 0.45),
        ] {
            if mesh.face_count() > 0 {
                set.apply_scaled(mesh, tile)?;
            }
        }
        Ok([
            (self.wood, Make::Plain),
            (self.fine, Make::Plain),
            (self.gilt, Make::Plain),
            (self.cloth, Make::Plain),
            (self.glow, Make::Plain),
            (self.glass, Make::Stained),
        ]
        .into_iter()
        .filter(|(m, _)| m.face_count() > 0)
        .collect())
    }

    pub fn into(self, sets: &Sets, made: &mut Made, place: Place, indoors: bool) -> EngineResult<()> {
        for (mesh, make) in self.finish(sets)? {
            made.add(mesh, place, make, indoors);
        }
        Ok(())
    }
}

/// The texture sets of wood and brass carry most of their own colour, so
/// these only lean it one way.
pub(super) fn walnut() -> Color {
    rgb(255, 214, 178)
}
pub(super) fn cherry() -> Color {
    rgb(255, 170, 128)
}
pub(super) fn gilding() -> Color {
    rgb(255, 236, 178)
}

/// `color` a little lighter or darker, the same for the same `i`.
pub(super) fn shade(color: (u8, u8, u8), i: u32, much: f32) -> Color {
    let k = 1. + (chance(i) - 0.5) * much;
    let f = |v: u8| (f32::from(v) * k).clamp(0., 255.) as u8;
    rgb(f(color.0), f(color.1), f(color.2))
}

/// 0 to 1, the same for the same `i`.
pub(super) fn chance(i: u32) -> f32 {
    (lowbias32(i.wrapping_add(17).wrapping_mul(0x9E37_79B9)) >> 8) as f32 / (1 << 24) as f32
}

fn ring(sides: usize) -> Vec<Vec2> {
    (0..sides)
        .map(|i| Vec2::from_angle(TAU * (i as f32 + 0.5) / sides as f32))
        .collect()
}

/// A round bar along `path`, so thick at each of its points.
pub(super) fn bar(m: &mut Mesh, path: &[(Vec3, f32)], sides: usize, color: Color) -> EngineResult<()> {
    let path: Vec<_> = path
        .iter()
        .map(|&(center, r)| Section { center, scale: Vec2::splat(r) })
        .collect();
    let swept = sweep(&ring(sides), &path, Vec3::Z, color).map_err(|e| {
        let line: Vec<_> = path.iter().map(|s| s.center).collect();
        EngineError::InvalidValue(format!("a bar along {line:?}: {e}"))
    })?;
    m.append_translated(&swept, Vec3::ZERO)
}

pub(super) fn wire(m: &mut Mesh, path: &[Vec3], r: f32, color: Color) -> EngineResult<()> {
    let path: Vec<_> = path.iter().map(|&p| (p, r)).collect();
    bar(m, &path, 6, color)
}

/// Turned on a lathe from `foot` upwards: (height, radius) from below.
pub(super) fn turned(m: &mut Mesh, foot: Vec3, profile: &[(f32, f32)], sides: usize, color: Color) -> EngineResult<()> {
    let path: Vec<_> = profile.iter().map(|&(h, r)| (foot + Vec3::Y * h, r)).collect();
    bar(m, &path, sides, color)
}

/// A block with its long edges broken, turned about its own middle.
pub(super) fn block(m: &mut Mesh, mid: Vec3, size: Vec3, turn: Quat, color: Color) -> EngineResult<()> {
    let h = size * 0.5;
    let e = (h.min_element() * 0.35).min(0.018);
    // The level outline with its corners cut, drawn in at the top and bottom.
    let outline = |inset: f32, y: f32| {
        let (x, z) = (h.x - inset, h.z - inset);
        [
            (x - e, z), (x, z - e), (x, e - z), (x - e, -z),
            (e - x, -z), (-x, e - z), (-x, z - e), (e - x, z),
        ]
        .map(|(x, z)| mid + turn * Vec3::new(x, y, z))
    };
    let levels = [outline(e, -h.y), outline(0., e - h.y), outline(0., h.y - e), outline(e, h.y)];
    let mut face = |corners: &[Vec3]| -> EngineResult<()> {
        let ids: Vec<_> = corners
            .iter()
            .map(|&p| {
                let id = m.add_point(p)?;
                m.set_point_color(id, color)?;
                Ok(id)
            })
            .collect::<EngineResult<_>>()?;
        m.add_face(&ids)
    };
    for pair in levels.windows(2) {
        for i in 0..8 {
            let j = (i + 1) % 8;
            face(&[pair[0][i], pair[0][j], pair[1][j], pair[1][i]])?;
        }
    }
    for k in [[7, 0, 3, 4], [0, 1, 2, 3], [4, 5, 6, 7]] {
        face(&k.map(|i| levels[3][i]))?;
        face(&k.map(|i| levels[0][7 - i]))?;
    }
    Ok(())
}

/// The same, level and square on.
pub(super) fn slab(m: &mut Mesh, mid: Vec3, size: Vec3, color: Color) -> EngineResult<()> {
    block(m, mid, size, Quat::IDENTITY, color)
}

/// A soft cushion of `size`, plump in the middle.
pub(super) fn cushion(m: &mut Mesh, mid: Vec3, size: Vec3, turn: Quat, color: Color) -> EngineResult<()> {
    const N: usize = 8;
    let point = |i: usize, j: usize, up: f32| {
        let (u, v) = (i as f32 / N as f32 * 2. - 1., j as f32 / N as f32 * 2. - 1.);
        let plump = ((1. - u.powi(4)) * (1. - v.powi(4))).sqrt();
        // The corners are drawn out a little, the sides in.
        let pull = 1. - 0.08 * (1. - (u * v).abs());
        mid + turn * (Vec3::new(u * pull, up * plump, v * pull) * size * 0.5)
    };
    for up in [1., -1.] {
        let mut ids = vec![];
        for j in 0..=N {
            for i in 0..=N {
                let id = m.add_point(point(i, j, up))?;
                m.set_point_color(id, color)?;
                ids.push(id);
            }
        }
        for j in 0..N {
            for i in 0..N {
                let k = j * (N + 1) + i;
                let q = [ids[k], ids[k + N + 1], ids[k + N + 2], ids[k + 1]];
                if up > 0. {
                    m.add_quad(q[0], q[1], q[2], q[3])?;
                } else {
                    m.add_quad(q[3], q[2], q[1], q[0])?;
                }
            }
        }
    }
    Ok(())
}

/// A picture laid on four corners (upper left, upper right, lower right,
/// lower left as one looks at it).
pub(super) fn picture(corners: [Vec3; 4], uv: [f32; 4], tone: Color) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let [u0, v0, u1, v1] = uv;
    let mut ids = vec![];
    for (p, uv) in corners.into_iter().zip([[u0, v0], [u1, v0], [u1, v1], [u0, v1]]) {
        let id = m.add_point(p)?;
        m.set_point_uv(id, uv)?;
        m.set_point_color(id, tone)?;
        ids.push(id);
    }
    ids.reverse();
    m.add_face(&ids)?;
    m.set_surface_material(SurfaceMaterial { roughness: 0.6, ..Default::default() });
    Ok(m)
}

/// A picture file on a mesh by its own coordinates.
pub(super) fn paint(m: &mut Mesh, files: Files<'_>, name: &str) -> EngineResult<()> {
    let path = files.assets.join("props/ada").join(name);
    let img = image::open(&path)
        .map_err(|e| EngineError::InvalidValue(format!("{}: {e}", path.display())))?
        .to_rgba8();
    m.set_albedo_rgba(img.width(), img.height(), img.into_raw())
}

/// A flat band of gold leaf along `path` (point, up there, half its width),
/// let into the floor: nothing to trip on.
pub(super) fn ribbon(m: &mut Mesh, path: &[(Vec3, Vec3, f32)], color: Color) -> EngineResult<()> {
    let mut last = None;
    for (i, &(p, up, half)) in path.iter().enumerate() {
        let way = path[(i + 1).min(path.len() - 1)].0 - path[i.max(1) - 1].0;
        let across = way.cross(up).normalize_or(Vec3::X) * half;
        let mut edge = |p: Vec3| -> EngineResult<_> {
            // The floor's facets stand a few millimetres over its curve.
            let id = m.add_point(p + up * 0.011)?;
            m.set_point_normal(id, up)?;
            m.set_point_color(id, color)?;
            Ok(id)
        };
        let pair = [edge(p - across)?, edge(p + across)?];
        if let Some([a, b]) = last.replace(pair) {
            m.add_quad(a, b, pair[1], pair[0])?;
        }
    }
    Ok(())
}

/// A flame's body: small, still and bright.
pub(super) fn flame(m: &mut Mesh, foot: Vec3, high: f32) -> EngineResult<()> {
    let r = high * 0.2;
    turned(
        m,
        foot,
        &[(0., r * 0.4), (high * 0.25, r), (high * 0.55, r * 0.7), (high, r * 0.05)],
        6,
        rgb(255, 196, 104),
    )
}

/// A lamp with a pleated silk shade that glows from within, on a turned brass
/// stalk: `high` to the shade's lower edge, the shade `r` at its widest.
pub(super) fn silk_lamp(kit: &mut Kit, high: f32, r: f32) -> EngineResult<()> {
    let g = gilding();
    let k = r.min(0.2);
    turned(
        &mut kit.gilt,
        Vec3::ZERO,
        &[(0., k * 0.95), (0.02, k * 0.9), (0.05, k * 0.36), (0.09, k * 0.2), (high * 0.3, k * 0.14), (high * 0.34, k * 0.36), (high * 0.42, k * 0.42), (high * 0.5, k * 0.13), (high, k * 0.1), (high + r * 0.4, k * 0.1)],
        10,
        g,
    )?;
    const N: usize = 40;
    // (up, out, how it glows): brightest where the flame is, dark at the rim.
    let rows = [(0f32, 1f32, (190, 84, 30)), (0.3, 0.86, (242, 142, 58)), (0.75, 0.64, (222, 112, 42)), (1.12, 0.46, (150, 62, 24))];
    let spot = |j: usize, i: usize| {
        let a = TAU * i as f32 / N as f32;
        let pleat = if i % 2 == 0 { 1. } else { 0.95 };
        Vec3::new(a.sin() * rows[j].1 * r * pleat, high + rows[j].0 * r, a.cos() * rows[j].1 * r * pleat)
    };
    for inner in [false, true] {
        for j in 1..rows.len() {
            for i in 0..N {
                let mut q = [(j - 1, i), (j - 1, i + 1), (j, i + 1), (j, i)];
                if inner {
                    q.reverse();
                }
                let ids = q
                    .map(|(j, i)| {
                        let p = spot(j, i % N);
                        let id = kit.glow.add_point(if inner { p * Vec3::new(0.97, 1., 0.97) } else { p })?;
                        let (r, g, b) = rows[j].2;
                        kit.glow.set_point_color(id, rgb(r, g, b))?;
                        Ok(id)
                    })
                    .into_iter()
                    .collect::<EngineResult<Vec<_>>>()?;
                kit.glow.add_face(&ids)?;
            }
        }
    }
    for (j, gauge) in [(0, 0.011), (3, 0.009)] {
        let ring: Vec<_> = (0..=20).map(|i| spot(j, i * 2 % N)).collect();
        wire(&mut kit.gilt, &ring, gauge, g)?;
    }
    // A fringe of beads.
    for i in (0..N).step_by(2) {
        let p = spot(0, i);
        turned(&mut kit.gilt, p - Vec3::Y * 0.045, &[(0., 0.003), (0.012, 0.008), (0.026, 0.004), (0.045, 0.002)], 4, g)?;
    }
    turned(&mut kit.gilt, Vec3::Y * (high + r * 1.1), &[(0., k * 0.2), (0.02, k * 0.12), (0.05, k * 0.2), (0.09, 0.006)], 8, g)
}

/// A brass ball where bars meet.
pub(super) fn knob(m: &mut Mesh, p: Vec3, r: f32) -> EngineResult<()> {
    if r > 0.06 {
        return m.append_translated(&Shape::ball(p, r, brass())?, Vec3::ZERO);
    }
    // Small ones are many: a few faces are enough.
    let foot = p - Vec3::Y * r;
    turned(m, foot, &[(0., r * 0.35), (r * 0.6, r * 0.93), (r * 1.4, r * 0.93), (r * 2., r * 0.35)], 6, brass())
}

/// A plain block for what stands by the hundred: books.
pub(super) fn brick(m: &mut Mesh, mid: Vec3, size: Vec3, turn: Quat, color: Color) -> EngineResult<()> {
    let h = size * 0.5;
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        for sign in [1., -1.] {
            let out = axis * sign;
            let a = axis.any_orthonormal_vector();
            let b = out.cross(a);
            let mut ids = Vec::with_capacity(4);
            for (s, t) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                let id = m.add_point(mid + turn * ((out + a * s + b * t) * h))?;
                m.set_point_color(id, color)?;
                ids.push(id);
            }
            m.add_face(&ids)?;
        }
    }
    Ok(())
}

/// Puts plain meshes down at a point, for parts that come textured already.
pub(super) fn whole(made: &mut Made, mesh: Mesh, p: Vec3, indoors: bool) {
    made.add(mesh, at(p), Make::Plain, indoors);
}
