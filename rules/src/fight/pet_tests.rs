//! Exercise the shipped kits through the same casting seam as the host.
use super::*;
use solvane_base::flat;

use crate::test_rules as rules;

fn player(class: &str, race: &str, level: u32) -> Sheet {
    let gear = crate::GearSpec {
        ilvl: level,
        rarity: Rarity::Uncommon,
    };
    rules()
        .player_sheet(class, race, level, gear, "normal")
        .unwrap()
}

fn cast(f: &mut Fight, user: UnitId, spell: &str) {
    if f.use_ability(user, spell, None).unwrap() == Used::Casting {
        f.t = f.unit(user).cast.as_ref().unwrap().ends;
        f.finish_cast(user);
    }
}

fn orders_fixture() -> (Fight<'static>, UnitId, UnitId, UnitId, UnitId) {
    let mut f = Fight::new(rules(), 7, 0.05);
    f.set_space(Line);
    let owner = f.add_unit(player("magician", "elf", 1), Side::Players, 0.);
    let pet = f.restore_pet(owner, "earth_elemental").unwrap();
    let first = f.add_unit(player("warrior", "human", 1), Side::Mobs, 5.);
    let second = f.add_unit(player("warrior", "human", 1), Side::Mobs, 6.);
    for id in [owner, first, second] {
        f.set_controlled(id, true);
    }
    (f, owner, pet, first, second)
}

#[test]
fn attack_commits_to_one_target_until_lost_even_when_passive() {
    use PetCommand::*;
    let (mut f, owner, pet, first, second) = orders_fixture();
    assert!(!f.command_pet(usize::MAX, Attack));
    assert!(!f.command_pet(first, Follow));
    assert!(f.command_pet(owner, Stay));
    assert!(f.command_pet(owner, Stance(PetStance::Passive)));
    assert!(!f.command_pet(owner, Attack));
    assert!(f.pet_staying(owner));
    assert!(!f.can_follow(pet));
    f.set_target(owner, first);
    assert!(f.pet_can_attack(owner));
    assert!(f.command_pet(owner, Attack));
    assert!(!f.pet_staying(owner));
    assert!(f.unit(first).engaged() && f.unit(owner).engaged());
    f.set_target(owner, second);
    f.clear_target(owner);
    f.aggro(second, owner);
    f.step();
    assert_eq!(f.unit(pet).target(), Some(first));
    assert!(f.distance(pet, first) < 5.);
    f.lay_dead(first);
    f.set_target(owner, first);
    f.step();
    assert!(!f.pet_can_attack(owner));
    assert!(!f.command_pet(owner, Attack));
    assert_eq!(f.unit(pet).target(), None);
    assert!(f.command_pet(owner, Stance(PetStance::Defensive)));
    assert_eq!(f.unit(pet).target(), Some(second));
}

#[test]
fn stay_recall_and_passive_resist_retaliation_without_erasing_threat() {
    use PetCommand::*;
    let (mut f, owner, pet, first, second) = orders_fixture();
    f.aggro(first, owner);
    f.step();
    let pos = f.unit(pet).pos();
    assert_eq!(f.unit(pet).target(), Some(first));
    for command in [
        Stay,
        Stance(PetStance::Aggressive),
        Follow,
        Stance(PetStance::Passive),
    ] {
        assert!(f.command_pet(owner, command));
        f.aggro(pet, first);
        f.set_target(pet, first);
        f.take_damage(
            first,
            pet,
            1.,
            Ctx {
                spell: false,
                threat_mult: 1.,
                depth: 0,
                periodic: false,
                auto: false,
            },
            0.,
            false,
        );
        assert_eq!(f.unit(pet).target(), None);
        f.step();
        assert_eq!(f.unit(pet).target(), None);
        assert_eq!(f.unit(pet).pos(), pos);
        assert!(f.unit(first).threat_on(owner) > 0.);
        assert_eq!(
            f.can_follow(pet),
            matches!(command, Follow | Stance(PetStance::Passive))
        );
    }
    assert!(f.command_pet(owner, Stance(PetStance::Aggressive)));
    assert_eq!(f.unit(pet).target(), Some(first));
    assert!(f.command_pet(owner, Follow));
    f.reset(first);
    f.calm();
    f.aggro(second, owner);
    f.step();
    assert_eq!(f.unit(pet).target(), Some(second));
}

