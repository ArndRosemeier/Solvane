//! Round windows let into the floors' curves, a great rose in the north wall.
//! One walks over them, so the glass lies level with the floor and its
//! leading hardly stands out of it.
use super::kit::{chance, Kit};
use super::{brass, Made, Make};
use crate::room::{Side, HALF, LEVEL, ROOM, ROUND};
use engine::prelude::*;
use engine::rng::smoothstep;
use std::f32::consts::TAU;

/// How thick the walls are at their thinnest, and how much more in the middle.
pub(super) const THICK: f32 = 0.45;
const SWELL: f32 = 2.3;

pub(super) struct Window {
    /// Where its middle lies on the ground, and the up there.
    pub mid: Vec3,
    up: Vec3,
    /// From the middle to its rim, straight (m).
    pub r: f32,
    petals: usize,
    across: Vec3,
}

/// The nearest ground to a place close to it, and the up there.
pub(super) fn ground_by(p: Vec3) -> (Vec3, Vec3) {
    let core = p.clamp(Vec3::splat(-LEVEL), Vec3::splat(LEVEL));
    let out = (p - core).normalize_or(p.normalize());
    (core + out * ROUND, -out)
}

/// How far the enamel stands off the ground at `p`. The sides swell between
/// their edges: from outside the room is a lantern and no box. Toward the
/// passage and round the rose it draws in again.
pub(super) fn thick(p: Vec3) -> f32 {
    let a = p.abs();
    if a.y >= a.x.max(a.z) {
        return THICK;
    }
    let along = (a.x.min(a.z) / HALF).powi(2);
    let swell = (1. - 0.8 * along) * (1. - (p.y / 10.4).powi(2)).max(0.);
    // A bridge passes close by to the west, and a landing before the passage.
    let kept = if a.x > a.z {
        if p.x > 0. { 1. } else { 0.3 }
    } else if p.z > 0. {
        0.35 - 0.35 * smoothstep(1., 7., p.y) * (1. - smoothstep(4., 8., a.x))
    } else {
        0.3 + 0.7 * smoothstep(4.5, 9., Vec2::new(p.x, p.y).length())
    };
    // The two sides of an edge must agree along it.
    let edge = smoothstep(0.7, 0.9, a.x.min(a.z) / a.x.max(a.z));
    THICK + SWELL * swell * (kept + (0.35 - kept) * edge)
}

/// Where the enamel is over a spot of ground, and the way it looks.
pub(super) fn hull(p: Vec3) -> (Vec3, Vec3) {
    let on = |p: Vec3| {
        let (p, up) = ground_by(p);
        p - up * thick(p)
    };
    let (mid, up) = ground_by(p);
    let a = up.any_orthonormal_vector();
    let b = up.cross(a);
    let e = 0.05;
    let (da, db) = (on(mid + a * e) - on(mid - a * e), on(mid + b * e) - on(mid - b * e));
    (on(mid), -da.cross(db).normalize_or(up))
}

impl Window {
    fn new(toward: Vec3, r: f32, petals: usize) -> Self {
        let (mid, up) = ground_by(toward);
        // Its first petal points the way the world does, seen from outside.
        let level = up.cross(Vec3::Y);
        let across = level.normalize_or(Vec3::X);
        Self { mid, up, r, petals, across }
    }

    /// The ground at a turn round the window, so far from its middle.
    pub fn point(&self, turn: f32, far: f32) -> (Vec3, Vec3) {
        let (s, c) = turn.sin_cos();
        let way = self.across * c + self.across.cross(self.up) * s;
        // Over a curve the straight distance shrinks: reach out until it fits.
        let mut reach = far;
        let mut spot = ground_by(self.mid + way * reach);
        for _ in 0..5 {
            let got = spot.0.distance(self.mid).max(1e-4);
            reach *= far / got;
            spot = ground_by(self.mid + way * reach);
        }
        spot
    }

    /// Glass between two rings and two turns, following the ground.
    fn cell(&self, m: &mut Mesh, turns: [f32; 2], rings: [f32; 2], color: Color) -> EngineResult<()> {
        let nu = ((turns[1] - turns[0]) * rings[1] / 0.45).ceil().max(1.) as usize;
        let nv = ((rings[1] - rings[0]) / 0.45).ceil().max(1.) as usize;
        let spot = |i: usize, j: usize| {
            let t = turns[0] + (turns[1] - turns[0]) * i as f32 / nu as f32;
            let far = rings[0] + (rings[1] - rings[0]) * j as f32 / nv as f32;
            self.point(t, far.max(0.02))
        };
        for i in 0..nu {
            for j in 0..nv {
                let corners = [spot(i, j), spot(i, j + 1), spot(i + 1, j + 1), spot(i + 1, j)];
                for back in [false, true] {
                    let mut ids = vec![];
                    // To the glass's shader u 2.5 is a flat sheet without an edge.
                    for (&(p, up), uv) in corners.iter().zip([[2.5, 0.], [2.5, 1.], [2.5, 1.], [2.5, 0.]]) {
                        let id = m.add_point(p - up * 0.012)?;
                        m.set_point_normal(id, if back { -up } else { up })?;
                        m.set_point_color(id, color)?;
                        m.set_point_uv(id, uv)?;
                        ids.push(id);
                    }
                    if !back {
                        ids.reverse();
                    }
                    m.add_face(&ids)?;
                }
            }
        }
        Ok(())
    }

