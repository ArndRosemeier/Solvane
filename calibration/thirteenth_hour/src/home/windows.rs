//! Round windows let into the floors' curves, a great rose in the north wall.
//! One walks over them, so the glass lies level with the floor and its
//! leading hardly stands out of it.
use super::kit::{chance, Kit};
use super::{brass, Made, Make};
use crate::room::{Side, HALF, LEVEL, ROUND};
use engine::prelude::*;
use std::f32::consts::TAU;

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
                    // Flat sheets for the glass's shader: u from 2 to 3.
                    for (&(p, up), uv) in corners.iter().zip([[2., 0.], [2., 1.], [3., 1.], [3., 0.]]) {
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
        super::kit::bar(m, &path, 6, brass())
    }

    /// The whole window: clear in the middle, coloured toward its rim.
    fn build(&self, k: usize, kit: &mut Kit, clear: &mut Mesh, stained: &mut Mesh) -> EngineResult<()> {
        let n = self.petals;
        let step = TAU / n as f32;
        let r = self.r;
        let rings = if n > 9 { vec![0.17, 0.5, 0.8, 0.96] } else { vec![0.2, 0.74, 0.95] };
        let circle = |far: f32| -> Vec<_> {
            let n = (far * 22.).ceil().max(16.) as usize;
            (0..=n).map(|i| (TAU * i as f32 / n as f32, far)).collect()
        };
        // Rose, amber, sea and violet by turns, each pane its own depth.
        let hues = [(214, 92, 104), (236, 176, 84), (74, 168, 170), (142, 104, 196), (92, 136, 204)];
        for i in 0..n {
            let turns = [step * i as f32, step * (i as f32 + 1.)];
            let seed = (k * 97 + i) as u32;
            let mut inner = 0.;
            for (j, &out) in rings.iter().enumerate() {
                let last = j + 1 == rings.len();
                let span = [inner * r, out * r];
                inner = out;
                if last || j == 0 || (n > 9 && j == 2 && i % 2 == 0) {
                    let hue = hues[(i + j * 2 + k) % hues.len()];
                    let deep = 0.8 + chance(seed + j as u32 * 13) * 0.4;
                    let f = |v: i32| (v as f32 * deep).min(255.) as u8;
                    let alpha = if last { 150 } else { 110 };
                    self.cell(stained, turns, span, rgba(f(hue.0), f(hue.1), f(hue.2), alpha))?;
                } else {
                    self.cell(clear, turns, span, rgba(196, 214, 226, 34))?;
                }
            }
            // A mullion to each join and an arch of tracery over each light.
            self.lead(&mut kit.gilt, &[(turns[0], rings[0] * r), (turns[0], 0.6 * r), (turns[0], 0.955 * r)], 0.022)?;
            let mid = (turns[0] + turns[1]) * 0.5;
            let spring = if n > 9 { 0.5 } else { 0.46 };
            for (a, b) in [(turns[0], mid), (turns[1], mid)] {
                let arch: Vec<_> = (0..=6)
                    .map(|i| {
                        let t = i as f32 / 6.;
                        let rise = (t * std::f32::consts::FRAC_PI_2).sin();
                        (a + (b - a) * t, (spring + (0.79 - spring) * rise) * r)
                    })
                    .collect();
                self.lead(&mut kit.gilt, &arch, 0.017)?;
            }
        }
        for (far, gauge) in [(0.17 * r, 0.026), (0.79 * r, 0.02), (0.955 * r, 0.026)] {
            self.lead(&mut kit.gilt, &circle(far), gauge)?;
        }
        // The rim, broad and low, and its walk of brass studs.
        self.lead(&mut kit.gilt, &circle(r + 0.02), 0.07)?;
        let studs = (r * 11.) as usize;
        for i in 0..studs {
            let (p, _) = self.point(TAU * i as f32 / studs as f32, r + 0.16);
            super::kit::knob(&mut kit.gilt, p, 0.017)?;
        }
        Ok(())
    }

    /// The wall's thickness round it, `deep` metres outward.
    pub fn reveal(&self, m: &mut Mesh, deep: f32, color: Color) -> EngineResult<()> {
        let n = (self.r * 14.) as usize;
        let spot = |i: usize| {
            let (p, up) = self.point(TAU * (i % n) as f32 / n as f32, self.r);
            [p, p - up * deep]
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
    let mut out = vec![Window::new(Side::NORTH.at(0., 0.).0, 4.4, 16)];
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
    for (k, window) in all.iter().enumerate() {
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