#[test]
fn defense_ignores_aggro_on_a_party_member_until_the_enemy_turns() {
    let (mut f, owner, pet, first, second) = orders_fixture();
    let ally = f.add_unit(player("warrior", "human", 1), Side::Players, 0.);
    f.aggro(first, ally);
    f.set_target(first, ally);
    f.aggro(first, owner);
    f.step();
    assert_eq!(f.unit(pet).target(), None);
    f.set_target(first, owner);
    f.step();
    assert_eq!(f.unit(pet).target(), Some(first));
    f.set_target(first, ally);
    f.aggro(second, owner);
    f.set_target(second, owner);
    f.step();
    assert_eq!(f.unit(pet).target(), Some(first));
    f.lay_dead(first);
    f.step();
    assert_eq!(f.unit(pet).target(), Some(second));
}

#[test]
fn aggression_prioritizes_danger_to_the_owner_and_defense_stays_committed() {
    use PetCommand::*;
    let (mut f, owner, pet, first, second) = orders_fixture();
    let ally = f.add_unit(player("warrior", "human", 1), Side::Players, 0.);
    f.set_controlled(ally, true);
    f.aggro(first, pet);
    f.step();
    assert_eq!(f.unit(pet).target(), Some(first));
    f.aggro(second, ally);
    f.set_target(owner, second);
    f.step();
    assert_eq!(f.unit(pet).target(), Some(first));
    f.aggro(second, owner);
    // The enemy still targets the ally. Only threat ties it to the owner.
    assert_eq!(f.unit(second).target(), Some(ally));
    assert!(f.unit(second).threat_on(owner) > 0.);
    f.step();
    assert_eq!(f.unit(pet).target(), Some(first));
    assert!(f.command_pet(owner, Stance(PetStance::Aggressive)));
    assert_eq!(f.unit(pet).target(), Some(second));
    f.reset(second);
    f.step();
    assert_eq!(f.unit(pet).target(), Some(first));
    assert!(!f.unit(second).engaged());
}

#[test]
fn pet_mirror_defaults_are_cheap_and_each_pet_has_its_own_orders() {
    use PetCommand::*;
    let (mut host, owner, pet, first, _) = orders_fixture();
    let (mut guest, ..) = orders_fixture();
    let old = serde_json::to_value(host.mirror(pet)).unwrap();
    for state in [
        old.clone(),
        serde_json::to_value(host.mirror(owner)).unwrap(),
    ] {
        assert!(state.get("ps").is_none() && state.get("stay").is_none());
    }
    host.set_target(owner, first);
    for order in [Stay, Stance(PetStance::Passive), Attack, Follow] {
        let wire = serde_json::to_string(&order).unwrap();
        assert!(host.command_pet(owner, serde_json::from_str(&wire).unwrap()));
        for id in [owner, pet] {
            let frame = serde_json::to_string(&host.mirror(id)).unwrap();
            guest
                .apply_mirror(id, &serde_json::from_str(&frame).unwrap())
                .unwrap();
        }
        assert_eq!(guest.pet_stance(owner), host.pet_stance(owner));
        assert_eq!(guest.pet_staying(owner), host.pet_staying(owner));
        assert_eq!(guest.unit(pet).target(), host.unit(pet).target());
        assert!(guest.pet_can_attack(owner));
    }
    guest
        .apply_mirror(pet, &serde_json::from_value(old).unwrap())
        .unwrap();
    assert_eq!(guest.pet_stance(owner), PetStance::Defensive);
    assert!(!guest.pet_staying(owner));
    assert!(host.command_pet(owner, Stay));
    let next = host.summon(owner, "fire_elemental").unwrap();
    assert_ne!(pet, next);
    assert!(host.unit(pet).alive() && host.staying(pet));
    assert_eq!(host.pet_stance(owner), PetStance::Passive);
    assert!(!host.staying(next));
    assert!(host.command_pet(owner, Follow));
    assert!(!host.staying(pet));
}

#[test]
fn simulated_pull_still_assists_the_rotations_target() {
    let mut f = Fight::new(rules(), 7, 0.05);
    let owner = f.add_unit(player("magician", "elf", 1), Side::Players, 0.);
    let pet = f.restore_pet(owner, "earth_elemental").unwrap();
    let first = f.add_unit(player("warrior", "human", 1), Side::Mobs, 4.);
    let second = f.add_unit(player("warrior", "human", 1), Side::Mobs, 5.);
    f.set_target(owner, first);
    f.engage();
    f.step();
    assert_eq!(f.unit(pet).target(), Some(first));
    f.set_target(owner, second);
    f.step();
    assert_eq!(f.unit(pet).target(), Some(second));
}

