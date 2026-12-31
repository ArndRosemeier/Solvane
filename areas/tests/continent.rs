//! The continent's land holds to the world plan's rules (W1): lakes sit in
//! their land and hold their water, rivers only run downhill, roads keep
//! their grades and stay dry, and the Suncoast patch is set in unchanged.
//! Baked at 32 m, so the whole file runs in well under a second.

use solvane_areas::continent::{max_grade, Continent, District, COAST_FALL_M, MOUTH_GRADE};
use solvane_areas::world::{inside, polyline_distance, WorldMap};
use solvane_areas::Area;
use solvane_base::flat;
use std::sync::{Arc, OnceLock};

fn veridia() -> &'static Continent {
    static C: OnceLock<Continent> = OnceLock::new();
    C.get_or_init(|| {
        let data = solvane_base::repo::data();
        let map = WorldMap::load(&data, "veridia").expect("map");
        let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").expect("patch"));
        // The regions' recipes as the game has them (their relief shapes the
        // land), without the game's landforms (mesas).
        let mut recipes =
            solvane_areas::recipes::RegionRecipes::load(&data, "veridia", &map, |_| {
                Arc::new(Cone) as Arc<dyn solvane_areas::recipes::Landform>
            })
            .expect("recipes");
        recipes.landforms = vec![None; map.regions.len()];
        recipes.minis = vec![None; map.regions.len()];
        Continent::with_recipes(map, Some(patch), 32.0, recipes)
    })
}

fn near_a_river(c: &Continent, p: [f32; 2], margin: f32) -> bool {
    c.river_at(p[0], p[1])
        .is_some_and(|r| r.distance < r.width_m * 0.5 + margin)
}

#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn lakes_sit_in_their_land() {
    let c = veridia();
    for (i, l) in c.lakes.iter().enumerate() {
        let land = c.lake_level_from_land(i);
        assert!(
            (l.level - land).abs() < 2.0,
            "{}: map level {} but the land allows {land:.1}",
            l.id,
            l.level
        );
    }
}

#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn lakes_hold_their_water() {
    let c = veridia();
    for l in &c.lakes {
        for p in &l.outline {
            // Points a few metres outside the shore, all round.
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let q = [p[0] + 8.0 * a.cos(), p[1] + 8.0 * a.sin()];
                if inside(&l.outline, q)
                    || polyline_distance(&l.outline, q, true) < 5.0
                    || near_a_river(c, q, 12.0)
                {
                    continue; // in the lake, on its edge, or where a river comes in or goes out
                }
                let h = c.height(q[0], q[1]);
                assert!(
                    h >= l.level - 0.05,
                    "{}: the shore at {q:?} is {h:.2}, under the water at {:.2}",
                    l.id,
                    l.level
                );
            }
        }
    }
}

#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn rivers_run_downhill_and_hold_water() {
    let c = veridia();
    for r in &c.rivers {
        for w in r.surface.windows(2) {
            assert!(w[1] <= w[0] + 1e-4, "{} rises", r.id);
        }
        assert!(
            *r.surface.last().unwrap() >= 0.0,
            "{} ends under the sea",
            r.id
        );
        for (k, p) in r.line.iter().enumerate().step_by(3) {
            if r.in_lake[k]
                || r.reach[k].isle > 0.0
                || c.patch_at(p[0], p[1]).is_some()
                || c.coast_distance(p[0], p[1]) < 40.0
            {
                continue;
            }
            let h = c.height(p[0], p[1]);
            assert!(
                h < r.surface[k],
                "{}: the bed at {p:?} ({h:.2}) is not under the water ({:.2})",
                r.id,
                r.surface[k]
            );
        }
    }
}

/// Arnd, 2026-12-24: the rivers were "mostly same width and depths and there
/// are no brooks".
#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn rivers_change_along_their_course_and_brooks_run_to_them() {
    let c = veridia();
    let span = |v: &[f32]| {
        let mut v = v.to_vec();
        v.sort_by(f32::total_cmp);
        v[v.len() * 9 / 10] / v[v.len() / 10].max(0.01)
    };
    for r in c.rivers.iter().filter(|r| !r.brook && r.line.len() > 120) {
        let width: Vec<f32> = r.reach.iter().map(|r| r.width_m).collect();
        let depth: Vec<f32> = r.reach.iter().map(|r| r.depth_m).collect();
        let (w, d) = (span(&width), span(&depth));
        assert!(w > 1.3 && d > 1.5, "{}: widths vary {w:.2} fold, depths {d:.2}", r.id);
    }
    let brooks: Vec<_> = c.rivers.iter().filter(|r| r.brook).collect();
    let long: f32 = brooks
        .iter()
        .flat_map(|r| r.line.windows(2))
        .map(|w| flat::dist(w[0], w[1]))
        .sum();
    assert!(brooks.len() >= 40 && long > 30_000.0, "{} brooks, {long:.0} m", brooks.len());
    assert!(brooks.iter().all(|r| r.reach.iter().all(|r| r.width_m < 9.0)));
}

/// A brook lies in the land it was traced on: when the land under one has
/// changed, `game/examples/trace_brooks.rs` traces them anew.
#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn every_brook_runs_down_its_own_bed() {
    let c = veridia();
    let mut deep = vec![];
    for r in c.rivers.iter().filter(|r| r.brook) {
        for (k, p) in r.line.iter().enumerate().skip(1).step_by(2) {
            let Some(l) = c.water_level(p[0], p[1]) else {
                panic!("{} is dry at {p:?}", r.id);
            };
            // Its banks a few metres off are no canyon and no dam.
            let [a, b] = [r.line[k - 1], *p];
            let len = flat::dist(a, b).max(1e-3);
            let (nx, nz) = (-(b[1] - a[1]) / len, (b[0] - a[0]) / len);
            let off = r.reach[k].width_m * 0.5 + 5.0;
            for side in [-off, off] {
                let q = [p[0] + nx * side, p[1] + nz * side];
                let rise = c.height(q[0], q[1]) - l;
                if rise > 6.5 {
                    deep.push((r.id.clone(), q, rise));
                }
            }
        }
    }
    assert!(deep.is_empty(), "{} spots in canyons: {:?}", deep.len(), &deep[..deep.len().min(8)]);
}

#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn every_river_runs_into_the_sea_at_a_gentle_grade() {
    // A river reaching the sea never falls down the coast's last rise: the
    // Valen fell 11.6 m in 400 m at Valenport and drew as white water from
    // bank to bank (2026-12-11).
    let c = veridia();
    let sea = c.map.frame.sea_level_m;
    let mut checked = 0;
    for r in &c.rivers {
        let n = r.line.len();
        let m = r.line[n - 1];
        if r.brook || r.surface[n - 1] > sea + 0.01 || c.coast_distance(m[0], m[1]) >= r.width_m {
            continue;
        }
        checked += 1;
        let mut along = vec![0.0f32; n];
        for k in (0..n - 1).rev() {
            along[k] = along[k + 1] + flat::dist(r.line[k + 1], r.line[k]);
        }
        // The coast's last rise: the river up to the height it holds there.
        let top = (0..n)
            .rev()
            .find(|&k| along[k] >= COAST_FALL_M)
            .map_or(f32::MAX, |k| r.surface[k]);
        for k in (0..n).rev() {
            if r.surface[k] > top + 1e-3 {
                break;
            }
            let along = along[k];
            assert!(
                r.surface[k] <= sea + MOUTH_GRADE * along + 0.01,
                "{}: at {:?}, {along:.0} m from the sea, the water stands at {:.2}",
                r.id,
                r.line[k],
                r.surface[k]
            );
        }
    }
    assert!(checked >= 2, "only {checked} rivers reach the sea");
}

#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn every_river_is_held_by_its_banks() {
    // Beside the cut bank the land stands over the water, whatever a town's
    // pad or a road did to it, so the water window never spills a river into
    // the land beside it (Valenport's streets were under the Valen,
    // 2026-12-11).
    let c = veridia();
    let sea = c.map.frame.sea_level_m;
    let mut low = vec![];
    for (ri, r) in c.rivers.iter().enumerate() {
        for k in (1..r.line.len()).step_by(2) {
            let edge = r.reach[k].width_m * 0.5 + if r.brook { 1.3 } else { 6.0 };
            let past = if r.brook { [0.2, 1.4] } else { [0.5, 2.0] };
            let (a, b) = (r.line[k - 1], r.line[k]);
            // (Where a brook runs out its banks open into the other water's.)
            if r.brook && flat::dist(b, r.line[r.line.len() - 1]) < 34.0 {
                continue;
            }
            if r.in_lake[k] || r.surface[k] <= sea + 0.05 || c.patch_at(b[0], b[1]).is_some() {
                continue;
            }
            let len = flat::dist(b, a).max(1e-3);
            let across = [-(b[1] - a[1]) / len, (b[0] - a[0]) / len];
            for side in [-1.0, 1.0] {
                for d in past.map(|d| edge + d) {
                    let q = [b[0] + across[0] * side * d, b[1] + across[1] * side * d];
                    // The river as seen from there (a bend can bring it nearer).
                    let Some(n) = c.river_at(q[0], q[1]) else {
                        continue;
                    };
                    let water = n.surface;
                    if n.river != ri
                        || n.from_edge() < edge - r.reach[k].width_m * 0.5
                        || c.patch_at(q[0], q[1]).is_some()
                        || c.dungeon_at(q[0], q[1]).is_some()
                        || c.coast_distance(q[0], q[1]) < 40.0
                        || c.lakes.iter().any(|l| inside(&l.outline, q))
                    {
                        continue; // another river, the patch, a dungeon, the shore or a lake
                    }
                    let h = c.height(q[0], q[1]);
                    // (A brook's bank is a low one: a hand's breadth will do.)
                    if h < water + if r.brook { 0.05 } else { 0.1 } {
                        low.push(format!("{}: the bank at {q:?} is {h:.2}, the water beside it {water:.2}", r.id));
                    }
                }
            }
        }
    }
    assert!(low.is_empty(), "{} low banks:\n{}", low.len(), low.join("\n"));
}

