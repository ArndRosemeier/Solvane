//! Steam that blows off burns whoever fights in it, enemies too, and spares who only passes.
use super::*;
use crate::host::OpenGround;
use solvane_areas::dungeon::VentOf;

fn valve(foes: Option<f32>) -> HazardZone {
    let at = [0.0, 0.0, 6.0];
    assert_eq!(VentOf::default(), VentOf::Melt);
    HazardZone {
        id: "sink/valve".into(),
        site: "sink".into(),
        kind: HazardKind::Steam,
        room: 0,
        center: at,
        radius_m: 2.0,
        height_m: 2.6,
        period_s: 9.0,
        warn_frac: 0.25,
        active_frac: 0.23,
        damage_per_tick: 6.0,
        foes_per_tick: foes,
        push: None, flies: None,
        escape_at: [4.0, 0.0, 6.0],
        swims: vec![],
        keeper: None,
    }
}

/// A rat on the valve, and a player `off` metres before it.
fn sink(foes: Option<f32>, off: f32) -> (Host, PlayerId, solvane_rules::UnitId) {
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Sink", vec![]);
    let who = h.join("Ava", [0.0, 0.0, 6.0 - off], 0.0);
    h.install_hazard_site("sink", [0.0; 3], 40.0, vec![valve(foes)]).unwrap();
    let level = h.player(who).unwrap().kit.level;
    let rat = h.spawn_mob("shaft_rat", level, [0.0, 0.0, 6.0], 180.0, 0, 0).unwrap();
    (h, who, rat)
}

/// The moment of the blow within a period, and a little after it.
fn blow(h: &mut Host) {
    let active = (0..200).map(|i| i as f32 * 0.05).find(|&t| matches!(valve(None).phase_at(t), HazardPhase::Active(_)));
    h.hazard_tick(active.unwrap() + 0.01, HAZARD_DAMAGE_TICK_S);
}

#[test]
fn steam_burns_an_enemy_in_a_fight_and_spares_one_that_is_not() {
    let (mut h, who, rat) = sink(Some(11.0), 8.0);
    let whole = h.fight.unit(rat).hp();
    blow(&mut h);
    assert_eq!(h.fight.unit(rat).hp(), whole, "nobody fights it");
    let me = h.player(who).unwrap().unit;
    let mine = h.fight.unit(me).hp();
    h.fight.aggro(rat, me);
    blow(&mut h);
    assert!(h.fight.unit(rat).hp() < whole);
    assert_eq!(h.fight.unit(me).hp(), mine, "it stands clear of the steam");
}

#[test]
fn a_vent_without_a_number_for_enemies_leaves_them_alone() {
    let (mut h, who, rat) = sink(None, 1.0);
    let me = h.player(who).unwrap().unit;
    h.fight.aggro(rat, me);
    let (whole, mine) = (h.fight.unit(rat).hp(), h.fight.unit(me).hp());
    blow(&mut h);
    assert_eq!(h.fight.unit(rat).hp(), whole);
    assert!(h.fight.unit(me).hp() < mine, "it burns the player as ever");
}

#[test]
fn an_enemy_that_dies_in_the_steam_is_the_players_kill() {
    let (mut h, who, rat) = sink(Some(5000.0), 8.0);
    let xp = h.player(who).unwrap().kit.xp;
    h.fight.aggro(rat, h.player(who).unwrap().unit);
    blow(&mut h);
    h.tick();
    assert!(!h.fight.unit(rat).alive());
    assert!(h.player(who).unwrap().kit.xp > xp);
    assert!(h.corpses.values().flatten().any(|c| c.owner == who), "and its loot");
}

#[test]
fn the_dust_of_a_puffball_blinds_friend_and_foe_alike() {
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Wood", vec![]);
    let who = h.join("Ava", [0.0, 0.0, 5.0], 0.0);
    let ball = HazardZone { kind: HazardKind::Dust, damage_per_tick: 1.0, ..valve(Some(1.0)) };
    h.install_hazard_site("wood", [0.0; 3], 40.0, vec![ball]).unwrap();
    let rat = h.spawn_mob("shaft_rat", 1, [0.0, 0.0, 6.0], 180.0, 0, 0).unwrap();
    let me = h.player(who).unwrap().unit;
    h.fight.aggro(rat, me);
    blow(&mut h);
    for unit in [me, rat] {
        assert!(h.fight.status_remaining(unit, "dust_in_the_eyes").is_some_and(|s| s > 3.0));
        assert!(h.fight.status_stat(unit, solvane_rules::data::Stat::DamageDonePct) < -0.3);
    }
}
