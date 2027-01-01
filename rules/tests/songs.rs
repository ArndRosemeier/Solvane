//! Bard songs: they cost mana to keep up, using one again turns it off, the
//! pool (not slots) decides how many, buffs reach the party and a song never
//! pulls a foe.

use solvane_rules::data::{Rank, Rarity, Resource};
use solvane_rules::fight::{Pos, Space};
use solvane_rules::{Fight, GearSpec, Rules, Side, UnitId};

use solvane_rules::test_rules as rules;

struct Flat;

impl Space for Flat {
    fn distance(&self, a: Pos, b: Pos) -> f32 {
        ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }
    fn sees(&self, _: Pos, _: Pos) -> bool {
        true
    }
}

fn gear() -> GearSpec {
    GearSpec {
        ilvl: 60,
        rarity: Rarity::Uncommon,
    }
}

fn bard(r: &Rules) -> (Fight<'_>, UnitId) {
    let p = r
        .player_sheet("bard", "human", 60, gear(), "normal")
        .unwrap();
    let mut f = Fight::new(r, 3, r.combat.tick);
    f.set_space(Flat);
    let me = f.add_unit_at(p, Side::Players, [0.0; 3]);
    f.set_controlled(me, true);
    (f, me)
}

fn run(f: &mut Fight, seconds: f32) {
    let start = f.time();
    while f.time() < start + seconds - 1e-4 {
        f.step();
    }
}

fn has(f: &Fight, u: UnitId, id: &str) -> bool {
    f.unit(u).statuses(f.time()).any(|(d, ..)| d.id == id)
}

fn mana(f: &Fight, u: UnitId) -> f32 {
    f.unit(u).pool(Resource::Mana)
}

#[test]
fn a_song_costs_mana_and_using_it_again_turns_it_off_for_free() {
    let r = rules();
    let (mut f, me) = bard(&r);
    let full = mana(&f, me);
    assert!(full > 100.0, "a bard has a mana pool ({full})");
    f.use_ability(me, "chant_of_flame", None)
        .expect("a song starts");
    assert!(has(&f, me, "chant_of_flame"));
    assert!(mana(&f, me) < full - 1.0, "starting a song costs mana");
    run(&mut f, 2.0);
    let before = mana(&f, me);
    f.use_ability(me, "chant_of_flame", None)
        .expect("a song stops");
    assert!(
        !has(&f, me, "chant_of_flame"),
        "used again, the song is off"
    );
    assert!(mana(&f, me) >= before - 1e-3, "turning a song off is free");
}

#[test]
fn the_pool_decides_how_many_songs_and_a_dry_pool_ends_the_newest() {
    let r = rules();
    let (mut f, me) = bard(&r);
    let songs = [
        "selos_accelerando",
        "hymn_of_restoration",
        "chant_of_flame",
        "anthem_of_alacrity",
        "psalm_of_the_four_veils",
    ];
    for s in songs {
        f.use_ability(me, s, None).expect(s);
        run(&mut f, 1.6);
    }
    assert!(songs.iter().all(|s| has(&f, me, s)), "five songs at once");
    // Five songs cost more than resting regeneration pays: the pool drains.
    let m = mana(&f, me);
    run(&mut f, 5.0);
    assert!(mana(&f, me) < m - 1.0, "five songs drain the pool");
    // At low reserves even one song can exceed the remaining trickle.
    // Check the eviction order at the first missed upkeep payment.
    for _ in 0..2400 {
        if !has(&f, me, "psalm_of_the_four_veils") {
            break;
        }
        // (What is left at the last payment may not even pay for one song: then all end at once.)
        assert!(songs.iter().all(|s| has(&f, me, s)), "no older song ends before the newest");
        f.step();
    }
    assert!(
        !has(&f, me, "psalm_of_the_four_veils"),
        "the newest song ended"
    );
}

#[test]
fn song_buffs_reach_allies_within_range() {
    let r = rules();
    let (mut f, me) = bard(&r);
    let w = r
        .player_sheet("warrior", "human", 60, gear(), "normal")
        .unwrap();
    let near = f.add_unit_at(w.clone(), Side::Players, [12.0, 0.0, 0.0]);
    let far = f.add_unit_at(w, Side::Players, [60.0, 0.0, 0.0]);
    f.use_ability(me, "selos_accelerando", None).unwrap();
    run(&mut f, 3.5);
    assert!(has(&f, me, "selos_accelerando"));
    assert!(
        has(&f, near, "selos_accelerando_song"),
        "an ally in reach hears it"
    );
    assert!(
        !has(&f, far, "selos_accelerando_song"),
        "a far ally does not"
    );
    // Off: the allies' share fades within a pulse and a half.
    f.use_ability(me, "selos_accelerando", None).unwrap();
    run(&mut f, 5.0);
    assert!(!has(&f, near, "selos_accelerando_song"));
}

#[test]
fn a_song_never_pulls_and_hits_a_foe_already_fighting() {
    let r = rules();
    let (mut f, me) = bard(&r);
    let m = r.mob_sheet("gnoll", Rank::Standard, 60, "normal").unwrap();
    let mob = f.add_unit_at(m, Side::Mobs, [15.0, 0.0, 0.0]);
    f.set_target(me, mob);
    f.use_ability(me, "chant_of_flame", None).unwrap();
    run(&mut f, 7.0);
    let full = f.unit(mob).hp();
    assert!(
        !f.unit(mob).engaged(),
        "the chant did not pull the targeted mob"
    );
    assert!(
        f.unit(me)
            .statuses(f.time())
            .all(|(d, ..)| d.id != "chant_scorch"),
        "with no foe to hit, the chant's debuff does not land on the bard"
    );
    f.aggro(mob, me);
    run(&mut f, 3.5);
    assert!(
        f.unit(mob).hp() < full,
        "in the fight the chant burns the foe"
    );
}
