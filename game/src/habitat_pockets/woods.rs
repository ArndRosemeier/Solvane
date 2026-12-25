//! Habitat pockets: the wooded kinds (see `populate_one`).

use super::*;
use solvane_base::flat;

/// 1. COPSE: 5-15 clustered biome trees + shrub & fern undergrowth + logs/stump + shelf fungi.
pub(super) fn copse(d: &mut Dress) {
    let Dress {
        camps,
        pk,
        c,
        models,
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
    let camp_blocked = |x: f32, z: f32| camp_clear(camps, x, z, 0.0);
    let tree_n = (5 + ((r - 10.0).max(0.0) * 0.65) as usize).clamp(5, 15);
    for i in 0..tree_n {
        let ring = (i as f32 + rng.f32() * 0.6) / tree_n as f32;
        let a = i as f32 * 2.399_96 + rng.range([-0.3, 0.3]);
        let d = r * (0.12 + 0.72 * ring.sqrt());
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let sc = rng.range([0.78, 1.26]);
        let yaw = rng.range([0.0, 360.0]);
        if camp_blocked(p[0], p[1]) {
            continue;
        }
        let place = Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.12, p[1])
            .with_yaw_deg(yaw)
            .with_scale(sc);
        place_model_in_tile(
            tile,
            models,
            rl.tree,
            pk.seed as u64 + i as u64,
            place,
            solid,
        );
    }
    // Shrub & fern undergrowth ring.
    let shrub_n = (tree_n * 2).clamp(8, 22);
    for i in 0..shrub_n {
        let a = rng.range([0.0, TAU]);
        let d = r * rng.range([0.35, 0.96]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let kind = if i % 3 == 0 { "fern" } else { rl.shrub };
        let sc = if kind == "fern" {
            rng.range([0.75, 1.35])
        } else {
            rng.range([0.65, 1.25])
        };
        let yaw = rng.range([0.0, 360.0]);
        if camp_blocked(p[0], p[1]) {
            continue;
        }
        let place = Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.08, p[1])
            .with_yaw_deg(yaw)
            .with_scale(sc);
        place_model_in_tile(
            tile,
            models,
            kind,
            pk.seed as u64 + 100 + i as u64,
            place,
            false,
        );
    }
    // 1-3 biome logs + 1 stump + occasional shelf fungi on the first log.
    let log_n = rng.count([1, 3]) as usize;
    for i in 0..log_n {
        let a = rng.range([0.0, TAU]);
        let d = r * rng.range([0.2, 0.68]);
        let cx = pk.at[0] + d * a.cos();
        let cz = pk.at[1] + d * a.sin();
        let dir = rng.range([0.0, TAU]);
        let half = rng.range([1.8, 3.0]);
        let thick = rng.range([0.85, 1.15]);
        let has_fungi = i == 0 && rng.chance(0.65);
        let fsc = rng.range([0.85, 1.25]);
        if camp_blocked(cx, cz) {
            continue;
        }
        let pa = [cx - dir.cos() * half, cz - dir.sin() * half];
        let pb = [cx + dir.cos() * half, cz + dir.sin() * half];
        let flank = place_log_between(
            tile,
            c,
            models,
            rl.log,
            pk.seed as u64 + 200 + i as u64,
            pa,
            pb,
            thick,
            false,
        );
        if let Some(flank) = flank.filter(|_| has_fungi) {
            let fp = flank.with_scale(fsc);
            place_prop_in_tile(tile, &hab.shelf_fungi, fp, None, false);
        }
    }
    let sa = rng.range([0.0, TAU]);
    let sd = r * rng.range([0.25, 0.7]);
    let sp = [pk.at[0] + sd * sa.cos(), pk.at[1] + sd * sa.sin()];
    let syaw = rng.range([0.0, 360.0]);
    let ssc = rng.range([0.9, 1.35]);
    if !camp_blocked(sp[0], sp[1]) {
        place_model_in_tile(
            tile,
            models,
            rl.stump,
            pk.seed as u64 + 250,
            Place::new(sp[0], c.drawn_height(sp[0], sp[1]) - 0.08, sp[1])
                .with_yaw_deg(syaw)
                .with_scale(ssc),
            solid,
        );
    }
}

