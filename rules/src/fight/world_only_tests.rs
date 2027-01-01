//! Powers the 1v1 simulator cannot use but the world can: charms, calming
//! spells, area spells that catch several foes, songs and gifts for allies.
use super::*;

use crate::test_rules as rules;

pub(super) fn player(class: &str, level: u32) -> Sheet {
    let gear = crate::GearSpec {
        ilvl: level,
        rarity: Rarity::Uncommon,
    };
    rules()
        .player_sheet(class, "human", level, gear, "normal")
        .unwrap()
}

pub(super) fn mob(family: &str, level: u32) -> Sheet {
    rules()
        .mob_sheet(family, Rank::Standard, level, "normal")
        .unwrap()
}

pub(super) fn world() -> Fight<'static> {
    let mut f = Fight::new(rules(), 11, 0.05);
    f.set_space(Line);
    f
}

#[test]
fn level_differences_grow_step_by_step_and_end_at_eight() {
    // XP (the last column) keeps its full steps: a harder kill pays more (Arnd, 2026-12-29).
    // At and beyond the ends, only natural stats keep growing. Spells
    // cap at 98% against easier targets before the share is taken, so they gain at most 3 points.
    for (level, hit, incoming, dealt, taken, spell, enemy_spell, xp) in [
        (10, 0.935, 0.64, 1.3, 0.725, 0.95, 0.8, 0.0),
        (22, 0.935, 0.64, 1.3, 0.725, 0.95, 0.8, 0.0),
        (25, 0.925, 0.715, 1.1875, 0.80355, 0.95, 0.845, 0.58),
        (30, 0.88, 0.88, 1.0, 1.0, 0.92, 0.92, 1.1),
        (35, 0.715, 0.925, 0.7875, 1.3236, 0.845, 0.95, 1.75),
        (38, 0.64, 0.935, 0.66, 1.61115, 0.8, 0.95, 1.75),
        (50, 0.64, 0.935, 0.66, 1.61115, 0.8, 0.95, 1.75),
    ] {
        let mut f = world();
        let p = f.add_unit(player("wizard", 30), Side::Players, 0.);
        let m = f.add_unit(mob("beast", level), Side::Mobs, 6.);
        assert_eq!(f.hit_chance(p, m), hit);
        assert_eq!(f.hit_chance(m, p), incoming);
        assert_eq!(f.level_factor(p, m), dealt);
        assert_eq!(f.level_factor(m, p), taken);
        assert!((f.land_chance(p, m, None) - spell).abs() < 1e-6);
        assert!((f.land_chance(m, p, None) - enemy_spell).abs() < 1e-6);
        assert_eq!(rules().delta_row(level as i32 - 30).xp, xp);
    }
}

/// Uses `spell` until it lands (a resist just costs another try), ready again each time.
pub(super) fn cast_until(
    f: &mut Fight,
    user: UnitId,
    spell: &str,
    target: Option<UnitId>,
    landed: impl Fn(&Fight) -> bool,
) {
    for _ in 0..12 {
        f.rest_to_full(user);
        f.units[user].ready_at.clear();
        f.units[user].locked_until = 0.0;
        if f.use_ability(user, spell, target).unwrap() == Used::Casting {
            f.t = f.units[user].cast.as_ref().unwrap().ends;
            f.finish_cast(user);
        }
        if landed(f) {
            return;
        }
    }
    panic!("{spell} never landed");
}

#[test]
fn pastimes_replace_each_other_without_taking_the_major_pet_slot() {
    let mut f = world();
    let mut sheet = player("necromancer", 60);
    rules().add_utilities(&mut sheet, "necromancer", 60).unwrap();
    let me = f.add_unit(sheet, Side::Players, 0.);
    let pet = f.restore_pet(me, "bone_servant").unwrap();
    for (a, count) in [("funeral_procession", 4), ("borrowed_bones", 1)] {
        assert!(f.unit(me).ability(a).unwrap().effects.appearance().is_some());
        cast_until(&mut f, me, a, None, |f| f.has_tag(me, a));
        assert_eq!(f.pet_of(me), Some(pet));
        assert_eq!(f.pets_of(me).count(), count);
        assert_eq!(f.alive_units.len(), count + 1);
    }
    assert!(!f.has_tag(me, "funeral_procession"));
    assert!(f.has_tag(me, "invisible_undead"));
    cast_until(&mut f, me, "borrowed_bones", None, |f| !f.has_tag(me, "borrowed_bones"));
    assert!(!f.has_tag(me, "invisible_undead"));
    assert_eq!(f.pet_of(me), Some(pet));
}

#[test]
fn the_first_charms_take_real_allies_at_their_training_levels() {
    for (class, spell, level, family) in [
        ("enchanter", "dire_charm", 4, "humanoid"),
        ("druid", "befriend_wildkin", 5, "crawler"),
        ("necromancer", "dominate_hollowed", 6, "skeleton"),
        ("necromancer", "dominate_hollowed", 6, "spectral"),
        ("necromancer", "dominate_hollowed", 6, "lich"),
        ("bard", "sirens_soliloquy", 8, "humanoid"),
    ] {
        assert!(rules().unlocked_at(class, level).iter().any(|a| a == spell));
        assert!(player(class, level - 1).abilities.iter().all(|a| a.id != spell));
        let mut f = world();
        let caster = f.add_unit(player(class, level), Side::Players, 0.);
        let first = f.add_unit(mob(family, level + 1), Side::Mobs, 8.);
        let second = f.add_unit(mob(family, level), Side::Mobs, 10.);
        cast_until(&mut f, caster, spell, Some(first), |f| f.unit(first).charmed());
        assert_eq!(f.pet_of(caster), Some(first));
        assert_eq!(f.charm_remaining(first), Some(58.0));
        assert!(f.foes(first, second));
        assert_eq!(f.use_ability(caster, spell, Some(second)), Err(Refused::Requirement));
    }
}

