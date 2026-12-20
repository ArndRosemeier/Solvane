//! Powers the 1v1 simulator cannot use but the world can: charms, calming
//! spells, area spells that catch several foes, songs and gifts for allies.
use super::*;
use std::sync::OnceLock;

fn rules() -> &'static Rules {
    static DATA: OnceLock<Rules> = OnceLock::new();
    DATA.get_or_init(|| {
        Rules::load(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
    })
}

fn player(class: &str, level: u32) -> Sheet {
    let gear = crate::GearSpec {
        ilvl: level,
        rarity: Rarity::Uncommon,
    };
    rules()
        .player_sheet(class, "human", level, gear, "normal")
        .unwrap()
}

fn mob(family: &str, level: u32) -> Sheet {
    rules()
        .mob_sheet(family, Rank::Standard, level, "normal")
        .unwrap()
}

fn world() -> Fight<'static> {
    let mut f = Fight::new(rules(), 11, 0.05);
    f.set_space(Line);
    f
}

/// Uses `spell` until it lands (a resist just costs another try), ready again each time.
fn cast_until(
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
fn a_charmed_mob_fights_for_its_charmer_and_turns_on_them_when_it_breaks() {
    let mut f = world();
    let ench = f.add_unit(player("enchanter", 30), Side::Players, 0.);
    f.set_controlled(ench, true);
    let wolf = f.add_unit(mob("beast", 27), Side::Mobs, 10.);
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
    assert!(
        f.unit(cleric).pool(Resource::Mana) > 0.015 * max,
        "a pulse reached the cleric"
    );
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
