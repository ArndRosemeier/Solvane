//! The last bend of the Watch-Road. The Pineward thins into splintered
//! granite before the palisade (calibration/regions/pineward, tour119).
//! The shoulders use existing LODs and their walking solids. Only the high
//! rock above the yard has its own streamed relief mesh.

mod rim;

use super::{noise, rgb, Continent, Land, Place, Tile, Vec2, Vec3};
use engine::prelude::EngineResult;
use solvane_areas::dungeon::Warren;
use solvane_base::flat;

const WARRENS: &str = "gnollcrag_warrens";

impl Land {
    pub(super) fn populate_gnollcrag(&self, c: &Continent, tile: &mut Tile) -> EngineResult<()> {
        let Some(w) = c.dungeons.iter().find(|w| w.file().id == WARRENS) else {
            return Ok(());
        };
        rim::stream(self, w, tile, |p| c.height(p.x, p.y))?;
        let start = w.file().site.gorge.from;
        let origin = Vec2::new(start[0], start[2]);
        // A cheap reject before sampling the two uneven lips of the cut.
        if origin.distance_squared(origin.clamp(tile.min(), tile.max())) > 85.0_f32.powi(2) {
            return Ok(());
        }
        shoulders(w, |kind, key, mut place, radius| {
            let (x, z) = (place.position.x, place.position.z);
            if !tile.contains(x, z)
                || c.road_at(x, z)
                    .is_some_and(|r| r.distance < r.width_m * 0.5 + radius + 1.0)
                || self.wall_foot(x, z) <= 0.0
            {
                return;
            }
            let h = c.height(x, z);
            if w.open([x, h - 0.3, z]) > 0.0 || c.water_level(x, z).is_some_and(|l| l >= h - 0.3) {
                return;
            }
            if let Some(model) = self.models.by_kind(kind, key) {
                place.position.y += h;
                self.stand(tile, model, place);
            }
        });
        Ok(())
    }
}

/// Work from the actual wandering wall inward, never from a nominal width.
/// All tiles see the same little fans of stone, with just one owning each root.
fn shoulders(w: &Warren, mut visit: impl FnMut(&'static str, u64, Place, f32)) {
    let site = &w.file().site;
    let xz = |p: [f32; 3]| Vec2::new(p[0], p[2]);
    let start = xz(site.gorge.from);
    let along = (xz(site.gorge.to) - start).normalize();
    let strike = flat::yaw_along_x(along);

    // Metres uphill, bank, crown and height. Leave a long window in the
    // middle, then overlap two silhouettes and open back out into the yard.
    for (i, (at, bank, crown, size)) in [
        (7.0, 1.0, "ponderosa", 1.12),
        (16.5, -1.0, "pine", 0.87),
        (23.0, 1.0, "pine_stump", 1.18),
        (29.0, -1.0, "ponderosa", 0.96),
        (44.0, 1.0, "ponderosa", 1.06),
        (50.0, -1.0, "ponderosa", 0.84),
        (61.5, 1.0, "pine", 0.94),
        (69.0, -1.0, "pine_stump", 1.07),
    ]
    .into_iter()
    .enumerate()
    {
        let axis = start + along * at;
        let out = along.perp() * bank;
        let Some(edge) = (7..=19).rev().find(|&d| {
            let p = axis + out * d as f32;
            w.site_floor(p.x, p.y) >= 0.98
        }) else {
            continue;
        };
        let key = |n| noise::hash3(w.file().seed, i as i64, n);
        let rise = 1.4 + 2.2 * noise::unit(key(10));
        let turn = strike + (noise::unit(key(11)) - 0.5) * 37.0;
        let flip = if noise::unit(key(12)) < 0.5 {
            -1.0
        } else {
            1.0
        };

        // High broken face, exposed shelf and a sheltered
        // pocket of green. The radius reserves space even for a rotated rock.
        let mut plant = |n,
                         kind: &'static str,
                         forward: f32,
                         inset: f32,
                         stretch,
                         yaw,
                         sink: f32,
                         radius: f32| {
            let d = edge as f32 - inset;
            let p = axis + out * d + along * (flip * forward);
            if d - radius < 4.0
                || p.distance(xz(site.yard.at)) < site.yard.radius_m + radius + 6.0
                || w.site_floor(p.x, p.y) < 0.90
            {
                return;
            }
            let mut place = Place::new(p.x, -sink, p.y)
                .with_yaw_deg(yaw)
                .with_stretch(stretch);
            if matches!(kind, "block" | "slab") {
                // Blue-grey in the fractured faces, with warmer loose
                // stones at the foot from the ordinary talus scatter.
                place = place.with_tint(rgb(185, 218, 250));
            }
            visit(kind, key(n), place, radius);
        };
        plant(
            0,
            crown,
            -1.8,
            2.7,
            Vec3::splat(size),
            noise::unit(key(0)) * 360.0,
            0.17,
            0.7,
        );
        plant(
            1,
            "block",
            1.2,
            0.6,
            Vec3::new(1.95, rise, 1.5),
            turn,
            0.48,
            2.5,
        );
        plant(
            2,
            "slab",
            2.7,
            2.0,
            Vec3::new(1.64, 1.25, 1.1),
            turn - 14.0,
            0.26,
            2.1,
        );
        plant(
            3,
            "sprig_shrub",
            -3.1,
            2.3,
            Vec3::splat(0.92),
            turn,
            0.08,
            0.9,
        );
        plant(
            4,
            "fern",
            -1.0,
            3.5,
            Vec3::splat(0.91),
            turn + 45.0,
            0.07,
            0.5,
        );
        plant(
            5,
            "fern",
            -2.7,
            3.2,
            Vec3::splat(0.67),
            turn - 65.0,
            0.07,
            0.5,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gnollcrag_frames_both_banks_and_keeps_the_road_and_yard_open() {
        let w = Warren::load(
            &super::super::areas_dir().with_file_name("dungeons"),
            WARRENS,
        )
        .unwrap();
        let site = &w.file().site;
        let start = Vec2::new(site.gorge.from[0], site.gorge.from[2]);
        let end = Vec2::new(site.gorge.to[0], site.gorge.to[2]);
        let yard = Vec2::new(site.yard.at[0], site.yard.at[2]);
        let mut trees = [0; 2];
        let mut pieces = 0;
        shoulders(&w, |kind, _, place, radius| {
            let p = Vec2::new(place.position.x, place.position.z);
            let across = (p - start).dot((end - start).normalize().perp());
            assert!(across.abs() >= radius + 3.99);
            assert!(p.distance(yard) > site.yard.radius_m + radius + 5.99);
            assert!(p.distance(start) < 85.0);
            if matches!(kind, "pine" | "ponderosa") {
                trees[usize::from(across > 0.0)] += 1;
            }
            pieces += 1;
        });
        assert!(trees.iter().all(|&n| (1..=3).contains(&n)), "{trees:?}");
        assert!((20..=48).contains(&pieces), "{pieces}");
    }

    #[test]
    fn gnollcrag_uses_one_streaming_and_collision_path() {
        let land = include_str!("../land.rs");
        assert_eq!(land.matches("self.populate_gnollcrag(").count(), 1);
        let code = include_str!("gnollcrag.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap();
        assert_eq!(code.matches("self.stand(").count(), 1);
        assert_eq!(code.matches("rim::stream(").count(), 1);
        assert!(!code.contains("tile.place(") && !code.contains("tile.add_solid("));
    }
}
