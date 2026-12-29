//! The wild plants between a region's trees and over its open land
//! (`scatter.understory` in its recipe): monstera and heliconias in the
//! jungle, bluebells and toadstools on a wood's floor, gorse, lavender and
//! poppies in the sun, sedge and cattails at the water, cacti and dragon
//! trees where it is dry. Engine's [`wild_plant_model`]s, which stand in
//! small beds of one kind, as such plants spread.

use super::*;
use engine::vegetation::{wild_plant_model, WildPlant};

/// What of a plant stops a walker.
#[derive(Clone, Copy)]
enum Stops {
    /// Nothing: one walks through it.
    Not,
    /// Its trunk, as thick and as high as this (m).
    Trunk(f32, f32),
    /// Boxes read off the model, about this wide (m).
    All(f32),
    /// The same, up to a man's height: the roots a tree stands on.
    Roots(f32),
}

/// How a plant stands on the ground.
#[derive(Clone, Copy, PartialEq)]
enum Stands {
    /// Upright, its foot a little in the ground.
    Up,
    /// Low and wide: it lies along the ground as that slopes.
    Along,
    /// Long and stiff: on level ground only.
    Level,
}

/// A kind a recipe can name.
struct Plant {
    name: &'static str,
    kind: WildPlant,
    /// Against life: one has to see over most of them, and find one's foes
    /// among them; the smallest are larger, or nobody sees them.
    size: f32,
    /// Where near, mid and far detail end.
    range: [f32; 3],
    stands: Stands,
    stops: Stops,
}

/// What is ankle high: gone before anyone could tell it from the grass.
const TINY_M: [f32; 3] = [9., 22., 48.];
/// Flowers and tufts to the knee.
const FLOWER_M: [f32; 3] = [11., 30., 70.];
/// Bushes.
const BUSH_M: [f32; 3] = [15., 45., 120.];
/// What stands higher than a man.
const TALL_M: [f32; 3] = [18., 55., 130.];
/// Small trees.
const TREE_M: [f32; 3] = [26., 85., 380.];

const fn low(name: &'static str, kind: WildPlant, size: f32, range: [f32; 3]) -> Plant {
    Plant { name, kind, size, range, stands: Stands::Along, stops: Stops::Not }
}

const fn up(name: &'static str, kind: WildPlant, size: f32, range: [f32; 3]) -> Plant {
    Plant { name, kind, size, range, stands: Stands::Up, stops: Stops::Not }
}

const fn solid(name: &'static str, kind: WildPlant, size: f32, range: [f32; 3], stops: Stops) -> Plant {
    Plant { name, kind, size, range, stands: Stands::Up, stops }
}

