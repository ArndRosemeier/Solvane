//! What the streamed land costs to make and whether it is still the same
//! land, without a GPU:
//! `cargo run --release -p solvane_game --example land_cost -- [<x> <z>]...`
//! (without places: a handful that between them hold every kind of land).
//! For each place Engine's `WorldStream::survey`: per kind of work how much
//! was made, the seconds on one thread, and a fingerprint. A change that
//! only makes the land faster leaves every fingerprint as it was. Takes
//! about a minute.
use engine::glam::Vec2;
use engine::prelude::*;
use solvane_game::land;
use solvane_game::towns::MapTowns;
use std::sync::Arc;

/// Populated tiles made at each place.
const TILES: usize = 3;
/// Between them every kind of land: roads and a town, a chalk district, wet
/// hollows, mesas, a dungeon's gorge, farmland, crags, a canopy, sea-cliffs.
const SITES: [(&str, [f32; 2]); 9] = [
    ("Oakhaven's edge", [-250.0, -2240.0]),
    ("the chalk of the Downs", [-950.0, 1250.0]),
    ("Duskhollow fen", [1300.0, 2150.0]),
    ("the Red Crags by Grom-Vash", [4000.0, -2500.0]),
    ("Gnollcrag's gorge", [480.0, -3016.0]),
    ("the Amber Riverlands", [2200.0, -400.0]),
    ("the Aurora Peaks", [2620.0, -7300.0]),
    ("Sylvaris", [6850.0, 760.0]),
    ("the cliffs at Siren's Arch", [-1531.0, 1807.0]),
];

fn main() -> EngineResult<()> {
    let a: Vec<f32> = std::env::args()
        .skip(1)
        .map(|v| v.parse().expect("coordinates: <x> <z> ..."))
        .collect();
    let data = solvane_game::game_root().join("../data");
    let area = land::game_area()?;
    let continent = Arc::new(land::game_continent(&data, area.clone(), 8.0)?);
    let towns = Arc::new(MapTowns::new(continent.clone()));
    let mut world = World::new();
    land::spawn_land(&mut world, &area, Some(&continent), Some(towns), true)?;
    let stream = world.stream().expect("the land's stream");
    let mut places: Vec<(String, Vec2)> = a
        .chunks_exact(2)
        .map(|p| (format!("{} {}", p[0], p[1]), Vec2::new(p[0], p[1])))
        .collect();
    if places.is_empty() {
        places = SITES
            .iter()
            .map(|(name, at)| (name.to_string(), Vec2::from(*at)))
            .collect();
    }
    let mut sums: Vec<(&str, f32, usize)> = vec![];
    for (name, at) in places {
        println!("{name}");
        for p in stream.survey(at, TILES)? {
            println!(
                "  {:<13}{:>7} in {:>6.2} s   {:016x}",
                p.kind, p.jobs, p.seconds, p.fingerprint
            );
            match sums.iter_mut().find(|s| s.0 == p.kind) {
                Some(s) => (s.1, s.2) = (s.1 + p.seconds, s.2 + p.jobs),
                None => sums.push((p.kind, p.seconds, p.jobs)),
            }
        }
    }
    println!("each, on one thread");
    for (kind, seconds, jobs) in sums {
        println!("  {kind:<13}{:>10.3} ms", seconds * 1000.0 / jobs as f32);
    }
    Ok(())
}
