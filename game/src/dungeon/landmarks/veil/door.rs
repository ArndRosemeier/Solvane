//! The near end of the realm: the ring of ice one comes out of, and the
//! chains of tide, storm and stone that run from Ysmere's hands into the
//! haze. The fourth, of flame, is the way to go.
use super::*;
use crate::dungeon::landmarks::blocks::block;
use crate::dungeon::landmarks::forms::shard;

/// Half across the ring, and how high its middle stands over the sill.
const RING_M: f32 = 5.6;
const MIDDLE_M: f32 = 5.;
/// The chains bow this far up on their way, so that one can walk under them.
const HIGH_M: f32 = 30.;

/// Where a chain begins in one of Ysmere's fists: -1 her right, 1 her left.
pub(super) fn hand(realm: &Realm, side: f32) -> Vec3 {
    let wrist = crate::realm::hand(realm.keeper, side);
    wrist + (wrist - Vec3::from_array(realm.keeper.at)).with_y(0.).normalize() * 0.05 - Y * 0.07
}

pub(super) fn raise(w: &Warren, realm: &Realm, batches: &mut Batch, lamps: &mut Vec<Lamp>, solids: &mut Stops) -> EngineResult<()> {
    let mut rng = Rng::new(w.file().seed ^ 0x1CE);
    ring(realm, &mut rng, batches, lamps, solids)?;
    let [x, z] = realm.at;
    let far = |dx: f32, y: f32, dz: f32| v(x + dx, y, z + dz);
    // Tide is wet, and things have grown on it.
    grown(hand(realm, -1.) - Y * 0.05, far(-352., 66., 236.), rgb(112, 132, 112), Some(rgb(206, 200, 176)), &mut rng, batches)?;
    // Stone, the patient one.
    grown(hand(realm, 1.) - Y * 0.05, far(336., 62., 262.), rgb(176, 170, 164), None, &mut rng, batches)?;
    storm(hand(realm, 1.), far(372., 128., 96.), &mut rng, batches)
}

/// A ring of ice blocks, broken at the top, with the light of the other
/// side in its cracks.
fn ring(realm: &Realm, rng: &mut Rng, batches: &mut Batch, lamps: &mut Vec<Lamp>, solids: &mut Stops) -> EngineResult<()> {
    let end = realm.back;
    let at = Place::new(end.at[0], end.at[1], end.at[2]).with_yaw_deg(end.yaw_deg);
    let mut m = Casting::default();
    let (mid, back) = (Y * MIDDLE_M, -Z * 1.1);
    for i in 0..26 {
        let a = TAU * i as f32 / 26.;
        // Two blocks near the top are gone and their neighbours hang loose.
        if (5..=6).contains(&i) {
            continue;
        }
        let loose = if (4..=8).contains(&i) { rng.range([0.1, 0.45]) } else { 0. };
        let d = X * (a + loose * 0.1).cos() + Y * (a + loose * 0.1).sin();
        let out = d * (RING_M + loose) + back + Z * rng.range([-0.12, 0.12]);
        let tall = rng.range([0.62, 0.95]);
        block(&mut m.enamel, mid + out, [d, v(-d.y, d.x, 0.), Z], v(tall, 0.68, rng.range([0.7, 1.])), 0.16, rng, rgb(186, 214, 238))?;
        if i % 2 == 0 {
            shard(&mut m.light, mid + back + d * (RING_M - 0.5) + Z * 0.3, mid + back + d * rng.range([4., 4.7]) + Z * 0.25, 0.16, rgb(120, 190, 255))?;
        }
    }
    // What fell off it lies at its feet.
    for k in 0..9 {
        let x = if k % 2 == 0 { -1. } else { 1. } * rng.range([3.4, 7.]);
        let s = rng.range([0.2, 0.6]);
        let d = Vec2::from_angle(rng.range([0., TAU]));
        block(&mut m.enamel, v(x, s * 0.35, rng.range([-1.6, 1.4])), [v(d.x, 0., d.y), Y, v(-d.y, 0., d.x)], v(s, s * 0.6, s * 0.8), 0.14, rng, rgb(170, 200, 228))?;
    }
    for side in BOTH {
        m.stops.push((v(side * (RING_M + 0.2), MIDDLE_M, -1.1), v(1.2, MIDDLE_M, 0.9)));
    }
    m.lamps.push((mid + Z * 2., rgb(128, 190, 255), 16., 18.));
    crate::dungeon::landmarks::finish::old_ice()?.apply_triplanar(&mut m.enamel)?;
    m.publish(vec![at], batches, lamps, solids)
}

