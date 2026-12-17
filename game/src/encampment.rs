//! Camps that are villages of the map (`camps.rs`' larger stages): a
//! caravan stop of the steppe (Nomad Caravan Oasis), a fortified
//! watch-camp round a great tree (Hanging-Tree Crossroads) and a drowned
//! village in the flood (Vane's Crossing).
//!
//! Its own props are AssetGenerator's `prop_orc_yurt`, `prop_hide_rug`,
//! `prop_pelt`, `prop_firewood_heap`, `prop_cook_spit` and `prop_caravan_cart`
//! (game/assets/props/camps).
//!
//! A caravan straddles its road. The road stays open (`ROAD_M` either side
//! of the camp's line); hide yurts stand in a ring round a cook fire on one
//! side, carts, goods and the beasts' gear on the other, braziers and war
//! banners at the ring's mouth. Local frame: +Z along the road (the camp's
//! yaw), +X towards the carts.

use super::{camp_world, CampFire, CampPlan, CampProp};
use engine::prelude::*;
use engine::settlement::camp::{CampSolid, CampSpot, CampSpotKind};

/// Half the open lane the road keeps through the camp (m).
pub const ROAD_M: f32 = 4.5;
/// The yurt ring's fire, across the road from the carts (local x, m).
const RING_X: f32 = -19.0;
/// How far the yurts stand from the fire (m).
const RING_R: f32 = 10.0;
/// A yurt's footprint radius (m; `prop_orc_yurt`, wall 2.4 m, eaves 2.6 m).
const YURT_M: f64 = 2.6;
/// Where round the fire the yurts stand (degrees, 0 along +Z, 90 faces
/// the road): the ring is open towards the road.
const YURT_TURNS: [f32; 5] = [30.0, 330.0, 270.0, 210.0, 150.0];
/// Small hide tents between the yurts.
const TENT_TURNS: [f32; 2] = [0.0, 240.0];
/// Hide tents: tanned leather, not canvas (sRGB).
const HIDE: [u8; 3] = [132, 96, 64];
/// Iron Tusk war banners.
const WAR_RED: [u8; 3] = [158, 58, 38];

