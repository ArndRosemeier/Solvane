//! The world's life (W4) without a GPU: the camps planned over the alpha
//! regions fit their region's creatures and the level field, keep away from
//! towns and from each other, and sleep while no player is near.

use solvane_areas::times::Sky;
use solvane_base::flat;
use solvane_game::ambient::CritterLand;
use solvane_game::camps;
use solvane_game::encounters::{Camp, CampSite, CreatureLooks};
use solvane_game::host::{Host, OpenGround};
use solvane_game::life_camps;
use std::sync::{Arc, OnceLock};

use solvane_rules::test_rules as rules;

fn looks() -> CreatureLooks {
    let mut looks = CreatureLooks::load(&solvane_base::repo::data().join("looks/creatures.json")).unwrap();
    // Humanoid mobs are registered as creature looks the way the game does.
    solvane_game::humanoids::HumanoidSpec::load(solvane_base::repo::data())
        .unwrap()
        .register(&mut looks);
    looks
}

/// The land as the game has it.
fn land() -> &'static CritterLand {
    &native().0
}

#[test]
#[ignore = "slow: needs the shared world life plan"]
fn the_worlds_camps_fit_their_region_and_its_levels() {
    let (land, life) = native();
    let (camps, field) = (&life.camps, &life.field);
    let map = &land.continent.map;
    assert!(
        camps.len() >= 80,
        "only {} camps over the alpha regions",
        camps.len()
    );
    for c in camps {
        // The city of Sylvaris climbs from level 5 at its roots to 39 at its
        // crown, floor by floor over the same few streets. Its camps are
        // written by hand and checked in sylvaris.rs, not by the land's level.
        if c.id.starts_with("syl_") {
            continue;
        }
        // The Palace of the Thirteenth Hour hangs some 80 m and more over
        // Cinderwick's low land. Its rooms rise from level 6 to 60, each with
        // the one level its own people have, whatever the land below is.
        if c.id.starts_with("th_") {
            let ground = land.continent.height(c.at[0], c.at[1]);
            assert!(c.y.is_some_and(|y| y > ground + 50.0), "{} is not up in the palace", c.id);
            for m in &c.mobs {
                let own = rules().creature(&m.creature).map(|d| d.levels);
                let own = own.unwrap_or_else(|_| [rules().boss(&m.creature).unwrap().level; 2]);
                assert!((own[0]..=own[1]).contains(&m.level), "{}: {} at level {}", c.id, m.creature, m.level);
            }
            continue;
        }
        let region = &map.regions[land.continent.region_index(c.at[0], c.at[1])];
        // The field blends across borders; a camp keeps to its region's band.
        let lvl = (field.at(&land.continent, c.at))
            .clamp(region.levels[0] as f32, region.levels[1] as f32);
        // Road guards are stronger than the land they walk through
        // (road_guards_keep_to_the_roads_of_their_owners).
        if c.beat.is_some() {
            continue;
        }
        for m in &c.mobs {
            // A start town's roamer: a boss stronger than its ring, out now and then.
            if c.window.is_some() {
                assert!(rules().boss(&m.creature).is_ok(), "{}", c.id);
                continue;
            }
            // A named rare (rares.json): a boss of the region, inside its band.
            if let Ok(b) = rules().boss(&m.creature) {
                assert_eq!(
                    b.zone.as_deref(),
                    Some(region.id.as_str()),
                    "{}",
                    m.creature
                );
                assert!(
                    (region.levels[0]..=region.levels[1]).contains(&b.level),
                    "{} at level {} outside {}'s band",
                    m.creature,
                    b.level,
                    region.id
                );
                continue;
            }
            let def = rules().creature(&m.creature).unwrap();
            assert!(
                def.r#where.contains(&region.id),
                "{}: {} does not live in {}",
                c.id,
                m.creature,
                region.id
            );
            let inside = m.level >= region.levels[0] && m.level <= region.levels[1];
            assert!(
                inside
                    || !(def.levels[0]..=def.levels[1])
                        .any(|l| l >= region.levels[0] && l <= region.levels[1]),
                "{}: {} at level {} outside {}'s band {:?}",
                c.id,
                m.creature,
                m.level,
                region.id,
                region.levels
            );
            // The adult at the eyrie is deliberately far above the
            // regional band. Pin its one home and exact bestiary level.
            if m.creature == "apex_griffin" {
                assert_eq!(c.id, "griffin_crags_0");
                assert_eq!(def.levels, [28, 28]);
                assert_eq!(m.level, 28);
                continue;
            }
            // Hand-placed life (map places, story pockets) keeps the
            // regions' own level near a start town's ring.
            let own = field
                .regions_at(&land.continent, c.at)
                .clamp(region.levels[0] as f32, region.levels[1] as f32);
            assert!(
                (m.level as f32 - lvl).abs() <= 2.5 || (m.level as f32 - own).abs() <= 2.5,
                "{}: {} at level {} where the land is level {lvl:.1}",
                c.id,
                m.creature,
                m.level
            );
        }
        // A start town's ring comes close to its own town on purpose
        // (starter_rings.json, checked in start_towns_have_dense_low_level_rings).
        for p in map.places.iter().filter(|p| p.kind == "settlement") {
            if c.starter && c.id.starts_with(&format!("{}_", p.id)) {
                continue;
            }
            // These three built sites form the settlement. Their residents
            // must stand at its exact centre and clear every other village.
            if matches!(
                (&c.site, p.id.as_str()),
                (Some(CampSite::Caravan { .. }), "nomad_caravan_oasis")
                    | (Some(CampSite::WatchCamp { .. }), "hanging_tree_crossroads")
                    | (Some(CampSite::SunkenVillage { .. }), "vanes_crossing")
            ) {
                assert_eq!(c.at, p.at, "{}", c.id);
                continue;
            }
            let d = flat::dist(p.at, c.at) - p.footprint_m.unwrap_or(0.0);
            assert!(d >= 120.0, "{} is {d:.0} m from the edge of {}", c.id, p.id);
        }
        assert!(c.sleeps, "{} sleeps while nobody is near", c.id);
    }
    let (starter_gap, tougher) = ring_gaps();
    let held = &plan().held;
    for (i, a) in camps.iter().enumerate() {
        for b in &camps[i + 1..] {
            let d = flat::dist(a.at, b.at);
            // A start town's ring packs its groups closer (starter_rings.json gap_m).
            // A roamer walks the whole ring, past everything in it, and road
            // guards (with who falls upon them) walk their road.
            if [a, b].iter().any(|c| c.window.is_some() || c.beat.is_some()) {
                continue;
            }
            // Those who hold one place in turn are never there together.
            let in_turn = |c: &Camp| held.iter().position(|p| p.who.iter().any(|h| h.camps.contains(&c.id)));
            if in_turn(a).is_some_and(|p| in_turn(b) == Some(p)) {
                continue;
            }
            // Nor are two that share a spot of a ring by day and by night.
            if !(0..24).any(|h| a.out(h as f32, 0.) && b.out(h as f32, 0.)) {
                continue;
            }
            // The camps of Sylvaris stand on its spires and spans, floor over
            // floor and some 50 m over the ground its start ring lies on. So do
            // the rooms of the palace in the air.
            if [a, b].iter().any(|c| c.id.starts_with("syl_") || c.id.starts_with("th_")) {
                continue;
            }
            let least = if a.starter || b.starter {
                starter_gap
            } else {
                40.0
            };
            assert!(d >= least, "{} and {} are only {d:.0} m apart", a.id, b.id);
            // Nor does a beginners' group stand beside a landmark's hard ones.
            let top = |c: &Camp| c.mobs.iter().map(|m| m.level).max().unwrap_or(0);
            for (s, o) in [(a, b), (b, a)] {
                if s.starter && !o.starter && o.id.contains("_at_") && top(o) >= top(s) + tougher.0 {
                    assert!(d >= tougher.1, "{} is only {d:.0} m from {}", s.id, o.id);
                }
            }
        }
    }
}

/// Least metres between two groups of a start town's ring.
fn ring_gaps() -> (f32, (u32, f32)) {
    let rings: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(solvane_base::repo::data().join("world/veridia/starter_rings.json")).unwrap(),
    )
    .unwrap();
    let gap = |v: &serde_json::Value| v["gap_m"].as_f64().unwrap() as f32 - 0.01;
    let tougher = &rings["tougher"];
    (gap(&rings), (tougher["levels"].as_u64().unwrap() as u32, gap(tougher)))
}

/// The world's plan, made once for all the tests here.
fn plan() -> &'static life_camps::WorldLife {
    &native().1
}

#[test]
#[ignore = "slow: needs the shared world life plan (~2.4 s to build); over the 100 ms fast-test limit"]
fn life_is_spread_like_life_not_like_a_grid() {
    use solvane_areas::places::spacing_spread;
    let land = land();
    let life = plan();
    let map = &land.continent.map;
    for (ri, r) in map.regions.iter().enumerate().filter(|(_, r)| r.alpha) {
        let at = |p: [f32; 2]| land.continent.region_index(p[0], p[1]) == ri;
        let groups: Vec<[f32; 2]> = life.camps.iter().map(|c| c.at).filter(|&p| at(p)).collect();
        let pockets: Vec<[f32; 2]> = life
            .pockets
            .iter()
            .map(|p| p.at)
            .filter(|&p| at(p))
            .collect();
        // Thrown at random the spread is about 0.52, a jittered grid about 0.2
        // and a true grid 0; territories (each kind keeps its distance) pull
        // it down a little.
        for (what, pts) in [("groups", &groups), ("pockets", &pockets)] {
            if pts.len() >= 8 {
                let s = spacing_spread(pts);
                assert!(
                    s >= 0.28,
                    "{}: {what} spaced too evenly (spread {s:.2})",
                    r.id
                );
            }
        }
    }
}

