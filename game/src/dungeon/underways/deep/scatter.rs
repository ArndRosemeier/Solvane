//! Reuse the hollows' wall probe, route exclusion and material batches.
//! Seed by permanent chamber id so a new branch never moves old stock.
use super::{PieceKind, Warren};
use crate::dungeon::hollow::{lit, wall_group, BERTH_M};
use crate::dungeon::{Dress, Dressing};
use solvane_areas::noise::Rng;

pub(crate) fn dress(w: &Warren, d: &mut Dressing) {
    let mut occupied = lit(w);
    let own = d.places.len();
    crate::dungeon::landmarks::lanterncap::dress(w, d);
    for stand in &d.places[own..] {
        if let Some((at, _)) = stand.chamber.as_deref().and_then(|id| w.chamber_spot(id, stand.at).ok()) {
            occupied.push((at, BERTH_M));
        }
    }
    for piece in &w.file().pieces {
        let PieceKind::Chamber { size, .. } = &piece.kind else {
            continue;
        };
        let id = piece.id.as_str();
        // Keep landings, mechanisms, named set pieces, and the water itself
        // clear. Choose the group by the work once done in each room.
        let pair =
            match id {
                "dew_step" | "milk_vein" | "moth_nest" | "reed_gate" | "spore_rim"
                | "gill_throne" | "glassroot" => ["star_glass_cluster", "shelf_fungi"],
                "quench" | "wheel_pit" | "belt_room" | "stamping_hall" | "smelter"
                | "brass_flume" => ["wheelbarrow", "goblin_scrap_pile"],
                "tally_house" | "false_scales" | "oil_cellar" | "debtors_gate"
                | "cartographers_turn" => ["crate_prop", "flour_sacks"],
                "float_house" | "eel_pens" | "drowned_net" | "fisher_gate" | "last_ferry"
                | "salt_hook" => ["cask", "canvas_bundle"],
                "hinge" | "high_chain" | "gargoyle_roof" | "chain_court" | "loadstone"
                | "belfry" => ["fallen_column_drum", "broken_capital"],
                "ferry_toll" | "marble_street" | "law_court" | "east_toll" | "nine_fingers"
                | "tax_vault" => ["concord_milestone", "concord_column_drum"],
                "piston_hall" | "equaliser" | "bleed_valve" | "flood_works" | "hammer"
                | "waste_weir" => ["goblin_scrap_pile", "crate_prop"],
                _ => continue,
            };
        let seed = id.bytes().fold(w.file().seed, |s, b| {
            s.wrapping_mul(31).wrapping_add(b as u64)
        });
        let mut rng = Rng::new(seed);
        let phase = rng.range([0., 360.]);
        for side in 0..2 {
            let count = if side == 0 { 2 } else { 1 };
            let set: Vec<_> = (0..count)
                .map(|i| Dress {
                    chamber: None,
                    prop: pair[(side + i) % 2].into(),
                    at: [i as f32 * 1.53, i as f32 * 0.39],
                    yaw_deg: rng.range([-32., 32.]),
                    scale: rng.range([0.85, 1.08]),
                    draught_m: None,
                    up_m: 0.,
                    pitch_deg: 0.,
                    hung: false,
                    roll_deg: 0.,
                })
                .collect();
            for adjust in [0., 33., -33., 65., -65.] {
                let yaw = phase + 180. * side as f32 + adjust;
                if let Some((group, at)) =
                    wall_group(w, id, *size, &set, yaw, &occupied, &d.props)
                {
                    occupied.push((at, BERTH_M));
                    d.places.extend(group);
                    break;
                }
            }
        }
    }
}