    /// A lead or a brass bar along `path` (turn, distance), half sunk.
    fn lead(&self, m: &mut Mesh, path: &[(f32, f32)], r: f32) -> EngineResult<()> {
        let path: Vec<_> = path
            .iter()
            .map(|&(t, far)| {
                let (p, up) = self.point(t, far);
                (p - up * (0.012 + r * 0.45), r)
            })
            .collect();
        super::kit::bar(m, &path, 5, brass())
    }

    /// A round of coloured glass inside a small lead (its first and last
    /// points are one), a little over the pane it lies on.
    fn jewel(&self, m: &mut Mesh, rim: &[(f32, f32)], color: Color) -> EngineResult<()> {
        let spots: Vec<_> = rim[1..].iter().map(|&(t, far)| self.point(t, far)).collect();
        for back in [false, true] {
            let mut ids = vec![];
            for &(p, up) in &spots {
                let id = m.add_point(p - up * 0.007)?;
                m.set_point_normal(id, if back { -up } else { up })?;
                m.set_point_color(id, color)?;
                m.set_point_uv(id, [2.5, 0.5])?;
                ids.push(id);
            }
            for i in 1..ids.len() - 1 {
                if back {
                    m.add_triangle(ids[0], ids[i], ids[i + 1])?;
                } else {
                    m.add_triangle(ids[0], ids[i + 1], ids[i])?;
                }
            }
        }
        Ok(())
    }

    /// The whole window: a clear eye to look out of, a ring of tracery, and
    /// colour only along the rim.
    fn build(&self, k: usize, kit: &mut Kit, clear: &mut Mesh, stained: &mut Mesh) -> EngineResult<()> {
        let n = self.petals;
        let step = TAU / n as f32;
        let r = self.r;
        let [eye, ring] = [0.6 * r, 0.87 * r];
        let circle = |far: f32| -> Vec<_> {
            let n = (far * 11.).ceil().max(14.) as usize;
            (0..=n).map(|i| (TAU * i as f32 / n as f32, far)).collect()
        };
        // Rose, amber, sea and violet by turns, each pane its own depth.
        let hues = [(150, 34, 46), (206, 128, 34), (26, 104, 112), (84, 48, 140), (36, 70, 140)];
        for i in 0..n {
            let turns = [step * i as f32, step * (i as f32 + 1.)];
            let seed = (k * 97 + i) as u32;
            self.cell(clear, turns, [0., eye], rgba(110, 138, 176, 8))?;
            self.cell(clear, turns, [eye, ring], rgba(58, 84, 128, 84))?;
            for half in 0..2 {
                let hue = hues[(i * 2 + half + k) % hues.len()];
                let deep = 0.8 + chance(seed + half as u32 * 13) * 0.4;
                let f = |v: i32| (v as f32 * deep).min(255.) as u8;
                let from = turns[0] + step * 0.5 * half as f32;
                self.cell(stained, [from, from + step * 0.5], [ring, r], rgba(f(hue.0), f(hue.1), f(hue.2), 190))?;
            }
            // Two rows of arches that cross, one from each side of the ring,
            // and a ring in every spandrel.
            self.lead(&mut kit.gilt, &[(turns[0], eye), (turns[0], ring)], 0.024)?;
            for (from, to) in [(eye, ring), (ring, eye)] {
                let arch: Vec<_> = (0..=8)
                    .map(|i| {
                        let t = i as f32 / 8.;
                        let rise = (t * std::f32::consts::PI).sin().max(0.).powf(0.7) * 0.82;
                        (turns[0] + step * t, from + (to - from) * rise)
                    })
                    .collect();
                self.lead(&mut kit.gilt, &arch, 0.017)?;
            }
            let small: Vec<_> = (0..=10)
                .map(|i| {
                    let (s, c) = (TAU * i as f32 / 10.).sin_cos();
                    let far = (eye + ring) * 0.5;
                    ((turns[0] + turns[1]) * 0.5 + s * 0.085 * r.min(3.) / far, far + c * 0.085 * r.min(3.))
                })
                .collect();
            self.lead(&mut kit.gilt, &small, 0.014)?;
            let hue = hues[(i * 3 + k + 1) % hues.len()];
            self.jewel(stained, &small, rgba(hue.0 as u8, hue.1 as u8, hue.2 as u8, 150))?;
            self.lead(&mut kit.gilt, &[(turns[0] + step * 0.5, ring), (turns[0] + step * 0.5, r)], 0.014)?;
        }
        for (far, gauge) in [(eye, 0.034), (ring, 0.028), (0.95 * r, 0.026)] {
            self.lead(&mut kit.gilt, &circle(far), gauge)?;
        }
        // The rim, broad and low, and its walk of brass studs.
        self.lead(&mut kit.gilt, &circle(r + 0.01), 0.075)?;
        let studs = (r * 8.) as usize;
        for i in 0..studs {
            let (p, _) = self.point(TAU * i as f32 / studs as f32, r + 0.16);
            super::kit::knob(&mut kit.gilt, p, 0.017)?;
        }
        Ok(())
    }

