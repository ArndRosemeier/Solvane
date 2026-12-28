use super::*;
use crate::host::{Kit, OpenGround, Publisher};
use crate::intent::{Cheat, Intent, PlayerId};
use solvane_rules::fight::Space;

/// The dragon on an open field, half dead, with a foe `away` metres off.
fn roost(space: impl Space + 'static, away: f32) -> (Host, UnitId, PlayerId) {
    let mut h = Host::new(solvane_rules::test_rules(), space, "Veridia", vec![]);
    let dragon = h.spawn_mob("vaelryx", 60, [0.; 3], 0., usize::MAX, 0).unwrap();
    let me = h.join_as("Ava", Kit::new("warrior", "goblin", 60), [0., 0., away], 180.).unwrap();
    let foe = h.players[&me].unit;
    h.fight.aggro(dragon, foe);
    h.apply_intent(me, Intent::Cheat(Cheat::God(true)));
    h.apply_intent(me, Intent::Target(Some(dragon as u32)));
    (h, dragon, me)
}

fn step(h: &mut Host) {
    h.tick();
    crate::standalone::move_mobs(h, 1. / TICK_HZ, &|_, _| solvane_rules::fight::Depths::dry(0.));
}

/// Half health, and the blow that sets off what she does then.
fn wound(h: &mut Host, me: PlayerId, dragon: UnitId) {
    h.apply_intent(me, Intent::Cheat(Cheat::HalveTarget));
    let foe = h.players[&me].unit;
    for _ in 0..200 {
        step(h);
        if h.fight.has_tag(dragon, TAKES_WING) {
            return;
        }
        h.fight.aggro(foe, dragon);
    }
    panic!("no blow landed on her");
}

#[test]
fn a_dragon_takes_wing_only_to_land_elsewhere_and_fights_on_the_ground() {
    let (mut h, dragon, me) = roost(OpenGround, 3.);
    for _ in 0..60 {
        step(&mut h);
        assert!(!h.mobs[&dragon].aloft, "a fight begins on the ground");
    }
    wound(&mut h, me, dragon);
    let from = h.mobs[&dragon].feet;
    let (mut up, mut ends) = (0, 0);
    let mut was = false;
    let mut publisher = Publisher::new();
    for _ in 0..(16. * TICK_HZ) as usize {
        let before = h.mobs[&dragon].feet;
        step(&mut h);
        let m = &h.mobs[&dragon];
        if m.aloft {
            up += 1;
            assert!(up < 3 || flat::dist(before, m.feet) > 0.01, "she hangs in the air");
            if up == 20 {
                let snap = publisher.snapshot(&h, 0.);
                let copy = Host::from_snapshot(h.rules, OpenGround, "Veridia", vec![], None, &snap, me);
                assert!(copy.unwrap().mobs[&dragon].aloft, "a guest sees her fly");
            }
        }
        if was && !m.aloft {
            ends += 1;
        }
        if ends == 1 && up > 0 && h.flights[&dragon].down {
            let far = flat::dist(from, m.feet);
            assert!(far > h.rules.ai.flight.way_m[0] * 0.8, "she came only {far} m");
            up = 0;
        }
        was = h.mobs[&dragon].aloft;
    }
    assert_eq!(ends, 1, "one flight for one status");
    assert!(h.flights.is_empty(), "nothing is left of it");
}

#[test]
fn where_there_is_no_room_she_stays_on_the_ground() {
    /// A cell nobody sees out of.
    struct Cell;
    impl Space for Cell {
        fn distance(&self, a: Pos, b: Pos) -> f32 {
            flat::dist(a, b)
        }
        fn sees(&self, a: Pos, b: Pos) -> bool {
            [a, b].iter().all(|p| flat::dist(*p, [0.; 3]) < 8.)
        }
    }
    let (mut h, dragon, me) = roost(Cell, 3.);
    wound(&mut h, me, dragon);
    for _ in 0..60 {
        step(&mut h);
        assert!(!h.mobs[&dragon].aloft && h.flights.is_empty());
    }
}

#[test]
#[ignore = "slow: builds the continent and carves the dragons' roost"]
fn vaelryx_finds_a_landing_place_on_her_rim_wherever_her_foe_stands() {
    use crate::{encounters::EncountersFile, space::LandSpace};
    use solvane_areas::{continent::Continent, dungeon::Warren, world::WorldMap, Area};
    use std::sync::Arc;
    let data = solvane_base::repo::data();
    let area = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
    let land = Continent::new(WorldMap::load(&data, "veridia").unwrap(), Some(area.clone()), 8.);
    let roost = Arc::new(Warren::load(&data.join("dungeons"), "sky_roost_of_vaelryx").unwrap());
    let continent = Some(Arc::new(land.with_dungeons(vec![roost.clone()])));
    let enc = EncountersFile::load(&data.join("encounters.json")).unwrap();
    let camp = enc.sources(roost.id()).into_iter().find(|c| c.id == "sky_crown_rim").unwrap();
    let mut h = Host::new(solvane_rules::test_rules(), LandSpace { area, continent }, "Veridia", vec![]);
    let floor = |x, z, y: Option<f32>| {
        let near = |d: &f32| roost.drawn_floor(x, y.unwrap() + d, z);
        [0., -1., 1., -2., 2.].iter().find_map(near).ok_or("no floor".to_string())
    };
    h.spawn_camps(vec![camp], floor).unwrap();
    let dragon = h.mobs().next().unwrap().unit;
    let home = h.mobs[&dragon].home;
    let me = h.join("Ava", home, 0.);
    let foe = h.players[&me].unit;
    for bearing in 0..12 {
        for off in [3., 10., 18.] {
            h.put_player(me, flat::ahead(home, bearing as f32 * 30., off), 0.);
            h.fight.aggro(dragon, foe);
            let to = h.landing(&h.mobs[&dragon]);
            assert!(to.is_some(), "nowhere to land with a foe {off} m off at {bearing}");
        }
    }
}