/// The plan of a caravan stop at `at`, its road along `yaw` (degrees).
pub fn caravan(at: [f32; 2], yaw: f32, seed: u32, h_at: &dyn Fn(f32, f32) -> f32) -> CampPlan {
    let mut props = Vec::new();
    let mut solids = Vec::new();
    let mut spots = Vec::new();
    let mut trodden = Vec::new();
    let mut fires = Vec::new();
    // A jitter of a few degrees per piece, the same for the same seed.
    let mut n = seed;
    let mut jitter = |span: f32| {
        n = engine::rng::lowbias32(n.wrapping_add(0x9e37_79b9));
        (n as f32 / u32::MAX as f32 - 0.5) * span
    };
    let world = |lx: f32, lz: f32| camp_world(at, yaw, lx, lz);
    let put = |props: &mut Vec<CampProp>,
               key: &'static str,
               lx: f32,
               lz: f32,
               turn: f32,
               place: &dyn Fn(Place) -> Place| {
        let (x, z) = world(lx, lz);
        props.push(CampProp {
            key,
            place: place(
                Place::new(x, h_at(x, z) - 0.04, z).with_yaw_deg((yaw + turn).rem_euclid(360.0)),
            ),
        });
        (x, z)
    };
    let solid = |solids: &mut Vec<CampSolid>, (x, z): (f32, f32), radius: f64, height: f64| {
        solids.push(CampSolid {
            foot: [x as f64, h_at(x, z) as f64, z as f64],
            radius,
            height,
        });
    };
    let spot = |spots: &mut Vec<CampSpot>, kind, lx: f32, lz: f32, turn: f32| {
        let (x, z) = world(lx, lz);
        spots.push(CampSpot {
            kind,
            x: x as f64,
            z: z as f64,
            y: h_at(x, z) as f64,
            yaw: (yaw + turn).to_radians() as f64,
        });
    };

    // The cook fire in the middle of the ring: the spit's own stone pit, logs
    // to sit on beside it.
    let fire = put(&mut props, "cook_spit", RING_X, 0.0, 90.0, &|p| p);
    solid(&mut solids, fire, 1.2, 1.6);
    fires.push(CampFire {
        pos: Vec3::new(fire.0, h_at(fire.0, fire.1) + 0.2, fire.1),
        flames: true,
        flame_scale: 0.55,
        smoke_scale: 0.6,
        intensity: 8.0,
        range: 14.0,
    });
    trodden.push([fire.0 as f64, fire.1 as f64, (RING_R + 2.5) as f64]);
    for (lz, turn) in [(-2.6, 90.0), (2.7, 84.0)] {
        let log = put(
            &mut props,
            "__log",
            RING_X - 0.4,
            lz,
            turn + jitter(14.0),
            &|p| p.with_stretch(Vec3::new(0.6, 0.75, 0.75)),
        );
        solid(&mut solids, log, 0.6, 0.5);
    }
    spot(&mut spots, CampSpotKind::Sit, RING_X - 0.5, -1.7, 0.0);
    spot(&mut spots, CampSpotKind::Sit, RING_X - 0.5, 1.8, 180.0);
    spot(&mut spots, CampSpotKind::Cook, RING_X + 1.5, 0.0, 270.0);

    // Hide yurts round the fire, each door to it (two sleep at every
    // other door), and small hide tents between them.
    for (i, a) in YURT_TURNS.into_iter().enumerate() {
        let a = a + jitter(8.0);
        let (s, c) = a.to_radians().sin_cos();
        let (lx, lz) = (RING_X + s * RING_R, c * RING_R);
        let yurt = put(&mut props, "orc_yurt", lx, lz, a + 180.0, &|p| p);
        solid(&mut solids, yurt, YURT_M, 3.1);
        if i % 2 == 0 {
            let r = RING_R - YURT_M as f32 - 1.0;
            spot(&mut spots, CampSpotKind::Sleep, RING_X + s * r, c * r, a);
        }
    }
    for a in TENT_TURNS {
        let a = a + jitter(10.0);
        let (s, c) = a.to_radians().sin_cos();
        let r = RING_R - 1.5;
        let tent = put(
            &mut props,
            "tent_canvas",
            RING_X + s * r,
            c * r,
            a + 180.0,
            &|p| p.with_scale(1.25).with_tint(rgb(HIDE[0], HIDE[1], HIDE[2])),
        );
        solid(&mut solids, tent, 1.6, 1.9);
    }

    // Round the fire: rugs to sit on, pelts drying on frames, firewood.
    for (a, d) in [(205.0f32, 4.2f32), (320.0, 4.4), (95.0, 4.0)] {
        let (s, c) = (a + jitter(12.0)).to_radians().sin_cos();
        let turn = a + 90.0 + jitter(20.0);
        put(&mut props, "hide_rug", RING_X + s * d, c * d, turn, &|p| {
            p.with_scale(0.95)
        });
    }
    for (a, d) in [(60.0f32, 5.6f32), (120.0, 5.5), (185.0, 5.8)] {
        let (s, c) = (a + jitter(15.0)).to_radians().sin_cos();
        // Long side to the fire, so the frame stays between the yurts.
        let frame = put(
            &mut props,
            "pelt",
            RING_X + s * d,
            c * d,
            a + jitter(10.0),
            &|p| p,
        );
        solid(&mut solids, frame, 0.9, 0.8);
    }
    let wood = {
        let (s, c) = 280.0f32.to_radians().sin_cos();
        put(
            &mut props,
            "firewood_heap",
            RING_X + s * 5.4,
            c * 5.4,
            10.0,
            &|p| p,
        )
    };
    solid(&mut solids, wood, 1.1, 0.9);

    // The ring's mouth: braziers and war banners facing the road.
    for side in [-1.0f32, 1.0] {
        let b = put(
            &mut props,
            "gnoll_brazier",
            -ROAD_M - 1.5,
            side * 6.5,
            90.0,
            &|p| p,
        );
        solid(&mut solids, b, 0.55, 1.25);
        fires.push(CampFire {
            pos: Vec3::new(b.0, h_at(b.0, b.1) + 1.12, b.1),
            flames: true,
            flame_scale: 0.32,
            smoke_scale: 0.3,
            intensity: 5.5,
            range: 10.0,
        });
        let f = put(
            &mut props,
            "camp_banner",
            -ROAD_M - 2.6,
            side * 4.2,
            90.0 + side * 8.0,
            &|p| {
                p.with_scale(1.2)
                    .with_tint(rgb(WAR_RED[0], WAR_RED[1], WAR_RED[2]))
            },
        );
        solid(&mut solids, f, 0.35, 2.8);
        spot(
            &mut spots,
            CampSpotKind::Guard,
            -ROAD_M - 1.0,
            side * 3.0,
            90.0,
        );
    }

    // Across the road: three carts parked along it, goods heaped between.
    for (lz, turn) in [(-9.0, 4.0), (0.5, -6.0), (9.5, 180.0)] {
        let cart = put(
            &mut props,
            "caravan_cart",
            ROAD_M + 4.5,
            lz,
            turn + jitter(10.0),
            &|p| p,
        );
        solid(&mut solids, cart, 1.6, 1.8);
    }
    for (key, lx, lz, scale) in [
        ("crate_prop", 8.0, -4.4, 1.05),
        ("crate_prop", 8.6, -3.4, 0.95),
        ("barrel", 7.4, -3.6, 1.0),
        ("barrel", 8.2, 5.2, 1.05),
        ("crate_prop", 7.6, 4.3, 1.1),
        ("barrel", 12.2, 1.6, 0.95),
        ("crate_prop", 12.6, -1.0, 1.0),
    ] {
        let p = put(&mut props, key, lx, lz, jitter(60.0), &move |p| {
            p.with_scale(scale)
        });
        solid(&mut solids, p, 0.6, 0.95);
    }
    trodden.push({
        let (x, z) = world(ROAD_M + 6.0, 0.0);
        [x as f64, z as f64, 9.0]
    });
    spot(&mut spots, CampSpotKind::Stand, ROAD_M + 2.0, -4.0, 270.0);
    spot(&mut spots, CampSpotKind::Stand, ROAD_M + 2.2, 5.0, 250.0);
    spot(&mut spots, CampSpotKind::Chant, RING_X - 4.0, -2.2, 60.0);

    // What a camp leaves about: gnawed bones by the ring, rag-hung stakes
    // at its edge, a cairn where the road comes in.
    for (lx, lz) in [(RING_X + 3.6, -4.8), (RING_X - 4.4, 5.0)] {
        put(&mut props, "bone_pile", lx, lz, jitter(180.0), &|p| {
            p.with_scale(0.9)
        });
    }
    for (lx, lz) in [
        (RING_X - RING_R - 4.5, -6.0),
        (RING_X - RING_R - 4.0, 7.0),
        (RING_X + 2.0, -RING_R - 4.0),
    ] {
        let s = put(&mut props, "rag_stake", lx, lz, jitter(120.0), &|p| p);
        solid(&mut solids, s, 0.3, 2.0);
    }
    let cairn = put(
        &mut props,
        "stone_cairn",
        ROAD_M + 2.5,
        -17.0,
        jitter(90.0),
        &|p| p.with_scale(0.8),
    );
    solid(&mut solids, cairn, 0.9, 1.2);

    // Lookouts at both ends of the camp, watching the road.
    spot(&mut spots, CampSpotKind::Guard, ROAD_M + 1.0, 15.0, 0.0);
    spot(&mut spots, CampSpotKind::Guard, -ROAD_M - 1.0, -15.0, 180.0);

    let reach = RING_R - RING_X + 4.0;
    CampPlan {
        centre: [at[0] as f64, at[1] as f64],
        radius: reach as f64,
        own_radius: reach as f64,
        spots,
        trodden,
        mud: 0.0,
        fires,
        solids,
        props,
        bivouac: None,
    }
}

