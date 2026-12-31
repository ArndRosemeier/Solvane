use super::*;
use crate::life::{plan_fixed_camps, CampRecipe, LifeLand};

struct Meadow;
impl LifeLand for Meadow {
    fn habitat(&self, _: f32, _: f32) -> Option<&'static str> {
        Some("meadow")
    }
}

/// Flat downs of 4 by 4 km with one road through the middle and a town at its end.
fn downs(region: &str) -> (Continent, LifeData) {
    let map: WorldMap = serde_json::from_str(
        r##"{"id": "test", "seed": 11, "bounds": [-2400,-2400,2400,2400],
        "frame": {"x":"east","z":"south","sea_level_m":0},
        "land": {"blend_m":100,"relief_scale_m":200,"relief_octaves":2,"shore_m":40,"cliff_shore_m":20},
        "coast": [[-2000,-2000],[2000,-2000],[2000,2000],[-2000,2000]], "islands": [],
        "regions": [{"id":"downs","name":"Downs","levels":[5,10],"biome":"meadow",
            "outline":[[[-2000,-2000],[2000,-2000],[2000,2000],[-2000,2000]]],
            "base_m":14,"relief_m":0,"cliffs":false,"colour":"#669944","alpha":true}],
        "ridges":[], "lakes":[], "maps":[], "rivers":[],
        "roads":[{"id":"r","name":"The Road","class":"road","width_m":5,"surface":"dirt","line":[[-1700,0],[1500,0]]}],
        "places":[{"id":"oak","name":"Oak Town","kind":"settlement","region":"downs",
            "at":[1700,0],"size":"town","footprint_m":120,"ground":"flat"}]}"##,
    )
    .unwrap();
    let mut life = LifeData::default();
    let recipe = |id: &str, most: u32| -> CampRecipe {
        serde_json::from_value(serde_json::json!({
            "id": id, "name": id, "faction": "robbers", "mobs": [{ "creature": "robber", "count": [2, most] }]
        }))
        .unwrap()
    };
    for (id, most) in [("robbers", 3), ("robber_pair", 2)] {
        life.recipes.insert(id.into(), recipe(id, most));
    }
    life.regions.insert("downs".into(), serde_json::from_str(region).unwrap());
    (Continent::new(map, None, 32.), life)
}

fn planned(region: &str) -> Result<(Continent, crate::life::LifePlan), AreaError> {
    let (c, mut life) = downs(region);
    life.roads.roads = serde_json::from_str(r#"{ "r": { "stretches": [{ "owner": "nobody" }] } }"#).unwrap();
    let why = life.regions["downs"].trap_faults("downs", &life, &c.map);
    if !why.is_empty() {
        return Err(AreaError(why.join("; ")));
    }
    let field = LevelField::new(&c.map, &life);
    let plan = plan_fixed_camps(&c, &life, &field, &Meadow, &|_| Some([1, 20]), &|_, _| false, &[], 7)?;
    Ok((c, plan))
}

const BOTH: &str = r#"{
    "traps": [{ "kind": "pit", "owner": "robbers", "per_km2": 0.6 }, { "kind": "snare", "owner": "robbers", "per_km2": 0.4 }],
    "ambushes": [{ "stage": "felled_tree", "recipe": "robber_pair", "per_km2": 0.3, "active": ["night"] }]
}"#;

#[test]
fn hidden_threats_are_few_far_apart_off_the_road_and_somebodys() {
    let (c, plan) = planned(BOTH).unwrap();
    let count = |is: fn(&HiddenIs) -> bool| plan.hidden.iter().filter(|h| is(&h.is)).count();
    let pits = count(|is| *is == HiddenIs::Trap(TrapKind::Pit));
    let ambushes = count(|is| matches!(is, HiddenIs::Ambush(_)));
    assert!((7..=11).contains(&pits), "{pits} pits on 16 km²");
    assert!((2..=5).contains(&ambushes), "{ambushes} ambushes: one per km of road at the most");
    for (i, h) in plan.hidden.iter().enumerate() {
        assert!(plan.hidden[..i].iter().all(|o| dist(o.at, h.at) >= HIDDEN_GAP_M), "{}", h.id);
        let camp = plan.camps.iter().find(|k| k.id == h.camp).expect("somebody's");
        let road = c.road_at(h.at[0], h.at[1]).map_or(f32::MAX, |r| r.distance - r.width_m * 0.5);
        match h.is {
            HiddenIs::Trap(_) => {
                assert!(road >= OFF_ROAD_M);
                assert!((TRAP_OUT_M[0]..=TRAP_OUT_M[1] + 0.1).contains(&dist(h.at, camp.at)));
                // On the way there: nearer to where people come from than the camp is.
                assert!(h.at[1].abs() < camp.at[1].abs() + 1. || camp.at[1].abs() > 400., "{h:?}");
            }
            HiddenIs::Ambush(_) => {
                assert!(road > 8. && road < 18., "beside the road and off it: {road}");
                assert_eq!((camp.mobs.len(), &camp.active), (2, &vec!["night".to_owned()]));
                let [a, b] = [0, 1].map(|i| dist([camp.at[0] + camp.mobs[i].at[0], camp.at[1] + camp.mobs[i].at[1]], h.at));
                assert!(a > 4. && b > 4. && a < 9. && b < 9., "one on each side: {a} {b}");
            }
            HiddenIs::Cart => panic!("nobody asked for an honest cart: {h:?}"),
        }
    }
    assert_eq!(planned(BOTH).unwrap().1.hidden, plan.hidden, "the same for everybody");
}