#[test]
fn adding_elementals_needs_mana_and_a_finished_cast() {
    let mut f = Fight::new(rules(), 7, 0.05);
    let owner = f.add_unit(player("magician", "elf", 1), Side::Players, 0.);
    cast(&mut f, owner, "summon_elemental");
    let earth = f.pet_of(owner).unwrap();
    let air = "summon_air_elemental";
    f.change_pool(owner, Resource::Mana, -f.unit(owner).pool(Resource::Mana));
    assert_eq!(f.use_ability(owner, air, None), Err(Refused::Cost));
    assert_eq!(f.pet_of(owner), Some(earth));

    f.refill(owner);
    assert_eq!(f.use_ability(owner, air, None), Ok(Used::Casting));
    assert_eq!(
        f.use_ability(owner, "summon_fire_elemental", None),
        Err(Refused::Busy)
    );
    f.stop_cast(owner);
    assert_eq!(f.pet_of(owner), Some(earth));

    cast(&mut f, owner, air);
    assert!(f.unit(earth).alive());
    assert_eq!(f.pets_of(owner).count(), 2);
    assert_eq!(
        f.unit(f.pet_of(owner).unwrap()).pet_kind(),
        Some("air_elemental")
    );
}

#[test]
fn every_summon_casts_and_restores_only_for_its_owner() {
    let spells = [
        ("magician", "elf", 1, "summon_elemental", "earth_elemental"),
        (
            "magician",
            "elf",
            1,
            "summon_fire_elemental",
            "fire_elemental",
        ),
        (
            "magician",
            "elf",
            1,
            "summon_air_elemental",
            "air_elemental",
        ),
        (
            "magician",
            "elf",
            1,
            "summon_water_elemental",
            "water_elemental",
        ),
        (
            "necromancer",
            "human",
            3,
            "animate_bone_servant",
            "bone_servant",
        ),
        (
            "enchanter",
            "elf",
            5,
            "summon_mirror_thrall",
            "mirror_thrall",
        ),
        ("shaman", "orc", 16, "call_spirit_wolf", "spirit_wolf"),
        (
            "shadowknight",
            "orc",
            16,
            "raise_bone_vanguard",
            "bone_vanguard",
        ),
    ];
    assert_eq!(spells.len(), rules().mobs.pets.len());
    for (class, race, level, spell, kind) in spells {
        let mut f = Fight::new(rules(), 7, 0.05);
        let owner = f.add_unit(player(class, race, level), Side::Players, 0.);
        cast(&mut f, owner, spell);
        let pet = f.pet_of(owner).unwrap();
        assert_eq!(f.unit(pet).pet_kind(), Some(kind));
        assert_eq!(f.unit(pet).owner(), Some(owner));
        if class == "magician" {
            assert_eq!(f.unit(owner).sheet().abilities[0].id, "summon_elemental");
            assert_eq!(f.unit(owner).metrics.spent["Mana"], 25.);
            f.refill(owner);
            for &(_, _, _, other, _) in &spells[..4] {
                assert_eq!(f.unit(owner).cooldown_left(other, f.time()), 0.);
                assert!(
                    f.ability_states(owner)
                        .any(|(a, state)| a.id == other && state.usable),
                    "{spell} -> {other}"
                );
            }
        }
        f.lay_dead(pet);
        let restored = f.restore_pet(owner, kind).unwrap();
        assert_eq!(f.pet_of(owner), Some(restored));
        assert_eq!(f.unit(restored).hp(), f.max_hp(restored));
    }
}

#[test]
fn pet_support_needs_a_living_pet_and_mend_spares_the_caster_threat() {
    let mut f = Fight::new(rules(), 7, 0.05);
    for (class, spells) in [
        (
            "magician",
            &[
                "mend_elemental",
                "cinder_mantle",
                "burnout",
                "elemental_bastion",
                "prismatic_convergence",
            ][..],
        ),
    ] {
        let user = f.add_unit(player(class, "elf", 60), Side::Players, 0.);
        for &spell in spells {
            let (_, state) = f.ability_states(user).find(|(a, _)| a.id == spell).unwrap();
            assert!(state.requires_pet && !state.usable);
            assert_eq!(
                f.use_ability(user, spell, None),
                Err(Refused::NoPet),
                "{spell}"
            );
        }
    }
    let mage = f.add_unit(player("magician", "elf", 5), Side::Players, 0.);
    let pet = f.restore_pet(mage, "earth_elemental").unwrap();
    let before = f.unit(mage).pool(Resource::Mana);
    assert!(f
        .ability_states(mage)
        .any(|(a, s)| a.id == "mend_elemental" && s.usable));
    f.use_ability(mage, "mend_elemental", None).unwrap();
    f.lay_dead(pet);
    f.t += 2.;
    f.finish_cast(mage);
    assert_eq!(f.unit(mage).pool(Resource::Mana), before);
    assert_eq!(f.unit(mage).cooldown_left("mend_elemental", f.time()), 0.);
    let pet = f.restore_pet(mage, "earth_elemental").unwrap();
    let enemy = f.add_unit(player("warrior", "human", 5), Side::Mobs, 1.);
    f.aggro(enemy, pet);
    let share = f.unit(enemy).threat_on(mage);
    let hp = f.max_hp(pet);
    f.harm(pet, hp * 0.5, Cause::Swing);
    for tag in ["poison", "disease"] {
        let debuff =
            serde_json::from_value(serde_json::json!({"id":tag,"tags":[tag],"duration":10}))
                .unwrap();
        f.give_status(pet, &debuff);
    }
    cast(&mut f, mage, "mend_elemental");
    assert!(f.unit(pet).hp() > hp * 0.8);
    assert_ne!(f.has_tag(pet, "poison"), f.has_tag(pet, "disease"));
    assert_eq!(f.unit(enemy).threat_on(mage), share, "mending the pet adds none");
}

