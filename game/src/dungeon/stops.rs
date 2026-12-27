//! What of a dungeon's built stone and timber stops a walker, read off what
//! is drawn on the loading thread. The boxes laid by hand beside a piece
//! (`Casting::solid`) stay: they are smooth to walk along and on. This closes
//! what they leave open: a carved front, a rib, a beam, a statue's arm.

use super::tide::Wheel;
use crate::land::made_body;
use engine::prelude::*;
use engine::solids::{gaps::Gaps, Solid};
use solvane_areas::dungeon::Warren;

/// About how long the boxes along a piece are (m).
const CELL_M: f32 = 0.35;

/// The bodies of what is built, where the boxes laid by hand leave it open.
pub(super) fn of_built(
    warren: &Warren,
    land: &(dyn Fn(f32, f32) -> f32 + Sync),
    (stone, timber, wheels): (&[(PreparedMesh, Vec<Place>)], &[(PreparedMesh, Place)], &[Wheel]),
    solids: &[(Place, Vec3)],
) -> EngineResult<Vec<Solid>> {
    // (Over the land the carve says nothing.)
    let ground = |p: Vec3, deep: f32| warren.drawn_open(p.to_array()) <= -deep && p.y <= land(p.x, p.z) - deep;
    let gaps = Gaps::new(solids.iter().copied(), &ground);
    let stone = stone.iter().map(|(mesh, at)| (mesh, &at[..]));
    let timber = timber.iter().map(|(mesh, at)| (mesh, std::slice::from_ref(at)));
    let built: Vec<_> = stone.chain(timber).collect();
    let all = build_all(&built, |(mesh, places)| {
        Ok(crate::prop_bodies::solids(&[made_body(mesh.built(), CELL_M)], places))
    })?;
    let open = |s: &Solid| gaps.lacks(s);
    Ok(all.into_iter().flatten().chain(wheels.iter().flat_map(Wheel::discs)).filter(open).collect())
}