#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn roads_keep_their_grades_and_stay_dry() {
    let c = veridia();
    let mut steep = vec![];
    for r in &c.roads {
        let limit = max_grade(&r.class) + 0.01;
        for w in r.line.windows(2) {
            let (a, b) = (w[0], w[1]);
            if c.patch_at(a[0], a[1]).is_some()
                || c.patch_at(b[0], b[1]).is_some()
                || near_a_river(c, b, 14.0)
                || near_a_river(c, a, 14.0)
            {
                continue; // the patch has its own road; bridges and fords span the rivers
            }
            let ds = flat::dist(b, a);
            let g = (c.height(b[0], b[1]) - c.height(a[0], a[1])).abs() / ds;
            if g > limit {
                steep.push(format!(
                    "{} climbs {:.1}% at {a:?} (limit {:.0}%), {:?}",
                    r.id,
                    g * 100.0,
                    limit * 100.0,
                    c.river_at(a[0], a[1]).map(|r| (r.brook, r.from_edge()))
                ));
            }
            if let Some(level) = c.water_level(b[0], b[1]) {
                let h = c.height(b[0], b[1]);
                assert!(h > level, "{} is under water at {b:?}", r.id);
            }
        }
    }
    assert!(steep.is_empty(), "{} steep spots:\n{}", steep.len(), steep.join("\n"));
}

#[test]
#[ignore = "slow: bakes Veridia and walks both lanes from Solkara Landing"]
fn the_ember_stair_and_bath_walk_reach_the_same_high_market() {
    let c = veridia();
    let pin = |id: &str| c.map.places.iter().find(|p| p.id == id).unwrap().at;
    let [x, z] = pin("solkara_landing");
    let landing = c.height(x, z);
    let [tx, tz] = pin("solkara");
    assert!(landing > c.map.frame.sea_level_m);
    assert!(c.height(tx, tz) > landing);
    for offset in [-6., 0., 6.] {
        assert!((c.height(x + offset, z) - landing).abs() < 0.05);
    }
    let [lx, lz] = pin("drowned_temple");
    assert!(c.height(lx, lz) < c.map.frame.sea_level_m);
    for id in ["ember_stair", "bath_walk"] {
        let road = c.map.roads.iter().find(|r| r.id == id).unwrap();
        for w in road.line.windows(2) {
            let [dx, dz] = [0, 1].map(|i| w[1][i] - w[0][i]);
            let length = dx.hypot(dz);
            let steps = length.ceil() as usize;
            for side in [-1.5, 0., 1.5] {
                let mut last = None;
                for i in 0..=steps {
                    let t = i as f32 / steps as f32;
                    let x = w[0][0] + dx * t + side * dz / length;
                    let z = w[0][1] + dz * t - side * dx / length;
                    let h = c.height(x, z);
                    assert!(c.water_level(x, z).is_none_or(|water| h > water));
                    if let Some(prev) = last {
                        let step: f32 = h - prev;
                        assert!(step.abs() < 0.45, "{id} at {x},{z} steps {step}");
                    }
                    last = Some(h);
                }
            }
        }
    }
}

#[test]
#[ignore = "slow: 420 ms here, over the 100 ms fast-test limit"]
fn every_crossing_is_over_its_river() {
    let c = veridia();
    for r in &c.roads {
        for (at, river) in &r.bridges {
            let n = c.river_at(at[0], at[1]).expect("a river under the bridge");
            assert_eq!(
                n.river, *river,
                "{}: the bridge at {at:?} is over another river",
                r.id
            );
            assert!(
                n.distance < n.width_m,
                "{}: the bridge at {at:?} is {:.0} m off its river",
                r.id,
                n.distance
            );
        }
    }
}

#[test]
#[ignore = "slow: 97 ms here, too close to the 100 ms fast-test limit"]
fn the_patch_is_set_in_unchanged_and_seamless() {
    let c = veridia();
    let data = solvane_base::repo::data();
    let area = Area::load(&data.join("areas"), "suncoast_patch").expect("patch");
    for p in [[0.0, 0.0], [-300.0, 200.0], [450.0, -450.0]] {
        assert_eq!(c.height(p[0], p[1]), area.height(p[0], p[1]));
    }
    // Across the patch's edge the ground climbs no more than just inside it.
    for k in 0..40 {
        let t = -500.0 + k as f32 * 25.0;
        let edges = [
            ([t, -499.5], [t, -500.5], [t, -498.5]),
            ([t, 499.5], [t, 500.5], [t, 498.5]),
        ];
        let sides = [
            ([-499.5, t], [-500.5, t], [-498.5, t]),
            ([499.5, t], [500.5, t], [498.5, t]),
        ];
        for (a, b, inner) in edges.into_iter().chain(sides) {
            let h = |p: [f32; 2]| c.height(p[0], p[1]);
            let (step, within) = ((h(a) - h(b)).abs(), (h(inner) - h(a)).abs());
            assert!(
                step < within * 2.0 + 0.1,
                "the ground steps {step:.2} m at the patch edge, {a:?} (inside {within:.2})"
            );
        }
    }
}

#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn region_weights_add_up() {
    let c = veridia();
    for k in 0..200 {
        let (x, z) = (
            -3500.0 + (k * 431 % 9000) as f32,
            -3900.0 + (k * 277 % 7000) as f32,
        );
        let s: f32 = c.regions_at(x, z).iter().map(|r| r.1).sum();
        assert!(
            (s - 1.0).abs() < 0.02,
            "weights add up to {s} at ({x}, {z})"
        );
    }
}

#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn the_sea_is_sea_and_the_land_is_land() {
    let c = veridia();
    let on_a_crossing = |at: [f32; 2]| {
        c.map
            .roads
            .iter()
            .flat_map(|r| r.crossings.iter())
            .any(|x| flat::dist(x.at, at) < 20.0)
    };
    for p in &c.map.places {
        if p.ground == "offshore" || on_a_crossing(p.at) {
            continue; // bridges stand over their river
        }
        let h = c.height(p.at[0], p.at[1]);
        let wet = c.water_level(p.at[0], p.at[1]).is_some_and(|l| l > h);
        if p.ground == "flooded" {
            assert!(wet && c.flood_level(p.at[0], p.at[1]).is_some(), "{} lost its pool", p.id);
        } else {
            assert!(!wet, "{} at {:?} is under water", p.id, p.at);
        }
    }
    let b = c.map.bounds;
    assert!(
        c.height(b[0] + 50.0, b[1] + 50.0) < -5.0,
        "the corner of the map is not sea"
    );
}

#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn one_can_walk_from_valenport_to_grom_vash() {
    let c = veridia();
    let at = |id: &str| c.map.places.iter().find(|p| p.id == id).expect("place").at;
    let way = c
        .route(at("valenport"), at("grom_vash"))
        .expect("a road from Valenport to Grom-Vash");
    let length: f32 = way.windows(2).map(|w| flat::dist(w[1], w[0])).sum();
    assert!(
        length > 6000.0 && length < 16000.0,
        "the way is {length:.0} m"
    );
    for p in &way {
        let h = c.height(p[0], p[1]);
        let wet = c.water_level(p[0], p[1]).is_some_and(|l| l > h);
        assert!(
            !wet || near_a_river(c, *p, 14.0),
            "the way is under water at {p:?}"
        );
    }
}

#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn paint_weights_add_up() {
    let c = veridia();
    for k in 0..100 {
        let (x, z) = (
            -2500.0 + (k * 613 % 7000) as f32,
            -3000.0 + (k * 389 % 5500) as f32,
        );
        let s: f32 = c.paint(x, z, &[]).iter().sum();
        assert!((s - 1.0).abs() < 1e-3, "paint adds up to {s} at ({x}, {z})");
    }
}

/// A cone landform: lets the region recipes be tested without Engine.
struct Cone;

impl solvane_areas::recipes::Landform for Cone {
    fn sample(
        &self,
        x: f32,
        z: f32,
        bias: &dyn Fn(f32, f32) -> f32,
    ) -> solvane_areas::recipes::LandformSample {
        let mass = 1.0 - (x - 4000.0).hypot(z - 3000.0) / 300.0 + bias(x, z);
        let mut s = solvane_areas::recipes::LandformSample {
            edge_m: mass * 300.0,
            ..Default::default()
        };
        if mass > 0.0 {
            s.rise = 40.0;
            s.top = 1.0;
        }
        s
    }
}

