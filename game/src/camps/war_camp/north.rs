//! The war of the far north: the Stoneborn Thanes behind slabs of slate as
//! tall as a house, everything in a giant's size; the Scalebound Broods
//! round a nest under a ship's sail, among blades of ice, their fires violet.

use super::*;

/// What either side dyes its banners with.
pub(super) const SOOT: [u8; 3] = [92, 104, 132];
pub(super) const DUSK: [u8; 3] = [148, 158, 255];
pub(super) const PELT: [u8; 3] = [82, 66, 54];
pub(super) const SAIL: [u8; 3] = [92, 104, 142];

/// The Thanes' camp.
pub(in crate::camps) fn thanes(at: [f32; 2], yaw: f32, h_at: &dyn Fn(f32, f32) -> f32) -> CampPlan {
    let mut camp = Layout::new(at, yaw, h_at);
    let mut j = jitter(0x7a4e ^ at[0].to_bits() ^ at[1].to_bits());
    // The slabs lean in on their props, their faces to the country.
    let n = 14;
    for i in 0..n {
        let a = GATE_DEG + 9.0 + i as f32 * (342.0 - 2.0 * GATE_DEG) / (n - 1) as f32;
        let size = 0.9 + j(0.16);
        stand(
            &mut camp,
            "slab_wall",
            round(a, RING_M + 1.3 + j(0.5)),
            a + j(7.0),
            (1.75, 3.6),
            |p| p.with_scale(size),
        );
    }
    // Two tusks over the gate, their points together.
    for side in [-1.0, 1.0] {
        stand(
            &mut camp,
            "mammoth_tusk",
            [side * 6.6, 13.4],
            side * 90.0,
            (1.0, 4.8),
            |p| p.with_scale(1.12),
        );
    }
    let bowl = stand(
        &mut camp,
        "giant_bowl",
        [0.3, -5.2],
        0.0,
        (1.15, 1.7),
        |p| p.with_scale(1.5),
    );
    camp.fire(
        bowl.over(1.75),
        Burn {
            flame: 1.6,
            smoke: 3.0,
            intensity: 18.0,
            range: 27.0,
        },
    );
    camp.trod(bowl, 6.0);
    for (x, z, turn) in [(-9.4, -4.8, 62.0), (9.6, -5.2, -62.0)] {
        let tent = stand(&mut camp, "hide_tent", [x, z], turn, (2.5, 3.4), |p| {
            p.with_scale(1.08)
        });
        camp.trod(tent, 4.2);
    }
    let horn = stand(&mut camp, "war_horn", [8.9, 4.4], -24.0, (1.7, 2.7), |p| p);
    camp.trod(horn, 3.4);
    let anvil = stand(
        &mut camp,
        "rune_anvil",
        [0.2, -11.2],
        0.0,
        (1.5, 2.0),
        |p| p.with_scale(0.46),
    );
    camp.trod(anvil, 4.0);
    for (key, x, z, turn, r, h, size) in [
        ("giant_hammer", -5.6, -9.9, 30.0, 1.1, 1.2, 1.0),
        ("cordwood", 4.6, -9.6, -28.0, 1.2, 1.6, 1.25),
        ("supply_crates", -9.6, 0.6, 80.0, 1.2, 1.7, 1.25),
        ("cook_spit", -8.6, 4.8, 50.0, 1.3, 1.6, 1.3),
        ("pelt", 10.6, 0.4, 88.0, 1.2, 1.9, 1.3),
        ("firewood_heap", 4.0, -6.8, 60.0, 1.1, 0.9, 1.0),
    ] {
        stand(&mut camp, key, [x, z], turn, (r, h), |p| p.with_scale(size));
    }
    let Banner(key, cloth, size) = banner(Outpost::ThaneWarCamp);
    for side in [-1.0, 1.0] {
        let b = stand(
            &mut camp,
            "giant_bowl",
            [side * 5.0, 10.4],
            0.0,
            (0.85, 1.15),
            |p| p,
        );
        camp.fire(b.over(1.15), BRAZIER);
        for (x, z, turn) in [
            (side * 4.4, -12.8, side * 165.0),
            (side * 11.8, -1.6, side * 90.0),
        ] {
            stand(&mut camp, key, [x, z], turn, (0.45, 6.2), |p| {
                p.with_scale(size).with_tint(tint(cloth))
            });
        }
    }
    strew(
        &mut camp,
        &mut j,
        14,
        &["bone_pile", "shield_litter", "bone_pile", "crate"],
    );
    camp.trod(camp.foot(0.0, 0.0), 10.0);
    camp.trod(camp.foot(0.0, 14.5), 6.0);
    camp.done(18.0, OWN_M)
}

