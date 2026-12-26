//! What of a prop stops a walker, read off its model on the loading thread.
//! One list for camps, small places, habitats and dungeons: a prop file is
//! solid as it is drawn unless it is named here as one that gives way.

use crate::land::{made_body, Footing};
use engine::prelude::*;
use engine::solids::Solid;
use std::collections::BTreeMap;

/// Models one walks through on purpose, by file: greens, webs, bones and
/// hides on the ground, what the fallen left between two armies, nests their
/// owners sit in, what drifts on the water.
const SOFT: [&str; 20] = [
    "plant_meadow_wildflowers",
    "plant_fireweed_drift",
    "prop_shelf_fungi",
    "prop_spider_web_span",
    "prop_spider_web_funnel",
    "prop_roost_nest",
    "prop_drake_nest",
    "prop_bone_pile",
    "prop_bedroll",
    "prop_pelt",
    "prop_hide_rug",
    "prop_lily_pads",
    "prop_floating_debris",
    "prop_war_spears",
    "prop_war_shield",
    "prop_coast_shield_fallen",
    "prop_frost_furrow",
    "prop_hammock_netting",
    "prop_rope_coil",
    "sculpt_loose_beast_skull",
];

/// What is walked on or lived in: the one who puts it down gives it a body.
const BY_HAND: [&str; 4] = ["prop_plank_footbridge", "prop_stone_cliff_stairs", "prop_crown_shard", "prop_boardwalk"];

/// Cloth on a pole: the pole and its foot stop one, the cloth does not.
const FLAGS: [&str; 4] = ["banner", "prop_camp_banner", "prop_sun_banner", "prop_war_banner"];
const POLE: Footing = Footing::Trunk { radius: 0.12, height: 2.4 };
/// The foot of a banner, its stays and its long tails are what begins lower than this (m).
const FOOT_M: f32 = 0.8;

/// About how long the boxes along a model are (m); big ones get coarser ones.
const CELL_M: f32 = 0.3;
const BIG_M: f32 = 8.;

fn stem(file: &str) -> &str {
    file.rsplit('/').next().and_then(|f| f.split('.').next()).unwrap_or(file)
}

/// Whether one walks through the model of `file` on purpose.
pub(crate) fn soft_file(file: &str) -> bool {
    SOFT.contains(&stem(file))
}

/// The body of each part of a model.
pub(crate) fn read(file: &str, parts: &[PreparedMesh]) -> Vec<Footing> {
    let name = stem(file);
    if SOFT.contains(&name) || BY_HAND.contains(&name) {
        return vec![];
    }
    let fit = |mesh: &PreparedMesh| {
        let built = mesh.built();
        let (low, high) = (built.positions.iter())
            .fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))));
        let cell = if (high - low).max_element() > BIG_M { CELL_M * 1.4 } else { CELL_M };
        made_body(built, cell)
    };
    if !FLAGS.contains(&name) {
        return parts.iter().map(fit).collect();
    }
    let foot = |body: Footing| match body {
        Footing::Body(boxes) => {
            Footing::Body(boxes.iter().filter(|b| b.center.y - b.half.y < FOOT_M).copied().collect())
        }
        other => other,
    };
    parts.iter().map(|p| foot(fit(p))).chain([POLE]).collect()
}

/// The bodies of a set of props by key.
#[derive(Clone, Default)]
pub struct PropBodies(BTreeMap<&'static str, Vec<Footing>>);

impl PropBodies {
    /// Reads those of `files` that are in `props`. Slow: on the loading thread.
    pub(crate) fn of_files(
        files: &[(&'static str, &'static str)],
        props: &BTreeMap<&'static str, Vec<PreparedMesh>>,
    ) -> EngineResult<Self> {
        let all = build_all(files, |&(key, file)| {
            Ok(props.get(key).map(|parts| (key, read(file, parts))))
        })?;
        Ok(Self(all.into_iter().flatten().collect()))
    }

    /// The bodies of one prop's parts; none for what gives way.
    pub(crate) fn get(&self, key: &str) -> Option<&Vec<Footing>> {
        self.0.get(key)
    }

    /// What stops a walker of every copy of a prop.
    pub(crate) fn solids(&self, key: &str, places: &[Place]) -> Vec<Solid> {
        solids(self.0.get(key).map_or(&[][..], |b| b), places)
    }
}

/// What stops a walker of `bodies` at each of `places`.
pub(crate) fn solids(bodies: &[Footing], places: &[Place]) -> Vec<Solid> {
    bodies.iter().flat_map(|body| places.iter().flat_map(|at| body.solids(at))).collect()
}

/// Whether the prop `key` of the camps and the small places gives way.
pub(crate) fn soft(key: &str) -> bool {
    crate::habitat_pockets::HABITAT_PROP_FILES
        .iter()
        .chain(crate::pockets::POCKET_PROP_FILES)
        .any(|&(name, file)| name == key && soft_file(file))
}

/// The camps' props as the loading thread hands them over: their parts, and
/// what of them stops a walker.
#[derive(Clone, Default)]
pub struct CampProps {
    pub meshes: BTreeMap<&'static str, Vec<PreparedMesh>>,
    pub bodies: PropBodies,
}
