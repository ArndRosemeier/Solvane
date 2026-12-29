//! The carver's bench for the summit of Sylvaris and the palace that hangs
//! upside down: pale marble, gilding, cut crystal and light, in the canopy's
//! own metres. What feet and shots meet is a mesh of its own that is never
//! drawn, so the carving is free to curve.
use super::*;
use crate::dungeon::landmarks::finish;
use engine::architecture::{sweep, Section, Walkway};
pub(super) use std::f32::consts::TAU;

pub(super) use super::wells::PROUD;
pub(super) const Y: Vec3 = Vec3::Y;

/// Pale stone, lit by the evening. Colours by eye, over a near-white marble.
/// Bounced light sees the paint alone, not the picture on it: stone and gold
/// that gave back all their red would turn a closed hall red.
pub(super) fn ivory() -> Color {
    rgb(236, 235, 232)
}
pub(super) fn gold() -> Color {
    rgb(232, 196, 124)
}
pub(super) fn violet() -> Color {
    rgb(206, 138, 255)
}
pub(super) fn night() -> Color {
    rgb(58, 76, 118)
}

pub(super) struct Carving {
    /// What stops a walker and carries them. Never drawn.
    pub solid: Mesh,
    pub marble: Mesh,
    /// The slabs of the city's streets.
    pub paving: Mesh,
    /// Polished night-blue stone: inlays, and the palace's floor.
    pub night: Mesh,
    pub gilt: Mesh,
    pub light: Mesh,
    /// Clear crystal, and crystal that glows in its own colours. Each is
    /// sorted and drawn by itself, so one to a part.
    pub panes: Vec<Mesh>,
    pub stained: Vec<Mesh>,
}

/// Ready to hand to the town.
pub(in crate::towns) struct Finished {
    pub opaque: Vec<PreparedMesh>,
    pub panes: Vec<PreparedMesh>,
    pub stained: Vec<PreparedMesh>,
}

impl Carving {
    pub fn new() -> Self {
        let [solid, marble, paving, night, gilt, light] = std::array::from_fn(|_| Mesh::new());
        Self { solid, marble, paving, night, gilt, light, panes: Vec::new(), stained: Vec::new() }
    }

    pub fn finish(mut self) -> EngineResult<Finished> {
        let marble = SurfaceMaterial { roughness: 0.8, ..SurfaceMaterial::DEFAULT };
        let polished = SurfaceMaterial { roughness: 0.42, metallic: 0.1, ..SurfaceMaterial::DEFAULT };
        for (mesh, surface, layer) in [
            (&mut self.marble, marble, finish::carved_marble()?),
            (&mut self.paving, marble, finish::alabaster()?),
            (&mut self.night, polished, finish::carved_marble()?),
            (&mut self.gilt, SurfaceMaterial { metallic: 0.62, roughness: 0.55, ..SurfaceMaterial::DEFAULT }, finish::gilding()?),
        ] {
            mesh.smooth_normals(44.);
            mesh.set_surface_material(surface);
            layer.apply_triplanar(mesh)?;
        }
        self.light.set_surface_material(SurfaceMaterial { emission: 1.7, ..SurfaceMaterial::DEFAULT });
        let meshes = [self.marble, self.paving, self.night, self.gilt, self.light];
        let ready = |meshes: Vec<Mesh>| meshes.into_iter().filter(|m| m.face_count() > 0).map(Mesh::prepare).collect();
        Ok(Finished { opaque: ready(meshes.into()), panes: ready(self.panes), stained: ready(self.stained) })
    }
}

/// A round or oval bar along `path`: at each place its half width (level,
/// across the way) and its half height.
pub(super) fn bar(mesh: &mut Mesh, path: &[(Vec3, Vec2)], sides: usize, up: Vec3, color: Color) -> EngineResult<()> {
    #[cfg(test)]
    for pair in path.windows(2) {
        let reach = pair.iter().fold(0., |r, p| p.1.max_element().max(r));
        crate::flicker::note(&[pair[0].0, pair[1].0], reach);
    }
    let shape: Vec<_> = (0..sides).map(|i| Vec2::from_angle(TAU * (i as f32 + 0.5) / sides as f32)).collect();
    let path: Vec<_> = path.iter().map(|&(center, scale)| Section { center, scale }).collect();
    mesh.append_translated(&sweep(&shape, &path, up, color)?, Vec3::ZERO)
}

