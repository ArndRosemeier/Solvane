//! The war of the Ashen Marches: the Dawnwarden camp in white canvas round
//! a pyre that is never let go out, the Ossuary Court among headstones and
//! coffins, its lights blue and cold.

use super::*;

/// The Court's banners, and the cloth its dead lie under.
pub(super) const PALL: [u8; 3] = [92, 70, 138];
pub(super) const SHROUD: [u8; 3] = [84, 82, 92];
pub(super) const LINEN: [u8; 3] = [244, 240, 228];

/// The Dawnwarden inquisitors' camp.
pub(in crate::camps) fn dawnwarden(
    at: [f32; 2],
    yaw: f32,
    h_at: &dyn Fn(f32, f32) -> f32,
) -> CampPlan {
    let mut camp = Layout::new(at, yaw, h_at);
    let mut j = jitter(0xda3 ^ at[0].to_bits() ^ at[1].to_bits());
    let mut a = GATE_DEG;
    while a <= 360.0 - GATE_DEG + 0.1 {
        stand(
            &mut camp,
            "stake_palisade",
            round(a, RING_M),
            a + 90.0 + j(3.0),
            (1.44, 1.8),
            |p| p,
        );
        a += (360.0 - 2.0 * GATE_DEG) / 24.0;
    }
    // The pyre stands where others have a hearth, and nobody sits at it.
    let pyre = stand(&mut camp, "pyre", [0.4, -6.1], 90.0, (1.9, 1.6), |p| p);
    camp.fire(
        pyre.over(1.15),
        Burn {
            flame: 1.5,
            smoke: 3.0,
            intensity: 16.0,
            range: 24.0,
        },
    );
    camp.trod(pyre, 5.0);
    for (x, z, turn) in [
        (-9.2, -1.6, 90.0),
        (-8.1, -6.5, 62.0),
        (-2.9, -10.3, 0.0),
        (2.9, -10.3, 0.0),
        (8.2, -6.9, -58.0),
    ] {
        stand(&mut camp, "wall_tent", [x, z], turn, (2.38, 2.8), |p| {
            p.with_tint(tint(LINEN))
        });
    }
    stand(
        &mut camp,
        "watchtower",
        [10.0, 4.8],
        180.0,
        (1.9, 6.5),
        |p| p,
    );
    let bell = stand(
        &mut camp,
        "field_bell",
        [8.8, -1.0],
        78.0,
        (1.5, 2.8),
        |p| p,
    );
    camp.trod(bell, 3.0);
    for (key, x, z, turn, r, h) in [
        ("cordwood", 4.8, -7.4, 24.0, 1.0, 1.3),
        ("cordwood", -4.7, -7.2, 100.0, 1.0, 1.3),
        ("supply_crates", -9.4, 3.2, 84.0, 0.95, 1.4),
        ("supply_crates", -8.8, 5.6, 66.0, 0.95, 1.4),
        ("flour_sacks", -7.2, 3.6, 30.0, 0.7, 0.6),
        ("barrel", -7.4, 6.4, 0.0, 0.4, 0.9),
        ("barrel", -6.5, 6.9, 70.0, 0.4, 0.9),
        ("wheelbarrow", 4.4, -2.6, 130.0, 0.6, 0.8),
    ] {
        stand(&mut camp, key, [x, z], turn, (r, h), |p| p);
    }
    let Banner(key, cloth, size) = banner(Outpost::DawnwardenWarCamp);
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
            (side * 7.0, 10.0, side * 14.0),
            (side * 6.4, -10.6, side * 160.0),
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
        &["spear_litter", "bedroll", "shield_litter", "crate"],
    );
    camp.trod(camp.foot(0.0, 0.0), 9.5);
    camp.trod(camp.foot(0.0, 14.0), 5.5);
    camp.muddy(0.3);
    camp.done(17.0, OWN_M)
}

