//! Exercise the real generator without constructing a renderer or spawning props.
use super::*;
use engine::stream::{HeightQuery, TerrainColumn};
use solvane_areas::dungeon::PieceKind;

fn veridia() -> Land {
    let area = game_area().unwrap();
    let data = areas_dir().parent().unwrap().to_owned();
    let continent = Arc::new(game_continent(&data, area.clone(), 8.).unwrap());
    Land {
        window: None,
        area,
        continent: Some(continent),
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
        looks: Arc::new(super::Looks {
            layers: Default::default(),
        }),
        wall_rock: None,
        roles: vec![],
        field_walls: None,
    }
}

#[test]
#[ignore = "slow: builds Veridia and probes under every starter hollow roof"]
fn the_same_column_keeps_the_hollow_and_the_land_above_it() {
    let land = veridia();
    let continent = land.continent.as_ref().unwrap();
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

#[test]
#[ignore = "slow: builds Veridia and flood fills the distant chalk volume"]
fn the_chalk_rim_stays_attached_to_the_piers() {
    use std::collections::HashSet;
    let mut land = veridia();
    let (x, z) = (-767., -241.);
    let base = land.height(x, z);
    let centre = Vec3::new(x, base, z);
    land.window = Some(ChalkWindow::new(centre, 0.205, 1., 873));
    let at = Vec2::new(x, z);
    let top = land.solid_above(at, at).unwrap();
    let column = TerrainColumn::new(&land, x, z);
    assert_eq!(land.height(x, z), base);
    let roof = column
        .height_with(HeightQuery::CeilingAbove {
            y: base + 2.,
            reach: 135.,
        })
        .unwrap();
    let rim = column
        .height_with(HeightQuery::Topmost {
            min: roof,
            max: top,
        })
        .unwrap();
    assert!(roof > base + 35. && rim > roof + 8.);

    // Check the 4 m world grid. Cells touching at a corner count as
    // neighbours here. A detached plate high on the reverse skyline
    // survived a road-only check and a grid aligned to the local rock.
    let mut remaining = HashSet::new();
    let mut stack = Vec::new();
    let bottom = (base / 4.).ceil() as i32;
    for i in -240..=-144 {
        for k in -116..=-4 {
            let col = TerrainColumn::new(&land, (4 * i) as f32, (4 * k) as f32);
            for j in bottom..=(top / 4.) as i32 {
                if col.density((4 * j) as f32) > 0. {
                    let p = (i, j, k);
                    if j == bottom {
                        stack.push(p);
                    } else {
                        remaining.insert(p);
                    }
                }
            }
        }
    }
    assert!(!stack.is_empty() && !remaining.is_empty());
    while let Some((x, y, z)) = stack.pop() {
        for i in x - 1..=x + 1 {
            for j in y - 1..=y + 1 {
                for k in z - 1..=z + 1 {
                    if remaining.remove(&(i, j, k)) {
                        stack.push((i, j, k));
                    }
                }
            }
        }
    }
    assert!(remaining.is_empty(), "{} detached samples", remaining.len());
}
