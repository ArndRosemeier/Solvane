//! A name for a new hero: rolled from `data/names.json` for its people and
//! body, or typed, with the capital put on for the player.
use serde::Deserialize;
use solvane_base::rng::Rng;
use solvane_rules::save::Body;
use solvane_rules::Rules;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Names {
    /// For the authors; never shown.
    #[serde(rename = "note")]
    _note: String,
    peoples: BTreeMap<String, BTreeMap<String, Vec<String>>>,
}

impl Names {
    /// Every people needs names for both bodies, each one the save accepts.
    pub(super) fn load(data: &Path, rules: &Rules) -> Result<Self, String> {
        let file = data.join("names.json");
        let names: Names = solvane_base::files::read_json(&file)?;
        for people in rules.character.races.keys() {
            for body in [Body::F, Body::M] {
                let list = names.of(people, body);
                if list.len() < 2 {
                    return Err(format!(
                        "names.json: {people} needs names for body {}",
                        body.id()
                    ));
                }
                for n in list {
                    solvane_rules::save::check_name(n)
                        .map_err(|e| format!("names.json: {people} {n}: {}", e.0))?;
                }
            }
        }
        Ok(names)
    }

    fn of(&self, people: &str, body: Body) -> &[String] {
        self.peoples
            .get(people)
            .and_then(|b| b.get(body.id()))
            .map_or(&[], Vec::as_slice)
    }

    /// Another name than `now`.
    pub(super) fn roll(&self, people: &str, body: Body, now: &str, dice: &mut Rng) -> String {
        let others: Vec<_> = self.of(people, body).iter().filter(|n| *n != now).collect();
        dice.pick(&others)
            .map_or_else(|| now.to_owned(), |n| n.to_string())
    }
}

/// Puts the capital on a name as it is typed; the rest stays the player's.
pub(super) fn capitalise(name: &mut String) {
    let Some(first) = name.chars().next().filter(|c| c.is_lowercase()) else {
        return;
    };
    let upper: String = first.to_uppercase().collect();
    name.replace_range(..first.len_utf8(), &upper);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_people_has_names_and_a_roll_is_never_the_name_it_replaces() {
        let rules = solvane_rules::test_rules();
        let names = Names::load(&solvane_base::repo::data(), &rules).unwrap();
        let mut dice = Rng::raw(5);
        for people in rules.character.races.keys() {
            let mut now = String::new();
            for _ in 0..30 {
                let next = names.roll(people, Body::F, &now, &mut dice);
                assert!(next != now && names.of(people, Body::F).contains(&next));
                now = next;
            }
        }
    }

    #[test]
    fn a_typed_name_gets_its_capital_and_keeps_the_rest() {
        for (typed, want) in [
            ("ysolde", "Ysolde"),
            ("élan", "Élan"),
            ("O'Neil", "O'Neil"),
            ("", ""),
            ("7", "7"),
        ] {
            let mut name = typed.to_owned();
            capitalise(&mut name);
            assert_eq!(name, want);
        }
    }
}