#[test]
fn a_druid_keeps_a_rat_four_levels_below_without_break_rolls() {
    for creature in ["field_rat", "black_tail_rat"] {
        let mut f = world();
        let druid = f.add_unit(player("druid", 7), Side::Players, 0.);
        let def = rules().creature(creature).unwrap();
        let sheet = rules().mob_sheet(&def.family, def.rank, 3, "normal").unwrap();
        let rat = f.add_unit(sheet.clone(), Side::Mobs, 6.);
        cast_until(&mut f, druid, "befriend_wildkin", Some(rat), |f| f.unit(rat).charmed());
        assert_eq!(f.charm_remaining(rat), Some(f32::INFINITY));
        assert!(f.units[rat].statuses.iter().all(|s| s.control.is_none()));
        for _ in 0..100 {
            f.set_time(f.time() + rules().combat.cc.control_check);
            f.step();
            assert_eq!(f.pet_of(druid), Some(rat));
        }

        let mut guest = world();
        guest.add_unit(player("druid", 7), Side::Players, 0.);
        guest.add_unit(sheet, Side::Mobs, 6.);
        guest.set_time(f.time());
        for id in [druid, rat] {
            let bytes = serde_json::to_vec(&f.mirror(id)).unwrap();
            guest.apply_mirror(id, &serde_json::from_slice(&bytes).unwrap()).unwrap();
        }
        assert_eq!(guest.pet_of(druid), Some(rat));
        assert_eq!(guest.charm_remaining(rat), Some(f32::INFINITY));

        assert!(f.command_pet(druid, PetCommand::Dismiss));
        assert_eq!(f.charm_remaining(rat), None);
        assert_eq!(f.unit(rat).target(), Some(druid));
    }
}

#[test]
fn charm_timing_uses_the_level_gap_at_landing() {
    for (level, seconds, chance) in [
        (60, 50., 0.99), (13, 50., 0.60), (12, 52., 0.45), (11, 54., 0.30),
        (10, 56., 0.20), (9, 58., 0.10), (8, 60., 0.06),
        (7, 120., 0.025), (6, f32::INFINITY, 0.0),
        (1, f32::INFINITY, 0.0),
    ] {
        let mut f = world();
        let druid = f.add_unit(player("druid", 8), Side::Players, 0.);
        let pet = f.add_unit(mob("beast", level), Side::Mobs, 6.);
        cast_until(&mut f, druid, "befriend_wildkin", Some(pet), |f| f.unit(pet).charmed());
        assert_eq!(f.charm_remaining(pet), Some(seconds), "level {level}");
        assert_eq!(f.units[pet].statuses.iter().find_map(|s| s.control).map_or(0., |c| c.chance), chance);
        if seconds.is_finite() {
            f.set_time(f.time() + seconds);
            f.step();
            assert_eq!(f.pet_of(druid), None);
            assert_eq!(f.unit(pet).target(), Some(druid));
        } else {
            f.lay_dead(druid);
            assert!(!f.unit(pet).charmed());
        }
    }
}

#[test]
fn a_charm_is_permanent_up_to_four_fifths_of_the_charmers_level() {
    let cc = &rules().combat.cc;
    for (by, most) in [(5, 4), (10, 8), (30, 24), (60, 48)] {
        assert_eq!(cc.permanent_charm_level(by), most);
        assert_eq!(cc.charm_at(by, most).charm_seconds, f32::INFINITY);
        assert_eq!(cc.charm_at(by, most).charm_break, 0.);
        assert!(cc.charm_at(by, most + 1).charm_seconds.is_finite());
    }
    // Between there and three levels below, a creature is held as one three below is.
    assert_eq!(cc.charm_at(60, 49), cc.control_at(-3));
    assert_eq!(cc.charm_at(60, 57), cc.control_at(-3));
}

#[test]
fn charm_and_mez_can_break_only_on_their_own_checks() {
    let r = rules();
    for (spell, kind, odds) in [
        ("dire_charm", Cc::Charm, [0.30, 0.60, 0.99]),
        ("mesmerize", Cc::Mez, [0.15, 0.30, 0.90]),
    ] {
        for (level, chance) in [11, 13, 60].into_iter().zip(odds) {
            let mut broke = false;
            for seed in 0..64 {
                let mut f = Fight::new(r, seed, r.combat.tick);
                f.set_space(Line);
                let me = f.add_unit(player("enchanter", 8), Side::Players, 0.);
                let foe = f.add_unit(mob("humanoid", level), Side::Mobs, 6.);
                cast_until(&mut f, me, spell, Some(foe), |f| f.has_cc(foe, kind));
                let check = f.units[foe].statuses.iter().find_map(|s| s.control).unwrap();
                assert_eq!(check.chance, chance);
                assert_eq!(check.next, f.time() + 6.);
                f.set_time(check.next - 0.1);
                f.tick_statuses(foe);
                assert!(f.has_cc(foe, kind));
                f.set_time(check.next);
                f.tick_statuses(foe);
                if f.has_cc(foe, kind) {
                    let later = f.units[foe].statuses.iter().find_map(|s| s.control).unwrap();
                    assert_eq!(later.next, check.next + 6.);
                    continue;
                }
                broke = true;
                if kind == Cc::Charm {
                    assert_eq!(f.pet_of(me), None);
                    assert_eq!(f.unit(foe).target(), Some(me));
                    let expected = f.damage_threat(me, 3. * f.avg_weapon_hit(me), 1.);
                    assert_eq!(f.unit(foe).threat_on(me), expected);
                    assert!(expected > 1.);
                }
                break;
            }
            assert!(broke, "{spell} never broke at level {level}");
        }
    }
}

