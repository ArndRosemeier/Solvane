//! Habitat pockets: the watery kinds (see `populate_one`).

use super::*;
use solvane_base::flat;

/// 7. GULLY: Textured angular bed & embedded inner-bank rock slabs along
/// the winding trough + leafy foliage-card hedge_wild & fern rims.
pub(super) fn gully(d: &mut Dress) {
    let Dress {
        camps,
        pk,
        c,
        models,
        hab,
        solid,
        den_pos,
        ref rl,
        ref mut rng,
        ref mut tile,
        ..
    } = *d;
    let tile: &mut Tile = tile;
    let rng: &mut Rng = rng;
    let camp_blocked = |x: f32, z: f32| camp_clear(camps, x, z, 0.0);
    let half_len = pk.radius_m * 0.5;
    let hw = pk.width_m.unwrap_or(8.0) * 0.5;
    let bed_n = ((pk.radius_m * 0.48) as usize).clamp(14, 30);
    for i in 0..bed_n {
        let lz = rng.range([-half_len * 0.86, half_len * 0.86]);
        let cx = pk.cut_centerline_x(lz);
        let lx = cx + rng.range([-hw * 0.44, hw * 0.44]);
        let p = pk.to_world(lx, lz);
        let sc = rng.range([0.55, 1.25]);
        let shape = if i % 2 == 0 { "block" } else { "boulder" };
        let yaw = rng.range([0.0, 360.0]);
        if camp_blocked(p[0], p[1]) {
            continue;
        }
        place_rock_in_tile(
            tile,
            hab,
            &rl,
            shape,
            pk.seed as u64 + i as u64,
            p[0],
            p[1],
            c.drawn_height(p[0], p[1]),
            yaw,
            0.0,
            0.0,
            Vec3::new(sc, sc * 0.70, sc * 0.92),
            0.36,
            solid,
        );
    }
    // Embedded inner-bank & upper-rim slabs anchoring the cut walls so
    // hillside banks read as rocky eroded earth without stretched streaks.
    let rim_rock_n = ((pk.radius_m * 0.42) as usize).clamp(16, 26);
    for i in 0..rim_rock_n {
        let lz = rng.range([-half_len * 0.84, half_len * 0.84]);
        let cx = pk.cut_centerline_x(lz);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let lx = cx + side * rng.range([hw * 0.54, hw * 1.15]);
        let p = pk.to_world(lx, lz);
        let sc = rng.range([0.80, 1.55]);
        let yaw = rng.range([0.0, 360.0]);
        if camp_blocked(p[0], p[1]) || den_pos.is_some_and(|dp| flat::dist(p, dp) < 2.8) {
            continue;
        }
        place_rock_in_tile(
            tile,
            hab,
            &rl,
            if i % 2 == 0 { "block" } else { "slab" },
            pk.seed as u64 + 50 + i as u64,
            p[0],
            p[1],
            c.drawn_height(p[0], p[1]),
            yaw,
            rng.range([-8.0, 8.0]),
            rng.range([-8.0, 8.0]),
            Vec3::new(sc * 1.08, sc * 0.88, sc * 0.96),
            0.46,
            solid,
        );
    }
    // Leafy foliage-card hedge_wild bushes & ferns clinging to both upper rims
    // (replaces legacy smooth sphere-cluster shrubs).
    let rim_n = ((pk.radius_m * 0.60) as usize).clamp(18, 34);
    for i in 0..rim_n {
        let lz = rng.range([-half_len * 0.88, half_len * 0.88]);
        let cx = pk.cut_centerline_x(lz);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let lx = cx + side * rng.range([hw * 0.95, hw * 1.42]);
        let p = pk.to_world(lx, lz);
        if i % 3 == 0 {
            let sx = rng.range([0.48, 0.78]);
            let sy = rng.range([0.55, 0.95]);
            place_model_in_tile(
                tile,
                models,
                "hedge_wild",
                pk.seed as u64 + 100 + i as u64,
                Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.10, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_stretch(Vec3::new(sx, sy, sx)),
                false,
            );
        } else {
            let kind = if i % 3 == 1 { "fern" } else { rl.sprig };
            let sc = if kind == "fern" {
                rng.range([0.80, 1.30])
            } else {
                rng.range([0.38, 0.68])
            };
            place_model_in_tile(
                tile,
                models,
                kind,
                pk.seed as u64 + 100 + i as u64,
                Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.06, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(sc),
                false,
            );
        }
    }
}

