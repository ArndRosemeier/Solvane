//! The half of `tools/own_cave.py` that knows the game: what a small cave is made of,
//! its shape and its people, as one line of JSON for a dungeon file and one for its camps.
//!
//! `own_cave land <id> ...`: as the generator makes them on the land, each on two lines;
//! `own_cave file <id> ...`: as the game reads them from their own files, to compare.
use solvane_areas::dungeon::Warren;
use solvane_game::encounters::{CreatureLooks, EncountersFile};
use std::sync::Arc;

type Failure = Box<dyn std::error::Error>;

fn main() -> Result<(), Failure> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((from, ids)) = args.split_first() else { return Err("own_cave land|file <id> ...".into()) };
    let data = solvane_base::repo::data();
    let caves: Vec<Arc<Warren>> = match from.as_str() {
        "land" => solvane_game::land::game_continent(data, solvane_game::land::game_area()?, 8.)?.dungeons.clone(),
        "file" => ids.iter().map(|id| Warren::load(&data.join("dungeons"), id).map(Arc::new)).collect::<Result<_, _>>().map_err(|e| e.to_string())?,
        other => return Err(format!("{other}: land or file?").into()),
    };
    let book = EncountersFile::load(&data.join("encounters.json")).map_err(|e| e.to_string())?;
    let looks = CreatureLooks::load(&data.join("looks/creatures.json")).map_err(|e| e.to_string())?;
    for id in ids {
        let w = caves.iter().find(|w| w.id() == id).ok_or_else(|| format!("no cave {id}"))?;
        if w.rolled() != (from == "land") {
            return Err(format!("{id} is not one the generator makes").into());
        }
        let camps = book.dungeon_camps(w, solvane_rules::test_rules(), &looks).map_err(|e| e.to_string())?;
        println!("{}\n{}", w.written().map_err(|e| e.to_string())?, serde_json::to_string(&camps)?);
    }
    Ok(())
}
