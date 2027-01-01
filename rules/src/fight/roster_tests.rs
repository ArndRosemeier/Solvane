//! Exercise casts, control and death through the same seams as a player.
use super::world_only_tests::{cast_until, mob, player, world};
use super::*;
use crate::test_rules as rules;

fn trained(class: &str, level: u32) -> Sheet {
    let mut sheet = player(class, level);
    rules().add_utilities(&mut sheet, class, level).unwrap();
    sheet
}

#[test]
fn roster_orders_track_living_links_and_check_both_ends() {
    let mut f = world();
    let mage = player("magician", 1);
    let me = f.add_unit(mage.clone(), Side::Players, 0.);
    let other = f.add_unit(mage.clone(), Side::Players, 1.);
    let foe = f.add_unit(mob("beast", 2), Side::Mobs, 2.);
    let earth = f.restore_pet(me, "earth_elemental").unwrap();
    let air = f.restore_pet(me, "air_elemental").unwrap();
    let fire = f.restore_pet(me, "fire_elemental").unwrap();
    let water = f.restore_pet(me, "water_elemental").unwrap();
    assert!(f.restore_pet(me, "air_elemental").is_err());
    assert_eq!(f.pets_of(me).collect::<Vec<_>>(), [earth, air, fire, water]);
    f.set_target(me, foe);
    assert!(f.command_pet(me, PetCommand::Attack));
    for pet in f.pets_of(me) {
        assert_eq!(f.unit(pet).target(), Some(foe));
        assert!(f.unit(foe).threat_on(pet) > 0.);
    }
    assert!(f.unit(foe).threat_on(me) > 0.);
    assert!(f.recall_one(me, fire));
    assert_eq!(f.unit(fire).target(), None);
    assert_eq!(f.unit(earth).target(), Some(foe));
    assert!(!f.recall_one(other, earth));
    assert!(!f.command_pet(other, PetCommand::DismissOne(earth)));
    assert!(!f.command_pet(me, PetCommand::DismissOne(usize::MAX)));
    assert!(f.command_pet(me, PetCommand::DismissOne(earth)));
    assert!(!f.command_pet(me, PetCommand::DismissOne(earth)));
    assert_eq!(f.unit(earth).owner(), Some(me)); // historical, no longer active
    assert_eq!(f.pet_owner(earth), None);
    f.harm(water, f.max_hp(water), Cause::Swing);
    assert_eq!(f.pet_of(me), Some(fire));
    cast_until(&mut f, me, "summon_air_elemental", None, |f| {
        !f.unit(air).alive()
    });
    let new_air = f.pet_of(me).unwrap();
    assert_eq!(f.pets_of(me).collect::<Vec<_>>(), [fire, new_air]);

    let mut guest = world();
    guest.add_unit(mage.clone(), Side::Players, 0.);
    guest.add_unit(mage, Side::Players, 0.);
    guest.add_unit(mob("beast", 2), Side::Mobs, 2.);
    for id in earth..=new_air {
        guest
            .add_pet_mirror(me, f.unit(id).pet_kind().unwrap())
            .unwrap();
    }
    for id in me..=new_air {
        let wire = serde_json::to_vec(&f.mirror(id)).unwrap();
        guest
            .apply_mirror(id, &serde_json::from_slice(&wire).unwrap())
            .unwrap();
    }
    assert_eq!(guest.pets_of(me).collect::<Vec<_>>(), [fire, new_air]);
    f.harm(me, f.max_hp(me), Cause::Swing);
    assert!(!f.unit(fire).alive() && !f.unit(new_air).alive());
    assert!(f.pets_of(me).next().is_none());
}

#[test]
fn every_train_cast_builds_its_own_models_and_the_train_leaves_again() {
    let mut exercised = 0;
    for class in rules().classes.keys() {
        let sheet = trained(class, 60);
        for spell in &sheet.abilities {
            for s in &spell.effects.statuses {
                let Some(Pastime::Train {
                    creature,
                    scale,
                    count,
                    ..
                }) = s.pastime.as_deref()
                else {
                    continue;
                };
                let mut f = world();
                let me = f.add_unit(sheet.clone(), Side::Players, 0.);
                cast_until(&mut f, me, &spell.id, None, |f| f.has_tag(me, &s.id));
                assert_eq!(f.pets_of(me).count(), *count as usize, "{}", spell.id);
                assert_eq!(f.pet_of(me), None);
                for pet in f.pets_of(me) {
                    let unit = f.unit(pet);
                    assert!(unit.minion());
                    assert_eq!(unit.sheet().level, 42);
                    let kind = unit.pet_kind().unwrap();
                    assert_eq!(rules().minion(kind), Some((creature.as_str(), *scale)));
                }
                // Only the magician, whose craft is pets, keeps a train for good.
                assert_eq!(s.toggle, class == "magician", "{}", spell.id);
                if s.toggle {
                    cast_until(&mut f, me, &spell.id, None, |f| !f.has_tag(me, &s.id));
                } else {
                    assert!(s.duration <= 120. && spell.cooldown >= 300., "{}", spell.id);
                    f.set_time(f.time() + s.duration + 0.1);
                    f.tick_statuses(me);
                }
                assert_eq!(f.alive_units.len(), 1);
                exercised += 1;
            }
        }
    }
    assert_eq!(exercised, 4);
}

