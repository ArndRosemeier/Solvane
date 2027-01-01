//! Worn gear's fight stats (`ItemStat::takes_effect`): each one changes what
//! the fight does once it is on a unit as a status mod.

use super::*;
use crate::GearSpec;

use crate::test_rules as rules;

fn player(f: &mut Fight<'static>, class: &str) -> UnitId {
    let gear = GearSpec {
        ilvl: 20,
        rarity: Rarity::Uncommon,
    };
    let sheet = rules()
        .player_sheet(class, "human", 20, gear, "normal")
        .unwrap();
    let p = f.add_unit(sheet, Side::Players, 0.);
    f.set_controlled(p, true);
    p
}

fn mob(f: &mut Fight<'static>, family: &str) -> UnitId {
    let sheet = rules()
        .mob_sheet(family, Rank::Standard, 20, "normal")
        .unwrap();
    let m = f.add_unit(sheet, Side::Mobs, 3.);
    f.set_controlled(m, true);
    m
}

/// What a worn item with these stats puts on its wearer.
fn wear(f: &mut Fight<'static>, id: UnitId, mods: &[(Stat, f32)]) {
    let def = StatusDef {
        id: crate::gear::GEAR_STATUS.into(),
        toggle: true,
        tags: vec![crate::gear::PASSIVE_TAG.into()],
        mods: mods
            .iter()
            .map(|&(stat, value)| StatMod {
                stat,
                value,
                per_level: 0.0,
            })
            .collect(),
        ..serde_json::from_str::<StatusDef>(r#"{"id": "x"}"#).unwrap()
    };
    f.apply_passive_statuses(id, vec![def]);
}

const BLOW: Ctx = Ctx {
    periodic: false,
    ..TICK
};

#[test]
fn bane_hurts_only_the_undead_and_dot_power_only_ticks() {
    let r = rules();
    let mut f = Fight::new(r, 3, r.combat.tick);
    let me = player(&mut f, "cleric");
    let bones = mob(&mut f, "skeleton");
    let wolf = mob(&mut f, "beast");
    assert_eq!(f.dealt_mult(me, bones, BLOW), 1.0);
    wear(&mut f, me, &[(Stat::BaneDamagePct, 0.1), (Stat::PeriodicDamagePct, 0.2)]);
    assert!((f.dealt_mult(me, bones, BLOW) - 1.1).abs() < 1e-5);
    assert_eq!(f.dealt_mult(me, wolf, BLOW), 1.0);
    assert!((f.dealt_mult(me, wolf, TICK) - 1.2).abs() < 1e-5);
    assert!((f.dealt_mult(me, bones, TICK) - 1.32).abs() < 1e-5);
}

#[test]
fn pet_power_raises_the_pets_blows_and_health() {
    let r = rules();
    let mut f = Fight::new(r, 3, r.combat.tick);
    let me = player(&mut f, "magician");
    let wolf = mob(&mut f, "beast");
    let pet = f.summon(me, "fire_elemental").unwrap();
    let hp = f.max_hp(pet);
    assert_eq!(f.dealt_mult(pet, wolf, BLOW), 1.0);
    wear(&mut f, me, &[(Stat::PetPowerPct, 0.25)]);
    assert!((f.dealt_mult(pet, wolf, BLOW) - 1.25).abs() < 1e-5);
    assert!((f.max_hp(pet) - hp * 1.25).abs() < 0.01);
    assert_eq!(f.dealt_mult(me, wolf, BLOW), 1.0, "the owner's own blows stay");
}

#[test]
fn flat_regen_mends_in_a_fight_and_shows_on_the_gauge() {
    let r = rules();
    let mut f = Fight::new(r, 3, r.combat.tick);
    let me = player(&mut f, "wizard");
    let wolf = mob(&mut f, "beast");
    f.set_target(me, wolf);
    f.engage();
    f.units[me].hp = f.max_hp(me) * 0.5;
    let before = f.unit(me).hp();
    f.regen(me);
    let natural = f.unit(me).hp() - before;
    wear(&mut f, me, &[(Stat::Regen(Resource::Hp), 6.0), (Stat::Regen(Resource::Mana), 3.0)]);
    let before = f.unit(me).hp();
    f.regen(me);
    let mended = f.unit(me).hp() - before - natural;
    assert!((mended - 6.0 * f.dt).abs() < 1e-3, "{mended}");
    let rates = f.recovery_rates(me);
    let steady = |g: &Gauge| {
        g.parts
            .iter()
            .filter(|p| p.source == RecoverySource::Steady)
            .map(|p| p.per_second)
            .sum::<f32>()
    };
    assert_eq!(steady(&rates.hp), 6.0);
    assert_eq!(steady(rates.pool.as_ref().unwrap()), 3.0);
}

#[test]
fn poise_shrugs_off_stuns_and_knockbacks() {
    let r = rules();
    let mut f = Fight::new(r, 3, r.combat.tick);
    let me = player(&mut f, "warrior");
    assert_eq!(f.poise(me), 0.0);
    wear(&mut f, me, &[(Stat::Poise, 2.0)]);
    assert_eq!(f.poise(me), 0.9, "never immune");
}

/// An enchantment made of one proc, as an item gives it.
fn enchant(f: &mut Fight<'static>, id: UnitId, proc: &str) {
    let def = format!(r#"{{"id": "aspect_x", "toggle": true, "tags": ["aspect"], "procs": [{proc}]}}"#);
    f.apply_passive_statuses(id, vec![serde_json::from_str(&def).unwrap()]);
}

const BURST: &str = r#"{"trigger": "on_kill", "around": 6, "effects": [
    {"damage": {"amount": {"flat": 50}, "type": "fire"}, "heal": {"amount": {"max_hp_pct": 0.1}}}]}"#;

