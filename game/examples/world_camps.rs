//! The world's camps (W4) as the game plans them, listed, and written as
//! JSON with the level field for the world map's layers:
//!
//! `cargo run --release -p solvane_game --example world_camps -- target/world_camps.json`
//! `python tools/world_map.py veridia target/world_map/veridia.html --life target/world_camps.json`

use solvane_areas::dungeon::Warren;
use solvane_areas::world::WorldMap;
use solvane_areas::Area;
use solvane_game::ambient::CritterLand;
use solvane_game::encounters::CreatureLooks;
use solvane_rules::Rules;
use std::path::PathBuf;
use std::sync::Arc;

fn main() -> Result<(), String> {
    let out = std::env::args().nth(1);
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
    let rules = Rules::load(&data).map_err(|e| e.to_string())?;
    let mut looks =
        CreatureLooks::load(&data.join("looks/creatures.json")).map_err(|e| e.to_string())?;
    solvane_game::humanoids::HumanoidSpec::load(&data)?.register(&mut looks);
    let map = WorldMap::load(&data, "veridia").map_err(|e| e.to_string())?;
    let area =
        Arc::new(Area::load(&data.join("areas"), &map.maps[0].id).map_err(|e| e.to_string())?);
    // The land as the game makes it (its regions' landforms, 8 m cells, the
    // dungeons and the pockets), so the camp ids are the game's
    // (`SOLVANE_CAMP=<id>`).
    let base = solvane_game::land::continent(&data, "veridia", Some(area.clone()), 8.0)
        .map_err(|e| e.to_string())?
        .with_dungeons(
            Warren::load_all(&data.join("dungeons"))
                .map_err(|e| e.to_string())?
                .into_iter()
                .map(Arc::new)
                .collect(),
        );
    let pockets = Arc::new(
        solvane_areas::pockets::PocketPlan::load(&data, "veridia", &base)
            .map_err(|e| e.to_string())?,
    );
    let continent = Arc::new(base.with_pockets(pockets));
    let land = CritterLand {
        area,
        continent: continent.clone(),
    };
    let life = solvane_game::life_camps::camps(&data, &land, &rules, &looks)?;
    let (camps, field) = (&life.camps, &life.field);
    for c in camps {
        let mobs: Vec<String> = c
            .mobs
            .iter()
            .map(|m| format!("{} {}", m.creature, m.level))
            .collect();
        println!(
            "{:<34} at {:>6.0} {:>6.0}  {}",
            c.id,
            c.at[0],
            c.at[1],
            mobs.join(", ")
        );
    }
    println!(
        "{} camps, {} habitat pockets, {} clashes",
        camps.len(),
        life.pockets.len(),
        life.clashes.len()
    );
    // Veterans (veterans.json): the camps with a ring to roam, and the mobs
    // there that may come as one.
    let ringed: Vec<_> = (camps.iter())
        .filter(|c| !c.roam.is_empty() || c.patrol.is_some())
        .collect();
    let may = ringed
        .iter()
        .flat_map(|c| &c.mobs)
        .filter(|m| {
            rules
                .creature(&m.creature)
                .is_ok_and(|d| rules.has_veterans(&d.family, d.rank))
        })
        .count();
    let patrols = camps.iter().filter(|c| c.patrol.is_some()).count();
    let perched = camps.iter().filter(|c| !c.perches.is_empty()).count();
    println!(
        "veterans: {} of {} camps have a ring or are a patrol ({patrols} patrols, \
         {perched} on perches); \
         {may} mobs may be veterans, about {:.0} at a time",
        ringed.len(),
        camps.len(),
        may as f32 * rules.veterans.chance
    );
    let Some(out) = out else { return Ok(()) };
    let list: Vec<serde_json::Value> = camps
        .iter()
        .map(|c| {
            serde_json::json!({
                "id": c.id, "name": c.name, "at": c.at,
                "kind": if c.site.is_some() { "site" } else if c.patrol.is_some() { "patrol" } else { "pack" },
                "route": c.patrol.as_ref().map(|p| p.route.iter().map(|q| [c.at[0] + q[0], c.at[1] + q[1]]).collect::<Vec<_>>()),
                "mobs": c.mobs.iter().map(|m| format!("{} {}", m.creature, m.level)).collect::<Vec<_>>(),
            })
        })
        .collect();
    // The level field on a 100 m grid (-1 at sea).
    let b = continent.map.bounds;
    let step = 100.0;
    let rows: Vec<Vec<f32>> = (0..=((b[3] - b[1]) / step) as usize)
        .map(|j| {
            (0..=((b[2] - b[0]) / step) as usize)
                .map(|i| {
                    let p = [b[0] + i as f32 * step, b[1] + j as f32 * step];
                    if continent.map.on_land(p) {
                        (field.at(&continent, p) * 10.0).round() / 10.0
                    } else {
                        -1.0
                    }
                })
                .collect()
        })
        .collect();
    let pockets: Vec<serde_json::Value> = life
        .pockets
        .iter()
        .map(|p| serde_json::json!({ "id": p.id, "kind": p.kind, "at": p.at, "r": p.radius_m, "den": p.den }))
        .collect();
    let clashes: Vec<serde_json::Value> = life
        .clashes
        .iter()
        .map(|c| serde_json::json!({ "at": c.at, "camps": c.camps }))
        .collect();
    let doc = serde_json::json!({ "camps": list, "pockets": pockets, "clashes": clashes, "levels": { "step_m": step, "origin": [b[0], b[1]], "rows": rows } });
    std::fs::write(&out, serde_json::to_string(&doc).unwrap()).map_err(|e| e.to_string())?;
    println!("wrote {out}");
    Ok(())
}
