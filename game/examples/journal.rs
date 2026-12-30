//! The quest book by itself, over a plain backdrop: no land and no town, so a
//! picture of a quest's words takes a minute where the game takes ten.
//!
//! `JOURNAL_QUEST=<id>` is the quest under way, with all it asks for done;
//! `JOURNAL_STEP=<n>` how far it is. `JOURNAL_SEALS=<id>,...` are the pieces of
//! the Loom-Key held. `JOURNAL_VIEW=key` opens the key's page, and
//! `JOURNAL_VIEW=<person>` or `<person>:<keyword>` has that person speak
//! (with `JOURNAL_CLAIM=1` the quest is handed in to them).
//! `JOURNAL_DONE=<id>,...` are quests done, with none under way unless
//! `JOURNAL_QUEST` names one; `JOURNAL_LEVEL=<n>` is the character's level.
//! `JOURNAL_VIEW=list` shows the list on the HUD, seen from Cinderwick, with
//! `JOURNAL_TRACK=<id>` tracked; `JOURNAL_AT=<x>,<y>,<z>` sees it from there, with
//! the ways through the Underways led. `JOURNAL_VIEW=signs` stands one quest giver for each colour
//! of work in a row under their signs (`JOURNAL_LEVEL=12` has them all).
//!
//! ```text
//! cargo build -p solvane_game --example journal
//! cd game && JOURNAL_VIEW=key ENGINE_VERIFY=/tmp/key ENGINE_VERIFY_FRAMES=40 xvfb-run ../target/debug/examples/journal
//! ```
use engine::{egui, prelude::*};
use solvane_game::{
    game_root,
    host::{Books, Host, Kit, OpenGround},
    bodies::Con,
    intent::{Intent, PlayerId},
    encounters::EncountersFile,
    quest_ui::{Compass, Grounds, Guides, QuestUi},
    townsfolk::Giver,
};
use solvane_areas::dungeon::Warren;
use solvane_rules::quests::{Active, QuestBook, QuestLog, QuestMark};
use std::collections::BTreeMap;

fn bad(what: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(what.to_string())
}

/// The ids of a switch.
fn ids(switch: &str) -> Vec<String> {
    engine::env::text(switch).iter().flat_map(|s| s.split(',')).map(str::to_owned).collect()
}

/// A character's log on the way to `quest`.
fn log(book: &QuestBook, quest: Option<&str>) -> EngineResult<QuestLog> {
    let find = |id: &str| book.quest(id).ok_or_else(|| bad(format!("no quest {id:?}")));
    let mut log = QuestLog::default();
    let mut open = ids("JOURNAL_DONE");
    if let Some(id) = quest {
        open.extend(find(id)?.requires.done.iter().cloned());
        let step = engine::env::number("JOURNAL_STEP").unwrap_or(0);
        log.active.insert(id.into(), Active { step, ..Active::default() });
    }
    while let Some(id) = open.pop() {
        open.extend(find(&id)?.requires.done.iter().cloned());
        log.done.insert(id);
    }
    log.seals.extend(ids("JOURNAL_SEALS"));
    Ok(log)
}

/// Quest givers side by side, one for each colour their work has for `who`.
fn row_of_givers(world: &mut World, book: &QuestBook, host: &Host, who: PlayerId) -> EngineResult<Vec<Giver>> {
    let kit = &host.player(who).ok_or_else(|| bad("nobody there"))?.kit;
    let mut found = BTreeMap::new();
    for p in book.all_people() {
        if let Some(QuestMark::Offer(level)) = book.quest_mark(&kit.quests, kit.quest_access(1), &p.id, false) {
            let con = Con::between(host.rules(), kit.level, level);
            found.entry(con as u8).or_insert((level, con, p));
        }
    }
    let half = found.len() as f32 * 0.5 - 0.5;
    let mut givers = vec![];
    for (i, (level, con, p)) in found.into_values().enumerate() {
        println!("journal: {} has level {level}, {con:?}", p.name);
        let feet = Vec3::new((half - i as f32) * 1.3, 0., 0.);
        let body = world.spawn(Shape::box_at((0., 0.8, 0.), (0.4, 1.6, 0.3), rgb(96, 84, 70))?);
        world.set_place(body, Place::new(feet.x, feet.y, feet.z))?;
        givers.push(Giver {
            id: p.id.clone(), entity: Some(body), name: p.name.clone(), town: p.town.clone(), feet, seen: feet, yaw_deg: 0.,
            in_dungeon: false,
        });
    }
    Ok(givers)
}

