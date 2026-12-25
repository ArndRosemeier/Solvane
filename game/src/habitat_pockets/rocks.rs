//! Habitat pockets: the rocky kinds (see `populate_one`).

use super::*;
use solvane_base::flat;

/// 4. TOR: Multi-tier stacked rock crown (`pk.tor_crown_rocks()`: Tier-1
/// broad interlocking base blocks + Tier-2 overhanging tabular capstones
/// rising 3.5–5.0 m above the grassy summit) + stepped flanks of
/// sharp-faceted PBR jointed blocks/slabs, clearing >= 3.2 m around any
/// `den_mouth` and any overlapping camp stage (`watch_post`).
pub(super) fn tor(d: &mut Dress) {
    let Dress {
        camps,
        pk,
        c,
        models,
        hab,
        solid,
        r,
        den_pos,
        ref rl,
        ref mut rng,
        ref mut tile,
        ..
    } = *d;
    let tile: &mut Tile = tile;
    let rng: &mut Rng = rng;
    let camp_blocked = |x: f32, z: f32| camp_clear(camps, x, z, 0.0);
    let lay = tor_rocks(pk, &|x, z| c.drawn_height(x, z), camps, r, den_pos, rng);
    for rock in &lay.rocks {
        place_piece(tile, hab, rl, rock, solid);
    }
    // Place a weathered raptor/roost nest on half of tall tor crowns
    // matching the canonical PerchPoint elevation.
    if pk.seed % 2 == 0 {
        if let Some((np, top_y, nyaw)) = lay.best_cap {
            let nplace = Place::new(np[0], top_y - 0.10, np[1])
                .with_yaw_deg(nyaw)
                .with_scale(0.88);
            place_prop_in_tile(tile, &hab.roost_nest, nplace, None, false);
        }
    }
    // Crevice sprig tufts & low shrubs tucked between the weathered stones.
    for i in 0..10 {
        let a = rng.range([0.0, TAU]);
        let d = r * rng.range([0.35, 0.92]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let yaw = rng.range([0.0, 360.0]);
        let sc = rng.range([0.35, 0.65]);
        if camp_blocked(p[0], p[1]) {
            continue;
        }
        place_model_in_tile(
            tile,
            models,
            rl.sprig,
            pk.seed as u64 + 90 + i as u64,
            Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.05, p[1])
                .with_yaw_deg(yaw)
                .with_scale(sc),
            false,
        );
    }
}

/// The rocks of a tor and the highest capstone (where the nest goes).
pub(super) struct TorRocks {
    pub rocks: Vec<RockPiece>,
    pub best_cap: Option<([f32; 2], f32, f32)>,
}

