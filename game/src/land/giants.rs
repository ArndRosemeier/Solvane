//! Woods of giants: a few huge trees far apart, with a wide roof of leaves
//! over open ground, where another region has a common tree every few metres
//! (`scatter.giants` in a region's recipe). The spots come from
//! [`Continent::giant_spots`]; here the ground says whether one stands there
//! and how deep, what keeps off its roots, and how the wood looks from afar.
//!
//! Far lighter on the card than the wood it stands for: one tree roofs the
//! ground of a hundred and more.

mod tapped;

use super::*;
use engine::vegetation::great_tree::{self, GreatTree};
use solvane_areas::continent::giants::GiantSpot;
use std::collections::HashMap;
use std::sync::RwLock;

/// The height of the models (m); a tree stands at 0.86 to 1.14 of it.
const TALL_M: f32 = 75.;
const SIZES: [f32; 2] = [0.86, 1.14];
/// How far the boughs reach beside those of the canopy city's trees.
const SPREAD: f32 = 1.3;
/// Where near, mid and far detail end. The roof of leaves over one's head is
/// near whatever the distance to the next trunk, and a lone far level of a
/// thousand triangles still shows its boughs.
pub(super) const GIANT_M: [f32; 3] = [75., 210., 1150.];

/// The roots reach this far (m, at scale 1): the ground is asked there.
const ROOTS_M: f32 = 11.;
/// Of its height the foot goes this deep below the ground it stands on,
/// less what must stay hidden on the low side.
const FOOT_M: f32 = 2.6;
/// The ground may fall this much from the middle to the end of a root.
const STEEP_M: f32 = 5.2;
/// No bush or stone nearer to the middle than this, no other tree, stump or
/// log nearer than that (m, at scale 1).
const BARE_M: f32 = 6.5;
const ALONE_M: f32 = 13.;
/// How far out the crown closes the view from above (m, at scale 1).
const CROWN_M: f32 = 34.;

/// One giant in so many bleeds: sap thieves have been at it. None does this
/// near to a town (m), where the Singers would hear the hammer.
const TAPPED: u64 = 7;
const TOWN_M: f32 = 300.;
const TAPS_SEEN_M: f32 = 130.;
/// The kind of the taps is their tree's, with this after it.
const TAPS: &str = "_taps";

/// The common trees a region of giants keeps between them
/// (`giants.small_trees`), or all of them.
pub(super) fn small_trees(recipe: Option<&recipes::ScatterRecipe>) -> f32 {
    recipe.and_then(|r| r.giants.as_ref()).map_or(1., |g| g.small_trees)
}

<<<<<<< HEAD
/// A kind of giant: its name in the recipes (`giants.tree`), the number its shapes grow from, and
/// the colour of each shape's crown.
struct Kind {
    name: &'static str,
    seed: u64,
    crowns: &'static [[u8; 3]],
}