/// A bar as thick as it is wide.
pub(in crate::towns) fn rib(mesh: &mut Mesh, path: &[(Vec3, f32)], color: Color) -> EngineResult<()> {
    let thick = path.iter().fold(0f32, |r, p| p.1.max(r));
    let path: Vec<_> = path.iter().map(|&(p, r)| (p, Vec2::splat(r))).collect();
    bar(mesh, &path, if thick < 0.13 { 5 } else { 8 }, Y, color)
}

/// The curve from `a` to `c` that `b` draws towards itself, `n` steps long.
pub(in crate::towns) fn bend(a: Vec3, b: Vec3, c: Vec3, n: usize) -> Vec<Vec3> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            a.lerp(b, t).lerp(b.lerp(c, t), t)
        })
        .collect()
}

/// `points` as a bar's path, its radius going evenly from `from` to `to`.
pub(in crate::towns) fn tapered(points: &[Vec3], from: f32, to: f32) -> Vec<(Vec3, f32)> {
    let last = (points.len() - 1) as f32;
    points.iter().enumerate().map(|(i, &p)| (p, from + (to - from) * i as f32 / last)).collect()
}

/// Four spokes from the mast or stem at `c` out to a ring of radius `r`.
pub(super) fn spokes(mesh: &mut Mesh, c: Vec3, r: f32, gauge: f32) -> EngineResult<()> {
    for d in [Vec3::X, Vec3::Z] {
        rib(mesh, &[(c - d * r, gauge), (c + d * r, gauge)], gold())?;
    }
    Ok(())
}

/// A ring of gilding, its plane turned from the level by `tilt`.
pub(in crate::towns) fn hoop(mesh: &mut Mesh, c: Vec3, r: f32, gauge: f32, tilt: Quat, color: Color) -> EngineResult<()> {
    let n = if r < 1. { 12 } else if r < 3. { 24 } else { 40 };
    let path: Vec<_> = (0..=n)
        .map(|i| {
            let (s, cos) = (TAU * i as f32 / n as f32).sin_cos();
            (c + tilt * Vec3::new(s * r, 0., cos * r), gauge)
        })
        .collect();
    rib(mesh, &path, color)
}

/// Four corners in ring order, showing towards `out`.
pub(super) fn quad(mesh: &mut Mesh, corners: [Vec3; 4], out: Vec3, color: Color) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&corners, 0.);
    let normal = (corners[2] - corners[0]).cross(corners[3] - corners[1]);
    let mut ids = Vec::with_capacity(4);
    for p in corners {
        let id = mesh.add_point(p)?;
        mesh.set_point_color(id, color)?;
        ids.push(id);
    }
    if normal.dot(out) < 0. {
        ids.reverse();
    }
    mesh.add_face(&ids)
}

/// The corners of a level rectangle, or of a ring of `n` sides.
pub(super) fn oblong(x: f32, z: f32) -> Vec<Vec2> {
    [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(i, j)| Vec2::new(x * i, z * j)).to_vec()
}
pub(in crate::towns) fn round(r: f32, n: usize) -> Vec<Vec2> {
    (0..n).map(|i| Vec2::from_angle(TAU * i as f32 / n as f32) * r).collect()
}

/// `plan` grown by `by` metres on every side.
fn grown(plan: &[Vec2], by: f32) -> Vec<Vec2> {
    let n = plan.len();
    (0..n)
        .map(|i| {
            let (a, b, c) = (plan[(i + n - 1) % n], plan[i], plan[(i + 1) % n]);
            let out = |e: Vec2| Vec2::new(e.y, -e.x).normalize();
            let (p, q) = (out(b - a), out(c - b));
            b + (p + q) * by / (1. + p.dot(q))
        })
        .collect()
}