#[test]
#[ignore = "slow: 2504 ms here, over the 100 ms fast-test limit"]
fn habitat_pockets_keep_to_dry_open_land() {
    let land = land();
    let c = &land.continent;
    let life = plan();
    assert!(
        life.pockets.len() >= 300,
        "only {} pockets",
        life.pockets.len()
    );
    for p in &life.pockets {
        let [x, z] = p.at;
        assert!(c.map.on_land(p.at), "{} at sea", p.id);
        assert!(
            c.road_at(x, z)
                .is_none_or(|r| r.distance - r.width_m * 0.5 >= 8.0),
            "{} on a road",
            p.id
        );
        for pl in c.map.places.iter().filter(|pl| pl.kind == "settlement") {
            let d = (pl.at[0] - x).hypot(pl.at[1] - z) - pl.footprint_m.unwrap_or(0.0);
            assert!(d >= 60.0, "{} only {d:.0} m from {}", p.id, pl.id);
        }
    }
    // A story pocket is put together from parts that belong inside each other,
    // like the hide in the Bandit's Chine. No two different places overlap.
    let story = |id: &str| {
        let stories = &c.pockets.as_ref().unwrap().pockets;
        stories.iter().position(|p| id.strip_prefix(p.spec.id.as_str()).is_some_and(|part| part.starts_with('_')))
    };
    for (i, a) in life.pockets.iter().enumerate() {
        for b in &life.pockets[i + 1..] {
            if story(&a.id).is_some_and(|s| Some(s) == story(&b.id)) {
                continue;
            }
            let d = flat::dist(a.at, b.at);
            assert!(
                d >= a.radius_m.max(b.radius_m),
                "{} overlaps {}",
                a.id,
                b.id
            );
        }
    }
}

#[test]
#[ignore = "slow: needs the shared critter land (built with the world life plan); over the 100 ms fast-test limit"]
fn the_level_field_is_lowest_at_the_town_and_rises_outwards() {
    let land = land();
    let life = solvane_areas::life::LifeData::load(solvane_base::repo::data(), &land.continent.map).unwrap();
    let field = solvane_areas::life::LevelField::new(&land.continent.map, &life);
    let map = &land.continent.map;
    let rank = |s: Option<&str>| match s {
        Some("capital") => 4,
        Some("town") => 3,
        Some("village") => 2,
        _ => 1,
    };
    for (ri, r) in map.regions.iter().enumerate() {
        let Some(rl) = life.regions.get(&r.id) else {
            continue;
        };
        let town = match &rl.levels.town {
            Some(id) => map.places.iter().find(|p| &p.id == id),
            None => (map.places.iter())
                .filter(|p| p.kind == "settlement" && p.region == r.id)
                .max_by_key(|p| rank(p.size.as_deref())),
        };
        let Some(town) = town else { continue };
        let at_town = field.of_region(ri, town.at);
        assert!(
            (at_town - r.levels[0] as f32).abs() <= 1.0,
            "{}: level {at_town:.1} at {}, its band starts at {}",
            r.id,
            town.id,
            r.levels[0]
        );
        for v in r.outline.iter().flatten() {
            let l = field.of_region(ri, *v);
            assert!(
                l >= at_town,
                "{}: lower at its edge {v:?} ({l:.1}) than at the town",
                r.id
            );
            assert!(l <= r.levels[1] as f32, "{}: above its band at {v:?}", r.id);
        }
    }
}

fn sleepy_camp() -> Host {
    sleepy_camp_out(&[])
}

/// A sleepy pack that is out only at `active` times (empty: always).
fn sleepy_camp_out(active: &[&str]) -> Host {
    let mut c: Camp = serde_json::from_str(
        r#"{ "id": "pack", "name": "Pack", "at": [0.0, 0.0],
             "mobs": [ { "creature": "grey_timber_wolf", "level": 5 },
                       { "creature": "grey_timber_wolf", "level": 5, "at": [2.0, 1.0] } ] }"#,
    )
    .unwrap();
    c.sleeps = true;
    c.active = active.iter().map(|s| s.to_string()).collect();
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    camps::spawn(&mut h, vec![c], &looks(), |_, _| 0.0, |_, _, _| Ok(0.0)).unwrap();
    h
}

#[test]
fn a_camp_sleeps_until_a_player_comes_near_and_again_when_they_leave() {
    let mut h = sleepy_camp();
    assert!(h.camp_asleep(0));
    assert!(
        h.mobs().all(|m| m.gone() && h.dozing(m.unit)),
        "nobody near: put away"
    );
    let me = h.join("Ava", [500.0, 0.0, 0.0], 0.0);
    h.tick();
    assert!(h.camp_asleep(0), "500 m off it sleeps on");
    h.put_player(me, [150.0, 0.0, 0.0], 90.0);
    h.tick();
    assert!(!h.camp_asleep(0));
    assert!(
        h.mobs().all(|m| !m.gone() && m.dead_since.is_none()),
        "awake: all back"
    );
    // 250 m off: between waking and sleeping, it stays awake.
    h.put_player(me, [250.0, 0.0, 0.0], 90.0);
    h.tick();
    assert!(!h.camp_asleep(0));
    h.put_player(me, [400.0, 0.0, 0.0], 90.0);
    h.tick();
    assert!(h.camp_asleep(0), "nobody near any more: asleep");
    // A saved world never counts the dozing as dead.
    let save = h.world_save(
        solvane_rules::save::WorldSave::new("test", "test", 0),
        0.0,
        0,
        "test",
    );
    assert!(save.dead.is_empty());
}

#[test]
#[ignore = "slow: needs the shared world life plan"]
fn every_open_vent_lies_beside_the_ways_and_the_camps() {
    let c = &land().continent;
    let life = solvane_areas::life::LifeData::load(&solvane_base::repo::data(), &c.map).unwrap();
    let why: Vec<_> = life.regions.iter().flat_map(|(id, r)| solvane_areas::vents::ground_faults(id, r, c)).collect();
    assert!(why.is_empty(), "{why:#?}");
}

#[test]
fn a_night_haunt_stays_away_by_day_and_goes_home_at_dawn() {
    let mut h = sleepy_camp_out(&["night"]);
    h.set_hour(12.0);
    let me = h.join("Ava", [50.0, 0.0, 0.0], 0.0);
    h.tick();
    assert!(h.camp_asleep(0), "at noon a night pack never comes out");
    h.set_hour(23.0);
    h.tick();
    assert!(h.camp_asleep(0), "nobody appears 50 m in front of a player");
    h.put_player(me, [70.0, 0.0, 0.0], 0.0);
    h.tick();
    assert!(!h.camp_asleep(0), "at night it wakes for a player near");
    // Morning with the player close: it stays rather than vanish in view.
    h.set_hour(7.0);
    h.tick();
    assert!(!h.camp_asleep(0), "nobody sees it go: not yet");
    h.put_player(me, [200.0, 0.0, 0.0], 90.0);
    h.tick();
    assert!(
        h.camp_asleep(0),
        "out of its hours, gone once the player is off"
    );
}

#[test]
#[ignore = "slow: 1876 ms here, over the 100 ms fast-test limit"]
fn the_same_seed_plans_the_same_world() {
    let again = life_camps::camps(solvane_base::repo::data(), land(), rules(), &looks()).unwrap();
    let a: Vec<_> = plan().camps.iter().map(|c| (c.id.clone(), c.at)).collect();
    let b: Vec<_> = again.camps.iter().map(|c| (c.id.clone(), c.at)).collect();
    assert_eq!(a, b);
    assert_eq!(plan().pockets, again.pockets);
}

