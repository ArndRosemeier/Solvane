//! Shared survey for the field prompts, quest validator and scenery.
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Find {
    pub id: String,
    pub at: [f32; 2],
    pub kind: String,
    pub label: String,
    pub text: String,
    pub wet: bool,
}

pub fn finds() -> &'static [Find] {
    static SITES: OnceLock<Vec<Find>> = OnceLock::new();
    SITES.get_or_init(|| {
        serde_json::from_str(include_str!("../../../data/world/veridia/dives.json"))
            .expect("verified Brass Coast survey")
    })
}

pub fn find(id: &str) -> Option<&'static Find> {
    id.starts_with("coast/")
        .then(|| finds().iter().find(|f| f.id == id))
        .flatten()
}

/// Measured up from the surveyed bottom. Art, prompts and air checks
/// follow the same anchor, including when a region's terrain changes.
pub const HANDLE_Y: f32 = 0.85;
/// The walls of an air dome and the top of its lamp. (The shape itself is
/// `game/src/shallows/divers.rs` `dome`.)
pub const DOME_RADIUS: f32 = 2.75;
pub const DOME_HEIGHT: f32 = 2.95;

pub fn in_dome(feet: [f32; 3], handle: [f32; 3]) -> bool {
    let bed = handle[1] - HANDLE_Y;
    (bed..=bed + DOME_HEIGHT).contains(&feet[1])
        && solvane_base::flat::dist(feet, handle) <= DOME_RADIUS
}

/// The kelp bows towards the open water. The flow reverses at the
/// pilot lamp, fading out well short of the last safe depth marker.
pub const CURRENTS: [(&str, f32); 2] = [("coast/reeds", 0.4), ("coast/light", -0.55)];
pub const CURRENT_RADIUS: f32 = 12.;

/// The society's portable inventions stay with the character in every world.
/// The bucket stretches a breath by half. Only the regulator sustains a diver.
impl super::QuestLog {
    pub fn air_use(&self) -> f32 {
        if self.done.contains("second_ocean") {
            0.
        } else if self.done.contains("bucket_brigade") {
            2. / 3.
        } else {
            1.
        }
    }

    pub fn swim_vertical(&self, up: f32, sheltered: bool) -> f32 {
        let diving = up < 0. && self.done.contains("two_left_boots");
        let rising = up > 0. && !sheltered && self.done.contains("up_for_air");
        if diving || rising {
            up * 1.5
        } else {
            up
        }
    }

    pub fn anchored(&self, walk: bool) -> bool {
        walk && self.done.contains("two_left_boots")
    }
}

pub fn survey_reach(log: &super::QuestLog) -> f32 {
    if log.done.contains("ocean_window") {
        2.8
    } else {
        2.0
    }
}
