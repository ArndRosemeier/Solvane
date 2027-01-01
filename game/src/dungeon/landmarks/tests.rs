use super::*;
use crate::{
    dungeon::DungeonLooks,
    encounters::{CreatureLooks, EncountersFile},
};
use solvane_areas::{continent::Continent, world::WorldMap};
use solvane_base::flat;
use std::{collections::BTreeSet, sync::Arc};

fn sun() -> Warren {
    Warren::load(&solvane_base::repo::data().join("dungeons"), "hollow_sun").unwrap()
}

/// One goblin alone in the first room, the lamps a pair in the middle, and nobody sees the
/// paymaster before the door or the cut that leads to them.
#[test]
fn low_shift_begins_with_one_goblin_and_hides_the_payroll() {
    let data = solvane_base::repo::data();
    let w = Warren::load(&data.join("dungeons"), "low_shift").unwrap();
    connected(&w, 11, 1);
    let book = EncountersFile::load(&data.join("encounters.json")).unwrap();
    let models = CreatureLooks::load(&data.join("looks/creatures.json")).unwrap();
    let camps = book.dungeon_camps(&w, solvane_rules::test_rules(), &models).unwrap();
    let mut first = 0;
    for c in &camps {
        for (i, mob) in c.mobs.iter().enumerate() {
            let ([x, z], y) = c.home(i);
            let p = [x, y.unwrap() + 1., z];
            assert!(w.open(p) > 0.4 && (3..=5).contains(&mob.level), "{} {i}", c.id);
            first += usize::from(flat::dist(p, [9644.5, 106., -1041.]) < 14.);
            if mob.creature == "paymaster_dross" {
                for from in [[9690., 102.6, -1032.], [9708., 89.6, -996.], [9661., 96.6, -996.]] {
                    assert!(!w.clear_line(from, p), "seen from {from:?}");
                }
            }
        }
    }
    assert_eq!(first, 1);
}

#[test]
#[ignore = "slow: builds the Black Sun twice, near 100 ms"]
fn the_two_gates_lead_into_one_connected_network() {
    let w = Arc::new(sun());
    let pins = crate::attractions::hollow_map_places(std::slice::from_ref(&w));
    assert_eq!(pins.len(), 2);
    assert_ne!(pins[0].id, pins[1].id);
    assert_ne!(pins[0].at, pins[1].at);
    for m in w.mouths() {
        let [x, _, z] = m.at;
        assert!(w.entrance_lane(x, z) && w.hollow_exclusion(x, z));
    }
    connected(&w, 25, 2);
    let mut bad = w.file().clone();
    bad.entrances[1].tunnel = "black_sun".into();
    assert!(Warren::new(bad).is_err());
}

fn connected(w: &Warren, min_rooms: usize, mouths: usize) {
    let pieces = &w.file().pieces;
    // A way may end in the middle of a room, on a ledge of a tall one, or on
    // another way.
    let holds = |piece: &PieceKind, end: [f32; 3]| match piece {
        PieceKind::Chamber { at, size, .. } => {
            let rise = end[1] - at[1];
            let far = solvane_base::flat::dist(end, *at);
            // (A window high in a wall ends flush with it, not over the floor.)
            end == *at || ((-1.5..2. * size[1]).contains(&rise) && far <= size[0].max(size[2]) + 0.6)
        }
        PieceKind::Tunnel { points, .. } => points.windows(2).any(|ends| {
            let [a, b, p] = [ends[0], ends[1], end].map(Vec3::from_array);
            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
            a.lerp(b, t).distance(p) < 0.5
        }),
        _ => panic!("add a connectivity check for this kind of piece"),
    };
    let ways: Vec<_> = pieces
        .iter()
        .enumerate()
        .filter_map(|(i, p)| match &p.kind {
            PieceKind::Tunnel { points, daylight, .. } => {
                Some((i, points[0], *points.last().unwrap(), *daylight))
            }
            _ => None,
        })
        .collect();
    let rooms = pieces.len() - ways.len();
    assert!(rooms >= min_rooms);
    let mut links = Vec::new();
    for &(i, a, b, daylight) in &ways {
        // The outer end of a daylight way is under the sky.
        for end in if daylight { vec![b] } else { vec![a, b] } {
            let to: Vec<_> = (0..pieces.len())
                .filter(|j| *j != i && holds(&pieces[*j].kind, end))
                .collect();
            assert!(!to.is_empty(), "{} ends nowhere at {end:?}", pieces[i].id);
            links.extend(to.into_iter().map(|j| (i, j)));
        }
    }
    // A bay or a shaft with no way of its own opens onto the hall beside it.
    let room = |i: usize| match &pieces[i].kind {
        PieceKind::Chamber { at, .. } => Some(*at),
        _ => None,
    };
    let eye = |p: [f32; 3]| [p[0], p[1] + 2., p[2]];
    for i in 0..pieces.len() {
        let Some(at) = room(i).filter(|_| !links.iter().any(|l| l.1 == i)) else {
            continue;
        };
        let beside = |j: &usize| {
            *j != i
                && room(*j).is_some_and(|hall| {
                    holds(&pieces[*j].kind, at) || w.clear_line(eye(at), eye(hall))
                })
        };
        let hall = (0..pieces.len()).find(beside);
        links.push((i, hall.unwrap_or_else(|| panic!("{} is shut in", pieces[i].id))));
    }
    let gateways: Vec<_> = ways.iter().filter(|w| w.3).collect();
    assert_eq!(gateways.len(), mouths);
    assert!(gateways.windows(2).all(|pair| pair[0].2 != pair[1].2));
    // Bidirectional links, including a way out from every boss. Removing
    // either entrance leaves the whole network reachable from the other.
    for start in gateways {
        let mut seen = vec![start.0];
        let mut i = 0;
        while i < seen.len() {
            for &(a, b) in &links {
                for (u, v) in [(a, b), (b, a)] {
                    let mouth = ways.iter().any(|w| w.0 == v && w.3);
                    if seen[i] == u && !mouth && !seen.contains(&v) {
                        seen.push(v);
                    }
                }
            }
            i += 1;
        }
        let missed: Vec<_> = (0..pieces.len())
            .filter(|i| !seen.contains(i) && !ways.iter().any(|w| w.0 == *i && w.3))
            .map(|i| &pieces[i].id)
            .collect();
        assert!(missed.is_empty(), "no way to {missed:?}");
    }
}