#[test]
#[ignore = "slow: 814 ms here, over the 100 ms fast-test limit"]
fn region_recipes_load_and_paint_their_own_sets() {
    use solvane_areas::recipes::{Palette, RegionRecipes, MAX_SETS};
    let data = solvane_base::repo::data();
    let map = WorldMap::load(&data, "veridia").expect("map");
    let recipes = RegionRecipes::load(&data, "veridia", &map, |_| {
        Arc::new(Cone) as Arc<dyn solvane_areas::recipes::Landform>
    })
    .expect("recipes");
    let crags = map
        .regions
        .iter()
        .position(|r| r.biome == "grom_vash_the_red_crags")
        .expect("crags");
    assert!(
        recipes.recipes[crags].is_some(),
        "the Red Crags have a recipe"
    );
    let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").expect("patch"));
    let p = patch.biome.ground.paint.as_ref().expect("painted");
    let first = [
        p.turf.clone(),
        p.verge.clone(),
        p.soil.clone(),
        p.field.clone(),
        p.road.clone(),
        p.bank.clone(),
    ];
    let mut palette = Palette::new(first, &recipes).expect("palette");
    // Caves wear their own rock: both sets are in the palette and on disk.
    let under = p.under_land.as_ref().expect("caves have their own rock");
    palette = palette.with_under_land(under).expect("cave sets");
    let [walls, floors] = palette.under_land.expect("placed");
    for i in [walls, floors] {
        let dir = data
            .join("../calibration/assets/textures")
            .join(&palette.sets[i].set);
        assert!(
            dir.join("albedo.png").exists(),
            "{} has its maps",
            dir.display()
        );
    }
    assert!(
        palette.sets[walls].strata.is_some(),
        "the cave walls are bedded"
    );
    assert!(palette.sets.len() <= MAX_SETS);
    let c = Continent::with_recipes(map, Some(patch), 32.0, recipes);
    // In the crags the ground is the region's own sets.
    let own = palette.roles[crags].expect("roles");
    let (x, z) = (3800.0, -2400.0);
    let w = c.paint(x, z, &palette.roles);
    assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-3);
    let mine: f32 = own
        .iter()
        .collect::<std::collections::BTreeSet<_>>()
        .iter()
        .map(|&&i| w[i])
        .sum();
    assert!(mine > 0.9, "Red Crags paint their own sets: {mine}");
}

#[test]
#[ignore = "slow: 99 ms here, too close to the 100 ms fast-test limit"]
fn gpu_scatter_parses_across_all_biomes() {
    use solvane_areas::recipes::RegionRecipes;
    let data = solvane_base::repo::data();
    let map = WorldMap::load(&data, "veridia").expect("map");
    let recipes = RegionRecipes::load(&data, "veridia", &map, |_| {
        Arc::new(Cone) as Arc<dyn solvane_areas::recipes::Landform>
    })
    .expect("recipes");

    let expected_biomes = [
        "oakhaven_the_pineward_march",
        "grom_vash_the_red_crags",
        "the_eastern_bloodsteppe",
    ];
    for id in expected_biomes {
        let rc = recipes
            .recipes
            .iter()
            .flatten()
            .find(|r| r.id == id)
            .unwrap_or_else(|| panic!("missing biome recipe {id}"));
        assert!(
            !rc.gpu_scatter.is_empty(),
            "biome recipe {id} should define gpu_scatter rules"
        );
        for spec in &rc.gpu_scatter {
            assert!(
                !spec.roles.is_empty(),
                "gpu_scatter rule in {id} has empty roles"
            );
        }
    }

    let patch = Area::load(&data.join("areas"), "suncoast_patch").expect("suncoast_patch");
    assert!(
        !patch.biome.gpu_scatter.is_empty(),
        "suncoast_downs should define gpu_scatter rules"
    );
    for spec in &patch.biome.gpu_scatter {
        assert!(
            !spec.roles.is_empty(),
            "gpu_scatter rule in suncoast_downs has empty roles"
        );
    }
}

#[test]
#[ignore = "slow: 1312 ms here, over the 100 ms fast-test limit"]
fn suncoast_fields_stand_by_the_roads_with_walls_round_them() {
    use solvane_areas::recipes::RegionRecipes;
    let data = solvane_base::repo::data();
    let map = WorldMap::load(&data, "veridia").expect("map");
    let recipes = RegionRecipes::load(&data, "veridia", &map, |_| {
        Arc::new(Cone) as Arc<dyn solvane_areas::recipes::Landform>
    })
    .expect("recipes");
    let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").expect("patch"));
    let c = Continent::with_recipes(map, Some(patch), 32.0, recipes);
    let sun = c
        .map
        .regions
        .iter()
        .position(|r| r.biome == "suncoast_downs")
        .expect("suncoast");
    // Along the roads through the Suncoast outside the patch, a good part
    // of the land beside them is field where a village is near, and none of
    // it where nobody lives to work it: a road alone grows no field.
    let farm = c.farm(sun).expect("the Suncoast farms");
    let (mut near, mut field) = (0, 0);
    for road in &c.roads {
        for p in road.line.iter().step_by(3) {
            if c.region_index(p[0], p[1]) != sun || c.outside_patch(p[0], p[1]) < 200.0 {
                continue;
            }
            for side in [-40.0f32, 40.0] {
                let (x, z) = (p[0] + side, p[1] + side * 0.5);
                let home = c.home_share(sun, farm, x, z);
                near += (home > 0.6) as usize;
                if c.field_at(x, z) > 0.5 {
                    assert!(home > 0.0, "a field at ({x}, {z}) with nobody near");
                    field += (home > 0.6) as usize;
                    assert!(c.grain_at(x, z) > 0.5, "barley stands in a field");
                    assert!(c.water_level(x, z).is_none(), "no field in the water");
                }
            }
        }
    }
    assert!(near > 20, "samples beside Suncoast roads: {near}");
    let share = field as f32 / near as f32;
    assert!(
        (0.15..0.8).contains(&share),
        "field share beside roads {share}"
    );
    // A tile by a farmed road has walls or hedges, each piece short and
    // clear of the road.
    let mut pieces = 0;
    for road in &c.roads {
        for p in road.line.iter().step_by(6) {
            if c.region_index(p[0], p[1]) != sun || c.outside_patch(p[0], p[1]) < 200.0 {
                continue;
            }
            for b in c.farm_bounds([p[0] - 128.0, p[1] - 128.0], [p[0] + 128.0, p[1] + 128.0]) {
                pieces += 1;
                let len = flat::dist(b.to, b.from);
                // Walls come in short pieces; hedgerow sections are about 4 m.
                let most = if b.wall { 4.0 } else { 5.5 };
                assert!(len < most, "a wall or hedge piece is short: {len}");
                let mid = [(b.from[0] + b.to[0]) * 0.5, (b.from[1] + b.to[1]) * 0.5];
                let rd = c.road_at(mid[0], mid[1]);
                assert!(
                    rd.is_none_or(|r| r.distance > r.width_m * 0.5 + 2.0),
                    "off the road"
                );
            }
        }
    }
    assert!(
        pieces > 50,
        "field walls and hedges by Suncoast roads: {pieces}"
    );
}

/// Arnd (2026-12-10): no big, completely flat regions; flats stay, but with
/// structure. In every region with a recipe, little of the land lies so
/// level that a 200 m square stays within 2 m of a plane (a tilt still
/// reads flat) and a 40 m one within 1 m (hummocks and banks are structure
/// too).
#[test]
#[ignore = "slow: 233 ms here, over the 100 ms fast-test limit"]
fn no_region_with_a_recipe_lies_dead_flat() {
    let c = veridia();
    let b = c.map.bounds;
    let n = c.map.regions.len();
    let (mut all, mut flat) = (vec![0u32; n], vec![0u32; n]);
    let mut x = b[0];
    while x < b[2] {
        let mut z = b[1];
        while z < b[3] {
            let r = c.regions_at(x, z)[0];
            let recipe = c.recipes.recipes.get(r.0).is_some_and(|r| r.is_some());
            if recipe
                && r.1 > 0.8
                && c.coast_distance(x, z) > 100.0
                && c.water_level(x, z).is_none()
                && c.lake_distance(x, z) > 250.0
                && c.outside_patch(x, z) > 100.0
            {
                // How far the land strays from its best plane over a square.
                let bumps = |step: f32| {
                    let mut pts = vec![];
                    for i in -2..=2 {
                        for j in -2..=2 {
                            let (u, v) = (i as f32, j as f32);
                            pts.push((u, v, c.height(x + u * step, z + v * step)));
                        }
                    }
                    let m = pts.iter().map(|p| p.2).sum::<f32>() / 25.0;
                    let gx = pts.iter().map(|p| p.0 * (p.2 - m)).sum::<f32>() / 50.0;
                    let gz = pts.iter().map(|p| p.1 * (p.2 - m)).sum::<f32>() / 50.0;
                    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
                    for p in &pts {
                        let e = p.2 - m - gx * p.0 - gz * p.1;
                        lo = lo.min(e);
                        hi = hi.max(e);
                    }
                    hi - lo
                };
                all[r.0] += 1;
                flat[r.0] += u32::from(bumps(50.0) < 2.0 && bumps(10.0) < 1.0);
            }
            z += 100.0;
        }
        x += 100.0;
    }
    for i in 0..n {
        if all[i] < 20 {
            continue;
        }
        let share = flat[i] as f32 / all[i] as f32;
        assert!(
            share < 0.15,
            "{}: {:.0}% of its land lies dead flat (give its recipe a `relief`)",
            c.map.regions[i].id,
            share * 100.0
        );
    }
}