/// How much of the watch-camp's trodden ground is mud (it stands in the fen).
const WATCH_MUD: f32 = 0.7;

/// The boardwalk's sections (`prop_boardwalk`, about 5.2 m long): their
/// middles along local x, and the line they run on (local z, m).
const BOARDWALK_X: [f32; 2] = [-7.8, -12.9];
const BOARDWALK_Z: f32 = 1.9;
/// How deep the boardwalk sits in the mud (its planks stand 0.45 m up).
const BOARDWALK_SINK_M: f32 = 0.3;

/// The watch-camp's ring: the great tree, off the roads (local x, m).
const WATCH_X: f32 = -21.0;
/// How far the tents stand from the tree (m).
const WATCH_R: f32 = 11.5;
/// A wall tent's footprint radius (m; `prop_wall_tent`, about 4 x 3 m).
const TENT_M: f64 = 2.2;
/// Where round the tree the tents stand (degrees, 0 along +Z, 90 faces the
/// roads): the ring opens towards the roads.
const WATCH_TENTS: [f32; 5] = [40.0, 335.0, 280.0, 225.0, 160.0];
/// Where round the tree the stakes stand (degrees), radius `STAKE_R`: a
/// ring with the mouth to the roads open.
const STAKES: [f32; 9] = [10.0, 340.0, 310.0, 280.0, 250.0, 220.0, 190.0, 160.0, 130.0];
const STAKE_R: f32 = 18.5;