#[test]
fn minions_defend_and_the_last_one_takes_the_bonus_with_it() {
    let mut f = world();
    let me = f.add_unit(trained("druid", 45), Side::Players, 0.);
    let foe = f.add_unit(mob("beast", 31), Side::Mobs, 1.);
    let bystander = f.add_unit(mob("beast", 31), Side::Mobs, 1.);
    for id in [me, foe, bystander] {
        f.set_controlled(id, true);
    }
    let spell = "pack_hunt";
    cast_until(&mut f, me, spell, None, |f| f.has_tag(me, spell));
    let pets = f.pets_of(me).collect::<Vec<_>>();
    assert_eq!(pets.len(), 4);
    assert_eq!(f.unit(pets[0]).sheet().level, 31);
    f.set_target(me, bystander);
    assert!(!f.command_pet(me, PetCommand::Attack));
    f.aggro(foe, me);
    for _ in 0..5 {
        f.step();
    }
    for &pet in &pets {
        assert_eq!(f.unit(pet).target(), Some(foe));
        assert!(f.unit(pet).metrics.swings > 0);
    }
    assert!(!f.unit(bystander).engaged());
    f.harm_from(Some(foe), pets[0], f.max_hp(pets[0]), Cause::Swing);
    assert_eq!(f.pets_of(me).count(), 3);
    assert!(f.has_tag(me, spell));
    f.set_sheet(me, trained("druid", 46));
    assert_eq!(f.unit(pets[1]).sheet().level, 32);
    assert_eq!(f.pets_of(me).count(), 3);
    for &pet in &pets[1..] {
        assert!(f.has_tag(me, spell));
        assert!(f.command_pet(me, PetCommand::DismissOne(pet)));
    }
    assert!(!f.has_tag(me, spell));
    assert!(f.pets_of(me).next().is_none());
}

/// Roster's private vector excludes direct writes. Also guard the one
/// guest-only escape hatch and the narrow transitions used by fight.rs.
#[test]
fn no_sibling_bypasses_the_live_roster() {
    for entry in std::fs::read_dir(solvane_base::repo::root().join("rules/src/fight")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        if path.extension().is_some_and(|ext| ext == "rs")
            && !matches!(name, "mirror.rs" | "roster.rs" | "roster_tests.rs")
        {
            let code = std::fs::read_to_string(&path).unwrap();
            for bypass in [
                ".mirror_roster(",
                ".bind_pet(",
                ".unbind_pet(",
                ".dismiss_pet(",
            ] {
                assert!(
                    !code.contains(bypass),
                    "{name} bypasses ownership via {bypass}"
                );
            }
        }
    }
}

#[test]
fn charm_shares_a_train_and_owner_death_frees_both() {
    let mut f = world();
    let me = f.add_unit(trained("druid", 23), Side::Players, 0.);
    let rat = f.add_unit(mob("beast", 2), Side::Mobs, 2.);
    cast_until(&mut f, me, "pack_hunt", None, |f| {
        f.has_tag(me, "pack_hunt")
    });
    let wolves: Vec<_> = f.pets_of(me).collect();
    cast_until(&mut f, me, "befriend_wildkin", Some(rat), |f| {
        f.unit(rat).charmed()
    });
    assert_eq!(f.pet_of(me), Some(rat));
    assert_eq!(f.pets_of(me).count(), 5);
    assert_eq!(f.charm_remaining(rat), Some(f32::INFINITY));
    f.harm(me, f.max_hp(me), Cause::Swing);
    assert!(wolves.iter().all(|&id| !f.unit(id).alive()));
    assert!(!f.unit(rat).charmed() && f.unit(rat).alive());
    assert_eq!(f.unit(rat).target(), None);
    assert_eq!(f.unit(rat).owner(), None);
    assert!(f.pets_of(me).next().is_none());
}

