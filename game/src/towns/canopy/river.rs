//! One still pool per shelf. Each sheet contributes a wake in world
//! coordinates and lands on the same water level the swimmer queries.
use super::*;
use engine_waterfalls::Waterfall;
use solvane_areas::continent::canopy::{Drop, FALLS, MOUTH, SOURCE};

pub(super) fn sheets(g: Grove, l: Drop, seed: u32) -> impl Iterator<Item = Waterfall> {
    let r = l.width * 0.5;
    let spans = match l.split {
        Some(x) => [Some((-r, x - 1.8)), Some((x + 1.8, r))],
        None => [Some((-r, r)), None],
    };
    let z = g.origin[2] + l.z;
    spans
        .into_iter()
        .flatten()
        .enumerate()
        .map(move |(i, (a, b))| Waterfall {
            lip: Vec3::new(g.center(z) + (a + b) * 0.5, g.level(z), z),
            drop_m: l.height,
            direction: Vec2::NEG_Y,
            width: b - a,
            speed: l.speed * if i == 0 { 1. } else { 0.72 },
            seed: seed + i as u32,
        })
}

pub(super) fn prepare(
    land: &Continent,
    g: Grove,
) -> EngineResult<(Vec<StillWater>, Vec<PreparedFall>)> {
    let [_, _, z] = g.origin;
    let mut start = z + MOUTH;
    let mut pools = Vec::new();
    let mut falls = Vec::new();
    for (i, drop) in FALLS.into_iter().map(Some).chain([None]).enumerate() {
        let end = z + drop.map_or(SOURCE, |l| l.z);
        let mid = 0.5 * (start + end);
        // A pool follows the whole bend, even between two narrow lips.
        let (mut west, mut east) = (g.center(end), g.center(end));
        for j in 0..(end - start).ceil() as usize {
            let at = g.center(start + j as f32);
            west = west.min(at);
            east = east.max(at);
        }
        let pool = StillWater::fill(
            g.level(start),
            Vec2::new(west - 40., start),
            Vec2::new(east + 40., end),
            1.,
            |x, z| Some(land.height(x, z)),
        )?
        .joined_to(Vec2::new(g.center(mid), mid));
        let mut wakes = Vec::new();
        if let Some(l) = drop {
            for fall in sheets(g, l, 300 + i as u32 * 53) {
                wakes.push(fall.plunge_flow(&pool)?);
                falls.push(fall.prepare()?);
            }
        }
        pools.push(pool.with_surface_flow(|p| {
            let draw = if i > 0 {
                (1. - (p.y - start) / 16.).max(0.)
            } else {
                0.
            };
            let mut velocity =
                Vec2::new(g.center(p.y - 0.5) - g.center(p.y + 0.5), -1.) * (0.73 + 1.48 * draw);
            let mut foam = 0.55 * draw * draw;
            for wake in &wakes {
                let (jet, f) = wake(p);
                velocity = velocity.lerp(jet, f);
                foam = foam.max(f);
            }
            (velocity, foam)
        })?);
        start = end + 1.;
    }
    Ok((pools, falls))
}
