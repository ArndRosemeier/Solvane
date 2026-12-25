//! What the Brass Quays land and load: groups of goods down the middle of
//! the quay, with a cart's width free on both sides. Each group is one
//! trade's, so a walker can tell the fishers' end from the foundry's.
use super::*;
use engine::settlement::town::dist_to_line;

/// How far apart groups stand along the quay, m, and the room round each.
const EVERY: f64 = 8.5;
const ROOM: f64 = 3.1;

/// File, offset along and across the quay, yaw, height above the quay.
type Thing = (&'static str, f32, f32, f32, f32);
const GROUPS: [&[Thing]; 5] = [
    // Salvage: what the sea gave back.
    &[
        ("sovereign/prop_anchor_bower.glb", -0.4, 0.2, 24., 0.),
        ("sovereign/prop_rope_coil.glb", 1.9, -0.7, 70., 0.),
        ("sovereign/prop_ship_bell.glb", 2.0, 0.9, 15., 0.),
    ],
    // Ship's stores.
    &[
        ("camps/prop_supply_crates.glb", -0.9, 0., 8., 0.),
        ("pockets/prop_barrel.glb", 1.2, 0.5, 40., 0.),
        ("pockets/prop_barrel.glb", 1.9, -0.3, 110., 0.),
        ("pockets/prop_flour_sacks.glb", 1.1, -1.1, 190., 0.),
    ],
    // Fuel for the foundries.
    &[
        ("pockets/prop_cordwood_rank.glb", -0.3, 0.3, 92., 0.),
        ("pockets/prop_wheelbarrow.glb", 1.9, -0.6, 210., 0.),
    ],
    // Scrap to be melted.
    &[
        ("pockets/prop_goblin_scrap_pile.glb", -0.5, 0., 130., 0.),
        ("sovereign/prop_ship_cannon_fallen.glb", 1.8, 0.6, 64., 0.),
    ],
    // Cloth and dry goods under canvas.
    &[
        ("pockets/prop_canvas_bundle.glb", -1., 0.4, 0., 0.),
        ("pockets/prop_crate.glb", 0.5, -0.4, 12., 0.),
        ("pockets/prop_crate.glb", 1.5, 0.5, 61., 0.),
        ("sovereign/prop_sea_chest.glb", -0.7, -1., 172., 0.),
    ],
];

pub(super) fn build(plan: &TownPlan, art: &mut Art, keep: &[Vec3]) -> EngineResult<()> {
    let Some(h) = &plan.harbour else {
        return Ok(());
    };
    let free = |x: f64, z: f64| {
        let far = |p: [f64; 2], m: f64| flat::dist(p, [x, z]) > m;
        plan.fixtures.iter().all(|f| far([f.x, f.z], ROOM))
            && keep.iter().all(|p| far([p.x as f64, p.z as f64], ROOM + 1.4))
            && h.piers.iter().all(|p| far([p.x0, p.z0], 6.5))
            && plan.streets.iter().all(|s| dist_to_line(&s.pts, x, z) > ROOM + 1.)
            // All of it on the quay itself, never on its ramp or its lip.
            && [(-2.6, 0.), (2.6, 0.), (0., -2.6), (0., 2.6)].iter().all(|(a, b)| h.floor(x + a, z + b) == Some(h.quay_y))
    };
    let mut walked = EVERY * 0.5;
    let mut turn = 0;
    for (a, b) in h
        .edge
        .windows(4)
        .step_by(2)
        .zip(h.back.windows(4).step_by(2))
    {
        let long = flat::dist([a[0], a[1]], [a[2], a[3]]);
        while walked < long {
            let t = walked / long;
            let mid = |i: usize| {
                let e = a[i] + (a[i + 2] - a[i]) * t;
                e + (b[i] + (b[i + 2] - b[i]) * t - e) * 0.46
            };
            let (x, z) = (mid(0), mid(1));
            walked += EVERY;
            if !free(x, z) {
                continue;
            }
            let yaw = flat::yaw_to([a[0], a[1]], [a[2], a[3]]) as f32;
            let spot = Place::new(x as f32, h.quay_y as f32, z as f32).with_yaw_deg(yaw);
            for &(file, along, across, own, up) in GROUPS[turn % GROUPS.len()] {
                let at = offset(spot, Vec3::new(across, up, along)).with_yaw_deg(yaw + own);
                art.prop(file, at)?;
            }
            turn += 1;
        }
        walked -= long;
    }
    Ok(())
}