#[test]
fn an_enchanter_can_root_a_released_pet_without_clearing_its_threat() {
    let knows = |level| player("enchanter", level).abilities.iter().any(|a| a.id == "mirror_shackles");
    assert!(!knows(2) && knows(3));
    let mut f = world();
    let me = f.add_unit(player("enchanter", 8), Side::Players, 0.);
    let foe = f.add_unit(mob("humanoid", 13), Side::Mobs, 6.);
    cast_until(&mut f, me, "dire_charm", Some(foe), |f| f.unit(foe).charmed());
    assert!(f.command_pet(me, PetCommand::Dismiss));
    let threat = f.unit(foe).threat_on(me);
    assert!(threat > 1.);
    cast_until(&mut f, me, "mirror_shackles", Some(foe), |f| f.has_cc(foe, Cc::Root));
    assert!(f.unit(foe).threat_on(me) >= threat);
    assert_eq!(f.status_remaining(foe, "mirror_shackles"), Some(12.));
}

#[test]
fn charm_masteries_reduce_break_risk_and_repeats_shorten_the_timer() {
    for (class, mastery, ability, family, mult) in [
        ("druid", "canopy_warden", "befriend_wildkin", "beast", 2. / 3.),
        ("enchanter", "domination_savant", "dire_charm", "humanoid", 0.75),
        ("bard", "dirge_weaver", "sirens_soliloquy", "humanoid", 2. / 3.),
    ] {
        let mut f = world();
        let mut sheet = player(class, 60);
        rules().apply_mastery(&mut sheet, class, mastery).unwrap();
        let caster = f.add_unit(sheet, Side::Players, 0.);
        let target = f.add_unit(mob(family, 60), Side::Mobs, 6.);
        for seconds in [60., 30., 15.] {
            cast_until(&mut f, caster, ability, Some(target), |f| f.unit(target).charmed());
            assert!((f.charm_remaining(target).unwrap() - seconds).abs() < 0.001);
            let held = f.units[target].statuses.iter().find_map(|s| s.control).unwrap();
            assert!((held.chance - 0.06 * mult).abs() < 0.00001);
            assert!(f.command_pet(caster, PetCommand::Dismiss));
        }
    }
}

#[test]
fn every_charm_respects_rank_even_far_below_the_caster() {
    for (class, spell, family) in [
        ("enchanter", "dire_charm", "humanoid"),
        ("bard", "sirens_soliloquy", "humanoid"),
        ("druid", "befriend_wildkin", "crawler"),
        ("necromancer", "dominate_hollowed", "skeleton"),
    ] {
        for &rank in rules().mobs.ranks.keys() {
            let mut f = world();
            let caster = f.add_unit(player(class, 30), Side::Players, 0.);
            let target = rules().mob_sheet(family, rank, 5, "normal").unwrap();
            let ward = target.immune_to(&f.unit(caster).ability(spell).unwrap().effects.statuses[0]);
            assert_eq!(ward, rank > Rank::Standard, "{spell} vs {rank:?}");
            let foe = f.add_unit(target, Side::Mobs, 8.);
            if ward {
                f.enable_events();
                cast_until(&mut f, caster, spell, Some(foe), |_| true);
                assert!(f.take_events().iter().any(|e| matches!(e, FightEvent::Missed {
                    target, kind: MissKind::Immune, .. } if *target == foe)));
                assert_eq!(f.pet_of(caster), None);
                assert!(!f.unit(foe).charmed());
            } else {
                cast_until(&mut f, caster, spell, Some(foe), |f| f.pet_of(caster) == Some(foe));
            }
        }
    }
}

#[test]
fn undead_binding_only_pierces_a_family_charm_ward() {
    for (class, spell, rank, level) in [
        ("enchanter", "dire_charm", Rank::Standard, 6),
        ("bard", "sirens_soliloquy", Rank::Standard, 6),
        ("necromancer", "dominate_hollowed", Rank::Boss, 6),
        ("necromancer", "dominate_hollowed", Rank::Sovereign, 6),
    ] {
        let mut f = world();
        f.enable_events();
        let caster = f.add_unit(player(class, 8), Side::Players, 0.);
        let target = rules().mob_sheet("skeleton", rank, level, "normal").unwrap();
        let ward = target.immune_to(&f.unit(caster).ability(spell).unwrap().effects.statuses[0]);
        assert!(ward, "{class} {rank:?}");
        let foe = f.add_unit(target, Side::Mobs, 8.);
        cast_until(&mut f, caster, spell, Some(foe), |_| true);
        assert!(f.take_events().iter().any(|event| matches!(event,
            FightEvent::Missed { target, kind: MissKind::Immune, .. } if *target == foe)));
        assert_eq!(f.pet_of(caster), None);
    }
    let mut f = world();
    let caster = f.add_unit(player("necromancer", 6), Side::Players, 0.);
    let living = f.add_unit(mob("humanoid", 6), Side::Mobs, 8.);
    assert_eq!(f.use_ability(caster, "dominate_hollowed", Some(living)), Err(Refused::Requirement));
}