/// Road patrols walk their road out and back, groups of enemy factions
/// keep 300 m apart, and where enemy patrols' walks meet the plan marks a
/// clash. Two made-up factions on the roads of every alpha region.
#[test]
#[ignore = "slow: 1952 ms here, over the 100 ms fast-test limit"]
fn road_patrols_keep_to_the_road_and_enemies_clash_where_they_meet() {
    use solvane_areas::life::{plan_camps, rules as gap, LevelField, LifeData, LifeLine};
    let land = land();
    let continent = &land.continent;
    let mut life = LifeData::load(solvane_base::repo::data(), &continent.map).unwrap();
    let base = life.recipes["redjaw_prowl"].clone();
    let habitat = life.habitats["redjaw_prowl"].clone();
    // The two walk alone: what else lives by the roads would leave them no room to meet.
    for region in life.regions.values_mut() {
        region.life.clear();
        region.holders.clear();
    }
    for (id, faction) in [("test_wardens", "wardens"), ("test_raiders", "raiders")] {
        let mut r = base.clone();
        r.id = id.into();
        r.faction = Some(faction.into());
        let p = r.patrol.as_mut().unwrap();
        p.road = true;
        p.legs = [3, 4];
        p.leg_m = [90.0, 130.0];
        life.recipes.insert(id.into(), r);
        let mut h = habitat.clone();
        h.territory_m = 250.0;
        life.habitats.insert(id.into(), h);
        for region in life.regions.values_mut() {
            region.life.push(LifeLine {
                recipe: id.into(),
                per_km2: 1.0,
                active: None,
            });
        }
    }
    let field = LevelField::new(&continent.map, &life);
    let levels = |id: &str| rules().creature(id).ok().map(|c| c.levels);
    let enemies = |a: &str, b: &str| a != b;
    let keep = life_camps::story_keep_outs(solvane_base::repo::data(), "veridia").unwrap();
    let plan = plan_camps(continent, &life, &field, land, &levels, &enemies, &keep, life_camps::SEED).unwrap();
    let road: Vec<_> = plan
        .camps
        .iter()
        .filter(|c| c.recipe.starts_with("test_"))
        .collect();
    assert!(road.len() >= 4, "only {} road patrols", road.len());
    for c in &road {
        let (walk, _) = c.patrol.as_ref().unwrap();
        let far = walk.iter().map(|q| q[0].hypot(q[1])).fold(0.0, f32::max);
        assert!(far >= 40.0, "{} walks only {far:.0} m", c.id);
        // Out and back: it ends where it turned round from, by the start.
        assert!(walk.last().unwrap()[0].hypot(walk.last().unwrap()[1]) < 60.0);
        for q in walk {
            let p = [c.at[0] + q[0], c.at[1] + q[1]];
            let d = continent.road_at(p[0], p[1]).map(|r| r.distance);
            assert!(
                d.is_some_and(|d| d < 6.0),
                "{} leaves the road at {p:?} ({d:?})",
                c.id
            );
        }
    }
    for (i, a) in road.iter().enumerate() {
        for b in &road[i + 1..] {
            if a.faction != b.faction {
                let d = flat::dist(a.at, b.at);
                assert!(
                    d >= gap::FACTION_GAP_M,
                    "{} and {} (enemies) only {d:.0} m apart",
                    a.id,
                    b.id
                );
            }
        }
    }
    // Here every faction is every other's enemy, so a made-up patrol may
    // meet one of the world's own: count clashes with one of ours in them.
    let ours: Vec<&str> = road.iter().map(|c| c.id.as_str()).collect();
    let clashes = plan
        .clashes
        .iter()
        .filter(|cl| cl.camps.iter().any(|id| ours.contains(&id.as_str())));
    assert!(
        clashes.count() > 0,
        "enemy road patrols on the same roads never meet"
    );
}

/// Enemy patrols planned to clash are about one level: a close fight.
#[test]
#[ignore = "slow: needs the shared world life plan (~2.4 s to build); over the 100 ms fast-test limit"]
fn patrols_planned_to_clash_are_a_close_fight() {
    let life = plan();
    let camp = |id: &str| life.camps.iter().find(|c| c.id == id).unwrap();
    let mean = |c: &solvane_game::encounters::Camp| {
        c.mobs.iter().map(|m| m.level as f32).sum::<f32>() / c.mobs.len() as f32
    };
    for cl in &life.clashes {
        let (a, b) = (camp(&cl.camps[0]), camp(&cl.camps[1]));
        let gap = (mean(a) - mean(b)).abs();
        assert!(
            gap <= 1.5,
            "{} and {} are {gap:.1} levels apart",
            a.id,
            b.id
        );
    }
}

/// Enemy road patrols planned to clash set off towards each other: one
/// walking away would keep ahead of the other until it turned back.
#[test]
#[ignore = "slow: checks the coarse and native population plans"]
fn patrols_planned_to_clash_walk_towards_each_other() {
    check_clash_approaches(plan());
}

fn check_clash_approaches(life: &life_camps::WorldLife) {
    // Don't lose the encounter when the two starts are off the road.
    assert!(
        life.clashes.iter().any(|cl| {
            ["contested_pillar_0", "contested_pillar_1"]
                .iter()
                .all(|id| cl.camps.iter().any(|c| c == id))
        }),
        "the two rival patrols must meet at the Contested Pillar"
    );
    let camp = |id: &str| life.camps.iter().find(|c| c.id == id).unwrap();
    for cl in &life.clashes {
        let (a, b) = (camp(&cl.camps[0]), camp(&cl.camps[1]));
        for (me, them) in [(a, b), (b, a)] {
            let route = &me.patrol.as_ref().unwrap().route;
            let gap = |q: [f32; 2]| flat::dist([me.at[0] + q[0], me.at[1] + q[1]], them.at);
            let ahead = route.iter().find(|q| q[0].hypot(q[1]) > 20.0).unwrap();
            assert!(
                gap(*ahead) < gap([0.0, 0.0]),
                "{} walks away from {}",
                me.id,
                them.id
            );
        }
    }
}

/// The story pockets have their people (story_life.json): the always-there
/// groups stand by their pocket, with the hours it gives them.
#[test]
#[ignore = "slow: needs the shared world life plan (~2.4 s to build); over the 100 ms fast-test limit"]
fn story_pockets_have_their_people() {
    let life = plan();
    let keep = life_camps::story_keep_outs(solvane_base::repo::data(), "veridia").unwrap();
    for pocket in [
        "pale_rot_grove",
        "updraft_monoliths",
        "steaming_terraces",
        "crown_scar",
        "griffin_crags",
        "gnollcrag_felled_barricade",
    ] {
        let k = keep.iter().find(|k| k.id == pocket).unwrap();
        let here: Vec<_> = life
            .camps
            .iter()
            .filter(|c| c.id.starts_with(&format!("{pocket}_")))
            .collect();
        assert!(!here.is_empty(), "nobody at {pocket}");
        for c in here {
            let d = flat::dist(c.at, k.at);
            assert!(d < 60.0, "{} stands {d:.0} m from its pocket", c.id);
        }
    }
    let springs = life
        .camps
        .iter()
        .find(|c| c.id == "steaming_terraces_0")
        .unwrap();
    assert_eq!(springs.active, ["dawn", "dusk"]);
    // The Griffin Crags' eyrie holds the full-grown griffin at its own level.
    let eyrie = life.camps.iter().find(|c| c.id == "griffin_crags_0").unwrap();
    assert!(eyrie.mobs.iter().any(|m| m.creature == "apex_griffin" && m.level == 28));
}

/// The plan's rhythm target (spec, "rhythm"): running through the land a
/// player meets a new group about every 45 s off the road and every 90 s on
/// it. Walks along every road of the alpha regions and straight across
/// them at running pace, and counts new groups that come within sight.
#[test]
#[ignore = "slow: 166 ms here, over the 100 ms fast-test limit"]
fn life_comes_into_sight_often_enough() {
    let land = land();
    let c = &land.continent;
    let life = plan();
    let map = &c.map;
    const RUN_MPS: f32 = 6.0;
    const SIGHT_M: f32 = 150.0;
    let groups: Vec<[f32; 2]> = life.camps.iter().map(|k| k.at).collect();
    // Seconds between new groups along a list of points one second apart.
    let rhythm = |pts: &[[f32; 2]]| -> (f32, usize) {
        let mut seen = std::collections::BTreeSet::new();
        let mut new = 0usize;
        for p in pts {
            for (i, g) in groups.iter().enumerate() {
                if flat::dist(g, p) < SIGHT_M && seen.insert(i) {
                    new += 1;
                }
            }
        }
        (pts.len() as f32, new)
    };
    let alpha = |p: [f32; 2]| map.on_land(p) && map.regions[c.region_index(p[0], p[1])].alpha;
    // On the roads.
    let (mut secs, mut met) = (0.0, 0);
    for road in &c.roads {
        let mut pts = Vec::new();
        for w in road.line.windows(2) {
            let len = flat::dist(w[1], w[0]);
            let n = (len / RUN_MPS).ceil() as usize;
            for k in 0..n {
                let f = k as f32 / n as f32;
                let p = [
                    w[0][0] + (w[1][0] - w[0][0]) * f,
                    w[0][1] + (w[1][1] - w[0][1]) * f,
                ];
                if alpha(p) {
                    pts.push(p);
                }
            }
        }
        let (s, m) = rhythm(&pts);
        secs += s;
        met += m;
    }
    let on_road = secs / met.max(1) as f32;
    // Across the open land: straight runs of 2 km in many directions.
    let (mut secs, mut met) = (0.0, 0);
    let b = map.bounds;
    let mut k = 0u32;
    while secs < 20_000.0 && k < 4000 {
        k += 1;
        let h = |s: u32| ((s.wrapping_mul(2_654_435_761) >> 8) as f32) / 16_777_216.0;
        let start = [
            b[0] + (b[2] - b[0]) * h(k * 3),
            b[1] + (b[3] - b[1]) * h(k * 3 + 1),
        ];
        let a = h(k * 3 + 2) * std::f32::consts::TAU;
        let pts: Vec<[f32; 2]> = (0..(2000.0 / RUN_MPS) as usize)
            .map(|t| {
                let d = t as f32 * RUN_MPS;
                [start[0] + d * a.sin(), start[1] + d * a.cos()]
            })
            .take_while(|&p| alpha(p))
            .collect();
        if pts.len() < 60 {
            continue;
        }
        let (s, m) = rhythm(&pts);
        secs += s;
        met += m;
    }
    let off_road = secs / met.max(1) as f32;
    println!("a new group every {on_road:.0} s on the roads, {off_road:.0} s off them");
    assert!(
        on_road <= 90.0,
        "on the roads a new group only every {on_road:.0} s"
    );
    assert!(
        off_road <= 45.0,
        "off the roads a new group only every {off_road:.0} s"
    );
}