#[test]
fn a_relic_and_a_champion_for_each_wing() {
    let w = sun();
    let rules = solvane_rules::test_rules();
    let def = rules
        .bestiary
        .dungeons
        .iter()
        .find(|d| d.id == w.id())
        .unwrap();
    assert_eq!(def.levels, [5, 25]);
    let book = EncountersFile::load(&solvane_base::repo::data().join("encounters.json")).unwrap();
    let models = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
    let camps = book.dungeon_camps(&w, rules, &models).unwrap();
    let mut champions = BTreeSet::new();
    assert_eq!(w.file().wings.len(), def.wings.len());
    for (wing, range) in w.file().wings.iter().zip(&def.wings) {
        assert_eq!((&wing.name, wing.levels), (&range.name, range.levels));
    }
    for camp in &camps {
        let p = [camp.at[0], camp.y.unwrap() + 1., camp.at[1]];
        let label = w.wing_label(p).unwrap();
        let wing = def
            .wings
            .iter()
            .find(|wing| label.starts_with(&wing.name))
            .unwrap();
        for mob in &camp.mobs {
            assert!(
                (wing.levels[0]..=wing.levels[1]).contains(&mob.level),
                "{}",
                camp.name
            );
            if let Ok(boss) = rules.boss(&mob.creature) {
                assert_eq!(boss.dungeon.as_deref(), Some(w.id()));
                let drop = rules
                    .loot
                    .seeded_items
                    .iter()
                    .find(|r| r.source == boss.id)
                    .unwrap();
                rules
                    .loot(&solvane_rules::LootSource::Seeded { id: &drop.id }, 16)
                    .and_then(|d| d.one())
                    .unwrap();
                champions.insert(label);
            }
        }
    }
    assert_eq!(champions.len(), 5);
}

fn check_drops(id: &str, level: u32) {
    let rules = solvane_rules::test_rules();
    let b = rules.boss(id).unwrap();
    let sheet = rules.boss_sheet(&b.id, "normal").unwrap();
    assert_eq!(sheet.level, level);
    let loot = rules
        .drop_context(&b.id, level, b.dungeon.is_some())
        .unwrap();
    assert!(!loot.seeded_pool.is_empty(), "{}", b.id);
    let names: BTreeSet<_> = loot
        .seeded_pool
        .iter()
        .map(|id| {
            let item = rules
                .loot(&solvane_rules::LootSource::Seeded { id }, 17)
                .and_then(|d| d.one())
                .unwrap();
            assert!(!item.stats.is_empty());
            item.name
        })
        .collect();
    for name in &b.relic_templates {
        assert!(names.iter().any(|s| s.starts_with(name.as_str())), "{name}");
    }
}

/// Follow the authored targets instead of keeping a second list of boss ids.
/// Check the same camp lookup and combat sheet used by the host.
#[test]
#[ignore = "slow: every dungeon of the game"]
fn relic_fights_have_one_live_home_each() {
    let quests: serde_json::Value =
        serde_json::from_slice(&std::fs::read(solvane_base::repo::data().join("quests.json")).unwrap()).unwrap();
    let targets: BTreeSet<_> = quests["relics"]["lines"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|line| line["steps"].as_array().unwrap())
        .filter(|s| matches!(s["kind"].as_str(), Some("kill" | "trial")))
        .map(|s| s["target"].as_str().unwrap())
        .collect();
    assert!(targets.len() >= 14);
    let book = EncountersFile::load(&solvane_base::repo::data().join("encounters.json")).unwrap();
    let mut models = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
    crate::humanoids::HumanoidSpec::load(solvane_base::repo::data())
        .unwrap()
        .register(&mut models);
    // Each dungeon on a thread of its own; the first to need the rules
    // loads them while the others are still carving.
    let found = super::super::each_warren(|w| {
        let rules = solvane_rules::test_rules();
        let camps = book.dungeon_camps(&w, rules, &models).unwrap();
        let mut found = vec![];
        for camp in &camps {
            for m in &camp.mobs {
                if !targets.contains(m.creature.as_str()) {
                    continue;
                }
                let b = rules.boss(&m.creature).unwrap();
                check_drops(&b.id, m.level);
                let p = [
                    camp.at[0] + m.at[0],
                    // Out of doors a camp gives no height: on a terrace, or
                    // on the land by the mouth.
                    camp.y.unwrap_or_else(|| match w.file().terraces.as_ref() {
                        Some(t) => t.height(camp.at[0], camp.at[1], t.foot_y),
                        None => w.file().site.yard.at[1],
                    }) + 1.,
                    camp.at[1] + m.at[1],
                ];
                if let Some(site) = &b.dungeon {
                    assert_eq!(site, w.id());
                    assert!(w.wing_label(p).is_some(), "{}", b.id);
                } else {
                    assert!(w.open(p) < 0.);
                    assert!(w.mouths().any(|e| flat::dist(e.at, p) < 90.));
                }
                found.push(b.id.clone());
            }
        }
        if !found.is_empty() {
            assert!(w.mouths().all(|m| m.id != w.file().place));
            // (A window over a cliff is open to the sky as well.)
            let open = w.file().pieces.iter().filter(|p| matches!(p.kind, PieceKind::Tunnel { daylight: true, .. }));
            connected(&w, 1, open.count());
        }
        found
    });
    let mut homes = BTreeSet::new();
    for id in found.iter().flatten() {
        assert!(homes.insert(id.as_str()), "duplicate {id}");
    }
    assert_eq!(homes, targets);
}