#[test]
fn a_charmed_mob_fights_for_its_charmer_and_turns_on_them_when_it_breaks() {
    let mut f = world();
    let ench = f.add_unit(player("enchanter", 30), Side::Players, 0.);
    f.set_controlled(ench, true);
    let wolf = f.add_unit(mob("beast", 30), Side::Mobs, 10.);
    let foe = f.add_unit(mob("beast", 27), Side::Mobs, 14.);
    // The simulator still refuses it: it has neither allies nor a second foe.
    let mut sim = Fight::new(rules(), 1, 0.05);
    let e = sim.add_unit(player("enchanter", 30), Side::Players, 0.);
    let w = sim.add_unit(mob("beast", 27), Side::Mobs, 10.);
    assert!(matches!(
        sim.use_ability(e, "dire_charm", Some(w)),
        Err(Refused::Unsupported(_))
    ));

    cast_until(&mut f, ench, "dire_charm", Some(wolf), |f| {
        f.unit(wolf).charmed()
    });
    assert_eq!(f.pet_of(ench), Some(wolf));
    assert_eq!(f.unit(wolf).owner(), Some(ench));
    assert!(f.friends(ench, wolf) && !f.foes(ench, wolf));
    assert!(f.foes(wolf, foe), "the pet now fights its old kin");
    // A second charm needs the pet gone first.
    assert_eq!(
        f.use_ability(ench, "dire_charm", Some(foe)),
        Err(Refused::Requirement)
    );
    f.aggro(foe, ench);
    f.step();
    assert_eq!(f.unit(wolf).target(), Some(foe));
    // Sooner or later (its time, or a break roll) the charm ends.
    for _ in 0..(120.0 / 0.05) as usize {
        f.step();
        if !f.unit(wolf).charmed() {
            break;
        }
    }
    assert!(!f.unit(wolf).charmed());
    assert_eq!(f.unit(wolf).side(), Side::Mobs);
    assert_eq!(f.pet_of(ench), None);
    assert!(f.foes(wolf, ench) && !f.foes(wolf, foe));
    if f.unit(ench).alive() && f.unit(wolf).alive() {
        assert_eq!(
            f.unit(wolf).target(),
            Some(ench),
            "a broken charm turns on the charmer"
        );
    }
}

#[test]
fn charm_attacks_leave_the_caster_on_every_victims_list() {
    for dismiss in [true, false] {
        let mut f = world();
        f.enable_events();
        let me = f.add_unit(player("enchanter", 30), Side::Players, 0.);
        f.set_controlled(me, true);
        let pet = f.add_unit(mob("beast", 27), Side::Mobs, 8.);
        let first = f.add_unit(mob("beast", 27), Side::Mobs, 12.);
        let second = f.add_unit(mob("beast", 27), Side::Mobs, 14.);
        cast_until(&mut f, me, "dire_charm", Some(pet), |f| f.unit(pet).charmed());
        assert_eq!(f.unit(first).threat_on(me), 0.);
        f.set_target(me, first);
        for _ in 0..2 {
            assert!(f.command_pet(me, PetCommand::Attack));
        }
        assert_eq!(f.unit(first).target(), Some(pet));
        let share = rules().combat.threat_pet_share;
        assert_eq!(f.unit(first).threat_on(me), share);
        // A different victim, hit without an order, gets the same fallback.
        f.aggro(second, pet);
        f.set_threat(second, me, 0.);
        for _ in 0..2 {
            f.add_threat(second, pet, 10.);
        }
        assert!((f.unit(second).threat_on(me) - 20. * share).abs() < 1e-3);
        assert_eq!(f.unit(second).threat_on(pet), 21.);
        f.clear_target(me);
        let left = f.charm_remaining(pet).unwrap();
        assert_eq!(Some(left), f.status_remaining(pet, "dire_charm"));
        if dismiss {
            assert!(f.command_pet(me, PetCommand::Dismiss));
            assert!(!f.command_pet(me, PetCommand::Dismiss));
        } else {
            f.set_time(f.time() + left);
        }
        f.step();
        assert_eq!(f.charm_remaining(pet), None);
        assert!(f.take_events().iter().any(|e| matches!(e,
            FightEvent::StatusOff { unit, status } if *unit == pet && status == "dire_charm")));
        assert!(f.unit(pet).alive() && f.pet_of(me).is_none());
        for mob in [pet, first, second] {
            assert_eq!(f.unit(mob).target(), Some(me));
            assert_eq!(f.unit(mob).threat_on(pet), 0.);
        }
        // Charming the next creature cannot erase either remaining opponent.
        cast_until(&mut f, me, "dire_charm", Some(second), |f| f.unit(second).charmed());
        assert_eq!(f.unit(first).target(), Some(me));
        assert_eq!(f.unit(pet).target(), Some(me));
    }
}

