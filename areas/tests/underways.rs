//! Check the survey cut against the same floor, water and sight queries used in play.
use solvane_areas::dungeon::{PieceKind, Warren, MAX_FLOOR_GRADE};
use solvane_base::flat;

type Point = [f32; 3];

fn underways() -> Warren {
    Warren::load(
        &solvane_base::repo::data().join("dungeons"),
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
            let run = flat::dist(b, a);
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
    // (A crate stands on the jetty over Blackwater.)
    file.fittings.clear();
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

// A player can reach both junctions by either route before any gate
// opens, without swimming, solving the statue puzzle or jumping.
#[test]
fn the_first_visit_has_two_dry_routes_at_both_splits() {
    let w = underways();
    let pieces = &w.file().pieces;
    let centre = |id: &str| {
        let p = pieces.iter().find(|p| p.id == id).unwrap();
        let PieceKind::Chamber { at, .. } = p.kind else {
            panic!("{id} needs a floor")
        };
        at
    };
    let reachable = |start: &str, blocked: &[&str]| {
        let mut reached = vec![centre(start)];
        let mut walked = vec![];
        loop {
            let count = reached.len();
            for p in pieces {
                let PieceKind::Tunnel { points, .. } = &p.kind else {
                    continue;
                };
                if matches!(
                    p.id.as_str(),
                    "freight" | "hanging_stair" | "finger_lock" | "tide_cut"
                ) || blocked.contains(&p.id.as_str())
                {
                    continue;
                }
                let ends = [points[0], *points.last().unwrap()];
                // A side way may leave a passage in its middle.
                let on = |e: &Point, l: &[Point]| flat::to_line(*e, l[0], l[1]).0 < 1. && (l[0][1].min(l[1][1]) - 1.0..=l[0][1].max(l[1][1]) + 1.).contains(&e[1]);
                let branches = |e: &Point| walked.iter().any(|t: &&[Point]| t.windows(2).any(|l| on(e, l)));
                // Or start at a room's wall, on its floor.
                let in_room = |e: &Point| pieces.iter().any(|r| matches!(&r.kind, PieceKind::Chamber { at, size, .. }
                    if reached.contains(at) && (e[0] - at[0]).abs() < size[0] && (e[2] - at[2]).abs() < size[2] && (e[1] - at[1]).abs() < 0.5));
                if ends.iter().any(|e| reached.contains(e) || branches(e) || in_room(e)) {
                    if !walked.contains(&points.as_slice()) {
                        walked.push(points);
                    }
                    for e in ends {
                        if !reached.contains(&e) {
                            reached.push(e);
                        }
                    }
                }
            }
            if reached.len() == count {
                return reached;
            }
        }
    };
    let first = reachable("grate", &[]);
    for p in pieces {
        let PieceKind::Chamber { at, .. } = p.kind else {
            continue;
        };
        // The settling pool, the basin of the spring, lake, abyss and canals are volumes under the walk, the hoist a hole between two rooms, the grate a shaft with bars across it, and the three hidden rooms of the Heart lie behind ways that begin in a wall.
        if !matches!(
            p.id.as_str(),
            "settling_pool" | "dew_basin" | "blackwater_lake" | "abyss" | "strongroom" | "tide_landing" | "den_hoist" | "king_grate" | "ferry_canal" | "grand_canal" | "toll_canal" | "overseers_box" | "lost_stores" | "makers_cell"
                | "drop" | "drop_vault" | "drop_lake" | "rent_free"
        ) {
            assert!(first.contains(&at), "no dry return from {}", p.id);
        }
    }
    for blocked in ["wet_steps", "vat_ramp"] {
        assert!(
            reachable("grate", &[blocked]).contains(&centre("night_market")),
            "{blocked}"
        );
    }
    for blocked in ["slipway", "final_peal"] {
        let route = reachable("night_market", &[blocked]);
        assert!(
            route.contains(&centre("keeper")) && route.contains(&centre("heart")),
            "{blocked}"
        );
    }
}

#[test]
#[ignore = "slow: test both shoulders of every passage at walking resolution"]
fn the_deep_roads_are_dry_and_continuous_in_both_directions() {
    let w = underways();
    let mut broken = Vec::new();
    for piece in &w.file().pieces {
        let PieceKind::Tunnel { points, .. } = &piece.kind else {
            continue;
        };
        // (The way to the spring ends in its basin, ankle-deep; the diver's way and the drain of the lantern pit begin under water.)
        if matches!(piece.id.as_str(), "tide_cut" | "spring_way" | "divers_way" | "pit_drain") {
            continue;
        }
        let mut last = points[0][1];
        'path: for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
            let run = dx.hypot(dz);
            assert!((b[1] - a[1]).abs() <= run * MAX_FLOOR_GRADE);
            let steps = (run * 2.).ceil() as usize;
            for k in 0..=steps {
                let t = k as f32 / steps as f32;
                let [x, y, z] = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
                for side in [0., 0.6, -0.6] {
                    let x = x + side * dz / run;
                    let z = z - side * dx / run;
                    let floor = w.dry_floor_below([x, y + 1.5, z], 3.).unwrap_or(999.);
                    if (y - floor).abs() > 0.45
                        || (last - floor).abs() > 0.52
                        || w.open([x, floor + 3.4, z]) < 0.25
                    {
                        broken.push(format!(
                            "{} at ({x:.1}, {y:.2}, {z:.1}) floor {floor:.2}, last {last:.2}",
                            piece.id
                        ));
                        break 'path;
                    }
                    if side == 0. {
                        last = floor;
                    }
                }
            }
        }
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

#[test]
fn the_four_outlying_ladders_open_into_their_own_districts() {
    let w = underways();
    for (pin, label, route, district) in [
        ("aqueduct", "Lanterncap Wood", "cap_run", "lanterncap"),
        ("factory", "Rustworks", "inspection_walk", "drive"),
        ("well", "Below Market", "bell_stair", "night_market"),
        ("sea_cave", "Blackwater", "tide_cut", "net_pier"),
    ] {
        let entry = w
            .town_entries()
            .iter()
            .find(|e| e.pin == format!("underways_{pin}"))
            .unwrap();
        let [x, y, z] = entry.landing();
        let points = tunnel(&w, route);
        assert_eq!(points[0], [x, y, z]);
        assert!(w.wing_label([x, y + 1., z]).unwrap().contains(label));
        let path = if route == "tide_cut" {
            let stairs = tunnel(&w, "shore_stair");
            assert_eq!(points.last(), stairs.first());
            stairs
        } else {
            points
        };
        let ([a, b, c], _) = w.chamber_spot(district, [0., 0.]).unwrap();
        let &[u, v, t] = path.last().unwrap();
        assert_eq!([a, c], [u, t]);
        assert!((b - v).abs() < 0.4);
    }
}

#[test]
fn the_sea_cave_has_a_short_open_swim_between_two_visible_dry_shelves() {
    let w = underways();
    let points = tunnel(&w, "tide_cut");
    let [x, y, start] = points[0];
    let [_, _, end] = *points.last().unwrap();
    let pool = w
        .file()
        .pools
        .iter()
        .position(|p| p.id == "tide_pool")
        .unwrap();
    assert!(!w.flood(pool).spilled);
    for (a, b) in [(start, end), (end, start)] {
        assert!(w.clear_line([x, y + 1.6, a], [x, y + 1.6, b]));
        for u in [-1., 0., 1.] {
            assert!(w.dry_floor_below([x + u, y + 1., a], 2.).is_some());
        }
    }
    let mut swimming = 0;
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let run = a[2] - b[2];
        assert!((b[1] - a[1]).abs() <= run * MAX_FLOOR_GRADE);
        for k in 0..(2. * run) as usize {
            let t = k as f32 / (2. * run);
            let z = a[2] - t * run;
            let h = a[1] + t * (b[1] - a[1]);
            for u in [-0.6, 0., 0.6] {
                let x = x + u;
                let floor = w.floor_below([x, h + 1., z], 2.).unwrap();
                assert!((h - floor).abs() < 0.4);
                let surface = w.water_level(x, z).unwrap_or(floor).max(floor);
                if u == 0. && surface - floor > 1.8 {
                    swimming += 1;
                }
                assert!(w.open([x, surface + 2.6, z]) > 0.4);
            }
        }
    }
    // A real swim, with at most six metres either way to wading depth.
    assert!(
        (8..=24).contains(&swimming),
        "{} m submerged",
        swimming as f32 * 0.5
    );
}