#[test]
#[ignore = "slow: full terrain, carving, camp clearance and all approaches"]
fn walk_authored_wings() {
    let only = crate::faults::Only::whole("DUNGEON");
    let c = crate::land::game_continent(solvane_base::repo::data(), crate::land::game_area().unwrap(), 8.).unwrap();
    // A small cave has no wings. One that somebody has reworked is walked all the same.
    let dressed = |w: &Warren| solvane_base::repo::data().join(format!("looks/dungeons/{}.json", w.id())).exists();
    for w in c
        .dungeons
        .iter()
        .filter(|w| w.is_walk_in() && !(w.file().wings.is_empty() && w.file().entrances.is_empty() && !dressed(w)))
        .filter(|w| only.wants(w.id()))
    {
        println!("surveying {}", w.id());
        walk(&c, w);
    }
}

fn walk(c: &solvane_areas::continent::Continent, w: &Warren) {
    let issues = w.problems(|x, z| c.height(x, z));
    assert!(issues.is_empty(), "{issues:?}");
    check_routes(w, Some(c));
}

/// Iterate on an interior without rebuilding the entire continent. The
/// full survey above additionally checks daylight, cover and surface grade.
#[test]
#[ignore = "slow: walks every metre of the dressed interior"]
fn hollow_sun_interior() {
    check_routes(&sun(), None);
}

#[test]
#[ignore = "slow: walks every metre of the dressed wreck"]
fn silver_sovereign_interior() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "wreck_of_the_silver_sovereign").unwrap();
    connected(&w, 13, 1);
    check_routes(&w, None);
}

#[test]
#[ignore = "slow: walks every metre of the dressed tower"]
fn sheared_spire_interior() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "the_sheared_spire").unwrap();
    connected(&w, 17, 1);
    check_routes(&w, None);
}

#[test]
#[ignore = "slow: walks every metre of the dressed burrows"]
fn redstingers_hollows_interior() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "redstingers_hollows").unwrap();
    connected(&w, 7, 1);
    check_routes(&w, None);
}

#[test]
#[ignore = "slow: walks every metre of the dressed grotto"]
fn caravan_pool_grotto_interior() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "caravan_pool_grotto").unwrap();
    connected(&w, 6, 1);
    check_routes(&w, None);
}

#[test]
#[ignore = "slow: walks every metre of the dressed lanes"]
fn sunken_vanes_crossing_interior() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "sunken_vanes_crossing").unwrap();
    connected(&w, 6, 1);
    check_routes(&w, None);
}

#[test]
#[ignore = "slow: walks every metre of the dressed sinkhole"]
fn the_drowning_sink_interior() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "the_drowning_sink").unwrap();
    connected(&w, 6, 1);
    check_routes(&w, None);
}

#[test]
#[ignore = "slow: walks every metre of the dressed crypt"]
fn pyre_field_catacombs_interior() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "pyre_field_catacombs").unwrap();
    connected(&w, 14, 1);
    check_routes(&w, None);
}

#[test]
#[ignore = "slow: walks every metre of the dressed barrow"]
fn star_circle_barrow_interior() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "star_circle_barrow").unwrap();
    connected(&w, 11, 1);
    check_routes(&w, None);
}

#[test]
#[ignore = "slow: walks every metre of the dressed dig"]
fn mirelles_flooded_dig_interior() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "mirelles_flooded_dig").unwrap();
    connected(&w, 11, 1);
    check_routes(&w, None);
}

#[test]
#[ignore = "slow: walks the dressed Underways and all six entrances"]
fn underways_dressing_clears_the_ladder_wells_and_dry_routes() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "underways").unwrap();
    check_routes(&w, None);
}

