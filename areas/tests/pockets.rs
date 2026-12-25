//! Verifies `data/world/veridia/pockets.json` and deterministic road wayfinding
//! against the real baked Veridia [`Continent`]: every pocket is dry, clear of
//! roads/rivers/lakes/settlements/suncoast_patch, non-overlapping, gentle enough
//! for grounded props, deterministic, and preserves every road grade and river
//! descent invariant.

use solvane_areas::continent::{max_grade, Continent};
use solvane_areas::pockets::PocketPlan;
use solvane_areas::recipes::{placed_things, RegionRecipes};
use solvane_areas::world::{inside, polyline_distance, WorldMap};
use solvane_areas::Area;
use solvane_base::flat;
use std::sync::{Arc, OnceLock};

fn veridia_with_pockets() -> &'static (Continent, Arc<PocketPlan>) {
    static PAIR: OnceLock<(Continent, Arc<PocketPlan>)> = OnceLock::new();
    PAIR.get_or_init(|| {
        let data = solvane_base::repo::data();
        let map = WorldMap::load(&data, "veridia").expect("veridia map");
        let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").expect("patch"));
        // (Rivers keep to the map's channel beside what was placed there.)
        let mut recipes = RegionRecipes::flat(vec![None; map.regions.len()]);
        recipes.placed = placed_things(&data.join("world/veridia")).expect("placed things");
        let base = Continent::with_recipes(map, Some(patch), 32.0, recipes);
        let pockets = Arc::new(PocketPlan::load(&data, "veridia", &base).expect("pockets.json"));
        let c = base.with_pockets(pockets.clone());
        (c, pockets)
    })
}

const LANDMARKS: [&str; 3] = [
    "lighthouse_of_solarius",
    "iron_quarantine_wall",
    "three_arches_toll",
];

fn near_a_river(c: &Continent, p: [f32; 2], margin: f32) -> bool {
    c.river_at(p[0], p[1])
        .is_some_and(|r| r.distance < r.width_m * 0.5 + margin)
}