#[test]
fn a_charmer_does_not_displace_a_tank_or_bypass_aggro_off() {
    let mut f = world();
    let me = f.add_unit(player("enchanter", 30), Side::Players, 0.);
    let tank = f.add_unit(player("warrior", 30), Side::Players, 8.);
    let pet = f.add_unit(mob("beast", 27), Side::Mobs, 8.);
    let foe = f.add_unit(mob("beast", 27), Side::Mobs, 12.);
    cast_until(&mut f, me, "dire_charm", Some(pet), |f| f.unit(pet).charmed());
    f.aggro(foe, tank);
    f.set_threat(foe, tank, 50.);
    f.set_target(me, foe);
    f.set_aggro_off(me, true);
    assert!(f.command_pet(me, PetCommand::Attack));
    assert_eq!(f.unit(foe).threat_on(me), 0.);
    f.set_aggro_off(me, false);
    assert!(f.command_pet(me, PetCommand::Attack));
    assert!(f.unit(foe).threat_on(me) > 0.);
    assert!(f.command_pet(me, PetCommand::Dismiss));
    f.choose_target(foe);
    assert_eq!(f.unit(foe).target(), Some(tank));
}

#[test]
fn a_charmed_mob_on_a_guest_fights_on_its_owners_side() {
    let mut f = world();
    let ench = f.add_unit(player("enchanter", 30), Side::Players, 0.);
    let wolf = f.add_unit(mob("beast", 27), Side::Mobs, 10.);
    cast_until(&mut f, ench, "dire_charm", Some(wolf), |f| {
        f.unit(wolf).charmed()
    });
    let mut guest = world();
    guest.add_unit(player("enchanter", 30), Side::Players, 0.);
    guest.add_unit(mob("beast", 27), Side::Mobs, 10.);
    for id in [ench, wolf] {
        guest.apply_mirror(id, &f.mirror(id)).unwrap();
    }
    assert!(guest.friends(ench, wolf) && guest.unit(wolf).charmed());
    let left = f.charm_remaining(wolf).unwrap();
    guest.set_time(f.time() + 2.);
    assert!((guest.charm_remaining(wolf).unwrap() - (left - 2.)).abs() < 0.01);
    f.lay_dead(wolf);
    guest.apply_mirror(wolf, &f.mirror(wolf)).unwrap();
    assert_eq!(guest.unit(wolf).side(), Side::Mobs);
}

#[test]
fn befriend_wildkin_takes_only_beasts_and_plants() {
    let mut f = world();
    let druid = f.add_unit(player("druid", 34), Side::Players, 0.);
    let orc = f.add_unit(mob("humanoid", 30), Side::Mobs, 10.);
    assert_eq!(
        f.use_ability(druid, "befriend_wildkin", Some(orc)),
        Err(Refused::Requirement)
    );
    let bear = f.add_unit(mob("ursine", 30), Side::Mobs, 12.);
    cast_until(&mut f, druid, "befriend_wildkin", Some(bear), |f| {
        f.unit(bear).charmed()
    });
}

#[test]
fn kelins_lullaby_mezzes_three_foes_in_the_fight_around_the_bard() {
    let mut f = world();
    let bard = f.add_unit(player("bard", 30), Side::Players, 0.);
    let near: Vec<UnitId> = (0..4)
        .map(|i| f.add_unit(mob("humanoid", 26), Side::Mobs, 2. + i as f32))
        .collect();
    let idle = f.add_unit(mob("humanoid", 26), Side::Mobs, 3.);
    let far = f.add_unit(mob("humanoid", 26), Side::Mobs, 30.);
    for &m in near.iter().chain([&far]) {
        f.aggro(m, bard);
    }
    let mezzed = |f: &Fight| near.iter().filter(|&&m| f.has_cc(m, Cc::Mez)).count();
    cast_until(&mut f, bard, "kelins_lullaby", None, |f| mezzed(f) >= 2);
    assert!(mezzed(&f) <= 3, "at most three");
    assert!(!f.has_cc(bard, Cc::Mez), "never the bard");
    assert!(!f.has_cc(far, Cc::Mez) && !f.has_cc(idle, Cc::Mez));
    assert!(
        !f.unit(idle).engaged(),
        "a foe outside the fight is not pulled"
    );
}

#[test]
fn an_area_blast_hits_the_foes_around_its_target_but_pulls_nobody() {
    let mut f = world();
    let wiz = f.add_unit(player("wizard", 60), Side::Players, 0.);
    f.set_controlled(wiz, true);
    let a = f.add_unit(mob("humanoid", 58), Side::Mobs, 20.);
    let b = f.add_unit(mob("humanoid", 58), Side::Mobs, 23.);
    let idle = f.add_unit(mob("humanoid", 58), Side::Mobs, 21.);
    f.aggro(a, wiz);
    f.aggro(b, wiz);
    let full = f.max_hp(b);
    if f.use_ability(wiz, "star_ash_rain", Some(a)).unwrap() == Used::Casting {
        f.t = f.units[wiz].cast.as_ref().unwrap().ends;
        f.finish_cast(wiz);
    }
    assert!(
        f.unit(a).hp() < full && f.unit(b).hp() < full,
        "both foes in the fight are hit"
    );
    assert_eq!(f.unit(idle).hp(), f.max_hp(idle));
    assert!(!f.unit(idle).engaged());
}