const PLANTS: [Plant; 51] = [
    // The jungle.
    up("monstera", WildPlant::Monstera, 0.55, GROUND_COVER_M),
    up("philodendron", WildPlant::Philodendron, 1.1, GROUND_COVER_M),
    up("bromeliad", WildPlant::Bromeliad, 1.3, GROUND_COVER_M),
    up("claw_heliconia", WildPlant::ClawHeliconia, 0.8, GROUND_COVER_M),
    up("parrot_heliconia", WildPlant::ParrotHeliconia, 1.0, GROUND_COVER_M),
    up("torch_ginger", WildPlant::TorchGinger, 0.75, [16., 45., 110.]),
    up("hanging_heliconia", WildPlant::HangingHeliconia, 0.75, TALL_M),
    up("elephant_ear", WildPlant::ElephantEar, 0.6, TALL_M),
    solid("banana", WildPlant::Banana, 1.0, [24., 75., 220.], Stops::Trunk(0.2, 2.5)),
    solid("tree_fern", WildPlant::TreeFern, 0.9, TREE_M, Stops::Trunk(0.32, 2.4)),
    solid("fig_tree", WildPlant::FigTree, 0.8, [40., 130., 700.], Stops::Trunk(1.5, 5.)),
    // The fen.
    up("tussock_sedge", WildPlant::TussockSedge, 0.8, BUSH_M),
    up("cattail", WildPlant::Cattail, 1.0, BUSH_M),
    low("cotton_grass", WildPlant::CottonGrass, 1.1, FLOWER_M),
    low("bogbean", WildPlant::Bogbean, 1.1, FLOWER_M),
    low("sundew", WildPlant::Sundew, 1.4, TINY_M),
    up("pitcher_plant", WildPlant::PitcherPlant, 0.9, FLOWER_M),
    solid("mangrove", WildPlant::Mangrove, 0.7, [34., 110., 550.], Stops::Roots(0.5)),
    low("bog_moss", WildPlant::BogMoss, 1.3, FLOWER_M),
    // The deep wood.
    low("bluebell", WildPlant::Bluebell, 1.25, FLOWER_M),
    up("foxglove", WildPlant::Foxglove, 0.9, FLOWER_M),
    up("bramble", WildPlant::Bramble, 0.8, GROUND_COVER_M),
    low("fly_agaric", WildPlant::FlyAgaric, 1.1, TINY_M),
    low("morel", WildPlant::Morel, 1.2, TINY_M),
    Plant {
        name: "hollow_log",
        kind: WildPlant::HollowLog,
        size: 1.15,
        range: TALL_M,
        stands: Stands::Level,
        stops: Stops::All(0.3),
    },
    solid("hazel", WildPlant::Hazel, 0.85, [24., 75., 260.], Stops::Trunk(0.3, 1.8)),
    low("cushion_moss", WildPlant::CushionMoss, 1.3, FLOWER_M),
    // The warm coast.
    low("lavender", WildPlant::Lavender, 1.0, FLOWER_M),
    low("poppy", WildPlant::Poppy, 0.9, FLOWER_M),
    up("rockrose", WildPlant::Rockrose, 0.9, BUSH_M),
    up("broom", WildPlant::Broom, 0.75, BUSH_M),
    up("feather_grass", WildPlant::FeatherGrass, 0.9, FLOWER_M),
    up("gorse", WildPlant::Gorse, 0.85, BUSH_M),
    low("dandelion", WildPlant::Dandelion, 1.2, TINY_M),
    up("thistle", WildPlant::Thistle, 0.85, FLOWER_M),
    // Red crags and steppe.
    solid("prickly_pear", WildPlant::PricklyPear, 0.75, TALL_M, Stops::All(0.35)),
    solid("agave", WildPlant::Agave, 0.75, BUSH_M, Stops::Trunk(0.4, 0.9)),
    up("spinifex", WildPlant::Spinifex, 1.1, FLOWER_M),
    up("sagebrush", WildPlant::Sagebrush, 0.7, BUSH_M),
    solid("barrel_cactus", WildPlant::BarrelCactus, 0.9, BUSH_M, Stops::Trunk(0.38, 0.75)),
    solid("joshua_tree", WildPlant::JoshuaTree, 0.75, TREE_M, Stops::Trunk(0.36, 2.5)),
    solid("dragon_tree", WildPlant::DragonTree, 0.8, [32., 100., 480.], Stops::Trunk(0.5, 2.8)),
    up("aloe", WildPlant::Aloe, 1.0, FLOWER_M),
    // The heights.
    low("edelweiss", WildPlant::Edelweiss, 1.2, TINY_M),
    solid("juniper_bush", WildPlant::Juniper, 0.7, BUSH_M, Stops::Trunk(0.16, 1.4)),
    low("bilberry", WildPlant::Bilberry, 0.95, FLOWER_M),
    low("saxifrage", WildPlant::Saxifrage, 1.2, FLOWER_M),
    low("heather", WildPlant::Heather, 1.0, FLOWER_M),
    low("crowberry", WildPlant::Crowberry, 0.9, FLOWER_M),
    low("gentian", WildPlant::Gentian, 0.8, FLOWER_M),
    low("mountain_avens", WildPlant::MountainAvens, 1.3, TINY_M),
];

/// The low plants (recipe `understory`: `kinds` in the shade, `open` in the sun).
pub(super) const UNDERSTORY: OpenRule = OpenRule {
    salt: 22,
    spacing: 2.0,
    density: 0.8,
    scale: [0.75, 1.3],
    max_slope: 0.8,
    clear: 1.4,
    sink: 0.0,
};

/// Small trees standing alone or in loose groups (recipe `understory.trees`).
pub(super) const SMALL_TREES: OpenRule = OpenRule {
    salt: 23,
    spacing: 13.0,
    density: 0.8,
    scale: [0.75, 1.25],
    max_slope: 0.45,
    clear: 3.0,
    sink: 0.0,
};

