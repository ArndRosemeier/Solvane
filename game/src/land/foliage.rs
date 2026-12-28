//! Distant stands use the same recipes and exclusions as individual trees.
//! Read only on terrain workers. No lookup of live instances or camera state.
use super::*;
use engine::stream::FarFoliage;

pub(super) type CrownMap = BTreeMap<&'static str, FarFoliage>;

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

    pub(super) fn distant_cover(
        &self,
        x: f32,
        z: f32,
        height: f32,
        green: f32,
    ) -> Option<FarFoliage> {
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
        if green < 0.1
            || self.continent.as_ref().is_some_and(|c| {
                // The stream has already excluded submerged ground.
                c.road_at(x, z)
                    .is_some_and(|r| r.distance < r.width_m * 0.5)
                    || c.field_at(x, z) > 0.05
            })
        {
            return None;
        }
        Some(FarFoliage {
            color: rgb(104, 143, 70),
            coverage: 0.32 * green,
            height: 0.,
            deciduous: false,
        })
    }
}
