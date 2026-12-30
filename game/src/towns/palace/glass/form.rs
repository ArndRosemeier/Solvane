//! The house at three distances. Every bar, box and pane is written into all
//! of them as it is cut: as it is, with fewer sides and without what is too
//! thin to see from there, and as little as its outline takes. What stands
//! indoors is written into the first alone, so it is gone from farther off.
use super::*;
use engine::architecture::{sweep, Section};

/// Plinths, capitals and lanterns outside end here, where their columns alone
/// still show.
pub(super) const TRIM_M: f32 = 90.;
/// To here (m, from the middle of its cell) the house is as it was cut and
/// what furnishes it is drawn. Cinderwick's streets lie farther below.
pub(super) const CLOSE_M: f32 = 70.;
const FAR_M: f32 = 170.;
/// How far off each distance of the house holds.
pub(super) const ENDS: [f32; 3] = [CLOSE_M, FAR_M, f32::INFINITY];
/// Glass has two: from afar it is one sheet, seen from outside.
pub(super) const GLASS_ENDS: [f32; 2] = [CLOSE_M, f32::INFINITY];

/// The two coarser distances: the thinnest bar that still shows there (its
/// radius, m), how many sides a bar has, and how much of a path is left out.
const COARSE: [Coarse; 2] = [
    Coarse { thin: 0.04, sides: 4, every: 2, turn: 6., ball: 0.12 },
    Coarse { thin: 0.1, sides: 3, every: 2, turn: 3., ball: 0.2 },
];
struct Coarse {
    thin: f32,
    sides: usize,
    every: usize,
    /// Corners of a ring for each metre of its radius.
    turn: f32,
    ball: f32,
}

/// All of one surface, sorted into cells of the house. A piece lies whole in
/// the cell of its `home`, at every distance, so that no distance shows it
/// twice or not at all.
pub(super) struct Form {
    cells: BTreeMap<[i32; 3], [Mesh; 3]>,
    cell: Vec3,
    /// What is cut now can only be seen from inside.
    pub indoors: bool,
}

impl Default for Form {
    fn default() -> Self {
        Self::split(vec(40., 26., 40.))
    }
}

impl Form {
    pub fn split(cell: Vec3) -> Self {
        Self {
            cells: BTreeMap::new(),
            cell,
            indoors: false,
        }
    }
    pub fn inside() -> Self {
        Self {
            indoors: true,
            ..Self::default()
        }
    }

    /// The mesh for `level` where `home` lies, and that cell's middle.
    fn at(&mut self, home: Vec3, level: usize) -> (&mut Mesh, Vec3) {
        let i = (home / self.cell).floor();
        let middle = (i + 0.5) * self.cell;
        let cell = self.cells.entry(i.as_ivec3().to_array()).or_default();
        (&mut cell[level], middle)
    }
    fn coarse(&self) -> impl Iterator<Item = (usize, &'static Coarse)> {
        let all = if self.indoors { &[][..] } else { &COARSE[..] };
        all.iter().enumerate().map(|(i, c)| (i + 1, c))
    }