/// The plan of a fortified watch-camp at `at` (a crossroads), its mouth
/// (local +X) towards the roads that meet there, its ring of tents round a
/// great tree in the gap between them.
pub fn watch_camp(at: [f32; 2], yaw: f32, seed: u32, h_at: &dyn Fn(f32, f32) -> f32) -> CampPlan {
    let mut props = Vec::new();
    let mut solids = Vec::new();
    let mut spots = Vec::new();
    let mut trodden = Vec::new();
    let mut fires = Vec::new();
    let mut n = seed;
    let mut jitter = |span: f32| {
        n = engine::rng::lowbias32(n.wrapping_add(0x9e37_79b9));
        (n as f32 / u32::MAX as f32 - 0.5) * span
    };
    let world = |lx: f32, lz: f32| camp_world(at, yaw, lx, lz);
    let put = |props: &mut Vec<CampProp>,
               key: &'static str,
               lx: f32,
               lz: f32,
               turn: f32,
               place: &dyn Fn(Place) -> Place| {
        let (x, z) = world(lx, lz);
        props.push(CampProp {
            key,
            place: place(
                Place::new(x, h_at(x, z) - 0.04, z).with_yaw_deg((yaw + turn).rem_euclid(360.0)),
            ),
        });
        (x, z)
    };
    let solid = |solids: &mut Vec<CampSolid>, (x, z): (f32, f32), radius: f64, height: f64| {
        solids.push(CampSolid {
            foot: [x as f64, h_at(x, z) as f64, z as f64],
            radius,
            height,
        });
    };
    let spot = |spots: &mut Vec<CampSpot>, kind, lx: f32, lz: f32, turn: f32| {
        let (x, z) = world(lx, lz);
        spots.push(CampSpot {
            kind,
            x: x as f64,
            z: z as f64,
            y: h_at(x, z) as f64,
            yaw: (yaw + turn).to_radians() as f64,
        });
    };
    let round = |a: f32, r: f32| {
        let (s, c) = a.to_radians().sin_cos();
        (WATCH_X + s * r, c * r)
    };

    // The great tree in the middle, a gibbet cage hung from its road-side
    // limb.
    let tree = put(
        &mut props,
        "hanging_oak",
        WATCH_X,
        0.0,
        200.0 + jitter(20.0),
        &|p| p,
    );
    solid(&mut solids, tree, 2.6, 7.0);
    let (cx, cz) = world(WATCH_X + 3.8, 1.6);
    props.push(CampProp {
        key: "gibbet_cage",
        place: Place::new(cx, h_at(cx, cz) + 2.4, cz)
            .with_yaw_deg((yaw + jitter(40.0)).rem_euclid(360.0)),
    });

    // The camp fire between the tree and the mouth, logs to sit on.
    let (fx, fz) = (WATCH_X + 7.0, -1.5);
    let fire = put(&mut props, "campfire_ring", fx, fz, jitter(90.0), &|p| p);
    solid(&mut solids, fire, 0.8, 0.4);
    fires.push(CampFire {
        pos: Vec3::new(fire.0, h_at(fire.0, fire.1) + 0.25, fire.1),
        flames: true,
        flame_scale: 0.5,
        smoke_scale: 0.6,
        intensity: 8.0,
        range: 14.0,
    });
    for (lx, lz, turn) in [(fx, fz - 2.4, 90.0), (fx, fz + 2.4, 90.0)] {
        let log = put(&mut props, "__log", lx, lz, turn + jitter(14.0), &|p| {
            p.with_stretch(Vec3::new(0.6, 0.75, 0.75))
        });
        solid(&mut solids, log, 0.6, 0.5);
    }
    spot(&mut spots, CampSpotKind::Sit, fx, fz - 1.6, 0.0);
    spot(&mut spots, CampSpotKind::Sit, fx, fz + 1.6, 180.0);
    spot(&mut spots, CampSpotKind::Chant, WATCH_X + 3.6, -3.6, 300.0);
    trodden.push({
        let (x, z) = world(WATCH_X + 3.0, 0.0);
        [x as f64, z as f64, (WATCH_R + 2.0) as f64]
    });

    // Wall tents round the tree, doors to it; one sleeper at every other.
    for (i, a) in WATCH_TENTS.into_iter().enumerate() {
        let a = a + jitter(8.0);
        let (lx, lz) = round(a, WATCH_R);
        let tent = put(&mut props, "wall_tent", lx, lz, a + 90.0, &|p| p);
        solid(&mut solids, tent, TENT_M, 2.8);
        if i % 2 == 0 {
            let (sx, sz) = round(a, WATCH_R - TENT_M as f32 - 1.2);
            spot(&mut spots, CampSpotKind::Sleep, sx, sz, a);
        }
    }

    // A ring of stakes outside the tents, its mouth to the roads open.
    for a in STAKES {
        let a = a + jitter(4.0);
        let (lx, lz) = round(a, STAKE_R);
        let st = put(
            &mut props,
            "stake_palisade",
            lx,
            lz,
            a + 90.0 + jitter(6.0),
            &|p| p,
        );
        let (s, c) = (a + 90.0).to_radians().sin_cos();
        for k in [-1.2f32, 1.2] {
            solid(&mut solids, (st.0 + s * k, st.1 + c * k), 0.9, 1.6);
        }
    }

    // A watchtower by the north stakes, looking down the road.
    let tower = put(
        &mut props,
        "watchtower",
        WATCH_X + 6.0,
        13.5,
        90.0 + jitter(10.0),
        &|p| p,
    );
    solid(&mut solids, tower, 1.9, 6.5);
    spot(&mut spots, CampSpotKind::Guard, WATCH_X + 8.6, 12.0, 90.0);

    // The mouth: braziers and sun banners, guards facing the roads.
    for side in [-1.0f32, 1.0] {
        let b = put(
            &mut props,
            "gnoll_brazier",
            -ROAD_M - 2.0,
            side * 6.0,
            90.0,
            &|p| p,
        );
        solid(&mut solids, b, 0.55, 1.25);
        fires.push(CampFire {
            pos: Vec3::new(b.0, h_at(b.0, b.1) + 1.12, b.1),
            flames: true,
            flame_scale: 0.32,
            smoke_scale: 0.3,
            intensity: 5.5,
            range: 10.0,
        });
        let f = put(
            &mut props,
            "sun_banner",
            -ROAD_M - 3.0,
            side * 8.5,
            90.0 + side * 6.0,
            &|p| p,
        );
        solid(&mut solids, f, 0.35, 4.0);
        spot(
            &mut spots,
            CampSpotKind::Guard,
            -ROAD_M - 1.2,
            side * 3.5,
            90.0,
        );
    }
    for a in [300.0f32, 200.0] {
        let (lx, lz) = round(a, STAKE_R - 1.6);
        let f = put(&mut props, "sun_banner", lx, lz, a + 90.0, &|p| {
            p.with_scale(0.9)
        });
        solid(&mut solids, f, 0.35, 4.0);
    }

    // A boardwalk over the churned mud from the road to the fire, two
    // sections laid end to end, a little crooked; sunk so its planks lie
    // a hand above the mud.
    for (i, lx) in BOARDWALK_X.into_iter().enumerate() {
        put(
            &mut props,
            "boardwalk",
            lx,
            BOARDWALK_Z + jitter(0.25),
            90.0 + jitter(3.0) + i as f32 * 180.0,
            &|mut p| {
                p.position.y -= BOARDWALK_SINK_M;
                p
            },
        );
    }

    // The crossroads' signpost at the corner of the camp, lettered for the
    // roads beside it when the camp is prepared (camps::SIGNPOST).
    let sign = put(
        &mut props,
        crate::camps::SIGNPOST,
        -ROAD_M - 1.0,
        -ROAD_M - 4.0,
        45.0 + jitter(10.0),
        &|p| p,
    );
    solid(&mut solids, sign, 0.35, 2.4);

    // Stores by the tents, a cart-load of the Order's crates.
    for (a, r, turn) in [(55.0f32, 7.0f32, 20.0f32), (250.0, 7.0, 160.0)] {
        let (lx, lz) = round(a, r);
        let c = put(
            &mut props,
            "supply_crates",
            lx,
            lz,
            turn + jitter(30.0),
            &|p| p,
        );
        solid(&mut solids, c, 1.2, 1.4);
    }
    spot(&mut spots, CampSpotKind::Stand, WATCH_X + 9.5, 4.5, 90.0);
    spot(&mut spots, CampSpotKind::Stand, WATCH_X + 1.0, -8.0, 20.0);
    // Lookouts on the roads either way.
    spot(&mut spots, CampSpotKind::Guard, -ROAD_M - 1.0, 16.0, 0.0);
    spot(&mut spots, CampSpotKind::Guard, -ROAD_M - 1.0, -16.0, 180.0);

    let reach = STAKE_R - WATCH_X + 2.0;
    CampPlan {
        centre: [at[0] as f64, at[1] as f64],
        radius: reach as f64,
        own_radius: reach as f64,
        spots,
        trodden,
        // A camp in the fen: its trodden ground is churned to mud.
        mud: WATCH_MUD,
        fires,
        solids,
        props,
        bivouac: None,
    }
}

