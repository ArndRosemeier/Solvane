use super::super::sides::tests::step;
use super::super::{Host, Kit, OpenGround, PlayerId};
use super::Stage;
use crate::encounters::Camp;
use crate::host::Event;
use solvane_rules::{test_rules as rules, UnitId};
use std::collections::BTreeSet;

/// Where the player looks on from: too far off for a dog to mind.
const LOOKS_ON: [f32; 3] = [0.0, 0.0, 45.0];

/// Two dogs of a pack, and a rat of two 30 m away from them.
fn place(starter: bool) -> (Host, PlayerId, [Vec<UnitId>; 2]) {
    let camp = |id: &str, creature: &str, x: f32, prey: &[&str]| -> Camp {
        serde_json::from_value(serde_json::json!({
            "id": id, "name": id, "at": [x, 0], "prey": prey, "starter": starter, "mobs": [
                {"creature": creature, "level": 4, "at": [0, 0]}, {"creature": creature, "level": 4, "at": [-2, 0]}]
        }))
        .unwrap()
    };
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    let camps = vec![camp("dogs", "feral_dog", 0.0, &["wharf_rat"]), camp("rats", "wharf_rat", 30.0, &[])];
    h.spawn_camps(camps, |_, _, _| Ok(0.0)).unwrap();
    let me = h.join_as("Ava", Kit::new("warrior", "human", 4), LOOKS_ON, 0.0).unwrap();
    let of = |id: &str| h.camp_mobs[&h.camp_ids[id]].iter().copied().collect();
    let both = [of("dogs"), of("rats")];
    (h, me, both)
}

/// Steps until `done`, for at most `s` seconds.
fn until(h: &mut Host, me: PlayerId, s: usize, done: impl Fn(&Host) -> bool) -> bool {
    (0..s * 4).any(|_| {
        step(h, me, LOOKS_ON, 5);
        done(h)
    })
}

#[test]
fn one_dog_brings_down_a_rat_feeds_on_it_and_goes_home() {
    let (mut h, me, [dogs, rats]) = place(false);
    assert!(until(&mut h, me, 3, |h| h.prey.hunt.is_some()));
    let hunt = h.prey.hunt.as_ref().unwrap();
    let (hunter, prey) = (hunt.hunter, hunt.prey);
    assert!(dogs.contains(&hunter) && rats.contains(&prey));
    let fights = |h: &Host| dogs.iter().chain(&rats).copied().filter(|u| h.fight.unit(*u).engaged()).collect::<BTreeSet<_>>();
    assert_eq!(fights(&h), BTreeSet::from([hunter, prey]), "nobody else joins in");
    assert!(until(&mut h, me, 40, |h| !h.fight.unit(prey).alive()), "it gets its rat");
    assert!(until(&mut h, me, 10, |h| h.mob(hunter).unwrap().act == super::LifeAct::Eat), "and eats it");
    let m = h.mob(hunter).unwrap();
    assert!(super::flat::dist(m.feet, h.mob(prey).unwrap().feet) < 2.5);
    assert_eq!(h.meal_notice(m), rules().ai.prey.feeds_notice);
    assert!(until(&mut h, me, 60, |h| h.prey.meal.as_ref().is_none_or(|m| m.stage == Stage::Leaves)));
    assert!(until(&mut h, me, 60, |h| !h.at_a_meal(hunter)));
    let m = h.mob(hunter).unwrap();
    assert!(super::flat::dist(m.feet, m.home) < 2.0 && m.act == super::LifeAct::Idle);
    assert!(!h.mob(prey).unwrap().gone(), "the carcass still lies there");
    let mine = &h.players[&me];
    assert!(!h.fight.unit(mine.unit).engaged() && h.corpses.is_empty());
    assert!(!h.take_events().iter().any(|e| matches!(e.event, Event::Xp { .. })), "nobody is paid for it");
}

#[test]
fn nobody_hunts_unseen_or_while_somebody_fights() {
    let (mut h, me, [dogs, _]) = place(false);
    let far = [0.0, 0.0, 130.0];
    h.put_player(me, far, 0.0);
    step(&mut h, me, far, 60);
    assert!(h.prey.hunt.is_none(), "nobody would see it");
    h.put_player(me, LOOKS_ON, 0.0);
    let unit = h.players[&me].unit;
    h.fight.aggro(dogs[1], unit);
    h.prey_tick(20.0);
    step(&mut h, me, LOOKS_ON, 20);
    assert!(h.prey.hunt.is_none(), "the player has a fight");
}

