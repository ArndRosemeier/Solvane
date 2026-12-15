//! Site selection for Thornwall Estate (#481). Samples the real ground
//! between the King's Causeway and the Valen west of Wayfarer's Rest.
//! No world edits, actors, graphics device or save files.
use solvane_areas::{
    places::{on_any_farmland, story_parts, HabitatPocketPlan, PocketKinds},
    pockets::PocketPlan,
};
use solvane_game::land;
use std::sync::Arc;

#[test]
#[ignore = "slow: build Veridia and survey the Thornwall terrace"]
fn thornwall_survey() {
    let data = land::areas_dir().parent().unwrap().to_owned();
    let land = land::game_continent(&data, land::game_area().unwrap(), 8.).unwrap();
    let pockets = PocketPlan::load(&data, "veridia", &land).unwrap();
    let land = land.with_pockets(Arc::new(pockets));
    let kinds = PocketKinds::load(&data).unwrap();
    let parts = story_parts(&land, &kinds).unwrap();
    let habitat = HabitatPocketPlan::compile(&land, &parts, &kinds, &[]);
    let land = land.with_habitat_pockets(Arc::new(habitat));
    // One row per z, one column per x: height, then a flag.
    // ~ water, = road, f farmland, # slope over 0.35.
    let xs: Vec<f32> = (0..=20).map(|i| 1100. + i as f32 * 25.).collect();
    print!("     z\\x");
    for x in &xs {
        print!("{x:>7}");
    }
    println!();
    for j in 0..=22 {
        let z = -150. - j as f32 * 25.;
        print!("{z:>8}");
        for &x in &xs {
            let h = land.height(x, z);
            let flag = if land.water_level(x, z).is_some() {
                '~'
            } else if land
                .road_at(x, z)
                .is_some_and(|r| r.distance < r.width_m * 0.5 + 2.)
            {
                '='
            } else if on_any_farmland(&land, [x, z], 0.) {
                'f'
            } else if land.slope(x, z) > 0.35 {
                '#'
            } else {
                ' '
            };
            print!("{h:>6.1}{flag}");
        }
        println!();
    }
    for p in &land.map.places {
        let d = (p.at[0] - 1350.).hypot(p.at[1] + 430.);
        if d < 900. {
            println!("place {} {:?} {} at {d:.0} m", p.id, p.at, p.kind);
        }
    }
}

#[test]
#[ignore = "slow: build Veridia and measure the Thornwall estate on real terrain"]
fn thornwall_estate_ground() {
    use solvane_areas::continent::thornwall::{DEPTH, HALF_U, LANE, RISE, STEP_V, TOP_V};
    let data = land::areas_dir().parent().unwrap().to_owned();
    let land = land::game_continent(&data, land::game_area().unwrap(), 8.).unwrap();
    let pockets = PocketPlan::load(&data, "veridia", &land).unwrap();
    let land = land.with_pockets(Arc::new(pockets));
    let q = land.estate().expect("estate frame from the lane");
    println!("estate yaw {:.1} floor {:.2}", q.yaw(), q.floor());
    // Raw cut and fill: the land before the estate's grade.
    let mut wet = 0;
    let mut roads = 0;
    let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
    let mut u = -HALF_U - 12.;
    while u <= HALF_U + 12. {
        let mut v = -12.;
        while v <= DEPTH + 12. {
            let [x, z] = q.world([u, v]);
            wet += usize::from(land.water_level(x, z).is_some());
            if let Some(r) = land.road_at(x, z) {
                if r.distance < r.width_m * 0.5 + 1. && land.roads[r.road].id != LANE {
                    roads += 1;
                    println!("road {} at {u} {v}", land.roads[r.road].id);
                }
            }
            if u.abs() <= HALF_U && (0. ..=DEPTH).contains(&v) {
                let h = land.height(x, z) - q.floor();
                lo = lo.min(h);
                hi = hi.max(h);
            }
            v += 2.;
        }
        u += 2.;
    }
    println!("graded inside: low {lo:.2} high {hi:.2} wet {wet} roads {roads}");
    assert_eq!(wet, 0, "water inside or beside the estate");
    assert_eq!(roads, 0, "another road crosses the estate");
    assert!(lo > -0.01 && hi < RISE + 0.01);
    // Walk the lane, the drive and the stair between the terraces.
    let max_step = engine::prelude::Character::default().step_height;
    let mut last = None::<f32>;
    let mut worst = 0_f32;
    for i in 0..=200 {
        let v = -70. + i as f32 * (TOP_V + 20. + 70.) / 200.;
        let [x, z] = q.world([0., v]);
        let h = land.height(x, z);
        if let Some(l) = last {
            // The stair between the terraces is a ramp under the treads.
            if !(STEP_V - 1. ..TOP_V + 1.).contains(&v) {
                worst = worst.max((h - l).abs());
            }
        }
        last = Some(h);
    }
    println!("lane and drive: worst step {worst:.2} (stair {STEP_V}..{TOP_V})");
    assert!(worst < max_step);
    for p in &land.map.places {
        let [x, z] = p.at;
        if p.id != solvane_areas::continent::thornwall::SITE {
            let [pu, pv] = q.local(x, z);
            let gap = (pu.abs() - HALF_U).max((pv - DEPTH * 0.5).abs() - DEPTH * 0.5);
            assert!(gap > 60., "{} only {gap:.0} m from the wall", p.id);
        }
    }
}
