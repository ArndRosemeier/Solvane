//! Slabs of a hard bed jutting out over the riser of a ledge (recipe
//! `relief.rugged.slabs`): the "slabs sticking out" of a rugged hillside
//! (Arnd, 2026-12-20). The ledges themselves are the land's own shape
//! (`continent::rugged`); a slab is solid rock laid on the lip, its top
//! level with the shelf behind it and its edge standing out over the drop,
//! so it casts a real shadow and a walker can stand on it.
//!
//! Built on the tile worker; one mesh per rock material per tile, with
//! collision. The lattice is the world's, so a slab is the same whichever
//! tile streams it, at any tile size.
use super::{
    fracture::{Light, Slab, Span, Wash},
    outcrops::clear,
};
use engine::{prelude::*, stream::Tile};
use solvane_areas::{
    continent::Continent,
    noise::{hash3, Rng},
    recipes::{CLIFF, ROLES},
};
use std::{collections::BTreeMap, sync::Arc};

/// Lattice spacing of the places a slab may stand, metres.
const SPACING: f32 = 15.;
/// Rise per metre where the ground counts as a riser (rock standing in
/// it), and where it counts as the shelf above.
const RISER: f32 = 0.95;
const SHELF: f32 = 0.45;
/// The least drop under a lip worth a slab, metres.
const LEAST_DROP_M: f32 = 1.6;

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
            let mut rng = Rng::new(hash3(land.map.seed ^ 0x51AB_5ED6, i, j));
            let x = (i as f32 + rng.range([0.1, 0.9])) * SPACING;
            let z = (j as f32 + rng.range([0.1, 0.9])) * SPACING;
            if !tile.contains(x, z) {
                continue;
            }
            let Some((rock, spec)) = land.bedrock_at(x, z) else {
                continue;
            };
            if rock < 0.35 || !rng.chance(spec.slabs * rock) {
                continue;
            }
            let Some(indices) = roles.get(land.scatter_region(x, z)).copied().flatten() else {
                continue;
            };
            let Some(lip) = find_lip(land, x, z) else {
                continue;
            };
            if !clear(land, lip.at.x, lip.at.z, &reserved) {
                continue;
            }
            let corner = Vec3::new(origin.x, 0., origin.y);
            let ground = |p: Vec3| land.drawn_height(p.x + corner.x, p.z + corner.z);
            // A lip that bends away carries a shorter one, or none.
            let slab = [1., 0.7, 0.45].into_iter().find_map(|long| {
                let slab = plate(&mut rng.clone(), lip.at - corner, lip.out, spec.bed_m, long);
                carried(&slab, ground).then_some(slab)
            });
            if let Some(slab) = slab {
                slab.draw(groups.entry(indices[CLIFF]).or_insert_with(Mesh::new))?;
            }
        }
    }
    for (layer, mut mesh) in groups {
        layers[layer].apply_uv(&mut mesh)?;
        mesh.set_surface_material(SurfaceMaterial::STONE.with_seed(163.));
        mesh.set_growth(Growth {
            moss: 0.18,
            lichen: 0.4,
            stains: 0.6,
        })?;
        tile.spawn_solid(mesh, Place::new(origin.x, 0., origin.y));
    }
    Ok(())
}

/// The top of a riser: where a steep face below meets the shelf above.
struct Lip {
    /// On the lip, at the ground's height there.
    at: Vec3,
    /// Level, pointing out over the drop (downhill).
    out: Vec3,
}

fn grade(c: &Continent, x: f32, z: f32) -> Vec2 {
    Vec2::new(
        c.height(x + 1., z) - c.height(x - 1., z),
        c.height(x, z + 1.) - c.height(x, z - 1.),
    ) * 0.5
}

/// From a point on a steep face, climb to its lip: the first shelf above.
fn find_lip(c: &Continent, x: f32, z: f32) -> Option<Lip> {
    let g = grade(c, x, z);
    if g.length() < RISER {
        return None;
    }
    let up = g.normalize();
    let foot = c.height(x, z);
    let mut p = Vec2::new(x, z);
    for _ in 0..16 {
        p += up * 0.5;
        if grade(c, p.x, p.y).length() < SHELF {
            let top = c.height(p.x, p.y);
            if top - foot < LEAST_DROP_M {
                return None;
            }
            return Some(Lip {
                at: Vec3::new(p.x, top, p.y),
                out: Vec3::new(-up.x, 0., -up.y),
            });
        }
    }
    None
}