/// Every alpha region has its named ones: rares (rares.json), each in a
/// planned camp beside the mob it stands in for, or beasts at the end of a trail.
#[test]
#[ignore = "slow: 2430 ms here, over the 100 ms fast-test limit"]
fn every_alpha_region_has_its_named_rares() {
    let life = plan();
    let rares = life_camps::load_rares(solvane_base::repo::data(), "veridia").unwrap();
    let mut per_region = std::collections::BTreeMap::<&str, usize>::new();
    for r in &rares {
        *per_region.entry(r.region.as_str()).or_default() += 1;
        let c = life
            .camps
            .iter()
            .find(|c| c.mobs.iter().any(|m| m.creature == r.named))
            .unwrap_or_else(|| panic!("{} is in no camp", r.named));
        let [n, p] = c.named[0];
        assert_eq!(c.mobs[n].creature, r.named);
        assert_eq!(c.mobs[p].creature, r.stands_in_for);
        assert_eq!(c.mobs[n].at, c.mobs[p].at, "{} stands on its spot", r.named);
    }
    let alpha = solvane_areas::life::LifeData::load(solvane_base::repo::data(), &land().continent.map).unwrap();
    for (region, life) in &alpha.regions {
        let tracked = life.trails.iter().filter(|t| matches!(t.leads, solvane_areas::life::trails::Lead::Named(_))).count();
        if tracked > 0 {
            *per_region.entry(region.as_str()).or_default() += tracked;
        }
    }
    // The regions opened later (0.6) have life but no named ones yet.
    assert!(per_region.len() >= 13);
    for (region, n) in per_region {
        let least = if region == "cinderwick_the_brass_quays" { 6 } else { 2 };
        assert!(n >= least, "{region}: {n}");
        assert!(!alpha.regions[region].life.is_empty(), "{region}");
    }
}

/// A new character walks out of the gate onto its ring (Arnd, 2026-12-12,
/// Grom-Vash's gate opened into a walled gorge): most of the land just
/// outside the town is reached on foot from the roads out of it, and every
/// starter camp and its walk stand on that ground.
#[test]
#[ignore = "slow: needs the shared world life plan (~2.4 s to build); over the 100 ms fast-test limit"]
fn start_town_gates_open_onto_their_rings() {
    use solvane_areas::life::Reach;
    let land = land();
    let life = plan();
    let c = &land.continent;
    let rings: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(solvane_base::repo::data().join("world/veridia/starter_rings.json")).unwrap(),
    )
    .unwrap();
    let inner = rings["inner_m"].as_f64().unwrap() as f32;
    let first = rings["bands"][0]["to_m"].as_f64().unwrap() as f32;
    let last = rings["bands"].as_array().unwrap().last().unwrap()["to_m"]
        .as_f64()
        .unwrap() as f32;
    for town in rings["towns"].as_object().unwrap().keys() {
        let place = c.map.places.iter().find(|p| &p.id == town).unwrap();
        let from = place.footprint_m.unwrap_or(0.0) + inner;
        // The very cells the plan asked: 120 m past the last band, and two cells more.
        let reach = Reach::from_town(c, place, from + last + 120.0 + Reach::CELL_M * 2.0);
        // The first band: dry land within it, and how much of it is reached.
        let (mut land_n, mut reached) = (0u32, 0u32);
        for k in 0..2000 {
            let a = k as f32 * 2.399_963;
            let r = (from * from
                + (2.0 * from * first + first * first) * (k as f32 + 0.5) / 2000.0)
                .sqrt();
            let p = [place.at[0] + r * a.sin(), place.at[1] + r * a.cos()];
            let h = c.height(p[0], p[1]);
            if !c.map.on_land(p) || c.water_level(p[0], p[1]).is_some_and(|l| l > h) {
                continue;
            }
            land_n += 1;
            reached += reach.reached(p) as u32;
        }
        assert!(
            reached * 10 >= land_n * 7,
            "{town}: only {reached} of {land_n} points by the gate reached on foot"
        );
        for camp in life.camps.iter().filter(|k| {
            k.id.starts_with(&format!("{town}_start_"))
                || k.id.starts_with(&format!("{town}_roamer_"))
        }) {
            let walk = camp.patrol.iter().flat_map(|p| p.route.iter());
            for q in std::iter::once(&[0.0, 0.0]).chain(walk) {
                let at = [camp.at[0] + q[0], camp.at[1] + q[1]];
                assert!(
                    reach.reached(at),
                    "{}: at {at:?}, ground the gate does not reach",
                    camp.id
                );
            }
        }
    }
}

/// Every start town has a dense ring of low-level life right outside it
/// (Arnd, 2026-12-12: like EverQuest's starter areas): many groups, mostly
/// on the move, the lowest levels nearest the town, none inside the ring's
/// inner edge, and its groups at the ring's levels.
#[test]
#[ignore = "slow: needs the shared world life plan (~2.4 s to build); over the 100 ms fast-test limit"]
fn start_towns_have_dense_low_level_rings() {
    let land = land();
    let life = plan();
    let map = &land.continent.map;
    let rings: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(solvane_base::repo::data().join("world/veridia/starter_rings.json")).unwrap(),
    )
    .unwrap();
    let starts: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(solvane_base::repo::data().join("world/veridia/starts.json")).unwrap(),
    )
    .unwrap();
    let inner = rings["inner_m"].as_f64().unwrap() as f32;
    // The last band's reach past the ring's inner edge.
    let reach = rings["bands"].as_array().unwrap().last().unwrap()["to_m"]
        .as_f64()
        .unwrap() as f32;
    let top = rings["levels"][1].as_f64().unwrap() as u32;
    let mut towns: Vec<&str> = starts["peoples"]
        .as_object()
        .unwrap()
        .values()
        .map(|p| p["place"].as_str().unwrap())
        .collect();
    towns.sort();
    towns.dedup();
    for town in towns {
        let place = map.places.iter().find(|p| p.id == town).unwrap();
        let from = place.footprint_m.unwrap_or(0.0) + inner;
        let d = |p: [f32; 2]| flat::dist(p, place.at);
        let ring: Vec<&Camp> = life
            .camps
            .iter()
            .filter(|c| c.starter && c.id.starts_with(&format!("{town}_start_")))
            .collect();
        let mobs = ring.iter().map(|c| c.mobs.len()).sum::<usize>();
        let low = ring
            .iter()
            .flat_map(|c| &c.mobs)
            .filter(|m| m.level <= 2)
            .count();
        let moving = ring
            .iter()
            .filter(|c| c.patrol.is_some())
            .map(|c| c.mobs.len())
            .sum::<usize>();
        assert!(mobs >= 45, "{town}: only {mobs} mobs in its ring");
        assert!(
            low >= 15,
            "{town}: only {low} mobs of level 1-2 in its ring"
        );
        assert!(
            moving * 10 >= mobs * 7,
            "{town}: only {moving} of {mobs} on the move"
        );
        for c in &ring {
            let walk = c.patrol.iter().flat_map(|p| p.route.iter());
            for q in std::iter::once(&[0.0, 0.0]).chain(walk) {
                let at = [c.at[0] + q[0], c.at[1] + q[1]];
                assert!(
                    d(at) >= from - 1.0 && d(at) <= from + reach + 121.0,
                    "{}: walks at {:.0} m from {town} (ring {from:.0}..{:.0})",
                    c.id,
                    d(at),
                    from + reach
                );
            }
        }
        // Right outside the gate: many level 1 mobs alone, safe for a
        // new character (Arnd, 2026-12-12).
        let first = rings["bands"][0]["to_m"].as_f64().unwrap() as f32;
        let gate_singles = ring
            .iter()
            .filter(|c| d(c.at) < from + first && c.mobs.len() == 1 && c.mobs[0].level == 1)
            .count();
        assert!(
            gate_singles >= 25,
            "{town}: only {gate_singles} level 1 singles by the gate"
        );
        // Its roamers walk the ring, out only part of the time.
        let roamers: Vec<&Camp> = life
            .camps
            .iter()
            .filter(|c| c.id.starts_with(&format!("{town}_roamer_")))
            .collect();
        assert!(!roamers.is_empty(), "{town}: no roamer");
        for c in &roamers {
            let [every, out, _] = c.window.unwrap();
            assert!(out < every, "{}: out all the time", c.id);
            let route = &c.patrol.as_ref().unwrap().route;
            let length: f32 = route.windows(2).map(|w| flat::dist(w[0], w[1])).sum();
            assert!(length >= 400.0, "{}: a walk of only {length:.0} m", c.id);
            for q in route {
                let at = [c.at[0] + q[0], c.at[1] + q[1]];
                assert!(d(at) >= from - 1.0, "{}: walks into {town}", c.id);
            }
        }
        // Its own groups stay at the ring's levels.
        for c in &ring {
            for m in &c.mobs {
                assert!(
                    m.level <= top + 2,
                    "{}: {} level {} {:.0} m from {town}",
                    c.id,
                    m.creature,
                    m.level,
                    d(c.at)
                );
            }
        }
    }
}

/// The 8 m region recipes change which pockets are available. In particular
/// Redstinger cannot rely on finding an unused outcrop after the warthogs.
/// The game stops at its title when a story pocket's people have no room, as
/// beside a new dungeon's mouth: run this after adding or moving a dungeon.
#[test]
#[ignore = "slow: builds the native continent and its whole life plan"]
fn all_rare_hosts_survive_on_the_native_terrain() {
    let (land, _) = native();
    // The camps the game itself starts with, not the whole-world plan.
    let (life, _) =
        life_camps::fixed_camps(solvane_base::repo::data(), land, rules(), &looks()).unwrap();
    for rare in life_camps::load_rares(solvane_base::repo::data(), "veridia").unwrap() {
        let hosts = life.camps.iter().filter(|c| {
            c.named.iter().any(|&[n, p]| {
                c.mobs[n].creature == rare.named && c.mobs[p].creature == rare.stands_in_for
            })
        });
        assert_eq!(hosts.count(), 1, "{}", rare.named);
    }
}