/// Still water lies flat and stays where it is: every pool of a wet hollow
/// holds one level, and no ground next to it (another pool, a river, dry
/// land) lies below that level, so the water has nowhere to run (Arnd
/// 2026-12-10: a fen pool by the River Dusk tilted and ran downhill as a
/// stream out of nowhere). Sampled every metre over squares of the fen,
/// one of them by the Dusk where the land slopes to the river.
#[test]
#[ignore = "slow: 384 ms here, over the 100 ms fast-test limit"]
fn pools_lie_flat_and_hold_their_water() {
    let c = veridia();
    let mut pools = 0;
    let mut bad = vec![];
    for (cx, cz) in [(2321.0, 572.0), (1300.0, 2150.0), (1700.0, 1900.0)] {
        let n = 50;
        let at = |i: i32, j: i32| (cx + i as f32, cz + j as f32);
        let mut level = std::collections::HashMap::new();
        for j in -n..=n {
            for i in -n..=n {
                let (x, z) = at(i, j);
                if let Some(l) = c.pool_level(x, z) {
                    level.insert((i, j), l);
                }
            }
        }
        pools += level.len();
        for (&(i, j), &l) in &level {
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let q = (i + di, j + dj);
                if q.0.abs() > n || q.1.abs() > n {
                    continue;
                }
                let (x, z) = at(q.0, q.1);
                let leak = match level.get(&q) {
                    Some(m) => (m - l).abs() > 0.01,
                    None => c.height(x, z) < l - 0.01,
                };
                if leak && bad.len() < 10 {
                    let (px, pz) = at(i, j);
                    bad.push(format!(
                        "pool at ({px}, {pz}) level {l:.2}: ({x}, {z}) ground {:.2} water {:?}",
                        c.height(x, z),
                        c.water_level(x, z)
                    ));
                }
            }
        }
    }
    assert!(
        pools > 200,
        "only {pools} pool samples: the fen lost its pools"
    );
    assert!(bad.is_empty(), "pools that would run:\n{}", bad.join("\n"));
}

/// Every road bridge rests on its banks: both ends on the ground across the
/// deck's width, the deck over the water with room under it, and never
/// sunk into a bank along the way. Checked on the land as the game draws
/// it (dungeon sites carved in), for every bridge of the map.
#[test]
#[ignore = "slow: 421 ms here, over the 100 ms fast-test limit"]
fn every_bridge_rests_on_its_banks() {
    use solvane_areas::bridges::{ends_grounded, DECK_CLEARANCE_M, EASE_IN_M, UNDER_DECK_M};
    let base = veridia();
    let data = solvane_base::repo::data();
    let dungeons: Vec<_> = solvane_areas::dungeon::Warren::load_all(&data.join("dungeons"))
        .expect("dungeons")
        .into_iter()
        .map(Arc::new)
        .collect();
    let height = |x: f32, z: f32| {
        let h = base.height(x, z);
        dungeons.iter().fold(h, |h, d| d.shape_height(x, z, h))
    };
    // Every bridge the map names is built (crossings shared by two roads once).
    let mut marks: Vec<[f32; 2]> = vec![];
    for r in &base.map.roads {
        for x in r.crossings.iter().filter(|x| x.kind == "bridge") {
            if !marks.iter().any(|m| flat::dist(m, x.at) < 15.0) {
                marks.push(x.at);
            }
        }
    }
    assert_eq!(
        base.bridges.len(),
        marks.len(),
        "a bridge of the map was not built"
    );
    for b in &base.bridges {
        let name = format!(
            "{} bridge over the {} at {:?}",
            base.roads[b.road].id, base.rivers[b.river].id, b.crossing
        );
        if let Some(why) = ends_grounded(b.ends(), b.width_m, &height) {
            panic!("{name}: {why}");
        }
        let steps = (b.length() / 0.5) as usize;
        for i in 0..=steps {
            let d = i as f32 * 0.5;
            let p = b.deck_at(d);
            let ground = height(p[0], p[2]);
            // Never the deck's own surface (they z-fight and grass grows
            // through it, 2026-12-15): well below it past the seats, and
            // under it, across its width, everywhere.
            let inside = d >= EASE_IN_M && d <= b.length() - EASE_IN_M;
            let gap = if inside { UNDER_DECK_M * 0.9 } else { 0.0 };
            let (dx, dz) = {
                let q = b.deck_at((d + 0.5).min(b.length()));
                let r = b.deck_at((d - 0.5).max(0.0));
                let l = flat::dist(q, r).max(1e-3);
                ((q[0] - r[0]) / l, (q[2] - r[2]) / l)
            };
            for side in [-0.5f32, 0.0, 0.5] {
                let off = side * (b.width_m - 0.8);
                let (x, z) = (p[0] + dz * off, p[2] - dx * off);
                let g = height(x, z);
                assert!(
                    g <= p[1] - gap + 0.01,
                    "{name}: the ground at ({x:.1}, {z:.1}), {d:.1} m along, stands {:.2} m under the deck top (wants {gap:.2})",
                    p[1] - g
                );
            }
            if let Some(w) = base.water_level(p[0], p[2]).filter(|w| *w > ground) {
                assert!(
                    p[1] - w > DECK_CLEARANCE_M - 0.5,
                    "{name}: the deck is only {:.2} m over the water at {p:?}",
                    p[1] - w
                );
            }
        }
    }
}

/// A district's wall is painted in its own rock where another region with
/// a cliff set of its own blends in, never in a mix of both; off the
/// district the neighbour's rock takes over where it is the heavier.
#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn a_districts_wall_is_painted_in_its_own_rock_where_regions_blend() {
    use solvane_areas::recipes::{Palette, RegionRecipes, CLIFF};
    let data = solvane_base::repo::data();
    let c = veridia();
    let recipes = RegionRecipes::load(&data, "veridia", &c.map, |_| {
        Arc::new(Cone) as Arc<dyn solvane_areas::recipes::Landform>
    })
    .expect("recipes");
    let patch = Area::load(&data.join("areas"), "suncoast_patch").expect("patch");
    let p = patch.biome.ground.paint.as_ref().expect("painted");
    let first = [&p.turf, &p.verge, &p.soil, &p.field, &p.road, &p.bank].map(|s| s.clone());
    let palette = Palette::new(first, &recipes).expect("palette");
    let cliff_of = |r: usize| palette.roles.get(r).copied().flatten().map(|idx| idx[CLIFF]);
    let (mut walls, mut blends, mut mixed) = (0, 0, 0);
    let d = &c.districts[0];
    let own = cliff_of(d.region).expect("the district's region has a cliff set");
    let [x0, z0, x1, z1] = d.bbox;
    let mut x = x0;
    while x < x1 {
        let mut z = z0;
        while z < z1 {
            let others: Vec<usize> = c
                .regions_at(x, z)
                .iter()
                .filter(|(r, w)| *r != d.region && *w > 0.2)
                .filter_map(|(r, _)| cliff_of(*r))
                .filter(|&i| i != own)
                .collect();
            if !others.is_empty() && c.slope(x, z) > 1.2 {
                let w = c.paint(x, z, &palette.roles);
                let s = d.sample(x, z);
                if s.rise > 0.5 || s.shelter > 0.0 {
                    assert!(others.iter().all(|&i| w[i] <= 0.0), "another rock in the district's wall at {x:.0}, {z:.0}");
                    walls += usize::from(w[own] > 0.3);
                } else {
                    // The neighbour's rock counts where it leads: a wall is
                    // mostly of one rock, never half of each.
                    let theirs = others.iter().map(|&i| w[i]).fold(0.0, f32::max);
                    let (more, less) = (theirs.max(w[own]), theirs.min(w[own]));
                    mixed += usize::from(less > 0.7 * more && more > 0.1);
                    blends += usize::from(theirs > 0.02);
                }
            }
            z += 5.0;
        }
        x += 5.0;
    }
    assert!(walls > 30, "only {walls} steep points of the district where another rock blends in");
    assert!(blends > 3, "only {blends} steep points off the district that keep the neighbour's rock");
    assert!(mixed * 5 < blends, "{mixed} of {blends} steep points off the district are half of each rock");
}

/// On a district's blocks and under its scarps the stone is the district's
/// own, however the regions blend there; away from it the stone is dealt
/// out between the regions as before.
#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn a_districts_stone_is_its_own_wherever_regions_blend() {
    let c = veridia();
    for d in &c.districts {
        let [x0, z0, x1, z1] = d.bbox;
        let (mut own, mut blended, mut dealt) = (0, 0, 0);
        let (mut x, step) = (x0 + 5.0, 23.0);
        while x < x1 {
            let mut z = z0 + 5.0;
            while z < z1 {
                let s = d.sample(x, z);
                let others = c.regions_at(x, z).iter().any(|(r, w)| *r != d.region && *w > 0.02);
                if s.rise > 0.5 || s.shelter > 0.0 {
                    assert_eq!(c.stone_region(x, z), d.region, "at {x:.0}, {z:.0}");
                    own += 1;
                    blended += usize::from(others);
                } else {
                    assert_eq!(c.stone_region(x, z), c.scatter_region(x, z));
                    dealt += 1;
                }
                z += step;
            }
            x += step;
        }
        assert!(own > 1000 && dealt > 1000, "{own} of the district, {dealt} dealt out");
        assert!(blended > 50, "only {blended} points where another region blends in");
    }
}

