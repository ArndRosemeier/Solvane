//! What of a dungeon's built stone and timber stops a walker, read off what
//! is drawn on the loading thread. The boxes laid by hand beside a piece
//! (`Casting::solid`) stay: they are smooth to walk along and on. This closes
//! what they leave open: a carved front, a rib, a beam, a statue's arm.

use super::tide::Wheel;
use crate::land::made_body;
use engine::glam::Mat4;
use engine::prelude::*;
use engine::solids::Solid;
use solvane_areas::dungeon::Warren;
use std::collections::BTreeMap;

/// About how long the boxes along a piece are (m).
const CELL_M: f32 = 0.35;
/// What sticks out of a box laid by hand by less than this is covered (m).
const PROUD_M: f32 = 0.15;
/// What lies this deep in the rock nobody meets (m).
const BURIED_M: f32 = 0.3;
/// What ends lower than this over the floor is stepped over (m).
const LOW_M: f32 = 0.3;
/// The boxes laid by hand are looked up by squares of this size (m).
const SQUARE_M: f32 = 4.;

/// The boxes laid by hand, by where they stand.
struct Laid<'a> {
    boxes: Vec<(Mat4, Vec3)>,
    squares: BTreeMap<[i32; 2], Vec<usize>>,
    warren: &'a Warren,
    land: &'a dyn Fn(f32, f32) -> f32,
}

fn square(x: f32, z: f32) -> [i32; 2] {
    [x, z].map(|v| (v / SQUARE_M).floor() as i32)
}

impl<'a> Laid<'a> {
    fn new(warren: &'a Warren, land: &'a dyn Fn(f32, f32) -> f32, solids: &[(Place, Vec3)]) -> Self {
        let mut squares: BTreeMap<_, Vec<usize>> = BTreeMap::new();
        let mut boxes = vec![];
        for (k, (at, half)) in solids.iter().enumerate() {
            let m = at.to_matrix();
            let reach = m.x_axis.abs() * half.x + m.y_axis.abs() * half.y + m.z_axis.abs() * half.z;
            let [a, b] = [-1., 1.].map(|s| square(at.position.x + s * reach.x, at.position.z + s * reach.z));
            for x in a[0]..=b[0] {
                for z in a[1]..=b[1] {
                    squares.entry([x, z]).or_default().push(k);
                }
            }
            boxes.push((m.inverse(), *half));
        }
        Self { boxes, squares, warren, land }
    }

    /// Whether `p` lies `deep` metres in the rock or the earth. (Over the land
    /// the carve says nothing.)
    fn in_ground(&self, p: Vec3, deep: f32) -> bool {
        self.warren.drawn_open(p.to_array()) <= -deep && p.y <= (self.land)(p.x, p.z) - deep
    }

    /// Whether a box laid by hand reaches to within `spare` metres of `p`.
    fn holds(&self, p: Vec3, spare: f32) -> bool {
        self.squares.get(&square(p.x, p.z)).into_iter().flatten().any(|k| {
            let (inside, half) = &self.boxes[*k];
            (inside.transform_point3(p).abs() - *half).max_element() <= spare
        })
    }

    /// Whether one can bump into a part of a box here that nothing stops one
    /// at yet: not covered by a box laid by hand, not deep in the ground and
    /// not so low that one steps over it.
    fn lacks(&self, center: Vec3, half: Vec3, yaw_deg: f32) -> bool {
        let turn = Quat::from_rotation_y(yaw_deg.to_radians());
        // (Every quarter metre: a wide sheet may lie between two parapets.)
        let steps = |half: f32, every: f32| {
            let n = (half / every).ceil().max(1.) as i32;
            (-n..=n).map(move |k| 0.9 * half * k as f32 / n as f32)
        };
        let top = center.y + half.y;
        let open = |x: f32, z: f32| {
            let p = center + turn * Vec3::new(x, 0., z);
            let step = p.with_y(top - LOW_M);
            let low = self.in_ground(step, 0.) || self.holds(step, 0.) && !self.holds(p.with_y(top), 0.);
            !low && steps(half.y, 0.5).any(|y| {
                let p = p + Vec3::Y * y;
                !self.holds(p, PROUD_M) && !self.in_ground(p, BURIED_M)
            })
        };
        steps(half.x, 0.25).any(|x| steps(half.z, 0.25).any(|z| open(x, z)))
    }
}

/// The bodies of what is built, where the boxes laid by hand leave it open.
pub(super) fn of_built(
    warren: &Warren,
    land: &dyn Fn(f32, f32) -> f32,
    (stone, timber, wheels): (&[(PreparedMesh, Vec<Place>)], &[(PreparedMesh, Place)], &[Wheel]),
    solids: &[(Place, Vec3)],
) -> EngineResult<Vec<Solid>> {
    let laid = Laid::new(warren, land, solids);
    let stone = stone.iter().map(|(mesh, at)| (mesh, &at[..]));
    let timber = timber.iter().map(|(mesh, at)| (mesh, std::slice::from_ref(at)));
    let built: Vec<_> = stone.chain(timber).collect();
    let all = build_all(&built, |(mesh, places)| {
        Ok(crate::prop_bodies::solids(&[made_body(mesh.built(), CELL_M)], places))
    })?;
    let open = |s: &Solid| match *s {
        Solid::Box { center, half, yaw_deg } => laid.lacks(center, half, yaw_deg),
        Solid::Post { .. } => true,
    };
    Ok(all.into_iter().flatten().chain(wheels.iter().flat_map(Wheel::discs)).filter(open).collect())
}