#[test]
#[ignore = "slow: needs the shared world life plan"]
fn outdoor_homes_and_routes_keep_clear_of_hollow_entrances() {
    let terrain = &land().continent;
    let life = plan();
    assert!(terrain.dungeons.iter().any(|d| d.hollow().is_some()));
    assert!(life.camps.iter().any(|c| c.starter && c.window.is_some()));
    for d in &terrain.dungeons {
        for c in &life.camps {
            let at = c.at;
            let walk = c.patrol.iter().flat_map(|p| p.route.iter());
            // The turtle cannot leave its pond, and the Mill-Race opens beside
            // it: it lies on the far bank, well out of reach of who comes out.
            if c.id == "mill_pond_reeds_0" && d.id() == "the_mill_race" {
                assert!(c.patrol.is_none() && d.mouths().all(|m| flat::dist(m.at, at) > 30.0));
                continue;
            }
            for [dx, dz] in std::iter::once(&[0.0, 0.0]).chain(walk) {
                assert!(
                    !d.hollow_exclusion(at[0] + dx, at[1] + dz),
                    "{} occupies the approach to {}",
                    c.id,
                    d.id()
                );
            }
        }
    }
}

/// Two Redjaw scouts stood pressed against a hedgerow (Arnd, 2026-12-15):
/// their round ran across a field's edge. Patrol and roamer walks keep to
/// the gates and the open land, never through a wall or a hedge.
#[test]
#[ignore = "slow: builds the native continent and its whole life plan"]
fn patrols_never_walk_through_field_walls_or_hedgerows() {
    let (land, life) = native();
    let terrain = &land.continent;
    let mut legs = 0;
    for c in &life.camps {
        let Some(p) = &c.patrol else { continue };
        if p.floors.is_some() {
            continue;
        }
        let at = c.at;
        let walk: Vec<[f32; 2]> = p
            .route
            .iter()
            .map(|[dx, dz]| [at[0] + dx, at[1] + dz])
            .collect();
        for w in walk.windows(2) {
            legs += 1;
            assert!(
                !terrain.farm_bound_across(w[0], w[1], 0.6),
                "{}'s walk from {:?} to {:?} crosses a field's wall or hedge",
                c.id,
                w[0],
                w[1]
            );
        }
    }
    assert!(legs > 50, "only {legs} patrol legs planned");
}

/// The land and the world's life the way the game makes them: the 8 m
/// continent with its story pockets.
fn native() -> &'static (CritterLand, life_camps::WorldLife) {
    static N: OnceLock<(CritterLand, life_camps::WorldLife)> = OnceLock::new();
    N.get_or_init(|| {
        use solvane_game::land::{game_area, game_continent};
        let area = game_area().unwrap();
        let base = game_continent(solvane_base::repo::data(), area.clone(), 8.).unwrap();
        let story = solvane_areas::pockets::PocketPlan::load(solvane_base::repo::data(), "veridia", &base).unwrap();
        let continent = Arc::new(base.with_pockets(Arc::new(story)));
        let land = CritterLand { area, continent };
        let life = life_camps::camps(solvane_base::repo::data(), &land, rules(), &looks()).unwrap();
        (land, life)
    })
}

/// What the game itself plans when it starts, on the same land. [`native`] plans the packs of the
/// open land too, and whatever belongs to a camp (a trap, a store) then lies elsewhere.
fn in_the_game() -> &'static (life_camps::WorldLife, solvane_areas::life::LifeData) {
    static N: OnceLock<(life_camps::WorldLife, solvane_areas::life::LifeData)> = OnceLock::new();
    N.get_or_init(|| life_camps::fixed_camps(solvane_base::repo::data(), &native().0, rules(), &looks()).unwrap())
}

#[test]
#[ignore = "slow: builds island roads and the populated game continent at playing resolution"]
fn outer_isle_on_foot_from_the_first_ring_to_the_last_shift() {
    let (land, life) = native();
    let c = &land.continent;
    let (gap, _) = ring_gaps();
    let pin = |id: &str| c.map.places.iter().find(|p| p.id == id).unwrap().at;
    let town = pin("cinderwick");
    let distance = |p: [f32; 2], q: [f32; 2]| flat::dist(p, q);
    let island = c.map.landmass(town);
    let mut levels = std::collections::BTreeSet::new();
    let mut ids = std::collections::BTreeSet::new();
    for camp in life.camps.iter().filter(|a| c.map.landmass(a.at) == island) {
        assert!(ids.insert(&camp.id), "duplicate save key {}", camp.id);
        for m in &camp.mobs {
            levels.insert(m.level);
            if !matches!(
                m.creature.as_str(),
                "penny_steam" | "shift_clinker" | "slag_wing" | "slag_crust"
            ) {
                continue;
            }
            let [x, z] = [camp.at[0] + m.at[0], camp.at[1] + m.at[1]];
            let h = c.height(x, z);
            let slope = (c.height(x + 0.5, z) - c.height(x - 0.5, z))
                .hypot(c.height(x, z + 0.5) - c.height(x, z - 0.5));
            let rd = c.road_at(x, z).map_or(f32::INFINITY, |r| r.distance);
            assert!(
                slope < 0.65 && rd > 8. && c.water_level(x, z).is_none_or(|y| y < h),
                "{} on steep, wet or travelled ground at {x},{z}",
                m.creature
            );
            assert!(camp.id.contains("_at_"), "reused a legacy save key");
            assert!(distance([x, z], town) > 360.);
            for other in &life.camps {
                if other.id != camp.id && other.window.is_none() {
                    let d = distance(other.at, camp.at);
                    assert!(
                        d >= if other.starter { gap } else { 40. },
                        "{} and {} {d}m apart",
                        camp.id,
                        other.id
                    );
                }
            }
        }
    }
    assert!((1..=15).all(|level| levels.contains(&level)), "{levels:?}");
    for (id, mob) in [
        ("penny_springs", "penny_steam"),
        ("last_shift", "shift_clinker"),
        ("slag_tooth_roost", "slag_wing"),
    ] {
        assert!(
            life.camps.iter().any(|a| distance(a.at, pin(id)) < 85.
                && a.mobs.len() == 1
                && a.mobs[0].creature == mob
                && a.out(12., 0.)
                && a.out(0., 0.)),
            "no solo hunt by {id}"
        );
    }
    for id in [
        "contraband_cove",
        "penny_springs",
        "last_shift",
        "slag_tooth_roost",
    ] {
        assert!(c.route(town, pin(id)).is_some(), "no route to {id}");
    }
    check_island_roads(land, town);
}

#[test]
#[ignore = "slow: walks all new roads at native resolution"]
fn far_shores_have_dry_roads_there_and_back() {
    let (land, _) = native();
    let c = &land.continent;
    let wildlife = solvane_game::wildlife::Wildlife::load(
        solvane_base::repo::game(),
        land.area.clone(),
        c.clone(),
        0x3117_D11F,
    ).unwrap();
    for id in ["kraghold_way_spire", "sylvaris_way_spire", "verdant_way_spire"] {
        let start = c.map.places.iter().find(|p| p.id == id).unwrap().at;
        let mass = c.map.landmass(start).expect("a dry arrival");
        let near = ["wild_boar", "rabbits", "red_deer", "pheasants", "fox"].iter().any(|kind| {
            wildlife.find(kind, start.into(), 1500.).unwrap()
                .is_some_and(|p| c.map.landmass([p.x, p.y]) == Some(mass))
        });
        assert!(near, "no wildlife within walking distance of {id}");
        for p in &c.map.places {
            if p.at == start || c.map.landmass(p.at) != Some(mass) {
                continue;
            }
            assert!(c.route(start, p.at).is_some(), "{id} to {}", p.id);
            assert!(c.route(p.at, start).is_some(), "{} to {id}", p.id);
        }
        check_island_roads(land, start);
    }
}

/// A road stays dry and without a step. Where a brook runs over it there is a
/// ford: ankle deep and a few steps wide, which one walks through.
fn check_island_roads(land: &CritterLand, town: [f32; 2]) {
    const FORD_DEEP_M: f32 = 0.3;
    const FORD_WIDE_M: f32 = 20.0;
    let c = &land.continent;
    for road in c
        .map
        .roads
        .iter()
        .filter(|r| c.map.landmass(r.line[0]) == c.map.landmass(town))
    {
        let mut wet_m = 0.0;
        for seg in road.line.windows(2) {
            let n = flat::dist(seg[1], seg[0]).ceil() as usize;
            let step = flat::dist(seg[1], seg[0]) / n as f32;
            let mut last = c.height(seg[0][0], seg[0][1]);
            for i in 1..=n {
                let t = i as f32 / n as f32;
                let [x, z] = [0, 1].map(|j| seg[0][j] + t * (seg[1][j] - seg[0][j]));
                let h = c.height(x, z);
                assert!((h - last).abs() < 0.45, "{} breaks at {x},{z} ({last} -> {h})", road.id);
                let deep = c.water_level(x, z).map_or(-1.0, |water| water - h);
                wet_m = if deep >= 0.0 { wet_m + step } else { 0.0 };
                assert!(
                    deep < 0.0 || (c.ford_or_bridge_near(x, z) && deep <= FORD_DEEP_M && wet_m <= FORD_WIDE_M),
                    "{} is under water at {x},{z}: {deep} m deep, {wet_m} m so far",
                    road.id
                );
                last = h;
            }
        }
    }
}