    /// What the window is from afar at any hour: warm light in a round of glass.
    pub fn lit(&self, m: &mut Mesh) -> EngineResult<()> {
        // Inside of the panes and well clear of them, or the two would flicker.
        const N: usize = 14;
        let mut put = |(p, up): (Vec3, Vec3), color: Color| -> EngineResult<_> {
            let id = m.add_point(p + up * 0.02)?;
            m.set_point_normal(id, -up)?;
            m.set_point_color(id, color)?;
            Ok(id)
        };
        let mid = put((self.mid, self.up), rgb(255, 190, 104))?;
        let rim = (0..N)
            .map(|i| put(self.point(TAU * i as f32 / N as f32, self.r * 0.99), rgb(214, 104, 44)))
            .collect::<EngineResult<Vec<_>>>()?;
        for i in 0..N {
            // It looks outward: the other way round than the panes inside.
            m.add_triangle(mid, rim[(i + 1) % N], rim[i])?;
        }
        Ok(())
    }

    /// The wall's thickness round it, out to the enamel.
    pub fn reveal(&self, m: &mut Mesh, color: Color) -> EngineResult<()> {
        let n = (self.r * 14.) as usize;
        let spot = |i: usize| {
            let (p, _) = self.point(TAU * (i % n) as f32 / n as f32, self.r);
            [p, hull(p).0]
        };
        for i in 0..n {
            let ([a, b], [c, d]) = (spot(i), spot(i + 1));
            let ids = [a, b, d, c]
                .map(|p| {
                    let id = m.add_point(p)?;
                    m.set_point_color(id, color)?;
                    Ok(id)
                })
                .into_iter()
                .collect::<EngineResult<Vec<_>>>()?;
            m.add_face(&ids)?;
        }
        Ok(())
    }
}

/// Where they all are: the rose, one in every corner, one in every curve but
/// the porch's.
pub(super) fn all() -> Vec<Window> {
    let mut out = vec![Window::new(ROOM.at(Side::NORTH, 0., 0.).0, 4.4, 16)];
    for x in [-1., 1.] {
        for y in [-1., 1.] {
            for z in [-1., 1.] {
                out.push(Window::new(Vec3::new(x, y, z) * HALF, 2.45, 8));
            }
            out.push(Window::new(Vec3::new(x * HALF, y * HALF, -2.), 2.2, 8));
            // Beside the rose and beside the porch.
            out.push(Window::new(Vec3::new(x * HALF, 0., y * HALF), 2.2, 8));
        }
    }
    for (y, z) in [(1., -1.), (-1., -1.), (-1., 1.)] {
        out.push(Window::new(Vec3::new(0., y * HALF, z * HALF), 2.2, 8));
    }
    out
}

pub(super) fn build(all: &[Window], kit: &mut Kit, made: &mut Made) -> EngineResult<()> {
    let (mut clear, mut stained) = (Mesh::new(), Mesh::new());
    made.afar.set_surface_material(SurfaceMaterial { emission: 1.1, roughness: 0.4, ..Default::default() });
    for (k, window) in all.iter().enumerate() {
        window.lit(&mut made.afar)?;
        window.build(k, kit, &mut clear, &mut stained)?;
    }
    for (mesh, make) in [(clear, Make::Clear), (stained, Make::Stained)] {
        // Panes are drawn from far to near: in parts, so that they sort.
        for (p, part, _) in mesh.spatial_parts(8., 0.) {
            made.add(part, super::at(p), make, false);
        }
    }
    Ok(())
}
