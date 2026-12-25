//! The Veil of Flame: black bridges of basalt columns over a lake of gold,
//! and the one gold chain that leads from the gate to the anvil. Down is not
//! where it was here: the chain hangs upward.
use super::forms::dimmed;
use super::hewn::stone_of;
use super::*;
use crate::volcano::{put, quads, skin};
use solvane_areas::dungeon::{Crossing, Realm};
use solvane_areas::noise::Rng;

mod city;

/// Half across a column of basalt, and from column to column in a row.
const COLUMN_M: f32 = 0.6;
const APART_M: f32 = COLUMN_M * 1.75;
/// From pier to pier, about, and how wide a pier stands.
const BAY_M: f32 = 23.;
const PIER_HALF_M: f32 = 1.9;
/// How thick the crown of an arch is, and how far below it the arch springs.
const CROWN_M: f32 = 1.5;
const RISE_M: f32 = 12.;
/// A link of the great chain, half as long as this.
const LINK_M: f32 = 4.4;
const CHAIN_UP_M: f32 = 27.;

fn basalt() -> Color {
    rgb(236, 226, 248)
}

/// How the gold is drawn: the lava's own surface, poured of another metal.
fn gold_skin(name: &str, glow: f32, look: [f32; 3]) -> CustomMaterial {
    skin(name, glow, look).param(1, [1., 0., 0., 0.])
}