#[test]
#[ignore = "slow: walks Goat-Crag Meadows on the populated game continent"]
fn goat_crag_has_three_solo_hunts_outside_the_hold() {
    use solvane_areas::life::{ground_ok, walk_ok, Reach};

    let (land, life) = native();
    let c = &land.continent;
    let hold = c.holds.iter().find(|h| c.map.places[h.town].id == "khaz_durn").unwrap();
    let town = &c.map.places[hold.town];
    let reach = Reach::from_town(c, town, 480.);
    for (id, creature) in [
        ("goat_crag_cart", "field_rat"),
        ("goat_crag_beacon", "timber_wolf_pup"),
        ("goat_crag_breakers", "goblin_scavenger"),
    ] {
        let p = c.pockets.as_ref().unwrap().find(id).unwrap();
        assert!(p.spec.discoverable && p.spec.lore.as_ref().unwrap().discovery_xp > 0.);
        assert!(reach.reached(p.anchor_xz()), "no path from the road to {id}");
        let camp_id = format!("{id}_0");
        let camp = life.camps.iter().find(|a| a.id == camp_id).unwrap();
        assert!(camp.out(0., 0.) && camp.out(12., 0.));
        assert_eq!(camp.mobs.len(), 1);
        let m = &camp.mobs[0];
        assert_eq!(m.creature, creature);
        assert!(m.level <= 4);
        let at = [camp.at[0] + m.at[0], camp.at[1] + m.at[1]];
        assert!(reach.reached(at) && walk_ok(c, at, None), "{creature} at {at:?}");
        assert!(flat::dist(at, p.spec.at) > p.spec.radius_m);
    }

    // The back of the great hall is beyond the town exclusion radius.
    let [x, _, z] = hold.point(0., 212.);
    assert!(!ground_ok(c, [x, z], None, 0.28));
    assert!(!walk_ok(c, [x, z], None));
}

#[test]
#[ignore = "slow: samples the populated Ember Terraces at the game's terrain resolution"]
fn solkara_solo_hunts_and_safe_return() {
    let (land, life) = native();
    let c = &land.continent;
    let pin = |id: &str| c.map.places.iter().find(|p| p.id == id).unwrap().at;
    let town = pin("solkara");
    for mob in ["terrace_robber", "restless_bones"] {
        let single = life.camps.iter().any(|a| {
            a.starter
                && a.id.starts_with("solkara_start_")
                && a.mobs.len() == 1
                && a.mobs[0].level == 1
                && a.mobs[0].creature == mob
                && a.out(12., 0.)
                && a.out(0., 0.)
        });
        assert!(single, "missing solo level-one {mob} outside Solkara");
    }
    for (place, mob) in [
        ("warm_spring_cliffs", "glasswing"),
        ("watch_camp_ember", "kiln_thief"),
        ("ash_gate", "dawnscale"),
    ] {
        let [x, z] = pin(place);
        assert!(c.route(town, [x, z]).is_some(), "no road to {place}");
        let solo = life.camps.iter().any(|a| {
            (a.at[0] - x).hypot(a.at[1] - z) < 85.
                && a.mobs.len() == 1
                && a.mobs[0].creature == mob
                && a.out(12., 0.)
                && a.out(0., 0.)
                && c.water_level(a.at[0], a.at[1])
                    .is_none_or(|y| y < c.height(a.at[0], a.at[1]))
        });
        assert!(solo, "no independent day and night pull for {mob} near {place}");
    }
    for id in ["solkara_landing", "solkara_way_spire"] {
        assert!(c.route(town, pin(id)).is_some(), "no return route to {id}");
    }
    check_island_roads(land, town);
}

#[test]
#[ignore = "slow: checks the populated game continent at playing resolution"]
fn far_shores_have_solo_hunts_and_safe_spire_approaches() {
    use solvane_areas::world::polyline_distance;
    let (land, life) = native();
    let c = &land.continent;
    let pin = |id: &str| c.map.places.iter().find(|p| p.id == id).unwrap().at;
    for (town, gate, site, foe, level) in [
        ("sylvaris", "sylvaris_way_spire", "glade_of_fallen_leaves", "glade_poacher", 3u32),
        ("kraghold", "kraghold_way_spire", "lost_lamp_bend", "lamp_wolf", 3),
        ("verdant_landing", "verdant_way_spire", "sloughing_ground", "moulting_basilisk", 12),
    ] {
        let arrival = [pin(gate), pin(town)];
        let [x, z] = pin(site);
        assert!(c.route(pin(town), [x, z]).is_some(), "{site}");
        let mut singles = 0;
        for camp in &life.camps {
            let at = |[dx, dz]: [f32; 2]| [camp.at[0] + dx, camp.at[1] + dz];
            for mob in &camp.mobs {
                let p = at(mob.at);
                assert!(polyline_distance(&arrival, p, false) > 40., "{} at {gate}", camp.id);
                // The hunts at the site; the land around may have more of them.
                if mob.creature == foe && (p[0] - x).hypot(p[1] - z) < 70. {
                    assert!(camp.patrol.is_none() && camp.mobs.len() == 1, "{} at {:?} is no hunt for one", camp.id, camp.at);
                    assert!(mob.level.abs_diff(level) <= 1);
                    assert!(camp.out(12., 0.) && camp.out(0., 0.));
                    assert!(c.water_level(p[0], p[1]).is_none_or(|h| h < c.height(p[0], p[1])));
                    singles += 1;
                }
            }
            if let Some(patrol) = &camp.patrol {
                let path: Vec<_> = patrol.route.iter().copied().map(at).collect();
                for i in 0..=20 {
                    let [a, b] = arrival;
                    let p = std::array::from_fn(|j| a[j] + (b[j] - a[j]) * i as f32 / 20.);
                    assert!(polyline_distance(&path, p, false) > 40., "{} crosses {gate}", camp.id);
                }
            }
        }
        assert!(singles >= 2, "{foe} needs independent pulls near {site}");
    }
}

#[test]
#[ignore = "slow: plans Veridia fixed special places vs full continent"]
fn fixed_camps_plan_all_special_places_and_skip_whole_continent_overland() {
    let full = plan();
    let (fixed, life_data) = life_camps::fixed_camps(solvane_base::repo::data(), land(), rules(), &looks()).unwrap();
    let rares = life_camps::load_rares(solvane_base::repo::data(), "veridia").unwrap();
    // Sylvaris brings named ones of its own besides those of rares.json.
    for r in &rares {
        let hosts = fixed.camps.iter().filter(|c| c.named.iter().any(|&[n, _]| c.mobs[n].creature == r.named));
        assert_eq!(hosts.count(), 1, "{} needs one fixed host", r.named);
    }
    let fixed_named: usize = fixed.camps.iter().map(|c| c.named.len()).sum();
    let full_sites = full.camps.iter().filter(|c| c.site.is_some()).count();
    let fixed_sites = fixed.camps.iter().filter(|c| c.site.is_some()).count();
    assert!(
        fixed_sites >= full_sites,
        "all terrain-coupled camp sites must stay fixed ({fixed_sites} < {full_sites})"
    );
    assert!(!fixed.clashes.is_empty(), "road patrol clashes must stay fixed");
    let full_mobs: usize = full.camps.iter().map(|c| c.mobs.len()).sum();
    let fixed_mobs: usize = fixed.camps.iter().map(|c| c.mobs.len()).sum();
    eprintln!(
        "VERIDIA_STARTUP_METRICS: full_camps={} ({full_mobs} mobs) -> fixed_camps={} ({fixed_mobs} mobs), sites={fixed_sites}, rares={fixed_named}, clashes={}, overland_creatures={}",
        full.camps.len(),
        fixed.camps.len(),
        fixed.clashes.len(),
        solvane_areas::overland_cells::OverlandGuidelines::new(
            life_camps::SEED,
            life_data,
            fixed.field.clone(),
            Default::default(),
        )
        .overland_creatures(&land().continent.map)
        .len()
    );
    // Who may hold a place is fixed too, and only one of them is there at a time.
    // So is a start town's group with a second home (`_b`).
    let settled = |camps: &[solvane_game::encounters::Camp]| camps.iter().filter(|c| !c.id.contains("_held_") && !(c.starter && c.id.ends_with("_b"))).count();
    let (fixed, full) = (settled(&fixed.camps), settled(&full.camps));
    assert!(fixed * 2 < full, "fixed_camps ({fixed}) must skip the majority of whole-continent overland packs ({full})");
}

#[test]
#[ignore = "slow: builds Veridia and checks the actual floor beneath the diving route"]
fn seabed_hunters_stand_below_the_water_clear_of_the_dive_lane() {
    let (land, _) = native();
    let towns = solvane_game::towns::MapTowns::new(land.continent.clone());
    let data = solvane_base::repo::data();
    let file = solvane_game::encounters::EncountersFile::load(&data.join("encounters.json")).unwrap();
    let mut host = Host::new(rules(), OpenGround, "Dive", vec![]);
    let mut count = 0;
    for c in file.camps(&land.area.map.id, rules(), &looks()).unwrap() {
        if !c.id.starts_with("brass_coast_") {
            continue;
        }
        count += 1;
        let [x, z] = c.at;
        let bed = towns.camp_floor(x, z, None).unwrap();
        let sea = land.continent.water_level(x, z).unwrap();
        assert!(sea - bed > 1.8, "{} at {bed}", c.id);
        assert!(flat::dist(c.at, solvane_game::shallows::book(&land.continent).unwrap()) > 50.);
        // The channel bends west after the wreck. Check each surveyed stop
        // and the narrower margin at the outlying optional finds.
        for marker in solvane_rules::quests::dives::finds().iter().filter(|f| f.wet) {
            let buffer = match marker.id.as_str() {
                "coast/wreck" | "coast/reeds" | "coast/bell" => 5.,
                _ => 1.,
            };
            assert!(
                flat::dist(c.at, marker.at) > rules().ai.leash.seabed + buffer,
                "{} too near {}",
                c.id,
                marker.id
            );
        }
        assert_eq!(c.named, [[1, 0]]);
        for m in c.mobs {
            let at = [x, bed, z];
            let u = host.spawn_mob(&m.creature, m.level, at, m.yaw_deg, count, 0).unwrap();
            let mob = host.mob(u).unwrap();
            assert!(mob.seabed);
            assert!((towns.mob_y(mob, at, 1.6) - bed).abs() < 0.01);
            let away = [x - 3., bed, z + 2.];
            assert_eq!(towns.mob_y(mob, away, 1.6), towns.ground_under(away));
            assert!(towns.body_y(away, 1.6) > towns.mob_y(mob, away, 1.6));
            if mob.boss {
                assert_eq!(rules().drop_context(&m.creature, m.level, false).unwrap().seeded_pool.len(), 1);
            }
        }
    }
    assert_eq!(count, 3);
}