/// 8. DRY_WASH: Open cobble-and-gravel desert channel framed by dry un-mossed
/// sandstone boulders/cobble bars, driftwood logs, and outer-rim dry scrub.
pub(super) fn dry_wash(d: &mut Dress) {
    let Dress {
        camps,
        pk,
        c,
        models,
        hab,
        ref mut rng,
        ref mut tile,
        ..
    } = *d;
    let tile: &mut Tile = tile;
    let rng: &mut Rng = rng;
    let camp_blocked = |x: f32, z: f32| camp_clear(camps, x, z, 0.0);
    let half_len = pk.radius_m * 0.5;
    let hw = pk.width_m.unwrap_or(11.0) * 0.5;
    let stone_n = ((pk.radius_m * 0.65) as usize).clamp(28, 42);
    for i in 0..stone_n {
        let lz = rng.range([-half_len * 0.88, half_len * 0.88]);
        let cx = pk.cut_centerline_x(lz);
        let on_bank = i % 3 == 0;
        let lx = if on_bank {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            cx + side * rng.range([hw * 0.78, hw * 1.16])
        } else {
            cx + rng.range([-hw * 0.66, hw * 0.66])
        };
        let p = pk.to_world(lx, lz);
        let sc = if on_bank {
            rng.range([0.80, 1.48])
        } else {
            rng.range([0.38, 0.92])
        };
        let yaw = rng.range([0.0, 360.0]);
        if camp_blocked(p[0], p[1]) {
            continue;
        }
        // Always use angular dry un-mossed sandstone blocks & slabs with
        // granular `sandstone_boulder` PBR texture (ZERO smooth blobs!).
        let pool = if i % 2 == 0 {
            &hab.sandstone_block
        } else {
            &hab.sandstone_slab
        };
        let lod = pool[(pk.seed as usize + i) % pool.len()];
        let gh = c.drawn_height(p[0], p[1]);
        let stretch = if i % 2 == 0 {
            Vec3::new(sc * 1.10, sc * 0.78, sc * 0.96)
        } else {
            Vec3::new(sc * 1.18, sc * 0.62, sc * 1.02)
        };
        let tint = [
            rgb(245, 232, 214),
            rgb(232, 212, 192),
            rgb(220, 198, 178),
            rgb(238, 224, 206),
        ][(pk.seed as usize + i) % 4];
        let place = Place::new(p[0], gh - stretch.y * 0.38, p[1])
            .with_yaw_deg(yaw)
            .with_pitch_deg(rng.range([-7.0, 7.0]))
            .with_roll_deg(rng.range([-7.0, 7.0]))
            .with_stretch(stretch)
            .with_tint(tint);
        place_if_in_tile(tile, lod, place, None, false);
    }
    // Dry scrub strictly on the OUTER rims (hw * 1.08..1.55) so the entire
    // wash channel sightline stays completely unobstructed at 2.5 m eye height.
    let brush_n = ((pk.radius_m * 0.44) as usize).clamp(16, 26);
    let wash_shrub = if pk.region == "the_eastern_bloodsteppe" {
        "rust_shrub"
    } else {
        "dry_shrub"
    };
    for i in 0..brush_n {
        let lz = rng.range([-half_len * 0.88, half_len * 0.88]);
        let cx = pk.cut_centerline_x(lz);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let lx = cx + side * rng.range([hw * 1.08, hw * 1.55]);
        let p = pk.to_world(lx, lz);
        place_model_in_tile(
            tile,
            models,
            wash_shrub,
            pk.seed as u64 + 100 + i as u64,
            Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.08, p[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.70, 1.30])),
            false,
        );
    }
    // 3-5 sun-bleached driftwood/deadwood logs caught along the cut banks.
    let log_n = rng.count([3, 5]) as usize;
    for i in 0..log_n {
        let lz = rng.range([-half_len * 0.72, half_len * 0.72]);
        let cx = pk.cut_centerline_x(lz);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let a = pk.to_world(cx + side * hw * 0.52, lz - 2.0);
        let b = pk.to_world(cx + side * hw * 0.82, lz + 2.0);
        place_log_between(
            tile,
            c,
            models,
            "pine_log",
            pk.seed as u64 + 200 + i as u64,
            a,
            b,
            rng.range([0.72, 1.08]),
            false,
        );
    }
}

