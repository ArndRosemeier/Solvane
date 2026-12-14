//! Site selection for the first Saint Veyn circuit. Samples real ground before
//! construction. No world edits, actors, graphics device or save files.
use solvane_areas::{
    places::{story_parts, HabitatPocketPlan, PocketKinds},
    pockets::PocketPlan,
};
use solvane_game::land;
use std::sync::Arc;

#[test]
#[ignore = "slow: build Veridia and survey Saint Veyn's approach and cloister"]
fn veyn_survey() {
    let data = land::areas_dir().parent().unwrap().to_owned();
    let land = land::game_continent(&data, land::game_area().unwrap(), 8.).unwrap();
    let pockets = PocketPlan::load(&data, "veridia", &land).unwrap();
    let land = land.with_pockets(Arc::new(pockets));
    let kinds = PocketKinds::load(&data).unwrap();
    let parts = story_parts(&land, &kinds).unwrap();
    let habitat = HabitatPocketPlan::compile(&land, &parts, &kinds, &[]);
    let land = land.with_habitat_pockets(Arc::new(habitat));
    let place = |id: &str| land.map.places.iter().find(|p| p.id == id).unwrap();
    let abbey = place("blighted_abbey_of_saint_veyn");
    let [x, z] = abbey.at;
    let radius = abbey.footprint_m.unwrap();
    let distance = |[a, b]: [f32; 2]| (a - x).hypot(b - z);
    let height = |[a, b]: [f32; 2]| land.height(a, b);
    let wet = |[a, b]: [f32; 2]| land.water_level(a, b).is_some();
    println!(
        "Abbey {:?} radius {radius} elevation {:.2}",
        abbey.at,
        height(abbey.at)
    );

    // Project the centre onto each actual road segment. road_at only sees
    // nearby roads and cannot tell us where to start the approach.
    let mut road = (f32::INFINITY, "", [0., 0.]);
    for r in &land.roads {
        for span in r.line.windows(2) {
            let [a, b] = span[0];
            let (dx, dz) = (span[1][0] - a, span[1][1] - b);
            let d2 = dx * dx + dz * dz;
            if d2 == 0. {
                continue;
            }
            let t = (((x - a) * dx + (z - b) * dz) / d2).clamp(0., 1.);
            let p = [a + t * dx, b + t * dz];
            if distance(p) < road.0 {
                road = (distance(p), r.id.as_str(), p);
            }
        }
    }
    assert!(road.0.is_finite());
    // Direct bearings are diagnostics. A wet transect is not a route.
    for (name, p) in [
        ("wall", place("iron_quarantine_wall").at),
        ("ashbury", place("ashbury").at),
        (road.1, road.2),
    ] {
        let n = distance(p).ceil() as i32;
        let mut last = height(p);
        let mut step = 0_f32;
        let mut water = 0;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let q = [p[0] + t * (x - p[0]), p[1] + t * (z - p[1])];
            let h = height(q);
            step = step.max((h - last).abs());
            water += usize::from(wet(q));
            last = h;
        }
        println!(
            "Approach {name} {p:.1?} distance={n} wet={water} step={step:.2} yaw={:.1}",
            (x - p[0]).atan2(z - p[1]).to_degrees()
        );
    }

    // Local +v faces the glasshouse. Check a 36 x 36 m building envelope
    // and both margins of the pedestrian lanes, every metre.
    let mut dry = 0;
    for yaw in (0..360).step_by(45) {
        let (s, c) = (yaw as f32).to_radians().sin_cos();
        let loc = |u: f32, v: f32| [x + c * u + s * v, z + c * v - s * u];
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        let mut conflicts = 0;
        for u in -18..=18 {
            for v in -18..=18 {
                let p = loc(u as f32, v as f32);
                assert!(distance(p) <= radius);
                let h = height(p);
                lo = lo.min(h);
                hi = hi.max(h);
                if wet(p)
                    || land
                        .road_at(p[0], p[1])
                        .is_some_and(|r| r.distance <= r.width_m * 0.5 + 1.)
                {
                    conflicts += 1;
                }
            }
        }
        let mut step = 0_f32;
        for &(u, v, a, b) in &[
            (0, -38, 0, 15),
            (0, -15, -15, -15),
            (-15, -15, -15, 15),
            (-15, 15, 15, 15),
            (15, 15, 15, -15),
            (15, -15, 0, -15),
        ] {
            let n = i32::abs(a - u) + i32::abs(b - v);
            for edge in [-1., 0., 1.] {
                let point = |i: i32| {
                    loc(
                        (u + (a - u) * i / n) as f32 + if u == a { edge } else { 0. },
                        (v + (b - v) * i / n) as f32 + if v == b { edge } else { 0. },
                    )
                };
                for i in 1..=n {
                    let p = point(i);
                    if wet(p) {
                        conflicts += 1;
                    }
                    step = step.max((height(p) - height(point(i - 1))).abs());
                }
            }
        }
        println!("Site yaw={yaw} ground={lo:.2}..{hi:.2} step={step:.2} conflicts={conflicts} axis={:.2?}",[-38.,-24.,-18.,-15.,0.,15.,18.,24.,32.].map(|v|height(loc(0.,v))));
        if conflicts == 0 {
            dry += 1;
        }
    }
    assert!(dry > 0, "no dry candidate clear of roads");
}
