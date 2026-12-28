//! The broad-leaved plants between a jungle's trees (`scatter.understory` in
//! a region's recipe): monstera and elephant ears, heliconias and torch
//! gingers in flower, a banana here and there. Engine's
//! [`jungle_plant_model`]s, which stand in small beds of one kind, as such
//! plants spread, thickest in the shade of the woods.

use super::*;
use engine::vegetation::{jungle_plant_model, JunglePlant};

/// The kinds a recipe can name, their size against life (one has to see over
/// most of them, and find one's foes among them), and where near, mid and far
/// detail end: ground cover near ([`GROUND_COVER_M`]), what stands higher
/// than a man farther, the banana like a small tree.
const KINDS: [(&str, JunglePlant, f32, [f32; 3]); 8] = [
    ("monstera", JunglePlant::Monstera, 0.55, GROUND_COVER_M),
    ("philodendron", JunglePlant::Philodendron, 1.1, GROUND_COVER_M),
    ("bromeliad", JunglePlant::Bromeliad, 1.3, GROUND_COVER_M),
    ("claw_heliconia", JunglePlant::ClawHeliconia, 0.8, GROUND_COVER_M),
    ("torch_ginger", JunglePlant::TorchGinger, 0.75, [16., 45., 110.]),
    ("hanging_heliconia", JunglePlant::HangingHeliconia, 0.75, [18., 55., 130.]),
    ("elephant_ear", JunglePlant::ElephantEar, 0.6, [18., 55., 130.]),
    ("banana", JunglePlant::Banana, 1.0, [24., 75., 220.]),
];

/// The plants themselves (recipe `understory`).
pub(super) const UNDERSTORY: OpenRule = OpenRule {
    salt: 22,
    spacing: 2.0,
    density: 0.8,
    scale: [0.75, 1.3],
    max_slope: 0.8,
    clear: 1.4,
    sink: 0.0,
};

/// A bed of one kind is about this wide, metres.
const BED_M: f32 = 6.;

pub(super) fn range(name: &str) -> Option<[f32; 3]> {
    KINDS.iter().find(|k| k.0 == name).map(|k| k.3)
}

/// A place for `kind`, in its own size.
pub(super) fn sized(kind: &str, mut p: Place) -> Place {
    p.scale *= KINDS.iter().find(|k| k.0 == kind).map_or(1., |k| k.2);
    p
}

/// The kinds' models, three of each.
pub(super) fn models() -> EngineResult<Vec<(&'static str, Vec<TreeModel>)>> {
    KINDS
        .iter()
        .map(|&(name, kind, ..)| Ok((name, build_all(&[0u32, 1, 2], |&k| jungle_plant_model(kind, k))?)))
        .collect()
}

/// One walks through all of them but the banana, whose stalk is a trunk.
pub(super) fn gives_way(name: &str) -> bool {
    name != "banana" && range(name).is_some()
}

/// How thick they stand at a point, and which kind: `shade` of the woods,
/// `patch` of their own.
pub(super) fn share<'c>(
    recipe: Option<&'c recipes::ScatterRecipe>,
    seed: u64,
    [x, z]: [f32; 2],
    shade: f32,
    patch: f32,
) -> Option<(f32, &'c str)> {
    let under = recipe?.understory.as_ref()?;
    let kind = mixed(seed ^ 0xB4A5, &under.kinds, BED_M, x, z)?;
    Some((under.amount * (0.15 + 0.85 * shade) * (0.06 + 0.94 * patch), kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A kind without a model leaves its beds empty, silently.
    #[test]
    fn every_plant_a_region_names_can_be_grown() {
        let mut named = 0;
        for e in std::fs::read_dir(solvane_base::repo::data().join("world/veridia/biomes")).unwrap() {
            let path = e.unwrap().path();
            let v: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            for kind in v["scatter"]["understory"]["kinds"].as_array().into_iter().flatten() {
                let kind = kind.as_str().unwrap();
                assert!(range(kind).is_some(), "{}: no plant is called {kind}", path.display());
                assert!(lod_range(kind).unwrap()[2] <= 220., "{kind} is drawn too far");
                named += 1;
            }
        }
        assert!(named > 0, "no region grows any");
    }
}
