//! Offline survey for docs/dungeons/underways-survey.md. No world edits.
use engine::settlement::{
    geom2::{dist_point_poly_edge, dist_sq_point_seg, point_in_poly},
    interior::{plan_interior, InteriorUse},
    solids::{town_solids_on, SolidBox},
    town::{dist_to_line, BuildingKind, TownPlan},
};
use serde_json::{json, Value};
use solvane_areas::{
    continent::Continent,
    dungeon::{Warren, WarrenFile},
};
use solvane_base::flat;
use solvane_game::{
    land,
    towns::{in_building, open_buildings, MapTowns},
    townsfolk::town_posts,
};
use std::sync::Arc;

type Point = [f32; 3];

// The distance to the horizontal footprint. Project a pitched rail onto its local z axis.
fn gap(s: &SolidBox, x: f64, z: f64) -> f64 {
    let (sin, cos) = s.yaw_deg.to_radians().sin_cos();
    let (dx, dz) = (x - s.center[0], z - s.center[2]);
    let (pitch, flat) = s.pitch_deg.to_radians().sin_cos();
    ((dx * cos - dz * sin).abs() - s.half[0]).max(0.).hypot(
        ((dx * sin + dz * cos).abs() - s.half[2] * flat.abs() - s.half[1] * pitch.abs()).max(0.),
    )
}

fn sites(land: &Continent, plan: &TownPlan, posts: &[[f64; 3]]) -> Result<(Point, Point), String> {
    let [cx, cz] = plan.centre;
    let solids = town_solids_on(plan, true, &|x, z| land.height(x as f32, z as f32) as f64);
    let margin = |x: f64, z: f64| {
        let (a, b) = (x as f32, z as f32);
        if land.embassy_clearance(a, b, 4.)
            || land
                .water_level(a, b)
                .is_some_and(|y| y >= land.height(a, b))
        {
            return 0.;
        }
        let mut r = (cx - x).hypot(cz - z) - 4.;
        for street in &plan.streets {
            let distance = if street.closed {
                dist_point_poly_edge(&street.pts, x, z)
            } else {
                dist_to_line(&street.pts, x, z)
            };
            r = r.min(distance - street.width * 0.5);
        }
        if let Some(road) = land.road_at(a, b) {
            r = r.min((road.distance - road.width_m * 0.5) as f64);
        }
        for &[px, pz, _] in posts {
            r = r.min((px - x).hypot(pz - z) - 1.);
        }
        r
    };
    // Maximise clear radius on a 1 m grid within the market paving.
    let mut market = ([0.; 3], 0.);
    for i in -20..=20 {
        for j in -20..=20 {
            let (x, z) = (cx + i as f64, cz + j as f64);
            if !point_in_poly(&plan.market, x, z) {
                continue;
            }
            let mut r = margin(x, z).min(dist_point_poly_edge(&plan.market, x, z));
            if r <= market.1 {
                continue;
            }
            for solid in &solids {
                r = r.min(gap(solid, x, z));
            }
            if r > market.1 {
                let (x, z) = (x as f32, z as f32);
                market = ([x, land.height(x, z), z], r);
            }
        }
    }
    println!("Market {:?} radius {:.2} m", market.0, market.1);
    let b = open_buildings(plan)
        .find(|b| b.kind == BuildingKind::Inn)
        .ok_or("no open inn")?;
    let inside = plan_interior(b, InteriorUse::Own);
    let st = &inside.storeys[0];
    let floor = b.floor_y + st.y;
    let near: Vec<_> = solids
        .iter()
        .filter(|s| {
            gap(s, b.cx, b.cz) < 10.
                && s.center[1] + s.half[1] > floor + 0.001
                && s.center[1] - s.half[1] < floor + 2.4
        })
        .collect();
    // Quarter-metre grid in the inn frame, leaving room along the service routes.
    let mut inn = ([0.; 3], 0., [0.; 2]);
    for i in -20..=20 {
        for j in -20..=20 {
            let (u, v) = (i as f64 * 0.25, j as f64 * 0.25);
            if !(st.a0..st.a1).contains(&u) || !(st.b0..st.b1).contains(&v) {
                continue;
            }
            let at = in_building(b, u, st.y, v);
            let (x, z) = (at.x as f64, at.z as f64);
            let mut r = margin(x, z);
            for s in &near {
                r = r.min(gap(s, x, z));
            }
            let [door, front] = st.entry;
            r = r.min(dist_sq_point_seg(u, v, door, front, door, 0.).sqrt() - 0.55);
            for spot in inside.spots.iter().filter(|s| s.storey == 0) {
                r = r.min((u - spot.a).hypot(v - spot.b) - 0.45);
            }
            for route in inside.routes.iter().filter(|r| r.storey == 0) {
                for w in route.points.windows(2) {
                    let ([a, b], [c, d]) = (w[0], w[1]);
                    r = r.min(dist_sq_point_seg(u, v, a, b, c, d).sqrt() - 0.45);
                }
            }
            if r > inn.1 {
                inn = (at.to_array(), r, [u, v]);
            }
        }
    }
    let [x, y, z] = inn.0;
    println!(
        "Inn {} {:?} (local {:?}) radius {:.2} m terrain {:.2} m",
        b.id,
        inn.0,
        inn.2,
        inn.1,
        land.height(x, z)
    );
    if market.1 <= 0. || inn.1 <= 0. {
        return Err("no free site".into());
    }
    let mut obstruction = 0.;
    for s in &solids {
        if gap(s, x as f64, z as f64) == 0. && s.center[1] < y as f64 {
            obstruction += s.half[1] * 2.;
        }
    }
    println!("Inn solid thickness along centre line {obstruction:.2} m");
    if obstruction == 0. {
        return Err("Revisit decision. The floor is now open.".into());
    }
    Ok((market.0, inn.0))
}

