//! Quest targets should be where a player following the water can find them.
use solvane_base::flat;
use solvane_game::encounters::{Camp, EncountersFile};
use std::path::PathBuf;

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn crabs(map: &str) -> Vec<Camp> {
    EncountersFile::load(&data().join("encounters.json"))
        .unwrap()
        .sources(map)
        .into_iter()
        .filter(|c| c.starter && c.mobs.iter().any(|m| m.creature == "shore_crab"))
        .collect()
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    flat::dist(a, b)
}

#[test]
fn separate_singles_cover_the_quays_and_the_wreck() {
    let rules = solvane_rules::Rules::load(data()).unwrap();
    let book =
        solvane_rules::quests::QuestBook::load(data().join("world/veridia/quests.json"), &rules)
            .unwrap();
    let q = book.quest("teeth_of_the_comb").unwrap();
    let camps = crabs("suncoast_patch");
    for shore in [
        [-1804., 3776.],
        [-1700., 3620.],
        [-1500., 3596.],
        [-1350., 3620.],
    ] {
        assert!(
            camps.iter().filter(|c| distance(shore, c.at) < 75.).count()
                >= q.steps[0].count as usize,
            "bare beach at {shore:?}"
        );
    }
    for (i, c) in camps.iter().enumerate() {
        assert!(c.window.is_none() && c.active.is_empty() && c.y.is_none());
        assert_eq!(c.mobs.len(), 1);
        assert_eq!(c.mobs[0].level, 1);
        assert!(q.steps[0].targets.contains(&c.mobs[0].creature));
        let reach = |c: &Camp| {
            c.patrol
                .as_ref()
                .unwrap()
                .route
                .iter()
                .map(|p| p[0].hypot(p[1]))
                .fold(0., f32::max)
        };
        for other in &camps[..i] {
            assert!(
                distance(c.at, other.at) > reach(c) + reach(other) + rules.ai.social.link_radius,
                "{} could pull {}",
                c.id,
                other.id
            );
        }
    }
}

#[test]
#[ignore = "slow: build Veridia and Cinderwick harbour at play resolution"]
fn shore_patrols_stay_on_reachable_dry_sand() {
    use solvane_game::{land, towns::MapTowns};
    use std::sync::Arc;
    let area = land::game_area().unwrap();
    let camps = crabs(&area.map.id);
    assert!(!camps.is_empty());
    let land = Arc::new(land::game_continent(&data(), area, 8.).unwrap());
    let towns = MapTowns::new(land.clone());
    let plan = towns.plan_of("cinderwick").unwrap();
    let mut town = land
        .map
        .places
        .iter()
        .find(|p| p.id == "cinderwick")
        .unwrap()
        .clone();
    // Include the strand inside the harbour's broad settlement footprint.
    town.footprint_m = Some(80.);
    let reach = solvane_areas::life::Reach::from_town(&land, &town, 828.);
    let mut issues = Vec::new();
    for camp in &camps {
        let path = &camp.patrol.as_ref().unwrap().route;
        for leg in path.windows(2) {
            for i in 0..=10 {
                let t = i as f32 / 10.;
                let [x, z] =
                    std::array::from_fn(|j| camp.at[j] + leg[0][j] * (1. - t) + leg[1][j] * t);
                let h = land.height(x, z);
                let d = land.coast_distance(x, z);
                let deck = plan
                    .plan
                    .harbour
                    .as_ref()
                    .and_then(|b| b.floor(x.into(), z.into()));
                let on_land = land.water_level(x, z).is_none_or(|y| y < h) && h > 0.3;
                let local =
                    land.map.regions[land.region_index(x, z)].id == "cinderwick_the_brass_quays";
                if !on_land
                    || !local
                    || deck.is_some()
                    || !reach.reached([x, z])
                    || !(4.0..20.).contains(&d)
                    || land.slope(x, z) > 0.3
                {
                    issues.push(format!("{} at {x},{z} dry={on_land} local={local} coast={d} deck={deck:?} slope={} reach={}",camp.id,land.slope(x,z),reach.reached([x,z])));
                    break;
                }
            }
        }
    }
    assert!(issues.is_empty(), "{}", issues.join("\n"));
}
