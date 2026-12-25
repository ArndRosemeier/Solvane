//! The lie of the land where something is to be built, without Engine:
//! `ground <x> <z> <half_m> <step_m>` prints heights (`~` under water, `#` on
//! a road) and the dungeons that lie under it. Repeat the four numbers for
//! more spots: the continent is only read once.
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::Warren;
use solvane_areas::world::WorldMap;
use solvane_areas::Area;
use std::sync::Arc;

fn main() {
    let a: Vec<f32> = std::env::args()
        .skip(1)
        .map(|v| v.parse().expect("a number"))
        .collect();
    assert!(
        !a.is_empty() && a.len() % 4 == 0,
        "<x> <z> <half_m> <step_m> ..."
    );
    let data = solvane_base::repo::data();
    let map = WorldMap::load(&data, "veridia").expect("map");
    let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").expect("patch"));
    let c = Continent::new(map, Some(patch), 8.0);
    let warrens = Warren::load_all(&data.join("dungeons")).expect("warrens");
    for spot in a.chunks_exact(4) {
        let [x, z, half, step] = [spot[0], spot[1], spot[2], spot[3]];
        println!("\n{x} {z}");
        for w in &warrens {
            let (lo, hi) = w.bounds();
            if x > lo[0] - half && x < hi[0] + half && z > lo[2] - half && z < hi[2] + half {
                println!("under it: {} {lo:?} {hi:?}", w.id());
            }
        }
        let n = (half * 2. / step) as i32;
        print!("        ");
        for i in 0..=n {
            print!("{:6.0}", x - half + i as f32 * step);
        }
        println!();
        for j in 0..=n {
            let pz = z - half + j as f32 * step;
            print!("{pz:7.0} ");
            for i in 0..=n {
                let px = x - half + i as f32 * step;
                let h = c.height(px, pz);
                let road = c.road_at(px, pz).is_some_and(|r| r.distance < r.width_m);
                let wet = c.water_level(px, pz).is_some_and(|l| l > h);
                print!(
                    "{h:5.1}{}",
                    if wet {
                        '~'
                    } else if road {
                        '#'
                    } else {
                        ' '
                    }
                );
            }
            println!();
        }
    }
}
