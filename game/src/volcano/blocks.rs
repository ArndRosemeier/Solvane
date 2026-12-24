//! What lava carries and drops: broken blocks of black rock along its banks,
//! and a steep heap of them where a tongue has come to a stop.
use super::sheet::Sheet;
use crate::dungeon::landmarks::hewn::{block, stone_of, SPLIT};
use engine::prelude::*;
use solvane_areas::continent::{
    volcano::{Flow, Volcano},
    Continent,
};
use solvane_areas::noise::Rng;
use solvane_base::flat;

/// Points of a flow whose blocks make one mesh.
const PIECE: usize = 20;
/// Blocks at each point of a flow, and round its front.
const EACH: usize = 5;
const FRONT: usize = 340;

pub fn prepare(land: &Continent, v: &Volcano) -> EngineResult<Vec<Sheet>> {
    let mut rng = Rng::new(0xB10C_5EED);
    let mut out = vec![];
    for f in &v.flows {
        for from in (0..f.points.len()).step_by(PIECE) {
            let to = (from + PIECE).min(f.points.len());
            let mid = &f.points[(from + to) / 2];
            let at = Vec3::new(mid.at[0], mid.y, mid.at[1]);
            let mut m = Mesh::new();
            for i in from.max(1)..to {
                beside(&mut m, land, f, i, at, &mut rng)?;
            }
            if to == f.points.len() && !f.sea {
                front(&mut m, land, f, at, &mut rng)?;
            }
            stone_of("basalt_face", 2.4, &mut m)?;
            out.push(Sheet {
                mesh: m.prepare(),
                at,
            });
        }
    }
    Ok(out)
}

/// One block that lies at `xz`, sunk by half: the banks are steep.
fn drop(
    m: &mut Mesh,
    land: &Continent,
    xz: Vec2,
    size: f32,
    at: Vec3,
    rng: &mut Rng,
) -> EngineResult<()> {
    if land.lava_at(xz.x, xz.y).is_some() {
        return Ok(());
    }
    let half = Vec3::new(
        rng.range([0.6, 1.3]),
        rng.range([0.45, 0.85]),
        rng.range([0.6, 1.1]),
    ) * size
        * 0.5;
    let q = Quat::from_rotation_y(rng.range([0.0, 6.28]))
        * Quat::from_rotation_x(rng.range([-0.55, 0.55]))
        * Quat::from_rotation_z(rng.range([-0.4, 0.4]));
    let shade = rgb(46, 42, 44).lerp(rgb(92, 82, 80), rng.f32());
    let foot = Vec3::new(xz.x, land.drawn_height(xz.x, xz.y) + half.y * 0.05, xz.y) - at;
    block(
        m,
        foot,
        [Vec3::X, Vec3::Y, Vec3::Z].map(|a| q * a),
        half,
        shade,
        SPLIT,
        rng,
    )
}

/// Both banks at point `i`.
fn beside(
    m: &mut Mesh,
    land: &Continent,
    f: &Flow,
    i: usize,
    at: Vec3,
    rng: &mut Rng,
) -> EngineResult<()> {
    let (a, b) = (&f.points[i - 1], &f.points[i]);
    let along = (Vec2::from(b.at) - Vec2::from(a.at)).normalize_or(Vec2::Y);
    let right = Vec2::new(along.y, -along.x);
    // The farther down, the cooler and the more of it has broken.
    let down = i as f32 / f.points.len() as f32;
    for k in 0..EACH {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let off = b.half_m * rng.range([0.95, 1.3]) + 6.0 * rng.f32().powi(2);
        let xz = Vec2::from(b.at) + right * side * off + along * rng.range([-2.0, 2.0]);
        let size = 0.35 + (0.7 + 1.5 * down) * rng.f32().powi(2);
        drop(m, land, xz, size, at, rng)?;
    }
    Ok(())
}

/// The heap round a tongue's end.
fn front(m: &mut Mesh, land: &Continent, f: &Flow, at: Vec3, rng: &mut Rng) -> EngineResult<()> {
    let [.., a, b] = f.points.as_slice() else {
        return Ok(());
    };
    let on = flat::yaw_to(a.at, b.at);
    for _ in 0..FRONT {
        let yaw = on + rng.range([-110.0, 110.0]);
        let off = b.half_m * rng.range([0.9, 1.2]) + 11.0 * rng.f32().powf(1.5);
        let xz = Vec2::from(b.at) + Vec2::from(flat::toward(yaw)) * off;
        drop(m, land, xz, 0.5 + 2.7 * rng.f32().powi(2), at, rng)?;
    }
    Ok(())
}
