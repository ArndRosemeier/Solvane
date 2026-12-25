//! A bow class's close arms (the Ranger, Arnd 2026-12-19): the bow from
//! afar, the blades in its hands for a foe within reach of them, and no bow
//! drawn at arm's length.
use super::*;
use crate::gear::Worn;
use crate::loot::{Item, ItemSpec};

use crate::test_rules as rules;

fn ranger_and_wolf() -> (Fight<'static>, UnitId, UnitId) {
    let gear = crate::GearSpec {
        ilvl: 20,
        rarity: Rarity::Uncommon,
    };
    let sheet = rules()
        .player_sheet("ranger", "human", 20, gear, "normal")
        .unwrap();
    let wolf = rules()
        .mob_sheet("beast", Rank::Standard, 18, "normal")
        .unwrap();
    let mut f = Fight::new(rules(), 5, 0.05);
    f.set_space(Line);
    let r = f.add_unit(sheet, Side::Players, 0.);
    f.set_controlled(r, true);
    let w = f.add_unit(wolf, Side::Mobs, 12.);
    f.set_target(r, w);
    (f, r, w)
}

/// Puts the wolf `x` metres from the ranger (unit 0) and lets the ranger see it.
fn put(f: &mut Fight, wolf: UnitId, x: f32) {
    f.set_pos(wolf, [x, 0., 0.]);
    f.update_close(0);
}

#[test]
fn a_ranger_shoots_from_afar_and_swings_its_blades_up_close() {
    let (mut f, r, w) = ranger_and_wolf();
    put(&mut f, w, 12.);
    assert!(!f.fights_close(r));
    assert_eq!(f.arms(r).dtype, DamageType::Pierce, "the bow");
    assert!(f.arms(r).reach > 20.);

    put(&mut f, w, 2.);
    assert!(f.fights_close(r), "a foe at arm's length meets the blades");
    let blades = f.arms(r);
    assert_eq!(blades.dtype, DamageType::Slash);
    assert_eq!(blades.reach, f.unit(r).sheet().reach);
    assert!(
        blades.delay < f.unit(r).sheet().delay,
        "blades are quicker than the bow"
    );
    assert_eq!(
        f.use_ability(r, "flame_fletched_shot", Some(w)),
        Err(Refused::TooClose)
    );
    assert_eq!(
        f.use_ability(r, "quick_shot", Some(w)),
        Err(Refused::TooClose)
    );

    // Just past the blades' distance they stay out (no flicker at the edge)...
    put(&mut f, w, 5.5);
    assert!(f.fights_close(r));
    // ...until the ranger takes up its bow again, which it may out here.
    assert!(f.use_ability(r, "flame_fletched_shot", Some(w)).is_ok());
    assert!(!f.fights_close(r));
    assert_eq!(f.arms(r).dtype, DamageType::Pierce);
    // Drawing the bow, a foe that closes in does not bring the blades out.
    put(&mut f, w, 3.);
    assert!(!f.fights_close(r));
    f.stop_cast(r);
    put(&mut f, w, 3.);
    assert!(f.fights_close(r));
    put(&mut f, w, 6.5);
    assert!(!f.fights_close(r), "clear of the blades, the bow again");
}

fn item(base: &str) -> Item {
    rules()
        .loot(
            &crate::loot::LootSource::Exact(&ItemSpec {
                base: base.into(),
                rarity: Rarity::Common,
                ilvl: 10,
                region: None,
                lineage: None,
                quality: None,
                crafted: false,
                class: None,
            }),
            3,
        )
        .and_then(|d| d.one())
        .unwrap()
}

#[test]
fn a_rangers_close_arms_are_the_blades_in_its_hands() {
    let (bow, sword, axe) = (item("longbow"), item("sword_1h"), item("axe_1h"));
    let worn = |items: &[&Item]| -> Vec<Worn<'static>> {
        items
            .iter()
            .map(|i| Worn {
                item: Box::leak(Box::new((*i).clone())),
                durability: 100.,
            })
            .collect()
    };
    let g = rules()
        .worn_gear("ranger", &worn(&[&bow, &sword, &axe]), false)
        .unwrap();
    assert!(g.ranged_weapon);
    let close = g.close.as_ref().expect("a bow and blades");
    assert_eq!(close.weapon_type, DamageType::Slash);
    assert_eq!(close.skill, "slash");
    let one = rules()
        .worn_gear("ranger", &worn(&[&bow, &sword]), false)
        .unwrap();
    assert!(
        close.weapon_dps > one.close.as_ref().unwrap().weapon_dps,
        "the second blade adds"
    );
    let bare = rules().worn_gear("ranger", &worn(&[&bow]), false).unwrap();
    assert_eq!(
        bare.close.as_ref().unwrap().skill,
        "hand_to_hand",
        "empty hands fight bare"
    );
    let no_bow = rules()
        .worn_gear("ranger", &worn(&[&sword]), false)
        .unwrap();
    assert!(
        !no_bow.ranged_weapon && no_bow.close.is_none(),
        "without a bow the blades are all"
    );
    // Other classes have none.
    assert!(rules()
        .worn_gear("warrior", &worn(&[&sword]), false)
        .unwrap()
        .close
        .is_none());

    let sheet = rules()
        .player_sheet_with("ranger", "human", 10, &g, "normal")
        .unwrap();
    assert_eq!(
        sheet.close.as_ref().unwrap().skill_mult,
        rules().skill("ranger", "human", "slash").unwrap()
    );
}

#[test]
fn a_new_ranger_starts_with_a_bow_and_a_blade() {
    use crate::loot::LootSource;
    let kit = |class| {
        rules()
            .loot(&LootSource::NewCharacter { class }, 7)
            .unwrap()
            .items
    };
    let ranger = kit("ranger");
    assert_eq!(ranger.len(), 2, "a bow and a blade");
    assert_eq!(ranger[0].slot, crate::items::Slot::Ranged);
    assert_eq!(ranger[1].slot, crate::items::Slot::MainHand);
    let kind = &rules().base(&ranger[1].base).unwrap().kind;
    assert_eq!(
        rules().progression.skills.weapon_skill(Some(kind)),
        Some("slash")
    );
    assert_eq!(
        kit("warrior").len(),
        1,
        "no blade beside a warrior's weapon"
    );
}
