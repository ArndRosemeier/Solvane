//! The green shore of a lagoon: palms at the back of its beach, broad wet
//! woods up the slope behind them, with shrubs and ferns closing what is
//! left. The picture it follows is
//! `calibration/seabed/concept/views/coral-gardens-lagoon.webp`.

use super::*;

/// What stands there: how close, its size, how high over the sea, and what
/// share of the places is taken.
struct Row {
    kinds: &'static [&'static str],
    rule: OpenRule,
    up_m: [f32; 2],
}

const fn rule(salt: u32, spacing: f32, density: f32, scale: [f32; 2]) -> OpenRule {
    // (Roots hold on slopes no open wood would climb.)
    OpenRule { salt, spacing, density, scale, max_slope: 1.3, clear: 2.5, sink: 0.0 }
}

const ROWS: [Row; 5] = [
    Row { kinds: &["palm"], rule: rule(31, 5.5, 0.8, [0.75, 1.2]), up_m: [1.5, 7.] },
    Row { kinds: &["moss_chestnut", "moss_chestnut", "palm"], rule: rule(32, 6.4, 0.9, [0.5, 0.85]), up_m: [6., 40.] },
    Row { kinds: &["shrub"], rule: rule(33, 2.6, 0.85, [0.6, 1.3]), up_m: [1.6, 40.] },
    Row { kinds: &["fern"], rule: rule(34, 1.7, 0.6, [0.8, 1.5]), up_m: [1.6, 16.] },
    Row { kinds: &["palm"], rule: rule(35, 11., 0.5, [0.35, 0.55]), up_m: [1.6, 12.] },
];

pub(super) fn plant(land: &Land, c: &Continent, tile: &mut Tile) -> EngineResult<()> {
    let (min, max) = (tile.min(), tile.max());
    let corners = [min, max, Vec2::new(min.x, max.y), Vec2::new(max.x, min.y), (min + max) * 0.5];
    // (The tiles are smaller than the shore is wide.)
    if corners.iter().all(|p| c.lagoon_shore_near(p.x, p.y) <= 0.) {
        return Ok(());
    }
    let sea = c.map.frame.sea_level_m;
    for row in &ROWS {
        let grows = |x: f32, z: f32| {
            let up = c.height(x, z) - sea;
            let throw = noise::unit(noise::hash3(0x5402 ^ row.rule.salt as u64, (x * 4.) as i64, (z * 4.) as i64));
            (row.up_m[0]..row.up_m[1]).contains(&up)
                && throw < c.lagoon_shore(x, z)
                && land.planting_site(c, &row.rule, x, z, None).is_some()
        };
        let places = Scatter::new(tile.seed() ^ row.rule.salt.wrapping_mul(0x2F6B_3A1D))
            .rect(min.x, min.y, max.x, max.y)
            .spacing(row.rule.spacing)
            .density(row.rule.density)
            .scale_range(row.rule.scale[0], row.rule.scale[1])
            .on_ground(|x, z| c.drawn_height(x, z) - 0.15)
            .only_where(grows)
            .places()?;
        for (i, p) in places.into_iter().enumerate() {
            let key = i as u64 ^ tile.seed() as u64;
            let roll = noise::hash3(key, p.position.x as i64, p.position.z as i64);
            let kind = row.kinds[roll as usize % row.kinds.len()];
            if let Some(model) = land.models.by_kind(kind, key) {
                land.stand(tile, model, p);
            }
        }
    }
    Ok(())
}
