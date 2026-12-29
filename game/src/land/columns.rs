//! Exercise the real generator without constructing a renderer or spawning props.
use super::*;
use engine::stream::{HeightQuery, TerrainColumn};
use solvane_areas::dungeon::PieceKind;

fn veridia() -> Land {
    let area = game_area().unwrap();
    let data = areas_dir().parent().unwrap().to_owned();
    bare(Arc::new(game_continent(&data, area.clone(), 8.).unwrap()), area)
}

/// The land's shape alone, over a continent, for checks of what stands in it.
pub(crate) fn bare(continent: Arc<Continent>, area: Arc<Area>) -> Land {
    Land {
        window: None,
        area,
        heights: Some(Remembered::new(continent.clone())),
        continent: Some(continent),
        towns: None,
        camps: None,
        pockets: None,
        pocket_layers: None,
        habitat_pockets: None,
        habitat_layers: None,
        quarries: vec![],
        habitat_models: None,
        giants: Default::default(),
        models: Models::default(),
        bridges: vec![],
        monuments: vec![],
        figures: vec![],
        solid: false,
        rock_layers: vec![],
        looks: Arc::new(super::Looks {
            layers: Default::default(),
        }),
        wall_rock: None,
        cut_rock: Default::default(),
        roles: vec![],
        field_walls: None,
    }
}

impl Land {
    /// Whether the point is inside earth or rock.
    pub(crate) fn solid(&self, p: Vec3) -> bool {
        self.density(p, self.height(p.x, p.z)) > 0.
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
                // At a covered tunnel the combined density must agree, but
                // for the corners the voxels cut.
                let local = w.floor_below([x, eye, z], 5.).unwrap();
                assert!((feet - local).abs() < 0.4, "{} {feet} vs {local}", w.id());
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

#[test]
#[ignore = "slow: grows trees and samples the actual Veridia planting rules"]
fn distant_woods_follow_the_same_clearings_and_species_as_real_trees() {
    let mut land = veridia();
    for (name, variants) in plant_variants().unwrap() {
        if let Some(crown) = variants.iter().find_map(TreeModel::far_foliage) {
            land.models.crowns.insert(name, crown);
        }
        foliage::add_low(&mut land.models.low, name, &variants);
    }
    let c = land.continent.as_ref().unwrap();
    let mut woods = 0;
    let mut pasture = 0;
    let mut clearings = 0;
    for x in (-2000..1200).step_by(48).map(|p| p as f32) {
        for z in (-3500..0).step_by(48).map(|p| p as f32) {
            let h = land.height(x, z);
            if h < 1. || land.in_patch(x, z) || land.water_level(x, z).is_some_and(|w| w >= h) {
                continue;
            }
            let green = land.ground_cover(x, z).unwrap().green;
            let sample = land.far_foliage(x, z, h, green);
            let wooded = sample.filter(|f| f.height > 0.);
            if c.road_at(x, z).is_some_and(|r| r.distance < r.width_m * 0.5)
                || c.field_at(x, z) > 0.05
            {
                assert!(sample.is_none());
                clearings += 1;
            }
            if let Some(crown) = wooded {
                assert!([&FOREST, &GROVE].iter().any(|rule| {
                    let Some((_, name)) = land.open_share(c, rule, x, z, None) else {
                        return false;
                    };
                    land.planting_site(c, rule, x, z, None).is_some()
                        && land.models.crowns.get(name).is_some_and(|m| m.color == crown.color)
                }));
                woods += 1;
            } else if sample.is_some() {
                pasture += 1;
            }
        }
    }
    assert!(woods > 0 && clearings > 0 && pasture > 0, "{woods} {clearings} {pasture}");
}

/// Past 50 to 130 m nobody draws a region's flowers and bushes: the ground has
/// to wear them, in every region that grows any (Arnd, 2026-12-29: "The far
/// regions look bare").
#[test]
#[ignore = "slow: grows the wild plants and samples all of Veridia"]
fn every_region_wears_its_low_plants_from_afar() {
    let mut land = veridia();
    for (name, variants) in understory::models().unwrap() {
        foliage::add_low(&mut land.models.low, name, &variants);
    }
    let c = land.continent.as_ref().unwrap();
    let grows = |r: usize| {
        let scatter = c.recipes.recipes.get(r)?.as_ref()?.scatter.as_ref()?;
        scatter.understory.as_ref().filter(|u| !u.open.is_empty() && u.open_amount > 0.)
    };
    let mut bare: std::collections::BTreeSet<usize> =
        (0..c.map.regions.len()).filter(|&r| grows(r).is_some()).collect();
    let regions = bare.len();
    let (lo, hi) = c.map.regions.iter().flat_map(|r| r.outline.iter().flatten()).fold(
        ([f32::MAX; 2], [f32::MIN; 2]),
        |(lo, hi), p| {
            ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])])
        },
    );
    let mut x = lo[0];
    while x < hi[0] && !bare.is_empty() {
        let mut z = lo[1];
        while z < hi[1] {
            let h = land.height(x, z);
            if h > 1. && bare.contains(&tree_region(c, x, z)) {
                if let Some(p) = land.low_cover(x, z, h, 1.) {
                    assert!(p.coverage <= 1. && p.height > 0. && p.height < 4., "{p:?}");
                    if p.coverage > 0.03 {
                        bare.remove(&tree_region(c, x, z));
                    }
                }
            }
            z += 97.;
        }
        x += 97.;
    }
    let names: Vec<_> = bare.iter().map(|&r| c.map.regions[r].id.as_str()).collect();
    assert!(regions > 10 && names.is_empty(), "bare from afar: {names:?}");
}