/// Between two regions plants are dealt out from both, but not onto lava rock:
/// ferns and palms of the Verdant Rim stood between the Soot Glass Caldera's
/// glowing cracks. (That their scree is basalt too is a fast test in `recipes.rs`.)
#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn nothing_of_a_neighbour_grows_on_lava_rock() {
    let c = veridia();
    let recipe = |r: usize| c.recipes.recipes[r].as_ref().expect("a recipe");
    let (mut lava, mut kept_out) = (0, 0);
    for i in 0..300 {
        for j in 0..300 {
            let (x, z) = (-1000.0 + i as f32 * 20.0, 5000.0 + j as f32 * 20.0);
            let here = c.regions_at(x, z);
            if !here.iter().any(|&(r, w)| w >= 0.3 && recipe(r).ground.glows()) {
                assert_eq!(c.growing_region(x, z), c.scatter_region(x, z));
                continue;
            }
            assert!(recipe(c.growing_region(x, z)).ground.glows(), "at {x}, {z}");
            lava += 1;
            kept_out += usize::from(c.growing_region(x, z) != c.scatter_region(x, z));
        }
    }
    assert!(lava > 1000 && kept_out > 50, "{lava} on lava rock, {kept_out} kept out");
}

/// Level rock of a district away from its walls is turf with patches of
/// chalk; at a wall's lip the rock is bare. (A way up and a bench were
/// level bands of white, seen from a top.)
#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn level_rock_of_a_district_is_turf_and_its_lips_are_bare() {
    let c = veridia();
    for d in &c.districts {
        let [x0, z0, x1, z1] = d.bbox;
        let (mut level, mut bare, mut most, mut lips) = (0, 0.0, 0.0f32, 0);
        let (mut x, step) = (x0 + 3.0, 9.0);
        while x < x1 {
            let mut z = z0 + 3.0;
            while z < z1 {
                let h = c.height(x, z);
                let near = |e: f32| {
                    [(e, 0.0), (-e, 0.0), (0.0, e), (0.0, -e)].map(|(dx, dz)| c.height(x + dx, z + dz) - h)
                };
                let share = c.bare_share(x, z, h);
                if near(6.0).iter().any(|s| *s < -8.0) {
                    assert!(share > 0.99, "a lip at {x:.0}, {z:.0} is {share:.2} bare");
                    lips += 1;
                } else if [8.0, 6.0, 3.0].iter().flat_map(|e| near(*e)).all(|s| s.abs() < 1.0)
                    && !c.on_passage(x, z, 2.0)
                {
                    // (Three rings: a slot 4 m wide, 6 m off, lies between
                    // the points of one ring, and its lip is rightly bare.)
                    level += 1;
                    bare += share;
                    most = most.max(share);
                }
                z += step;
            }
            x += step;
        }
        assert!(lips > 200 && level > 2000, "{lips} lips, {level} level points");
        let mean = bare / level as f32;
        assert!(mean < 0.25, "level rock is {mean:.2} bare on average");
        assert!(most <= 0.7 + 1e-3, "level rock is {most:.2} bare somewhere");
    }
}

/// The Suncoast's district of chalk blocks (issue 656) stands on the real
/// map without burying anything that was there: roads, places, the
/// hand-built patch, rivers.
#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn the_suncoast_district_buries_no_road_place_or_patch() {
    let c = veridia();
    assert!(c.districts.iter().any(|d| c.map.regions[d.region].id == "suncoast_downs"));
    for d in &c.districts {
        a_district_buries_nothing(c, d);
    }
}