fn check_routes(w: &Warren, land: Option<&solvane_areas::continent::Continent>) {
    let height = |x, z| land.map_or_else(|| w.shape_height(x, z, 100.), |c| c.height(x, z));
    let look = DungeonLooks::for_warren(&solvane_base::repo::data().join("looks/dungeons"), w).unwrap();
    let plan = super::super::PreparedCave::prepare(w, &look, &height, &BTreeSet::new()).unwrap();
    let fixed = look
        .hoist
        .as_ref()
        .map(|_| {
            crate::dungeon::hoist::Shaft::new(w, &look)
                .unwrap()
                .survey_solids()
        })
        .unwrap_or_default();
    // The lip of a drop is a slab let into the rock.
    let lips = w.delve().into_iter().flat_map(|d| &d.drops).map(|d| {
        let [x, y, z] = d.slab.center;
        (engine::prelude::Place::new(x, y, z).with_yaw_deg(d.slab.yaw_deg), Vec3::from_array(d.slab.half))
    });
    let fixed: Vec<_> = fixed.into_iter().chain(lips).collect();
    let props = super::super::DungeonProps::load(&look, &solvane_base::repo::game().join("assets/props")).unwrap();
    let mut read = plan.bodies.clone();
    for (name, places) in &plan.stands {
        read.extend(crate::prop_bodies::solids(&props.bodies[name], places));
    }
    let laid = || plan.solids.iter().chain(&fixed).copied();
    let alone = Obstacles::new(laid());
    let obstacles = Obstacles::new(laid().chain(read.iter().filter_map(over_a_step)));
    for (name, places) in &plan.stands {
        for p in places.iter().map(|at| at.position) {
            assert!(!w.by_lava(p.x, p.y, p.z, 0.), "{name} stands in lava at {p}");
        }
    }
    let mut blocked = BTreeSet::new();
    let bars = |p: Vec3| {
        obstacles.near(p.x, p.z).find(|(_, inverse, half)| {
            let d = inverse.transform_point3(p).abs() - *half;
            d.x <= 0.38 && d.z <= 0.38 && d.y <= 0.85
        })
    };
    let mut solid_free = |id: &str, p: Vec3| {
        if let Some((position, _, half)) = bars(p) {
            let round = (1..160).map(|k| {
                let (r, a) = (0.2 * (1 + k / 16) as f32, k as f32 * std::f32::consts::TAU / 16.);
                p + Vec3::new(r * a.cos(), 0., r * a.sin())
            });
            let free = round.into_iter().find(|q| bars(*q).is_none());
            blocked.insert(format!("{id} at {p:?} blocked by {position:?}, {half:?} half, free at {free:?}"));
        }
    };
    let book = EncountersFile::load(&solvane_base::repo::data().join("encounters.json")).unwrap();
    for camp in &book.maps[w.id()].camps {
        for (i, mob) in camp.mobs.iter().enumerate() {
            // A patrol starts at the floor of its first point, as in the game.
            let ([x, z], near) = camp.home(i);
            let y = match (land, near.or(camp.y)) {
                (Some(c), Some(h)) => super::super::camp_floor(c, x, z, h).unwrap(),
                (None, Some(h)) => w.floor_below([x, h + 2., z], 8.).unwrap_or_else(|| panic!("no floor under {} at {x} {h} {z}", camp.id)),
                (_, None) => height(x, z),
            };
            assert!(!w.by_lava(x, y, z, 0.5), "{} stands in lava", camp.id);
            // The lid of a log boat lies on its boat.
            if mob.creature == "barrow_boat" {
                continue;
            }
            solid_free(&camp.id, Vec3::new(x, y + 1., z));
        }
        if let Some(patrol) = &camp.patrol {
            let path: Vec<_> = patrol
                .route
                .iter()
                .zip(patrol.floors.as_ref().unwrap())
                .map(|(q, y)| [camp.at[0] + q[0], *y, camp.at[1] + q[1]])
                .collect();
            walk_line((w, land), &camp.id, &path, &fixed, &mut solid_free);
        }
    }
    for entry in w.town_entries() {
        let base = Vec3::from_array(entry.landing());
        for i in 0..=entry.drop_m.ceil() as usize {
            solid_free(&entry.pin, base + Y * (i as f32 + 1.));
        }
    }
    for m in w.mouths().filter(|_| land.is_some()) {
        let mut y = m.at[1];
        for i in -3..=25 {
            let x = m.at[0] - m.axis[0] * i as f32;
            let z = m.at[2] - m.axis[1] * i as f32;
            // A mouth in a pit's sheer face lies under the bench from its sill on.
            let under = w.file().pit.is_some() && i <= 0 && height(x, z) - y > 2.;
            let h = if under { w.floor_below([x, y + 1.5, z], 3.).unwrap() } else { height(x, z) };
            // A bench is a road along the pit: one turns off before its edge.
            if w.file().pit.is_some() && i >= 9 && h < y - 0.7 {
                break;
            }
            assert!((h - y).abs() < 0.7, "{}: {i} {h} {y}", m.name);
            solid_free(&m.name, Vec3::new(x, h + 1., z));
            y = h;
        }
    }
    for piece in &w.file().pieces {
        let PieceKind::Tunnel { points, .. } = &piece.kind else {
            continue;
        };
        // A barred window over another room is for the eye: nobody walks through it.
        let window = w.delve().iter().flat_map(|d| &d.passages).any(|p| {
            matches!(p.kind, solvane_areas::dungeon::LinkKind::Grate) && piece.id == format!("link_{}", p.link_id)
        });
        if window {
            continue;
        }
        walk_line((w, None), &piece.id, points, &fixed, &mut solid_free);
    }
    // A table or a pillar may stand on the line through a room if one can
    // walk round it: then every free point of the line is still reached.
    if !blocked.is_empty() {
        // A place under a town or a house is entered by its ladders alone,
        // a realm by its ring.
        let ring = w.realm().map(|r| r.back.at);
        let ladder = || ring.unwrap_or_else(|| w.town_entries().iter().next().unwrap().landing());
        let reach = Reach::from(w, &obstacles, w.mouths().next().map_or_else(ladder, |m| m.at));
        let ways = w.file().pieces.iter().filter_map(|p| match &p.kind {
            PieceKind::Tunnel { points, .. } => Some((p.id.as_str(), points)),
            _ => None,
        });
        for (id, points) in ways {
            if reach.whole(points) {
                blocked.retain(|b| b.split(' ').next() != Some(id));
            }
        }
    }
    // Nor does a body read off a model shut anything off.
    blocked.extend(shut_off(w, &alone, &obstacles));
    assert!(blocked.is_empty(), "{blocked:#?}");
}