/// A moulding right round `plan`: `profile` goes from its top to its bottom,
/// each place so far out from the plan's edge and so high over `c`.
pub(in crate::towns) fn moulding(mesh: &mut Mesh, c: Vec3, plan: &[Vec2], profile: &[Vec2], color: Color) -> EngineResult<()> {
    let at = |ring: &[Vec2], i: usize, y: f32| c + Vec3::new(ring[i].x, y, ring[i].y);
    for pair in profile.windows(2) {
        let (hi, lo) = (grown(plan, pair[0].x), grown(plan, pair[1].x));
        for i in 0..plan.len() {
            let j = (i + 1) % plan.len();
            let side = plan[j] - plan[i];
            let fall = pair[0] - pair[1];
            // Out from the edge, turned with the slope of this part.
            let out = Vec3::new(side.y, 0., -side.x).normalize() * fall.y - Y * fall.x;
            let four = [at(&hi, i, pair[0].y), at(&hi, j, pair[0].y), at(&lo, j, pair[1].y), at(&lo, i, pair[1].y)];
            quad(mesh, four, out, color)?;
        }
    }
    Ok(())
}

/// A level floor over `plan`, or its underside.
pub(super) fn level(mesh: &mut Mesh, c: Vec3, plan: &[Vec2], up: bool, color: Color) -> EngineResult<()> {
    let mid = mesh.add_point(c)?;
    mesh.set_point_color(mid, color)?;
    let mut ids = Vec::new();
    for p in plan {
        let id = mesh.add_point(c + Vec3::new(p.x, 0., p.y))?;
        mesh.set_point_color(id, color)?;
        ids.push(id);
    }
    for i in 0..ids.len() {
        let (a, b) = (ids[i], ids[(i + 1) % ids.len()]);
        if up { mesh.add_triangle(mid, b, a)? } else { mesh.add_triangle(mid, a, b)? }
    }
    Ok(())
}

/// A band let into the floor along `plan`, `wide` inwards from it.
pub(super) fn inlay(mesh: &mut Mesh, c: Vec3, plan: &[Vec2], wide: f32, color: Color) -> EngineResult<()> {
    moulding(mesh, c, plan, &[Vec2::new(-wide, 0.), Vec2::ZERO], color)
}

/// A straight band let into the floor.
pub(super) fn strip(mesh: &mut Mesh, a: Vec3, b: Vec3, wide: [f32; 2], color: Color) -> EngineResult<()> {
    let side = (b - a).cross(Y).normalize() * 0.5;
    quad(mesh, [a - side * wide[0], b - side * wide[1], b + side * wide[1], a + side * wide[0]], Y, color)
}

/// One cut face of crystal, seen from both sides. The third edge of the
/// barycentric coordinates catches light as well (`crystal.wgsl`).
pub(super) fn facet(mesh: &mut Mesh, corners: [Vec3; 3], color: Color) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&corners, 0.);
    let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize();
    let mut ids = Vec::with_capacity(3);
    for (p, uv) in corners.into_iter().zip([[0., 0.], [1., 0.], [0., 1.]]) {
        let id = mesh.add_point(p)?;
        mesh.set_point_normal(id, normal)?;
        mesh.set_point_color(id, color)?;
        mesh.set_point_uv(id, uv)?;
        ids.push(id);
    }
    mesh.add_triangle(ids[0], ids[1], ids[2])?;
    mesh.add_triangle(ids[2], ids[1], ids[0])
}

/// A long cut crystal with points at both ends.
pub(in crate::towns) fn shard(mesh: &mut Mesh, top: Vec3, tip: Vec3, r: f32, sides: usize, color: Color) -> EngineResult<()> {
    let along = (tip - top).normalize();
    let across = along.any_orthonormal_vector();
    let waist = top.lerp(tip, 0.3);
    let at = |i: usize| waist + Quat::from_axis_angle(along, TAU * i as f32 / sides as f32) * across * r;
    for i in 0..sides {
        facet(mesh, [top, at(i), at(i + 1)], color)?;
        facet(mesh, [tip, at(i + 1), at(i)], color)?;
    }
    Ok(())
}

