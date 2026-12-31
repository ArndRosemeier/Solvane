//! The rooms aboard the Silver Sovereign that nobody was meant to find: the charts on the walls
//! of the pilot's cabin, and the warm benches behind the singing wall of the drowned bath.
use super::hewn::{block, SAWN};
use super::room::Room;
use super::works::foot_along;
use super::*;
use solvane_areas::noise::{fbm2, smoothstep, Rng};

/// Points across and up one chart.
const CHART: [usize; 2] = [26, 18];

impl Casting {
    /// Sea charts pinned to every wall, edge over edge, each of the same two coasts.
    pub(super) fn charts(&mut self, room: &Room) -> EngineResult<()> {
        const LOOKS: usize = 22;
        let mut rng = Rng::new(611);
        for i in 0..LOOKS {
            let a = TAU * (i as f32 + rng.range([0.2, 0.6])) / LOOKS as f32;
            let half = Vec2::new(rng.range([0.42, 0.74]), rng.range([0.3, 0.5]));
            let y = rng.range([1.35, 2.55]);
            let look = Vec3::new(a.sin(), 0., a.cos());
            let Some(foot) = foot_along(room, Y * y, look, 0.) else { continue };
            // No chart hangs where a way opens.
            if room.on_a_way(foot.at, 0.9) {
                continue;
            }
            let side = foot.out.cross(Y);
            let mid = foot.at + Y * y;
            let ends = [-1., 1.].map(|s| room.wall(mid + foot.out * 1.2 + side * half.x * s, -foot.out, 1.9));
            let [Some(l), Some(r)] = ends else { continue };
            self.chart([l, r], foot.out, half.y, i as u64)?;
        }
        Ok(())
    }

    /// One chart between two points of the wall, its lower corners curling off it.
    fn chart(&mut self, [l, r]: [Vec3; 2], out: Vec3, high: f32, seed: u64) -> EngineResult<()> {
        let [n, rows] = CHART;
        let curl = 0.05 + 0.1 * (seed as f32 * 2.1).sin().abs();
        let spot = |i: usize, j: usize| {
            let (u, v) = (i as f32 / (n - 1) as f32, j as f32 / (rows - 1) as f32);
            let corner = (2. * u - 1.).abs().powi(4) * (1. - v).powi(2) * curl;
            l.lerp(r, u) + Y * (v * 2. - 1.) * high + out * (0.07 + 0.004 * (seed % 5) as f32 + corner)
        };
        let ink = |i: usize, j: usize| {
            let (x, y) = (i as f32 * 0.13, j as f32 * 0.13);
            let land = fbm2(602, x + seed as f32 * 0.7, y, 4);
            let paper = rgb(206, 178, 128).lerp(rgb(150, 112, 70), smoothstep(-0.1, 0.5, fbm2(9 + seed, x, y, 3)));
            // A coast is a dark line with hatching on its seaward side; rhumb lines cross the sea.
            let coast = 1. - smoothstep(0.02, 0.07, (land - 0.08).abs());
            let line = (i + 2 * j + seed as usize) % 9 == 0 && land < 0.02;
            let edge = i == 0 || j == 0 || i == n - 1 || j == rows - 1;
            let worn = if edge { 0.35 } else { 0. };
            paper.lerp(rgb(58, 40, 30), (coast * 0.8 + if line { 0.35 } else { 0. } + worn).min(0.85))
        };
        for back in [false, true] {
            let mut ids = Vec::with_capacity(n * rows);
            for j in 0..rows {
                for i in 0..n {
                    let id = self.cloth.add_point(spot(i, j))?;
                    self.cloth.set_point_color(id, ink(i, j))?;
                    ids.push(id);
                }
            }
            for j in 0..rows - 1 {
                for i in 0..n - 1 {
                    let [a, b, c, d] = [j * n + i, j * n + i + 1, (j + 1) * n + i + 1, (j + 1) * n + i].map(|k| ids[k]);
                    // `l` to `r` runs along `side`, which is out × up: seen from the room it goes left.
                    if back {
                        self.cloth.add_quad(a, b, c, d)?;
                    } else {
                        self.cloth.add_quad(a, d, c, b)?;
                    }
                }
            }
        }
        for u in [0.03, 0.97] {
            let nail = l.lerp(r, u) + Y * high * 0.94 + out * 0.09;
            boss(&mut self.bronze, nail, 0.025, iron())?;
        }
        Ok(())
    }

    /// Two steps of warm stone round the walls to sit on, slab by slab.
    pub(super) fn bath_benches(&mut self, room: &Room) -> EngineResult<()> {
        const LOOKS: usize = 26;
        let mut rng = Rng::new(1200);
        for i in 0..LOOKS {
            let a = TAU * (i as f32 + 0.5) / LOOKS as f32;
            let Some(foot) = foot_along(room, Y * 1.2, Vec3::new(a.sin(), 0., a.cos()), 0.) else { continue };
            if room.on_a_way(foot.at, 1.7) {
                continue;
            }
            let side = foot.out.cross(Y);
            let axes = [side, Y, foot.out];
            let long = foot.at.length() * TAU / LOOKS as f32 * 0.5;
            for (deep, top) in [(1.0, 0.46), (0.42, 0.94)] {
                let tone = rgb(196, 204, 190).lerp(rgb(112, 146, 134), rng.range([0., 0.8]));
                let low = -0.3;
                let c = foot.at + foot.out * (deep * 0.5 - 0.12) + Y * (top + low) * 0.5;
                let h = Vec3::new(long * rng.range([0.96, 1.04]), (top - low) * 0.5, deep * 0.5 + 0.12);
                block(&mut self.stone, c, axes, h, tone, SAWN, &mut rng)?;
            }
            let mut stop = Place::new(0., 0., 0.).with_yaw_deg(flat::yaw_of(foot.out));
            stop.position = foot.at + foot.out * 0.4 + Y * 0.23;
            self.turned.push((stop, Vec3::new(long, 0.23, 0.5)));
        }
        Ok(())
    }
}