/// The Broods' camp: no wall. Whoever would come over the ice is seen.
pub(in crate::camps) fn broods(at: [f32; 2], yaw: f32, h_at: &dyn Fn(f32, f32) -> f32) -> CampPlan {
    let mut camp = Layout::new(at, yaw, h_at);
    let mut j = jitter(0xb200 ^ at[0].to_bits() ^ at[1].to_bits());
    camp.burns(Hue::Rift);
    let n = 15;
    for i in 0..n {
        let a = GATE_DEG + 6.0 + i as f32 * (348.0 - 2.0 * GATE_DEG) / (n - 1) as f32;
        // Tallest behind, where the wind comes from.
        let back = 1.0 - (a - 180.0).abs() / 180.0;
        let size = 0.62 + 0.62 * back + j(0.22);
        stand(
            &mut camp,
            "ice_spire",
            round(a + j(4.0), RING_M + 1.0 + j(1.2)),
            j(360.0),
            (f64::from(1.35 * size), 4.0),
            |p| p.with_scale(size).with_pitch_deg(j(7.0)),
        );
    }
    // The nest, and the sail that keeps the wind off it.
    let nest = stand(&mut camp, "egg_nest", [0.2, -7.4], 0.0, (1.75, 1.6), |p| {
        p.with_scale(0.84)
    });
    camp.trod(nest, 5.5);
    camp.put("nest_sail", 0.2, -7.4, 0.0, |p| p.with_scale(1.2));
    for (x, z, turn) in [(-9.2, -2.8, 74.0), (9.4, -3.2, -74.0)] {
        let shade = camp.put("nest_sail", x, z, turn, |p| p.with_scale(0.72));
        camp.trod(shade, 3.4);
    }
    for (key, x, z, turn, r, h, size) in [
        ("cordwood", -9.6, -3.2, 80.0, 1.0, 1.3, 0.9),
        ("shield_rack", -10.2, 0.9, 86.0, 1.5, 2.0, 0.95),
        ("supply_crates", 9.8, -3.8, -60.0, 1.0, 1.4, 1.0),
        ("dragon_skull", -8.4, 4.6, 118.0, 1.7, 1.9, 0.5),
        ("egg_shell", 8.6, 3.2, 40.0, 0.7, 1.0, 1.1),
        ("egg_shell", 9.6, 5.4, 150.0, 0.6, 0.8, 0.85),
        ("supply_crates", 6.0, -10.6, 20.0, 1.0, 1.4, 1.0),
    ] {
        stand(&mut camp, key, [x, z], turn, (r, h), |p| p.with_scale(size));
    }
    let Banner(key, cloth, size) = banner(Outpost::BroodWarCamp);
    for side in [-1.0, 1.0] {
        let near = stand(
            &mut camp,
            "serpent_bowl",
            [0.2 + side * 4.4, -4.0],
            side * 20.0,
            (0.5, 1.2),
            |p| p,
        );
        camp.fire(
            near.over(1.2),
            Burn {
                flame: 0.8,
                smoke: 1.6,
                intensity: 10.0,
                range: 17.0,
            },
        );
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
            (side * 6.8, 10.8, side * 16.0),
            (side * 5.0, -11.8, side * 168.0),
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
        18,
        &["bone_pile", "spear_litter", "bone_pile", "shield_litter"],
    );
    camp.trod(camp.foot(0.0, 0.0), 9.0);
    camp.trod(camp.foot(0.0, 15.0), 6.0);
    camp.done(17.5, OWN_M)
}

/// The three battlefields of the north.
pub(super) fn ground_of(field: Field) -> Ground {
    match field {
        Field::Furrows => Ground {
            edge: &[
                ("ice_spire", 1.7, 4.4),
                ("stake_palisade", 1.44, 1.8),
                ("slab_wall", 1.9, 3.6),
                ("giant_hammer", 1.3, 1.2),
                ("stake_palisade", 1.44, 1.8),
            ],
            fallen: &[
                "spear_litter",
                "shield_litter",
                "bone_pile",
                "spear_litter",
                "claw_furrow",
                "shield_litter",
                "spear_litter",
                "bone_pile",
                "shield_litter",
                "spear_litter",
                "bone_pile",
                "spear_litter",
            ],
            marks: &[
                ("claw_furrow", 1.25, 2.6, 0.9),
                ("giant_hammer", 1.5, 2.2, 1.8),
                ("claw_furrow", 1.1, 2.4, 0.8),
            ],
            mud: 0.0,
        },
        Field::Mammoths => Ground {
            edge: &[
                ("slab_wall", 1.9, 3.6),
                ("mammoth_tusk", 1.0, 4.8),
                ("stake_palisade", 1.44, 1.8),
                ("burned_cart_wreck", 1.75, 1.5),
                ("mammoth_tusk", 1.0, 4.8),
            ],
            fallen: &[
                "bone_pile",
                "spear_litter",
                "shield_litter",
                "bone_pile",
                "spear_litter",
                "claw_furrow",
                "bone_pile",
                "spear_litter",
                "shield_litter",
                "spear_litter",
            ],
            marks: &[
                ("mammoth_bones", 1.15, 3.3, 2.8),
                ("mammoth_bones", 1.0, 2.9, 2.4),
                ("mammoth_bones", 1.05, 3.0, 2.5),
            ],
            mud: 0.0,
        },
        _ => Ground {
            edge: &[
                ("ice_spire", 1.7, 4.4),
                ("egg_shell", 0.9, 1.0),
                ("ice_spire", 1.7, 4.4),
                ("stake_palisade", 1.44, 1.8),
                ("egg_shell", 0.9, 1.0),
            ],
            fallen: &[
                "egg_shell",
                "spear_litter",
                "bone_pile",
                "shield_litter",
                "spear_litter",
                "bone_pile",
            ],
            marks: &[
                ("dragon_skull", 0.85, 2.6, 3.0),
                ("ice_spire", 1.5, 2.6, 7.0),
                ("egg_nest", 1.0, 2.0, 1.8),
            ],
            mud: 0.0,
        },
    }
}