pub(super) fn prepare(w: &Warren, batches: &mut Batch, solids: &mut Stops) -> EngineResult<Art> {
    let realm = w.realm().ok_or_else(|| bad("the Veil of Flame is a realm"))?;
    let mut art = Art::default();
    art.live.push(lake(realm)?);
    let room = |id: &str| w.chamber_spot(id, [0.; 2]).map(|(p, _)| Vec3::from_array(p)).map_err(bad);
    clad(w, realm, batches)?;
    art.live.push(city::raise(w, realm, batches, solids)?);
    art.live.push(chain(room("threshold")? + v(0., 1.3, 5.), room("anchor")? + Y * 4.)?);
    Ok(art)
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The whole lake, out under the feet of the mountains.
fn lake(realm: &Realm) -> EngineResult<Live> {
    const ROUND: usize = 72;
    const RINGS: usize = 20;
    let mut m = Mesh::new();
    let rows = (0..=RINGS)
        .map(|r| {
            let out = (realm.ring_m * r as f32 / RINGS as f32).max(0.5);
            let spot = |k: usize| Vec2::from_angle(-TAU * (k % ROUND) as f32 / ROUND as f32) * out;
            (0..=ROUND).map(|k| put(&mut m, v(spot(k).x, 0., spot(k).y), spot(k), [0.9, 0., 0.])).collect()
        })
        .collect::<EngineResult<Vec<Vec<_>>>>()?;
    quads(&mut m, &rows)?;
    let [x, z] = realm.at;
    Ok(Live {
        mesh: m.prepare(),
        at: Place::new(x, realm.lava_m, z),
        name: "gold lake",
        material: gold_skin("gold lake", 2.6, [16., 1., 0.75]),
    })
}

/// From a pair of hands to the anvil: links that grow from a finger's length
/// to a wagon's, rising in a bow over the city.
fn chain(from: Vec3, to: Vec3) -> EngineResult<Live> {
    let long = from.distance(to);
    let at = |s: f32| {
        let t = (s / long).clamp(0., 1.);
        (to - from) * t + Y * CHAIN_UP_M * 4. * t * (1. - t)
    };
    let mut m = Mesh::new();
    let (mut s, mut half, mut k) = (0., 0.16, 0);
    while s < long {
        let (a, b) = (at(s), at(s + half * 1.5));
        let run = (b - a).normalize();
        let side = run.cross(Y).normalize();
        let up = side.cross(run);
        // Each link stands square to the last.
        let lean = if k % 2 == 0 { side + up * 0.25 } else { up - side * 0.25 }.normalize();
        link(&mut m, (a + b) * 0.5, [run, lean], half)?;
        s += half * 1.5;
        half = (half * 1.13).min(LINK_M);
        k += 1;
    }
    Ok(Live {
        mesh: m.prepare(),
        at: Place::new(from.x, from.y, from.z),
        name: "gold chain",
        material: gold_skin("gold chain", 2.4, [2.6, 0., 0.45]),
    })
}

/// A long ring: two straight sides and two round ends.
fn link(m: &mut Mesh, mid: Vec3, [run, wide]: [Vec3; 2], half: f32) -> EngineResult<()> {
    const ROUND: usize = 28;
    const SIDES: usize = 8;
    let (r, thick) = (half * 0.42, half * 0.17);
    let through = run.cross(wide);
    let mut rows = Vec::with_capacity(ROUND + 1);
    let mut down = 0.;
    for i in 0..=ROUND {
        let (sin, cos) = (TAU * (i % ROUND) as f32 / ROUND as f32).sin_cos();
        let out = run * cos + wide * sin;
        let c = mid + out * r + run * cos.signum() * (half - r - thick);
        let row = (0..=SIDES).map(|j| {
            let n = Vec2::from_angle(TAU * (j % SIDES) as f32 / SIDES as f32);
            let n = out * n.x + through * n.y;
            let id = put(m, c + n * thick, Vec2::new(thick * TAU * j as f32 / SIDES as f32, down), [0.8, 0., 0.05])?;
            m.set_point_normal(id, n)?;
            Ok(id)
        });
        rows.push(row.collect::<EngineResult<Vec<_>>>()?);
        down += half * 4.4 / ROUND as f32;
    }
    quads(m, &rows)
}

/// A column of basalt from `foot` up to the height `top`, six-sided, its
/// upper edge broken all round.
pub(super) fn column(m: &mut Mesh, foot: Vec3, top: f32, r: f32, color: Color, rng: &mut Rng) -> EngineResult<()> {
    let turn = rng.range([-0.09, 0.09]);
    let tilt = Vec2::new(rng.range([-0.03, 0.03]), rng.range([-0.03, 0.03]));
    let mut ring = |r: f32, y: f32, color: Color| {
        (0..6)
            .map(|k| {
                let d = Vec2::from_angle(turn + TAU * (k as f32 + 0.5) / 6.) * r;
                let id = m.add_point(v(foot.x + d.x, y + d.dot(tilt), foot.z + d.y))?;
                m.set_point_color(id, color)?;
                Ok(id)
            })
            .collect::<EngineResult<Vec<_>>>()
    };
    let chip = rng.range([0.03, 0.1]).min(r * 0.3);
    let rings = [ring(r, foot.y, color)?, ring(r, top - chip, color)?, ring(r - chip, top, color)?];
    for w in rings.windows(2) {
        for k in 0..6 {
            let l = (k + 1) % 6;
            m.add_quad(w[0][l], w[0][k], w[1][k], w[1][l])?;
        }
    }
    for (ring, up) in [(&rings[0], false), (&rings[2], true)] {
        for k in 1..5 {
            let (a, b) = if up { (k + 1, k) } else { (k, k + 1) };
            m.add_triangle(ring[0], ring[a], ring[b])?;
        }
    }
    Ok(())
}

/// Columns stand up the sides of the crags and the feet of the mountains, in
/// steps, wherever no way of the dungeon has shaped the ground.
fn clad(w: &Warren, realm: &Realm, batches: &mut Batch) -> EngineResult<()> {
    const PARTS: usize = 8;
    let seed = w.file().seed;
    let mut parts: Vec<Mesh> = (0..PARTS).map(|_| Mesh::new()).collect();
    let mut rng = Rng::new(seed ^ 0xBA5A);
    let bare = |x: f32, z: f32| {
        let kept = [[0., 0.], [2.6, 0.], [-2.6, 0.], [0., 2.6], [0., -2.6]].iter().all(|d| {
            let (x, z) = (x + d[0], z + d[1]);
            (w.realm_height(x, z)).is_some_and(|h| (h - realm.height(seed, x, z)).abs() < 0.05)
        });
        let under_way = w.file().crossings.iter().any(|c| {
            let (a, b) = (Vec3::from_array(c.from), Vec3::from_array(c.to));
            let t = ((v(x, a.y, z) - a).dot(b - a) / (b - a).length_squared()).clamp(-0.08, 1.08);
            flat::dist(a + (b - a) * t, [x, z]) < c.width_m * 0.5 + 3.
        });
        kept && !under_way
    };
    // Slim ones on the crags near by, stout ones on the mountains' feet.
    for (r, shore) in [(1.3, false), (3.1, true)] {
        let (across, down) = (r * 1.75, r * 1.52);
        let reach = if shore { realm.ring_m } else { realm.basin_m };
        let n = (reach / down) as i32;
        for (j, i) in (-n..=n).flat_map(|j| (-n..=n).map(move |i| (j, i))) {
            let shift = if j % 2 == 0 { 0. } else { across * 0.5 };
            let (dx, dz) = (i as f32 * across + shift, j as f32 * down);
            let away = dx.hypot(dz);
            let (x, z) = (realm.at[0] + dx, realm.at[1] + dz);
            let crag = realm.crags.iter().any(|c| flat::dist(c.at, [x, z]) < c.radius_m * 1.5 + 26.);
            if away > reach || crag == shore || shore && away < realm.basin_m - 50. || rng.f32() < 0.06 {
                continue;
            }
            let h = realm.height(seed, x, z);
            let near = |d: f32| realm.height(seed, x + d, z).max(realm.height(seed, x, z + d));
            let fall = (near(r * 1.5) - near(-r * 1.5)).abs().max((h - realm.height(seed, x - r, z - r)).abs());
            if h < realm.lava_m - 4. || shore && h > realm.lava_m + 46. || fall < r * 1.1 || !bare(x, z) {
                continue;
            }
            let top = h + rng.range([0.1, 1.9]) * r;
            let part = ((dz.atan2(dx) / TAU + 0.5) * PARTS as f32) as usize % PARTS;
            let shade = dimmed(basalt(), rng.range([0.5, 1.]));
            column(&mut parts[part], v(dx, h - fall * 1.5 - 4. * r, dz), top, r, shade, &mut rng)?;
        }
    }
    for mut m in parts {
        stone_of("basalt_face", 3.1, &mut m)?;
        batches.push((m.prepare(), vec![Place::new(realm.at[0], 0., realm.at[1])]));
    }
    Ok(())
}

/// Where the underside of a bridge lies `x` metres from its middle: arches
/// from pier to pier, and the piers down to `deep`.
fn underside(x: f32, long: f32, deep: f32) -> f32 {
    let bays = (long / BAY_M).round().max(1.);
    let bay = long / bays;
    let u = ((x + long * 0.5) / bay).rem_euclid(1.) - 0.5;
    let clear = bay * 0.5 - PIER_HALF_M;
    let t = (u * bay).abs() / clear;
    if t >= 1. {
        return -deep;
    }
    -CROWN_M - RISE_M * (1. - (1. - t * t).sqrt())
}

/// A bridge laid of columns standing side by side: their heads are its
/// paving, the outer ones its parapet, and their broken feet its arches.
pub(super) fn bridge(w: &Warren, span: &Crossing, batches: &mut Batch, solids: &mut Stops) -> EngineResult<()> {
    let realm = w.realm().ok_or_else(|| bad("a bridge of columns stands in a realm"))?;
    let (a, b) = (Vec3::from_array(span.from), Vec3::from_array(span.to));
    let mid = (a + b) * 0.5;
    let place = Place::new(mid.x, mid.y, mid.z).with_yaw_deg(flat::yaw_along_x(b - a));
    let (long, wide) = (span.length(), span.width_m);
    let deep = a.y - realm.lava_m + 4.;
    let mut rng = Rng::new(w.file().seed ^ long.to_bits() as u64);
    let mut stone = Mesh::new();
    let step = COLUMN_M * 1.52;
    let rows = (wide * 0.5 / step).ceil() as i32 + 1;
    for j in -rows..=rows {
        let z = j as f32 * step;
        let shift = if j % 2 == 0 { 0. } else { APART_M * 0.5 };
        let n = (long / APART_M) as i32 + 1;
        for i in -(n / 2)..=n / 2 {
            let x = i as f32 * APART_M + shift;
            if x.abs() > long * 0.5 + 0.4 {
                continue;
            }
            let edge = j.abs() == rows;
            let top = match (edge, rng.f32()) {
                (true, k) if k < 0.16 => rng.range([-0.5, 0.25]),
                (true, _) => rng.range([0.7, 1.2]),
                _ => rng.range([-0.035, 0.005]),
            };
            let low = underside(x, long, deep) + rng.range([-0.5, 0.5]);
            let shade = dimmed(basalt(), rng.range([0.62, 1.12]));
            column(&mut stone, v(x, low, z), top, COLUMN_M, shade, &mut rng)?;
            // The piers widen downward, sheaf by sheaf.
            if edge && low < -deep + 1. {
                for out in 1..=3 {
                    let z = z + j.signum() as f32 * step * out as f32;
                    let top = -6. * out as f32 - rng.range([0., 5.]);
                    let shade = dimmed(basalt(), rng.range([0.55, 1.]));
                    column(&mut stone, v(x + APART_M * 0.5 * (out % 2) as f32, low, z), top, COLUMN_M, shade, &mut rng)?;
                }
            }
        }
    }
    stone_of("basalt_face", 2.6, &mut stone)?;
    batches.push((stone.prepare(), vec![place]));
    let world = |p: Vec3| Place { position: place.to_matrix().transform_point3(p), ..place };
    solids.push((world(-Y * 0.6), v(long * 0.5, 0.6, wide * 0.5 + 0.8)));
    for s in BOTH {
        solids.push((world(v(0., 0.5, s * rows as f32 * step)), v(long * 0.5, 0.6, COLUMN_M * 0.9)));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_is_closed_and_looks_out() {
        let mut m = Mesh::new();
        column(&mut m, v(1., -3., 2.), 0., 0.6, basalt(), &mut Rng::new(4)).unwrap();
        assert!(volume(&m) > 2.);
        assert!(engine::inside_out::find(&m.build()).is_empty());
    }

    /// Thick at the crown, open between the piers, and a pier at both ends.
    #[test]
    fn a_bridge_stands_on_piers_and_opens_between_them() {
        let low = |x: f32| underside(x, 57., 44.);
        assert!((low(0.) + CROWN_M).abs() < 0.01);
        assert_eq!([low(-28.4), low(28.4), low(9.5)], [-44.; 3]);
        assert!(low(5.) < low(0.) && low(5.) > -CROWN_M - RISE_M);
    }
}