type Obstacle = (Vec3, engine::glam::Mat4, Vec3);

/// The fixtures of `w` that one no longer gets to from a neighbour once
/// `bodies` stand there too, and not the boxes laid by hand `alone`.
fn shut_off(w: &Warren, alone: &Obstacles, bodies: &Obstacles) -> Vec<String> {
    let mut left: Vec<_> = w.fittings.fixtures.iter().map(|f| (f.id.as_str(), f.at)).collect();
    let mut lost = vec![];
    while let Some((from, at)) = left.pop() {
        let before = Reach::from(w, alone, at);
        let (near, far): (Vec<_>, _) = left.into_iter().partition(|(_, p)| before.at(Vec3::from_array(*p)));
        left = far;
        let after = Reach::from(w, bodies, at);
        for (id, p) in near {
            if !after.at(Vec3::from_array(p)) {
                let bars = after.bars(&Reach::from(w, bodies, p));
                lost.push(format!("from {from} nobody gets to {id} at {p:.1?}, between them: {bars:.2?}"));
            }
        }
    }
    lost
}

/// What is solid, by squares of the floor.
struct Obstacles {
    all: Vec<Obstacle>,
    squares: std::collections::HashMap<[i32; 2], Vec<usize>>,
}

impl Obstacles {
    const SQUARE_M: f32 = 3.;
    /// A walker's own half width, as the checks below ask for it.
    const ROOM_M: f32 = 0.4;

    fn square(x: f32, z: f32) -> [i32; 2] {
        [x, z].map(|v| (v / Self::SQUARE_M).floor() as i32)
    }

    fn new(boxes: impl Iterator<Item = (engine::prelude::Place, Vec3)>) -> Self {
        let mut me = Self { all: vec![], squares: Default::default() };
        for (at, half) in boxes {
            let (m, p) = (at.to_matrix(), at.position);
            let far = m.x_axis.abs() * half.x + m.y_axis.abs() * half.y + m.z_axis.abs() * half.z + Self::ROOM_M;
            let [a, b] = [Self::square(p.x - far.x, p.z - far.z), Self::square(p.x + far.x, p.z + far.z)];
            for x in a[0]..=b[0] {
                for z in a[1]..=b[1] {
                    me.squares.entry([x, z]).or_default().push(me.all.len());
                }
            }
            me.all.push((p, m.inverse(), half));
        }
        me
    }

    fn near(&self, x: f32, z: f32) -> impl Iterator<Item = &Obstacle> {
        self.squares.get(&Self::square(x, z)).into_iter().flatten().map(|k| &self.all[*k])
    }
}

/// A body read off a model as the box the checks ask, without the quarter
/// metre at its top that a walker steps over.
fn over_a_step(s: &engine::solids::Solid) -> Option<(engine::prelude::Place, Vec3)> {
    use engine::solids::Solid;
    const STEP_M: f32 = 0.25;
    let (mut center, mut half, yaw_deg) = match *s {
        Solid::Post { foot, radius, height } => {
            (foot + Y * height * 0.5, Vec3::new(radius, height * 0.5, radius), 0.)
        }
        Solid::Box { center, half, yaw_deg } => (center, half, yaw_deg),
    };
    center.y -= STEP_M * 0.5;
    half.y -= STEP_M * 0.5;
    let at = engine::prelude::Place::new(center.x, center.y, center.z).with_yaw_deg(yaw_deg);
    (half.y > 0.).then_some((at, half))
}

/// Everywhere a walker gets to from a mouth, on a grid of half metres: over
/// the carved floor and low steps, round whatever is solid.
struct Reach<'a> {
    w: &'a Warren,
    obstacles: &'a Obstacles,
    floors: std::collections::HashMap<(i32, i32), Vec<f32>>,
}

impl<'a> Reach<'a> {
    const CELL_M: f32 = 0.5;
    /// What a walker steps onto without a jump.
    const STEP_M: f32 = 0.45;