fn probe(yard: Point, pieces: Value, entrances: Value) -> Result<WarrenFile, String> {
    serde_json::from_value(json!({
        "id":"survey", "place":"cinderwick", "name":"Survey", "seed":1,
        "site":{"gorge":{"from":[yard[0]-10.,yard[1],yard[2]],"to":yard,"width_m":[5,5],"wall_steep":2},
                "yard":{"at":yard,"radius_m":5,"wall_steep":2}},
        "pieces":pieces,"entrances":entrances
    })).map_err(|e|e.to_string())
}

// Keep the same direction, level approach, yard and order in both probes.
// Only the second entrance moves for the positive control.
fn entrances(land: &Continent, market: Point, inn: Point) -> Result<(), String> {
    let tunnel = |id: &str, [x, y, z]: Point| {
        json!({
            "id":id, "kind":"tunnel","daylight":true,
            "points":[[x+3.,y,z],[x+10.,y,z]],"width_m":4,"height_m":3
        })
    };
    let pair = |b| {
        probe(
            market,
            json!([tunnel("market", market), tunnel("inn", b)]),
            json!([{"name":"Market","tunnel":"market"},{"name":"Inn","tunnel":"inn"}]),
        )
    };
    let distance = flat::dist(market, inn);
    let control = [market[0], inn[1], market[2] + 128.];
    let w = Warren::new(pair(control)?).map_err(|e| e.to_string())?;
    let x = market[0] + 13.;
    let z = market[2];
    let h = land.height(x, z);
    println!(
        "Control lifts terrain 13 m east of market site by {:.2} m.",
        w.shape_height(x, z, h) - h
    );
    match Warren::new(pair(inn)?) {
        Err(e) if e.0.ends_with("invalid walk-in entrance inn") => {
            println!("NO-GO daylight mouths at {distance:.2} m ({e}). Control at 128 m passed.")
        }
        Err(e) => return Err(e.to_string()),
        Ok(_) => return Err("Revisit decision. The close entrance pair now validates.".into()),
    }
    Ok(())
}