/// The drowned village's ruins round its square (local x, z, which model,
/// how it faces the square, degrees): cottages, stone house shells and
/// fallen cottages, standing in the flood.
const SUNKEN_HOUSES: [(f32, f32, &str); 8] = [
    (-20.0, 14.0, "drowned_cottage"),
    (-27.0, -8.0, "drowned_stone_house"),
    (-12.0, -26.0, "drowned_cottage_fallen"),
    (12.0, -27.0, "drowned_cottage"),
    (30.0, 6.0, "drowned_cottage_fallen"),
    (21.0, 24.0, "drowned_stone_house"),
    (-3.0, 33.0, "drowned_cottage"),
    (-36.0, 22.0, "drowned_cottage_fallen"),
];
/// A ruin's footprint radius (m; the cottages are about 6 x 5 m).
const SUNKEN_HOUSE_M: f64 = 3.4;
/// The leaning chapel tower: where it stands, which way it leans (degrees
/// of yaw) and how far (degrees).
const SUNKEN_TOWER: (f32, f32, f32, f32) = (9.0, 9.0, 35.0, 4.5);
/// How deep the ruins stand in the mud of the flood's floor (m): their
/// footings are buried, their doorsills near the water.
const SUNKEN_SINK_M: f32 = 0.25;

/// The plan of the drowned village at `at` (a map place whose ground is
/// `flooded`): ruined houses standing in the flood round a square with a
/// well and a toppled cross, the leaning chapel tower over them, rotten
/// fences and jetties, and spots in the shallows for its cursed people.
pub fn sunken_village(
    at: [f32; 2],
    yaw: f32,
    seed: u32,
    h_at: &dyn Fn(f32, f32) -> f32,
) -> CampPlan {
    let mut props = Vec::new();
    let mut solids = Vec::new();
    let mut spots = Vec::new();
    let mut n = seed;
    let mut jitter = |span: f32| {
        n = engine::rng::lowbias32(n.wrapping_add(0x9e37_79b9));
        (n as f32 / u32::MAX as f32 - 0.5) * span
    };
    let world = |lx: f32, lz: f32| camp_world(at, yaw, lx, lz);
    // A ruin stands on the lowest ground under it, so no corner floats.
    let low = |x: f32, z: f32, r: f32| {
        [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)]
            .iter()
            .map(|(dx, dz)| h_at(x + dx, z + dz))
            .fold(f32::MAX, f32::min)
    };
    let put = |props: &mut Vec<CampProp>,
               key: &'static str,
               lx: f32,
               lz: f32,
               turn: f32,
               r: f32,
               place: &dyn Fn(Place) -> Place| {
        let (x, z) = world(lx, lz);
        props.push(CampProp {
            key,
            place: place(
                Place::new(x, low(x, z, r) - SUNKEN_SINK_M, z)
                    .with_yaw_deg((yaw + turn).rem_euclid(360.0)),
            ),
        });
        (x, z)
    };
    let solid = |solids: &mut Vec<CampSolid>, (x, z): (f32, f32), radius: f64, height: f64| {
        solids.push(CampSolid {
            foot: [x as f64, h_at(x, z) as f64, z as f64],
            radius,
            height,
        });
    };
    let spot = |spots: &mut Vec<CampSpot>, kind, lx: f32, lz: f32, turn: f32| {
        let (x, z) = world(lx, lz);
        spots.push(CampSpot {
            kind,
            x: x as f64,
            z: z as f64,
            y: h_at(x, z) as f64,
            yaw: (yaw + turn).to_radians() as f64,
        });
    };
    // Facing (degrees) from (lx, lz) to the square.
    let to_square = |lx: f32, lz: f32| (-lx).atan2(-lz).to_degrees();

    // The houses, each facing the square, a cursed villager at its door.
    for (lx, lz, key) in SUNKEN_HOUSES {
        let (lx, lz) = (lx + jitter(2.0), lz + jitter(2.0));
        let face = to_square(lx, lz);
        let h = put(&mut props, key, lx, lz, face + jitter(14.0), 3.0, &|p| {
            p.with_roll_deg(jitter_free(lx, lz, 3.0))
        });
        solid(&mut solids, h, SUNKEN_HOUSE_M, 5.0);
        let d = (lx * lx + lz * lz).sqrt().max(1.0);
        let door = 1.0 - (SUNKEN_HOUSE_M as f32 + 2.2) / d;
        spot(&mut spots, CampSpotKind::Stand, lx * door, lz * door, face);
    }

    // The leaning chapel tower, the landmark; two of Vane's dead keep it.
    let (tx, tz, lean_to, lean) = SUNKEN_TOWER;
    let tower = put(&mut props, "chapel_tower_ruin", tx, tz, lean_to, 3.0, &|p| {
        p.with_pitch_deg(lean)
    });
    solid(&mut solids, tower, 3.0, 12.0);
    spot(&mut spots, CampSpotKind::Guard, tx - 4.5, tz - 3.0, to_square(tx, tz));
    spot(&mut spots, CampSpotKind::Guard, tx + 1.0, tz - 5.0, to_square(tx, tz));

    // The square: the well and the toppled market cross.
    let well = put(&mut props, "stone_well", -6.0, 3.0, jitter(360.0), 1.2, &|p| p);
    solid(&mut solids, well, 1.2, 2.0);
    let cross = put(&mut props, "fallen_cross", 1.5, -4.0, 30.0 + jitter(20.0), 1.4, &|p| p);
    solid(&mut solids, cross, 1.6, 1.0);
    spot(&mut spots, CampSpotKind::Stand, -2.0, 0.5, 200.0);
    spot(&mut spots, CampSpotKind::Stand, -9.0, -2.0, 70.0);
    spot(&mut spots, CampSpotKind::Chant, 4.5, -1.0, 250.0);

    // Rotten fences along the old garths, leaning every way.
    for (i, (lx, lz)) in [(-24.0, 22.0), (-33.0, -2.0), (4.0, -32.0), (34.0, 14.0), (13.0, 31.0), (-14.0, 36.0)]
        .into_iter()
        .enumerate()
    {
        put(&mut props, "broken_fence", lx + jitter(2.0), lz + jitter(2.0), i as f32 * 67.0 + jitter(40.0), 1.5, &|p| {
            // The model is a 1.9 m run: stretched along to about 2.7 m.
            p.with_roll_deg(jitter_free(lx, lz, 9.0))
                .with_stretch(Vec3::new(1.4, 1.0, 1.0))
        });
    }

    // Rotten jetties out from the drowned shore.
    for (lx, lz, turn) in [(-44.0, 6.0, 95.0), (36.0, -26.0, 305.0)] {
        put(&mut props, "boardwalk", lx, lz, turn + jitter(6.0), 2.4, &|mut p| {
            p.position.y += SUNKEN_SINK_M - 0.1;
            p
        });
    }

    // The swamp grown over it: bald cypresses in the shallows and on the
    // levee all round, a few among the ruins, knees about their feet;
    // rotten stumps, lily pads and the village's wreckage on the water.
    let taken: Vec<(f32, f32, f32)> = SUNKEN_HOUSES
        .iter()
        .map(|&(lx, lz, _)| (lx, lz, SUNKEN_HOUSE_M as f32 + 3.5))
        .chain([(tx, tz, 6.0), (-6.0, 3.0, 3.0), (1.5, -4.0, 3.0)])
        .chain([(-44.0, 6.0, 7.0), (36.0, -26.0, 7.0)])
        .collect();
    let people: Vec<(f64, f64)> = spots.iter().map(|s| (s.x, s.z)).collect();
    let free = |lx: f32, lz: f32, room: f32| {
        let (x, z) = world(lx, lz);
        taken.iter().all(|&(tx, tz, r)| (lx - tx).hypot(lz - tz) > r)
            && people
                .iter()
                .all(|&(px, pz)| (x as f64 - px).hypot(z as f64 - pz) > room as f64)
    };
    let mut cypresses: Vec<(f32, f32)> = SUNKEN_CYPRESS_INNER.to_vec();
    for i in 0..SUNKEN_CYPRESS_RING {
        let a = (i as f32 + 0.5 + jitter(0.6)) * std::f32::consts::TAU / SUNKEN_CYPRESS_RING as f32;
        let r = if i % 2 == 0 { 50.0 } else { 70.0 } + jitter(14.0);
        cypresses.push((a.sin() * r, a.cos() * r));
    }
    for (lx, lz) in cypresses {
        if !free(lx, lz, SUNKEN_CYPRESS_M as f32 + 1.0) {
            continue;
        }
        let size = 0.8 + 0.35 * (jitter(1.0) + 0.5);
        let c = put(&mut props, BALD_CYPRESS, lx, lz, jitter(360.0), 1.5, &|p| {
            p.with_scale(size).with_roll_deg(jitter_free(lx, lz, 4.0))
        });
        solid(&mut solids, c, SUNKEN_CYPRESS_M * size as f64, 12.0);
        for _ in 0..2 {
            let (a, r) = (jitter(std::f32::consts::TAU), 3.0 + jitter(2.0));
            let (kx, kz) = (lx + a.sin() * r, lz + a.cos() * r);
            let size = 0.8 + 0.5 * (jitter(1.0) + 0.5);
            // Sunk so the mud skirt of the model lies under the water.
            put(&mut props, "cypress_knees", kx, kz, jitter(360.0), 0.5, &|mut p| {
                p.position.y -= 0.12 * size;
                p.with_scale(size)
            });
        }
    }
    for _ in 0..SUNKEN_STUMPS {
        let (a, r) = (jitter(std::f32::consts::TAU), 30.0 + jitter(32.0));
        let (lx, lz) = (a.sin() * r, a.cos() * r);
        if free(lx, lz, 1.6) {
            let size = 0.75 + 0.5 * (jitter(1.0) + 0.5);
            let st = put(&mut props, "drowned_stump", lx, lz, jitter(360.0), 0.8, &|p| {
                p.with_scale(size).with_roll_deg(jitter_free(lx, lz, 10.0))
            });
            solid(&mut solids, st, 0.6 * size as f64, 1.5);
        }
    }
    for _ in 0..SUNKEN_LILY_PATCHES {
        let (a, r) = (jitter(std::f32::consts::TAU), 31.0 + jitter(46.0));
        let (lx, lz) = (a.sin() * r, a.cos() * r);
        if taken.iter().all(|&(tx, tz, room)| (lx - tx).hypot(lz - tz) > room - 1.5) {
            let size = 1.0 + 1.0 * (jitter(1.0) + 0.5);
            put(&mut props, "lily_pads", lx, lz, jitter(360.0), 0.0, &|p| p.with_scale(size));
        }
    }
    // The wreckage of each house drifts at its walls.
    for (hx, hz, _) in SUNKEN_HOUSES.iter().take(SUNKEN_DEBRIS) {
        let a = jitter(std::f32::consts::TAU);
        let r = SUNKEN_HOUSE_M as f32 + 1.8 + jitter(1.5);
        put(&mut props, "floating_debris", hx + a.sin() * r, hz + a.cos() * r, jitter(360.0), 0.0, &|p| {
            p.with_roll_deg(jitter_free(*hx, *hz, 8.0))
        });
    }

    CampPlan {
        centre: [at[0] as f64, at[1] as f64],
        radius: SUNKEN_REACH_M as f64,
        own_radius: SUNKEN_REACH_M as f64,
        spots,
        trodden: Vec::new(),
        mud: 0.0,
        fires: Vec::new(),
        solids,
        props,
        bivouac: None,
    }
}

