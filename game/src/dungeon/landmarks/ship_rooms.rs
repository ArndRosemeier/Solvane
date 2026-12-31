//! The rooms aboard the Silver Sovereign that nobody was meant to find: the charts on the walls
//! of the pilot's cabin, and the warm benches behind the singing wall of the drowned bath.
use super::hewn::{block, SAWN};
use super::room::Room;
use super::works::{foot_along, Foot};
use super::*;
use solvane_areas::noise::{fbm2, smoothstep, Rng};

/// Points across and up one chart.
const CHART: [usize; 2] = [26, 18];

impl Casting {
    /// Sea charts pinned to the four walls, edge by edge, each of the same two coasts.
    pub(super) fn charts(&mut self, room: &Room) -> EngineResult<()> {
        const EVERY: f32 = 1.75;
        let mut rng = Rng::new(611);
        for (w, out) in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].into_iter().enumerate() {
            let side = out.cross(Y);
            let [deep, wide] = if w < 2 { [room.size.x, room.size.z] } else { [room.size.z, room.size.x] };
            let n = (wide * 2. / EVERY) as usize;
            for i in 0..n {
                let seed = (w * 16 + i) as u64;
                let along = (i as f32 + 0.5 - n as f32 * 0.5) * EVERY + rng.range([-0.12, 0.12]);
                let half = Vec2::new(rng.range([0.62, 0.84]), rng.range([0.44, 0.6]));
                let mid = side * along + Y * rng.range([1.7, 2.1]);
                let ends = [-1., 1.].map(|s| room.wall(mid + side * half.x * s, -out, deep + 0.8));
                let [Some(l), Some(r)] = ends else { continue };
                // No chart hangs where a way opens, nor across a corner.
                if room.on_a_way(mid - out * deep, 2.6) || (l - r).dot(out).abs() > half.x * 0.5 {
                    continue;
                }
                // A board let into the wall, for the wall itself is never flat enough.
                let along = (r - l).normalize();
                let out = Y.cross(along);
                let board = Vec3::new(half.x + 0.07, half.y + 0.07, 0.3);
                let tone = rgb(104, 80, 58).lerp(rgb(72, 57, 45), rng.f32());
                block(&mut self.enamel, l.midpoint(r) - out * 0.25, [along, Y, out], board, tone, SAWN, &mut rng)?;
                self.chart([l, r], out, half.y, seed)?;
            }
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

    /// Two steps of warm stone to sit on along each of the eight walls, slab by slab.
    pub(super) fn bath_benches(&mut self, room: &Room) -> EngineResult<()> {
        const SLABS: usize = 3;
        let mut rng = Rng::new(1200);
        let walls = |turn: f32| -> Vec<Foot> {
            (0..8)
                .filter_map(|i| {
                    let a = TAU * (i as f32 + turn) / 8.;
                    foot_along(room, Y * 1.2, Vec3::new(a.sin(), 0., a.cos()), 0.)
                })
                // A look down a doorway meets the wall of the room behind it.
                .filter(|f| f.at.length() < room.size.x + 1.2)
                .collect()
        };
        // The corners lie farther off than the middles of the walls.
        let far = |feet: &[Foot]| feet.iter().map(|f| f.at.length()).sum::<f32>() / feet.len().max(1) as f32;
        let [a, b] = [walls(0.), walls(0.5)];
        let feet = if far(&a) < far(&b) { a } else { b };
        for (k, foot) in feet.into_iter().enumerate() {
            let side = foot.out.cross(Y);
            // Neighbours meet in the corners: no two of them lie at one height.
            let lift = 0.025 * (k % 3) as f32;
            let wide = foot.at.length() * 0.8;
            for (deep, low, top, sunk) in [(1.0, -0.3 - lift, 0.44 + lift, 0.), (0.42, 0.2 + lift, 0.92 + lift, 0.05)] {
                for j in 0..SLABS {
                    let along = side * wide * ((j as f32 + 0.5) / SLABS as f32 - 0.5);
                    let at = foot.at + along;
                    if room.on_a_way(at, 0.8) {
                        continue;
                    }
                    let tone = rgb(196, 204, 190).lerp(rgb(112, 146, 134), rng.range([0., 0.8]));
                    let deep = deep + rng.range([-0.03, 0.03]);
                    let c = at + foot.out * (deep * 0.5 - 0.1 - sunk - 0.02 * j as f32) + Y * (top + low) * 0.5;
                    let h = Vec3::new(wide * 0.5 / SLABS as f32 - 0.008 - sunk * 0.4, (top - low) * 0.5, deep * 0.5 + 0.1);
                    block(&mut self.stone, c, [side, Y, foot.out], h, tone, SAWN, &mut rng)?;
                    let mut stop = Place::new(0., 0., 0.).with_yaw_deg(flat::yaw_of(foot.out));
                    stop.position = c;
                    self.turned.push((stop, h));
                }
            }
        }
        Ok(())
    }
}