#[test]
fn a_kill_bursts_over_the_foes_in_the_fight_and_mends_the_killer_once() {
    let r = rules();
    let mut f = Fight::new(r, 3, r.combat.tick);
    let me = player(&mut f, "warrior");
    let [prey, near, asleep, idle, far] = [(); 5].map(|_| mob(&mut f, "beast"));
    f.units[far].pos = [40.0, 0.0, 0.0];
    for m in [prey, near, asleep, far] {
        f.aggro(m, me);
    }
    let mez = r#"{"id": "sleep", "duration": 20, "cc": "mez", "tags": ["mez"], "unresistable": true}"#;
    f.apply_status(me, asleep, &serde_json::from_str(mez).unwrap(), BLOW);
    assert!(f.has_cc(asleep, Cc::Mez) && !f.units[idle].engaged);
    enchant(&mut f, me, BURST);
    f.units[me].hp *= 0.5;
    let (hp, before) = (f.units[me].hp, [near, asleep, idle, far].map(|m| f.units[m].hp));
    f.take_damage(me, prey, 1e6, BLOW, 0.0, false);
    assert!(!f.units[prey].alive);
    assert!(f.units[near].hp < before[0], "the one beside it burns");
    assert_eq!([asleep, idle, far].map(|m| f.units[m].hp), [before[1], before[2], before[3]]);
    let healed = (f.units[me].hp - hp) / f.max_hp(me);
    assert!(healed > 0.05 && healed < 0.2, "mended by {healed} of full health");
}

#[test]
fn a_kill_by_the_pet_counts_for_its_owner() {
    let r = rules();
    let mut f = Fight::new(r, 3, r.combat.tick);
    let me = player(&mut f, "magician");
    let prey = mob(&mut f, "beast");
    f.aggro(prey, me);
    enchant(&mut f, me, BURST);
    f.summon(me, "earth_elemental").unwrap();
    f.units[me].hp *= 0.5;
    let (pet, hp) = (f.pet_of(me).unwrap(), f.units[me].hp);
    f.take_damage(pet, prey, 1e6, BLOW, 0.0, false);
    assert!(f.units[me].hp > hp);
}

#[test]
fn a_proc_of_one_school_waits_for_that_kind_of_damage() {
    let r = rules();
    let mut f = Fight::new(r, 3, r.combat.tick);
    let me = player(&mut f, "wizard");
    let foe = mob(&mut f, "beast");
    enchant(&mut f, me, r#"{"trigger": "on_hit", "school": "fire", "effects": {"resources": [{"resource": "mana", "on": "self", "pct_of_max": 0.1}]}}"#);
    f.change_pool(me, Resource::Mana, -1e6);
    for (kind, gains) in [("cold", false), ("fire", true)] {
        let d: Damage = serde_json::from_str(&format!(r#"{{"amount": {{"flat": 5}}, "type": "{kind}"}}"#)).unwrap();
        // A few times: a spell can be resisted in full.
        (0..20).for_each(|_| f.hit(me, foe, &d, BLOW));
        assert_eq!(f.units[me].pool(Resource::Mana) > 0.0, gains, "{kind}");
    }
}