fn tinted(m: &mut Mesh, mid: Vec3, axes: [Vec3; 2], half: f32, tint: Color) -> EngineResult<()> {
    let mut one = Mesh::new();
    link(&mut one, mid, axes, half, 1.)?;
    one.paint_all(tint);
    m.append_translated(&one, Vec3::ZERO)
}

/// A chain of stone, with what the sea leaves on such things.
fn grown(from: Vec3, to: Vec3, tint: Color, crust: Option<Color>, rng: &mut Rng, batches: &mut Batch) -> EngineResult<()> {
    let mut m = Mesh::new();
    chain(&mut m, from, to, HIGH_M, |m, mid, axes, half| {
        tinted(m, mid, axes, half, dimmed(tint, rng.range([0.7, 1.])))?;
        let Some(crust) = crust.filter(|_| half > 0.5) else { return Ok(()) };
        for _ in 0..7 {
            let round = Quat::from_axis_angle(axes[0], rng.range([0., TAU])) * axes[1];
            let s = half * rng.range([0.05, 0.13]);
            let c = mid + axes[1] * half * 0.42 * rng.f32().round().mul_add(2., -1.) + axes[0] * half * rng.range([-0.5, 0.5]) + round * half * 0.16;
            let side = round.any_orthonormal_vector();
            block(m, c, [side, round, side.cross(round)], v(s, s * 0.9, s), s * 0.4, rng, crust)?;
        }
        Ok(())
    })?;
    stone_of(STONE, 2.2, &mut m)?;
    batches.push((m.prepare(), vec![Place::new(from.x, from.y, from.z)]));
    Ok(())
}

/// Silver, and it bites: small lightnings stand about its links.
fn storm(from: Vec3, to: Vec3, rng: &mut Rng, batches: &mut Batch) -> EngineResult<()> {
    let (mut metal, mut sparks) = (Mesh::new(), Mesh::new());
    chain(&mut metal, from, to, HIGH_M * 1.4, |m, mid, axes, half| {
        tinted(m, mid, axes, half, rgb(196, 204, 222))?;
        for _ in 0..2 {
            let out = Quat::from_axis_angle(axes[0], rng.range([0., TAU])) * axes[1];
            let mut a = mid + out * half * 0.5 + axes[0] * half * rng.range([-0.7, 0.7]);
            for _ in 0..5 {
                let b = a + (out * rng.range([-0.1, 0.34]) + axes[0] * rng.range([-0.4, 0.4]) + Y * rng.range([-0.2, 0.3])) * half;
                bolt(&mut sparks, a, b, half * 0.009)?;
                a = b;
            }
        }
        Ok(())
    })?;
    metal.set_surface_material(SurfaceMaterial { roughness: 0.32, metallic: 0.9, ..Default::default() });
    sparks.set_surface_material(glow(3.4));
    let at = Place::new(from.x, from.y, from.z);
    batches.push((metal.prepare(), vec![at]));
    batches.push((sparks.prepare(), vec![at]));
    Ok(())
}

/// Three sides from `a` to `b`.
fn bolt(m: &mut Mesh, a: Vec3, b: Vec3, r: f32) -> EngineResult<()> {
    let along = (b - a).normalize();
    let side = along.any_orthonormal_vector();
    let other = along.cross(side);
    let white = rgb(214, 230, 255);
    let mut round = |c: Vec3| {
        [0f32, 1., 2.].map(|k| {
            let (sin, cos) = (TAU * k / 3.).sin_cos();
            let id = m.add_point(c + (side * cos + other * sin) * r)?;
            m.set_point_color(id, white)?;
            EngineResult::Ok(id)
        })
    };
    let ([a, b, c], [d, e, f]) = (round(a), round(b));
    let (low, high) = ([a?, b?, c?], [d?, e?, f?]);
    for k in 0..3 {
        let l = (k + 1) % 3;
        m.add_quad(low[k], low[l], high[l], high[k])?;
    }
    Ok(())
}
