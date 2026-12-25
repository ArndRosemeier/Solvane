//! The camps of the war fronts and the ground between them (fronts.json).
//! The Iron Tusk stand in order: a ring of stakes, yurts, a watchtower, a
//! great drum. The Blood-Fang squat behind wrecks and thorns. The yeomanry
//! pitch canvas in rows behind stakes, the Cliff-Bandits hide behind robbed
//! carts and logs. Each camp's +Z looks at the enemy, and its gate on that
//! side stays open for the ranks.

use super::layout::{jitter, Burn, Foot, Layout};
use super::{CampPlan, Hue};
use engine::prelude::*;
use solvane_areas::fronts::{Field, Front, Lane, Work, WorkKind};
use solvane_areas::world::{Outpost, WorldMap};
use solvane_base::flat;

mod coast;
mod marches;
mod north;
pub(super) use coast::{fang, vanguard};
pub(super) use marches::{dawnwarden, ossuary};
pub(super) use north::{broods, thanes};

/// Where the ring of a camp stands, and how far its gate opens to either
/// side of the way to the enemy (degrees).
const RING_M: f32 = 14.6;
const GATE_DEG: f32 = 33.0;
/// Wild trees and rocks keep this far from a camp's middle (m).
const OWN_M: f64 = 19.0;
/// Half the strip between the camps that stays free for the ranks (m).
const STRIP_M: f32 = 13.0;

/// Over the red cloth of the banners: the Iron Tusk's stays bright, the
/// Blood-Fang's is nearly black.
const IRON: [u8; 3] = [255, 200, 140];
const BLOOD: [u8; 3] = [104, 78, 84];
const HIDE: [u8; 3] = [74, 58, 46];
/// The yeomanry's blue and their canvas, the bandits' patched sacking.
const BLUE: [u8; 3] = [58, 98, 168];
const CANVAS: [u8; 3] = [236, 228, 206];
const SACKING: [u8; 3] = [118, 110, 98];
const RAG: [u8; 3] = [122, 44, 36];

