//! A sweep has somebody who flies it, and ends with that one.
use super::*;
use crate::encounters::Camp;
use crate::host::OpenGround;
use solvane_areas::dungeon::{HazardKind, HazardPhase, SWOOP_LASTS_S, SWOOP_WARNS_S};

const PERIOD_S: f32 = 16.;

fn bridge() -> (Host, UnitId, crate::intent::PlayerId) {
    let camp: Camp = serde_json::from_value(serde_json::json!({
        "id": "crag", "name": "Crag", "at": [0, 60], "mobs": [{"creature": "shaft_rat", "level": 10, "at": [0, 0], "yaw_deg": 0}]
    }))
    .unwrap();
    let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Bridge", vec![]);
    h.spawn_camps(vec![camp], |_, _, _| Ok(0.)).unwrap();
    let who = h.join("Ava", [0.; 3], 0.);
    let spot = HazardZone {
        id: "bridge/sweep".into(),
        site: "bridge".into(),
        kind: HazardKind::Swoop,
        room: 0,
        center: [0.; 3],
        radius_m: 5.,
        height_m: 4.,
        period_s: PERIOD_S,
        warn_frac: SWOOP_WARNS_S / PERIOD_S,
        active_frac: SWOOP_LASTS_S / PERIOD_S,
        damage_per_tick: 3.,
        foes_per_tick: None,
        push: None,
        flies: Some(Flies { by: "crag".into(), lane: [0., 18.] }),
        escape_at: [8., 0., 0.],
        swims: vec![],
        keeper: None,
    };
    h.install_hazard_site("bridge", [0.; 3], 80., vec![spot]).unwrap();
    let rat = h.mobs().next().expect("the camp has one").unit;
    (h, rat, who)
}

#[test]
fn the_frost_comes_from_whoever_sits_on_the_crag_and_never_once_it_fights() {
    let (mut h, drake, who) = bridge();
    let me = h.player(who).unwrap().unit;
    let blow = PERIOD_S - SWOOP_LASTS_S * 0.5;
    while h.time_s() < blow {
        h.tick();
    }
    let m = h.mob(drake).unwrap();
    let sweep = h.sweep_of(m).expect("it is on the wing");
    assert!((sweep.since_s - (SWOOP_WARNS_S + SWOOP_LASTS_S * 0.5)).abs() < 0.2, "{sweep:?}");
    assert!(matches!(h.hazard_phase("bridge/sweep"), Some(HazardPhase::Active(_))));
    assert!(h.fight.unit(me).hp() < h.fight.max_hp(me), "it froze who stayed");
    h.fight.aggro(drake, me);
    assert_eq!(h.hazard_phase("bridge/sweep"), Some(HazardPhase::Dormant));
    assert_eq!(h.sweep_of(h.mob(drake).unwrap()), None);
}