#[test]
fn a_web_has_its_moths_before_it_on_the_side_people_come_from() {
    let (_, plan) = planned(r#"{ "traps": [{ "kind": "web", "owner": "robbers", "per_km2": 0.8 }] }"#).unwrap();
    assert!(plan.hidden.len() > 8, "{}", plan.hidden.len());
    for h in &plan.hidden {
        let moths = h.moths.expect("every web has its sign");
        let d = dist(moths, h.at);
        assert!(d > MOTHS_M[0] - 0.1 && d < MOTHS_M[1] + 0.1, "{d}");
        // One passes them on the way in: the camp is farther from them than from the web.
        assert!(dist(moths, h.camp_at) > dist(h.at, h.camp_at) + 6., "{h:?}");
    }
    assert!(planned(BOTH).unwrap().1.hidden.iter().all(|h| h.moths.is_none()), "the others are their own sign");
}

#[test]
fn a_trap_goes_where_its_file_says_or_the_file_is_refused() {
    let at = |x: f32, z: f32| format!(r#"{{ "traps": [{{ "kind": "pit", "owner": "robbers", "at": [{{ "place": "oak", "offset_m": [{x}, {z}] }}] }}] }}"#);
    let (_, plan) = planned(&at(-1000., 300.)).unwrap();
    let [pit] = plan.hidden.as_slice() else { panic!("{:?}", plan.hidden) };
    assert_eq!(pit.at, [700., 300.]);
    assert!(plan.camps.iter().any(|c| c.id == pit.camp && c.at[1] > 300.), "its owners live behind it, seen from the road");
    let why = |x, z| planned(&at(x, z)).err().expect("refused").to_string();
    assert!(why(-1000., 5.).contains("road"), "{}", why(-1000., 5.));
    assert!(why(-120., 30.).contains("place"));
}

#[test]
fn an_honest_cart_has_nobody_behind_it() {
    let carts = |honest: f32| {
        let line = format!(r#"{{ "ambushes": [{{ "stage": "broken_cart", "recipe": "robber_pair", "per_km2": 0.4, "honest": {honest} }}] }}"#);
        planned(&line).unwrap().1
    };
    let (all, some) = (carts(1.), carts(0.5));
    assert!(all.camps.is_empty() && all.hidden.len() > 2);
    assert!(all.hidden.iter().all(|h| h.is == HiddenIs::Cart && h.camp.is_empty() && (5..=10).contains(&h.level)));
    // The same roads have both, and only the robbers' have a camp.
    let robbers = some.hidden.iter().filter(|h| h.is == HiddenIs::Ambush(Stage::BrokenCart)).count();
    assert_eq!(robbers, some.camps.len());
    assert!(robbers > 0 && robbers < some.hidden.len(), "{robbers} of {}", some.hidden.len());
    let tree = r#"{ "ambushes": [{ "stage": "felled_tree", "recipe": "robber_pair", "per_km2": 0.4, "honest": 0.5 }] }"#;
    assert!(planned(tree).err().expect("refused").to_string().contains("honest"));
}

#[test]
fn a_region_cannot_hide_too_much_or_too_many() {
    let why = |region: &str| planned(region).err().expect("refused").to_string();
    assert!(why(r#"{"traps": [{ "kind": "pit", "owner": "robbers", "per_km2": 3 }]}"#).contains("are the most"));
    assert!(why(r#"{"ambushes": [{ "stage": "chest", "recipe": "robbers", "per_km2": 0.2 }]}"#).contains("3 at once"));
    assert!(why(r#"{"traps": [{ "kind": "snare", "owner": "nobody", "per_km2": 0.2 }]}"#).contains("no camp recipe"));
    assert!(why(r#"{"traps": [{ "kind": "snare", "owner": "robbers" }]}"#).contains("hides nothing"));
}
