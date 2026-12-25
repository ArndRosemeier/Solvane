//! The quest book by itself, over a plain backdrop: no land and no town, so a
//! picture of a quest's words takes a minute where the game takes ten.
//!
//! `JOURNAL_QUEST=<id>` is the quest under way, with all it asks for done;
//! `JOURNAL_STEP=<n>` how far it is. `JOURNAL_SEALS=<id>,...` are the pieces of
//! the Loom-Key held. `JOURNAL_VIEW=key` opens the key's page, and
//! `JOURNAL_VIEW=<person>` or `<person>:<keyword>` has that person speak.
//!
//! ```text
//! cargo build -p solvane_game --example journal
//! cd game && JOURNAL_VIEW=key ENGINE_VERIFY=/tmp/key ENGINE_VERIFY_FRAMES=40 xvfb-run ../target/debug/examples/journal
//! ```
use engine::prelude::*;
use solvane_game::{
    game_root,
    host::{Books, Host, Kit, OpenGround},
    intent::Intent,
    quest_ui::QuestUi,
};
use solvane_rules::quests::{Active, QuestBook, QuestLog};
use std::collections::BTreeMap;

fn bad(what: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(what.to_string())
}

/// A character's log on the way to `quest`.
fn log(book: &QuestBook, quest: &str) -> EngineResult<QuestLog> {
    let find = |id: &str| {
        book.quest(id)
            .ok_or_else(|| bad(format!("no quest {id:?}")))
    };
    let mut log = QuestLog::default();
    let mut open = find(quest)?.requires.done.clone();
    while let Some(id) = open.pop() {
        open.extend(find(&id)?.requires.done.iter().cloned());
        log.done.insert(id);
    }
    let step = engine::env::number("JOURNAL_STEP").unwrap_or(0);
    log.active.insert(
        quest.into(),
        Active {
            step,
            ..Active::default()
        },
    );
    let seals = engine::env::text("JOURNAL_SEALS");
    log.seals
        .extend(seals.iter().flat_map(|s| s.split(',')).map(str::to_owned));
    Ok(log)
}

fn main() -> EngineResult<()> {
    let data = game_root().join("../data");
    let rules: &'static solvane_rules::Rules =
        Box::leak(Box::new(solvane_rules::Rules::load(&data).map_err(bad)?));
    let map = solvane_areas::world::WorldMap::load(&data, "veridia").map_err(bad)?;
    let book = std::sync::Arc::new(
        QuestBook::load(data.join("world/veridia/quests.json"), rules).map_err(bad)?,
    );
    let quest =
        engine::env::text("JOURNAL_QUEST").unwrap_or_else(|| rules.endgame.access.story.clone());
    let level = book
        .quest(&quest)
        .ok_or_else(|| bad(format!("no quest {quest:?}")))?
        .level;

    let mut host = Host::new(rules, OpenGround, "Journal", vec![]);
    host.set_books(&Books::of(&map, book.clone(), |_, _| 0.).map_err(bad)?);
    let mut kit = Kit::new("paladin", "human", level);
    kit.quests = log(&book, &quest)?;
    let who = host.join_as("Ysra", kit, [0.; 3], 0.).map_err(bad)?;
    let places: BTreeMap<_, _> = map
        .places
        .iter()
        .map(|p| (p.id.clone(), p.name.clone()))
        .collect();
    let mut ui = QuestUi::new(&game_root().join("ui"), rules, places)?;
    match engine::env::text("JOURNAL_VIEW").as_deref() {
        None => ui.journal = true,
        Some("key") => ui.show_key(),
        Some(said) => {
            let (person, word) = said
                .split_once(':')
                .map_or((said, None), |(p, w)| (p, Some(w.to_owned())));
            host.set_quest_person(person, [0., 0., 1.]);
            host.apply_intent(who, Intent::converse(person, word));
        }
    }

    let settings = Settings::default()
        .window(1376, 768)
        .quality(Quality::Low)
        .vsync(false)
        .fixed_dt(0.1);
    Engine::run_with_settings("journal", settings, move |world, frame| {
        if frame.first {
            world.set_clear_color(rgb(52, 60, 66));
        }
        for e in host.take_events() {
            if let Some(told) = ui.on_event(&e.event, who, &book, frame.time) {
                println!("journal: {told}");
            }
        }
        for intent in ui.draw(frame, &book, &host, who, None) {
            host.apply_intent(who, intent);
        }
        Ok(())
    })
}