/// What flies over a side: the banner's model, its cloth and its size.
#[derive(Clone, Copy, Debug)]
struct Banner(&'static str, [u8; 3], f32);

fn banner(kind: Outpost) -> Banner {
    match kind {
        Outpost::YeomanryWarCamp => Banner("camp_banner", BLUE, 1.75),
        Outpost::BanditWarCamp => Banner("camp_banner", RAG, 1.45),
        Outpost::BloodFangWarCamp => Banner("war_banner", BLOOD, 1.0),
        Outpost::DawnwardenWarCamp => Banner("sun_banner", [255, 255, 255], 1.1),
        Outpost::OssuaryWarCamp => Banner("war_banner", marches::PALL, 1.0),
        Outpost::VanguardWarCamp => Banner("sun_banner", coast::SUN, 1.25),
        Outpost::FangWarCamp => Banner("war_banner", coast::DEEP, 1.05),
        Outpost::ThaneWarCamp => Banner("war_banner", north::SOOT, 1.45),
        Outpost::BroodWarCamp => Banner("war_banner", north::DUSK, 1.15),
        _ => Banner("war_banner", IRON, 1.0),
    }
}

/// Where a camp's people stand (outposts.rs `keepers`): its captain by the
/// drum, its quartermaster by the stores.
pub(super) const POSTS: &[(&str, [f32; 2], f32)] =
    &[("captain", [4.6, 3.4], 0.0), ("stores", [-5.4, 1.2], 60.0)];

/// The big fire whose smoke stands over a camp by day.
const BEACON: Burn = Burn {
    flame: 1.1,
    smoke: 2.6,
    intensity: 14.0,
    range: 20.0,
};
const BRAZIER: Burn = Burn {
    flame: 0.36,
    smoke: 0.3,
    intensity: 6.0,
    range: 11.0,
};

fn tint([r, g, b]: [u8; 3]) -> Color {
    rgb(r, g, b)
}

/// The camp's own (x, z) at `deg` round the ring (0: the gate), `r` m out.
fn round(deg: f32, r: f32) -> [f32; 2] {
    let (s, c) = deg.to_radians().sin_cos();
    [s * r, c * r]
}

/// Puts a thing nobody walks through.
fn stand(
    camp: &mut Layout,
    key: &'static str,
    [x, z]: [f32; 2],
    turn: f32,
    (radius, height): (f64, f64),
    fit: impl FnOnce(Place) -> Place,
) -> Foot {
    let foot = camp.put(key, x, z, turn, fit);
    camp.solid(foot, radius, height);
    foot
}

/// Lays `n` of the flat things in `keys` about a camp's floor, clear of what
/// stands there, of its people and of the way through its gate.
fn strew(camp: &mut Layout, j: &mut impl FnMut(f32) -> f32, n: usize, keys: &[&'static str]) {
    let mut laid = 0;
    for _ in 0..n * 8 {
        let [x, z] = round(j(360.0), 8.4 + j(10.4));
        let posted = POSTS.iter().any(|(_, at, _)| flat::dist(*at, [x, z]) < 1.4);
        if laid == n || posted || (z > 0.0 && x.abs() < 2.6) || !camp.clear_of_things(x, z, 0.55) {
            continue;
        }
        camp.put(keys[laid % keys.len()], x, z, j(360.0), |p| {
            p.with_scale(1.0 + j(0.3))
        });
        laid += 1;
    }
}

/// The Iron Tusk's camp.
pub(super) fn iron_tusk(at: [f32; 2], yaw: f32, h_at: &dyn Fn(f32, f32) -> f32) -> CampPlan {
    let mut camp = Layout::new(at, yaw, h_at);
    let mut j = jitter(0x1207);
    let own = |x: f32| (x as f64, 1.8f64);
    // Stakes all round but for the gate, each run's points outward.
    let mut a = GATE_DEG;
    while a <= 360.0 - GATE_DEG {
        stand(
            &mut camp,
            "stake_palisade",
            round(a, RING_M),
            a + 90.0 + j(4.0),
            own(1.44),
            |p| p,
        );
        a += (360.0 - 2.0 * GATE_DEG) / 24.0;
    }
    for a in [128.0, 180.0, 218.0] {
        stand(
            &mut camp,
            "orc_yurt",
            round(a, 9.6),
            a + 180.0 + j(8.0),
            (2.6, 3.1),
            |p| p,
        );
    }
    stand(
        &mut camp,
        "watchtower",
        [10.0, 4.6],
        180.0,
        (1.9, 6.5),
        |p| p,
    );
    let drum = stand(&mut camp, "war_drum", [6.6, 0.0], -8.0, (1.2, 2.4), |p| p);
    camp.trod(drum, 3.0);
    stand(
        &mut camp,
        "supply_crates",
        [-9.0, 3.4],
        70.0,
        (0.95, 1.4),
        |p| p,
    );
    stand(
        &mut camp,
        "supply_crates",
        [-9.6, 0.8],
        102.0,
        (0.95, 1.4),
        |p| p,
    );
    stand(
        &mut camp,
        "caravan_cart",
        [-10.2, -3.0],
        12.0,
        (1.9, 2.0),
        |p| p,
    );
    stand(
        &mut camp,
        "firewood_heap",
        [3.2, -6.8],
        40.0,
        (1.05, 0.9),
        |p| p,
    );
    let fire = stand(&mut camp, "cook_spit", [0.0, -5.4], 90.0, (1.2, 1.6), |p| p);
    camp.fire(fire.over(0.2), BEACON);
    camp.trod(fire, 5.0);
    for (x, z, turn) in [(-2.4, -2.9, 20.0), (3.0, -4.2, 115.0)] {
        camp.put("hide_rug", x, z, turn, |p| p);
    }
    stand(
        &mut camp,
        "supply_crates",
        [3.9, -9.9],
        24.0,
        (0.95, 1.4),
        |p| p,
    );
    stand(
        &mut camp,
        "firewood_heap",
        [-6.2, -2.9],
        100.0,
        (1.05, 0.9),
        |p| p,
    );
    for side in [-1.0, 1.0] {
        let b = stand(
            &mut camp,
            "gnoll_brazier",
            [side * 5.2, 11.2],
            0.0,
            (0.55, 1.25),
            |p| p.with_scale(1.15),
        );
        camp.fire(b.over(1.28), BRAZIER);
        for (x, z, turn) in [
            (side * 7.4, 9.0, side * 14.0),
            (side * 6.4, -10.6, side * 150.0),
        ] {
            stand(&mut camp, "war_banner", [x, z], turn, (0.35, 5.0), |p| {
                p.with_tint(tint(IRON))
            });
        }
    }
    strew(
        &mut camp,
        &mut j,
        26,
        &[
            "shield_litter",
            "spear_litter",
            "pelt",
            "spear_litter",
            "bone_pile",
        ],
    );
    camp.trod(camp.foot(0.0, 0.0), 11.0);
    camp.trod(camp.foot(0.0, 15.0), 6.5);
    camp.done(17.0, OWN_M)
}

/// The Blood-Fang's camp.
pub(super) fn blood_fang(at: [f32; 2], yaw: f32, h_at: &dyn Fn(f32, f32) -> f32) -> CampPlan {
    let mut camp = Layout::new(at, yaw, h_at);
    let mut j = jitter(0xb100d);
    // Whatever would hold a charge up: felled thorn, wrecks, scrap. The rear
    // stands half open.
    let wall: [(&str, f32, f32, f64); 13] = [
        ("felled_abatis", 38.0, 0.0, 2.0),
        ("burned_cart_wreck", 55.0, 80.0, 1.75),
        ("goblin_scrap_pile", 70.0, 0.0, 1.4),
        ("felled_abatis", 86.0, 0.0, 2.0),
        ("felled_abatis", 107.0, 0.0, 2.0),
        ("goblin_scrap_pile", 126.0, 0.0, 1.4),
        ("felled_abatis", 205.0, 0.0, 2.0),
        ("burned_cart_wreck", 232.0, 95.0, 1.75),
        ("felled_abatis", 252.0, 0.0, 2.0),
        ("goblin_scrap_pile", 270.0, 0.0, 1.4),
        ("felled_abatis", 287.0, 0.0, 2.0),
        ("burned_cart_wreck", 305.0, 100.0, 1.75),
        ("felled_abatis", 322.0, 0.0, 2.0),
    ];
    for (key, a, turn, r) in wall {
        stand(
            &mut camp,
            key,
            round(a, RING_M + j(0.6)),
            a + turn + j(14.0),
            (r, 1.5),
            |p| p,
        );
    }
    for (x, z, turn, size) in [
        (-8.6, -5.0, 60.0, 1.7),
        (-3.2, -9.0, 20.0, 1.7),
        (3.4, -10.4, -20.0, 1.6),
        (9.0, -6.0, -62.0, 1.8),
        (-9.8, 0.4, 96.0, 1.5),
    ] {
        stand(
            &mut camp,
            "tent_canvas",
            [x, z],
            turn + j(12.0),
            (1.36 * f64::from(size), 1.4 * f64::from(size)),
            |p| p.with_scale(size).with_tint(tint(HIDE)),
        );
    }
    let drum = stand(&mut camp, "war_drum", [7.0, 0.6], 14.0, (1.2, 2.4), |p| {
        p.with_tint(rgb(120, 96, 88))
    });
    camp.trod(drum, 3.0);
    let fire = stand(
        &mut camp,
        "campfire_ring",
        [0.6, -5.4],
        0.0,
        (1.0, 0.9),
        |p| p.with_scale(1.3),
    );
    camp.fire(fire.over(0.3), BEACON);
    camp.trod(fire, 5.5);
    stand(
        &mut camp,
        "antler_totem",
        [-6.0, 6.8],
        10.0,
        (0.5, 3.8),
        |p| p.with_scale(1.25),
    );
    stand(
        &mut camp,
        "gibbet_cage",
        [9.6, 5.4],
        -35.0,
        (0.9, 3.4),
        |p| p,
    );
    for (x, z) in [(-3.4, -3.0), (4.4, -4.0), (-7.6, 5.2), (2.8, 7.8)] {
        camp.put("bone_pile", x, z, j(360.0), |p| p.with_scale(1.15));
    }
    for (x, z, turn) in [
        (-6.4, 11.4, -14.0),
        (6.0, 11.2, 22.0),
        (-8.2, -10.6, -130.0),
        (1.0, -14.2, 176.0),
    ] {
        stand(&mut camp, "war_banner", [x, z], turn, (0.35, 5.0), |p| {
            p.with_roll_deg(turn.signum() * 6.0).with_tint(tint(BLOOD))
        });
    }
    for side in [-1.0, 1.0] {
        let b = stand(
            &mut camp,
            "gnoll_brazier",
            [side * 4.2, 12.4],
            0.0,
            (0.55, 1.25),
            |p| p,
        );
        camp.fire(b.over(1.12), BRAZIER);
    }
    stand(
        &mut camp,
        "supply_crates",
        [-5.6, -1.6],
        48.0,
        (0.95, 1.4),
        |p| p.with_tint(tint(HIDE)),
    );
    stand(
        &mut camp,
        "firewood_heap",
        [4.0, -6.8],
        70.0,
        (1.05, 0.9),
        |p| p,
    );
    strew(
        &mut camp,
        &mut j,
        36,
        &[
            "bone_pile",
            "spear_litter",
            "shield_litter",
            "bone_pile",
            "pelt",
            "spear_litter",
        ],
    );
    camp.trod(camp.foot(0.0, 0.0), 11.0);
    camp.trod(camp.foot(0.0, 15.0), 6.5);
    camp.done(17.0, OWN_M)
}

/// The Valenport yeomanry's camp.
pub(super) fn yeomanry(at: [f32; 2], yaw: f32, h_at: &dyn Fn(f32, f32) -> f32) -> CampPlan {
    let mut camp = Layout::new(at, yaw, h_at);
    let mut j = jitter(0x7e0 ^ at[0].to_bits() ^ at[1].to_bits());
    let mut a = GATE_DEG;
    let step = (360.0 - 2.0 * GATE_DEG) / 24.0;
    let mut n = 0;
    while a <= 360.0 - GATE_DEG + 0.1 {
        // A stretch of pasture fence between the stakes, where nobody comes from.
        let (key, r, h) = if n % 4 == 2 {
            ("broken_fence", 1.0, 1.4)
        } else {
            ("stake_palisade", 1.44, 1.8)
        };
        let turn = if n % 4 == 2 { a } else { a + 90.0 };
        stand(
            &mut camp,
            key,
            round(a, RING_M),
            turn + j(3.0),
            (r, h),
            |p| p,
        );
        a += step;
        n += 1;
    }
    // Two rows of tents, every peg in line.
    for (x, z, turn) in [
        (-9.0, 3.6, 90.0),
        (-9.0, -1.8, 90.0),
        (-7.9, -7.0, 90.0),
        (-2.6, -10.3, 0.0),
        (2.8, -10.25, 0.0),
    ] {
        stand(&mut camp, "wall_tent", [x, z], turn, (2.38, 2.8), |p| {
            p.with_tint(tint(CANVAS))
        });
    }
    stand(
        &mut camp,
        "watchtower",
        [10.0, 4.6],
        180.0,
        (1.9, 6.5),
        |p| p,
    );
    let fire = stand(&mut camp, "cook_spit", [1.4, -5.4], 90.0, (1.2, 1.6), |p| p);
    camp.fire(
        fire.over(0.2),
        Burn {
            smoke: 1.6,
            ..BEACON
        },
    );
    camp.trod(fire, 5.0);
    for (x, z, turn) in [(4.1, -5.2, 4.0), (-1.6, -5.2, 86.0)] {
        stand(&mut camp, "log_bench", [x, z], turn, (0.7, 0.5), |p| p);
    }
    for (key, x, z, turn, r, h) in [
        ("supply_crates", 9.6, -2.4, 82.0, 0.95, 1.4),
        ("supply_crates", 9.4, -5.0, 96.0, 0.95, 1.4),
        ("barrel", 7.6, -6.6, 0.0, 0.4, 0.9),
        ("barrel", 8.4, -7.2, 70.0, 0.4, 0.9),
        ("barrel", 7.5, -7.6, 140.0, 0.4, 0.9),
        ("flour_sacks", -4.6, -3.6, 30.0, 0.7, 0.6),
        ("wheelbarrow", -5.0, 5.4, 150.0, 0.6, 0.8),
        ("water_trough", 7.4, 0.2, 3.0, 0.9, 0.7),
        ("firewood_heap", 6.35, -9.3, 40.0, 1.05, 0.9),
    ] {
        stand(&mut camp, key, [x, z], turn, (r, h), |p| p);
    }
    let Banner(key, cloth, size) = banner(Outpost::YeomanryWarCamp);
    for side in [-1.0, 1.0] {
        let b = stand(
            &mut camp,
            "gnoll_brazier",
            [side * 5.2, 11.2],
            0.0,
            (0.55, 1.25),
            |p| p,
        );
        camp.fire(b.over(1.12), BRAZIER);
        for (x, z, turn) in [
            (side * 6.8, 10.0, side * 14.0),
            (side * 7.0, -11.4, side * 160.0),
        ] {
            stand(&mut camp, key, [x, z], turn, (0.3, 4.4), |p| {
                p.with_scale(size).with_tint(tint(cloth))
            });
        }
    }
    strew(
        &mut camp,
        &mut j,
        16,
        &["spear_litter", "bedroll", "shield_litter", "crate"],
    );
    camp.trod(camp.foot(0.0, 0.0), 9.0);
    camp.trod(camp.foot(0.0, 14.0), 5.5);
    camp.muddy(0.35);
    camp.done(17.0, OWN_M)
}

/// The Cliff-Bandits' camp.
pub(super) fn bandits(at: [f32; 2], yaw: f32, h_at: &dyn Fn(f32, f32) -> f32) -> CampPlan {
    let mut camp = Layout::new(at, yaw, h_at);
    let mut j = jitter(0xba9d ^ at[0].to_bits() ^ at[1].to_bits());
    // Every cart they ever stopped, with logs and stolen fence between.
    let wall: [(&str, f32, f32, f64); 15] = [
        ("caravan_cart", 40.0, 84.0, 1.9),
        ("stake_palisade", 55.0, 90.0, 1.44),
        ("cordwood", 78.0, 90.0, 1.1),
        ("caravan_cart", 104.0, 96.0, 1.9),
        ("broken_fence", 119.0, 0.0, 1.0),
        ("burned_cart_wreck", 134.0, 80.0, 1.75),
        ("broken_fence", 200.0, 0.0, 1.0),
        ("stake_palisade", 214.0, 90.0, 1.44),
        ("caravan_cart", 232.0, 88.0, 1.9),
        ("broken_fence", 247.0, 0.0, 1.0),
        ("cordwood", 268.0, 90.0, 1.1),
        ("stake_palisade", 288.0, 90.0, 1.44),
        ("felled_abatis", 302.0, 0.0, 2.0),
        ("caravan_cart", 319.0, 97.0, 1.9),
        ("broken_fence", 65.0, 0.0, 1.0),
    ];
    for (key, a, turn, r) in wall {
        stand(
            &mut camp,
            key,
            round(a, RING_M + j(0.7)),
            a + turn + j(9.0),
            (r, 1.5),
            |p| p,
        );
    }
    for (x, z, turn, size) in [
        (-9.0, -4.0, 70.0, 1.6),
        (-4.6, -9.0, 24.0, 1.7),
        (2.2, -10.6, -10.0, 1.5),
        (8.0, -6.7, -50.0, 1.7),
        (9.8, -1.0, -88.0, 1.5),
    ] {
        stand(
            &mut camp,
            "tent_canvas",
            [x, z],
            turn + j(16.0),
            (1.36 * f64::from(size), 1.4 * f64::from(size)),
            |p| p.with_scale(size).with_tint(tint(SACKING)),
        );
    }
    let fire = stand(
        &mut camp,
        "campfire_ring",
        [0.4, -5.8],
        0.0,
        (1.0, 0.9),
        |p| p.with_scale(1.2),
    );
    camp.fire(
        fire.over(0.3),
        Burn {
            smoke: 1.9,
            ..BEACON
        },
    );
    camp.trod(fire, 5.5);
    for (x, z, turn) in [(3.2, -5.4, 8.0), (-2.2, -4.6, 118.0)] {
        stand(&mut camp, "log_bench", [x, z], turn, (0.7, 0.5), |p| p);
    }
    stand(
        &mut camp,
        "gibbet_cage",
        [8.8, 6.6],
        -35.0,
        (0.9, 3.4),
        |p| p.with_scale(1.25),
    );
    // What the carts had in them.
    for (key, x, z, turn, r, h) in [
        ("supply_crates", -9.2, 2.4, 60.0, 0.95, 1.4),
        ("supply_crates", -8.0, 4.4, 14.0, 0.95, 1.4),
        ("barrel", -6.8, 5.8, 0.0, 0.4, 0.9),
        ("barrel", -7.8, 6.4, 80.0, 0.4, 0.9),
        ("flour_sacks", -10.0, 0.2, 110.0, 0.7, 0.6),
        ("wheelbarrow", 6.6, 1.2, 200.0, 0.6, 0.8),
        ("supply_crates", 6.0, -3.2, 30.0, 0.95, 1.4),
        ("firewood_heap", 4.5, -7.4, 70.0, 1.05, 0.9),
    ] {
        stand(&mut camp, key, [x, z], turn, (r, h), |p| p);
    }
    let Banner(key, cloth, size) = banner(Outpost::BanditWarCamp);
    for side in [-1.0, 1.0] {
        let b = stand(
            &mut camp,
            "gnoll_brazier",
            [side * 4.4, 12.2],
            0.0,
            (0.55, 1.25),
            |p| p,
        );
        camp.fire(b.over(1.12), BRAZIER);
        stand(
            &mut camp,
            key,
            [side * 6.6, 11.6],
            side * 20.0,
            (0.3, 3.8),
            |p| {
                p.with_scale(size)
                    .with_roll_deg(side * 6.0)
                    .with_tint(tint(cloth))
            },
        );
        stand(
            &mut camp,
            "rag_stake",
            [side * 7.9, 8.6],
            j(90.0),
            (0.3, 2.4),
            |p| p.with_scale(1.5),
        );
        stand(
            &mut camp,
            "rag_stake",
            [side * 5.8, -12.2],
            j(90.0),
            (0.3, 2.4),
            |p| p.with_scale(1.4),
        );
    }
    strew(
        &mut camp,
        &mut j,
        26,
        &[
            "crate",
            "spear_litter",
            "bedroll",
            "shield_litter",
            "pelt",
            "crate",
        ],
    );
    camp.trod(camp.foot(0.0, 0.0), 10.0);
    camp.trod(camp.foot(0.0, 15.0), 6.0);
    camp.muddy(0.5);
    camp.done(17.0, OWN_M)
}

/// Everything a front lays on the land besides its two camps: the ground
/// they fight over, and its works in the country round it.
pub(super) fn country(
    front: &Front,
    map: &WorldMap,
    h_at: &dyn Fn(f32, f32) -> f32,
) -> Vec<CampPlan> {
    let crafts = [0, 1].map(|side| {
        let camp = map.places.iter().find(|p| p.id == front.sides[side].camp);
        camp.and_then(|p| p.outpost)
            .unwrap_or(Outpost::IronTuskWarCamp)
    });
    let ground = field(&front.lanes(0), front.field, crafts.map(banner), h_at);
    std::iter::once(ground)
        .chain(front.works.iter().map(|w| work(w, crafts, h_at)))
        .collect()
}

/// The shelter of a craft, out where only a few sleep: its model, its size
/// and its cloth.
fn shelter(craft: Outpost) -> (f32, [u8; 3]) {
    match craft {
        Outpost::YeomanryWarCamp => (1.7, CANVAS),
        Outpost::BanditWarCamp => (1.6, SACKING),
        Outpost::BloodFangWarCamp => (1.7, HIDE),
        Outpost::DawnwardenWarCamp => (1.75, marches::LINEN),
        Outpost::OssuaryWarCamp => (1.6, marches::SHROUD),
        Outpost::VanguardWarCamp => (1.75, coast::CRIMSON),
        Outpost::FangWarCamp => (1.6, coast::SHED),
        Outpost::ThaneWarCamp => (2.1, north::PELT),
        Outpost::BroodWarCamp => (1.75, north::SAIL),
        _ => (1.75, [150, 122, 92]),
    }
}

/// One work out in the country.
fn work(w: &Work, crafts: [Outpost; 2], h_at: &dyn Fn(f32, f32) -> f32) -> CampPlan {
    let mut camp = Layout::new(w.at, w.yaw, h_at);
    let mut j = jitter(0x3042 ^ w.at[0].to_bits() ^ w.at[1].to_bits().rotate_left(9));
    let craft = crafts[w.side.unwrap_or(0)];
    let Banner(flag, cloth, size) = banner(craft);
    match w.kind {
        WorkKind::Picket => {
            let (big, hide) = shelter(craft);
            for (x, z, turn) in [(-4.6, -2.4, 62.0), (0.6, -5.4, 6.0)] {
                let r = 1.36 * f64::from(big);
                stand(
                    &mut camp,
                    "tent_canvas",
                    [x, z],
                    turn + j(14.0),
                    (r, r),
                    |p| p.with_scale(big).with_tint(tint(hide)),
                );
            }
            let fire = stand(
                &mut camp,
                "campfire_ring",
                [-0.6, 0.2],
                0.0,
                (0.8, 0.8),
                |p| p,
            );
            camp.fire(
                fire.over(0.25),
                Burn {
                    flame: 0.7,
                    smoke: 1.3,
                    intensity: 9.0,
                    range: 15.0,
                },
            );
            camp.trod(fire, 5.5);
            for (x, turn) in [(-5.4, -24.0), (-2.6, -6.0), (4.2, 12.0), (6.8, 30.0)] {
                let z = 8.2 - f32::abs(x) * 0.28;
                stand(
                    &mut camp,
                    "stake_palisade",
                    [x, z],
                    90.0 + turn + j(8.0),
                    (1.44, 1.8),
                    |p| p,
                );
            }
            stand(&mut camp, flag, [6.0, 3.4], j(30.0), (0.35, 4.6), |p| {
                p.with_scale(size).with_tint(tint(cloth))
            });
            stand(
                &mut camp,
                "supply_crates",
                [4.8, -2.6],
                40.0 + j(30.0),
                (0.95, 1.4),
                |p| p,
            );
            stand(
                &mut camp,
                "firewood_heap",
                [-6.4, 1.8],
                80.0 + j(30.0),
                (1.05, 0.9),
                |p| p,
            );
        }
        WorkKind::Watch => {
            stand(
                &mut camp,
                "watchtower",
                [0.0, 0.0],
                180.0,
                (1.9, 6.5),
                |p| p,
            );
            stand(&mut camp, flag, [3.4, -0.8], j(30.0), (0.35, 4.6), |p| {
                p.with_scale(size).with_tint(tint(cloth))
            });
            let b = stand(
                &mut camp,
                "gnoll_brazier",
                [-3.6, 1.2],
                0.0,
                (0.55, 1.25),
                |p| p,
            );
            camp.fire(b.over(1.12), BRAZIER);
            camp.trod(b, 4.5);
            for (x, z, turn) in [(-3.4, 6.6, -14.0), (3.6, 6.4, 16.0)] {
                stand(
                    &mut camp,
                    "stake_palisade",
                    [x, z],
                    90.0 + turn + j(8.0),
                    (1.44, 1.8),
                    |p| p,
                );
            }
            stand(
                &mut camp,
                "supply_crates",
                [2.6, -3.6],
                j(80.0),
                (0.95, 1.4),
                |p| p,
            );
        }
        WorkKind::Clash => {
            let cart = stand(
                &mut camp,
                "burned_cart_wreck",
                [6.4, 1.2],
                40.0 + j(60.0),
                (1.75, 1.5),
                |p| p,
            );
            camp.fire(
                cart.over(0.6),
                Burn {
                    flame: 0.4,
                    smoke: 1.6,
                    intensity: 5.0,
                    range: 10.0,
                },
            );
            stand(
                &mut camp,
                "felled_abatis",
                [-7.4, -1.0],
                80.0 + j(40.0),
                (2.0, 1.6),
                |p| p,
            );
            for (side, z) in [(0, -9.0), (1, 9.0)] {
                let Banner(flag, cloth, size) = banner(crafts[side]);
                stand(&mut camp, flag, [4.4, z], j(50.0), (0.35, 4.6), |p| {
                    p.with_scale(size)
                        .with_roll_deg(j(16.0))
                        .with_tint(tint(cloth))
                });
            }
            camp.trod(camp.foot(0.0, 0.0), 7.5);
        }
        WorkKind::Wreck => {
            for (x, z, turn, smokes) in [
                (-3.4, -1.4, 20.0, false),
                (2.6, 2.2, 110.0, true),
                (5.6, -4.4, 65.0, false),
            ] {
                let cart = stand(
                    &mut camp,
                    "burned_cart_wreck",
                    [x, z],
                    turn + j(40.0),
                    (1.75, 1.5),
                    |p| p,
                );
                if smokes {
                    camp.fire(
                        cart.over(0.6),
                        Burn {
                            flame: 0.4,
                            smoke: 2.0,
                            intensity: 5.0,
                            range: 10.0,
                        },
                    );
                }
                camp.trod(cart, 4.0);
            }
            for i in 0..5 {
                let [x, z] = round(i as f32 * 72.0 + j(40.0), 6.4 + j(3.0));
                camp.put(
                    ["crate", "flour_sacks", "bedroll"][i % 3],
                    x,
                    z,
                    j(360.0),
                    |p| p.with_roll_deg(j(14.0)),
                );
            }
        }
        WorkKind::Graves => {
            for i in 0..9 {
                let (row, n) = (i / 3, i % 3);
                let at = [
                    (n as f32 - 1.0) * 3.0 + j(0.8),
                    (row as f32 - 1.0) * 3.4 + j(0.8),
                ];
                stand(&mut camp, "stone_cairn", at, j(360.0), (0.5, 1.0), |p| {
                    p.with_scale(1.05 + j(0.35))
                });
            }
            for (side, x) in [(0, -6.2), (1, 6.2)] {
                let Banner(flag, cloth, size) = banner(crafts[side]);
                stand(&mut camp, flag, [x, j(4.0)], j(60.0), (0.35, 4.6), |p| {
                    p.with_scale(size)
                        .with_roll_deg(j(14.0))
                        .with_tint(tint(cloth))
                });
            }
            camp.trod(camp.foot(0.0, 0.0), 5.0);
        }
    }
    let litter = ["spear_litter", "shield_litter", "spear_litter", "bone_pile"];
    for i in 0..14 {
        let [x, z] = round(j(360.0), 6.5 + j(9.0));
        let posted = [0, 1].iter().any(|s| {
            w.posts(*s)
                .iter()
                .any(|(_, at)| flat::dist(*at, [x, z]) < 1.0)
        });
        if !posted && camp.clear_of_things(x, z, 0.5) {
            camp.put(litter[i % litter.len()], x, z, j(360.0), |p| {
                p.with_scale(1.0 + j(0.3))
            });
        }
    }
    camp.done(9.0, 11.0)
}

/// What a kind of battlefield is made of.
struct Ground {
    /// Along both edges of the strip: the model, its footprint and height.
    edge: &'static [(&'static str, f64, f64)],
    /// Lying on the strip.
    fallen: &'static [&'static str],
    /// The sight of the place, on both sides of its middle: the model, its
    /// size, footprint and height.
    marks: &'static [(&'static str, f32, f64, f64)],
    /// How much of the trodden earth is mud.
    mud: f32,
}

