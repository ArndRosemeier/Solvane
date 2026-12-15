//! Site selection for the first Saint Veyn circuit. Samples real ground before
//! walking the physical circuit. No world edits, actors, graphics device or save files.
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

    // The map's cut is a reservation, not a level pad. Its centre is
    // the end of Blight Road. Check the approach along the road, including
    // the Ashbury bend, rather than a straight line from the wall.
    let road = land
        .map
        .roads
        .iter()
        .find(|r| r.id == "blight_road")
        .unwrap();
    let index = |id: &str| road.line.iter().position(|p| *p == place(id).at).unwrap();
    let wall = index("iron_quarantine_wall");
    let town = index("ashbury");
    assert!(wall < town && town + 1 < road.line.len());
    assert_eq!(road.line.last(), Some(&abbey.at));
    // A conservative survey alarm. A one-metre height delta is not a
    // substitute for walking the final collision with the controller.
    let max_step = engine::prelude::Character::default().step_height;
    let measure = |path: &[[f32; 2]], half_width: f32| {
        let mut length = 0.;
        let mut step = 0_f32;
        let mut water = 0;
        for pair in path.windows(2) {
            let [a, b] = pair[0];
            let (dx, dz) = (pair[1][0] - a, pair[1][1] - b);
            let d = dx.hypot(dz);
            assert!(d > 0.);
            let n = d.ceil() as usize;
            length += d;
            for edge in [-half_width, 0., half_width] {
                let mut last = None::<f32>;
                for i in 0..=n {
                    let t = i as f32 / n as f32;
                    let p = [a + dx * t + edge * dz / d, b + dz * t - edge * dx / d];
                    let h = height(p);
                    assert!(h.is_finite());
                    if let Some(old) = last {
                        step = step.max((h - old).abs());
                    }
                    last = Some(h);
                    water += usize::from(wet(p));
                }
            }
        }
        assert_eq!(water, 0, "wet route {path:?}");
        assert!(step <= max_step, "abrupt rise {step} on {path:?}");
        (length, step, water)
    };
    for (name, line) in [
        ("wall to Ashbury", &road.line[wall..=town]),
        ("Ashbury to gate", &road.line[town..]),
    ] {
        let (length, step, water) = measure(line, road.width_m * 0.5);
        println!("Road {name} length={length:.2} step={step:.2} wet={water}");
    }
    let from = road.line[road.line.len() - 2];
    let (s, c) = (
        (x - from[0]) / distance(from),
        (z - from[1]) / distance(from),
    );
    // Looking along the last road segment, +u is left and +v is forward.
    let site = land.cloister().unwrap();
    assert!((site.yaw() - s.atan2(c).to_degrees()).abs() < 0.001);
    let loc = |uv| site.world(uv);
    let approach = loc([0., -20.]);
    let end = land.road_at(approach[0], approach[1]).unwrap();
    assert_eq!(land.roads[end.road].id, road.id);
    assert!(end.distance < 0.1);
    let mut lo = f32::INFINITY;
    let mut hi = f32::NEG_INFINITY;
    let mut cut = 0_f32;
    let mut fill = 0_f32;
    let level = height(abbey.at);
    // Check the final continent, after all water, road and habitat edits.
    // Every tread and the two underground rooms must clear the terrain.
    for u in -15..=15 {
        for half in 128..=234 {
            let v = half as f32 * 0.5;
            let p = loc([u as f32, v]);
            if let Some(deck) = site.crypt_floor(p[0], p[1]) {
                let ground = height(p);
                assert!(
                    distance(p) <= radius && !wet(p),
                    "wet or outside site {u} {v}"
                );
                assert!(
                    ground <= deck + 0.05,
                    "ground {ground} above tread {deck} at {u} {v}"
                );
            }
        }
    }
    // Only the road through the gate may cross either court.
    for [l, r, a, b] in solvane_areas::continent::veyn::Cloister::COURTS
        .into_iter()
        .chain(solvane_areas::continent::veyn::Cloister::DRAIN_LANE)
    {
        for u in l as i32..=r as i32 {
            for v in a as i32..=b as i32 {
                let p = loc([u as f32, v as f32]);
                assert!(
                    distance(p) <= radius && !wet(p),
                    "outside dry ground at {p:?}"
                );
                if let Some(r) = land.road_at(p[0], p[1]) {
                    if r.distance <= r.width_m * 0.5 + 1. {
                        assert!(
                            land.roads[r.road].id == road.id && u.abs() <= 3 && v <= 3,
                            "road collision {p:?}"
                        );
                    }
                }
                let h = height(p);
                assert!((h - level).abs() < 0.06, "raised paving {u} {v} {h}");
                lo = lo.min(h);
                hi = hi.max(h);
                cut += (h - level).max(0.);
                fill += (level - h).max(0.);
            }
        }
    }
    println!(
        "Court yaw={:.2} low={lo:.2} high={hi:.2} gate-level cut={cut:.0} fill={fill:.0}",
        s.atan2(c).to_degrees()
    );
    for v in [0., 3., 10., 17., 24., 31., 34.] {
        let row = [14., 7., 0., -7., -14.].map(|u| height(loc([u, v])));
        println!("Row {v} left to right {row:.2?}");
    }
    let entry = [0., 3.];
    let glass = [0., 31.];
    for (name, path) in [
        ("gate", &[[0., -20.], entry][..]),
        ("yard", &[entry, glass][..]),
        ("arcade", &[entry, [14., 3.], [14., 31.], glass][..]),
        (
            "dispensary",
            &[glass, [0.5, 50.], [-8., 50.], [-8., 31.], glass][..],
        ),
        (
            "nave",
            &[
                [14., 31.],
                [14., 37.],
                [13., 57.],
                [13., 37.],
                [8.2, 37.],
                [8.2, 31.],
            ][..],
        ),
        ("return", &[glass, [-7., 31.], [-7., 3.], entry][..]),
    ] {
        let points: Vec<_> = path.iter().copied().map(loc).collect();
        let (length, step, water) = measure(&points, 1.);
        println!("Lane {name} length={length:.1} step={step:.2} wet={water}");
    }
}
