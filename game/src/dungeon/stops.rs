//! What of a dungeon's built stone and timber stops a walker, read off what
//! is drawn on the loading thread. The boxes laid by hand beside a piece
//! (`Casting::solid`) stay: they are smooth to walk along and on. This closes
//! what they leave open: a carved front, a rib, a beam, a statue's arm. In a
//! realm only what stands near a way gets a body.

use super::tide::Wheel;
use crate::land::made_body;
use engine::mesh::BuiltMesh;
use engine::prelude::*;
use engine::solids::{gaps::Gaps, Solid};
use solvane_areas::dungeon::Warren;

/// About how long the boxes along a piece are (m).
const CELL_M: f32 = 0.35;
/// How far off the ways of a realm things still get bodies (m).
const REACH_M: f32 = 12.;

/// Whether someone in the dungeon comes near `p`: whatever stands there has a
/// body, and some way beyond, so that none ends within reach.
#[cfg(test)]
pub(super) fn walked(warren: &Warren, p: Vec3) -> bool {
    warren.walks_near(p.to_array(), REACH_M - 3.)
}

/// The bodies of what is built, where the boxes laid by hand leave it open.
pub(super) fn of_built(
    warren: &Warren,
    land: &(dyn Fn(f32, f32) -> f32 + Sync),
    (stone, timber, wheels): (&[(PreparedMesh, Vec<Place>)], &[(PreparedMesh, Place)], &[Wheel]),
    (solids, seen_m): (&[(Place, Vec3)], f32),
) -> EngineResult<Vec<Solid>> {
    // (Over the land the carve says nothing.)
    let ground = |p: Vec3, deep: f32| warren.drawn_open(p.to_array()) <= -deep && p.y <= land(p.x, p.z) - deep;
    let hollow = |p: Vec3| warren.drawn_open(p.to_array()) > 0.;
    let laid = solids.iter().copied();
    // (A realm's height is dear to ask for, and nearly all of it stands above.)
    let gaps = match warren.realm() {
        Some(_) => Gaps::on_land(laid, land).but_open(&hollow),
        None => Gaps::new(laid, &ground),
    };
    let stone = stone.iter().map(|(mesh, at)| (mesh, &at[..]));
    let timber = timber.iter().map(|(mesh, at)| (mesh, std::slice::from_ref(at)));
    let built: Vec<_> = stone.chain(timber).collect();
    let mut all = build_all(&built, |(mesh, places)| {
        near_its_place(warren, mesh.built(), seen_m)?;
        if warren.realm().is_some() {
            return Ok(near_ways(warren, mesh.built(), places));
        }
        Ok(crate::prop_bodies::solids(&[made_body(mesh.built(), CELL_M)], places))
    })?
    .concat();
    all.extend(wheels.iter().flat_map(Wheel::discs));
    let open = build_all(&all.chunks(256).collect::<Vec<_>>(), |some| {
        Ok(some.iter().filter(|s| gaps.lacks(s)).copied().collect::<Vec<_>>())
    })?;
    Ok(open.concat())
}

/// How far a mesh is drawn is measured from its PLACE. One made in the world's metres and laid at
/// the world's middle stops walkers and is never seen: the facing of three towers in 1.273.
/// `seen_m`: how far this place draws what is built (a realm a mile, a cave a hundred metres).
fn near_its_place(warren: &Warren, mesh: &BuiltMesh, seen_m: f32) -> EngineResult<()> {
    let far_m = 150_f32.max(seen_m * 0.5);
    let (lo, hi) = mesh.positions.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    let off = if mesh.positions.is_empty() { 0. } else { Vec3::ZERO.clamp(lo, hi).length() };
    if off > far_m {
        let id = warren.id();
        return Err(super::bad(format!("{id}: a set piece {off:.0} m from its own place is never drawn (Works::lay_round)")));
    }
    Ok(())
}

/// The bodies of a mesh of a realm, only where someone can come to them: its
/// city and its mountains are a hundred times what stands by the ways.
fn near_ways(warren: &Warren, mesh: &BuiltMesh, places: &[Place]) -> Vec<Solid> {
    // (Along a line, for a column's faces reach far down.)
    let near = |a: Vec3, b: Vec3| {
        let n = (a.distance(b) / 4.).ceil().max(1.) as i32;
        (0..=n).any(|k| warren.walks_near(a.lerp(b, k as f32 / n as f32).to_array(), REACH_M))
    };
    let touched = |at: &Place, t: &[u32]| {
        let to = at.to_matrix();
        let [a, b, c] = [0, 1, 2].map(|k| to.transform_point3(mesh.positions[t[k] as usize]));
        near(a, b) || near(b, c) || near(c, a)
    };
    let faces = || mesh.indices[..mesh.opaque_index_count].chunks_exact(3);
    let (lo, hi) = mesh.positions.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    // (Most of the city is out of reach as a whole.)
    let about = |at: &Place| {
        let round = lo.distance(hi) * 0.5 * at.scale * at.stretch.max_element();
        warren.walks_near(at.to_matrix().transform_point3((lo + hi) * 0.5).to_array(), REACH_M + round)
    };
    let places: Vec<Place> = places.iter().filter(|at| about(at) && faces().any(|t| touched(at, t))).copied().collect();
    if places.is_empty() {
        return vec![];
    }
    let indices: Vec<u32> = faces().filter(|t| places.iter().any(|at| touched(at, t))).flatten().copied().collect();
    let by_ways = BuiltMesh { opaque_index_count: indices.len(), indices, ..mesh.clone() };
    let mut out = crate::prop_bodies::solids(&[made_body(&by_ways, CELL_M)], &places);
    out.retain(|s| match *s {
        Solid::Post { foot, height, .. } => near(foot, foot + Vec3::Y * height),
        Solid::Box { center, half, .. } => near(center - Vec3::Y * half.y, center + Vec3::Y * half.y),
    });
    out
}