/// (Every region's district: the first was the Suncoast's, hence the names.)
fn a_district_buries_nothing(c: &Continent, d: &District) {
    let inside = |p: [f32; 2]| {
        p[0] > d.bbox[0] && p[0] < d.bbox[2] && p[1] > d.bbox[1] && p[1] < d.bbox[3]
    };
    let clear = |p: [f32; 2], what: &str| {
        let s = d.sample(p[0], p[1]);
        assert!(s.rise < 0.05, "{:.1} m of chalk on {what} at {p:?}", s.rise);
        assert!(c.rock_at(p[0], p[1]).is_none(), "rock hangs over {what} at {p:?}");
    };
    let mut checked = 0;
    for road in &c.map.roads {
        for w in road.line.windows(2) {
            let len = flat::dist(w[1], w[0]);
            for k in 0..=(len / 6.0) as usize {
                let t = (k as f32 * 6.0 / len).min(1.0);
                let p = [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t];
                if inside(p) {
                    clear(p, &road.id);
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 100, "only {checked} road points near the district");
    for place in c.map.places.iter().filter(|p| inside(p.at)) {
        let r = place.footprint_m.unwrap_or(30.0);
        for k in 0..24 {
            let a = k as f32 * std::f32::consts::TAU / 24.0;
            for share in [0.0, 0.5, 1.0] {
                let p = [place.at[0] + r * share * a.cos(), place.at[1] + r * share * a.sin()];
                clear(p, &place.id);
            }
        }
    }
    // The hand-built patch and a strip round it.
    for k in 0..=104 {
        let t = -520.0 + k as f32 * 10.0;
        for p in [[t, -520.0], [t, 520.0], [-520.0, t], [520.0, t]] {
            clear(p, "the patch's edge");
        }
    }
    // The district is there at all, and tall.
    let mut tall = 0.0f32;
    for k in 0..200 * 200 {
        let x = d.bbox[0] + (d.bbox[2] - d.bbox[0]) * ((k % 200) as f32 + 0.5) / 200.0;
        let z = d.bbox[1] + (d.bbox[3] - d.bbox[1]) * ((k / 200) as f32 + 0.5) / 200.0;
        let s = d.sample(x, z);
        tall = tall.max(s.rise);
        if s.rise > 0.5 {
            assert!(
                c.field_at(x, z) < 0.3,
                "a field on the chalk at {x:.0} {z:.0} ({:.0} m up)",
                s.rise
            );
        }
    }
    // Its scarps stand to a good part of the height its recipe asks for.
    let asked = c.recipes.recipes[d.region].as_ref().and_then(|r| r.district.as_ref()).expect("its recipe").rise_m[1];
    assert!(tall > asked * 0.64, "the tallest scarp is {tall:.0} m of {asked:.0}");
}

/// The Suncoast's tunnels can be used: a made one takes a rider (no step
/// in the floor, the rock well over a rider's head, a cart's width), a
/// natural one a walker, and each runs a good way under rock.
#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn the_suncoast_tunnels_take_a_rider_where_made_and_a_walker_where_natural() {
    use solvane_areas::continent::PassageKind;
    let c = veridia();
    let ways: Vec<_> = c.districts.iter().flat_map(|d| d.ways()).collect();
    let made = ways.iter().filter(|w| w.kind == PassageKind::Made).count();
    assert!(made >= 1 && ways.len() - made >= 2, "{made} made tunnels of {}", ways.len());
    for way in ways {
        let rider = way.kind == PassageKind::Made;
        let (least_wide, least_high) = if rider { (7.0, 6.5) } else { (3.0, 2.8) };
        // A rider's floor has no step in it; a walker takes what the ways
        // up and the gorge mouths ask of him.
        let grade = if rider { 0.35 } else { 0.6 };
        let mut roofed = 0.0;
        for (k, w) in way.line.windows(2).enumerate() {
            let len = flat::dist(w[1], w[0]);
            let (a, b) = (c.height(w[0][0], w[0][1]), c.height(w[1][0], w[1][1]));
            assert!(
                (b - a).abs() <= grade * len,
                "a step of {:.1} m in {len:.0} m at {:?}",
                b - a,
                w[1]
            );
            assert!(way.wide_m[k + 1] >= least_wide, "{:.1} m wide at {:?}", way.wide_m[k + 1], w[1]);
            if let Some((rock, rise)) = c.rock_at(w[1][0], w[1][1]) {
                let low = rock.spans().iter().map(|s| s[0]).fold(f32::MAX, f32::min);
                assert!(low - rise >= least_high, "headroom {:.1} m at {:?}", low - rise, w[1]);
                roofed += len;
            }
        }
        assert!(roofed >= 40.0, "only {roofed:.0} m of the way at {:?} is under rock", way.line[0]);
        // The day goes out inside (Arnd, 2026-12-18: daylight stood in the
        // far end of a tunnel): well in from the mouths the roof shuts the
        // sky out, 8 m or more over a walker; out in front of them it does not.
        let dark = way
            .line
            .iter()
            .filter(|p| c.roof_top(p[0], p[1]).is_some_and(|top| top - c.height(p[0], p[1]) >= 8.0))
            .count();
        assert!(dark >= 5, "only {dark} of {} steps of the way at {:?} are out of the daylight", way.line.len(), way.line[0]);
        for end in [way.line[0], way.line[way.line.len() - 1]] {
            assert!(c.roof_top(end[0], end[1]).is_none(), "no daylight at the way's end {end:?}");
        }
        // The roof counts from the mouth on, the same from wherever one
        // looks, and the day fades in under it (Arnd, 2026-12-18: a lit
        // stretch that ended in black and moved off as he walked in).
        let step = |p: &[f32; 2]| (c.rock_at(p[0], p[1]).is_some(), c.roof_top(p[0], p[1]));
        let unroofed = way.line.iter().filter(|p| matches!(step(p), (true, None))).count();
        assert_eq!(unroofed, 0, "steps under rock that the lighting takes for open, on the way at {:?}", way.line[0]);
    }
    // Under a bed that only juts from a wall one stands in daylight.
    let d = &c.districts[0];
    let (mut under_juts, mut dark) = (0, 0);
    for k in 0..600 * 600 {
        let (x, z) = (d.bbox[0] + (k % 600) as f32 * 5.0, d.bbox[1] + (k / 600) as f32 * 5.0);
        if x > d.bbox[2] || z > d.bbox[3] || c.rock_at(x, z).is_none() || c.on_passage(x, z, 12.0) {
            continue;
        }
        under_juts += 1;
        dark += c.roof_top(x, z).is_some() as usize;
    }
    assert!(under_juts > 500, "only {under_juts} points under jutting beds");
    assert!(dark * 10 < under_juts, "{dark} of {under_juts} points under jutting beds are shut from the sky");
}

/// The Suncoast district's rock over the land, sampled on the far land's
/// lattice of 4 m: per lattice column inside the district's box the land's
/// top, and the lattice rows that lie in rock above it (each not yet held).
struct RockLattice {
    origin: (i32, i32),
    size: (i32, i32),
    top: Vec<f32>,
    rows: std::collections::HashMap<(i32, i32), Vec<(i32, bool)>>,
    /// Where rock stands over the land: its top.
    crest: std::collections::HashMap<(i32, i32), f32>,
}

impl RockLattice {
    const STEP: f32 = 4.0;
    const AROUND: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

    fn of(c: &Continent, d: &District) -> RockLattice {
        let step = Self::STEP;
        let origin = ((d.bbox[0] / step).floor() as i32, (d.bbox[1] / step).floor() as i32);
        let size = (
            ((d.bbox[2] - d.bbox[0]) / step) as i32 + 2,
            ((d.bbox[3] - d.bbox[1]) / step) as i32 + 2,
        );
        let mut top = vec![0.0f32; (size.0 * size.1) as usize];
        let mut rows = std::collections::HashMap::new();
        let mut crest = std::collections::HashMap::new();
        for k in 0..size.1 {
            for i in 0..size.0 {
                let (x, z) = ((origin.0 + i) as f32 * step, (origin.1 + k) as f32 * step);
                let h = c.height(x, z);
                top[(k * size.0 + i) as usize] = h;
                let Some((rock, rise)) = c.rock_at(x, z) else {
                    continue;
                };
                let base = h - rise;
                if base + rock.top() > h {
                    crest.insert((i, k), base + rock.top());
                }
                let mut col = vec![];
                for s in rock.spans() {
                    let from = ((base + s[0]).max(h) / step).floor() as i32 + 1;
                    let to = ((base + s[1]) / step).ceil() as i32 - 1;
                    col.extend((from..=to).map(|n| (n, false)));
                }
                col.sort_unstable();
                col.dedup();
                if !col.is_empty() {
                    rows.insert((i, k), col);
                }
            }
        }
        let lattice = RockLattice { origin, size, top, rows, crest };
        let samples = lattice.samples();
        assert!(samples > 5_000, "only {samples} lattice points of rock over the land");
        lattice
    }

    fn samples(&self) -> usize {
        self.rows.values().map(Vec::len).sum()
    }

    fn land(&self, i: i32, k: i32) -> Option<f32> {
        (i >= 0 && k >= 0 && i < self.size.0 && k < self.size.1)
            .then(|| self.top[(k * self.size.0 + i) as usize])
    }

    /// The top of what stands at a point, as the sky sees it: the land, or
    /// the rock over it.
    fn sky(&self, i: i32, k: i32) -> f32 {
        let land = self.land(i, k).expect("inside the lattice");
        self.crest.get(&(i, k)).map_or(land, |c| c.max(land))
    }

    /// Is the lattice point solid: in the ground, or in rock over it?
    fn solid(&self, i: i32, k: i32, n: i32) -> bool {
        self.land(i, k).is_some_and(|h| h >= n as f32 * Self::STEP)
            || self.rows.get(&(i, k)).is_some_and(|col| col.iter().any(|r| r.0 == n))
    }

    /// Mark what `seed` holds, and what such rock holds in turn along the
    /// lattice's edges: all six, or only the four of its own level.
    fn hold(&mut self, level_only: bool, seed: impl Fn(&Self, i32, i32, i32) -> bool) {
        let mut open = vec![];
        for (&(i, k), col) in &self.rows {
            open.extend(col.iter().filter(|r| seed(self, i, k, r.0)).map(|r| (i, k, r.0)));
        }
        let mut next = open.clone();
        while let Some((i, k, n)) = next.pop() {
            let Some(at) = self.rows.get_mut(&(i, k)).and_then(|col| col.iter_mut().find(|r| r.0 == n))
            else {
                continue;
            };
            if at.1 {
                continue;
            }
            at.1 = true;
            next.extend(Self::AROUND.iter().map(|(a, b)| (i + a, k + b, n)));
            if !level_only {
                next.extend([(i, k, n + 1), (i, k, n - 1)]);
            }
        }
    }

    /// What lies on held rock is held, and what hangs from it (the low
    /// point of a chamber's roof is one body with the roof over it): up
    /// and down each column, and along its own level from there.
    fn stack(&mut self) {
        loop {
            let mut on = vec![];
            for (&(i, k), col) in &self.rows {
                for w in col.windows(2) {
                    if w[1].0 == w[0].0 + 1 && w[0].1 != w[1].1 {
                        on.push((i, k, if w[0].1 { w[1].0 } else { w[0].0 }));
                    }
                }
            }
            if on.is_empty() {
                return;
            }
            self.hold(true, |_, i, k, n| on.contains(&(i, k, n)));
        }
    }

    /// The lattice points of rock that are not held, in world metres.
    fn adrift(&self) -> Vec<(f32, f32, f32)> {
        let step = Self::STEP;
        let mut adrift = vec![];
        for (&(i, k), col) in &self.rows {
            for &(n, held) in col {
                if !held {
                    adrift.push((
                        (self.origin.0 + i) as f32 * step,
                        (self.origin.1 + k) as f32 * step,
                        n as f32 * step,
                    ));
                }
            }
        }
        adrift.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
        adrift
    }
}

/// Far land is drawn on a lattice of 4 m: rock is what a lattice point lies
/// in, and what joins two points is the edge between them. A jutting bed
/// that reaches the land only through a neck thinner than that, or that
/// juts less than a cell, came out as flakes along the rim (Arnd,
/// 2026-12-18: "current version still has floaters").
#[test]
#[ignore = "slow: samples the Suncoast district's rock on the far land's lattice"]
fn no_rock_of_the_suncoast_flakes_on_the_far_lattice() {
    let c = veridia();
    for d in &c.districts {
        no_rock_flakes(c, d);
    }
}

fn no_rock_flakes(c: &Continent, d: &District) {
    let mut lattice = RockLattice::of(c, d);
    let samples = lattice.samples();
    // Held by the land: the lattice point under it or beside it is in the
    // ground. Held by rock that is held: along the lattice's edges.
    lattice.hold(false, |l, i, k, n| {
        let y = n as f32 * RockLattice::STEP;
        let own = l.land(i, k).expect("inside");
        y - RockLattice::STEP <= own
            || RockLattice::AROUND.iter().any(|(a, b)| l.land(i + a, k + b).is_some_and(|h| h >= y))
    });
    let adrift = lattice.adrift();
    if std::env::var("ADRIFT_LIST").is_ok() {
        println!("{samples} lattice points of rock");
        for a in &adrift {
            println!("flake {:.0} {:.0} {:.0}", a.0, a.1, a.2);
        }
    }
    assert!(
        adrift.is_empty(),
        "{} of {samples} lattice points of rock stand free, the first at {:?}",
        adrift.len(),
        adrift.first()
    );
}

/// A bed juts out of a wall: at its own level it reaches the land, straight
/// or through other rock of that level. Where the land was cut away after
/// the rule laid a bed (a cleft's mouth, a way up, a road's room), what the
/// rule left stood on the ground below instead, held from underneath:
/// needles on the rim, a post with a cap, a bar across two of them with a
/// window under it (Arnd, 2026-12-18: "clear remnants of cutting"). And no
/// rock is one lattice point thin where it juts: a finger or a bar.
#[test]
#[ignore = "slow: samples the Suncoast district's rock on the far land's lattice"]
fn no_rock_of_the_suncoast_is_a_needle_a_post_or_a_bar() {
    let c = veridia();
    for d in &c.districts {
        no_rock_is_a_needle(c, d);
    }
}

fn no_rock_is_a_needle(c: &Continent, d: &District) {
    let mut lattice = RockLattice::of(c, d);
    let samples = lattice.samples();
    lattice.hold(true, |l, i, k, n| {
        let y = n as f32 * RockLattice::STEP;
        RockLattice::AROUND.iter().any(|(a, b)| l.land(i + a, k + b).is_some_and(|h| h >= y))
    });
    // Rock lies on rock that a wall holds: a roof is one body to its top.
    lattice.stack();
    let posts = lattice.adrift();
    // Thin: nothing solid on either side of it, across or along, and air
    // over and under it: a finger, a bar. (With rock over it, it is the
    // haunch of an arch or the underside of a bed; on rock, it is that
    // rock's top, which the fins below look at.)
    let mut thin = vec![];
    for (&(i, k), col) in &lattice.rows {
        for &(n, _) in col {
            let across = lattice.solid(i - 1, k, n) || lattice.solid(i + 1, k, n);
            let along = lattice.solid(i, k - 1, n) || lattice.solid(i, k + 1, n);
            let open = !lattice.solid(i, k, n + 1) && !lattice.solid(i, k, n - 1);
            if !(across && along) && open {
                thin.push((
                    (lattice.origin.0 + i) as f32 * RockLattice::STEP,
                    (lattice.origin.1 + k) as f32 * RockLattice::STEP,
                    n as f32 * RockLattice::STEP,
                ));
            }
        }
    }
    thin.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    if std::env::var("ADRIFT_LIST").is_ok() {
        println!("{samples} lattice points of rock");
        for a in &posts {
            println!("post {:.0} {:.0} {:.0}", a.0, a.1, a.2);
        }
        for a in &thin {
            println!("thin {:.0} {:.0} {:.0}", a.0, a.1, a.2);
        }
    }
    assert!(
        posts.is_empty(),
        "{} of {samples} lattice points of rock reach no wall at their own level, the first at {:?}",
        posts.len(),
        posts.first()
    );
    assert!(
        thin.is_empty(),
        "{} of {samples} lattice points of rock are one point thin, the first at {:?}",
        thin.len(),
        thin.first()
    );
}

/// Where two cuts run close together (a cleft's mouth beside a way up, a
/// ravine along a wall's face), a blade of the block stood between them at
/// its full height, and a needle where two blades crossed (Arnd,
/// 2026-12-18: "clear remnants of cutting"). Seen from the sky, nothing of
/// the district, land or rock over it, stands a lattice point thin and
/// more than 3 m over what lies on both sides of it: not alone (a needle,
/// and so every point of a blade that runs askew to the lattice), and not
/// three points in a row (a blade along it). A spur shorter than that is a
/// buttress of the wall it leaves.
#[test]
#[ignore = "slow: samples the Suncoast district's land and rock on the far land's lattice"]
fn nothing_of_the_suncoast_stands_as_a_blade_or_a_needle() {
    let c = veridia();
    for d in &c.districts {
        nothing_stands_as_a_blade(c, d);
    }
}

fn nothing_stands_as_a_blade(c: &Continent, d: &District) {
    let lattice = RockLattice::of(c, d);
    let step = RockLattice::STEP;
    let at = |i: i32, k: i32| ((lattice.origin.0 + i) as f32 * step, (lattice.origin.1 + k) as f32 * step);
    // Thin across (x) or along (z): both neighbours there lie 3 m lower.
    let lone = |i: i32, k: i32, axis: (i32, i32)| {
        let inside = i > 0 && k > 0 && i < lattice.size.0 - 1 && k < lattice.size.1 - 1;
        inside && {
            let t = lattice.sky(i, k);
            lattice.sky(i + axis.0, k + axis.1).max(lattice.sky(i - axis.0, k - axis.1)) < t - 3.0
        }
    };
    let (mut needles, mut blades) = (vec![], vec![]);
    for k in 1..lattice.size.1 - 1 {
        for i in 1..lattice.size.0 - 1 {
            let (x, z) = at(i, k);
            if d.sample(x, z).rise <= 0.0 && !lattice.crest.contains_key(&(i, k)) {
                continue;
            }
            let here = (x, z, lattice.sky(i, k));
            if lone(i, k, (1, 0)) && lone(i, k, (0, 1)) {
                needles.push(here);
            }
            // The middle of three in a row, the row running the other way.
            for (axis, run) in [((1, 0), (0, 1)), ((0, 1), (1, 0))] {
                if (-1..=1).all(|n| lone(i + run.0 * n, k + run.1 * n, axis)) {
                    blades.push(here);
                }
            }
        }
    }
    if std::env::var("ADRIFT_LIST").is_ok() {
        for a in &needles {
            println!("needle {:.0} {:.0} {:.0}", a.0, a.1, a.2);
        }
        for a in &blades {
            println!("blade {:.0} {:.0} {:.0}", a.0, a.1, a.2);
        }
    }
    assert!(
        needles.is_empty(),
        "{} lattice points stand alone over all four sides, the first at {:?}",
        needles.len(),
        needles.first()
    );
    assert!(
        blades.is_empty(),
        "{} lattice points lie in a blade one point thin, the first at {:?}",
        blades.len(),
        blades.first()
    );
}

/// No rock of the Suncoast's district hangs in the air by itself: every
/// jutting bed and every roof is joined to the land, straight or through
/// other rock (Arnd, 2026-12-18: beds floating in the sky where a rule
/// for gorges had roofed open walls, and crumbs where overhangs ended).
#[test]
#[ignore = "slow: surveys the Suncoast district's rock on a 2 m grid"]
fn no_rock_of_the_suncoast_floats() {
    let c = veridia();
    for d in &c.districts {
        no_rock_floats(c, d);
    }
}

fn no_rock_floats(c: &Continent, d: &District) {
    // The cells the district's jutting beds are laid in.
    const STEP: f32 = District::JUT_CELL_M;
    let nx = ((d.bbox[2] - d.bbox[0]) / STEP) as usize;
    let nz = ((d.bbox[3] - d.bbox[1]) / STEP) as usize;
    let at = |k: usize| {
        (d.bbox[0] + ((k % nx) as f32 + 0.5) * STEP, d.bbox[1] + ((k / nx) as f32 + 0.5) * STEP)
    };
    // Per cell: the land's top, and the rock's spans over it, in world height.
    let mut top = vec![0.0f32; nx * nz];
    let mut spans: Vec<Vec<([f32; 2], bool)>> = vec![vec![]; nx * nz];
    let mut columns = 0;
    for k in 0..nx * nz {
        let (x, z) = at(k);
        let h = c.height(x, z);
        top[k] = h;
        if let Some((rock, rise)) = c.rock_at(x, z) {
            let base = h - rise;
            spans[k] = rock.spans().iter().map(|s| ([base + s[0], base + s[1]], false)).collect();
            columns += 1;
        }
    }
    assert!(columns > 8_000, "only {columns} columns of rock over the land");
    let around = |k: usize| {
        let (i, j) = ((k % nx) as i64, (k / nx) as i64);
        [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().filter_map(move |(a, b)| {
            let (i, j) = (i + a, j + b);
            (i >= 0 && j >= 0 && (i as usize) < nx && (j as usize) < nz)
                .then(|| j as usize * nx + i as usize)
        })
    };
    // Held by the land: it starts on its own ground, or the land beside it
    // reaches into it. (The land under the district slopes a little from
    // cell to cell, so a little less than the district itself asks.)
    let mut open = vec![];
    for k in 0..nx * nz {
        for s in 0..spans[k].len() {
            let [low, _] = spans[k][s].0;
            if low <= top[k] + 0.6 || around(k).any(|n| top[n] >= low + 0.4) {
                spans[k][s].1 = true;
                open.push((k, s));
            }
        }
    }
    // Held by rock that is held.
    while let Some((k, s)) = open.pop() {
        let [low, high] = spans[k][s].0;
        for n in around(k) {
            for t in 0..spans[n].len() {
                let ([l, h], held) = spans[n][t];
                if !held && l.max(low) + 0.4 <= h.min(high) {
                    spans[n][t].1 = true;
                    open.push((n, t));
                }
            }
        }
    }
    let mut adrift = vec![];
    for k in 0..nx * nz {
        for (s, held) in &spans[k] {
            if !held {
                let (x, z) = at(k);
                adrift.push((x, z, s[0], s[1], top[k]));
            }
        }
    }
    if std::env::var("ADRIFT_LIST").is_ok() {
        println!("{columns} columns of rock");
        for a in &adrift {
            println!("adrift {:.0} {:.0} span {:.0}..{:.0} land {:.0}", a.0, a.1, a.2, a.3, a.4);
        }
    }
    assert!(
        adrift.is_empty(),
        "{} columns of rock float, the first at {:.0} {:.0} from {:.0} to {:.0} m (land {:.0} m)",
        adrift.len(),
        adrift[0].0,
        adrift[0].1,
        adrift[0].2,
        adrift[0].3,
        adrift[0].4
    );
}

/// A gorge opens onto the land and a plateau can be walked onto (Arnd,
/// 2026-12-18: "It has no entrance or exit right now"). Where a cleft ends
/// at the open, the wall it splits lay across its end; and every top stood
/// behind walls all round. Each mouth is cut through to the land, and ways
/// up climb from the foot of a wall to its top at a grade a horse takes.
#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn the_suncoast_gorges_open_onto_the_land_and_ways_lead_up_to_the_tops() {
    let c = veridia();
    // The land along a line, every 3 m: the steepest step, and both ends.
    let walk = |line: &[[f32; 2]]| {
        let (mut steepest, mut last) = (0.0f32, None::<f32>);
        let first = c.height(line[0][0], line[0][1]);
        for w in line.windows(2) {
            let len = flat::dist(w[1], w[0]);
            let n = (len / 3.0).ceil().max(1.0) as usize;
            for k in 0..=n {
                let t = k as f32 / n as f32;
                let h = c.height(w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t);
                if let Some(l) = last {
                    steepest = steepest.max((h - l).abs() / (len / n as f32));
                }
                last = Some(h);
            }
        }
        (steepest, first, last.unwrap())
    };
    let mouths: Vec<_> = c.districts.iter().flat_map(|d| d.mouth_cuts()).collect();
    assert!(mouths.len() >= 3, "only {} gorge mouths are cut open", mouths.len());
    for line in &mouths {
        let (steepest, ..) = walk(line);
        assert!(steepest <= 0.6, "a step of {steepest:.2} in the mouth at {:?}", line[0]);
    }
    let ways: Vec<_> = c.districts.iter().flat_map(|d| d.ways_up()).collect();
    assert!(ways.len() >= 4, "only {} ways up", ways.len());
    let mut high = 0;
    for line in &ways {
        let (steepest, foot, top) = walk(line);
        assert!(steepest <= 0.6, "a step of {steepest:.2} in the way up from {:?}", line[0]);
        high += (top - foot >= 40.0) as usize;
    }
    assert!(high >= 3, "only {high} ways climb 40 m or more");
}

/// A cleft's mouth leads into the cleft: past the inner end of its cut the
/// floor goes on at the level of the land. A cap's scarp that ran out over
/// a bench's cleft as if over open land filled the cleft to half its
/// walls' height, so the cut at its mouth ended in a blind slot under a
/// crack hanging high in the tops (Arnd, 2026-12-21: "I am in a gorge at a
/// dead end but the minimap suggests that there is a way forward").
#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn every_suncoast_cleft_mouth_leads_into_an_open_cleft() {
    let c = veridia();
    let mouths: Vec<_> = c.districts.iter().flat_map(|d| d.mouth_cuts()).collect();
    assert!(mouths.len() >= 3, "only {} gorge mouths are cut open", mouths.len());
    let mut blind = vec![];
    for line in &mouths {
        // Walk the floor from the cut's inner end on a 2 m grid, behind the
        // mouth (away from the land the cut leads out to), never climbing
        // more than a few metres over the cut's floor (a little talus at a
        // junction is no wall): a cleft leads on, a blind slot stops at
        // once under the wall.
        let (a, mid, out) = (line[0], line[1], line[line.len() - 1]);
        let len = flat::dist(out, mid);
        let u = [(out[0] - mid[0]) / len, (out[1] - mid[1]) / len];
        let floor = c.height(a[0], a[1]);
        const STEP: f32 = 2.0;
        const N: i32 = 30;
        let at = |i: i32, j: i32| [a[0] + i as f32 * STEP, a[1] + j as f32 * STEP];
        let open = |p: [f32; 2]| {
            (p[0] - mid[0]) * u[0] + (p[1] - mid[1]) * u[1] <= 0.0 && c.height(p[0], p[1]) <= floor + 10.0
        };
        let mut seen = std::collections::HashSet::from([(0, 0)]);
        let (mut stack, mut farthest) = (vec![(0, 0)], 0.0f32);
        while let Some((i, j)) = stack.pop() {
            let p = at(i, j);
            farthest = farthest.max(flat::dist(p, mid));
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (ni, nj) = (i + di, j + dj);
                if ni.abs() <= N && nj.abs() <= N && !seen.contains(&(ni, nj)) && open(at(ni, nj)) {
                    seen.insert((ni, nj));
                    stack.push((ni, nj));
                }
            }
        }
        if farthest < 15.0 {
            blind.push((a, farthest));
        }
    }
    assert!(
        blind.is_empty(),
        "{} of {} cleft mouths end in a blind slot (the floor goes on no more than {:.0} m behind the mouth), the first at {:?}",
        blind.len(),
        mouths.len(),
        blind.iter().map(|b| b.1).fold(f32::MAX, f32::min),
        blind.first()
    );
}

