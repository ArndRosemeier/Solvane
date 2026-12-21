//! Check the survey cut against the same floor, water and sight queries used in play.
use solvane_areas::dungeon::{PieceKind, Warren, MAX_FLOOR_GRADE};
use std::path::Path;

type Point = [f32; 3];

fn underways() -> Warren {
    Warren::load(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../data/dungeons"),
        "underways",
    )
    .unwrap()
}

fn tunnel<'a>(w: &'a Warren, id: &str) -> &'a [Point] {
    let piece = w.file().pieces.iter().find(|p| p.id == id).unwrap();
    let PieceKind::Tunnel { points, .. } = &piece.kind else {
        panic!("{id} must be a tunnel")
    };
    points
}

// A dry, continuously supported floor with head and shoulder clearance in
// either direction. A straight line between room centres misses the folds.
fn walk(w: &Warren, mut start: Point, path: &[&str]) -> Point {
    let mut last = start[1];
    for id in path {
        let points = tunnel(w, id);
        assert_eq!(points[0], start, "{id} disconnected");
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let run = (b[0] - a[0]).hypot(b[2] - a[2]);
            assert!(
                (b[1] - a[1]).abs() <= run * MAX_FLOOR_GRADE,
                "{id} too steep"
            );
            let steps = run.ceil() as usize;
            for k in 0..=steps {
                let t = k as f32 / steps as f32;
                let [x, y, z] = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
                let floor = w
                    .dry_floor_below([x, y + 1.5, z], 3.)
                    .unwrap_or_else(|| panic!("{id} no dry floor at {x},{y},{z}"));
                assert!(
                    (floor - y).abs() < 0.4,
                    "{id} unexpected floor {floor} near {x},{y},{z}"
                );
                assert!(
                    (floor - last).abs() < 0.5,
                    "{id} step from {last} to {floor} at {x},{z}"
                );
                last = floor;
                for h in [1., 2.55, 3.4] {
                    assert!(
                        w.open([x, floor + h, z]) > 0.5,
                        "{id} cramped at {x},{floor},{z} + {h}"
                    );
                }
            }
        }
        start = *points.last().unwrap();
    }
    start
}

#[test]
fn the_ladders_reach_opposite_ends_of_the_split_channel() {
    let w = underways();
    let landing = |pin| {
        w.town_entries()
            .iter()
            .find(|e| e.pin == pin)
            .unwrap()
            .landing()
    };
    let market = landing("underways_market");
    let inn = landing("underways_inn");
    let split = walk(&w, market, &["runoff"]);
    assert_eq!(split, tunnel(&w, "low_channel")[0]);
    let court = walk(&w, tunnel(&w, "overflow")[0], &["overflow"]);
    assert_eq!(walk(&w, court, &["cask_run", "barrel_ramp"]), inn);
    assert!(w
        .wing_label([market[0], market[1] + 1., market[2]])
        .unwrap()
        .contains("Crooked Drains"));
    assert!(w
        .wing_label([inn[0], inn[1] + 1., inn[2]])
        .unwrap()
        .contains("Forgotten Cellars"));
}

#[test]
fn the_maintenance_walk_bypasses_the_pool_and_rejoins_the_shelf() {
    let w = underways();
    let split = tunnel(&w, "low_channel")[0];
    let loft = tunnel(&w, "overflow")[0];
    assert_eq!(walk(&w, split, &["low_channel", "shelf"]), loft);
    assert_eq!(walk(&w, split, &["maintenance"]), loft);
}

#[test]
fn the_pool_stays_shallow_and_off_the_walking_shelf() {
    let w = underways();
    let pool = &w.file().pools[0];
    let [x, z] = pool.at;
    assert!(!w.flood(0).spilled);
    let level = w.water_level(x, z).expect("water in the settling pool");
    let floor = w.floor_below([x, level + 1., z], 3.).unwrap();
    assert!((0.3..0.7).contains(&(level - floor)));
    let ([x, _, z], _) = w.chamber_spot("sluices", [0., 0.]).unwrap();
    assert!(w.water_level(x, z).is_none());
}

#[test]
fn the_inspection_walk_reaches_a_gantry_embedded_at_both_ends() {
    let w = underways();
    let court = *tunnel(&w, "overflow").last().unwrap();
    let end = walk(&w, court, &["inspection", "parapet"]);
    let span = &w.file().crossings[0];
    assert_eq!(end, span.to);
    assert_eq!(tunnel(&w, "parapet")[0], span.from);
    let mut file = w.file().clone();
    file.crossings.clear();
    let bare = Warren::new(file).unwrap();
    for [x, y, z] in [span.from, span.to] {
        let f = bare.floor_below([x, y + 1., z], 2.).unwrap();
        assert!((f - y).abs() < 0.25, "deck at {y} meets rock at {f}");
    }
    // Rock closes the space beside both rails before the tunnel opens to the void.
    for z in [span.from[2] - 4., span.to[2] + 4.] {
        for side in [-1., 1.] {
            let x = span.from[0] + side * (span.width_m * 0.5 + 0.3);
            assert!(
                bare.open([x, span.from[1] + 1., z]) <= 0.,
                "open flank at {x},{z}"
            );
        }
    }
    let eye = [
        span.from[0] - span.width_m * 0.5 + 0.67,
        span.from[1] + 1.6,
        (span.from[2] + span.to[2]) * 0.5,
    ];
    assert!(bare.floor_below(eye, 150.).is_none());
    assert_eq!(w.floor_below(eye, 2.), Some(span.from[1]));
}

#[test]
fn the_salt_cellar_has_a_dry_blind_bend_and_room_to_sidestep() {
    let w = underways();
    let loft = tunnel(&w, "overflow")[0];
    let [x, y, z] = walk(&w, loft, &["salt_run"]);
    let ([cx, floor, cz], yaw) = w.chamber_spot("salt_cellar", [0., 0.]).unwrap();
    assert_eq!([cx, cz, yaw], [x, z, 0.]);
    assert!((floor - y).abs() < 0.4);
    // The last turn allows a look down the attack lane. Stepping back
    // around it puts solid rock between the hunter and the apprentice.
    let eyes = [x, y + 1.5, z];
    assert!(w.clear_line(eyes, [-1540., -20.5, 3564.]));
    for dx in [-0.5, 0., 0.5] {
        let refuge = [-1540. + dx, -20.5, 3558.];
        assert!(!w.clear_line(eyes, refuge), "exposed at {refuge:?}");
        assert!(w.dry_floor_below(refuge, 3.).is_some());
    }
    // Both endpoints can be six metres from centre. Reserve another
    // 1.25 m for the full width of a hit, including the salt spill.
    for i in 0..48 {
        let (s, c) = (std::f32::consts::TAU * i as f32 / 48.).sin_cos();
        for r in [2., 4., 6., 7.25] {
            let [a, b] = [x + r * s, z + r * c];
            let f = w.dry_floor_below([a, y + 1.5, b], 3.).unwrap();
            assert!((f - y).abs() < 0.4, "uneven floor at {a},{b}");
            assert!(w.open([a, f + 2.55, b]) > 0.5, "cramped at {a},{b}");
            assert!(w.clear_line(eyes, [a, f + 1.5, b]), "blocked at {a},{b}");
        }
    }
}