/// What stands with its feet in fresh water, as the reeds do (recipe `understory.shore`).
pub(super) const SHORE: OpenRule = OpenRule {
    salt: 24,
    spacing: 1.8,
    density: 0.8,
    scale: [0.8, 1.25],
    max_slope: 0.5,
    clear: 1.0,
    sink: 0.0,
};

/// A bed of one kind is about this wide, metres.
const BED_M: f32 = 6.;
/// And a group of small trees.
const TREE_BED_M: f32 = 45.;
/// Shadier than this it is a wood's floor.
const SHADE: f32 = 0.4;
/// How far a [`Stands::Level`] thing's ground may rise or fall over a metre.
const LEVEL: f32 = 0.09;

fn plant(name: &str) -> Option<&'static Plant> {
    PLANTS.iter().find(|p| p.name == name)
}

pub(super) fn range(name: &str) -> Option<[f32; 3]> {
    plant(name).map(|p| p.range)
}

/// The size of a wild plant against life (1 for any other model).
pub(super) fn size(name: &str) -> f32 {
    plant(name).map_or(1., |p| p.size)
}

/// Flowers cast shadows near by only, and bushes not from afar, where they
/// are a few pixels: there are thousands of both, and shadows are the
/// dearest part of drawing them. Trees keep theirs.
pub(super) fn spare_shadows(world: &mut World, name: &str, set: LodId) -> EngineResult<()> {
    let Some([.., far]) = range(name) else { return Ok(()) };
    let kept = if far <= FLOWER_M[2] {
        1
    } else if far <= TALL_M[2] {
        2
    } else {
        3
    };
    for level in world.lod_levels(set)?.into_iter().skip(kept) {
        world.set_casts_shadow(level, false)?;
    }
    Ok(())
}

/// `p` with `name` standing there in its own size, as it stands on the
/// `ground`; `None` where it has no room. Anything but a wild plant stays.
pub(super) fn set_down(name: &str, mut p: Place, ground: impl Fn(f32, f32) -> f32) -> Option<Place> {
    let Some(plant) = plant(name) else { return Some(p) };
    p.scale *= plant.size;
    if plant.stands == Stands::Up {
        return Some(p);
    }
    let reach = 0.6 * p.scale;
    let turned = p.to_matrix();
    let rise = |way: Vec3| {
        let way = turned.transform_vector3(way).normalize() * reach;
        let at = |s: f32| ground(p.position.x + way.x * s, p.position.z + way.z * s);
        (at(1.) - at(-1.)) / (2. * reach)
    };
    let (along, ahead) = (rise(Vec3::X), rise(Vec3::Z));
    if plant.stands == Stands::Level && along.abs().max(ahead.abs()) > LEVEL {
        return None;
    }
    p.position.y = ground(p.position.x, p.position.z) - 0.02 * p.scale;
    p.roll_degrees = along.atan().to_degrees();
    p.pitch_degrees = -ahead.atan().to_degrees();
    Some(p)
}

/// Three of each of the jungle's eight, which came first, two of the others.
fn variants(kind: WildPlant) -> u32 {
    if (kind as u32) < 8 { 3 } else { 2 }
}

/// The kinds' models, as many of each as Engine grows.
pub(super) fn models() -> EngineResult<Vec<(&'static str, Vec<TreeModel>)>> {
    let each: Vec<(usize, u32)> =
        (0..PLANTS.len()).flat_map(|k| (0..variants(PLANTS[k].kind)).map(move |v| (k, v))).collect();
    let mut out: Vec<_> = PLANTS.iter().map(|p| (p.name, vec![])).collect();
    let grown = build_all(&each, |&(k, v)| wild_plant_model(PLANTS[k].kind, v))?;
    for ((k, _), model) in each.into_iter().zip(grown) {
        out[k].1.push(model);
    }
    Ok(out)
}

