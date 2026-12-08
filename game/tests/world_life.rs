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
    CreatureLooks::load(&data().join("looks/creatures.json")).unwrap()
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
    let (camps, field) = life_camps::camps(&data(), land, rules(), &looks()).unwrap();
    let map = &land.continent.map;
    assert!(
        camps.len() >= 20,
        "only {} camps over the alpha regions",
        camps.len()
    );
    for c in &camps {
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
            assert!(d >= 250.0, "{} and {} are only {d:.0} m apart", a.id, b.id);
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
