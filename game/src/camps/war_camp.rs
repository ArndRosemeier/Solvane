//! The camps of a war front and the ground between them (fronts.json).
//! The Iron Tusk stand in order: a ring of stakes, yurts, a watchtower, a
//! great drum. The Blood-Fang squat behind wrecks and thorns. Each camp's +Z
//! looks at the enemy, and its gate on that side stays open for the ranks.

use super::layout::{jitter, Burn, Foot, Layout};
use super::CampPlan;
use engine::prelude::*;
use solvane_areas::fronts::Lane;
use solvane_base::flat;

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
        camp.put(keys[laid % keys.len()], x, z, j(360.0), |p| p.with_scale(1.0 + j(0.3)));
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
        stand(&mut camp, "stake_palisade", round(a, RING_M), a + 90.0 + j(4.0), own(1.44), |p| p);
        a += (360.0 - 2.0 * GATE_DEG) / 24.0;
    }
    for a in [128.0, 180.0, 218.0] {
        stand(&mut camp, "orc_yurt", round(a, 9.6), a + 180.0 + j(8.0), (2.6, 3.1), |p| p);
    }
    stand(&mut camp, "watchtower", [10.0, 4.6], 180.0, (1.9, 6.5), |p| p);
    let drum = stand(&mut camp, "war_drum", [6.6, 0.0], -8.0, (1.2, 2.4), |p| p);
    camp.trod(drum, 3.0);
    stand(&mut camp, "supply_crates", [-9.0, 3.4], 70.0, (0.95, 1.4), |p| p);
    stand(&mut camp, "supply_crates", [-9.6, 0.8], 102.0, (0.95, 1.4), |p| p);
    stand(&mut camp, "caravan_cart", [-10.2, -3.0], 12.0, (1.9, 2.0), |p| p);
    stand(&mut camp, "firewood_heap", [3.2, -6.8], 40.0, (1.05, 0.9), |p| p);
    let fire = stand(&mut camp, "cook_spit", [0.0, -5.4], 90.0, (1.2, 1.6), |p| p);
    camp.fire(fire.over(0.2), BEACON);
    camp.trod(fire, 5.0);
    for (x, z, turn) in [(-2.4, -2.9, 20.0), (3.0, -4.2, 115.0)] {
        camp.put("hide_rug", x, z, turn, |p| p);
    }
    stand(&mut camp, "supply_crates", [3.9, -9.9], 24.0, (0.95, 1.4), |p| p);
    stand(&mut camp, "firewood_heap", [-6.2, -2.9], 100.0, (1.05, 0.9), |p| p);
    for side in [-1.0, 1.0] {
        let b = stand(&mut camp, "gnoll_brazier", [side * 5.2, 11.2], 0.0, (0.55, 1.25), |p| p.with_scale(1.15));
        camp.fire(b.over(1.28), BRAZIER);
        for (x, z, turn) in [(side * 7.4, 9.0, side * 14.0), (side * 6.4, -10.6, side * 150.0)] {
            stand(&mut camp, "war_banner", [x, z], turn, (0.35, 5.0), |p| p.with_tint(tint(IRON)));
        }
    }
    strew(&mut camp, &mut j, 26, &["shield_litter", "spear_litter", "pelt", "spear_litter", "bone_pile"]);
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
        stand(&mut camp, key, round(a, RING_M + j(0.6)), a + turn + j(14.0), (r, 1.5), |p| p);
    }
    for (x, z, turn, size) in [
        (-8.6, -5.0, 60.0, 1.7),
        (-3.2, -9.0, 20.0, 1.7),
        (3.4, -10.4, -20.0, 1.6),
        (9.0, -6.0, -62.0, 1.8),
        (-9.8, 0.4, 96.0, 1.5),
    ] {
        stand(&mut camp, "tent_canvas", [x, z], turn + j(12.0), (1.36 * f64::from(size), 1.4 * f64::from(size)), |p| {
            p.with_scale(size).with_tint(tint(HIDE))
        });
    }
    let drum = stand(&mut camp, "war_drum", [7.0, 0.6], 14.0, (1.2, 2.4), |p| p.with_tint(rgb(120, 96, 88)));
    camp.trod(drum, 3.0);
    let fire = stand(&mut camp, "campfire_ring", [0.6, -5.4], 0.0, (1.0, 0.9), |p| p.with_scale(1.3));
    camp.fire(fire.over(0.3), BEACON);
    camp.trod(fire, 5.5);
    stand(&mut camp, "antler_totem", [-6.0, 6.8], 10.0, (0.5, 3.8), |p| p.with_scale(1.25));
    stand(&mut camp, "gibbet_cage", [9.6, 5.4], -35.0, (0.9, 3.4), |p| p);
    for (x, z) in [(-3.4, -3.0), (4.4, -4.0), (-7.6, 5.2), (2.8, 7.8)] {
        camp.put("bone_pile", x, z, j(360.0), |p| p.with_scale(1.15));
    }
    for (x, z, turn) in [(-6.4, 11.4, -14.0), (6.0, 11.2, 22.0), (-8.2, -10.6, -130.0), (1.0, -14.2, 176.0)] {
        stand(&mut camp, "war_banner", [x, z], turn, (0.35, 5.0), |p| {
            p.with_roll_deg(turn.signum() * 6.0).with_tint(tint(BLOOD))
        });
    }
    for side in [-1.0, 1.0] {
        let b = stand(&mut camp, "gnoll_brazier", [side * 4.2, 12.4], 0.0, (0.55, 1.25), |p| p);
        camp.fire(b.over(1.12), BRAZIER);
    }
    stand(&mut camp, "supply_crates", [-5.6, -1.6], 48.0, (0.95, 1.4), |p| p.with_tint(tint(HIDE)));
    stand(&mut camp, "firewood_heap", [4.0, -6.8], 70.0, (1.05, 0.9), |p| p);
    strew(&mut camp, &mut j, 36, &["bone_pile", "spear_litter", "shield_litter", "bone_pile", "pelt", "spear_litter"]);
    camp.trod(camp.foot(0.0, 0.0), 11.0);
    camp.trod(camp.foot(0.0, 15.0), 6.5);
    camp.done(17.0, OWN_M)
}

