//! Named people inside the dungeons (`people` in the dungeon's file, the rest
//! in `quests.json` with `"post": "dungeon:<id>"`): they talk, trade and give
//! quests with the windows everybody in a town has. They are no units in any
//! fight, so nothing can attack them and no fight pulls them in.

use solvane_areas::dungeon::{DungeonPost, Warren};
use solvane_rules::quests::{Person, QuestBook};
use std::collections::BTreeSet;
use std::sync::Arc;

/// They are on a map only for somebody this near (m): a surprise is found on
/// foot, not read off the map.
pub const SHOWN_M: f32 = 40.;

/// Everybody with a post in a dungeon, and where it is.
pub fn keepers<'a>(dungeons: &'a [Arc<Warren>], book: &'a QuestBook) -> impl Iterator<Item = (&'a Person, &'a Warren, &'a DungeonPost)> {
    (dungeons.iter()).flat_map(|w| w.people().iter().filter_map(|p| Some((book.person(&p.person)?, &**w, p))))
}

/// Every post has its person and every such person their post.
pub fn check(dungeons: &[Arc<Warren>], book: &QuestBook) -> Result<(), String> {
    check_posts(dungeons.iter().map(|w| (w.id(), w.people())), book)
}

/// As [`check`], for the posts of each dungeon by its id.
fn check_posts<'a>(dungeons: impl Iterator<Item = (&'a str, &'a [DungeonPost])>, book: &QuestBook) -> Result<(), String> {
    let mut posted = BTreeSet::new();
    for (place, posts) in dungeons {
        for post in posts {
            let id = post.person.as_str();
            let at_home = book.person(id).is_some_and(|p| p.dungeon() == Some(place));
            if !at_home {
                return Err(format!("dungeons/{place}.json: quests.json has no {id} with the post dungeon:{place}"));
            }
            posted.insert(id);
        }
    }
    match book.all_people().find(|p| p.dungeon().is_some() && !posted.contains(p.id.as_str())) {
        Some(p) => Err(format!("quests.json: {} has no post in dungeons/{}.json", p.id, p.town)),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{Books, Host, OpenGround};
    use solvane_areas::dungeon::WarrenFile;
    use solvane_rules::test_rules as rules;

    const AT: [f32; 3] = [-1607., -74., 3524.];

    /// The Underways with a trader of their own, and a book that knows her and nobody else who
    /// lives in a dungeon.
    fn place(post: &str) -> (Vec<Arc<Warren>>, Arc<QuestBook>) {
        let data = solvane_base::repo::data();
        let mut file: WarrenFile = solvane_base::files::read_json(&data.join("dungeons/underways.json")).unwrap();
        file.people = vec![DungeonPost { person: "ann".into(), at: AT, yaw_deg: 135., levels: [10, 14] }];
        let book = QuestBook::load(data.join("world/veridia/quests.json"), rules()).unwrap();
        let mut quests = book.file.clone();
        quests.people.retain(|p| p.dungeon().is_none());
        let people: Vec<String> = quests.people.iter().map(|p| p.id.clone()).collect();
        quests.quests.retain(|q| people.contains(&q.giver));
        let mut ann = book.all_people().find(|p| p.independent_merchant() && p.topics.is_empty()).unwrap().clone();
        (ann.id, ann.name, ann.town, ann.post) = ("ann".into(), "Ann".into(), "underways".into(), post.into());
        quests.people.push(ann);
        (vec![Arc::new(Warren::new(file).unwrap())], Arc::new(QuestBook::new(quests, rules()).unwrap()))
    }

    #[test]
    fn a_trader_in_a_dungeon_stands_at_her_post_and_sells() {
        let (dungeons, book) = place("dungeon:underways");
        let mut h = Host::new(rules(), OpenGround, "Den", vec![]);
        h.set_books(&Books::people_only(book).with_dungeons(&dungeons).unwrap());
        assert_eq!(h.quest_person("ann"), Some(AT));
        let me = h.join("Ava", AT, 0.);
        assert!(!h.stall("ann").unwrap().wares.is_empty());
        assert!(h.counter(me, "ann").is_ok());
        // Whoever follows a quest to her is sent to a way down, not to the post.
        assert_ne!(h.quest_home("ann").unwrap().at, [AT[0], AT[2]]);
    }

    #[test]
    fn a_post_without_its_person_is_refused_and_so_is_a_person_without_a_post() {
        let (dungeons, book) = place("dungeon:underways");
        assert!(check(&[], &book).unwrap_err().contains("ann has no post"));
        let without = QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), rules()).unwrap();
        assert!(check(&dungeons, &without).unwrap_err().contains("no ann"));
        assert_eq!(check(&dungeons, &book), Ok(()));
    }

    /// The game stops at its start where one name is spelled two ways (1.219 did).
    #[test]
    fn everybody_with_a_post_is_in_the_quest_book() {
        let data = solvane_base::repo::data();
        let files = std::fs::read_dir(data.join("dungeons")).unwrap().flatten().map(|f| f.path());
        // (Only those that name people, and as written: making their rooms takes a while, and other tests do.)
        let named = files.filter(|p| std::fs::read_to_string(p).is_ok_and(|text| text.contains("\"people\"")));
        let dungeons: Vec<WarrenFile> = named.map(|p| solvane_base::files::read_json(&p).unwrap()).collect();
        let book = QuestBook::load(data.join("world/veridia/quests.json"), rules()).unwrap();
        assert!(dungeons.iter().any(|d| !d.people.is_empty()));
        assert_eq!(check_posts(dungeons.iter().map(|d| (d.id.as_str(), &d.people[..])), &book), Ok(()));
    }
}