    fn from(w: &'a Warren, obstacles: &'a Obstacles, at: [f32; 3]) -> Self {
        let mut me = Self { w, obstacles, floors: Default::default() };
        let cell = |v: f32| (v / Self::CELL_M).round() as i32;
        let mut queue = std::collections::VecDeque::from([(cell(at[0]), cell(at[2]), at[1])]);
        while let Some((i, j, y)) = queue.pop_front() {
            let near = me.floors.entry((i, j)).or_default();
            if near.iter().any(|f| (f - y).abs() < 0.8) {
                continue;
            }
            near.push(y);
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (i, j) = (i + di, j + dj);
                let known = me.floors.get(&(i, j));
                if known.is_some_and(|k| k.iter().any(|f| (f - y).abs() < 0.8)) {
                    continue;
                }
                let (x, z) = (i as f32 * Self::CELL_M, j as f32 * Self::CELL_M);
                if let Some(floor) = me.step(x, y, z) {
                    queue.push_back((i, j, floor));
                }
            }
        }
        me
    }

    /// The floor one stands on at `x`, `z` coming from the height `y`.
    fn step(&self, x: f32, y: f32, z: f32) -> Option<f32> {
        let from = [x, y + 0.9, z];
        let mut floor = self.w.floor_below(from, 1.7).into_iter().chain(self.w.stair_below(from, 1.7)).reduce(f32::max)?;
        let near = |half: Vec3, d: Vec3, margin: f32| d.x.abs() <= half.x + margin && d.z.abs() <= half.z + margin;
        for (at, inverse, half) in self.obstacles.near(x, z) {
            let top = at.y + half.y;
            let on = near(*half, inverse.transform_point3(Vec3::new(x, at.y, z)), 0.);
            if on && top > floor && top <= y + Self::STEP_M {
                floor = top;
            }
        }
        if (floor - y).abs() >= 0.72 || [1., 1.8].iter().any(|h| self.w.open([x, floor + h, z]) <= 0.3) {
            return None;
        }
        self.free(x, floor, z).then_some(floor)
    }

    /// Nothing solid between a walker's knees and head there.
    fn free(&self, x: f32, floor: f32, z: f32) -> bool {
        !self.obstacles.near(x, z).any(|(at, inverse, half)| {
            let d = inverse.transform_point3(Vec3::new(x, at.y, z)).abs() - *half;
            let (low, high) = (at.y - half.y, at.y + half.y);
            d.x <= 0.38 && d.z <= 0.38 && high > floor + Self::STEP_M && low < floor + 1.8
        })
    }

    /// What stands between this shut in piece of floor and `other`: the middle
    /// and half size of each solid with both sides beside it.
    fn bars(&self, other: &Self) -> Vec<(Vec3, Vec3)> {
        let mut found = vec![];
        for (&(i, j), floors) in &self.floors {
            let (x, z) = (i as f32 * Self::CELL_M, j as f32 * Self::CELL_M);
            for (at, _, half) in self.obstacles.near(x, z) {
                let both = floors.iter().any(|y| (at.y - y).abs() < 2.) && other.at(*at);
                if both && !found.contains(&(*at, *half)) {
                    found.push((*at, *half));
                }
            }
        }
        found.sort_by(|a, b| (a.0.x + a.0.z).total_cmp(&(b.0.x + b.0.z)));
        found.truncate(24);
        found
    }

    fn at(&self, p: Vec3) -> bool {
        let cell = |v: f32| (v / Self::CELL_M).round() as i32;
        (-2..=2).any(|i| {
            (-2..=2).any(|j| {
                let floors = self.floors.get(&(cell(p.x) + i, cell(p.z) + j));
                floors.is_some_and(|f| f.iter().any(|f| (f - p.y).abs() < 1.2))
            })
        })
    }

    /// Every point of the line that nothing stands on is reached.
    fn whole(&self, points: &[[f32; 3]]) -> bool {
        points.windows(2).all(|s| {
            let [a, b] = [s[0], s[1]].map(Vec3::from_array);
            let steps = a.distance(b).ceil().max(1.) as usize;
            (0..=steps).all(|k| {
                let p = a.lerp(b, k as f32 / steps as f32);
                // (Where there is no floor one swims: `walk_line` has seen to that.)
                let swum = self.w.floor_below((p + Y * 1.5).to_array(), 3.).is_none();
                let reached = swum || !self.free(p.x, p.y, p.z) || self.at(p);
                if !reached {
                    println!("nobody gets to {p:.1}");
                }
                reached
            })
        })
    }
}

/// `land`: for whoever may walk on outside, under the sky.
fn walk_line(
    (w, land): (&Warren, Option<&solvane_areas::continent::Continent>),
    id: &str,
    points: &[[f32; 3]],
    fixed: &[(engine::prelude::Place, Vec3)],
    solid_free: &mut impl FnMut(&str, Vec3),
) {
    let (mut last, mut swum) = (None::<f32>, false);
    for segment in points.windows(2) {
        let [a, b] = [segment[0], segment[1]].map(Vec3::from_array);
        let steps = a.distance(b).ceil() as usize;
        for k in 0..=steps {
            let p = a.lerp(b, k as f32 / steps as f32);
            let rock = w.floor_below((p + Y * 1.5).to_array(), 3.);
            let decks = fixed.iter().filter_map(|(pose, half)| {
                let local = pose.to_matrix().inverse().transform_point3(p);
                let top = pose.position.y + half.y;
                (local.x.abs() <= half.x && local.z.abs() <= half.z && (top - p.y).abs() <= 0.4)
                    .then_some(top)
            });
            let floor = rock
                .into_iter()
                .chain(decks)
                .chain(w.stair_below((p + Y * 1.5).to_array(), 3.).filter(|step| *step <= p.y + 0.4))
                .reduce(f32::max);
            // Out of the mouth the land carries them, with the sky for a roof.
            // So does the ground of an open pit, right up to the rooms that lie in it.
            let near = if floor.is_none() { 4. } else { 0.4 };
            let outside = land.map(|c| c.drawn_height(p.x, p.z)).filter(|g| (g - p.y).abs() < near);
            // One swims where a way opens into deep water: the surface is right over it, or was
            // before the rock's lip, until there is a floor again.
            let deep = || w.water_level(p.x, p.z).is_some_and(|l| l > p.y + 1. && l < p.y + 14. && w.clear_line(p.to_array(), [p.x, l, p.z]));
            swum = floor.or(outside).is_none() && w.open(p.to_array()) > 0. && (swum || deep());
            if swum {
                last = None;
                continue;
            }
            let floor = floor.or(outside).unwrap_or_else(|| panic!("{id} has no support at {p:?}"));
            if let Some(y) = last {
                assert!((floor - y).abs() < 0.72, "{} {p:?} {floor} {y}", id);
            }
            last = Some(floor);
            let feet = Vec3::new(p.x, floor, p.z);
            for h in [1., 2.55].into_iter().filter(|_| outside.is_none()) {
                assert!(w.open((feet + Y * h).to_array()) > 0.45, "{} {p:?}", id);
            }
            solid_free(id, feet + Y);
        }
    }
}