#[test]
fn whoever_takes_a_beasts_prey_has_the_beast() {
    let (mut h, me, _) = place(false);
    assert!(until(&mut h, me, 3, |h| h.prey.hunt.is_some()));
    let (hunter, prey) = h.prey.hunt.as_ref().map(|hunt| (hunt.hunter, hunt.prey)).unwrap();
    let unit = h.players[&me].unit;
    h.fight.aggro(prey, unit);
    step(&mut h, me, LOOKS_ON, 2);
    assert!(h.prey.hunt.is_none() && h.fight.unit(hunter).target() == Some(unit));
    assert!(!h.fight.foes(hunter, prey), "the two are at peace again");
}

#[test]
fn a_carcass_draws_one_eater_but_never_a_start_towns_dogs() {
    for starter in [false, true] {
        let (mut h, me, [dogs, rats]) = place(starter);
        h.prey.next_at = f32::MAX;
        let (lies, at) = (rats[0], h.time_s());
        h.fight.lay_dead(lies);
        h.mobs.get_mut(&lies).unwrap().dead_since = Some(at);
        h.prey.carcasses.insert(lies, super::Carcass { until: at + 300.0, draws_at: at });
        let comes = until(&mut h, me, 40, |h| dogs.iter().any(|d| h.mob(*d).unwrap().act == super::LifeAct::Eat));
        assert_eq!(comes, !starter);
        assert!(dogs.iter().filter(|d| h.at_a_meal(**d)).count() <= 1, "it comes alone");
    }
}

/// A hunter with nothing to hunt near it would never hunt, and nobody would notice. One of the
/// kinds it eats is enough: a region's own version of a hunter keeps the list of the first.
/// (Hunters that only a story places are not asked.)
#[test]
fn every_hunter_has_prey_in_a_region_of_its_own() {
    use serde_json::Value;
    let data = solvane_base::repo::data();
    let folder = |dir: &str| solvane_base::files::read_folder::<Value>(&data.join(dir)).unwrap();
    let file = |f: &str| solvane_base::files::read_json::<Value>(&data.join(f)).unwrap();
    let names = |v: &Value, list: &str, field: &str| -> Vec<String> {
        v[list].as_array().into_iter().flatten().map(|x| x[field].as_str().unwrap().to_string()).collect()
    };
    let recipes = folder("areas/camps");
    let creatures = |recipe: &String| names(&recipes[recipe], "mobs", "creature");
    // The groups of each region, and what is alive there.
    let mut groups = std::collections::BTreeMap::new();
    let rings = file("world/veridia/starter_rings.json");
    for (id, region) in folder("world/veridia/regions") {
        let mut here = names(&region, "life", "recipe");
        // Who holds a place for a day hunts round it too (an `own` holder names no recipe).
        let holders = region["holders"].as_array().into_iter().flatten().flat_map(|h| h["who"].as_array().into_iter().flatten());
        here.extend(holders.filter_map(|w| Some(w["recipe"].as_str()?.to_string())));
        let ring = rings["towns"].as_object().unwrap().iter().find(|(town, _)| id.starts_with(*town));
        here.extend(ring.map(|(_, r)| names(r, "groups", "recipe")).unwrap_or_default());
        groups.insert(id, here);
    }
    let wild = file("wildlife.json");
    let lives = |region: &String, creature: &String| {
        let game = |k: &Value| k["regions"].as_array().unwrap().iter().any(|r| r == region) && names(k, "members", "creature").contains(creature);
        groups[region].iter().any(|g| creatures(g).contains(creature)) || wild["kinds"].as_object().unwrap().values().any(game)
    };
    let (mut hunters, mut hungry) = (vec![], vec![]);
    for (recipe, h) in folder("areas/habitats") {
        let Some(prey) = h["prey"].as_array() else { continue };
        let homes: Vec<_> = groups.iter().filter(|(_, here)| here.contains(&recipe)).map(|(region, _)| region).collect();
        let eats = |region: &String| prey.iter().any(|p| lives(region, &p.as_str().unwrap().to_string()));
        let fed: Vec<_> = homes.iter().filter(|r| eats(r)).map(|r| ((*r).clone(), recipe.clone())).collect();
        if fed.is_empty() && !homes.is_empty() {
            hungry.push(recipe.clone());
        }
        hunters.extend(fed);
    }
    assert!(hungry.is_empty(), "nothing of their `prey` lives near them: {}", hungry.join(", "));
    let quays = hunters.iter().filter(|(r, _)| r.starts_with("cinderwick")).map(|(_, h)| h).collect::<BTreeSet<_>>();
    assert_eq!(quays.len(), 3, "dogs, harpies and young drakes round Cinderwick: {quays:?}");
}