/// A slab with carved edges: what one walks on, its moulding below, a gold
/// line let in along its edge. Its top is at `top`.
pub(super) fn terrace(w: &mut Carving, top: Vec3, plan: &[Vec2], thick: f32) -> EngineResult<()> {
    slab(w, top, plan, thick, false)
}

/// The same, of polished `dark` stone or of the city's paving.
pub(super) fn slab(w: &mut Carving, top: Vec3, plan: &[Vec2], thick: f32, dark: bool) -> EngineResult<()> {
    if dark {
        level(&mut w.night, top, plan, true, night())?;
    } else {
        level(&mut w.paving, top, plan, true, ivory())?;
    }
    let v = Vec2::new;
    // The lip falls away from the floor's edge, so nobody stands on it.
    let profile = [v(0., 0.), v(0.07, -0.05), v(0.07, -0.2), v(-0.03, -0.27), v(0.02, -0.33), v(0.02, -thick * 0.62), v(-0.2, -thick * 0.8), v(-0.5, -thick)];
    moulding(&mut w.marble, top, plan, &profile, ivory())?;
    level(&mut w.marble, top - Y * thick, &grown(plan, -0.5), false, ivory())?;
    // A gilt cord in the hollow of the moulding.
    let cord: Vec<_> = grown(plan, 0.02).iter().map(|p| top + Vec3::new(p.x, -0.27, p.y)).collect();
    for i in 0..cord.len() {
        rib(&mut w.gilt, &[(cord[i], 0.05), (cord[(i + 1) % cord.len()], 0.05)], gold())?;
    }
    inlay(&mut w.gilt, top + Y * PROUD, &grown(plan, -0.34), 0.09, gold())
}

/// Ribs that gather under a floor into a hanging boss with a crystal: from
/// the plan's corners (or every `each`th) down to `drop` metres below.
pub(super) fn pendant(w: &mut Carving, pane: &mut Mesh, top: Vec3, plan: &[Vec2], each: usize, drop: f32) -> EngineResult<()> {
    let boss = top - Y * drop;
    for p in grown(plan, -0.7).iter().step_by(each) {
        let rim = top + Vec3::new(p.x, 0.12, p.y);
        let path = bend(rim, top + Vec3::new(p.x * 0.3, -drop * 0.32, p.y * 0.3), boss, 8);
        rib(&mut w.marble, &tapered(&path, 0.34, 0.13), ivory())?;
        let below: Vec<_> = path[..7].iter().map(|p| *p - Y * 0.3).collect();
        rib(&mut w.gilt, &tapered(&below, 0.07, 0.05), gold())?;
    }
    rib(&mut w.marble, &[(boss + Y * 0.9, 0.2), (boss + Y * 0.3, 0.52), (boss - Y * 0.2, 0.44), (boss - Y * 0.8, 0.12)], ivory())?;
    hoop(&mut w.gilt, boss + Y * 0.26, 0.55, 0.07, Quat::IDENTITY, gold())?;
    shard(pane, boss - Y * 0.6, boss - Y * 3.1, 0.34, 6, rgba(150, 190, 255, 130))?;
    rib(&mut w.light, &[(boss - Y * 0.8, 0.03), (boss - Y * 1.4, 0.09), (boss - Y * 2.5, 0.012)], rgb(176, 208, 255))
}

/// A straight course of moulding from `a` to `b`: `profile` from its top
/// to its bottom, so far `out` and so high.
pub(super) fn course(mesh: &mut Mesh, a: Vec3, b: Vec3, out: Vec3, profile: &[Vec2]) -> EngineResult<()> {
    for pair in profile.windows(2) {
        let at = |p: Vec3, v: Vec2| p + out * v.x + Y * v.y;
        let fall = pair[0] - pair[1];
        let look = out * fall.y - Y * fall.x;
        quad(mesh, [at(a, pair[0]), at(b, pair[0]), at(b, pair[1]), at(a, pair[1])], look, ivory())?;
    }
    Ok(())
}

