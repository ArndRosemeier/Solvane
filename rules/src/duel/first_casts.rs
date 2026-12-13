//! Starter durability and the cost of a second pull, with the simulator's
//! normal preparation only before the FIRST fight. Run with --ignored --nocapture.
use super::*;
use crate::{
    data::{Rarity, Resource},
    inventory::Owner,
    Inventory,
};
use std::path::Path;

#[derive(Default)]
struct Sample {
    wins: u32,
    pairs: u32,
    time: f32,
    health: f32,
    mana: f32,
    rest: f32,
    pet: f64,
    hurt: f64,
}

fn trial(r: &Rules, spec: &DuelSpec, gear: &crate::GearSum, stats: &mut Sample) {
    let (mut f, p, m) = prepare(r, spec, gear).unwrap();
    let pool = f.unit(p).pool(Resource::Mana);
    let first = resolve(r, spec, &mut f, p, m).unwrap();
    if !first.won {
        return;
    }
    stats.wins += 1;
    stats.time += first.duration;
    stats.health += first.player_hp_left / first.player_max_hp;
    stats.hurt += first.player.damage_taken;
    if pool > 0. {
        stats.mana += 1. - f.unit(p).pool(Resource::Mana) / pool;
    }
    stats.rest += first.rest;
    let extra = first.pet.map_or(0., |pet| pet.damage_done);
    stats.pet += extra / (extra + first.player.damage_done).max(1.);
    if spec.level != 1 || spec.mob_level != 1 || spec.distance < 20. {
        return;
    }
    // Preserve HP, resources, pet, cooldowns and statuses through a short walk.
    f.disengage(p);
    if let Some(pet) = f.pet_of(p) {
        f.disengage(pet);
    }
    f.clear_target(p);
    let ended = f.time();
    while f.time() - ended < 3. && f.unit(p).alive() {
        f.step();
    }
    let next = f.add_unit(
        opponent_sheet(r, spec).unwrap(),
        Side::Mobs,
        f.unit(p).pos()[0] + spec.distance,
    );
    f.set_target(p, next);
    if resolve(r, spec, &mut f, p, next).unwrap().won {
        stats.pairs += 1;
    }
}

#[test]
#[ignore = "slow: seeded starter pairs and class progression across all levels"]
fn class_balance() {
    let r = Rules::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap();
    let mut failures = Vec::new();
    for class in r.classes.keys() {
        let inv = Inventory::new_character(
            &r,
            Owner {
                class: class.clone(),
                level: 1,
            },
            0,
            9,
        )
        .unwrap();
        let starter = r.worn_gear(class, &inv.worn(), false).unwrap();
        for level in [1, 2, 3, 5, 10, 15, 20, 30, 40, 50, 60] {
            let kit = GearSpec {
                ilvl: level,
                rarity: Rarity::Uncommon,
            };
            // Keep only the initial weapon through level five to stress thin gear.
            let gear = if level <= 5 {
                starter.clone()
            } else {
                r.model_gear(class, level, kit).unwrap()
            };
            for (delta, distance) in [(0, 20.), (1, 20.), (2, 20.), (0, 6.), (2, 6.)] {
                if level > 1 && (delta != 0 || distance < 20.) {
                    continue;
                }
                let mut group = Sample::default();
                let runs = if level == 1 { 100 } else { 20 };
                for seed in 1000..1000 + runs {
                    let spec = DuelSpec {
                        class: class.clone(),
                        race: "human".into(),
                        level,
                        gear: kit,
                        family: "humanoid".into(),
                        rank: Rank::Standard,
                        mob_level: level + delta,
                        distance,
                        difficulty: "normal".into(),
                        room: None,
                        seed,
                        log: false,
                        aspects: vec![],
                        mastery: None,
                        boss: None,
                        add_after: None,
                        augments: Default::default(),
                    };
                    trial(&r, &spec, &gear, &mut group);
                }
                let n = group.wins.max(1) as f32;
                let win_pct = group.wins * 100 / runs as u32;
                let seconds = group.time / n;
                let spent = 100. * group.mana / n;
                // Columns after pair wins are averages over won first encounters only.
                println!(
                    "BAL {class} {level} {delta} {distance} {win_pct} {} {seconds:.2} {:.1} {spent:.1} {:.1} {:.1} {:.1}",
                    group.pairs, 100. * group.health / n, group.rest / n,
                    100. * group.pet / n as f64, group.hurt / n as f64
                );
                // Every kit needs a viable ordinary pull and a second fight.
                // Keep speed, safety and uphill wins as observations for utility
                // classes. Only the Wizard has an explicit burst regression here.
                let ok = match (class.as_str(), level, delta, distance as u32) {
                    (name, 1, 0, 20) => {
                        win_pct >= 95
                            && group.pairs >= 90
                            && spent <= 75.
                            && (name != "wizard" || (seconds <= 12. && spent <= 55.))
                    }
                    (_, 1, 0, _) => win_pct >= 90,
                    ("wizard", 1, 1, 20) => win_pct >= 85,
                    (_, _, 0, _) => win_pct >= 80,
                    _ => true,
                };
                if !ok {
                    failures.push(format!(
                        "{class} {level} vs {} at {distance}m",
                        level + delta
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "balance gaps {failures:?}");
}

/// A player who stands still and uses the starter bar. No AI retreat, melee
/// assistance or automatic choice of when to reapply control.
#[test]
#[ignore = "slow: stationary wizard pulls with and without the control opener"]
fn stationary_wizard() {
    let r = Rules::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap();
    let inv = Inventory::new_character(
        &r,
        Owner {
            class: "wizard".into(),
            level: 1,
        },
        0,
        9,
    )
    .unwrap();
    let gear = r.worn_gear("wizard", &inv.worn(), false).unwrap();
    let player = r
        .player_sheet_with("wizard", "human", 1, &gear, "normal")
        .unwrap();
    for level in [1, 2] {
        let mob = r
            .mob_sheet("humanoid", Rank::Standard, level, "normal")
            .unwrap();
        for control in [false, true] {
            let mut wins = 0;
            let mut spent = 0.;
            for seed in 1000..1100 {
                let mut f = Fight::new(&r, seed, r.combat.tick);
                let p = f.add_unit(player.clone(), Side::Players, 0.);
                let m = f.add_unit(mob.clone(), Side::Mobs, 28.);
                f.set_controlled(p, true);
                f.set_auto_attack(p, false);
                f.set_target(p, m);
                f.engage();
                let full = f.unit(p).pool(Resource::Mana);
                if control {
                    f.use_ability(p, "glacial_shackles", None).unwrap();
                }
                while f.unit(p).alive() && f.unit(m).alive() && f.time() < 40. {
                    if !f.unit(p).casting() {
                        let ready =
                            |id: &str| f.ability_states(p).any(|(a, s)| a.id == id && s.usable);
                        if let Some(id) = ["sunstrike_charged", "spark_lance"]
                            .into_iter()
                            .find(|id| ready(id))
                        {
                            f.use_ability(p, id, None).unwrap();
                        }
                    }
                    f.step();
                }
                if f.unit(p).alive() && !f.unit(m).alive() {
                    wins += 1;
                    spent += 1. - f.unit(p).pool(Resource::Mana) / full;
                }
            }
            println!(
                "STILL {level} shackles={control} wins={wins} mana={:.1}%",
                spent * 100. / wins.max(1) as f32
            );
            if control {
                assert!(wins >= if level == 1 { 95 } else { 80 });
            }
        }
    }
}