#[test]
fn the_high_walk_sees_the_clock_and_crosses_the_drain_on_solid_rock() {
    let w = sun();
    let (eye, _) = w.chamber_spot("high_walk", [0., 3.]).unwrap();
    let (hub, _) = w.chamber_spot("water_clock", [0., 0.]).unwrap();
    assert!(eye[1] - hub[1] > 16.);
    assert!(w.clear_line(
        [eye[0], eye[1] + 1.7, eye[2]],
        [hub[0], hub[1] + 18., hub[2]]
    ));
    // The dry watch passage crosses the cistern approach here. A cut
    // through the separating rock would turn the upper path into a pit.
    let floor = |y| w.floor_below([-430., y, -1278.], 4.).unwrap();
    assert!(floor(29.) - floor(10.) > 15.);
    assert!(w.open([-430., 19., -1278.]) < 0.);
    assert!(w.water_level(-427., -1326.).is_some());
}

#[test]
fn the_two_suns_share_an_axis_but_have_separate_floors() {
    let w = sun();
    let (a, _) = w.chamber_spot("false_dawn", [0., 0.]).unwrap();
    let (b, _) = w.chamber_spot("black_sun", [0., 0.]).unwrap();
    assert_eq!((a[0], a[2]), (b[0], b[2]));
    assert!(a[1] - b[1] > 50.);
    assert!(w.open([a[0], a[1] - 5., a[2]]) < 0.);
    for p in [a, b] {
        let y = w.floor_below([p[0], p[1] + 1.5, p[2]], 3.).unwrap();
        assert!((y - p[1]).abs() < 0.5);
    }
}

#[test]
#[ignore = "build and survey every casting and camp in the full forge"]
fn forge_interior() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "sunken_forge_of_bel_khaz").unwrap();
    check_routes(&w, None);
    for f in &w.fittings.fixtures {
        let [x, y, z] = f.at;
        let floor = w
            .floor_below([x, y + 1., z], 2.)
            .unwrap_or_else(|| panic!("no floor {}", f.id));
        assert!((y - floor).abs() < 0.45, "{}: {floor}", f.id);
        assert!(!w.by_lava(x, y, z, 0.5), "{} lies in lava", f.id);
    }
    lava_keeps_to_its_beds(&w);
}

/// Nobody has to wade: no passage leads through lava but over a bridge, one
/// can walk each bridge from bank to bank, and the melt burns beside it.
fn lava_keeps_to_its_beds(w: &Warren) {
    for piece in &w.file().pieces {
        let PieceKind::Tunnel { points, .. } = &piece.kind else {
            continue;
        };
        for pair in points.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(Vec3::from_array);
            for i in 0..=20 {
                let p = a.lerp(b, i as f32 / 20.);
                assert!(!w.by_lava(p.x, p.y, p.z, 0.4), "{} leads into lava at {p}", piece.id);
            }
        }
    }
    let mut bridges = 0;
    for lava in w.lava() {
        for bridge in &lava.run.bridges {
            let ([x, y, z], [dx, dz]) = lava.at(bridge.at_m);
            let far = lava.run.width_m * 0.5 + 1.8;
            let mut last = None;
            for i in -20..=20 {
                let c = far * i as f32 / 20.;
                let p = [x - dz * c, y + 1., z + dx * c];
                let floor = w.dry_floor_below(p, 3.).or_else(|| w.floor_below(p, 3.)).unwrap();
                assert!(w.lava_level([p[0], floor, p[2]]).is_none(), "{} burns on its bridge", lava.run.id);
                assert!(last.is_none_or(|l: f32| (l - floor).abs() < 0.45), "{}: a step at {c}", lava.run.id);
                last = Some(floor);
            }
            let ([x, y, z], _) = lava.at(bridge.at_m + bridge.width_m);
            assert!(w.lava_level([x, y - 0.5, z]).is_some(), "{} is cold beside its bridge", lava.run.id);
            bridges += 1;
        }
    }
    assert!(bridges > 0);
}

fn root_maw() -> Warren {
    Warren::load(&solvane_base::repo::data().join("dungeons"), "root_maw_abyss").unwrap()
}

#[test]
fn root_maw_three_routes_share_a_vault() {
    let w = root_maw();
    connected(&w, 18, 2);
    let at = |y| [8890., y, 1380.];
    for (wing, y) in [177., 165., 137.].into_iter().enumerate() {
        assert_eq!(w.wing_index(at(y + 1.)), Some(wing));
        assert!((w.floor_below(at(y + 1.5), 50.).unwrap() - y).abs() < 0.6);
    }
    assert!(!w.clear_line(at(178.), at(166.)));
    assert!(!w.clear_line(at(138.), at(166.)));
    assert!(w.clear_line(at(166.), [8904., 166., 1380.]));
}

