//! Creatures belong to the family that fits them, so they drop the right trophy
//! (loot.json `mob_families`) and fight with fitting abilities: a scorpion is no spider
//! and leaves a stinger, not silk; a boar is no bear and leaves a tusk, not a bear pelt.


use solvane_rules::test_rules as rules;

/// Words in a creature's id or name, and the one family each may have.
const KINDS: &[(&[&str], &str)] = &[
    (&["scorpion", "stinger"], "scorpion"),
    (&["boar", "warthog", "piglet", "razorback"], "boar"),
    (&["crab", "cricket"], "crawler"),
];

#[test]
fn scorpions_boars_and_crabs_are_their_own_kind() {
    let r = rules();
    let b = &r.bestiary;
    let all = b
        .creatures
        .iter()
        .map(|c| (&c.id, &c.name, &c.family))
        .chain(b.bosses.iter().map(|c| (&c.id, &c.name, &c.family)));
    let mut wrong = Vec::new();
    for (id, name, family) in all {
        let text = format!("{id} {}", name.to_lowercase());
        for (words, want) in KINDS {
            // Only the creature itself: "in place of a canyon scorpion" is in notes, not here.
            if words.iter().any(|w| text.contains(w)) && family != want {
                wrong.push(format!("{id} ({name}) is `{family}`, should be `{want}`"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let trophy = |f: &str| r.trophy(f, 1).name;
    assert_eq!(trophy("scorpion"), "Scorpion Stinger");
    assert_eq!(trophy("boar"), "Boar Tusk");
    assert_ne!(trophy("crawler"), trophy("beast"));
}