/// Where a cliff's blocks stand out of the wall, the Engine hands the
/// voxels the face's height. A bed measured from that climbed over its
/// wall's rim by as much as the face stands out: teeth and slivers on every
/// rim of the Suncoast (Arnd's night screenshot, 2026-12-18).
#[test]
#[ignore = "slow: builds Veridia and probes the rock over a Suncoast wall"]
fn a_face_that_stands_out_lifts_no_rock_over_the_rim() {
    let land = veridia();
    let c = land.continent.as_ref().unwrap();
    const OUT: f32 = 6.;
    let (mut beds, mut lifted_if_measured_from_the_face) = (0, 0);
    // Every 3 m of every district: where its rock overhangs moves with the recipe.
    for d in &c.districts {
        let [x0, z0, x1, z1] = d.bbox;
        let steps = |from: f32, to: f32| ((to - from) / 3.) as usize;
        for at in 0..steps(x0, x1) * steps(z0, z1) {
            let (x, z) = (
                x0 + (at % steps(x0, x1)) as f32 * 3.,
                z0 + (at / steps(x0, x1)) as f32 * 3.,
            );
            let Some((rock, rise)) = c.rock_at(x, z) else {
                continue;
            };
            beds += 1;
            let ground = land.height(x, z);
            let top = rock.spans().iter().fold(0f32, |a, s| a.max(s[1])) + ground - rise;
            for step in 0..((top + OUT + 4. - ground) as usize) {
                let p = Vec3::new(x, ground + OUT + 0.5 + step as f32, z);
                let plain = land.density(p, ground) > 0.;
                let faced = land.density_on_face(p, ground, ground + OUT) > 0.;
                assert_eq!(faced, plain, "the face moved the rock at {p}");
                lifted_if_measured_from_the_face += usize::from(land.density(p, ground + OUT) > 0. && !plain);
            }
        }
    }
    assert!(beds > 100, "only {beds} columns under rock by the wall");
    assert!(lifted_if_measured_from_the_face > 100, "the test no longer bites");
}

/// A district is the landform where it stands: none of the region's small
/// buttes rises on its blocks. (On a bench of the Suncoast's chalk they
/// stood in a row, flat-topped: a line of bunkers seen from the rim above.)
/// The open downs keep theirs.
#[test]
#[ignore = "slow: builds Veridia with the game's landforms"]
fn no_small_butte_stands_on_a_districts_blocks() {
    let land = veridia();
    let c = land.continent.as_ref().unwrap();
    for d in &c.districts {
        let [x0, z0, x1, z1] = d.bbox;
        let (mut on, mut off) = (0, 0);
        let (mut x, step) = (x0 + 2.0, 6.0);
        while x < x1 {
            let mut z = z0 + 2.0;
            while z < z1 {
                let butte = c.mini_rise_at(x, z);
                if d.sample(x, z).rise > 0.5 {
                    assert!(butte < 0.05, "a butte {butte:.1} m high on the blocks at {x:.0}, {z:.0}");
                    on += 1;
                } else if butte > 2.0 {
                    off += 1;
                }
                z += step;
            }
            x += step;
        }
        assert!(on > 10_000, "only {on} points on the blocks");
        assert!(off > 50, "only {off} points of butte left on the open land of the box");
    }
}