#[test]
fn slot_readiness_matches_scaled_cost_and_only_checks_sight_once() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct Wall(Arc<AtomicUsize>);
    impl Space for Wall {
        fn distance(&self, a: Pos, b: Pos) -> f32 {
            Line.distance(a, b)
        }
        fn sees(&self, _: Pos, _: Pos) -> bool {
            self.0.fetch_add(1, Ordering::Relaxed);
            false
        }
    }

    let mut f = Fight::new(rules(), 7, 0.05);
    let mage = f.add_unit(player("magician", "elf", 10), Side::Players, 0.);
    let foe = f.add_unit(player("warrior", "human", 10), Side::Mobs, 2.);
    f.set_target(mage, foe);
    let spell = "summon_elemental";
    let ready = |f: &Fight| {
        f.ability_states(mage)
            .any(|(a, s)| a.id == spell && s.usable)
    };
    assert!(ready(&f));
    // At level ten the listed 65 mana is below the actual scaled cost.
    f.change_pool(
        mage,
        Resource::Mana,
        65. - f.unit(mage).pool(Resource::Mana),
    );
    assert!(!ready(&f));
    assert_eq!(f.use_ability(mage, spell, None), Err(Refused::Cost));
    f.refill(mage);
    let rays = Arc::new(AtomicUsize::new(0));
    f.set_space(Wall(rays.clone()));
    assert!(f
        .ability_states(mage)
        .filter(|(a, _)| a.target == TargetKind::Enemy)
        .all(|(_, s)| !s.usable));
    assert_eq!(rays.load(Ordering::Relaxed), 1);
    assert_eq!(
        f.use_ability(mage, "elemental_bolt", None),
        Err(Refused::Sight)
    );
    assert_eq!(rays.load(Ordering::Relaxed), 2);
}

#[test]
fn elemental_bolt_uses_the_casters_own_pet_type() {
    let mut f = Fight::new(rules(), 7, 0.05);
    f.enable_events();
    let foe = f.add_unit(player("warrior", "human", 10), Side::Mobs, 1.);
    for (pet, dtype) in [
        ("earth_elemental", DamageType::Blunt),
        ("fire_elemental", DamageType::Fire),
        ("air_elemental", DamageType::Lightning),
        ("water_elemental", DamageType::Cold),
        ("", DamageType::Fire),
    ] {
        let mage = f.add_unit(player("magician", "elf", 10), Side::Players, 0.);
        if !pet.is_empty() {
            f.restore_pet(mage, pet).unwrap();
        }
        f.set_target(mage, foe);
        // Spells may be resisted. Check the first hit the host resolves.
        let hit = (0..5).find_map(|_| {
            f.refill(mage);
            f.refill(foe);
            cast(&mut f, mage, "elemental_bolt");
            f.take_events().into_iter().find_map(|e| match e {
                FightEvent::Hit {
                    user,
                    target,
                    dtype,
                    ..
                } if user == mage && target == foe => Some(dtype),
                _ => None,
            })
        });
        assert_eq!(hit, Some(dtype), "{pet}");
    }
}

