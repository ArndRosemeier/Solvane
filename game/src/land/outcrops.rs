//! Large, solid facets where the smooth terrain would otherwise round
//! over a crag. Build only on steep high ground, once on its tile worker.
//! An entire tile shares one mesh per rock material, including collision.
use super::fracture::split;
use engine::{prelude::*, stream::Tile};
use solvane_areas::{
    continent::Continent,
    noise::{hash3, Rng},
    recipes::{CLIFF, ROLES},
};
use std::{collections::BTreeMap, sync::Arc};

const SPACING: f32 = 14.;
const REACH: f32 = 17.;

/// The owner is the tile containing the foot. The same lattice works at
/// negative map coordinates and survives a change of streaming tile size.
pub fn stream(
    land: &Continent,
    tile: &mut Tile,
    roles: &[Option<[usize; ROLES]>],
    layers: &[Arc<TextureLayer>],
    reserved: impl Fn(f32, f32) -> bool,
) -> EngineResult<()> {
    if layers.is_empty() {
        return Ok(());
    }
    let mut groups = BTreeMap::new();
    let origin = tile.centre();
    let start = (tile.min() / SPACING).floor().as_i64vec2();
    let end = (tile.max() / SPACING).ceil().as_i64vec2();
    for i in start.x..end.x {
        for j in start.y..end.y {
            let mut rng = Rng::new(hash3(land.map.seed ^ 0xcaff, i, j));
            let x = (i as f32 + rng.range([0.11, 0.89])) * SPACING;
            let z = (j as f32 + rng.range([0.11, 0.89])) * SPACING;
            if !tile.contains(x, z) {
                continue;
            }
            let region = land.scatter_region(x, z);
            let Some(indices) = roles.get(region).copied().flatten() else {
                continue;
            };
            let Some(foot) = land
                .recipes
                .recipes
                .get(region)
                .and_then(Option::as_ref)
                .and_then(|r| r.relief.as_ref()?.crag_foot())
            else {
                continue;
            };
            let Some(face) = survey(land, x, z, foot) else {
                continue;
            };
            if !clear(land, x, z, &reserved) {
                continue;
            }
            let centre = Vec3::new(x - origin.x, face.y, z - origin.y);
            let mesh = groups.entry(indices[CLIFF]).or_insert_with(Mesh::new);
            cluster(mesh, &mut rng, centre, face)?;
        }
    }
    for (layer, mut mesh) in groups {
        layers[layer].apply_uv(&mut mesh)?;
        mesh.set_surface_material(SurfaceMaterial::STONE.with_seed(159.));
        mesh.set_growth(Growth {
            moss: 0.12,
            lichen: 0.36,
            stains: 0.74,
        })?;
        tile.spawn_solid(mesh, Place::new(origin.x, 0., origin.y));
    }
    Ok(())
}

struct Face {
    y: f32,
    uphill: Vec3,
    grade: f32,
}

fn survey(c: &Continent, x: f32, z: f32, foot: f32) -> Option<Face> {
    let y = c.height(x, z);
    if y < foot || c.patch_at(x, z).is_some() {
        return None;
    }
    let g = Vec3::new(
        c.height(x + 5., z) - c.height(x - 5., z),
        0.,
        c.height(x, z + 5.) - c.height(x, z - 5.),
    ) / 10.;
    let grade = g.length();
    if grade < 0.83 {
        return None;
    }
    Some(Face {
        y,
        uphill: g / grade,
        grade,
    })
}

// Keep the full horizontal extent off roads, water and settlements. Test
// the footprint against smaller reserved sites too, before emitting a mesh.
pub(super) fn clear(c: &Continent, x: f32, z: f32, reserved: &impl Fn(f32, f32) -> bool) -> bool {
    if c.road_at(x, z)
        .is_some_and(|r| r.distance < REACH + r.width_m * 0.5)
        || c.river_at(x, z)
            .is_some_and(|r| r.distance < REACH + r.width_m * 0.5)
        || c.gate_ease(x, z) > 0.
        || c.map.places.iter().any(|p| {
            let r = p.footprint_m.unwrap_or(0.) + REACH;
            (x - p.at[0]).powi(2) + (z - p.at[1]).powi(2) < r * r
        })
    {
        return false;
    }
    for u in [-12., 0., 12.] {
        for v in [-12., 0., 12.] {
            let (a, b) = (x + u, z + v);
            if reserved(a, b)
                || c.patch_at(a, b).is_some()
                || c.holds.iter().any(|h| h.contains(a, b))
                || c.groves.iter().any(|g| g.contains(a, b))
                || c.dungeons.iter().any(|w| w.covers(a, b))
                || c.water_level(a, b).is_some()
            {
                return false;
            }
        }
    }
    true
}

fn cluster(mesh: &mut Mesh, rng: &mut Rng, centre: Vec3, face: Face) -> EngineResult<()> {
    let right = Vec3::Y.cross(face.uphill);
    let local = |p: Vec3| right * p.x + Vec3::Y * p.y + face.uphill * p.z;
    let rise = (face.grade * 7.5).clamp(6., 19.);
    for side in [0., -1., 1.] {
        let foot = Vec3::new(side * 4.4, -rise - 4., rng.range([-1.8, 1.8]));
        let height = rise + 4. + rise * rng.range([0.48, 1.18]);
        let size = Vec3::new(if side == 0. { 6. } else { 4. }, height, 5.);
        let mut slab = split(rng, foot, size, Vec3::new(-1.4, 0., 2.2));
        for pt in slab.rings.iter_mut().flatten() {
            *pt = centre + local(*pt);
        }
        slab.grain = local(slab.grain);
        slab.draw(mesh)?;
    }
    Ok(())
}

#[test]
fn clusters_stay_within_their_clearance_and_straddle_the_ground() -> EngineResult<()> {
    for k in 0..8 {
        let mut mesh = Mesh::new();
        let angle = k as f32 * 0.78;
        let uphill = Vec3::new(angle.sin(), 0., angle.cos());
        let face = Face {
            y: 0.,
            uphill,
            grade: 0.85 + k as f32 * 0.4,
        };
        cluster(&mut mesh, &mut Rng::new(k), Vec3::ZERO, face)?;
        let model = mesh.build();
        for p in &model.positions {
            assert!(p.is_finite() && p.with_y(0.).length() < REACH);
        }
        assert!(model.positions.iter().any(|p| p.y < -8.));
        assert!(model.positions.iter().any(|p| p.y > 2.));
    }
    Ok(())
}
