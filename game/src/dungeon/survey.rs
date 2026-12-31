//! A survey of every mini dungeon (delves and hollows): where levers,
//! altars, chests, torches, props and mobs stand against the carved rock,
//! and what the game says at each fixture from both sides. Writes a report
//! and a floor map per storey to `SURVEY_OUT` for a person to read.
use solvane_base::flat;
use super::DungeonLooks;
use crate::dungeon::delves::DelveRules;
use crate::encounters::CreatureLooks;
use crate::encounters::EncountersFile;
use crate::host::Host;
use solvane_areas::dungeon::{FixtureKind, PieceKind, Warren};
use solvane_rules::fight::{Pos, Space};
use solvane_rules::Rules;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::Arc;

struct WarrenSpace(Arc<Warren>);

impl Space for WarrenSpace {
    fn ground_y(&self, p: Pos) -> f32 {
        self.0
            .floor_below([p[0], p[1] + 1.5, p[2]], 4.0)
            .unwrap_or(p[1])
    }
    fn distance(&self, a: Pos, b: Pos) -> f32 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }
    fn sees(&self, a: Pos, b: Pos) -> bool {
        self.0
            .clear_line([a[0], a[1] + 1.5, a[2]], [b[0], b[1] + 1.5, b[2]])
    }
}

/// Horizontal distance from `p` to the nearest rock at height `p.y`.
fn wall_distance(w: &Warren, p: [f32; 3]) -> f32 {
    if w.open(p) <= 0.0 {
        return 0.0;
    }
    let mut best = 9.0f32;
    for k in 0..48 {
        let a = k as f32 / 48.0 * std::f32::consts::TAU;
        let (s, c) = a.sin_cos();
        let mut d = 0.1;
        while d < best {
            if w.open([p[0] + s * d, p[1], p[2] + c * d]) <= 0.0 {
                best = d;
                break;
            }
            d += 0.1;
        }
    }
    best
}

/// Height of `p` over the carved floor: at the point, and the lowest and
/// highest over a 0.8 m footprint (a positive minimum floats).
fn floor_gap(w: &Warren, p: [f32; 3]) -> String {
    let at = |dx: f32, dz: f32| w.floor_below([p[0] + dx, p[1] + 1.0, p[2] + dz], 6.0);
    let Some(f) = at(0.0, 0.0) else {
        return "IN ROCK".into();
    };
    let ring: Vec<f32> = [
        (0.4, 0.0),
        (-0.4, 0.0),
        (0.0, 0.4),
        (0.0, -0.4),
        (0.3, 0.3),
        (-0.3, -0.3),
        (0.3, -0.3),
        (-0.3, 0.3),
    ]
    .iter()
    .filter_map(|&(x, z)| at(x, z))
    .map(|g| p[1] - g)
    .collect();
    let lo = ring.iter().cloned().fold(p[1] - f, f32::min);
    let hi = ring.iter().cloned().fold(p[1] - f, f32::max);
    format!(
        "{:+.2} (footprint {lo:+.2}..{hi:+.2}){}",
        p[1] - f,
        if lo > 0.08 { " FLOATS" } else { "" }
    )
}

