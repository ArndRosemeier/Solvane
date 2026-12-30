//! What the helpers of a band do: for their own side in a pack, and for the
//! one who charmed them and their friends.
use super::world_only_tests::{cast_until, mob, player, world};
use super::*;

/// A fight that runs until `done`, or fails after `s` seconds.
fn runs_until(f: &mut Fight, s: f32, what: &str, done: impl Fn(&Fight) -> bool) {
    for _ in 0..(s / 0.05) as usize {
        if done(f) {
            return;
        }
        f.step();
    }
    panic!("{what}: not within {s} s");
}

const PUT: Ctx = Ctx {
    spell: true,
    threat_mult: 0.0,
    depth: 0,
    periodic: false,
    auto: false,
};

fn put(f: &mut Fight, on: UnitId, status: &str) {
    let def: StatusDef = serde_json::from_str(status).unwrap();
    f.apply_status(on, on, &def, PUT);
}

/// A helper of `family` in a pack with a fighter, both on the same warrior.
fn pack(family: &str) -> (Fight<'static>, UnitId, UnitId, UnitId) {
    let mut f = world();
    let me = f.add_unit(player("warrior", 20), Side::Players, 0.);
    f.set_controlled(me, true);
    let helper = f.add_unit(mob(family, 20), Side::Mobs, 4.);
    let mate = f.add_unit(mob("humanoid", 20), Side::Mobs, 3.);
    f.aggro(helper, me);
    f.aggro(mate, me);
    (f, me, helper, mate)
}

/// The same helper charmed for good by an enchanter with a friend, against a caster.
fn charmed(family: &str) -> (Fight<'static>, UnitId, UnitId, UnitId, UnitId) {
    let mut f = world();
    let me = f.add_unit(player("enchanter", 20), Side::Players, 0.);
    f.set_controlled(me, true);
    let friend = f.add_unit(player("wizard", 20), Side::Players, 2.);
    f.set_controlled(friend, true);
    let pet = f.add_unit(mob(family, 16), Side::Mobs, 4.);
    cast_until(&mut f, me, "dire_charm", Some(pet), |f| f.unit(pet).charmed());
    assert_eq!(f.charm_remaining(pet), Some(f32::INFINITY));
    let foe = f.add_unit(mob("humanoid_caster", 20), Side::Mobs, 8.);
    f.aggro(foe, me);
    f.set_target(me, foe);
    assert!(f.command_pet(me, PetCommand::Attack));
    (f, me, friend, pet, foe)
}

#[test]
fn a_drummer_hurries_the_band_and_a_charmed_one_its_owner_and_friends() {
    let (mut f, me, helper, mate) = pack("humanoid_drummer");
    runs_until(&mut f, 5., "the beat", |f| f.has_tag(mate, "war_beat_band") && f.has_tag(helper, "war_beat"));
    assert!(f.haste(mate, Stat::MeleeHaste) > 1.5 * f.haste(helper, Stat::MeleeHaste));
    assert!(!f.has_tag(me, "war_beat_band") && !f.has_tag(me, "war_beat"));
    let (mut f, me, friend, _, foe) = charmed("humanoid_drummer");
    runs_until(&mut f, 6., "the beat", |f| f.has_tag(me, "war_beat") && f.has_tag(friend, "war_beat"));
    assert!(f.haste(friend, Stat::SpellHaste) > 0.1 && !f.has_tag(foe, "war_beat"));
    assert!(!f.has_tag(friend, "war_beat_band"));
}

#[test]
fn a_shield_bearer_wards_the_band_and_a_charmed_one_its_owner_and_friends() {
    let ward = |f: &Fight, u: UnitId| f.units[u].statuses.iter().map(|s| s.absorb_left).sum::<f32>();
    let (mut f, _, _, mate) = pack("humanoid_shield_bearer");
    runs_until(&mut f, 3., "the wall", |f| ward(f, mate) > 0.05 * f.max_hp(mate));
    let (mut f, me, friend, _, foe) = charmed("humanoid_shield_bearer");
    runs_until(&mut f, 4., "the wall", |f| ward(f, me) > 0. && ward(f, friend) > 0.);
    assert_eq!(ward(&f, foe), 0.);
}