/// The Ossuary Court's camp: a burial ground that has been sent for.
pub(in crate::camps) fn ossuary(
    at: [f32; 2],
    yaw: f32,
    h_at: &dyn Fn(f32, f32) -> f32,
) -> CampPlan {
    let mut camp = Layout::new(at, yaw, h_at);
    let mut j = jitter(0x055 ^ at[0].to_bits() ^ at[1].to_bits());
    camp.burns(Hue::Cold);
    // Two rows of headstones for a wall, no two upright, and a coffin on
    // end wherever a stone was wanting.
    for (row, n) in [(0, 30), (1, 25)] {
        for i in 0..n {
            let a = GATE_DEG
                + 6.0
                + (i as f32 + 0.5 * row as f32) * (348.0 - 2.0 * GATE_DEG) / n as f32;
            let at = round(a + j(2.6), RING_M + 0.9 - 2.0 * row as f32 + j(0.7));
            if row == 0 && i % 6 == 2 {
                stand(
                    &mut camp,
                    "coffin",
                    at,
                    a + 180.0 + j(24.0),
                    (0.55, 2.0),
                    |p| p.with_scale(1.08),
                );
                continue;
            }
            let key = if i % 3 == 0 {
                "headstone_round"
            } else {
                "headstone"
            };
            let size = 1.25 + j(0.5);
            stand(&mut camp, key, at, a + j(26.0), (0.4, 1.2), |p| {
                p.with_scale(size)
                    .with_pitch_deg(j(26.0))
                    .with_roll_deg(j(18.0))
            });
        }
    }
    // Barrows with their mouths open: this is where they sleep.
    for (x, z, turn) in [(-8.4, -4.4, 60.0), (0.0, -9.7, 0.0), (8.4, -5.0, -60.0)] {
        let mouth = stand(&mut camp, "den_mouth", [x, z], turn, (2.3, 2.4), |p| {
            p.with_scale(2.3).with_tint(rgb(156, 122, 148))
        });
        camp.trod(mouth, 3.6);
    }
    // The book lies open in the middle, lit from below.
    let book = stand(&mut camp, "ledger", [0.6, -5.4], 0.0, (0.95, 1.6), |p| {
        p.with_scale(1.2)
    });
    camp.fire(
        book.over(0.16),
        Burn {
            flame: 0.5,
            smoke: 2.2,
            intensity: 11.0,
            range: 18.0,
        },
    );
    camp.trod(book, 5.0);
    for (key, x, z, turn, r, h) in [
        ("ash_jars", -4.6, -7.0, 30.0, 0.9, 0.9),
        ("ash_jars", 4.8, -8.0, 200.0, 0.9, 0.9),
        ("ash_jars", 8.6, 1.0, 100.0, 0.9, 0.9),
        ("coffin_open", -8.2, 1.4, 75.0, 1.1, 0.7),
        ("coffin_open", -7.2, 5.4, 110.0, 1.1, 0.7),
        ("coffin_open", 5.6, 6.0, -70.0, 1.1, 0.7),
        ("burned_cart_wreck", 9.0, 3.9, 30.0, 1.75, 1.5),
        ("gibbet_cage", -8.0, 7.6, 40.0, 0.9, 3.4),
    ] {
        stand(&mut camp, key, [x, z], turn, (r, h), |p| p);
    }
    let Banner(key, cloth, size) = banner(Outpost::OssuaryWarCamp);
    for side in [-1.0, 1.0] {
        let b = stand(
            &mut camp,
            "gnoll_brazier",
            [side * 4.6, 12.0],
            0.0,
            (0.55, 1.25),
            |p| p,
        );
        camp.fire(b.over(1.12), BRAZIER);
        for (x, z, turn) in [
            (side * 6.6, 11.0, side * 18.0),
            (side * 4.7, -10.6, side * 155.0),
        ] {
            stand(&mut camp, key, [x, z], turn, (0.35, 5.0), |p| {
                p.with_scale(size)
                    .with_roll_deg(side * 4.0)
                    .with_tint(tint(cloth))
            });
        }
    }
    strew(
        &mut camp,
        &mut j,
        34,
        &[
            "bone_pile",
            "bone_pile",
            "spear_litter",
            "bone_pile",
            "shield_litter",
        ],
    );
    camp.trod(camp.foot(0.0, 0.0), 10.0);
    camp.trod(camp.foot(0.0, 15.0), 6.0);
    camp.muddy(0.25);
    camp.done(17.0, OWN_M)
}

/// The three battlefields of the Marches.
pub(super) fn ground_of(field: Field) -> Ground {
    match field {
        Field::Ponds => Ground {
            edge: &[
                ("linen_rack", 2.6, 2.5),
                ("stake_palisade", 1.44, 1.8),
                ("linen_rack", 2.6, 2.5),
                ("broken_fence", 1.0, 1.4),
                ("coffin_open", 1.1, 0.7),
            ],
            fallen: &["shield_litter", "spear_litter", "bone_pile", "spear_litter"],
            marks: &[
                ("linen_rack", 1.15, 2.8, 2.7),
                ("water_trough", 1.2, 1.0, 0.8),
                ("wheelbarrow", 1.0, 0.6, 0.8),
            ],
            mud: 0.85,
        },
        Field::Pyres => Ground {
            edge: &[
                ("pyre", 1.9, 1.6),
                ("stake_palisade", 1.44, 1.8),
                ("pyre", 1.9, 1.6),
                ("ash_jars", 0.9, 0.9),
                ("cordwood", 1.0, 1.3),
            ],
            fallen: &[
                "bone_pile",
                "spear_litter",
                "shield_litter",
                "bone_pile",
                "spear_litter",
            ],
            marks: &[
                ("pyre", 1.3, 2.5, 2.0),
                ("ash_jars", 1.4, 1.3, 1.2),
                ("pyre", 1.2, 2.3, 1.9),
            ],
            mud: 0.35,
        },
        _ => Ground {
            edge: &[
                ("headstone", 0.7, 1.1),
                ("coffin_open", 1.1, 0.7),
                ("headstone_round", 0.7, 1.1),
                ("stake_palisade", 1.44, 1.8),
                ("headstone", 0.7, 1.1),
            ],
            fallen: &[
                "bone_pile",
                "shield_litter",
                "bone_pile",
                "spear_litter",
                "bone_pile",
            ],
            marks: &[
                ("field_bell", 1.25, 1.9, 3.5),
                ("fallen_cross", 1.2, 1.4, 2.0),
                ("field_bell", 1.1, 1.7, 3.1),
            ],
            mud: 0.2,
        },
    }
}