#[test]
fn unaugmented_summons_have_role_specific_health_at_their_early_levels() {
    for (class, kind, level, hp) in [
        ("magician", "earth_elemental", 5, 539.),
        ("magician", "air_elemental", 5, 360.),
        ("magician", "water_elemental", 5, 340.),
        ("magician", "fire_elemental", 5, 200.),
        ("necromancer", "bone_servant", 5, 300.),
        ("enchanter", "mirror_thrall", 5, 250.),
        ("shaman", "spirit_wolf", 16, 835.),
        ("shadowknight", "bone_vanguard", 16, 637.),
    ] {
        let mut f = Fight::new(rules(), 7, 0.05);
        let owner = f.add_unit(player(class, "human", level), Side::Players, 0.);
        let pet = f.restore_pet(owner, kind).unwrap();
        assert!((f.max_hp(pet) - hp).abs() < 1., "{kind}: {}", f.max_hp(pet));
        assert_eq!(f.unit(pet).hp(), f.max_hp(pet));
    }
}

#[test]
fn elemental_roles_taunt_reflect_interrupt_and_strike() {
    struct Hill;
    impl Space for Hill {
        fn distance(&self, a: Pos, b: Pos) -> f32 {
            flat::dist([a[0], a[1]], [b[0], b[1]])
        }
        fn ground_y(&self, p: Pos) -> f32 {
            p[0] * 0.5
        }
    }
    let mut f = Fight::new(rules(), 7, 0.05);
    f.set_space(Hill);
    let owner = f.add_unit(player("magician", "elf", 10), Side::Players, 0.);
    let foe = f.add_unit_at(player("magician", "elf", 10), Side::Mobs, [10., 5., 0.]);
    f.set_target(owner, foe);
    f.aggro(foe, owner);
    let earth = f.restore_pet(owner, "earth_elemental").unwrap();
    for _ in 0..50 {
        f.move_unit(earth);
    }
    assert!(f.unit(earth).pos()[1] > 3.);
    // Crowd control can be resisted. Give the next cast its normal cooldown.
    for _ in 0..5 {
        f.decide(earth);
        if f.has_cc(foe, Cc::Root) {
            break;
        }
        f.t += 12.;
    }
    assert_eq!(f.unit(foe).target(), Some(earth));
    assert!(!f.can_follow(foe));
    f.lay_dead(earth);
    let fire = f.restore_pet(owner, "fire_elemental").unwrap();
    assert!(f.has_tag(fire, "flame_barbs"));
    f.decide(fire);
    assert!(f.unit(fire).cooldown_left("flame_burst", f.time()) > 0.);
    f.set_pos(foe, [1., 0., 0.]);
    f.set_target(foe, fire);
    let before = f.unit(foe).hp();
    for _ in 0..5 {
        f.auto_attack(foe);
        if f.unit(fire).metrics.procs.contains_key("flame_barbs") {
            break;
        }
        f.t += 4.;
    }
    assert!(f.unit(fire).metrics.procs.contains_key("flame_barbs"));
    // No outgoing action by Fire during these swings. The shield itself must hurt the attacker.
    assert!(f.unit(foe).hp() < before);
    f.lay_dead(fire);
    let air = f.restore_pet(owner, "air_elemental").unwrap();
    for _ in 0..5 {
        f.use_ability(foe, "elemental_bolt", Some(owner)).unwrap();
        assert!(f.unit(foe).casting());
        // Air waits for the end of the cast bar, where an interrupt costs the most.
        f.decide(air);
        assert!(f.unit(foe).casting());
        let (_, _, _, all) = f.unit(foe).cast_bar(f.t).unwrap();
        f.t += all - 0.3;
        f.decide(air);
        assert!(!f.unit(foe).casting());
        if f.has_cc(foe, Cc::Stun) {
            break;
        }
        f.t += 12.;
    }
    assert!(f.has_cc(foe, Cc::Stun));
    f.lay_dead(air);
    let water = f.restore_pet(owner, "water_elemental").unwrap();
    for other in [earth, fire, air] {
        assert!(f.unit(water).sheet().weapon_dps > f.unit(other).sheet().weapon_dps);
    }
}

#[test]
fn all_summons_close_to_contact_before_the_first_swing() {
    let reach = rules().mobs.pet_rules.melee_reach_m;
    assert_eq!(reach, 1.25);
    for kind in &rules().mobs.pets {
        let mut f = Fight::new(rules(), 7, 0.05);
        f.enable_events();
        let owner = f.add_unit(player("magician", "elf", 16), Side::Players, 0.);
        let foe = f.add_unit(player("warrior", "human", 16), Side::Mobs, 3.);
        f.set_controlled(owner, true);
        f.set_controlled(foe, true);
        f.set_target(owner, foe);
        f.aggro(foe, owner);
        let pet = f.summon(owner, &kind.id).unwrap();
        assert_eq!(f.unit(pet).sheet().reach, reach);
        assert_eq!(f.unit(pet).sheet().behaviour.preferred_range, reach);
        let mut contact = false;
        for _ in 0..20 {
            f.step();
            if f.take_events().iter().any(|e| matches!(e, FightEvent::Swing { unit, target } if *unit == pet && *target == foe)) {
                assert!(f.distance(pet, foe) <= reach + 0.05, "{}", kind.id);
                contact = true;
                break;
            }
        }
        assert!(contact, "{} never reached its foe", kind.id);
    }
}