#[test]
fn harmony_calms_a_pack_without_starting_a_fight() {
    let mut f = world();
    let druid = f.add_unit(player("druid", 30), Side::Players, 0.);
    let a = f.add_unit(mob("beast", 28), Side::Mobs, 20.);
    let b = f.add_unit(mob("beast", 28), Side::Mobs, 24.);
    let far = f.add_unit(mob("beast", 28), Side::Mobs, 40.);
    cast_until(&mut f, druid, "harmony_of_the_wild", Some(a), |f| {
        f.has_tag(a, "pacified") && f.has_tag(b, "pacified")
    });
    assert!(!f.has_tag(far, "pacified"));
    for m in [a, b, far] {
        assert!(!f.unit(m).engaged(), "calming is no pull");
    }
}

#[test]
fn mana_twitch_and_the_mana_chorus_feed_an_allys_mana() {
    let mut f = world();
    let necro = f.add_unit(player("necromancer", 40), Side::Players, 0.);
    let cleric = f.add_unit(player("cleric", 40), Side::Players, 2.);
    let max = f.pool_max(cleric, Resource::Mana);
    f.units[cleric].pools.insert(Resource::Mana, 0.0);
    if f.use_ability(necro, "mana_twitch", Some(cleric)).unwrap() == Used::Casting {
        f.t = f.units[necro].cast.as_ref().unwrap().ends;
        f.finish_cast(necro);
    }
    assert!((f.unit(cleric).pool(Resource::Mana) - 0.1 * max).abs() < 0.5);

    let bard = f.add_unit(player("bard", 40), Side::Players, 3.);
    f.units[cleric].pools.insert(Resource::Mana, 0.0);
    f.use_ability(bard, "cassindras_mana_chorus", None).unwrap();
    for _ in 0..(3.2 / 0.05) as usize {
        f.step();
    }
    assert_eq!(f.stat(cleric, Stat::PrimaryRegenPct), 0.2);
    assert!(f.unit(cleric).pool(Resource::Mana) < 0.015 * max, "no flat mana pulse");
}