const KINDS: &[Kind] = &[
=======
/// The models: each with its LOD levels and the boxes of its trunk and roots,
/// and in the same order what sap thieves hang on them.
pub(super) fn models(crowns: &mut foliage::CrownMap) -> EngineResult<[(String, bool, Vec<(Vec<LodLevel>, Footing)>); 2]> {
>>>>>>> origin/main
    // Vael-Root's golds, as its maples wear them.
    Kind { name: "gold_giant", seed: 0x601D, crowns: &[[226, 164, 48], [212, 140, 40], [232, 186, 74], [220, 152, 44]] },
    // The Whispering Deepwood: old dark greens that never turn, so that it is always evening below.
    Kind { name: "deep_giant", seed: 0xDEE9, crowns: &[[58, 82, 42], [48, 72, 44], [70, 88, 40]] },
];

/// The models of every kind: each with its LOD levels and the boxes of its trunk and roots.
pub(super) fn models(crowns: &mut foliage::CrownMap) -> EngineResult<Vec<(String, bool, Vec<(Vec<LodLevel>, Footing)>)>> {
    KINDS.iter().map(|kind| models_of(kind, crowns)).collect()
}

fn models_of(kind: &Kind, crowns: &mut foliage::CrownMap) -> EngineResult<(String, bool, Vec<(Vec<LodLevel>, Footing)>)> {
    let shapes: Vec<usize> = (0..kind.crowns.len()).collect();
    let made = build_all(&shapes, |&k| {
        let tree = GreatTree { seed: kind.seed + k as u64, height: TALL_M, heading_deg: k as f32 * 97. };
        let plan = tree.plan_in_forest(SPREAD).map_err(|e| EngineError::InvalidValue(e.into()))?;
        let [r, g, b] = kind.crowns[k];
        let model = great_tree::forest_model(&plan, Some(Bloom::new(rgb(r, g, b), 1.)))?;
        let body = body::made(&great_tree::foot(&plan, 14.)?, 1.3);
        Ok((model, body, tapped::dressing(&plan, k as u64)?))
    })?;
<<<<<<< HEAD
    if let Some(crown) = made.iter().find_map(|(t, _)| t.far_foliage()) {
        crowns.insert(kind.name, crown);
    }
    let [near, mid, far] = GIANT_M;
    let set = made.into_iter().map(|(t, body)| (t.lod_levels_at(near, mid, far), body));
    Ok((kind.name.into(), true, set.collect()))
=======
    if let Some(crown) = made.iter().find_map(|(t, ..)| t.far_foliage()) {
        crowns.insert("gold_giant", crown);
    }
    let [near, mid, far] = GIANT_M;
    let (mut trees, mut taps) = (Vec::new(), Vec::new());
    for (t, body, tapped) in made {
        trees.push((t.lod_levels_at(near, mid, far), body));
        // (Pegs over one's head and amber as thick as a finger: nothing to walk into.)
        taps.push((vec![LodLevel::new(tapped, TAPS_SEEN_M)], Footing::None));
    }
    Ok([("gold_giant".into(), true, trees), (format!("gold_giant{TAPS}"), false, taps)])
>>>>>>> origin/main
}

/// A giant that stands: where its foot is, and its size.
#[derive(Debug, Clone, Copy)]
pub(super) struct Giant {
    pub place: Place,
    region: usize,
    roll: u64,
    tapped: bool,
}

/// The giants near a tile.
#[derive(Default)]
pub(super) struct Giants(Vec<Giant>);

impl Giants {
    /// Has what `rule` lays room at a point beside every giant's foot?
    pub fn room(&self, rule: &OpenRule, x: f32, z: f32) -> bool {
        let tall = [FOREST.salt, GROVE.salt, LONE.salt, BANK.salt, SNAG.salt, STUMP.salt, LOG.salt, understory::SMALL_TREES.salt];
        let keep = if tall.contains(&rule.salt) { ALONE_M } else { BARE_M };
        self.0.iter().all(|g| flat::dist(g.place.position, [x, z]) > keep * g.place.scale)
    }
}

/// What the ground said of each spot asked about so far, by its own number.
/// The far land asks for the same few hundred spots thousands of times.
#[derive(Default)]
pub(super) struct Asked(RwLock<HashMap<u64, Option<Giant>>>);

impl Land {
    /// The giants whose middle lies in the box from `min` to `max`.
    pub(super) fn giants_in(&self, c: &Continent, min: [f32; 2], max: [f32; 2]) -> Vec<Giant> {
        let spots = c.giant_spots(min, max);
        spots.iter().filter_map(|spot| self.giant_at(c, spot)).collect()
    }

    /// The giants a tile must know of: its own and those beside it.
    pub(super) fn giants_round(&self, c: &Continent, tile: &Tile) -> Giants {
        let (min, max) = (tile.min(), tile.max());
        let more = ALONE_M * SIZES[1];
        Giants(self.giants_in(c, [min.x - more, min.y - more], [max.x + more, max.y + more]))
    }

    /// The tile's own giants, with the bodies of their trunks and roots.
    pub(super) fn stand_giants(&self, c: &Continent, giants: &Giants, tile: &mut Tile) {
        for g in &giants.0 {
            let p = g.place.position;
            let kind = recipe_of(c, g.region).map(|r| r.tree.as_str());
            let model = kind.and_then(|k| self.models.by_kind(k, g.roll >> 40));
            if let Some(model) = model.filter(|_| tile.contains(p.x, p.z)) {
                self.stand(tile, model, g.place);
                let taps = kind.filter(|_| g.tapped).and_then(|k| self.models.by_kind(&format!("{k}{TAPS}"), g.roll >> 40));
                if let Some(taps) = taps {
                    self.stand(tile, taps, g.place);
                }
            }
        }
    }

    fn giant_at(&self, c: &Continent, spot: &GiantSpot) -> Option<Giant> {
        if let Some(known) = self.giants.0.read().expect("giants").get(&spot.roll) {
            return *known;
        }
        let found = self.giant_stands(c, spot);
        self.giants.0.write().expect("giants").insert(spot.roll, found);
        found
    }

    /// Whether a giant stands at a spot: where the woods are, on ground free
    /// and level enough out to the ends of its roots.
    fn giant_stands(&self, c: &Continent, spot: &GiantSpot) -> Option<Giant> {
        let [x, z] = spot.at;
        let seed = c.map.seed;
        let unit = |k: i64| noise::unit(noise::hash3(spot.roll, k, 11));
        let wood = foliage::forest(seed, x, z, c.wooded_look(spot.region).trees);
        // One in four stands alone in a clearing.
        if unit(0) > 0.25 + 0.75 * wood {
            return None;
        }
        let scale = SIZES[0] + (SIZES[1] - SIZES[0]) * unit(1);
        let city = |g: &solvane_areas::continent::canopy::Grove| {
            let plan = c.map.places[g.town].canopy.as_ref().and_then(|s| s.plan.as_ref());
            crate::towns::canopy::crowded(g, plan, spot.at)
        };
        if c.groves.iter().any(city) {
            return None;
        }
        self.planting_site(c, &FOREST, x, z, None)?;
        let ground = c.drawn_height(x, z);
        let mut low = ground;
        for k in 0..8 {
            let (s, cos) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            let (x, z) = (x + s * ROOTS_M * scale, z + cos * ROOTS_M * scale);
            self.planting_site(c, &ROOTS, x, z, None)?;
            low = low.min(c.drawn_height(x, z));
        }
        let fall = ground - low;
        if fall > STEEP_M {
            return None;
        }
        let y = ground - (fall - FOOT_M).max(0.);
        Some(Giant {
            place: Place::new(x, y, z).with_yaw_deg(360. * unit(2)).with_scale(scale),
            region: spot.region,
            roll: spot.roll,
            tapped: (spot.roll >> 20) % TAPPED == 0 && c.map.places.iter().all(|t| flat::dist(t.at, spot.at) > TOWN_M),
        })
    }

    /// The roof of a wood of giants at a point of the far land: each crown a
    /// dome of its own, how much it covers and how high it stands there.
    pub(super) fn giant_cover(&self, c: &Continent, x: f32, z: f32) -> Option<(engine::stream::FarFoliage, f32)> {
        let reach = CROWN_M * SIZES[1];
        let domes = self.giants_in(c, [x - reach, z - reach], [x + reach, z + reach]);
        let domes = domes.iter().map(|g| {
            let out = flat::dist(g.place.position, [x, z]) / (CROWN_M * g.place.scale);
            (g, (1. - out * out).max(0.).sqrt())
        });
        let (g, round) = domes.max_by(|a, b| a.1.total_cmp(&b.1))?;
        if round <= 0. {
            return None;
        }
        let mut crown = *self.models.crowns.get(recipe_of(c, g.region)?.tree.as_str())?;
        crown.height *= g.place.scale * (0.55 + 0.45 * round);
        Some((crown, smoothstep(0., 0.45, round)))
    }
}

/// The ground at the end of a root: as for a tree, steeper and nearer to a way.
const ROOTS: OpenRule = OpenRule { max_slope: 0.9, clear: 2.0, ..FOREST };

fn recipe_of(c: &Continent, region: usize) -> Option<&recipes::GiantsRecipe> {
    c.recipes.recipes.get(region)?.as_ref()?.scatter.as_ref()?.giants.as_ref()
}