fn ground_of(field: Field) -> Ground {
    match field {
        Field::Wrecks => Ground {
            edge: &[
                ("stake_palisade", 1.44, 1.8),
                ("burned_cart_wreck", 1.75, 1.5),
                ("felled_abatis", 2.0, 1.6),
                ("stake_palisade", 1.44, 1.8),
                ("broken_fence", 1.0, 1.4),
            ],
            fallen: &[
                "spear_litter",
                "shield_litter",
                "bone_pile",
                "spear_litter",
                "shield_litter",
                "spear_litter",
            ],
            marks: &[],
            mud: 0.0,
        },
        Field::Pasture => Ground {
            edge: &[
                ("broken_fence", 1.0, 1.4),
                ("broken_fence", 1.0, 1.4),
                ("stake_palisade", 1.44, 1.8),
                ("broken_fence", 1.0, 1.4),
                ("cordwood", 1.1, 1.3),
            ],
            fallen: &[
                "shield_litter",
                "spear_litter",
                "broken_fence",
                "spear_litter",
            ],
            marks: &[
                ("water_trough", 1.0, 0.9, 0.7),
                ("caravan_cart", 1.0, 1.9, 2.0),
                ("wheelbarrow", 1.0, 0.6, 0.8),
            ],
            mud: 0.75,
        },
        Field::Thorns => Ground {
            edge: &[
                ("felled_abatis", 2.0, 1.6),
                ("felled_abatis", 2.0, 1.6),
                ("felled_abatis", 2.0, 1.6),
                ("root_plate", 1.7, 3.0),
                ("stake_palisade", 1.44, 1.8),
            ],
            fallen: &["spear_litter", "shield_litter", "spear_litter", "bone_pile"],
            marks: &[
                ("rag_stake", 1.5, 0.3, 2.4),
                ("felled_abatis", 1.2, 2.3, 1.8),
            ],
            mud: 0.2,
        },
        Field::Bones => Ground {
            edge: &[
                ("goblin_scrap_pile", 1.4, 1.3),
                ("stake_palisade", 1.44, 1.8),
                ("stone_cairn", 0.55, 1.0),
                ("felled_abatis", 2.0, 1.6),
                ("stone_cairn", 0.55, 1.0),
            ],
            fallen: &[
                "bone_pile",
                "bone_pile",
                "spear_litter",
                "bone_pile",
                "shield_litter",
                "bone_pile",
            ],
            marks: &[
                ("antler_totem", 1.6, 0.7, 5.0),
                ("antler_totem", 1.3, 0.6, 4.1),
                ("gibbet_cage", 1.3, 1.1, 3.6),
            ],
            mud: 0.0,
        },
        Field::Wells => Ground {
            edge: &[
                ("goblin_scrap_pile", 1.4, 1.3),
                ("stake_palisade", 1.44, 1.8),
                ("water_trough", 0.9, 0.7),
                ("stake_palisade", 1.44, 1.8),
                ("burned_cart_wreck", 1.75, 1.5),
            ],
            fallen: &["shield_litter", "spear_litter", "spear_litter", "bone_pile"],
            marks: &[
                ("stone_well", 1.0, 1.25, 2.6),
                ("water_trough", 1.1, 1.0, 0.7),
                ("stone_well", 1.1, 1.35, 2.8),
            ],
            mud: 0.6,
        },
        Field::Ponds | Field::Pyres | Field::Bells => marches::ground_of(field),
        Field::Terraces | Field::Columns | Field::Skins => coast::ground_of(field),
        Field::Furrows | Field::Mammoths | Field::Clutch => north::ground_of(field),
    }
}