#[test]
fn a_player_ends_their_own_buff_but_not_a_foes_debuff() {
    let mut f = world();
    let me = f.add_unit(player("wizard", 20), Side::Players, 0.);
    let wolf = f.add_unit(mob("beast", 20), Side::Mobs, 30.);
    let def = |id: &str, tag: &str| StatusDef {
        id: id.into(),
        duration: 600.0,
        tags: vec![tag.into()],
        ..serde_json::from_str::<StatusDef>(r#"{"id": "x"}"#).unwrap()
    };
    f.give_status(me, &def("invisibility", "invisible"));
    f.give_status(me, &def("curse", "curse"));
    // The curse came from the wolf.
    f.units[me].statuses.iter_mut().find(|s| s.def.id == "curse").unwrap().source = wolf;
    assert!(!f.cancel_buff(me, "curse"), "a foe's debuff stays");
    assert!(f.cancel_buff(me, "invisibility"));
    assert!(!f.has_tag(me, "invisible") && f.has_tag(me, "curse"));
    assert!(!f.cancel_buff(me, "invisibility"), "already gone");
}

#[test]
fn a_click_never_takes_a_class_passive_away() {
    let mut f = world();
    let me = f.add_unit(player("warrior", 20), Side::Players, 0.);
    let has = |f: &Fight| f.unit(me).status_ids().iter().any(|s| s == "iron_constitution");
    assert!(has(&f));
    assert!(!f.cancel_buff(me, "iron_constitution"));
    assert!(has(&f), "gone for good until the next death or change of gear");
}

/// Everything an effects record gives a friend: by status id, by heal, by pool.
fn gifts_on(fx: &Effects, on: &[Who], out: &mut Vec<String>) {
    for s in fx.statuses.iter().filter(|s| on.contains(&s.on)) {
        out.push(s.id.clone());
    }
    if fx.heal.as_ref().is_some_and(|h| on.contains(&h.on)) {
        out.push("heal".into());
    }
    if fx.resources.iter().any(|r| on.contains(&r.on)) {
        out.push("pool".into());
    }
    if fx.cleanse.as_ref().is_some_and(|c| on.contains(&c.on)) {
        out.push("cleanse".into());
    }
    for s in &fx.statuses {
        if let Some(Periodic::Pulse { effects, .. }) = &s.periodic {
            gifts_on(effects, on, out);
        }
    }
}

// Include things a particular cure must leave alone, too.
const AFFLICTIONS: &[&str] = &[
    "poison", "disease", "ash_choke", "fear", "charm", "bleed", "curse", "root", "snare",
];

/// A friend worn down: half health, empty pools and harmful statuses.
fn wear_down(f: &mut Fight, who: UnitId) {
    f.units[who].hp = f.max_hp(who) * 0.5;
    for p in f.units[who].pools.values_mut() {
        *p = 0.0;
    }
    for tag in AFFLICTIONS {
        f.give_status(
            who,
            &StatusDef {
                id: format!("affliction_{tag}"),
                duration: 600.0,
                tags: vec![tag.to_string()],
                ..serde_json::from_str::<StatusDef>(r#"{"id": "x"}"#).unwrap()
            },
        );
    }
}

/// Whether `who` received `gift` from `user` since `events` were taken.
fn received(f: &Fight, events: &[FightEvent], user: UnitId, who: UnitId, gift: &str) -> bool {
    match gift {
        "heal" => events.iter().any(
            |e| matches!(e, FightEvent::Healed { user: u, target, .. } if *u == user && *target == who),
        ),
        "pool" => f.unit(who).pools.values().any(|p| *p > 0.0),
        "cleanse" => {
            let left = f.unit(who).statuses.iter();
            left.filter(|s| s.def.id.starts_with("affliction_")).count() < AFFLICTIONS.len()
        }
        id => f.status_remaining(who, id).is_some(),
    }
}

/// Uses `ability` from `user` on `target` with full pools and no cooldown.
fn use_fresh(f: &mut Fight, user: UnitId, ability: &str, target: Option<UnitId>) {
    for requirement in &f.unit(user).ability(ability).unwrap().clone().requires {
        if let Condition::SelfHpBelow { pct } = requirement {
            f.units[user].hp = f.max_hp(user) * (pct * 0.8);
        }
    }
    for r in f.units[user].pools.keys().copied().collect::<Vec<_>>() {
        let max = f.pool_max(user, r);
        f.units[user].pools.insert(r, max);
    }
    f.units[user].ready_at.clear();
    f.units[user].locked_until = 0.0;
    f.units[user].cast = None;
    let used = f.use_ability(user, ability, target);
    if used.as_ref().is_ok_and(|u| *u == Used::Casting) {
        f.t = f.units[user].cast.as_ref().unwrap().ends;
        f.finish_cast(user);
    }
    assert!(used.is_ok(), "{ability}: {used:?}");
}

#[test]
fn field_dressing_takes_one_wound_and_the_road_home_breaks_both_restraints() {
    for (class, ability, removed) in [
        ("ranger", "field_dressing", &["poison"][..]),
        ("bard", "the_road_home", &["root", "snare"][..]),
    ] {
        let mut f = world();
        let caster = f.add_unit(player(class, 60), Side::Players, 0.);
        let ally = f.add_unit(player("wizard", 60), Side::Players, 12.);
        wear_down(&mut f, ally);
        use_fresh(&mut f, caster, ability, Some(ally));
        for tag in AFFLICTIONS {
            assert_eq!(f.has_tag(ally, tag), !removed.contains(tag), "{ability} {tag}");
        }
    }
}

#[test]
fn every_gift_for_a_friend_lands_on_another_player_and_on_a_pet() {
    // Another player, a companion (a player seat the game fills itself) and
    // a pet are the friends a spell aimed at a friend must reach.
    for (class, def) in &rules().classes {
        for a in def
            .abilities
            .iter()
            .filter(|a| a.target == TargetKind::Ally)
        {
            let mut gifts = vec![];
            gifts_on(&a.effects, &[Who::Target], &mut gifts);
            if gifts.is_empty() {
                continue; // Conjure Armaments: the host hands out the item.
            }
            let mut f = world();
            f.enable_events();
            let me = f.add_unit(player(class, 60), Side::Players, 0.);
            f.set_controlled(me, true);
            let friend = f.add_unit(player("magician", 60), Side::Players, 12.);
            f.set_controlled(friend, true);
            let pet = f.restore_pet(friend, "earth_elemental").unwrap();
            for to in [friend, pet] {
                wear_down(&mut f, to);
                f.take_events();
                use_fresh(&mut f, me, &a.id, Some(to));
                let events = f.take_events();
                for g in &gifts {
                    if g == "pool" && f.unit(to).pools.is_empty() {
                        continue; // A pet without the pool a gift fills.
                    }
                    assert!(
                        received(&f, &events, me, to, g),
                        "{class} {}: {g} missed {to}",
                        a.id
                    );
                    let own = !matches!(g.as_str(), "pool" | "cleanse")
                        && received(&f, &events, me, me, g);
                    assert!(!own, "{class} {}: {g} went to the caster", a.id);
                }
            }
        }
    }
}

#[test]
fn party_gifts_and_songs_reach_every_friend_in_range_and_no_one_else() {
    for (class, def) in &rules().classes {
        for a in def
            .abilities
            .iter()
            .filter(|a| a.target != TargetKind::Enemy)
        {
            let mut gifts = vec![];
            gifts_on(&a.effects, &[Who::Party, Who::Allies], &mut gifts);
            if gifts.is_empty() {
                continue;
            }
            let mut f = world();
            f.enable_events();
            let me = f.add_unit(player(class, 60), Side::Players, 0.);
            f.set_controlled(me, true);
            // Two of a kind: what regenerates by itself is the same for both.
            let near = f.add_unit(player("wizard", 60), Side::Players, 12.);
            let far = f.add_unit(player("wizard", 60), Side::Players, 45.);
            let foe = f.add_unit(mob("beast", 60), Side::Mobs, 6.);
            for u in [near, far] {
                f.set_controlled(u, true);
            }
            for u in [near, far, foe] {
                wear_down(&mut f, u);
            }
            use_fresh(&mut f, me, &a.id, None);
            // Songs and pulses give on their first beat.
            let mut events = f.take_events();
            for _ in 0..(3.2 / 0.05) as usize {
                f.step();
                events.extend(f.take_events());
            }
            let mana = |u: UnitId| f.unit(u).pool(Resource::Mana);
            for g in &gifts {
                if g == "pool" {
                    assert!(
                        mana(near) > mana(far) + 1.0,
                        "{class} {}: no pool gift",
                        a.id
                    );
                    continue;
                }
                assert!(
                    received(&f, &events, me, near, g),
                    "{class} {}: {g} missed a friend",
                    a.id
                );
                assert!(
                    !received(&f, &events, me, far, g),
                    "{class} {}: {g} reached 45 m",
                    a.id
                );
                assert!(
                    !received(&f, &events, me, foe, g),
                    "{class} {}: {g} on a foe",
                    a.id
                );
            }
        }
    }
}

#[test]
fn a_pulse_heals_friends_but_never_the_foe_it_burns() {
    let mut f = world();
    f.enable_events();
    let pal = f.add_unit(player("paladin", 60), Side::Players, 0.);
    f.set_controlled(pal, true);
    let friend = f.add_unit(player("warrior", 60), Side::Players, 3.);
    f.set_controlled(friend, true);
    let foe = f.add_unit(mob("beast", 60), Side::Mobs, 2.);
    f.aggro(foe, pal);
    f.units[foe].hp *= 0.5;
    f.units[friend].hp *= 0.5;
    f.set_target(pal, foe);
    use_fresh(&mut f, pal, "consecrated_ground", None);
    let mut events = vec![];
    for _ in 0..(4.2 / 0.05) as usize {
        f.step();
        events.extend(f.take_events());
    }
    let healed = |t: UnitId| {
        events.iter().any(|e| matches!(e, FightEvent::Healed { user, target, .. } if *user == pal && *target == t))
    };
    let hit = events.iter().any(
        |e| matches!(e, FightEvent::Hit { user, target, .. } if *user == pal && *target == foe),
    );
    assert!(hit && healed(friend) && !healed(foe));

    // A song's scorch is for a foe: the bard's mark on a friend takes none.
    let bard = f.add_unit(player("bard", 60), Side::Players, 1.);
    f.set_controlled(bard, true);
    f.set_target(bard, friend);
    use_fresh(&mut f, bard, "chant_of_flame", None);
    for _ in 0..(3.2 / 0.05) as usize {
        f.step();
    }
    assert!(f.status_remaining(friend, "chant_scorch").is_none());
}

#[test]
fn one_item_trigger_fires_repeated_effects_in_order_and_spends_one_cooldown() {
    let mut f = world();
    f.enable_events();
    let user = f.add_unit(player("warrior", 10), Side::Players, 0.);
    let target = f.add_unit(mob("humanoid", 10), Side::Mobs, 1.);
    let mut status = rules()
        .loot
        .aspects
        .iter()
        .find(|a| a.id == "twin_fangs")
        .unwrap()
        .status
        .clone();
    let trigger = &mut status.procs[0];
    trigger.chance = 1.;
    for record in &mut trigger.effects {
        record.damage.as_mut().unwrap().unresistable = true;
    }
    let ctx = Ctx {
        spell: false,
        threat_mult: 1.,
        depth: 0,
        periodic: false,
        auto: false,
    };
    f.give_status(user, &status);
    // Both hits could themselves trigger OnHit. The original proc's timer
    // must already be running, including when a second swing lands now.
    f.fire_procs(user, target, Trigger::OnHit, ctx);
    f.fire_procs(user, target, Trigger::OnHit, ctx);
    let landed: Vec<_> = f
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            FightEvent::Hit {
                dtype,
                cause: Cause::Status(id),
                ..
            } if id == status.id => Some(dtype),
            _ => None,
        })
        .collect();
    assert_eq!(landed, [DamageType::Fire, DamageType::Poison]);
    assert_eq!(f.unit(user).metrics.procs[&status.id], 1);
}