/// Every rock of a tor (crown and flanks), drawing from `rng` exactly as
/// the dressing does: the one list for drawing and for perches on top.
pub(super) fn tor_rocks(
    pk: &ResolvedHabitatPocket,
    height: &dyn Fn(f32, f32) -> f32,
    camps: Option<&crate::camps::CampGrounds>,
    r: f32,
    den_pos: Option<[f32; 2]>,
    rng: &mut Rng,
) -> TorRocks {
    let camp_blocked_r = |x: f32, z: f32, pad: f32| camp_clear(camps, x, z, pad);
    let near_den = |p: [f32; 2], pad: f32| den_pos.is_some_and(|dp| flat::dist(p, dp) < 3.2 + pad);
    let mut rocks = Vec::new();
    let mut best_cap: Option<([f32; 2], f32, f32)> = None;
    for rock in &pk.tor_crown_rocks() {
        let p = rock.at;
        let stretch = Vec3::from_array(rock.stretch);
        if camp_blocked_r(p[0], p[1], stretch.x * 1.4 + 3.0) || near_den(p, stretch.x * 0.6) {
            continue;
        }
        let crest_y = height(p[0], p[1]);
        rocks.push(RockPiece {
            shape: rock.shape,
            k: pk.seed as u64 + rock.seed_offset,
            at: p,
            ground_y: crest_y + rock.lift_y,
            yaw: rock.yaw_deg,
            pitch: rock.pitch_deg,
            roll: rock.roll_deg,
            stretch,
            sink: rock.sink_frac,
        });
        if rock.capstone {
            let top_y = crest_y + rock.top_offset_y;
            if best_cap.is_none_or(|(_, by, _)| top_y > by) {
                best_cap = Some((p, top_y, rock.yaw_deg));
            }
        }
    }
    // Stepped flanks: 12-18 angular jointed blocks & thick slabs seated
    // deep into the turf slope so zero edges overhang air.
    let rock_n = (12 + (r * 0.55) as usize).clamp(12, 20);
    for i in 0..rock_n {
        let a = i as f32 * 2.399_96 + rng.range([-0.24, 0.24]);
        let tier = (i as f32 / rock_n as f32).sqrt();
        let d = r * (0.34 + 0.56 * tier);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let base_s = (1.0 - tier * 0.35) * rng.range([0.85, 1.55]);
        let shape = if i % 3 == 2 { "slab" } else { "block" };
        let stretch = if shape == "slab" {
            Vec3::new(base_s * 1.12, base_s * 1.18, base_s * 0.96)
        } else {
            Vec3::new(base_s * 1.05, base_s * 0.95, base_s * 0.92)
        };
        let yaw = rng.range([0.0, 360.0]);
        let pitch = rng.range([-6.0, 6.0]);
        let roll = rng.range([-6.0, 6.0]);
        if camp_blocked_r(p[0], p[1], stretch.x * 1.3 + 2.5) || near_den(p, stretch.x * 0.5) {
            continue;
        }
        rocks.push(RockPiece {
            shape,
            k: pk.seed as u64 + 10 + i as u64,
            at: p,
            ground_y: height(p[0], p[1]),
            yaw,
            pitch,
            roll,
            stretch,
            sink: 0.52,
        });
    }
    TorRocks { rocks, best_cap }
}

/// 5. OUTCROP: 3-6 large jointed slabs/blocks leaning inward (16-28 deg)
/// forming a shaded walk-in shelter gap + angular rubble blocks at feet.
pub(super) fn outcrop(d: &mut Dress) {
    let Dress {
        camps,
        pk,
        c,
        models,
        hab,
        solid,
        r,
        den_pos,
        ref rl,
        ref mut rng,
        ref mut tile,
        ..
    } = *d;
    let tile: &mut Tile = tile;
    let rng: &mut Rng = rng;
    for rock in &outcrop_rocks(pk, &|x, z| c.drawn_height(x, z), camps, r, den_pos, rng) {
        place_piece(tile, hab, rl, rock, solid);
    }
    for i in 0..6 {
        let a = rng.range([0.0, TAU]);
        let d = r * rng.range([0.52, 0.96]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        place_model_in_tile(
            tile,
            models,
            rl.sprig,
            pk.seed as u64 + 70 + i as u64,
            Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.05, p[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.3, 0.55])),
            false,
        );
    }
}

