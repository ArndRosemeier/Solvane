//! Traits that count only against two or more enemies (`StatusDef::outnumbered`).
use super::world_only_tests::{mob, player, world};
use super::*;

#[test]
fn a_trait_against_a_crowd_works_for_two_enemies_and_a_while_after() {
    let mut f = world();
    let me = f.add_unit(player("monk", 20), Side::Players, 0.);
    let foes = [2., 3.].map(|x| f.add_unit(mob("humanoid", 20), Side::Mobs, x));
    f.set_unhurt(me, true);
    let taken = |f: &Fight| f.stat(me, Stat::DamageTakenPct);
    let calm = taken(&f);
    f.aggro(foes[0], me);
    f.step();
    assert_eq!(taken(&f), calm, "one enemy is no crowd");
    f.aggro(foes[1], me);
    f.step();
    assert!(taken(&f) < calm - 0.1, "two are");
    f.set_unhurt(foes[1], false);
    f.units[foes[1]].hp = 0.;
    f.units[foes[1]].alive = false;
    f.alive_units.remove(&foes[1]);
    let lasts = |f: &mut Fight, s: f32| {
        let until = f.t + s;
        while f.t < until {
            f.step();
        }
    };
    lasts(&mut f, 10.);
    assert!(taken(&f) < calm - 0.1, "it lasts when one falls");
    lasts(&mut f, 6.);
    assert_eq!(taken(&f), calm, "and ends");
}