/// Distance from (x, z) to the nearest tunnel centre line.
fn route_offset(w: &Warren, x: f32, z: f32) -> f32 {
    let mut best = f32::MAX;
    for pc in &w.file().pieces {
        if let PieceKind::Tunnel { points, .. } = &pc.kind {
            for s in points.windows(2) {
                let (ax, az, bx, bz) = (s[0][0], s[0][2], s[1][0], s[1][2]);
                let (dx, dz) = (bx - ax, bz - az);
                let t = (((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz).max(1e-6))
                    .clamp(0.0, 1.0);
                best = best.min((x - ax - dx * t).hypot(z - az - dz * t));
            }
        }
    }
    best
}

/// One PGM per storey: 0.25 m cells, carved air light, rock dark.
fn floor_map(w: &Warren, y: f32, out: &PathBuf, name: &str) -> String {
    let (min, max) = w.bounds();
    let cell = 0.25;
    let nx = ((max[0] - min[0]) / cell) as usize + 1;
    let nz = ((max[2] - min[2]) / cell) as usize + 1;
    let mut px = Vec::with_capacity(nx * nz);
    for j in 0..nz {
        for i in 0..nx {
            let p = [min[0] + i as f32 * cell, y + 1.2, min[2] + j as f32 * cell];
            px.push(if w.open(p) > 0.0 { 200u8 } else { 40 });
        }
    }
    let mut bytes = format!("P5\n{nx} {nz}\n255\n").into_bytes();
    bytes.extend(px);
    std::fs::write(out.join(name), bytes).unwrap();
    format!(
        "{name} origin {:.2} {:.2} cell {cell} size {nx}x{nz}",
        min[0], min[2]
    )
}

#[test]
#[ignore = "slow: survey that writes a report for a person"]
fn survey_mini_dungeons() {
    let data = solvane_base::repo::data();
    let out = engine::env::path("SURVEY_OUT").unwrap_or_else(|| "/tmp/survey".into());
    std::fs::create_dir_all(&out).unwrap();
    let rules: &'static Rules = solvane_rules::test_rules();
    let looks = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
    let book = EncountersFile::load(&data.join("encounters.json")).unwrap();
    let mut warrens = Warren::delves_flat(&data.join("world/veridia/delves.json"), 55.0).unwrap();
    warrens.extend(Warren::hollows_flat(&data.join("world/veridia/hollows.json"), 55.0).unwrap());
    let mut r = String::new();
    let mut json = Vec::new();
    for w in warrens {
        let w = Arc::new(w);
        let id = w.id().to_owned();
        writeln!(r, "\n=== {id} ({}) ===", w.file().name).unwrap();
        let mut marks: Vec<serde_json::Value> = Vec::new();
        let mut floors: Vec<f32> = Vec::new();
        for pc in &w.file().pieces {
            if let PieceKind::Chamber { at, .. } = &pc.kind {
                let f = w
                    .floor_below([at[0], at[1] + 1.0, at[2]], 8.0)
                    .unwrap_or(at[1]);
                writeln!(r, "room {} centre {:?} floor {f:.2}", pc.id, at).unwrap();
                if !floors.iter().any(|g| (g - f).abs() < 1.5) {
                    floors.push(f);
                }
                marks.push(serde_json::json!({"kind":"room","id":pc.id,"at":[at[0],f,at[2]]}));
            }
        }
        // Fixtures and what the host says around them.
        if let Some(plan) = w.delve() {
            let mut host = Host::new(rules, WarrenSpace(w.clone()), &plan.name, vec![]);
            DelveRules::from_warrens(std::slice::from_ref(&w))
                .install(&mut host)
                .unwrap();
            let ada = host.join("Ada", plan.rooms[0].center, plan.yaw_deg);
            for fx in &plan.fixtures {
                let kind = match &fx.kind {
                    FixtureKind::Grate { .. } => "grate",
                    FixtureKind::KeySource { .. } => "key_source",
                    FixtureKind::ProgressDoor(_) => "progress_door",
                    FixtureKind::BarredReturn { .. } => "barred_return",
                    FixtureKind::Chest { .. } => "chest",
                    FixtureKind::Hidden { .. } => "hidden",
                    FixtureKind::Reliquary { .. } => "reliquary",
                };
                let hand = [fx.at[0], fx.at[1] + 1.2, fx.at[2]];
                writeln!(
                    r,
                    "fixture {kind} {} at {:?} yaw {:.0}: wall {:.2} m, route offset {:.2} m, floor gap {}",
                    fx.id,
                    fx.at,
                    fx.yaw_deg,
                    wall_distance(&w, hand),
                    route_offset(&w, fx.at[0], fx.at[2]),
                    floor_gap(&w, fx.at)
                )
                .unwrap();
                marks.push(serde_json::json!({"kind":kind,"id":fx.id,"at":fx.at,"yaw":fx.yaw_deg}));
                if let FixtureKind::BarredReturn { lever, .. } = &fx.kind {
                    writeln!(
                        r,
                        "  lever at {:?}: wall {:.2} m, route offset {:.2} m, floor gap {}",
                        lever,
                        wall_distance(&w, [lever[0], lever[1] + 1.2, lever[2]]),
                        route_offset(&w, lever[0], lever[2]),
                        floor_gap(&w, *lever)
                    )
                    .unwrap();
                    marks.push(serde_json::json!({"kind":"lever","id":fx.id,"at":lever}));
                }
                // What the prompt reads from 1.4 m on each side (along the yaw).
                let [s, c] = flat::toward(fx.yaw_deg);
                for (side, sign) in [("front(-)", -1.0f32), ("back(+)", 1.0)] {
                    let p = [
                        fx.at[0] + s * 1.4 * sign,
                        fx.at[1],
                        fx.at[2] + c * 1.4 * sign,
                    ];
                    let p = [
                        p[0],
                        w.floor_below([p[0], p[1] + 1.5, p[2]], 4.0).unwrap_or(p[1]),
                        p[2],
                    ];
                    host.put_player(ada, p, fx.yaw_deg);
                    writeln!(
                        r,
                        "  prompt {side}: near {:?} hint {:?}",
                        host.near_mechanism(ada),
                        host.mechanism_hint(ada)
                    )
                    .unwrap();
                }
            }
            for st in &plan.stairs {
                marks.push(
                    serde_json::json!({"kind":"stair","id":st.id,"at":st.bottom_at,"to":st.top_at}),
                );
            }
            for h in &plan.hazards {
                marks.push(
                    serde_json::json!({"kind":"hazard","id":h.id,"at":h.center,"r":h.radius_m}),
                );
            }
        }
        // Torches and braziers.
        let mut floating = 0;
        for spot in w.light_spots() {
            let wd = wall_distance(&w, spot.at);
            let kind = format!("{:?}", spot.kind).to_lowercase();
            if kind.contains("torch") && wd > 1.2 || wd == 0.0 {
                writeln!(r, "light {kind} at {:?}: wall {wd:.2} m FLOATING", spot.at).unwrap();
                floating += 1;
            }
            marks.push(serde_json::json!({"kind":kind,"at":spot.at}));
        }
        let torches = w
            .light_spots()
            .iter()
            .filter(|s| format!("{:?}", s.kind) == "Torch")
            .count();
        writeln!(r, "torches {torches}, floating {floating}").unwrap();
        // Dressing props.
        match DungeonLooks::for_warren(&data.join("looks/dungeons"), &w) {
            Ok(dl) => {
                for d in &dl.dressing.places {
                    let Some(c) = &d.chamber else {
                        continue; // outside, on the land
                    };
                    let ([x, cy, z], _) = w.chamber_spot(c, d.at).unwrap();
                    let y = w.floor_below([x, cy + 1.5, z], 3.0);
                    let off = route_offset(&w, x, z);
                    let note = match y {
                        None => " NO FLOOR".to_string(),
                        Some(y) => {
                            let wd = wall_distance(&w, [x, y + 0.5, z]);
                            if d.prop.starts_with("wall") && wd > 2.0 {
                                format!(" WALL PROP {wd:.2} m from rock")
                            } else if off < 1.2 {
                                format!(" ON ROUTE (offset {off:.2}, wall {wd:.2})")
                            } else {
                                String::new()
                            }
                        }
                    };
                    if !note.is_empty() {
                        writeln!(r, "prop {} at [{x:.1}, {z:.1}]{note}", d.prop).unwrap();
                    }
                    let wd = y.map(|y| wall_distance(&w, [x, y + 0.5, z])).unwrap_or(0.0);
                    marks.push(serde_json::json!({"kind":"prop","id":d.prop,"at":[x,y.unwrap_or(f32::NAN),z],"wall":wd}));
                }
            }
            Err(e) => writeln!(r, "dressing error: {e}").unwrap(),
        }
        // Mobs.
        match book.dungeon_camps(&w, rules, &looks) {
            Ok(camps) => {
                for camp in &camps {
                    let y = camp.y.unwrap_or(0.0);
                    for m in &camp.mobs {
                        let (x, z) = (camp.at[0] + m.at[0], camp.at[1] + m.at[1]);
                        let f = w.floor_below([x, y + 1.5, z], 6.0);
                        let wd = f.map(|f| wall_distance(&w, [x, f + 1.0, z]));
                        let bad = match (f, wd) {
                            (None, _) => " NO FLOOR".into(),
                            (Some(f), _) if (f - y).abs() > 1.5 => {
                                format!(" floor {f:.2} vs camp {y:.2}")
                            }
                            (_, Some(d)) if d < 0.5 => format!(" hugging rock ({d:.2} m)"),
                            _ => String::new(),
                        };
                        writeln!(
                            r,
                            "mob {} {} lv{} at [{x:.1},{z:.1}]{bad}",
                            camp.id, m.creature, m.level
                        )
                        .unwrap();
                        marks.push(serde_json::json!({"kind":"mob","id":m.creature,"at":[x,f.unwrap_or(y),z]}));
                    }
                    if let Some(p) = &camp.patrol {
                        writeln!(r, "  patrol route {:?}", p.route).unwrap();
                    }
                }
            }
            Err(e) => writeln!(r, "camps error: {e}").unwrap(),
        }
        let maps: Vec<_> = floors
            .iter()
            .enumerate()
            .map(|(k, f)| (f, floor_map(&w, *f, &out, &format!("{id}_{k}.pgm"))))
            .collect();
        for (f, m) in &maps {
            writeln!(r, "map floor {f:.2}: {m}").unwrap();
        }
        json.push(serde_json::json!({"id":id,"marks":marks,"maps":maps.iter().map(|(f,m)|serde_json::json!({"floor":f,"map":m})).collect::<Vec<_>>()}));
    }
    std::fs::write(out.join("report.txt"), &r).unwrap();
    std::fs::write(
        out.join("marks.json"),
        serde_json::to_vec_pretty(&json).unwrap(),
    )
    .unwrap();
}