#[test]
fn a_chanter_takes_a_foes_mana_and_a_charmed_one_gives_it_to_its_owner_and_friends() {
    let (mut f, _, friend, _, _) = charmed("humanoid_chanter");
    let mana = |f: &Fight| f.unit(friend).pool(Resource::Mana);
    f.units[friend].pools.insert(Resource::Mana, 0.);
    let before = mana(&f);
    let share = 0.04 * f.pool_max(friend, Resource::Mana);
    let mut most = 0f32;
    for _ in 0..160 {
        let was = mana(&f);
        f.step();
        most = most.max(mana(&f) - was);
    }
    assert!(most > 0.9 * share && mana(&f) > before, "{most} of {share}");
    let mut f = world();
    let me = f.add_unit(player("wizard", 20), Side::Players, 0.);
    f.set_controlled(me, true);
    let singer = f.add_unit(mob("humanoid_chanter", 20), Side::Mobs, 8.);
    f.aggro(singer, me);
    let full = f.unit(me).pool(Resource::Mana);
    runs_until(&mut f, 12., "the drain", |f| f.unit(me).pool(Resource::Mana) < full * 0.97);
}

#[test]
fn a_spell_breaker_silences_a_party_and_a_charmed_one_stops_its_foes_casts() {
    let (mut f, _, _, _) = pack("humanoid_spell_breaker");
    let friend = f.add_unit(player("wizard", 20), Side::Players, -4.);
    f.set_controlled(friend, true);
    // The shout reaches the caster behind the one it fights.
    runs_until(&mut f, 25., "the shout", |f| f.has_cc(friend, Cc::Silence));
    let stopped = |f: &mut Fight, by: UnitId| {
        (f.take_events().iter()).any(|e| matches!(e, FightEvent::Interrupted { by: who, .. } if *who == by))
    };
    let (mut f, _, _, pet, _) = charmed("humanoid_spell_breaker");
    f.enable_events();
    for _ in 0..400 {
        f.step();
        if stopped(&mut f, pet) {
            return;
        }
    }
    panic!("the charmed breaker let every fire bolt through");
}

#[test]
fn a_cleanser_takes_curses_and_poisons_off_its_side() {
    let ill = [
        r#"{"id": "test_poison", "duration": 60, "tags": ["poison"]}"#,
        r#"{"id": "test_curse", "duration": 60, "tags": ["curse"]}"#,
    ];
    let left = |f: &Fight, u: UnitId| ["test_poison", "test_curse"].iter().filter(|t| f.has_tag(u, t)).count();
    let (mut f, _, _, mate) = pack("humanoid_cleanser");
    ill.iter().for_each(|s| put(&mut f, mate, s));
    let half = 0.5 * f.max_hp(mate);
    f.units[mate].hp = half;
    runs_until(&mut f, 4., "both", |f| left(f, mate) == 0);
    assert!(f.unit(mate).hp() > half);
    let (mut f, me, friend, _, foe) = charmed("humanoid_cleanser");
    for u in [me, friend, foe] {
        put(&mut f, u, ill[0]);
    }
    runs_until(&mut f, 5., "the party", |f| left(f, me) + left(f, friend) == 0);
    assert_eq!(left(&f, foe), 1);
}

#[test]
fn a_hex_makes_its_bearer_take_more_from_everyone() {
    let (mut f, me, _, mate) = pack("humanoid_hexer");
    runs_until(&mut f, 30., "the hex", |f| f.has_tag(me, "brittle"));
    assert!(!f.has_tag(mate, "brittle") && f.stat(me, Stat::DamageTakenPct) > 0.3);
    let (mut f, me, _, _, foe) = charmed("humanoid_hexer");
    runs_until(&mut f, 30., "the hex", |f| f.has_tag(foe, "brittle"));
    assert!((f.stat(foe, Stat::DamageTakenPct) - 0.15).abs() < 1e-6 && !f.has_tag(me, "brittle"));
}

/// What a helper does for its band it does weaker for whoever charms it.
#[test]
fn every_helper_has_one_power_for_its_band_and_one_for_its_charmer() {
    let rules = crate::test_rules();
    for id in ["drummer", "shield_bearer", "chanter", "spell_breaker", "cleanser", "hexer"] {
        let f = rules.mobs.families.iter().find(|f| f.id == format!("humanoid_{id}")).unwrap();
        let with = |c: Condition| f.abilities.iter().filter(|a| a.requires.contains(&c)).count();
        assert_eq!((with(Condition::Uncharmed), with(Condition::Charmed)), (1, 1), "{id}");
    }
}