/// Pits, snares and ambushes on the real land. With `HIDDEN=1` it prints them all.
#[test]
#[ignore = "slow: needs the shared world life plan"]
fn hidden_threats_belong_to_somebody_and_keep_their_distance() {
    use solvane_areas::life::traps::{HiddenIs, AMBUSH_MOST, HIDDEN_GAP_M};
    let (land, life) = (&native().0, &in_the_game().0);
    let c = &land.continent;
    let level = |camp: &Camp| camp.mobs.iter().map(|m| m.level).max().unwrap_or(0);
    let mut by_region = std::collections::BTreeMap::<&str, usize>::new();
    for (i, h) in life.hidden.iter().enumerate() {
        *by_region.entry(&h.region).or_default() += 1;
        let road = c.road_at(h.at[0], h.at[1]).map_or(f32::MAX, |r| r.distance - r.width_m * 0.5);
        assert!(road > 3., "{} lies on a road", h.id);
        if h.is == HiddenIs::Cart {
            assert!(h.camp.is_empty());
            continue;
        }
        let camp = life.camps.iter().find(|k| k.id == h.camp).unwrap_or_else(|| panic!("{} is nobody's", h.id));
        if std::env::var_os("HIDDEN").is_some() {
            let near = c.map.places.iter().min_by(|a, b| flat::dist(a.at, h.at).total_cmp(&flat::dist(b.at, h.at))).unwrap();
            println!("{} at {:?}, {:.0} m from {}, {} of level {}, {:.0} m away", h.id, h.at, flat::dist(near.at, h.at), near.id, camp.name, level(camp), flat::dist(camp.at, h.at));
            if let Some(moths) = h.moths {
                println!("  its moths at {moths:.0?}; one walks into it along {:.0} degrees", h.yaw_deg);
            }
        }
        assert!(life.hidden[..i].iter().all(|o| flat::dist(o.at, h.at) >= HIDDEN_GAP_M), "{} lies near another", h.id);
        assert!(!camp.starter);
        if matches!(h.is, HiddenIs::Ambush(_)) {
            assert!(camp.mobs.len() <= AMBUSH_MOST as usize, "{}", h.id);
        } else {
            assert!(c.water_level(h.at[0], h.at[1]).is_none_or(|l| l < c.height(h.at[0], h.at[1]) - 0.5), "{} fills with water", h.id);
        }
    }
    println!("{by_region:?}\n{}", life.hidden_short.join("\n"));
    assert!(by_region.contains_key("cinderwick_the_brass_quays"));
}

/// Smugglers walk by night from their landing to what is buried, over land one can walk on.
/// With `--nocapture` it prints their ways, and who is out on the first nights.
#[test]
#[ignore = "slow: needs the shared world life plan"]
fn smugglers_carry_to_where_one_can_dig() {
    let (land, life) = (&native().0, &in_the_game().0);
    let c = &land.continent;
    let mut seen = 0;
    for camp in life.camps.iter().filter(|k| k.id.contains("_smugglers_")) {
        seen += 1;
        let (haul, patrol) = (camp.carried().unwrap(), camp.patrol.as_ref().unwrap());
        let way: Vec<[f32; 2]> = patrol.route.iter().map(|q| [camp.at[0] + q[0], camp.at[1] + q[1]]).collect();
        println!("{} (levels {:?}): {way:.0?}", camp.id, camp.mobs.iter().map(|m| m.level).collect::<Vec<_>>());
        assert!(camp.lantern && camp.mobs.len() <= 2 && camp.active == ["night"]);
        assert!(life.held.iter().any(|p| p.who.iter().any(|h| h.camps.contains(&camp.id))));
        assert!(solvane_base::repo::game().join(&haul.load).is_file(), "{}", haul.load);
        assert!(flat::dist(haul.to, *way.last().unwrap()) < 0.1 && flat::dist(haul.from, way[0]) < 0.1);
        for w in way.windows(2) {
            for i in 0..=20 {
                let p = [0, 1].map(|k| w[0][k] + (w[1][k] - w[0][k]) * i as f32 / 20.);
                assert!(c.slope(p[0], p[1]) < solvane_areas::life::rules::WALK_SLOPE + 0.05, "{} is steep at {p:?}", camp.id);
                assert!(c.water_level(p[0], p[1]).is_none_or(|l| l < c.height(p[0], p[1]) + 0.7), "{} swims at {p:?}", camp.id);
            }
        }
    }
    for p in life.held.iter().filter(|p| p.id.starts_with("smugglers_")) {
        let out = |day: u64| p.holder(life_camps::SEED, day, 22., Sky::default()).map_or("nobody", |i| p.who[i].camps[0].as_str());
        println!("{}: night by night from day 0 on: {:?}", p.id, (0..8).map(out).collect::<Vec<_>>());
    }
    assert!(seen >= 3, "Contraband Cove has a buried store with three places");
}

/// Prints where they are and who holds them on the first days
/// (`--nocapture`), for whoever writes a region's `holders`.
#[test]
#[ignore = "slow: needs the shared world life plan; over the 100 ms fast-test limit"]
fn places_that_change_hands_see_all_their_holders_come_and_go() {
    let life = plan();
    assert!(life.held.iter().any(|p| p.region == "cinderwick_the_brass_quays"));
    for p in life.held.iter().filter(|p| p.stays_days.is_none()) {
        let camp = |id: &String| life.camps.iter().find(|c| &c.id == id).unwrap_or_else(|| panic!("no camp {id}"));
        let mut came = vec![0; p.who.len()];
        for half in 0..400 {
            // Noon and midnight are low water; high water comes five hours later.
            let hour = if half % 2 == 0 { 12.0 } else { 0.0 };
            // A clear day and a foggy one: some only come with the fog.
            for (hour, fog) in [(hour, false), (hour, true), (hour + 5.0, false), (hour + 5.0, true)] {
                if let Some(i) = p.holder(life_camps::SEED, half / 2, hour, Sky { fog, ..Default::default() }) {
                    came[i] += 1;
                }
            }
        }
        println!("{} ({}) at {:?}:", p.id, p.region, p.at);
        let on = |day: u64| [12.0, 0.0].map(|h| p.holder(life_camps::SEED, day, h, Default::default()).map_or("-".into(), |i| i.to_string()));
        println!("  day and night from day 0 on: {}", (0..12).map(|d| on(d).join("/")).collect::<Vec<_>>().join(" "));
        for (h, n) in p.who.iter().zip(&came) {
            let who: Vec<String> = h.camps.iter().map(camp)
                .map(|c| format!("{} {:?}", c.name, c.mobs.iter().map(|m| m.level).collect::<Vec<_>>())).collect();
            println!("  {n} of 1600 looks, clear and foggy, {:?}: {}", h.active, who.join(", "));
            assert!(h.camps.iter().all(|id| camp(id).named.is_empty()), "a named one never moves out");
        }
        assert!(came.iter().all(|n| *n > 10), "{}: {came:?}", p.id);
    }
}

/// Most groups of a start town's outer bands have a second home and change
/// between the two, a third of them each day. Those by the gate stay.
#[test]
#[ignore = "slow: needs the shared world life plan; over the 100 ms fast-test limit"]
fn the_outer_groups_of_a_start_town_move_on_from_day_to_day() {
    let life = plan();
    let camp = |id: &String| life.camps.iter().find(|c| &c.id == id).unwrap();
    for town in ["valenport", "brambleford", "oakhaven", "solkara", "cinderwick", "grom_vash"] {
        let ring = format!("{town}_start_");
        let moving: Vec<_> = life.held.iter().filter(|p| p.id.starts_with(&ring)).collect();
        for p in &moving {
            for (first, other) in p.who[0].camps.iter().zip(&p.who[1].camps) {
                let [a, b] = [first, other].map(camp);
                assert!(a.starter && b.starter && a.named.is_empty() && solvane_base::flat::dist(a.at, b.at) >= 28.0, "{first}");
                let who = |c: &solvane_game::encounters::Camp| c.mobs.iter().map(|m| (m.creature.clone(), m.level)).collect::<Vec<_>>();
                assert_eq!(who(a), who(b), "{first}");
            }
        }
        let at = |day| moving.iter().map(|p| p.holder(life_camps::SEED, day, 12.0, Default::default())).collect::<Vec<_>>();
        let gone: Vec<f32> = (0..6)
            .map(|day| at(day).iter().zip(at(day + 1)).filter(|(a, b)| **a != *b).count() as f32 / moving.len() as f32)
            .collect();
        let ring_size = life.camps.iter().filter(|c| c.id.starts_with(&ring) && !c.id.ends_with("_b")).count();
        println!("{town}: {} of {ring_size} groups have two homes ({} by changing places); moved from day to day: {gone:.2?}", moving.iter().map(|p| p.who[0].camps.len()).sum::<usize>(), 2 * moving.iter().filter(|p| p.who[0].camps.len() > 1).count());
        // Round Solkara and Cinderwick the land is nearly full.
        assert!(moving.len() >= 20, "{town}: {}", moving.len());
        assert!(gone.iter().all(|g| (0.15..0.55).contains(g)), "{town}: {gone:?}");
    }
}