/// A block along the ground from `a` to `b`, for feet and shots alone.
pub(super) fn block(solid: &mut Mesh, a: Vec3, b: Vec3, half: f32, high: f32) -> EngineResult<()> {
    let along = (b - a).normalize();
    let side = along.with_y(0.).normalize().cross(Y) * half;
    let p = |q: Vec3, s: f32, h: f32| q + side * s + Y * h;
    for (corners, out) in [
        ([p(a, -1., high), p(b, -1., high), p(b, 1., high), p(a, 1., high)], Y),
        ([p(a, -1., 0.), p(b, -1., 0.), p(b, 1., 0.), p(a, 1., 0.)], -Y),
        ([p(a, 1., 0.), p(b, 1., 0.), p(b, 1., high), p(a, 1., high)], side),
        ([p(a, -1., 0.), p(b, -1., 0.), p(b, -1., high), p(a, -1., high)], -side),
        ([p(a, -1., 0.), p(a, 1., 0.), p(a, 1., high), p(a, -1., high)], -along),
        ([p(b, -1., 0.), p(b, 1., 0.), p(b, 1., high), p(b, -1., high)], along),
    ] {
        quad(solid, corners, out, ivory())?;
    }
    Ok(())
}

/// A carved post with a gilded collar, `h` high.
pub(super) fn baluster(w: &mut Carving, foot: Vec3, h: f32) -> EngineResult<()> {
    let at = |t: f32| foot + Y * h * t;
    let path = [(at(-0.12), 0.12), (at(0.12), 0.12), (at(0.2), 0.065), (at(0.45), 0.1), (at(0.8), 0.055), (at(1.02), 0.1)];
    rib(&mut w.marble, &path, ivory())?;
    rib(&mut w.gilt, &[(at(0.17), 0.09), (at(0.22), 0.09)], gold())
}

/// A pierced balustrade along `line`, solid to the touch.
pub(super) fn balustrade(w: &mut Carving, line: &[Vec3]) -> EngineResult<()> {
    const HIGH: f32 = 1.02;
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        block(&mut w.solid, a, b, 0.12, HIGH)?;
        let n = (a.distance(b) / 1.9).round().max(1.) as usize;
        let at = |t: f32, h: f32| a.lerp(b, t) + Y * h;
        for (h, wide, tall) in [(HIGH, 0.115, 0.06), (0.16, 0.07, 0.05)] {
            let along = (b - a).normalize() * 0.05;
            bar(&mut w.marble, &[(at(0., h) - along, Vec2::new(wide, tall)), (at(1., h) + along, Vec2::new(wide, tall))], 8, Y, ivory())?;
        }
        for i in 0..n {
            let (s, e) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            baluster(w, at(s, 0.), HIGH)?;
            tracery(&mut w.marble, [at(s, 0.18), at(e, 0.18), at(e, HIGH - 0.05), at(s, HIGH - 0.05)])?;
        }
    }
    let end = line[line.len() - 1];
    baluster(w, end, HIGH)
}

/// A walk with carved edges, a balustrade on both and a thread of light
/// below them. Its last `bare` places lie on another floor and get none.
pub(super) fn promenade(w: &mut Carving, walk: &Walkway, thick: f32, bare: usize, glow: Color) -> EngineResult<()> {
    let floor = walk.mesh(thick, ivory())?;
    w.solid.append_translated(&floor, Vec3::ZERO)?;
    w.paving.append_translated(&floor, Vec3::ZERO)?;
    let edges: Vec<_> = walk.edges().collect();
    let edges = &edges[..edges.len() - bare];
    for side in 0..2 {
        let line: Vec<_> = edges.iter().map(|e| e[side].lerp(e[1 - side], 0.04)).collect();
        balustrade(w, &line)?;
        let lip = |out: f32, down: f32| -> Vec<Vec3> { edges.iter().map(|e| e[side] + (e[side] - e[1 - side]).normalize() * out - Y * down).collect() };
        // The walk's edge is carved: a deep moulding with a gilded cord.
        let fascia: Vec<_> = lip(0.02, 0.32).into_iter().map(|p| (p, Vec2::new(0.13, 0.27))).collect();
        bar(&mut w.marble, &fascia, 8, Y, ivory())?;
        rib(&mut w.gilt, &tapered(&lip(0.16, 0.3), 0.045, 0.045), gold())?;
        rib(&mut w.light, &tapered(&lip(0.1, 0.62), 0.028, 0.028), glow)?;
    }
    // A gilded line in the paving, a hand from each rail.
    for pair in edges.windows(2) {
        for (s, t) in [(0.09, 0.105), (0.895, 0.91)] {
            let p = |e: &[Vec3; 2], x: f32| e[0].lerp(e[1], x) + Y * PROUD;
            quad(&mut w.gilt, [p(&pair[0], s), p(&pair[1], s), p(&pair[1], t), p(&pair[0], t)], Y, gold())?;
        }
    }
    Ok(())
}

