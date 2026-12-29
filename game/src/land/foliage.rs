//! Distant stands use the same recipes and exclusions as individual trees.
//! Read only on terrain workers. No lookup of live instances or camera state.
use super::*;
use engine::stream::FarFoliage;

pub(super) type CrownMap = BTreeMap<&'static str, FarFoliage>;

/// A low plant as it looks from afar: its mean colour (linear), how far it
/// reaches from its middle and how high it stands, metres.
#[derive(Clone, Copy, Debug, engine_shelf::Keep)]
pub(super) struct LowPlant {
    color: Color,
    radius: f32,
    height: f32,
}

/// By the kind's name.
pub(super) type LowMap = BTreeMap<String, LowPlant>;

/// The share of the ground within a plant's reach that its leaves hide.
const LEAFY: f32 = 0.7;

/// The rules that lay low plants. The first `ENDS_FIRST` are no longer drawn
/// one by one past 50 to 130 m: the ground wears them from there (Engine
/// `WorldGenerator::low_cover`). The shrubs end at 450 m.
const LOW: [&OpenRule; 5] = [&understory::UNDERSTORY, &SPRIG, &FERN, &SHRUB, &BRUSH];
const ENDS_FIRST: usize = 3;

/// Keep what the plant `name` looks like from afar.
pub(super) fn add_low(low: &mut LowMap, name: &str, variants: &[TreeModel]) {
    let size = understory::size(name);
    let seen = variants.iter().find_map(|t| Some((t.far_foliage()?, t)));
    if let Some((crown, t)) = seen {
        let plant = LowPlant {
            color: crown.color,
            radius: t.crown_radius * size,
            height: t.height * size,
        };
        low.insert(name.to_string(), plant);
    }
}

pub(super) fn patch_margin(area: &Area, rule: &ScatterRule, x: f32, z: f32) -> f32 {
    if rule.coverage >= 1. || rule.patch_m <= 0. {
        return 1.;
    }
    let seed = area.seed() ^ (rule.id.len() as u64 * 0x9E37);
    let scale = rule.patch_m * 2.5;
    let v = noise::fbm2(seed, x / scale, z / scale, 3) * 0.5 + 0.5;
    v - (1. - rule.coverage * 1.4)
}

pub(super) fn clump(seed: u64, rule: &OpenRule, x: f32, z: f32, scale: f32, cover: f32) -> f32 {
    let n = noise::fbm2(seed ^ (rule.salt as u64 * 0x51), x / scale, z / scale, 3) * 0.5 + 0.5;
    smoothstep(1. - cover, 1. - cover + 0.08, n)
}

pub(super) fn forest(seed: u64, x: f32, z: f32, trees: f32) -> f32 {
    clump(
        seed,
        &FOREST,
        x,
        z,
        140.,
        ((trees - 0.6) / 2.4).clamp(0., 0.95),
    )
}

pub(super) fn grove(seed: u64, x: f32, z: f32, trees: f32) -> f32 {
    clump(seed, &GROVE, x, z, 60., (trees * 0.25).min(0.6))
}

impl Land {
    fn stand_cover(&self, x: f32, z: f32, height: f32) -> Option<(FarFoliage, f32)> {
        if self.in_patch(x, z) {
            return self
                .area
                .biome
                .scatter
                .iter()
                .filter_map(|rule| {
                    let part = self.area.parts.parts.get(&rule.part)?;
                    if part.shape != PartShape::Tree || !self.patch_site(rule, x, z) {
                        return None;
                    }
                    let crown = *self.models.crowns.get(part.tree.as_deref()?)?;
                    let weight = rule.density * (FOREST.spacing / rule.spacing_m).min(1.);
                    Some((crown, weight))
                })
                .max_by(|a, b| a.1.total_cmp(&b.1));
        }
        let c = self.continent.as_ref()?;
        if let Some(roof) = self.giant_cover(c, x, z) {
            return Some(roof);
        }
        let region = tree_region(c, x, z);
        // Isolated trees don't make a continuous canopy.
        for rule in [&FOREST, &GROVE] {
            let Some((amount, kind)) = self.regional_share(c, region, rule, x, z, None) else {
                continue;
            };
            if amount < 0.04 {
                continue;
            }
            self.planting_site(c, rule, x, z, Some(height))?;
            let weight = amount * rule.density * FOREST.spacing / rule.spacing;
            return Some((*self.models.crowns.get(kind)?, weight));
        }
        None
    }

    pub(super) fn distant_cover(&self, x: f32, z: f32, height: f32) -> Option<FarFoliage> {
        if height < 1. {
            return None;
        }
        if let Some((mut crown, weight)) = self.stand_cover(x, z, height) {
            let t = noise::unit(noise::hash3(
                self.area.seed(),
                x.floor() as i64,
                z.floor() as i64,
            ));
            crown.height *= 0.68 + 0.32 * t;
            crown.coverage = weight;
            return Some(crown);
        }
        let low = self.low_plants(true, x, z, height)?;
        Some(FarFoliage { height: 0., ..low })
    }

    /// What the low plants of a point look like from afar, taken together: as
    /// many as are laid there, in the colours of the place's own kinds. Of
    /// those that end first, or with the `shrubs`, which end at 450 m.
    pub(super) fn low_plants(&self, shrubs: bool, x: f32, z: f32, height: f32) -> Option<FarFoliage> {
        if height < 1. {
            return None;
        }
        if self.in_patch(x, z) {
            let parts = &self.area.parts.parts;
            let laid = self.area.biome.scatter.iter().filter_map(|rule| {
                let kind = parts.get(&rule.part)?.tree.as_deref()?;
                let wanted = shrubs || !is_shrub(kind);
                (wanted && self.models.low.contains_key(kind) && self.patch_site(rule, x, z))
                    .then_some((kind, rule.density, rule.spacing_m, rule.scale))
            });
            return self.together(laid);
        }
        let c = self.continent.as_ref()?;
        // (One question about the place does for all of them: it is dear.)
        self.planting_site(c, &understory::UNDERSTORY, x, z, Some(height))?;
        let region = tree_region(c, x, z);
        let rules = if shrubs { &LOW[..] } else { &LOW[..ENDS_FIRST] };
        self.together(rules.iter().filter_map(|rule| {
            // (What grows on a cliff's ledges alone is not asked for here.)
            let (amount, kind) = self.regional_share(c, region, rule, x, z, Some((height, 0.)))?;
            Some((kind, amount.min(1.) * rule.density, rule.spacing, rule.scale))
        }))
    }

    /// Plants laid over one another, each kind with its density, the spacing
    /// it is laid at and its range of sizes.
    fn together<'a>(&self, laid: impl Iterator<Item = (&'a str, f32, f32, [f32; 2])>) -> Option<FarFoliage> {
        let (mut open, mut sum, mut color, mut stands) = (1., 0., Vec3::ZERO, 0.);
        for (kind, density, spacing, scale) in laid {
            let Some(plant) = self.models.low.get(kind.trim_start_matches("sprig_")) else {
                continue;
            };
            let size = 0.5 * (scale[0] + scale[1]);
            let room = std::f32::consts::PI * (plant.radius * size).powi(2) * LEAFY;
            let cover = (density * room / spacing.powi(2)).min(0.95);
            open *= 1. - cover;
            sum += cover;
            color += plant.color.to_vec3() * cover;
            stands += plant.height * size * cover;
        }
        if sum <= 0. {
            return None;
        }
        let color = color / sum;
        Some(FarFoliage {
            color: Color::rgb01_unchecked(color.x, color.y, color.z),
            coverage: 1. - open,
            height: stands / sum,
            deciduous: false,
        })
    }
}
