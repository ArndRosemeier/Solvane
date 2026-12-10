//! The world's life (W4) without a GPU: the camps planned over the alpha
//! regions fit their region's creatures and the level field, keep away from
//! towns and from each other, and sleep while no player is near.

use solvane_areas::continent::Continent;
use solvane_areas::world::WorldMap;
use solvane_areas::Area;
use solvane_game::ambient::CritterLand;
use solvane_game::camps;
use solvane_game::encounters::{Camp, CreatureLooks};
use solvane_game::host::{Host, OpenGround};
use solvane_game::life_camps;
use solvane_rules::Rules;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")
}

fn rules() -> &'static Rules {
    static R: OnceLock<Rules> = OnceLock::new();
    R.get_or_init(|| Rules::load(data()).unwrap())
}

fn looks() -> CreatureLooks {
    let mut looks = CreatureLooks::load(&data().join("looks/creatures.json")).unwrap();
    // Humanoid mobs are registered as creature looks the way the game does.
    solvane_game::humanoids::HumanoidSpec::load(&data())
        .unwrap()
        .register(&mut looks);
    looks
}

/// The land as the game has it (the continent baked coarse, for speed).
fn land() -> &'static CritterLand {
    static L: OnceLock<CritterLand> = OnceLock::new();
    L.get_or_init(|| {
        let map = WorldMap::load(&data(), "veridia").unwrap();
        let area = Arc::new(Area::load(&data().join("areas"), &map.maps[0].id).unwrap());
        let continent = Arc::new(Continent::new(map, Some(area.clone()), 16.0));
        CritterLand { area, continent }
    })
}

#[test]
fn the_worlds_camps_fit_their_region_and_its_levels() {
    let land = land();
    let life = plan();
    let (camps, field) = (&life.camps, &life.field);
    let map = &land.continent.map;
    assert!(
        camps.len() >= 80,
        "only {} camps over the alpha regions",
        camps.len()
    );
    for c in camps {
        let region = &map.regions[land.continent.region_index(c.at[0], c.at[1])];
        // The field blends across borders; a camp keeps to its region's band.
        let lvl = (field.at(&land.continent, c.at))
            .clamp(region.levels[0] as f32, region.levels[1] as f32);
        for m in &c.mobs {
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
            assert!(
                (m.level as f32 - lvl).abs() <= 2.5,
                "{}: {} at level {} where the land is level {lvl:.1}",
                c.id,
                m.creature,
                m.level
            );
        }
        for p in map.places.iter().filter(|p| p.kind == "settlement") {
            let d = (p.at[0] - c.at[0]).hypot(p.at[1] - c.at[1]) - p.footprint_m.unwrap_or(0.0);
            assert!(d >= 120.0, "{} is {d:.0} m from the edge of {}", c.id, p.id);
        }
        assert!(c.sleeps, "{} sleeps while nobody is near", c.id);
    }
    for (i, a) in camps.iter().enumerate() {
        for b in &camps[i + 1..] {
            let d = (a.at[0] - b.at[0]).hypot(a.at[1] - b.at[1]);
            assert!(d >= 40.0, "{} and {} are only {d:.0} m apart", a.id, b.id);
        }
    }
}

/// The world's plan, made once for all the tests here.
fn plan() -> &'static life_camps::WorldLife {
    static P: OnceLock<life_camps::WorldLife> = OnceLock::new();
    P.get_or_init(|| life_camps::camps(&data(), land(), rules(), &looks()).unwrap())
}

#[test]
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
    for (i, a) in life.pockets.iter().enumerate() {
        for b in &life.pockets[i + 1..] {
            let d = (a.at[0] - b.at[0]).hypot(a.at[1] - b.at[1]);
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
fn the_level_field_is_lowest_at_the_town_and_rises_outwards() {
    let land = land();
    let life = solvane_areas::life::LifeData::load(&data(), &land.continent.map).unwrap();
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
    let mut c: Camp = serde_json::from_str(
        r#"{ "id": "pack", "name": "Pack", "at": [0.0, 0.0],
             "mobs": [ { "creature": "grey_timber_wolf", "level": 5 },
                       { "creature": "grey_timber_wolf", "level": 5, "at": [2.0, 1.0] } ] }"#,
    )
    .unwrap();
    c.sleeps = true;
    let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
    camps::spawn(&mut h, vec![c], &looks(), |_, _| 0.0, |_, _, _| Ok(0.0)).unwrap();
    h
}

#[test]
fn a_camp_sleeps_until_a_player_comes_near_and_again_when_they_leave() {
    let mut h = sleepy_camp();
    assert!(h.camp_asleep(0));
    assert!(
        h.mobs().all(|m| m.gone && h.dozing(m.unit)),
        "nobody near: put away"
    );
    let me = h.join("Ava", [500.0, 0.0, 0.0], 0.0);
    h.tick();
    assert!(h.camp_asleep(0), "500 m off it sleeps on");
    h.put_player(me, [150.0, 0.0, 0.0], 90.0);
    h.tick();
    assert!(!h.camp_asleep(0));
    assert!(
        h.mobs().all(|m| !m.gone && m.dead_since.is_none()),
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
fn the_same_seed_plans_the_same_world() {
    let again = life_camps::camps(&data(), land(), rules(), &looks()).unwrap();
    let a: Vec<_> = plan().camps.iter().map(|c| (c.id.clone(), c.at)).collect();
    let b: Vec<_> = again.camps.iter().map(|c| (c.id.clone(), c.at)).collect();
    assert_eq!(a, b);
    assert_eq!(plan().pockets, again.pockets);
}