/// Two crossing curves, like stems, in the opening between four corners
/// (its foot, then its head).
pub(super) fn tracery(mesh: &mut Mesh, [a, b, c, d]: [Vec3; 4]) -> EngineResult<()> {
    let head = d.lerp(c, 0.5);
    for (foot, side) in [(a, b), (b, a)] {
        let path = bend(foot, side.lerp(d.lerp(c, 0.5), 0.35), head.lerp(if foot == a { d } else { c }, 0.55), 4);
        rib(mesh, &tapered(&path, 0.034, 0.026), ivory())?;
    }
    Ok(())
}

/// A wall of one bay with a pointed opening through it.
pub(super) struct Bay {
    /// The middle of its foot, on the wall's middle plane.
    pub foot: Vec3,
    /// Along the wall, and out of it.
    pub along: Vec3,
    pub out: Vec3,
    /// Width, height and thickness of the wall.
    pub size: Vec3,
    /// Half the opening's width, its sill, where the arch begins, its peak.
    pub half: f32,
    pub sill: f32,
    pub spring: f32,
    pub peak: f32,
}

impl Bay {
    fn at(&self, x: f32, y: f32, out: f32) -> Vec3 {
        self.foot + self.along * x + Y * y + self.out * out
    }

    /// Half of the opening's edge, from the sill's end up to the peak.
    fn edge(&self) -> Vec<Vec2> {
        let mut edge = vec![Vec2::new(self.half, self.sill)];
        let rise = self.peak - self.spring;
        let arch = bend(
            Vec3::new(self.half, self.spring, 0.),
            Vec3::new(self.half * 0.96, self.spring + rise * 0.6, 0.),
            Vec3::new(0., self.peak, 0.),
            7,
        );
        edge.extend(arch.iter().map(|p| p.truncate()));
        edge
    }

    pub fn wall(&self, mesh: &mut Mesh) -> EngineResult<()> {
        let (wide, high, deep) = (self.size.x * 0.5, self.size.y, self.size.z * 0.5);
        let edge = self.edge();
        // Each place of the opening looks at one of the wall's outer edge.
        let last = (edge.len() - 2) as f32;
        let outer: Vec<_> = (0..edge.len())
            .map(|i| match i {
                0 | 1 => Vec2::new(wide, edge[i].y),
                _ => {
                    let t = (i - 1) as f32 / last;
                    if t <= 0.5 { Vec2::new(wide, self.spring + (high - self.spring) * t * 2.) } else { Vec2::new(wide * (2. - 2. * t), high) }
                }
            })
            .collect();
        for face in [-1., 1.] {
            let look = self.out * face;
            for side in [-1., 1.] {
                let p = |v: Vec2| self.at(v.x * side, v.y, deep * face);
                for i in 0..edge.len() - 1 {
                    quad(mesh, [p(edge[i]), p(edge[i + 1]), p(outer[i + 1]), p(outer[i])], look, ivory())?;
                }
                if face > 0. {
                    for i in 0..edge.len() - 1 {
                        let q = |v: Vec2, d: f32| self.at(v.x * side, v.y, d);
                        let four = [q(edge[i], deep), q(edge[i + 1], deep), q(edge[i + 1], -deep), q(edge[i], -deep)];
                        quad(mesh, four, -self.along * side - Y * 0.2, ivory())?;
                    }
                }
            }
            if self.sill > 0. {
                quad(mesh, [self.at(-wide, 0., deep * face), self.at(wide, 0., deep * face), self.at(wide, self.sill, deep * face), self.at(-wide, self.sill, deep * face)], look, ivory())?;
            }
        }
        if self.sill > 0. {
            quad(mesh, [self.at(-self.half, self.sill, deep), self.at(self.half, self.sill, deep), self.at(self.half, self.sill, -deep), self.at(-self.half, self.sill, -deep)], Y, ivory())?;
        }
        Ok(())
    }

