//! Habitat pockets: the ruined kinds (see `populate_one`).

use super::*;
use solvane_base::flat;

/// 14. WALL_STUB: Crisp, taller ivy-draped weathered Concord ashlar wall-stub
/// (primary look, readable from 25+ m) or taller drystone sheep-fold corner
/// + fallen Concord column drum/base + cut-stone rubble blocks + weeds.
pub(super) fn wall_stub(d: &mut Dress) {
    let Dress {
        pk,
        c,
        models,
        hab,
        field_walls,
        solid,
        ref mut rng,
        ref mut tile,
        ..
    } = *d;
    let tile: &mut Tile = tile;
    let rng: &mut Rng = rng;
    let use_sheep_fold = field_walls.is_some() && pk.seed % 3 == 0;
    if use_sheep_fold {
        if let Some((walls, size)) = field_walls {
            let len1 = rng.range([6.5, 9.0]);
            let len2 = rng.range([5.0, 7.2]);
            let tall = rng.range([1.55, 1.95]);
            let segs = [
                (pk.to_world(0.0, -len2 * 0.45), len1, pk.yaw_deg),
                (
                    pk.to_world(-len1 * 0.48, 0.2),
                    len2,
                    (pk.yaw_deg + 90.0).rem_euclid(360.0),
                ),
            ];
            for (si, (mid, len, yaw)) in segs.into_iter().enumerate() {
                if !tile_contains(tile, mid[0], mid[1]) {
                    continue;
                }
                let piece = Piece {
                    part: "drystone_wall".into(),
                    pos: [mid[0], c.drawn_height(mid[0], mid[1]) - 0.18, mid[1]],
                    yaw_deg: yaw,
                    pitch_deg: 0.0,
                    roll_deg: 0.0,
                    scale: [len / size.x, tall / size.y, 1.12],
                };
                let (lod, place) = walls.place(&piece, *size, pk.seed as u64 + si as u64);
                tile.place(lod, place);
                if solid {
                    let s = Vec3::from(piece.scale) * *size;
                    tile.add_solid(Solid::cuboid(
                        Vec3::new(mid[0], piece.pos[1] + s.y * 0.5, mid[1]),
                        s * Vec3::new(0.5, 0.5, 0.45),
                        yaw,
                    ));
                }
            }
        }
    } else {
        let stub = hab.concord_stubs[pk.seed as usize % hab.concord_stubs.len()];
        // Weathered grey-brown: the bare Concord face reads as pale planks
        // in open meadow (issue 223 §6; reference wall_stub_den_ref.jpg).
        let place = Place::new(pk.at[0], c.drawn_height(pk.at[0], pk.at[1]), pk.at[1])
            .with_yaw_deg(pk.yaw_deg)
            .with_tint(rgb(150, 142, 128));
        place_baked_structure(tile, stub, place, solid);
    }
    let near_den_cone = |p: [f32; 2], pad: f32| {
        pk.den_anchor().is_some_and(|(dp, dyaw)| {
            let [sn, cs] = flat::toward(dyaw);
            let front = [dp[0] + sn * 1.8, dp[1] + cs * 1.8];
            flat::dist(p, dp) < pad || flat::dist(p, front) < pad
        })
    };
    // Fallen Concord column drum or base beside the ruined wall (clear of den mouth).
    let cp_side = if (pk.seed >> 3) & 1 == 0 { -1.0 } else { 1.0 };
    let cp = pk.to_world(cp_side * rng.range([2.2, 3.8]), rng.range([1.2, 2.6]));
    if !near_den_cone(cp, 2.4) {
        let is_base = rng.chance(0.40);
        let lods = if is_base {
            &hab.concord_column_base
        } else {
            &hab.concord_column_drum
        };
        let sc = rng.range([0.85, 1.15]);
        let roll = if is_base { 0.0 } else { 84.0 };
        let cplace = Place::new(
            cp[0],
            c.drawn_height(cp[0], cp[1]) + if roll > 45.0 { 0.34 * sc } else { -0.08 },
            cp[1],
        )
        .with_yaw_deg(rng.range([0.0, 360.0]))
        .with_roll_deg(roll)
        .with_scale(sc);
        place_prop_in_tile(tile, lods, cplace, None, false);
    }

    // Sharp angular weathered limestone rubble blocks along the foot (NEVER
    // smooth blown-out cream blobs, and strictly clear of the den mouth!).
    for i in 0..rng.count([8, 11]) as usize {
        let p = pk.to_world(rng.range([-4.8, 4.8]), rng.range([-2.8, 2.8]));
        if near_den_cone(p, 2.5) {
            continue;
        }
        let sc = rng.range([0.62, 1.05]);
        let pool = if i % 2 == 0 {
            &hab.limestone_block
        } else {
            &hab.limestone_slab
        };
        let lod = pool[(pk.seed as usize + i) % pool.len()];
        let place = Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.22 * sc, p[1])
            .with_yaw_deg(rng.range([0.0, 360.0]))
            .with_stretch(Vec3::new(sc * 1.05, sc * 0.85, sc * 0.92));
        place_if_in_tile(tile, lod, place, None, false);
    }
    // Leafy hedge_wild & ferns crowding the wall base (kept strictly off den sightline).
    for i in 0..10 {
        let p = pk.to_world(rng.range([-4.6, 4.6]), rng.range([-3.0, 2.2]));
        let yaw = rng.range([0.0, 360.0]);
        if near_den_cone(p, 2.8) {
            continue;
        }
        if i % 3 == 0 {
            let sx = rng.range([0.45, 0.72]);
            let sy = rng.range([0.52, 0.85]);
            place_model_in_tile(
                tile,
                models,
                "hedge_wild",
                pk.seed as u64 + 60 + i as u64,
                Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.08, p[1])
                    .with_yaw_deg(yaw)
                    .with_stretch(Vec3::new(sx, sy, sx)),
                false,
            );
        } else {
            place_model_in_tile(
                tile,
                models,
                "fern",
                pk.seed as u64 + 60 + i as u64,
                Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.06, p[1])
                    .with_yaw_deg(yaw)
                    .with_scale(rng.range([0.75, 1.20])),
                false,
            );
        }
    }
}