    /// A piece seen only from close by.
    pub fn fine(&mut self, home: Vec3, piece: &Mesh) -> EngineResult<()> {
        let (m, middle) = self.at(home, 0);
        m.append_translated(piece, -middle)
    }
    /// What stands for fine pieces of the same `home` from farther off.
    pub fn rough(&mut self, home: Vec3, piece: &Mesh) -> EngineResult<()> {
        for (level, _) in self.coarse() {
            let (m, middle) = self.at(home, level);
            m.append_translated(piece, -middle)?;
        }
        Ok(())
    }
    pub fn fine_box(&mut self, home: Vec3, p: Vec3, size: Vec3, c: Color) -> EngineResult<()> {
        let (m, middle) = self.at(home, 0);
        m.add_box(p - middle, size, c)
    }
    pub fn add_box(&mut self, p: Vec3, size: Vec3, c: Color) -> EngineResult<()> {
        self.fine_box(p, p, size, c)?;
        let thick = size.x + size.y + size.z - size.max_element() - size.min_element();
        for (level, coarse) in self.coarse() {
            if thick > coarse.thin * 2. {
                let (m, middle) = self.at(p, level);
                m.add_box(p - middle, size, c)?;
            }
        }
        Ok(())
    }
    /// A bar along `path` for the coarser distances.
    pub fn rods(&mut self, home: Vec3, path: &[(Vec3, f32)], c: Color) -> EngineResult<()> {
        let thick = path.iter().fold(0f32, |r, p| p.1.max(r));
        for (level, coarse) in self.coarse() {
            if thick < coarse.thin {
                continue;
            }
            let last = path.len() - 1;
            // (A swelling is what one sees of a carved bar from afar.)
            let widest = (0..=last).fold(0, |w, i| if path[i].1 > path[w].1 { i } else { w });
            let kept = |i: usize| {
                let some = i % coarse.every == 0 && i + 1 != last;
                i == 0 || i == last || i == widest || some
            };
            let path: Vec<_> = (path.iter().enumerate())
                .filter_map(|(i, p)| kept(i).then_some(*p))
                .collect();
            // (The face of the clock is a bar as well, and a round one.)
            let sides = match thick {
                r if r > 3. => 24,
                r if r > 0.8 => 8,
                _ => coarse.sides,
            };
            let (m, middle) = self.at(home, level);
            m.append_translated(&rod(&path, sides, c)?, -middle)?;
        }
        Ok(())
    }

    /// Every cell with something in it: its middle, and its meshes in their
    /// `dress`, each to where it holds.
    pub fn finish(
        self,
        ends: &[f32],
        dress: impl Fn(&mut Mesh) -> EngineResult<()>,
    ) -> EngineResult<Vec<(Vec3, Vec<(Mesh, f32)>)>> {
        let mut out = Vec::new();
        for (i, meshes) in self.cells {
            let middle = (engine::glam::IVec3::from(i).as_vec3() + 0.5) * self.cell;
            let mut levels = Vec::new();
            for (mut mesh, end) in meshes.into_iter().zip(ends) {
                if mesh.face_count() == 0 {
                    break;
                }
                dress(&mut mesh)?;
                // The grain runs on from cell to cell.
                if let Some(maps) = mesh.material_maps().filter(|m| m.triplanar > 0.) {
                    let mut maps = maps.clone();
                    maps.triplanar_offset = middle.to_array();
                    mesh.set_material_maps(maps)?;
                }
                levels.push((mesh, *end));
            }
            out.push((middle, levels));
        }
        Ok(out)
    }
}

/// A bar of a few sides along `path`, round to the eye by its normals. Its
/// ends stay open: they lie in what it is fixed to.
fn rod(path: &[(Vec3, f32)], sides: usize, c: Color) -> EngineResult<Mesh> {
    if sides > 4 {
        return disc(path, sides, c);
    }
    // Fewer sides cover less of the view than a round bar does. Made up for,
    // a lattice of them stays as dense as it was.
    let round = TAU * 0.5 / (sides as f32 * (TAU * 0.5 / sides as f32).sin());
    let mut m = Mesh::new();
    let mut across = Vec3::ZERO;
    let mut before: Vec<PointId> = vec![];
    for (i, &(p, r)) in path.iter().enumerate() {
        let (a, b) = (path[i.saturating_sub(1)].0, path[(i + 1).min(path.len() - 1)].0);
        let along = (b - a).normalize();
        // Each ring is turned as little as it can be from the last.
        across = across
            .reject_from(along)
            .try_normalize()
            .unwrap_or_else(|| along.any_orthonormal_vector());
        let up = along.cross(across);
        let mut ring = Vec::with_capacity(sides);
        for k in 0..sides {
            let (s, cos) = (TAU * (k as f32 + 0.5) / sides as f32).sin_cos();
            let out = across * cos + up * s;
            let id = m.add_point(p + out * r * round)?;
            m.set_point_color(id, c)?;
            m.set_point_normal(id, out)?;
            ring.push(id);
        }
        for k in 0..before.len() {
            let n = (k + 1) % sides;
            m.add_face(&[before[k], before[n], ring[n], ring[k]])?;
        }
        before = ring;
    }
    Ok(m)
}
/// A bar so thick that its ends are seen: the face of the clock is one.
fn disc(path: &[(Vec3, f32)], sides: usize, c: Color) -> EngineResult<Mesh> {
    let shape: Vec<_> = (0..sides)
        .map(|i| Vec2::from_angle(TAU * (i as f32 + 0.5) / sides as f32))
        .collect();
    let path: Vec<_> = path
        .iter()
        .map(|&(center, r)| Section {
            center,
            scale: Vec2::splat(r),
        })
        .collect();
    let mut bar = sweep(&shape, &path, Y, c)?;
    bar.smooth_normals(80.);
    Ok(bar)
}

