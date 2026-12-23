//! An overhead supply line with a boarded inspection walk. Its ends are
//! measured against the actual overlap of the two facing walls.
use super::super::{crown::rib, works::*};
use super::{beam, Batch, Y};
use engine::prelude::*;

pub(super) fn crossing([a, b]: [Vec3; 2], ends: [f32; 2], v: Vec3) -> Option<Deck> {
    let u = Vec3::new(v.z, 0., -v.x);
    let width = (b - a).dot(u);
    let z = a.dot(v).max(b.dot(v)) + 1.01;
    if !(6.0..=13.).contains(&width) || (a.y - b.y).abs() > 1.4 || z + 0.98 > ends[0].min(ends[1]) {
        return None;
    }
    let y = a.y.max(b.y) + 1.23;
    Some(Deck {
        centre: a + v * (z - a.dot(v)) + Y * (y - a.y) + u * (width * 0.5),
        u,
        v,
        half: width * 0.5,
        depth: 0.73,
    })
}

impl Batch {
    pub(super) fn gantry(&mut self, d: Deck, eaves: [f32; 2], seed: u32) -> EngineResult<()> {
        d.planks(self)?;
        d.rail(&mut self.frame, d.depth)?;
        let edge = |x, y| d.at(x, y, -d.depth);
        let w = d.half;
        for (sign, height) in [-1., 1.].into_iter().zip(eaves) {
            let x = w * sign;
            for z in [-d.depth, d.depth] {
                // Even the downhill bracket must bite into the wall.
                let anchor = height - d.centre.y - 0.31;
                let p = d.at(x, anchor, z);
                beam(&mut self.frame, p, d.at(x, 1.21, z), 0.23, iron())?;
                beam(
                    &mut self.wood,
                    p,
                    d.at(x - sign * 1.52, -0.17, z),
                    0.21,
                    rgb(113, 64, 32),
                )?;
                for y in [anchor + 0.07, -0.23, 0.89] {
                    beam(
                        &mut self.frame,
                        d.at(x, y, z),
                        d.at(x, y + 0.16, z),
                        0.32,
                        brass(),
                    )?;
                }
            }
            // Seat the line in a wall flange even on a single-storey wing.
            let p = edge(x, 0.68);
            rib(
                &mut self.frame,
                [(p, 0.33), (p - d.u * sign * 0.24, 0.33)],
                patina(),
            )?;
            let hook = edge(x * 0.53, -0.45);
            beam(&mut self.frame, hook, hook - d.v * 0.4, 0.101, iron())?;
            self.lantern(hook - d.v * 0.37, brass())?;
        }
        let m = &mut self.frame;
        let n = (w * 1.38).ceil() as usize;
        for i in 0..=n {
            let x = w * (2. * i as f32 / n as f32 - 1.);
            beam(m, edge(x, -0.52), edge(x, 0.72), 0.109, iron())?;
            rib(
                m,
                [
                    (edge(x - 0.075, 0.68), 0.266),
                    (edge(x + 0.075, 0.68), 0.266),
                ],
                brass(),
            )?;
            if i < n {
                let (a, b) = if i % 2 == 0 {
                    (-0.49, -0.11)
                } else {
                    (-0.11, -0.49)
                };
                beam(
                    m,
                    edge(x, a),
                    edge(x + 2. * w / n as f32, b),
                    0.091,
                    brass(),
                )?;
            }
        }
        beam(m, edge(-w, -0.48), edge(w, -0.48), 0.128, patina())?;
        rib(
            m,
            // It ends inside the wall flanges, not in their own plane.
            [(edge(0.02 - w, 0.68), 0.214), (edge(w - 0.02, 0.68), 0.214)],
            copper(),
        )?;
        let side = if seed & 1 == 0 { 1. } else { -1. };
        let tap = edge(-w * 0.25 * side, 0.68);
        valve(m, tap, d.u, -d.v, 0.47)?;
        // Either hang the return below the truss or carry its expansion
        // loop over the main, opposite the handwheel.
        if seed & 128 == 0 {
            let at = |t: f32| edge(w * t, -0.73 - 0.58 * (1. - t * t));
            let path: [_; 9] = std::array::from_fn(|i| (at(i as f32 * 0.25 - 1.), 0.114));
            rib(m, path, patina())?;
            for t in [-0.75, -0.25, 0.25, 0.75] {
                beam(m, edge(w * t, -0.44), at(t), 0.073, iron())?;
                rib(
                    m,
                    [(at(t) - d.u * 0.085, 0.16), (at(t) + d.u * 0.085, 0.16)],
                    brass(),
                )?;
            }
            return Ok(());
        }
        let q = |x: f32, y: f32| edge(w * 0.28 * side + x, y);
        rib(
            m,
            [
                (edge(-w, 1.05), 0.093),
                (q(-1., 1.05), 0.093),
                (q(-0.79, 1.19), 0.093),
                (q(-0.79, 1.83), 0.093),
                (q(-0.6, 2.01), 0.093),
                (q(0.6, 2.01), 0.093),
                (q(0.79, 1.83), 0.093),
                (q(0.79, 1.19), 0.093),
                (q(1., 1.05), 0.093),
                (edge(w, 1.05), 0.093),
            ],
            patina(),
        )
    }
}

#[test]
fn align_the_walk_to_both_walls_or_leave_the_flags() {
    let a = Vec3::new(-5., 3.6, 1.);
    let b = Vec3::new(5., 4.7, 2.4);
    let walk = crossing([a, b], [7., 9.], Vec3::Z).unwrap();
    assert!(walk.centre.z - walk.depth > b.z && walk.centre.z + walk.depth < 7.);
    assert!(walk.centre.y > b.y + 1.);
    assert!(crossing([a, b], [4., 9.], Vec3::Z).is_none());
    assert!(crossing([a, b + Y], [7., 9.], Vec3::Z).is_none());
    assert!(crossing([a, b - Vec3::X * 6.], [7., 9.], Vec3::Z).is_none());
}