/// The ground two camps fight over, between the ends of `lanes`: worn bare
/// where the ranks go up and down, wrecks and stakes to both sides of it,
/// and what the fallen left on it.
pub(super) fn field(lanes: &[Lane], h_at: &dyn Fn(f32, f32) -> f32) -> CampPlan {
    let mean = |end: fn(&Lane) -> [f32; 2]| {
        let sum = lanes.iter().map(end).fold([0.0; 2], |s, p| [s[0] + p[0], s[1] + p[1]]);
        sum.map(|v| v / lanes.len() as f32)
    };
    let (a, b) = (mean(|l| l.from), mean(|l| l.to));
    let half = flat::dist(a, b) * 0.5;
    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    let mut camp = Layout::new(mid, flat::yaw_to(a, b), h_at);
    let mut j = jitter(0xf1e1d);
    let mut z = -half;
    while z <= half {
        for x in [-8.0, 0.0, 8.0] {
            camp.trod(camp.foot(x + j(3.0), z + j(3.0)), 6.5);
        }
        z += 8.0;
    }
    // Wrecks, stakes and thorn along both edges, thickest at the middle.
    let pieces: [(&str, f64, f64); 5] = [
        ("stake_palisade", 1.44, 1.8),
        ("burned_cart_wreck", 1.75, 1.5),
        ("felled_abatis", 2.0, 1.6),
        ("stake_palisade", 1.44, 1.8),
        ("broken_fence", 1.0, 1.4),
    ];
    let mut n = 0;
    for side in [-1.0f32, 1.0] {
        for i in 0..11 {
            let along = (i as f32 - 5.0) * half * 0.17 + j(4.0);
            let across = side * (STRIP_M + 3.0 + (j(9.0)).abs() + (i as f32 - 5.0).abs() * 0.8);
            let (key, r, h) = pieces[(n * 2 + i) % pieces.len()];
            let foot = stand(&mut camp, key, [across, along], j(180.0), (r, h), |p| p);
            if key == "burned_cart_wreck" && i % 2 == 0 {
                camp.fire(foot.over(0.6), Burn { flame: 0.4, smoke: 1.8, intensity: 5.0, range: 10.0 });
            }
        }
        n += 1;
    }
    // Banners of both sides stand planted where a charge once got to.
    for i in 0..8 {
        let side = if i % 2 == 0 { -1.0f32 } else { 1.0 };
        let of_a = i < 4;
        let along = if of_a { -1.0 } else { 1.0 } * half * (0.12 + 0.2 * (i % 4) as f32) + j(3.0);
        let at = [side * (STRIP_M - 0.4 + j(1.6).abs()), along];
        stand(&mut camp, "war_banner", at, j(50.0), (0.35, 5.0), |p| {
            p.with_roll_deg(j(16.0)).with_tint(tint(if of_a { BLOOD } else { IRON }))
        });
    }
    // On the strip itself only what one walks over, thickest at the middle.
    const FALLEN: [&str; 6] =
        ["spear_litter", "shield_litter", "bone_pile", "spear_litter", "shield_litter", "spear_litter"];
    for i in 0..132 {
        let t = j(1.0) * 2.0;
        let along = t * (0.35 + 0.65 * t.abs()) * half * 0.9;
        let across = j(2.0 * STRIP_M + 8.0);
        camp.put(FALLEN[i % FALLEN.len()], across, along, j(360.0), |p| p.with_scale(1.05 + j(0.4)));
    }
    // Fires and feet have left no wild thing standing here.
    camp.done(f64::from(half), f64::from(half) + 12.0)
}

#[test]
fn the_ranks_find_no_solid_thing_in_their_way() {
    let lane = |x: f32| Lane { from: [x, -84.0], to: [x, 84.0], behind_m: 0.0 };
    let lanes: Vec<_> = [-9.0, -3.0, 3.0, 9.0].map(lane).into();
    let ground = |_: f32, _: f32| 0.0;
    let field = field(&lanes, &ground);
    let camps = [iron_tusk([0.0, -101.0], 0.0, &ground), blood_fang([0.0, 101.0], 180.0, &ground)];
    for plan in camps.iter().chain([&field]) {
        // The land loader brings only the habitats' props for the camps.
        for prop in &plan.props {
            assert!(super::HABITAT_PROP_FILES.iter().any(|f| f.0 == prop.key), "{} is not loaded", prop.key);
        }
        for s in &plan.solids {
            let on_the_way = s.foot[2].abs() < 84.0 + s.radius;
            let clear = s.foot[0].abs() - s.radius;
            assert!(!on_the_way || clear > 10.0, "{:?} reaches {clear:.1}", s.foot);
        }
    }
    // Both gates let four walk out side by side, and the middle is open.
    for camp in &camps {
        for s in &camp.solids {
            let ahead = (s.foot[2].abs() - 101.0).abs() < 16.0 && s.foot[2].abs() < 101.0;
            assert!(!ahead || s.foot[0].abs() - s.radius > 2.8, "{:?} stands in the gate", s.foot);
        }
    }
}
