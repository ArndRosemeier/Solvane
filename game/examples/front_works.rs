//! Finds ground for the works of the war fronts (`works` in fronts.json):
//! pickets, lookouts, clashes, burnt trains and graves in the country round
//! each stretch and along the way to the next one.
//!
//! `cargo run --release -p solvane_game --example front_works`
//!
//! Works that stand where they belong (`LevelField::takes_work`) stay, and it
//! looks for ground for as many as are missing. It prints the list of each stretch
//! to paste into the file. Run it again when a stretch, a border, a road or a
//! place near it moves; empty a stretch's `works` to have them all found anew.

use solvane_areas::fronts::{Front, Work, WorkKind};
use solvane_areas::life::LifeData;
use solvane_areas::world::polyline_distance;
use solvane_base::flat;
use solvane_game::ambient::CritterLand;
use solvane_game::encounters::CreatureLooks;
use solvane_rules::Rules;
use std::sync::Arc;

/// Works lie this far from each other, and at least and at most this far
/// from a stretch's middle; to the next stretch they line the whole way,
/// this far to either side.
const APART_M: f32 = 120.0;
const NEAR_M: f32 = 185.0;
const ROUND_M: f32 = 430.0;
const WAY_M: f32 = 150.0;
/// In broken country, where the near ground holds too few, up to here.
const FAR_M: f32 = 620.0;
/// The most works of one stretch.
const MOST: usize = 14;

/// A work as the file has it.
fn line(w: &Work) -> String {
    let side = w.side.map_or(String::new(), |s| format!(r#""side": {s}, "#));
    let kind = format!("{:?}", w.kind).to_lowercase();
    format!(r#"{{"kind": "{kind}", {side}"at": {:?}, "yaw": {}}}"#, w.at, w.yaw)
}

fn main() -> Result<(), String> {
    let data = solvane_base::repo::data();
    let text = |e: &dyn std::fmt::Display| e.to_string();
    let rules = Rules::load(&data).map_err(|e| text(&e))?;
    let mut looks = CreatureLooks::load(&data.join("looks/creatures.json")).map_err(|e| text(&e))?;
    solvane_game::humanoids::HumanoidSpec::load(&data)?.register(&mut looks);
    // The game's own land: every hollow and delve has its mouth on it.
    let area = solvane_game::land::game_area().map_err(|e| text(&e))?;
    let continent = solvane_game::land::game_continent(&data, area.clone(), 8.0).map_err(|e| text(&e))?;
    let pockets = solvane_areas::pockets::PocketPlan::load(&data, "veridia", &continent).map_err(|e| text(&e))?;
    let continent = Arc::new(continent.with_pockets(Arc::new(pockets)));
    let land = CritterLand { area, continent: continent.clone() };
    let life = solvane_game::life_camps::camps(&data, &land, &rules, &looks)?;
    let c = &*continent;
    let fronts = Front::load_all(&data.join("world/veridia"), &c.map).map_err(|e| text(&e))?;

    // Level, dry and open: a work stands on it as on a table.
    let fits = |p: [f32; 2]| {
        let level = (0..12).all(|i| {
            let [x, z] = flat::Frame::new(p, i as f32 * 30.0).to_world([0.0, if i % 2 == 0 { 9.0 } else { 4.5 }]);
            c.slope(x, z) < 0.14 && c.height(x, z) > 2.5 && c.water_level(x, z).is_none()
        });
        let [x, z] = p;
        level
            && c.outside_patch(x, z) > 60.0
            && c.road_at(x, z).is_none_or(|r| r.distance > 55.0)
            && c.map.roads.iter().all(|r| polyline_distance(&r.line, p, false) > 55.0)
            && c.dungeons.iter().all(|d| !d.hollow_exclusion(x, z) && flat::dist(d.file.site.yard.at, p) > 120.0)
            && c.pockets.as_ref().is_none_or(|k| k.pockets.iter().all(|q| flat::dist(q.spec.at, p) > 90.0))
            && life.camps.iter().all(|k| k.site.is_none() || flat::dist(k.at, p) > 90.0)
            && life.pockets.iter().all(|k| flat::dist(k.at, p) > 60.0)
            && (c.map.places.iter()).all(|q| {
                let keep = if q.kind == "settlement" { 170.0 } else { 90.0 };
                flat::dist(q.at, p) > q.footprint_m.unwrap_or(0.0) + keep
            })
    };
    let newcomers_m = LifeData::load(&data, &c.map).map_err(|e| text(&e))?.starters.width_m();
    let stays = |f: &Front, p: [f32; 2]| life.field.takes_work(c, f, p, newcomers_m);
    let kept = |f: &Front| f.works.iter().filter(|w| stays(f, w.at)).copied().collect::<Vec<Work>>();
    let mut taken: Vec<[f32; 2]> = fronts.iter().flat_map(kept).map(|w| w.at).collect();
    for (n, f) in fronts.iter().enumerate() {
        let mid = f.centre();
        let mut open: Vec<(f32, [f32; 2])> = vec![];
        let reach = f.beside.iter().map(|&b| flat::dist(fronts[b].centre(), mid) * 0.5).fold(FAR_M, f32::max);
        let k = (reach / 15.0) as i32;
        for (ix, iz) in (-k..=k).flat_map(|x| (-k..=k).map(move |z| (x, z))) {
            let p = [mid[0] + ix as f32 * 15.0, mid[1] + iz as f32 * 15.0];
            let d = flat::dist(p, mid);
            let on_the_way = f.beside.iter().any(|&b| {
                let to = fronts[b].centre();
                d < flat::dist(p, to) && polyline_distance(&[mid, to], p, false) < WAY_M
            });
            let near_a_front = fronts.iter().any(|g| flat::dist(p, g.centre()) < NEAR_M);
            if near_a_front || !(d < FAR_M || on_the_way) || !stays(f, p) || !fits(p) {
                continue;
            }
            // The way to the next stretch first, then what is near.
            let far = if d < ROUND_M { 0.0 } else { FAR_M };
            open.push((if on_the_way { d * 0.45 } else { d + far }, p));
        }
        open.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut works: Vec<String> = kept(f).iter().map(line).collect();
        for (_, p) in open {
            if works.len() == MOST || taken.iter().any(|t| flat::dist(*t, p) < APART_M) {
                continue;
            }
            use WorkKind::*;
            let kind = [Clash, Picket, Wreck, Watch, Clash, Picket, Graves][(works.len() + n) % 7];
            taken.push(p);
            // The enemy of a picket is the nearest camp of the other side.
            let near = usize::from(flat::dist(p, f.at[1]) < flat::dist(p, f.at[0]));
            let (side, yaw) = match kind {
                Picket | Watch => (Some(near), flat::yaw_to(p, f.at[1 - near])),
                Clash | Graves => (None, flat::yaw_to(f.at[0], f.at[1])),
                Wreck => (None, (p[0] * 7.0).rem_euclid(360.0)),
            };
            works.push(line(&Work { kind, at: p, yaw: yaw.round(), side }));
        }
        println!("\"{}\": [\n  {}\n]", f.id, works.join(",\n  "));
    }
    Ok(())
}