/// 2. THICKET: Taller, denser double-staggered 2-3 m wall of hedge_wild +
/// tall shrubs with 1-2 walkable entry gaps around a trodden inner hollow.
pub(super) fn thicket(d: &mut Dress) {
    let Dress {
        camps,
        pk,
        c,
        models,
        solid,
        r,
        ref rl,
        ref mut rng,
        ref mut tile,
        ..
    } = *d;
    let tile: &mut Tile = tile;
    let rng: &mut Rng = rng;
    let camp_blocked = |x: f32, z: f32| camp_clear(camps, x, z, 0.0);
    let gaps = if rng.chance(0.55) { 2 } else { 1 };
    // seam-ok: an angle round the pocket, from +X towards +Z, not a heading.
    let gap0 = pk.yaw_deg.to_radians();
    let gap1 = gap0 + rng.range([2.2, 3.6]);
    let in_gap = |a: f32| {
        let da0 = engine::angle::wrap_rad(a - gap0).abs();
        let da1 = engine::angle::wrap_rad(a - gap1).abs();
        da0 < 0.44 || (gaps == 2 && da1 < 0.40)
    };
    // Dense double-staggered enclosure of wild hedges & tall 2-3 m shrubs.
    let ring_n = ((r * 2.1) as usize).clamp(16, 34);
    for i in 0..ring_n {
        let a = (i as f32 + rng.range([-0.22, 0.22])) / ring_n as f32 * TAU;
        if in_gap(a) {
            continue;
        }
        let band = if i % 2 == 0 {
            rng.range([0.56, 0.78])
        } else {
            rng.range([0.76, 0.98])
        };
        let d = r * band;
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        if camp_blocked(p[0], p[1]) {
            continue;
        }
        if i % 2 == 0 {
            let tang = a.to_degrees() + 90.0;
            let h_sc = rng.range([1.25, 1.85]);
            let place = Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.14, p[1])
                .with_yaw_deg(tang)
                .with_stretch(Vec3::new(0.88, h_sc, 1.08));
            place_model_in_tile(
                tile,
                models,
                "hedge_wild",
                pk.seed as u64 + i as u64,
                place,
                solid,
            );
        } else {
            let sx = rng.range([1.35, 1.95]);
            let sy = rng.range([1.65, 2.55]);
            let place = Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.12, p[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_stretch(Vec3::new(sx, sy, sx));
            place_model_in_tile(
                tile,
                models,
                rl.shrub,
                pk.seed as u64 + i as u64,
                place,
                false,
            );
        }
    }
    // Inner & outer fern/sprig skirt.
    for i in 0..18 {
        let a = rng.range([0.0, TAU]);
        let d = r * rng.range([0.42, 1.12]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let kind = if i % 2 == 0 { "fern" } else { rl.sprig };
        let sc = if kind == "fern" {
            rng.range([0.85, 1.35])
        } else {
            rng.range([0.38, 0.72])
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

/// 3. HEDGE_ISLAND: Lone gnarled oak (hawthorn scale 0.62-0.82) ringed by
/// hedge_bloom / hedge_wild arc + shrubs.
pub(super) fn hedge_island(d: &mut Dress) {
    let Dress {
        camps,
        pk,
        c,
        models,
        solid,
        r,
        ref rl,
        ref mut rng,
        ref mut tile,
        ..
    } = *d;
    let tile: &mut Tile = tile;
    let rng: &mut Rng = rng;
    let camp_blocked = |x: f32, z: f32| camp_clear(camps, x, z, 0.0);
    let tree_sc = rng.range([0.62, 0.82]);
    let center = pk.to_world(rng.range([-0.8, 0.8]), rng.range([-0.8, 0.8]));
    if !camp_blocked(center[0], center[1]) {
        place_model_in_tile(
            tile,
            models,
            "oak",
            pk.seed as u64,
            Place::new(
                center[0],
                c.drawn_height(center[0], center[1]) - 0.10,
                center[1],
            )
            .with_yaw_deg(pk.yaw_deg)
            .with_scale(tree_sc),
            solid,
        );
    }
    // 4-6 flowering/wild hedge arcs curving around the hawthorn.
    let segs = rng.count([4, 6]) as usize;
    let span = rng.range([3.4, 4.9]);
    // seam-ok: an angle round the pocket, from +X towards +Z, not a heading.
    let start = pk.yaw_deg.to_radians();
    for i in 0..segs {
        let a = start + (i as f32 / segs as f32) * span;
        let d = r * rng.range([0.52, 0.78]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let kind = if i % 2 == 0 {
            "hedge_bloom"
        } else {
            "hedge_wild"
        };
        let hsc = rng.range([1.05, 1.45]);
        if camp_blocked(p[0], p[1]) {
            continue;
        }
        place_model_in_tile(
            tile,
            models,
            kind,
            pk.seed as u64 + 10 + i as u64,
            Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.10, p[1])
                .with_yaw_deg(a.to_degrees() + 90.0)
                .with_stretch(Vec3::new(0.82, hsc, 0.96)),
            solid,
        );
    }
    for i in 0..9 {
        let a = rng.range([0.0, TAU]);
        let d = r * rng.range([0.35, 0.92]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        place_model_in_tile(
            tile,
            models,
            rl.shrub,
            pk.seed as u64 + 40 + i as u64,
            Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.08, p[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.85, 1.4])),
            false,
        );
    }
}

/// 12. FALLEN_GIANT: Colossal 2 m-diameter mossy `prop_fallen_giant_trunk.glb`
/// (bark + moss + split heartwood) + multi-material `prop_root_plate.glb`
/// (4 PBR materials: soil, bark, stone, wood — ZERO flat brown tint!) at
/// 3.6–4.5 m height overlooking the 1.15 m torn-up root crater pit + mossy
/// crater stones + spider funnel web & cocoon in shaded root alcoves +
/// shelf fungi & ferns.
pub(super) fn fallen_giant(d: &mut Dress) {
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
    let half = pk.fallen_trunk_half();
    let z0 = -half;
    let z3 = half;
    let pa_xz = pk.to_world(0.0, z0 + 0.45);
    let pb_xz = pk.to_world(0.0, z3);
    let ya = c.drawn_height(pa_xz[0], pa_xz[1]);
    let yb = c.drawn_height(pb_xz[0], pb_xz[1]);
    let mid_xz = [(pa_xz[0] + pb_xz[0]) * 0.5, (pa_xz[1] + pb_xz[1]) * 0.5];
    let d = Vec3::new(pb_xz[0] - pa_xz[0], yb - ya, pb_xz[1] - pa_xz[1]);
    let len = d.length().max(10.0);
    let horiz = d.x.hypot(d.z).max(1e-3);
    // `prop_fallen_giant_trunk.glb` spans 10.26 m along local +X, height 2.49 m, min.y = 0.
    let trunk_yaw = flat::yaw_along_x(d);
    let trunk_roll = d.y.atan2(horiz).to_degrees().clamp(-14.0, 14.0);
    let sx = (len / 10.26).clamp(1.12, 1.85);
    let syz = rng.range([0.96, 1.18]);
    let ymid = ((ya + yb) * 0.5).min(c.drawn_height(mid_xz[0], mid_xz[1])) - 0.14;
    let trunk_place = Place::new(mid_xz[0], ymid, mid_xz[1])
        .with_yaw_deg(trunk_yaw)
        .with_roll_deg(trunk_roll)
        .with_stretch(Vec3::new(sx, syz, syz));
    let trunk_solid = solid.then(|| {
        Solid::cuboid(
            Vec3::new(mid_xz[0], ymid + 1.05 * syz, mid_xz[1]),
            Vec3::new(len * 0.47, 1.05 * syz, 1.10 * syz),
            trunk_yaw,
        )
    });
    place_prop_in_tile(
        tile,
        &hab.fallen_giant_trunk,
        trunk_place,
        trunk_solid,
        solid,
    );

    // 1-2 sturdy forked crown boughs at the far crown end using scaled trunk segments.
    let stub_n = rng.count([1, 2]) as usize;
    for i in 0..stub_n {
        let lz = half * rng.range([0.46, 0.78]);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let base_w = pk.to_world(side * 0.55, lz);
        let limb_len = rng.range([3.2, 4.8]);
        let tip_w = pk.to_world(
            side * limb_len * rng.range([0.62, 0.88]),
            lz + limb_len * rng.range([0.42, 0.72]),
        );
        let l_mid = [(base_w[0] + tip_w[0]) * 0.5, (base_w[1] + tip_w[1]) * 0.5];
        let ld = Vec3::new(
            tip_w[0] - base_w[0],
            c.drawn_height(tip_w[0], tip_w[1]) - c.drawn_height(base_w[0], base_w[1]),
            tip_w[1] - base_w[1],
        );
        let l_len = ld.length().max(2.0);
        let l_yaw = flat::yaw_along_x(ld);
        let l_roll =
            ld.y.atan2(ld.x.hypot(ld.z).max(1e-3))
                .to_degrees()
                .clamp(-14.0, 14.0);
        let bsc = rng.range([0.32, 0.44]);
        let bplace = Place::new(
            l_mid[0],
            c.drawn_height(l_mid[0], l_mid[1]) - 0.08,
            l_mid[1],
        )
        .with_yaw_deg(l_yaw)
        .with_roll_deg(l_roll)
        .with_stretch(Vec3::new(l_len / 10.26, bsc, bsc));
        place_prop_in_tile(tile, &hab.fallen_giant_trunk, bplace, None, false);
    }

    // Dramatic multi-material `prop_root_plate.glb` (3.35 m tall at scale 1.0 ->
    // 3.9-4.5 m tall at scale 1.16-1.35) showing soil, bark, stones, and heartwood!
    let butt = pk.to_world(0.0, z0);
    let rp_sc = rng.range([1.16, 1.35]);
    let rp_y = c.drawn_height(butt[0], butt[1]) - 0.16;
    let rp_place = Place::new(butt[0], rp_y, butt[1])
        .with_yaw_deg(pk.yaw_deg)
        .with_pitch_deg(-8.0)
        .with_scale(rp_sc);
    let rp_solid = solid.then(|| {
        Solid::cuboid(
            Vec3::new(butt[0], rp_y + 1.65 * rp_sc, butt[1]),
            Vec3::new(1.65 * rp_sc, 1.65 * rp_sc, 1.05 * rp_sc),
            pk.yaw_deg,
        )
    });
    place_prop_in_tile(tile, &hab.root_plate, rp_place, rp_solid, solid);

    // Exposed mossy boulders & stones tumbled inside and around the root crater pit.
    for (k, (ox, oz, s_mul)) in [
        (-1.55f32, -0.35f32, 0.85f32),
        (1.55, -0.25, 0.80),
        (-0.65, -1.65, 0.72),
        (0.75, -1.55, 0.68),
    ]
    .into_iter()
    .enumerate()
    {
        let sp = pk.to_world(ox, z0 + oz);
        let lod = hab.mossy_boulder[(pk.seed as usize + k) % hab.mossy_boulder.len()];
        let sc = rng.range([0.55, 0.85]) * s_mul;
        let gh = c.drawn_height(sp[0], sp[1]);
        let place = Place::new(sp[0], gh - sc * 0.30, sp[1])
            .with_yaw_deg(rng.range([0.0, 360.0]))
            .with_stretch(Vec3::new(sc * 1.15, sc * 0.78, sc));
        place_if_in_tile(tile, lod, place, None, false);
    }

    // Spider funnel web & silk cocoon tucked under the shaded root-plate
    // hollow when occupied / web-prone (`pk.den || pk.seed % 2 == 0`).
    if pk.den || pk.seed % 2 == 0 {
        let web_side = if (pk.seed >> 2) & 1 == 0 { -1.0 } else { 1.0 };
        let wp = pk.to_world(web_side * 1.35, z0 - 0.55);
        let wy = c.drawn_height(wp[0], wp[1]) - 0.04;
        let wplace = Place::new(wp[0], wy, wp[1])
            .with_yaw_deg(pk.yaw_deg + 180.0 + web_side * 28.0)
            .with_scale(rng.range([0.85, 1.15]));
        place_prop_in_tile(tile, &hab.spider_web_funnel, wplace, None, false);

        let cp = pk.to_world(web_side * 0.85, z0 - 1.05);
        let cplace = Place::new(cp[0], c.drawn_height(cp[0], cp[1]) - 0.02, cp[1])
            .with_yaw_deg(rng.range([0.0, 360.0]))
            .with_scale(rng.range([0.75, 1.05]));
        place_prop_in_tile(tile, &hab.spider_cocoon, cplace, None, false);
    }

    // Realistically scaled shelf fungi brackets clinging along the lower bark flank.
    let trunk = trunk_place.to_matrix();
    for i in 0..rng.count([4, 6]) as usize {
        let x = rng.range([-3.0, 3.0]);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let on_bark = Vec3::new(x, rng.range([0.42, 0.95]), side * trunk_flank(x, side));
        let at = trunk.transform_point3(on_bark);
        let place = Place::new(at.x, at.y, at.z)
            .with_yaw_deg(trunk_yaw + if side > 0.0 { 0.0 } else { 180.0 })
            .with_scale(rng.range([0.55, 0.85]));
        place_prop_in_tile(tile, &hab.shelf_fungi, place, None, false);
    }

    trunk_ferns(pk, c, models, tile, rng, half);
}

/// How far the bark of `prop_fallen_giant_trunk.glb` lies from its middle
/// line on that `side` (+1 or -1, its own Z), `x` metres along it from the
/// middle and between knee and waist height: a crooked trunk, measured on
/// the model.
fn trunk_flank(x: f32, side: f32) -> f32 {
    const FRONT: [f32; 7] = [1.0, 0.8, 0.82, 0.93, 1.0, 1.05, 1.07];
    const BACK: [f32; 7] = [1.12, 1.14, 1.11, 1.02, 0.92, 0.8, 0.78];
    let bark = if side > 0.0 { FRONT } else { BACK };
    let at = (x + 3.0).clamp(0.0, 5.99);
    let k = at as usize;
    bark[k] + (bark[k + 1] - bark[k]) * at.fract()
}

/// Sparse low ferns tucked along the fallen giant's trunk base and root pit rim.
fn trunk_ferns(
    pk: &ResolvedHabitatPocket,
    c: &Continent,
    models: &Models,
    tile: &mut Tile,
    rng: &mut Rng,
    half: f32,
) {
    for i in 0..9 {
        let lz = rng.range([-half - 2.4, half * 0.85]);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let lx = side * rng.range([1.75, 3.2]);
        let p = pk.to_world(lx, lz);
        place_model_in_tile(
            tile,
            models,
            "fern",
            pk.seed as u64 + 40 + i as u64,
            Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.06, p[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.65, 1.05])),
            false,
        );
    }
}

/// 13. GLADE: Lush sunlit open wildflower clearing inside woods (wild trees
/// cleared), dense clumped drifts of `plant_meadow_wildflowers.glb`, 4–6
/// young slender saplings along the sunny margin, 3–4 weathered stumps,
/// 2 prominent mossy fallen logs with shelf fungi & ferns, and volumetric
/// `LocalFog::haze` sunbeams managed by [`GladeFogFollow`].
pub(super) fn glade(d: &mut Dress) {
    let Dress {
        camps,
        pk,
        c,
        models,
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
    let camp_blocked = |x: f32, z: f32| camp_clear(camps, x, z, 0.0);
    let stump_n = rng.count([3, 4]) as usize;
    for i in 0..stump_n {
        let a =
            pk.yaw_deg.to_radians() + i as f32 * (TAU / stump_n as f32) + rng.range([-0.35, 0.35]);
        let d = r * rng.range([0.34, 0.64]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        place_model_in_tile(
            tile,
            models,
            rl.stump,
            pk.seed as u64 + i as u64,
            Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.08, p[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([1.28, 1.68])),
            solid,
        );
    }
    // 2 prominent mossy fallen logs with shelf fungi brackets & ferns.
    for i in 0..2 {
        let la = pk.yaw_deg.to_radians() + i as f32 * 2.4 + rng.range([-0.35, 0.35]);
        let lc = [
            pk.at[0] + r * rng.range([0.36, 0.62]) * la.cos(),
            pk.at[1] + r * rng.range([0.36, 0.62]) * la.sin(),
        ];
        let tang = la + PI * 0.5 + rng.range([-0.25, 0.25]);
        let half_l = rng.range([2.8, 3.8]);
        let flank = place_log_between(
            tile,
            c,
            models,
            "mossy_oak_log",
            pk.seed as u64 + 20 + i as u64,
            [lc[0] - tang.cos() * half_l, lc[1] - tang.sin() * half_l],
            [lc[0] + tang.cos() * half_l, lc[1] + tang.sin() * half_l],
            rng.range([1.25, 1.60]),
            false,
        );
        let size = rng.range([0.80, 1.15]);
        if let Some(flank) = flank {
            place_prop_in_tile(tile, &hab.shelf_fungi, flank.with_scale(size), None, false);
        }
        for f in 0..3 {
            let off = (f as f32 - 1.0) * 1.45;
            let fx = lc[0] + tang.cos() * off + (-tang.sin()) * rng.range([0.65, 1.25]);
            let fz = lc[1] + tang.sin() * off + tang.cos() * rng.range([0.65, 1.25]);
            place_model_in_tile(
                tile,
                models,
                "fern",
                pk.seed as u64 + 26 + (i * 4 + f) as u64,
                Place::new(fx, c.drawn_height(fx, fz) - 0.06, fz)
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(rng.range([0.85, 1.30])),
                false,
            );
        }
    }
    // Dense sunlit drifts of `plant_meadow_wildflowers.glb` (buttercups,
    // daisies, and lupines — the glade's signature sunlit color!).
    let drift_n = rng.count([5, 7]) as usize;
    for d_idx in 0..drift_n {
        let da = pk.yaw_deg.to_radians()
            + d_idx as f32 * (TAU / drift_n as f32)
            + rng.range([-0.32, 0.32]);
        let dd = r * rng.range([0.10, 0.64]);
        let dcx = pk.at[0] + dd * da.cos();
        let dcz = pk.at[1] + dd * da.sin();
        let clumps = rng.count([5, 7]) as usize;
        for _ in 0..clumps {
            let ca = rng.range([0.0, TAU]);
            let cr = rng.range([0.2, 2.8]);
            let fx = dcx + cr * ca.cos();
            let fz = dcz + cr * ca.sin();
            if camp_blocked(fx, fz) {
                continue;
            }
            let fplace = Place::new(fx, c.drawn_height(fx, fz) - 0.04, fz)
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.88, 1.48]));
            place_prop_in_tile(tile, &hab.meadow_wildflowers, fplace, None, false);
        }
    }
    // 4-6 young slender saplings regenerating inside the sunny clearing margin.
    let sapling_n = rng.count([4, 6]) as usize;
    for i in 0..sapling_n {
        let a = pk.yaw_deg.to_radians()
            + (i as f32 + 0.35) * (TAU / sapling_n as f32)
            + rng.range([-0.28, 0.28]);
        let d = r * rng.range([0.58, 0.86]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        if camp_blocked(p[0], p[1]) {
            continue;
        }
        let sc = rng.range([0.32, 0.48]);
        place_model_in_tile(
            tile,
            models,
            rl.tree,
            pk.seed as u64 + 140 + i as u64,
            Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.08, p[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(sc),
            false,
        );
    }
    // Compact leafy foliage-card hedge_wild bushes & lush ferns tucked strictly
    // around the clearing perimeter (zero legacy smooth green sphere blobs!).
    let edge_n = ((r * 0.85) as usize).clamp(12, 22);
    for i in 0..edge_n {
        let a = (i as f32 + rng.range([-0.3, 0.3])) / edge_n as f32 * TAU;
        let d = r * rng.range([0.76, 1.00]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        if i % 3 == 0 {
            let sx = rng.range([0.45, 0.72]);
            let sy = rng.range([0.55, 0.88]);
            place_model_in_tile(
                tile,
                models,
                "hedge_wild",
                pk.seed as u64 + 60 + i as u64,
                Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.08, p[1])
                    .with_yaw_deg(rng.range([0.0, 360.0]))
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
                    .with_yaw_deg(rng.range([0.0, 360.0]))
                    .with_scale(rng.range([0.85, 1.35])),
                false,
            );
        }
    }
}

/// 17. ACACIA_ISLAND: 5-8 unmistakable tall flat-crowned steppe acacias
/// clustered tightly for shade + prominent `prop_termite_mound.glb` on a
/// bare red-dust patch + textured sandstone boulders & sparse rust shrubs.
pub(super) fn acacia_island(d: &mut Dress) {
    let Dress {
        camps,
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
    let camp_blocked = |x: f32, z: f32| camp_clear(camps, x, z, 0.0);
    // Prominent termite mound at local (0.0, 2.2) clearly visible in front
    // of the shaded canopy cluster (trees keep >= 2.8 m clear of it).
    let tp = pk.to_world(0.0, 2.2);
    let ty = c.drawn_height(tp[0], tp[1]) - 0.08;
    let tsc = rng.range([1.25, 1.55]);
    let tplace = Place::new(tp[0], ty, tp[1])
        .with_yaw_deg(rng.range([0.0, 360.0]))
        .with_scale(tsc);
    let tsolid = solid.then(|| Solid::post(Vec3::new(tp[0], ty, tp[1]), 0.85 * tsc, 2.0 * tsc));
    place_prop_in_tile(tile, &hab.termite_mound, tplace, tsolid, solid);

    let tree_n = (5 + ((r - 14.0).max(0.0) * 0.25) as usize).clamp(5, 8);
    for i in 0..tree_n {
        let a = i as f32 * 2.399_96 + rng.range([-0.28, 0.28]);
        let d = r * (0.14 + 0.42 * ((i as f32 + 0.5) / tree_n as f32).sqrt());
        let mut p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        // Keep trunks clear of the termite mound so it reads clearly in foreground.
        let tdx = p[0] - tp[0];
        let tdz = p[1] - tp[1];
        let td = tdx.hypot(tdz);
        if td < 2.8 {
            let push = 2.8 - td;
            let (nx, nz) = if td > 0.1 {
                (tdx / td, tdz / td)
            } else {
                (a.cos(), a.sin())
            };
            p = [p[0] + nx * push, p[1] + nz * push];
        }
        let yaw = rng.range([0.0, 360.0]);
        let sc = rng.range([1.05, 1.48]);
        if camp_blocked(p[0], p[1]) {
            continue;
        }
        place_model_in_tile(
            tile,
            models,
            "acacia",
            pk.seed as u64 + i as u64,
            Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.12, p[1])
                .with_yaw_deg(yaw)
                .with_scale(sc),
            solid,
        );
    }

    // 2-3 rust/dry shrubs + 2-4 low textured red sandstone boulders.
    for i in 0..rng.count([2, 3]) as usize {
        let a = rng.range([0.0, TAU]);
        let d = r * rng.range([0.38, 0.82]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        if flat::dist(p, tp) < 3.2 {
            continue;
        }
        let kind = if i % 2 == 0 {
            "rust_shrub"
        } else {
            "dry_shrub"
        };
        place_model_in_tile(
            tile,
            models,
            kind,
            pk.seed as u64 + 30 + i as u64,
            Place::new(p[0], c.drawn_height(p[0], p[1]) - 0.08, p[1])
                .with_yaw_deg(rng.range([0.0, 360.0]))
                .with_scale(rng.range([0.75, 1.25])),
            false,
        );
    }
    for i in 0..rng.count([2, 4]) as usize {
        let a = rng.range([0.0, TAU]);
        let d = r * rng.range([0.32, 0.85]);
        let p = [pk.at[0] + d * a.cos(), pk.at[1] + d * a.sin()];
        let bsc = rng.range([0.65, 1.25]);
        let lod = hab.sandstone_boulder[(pk.seed as usize + i) % hab.sandstone_boulder.len()];
        let gh = c.drawn_height(p[0], p[1]);
        let place = Place::new(p[0], gh - 0.34 * bsc, p[1])
            .with_yaw_deg(rng.range([0.0, 360.0]))
            .with_stretch(Vec3::new(bsc * 1.1, bsc * 0.65, bsc));
        let s = solid.then(|| Solid::post(Vec3::new(p[0], gh, p[1]), bsc * 0.72, bsc * 0.55));
        place_if_in_tile(tile, lod, place, s, solid);
    }
}