/// Over a gorge the sky stays open: the top bed's lips stop short of its
/// middle, and nothing of a higher wall juts below its rims. Lips that met
/// were a roof whose free end stood over the gorge as a slab 8 m thick cut
/// in the lattice's 4 m squares (a row of bunkers seen from the rim above),
/// and a higher wall's lower bed lay right across a gorge between two
/// benches for 50 m: the gorges were gone from the view from the air (the
/// round of views of 2026-12-19). A way under rock is a passage.
#[test]
#[ignore = "slow: samples every district's rock every 2 m"]
fn the_sky_stays_open_over_the_middle_of_every_suncoast_gorge() {
    let c = veridia();
    for d in &c.districts {
        let [x0, z0, x1, z1] = d.bbox;
        let (mut middles, mut roofed) = (0, vec![]);
        let mut z = z0;
        while z < z1 {
            let mut x = x0;
            while x < x1 {
                let rims = d.gorge_rims(x, z, 1.5);
                if !rims.is_empty() && !c.on_passage(x, z, 4.0) {
                    middles += 1;
                    let lowest = rims.iter().copied().fold(f32::MAX, f32::min);
                    // (A bed that lies on the land is the land: where a
                    // slot ends on a wall, its middle runs onto the rim.)
                    let over = c.rock_at(x, z).is_some_and(|(r, rise)| {
                        r.spans().iter().filter(|s| s[0] > rise + 1.0).any(|s| {
                            s[1] <= lowest || rims.iter().any(|rim| s[0] < *rim && s[1] > rim - 3.0)
                        })
                    });
                    if over {
                        roofed.push((x, z));
                    }
                }
                x += 2.0;
            }
            z += 2.0;
        }
        assert!(middles > 500, "only {middles} points on the middle of a gorge: the check looks at too little");
        assert!(
            roofed.is_empty(),
            "rock lies over the middle of a gorge at {} of {middles} points, the first at {:?}",
            roofed.len(),
            roofed.first()
        );
    }
}