/// Does the land carry a plate? Its ends and its back have to lie in the
/// shelf: on the narrow top of a hill a long one stuck out into the air on
/// both sides, a board laid over a summit (the Ironspine, 2026-12-25).
fn carried(slab: &Slab, ground: impl Fn(Vec3) -> f32) -> bool {
    // The corners of `plate`'s shape at its two ends and along its back.
    [0, 3, 4, 5].into_iter().all(|k| {
        let (under, top) = (slab.rings[0][k], slab.rings[2][k]);
        let land = ground(slab.rings[1][k]);
        land > under.y + 0.15 && land < top.y + 2.
    })
}

/// A plate of the bed: its top a little above the shelf, its back buried
/// in it, its front standing out past the lip. Thick as a good part of a
/// bed, as wide along the lip as a joint block (`long` is a share of that).
fn plate(rng: &mut Rng, centre: Vec3, out: Vec3, bed_m: f32, long: f32) -> Slab {
    let right = Vec3::Y.cross(out);
    let thick = (bed_m * rng.range([0.22, 0.38])).clamp(0.7, 2.4);
    let half_len = rng.range([2.4, 5.5]) * long;
    let half_depth = rng.range([2.0, 3.4]);
    // How far it stands out past the lip; the rest lies in the shelf.
    let reach = half_depth * rng.range([0.55, 0.85]);
    let tilt = rng.range([-0.12, 0.06]);
    let lift = rng.range([0.12, 0.35]);
    let shape = [
        (1., 0.),
        (rng.range([0.4, 0.8]), -1.),
        (-rng.range([0.3, 0.8]), -1.),
        (-1., 0.),
        (-rng.range([0.5, 0.9]), 1.),
        (rng.range([0.6, 0.95]), 1.),
    ];
    let middle = centre + out * (reach - half_depth);
    let mut rings = [[Vec3::ZERO; 6]; 3];
    for (k, (u, t)) in shape.into_iter().enumerate() {
        // t: -1 the front (out over the drop), 1 the back (in the shelf).
        let flat = right * (u * half_len) - out * (t * half_depth);
        let rise = -t * half_depth * tilt;
        let top = middle + flat + Vec3::Y * (lift + rise);
        // The underside is cut back: the bed broke along it.
        rings[0][k] = middle + flat * 0.82 + Vec3::Y * (lift + rise - thick);
        rings[1][k] =
            middle + flat * 1.0 + Vec3::Y * (lift + rise - thick * rng.range([0.35, 0.6]));
        rings[2][k] = top - flat * rng.range([0.03, 0.1]);
    }
    Slab {
        rings,
        wash: Wash::Light(Light::new(rng.range([0., 1.]))),
        grain: (Vec3::Y + right * tilt).normalize(),
        metres: Span::new(rng.range([0., 1.])),
    }
}

#[test]
fn a_plate_stands_out_past_its_lip_and_keeps_its_top_near_the_shelf() -> EngineResult<()> {
    for k in 0..12 {
        let a = k as f32 * 0.55;
        let out = Vec3::new(a.sin(), 0., a.cos());
        let slab = plate(&mut Rng::new(k), Vec3::ZERO, out, 6.0, 1.0);
        let tops: Vec<Vec3> = slab.rings[2].to_vec();
        // Some of it lies out over the drop, some back in the shelf.
        assert!(tops.iter().any(|p| p.dot(out) > 1.0));
        assert!(tops.iter().any(|p| p.dot(out) < -0.5));
        assert!(tops.iter().all(|p| p.y.abs() < 1.2));
        let mut mesh = Mesh::new();
        slab.draw(&mut mesh)?;
        let model = mesh.build();
        assert!(model.positions.iter().all(|p| p.is_finite()));
        // Its faces look out, whichever way its frame turns the rings.
        let corner = |i: &u32| model.positions[*i as usize];
        let room = |t: &[u32]| corner(&t[0]).dot(corner(&t[1]).cross(corner(&t[2])));
        assert!(
            model.indices.chunks(3).map(room).sum::<f32>() > 0.,
            "slab {k} is inside out"
        );
    }
    Ok(())
}

#[test]
fn a_plate_needs_the_shelf_under_its_back_and_both_its_ends() {
    for k in 0..12 {
        let slab = plate(&mut Rng::new(k), Vec3::ZERO, Vec3::X, 6.0, 1.0);
        // A level shelf behind a straight lip carries it.
        assert!(
            carried(&slab, |p| if p.x < 0. { 0. } else { -p.x * 1.5 }),
            "{k}"
        );
        // A summit falls away to both sides of it, a ridge behind it too.
        assert!(!carried(&slab, |p| -p.z.abs() * 1.5), "{k}");
        assert!(!carried(&slab, |p| -p.x.abs() * 1.5), "{k}");
    }
}
