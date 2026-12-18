//! Passages: ways through a block at the level of the land round it, from
//! one cleft to the next along the strike. The land is cut down to its base
//! along the passage ([`District::sample`]) and the rock above stays as a
//! roof ([`District::rock`]): a tunnel under the plateau, with a gully
//! through the talus at each mouth.

use super::{Frame, Located, Slab, Stand};
use crate::noise::{hash3, unit};
use crate::recipes::DistrictSpec;
use crate::world::{seg_dist, P2};

/// A passage's walls stand this far apart from sheer to its full width,
/// metres.
pub(super) const WALL_M: f32 = 2.0;
/// The roof over a passage is at least this thick, metres; thinner, the
/// passage is an open gully.
pub(super) const LEAST_ROOF_M: f32 = 3.0;
/// Passages keep this far from each other, metres.
const APART_M: f32 = 140.0;
/// A mouth's gully runs on at most this far past the block, metres.
const GULLY_M: f32 = 90.0;

/// One passage, in the layout the slabs are laid in.
#[derive(Clone, Debug)]
pub(super) struct Passage {
    pub a: P2,
    pub b: P2,
    /// Half its width at the floor, metres.
    pub half_m: f32,
    /// Its height at the middle, metres.
    pub height_m: f32,
}

impl Passage {
    /// How far a layout point lies from the passage's middle line, metres.
    pub fn off(&self, q: P2) -> f32 {
        seg_dist(q, self.a, self.b).0
    }

    /// The ceiling `off` metres from the middle line, in metres over the
    /// floor: an arch, lower towards the walls.
    pub fn ceiling(&self, off: f32) -> f32 {
        let t = (off / (self.half_m + WALL_M)).min(1.0);
        self.height_m * (0.55 + 0.45 * (1.0 - t * t).sqrt())
    }
}

/// The passages through the standing slabs: each along the strike through
/// one plateau, from the open ground on one side to the open ground on the
/// other, if that is not too far and `roofed` says the block is tall
/// enough to roof it.
pub(super) fn trace(
    f: &Frame,
    spec: &DistrictSpec,
    slabs: &[Slab],
    located: &Located,
    roofed: &dyn Fn(&Passage) -> bool,
) -> Vec<Passage> {
    let stands = |u: f32, v: f32| {
        located
            .slab(u, v)
            .is_some_and(|i| slabs[i].stand != Stand::Out)
    };
    // The caps in the order of their lot, so the same few are tried first
    // whatever else changes.
    let mut order: Vec<usize> = (0..slabs.len())
        .filter(|i| slabs[*i].stand == Stand::Cap)
        .collect();
    order.sort_by_key(|i| hash3(f.seed ^ 0x7A55, slabs[*i].block.0, slabs[*i].block.1 ^ (*i as i64) << 20));
    let mut out: Vec<Passage> = vec![];
    for i in order {
        if out.len() >= spec.passages as usize {
            break;
        }
        let s = &slabs[i];
        let lot = |salt: u64| unit(hash3(f.seed ^ salt, i as i64, 0));
        let u = s.u[0] + (s.u[1] - s.u[0]) * (0.3 + 0.4 * lot(0x7A56));
        let mid = (s.v[0] + s.v[1]) * 0.5;
        // Out of the block both ways, then on through the talus.
        let leave = |dir: f32| {
            let mut v = mid;
            while stands(u, v) && (v - mid).abs() < spec.passage_m[1] {
                v += dir * 4.0;
            }
            let edge = v;
            while !stands(u, v) && (v - edge).abs() < GULLY_M {
                v += dir * 4.0;
            }
            // Stop short of the next block's wall.
            (edge, if stands(u, v) { edge + (v - edge) * 0.5 } else { v })
        };
        let ((e0, v0), (e1, v1)) = (leave(-1.0), leave(1.0));
        let (a, b) = (f.xz(u, e0), f.xz(u, e1));
        let through = (b[0] - a[0]).hypot(b[1] - a[1]);
        if through < spec.passage_m[0] || through > spec.passage_m[1] {
            continue;
        }
        let (a, b) = (f.xz(u, v0), f.xz(u, v1));
        let near = |p: &Passage| {
            [a, b].iter().any(|q| p.off(*q) < APART_M)
                || [p.a, p.b].iter().any(|q| seg_dist(*q, a, b).0 < APART_M)
        };
        if out.iter().any(near) {
            continue;
        }
        let way = Passage {
            a,
            b,
            half_m: 4.5 + 2.5 * lot(0x7A57),
            height_m: 9.0 + 5.0 * lot(0x7A58),
        };
        if roofed(&way) {
            out.push(way);
        }
    }
    out
}
