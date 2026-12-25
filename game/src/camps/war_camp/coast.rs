//! The war of the Sundered Coast: the Vanguard of Solkara under red and
//! gold cloth behind the old terrace walls, the Shattered Fang in scale huts
//! round a stone serpent, its lights green.

use super::*;

/// What the Fang dyes its banners with.
pub(super) const DEEP: [u8; 3] = [30, 74, 64];
pub(super) const SUN: [u8; 3] = [255, 142, 112];
pub(super) const CRIMSON: [u8; 3] = [168, 44, 34];
pub(super) const SHED: [u8; 3] = [96, 120, 88];

/// The Vanguard's camp: walls that were a vineyard's, shields along them.
pub(in crate::camps) fn vanguard(
    at: [f32; 2],
    yaw: f32,
    h_at: &dyn Fn(f32, f32) -> f32,
) -> CampPlan {
    let mut camp = Layout::new(at, yaw, h_at);
    let mut j = jitter(0x501 ^ at[0].to_bits() ^ at[1].to_bits());
    // Broken terrace walls for a ring, stakes where the stones ran out.
    let n = 15;
    for i in 0..n {
        let a = GATE_DEG + 5.0 + i as f32 * (350.0 - 2.0 * GATE_DEG) / (n - 1) as f32;
        if i % 4 == 2 {
            for off in [-6.0, 6.0] {
                stand(
                    &mut camp,
                    "stake_palisade",
                    round(a + off, RING_M),
                    a + off + 90.0 + j(3.0),
                    (1.44, 1.8),
                    |p| p,
                );
            }
        } else {
            stand(
                &mut camp,
                "terrace_wall",
                round(a, RING_M + 0.3),
                a + 180.0 + j(5.0),
                (2.0, 1.7),
                |p| p.with_scale(0.94),
            );
        }
    }
    let bowl = stand(&mut camp, "sun_bowl", [0.4, -5.3], 0.0, (0.8, 1.3), |p| {
        p.with_scale(1.35)
    });
    camp.fire(
        bowl.over(1.75),
        Burn {
            flame: 1.2,
            smoke: 2.4,
            intensity: 15.0,
            range: 24.0,
        },
    );
    camp.trod(bowl, 5.0);
    for (x, z, turn) in [(-8.2, -3.4, 76.0), (0.2, -10.2, 0.0), (8.4, -4.4, -70.0)] {
        let shade = stand(&mut camp, "sun_awning", [x, z], turn, (2.5, 3.0), |p| p);
        camp.trod(shade, 3.2);
    }
    for (key, x, z, turn, r, h) in [
        ("shield_rack", -8.9, 3.6, 78.0, 1.6, 2.0),
        ("shield_rack", 8.9, 3.4, -78.0, 1.6, 2.0),
        ("supply_crates", -4.9, -8.6, 20.0, 0.95, 1.4),
        ("supply_crates", 5.6, -9.0, -30.0, 0.95, 1.4),
        ("barrel", 8.2, 0.4, 0.0, 0.4, 0.9),
        ("barrel", 7.4, 0.9, 50.0, 0.4, 0.9),
        ("flour_sacks", -7.8, 0.6, 30.0, 0.7, 0.6),
        ("water_trough", 6.9, 6.7, 60.0, 0.8, 0.8),
        ("cordwood", 4.4, -7.0, 10.0, 1.0, 1.3),
    ] {
        stand(&mut camp, key, [x, z], turn, (r, h), |p| p);
    }
    let Banner(key, cloth, size) = banner(Outpost::VanguardWarCamp);
    for side in [-1.0, 1.0] {
        let b = stand(
            &mut camp,
            "sun_bowl",
            [side * 5.2, 11.2],
            0.0,
            (0.6, 1.3),
            |p| p,
        );
        camp.fire(b.over(1.3), BRAZIER);
        for (x, z, turn) in [
            (side * 7.2, 10.2, side * 14.0),
            (side * 4.2, -11.4, side * 165.0),
            (side * 11.0, -0.6, side * 90.0),
        ] {
            stand(&mut camp, key, [x, z], turn, (0.35, 4.4), |p| {
                p.with_scale(size).with_tint(tint(cloth))
            });
        }
    }
    strew(
        &mut camp,
        &mut j,
        16,
        &["spear_litter", "bedroll", "sun_shield", "crate"],
    );
    camp.trod(camp.foot(0.0, 0.0), 9.5);
    camp.trod(camp.foot(0.0, 14.0), 5.5);
    camp.done(17.0, OWN_M)
}