#[test]
fn spirit_wolf_interrupts_a_cast_in_reach_then_bites_and_bleeds() {
    let mut f = Fight::new(rules(), 7, 0.05);
    f.enable_events();
    let owner = f.add_unit(player("shaman", "orc", 16), Side::Players, 0.);
    let foe = f.add_unit(player("magician", "elf", 16), Side::Mobs, 3.);
    f.set_controlled(owner, true);
    f.set_controlled(foe, true);
    f.set_target(owner, foe);
    f.aggro(foe, owner);
    let wolf = f.restore_pet(owner, "spirit_wolf").unwrap();
    f.use_ability(foe, "elemental_bolt", Some(owner)).unwrap();
    f.step();
    assert!(f.unit(foe).casting(), "cannot interrupt from three metres");
    for _ in 0..20 {
        f.step();
    }
    assert!(!f.unit(foe).casting());
    assert!(f.take_events().iter().any(|e| matches!(e,
        FightEvent::Interrupted { unit, by, .. } if *unit == foe && *by == wolf)));
    assert!(f.has_tag(foe, "bleed"));
    for _ in 0..80 {
        f.step();
    }
    assert!(f.take_events().iter().any(|e| matches!(e, FightEvent::Hit {
        user, target, amount, cause: Cause::Status(id), ..
    } if *user == wolf && *target == foe && *amount > 0. && id == "spirit_bite_bleed")));
}

#[test]
fn dismiss_sends_the_summon_away_and_leaves_its_foes() {
    let (mut f, owner, pet, first, _) = orders_fixture();
    f.aggro(first, owner);
    f.step();
    assert!(f.unit(pet).engaged());
    assert!(f.command_pet(owner, PetCommand::Dismiss));
    assert_eq!(f.pet_of(owner), None);
    assert!(!f.unit(pet).alive() && !f.unit(pet).engaged());
    assert!(!f.command_pet(owner, PetCommand::Dismiss));
    f.step();
    assert_ne!(f.unit(first).target(), Some(pet));
    // A new summon answers as before.
    assert!(f.restore_pet(owner, "earth_elemental").is_ok());
}

/// Arnd (2026-12-14): only the Earth Elemental taunts in full; necromancer and
/// enchanter pets hold a foe much more weakly; every other pet cannot taunt.
#[test]
fn only_the_earth_elemental_taunts_and_undead_and_thrall_hold_weakly() {
    let weak = ["bone_servant", "mirror_thrall"];
    let earth = rules().pet("earth_elemental").unwrap();
    for p in &rules().mobs.pets {
        let taunts = p
            .abilities
            .iter()
            .any(|a| a.effects.threat.as_ref().is_some_and(|t| t.taunt));
        let mult = if p.threat_mult > 0.0 {
            p.threat_mult
        } else {
            1.0
        };
        if p.id == "earth_elemental" {
            assert!(taunts, "the Earth Elemental keeps its taunt");
        } else if weak.contains(&p.id.as_str()) {
            assert!(
                !taunts && mult > 1.0 && mult <= earth.threat_mult * 0.5,
                "{}: {mult}",
                p.id
            );
        } else {
            assert!(!taunts && mult <= 1.0, "{} must not taunt: {mult}", p.id);
        }
    }
    let pools = &rules().augments.pools;
    for class in ["shaman", "shadowknight"] {
        assert!(
            !pools[class].iter().any(|a| a == "taunting_bond"),
            "{class}"
        );
    }
}