    /// Mouldings round the opening on one side of the wall (`face` 1 or -1).
    pub fn surround(&self, w: &mut Carving, face: f32) -> EngineResult<()> {
        let d = self.size.z * 0.5 * face;
        let edge = self.edge();
        for (grow, r, out, gilt) in [(0.16, 0.11, 0.03, false), (0.33, 0.055, 0.03, true)] {
            let mut path = Vec::new();
            for side in [1., -1.] {
                let half = edge.iter().map(|p| {
                    let lift = ((p.y - self.spring) / (self.peak - self.spring)).clamp(0., 1.) * grow * 1.3;
                    (self.at((p.x + grow * (1. - 0.7 * lift.min(1.))) * side * f32::from(p.x > 1e-3), p.y + lift, d + out * face), r)
                });
                if side > 0. { path.extend(half) } else { path.extend(half.rev().skip(1)) }
            }
            rib(if gilt { &mut w.gilt } else { &mut w.marble }, &path, if gilt { gold() } else { ivory() })?;
        }
        Ok(())
    }

    /// Leaded crystal in the opening, in rows of cut faces, with a mullion
    /// that forks into the arch.
    pub fn glaze(&self, w: &mut Carving, pane: &mut Mesh, tints: [Color; 2]) -> EngineResult<()> {
        let edge = self.edge();
        let half_at = |y: f32| {
            edge.windows(2)
                .find(|p| y <= p[1].y)
                .map_or(0., |p| p[0].x + (p[1].x - p[0].x) * (y - p[0].y) / (p[1].y - p[0].y).max(1e-4))
        };
        const ROWS: usize = 7;
        let y = |i: usize| self.sill + (self.peak - self.sill) * i as f32 / ROWS as f32;
        for side in [-1., 1.] {
            for i in 0..ROWS {
                let (lo, hi) = (half_at(y(i)), if i + 1 == ROWS { 0. } else { half_at(y(i + 1)) });
                let p = |x: f32, h: f32, d: f32| self.at(x * side, h, d);
                let mid = p((lo + hi) * 0.25, (y(i) + y(i + 1)) * 0.5, 0.07);
                let ring = [p(0., y(i), 0.), p(lo, y(i), 0.), p(hi, y(i + 1), 0.), p(0., y(i + 1), 0.)];
                for k in 0..4 {
                    let (a, b) = (ring[k], ring[(k + 1) % 4]);
                    if a.distance(b) > 0.02 {
                        facet(pane, [a, b, mid], tints[(i + k) % 2])?;
                    }
                }
            }
            let fork = bend(self.at(0., self.spring - 0.5, 0.), self.at(self.half * 0.25 * side, self.spring + 0.5, 0.), self.at(self.half * 0.93 * side, self.spring + (self.peak - self.spring) * 0.42, 0.), 5);
            rib(&mut w.marble, &tapered(&fork, 0.085, 0.06), ivory())?;
        }
        rib(&mut w.marble, &[(self.at(0., self.sill, 0.), 0.1), (self.at(0., self.peak, 0.), 0.07)], ivory())?;
        for h in [0.3, 0.62] {
            let y = self.sill + (self.spring - self.sill) * h;
            rib(&mut w.gilt, &[(self.at(-self.half, y, 0.), 0.035), (self.at(self.half, y, 0.), 0.035)], gold())?;
        }
        Ok(())
    }
}
