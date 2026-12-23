//! The Drowned Teeth in the channel west of the bridge. The land there gives
//! smooth cones; the rock that shows is laid over them bed by bed: jointed
//! blocks on one strike and one dip a tooth, stepped where blocks fell out.
use super::*;
use crate::dungeon::landmarks::hewn::{self, Dress};

/// The ridge of the map that raises them, a tooth at each of its points.
const RIDGE: &str = "drowned_teeth";
/// A joint block along and across the strike, m, and how far round a tooth is laid.
const JOINT: [f32; 2] = [5.2, 3.4];
const REACH: [i32; 2] = [7, 11];
/// Rock is laid from below the lowest wave up, and never over deep water.
const FOOT: f32 = -4.5;
const SEA_WORN: Dress = Dress { chip_m: 0.24, worn: 0.6 };

pub(super) fn build(land: &Continent, art: &mut Art) -> EngineResult<()> {
    let Some(ridge) = land.map.ridges.iter().find(|r| r.id == RIDGE) else {
        return Ok(());
    };
    for (i, &[x, z]) in ridge.line.iter().enumerate() {
        art.outpost(|post| tooth(post, land, x, z, i as u64))?;
    }
    Ok(())
}

fn tooth(art: &mut Art, land: &Continent, x: f32, z: f32, seed: u64) -> EngineResult<()> {
    let mut rng = Rng::new(seed * 1013 + 77);
    let sea = land.map.frame.sea_level_m;
    let at = Place::new(x, sea, z);
    let lie = Place::default().with_yaw_deg(rng.range([0., 90.])).with_pitch_deg(rng.range([9., 15.]));
    let frame = lie.to_matrix();
    let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|d| frame.transform_vector3(d));
    let mut beds = vec![-14.];
    while *beds.last().unwrap() < 58. {
        beds.push(beds.last().unwrap() + rng.range([1.7, 3.6]));
    }
    // A column of blocks either still stands over the land or has fallen.
    let side = REACH.map(|r| (r * 2 + 3) as usize);
    let lift: Vec<f32> = (0..side[0] * side[1]).map(|_| rng.range([1.2, 6.4])).collect();
    let spot = |u: i32, k: usize, w: i32| {
        let y = (beds[k] + beds[k + 1]) * 0.5;
        frame.transform_point3(Vec3::new(u as f32 * JOINT[0], y, w as f32 * JOINT[1]))
    };
    let rock = |u: i32, k: usize, w: i32| {
        let p = spot(u, k, w);
        let ground = land.height(x + p.x, z + p.z) - sea;
        let up = lift[(u + REACH[0] + 1) as usize * side[1] + (w + REACH[1] + 1) as usize];
        ground > FOOT && p.y < ground + up
    };
    let mut stone = Mesh::new();
    for k in 1..beds.len() - 2 {
        for u in -REACH[0]..=REACH[0] {
            for w in -REACH[1]..=REACH[1] {
                let p = spot(u, k, w);
                let round = [(u + 1, k, w), (u - 1, k, w), (u, k + 1, w), (u, k, w + 1), (u, k, w - 1)];
                if p.y < FOOT || !rock(u, k, w) || round.iter().all(|&(u, k, w)| rock(u, k, w)) {
                    continue;
                }
                let grow = Vec3::new(rng.range([0.97, 1.05]), rng.range([0.99, 1.03]), rng.range([0.97, 1.05]));
                let half = Vec3::new(JOINT[0], beds[k + 1] - beds[k], JOINT[1]) * 0.5 * grow;
                let c = p + axes[0] * rng.range([-0.22, 0.22]) + axes[2] * rng.range([-0.22, 0.22]);
                // Black where the sea keeps it wet, pale where birds sit.
                let wet = ((c.y - 0.6) / 2.4).clamp(0., 1.);
                let tone = rng.range([0.84, 1.12]) * (0.55 + 0.45 * wet);
                let dye = rgb((206. * tone) as u8, (194. * tone) as u8, (200. * tone) as u8);
                hewn::block(&mut stone, c, axes, half, dye, SEA_WORN, &mut rng)?;
                if c.y > -2. {
                    art.solid(Place { position: at.position + c, ..lie }, half);
                }
            }
        }
    }
    hewn::stone_of("granite", 3.4, &mut stone)?;
    stone.set_growth(Growth { moss: 0.14, lichen: 0.2, stains: 0.45 })?;
    art.add(stone, at);
    Ok(())
}