#[test]
fn a_pets_killer_turns_a_little_on_its_owner() {
    let killed_by_blow = |f: &mut Fight, mob: UnitId, pet: UnitId| {
        let d: Damage = serde_json::from_str(r#"{"amount":{"flat":1},"type":"blunt"}"#).unwrap();
        let ctx = Ctx {
            spell: true,
            threat_mult: 1.0,
            depth: 0,
            periodic: true,
            auto: false,
        };
        let hp = f.unit(pet).hp;
        f.deal(mob, pet, hp * 100.0, &d, ctx);
    };
    let killed_by_field = |f: &mut Fight, mob: UnitId, pet: UnitId| {
        let hp = f.unit(pet).hp;
        f.harm_from(Some(mob), pet, hp * 100.0, Cause::Status("field".into()));
    };
    let c = &rules().combat;
    assert!(c.threat_pet_death > 0.0 && c.threat_pet_share > 0.0 && c.threat_pet_lost > 0.0);
    // The pet was only noticed: it holds one threat when it dies.
    let share = c.threat_pet_share;
    let little = c.threat_pet_death + c.threat_pet_lost;
    let near = |a: f32, b: f32| assert!((a - b).abs() < 1e-3, "{a} is not {b}");
    for kill in [&killed_by_blow as &dyn Fn(&mut Fight, UnitId, UnitId), &killed_by_field] {
        // Alone: the owner, never touched by the mob, is next.
        let (mut f, owner, pet, mob, _) = orders_fixture();
        f.set_controlled(mob, false);
        f.aggro(mob, pet);
        near(f.unit(mob).threat_on(owner), share);
        kill(&mut f, mob, pet);
        assert!(!f.unit(pet).alive);
        near(f.unit(mob).threat_on(owner), share + little);
        assert_eq!(f.unit(mob).target(), Some(owner));
        assert!(f.unit(owner).engaged());

        // With a party member on the mob's list: a little more threat, no turn.
        let (mut f, owner, pet, mob, _) = orders_fixture();
        let tank = f.add_unit(player("warrior", "human", 1), Side::Players, 4.);
        f.set_controlled(mob, false);
        f.aggro(mob, tank);
        f.set_threat(mob, tank, 50.0);
        f.set_threat(mob, owner, 3.0);
        f.aggro(mob, pet);
        kill(&mut f, mob, pet);
        near(f.unit(mob).threat_on(owner), 3.0 + share + little);
        assert_eq!(f.unit(mob).target(), Some(tank));

        // Aggro Off hides the owner from the killer.
        let (mut f, owner, pet, mob, _) = orders_fixture();
        f.set_aggro_off(owner, true);
        f.aggro(mob, pet);
        kill(&mut f, mob, pet);
        assert_eq!(f.unit(mob).threat_on(owner), 0.0);
    }
}

#[test]
fn a_spell_for_the_pet_first_goes_to_it_unless_a_friend_is_picked() {
    let mut f = Fight::new(rules(), 7, 0.05);
    f.set_space(Line);
    let me = f.add_unit(player("enchanter", "elf", 30), Side::Players, 0.);
    let friend = f.add_unit(player("warrior", "human", 30), Side::Players, 2.);
    let foe = f.add_unit(player("warrior", "human", 30), Side::Mobs, 8.);
    for id in [me, friend, foe] {
        f.set_controlled(id, true);
    }
    let hasted = |f: &Fight, u| f.has_tag(u, "alacrity");
    cast(&mut f, me, "summon_mirror_thrall");
    let pet = f.pet_of(me).unwrap();
    // A foe selected, as in any fight: the pet.
    f.set_target(me, foe);
    cast(&mut f, me, "alacrity");
    assert!(hasted(&f, pet) && !hasted(&f, me));
    f.set_target(me, friend);
    cast(&mut f, me, "alacrity");
    assert!(hasted(&f, friend) && !hasted(&f, me));
    f.set_target(me, me);
    cast(&mut f, me, "alacrity");
    assert!(hasted(&f, me));
}

/// Arnd (2026-12-29): a boss went home and ignored him when he replaced his
/// pet. It stays in the fight, and each pet after the first has more to beat.
#[test]
fn a_foe_remembers_the_owner_of_every_pet_it_lost() {
    let c = &rules().combat;
    let near = |a: f32, b: f32| assert!((a - b).abs() < 0.01 * b.max(1.0), "{a} is not {b}");
    for replace in [true, false] {
        let (mut f, owner, pet, mob, _) = orders_fixture();
        f.set_controlled(mob, false);
        f.set_target(owner, mob);
        assert!(f.command_pet(owner, PetCommand::Attack));
        f.add_threat(mob, pet, 99.0);
        near(f.unit(mob).threat_on(owner), 100.0 * c.threat_pet_share);
        f.choose_target(mob);
        assert_eq!(f.unit(mob).target(), Some(pet), "a pet holds its foe");
        let lose = |f: &mut Fight| {
            if replace {
                f.summon(owner, "earth_elemental").unwrap();
            } else {
                assert!(f.command_pet(owner, PetCommand::Dismiss));
                f.restore_pet(owner, "earth_elemental").unwrap();
            }
            f.choose_target(mob);
            assert!(f.has_opponent(mob));
            assert_eq!(f.unit(mob).target(), Some(owner));
            f.unit(mob).threat_on(owner)
        };
        let second = lose(&mut f);
        near(second, 100.0 * (c.threat_pet_share + c.threat_pet_lost));
        // The next one's taunt does not make up for the pet before it.
        let next = f.pet_of(owner).unwrap();
        let taunt: ThreatFx = serde_json::from_str(r#"{"taunt":true}"#).unwrap();
        f.apply_threat_fx(next, mob, &taunt);
        assert_eq!(f.unit(mob).target(), Some(owner));
        // It earns its way past, and holds the foe again.
        f.add_threat(mob, next, 100.0 - f.unit(mob).threat_on(next));
        f.choose_target(mob);
        assert_eq!(f.unit(mob).target(), Some(next));
        let third = lose(&mut f);
        assert!(third > second * 2.0, "{third} after {second}");
        // Feigning death still ends it, all of it.
        assert!(f.command_pet(owner, PetCommand::Dismiss));
        f.wipe_threat(owner, 0.0);
        assert!(!f.has_opponent(mob));
        assert_eq!(f.unit(mob).threat_on(owner), 0.0);
    }
}

#[test]
fn a_taunting_pet_takes_a_foe_off_its_owner_who_angered_it_alone() {
    let (mut f, owner, pet, mob, _) = orders_fixture();
    f.set_threat(mob, owner, 80.0);
    f.set_target(mob, owner);
    let taunt: ThreatFx = serde_json::from_str(r#"{"taunt":true}"#).unwrap();
    f.apply_threat_fx(pet, mob, &taunt);
    assert_eq!(f.unit(mob).target(), Some(pet));
    assert!(f.unit(mob).threat_on(pet) > f.unit(mob).threat_on(owner));
}

#[test]
fn hitting_back_by_itself_beside_a_pet_makes_no_threat() {
    let (mut f, owner, _, mob, _) = orders_fixture();
    f.set_pos(mob, [1., 0., 0.]);
    f.aggro(mob, owner);
    let swing: Damage = serde_json::from_str(r#"{"amount":{"flat":1},"type":"blunt"}"#).unwrap();
    let ctx = Ctx { spell: false, threat_mult: 1.0, depth: 0, periodic: false, auto: true };
    let gain = |f: &mut Fight| {
        let before = f.unit(mob).threat_on(owner);
        let hp = f.unit(mob).hp;
        // Some swings miss, so one alone would tell nothing.
        for _ in 0..20 {
            f.deal(owner, mob, 1.0, &swing, ctx);
        }
        assert!(f.unit(mob).hp < hp && f.unit(mob).alive());
        f.unit(mob).threat_on(owner) - before
    };
    assert_eq!(f.units[owner].swings, Swings::Defend);
    assert_eq!(gain(&mut f), 0.0);
    f.set_auto_attack(owner, true);
    assert!(gain(&mut f) > 0.0, "an attack one chose does");
    f.set_auto_attack(owner, false);
    f.units[owner].swings = Swings::Defend;
    assert!(f.command_pet(owner, PetCommand::Dismiss));
    assert!(gain(&mut f) > 0.0, "and so does fighting alone");
}

/// Mob damage grows far faster than mob health. A summon whose health followed the
/// latter stood 2 s at level 60. The thrall lasts 15 s there (Arnd, 2026-12-29).
#[test]
fn a_level_sixty_thrall_lasts_fifteen_seconds() {
    let r = crate::test_rules();
    let lasts = |level| {
        let mut sum = 0.;
        for seed in 0..12 {
            let mut f = Fight::new(r, seed, r.combat.tick);
            let pet = f.add_unit(r.pet_sheet("mirror_thrall", level).unwrap(), Side::Players, 0.);
            let mut mob = r.mob_sheet("humanoid", Rank::Standard, level, "normal").unwrap();
            mob.max_hp *= 100.;
            let mob = f.add_unit(mob, Side::Mobs, 2.);
            f.set_target(mob, pet);
            f.engage();
            while f.unit(pet).alive() {
                f.step();
            }
            sum += f.time();
        }
        sum / 12.
    };
    let sixty = lasts(60);
    assert!((13. ..18.).contains(&sixty), "{sixty} s");
    let steady = |level: f32| r.mobs.curves.pet_hp.at(level) / r.mobs.curves.dps.at(level);
    assert!((2..=60).all(|l| steady(l as f32) < steady(l as f32 - 1.)), "a sudden shift");
}