#[test]
fn ending_a_procession_keeps_major_pets_and_stale_orders_cannot_recall_it() {
    let mut f = world();
    let me = f.add_unit(trained("magician", 7), Side::Players, 0.);
    let earth = f.restore_pet(me, "earth_elemental").unwrap();
    let spell = "pebble_parade";
    cast_until(&mut f, me, spell, None, |f| f.has_tag(me, spell));
    assert_eq!(f.pet_of(me), Some(earth));
    assert_eq!(f.pets_of(me).count(), 3);
    let stale = f.pets_of(me).next_back().unwrap();
    assert!(f.cancel_buff(me, spell));
    assert_eq!(f.pets_of(me).collect::<Vec<_>>(), [earth]);
    cast_until(&mut f, me, spell, None, |f| f.has_tag(me, spell));
    assert!(!f.command_pet(me, PetCommand::DismissOne(stale)));
    assert_eq!(f.pets_of(me).count(), 3);
    f.set_sheet(me, player("magician", 7));
    assert_eq!(f.pets_of(me).collect::<Vec<_>>(), [earth]);
    assert!(!f.has_tag(me, spell));
}

/// Arnd, 2027-01-01: useful but limited, or everybody becomes a pet class.
#[test]
fn a_call_comes_in_a_fight_costs_nothing_and_leaves_again() {
    let mut f = world();
    let me = f.add_unit(trained("necromancer", 60), Side::Players, 0.);
    f.set_controlled(me, true);
    let foe = f.add_unit(mob("beast", 60), Side::Mobs, 8.);
    f.set_controlled(foe, true);
    f.aggro(foe, me);
    f.step();
    assert!(f.unit(me).engaged());
    let spell = "carrion_brood";
    cast_until(&mut f, me, spell, None, |f| f.has_tag(me, spell));
    assert_eq!(f.pets_of(me).count(), 12);
    assert!(f.pet_bill(me).is_none_or(|b| b.per_second == 0.));
    let left = f.unit(me).cooldown_left(spell, f.time());
    assert!((599. ..=600.).contains(&left), "{left}");
    assert!(f.use_ability(me, spell, None).is_err());
    assert!(f.saved_cooldowns(me, 1000).contains_key(spell));
}

/// One call for each class with magic of that kind, and none alike.
#[test]
fn a_brood_dies_by_the_blow_and_the_bear_holds_an_enemy() {
    let r = rules();
    let mut callers = Vec::new();
    for (class, c) in &r.classes {
        for a in &c.utility_spells {
            if matches!(a.effects.appearance(), Some(Pastime::Train { .. })) {
                callers.push((class.as_str(), a.id.as_str()));
            }
        }
    }
    assert_eq!(callers, [("druid", "pack_hunt"), ("magician", "pebble_parade"),
        ("necromancer", "carrion_brood"), ("shaman", "winter_bear")]);
    let one = |train: &str| r.pet_sheet(&Rules::minion_kind(train), 30).unwrap();
    let (spider, wolf, bear) = (one("carrion_brood"), one("pack_hunt"), one("winter_bear"));
    let blow = mob("beast", 30).weapon_dps;
    assert!(spider.max_hp < blow, "{} {blow}", spider.max_hp);
    assert!(bear.max_hp > 2. * wolf.max_hp && wolf.max_hp > 4. * spider.max_hp);
    assert!(4. * wolf.weapon_dps > bear.weapon_dps);
    assert!(bear.threat_mult > 2. * wolf.threat_mult);
}

#[test]
fn a_spell_on_your_pet_reaches_the_one_you_picked() {
    let mut f = world();
    let me = f.add_unit(player("magician", 30), Side::Players, 0.);
    let earth = f.restore_pet(me, "earth_elemental").unwrap();
    let fire = f.restore_pet(me, "fire_elemental").unwrap();
    for pet in [earth, fire] {
        f.units[pet].hp = 1.;
    }
    assert_eq!(f.cared_pet(me), Some(fire));
    assert!(f.command_pet(me, PetCommand::Choose(earth)));
    assert!(!f.command_pet(me, PetCommand::Choose(me)));
    assert_eq!((f.cared_pet(me), f.pet_of(me)), (Some(earth), Some(fire)));
    let wire = serde_json::to_vec(&f.mirror(me)).unwrap();
    assert_eq!(serde_json::from_slice::<mirror::UnitMirror>(&wire).unwrap().chosen_pet, Some(earth));
    cast_until(&mut f, me, "mend_elemental", None, |f| f.unit(earth).hp() > 100.);
    assert!(f.unit(fire).hp() < f.unit(earth).hp());
    // It goes: the newest again. A new summon is looked after at once.
    assert!(f.release_one(me, earth));
    assert_eq!(f.cared_pet(me), Some(fire));
    assert!(f.command_pet(me, PetCommand::Choose(fire)));
    let air = f.restore_pet(me, "air_elemental").unwrap();
    assert_eq!(f.cared_pet(me), Some(air));
}
