//! Exercise the real generator without constructing a renderer or spawning props.
use super::*;
use engine::stream::{HeightQuery, TerrainColumn};
use solvane_areas::dungeon::PieceKind;

#[test]
#[ignore = "slow: builds Veridia and probes under every starter hollow roof"]
fn the_same_column_keeps_the_hollow_and_the_land_above_it() {
    let area = game_area().unwrap();
    let data = areas_dir().parent().unwrap().to_owned();
    let continent = Arc::new(game_continent(&data, area.clone(), 8.).unwrap());
    let land = Land {
        area,
        continent: Some(continent.clone()),
        towns: None,
        camps: None,
        pockets: None,
        pocket_layers: None,
        habitat_pockets: None,
        habitat_layers: None,
        habitat_models: None,
        models: Models::default(),
        bridges: vec![],
        monuments: vec![],
        solid: false,
        rock_layers: vec![],
        wall_rock: None,
        roles: vec![],
        field_walls: None,
    };
    let mut checked = 0;
    for w in continent.dungeons.iter().filter(|w| w.hollow().is_some()) {
        let mut covered = 0;
        for piece in &w.file().pieces {
            let PieceKind::Tunnel { points, .. } = &piece.kind else {
                continue;
            };
            for &[x, floor, z] in points {
                let base = land.height(x, z);
                let eye = floor + 1.5;
                // Daylight mouths and open yards have no roof to test.
                if base < eye + 6. || w.open([x, base - 1., z]) >= 0. {
                    continue;
                }
                let here = TerrainColumn::new(&land, x, z);
                assert_eq!(here.height_with(HeightQuery::Base), Some(base));
                let feet = here
                    .height_with(HeightQuery::FloorBelow { y: eye, reach: 5. })
                    .expect("tunnel floor");
                // Warren::floor_below searches only the excavated air.
                // At a covered tunnel the combined density must agree.
                let local = w.floor_below([x, eye, z], 5.).unwrap();
                assert!((feet - local).abs() < 0.1, "{} {feet} vs {local}", w.id());
                let ceiling = here
                    .height_with(HeightQuery::CeilingAbove {
                        y: eye,
                        reach: base - eye,
                    })
                    .expect("underside of intact roof");
                let top = here
                    .height_with(HeightQuery::Topmost {
                        min: eye,
                        max: base + 1.,
                    })
                    .expect("walkable land above");
                assert!(feet < eye && eye < ceiling && ceiling < top);
                assert!((top - base).abs() < 0.01, "{} {top} vs {base}", w.id());
                covered += 1;
            }
        }
        assert!(covered > 0, "{} has no covered tunnel samples", w.id());
        checked += 1;
    }
    assert!(checked > 0);
    println!("Confirmed floors, ceilings and ground in {checked} starter hollows");
}