/// One blow of 100 `dtype` from `user` on a fresh mob of `family`, without
/// a hit or crit roll: the amount and what resistance took off it.
fn blow_on(family: &str, dtype: &str) -> (f32, f32) {
    let mut f = world();
    f.enable_events();
    let me = f.add_unit(player("wizard", 30), Side::Players, 0.);
    let foe = f.add_unit(mob(family, 30), Side::Mobs, 10.);
    let d: Damage =
        serde_json::from_str(&format!(r#"{{"amount":{{"flat":100}},"type":"{dtype}"}}"#)).unwrap();
    let ctx = Ctx {
        spell: true,
        threat_mult: 1.0,
        depth: 0,
        periodic: true,
        auto: false,
    };
    f.deal(me, foe, 100.0, &d, ctx);
    f.take_events()
        .into_iter()
        .find_map(|e| match e {
            FightEvent::Hit {
                amount, resisted, ..
            } => Some((amount, resisted)),
            _ => None,
        })
        .unwrap()
}

#[test]
fn a_hit_says_what_resistance_took_off_it_and_what_a_weakness_added() {
    let (plain, none) = blow_on("beast", "fire");
    assert_eq!(none, 0.0, "a beast neither resists nor fears fire");
    // A fire elemental resists fire: what it took adds back to the plain blow.
    let (light, resisted) = blow_on("elemental_fire", "fire");
    assert!(light < plain * 0.75, "{light} of {plain}");
    assert!((light + resisted - plain).abs() < 0.01, "{light} + {resisted} vs {plain}");
    // A fungus burns: the extra comes as a negative resist.
    let (heavy, added) = blow_on("fungal", "fire");
    assert!(heavy > plain && added < 0.0, "{heavy} ({added}) vs {plain}");
    assert!((heavy + added - plain).abs() < 0.01);
}