#[test]
#[ignore = "slow: 384 ms here, over the 100 ms fast-test limit"]
fn all_pockets_are_dry_clear_scenic_and_non_overlapping() {
    let (c, pockets) = veridia_with_pockets();
    let all = pockets.pockets.len();
    assert!(all >= 45, "only {all} pockets of the file were placed");
    let hero_count = pockets
        .pockets
        .iter()
        .filter(|p| p.spec.discoverable)
        .count();
    assert!(hero_count >= 37, "only {hero_count} discoverable pockets");

    // Every problem at once, not the first only.
    let mut fails: Vec<String> = Vec::new();
    macro_rules! check {
        ($ok:expr, $($msg:tt)+) => {
            if !$ok {
                fails.push(format!($($msg)+));
            }
        };
    }
    for (i, p) in pockets.pockets.iter().enumerate() {
        let [x, z] = p.spec.at;
        let reach = p.spec.radius_m * p.spec.aspect.max(1.0);
        // Outside suncoast_patch.
        check!(
            c.patch_at(x, z).is_none() && c.outside_patch(x, z) > reach + 10.0,
            "{}: too close to suncoast_patch (outside={:.1}, reach={reach:.1})",
            p.spec.id,
            c.outside_patch(x, z)
        );
        let by = p.spec.by.as_deref();
        // What stands at a landmark of the map (a lighthouse on its shore, a
        // toll at its bridge, a wall across its road) goes where the landmark is.
        let landmark = LANDMARKS.contains(&p.spec.id.as_str());
        // Dry and inland (unless it sits by the coast or the water on purpose).
        check!(
            landmark || by.is_some() || c.coast_distance(x, z) > reach + 25.0,
            "{}: too close to coast ({:.1} m)",
            p.spec.id,
            c.coast_distance(x, z)
        );
        let h = c.height(x, z);
        check!(
            h > if landmark { 1.0 } else { 2.0 }
                && c.water_level(x, z)
                    .map_or(true, |w| (by == Some("coast") && h > w + 6.0)
                        || (landmark && h > w + 1.0)),
            "{}: not dry land at ({x}, {z}) (h={h:.1}, water={:?})",
            p.spec.id,
            c.water_level(x, z)
        );
        // Clear of rivers & lakes (a bank pocket only keeps off the water itself).
        if let Some(r) = c.river_at(x, z) {
            let reach = if landmark || by == Some("water") {
                0.0
            } else {
                reach
            };
            check!(
                r.distance > r.width_m * 0.5 + reach + 8.0,
                "{}: overlaps river (dist={:.1}, need > {:.1})",
                p.spec.id,
                r.distance,
                r.width_m * 0.5 + reach + 8.0
            );
        }
        for l in &c.lakes {
            check!(
                !inside(&l.outline, [x, z])
                    && (by == Some("water")
                        || polyline_distance(&l.outline, [x, z], true) > reach + 15.0),
                "{}: overlaps lake {}",
                p.spec.id,
                l.id
            );
        }
        // Clear of road carriageways.
        if let Some(r) = c.road_at(x, z) {
            let min_clear = if p.spec.discoverable {
                r.width_m * 0.5 + reach + 15.0
            } else {
                r.width_m * 0.5 + 8.0
            };
            check!(
                landmark || r.distance > min_clear,
                "{}: too close to road (dist={:.1}, need > {min_clear:.1})",
                p.spec.id,
                r.distance
            );
        }
        // Clear of settlements and dungeon footprints.
        for place in &c.map.places {
            if matches!(place.kind.as_str(), "settlement" | "dungeon") {
                let fp = place.footprint_m.unwrap_or(50.0);
                let d = flat::dist([x, z], place.at);
                check!(
                    d > fp + reach + 10.0,
                    "{}: overlaps {} (d={d:.1}, need > {:.1})",
                    p.spec.id,
                    place.id,
                    fp + reach + 10.0
                );
            }
        }
        // Check terrain slope around pocket is gentle enough (no vertical cliffs).
        let center_slope = c.slope(x, z);
        let edge_slope = [
            c.slope(x + reach * 1.15, z),
            c.slope(x - reach * 1.15, z),
            c.slope(x, z + reach * 1.15),
            c.slope(x, z - reach * 1.15),
        ]
        .into_iter()
        .fold(0.0f32, f32::max);
        check!(
            // A cliff or cove pocket has the drop at its edge on purpose.
            (edge_slope < 0.70 || matches!(by, Some("coast" | "steep"))) && center_slope < 0.70,
            "{}: terrain slope too steep (center={center_slope:.2}, edge={edge_slope:.2}, h={h:.1}) at ({x}, {z})",
            p.spec.id
        );
        // Non-overlapping with every other pocket.
        for other in &pockets.pockets[i + 1..] {
            let d = flat::dist([x, z], other.spec.at);
            let need = reach + other.spec.radius_m * other.spec.aspect.max(1.0) + 12.0;
            check!(
                d > need,
                "{} and {} overlap (d={d:.1}, need > {need:.1})",
                p.spec.id,
                other.spec.id
            );
        }
    }
    assert!(
        fails.is_empty(),
        "{} problems:\n{}",
        fails.len(),
        fails.join("\n")
    );
}

#[test]
#[ignore = "slow: 429 ms here, over the 100 ms fast-test limit"]
fn pockets_preserve_road_grades_and_river_descent() {
    let (c, _) = veridia_with_pockets();
    for r in &c.rivers {
        for w in r.surface.windows(2) {
            assert!(w[1] <= w[0] + 1e-4, "{} rises", r.id);
        }
        for (k, p) in r.line.iter().enumerate().step_by(4) {
            if r.in_lake[k]
                || c.patch_at(p[0], p[1]).is_some()
                || c.coast_distance(p[0], p[1]) < 40.0
            {
                continue;
            }
            // (An island stands out of the middle of a broad reach.)
            if r.reach[k].isle > 0.0 {
                continue;
            }
            let h = c.height(p[0], p[1]);
            assert!(h < r.surface[k], "{} bed rose above surface at {p:?}", r.id);
        }
    }
    for r in &c.roads {
        let limit = max_grade(&r.class) + 0.01;
        for w in r.line.windows(2) {
            let (a, b) = (w[0], w[1]);
            if c.patch_at(a[0], a[1]).is_some()
                || c.patch_at(b[0], b[1]).is_some()
                || near_a_river(c, a, 14.0)
                || near_a_river(c, b, 14.0)
            {
                continue;
            }
            let ds = flat::dist(b, a);
            let g = (c.height(b[0], b[1]) - c.height(a[0], a[1])).abs() / ds;
            assert!(
                g <= limit,
                "{} grade broken at {a:?}: {:.1}% > {:.1}%",
                r.id,
                g * 100.0,
                limit * 100.0
            );
        }
    }
}