#[test]
#[ignore = "slow: cross both walks with a physical character and check all dressed routes"]
fn root_maw_walks() {
    let w = root_maw();
    check_routes(&w, None);
    let mut stops = vec![];
    let span = &w.file().crossings[0];
    roots::crossing(span, &mut vec![], &mut vec![], &mut stops).unwrap();
    walk_span(span, stops);
}

fn walk_span(span: &solvane_areas::dungeon::Crossing, stops: Stops) {
    let mut world = World::new();
    for (pose, half) in stops {
        world.add_collider_box(pose, half).unwrap();
    }
    let from = Vec3::from_array(span.from);
    let forward = (Vec3::from_array(span.to) - from).normalize();
    let lower = (span.depth_m > 0.).then_some(span.depth_m);
    for depth in std::iter::once(0.).chain(lower) {
        let start = from + forward - Y * depth;
        let id = world.spawn_pivot(Place::new(start.x, start.y + 0.06, start.z));
        world.add_character(id, Character::default()).unwrap();
        for _ in 0..40 {
            world.tick_physics(1. / 60.);
        }
        let ticks = ((span.length() - 2.) * 60. / 4.) as usize;
        for _ in 0..ticks {
            world.walk(id, forward * 4.).unwrap();
            world.tick_physics(1. / 60.);
            let c = world.character(id).unwrap();
            assert!(
                c.grounded && (c.feet.y - start.y).abs() < 0.1,
                "{:?}",
                c.feet
            );
        }
        assert!((world.character(id).unwrap().feet - from).dot(forward) > span.length() - 5.);
    }
}

#[test]
#[ignore = "slow: builds and checks every forge casting"]
fn no_face_of_a_forge_casting_flickers() {
    let look =
        DungeonLooks::load(&solvane_base::repo::data().join("looks/dungeons"), "sunken_forge_of_bel_khaz").unwrap();
    let mut forms: BTreeSet<Form> = look.landmarks.iter().map(|s| s.form).collect();
    forms.extend([Form::Sunrise, Form::Watch, Form::Arcade]);
    for form in forms {
        let c = Casting::make(form).unwrap();
        let mut check = engine::zfight::ZFightCheck::new();
        for (n, m) in [
            ("stone", &c.stone),
            ("bronze", &c.bronze),
            ("enamel", &c.enamel),
            ("cloth", &c.cloth),
            ("lens", &c.lens),
            ("light", &c.light),
        ] {
            check.add(format!("{form:?} {n}"), m, Place::default());
        }
        check.run().assert_clean();
    }
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "sunken_forge_of_bel_khaz").unwrap();
    super::melt::no_face_flickers(&w);
}

#[test]
#[ignore = "slow: cross each dressed span and check both dry approaches"]
fn cinderwick_walks() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "cinderwick_under_vaults").unwrap();
    connected(&w, 19, 2);
    let book = EncountersFile::load(&solvane_base::repo::data().join("encounters.json")).unwrap();
    let mobs = || book.maps[w.id()].camps.iter().flat_map(|c| &c.mobs);
    let rules = solvane_rules::test_rules();
    let mut fights = 0;
    for boss in &rules.bestiary.bosses {
        if boss.dungeon.as_deref() == Some(w.id()) {
            let mut placed = mobs().filter(|m| m.creature == boss.id);
            check_drops(&boss.id, placed.next().expect("missing encounter").level);
            assert!(placed.next().is_none());
            fights += 1;
        }
    }
    assert_eq!(fights, 3);
    check_routes(&w, None);
    let at = |y| [-1250., y, 3508.];
    assert_eq!(w.wing_index(at(-30.)), Some(2));
    assert_eq!(w.wing_index(at(-53.)), Some(3));
    assert!(!w.clear_line(at(-30.), at(-52.)));
    for span in &w.file().crossings {
        let mut stops = vec![];
        dock::crossing(&w, span, &mut vec![], &mut vec![], &mut stops).unwrap();
        walk_span(span, stops);
    }
}

#[test]
#[ignore = "slow: builds the ziggurat and walks every route"]
fn fang_walks() {
    let w = Warren::load(&solvane_base::repo::data().join("dungeons"), "ziggurat_of_the_shattered_fang").unwrap();
    let issues = w.problems(|x, z| w.shape_height(x, z, 80.));
    assert!(issues.is_empty(), "{issues:?}");
    connected(&w, 10, 1);
    check_routes(&w, None);
}

/// The two dungeons of the Frozen Crown, on the land they stand in: their
/// plans hold, everything in them joins, and a walker passes every way.
fn crown_walk(id: &str, rooms: usize, mouths: usize) {
    let data = solvane_base::repo::data();
    let w = Warren::load(&data.join("dungeons"), id).unwrap();
    let c = Continent::new(WorldMap::load(&data, "veridia").unwrap(), None, 8.);
    let issues = w.problems(|x, z| w.shape_height(x, z, c.height(x, z)));
    assert!(issues.is_empty(), "{issues:?}");
    connected(&w, rooms, mouths);
    check_routes(&w, None);
}

#[test]
#[ignore = "slow: builds the continent and walks every way of the giants' hall"]
fn frost_thane_walks() {
    crown_walk("hall_of_the_frost_thane", 17, 3);
}

#[test]
#[ignore = "slow: builds the continent and walks every way of the dragons' roost"]
fn sky_roost_walks() {
    crown_walk("sky_roost_of_vaelryx", 12, 1);
}