/// 9. POND: Ring of Engine reeds in the shallows, ferns & 1-2 willows/shrubs
/// on one bank, textured mossy granite rim rocks, leaving 1-2 muddy access edges.
pub(super) fn pond(d: &mut Dress) {
    let Dress {
        pk,
        c,
        models,
        hab,
        solid,
        ref rl,
        ref mut rng,
        ref mut tile,
        ..
    } = *d;
    let tile: &mut Tile = tile;
    let rng: &mut Rng = rng;
    let br = pk.bowl_radius();
    let water_y = match pk.terrain {
        ResolvedHabitatTerrain::Bowl { water_y, .. } => water_y.unwrap_or(pk.center_y),
        _ => pk.center_y,
    };
    // seam-ok: an angle round the pocket, from +X towards +Z, not a heading.
    let gap0 = pk.yaw_deg.to_radians();
    let gap1 = gap0 + rng.range([2.3, 3.5]);
    let is_access = |a: f32| {
        let d0 = engine::angle::wrap_rad(a - gap0).abs();
        let d1 = engine::angle::wrap_rad(a - gap1).abs();
        d0 < 0.48 || d1 < 0.40
    };
    // Reeds in the shallows around the waterline.
    let reed_n = ((br * 3.0) as usize).clamp(18, 42);
    for i in 0..reed_n {
        let a = (i as f32 + rng.range([-0.35, 0.35])) / reed_n as f32 * TAU;
        if is_access(a) {
            continue;
        }
        let d = br * rng.range([0.52, 0.88]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let gh = c.drawn_height(p[0], p[1]);
        if gh > water_y - 0.55 && gh < water_y + 0.25 {
            place_model_in_tile(
                tile,
                models,
                "reed",
                pk.seed as u64 + i as u64,
                Place::new(p[0], gh - 0.05, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(rng.range([0.8, 1.35])),
                false,
            );
        }
    }
    // Bank ferns & 1-2 willows / shrubs on the opposite bank from access gap0.
    let bank_a = gap0 + PI;
    let tree_n = rng.count([1, 2]) as usize;
    let bank_tree = if pk.region == "duskhollow_fen" {
        "fen_willow"
    } else {
        "willow"
    };
    for i in 0..tree_n {
        let a = bank_a + (i as f32 - 0.5) * 0.75 + rng.range([-0.2, 0.2]);
        let d = br * rng.range([1.05, 1.24]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        place_model_in_tile(
            tile,
            models,
            bank_tree,
            pk.seed as u64 + 100 + i as u64,
            Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.12, p[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.75, 1.05])),
            solid,
        );
    }
    for i in 0..10 {
        let a = bank_a + rng.range([-1.8, 1.8]);
        let d = br * rng.range([0.92, 1.22]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let kind = if i % 3 == 0 { rl.shrub } else { "fern" };
        place_model_in_tile(
            tile,
            models,
            kind,
            pk.seed as u64 + 120 + i as u64,
            Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.06, p[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.75, 1.3])),
            false,
        );
    }
    // 3-5 textured mossy granite blocks at the rim.
    for i in 0..rng.count([3, 5]) as usize {
        let a = rng.range([0.0, TAU]);
        if is_access(a) {
            continue;
        }
        let d = br * rng.range([0.84, 1.12]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let sc = rng.range([0.70, 1.25]);
        let lod = hab.mossy_boulder[(pk.seed as usize + i) % hab.mossy_boulder.len()];
        let place = Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.34 * sc, p[1])
            .with_yaw_deg(rng.range([0.0, 360.0]))
            .with_stretch(Vec3::new(sc, sc * 0.78, sc * 0.92));
        place_if_in_tile(tile, lod, place, None, false);
    }
}