/// 15. BARROW: Prominent grassed mound + pre-baked weathered rubble trilithon
/// doorway flush into the mound flank + ring of 5-8 weathered PBR limestone
/// standing-stone monoliths (some leaning/fallen) + 0-2 cypress in Downs/Vale.
pub(super) fn barrow(d: &mut Dress) {
    let Dress {
        pk,
        c,
        models,
        hab,
        solid,
        r,
        ref mut rng,
        ref mut tile,
        ..
    } = *d;
    let tile: &mut Tile = tile;
    let rng: &mut Rng = rng;
    let door = hab.barrow_doors[pk.seed as usize % hab.barrow_doors.len()];
    let dp = pk.to_world(0.0, r * 0.54);
    let dy = c.drawn_height(dp[0], dp[1]) - 0.30;
    let door_place = Place::new(dp[0], dy, dp[1]).with_yaw_deg(pk.yaw_deg);
    place_baked_structure(tile, door, door_place, solid);

    // Ring of 5-8 weathered grey limestone standing stones (2.5-3.8 m tall,
    // crisp bedded_limestone PBR texture + moss/lichen), leaving an approach
    // gap in front of the doorway (+Z).
    let stone_n = rng.count([5, 8]) as usize;
    for i in 0..stone_n {
        let frac = (i as f32 + 0.5) / stone_n as f32;
        let ang = 0.58 + frac * (TAU - 1.16);
        let d = r * rng.range([0.90, 1.14]);
        let p = pk.to_world(d * ang.sin(), d * ang.cos());
        let fallen = i == stone_n - 1 && rng.chance(0.40);
        let sc = rng.range([0.85, 1.22]);
        let lod = hab.limestone_monolith[(pk.seed as usize + i) % hab.limestone_monolith.len()];
        let (pitch, roll, stretch, sink) = if fallen {
            (0.0, 84.0, Vec3::new(sc * 0.95, sc * 2.55, sc * 0.65), -0.12)
        } else {
            (
                rng.range([-6.0, 6.0]),
                rng.range([-8.0, 8.0]),
                Vec3::new(sc * 1.05, sc * 3.05, sc * 0.68),
                0.28,
            )
        };
        let gh = c.drawn_height(p[0], p[1]);
        let place = Place::new(p[0], gh - stretch.y * sink, p[1])
            .with_yaw_deg(pk.yaw_deg + ang.to_degrees())
            .with_pitch_deg(pitch)
            .with_roll_deg(roll)
            .with_stretch(stretch);
        let s = (solid && !fallen)
            .then(|| Solid::post(Vec3::new(p[0], gh, p[1]), sc * 0.65, stretch.y * 0.72));
        place_if_in_tile(tile, lod, place, s, solid && !fallen);
    }
    // 0-2 sentinel cypresses at perimeter in Downs / Vale.
    if pk.region == "suncoast_downs" || pk.region == "brambleford_vale" {
        for i in 0..rng.count([0, 2]) as usize {
            let ang = rng.range([1.4, TAU - 1.4]);
            let d = r * rng.range([1.22, 1.45]);
            let p = pk.to_world(d * ang.sin(), d * ang.cos());
            place_model_in_tile(
                tile,
                models,
                "cypress",
                pk.seed as u64 + 40 + i as u64,
                Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.10, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(rng.range([0.85, 1.18])),
                solid,
            );
        }
    }
}
