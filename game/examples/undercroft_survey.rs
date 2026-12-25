//! Offline survey behind docs/dungeons/undercroft-quarry.md. No world edits.
//! `undercroft_survey town <place>`: open ground clear of streets, doors and
//! walls where a ladder may go down, and the neighbours underground.
//! `undercroft_survey land <x> <z> <half_m> <step_m>`: heights, roads and water.
use engine::settlement::{geom2::dist_point_poly_edge, solids::town_solids_on, town::dist_to_line};
use solvane_base::flat;
use solvane_game::{land, towns::MapTowns, townsfolk::town_posts};
use std::sync::Arc;

fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().collect();
    let num = |i: usize| a.get(i).and_then(|v| v.parse::<f32>().ok());
    let data = solvane_base::repo::data();
    let area = land::game_area().map_err(|e| e.to_string())?;
    let land = Arc::new(land::game_continent(data, area, 8.).map_err(|e| e.to_string())?);
    let near = |x: f32, z: f32, r: f32| {
        for w in &land.dungeons {
            let (lo, hi) = w.bounds();
            if x > lo[0] - r && x < hi[0] + r && z > lo[2] - r && z < hi[2] + r {
                println!("warren {} {lo:?} {hi:?}", w.id());
            }
        }
    };
    if a.get(1).is_some_and(|m| m == "land") {
        let (Some(x), Some(z), Some(half), Some(step)) = (num(2), num(3), num(4), num(5)) else {
            return Err("land <x> <z> <half_m> <step_m>".into());
        };
        near(x, z, half);
        let n = (half * 2. / step) as i32;
        for j in 0..=n {
            let pz = z - half + j as f32 * step;
            print!("{pz:7.0} ");
            for i in 0..=n {
                let px = x - half + i as f32 * step;
                let h = land.height(px, pz);
                let road = land.road_at(px, pz).is_some_and(|r| r.distance < r.width_m);
                let wet = land.water_level(px, pz).is_some_and(|l| l > h);
                print!(
                    "{h:5.0}{}",
                    if wet {
                        '~'
                    } else if road {
                        '#'
                    } else {
                        ' '
                    }
                );
            }
            println!();
        }
        return Ok(());
    }
    let place = a.get(2).cloned().unwrap_or("valenport".into());
    let rules = solvane_rules::Rules::load(data).map_err(|e| e.to_string())?;
    let book =
        solvane_rules::quests::QuestBook::load(data.join("world/veridia/quests.json"), &rules)
            .map_err(|e| e.to_string())?;
    let towns = MapTowns::new(land.clone());
    let town = towns.plan_of(&place).ok_or("no such town")?;
    let plan = &town.plan;
    let [cx, cz] = plan.centre;
    println!("centre {cx} {cz} market {:?}", plan.market);
    near(cx as f32, cz as f32, 500.);
    for s in &plan.streets {
        let ends = (s.pts.first(), s.pts.last());
        println!(
            "street w{:.1} closed {} {:?} n{}",
            s.width,
            s.closed,
            ends,
            s.pts.len()
        );
    }
    for b in &plan.buildings {
        println!(
            "building {} {:?} {:.0} {:.0} floor {:.1} terrain {:.1}",
            b.id,
            b.kind,
            b.cx,
            b.cz,
            b.floor_y,
            land.height(b.cx as f32, b.cz as f32)
        );
    }
    let posts = town_posts(plan, &book, &place, &land.map)?;
    for (k, p) in &posts {
        println!("post {k:?} {:?}", p.spot);
    }
    let solids = town_solids_on(plan, true, &|x, z| land.height(x as f32, z as f32) as f64);
    let mut spots = Vec::new();
    for i in -170..=170 {
        for j in -170..=170 {
            let (x, z) = (cx + i as f64 * 2., cz + j as f64 * 2.);
            let (fx, fz) = (x as f32, z as f32);
            let h = land.height(fx, fz);
            if land.water_level(fx, fz).is_some_and(|y| y >= h)
                || h < 1.
                || land.embassy_clearance(fx, fz, 4.)
            {
                continue;
            }
            let mut r = 12f64;
            for s in &plan.streets {
                let d = if s.closed {
                    dist_point_poly_edge(&s.pts, x, z)
                } else {
                    dist_to_line(&s.pts, x, z)
                };
                r = r.min(d - s.width * 0.5);
            }
            if let Some(road) = land.road_at(fx, fz) {
                r = r.min((road.distance - road.width_m * 0.5) as f64);
            }
            for (_, p) in &posts {
                r = r.min((p.spot[0] - x).hypot(p.spot[1] - z) - 1.);
            }
            for s in &solids {
                if r < 2. {
                    break;
                }
                let [sin, cos] = flat::toward(s.yaw_deg);
                let (dx, dz) = (x - s.center[0], z - s.center[2]);
                let g = ((dx * cos - dz * sin).abs() - s.half[0])
                    .max(0.)
                    .hypot(((dx * sin + dz * cos).abs() - s.half[2]).max(0.));
                r = r.min(g);
            }
            if r >= 2.5 {
                spots.push((r, x, z, h));
            }
        }
    }
    spots.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut kept: Vec<(f64, f64, f64, f32)> = Vec::new();
    for s in spots {
        if kept.iter().all(|k| (k.1 - s.1).hypot(k.2 - s.2) > 24.) {
            kept.push(s);
        }
    }
    for (r, x, z, h) in kept {
        println!("spot {x:.0} {z:.0} y {h:.2} clear {r:.1}");
    }
    Ok(())
}
