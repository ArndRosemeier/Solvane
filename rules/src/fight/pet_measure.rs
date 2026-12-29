//! What pet after pet costs an owner who never attacks.
use super::*;
use crate::test_rules;

/// Health the owner loses in the time of each pet (from the loss of the one
/// before), as a share of the maximum, and how long the boss is on the owner.
/// The owner only summons and sends; health is put back, so all pets count.
#[allow(clippy::too_many_arguments)]
fn run(
    r: &Rules,
    class: &str,
    spell: &str,
    lvl: u32,
    mut boss: Sheet,
    replace: bool,
    hands_off: bool,
    seed: u64,
) -> Vec<(f32, f32)> {
    boss.max_hp *= 20.;
    let gear = crate::GearSpec {
        ilvl: lvl,
        rarity: Rarity::Uncommon,
    };
    let sheet = r.player_sheet(class, "human", lvl, gear, "normal").unwrap();
    let mut f = Fight::new(r, seed, 0.05);
    f.set_space(crate::fight::Line);
    let me = f.add_unit(sheet, Side::Players, 0.);
    f.set_controlled(me, true);
    let b = f.add_unit(boss, Side::Mobs, 18.);
    let kind = f
        .unit(me)
        .ability(spell)
        .unwrap()
        .effects
        .summon
        .clone()
        .unwrap();
    f.restore_pet(me, &kind).unwrap();
    f.set_target(me, b);
    let (mut out, mut lost, mut on_me, max) = (vec![], 0.0, 0.0, f.max_hp(me));
    f.command_pet(me, PetCommand::Attack);
    let (mut pet, mut waiting) = (f.pet_of(me), false);
    while f.time() < 700. && out.len() < 4 {
        if hands_off {
            f.units[me].swings = Swings::Off;
        }
        f.step();
        if f.unit(me).target() != Some(b) {
            f.set_target(me, b);
        }
        assert!(f.unit(me).alive());
        lost += max - f.unit(me).hp;
        f.units[me].hp = max;
        if f.unit(b).target() == Some(me) {
            on_me += 0.05;
        }
        let low = f
            .pet_of(me)
            .is_some_and(|p| f.unit(p).hp < 0.25 * f.max_hp(p));
        if f.pet_of(me).is_none() && !waiting {
            out.push((lost / max, on_me));
            (lost, on_me, waiting) = (0., 0., true);
        }
        if (f.pet_of(me).is_none() || (replace && low)) && !f.unit(me).casting() {
            for p in f.units[me].pools.values_mut() {
                *p = 1e5;
            }
            let _ = f.use_ability(me, spell, None);
        }
        if f.pet_of(me).is_some() && f.pet_of(me) != pet {
            if !waiting {
                out.push((lost / max, on_me));
                (lost, on_me) = (0., 0.);
            }
            (pet, waiting) = (f.pet_of(me), false);
            f.command_pet(me, PetCommand::Attack);
        }
    }
    out
}

/// The first pet costs its owner nothing, the second a noticeable part of
/// their health, the third and fourth more each time (Arnd, 2026-12-29).
/// Prints the table to tune `threat_pet_share` and `threat_pet_lost` by.
#[test]
#[ignore = "slow: 180 boss fights"]
fn each_pet_after_the_first_costs_its_owner_more() {
    let r = test_rules();
    for (lvl, boss) in [(9, "ulwen_bog_crowned"), (30, "")] {
        for (class, spell) in [
            ("magician", "summon_elemental"),
            ("magician", "summon_fire_elemental"),
            ("magician", "summon_water_elemental"),
            ("necromancer", "animate_bone_servant"),
            ("enchanter", "summon_mirror_thrall"),
        ] {
            let mut line = format!("L{lvl:2} {spell:22}");
            for (replace, hands_off) in [(false, false), (false, true), (true, true)] {
                let mut sum = [(0., 0.); 4];
                for seed in 0..6 {
                    let boss = match boss {
                        "" => r.mob_sheet("humanoid", Rank::Boss, lvl, "normal").unwrap(),
                        id => r.boss_sheet(id, "normal").unwrap(),
                    };
                    let pets = run(r, class, spell, lvl, boss, replace, hands_off, seed);
                    for (s, p) in sum.iter_mut().zip(pets) {
                        *s = (s.0 + p.0 / 6., s.1 + p.1 / 6.);
                    }
                }
                line += ["  killed:", "  hands off:", "  replaced:"]
                    [replace as usize + hands_off as usize];
                for s in sum {
                    line += &format!(" {:3.0}%/{:2.0}s", s.0 * 100., s.1);
                }
                let [first, second, third, fourth] = sum.map(|s| s.0);
                assert!(first < 0.05 && second < 0.8, "{line}");
                assert!(
                    second < third && third < fourth && second + third + fourth > 1.2,
                    "{line}"
                );
            }
            println!("{line}");
        }
    }
}
