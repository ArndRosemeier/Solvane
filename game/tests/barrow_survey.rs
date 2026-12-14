//! Survey the authored mounds before installing a walk-in dungeon.
//! The baseline excludes the proposed cut, including on later reruns.
use solvane_areas::{
    dungeon::{build_single_attempt, DelveArchetype, DelveSpec},
    places::{story_parts, HabitatPocketPlan, PocketKinds},
    pockets::PocketPlan,
};
use solvane_game::{land, life_camps};
use std::sync::Arc;

#[test]
#[ignore = "slow: compare all three Barrow entrances on uncut Veridia"]
fn survey_barrow_mounds() {
    let data = land::areas_dir().parent().unwrap().to_owned();
    let base = land::continent(&data, "veridia", Some(land::game_area().unwrap()), 8.).unwrap();
    let pockets = Arc::new(PocketPlan::load(&data, "veridia", &base).unwrap());
    let field = &pockets
        .pockets
        .iter()
        .find(|p| p.spec.id == "mariners_barrow_field")
        .unwrap()
        .spec;
    let mut land = base.with_pockets(pockets.clone());
    let kinds = PocketKinds::load(&data).unwrap();
    let parts = story_parts(&land, &kinds).unwrap();
    let others = life_camps::story_keep_outs(&data, "veridia").unwrap();
    let mounds: Vec<_> = parts
        .iter()
        .filter(|p| p.kind == "barrow" && p.id.starts_with(&field.id))
        .collect();
    assert_eq!(mounds.len(), 3);
    for m in mounds {
        let dx = m.at[0] - field.at[0];
        let dz = m.at[1] - field.at[1];
        let yaw = dx.atan2(dz);
        let (s, c) = yaw.sin_cos();
        // Compare a cut near the crown with openings at the base of the mound.
        for inset in [5., 10., 14., 0.] {
            let at = [m.at[0] - s * inset, m.at[1] - c * inset];
            let spec = DelveSpec {
                id: "survey".into(),
                name: "Survey".into(),
                region: m.region.clone(),
                town: "valenport".into(),
                theme: "cistern".into(),
                // A stand-in for the shared walk-in yard and brow profile only.
                archetype: DelveArchetype::Cistern,
                levels: [6, 9],
                seed: 61302,
                at,
                yaw_deg: yaw.to_degrees().rem_euclid(360.),
            };
            let ground = land.height(at[0], at[1]);
            let cut = build_single_attempt(&spec, ground, spec.seed, 0).unwrap();
            let yard = cut.file().site.yard.at[1];
            land = land.with_dungeons(vec![Arc::new(cut)]);
            let habitat = HabitatPocketPlan::compile(&land, &parts, &kinds, &[]);
            land = land.with_habitat_pockets(Arc::new(habitat));
            let xz = |u: f32, v: f32| [at[0] + u * c + v * s, at[1] + v * c - u * s];
            let mut wet = 0;
            let mut road = 0;
            let mut other = f32::INFINITY;
            let mut cover = f32::INFINITY;
            let mut center = f32::INFINITY;
            for v in (-25..=145).step_by(2) {
                let half: i32 = if v < 45 { 8 } else { 55 };
                for u in (-half..=half).step_by(2) {
                    let [x, z] = xz(u as f32, v as f32);
                    wet += usize::from(land.water_level(x, z).is_some());
                    if v <= 25
                        && land
                            .road_at(x, z)
                            .is_some_and(|r| r.distance < 0.5 * r.width_m + 2.)
                    {
                        road += 1;
                    }
                    for p in &others {
                        if p.id != field.id {
                            other = other.min((x - p.at[0]).hypot(z - p.at[1]) - p.radius_m);
                        }
                    }
                    if v >= 45 {
                        // Surface relative to yard. Subtract the designed roof elevation for cover.
                        let rise = land.height(x, z) - yard;
                        cover = cover.min(rise);
                        if u.abs() <= 22 {
                            center = center.min(rise);
                        }
                    }
                }
            }
            let h = |v: i32| {
                let [x, z] = xz(0., v as f32);
                land.height(x, z)
            };
            let step = (-24..=4)
                .map(|v| (h(v) - h(v - 1)).abs())
                .fold(0., f32::max);
            println!("{} inset={inset} at={at:.2?} yaw={:.2} yard={yard:.2} step={step:.2} rise0={:.2} rise4={:.2} min_surface_above_yard={cover:.2} central={center:.2} wet={wet} road={road} other={other:.1} region={}",m.id,spec.yaw_deg,h(0)-yard,h(4)-yard,m.region);
            land.habitat_pockets = None;
            land.dungeons.clear();
        }
    }
}