pub(super) fn line(m: &mut Form, a: Vec3, b: Vec3, r: f32, c: Color) -> EngineResult<()> {
    let (d, home) = (b - a, (a + b) * 0.5);
    let bar = Mesh::cylinder(home, d.normalize(), r, d.length(), 8, c)?;
    m.fine(home, &bar)?;
    m.rods(home, &[(a, r), (b, r)], c)
}
/// A round bar along `path`: its few sides do not show.
pub(super) fn rib(m: &mut Form, path: &[(Vec3, f32)], c: Color) -> EngineResult<()> {
    let home = path[path.len() / 2].0;
    let mut bar = Mesh::new();
    carving::rib(&mut bar, path, c)?;
    bar.smooth_normals(80.);
    m.fine(home, &bar)?;
    m.rods(home, path, c)
}
pub(super) fn hoop(
    m: &mut Form,
    c: Vec3,
    r: f32,
    gauge: f32,
    tilt: Quat,
    color: Color,
) -> EngineResult<()> {
    let ring = |n: usize| -> Vec<_> {
        (0..=n)
            .map(|i| {
                let (s, cos) = (TAU * i as f32 / n as f32).sin_cos();
                (c + tilt * vec(s * r, 0., cos * r), gauge)
            })
            .collect()
    };
    let mut bar = Mesh::new();
    carving::rib(&mut bar, &ring((r * 26.).clamp(18., 64.) as usize), color)?;
    bar.smooth_normals(80.);
    m.fine(c, &bar)?;
    for (level, coarse) in m.coarse() {
        if gauge >= coarse.thin {
            let n = (r * coarse.turn).clamp(6., 40.) as usize;
            let bar = rod(&ring(n), coarse.sides, color)?;
            let (mesh, middle) = m.at(c, level);
            mesh.append_translated(&bar, -middle)?;
        }
    }
    Ok(())
}
/// A box turned by `q`, whole at every distance.
pub(super) fn block(m: &mut Form, c: Vec3, q: Quat, size: Vec3, color: Color) -> EngineResult<()> {
    let piece = turned_box(c, q, size, color)?;
    m.fine(c, &piece)?;
    m.rough(c, &piece)
}
pub(super) fn turned_box(c: Vec3, q: Quat, size: Vec3, color: Color) -> EngineResult<Mesh> {
    let h = size * 0.5;
    let mut m = Mesh::new();
    let mut ids = Vec::with_capacity(8);
    for z in [-h.z, h.z] {
        for (x, y) in [(-h.x, -h.y), (h.x, -h.y), (h.x, h.y), (-h.x, h.y)] {
            let id = m.add_point(c + q * vec(x, y, z))?;
            m.set_point_color(id, color)?;
            ids.push(id);
        }
    }
    for f in [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [3, 7, 6, 2],
        [0, 4, 7, 3],
        [1, 2, 6, 5],
    ] {
        m.add_face(&f.map(|i: usize| ids[i]))?;
    }
    Ok(m)
}
/// Four corners in ring order (counter-clockwise from the front), with the
/// picture coordinates of each.
pub(super) fn sheet(
    m: &mut Mesh,
    corners: [Vec3; 4],
    uv: [[f32; 2]; 4],
    c: Color,
) -> EngineResult<()> {
    let mut ids = Vec::with_capacity(4);
    for (p, uv) in corners.into_iter().zip(uv) {
        let id = m.add_point(p)?;
        m.set_point_color(id, c)?;
        m.set_point_uv(id, uv)?;
        ids.push(id);
    }
    m.add_face(&ids)
}
/// A sheet seen only from close by.
pub(super) fn leaf(
    m: &mut Form,
    home: Vec3,
    corners: [Vec3; 4],
    uv: [[f32; 2]; 4],
    c: Color,
) -> EngineResult<()> {
    let (mesh, middle) = m.at(home, 0);
    sheet(mesh, corners.map(|p| p - middle), uv, c)
}
pub(super) fn jewel(m: &mut Form, p: Vec3, r: f32, c: Color) -> EngineResult<()> {
    m.fine(p, &Mesh::ball(p, r, c)?)?;
    for (level, coarse) in m.coarse() {
        if r >= coarse.ball {
            let (mesh, middle) = m.at(p, level);
            let p = p - middle;
            let path = [(p - Y * r, r * 0.12), (p, r), (p + Y * r, r * 0.12)];
            mesh.append_translated(&rod(&path, 4, c)?, Vec3::ZERO)?;
        }
    }
    Ok(())
}
/// A flat pane of crown glass, seen from both sides close by and from afar
/// only from outside, away from `heart`.
pub(super) fn pane(m: &mut Form, points: [Vec3; 4], heart: Vec3, c: Color) -> EngineResult<()> {
    let normal = (points[1] - points[0])
        .cross(points[3] - points[0])
        .normalize();
    let home = (points[0] + points[2]) * 0.5;
    let outward = normal.dot(home - heart) >= 0.;
    // Crown glass distinguishes flat sheets (u=2..3) from cut gems.
    // Keep an edge glint on the leading, never across a whole window.
    let mut write = |level: usize, sides: &[bool], c: Color| -> EngineResult<()> {
        let (mesh, middle) = m.at(home, level);
        let mut ids = Vec::with_capacity(4);
        for (p, uv) in points
            .into_iter()
            .zip([[2., 0.], [3., 0.], [3., 1.], [2., 1.]])
        {
            let id = mesh.add_point(p - middle)?;
            mesh.set_point_normal(id, normal)?;
            mesh.set_point_color(id, c)?;
            mesh.set_point_uv(id, uv)?;
            ids.push(id);
        }
        for front in sides {
            if *front {
                mesh.add_face(&ids)?;
            } else {
                let back: Vec<_> = ids.iter().rev().copied().collect();
                mesh.add_face(&back)?;
            }
        }
        Ok(())
    };
    write(0, &[true, false], c)?;
    // One wall wears the tint of the two that one looks through.
    let both = Color {
        a: 1. - (1. - c.a).powi(2),
        ..c
    };
    write(1, &[outward], both)
}
/// A long cut crystal with points at both ends.
pub(super) fn shard(
    m: &mut Form,
    top: Vec3,
    tip: Vec3,
    r: f32,
    sides: usize,
    c: Color,
) -> EngineResult<()> {
    let home = (top + tip) * 0.5;
    let (mesh, middle) = m.at(home, 0);
    carving::shard(mesh, top - middle, tip - middle, r, sides, c)?;
    let (mesh, middle) = m.at(home, 1);
    carving::shard(mesh, top - middle, tip - middle, r, sides.min(5), c)
}