/// The leaning slabs of an outcrop and the rubble at their feet, drawing
/// from `rng` exactly as the dressing does.
pub(super) fn outcrop_rocks(
    pk: &ResolvedHabitatPocket,
    height: &dyn Fn(f32, f32) -> f32,
    camps: Option<&crate::camps::CampGrounds>,
    r: f32,
    den_pos: Option<[f32; 2]>,
    rng: &mut Rng,
) -> Vec<RockPiece> {
    let camp_blocked = |x: f32, z: f32| camp_clear(camps, x, z, 0.0);
    let near_den = |p: [f32; 2]| den_pos.is_some_and(|dp| flat::dist(p, dp) < 2.6);
    let mut rocks = Vec::new();
    let main_n = rng.count([3, 6]) as usize;
    let open_arc = 1.15; // leave +Z walk-in shelter mouth open
    for i in 0..main_n {
        let frac = if main_n <= 1 {
            0.5
        } else {
            i as f32 / (main_n - 1) as f32
        };
        let ang = open_arc * 0.5 + frac * (TAU - open_arc);
        let dist = r * rng.range([0.30, 0.46]);
        let p = pk.to_world(dist * ang.sin(), dist * ang.cos());
        let face_in = (pk.yaw_deg + ang.to_degrees() + 180.0).rem_euclid(360.0);
        let lean = rng.range([16.0, 28.0]);
        let sc = rng.range([1.45, 2.35]);
        let shape = if i % 2 == 0 { "block" } else { "slab" };
        let stretch = if shape == "slab" {
            Vec3::new(sc * 1.10, sc * 1.55, sc * 0.85)
        } else {
            Vec3::new(sc * 1.05, sc * 1.25, sc * 0.88)
        };
        let roll = rng.range([-6.0, 6.0]);
        if camp_blocked(p[0], p[1]) || near_den(p) {
            continue;
        }
        rocks.push(RockPiece {
            shape,
            k: pk.seed as u64 + i as u64,
            at: p,
            ground_y: height(p[0], p[1]),
            yaw: face_in,
            pitch: lean,
            roll,
            stretch,
            sink: 0.36,
        });
    }
    // Rubble blocks & sprigs around feet.
    for i in 0..8 {
        let a = rng.range([0.0, TAU]);
        let d = r * rng.range([0.48, 0.92]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let sc = rng.range([0.65, 1.35]);
        let yaw = rng.range([0.0, 360.0]);
        if camp_blocked(p[0], p[1]) || near_den(p) {
            continue;
        }
        rocks.push(RockPiece {
            shape: if i % 2 == 0 { "block" } else { "boulder" },
            k: pk.seed as u64 + 30 + i as u64,
            at: p,
            ground_y: height(p[0], p[1]),
            yaw,
            pitch: 0.0,
            roll: 0.0,
            stretch: Vec3::new(sc, sc * 0.78, sc * 0.95),
            sink: 0.34,
        });
    }
    rocks
}

/// 6. BOULDER_FIELD: Dense, unmistakable field of 40-56 varied angular
/// jointed PBR Block/Slab/Boulder clusters (0.75-2.65 m) + leafy ferns.
pub(super) fn boulder_field(d: &mut Dress) {
    let Dress {
        camps,
        pk,
        c,
        models,
        hab,
        solid,
        r,
        den_pos,
        ref rl,
        ref mut rng,
        ref mut tile,
        ..
    } = *d;
    let tile: &mut Tile = tile;
    let rng: &mut Rng = rng;
    let lay = boulder_field_rocks(
        pk,
        &|x, z| c.drawn_height(x, z),
        camps,
        r,
        den_pos,
        rl.sprig,
        rng,
    );
    for rock in &lay.rocks {
        place_piece(tile, hab, rl, rock, solid);
    }
    for (kind, k, place) in lay.plants {
        place_model_in_tile(tile, models, kind, k, place, false);
    }
}

/// The boulders of a field and the ferns and sprigs between them.
pub(super) struct BoulderField {
    pub rocks: Vec<RockPiece>,
    pub plants: Vec<(&'static str, u64, Place)>,
}

/// Every boulder of a field, drawing from `rng` exactly as the dressing
/// does (the plants between them draw from it too, so they come along).
pub(super) fn boulder_field_rocks(
    pk: &ResolvedHabitatPocket,
    height: &dyn Fn(f32, f32) -> f32,
    camps: Option<&crate::camps::CampGrounds>,
    r: f32,
    den_pos: Option<[f32; 2]>,
    sprig: &'static str,
    rng: &mut Rng,
) -> BoulderField {
    let camp_blocked_r = |x: f32, z: f32, pad: f32| camp_clear(camps, x, z, pad);
    let mut lay = BoulderField {
        rocks: Vec::new(),
        plants: Vec::new(),
    };
    let count = (40 + ((r - 14.0).max(0.0) * 1.15) as usize).clamp(40, 56);
    let hero_n = (count * 2 / 5).max(16);
    for i in 0..count {
        let a = i as f32 * 2.399_96 + rng.range([-0.26, 0.26]);
        let d = if i < hero_n {
            r * rng.range([0.04, 0.66]).sqrt()
        } else {
            r * rng.range([0.12, 0.94]).sqrt()
        };
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let sc = if i < hero_n {
            rng.range([1.65, 2.65])
        } else {
            rng.range([0.78, 1.65])
        };
        let shape = ["block", "slab", "boulder", "block"][i % 4];
        let stretch = match shape {
            "slab" => Vec3::new(sc * 1.15, sc * 1.00, sc * 0.98),
            "block" => Vec3::new(sc * 1.08, sc * 1.08, sc * 0.96),
            _ => Vec3::new(sc, sc * 0.92, sc * 0.96),
        };
        let yaw = rng.range([0.0, 360.0]);
        let pitch = rng.range([-7.0, 7.0]);
        let roll = rng.range([-7.0, 7.0]);
        if camp_blocked_r(p[0], p[1], stretch.x + 2.0)
            || den_pos.is_some_and(|dp| flat::dist(p, dp) < 3.0)
        {
            continue;
        }
        lay.rocks.push(RockPiece {
            shape,
            k: pk.seed as u64 + i as u64,
            at: p,
            ground_y: height(p[0], p[1]),
            yaw,
            pitch,
            roll,
            stretch,
            sink: 0.24,
        });
        if i % 4 == 0 {
            let sp = [p[0] + rng.range([-1.3, 1.3]), p[1] + rng.range([-1.3, 1.3])];
            let kind = if i % 8 == 0 { "fern" } else { sprig };
            let s_sc = if kind == "fern" {
                rng.range([0.75, 1.25])
            } else {
                rng.range([0.32, 0.58])
            };
            let place = Place::new(sp[0], height(sp[0], sp[1]) - 0.06, sp[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(s_sc);
            lay.plants
                .push((kind, pk.seed as u64 + 100 + i as u64, place));
        }
    }
    lay
}

/// 16. CAIRN: Prominent `prop_stone_cairn.glb` (~1.25x taller) +
/// `prop_rag_stake.glb` + `prop_bone_pile.glb` + 5-8 angular base stones.
pub(super) fn cairn(d: &mut Dress) {
    let Dress {
        pk,
        c,
        hab,
        solid,
        r,
        ref rl,
        ref mut rng,
        ref mut tile,
        ..
    } = *d;
    let tile: &mut Tile = tile;
    let rng: &mut Rng = rng;
    let sc = rng.range([1.75, 2.25]);
    let cy = c.drawn_height(pk.at[0], pk.at[1]) - 0.06;
    let cplace = Place::new(pk.at[0], cy, pk.at[1])
        .with_yaw_deg(pk.yaw_deg)
        .with_scale(sc);
    let csolid = solid.then(|| Solid::post(Vec3::new(pk.at[0], cy, pk.at[1]), 0.45 * sc, 1.0 * sc));
    place_prop_in_tile(tile, &hab.stone_cairn, cplace, csolid, solid);

    // Rag-tied marker stake beside the stacked stones.
    let sp = pk.to_world(rng.range([0.95, 1.55]), rng.range([-0.5, 0.5]));
    let sy = c.drawn_height(sp[0], sp[1]) - 0.06;
    let stake_sc = rng.range([1.15, 1.45]);
    let splace = Place::new(sp[0], sy, sp[1])
        .with_yaw_deg(pk.yaw_deg + rng.range([-25.0, 25.0]))
        .with_scale(stake_sc);
    let ssolid = solid.then(|| Solid::post(Vec3::new(sp[0], sy, sp[1]), 0.14, 1.7 * stake_sc));
    place_prop_in_tile(tile, &hab.rag_stake, splace, ssolid, solid);

    // Bleached bones at the foot of the cairn.
    let bp = pk.to_world(rng.range([-1.45, -0.75]), rng.range([0.55, 1.25]));
    let bplace = Place::new(bp[0], c.drawn_height(bp[0], bp[1]) - 0.03, bp[1])
        .with_yaw_deg(rng.range([0.0, 360.0]))
        .with_scale(rng.range([1.05, 1.45]));
    place_prop_in_tile(tile, &hab.bone_pile, bplace, None, false);

    // 5-8 angular textured base stones around the cairn.
    for i in 0..rng.count([5, 8]) as usize {
        let a = rng.range([0.0, TAU]);
        let d = rng.range([1.25, r * 0.78]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let rsc = rng.range([0.48, 0.95]);
        place_rock_in_tile(
            tile,
            hab,
            &rl,
            if i % 2 == 0 { "block" } else { "slab" },
            pk.seed as u64 + 10 + i as u64,
            p[0],
            p[1],
            c.drawn_height(p[0], p[1]),
            rng.range([0.0, 360.0]),
            0.0,
            0.0,
            Vec3::new(rsc, rsc * 0.65, rsc * 0.92),
            0.50,
            false,
        );
    }
}