/// No tree grows on the floor of a gorge that the sun never reaches (Arnd,
/// 2026-12-18: "its just too dark for trees there, at least big ones"):
/// not the woods of the lee, and not the open land's groves and lone trees
/// either, which came up there once a gorge had lost its roof.
#[test]
#[ignore = "slow: builds Veridia and asks the planting rules across every district"]
fn no_tree_stands_on_a_gorge_floor_the_sun_never_reaches() {
    let land = veridia();
    let c = land.continent.as_ref().unwrap();
    let mut dark = 0;
    for d in &c.districts {
        let [x0, z0, x1, z1] = d.bbox;
        let (mut x, step) = (x0 + 1.0, 3.0);
        while x < x1 {
            let mut z = z0 + 1.0;
            while z < z1 {
                if c.gorge_shade(x, z) > 0.9 {
                    dark += 1;
                    for rule in [&FOREST, &GROVE, &LONE] {
                        assert!(
                            land.planting_site(c, rule, x, z, None).is_none(),
                            "a tree of rule {} may stand in the dark at {x:.0}, {z:.0}",
                            rule.salt
                        );
                    }
                }
                z += step;
            }
            x += step;
        }
    }
    assert!(dark > 2000, "only {dark} points of dark gorge floor");
}

/// What the scatter lays on a tunnel's floor: stone by the walls of every
/// passage, and nothing that reaches into the way a walker (or, in a made
/// tunnel, a rider) takes through it or into a side room.
#[test]
#[ignore = "slow: builds Veridia and asks the planting rules across every tunnel"]
fn every_tunnel_keeps_its_middle_clear_and_has_stone_by_its_walls() {
    use solvane_areas::continent::PassageKind;
    use tunnel_floor::{Lies, LANE_M, ROAD_M};
    let land = veridia();
    let c = land.continent.as_ref().unwrap();
    let lies = |rule: &OpenRule, p: Vec2| land.planting_site(c, rule, p.x, p.y, None).is_some();
    let mut ways = 0;
    for way in c.districts.iter().flat_map(|d| d.ways()) {
        ways += 1;
        let clear = if way.kind == PassageKind::Made { ROAD_M } else { LANE_M };
        let line: Vec<Vec2> = way.line.iter().map(|p| Vec2::from(*p)).collect();
        let necks = way.rooms.iter().map(|r| (Vec2::from(r.0), Vec2::from(r.1), r.2));
        let stretches = line
            .windows(2)
            .zip(way.wide_m.windows(2))
            .map(|(w, wide)| (w[0], w[1], wide[0].max(wide[1]) * 0.5));
        let mut stone = 0;
        for (a, b, half) in stretches.chain(necks) {
            let across = (b - a).normalize_or_zero().perp();
            for k in 0..=6 {
                let mid = a.lerp(b, k as f32 / 6.0);
                for rule in [&RUBBLE, &FALLEN] {
                    let reach = Lies::of(rule.salt).unwrap().reach();
                    for j in -10..=10 {
                        let p = mid + across * ((clear + reach) * 0.98 * j as f32 / 10.0);
                        assert!(!lies(rule, p), "{:?} in the way at {p} ({:?})", rule.salt, way.kind);
                    }
                }
                // The blocks of the walls leave the lane between them.
                for side in [-1.0, 1.0] {
                    let p = mid + across * (side * (half + 1.0));
                    if let (Some(face), Some((_, room))) = (land.cliff_face(p.x, p.y), c.passage_room(p.x, p.y, 4.0)) {
                        assert!(room - face.depth_m >= clear.min(LANE_M), "blocks {} m out of the wall at {p}, {room} m to a side", face.depth_m);
                    }
                }
                // A talus block beside the way may not lie across it.
                // (Of a rock that reaches 6 m, the middle lies at least that
                // far from the floor: 4 m off is too near.)
                let room = c.passage_floor(mid.x, mid.y).map_or(half, |f| f.half_m - f.off_m);
                let beside = mid + across * (room + 4.0);
                assert!(bars_a_way(c, &TALUS, beside.x, beside.y, 6.0), "a block across the way at {beside}");
                assert!(!bars_a_way(c, &FALLEN, beside.x, beside.y, 6.0));
                let wide = (half * 4.0) as i32;
                stone += (-wide..=wide).filter(|j| lies(&RUBBLE, mid + across * (*j as f32 * 0.25))).count();
            }
        }
        assert!(stone >= 20, "only {stone} places for fallen stone in the passage at {:?}", way.line[0]);
    }
    assert!(ways >= 3, "{ways} passages");
}