/// 10. SPRING: Smooth round watertight spring pool backed by an uphill
/// arc of angular mossy granite/limestone blocks, shoreline reeds, and a
/// lush wet mossy 12-25 m downhill seep (purely ground paint + ferns +
/// mossy stones — zero narrow square-celled runnel water planes!).
pub(super) fn spring(d: &mut Dress) {
    let Dress {
        pk,
        c,
        models,
        hab,
        solid,
        ref mut rng,
        ref mut tile,
        ..
    } = *d;
    let tile: &mut Tile = tile;
    let rng: &mut Rng = rng;
    let br = pk.bowl_radius();
    let water_y = match pk.terrain {
        ResolvedHabitatTerrain::Bowl { water_y, .. } => water_y.unwrap_or(pk.center_y),
        _ => pk.center_y,
    };
    let runnel_m = match pk.terrain {
        ResolvedHabitatTerrain::Bowl { runnel_m, .. } => runnel_m.max(12.0),
        _ => 16.0,
    };
    // Uphill rock arc (local -Z behind the round spring pool): textured
    // angular mossy blocks & thick slabs seated deeply into the bank.
    let rock_n = rng.count([4, 6]) as usize;
    for i in 0..rock_n {
        let frac = if rock_n <= 1 {
            0.5
        } else {
            i as f32 / (rock_n - 1) as f32
        };
        let ang = PI * (0.64 + 0.72 * frac); // arc behind (-Z)
        let d = br * rng.range([0.74, 1.04]);
        let p = pk.to_world(d * ang.sin(), d * ang.cos());
        let sc = rng.range([0.85, 1.45]);
        let set = if i % 2 == 0 {
            &hab.mossy_boulder
        } else {
            &hab.mossy_slab
        };
        let lod = set[(pk.seed as usize + i) % set.len()];
        let stretch = if i % 2 == 0 {
            Vec3::new(sc * 1.05, sc * 0.90, sc * 0.95)
        } else {
            Vec3::new(sc * 1.15, sc * 1.10, sc * 0.95)
        };
        let gh = c.drawn_height(p[0], p[1]);
        let place = Place::new(p[0], gh - stretch.y * 0.42, p[1])
            .with_yaw_deg(pk.yaw_deg + rng.range([-40.0, 40.0]))
            .with_pitch_deg(rng.range([-6.0, 8.0]))
            .with_stretch(stretch);
        let s = solid.then(|| Solid::post(Vec3::new(p[0], gh, p[1]), sc * 0.72, sc * 0.78));
        place_if_in_tile(tile, lod, place, s, solid);
    }
    // Shoreline reeds & ferns framing the round pool (leaving front +Z
    // seep lip open so the clear pool reflects the sky).
    for i in 0..14 {
        let a = pk.yaw_deg.to_radians() + 0.55 + (i as f32 / 14.0) * (TAU - 1.10);
        let d = br * rng.range([0.60, 0.95]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let gh = c.drawn_height(p[0], p[1]);
        let kind = if gh < water_y + 0.18 && i % 2 == 0 {
            "reed"
        } else {
            "fern"
        };
        let sc = if kind == "reed" {
            rng.range([0.65, 1.10])
        } else {
            rng.range([0.85, 1.35])
        };
        place_model_in_tile(
            tile,
            models,
            kind,
            pk.seed as u64 + 30 + i as u64,
            Place::new(p[0], gh - 0.05, p[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(sc),
            false,
        );
    }
    // Mossy angular stepping stones & lush ferns down the wet downhill seep.
    let seep_stones = rng.count([4, 7]) as usize;
    for i in 0..seep_stones {
        let lz = rng.range([br * 0.92, runnel_m * 0.85]);
        let cx = pk.spring_runnel_x(lz);
        let lx = cx + rng.range([-1.15, 1.15]);
        let p = pk.to_world(lx, lz);
        let sc = rng.range([0.42, 0.78]);
        let lod = hab.mossy_boulder[(pk.seed as usize + 5 + i) % hab.mossy_boulder.len()];
        let place = Place::new(p[0], c.drawn_height(p[0], p[1]) - sc * 0.42, p[1])
            .with_yaw_deg(rng.range([0.0, 360.0]))
            .with_stretch(Vec3::new(sc * 1.1, sc * 0.65, sc * 0.95));
        place_if_in_tile(tile, lod, place, None, false);
    }
    let veg_n = ((runnel_m * 1.45) as usize).clamp(16, 34);
    for i in 0..veg_n {
        let lz = rng.range([br * 1.05, runnel_m * 0.94]);
        let cx = pk.spring_runnel_x(lz);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let lx = cx + side * rng.range([0.95, 2.3]);
        let p = pk.to_world(lx, lz);
        let kind = if i % 4 == 0 { "reed" } else { "fern" };
        let sc = if kind == "reed" {
            rng.range([0.60, 1.05])
        } else {
            rng.range([0.85, 1.40])
        };
        place_model_in_tile(
            tile,
            models,
            kind,
            pk.seed as u64 + 60 + i as u64,
            Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.06, p[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(sc),
            false,
        );
    }
}

/// 11. WATERHOLE: Wide bare trampled mud/dust ring, 1-2 sparse reed tufts,
/// 2-3 textured sandstone blocks, 1-2 bone piles near rim, 1-2 acacias/shrubs.
pub(super) fn waterhole(d: &mut Dress) {
    let Dress {
        pk,
        c,
        models,
        hab,
        solid,
        ref mut rng,
        ref mut tile,
        ..
    } = *d;
    let tile: &mut Tile = tile;
    let rng: &mut Rng = rng;
    let br = pk.bowl_radius();
    let water_y = match pk.terrain {
        ResolvedHabitatTerrain::Bowl { water_y, .. } => water_y.unwrap_or(pk.center_y),
        _ => pk.center_y,
    };
    for i in 0..rng.count([3, 5]) as usize {
        let a = pk.yaw_deg.to_radians() + (i / 2) as f32 * 2.4 + rng.range([-0.22, 0.22]);
        let d = br * rng.range([0.58, 0.82]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let gh = c.drawn_height(p[0], p[1]);
        if gh > water_y - 0.5 && gh < water_y + 0.25 {
            place_model_in_tile(
                tile,
                models,
                "reed",
                pk.seed as u64 + i as u64,
                Place::new(p[0], gh - 0.05, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(rng.range([0.7, 1.1])),
                false,
            );
        }
    }
    for i in 0..rng.count([2, 3]) as usize {
        let a = rng.range([0.0, TAU]);
        let d = br * rng.range([0.84, 1.12]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let sc = rng.range([0.8, 1.4]);
        let lod = hab.sandstone_boulder[(pk.seed as usize + i) % hab.sandstone_boulder.len()];
        let gh = c.drawn_height(p[0], p[1]);
        let place = Place::new(p[0], gh - 0.34 * sc, p[1])
            .with_yaw_deg(rng.range([0.0, 360.0]))
            .with_stretch(Vec3::new(sc * 1.15, sc * 0.68, sc));
        let s = solid.then(|| Solid::post(Vec3::new(p[0], gh, p[1]), sc * 0.78, sc * 0.6));
        place_if_in_tile(tile, lod, place, s, solid);
    }
    for _ in 0..rng.count([1, 2]) as usize {
        let a = rng.range([0.0, TAU]);
        let d = br * rng.range([0.92, 1.18]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let place = Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.03, p[1])
            .with_yaw_deg(rng.range([0.0, 360.0]))
            .with_scale(rng.range([1.0, 1.45]));
        place_prop_in_tile(tile, &hab.bone_pile, place, None, false);
    }
    for i in 0..rng.count([1, 2]) as usize {
        let a = pk.yaw_deg.to_radians() + 1.1 + i as f32 * 2.1;
        let d = br * rng.range([1.22, 1.42]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let kind = if i == 0 && pk.region == "the_eastern_bloodsteppe" {
            "acacia"
        } else {
            "dry_shrub"
        };
        let sc = if kind == "acacia" {
            rng.range([0.95, 1.25])
        } else {
            rng.range([0.9, 1.4])
        };
        place_model_in_tile(
            tile,
            models,
            kind,
            pk.seed as u64 + 50 + i as u64,
            Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.1, p[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(sc),
            solid,
        );
    }
}