/// The Shattered Fang's camp: a ring of basalt teeth, all leaning in.
pub(in crate::camps) fn fang(at: [f32; 2], yaw: f32, h_at: &dyn Fn(f32, f32) -> f32) -> CampPlan {
    let mut camp = Layout::new(at, yaw, h_at);
    let mut j = jitter(0xfa6 ^ at[0].to_bits() ^ at[1].to_bits());
    camp.burns(Hue::Venom);
    let n = 17;
    for i in 0..n {
        let a = GATE_DEG + 4.0 + i as f32 * (352.0 - 2.0 * GATE_DEG) / (n - 1) as f32;
        let size = if i == 0 || i == n - 1 {
            1.25
        } else {
            0.86 + j(0.32)
        };
        // The point is on its front, and the front looks at the middle.
        stand(
            &mut camp,
            "fang_stone",
            round(a + j(3.0), RING_M + 0.5 + j(0.8)),
            a + 180.0 + j(16.0),
            (0.85, 3.6),
            |p| p.with_scale(size).with_pitch_deg(j(5.0)),
        );
    }
    let idol = stand(
        &mut camp,
        "serpent_idol",
        [0.3, -6.2],
        0.0,
        (2.0, 3.6),
        |p| p.with_scale(1.1),
    );
    camp.trod(idol, 6.0);
    for side in [-1.0, 1.0] {
        let bowl = stand(
            &mut camp,
            "serpent_bowl",
            [0.3 + side * 3.1, -4.0],
            side * 20.0,
            (0.5, 1.2),
            |p| p,
        );
        camp.fire(
            bowl.over(1.2),
            Burn {
                flame: 0.8,
                smoke: 1.6,
                intensity: 10.0,
                range: 17.0,
            },
        );
    }
    for (x, z, turn) in [
        (-8.3, -3.8, 66.0),
        (8.4, -3.6, -66.0),
        (-5.6, -9.4, 28.0),
        (6.2, -9.4, -30.0),
    ] {
        let hut = stand(&mut camp, "scale_hut", [x, z], turn, (2.1, 2.8), |p| {
            p.with_scale(0.96)
        });
        camp.trod(hut, 3.4);
    }
    for (key, x, z, turn, r, h) in [
        ("spear_litter", -8.6, 1.8, 30.0, 0.5, 1.0),
        ("bone_pile", -8.0, 4.4, 80.0, 0.8, 0.5),
        ("pelt", 8.6, 1.4, 95.0, 0.9, 1.5),
        ("pelt", 8.4, 3.8, 80.0, 0.9, 1.5),
        ("barrel", 7.6, 6.2, 0.0, 0.4, 0.9),
        ("cook_spit", -7.0, 6.6, 40.0, 1.0, 1.2),
    ] {
        stand(&mut camp, key, [x, z], turn, (r, h), |p| p);
    }
    let Banner(key, cloth, size) = banner(Outpost::FangWarCamp);
    for side in [-1.0, 1.0] {
        let b = stand(
            &mut camp,
            "serpent_bowl",
            [side * 4.6, 11.8],
            0.0,
            (0.5, 1.2),
            |p| p,
        );
        camp.fire(b.over(1.2), BRAZIER);
        for (x, z, turn) in [
            (side * 6.8, 10.6, side * 18.0),
            (side * 2.4, -11.2, side * 170.0),
        ] {
            stand(&mut camp, key, [x, z], turn, (0.35, 5.0), |p| {
                p.with_scale(size)
                    .with_roll_deg(side * 3.0)
                    .with_tint(tint(cloth))
            });
        }
    }
    strew(
        &mut camp,
        &mut j,
        24,
        &["bone_pile", "spear_litter", "bone_pile", "shield_litter"],
    );
    camp.trod(camp.foot(0.0, 0.0), 10.0);
    camp.trod(camp.foot(0.0, 15.0), 6.0);
    camp.done(17.0, OWN_M)
}

/// The columns of the spire road were twice a man round. The drums of one lie
/// as they came down, end to end, a hand deep in the turf.
pub(super) fn as_fallen(key: &str, p: Place) -> Place {
    let size = p.scale * 1.75;
    match key {
        "column_base" => p.with_scale(size * 0.9),
        "fallen_column" => {
            let [x, _, z] = flat::ahead(p.position.to_array(), p.yaw_degrees, -0.945 * size);
            let mut p = p.with_scale(size).with_pitch_deg(90.0);
            p.position = Vec3::new(x, p.position.y + 0.27 * size, z);
            p
        }
        _ => p,
    }
}

/// The three battlefields of the coast.
pub(super) fn ground_of(field: Field) -> Ground {
    match field {
        Field::Terraces => Ground {
            edge: &[
                ("terrace_wall", 2.0, 1.7),
                ("stake_palisade", 1.44, 1.8),
                ("terrace_wall", 2.0, 1.7),
                ("broken_fence", 1.0, 1.4),
            ],
            fallen: &[
                "sun_shield",
                "spear_litter",
                "shield_litter",
                "spear_litter",
                "bone_pile",
            ],
            marks: &[
                ("terrace_wall", 1.1, 2.2, 1.9),
                ("burned_cart_wreck", 1.0, 1.75, 1.5),
                ("terrace_wall", 1.0, 2.0, 1.7),
            ],
            mud: 0.1,
        },
        Field::Columns => Ground {
            edge: &[
                ("fallen_column", 1.8, 1.3),
                ("column_base", 0.95, 4.7),
                ("stake_palisade", 1.44, 1.8),
                ("column_base", 0.95, 4.7),
                ("terrace_wall", 2.0, 1.7),
            ],
            fallen: &["sun_shield", "spear_litter", "bone_pile", "spear_litter"],
            marks: &[
                ("fallen_column", 1.2, 2.1, 1.5),
                ("column_base", 1.25, 1.15, 5.8),
                ("fallen_column", 1.05, 1.8, 1.3),
            ],
            mud: 0.05,
        },
        _ => Ground {
            edge: &[
                ("fang_stone", 0.9, 3.6),
                ("pelt", 0.9, 1.5),
                ("stake_palisade", 1.44, 1.8),
                ("fang_stone", 0.9, 3.6),
            ],
            fallen: &[
                "bone_pile",
                "sun_shield",
                "spear_litter",
                "bone_pile",
                "sun_shield",
            ],
            marks: &[
                ("fang_stone", 1.35, 1.2, 4.8),
                ("scale_hut", 0.9, 2.1, 2.7),
                ("fang_stone", 1.2, 1.1, 4.3),
            ],
            mud: 0.1,
        },
    }
}