#[test]
#[ignore = "slow: needs the shared Veridia continent (~0.4 s to build); over the 100 ms fast-test limit"]
fn giants_keep_their_distance_and_every_box_tells_the_same() {
    let c = veridia();
    let all = c.giant_spots([6000., -2600.], [7400., -1200.]);
    assert!(all.len() > 250, "{}", all.len());
    for (i, a) in all.iter().enumerate() {
        for b in &all[..i] {
            assert!(flat::dist(a.at, b.at) > 35., "{a:?} {b:?}");
        }
        let [x, z] = a.at;
        assert_eq!(c.giant_spots([x - 1., z - 1.], [x + 1., z + 1.]), [*a]);
        assert!(c.near_giant([x + 9., z], 10.) && !c.near_giant([x + 14., z], 10.));
    }
}

/// Every trail of every region has room on its land: to each of its ends, from
/// several sides (`--nocapture` prints how long they came out).
#[test]
#[ignore = "slow: needs the shared Veridia continent, and walks every trail of the land"]
fn every_trail_finds_its_way() {
    let c = veridia();
    let life = solvane_areas::life::LifeData::load(&solvane_base::repo::data(), &c.map).expect("the regions' life");
    let may = life.trail_ground(&c.map);
    let mut faults = vec![];
    for (region, t) in life.all_trails() {
        for (end, at) in t.to.iter().enumerate() {
            // The land's own seed, so these are the ways of the game's first weeks.
            let ways: Vec<_> = (0..40).map(|n| t.way(&life.trails, c, c.map.seed, n, end, &may)).collect();
            println!("{region} {} to {at:?}: points {:?}", t.id, ways.iter().map(|w| w.as_ref().map_or(0, Vec::len)).collect::<Vec<_>>());
            if ways.iter().any(Option::is_none) {
                faults.push(format!("{region}: trail {} finds no way to {at:?}", t.id));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A tool for whoever writes trails: `TRAIL_REGION=<region id>` lists the places of the region
/// where a trail may end, with the level of the land there (docs/overland/trails.md).
#[test]
#[ignore = "slow: a tool, over a whole region"]
fn where_a_trail_may_end() {
    use rayon::prelude::*;
    use solvane_areas::life::{land_level, LevelField, LifeData};
    let Ok(region) = std::env::var("TRAIL_REGION") else { return };
    let c = veridia();
    let life = LifeData::load(&solvane_base::repo::data(), &c.map).expect("the regions' life");
    let field = LevelField::new(&c.map, &life);
    let may = life.trail_ground(&c.map);
    let i = c.map.regions.iter().position(|r| r.id == region).expect("TRAIL_REGION: no such region");
    let any = life.all_trails().next().expect("a trail to try with").1;
    let [x0, z0, x1, z1] = c.map.bounds;
    let every = |from: f32, to: f32| (0..((to - from) / 150.0) as i32).map(move |k| from + k as f32 * 150.0);
    let spots: Vec<_> = every(z0, z1).flat_map(|z| every(x0, x1).map(move |x| [x, z])).collect();
    let mut fits: Vec<_> = (spots.par_iter())
        .filter(|p| c.region_index(p[0], p[1]) == i && may(**p))
        .filter(|&&p| {
            let t = solvane_areas::life::trails::Trail { to: vec![p], length_m: None, ..any.clone() };
            (0..3).all(|n| t.way(&life.trails, c, 7, n, 0, &may).is_some())
        })
        .map(|&p| (land_level(&field, c, p), p))
        .collect();
    fits.sort_by_key(|(level, _)| *level);
    for (level, [x, z]) in fits {
        println!("level {level}: [{x}, {z}]");
    }
}