/// Every owned road whose owner pays guards has them, on the road from end to
/// end, outside the towns, and stronger than the land beside it.
#[test]
#[ignore = "slow: needs the populated game continent; prints who walks where with --nocapture"]
fn road_guards_keep_to_the_roads_of_their_owners() {
    let (land, life) = native();
    let c = &land.continent;
    let own = solvane_areas::life::roads::Roads::load(solvane_base::repo::data(), &c.map).unwrap();
    let by_hand = solvane_areas::life::LifeData::load(solvane_base::repo::data(), &c.map).unwrap().story.pockets;
    let mut astray = std::collections::BTreeSet::new();
    let (mut walked, mut strangers) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    for camp in &life.camps {
        let Some(beat) = &camp.beat else {
            // What roams keeps off a road with guards, unless they are its own people.
            let route = camp.patrol.iter().filter(|_| !["Blood-Fang war party", "Iron Tusk outriders"].contains(&camp.name.as_str())).flat_map(|p| &p.route);
            // Nor does what goes round a start town in a wide ring.
            if camp.id.contains("_roamer_") || by_hand.keys().any(|pocket| camp.id.starts_with(pocket.as_str())) {
                continue;
            }
            let faction = camp.mobs.first().and_then(|m| rules().creature(&m.creature).ok()?.faction.as_deref()); // a boss has none
            for p in route.map(|q| [camp.at[0] + q[0], camp.at[1] + q[1]]).filter(|_| own.roams(c, faction, camp.at)) {
                if !own.roams(c, faction, p) {
                    astray.insert(format!("{} ({}) walks at a guarded road at {p:?}", camp.id, camp.name));
                }
            }
            continue;
        };
        assert_eq!(camp.lantern, !beat.foes, "{}", camp.id);
        let near_guards = |m: &solvane_game::encounters::CampMob| rules().creature(&m.creature).unwrap().faction.as_ref();
        if beat.foes {
            let monsters = |f: &String| rules().factions.factions.iter().any(|x| &x.id == f && x.alliance == "monsters");
            assert!(!camp.is_watch() && camp.mobs.iter().all(|m| near_guards(m).is_none_or(monsters)), "{}", camp.id);
            continue;
        }
        let owner = rules().creature(&camp.mobs[0].creature).unwrap().faction.clone().unwrap();
        assert!(camp.is_watch() && camp.mobs.len() == 2 && beat.length() >= own.walk.shortest_m, "{}", camp.id);
        for (i, p) in beat.line.iter().enumerate() {
            if c.embassy_clearance(p[0], p[1], solvane_areas::life::rules::EMBASSY_M - 1.0) {
                astray.insert(format!("{} walks by the Circle of Nations at {p:?}", camp.id));
            }
            // Where two roads meet, either may be the nearest.
            if i > 0 && i + 1 < beat.line.len() {
                let near = c.road_at(p[0], p[1]).unwrap();
                let its = &c.roads.iter().find(|r| r.id == beat.road).unwrap().line;
                if its.windows(2).map(|w| flat::to_line(*p, w[0], w[1]).0).fold(f32::MAX, f32::min) > 1.0 {
                    astray.insert(format!("{} leaves its road at {p:?}", camp.id));
                }
                if c.roads[near.road].id == beat.road && own.owner_at(c, *p) != Some(owner.as_str()) {
                    astray.insert(format!("{} walks a road of {:?} at {p:?}", camp.id, own.owner_at(c, *p)));
                }
            }
            let land_level = solvane_areas::life::land_level(&life.field, c, *p);
            assert!(camp.mobs.iter().all(|m| m.level >= (land_level + own.walk.over).min(own.walk.level_most)), "{} at {p:?}", camp.id);
            for town in c.map.places.iter().filter(|t| t.kind == "settlement") {
                assert!(flat::dist(town.at, *p) > town.footprint_m.unwrap_or(0.0), "{} walks into {}", camp.id, town.id);
            }
        }
        for m in &camp.mobs {
            let def = rules().creature(&m.creature).unwrap();
            assert_eq!(def.faction.as_ref(), Some(&owner), "{}", camp.id);
            for p in &beat.line {
                let region = &c.map.regions[c.region_index(p[0], p[1])].id;
                if !def.r#where.contains(region) {
                    strangers.insert(format!("{} walks in {region}", m.creature));
                }
            }
        }
        walked.insert(owner.clone());
        println!("{:28} {:28} {:5.0} m, level {:2}, from {:?}, {:?} to {:?}", camp.id, owner, beat.length(), camp.mobs[0].level, beat.from, beat.line[0], beat.line[beat.line.len() - 1]);
    }
    assert!(astray.is_empty(), "{astray:#?}");
    assert!(strangers.is_empty(), "not at home there (bestiary `where`): {strangers:#?}");
    let marks = &c.pockets.as_ref().unwrap().wayfinding;
    for s in marks.signposts.iter().filter(|s| s.border) {
        println!("{:28} {:?}: {} / {}", s.id, s.at, s.arms[0].label, s.arms[1].label);
    }
    println!("{} flags", marks.flags.len());
    let paid: std::collections::BTreeSet<String> = own.owners.iter().filter(|(_, o)| o.guards.is_some()).map(|(id, _)| id.clone()).collect();
    assert_eq!(walked, paid, "owners with guards and nobody on the road");
}

/// Every trail of every region has room on its land: to each of its ends, from
/// several sides (`--nocapture` prints how long they came out).
#[test]
#[ignore = "slow: builds the game's continent, and walks every trail of the land"]
fn every_trail_finds_its_way() {
    use rayon::prelude::*;
    let c = &native().0.continent;
    let life = solvane_areas::life::LifeData::load(&solvane_base::repo::data(), &c.map).expect("the regions' life");
    let may = life.trail_ground(&c.map);
    let ends: Vec<_> = life.all_trails().flat_map(|(region, t)| (0..t.to.len()).map(move |end| (region, t, end))).collect();
    let faults: Vec<_> = (ends.par_iter())
        .filter_map(|&(region, t, end)| {
            // The land's own seed, so these are the ways of the game's first weeks.
            let long: Vec<_> = (0..40).map(|n| t.way(&life.trails, c, c.map.seed, n, end, &may).map_or(0, |w| w.len())).collect();
            println!("{region} {} to {:?}: points {long:?}", t.id, t.to[end]);
            long.contains(&0).then(|| format!("{region}: trail {} finds no way to {:?}", t.id, t.to[end]))
        })
        .collect();
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A tool for whoever writes trails: `TRAIL_REGION=<region id>` lists the places of the region
/// where a trail may end, with the level of the land there (docs/overland/trails.md).
#[test]
#[ignore = "slow: a tool, over a whole region"]
fn where_a_trail_may_end() {
    use rayon::prelude::*;
    use solvane_areas::life::{land_level, LevelField, LifeData};
    let Ok(region) = std::env::var("TRAIL_REGION") else { return };
    let c = &native().0.continent;
    let life = LifeData::load(&solvane_base::repo::data(), &c.map).expect("the regions' life");
    let field = LevelField::new(&c.map, &life);
    let may = life.trail_ground(&c.map);
    let i = c.map.regions.iter().position(|r| r.id == region).expect("TRAIL_REGION: no such region");
    let any = life.all_trails().next().expect("a trail to try with").1;
    let [x0, z0, x1, z1] = c.map.bounds;
    let every = |from: f32, to: f32| (0..((to - from) / 150.0) as i32).map(move |k| from + k as f32 * 150.0);
    let spots: Vec<_> = every(z0, z1).flat_map(|z| every(x0, x1).map(move |x| [x, z])).collect();
    let mut fits: Vec<_> = (spots.par_iter())
        .filter(|p| c.region_index(p[0], p[1]) == i && may(**p))
        .filter(|&&p| {
            let t = solvane_areas::life::trails::Trail { to: vec![p], length_m: None, ..any.clone() };
            (0..12).all(|n| t.way(&life.trails, c, c.map.seed, n, 0, &may).is_some())
        })
        .map(|&p| (land_level(&field, c, p), p))
        .collect();
    fits.sort_by_key(|(level, _)| *level);
    for (level, [x, z]) in fits {
        println!("level {level}: [{x}, {z}]");
    }
}

/// A small place of the map is its own: no group of a start town's ring puts its shelters into one.
/// (The planner does not know the small places' ground, so a change of the rings can bring one there.)
#[test]
#[ignore = "slow: plans the fixed camps of the game's continent"]
fn no_strangers_shelters_stand_in_a_small_place() {
    const CAMP_M: f32 = 13.5;
    let data = solvane_base::repo::data();
    let (life, _) = life_camps::fixed_camps(data, land(), rules(), &looks()).unwrap();
    let places = life_camps::story_keep_outs(data, "veridia").unwrap();
    let mut wrong = vec![];
    for c in life.camps.iter().filter(|c| c.starter && c.site.is_some()) {
        // A keep-out is the place and 30 m round it.
        let inside = |p: &&solvane_areas::places::KeepOut| flat::dist(p.at, c.at) < p.radius_m - 30. + CAMP_M;
        wrong.extend(places.iter().find(inside).map(|p| format!("{} at {:?} in {}", c.id, c.at, p.id)));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