/// What of a wild plant stops a walker; `None` for any other model.
pub(super) fn footing(name: &str, model: &TreeModel) -> Option<Footing> {
    Some(match plant(name)?.stops {
        Stops::Not => Footing::None,
        Stops::Trunk(radius, height) => Footing::Trunk { radius, height },
        Stops::All(cell) => body::made(&model.near, cell),
        Stops::Roots(cell) => match body::made(&model.near, cell) {
            Footing::Body(b) => {
                Footing::Body(b.iter().filter(|b| b.center.y - b.half.y < 2.2).copied().collect())
            }
            other => other,
        },
    })
}

/// How thick the low plants stand at a point, and which kind: `shade` of the
/// woods, `patch` of their own.
pub(super) fn share<'c>(
    recipe: Option<&'c recipes::ScatterRecipe>,
    seed: u64,
    [x, z]: [f32; 2],
    shade: f32,
    patch: f32,
) -> Option<(f32, &'c str)> {
    let under = recipe?.understory.as_ref()?;
    let patch = 0.06 + 0.94 * patch;
    if !under.open.is_empty() && (shade < SHADE || under.kinds.is_empty()) {
        let kind = mixed(seed ^ 0x0BE2, &under.open, BED_M, x, z)?;
        return Some((under.open_amount * (1. - 0.5 * shade) * patch, kind));
    }
    let kind = mixed(seed ^ 0xB4A5, &under.kinds, BED_M, x, z)?;
    Some((under.amount * (0.15 + 0.85 * shade) * patch, kind))
}

/// How thick the small trees stand at a point, and which kind.
pub(super) fn trees(
    recipe: Option<&recipes::ScatterRecipe>,
    seed: u64,
    [x, z]: [f32; 2],
    group: f32,
) -> Option<(f32, &str)> {
    let under = recipe?.understory.as_ref()?;
    let kind = mixed(seed ^ 0x7EE5, &under.trees, TREE_BED_M, x, z)?;
    Some((under.trees_amount * (0.12 + 0.88 * group), kind))
}

/// How thick a shore's plants stand at a point, and which kind.
pub(super) fn shore(
    recipe: Option<&recipes::ScatterRecipe>,
    seed: u64,
    [x, z]: [f32; 2],
    stand: f32,
) -> Option<(f32, &str)> {
    let under = recipe?.understory.as_ref()?;
    let kind = mixed(seed ^ 0x5403, &under.shore, BED_M, x, z)?;
    Some((under.shore_amount * (0.2 + 0.8 * stand), kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A kind without a model leaves its beds empty, silently.
    #[test]
    fn every_plant_a_region_names_can_be_grown() {
        let mut named = std::collections::BTreeSet::new();
        for e in std::fs::read_dir(solvane_base::repo::data().join("world/veridia/biomes")).unwrap() {
            let path = e.unwrap().path();
            let v: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let under = &v["scatter"]["understory"];
            for list in ["kinds", "open", "shore", "trees"] {
                for kind in under[list].as_array().into_iter().flatten() {
                    let kind = kind.as_str().unwrap();
                    assert!(plant(kind).is_some(), "{}: no plant is called {kind}", path.display());
                    let most = if list == "trees" { 700. } else { 220. };
                    assert!(lod_range(kind).unwrap()[2] <= most, "{kind} is drawn too far for {list}");
                    named.insert(kind.to_string());
                }
            }
            if let Some(tree) = v["scatter"]["bank_tree"].as_str() {
                named.insert(tree.to_string());
            }
        }
        let idle: Vec<_> = PLANTS.iter().map(|p| p.name).filter(|n| !named.contains(*n)).collect();
        assert!(idle.is_empty(), "loaded for nothing, no region grows them: {idle:?}");
    }

    /// Low plants lie along a slope whichever way they are turned.
    #[test]
    fn a_patch_of_flowers_lies_along_its_slope() {
        let ground = |x: f32, z: f32| 5. + 0.4 * x - 0.3 * z;
        for turn in [0., 40., 135., 250.] {
            let p = Place::new(3., 0., 2.).with_yaw_deg(turn);
            let laid = set_down("bluebell", p, ground).unwrap();
            for edge in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                let at = laid.to_matrix().transform_point3(edge * 0.5);
                let off = at.y - ground(at.x, at.z);
                assert!(off.abs() < 0.07, "turned {turn}: {edge} is {off} off the ground");
            }
            assert!(set_down("hollow_log", p, ground).is_none(), "a log lies on a slope");
        }
    }
}