fn main() -> EngineResult<()> {
    let data = game_root().join("../data");
    let rules: &'static solvane_rules::Rules = Box::leak(Box::new(solvane_rules::Rules::load(&data).map_err(bad)?));
    let map = solvane_areas::world::WorldMap::load(&data, "veridia").map_err(bad)?;
    let book = std::sync::Arc::new(QuestBook::load(data.join("world/veridia/quests.json"), rules).map_err(bad)?);
    let story = ids("JOURNAL_DONE").is_empty().then(|| rules.endgame.access.story.clone());
    let quest = engine::env::text("JOURNAL_QUEST").or(story);
    let level = quest.as_ref().and_then(|id| book.quest(id)).map_or(1, |q| q.level);
    let level = engine::env::number("JOURNAL_LEVEL").unwrap_or(level);

    let mut host = Host::new(rules, OpenGround, "Journal", vec![]);
    host.set_books(&Books::of(&map, book.clone(), |_, _| 0.).map_err(bad)?);
    let mut kit = Kit::new("paladin", "human", level);
    kit.quests = log(&book, quest.as_deref())?;
    let who = host.join_as("Ysra", kit, [0.; 3], 0.).map_err(bad)?;
    let places: BTreeMap<_, _> = map.places.iter().map(|p| (p.id.clone(), p.name.clone())).collect();
    let mut ui = QuestUi::new(&game_root().join("ui"), rules, places)?;
    match engine::env::text("JOURNAL_VIEW").as_deref() {
        None => ui.journal = true,
        Some("key") => ui.show_key(),
        Some("list" | "signs") => {}
        Some(said) => {
            let (person, word) = said.split_once(':').map_or((said, None), |(p, w)| (p, Some(w.to_owned())));
            host.set_quest_person(person, [0., 0., 1.]);
            let choices = quest.filter(|_| engine::env::flag("JOURNAL_CLAIM", false)).map(|id| (id, 0)).into_iter().collect();
            host.apply_intent(who, Intent::Converse { person: person.into(), keyword: word, choices });
        }
    }

    let feet = ids("JOURNAL_AT").iter().map(|n| n.parse().map_err(bad)).collect::<EngineResult<Vec<f32>>>()?;
    let feet = <[f32; 3]>::try_from(feet).ok();
    if feet.is_some() {
        let dungeons = vec![std::sync::Arc::new(Warren::load(&data.join("dungeons"), "underways").map_err(bad)?)];
        let camps = EncountersFile::load(&data.join("encounters.json")).map_err(bad)?.sources("underways");
        ui = ui.with_guides(Guides::new(dungeons.clone(), Grounds::of(&camps, &dungeons, |_, _| 8.), None));
    }
    let feet = feet.unwrap_or([-1503.7, 5., 3474.6]);

    let signs = engine::env::text("JOURNAL_VIEW").as_deref() == Some("signs");
    let mut givers = vec![];
    let listed = engine::env::text("JOURNAL_VIEW").as_deref() == Some("list");
    if let Some(id) = engine::env::text("JOURNAL_TRACK") {
        ui.track(&id);
    }

    let settings = Settings::default().window(1376, 768).quality(Quality::Low).vsync(false).fixed_dt(0.1);
    Engine::run_with_settings("journal", settings, move |world, frame| {
        if frame.first {
            world.set_clear_color(rgb(52, 60, 66));
            if signs {
                givers = row_of_givers(world, &book, &host, who)?;
            }
        }
        if let Some(me) = givers.first().and_then(|g: &Giver| g.entity) {
            world.look_first_person((0., 1.9, 7.), 180., 4.);
            ui.world_signs(world, &host, who, &givers, me, frame.time, &Default::default(), false)?;
        }
        for e in host.take_events() {
            if let Some(told) = ui.on_event(&e.event, who, &book, frame.time) {
                println!("journal: {told}");
            }
        }
        for intent in ui.draw(frame, &book, &host, who, None) {
            host.apply_intent(who, intent);
        }
        if let Some(p) = host.player(who).filter(|_| listed) {
            let compass = Compass { host: &host, floor: None, givers: &[], feet, yaw: 180. };
            ui.lead_on(&book, &p.kit.quests, p.kit.quest_access(1), &compass, frame.time).map_err(bad)?;
            let area = egui::Rect::from_min_max(egui::pos2(24., 280.), egui::pos2(348., 640.));
            ui.draw_tracker(frame, &book, &p.kit.quests, p.kit.quest_access(1), &compass, Some(area));
        }
        Ok(())
    })
}