/// How far the drowned village reaches from its middle (m): its ruins and
/// jetties; the flood itself is the map place's footprint.
const SUNKEN_REACH_M: f32 = 48.0;
/// Bald cypresses among the ruins (local x, z); more stand round the
/// village, alternately in the shallows and on the levee.
const SUNKEN_CYPRESS_INNER: [(f32, f32); 3] = [(-18.0, -17.0), (24.0, -12.0), (7.0, 24.0)];
const SUNKEN_CYPRESS_RING: usize = 16;
/// The camp prop key of an Engine-grown bald cypress hung with moss
/// (`camps::dress_with_props`).
pub const BALD_CYPRESS: &str = "__bald_cypress";
/// A cypress's buttressed foot (m, at scale one).
const SUNKEN_CYPRESS_M: f64 = 1.3;
/// Tries at rotten stumps in the water, and lily-pad patches (those with
/// no water under them are left out when the camp is planned).
const SUNKEN_STUMPS: usize = 8;
const SUNKEN_LILY_PATCHES: usize = 40;
/// Houses with wreckage at their walls.
const SUNKEN_DEBRIS: usize = 6;

/// A small seeded tilt (degrees, -span/2 .. span/2) from a position, for a
/// lean that does not use up the layout's jitter.
fn jitter_free(lx: f32, lz: f32, span: f32) -> f32 {
    let h = engine::rng::hash2i(0x5A11, (lx * 10.0) as i32, (lz * 10.0) as i32);
    (h as f32 / u32::MAX as f32 - 0.5) * span
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caravan_keeps_its_road_open_and_its_people_out_of_its_things() {
        let plan = caravan([0.0, 0.0], 0.0, 7, &|_, _| 0.0);
        // At yaw 0 the road runs along z through x = 0.
        for s in &plan.solids {
            let edge = s.foot[0].abs() - s.radius;
            assert!(edge >= ROAD_M as f64 - 0.01, "a solid on the road: {s:?}");
        }
        for p in &plan.spots {
            for s in &plan.solids {
                let d = (p.x - s.foot[0]).hypot(p.z - s.foot[2]);
                assert!(d > s.radius, "spot {p:?} inside {s:?}");
            }
        }
        // Enough room for the recipe's ten people.
        assert!(plan.spots.len() >= 10, "{} spots", plan.spots.len());
        assert!(plan.fires.len() == 3 && !plan.props.is_empty());
    }

    #[test]
    fn watch_camp_keeps_the_roads_open_and_its_people_out_of_its_things() {
        let plan = watch_camp([0.0, 0.0], 0.0, 11, &|_, _| 0.0);
        // At yaw 0 the camp's mouth faces +X: its things stay west of the
        // road through x = 0.
        for s in &plan.solids {
            assert!(
                s.foot[0] + s.radius <= -ROAD_M as f64 + 0.01,
                "a solid on the road: {s:?}"
            );
        }
        for p in &plan.spots {
            for s in &plan.solids {
                let d = (p.x - s.foot[0]).hypot(p.z - s.foot[2]);
                assert!(d > s.radius, "spot {p:?} inside {s:?}");
            }
        }
        // Room for the recipe's eight people.
        assert!(plan.spots.len() >= 8, "{} spots", plan.spots.len());
        assert!(plan.fires.len() == 3);
    }

    #[test]
    fn a_bog_camp_churns_mud_and_grows_reeds_beyond_its_stakes_but_not_on_them() {
        use crate::camps::CampGrounds;
        let bog = watch_camp([0.0, 0.0], 0.0, 11, &|_, _| 0.0);
        let mut dry = bog.clone();
        dry.mud = 0.0;
        let (wet_g, dry_g) = (CampGrounds::new(&[bog.clone()]), CampGrounds::new(&[dry]));
        let (mut mud, mut bed, mut bed_in_stakes) = (0.0f32, 0.0f32, 0.0f32);
        for i in 0..90 {
            for j in 0..90 {
                let (x, z) = (-60.0 + i as f32, -45.0 + j as f32);
                mud = mud.max(wet_g.wear(x, z).1);
                let b = wet_g.bed(x, z);
                bed = bed.max(b);
                // Nothing grows on the trodden ground or among the stakes.
                if (x - WATCH_X).hypot(z) < STAKE_R + 1.0 {
                    bed_in_stakes = bed_in_stakes.max(b);
                }
                assert_eq!(dry_g.wear(x, z).1, 0.0);
                assert_eq!(dry_g.bed(x, z), 0.0);
            }
        }
        assert!(mud > 0.5 && bed > 0.5, "mud {mud} bed {bed}");
        assert_eq!(bed_in_stakes, 0.0);
    }

    #[test]
    fn sunken_village_keeps_its_people_out_of_its_ruins_and_inside_its_flood() {
        let plan = sunken_village([0.0, 0.0], 30.0, 5, &|_, _| 0.0);
        for p in &plan.spots {
            for s in &plan.solids {
                let d = (p.x - s.foot[0]).hypot(p.z - s.foot[2]);
                assert!(d > s.radius, "spot {p:?} inside {s:?}");
            }
            // Its people stand in the flood (the place's footprint is 70 m).
            assert!(p.x.hypot(p.z) < 40.0, "spot {p:?} out of the village");
        }
        // Room for the recipe's ten people.
        assert!(plan.spots.len() >= 10, "{} spots", plan.spots.len());
        assert!(plan.props.iter().any(|p| p.key == "chapel_tower_ruin"));
        let count = |key: &str| plan.props.iter().filter(|p| p.key == key).count();
        assert!(count(BALD_CYPRESS) >= 12, "{} cypresses", count(BALD_CYPRESS));
        assert!(count("lily_pads") >= 12 && count("floating_debris") == SUNKEN_DEBRIS);
    }

    #[test]
    fn lily_pads_float_on_the_flood_and_never_lie_on_dry_land() {
        let mut plan = sunken_village([0.0, 0.0], 30.0, 5, &|_, _| -1.0);
        let pads = plan.props.iter().filter(|p| p.key == "lily_pads").count();
        // Water only west of x = 0, at 0.2 m.
        crate::camps::float_props(&mut plan, &|x, _| (x < 0.0).then_some(0.2));
        let kept: Vec<_> = plan.props.iter().filter(|p| p.key == "lily_pads").collect();
        assert!(!kept.is_empty() && kept.len() < pads, "{} of {pads}", kept.len());
        for p in kept {
            assert!(p.place.position.x < 0.0 && (p.place.position.y - 0.22).abs() < 1e-4);
        }
        // What does not float stays where it was put.
        assert!(plan.props.iter().any(|p| p.key == BALD_CYPRESS && p.place.position.x > 0.0));
    }

    #[test]
    fn widest_gap_points_between_the_roads() {
        let mut b = vec![10.0, 170.0, 95.0];
        let g = crate::life_camps::widest_gap_for_test(&mut b).unwrap();
        assert!((g - 270.0).abs() < 1.0, "{g}");
    }
}
