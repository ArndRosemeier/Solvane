//! How much of each region a walker can stand on, and a map of one of them:
//!
//! `cargo run -p solvane_areas --example walkable` (every region in one line)
//! `cargo run -p solvane_areas --example walkable -- <region id> [metres a letter]`
//!
//! On the map `.` can be walked, a digit is ground too steep (its slope in
//! tenths, 9 for more), `#` is a town, a place, a road or water, `~` the sea.
//! Look at it before you fill a region: where nobody can walk, nobody lives.

use solvane_areas::continent::Continent;
use solvane_areas::life::walk_ok;
use solvane_areas::recipes::{Landform, LandformSample, RegionRecipes};
use solvane_areas::world::{inside, Region, WorldMap, P2};
use solvane_areas::Area;
use std::sync::Arc;

/// Below this the ground is not what stops a walker.
const STEEP: f32 = 0.4;

/// Stands in for the game's landforms, which this crate does not know.
struct Bare;
impl Landform for Bare {
    fn sample(&self, _: f32, _: f32, _: &dyn Fn(f32, f32) -> f32) -> LandformSample {
        LandformSample::default()
    }
}

fn letter(c: &Continent, p: P2) -> char {
    if !c.map.on_land(p) {
        '~'
    } else if walk_ok(c, p, None) {
        '.'
    } else {
        let slope = c.slope(p[0], p[1]);
        if slope >= STEEP { char::from(b'0' + (slope * 10.0).min(9.0) as u8) } else { '#' }
    }
}

/// The letters over a region, row by row from north to south, a letter every `step` metres.
fn rows(c: &Continent, region: &Region, step: f32) -> Vec<(f32, String)> {
    let all = || region.outline.iter().flatten();
    let least = |i: usize| all().map(|p| p[i]).fold(f32::MAX, f32::min);
    let most = |i: usize| all().map(|p| p[i]).fold(f32::MIN, f32::max);
    let steps = |i: usize| (0..=((most(i) - least(i)) / step) as usize).map(move |k| least(i) + k as f32 * step).collect::<Vec<_>>();
    let xs = steps(0);
    let at = |p: P2| if region.outline.iter().any(|ring| inside(ring, p)) { letter(c, p) } else { ' ' };
    steps(1).into_iter().map(|z| (z, xs.iter().map(|&x| at([x, z])).collect())).collect()
}

fn main() {
    let data = solvane_base::repo::data();
    let map = WorldMap::load(&data, "veridia").expect("map");
    let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").expect("patch"));
    let mut recipes = RegionRecipes::load(&data, "veridia", &map, |_| Arc::new(Bare) as Arc<dyn Landform>).expect("recipes");
    recipes.landforms = vec![None; map.regions.len()];
    recipes.minis = vec![None; map.regions.len()];
    let c = Continent::with_recipes(map, Some(patch), 32.0, recipes);
    let mut args = std::env::args().skip(1);
    if let Some(id) = args.next() {
        let region = c.map.regions.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("no region {id}"));
        let step = args.next().map_or(50.0, |s| s.parse().expect("metres a letter"));
        for (z, row) in rows(&c, region, step).iter().filter(|(_, row)| row.contains(|l| l != '~' && l != ' ')) {
            println!("{z:>7.0} {row}");
        }
        return;
    }
    println!("land km2, share a walker can stand on, share too steep");
    for region in &c.map.regions {
        let step = 40.0;
        let all: String = rows(&c, region, step).into_iter().map(|(_, row)| row).collect();
        let count = |f: &dyn Fn(char) -> bool| all.chars().filter(|&l| f(l)).count() as f32;
        let land = count(&|l| l != '~' && l != ' ');
        let km2 = land * step * step / 1.0e6;
        println!("{:<44} {km2:>6.1} {:>5.0}% {:>5.0}%", region.id, count(&|l| l == '.') / land * 100.0, count(&|l| l.is_ascii_digit()) / land * 100.0);
    }
}