#[test]
#[ignore = "slow: 467 ms here, over the 100 ms fast-test limit"]
fn pockets_are_deterministic_and_taper_cleanly() {
    let data = solvane_base::repo::data();
    let map = WorldMap::load(&data, "veridia").unwrap();
    let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
    let c1 = Continent::new(map.clone(), Some(patch.clone()), 32.0);
    let p1 = PocketPlan::load(&data, "veridia", &c1).unwrap();
    let p2 = PocketPlan::load(&data, "veridia", &c1).unwrap();
    assert_eq!(p1.pockets.len(), p2.pockets.len());
    assert_eq!(p1.wayfinding.signposts.len(), p2.wayfinding.signposts.len());
    assert_eq!(
        p1.wayfinding.milestones.len(),
        p2.wayfinding.milestones.len()
    );
    for (a, b) in p1.pockets.iter().zip(p2.pockets.iter()) {
        assert_eq!(a.spec.id, b.spec.id);
        assert_eq!(a.center_y, b.center_y);
        // Outside radius * aspect * 1.25, shaping is strictly zero.
        let r = a.spec.radius_m * a.spec.aspect.max(1.0) * 1.25;
        let q = [a.spec.at[0] + r, a.spec.at[1]];
        assert_eq!(a.shape_height(q[0], q[1], 100.0), 100.0);
    }
}

#[test]
#[ignore = "slow: needs the shared Veridia with pockets (~0.4 s to build); over the 100 ms fast-test limit"]
fn wayfinding_signposts_and_milestones_are_valid_and_clear() {
    let (c, pockets) = veridia_with_pockets();
    let wf = &pockets.wayfinding;
    assert!(
        wf.signposts.len() >= 3,
        "expected wooden signposts at Veridia road forks, got {}",
        wf.signposts.len()
    );
    assert!(
        wf.milestones.len() >= 10,
        "expected Concord milestones along major roads, got {}",
        wf.milestones.len()
    );
    for s in &wf.signposts {
        assert!(!s.arms.is_empty(), "{} has no directional arms", s.id);
        assert!(c.patch_at(s.at[0], s.at[1]).is_none());
        assert!(
            c.road_at(s.at[0], s.at[1])
                .is_none_or(|r| r.distance >= r.width_m * 0.5 + 1.2),
            "{} stands inside a road carriageway",
            s.id
        );
        // A fork's post keeps well off a river; one set by hand (at a toll
        // bridge) may stand on its bank, but not in it.
        let by_hand = pockets
            .pockets
            .iter()
            .any(|p| s.id.starts_with(&format!("signpost_{}_", p.spec.id)));
        let off = if by_hand { 1.0 } else { 10.0 };
        if let Some(r) = c.river_at(s.at[0], s.at[1]) {
            let dry = r.distance - r.width_m * 0.5;
            assert!(dry > off, "{} stands {dry:.1} m from a river's edge", s.id);
        }
        for place in &c.map.places {
            if place.kind == "settlement" {
                let fp = place.footprint_m.unwrap_or(50.0);
                assert!(
                    flat::dist(s.at, place.at) >= fp,
                    "{} inside settlement {}",
                    s.id,
                    place.id
                );
            }
        }
    }
    for m in &wf.milestones {
        assert!(c.patch_at(m.at[0], m.at[1]).is_none());
        let rd = c
            .road_at(m.at[0], m.at[1])
            .expect("milestone near its road");
        assert!(
            rd.distance >= rd.width_m * 0.5 + 1.2 && rd.distance <= rd.width_m * 0.5 + 5.0,
            "{} verge distance out of range: {:.2} m (road width {:.1})",
            m.id,
            rd.distance,
            rd.width_m
        );
        assert!(
            c.river_at(m.at[0], m.at[1])
                .is_none_or(|r| r.distance > r.width_m * 0.5 + 10.0),
            "{} stands in a river",
            m.id
        );
    }
}