/// A pyre burns where it stands.
fn smoulder(camp: &mut Layout, key: &str, foot: Foot) {
    if key == "pyre" {
        camp.fire(
            foot.over(1.1),
            Burn {
                flame: 0.8,
                smoke: 1.7,
                intensity: 9.0,
                range: 15.0,
            },
        );
    }
}

/// Whatever bars the way stands along both edges of the strip, in runs of
/// one kind end to end with gaps between, nearest to it at the middle.
fn edges(
    camp: &mut Layout,
    j: &mut impl FnMut(f32) -> f32,
    pieces: &[(&'static str, f64, f64)],
    half: f32,
) {
    for (n, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let (mut run, mut along) = (n * 2, -half * 0.84);
        while along < half * 0.84 {
            let (key, r, h) = pieces[run % pieces.len()];
            let turn = j(24.0);
            // A cart burnt where it stood; fences and stakes go on.
            let of_a_row = !matches!(
                key,
                "burned_cart_wreck"
                    | "goblin_scrap_pile"
                    | "root_plate"
                    | "stone_cairn"
                    | "pyre"
                    | "ash_jars"
                    | "linen_rack"
                    | "fang_stone"
                    | "pelt"
                    | "column_base"
                    | "ice_spire"
                    | "mammoth_tusk"
                    | "mammoth_bones"
                    | "egg_shell"
                    | "giant_hammer"
            );
            let count = if of_a_row {
                3 + (j(1.0).abs() * 6.0) as usize
            } else {
                1
            };
            let mut across = STRIP_M + 2.5 + j(5.0).abs() + (along / half).abs() * 5.0;
            for i in 0..count {
                let least = STRIP_M + 1.4 + r as f32;
                let at = [side * across.max(least), along];
                let lie = if matches!(
                    key,
                    "broken_fence"
                        | "felled_abatis"
                        | "headstone"
                        | "headstone_round"
                        | "linen_rack"
                        | "terrace_wall"
                ) {
                    90.0
                } else {
                    0.0
                };
                let foot = stand(camp, key, at, lie + side * turn + j(9.0), (r, h), |p| {
                    coast::as_fallen(key, p.with_scale(1.05 + j(0.14)))
                });
                if key == "burned_cart_wreck" && i == 0 && run % 2 == 0 {
                    camp.fire(
                        foot.over(0.6),
                        Burn {
                            flame: 0.4,
                            smoke: 1.8,
                            intensity: 5.0,
                            range: 10.0,
                        },
                    );
                }
                smoulder(camp, key, foot);
                let step = 1.9 * r as f32;
                along += step * turn.to_radians().cos();
                across += step * turn.to_radians().sin();
            }
            along += 4.0 + j(5.0).abs();
            run += 1;
        }
    }
}

/// The ground two camps fight over, between the ends of `lanes`: worn bare
/// where the ranks go up and down, wrecks and stakes to both sides of it,
/// and what the fallen left on it.
fn field(
    lanes: &[Lane],
    kind: Field,
    banners: [Banner; 2],
    h_at: &dyn Fn(f32, f32) -> f32,
) -> CampPlan {
    let ground = ground_of(kind);
    let mean = |end: fn(&Lane) -> [f32; 2]| {
        let sum = lanes
            .iter()
            .map(end)
            .fold([0.0; 2], |s, p| [s[0] + p[0], s[1] + p[1]]);
        sum.map(|v| v / lanes.len() as f32)
    };
    let (a, b) = (mean(|l| l.from), mean(|l| l.to));
    let half = flat::dist(a, b) * 0.5;
    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    let mut camp = Layout::new(mid, flat::yaw_to(a, b), h_at);
    let mut j = jitter(0xf1e1d ^ kind as u32);
    camp.muddy(ground.mud);
    let mut z = -half;
    while z <= half {
        for x in [-8.0, 0.0, 8.0] {
            camp.trod(camp.foot(x + j(3.0), z + j(3.0)), 6.5);
        }
        z += 8.0;
    }
    edges(&mut camp, &mut j, ground.edge, half);
    // What the place is known by, past the edge beside its middle.
    for (i, (key, size, r, h)) in ground.marks.iter().enumerate() {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let near = [
            side * (STRIP_M + 1.0 + *r as f32 + j(2.0).abs()),
            (i as f32 - 1.0) * 9.0 + 3.0 + j(3.0),
        ];
        // Where the edge leaves no room, a little further out or along.
        let spots = (0..24).map(|n| {
            [
                near[0] + side * 1.5 * (n / 6) as f32,
                near[1] + [0.0, 3.0, -3.0, 6.0, -6.0, 9.0][n % 6],
            ]
        });
        if let Some(at) = spots
            .into_iter()
            .find(|at| camp.clear_of_things(at[0], at[1], *r as f32))
        {
            let foot = stand(&mut camp, key, at, side * -90.0 + j(30.0), (*r, *h), |p| {
                coast::as_fallen(key, p.with_scale(*size))
            });
            smoulder(&mut camp, key, foot);
        }
    }
    // Banners of both sides stand planted where a charge once got to.
    for i in 0..8 {
        let side = if i % 2 == 0 { -1.0f32 } else { 1.0 };
        let of_a = i < 4;
        let along = if of_a { -1.0 } else { 1.0 } * half * (0.12 + 0.2 * (i % 4) as f32) + j(3.0);
        let at = [side * (STRIP_M - 0.4 + j(1.6).abs()), along];
        let Banner(key, cloth, size) = banners[usize::from(!of_a)];
        stand(&mut camp, key, at, j(50.0), (0.35, 5.0), |p| {
            p.with_scale(size)
                .with_roll_deg(j(16.0))
                .with_tint(tint(cloth))
        });
    }
    // On the strip itself only what one walks over, thickest at the middle.
    let fallen = ground.fallen;
    for i in 0..168 {
        let t = j(1.0) * 2.0;
        let along = t * (0.35 + 0.65 * t.abs()) * half * 0.9;
        let across = j(2.0 * STRIP_M + 8.0);
        camp.put(fallen[i % fallen.len()], across, along, j(360.0), |p| {
            let p = p.with_scale(1.05 + j(0.4));
            // A hurdle here lies trampled flat.
            if fallen[i % fallen.len()] == "broken_fence" {
                p.with_pitch_deg(82.0 + j(10.0))
            } else {
                p
            }
        });
    }
    // Fires and feet have left no wild thing standing here.
    camp.done(f64::from(half), f64::from(half) + 12.0)
}

#[test]
fn the_ranks_find_no_solid_thing_in_their_way() {
    let lane = |x: f32| Lane {
        from: [x, -84.0],
        to: [x, 84.0],
        behind_m: 0.0,
    };
    let lanes: Vec<_> = [-9.0, -3.0, 3.0, 9.0].map(lane).into();
    let ground = |_: f32, _: f32| 0.0;
    let [a, b] = [([0.0, -101.0], 0.0), ([0.0, 101.0], 180.0)];
    let camps = [
        iron_tusk(a.0, a.1, &ground),
        blood_fang(b.0, b.1, &ground),
        yeomanry(a.0, a.1, &ground),
        bandits(b.0, b.1, &ground),
        dawnwarden(a.0, a.1, &ground),
        ossuary(b.0, b.1, &ground),
        vanguard(a.0, a.1, &ground),
        fang(b.0, b.1, &ground),
        thanes(a.0, a.1, &ground),
        broods(b.0, b.1, &ground),
    ];
    let banners = [
        banner(Outpost::YeomanryWarCamp),
        banner(Outpost::BloodFangWarCamp),
    ];
    let old = [
        Field::Wrecks,
        Field::Pasture,
        Field::Thorns,
        Field::Bones,
        Field::Wells,
        Field::Ponds,
        Field::Pyres,
        Field::Bells,
    ];
    let fields = old.into_iter().chain([
        Field::Terraces,
        Field::Columns,
        Field::Skins,
        Field::Furrows,
        Field::Mammoths,
        Field::Clutch,
    ]);
    let fields: Vec<_> = fields
        .map(|kind| field(&lanes, kind, banners, &ground))
        .collect();
    for plan in camps.iter().chain(&fields) {
        // The land loader brings only the habitats' props for the camps.
        for prop in &plan.props {
            assert!(
                super::HABITAT_PROP_FILES.iter().any(|f| f.0 == prop.key),
                "{} is not loaded",
                prop.key
            );
        }
        for s in &plan.solids {
            let on_the_way = s.foot[2].abs() < 84.0 + s.radius;
            let clear = s.foot[0].abs() - s.radius;
            assert!(
                !on_the_way || clear > 10.0,
                "{:?} reaches {clear:.1}",
                s.foot
            );
        }
    }
    // All gates let four walk out side by side, the middle is open, and the
    // camp's people have room to stand.
    for camp in &camps {
        for s in &camp.solids {
            let ahead = (s.foot[2].abs() - 101.0).abs() < 16.0 && s.foot[2].abs() < 101.0;
            assert!(
                !ahead || s.foot[0].abs() - s.radius > 2.8,
                "{:?} stands in the gate",
                s.foot
            );
            for (post, at, _) in POSTS {
                let face = if s.foot[2] < 0.0 { 1.0 } else { -1.0 };
                let own = [
                    s.foot[0] as f32 * face,
                    (s.foot[2] as f32 + 101.0 * face) * face,
                ];
                let room = flat::dist(own, *at) - s.radius as f32;
                assert!(room > 0.45, "{post} has {room:.2} m to {:?}", s.foot);
            }
        }
    }
}

#[test]
fn soldiers_stand_clear_of_the_things_at_a_work() {
    let crafts = [Outpost::YeomanryWarCamp, Outpost::BloodFangWarCamp];
    let ground = |_: f32, _: f32| 0.0;
    for kind in [
        WorkKind::Picket,
        WorkKind::Watch,
        WorkKind::Clash,
        WorkKind::Wreck,
        WorkKind::Graves,
    ] {
        for at in [[0.0, 0.0], [310.0, -40.0], [-77.0, 912.0]] {
            let owned = matches!(kind, WorkKind::Picket | WorkKind::Watch);
            let w = Work {
                kind,
                at,
                yaw: 0.0,
                side: owned.then_some(0),
            };
            let plan = work(&w, crafts, &ground);
            for prop in &plan.props {
                assert!(
                    super::HABITAT_PROP_FILES.iter().any(|f| f.0 == prop.key),
                    "{} is not loaded",
                    prop.key
                );
            }
            for (side, turned) in [(0, 1.0), (1, -1.0)] {
                for (_, post) in w.posts(side) {
                    let stands = [at[0] + post[0] * turned, at[1] + post[1] * turned];
                    for s in &plan.solids {
                        let room = flat::dist(stands, [s.foot[0] as f32, s.foot[2] as f32])
                            - s.radius as f32;
                        assert!(
                            room > 0.45,
                            "{kind:?}: {post:?} has {room:.2} m to {:?}",
                            s.foot
                        );
                    }
                }
            }
        }
    }
}