fn section(land: &Continent, market: Point, inn: Point) -> Result<(), String> {
    // A tall, roofed void. A Warren Shaft would punch through to daylight.
    let [x, _, z] = market;
    let centre = [x - 10., -212., z - 30.];
    let w = Warren::new(probe(
        market,
        json!([
            {"id":"void","kind":"chamber","size":[68,200,16],"at":centre,"pillars":[]},
            {"id":"link","kind":"tunnel","width_m":4,"height_m":4,
              "points":[[x,-20.,z],[inn[0],-20.,inn[2]]]}
        ]),
        json!([]),
    )?)
    .map_err(|e| e.to_string())?;
    let (lo, hi) = w.bounds();
    println!("Carve bounds {lo:?} to {hi:?}");
    for other in &land.dungeons {
        let (a, b) = other.bounds();
        let gap = |k: usize| (lo[k] - b[k]).max(a[k] - hi[k]).max(0.);
        let d = gap(0).hypot(gap(2));
        if d <= 0. {
            return Err(format!("overlaps {}", other.id()));
        }
        if d < 650. {
            println!("{} bounds {:.1} m away", other.id(), d);
        }
    }
    let mut cover = f32::INFINITY;
    let mut coast = f32::INFINITY;
    for i in lo[0].floor() as i32..=hi[0].ceil() as i32 {
        for j in lo[2].floor() as i32..=hi[2].ceil() as i32 {
            let (x, z) = (i as f32, j as f32);
            cover = cover.min(land.height(x, z) - hi[1]);
            coast = coast.min(land.coast_distance(x, z));
            if land.embassy_clearance(x, z, 1.) {
                return Err(format!("gate circle or archive at {x},{z}"));
            }
        }
    }
    println!(
        "Minimum cover above padded bounds {cover:.2} m. Minimum coast distance {coast:.2} m."
    );
    if cover < 4. || coast <= 0. {
        return Err("insufficient cover or offshore".into());
    }
    // Check floor, headroom and water independently of both unbuilt surface connections.
    let dx = inn[0] - x;
    let dz = inn[2] - z;
    let length = dx.hypot(dz);
    let steps = (length * 2.).ceil() as i32;
    for i in 0..=steps {
        for offset in [-0.5, 0., 0.5] {
            let t = i as f32 / steps as f32;
            let x = x + dx * t + dz * offset / length;
            let z = z + dz * t - dx * offset / length;
            let eye = [x, -18., z];
            if w.floor_below(eye, 3.)
                .is_none_or(|y| (y + 20.).abs() > 0.25)
                || !w.clear_line([x, -19.7, z], [x, -17.6, z])
                || land.water_level(x, z).is_some_and(|y| y > -20.)
            {
                return Err(format!("blocked, broken or wet lane at {eye:?}"));
            }
        }
    }
    println!("Dry level bore beneath both sites. Descent and ascent still required.");
    // Sample both vertical target rectangles. Only the bare rock can obstruct them here.
    let upper = [centre[0] + 15., -24., centre[2]];
    let lower = [centre[0] - 48., -171., centre[2]];
    let distance = flat::dist([upper[0], upper[1]], [lower[0], lower[1]]);
    if distance < 150. {
        return Err("view too short".into());
    }
    for (a, b) in [(upper, lower), (lower, upper)] {
        for dy in [-2., 0., 2.] {
            for dz in [-1.5, 0., 1.5] {
                if !w.clear_line(a, [b[0], b[1] + dy, b[2] + dz]) {
                    return Err(format!("rock obscures view from {a:?} at {dy},{dz}"));
                }
            }
        }
    }
    println!("GO for geometry only. {upper:?} to {lower:?}, {distance:.1} m. Both 3 × 4 m targets clear.");
    println!("HOLD for floor cuts, traversal and a lit moving silhouette on GPU.");
    Ok(())
}

fn main() -> Result<(), String> {
    let data = solvane_game::game_root().join("../data");
    let rules = solvane_rules::Rules::load(data.clone()).map_err(|e| e.to_string())?;
    let book =
        solvane_rules::quests::QuestBook::load(data.join("world/veridia/quests.json"), &rules)
            .map_err(|e| e.to_string())?;
    let mut land = land::game_continent(&data, land::game_area().map_err(|e| e.to_string())?, 8.)
        .map_err(|e| e.to_string())?;
    // Reproduce the original sites before the inn floor was cut. Keep all
    // neighbouring warrens for the overlap check on the temporary bore.
    land.dungeons
        .retain(|w| w.id() != solvane_game::dungeon::underways::ID);
    let land = Arc::new(land);
    let towns = MapTowns::new(land.clone());
    let town = towns.plan_of("cinderwick").ok_or("no town")?;
    let posts = town_posts(&town.plan, &book, "cinderwick", &land.map)?
        .into_iter()
        .map(|(_, at)| at.spot)
        .collect::<Vec<_>>();
    let (market, inn) = sites(&land, &town.plan, &posts)?;
    entrances(&land, market, inn)?;
    section(&land, market, inn)
}
