//! What of the small places' models stops a walker, read off the models on the
//! loading thread. Whatever is put down through an `InstanceBatch` gets it,
//! so a new prop is solid unless `prop_bodies` names it as one that gives way.

use super::{PocketAssets, PreparedLod, POCKET_PROP_FILES};
use crate::land::{made_body, Footing};
use crate::prop_bodies::{solids, PropBodies};
use engine::solids::Solid;
use engine::prelude::*;
use std::collections::BTreeMap;

/// Greens made here give way like those that come from files.
const GREENS: [&str; 2] = ["fern", "reed"];

/// The rock families; the others of `FAMILIES` are wood.
const ROCKS: [&str; 7] = [
    "granite_boulder",
    "granite_slab",
    "granite_block",
    "mossy_boulder",
    "travertine_slab",
    "travertine_boulder",
    "concord_block_rock",
];
const LYING: [&str; 6] = ["pine_log", "pine_stump", "charred_log", "charred_stump", "mossy_log", "mossy_stump"];
const STANDING: [&str; 5] =
    ["charred_snag", "scorched_edge_tree", "rot_snag", "dark_canopy_tree", "star_glass_snag"];
/// How high a trunk stops who climbs or jumps at it (m, at the tree's own size).
const TRUNK_M: f32 = 5.;

/// The body of a rock. A thin cap on its top reaches down into it: alone it
/// would be low enough to step over, and one would sink into the rock.
fn rock(mesh: &engine::mesh::BuiltMesh) -> Footing {
    const CELL_M: f32 = 0.3;
    let Footing::Body(boxes) = made_body(mesh, CELL_M) else { return Footing::None };
    let deep = |b: &engine::solids::fit::FittedBox| {
        let more = (CELL_M * 0.5 - b.half.y).max(0.);
        engine::solids::fit::FittedBox { center: b.center - Vec3::Y * more, half: b.half + Vec3::Y * more }
    };
    Footing::Body(boxes.iter().map(deep).collect())
}

/// Whether one walks through it on purpose.
pub(super) fn soft(name: &str) -> bool {
    GREENS.contains(&name) || crate::prop_bodies::soft(name)
}

/// Reads the body of each model off it. Slow: on the loading thread.
pub(super) fn give(mut assets: PocketAssets) -> EngineResult<PocketAssets> {
    assets.bodies = Bodies::read(&assets)?;
    Ok(assets)
}

#[derive(Default, engine_shelf::Keep)]
pub(super) struct Bodies {
    pub(super) props: PropBodies,
    lods: BTreeMap<&'static str, Vec<Footing>>,
}

impl Bodies {
    fn read(assets: &PocketAssets) -> EngineResult<Self> {
        let props = PropBodies::of_files(POCKET_PROP_FILES, &assets.props)?;
        let mut out = Self { props, ..Self::default() };
        let far = |lod: &PreparedLod| lod.levels.last().map(|(m, _)| m.clone());
        // Rocks stand here by the dozen and some taller than a walker, so theirs is
        // fitted closely, to the near shape: a corner of it stands out of the far one.
        let near = |lod: &PreparedLod| lod.levels.first().map(|(m, _)| m.clone());
        let mut add = |names: &[&'static str], body: &dyn Fn(&PreparedLod) -> Footing| {
            for name in names {
                let set = assets.family(name).unwrap_or_default();
                out.lods.insert(name, set.iter().map(body).collect());
            }
        };
        add(&ROCKS, &|lod| near(lod).map_or(Footing::None, |m| rock(m.built())));
        add(&LYING, &|lod| far(lod).map_or(Footing::None, |m| made_body(m.built(), 0.35)));
        add(&STANDING, &|lod| Footing::Trunk { radius: lod.trunk_radius, height: TRUNK_M });
        Ok(out)
    }

    /// What stops a walker of every copy of one variant of a family.
    pub(super) fn of_lod(&self, family: &str, variant: usize, places: &[Place]) -> Vec<Solid> {
        let Some(set) = self.lods.get(family).filter(|s| !s.is_empty()) else { return vec![] };
        let body = &set[variant % set.len()];
        solids(std::slice::from_ref(body), places)
    }
}
