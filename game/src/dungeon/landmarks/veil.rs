//! The Veil of Flame: black bridges of basalt columns over a lake of gold,
//! and the one gold chain that leads from the gate to the anvil. Down is not
//! where it was here: the chain hangs upward.
use std::collections::HashMap;
use super::forms::dimmed;
use super::hewn::stone_of;
use super::*;
use crate::volcano::{put, quads, skin};
use solvane_areas::dungeon::{Crossing, PieceDef, Realm, Roof};
use solvane_areas::noise::Rng;

mod city;
mod door;
mod hall;
mod heights;
mod hidden;
mod ironwork;
mod stages;
mod summit;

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

/// The quest that takes the first chain off its keeper's hand.
const FREED: &str = "the_first_chain";

/// What everything here is hewn of: basalt, cool where no gold shines.
const STONE: &str = "flame_basalt";

fn basalt() -> Color {
    rgb(172, 167, 188)
}

/// How the gold is drawn: the lava's own surface, poured of another metal.
fn gold_skin(name: &str, glow: f32, look: [f32; 3]) -> CustomMaterial {
    skin(name, glow, look).param(1, [1., 0., 0., 0.])
}

pub(super) fn prepare(w: &Warren, batches: &mut Batch, lamps: &mut Vec<Lamp>, solids: &mut Stops) -> EngineResult<Art> {
    let realm = w.realm().ok_or_else(|| bad("the Veil of Flame is a realm"))?;
    let mut art = Art::default();
    art.live.push(lake(realm, w.file().seed)?);
    let room = |id: &str| w.chamber_spot(id, [0.; 2]).map(|(p, _)| Vec3::from_array(p)).map_err(bad);
    let mut sheaf = Sheaf::default();
    heights::reserve(realm, w.file().seed, &mut sheaf);
    let mut paved = Sheaf::default();
    pave(w, realm, &mut paved, batches)?;
    let (sheets, drops) = city::raise(w, realm, &mut sheaf, batches, lamps, solids)?;
    art.live.extend(sheets);
    art.drops = drops;
    clad(w, realm, (&sheaf, &paved), batches)?;
    // It goes when it has been let go of.
    art.until.push((gold_chain(door::hand(realm, -1.), room("anchor")? + stages::shackle())?, FREED));
    door::raise(w, realm, batches, lamps, solids)?;
    let indoors = hidden::furnish(works::Works::new(w, STONE, 2.1, batches, lamps, solids))?;
    art.beds.extend(indoors.beds);
    Ok(art)
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The whole lake, out under the feet of the mountains, and the pans over it.
fn lake(realm: &Realm, seed: u64) -> EngineResult<Live> {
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
    for pan in &realm.pans {
        heights::pan(&mut m, realm, seed, pan)?;
    }
    let [x, z] = realm.at;
    Ok(Live {
        mesh: m.prepare(),
        at: Place::new(x, realm.lava_m, z),
        name: "gold lake",
        material: gold_skin("gold lake", 2.6, [16., 1., 0.75]),
    })
}

/// From a pair of hands to `to`: links that grow from a finger's length to a
/// wagon's, along a line that bows `bow` metres up (or sags) in its middle.
/// `each` gets the middle, the run and the half length of every one.
fn chain(m: &mut Mesh, from: Vec3, to: Vec3, bow: f32, mut each: impl FnMut(&mut Mesh, Vec3, [Vec3; 2], f32) -> EngineResult<()>) -> EngineResult<()> {
    let long = from.distance(to);
    let at = |s: f32| {
        let t = (s / long).clamp(0., 1.);
        (to - from) * t + Y * bow * 4. * t * (1. - t)
    };
    let (mut s, mut half, mut k) = (0., 0.16, 0);
    while s < long {
        let (a, b) = (at(s), at(s + half * 1.5));
        let run = (b - a).normalize();
        let side = run.cross(Y).normalize();
        let up = side.cross(run);
        // Each link stands square to the last.
        let lean = if k % 2 == 0 { side + up * 0.25 } else { up - side * 0.25 }.normalize();
        each(m, (a + b) * 0.5, [run, lean], half)?;
        s += half * 1.5;
        half = (half * 1.13).min(LINK_M);
        k += 1;
    }
    Ok(())
}

/// The chain of flame, rising in a bow over the city to the anvil.
fn gold_chain(from: Vec3, to: Vec3) -> EngineResult<Live> {
    let mut m = Mesh::new();
    let mut rng = Rng::new(0x601D);
    chain(&mut m, from, to, CHAIN_UP_M, |m, mid, axes, half| link(m, mid, axes, half, rng.range([0.55, 1.])))?;
    Ok(Live {
        mesh: m.prepare(),
        at: Place::new(from.x, from.y, from.z),
        name: "gold chain",
        material: skin("gold chain", 3.4, [0.8, 0., 0.7]).param(1, [1., 1., 0., 0.]),
    })
}

/// A long ring: two straight sides and two round ends.
fn link(m: &mut Mesh, mid: Vec3, [run, wide]: [Vec3; 2], half: f32, heat: f32) -> EngineResult<()> {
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
            let id = put(m, c + n * thick, Vec2::new(thick * TAU * j as f32 / SIDES as f32, down), [heat, 0., 0.05])?;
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
    turned_column(m, foot, top, r, color, 0., rng)
}

/// The same, turned `out_of_line` (radians) against its sheaf.
fn turned_column(m: &mut Mesh, foot: Vec3, top: f32, r: f32, color: Color, out_of_line: f32, rng: &mut Rng) -> EngineResult<()> {
    let turn = rng.range([-0.09, 0.09]) + out_of_line;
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

/// Where columns stand already, from the middle of the realm, and how thick.
#[derive(Default)]
struct Sheaf(HashMap<[i32; 2], Vec<(Vec2, f32)>>);

impl Sheaf {
    const CELL_M: f32 = 7.;

    fn cell(at: Vec2) -> [i32; 2] {
        at.to_array().map(|v| (v / Self::CELL_M).floor() as i32)
    }

    fn add(&mut self, at: Vec2, r: f32) {
        self.0.entry(Self::cell(at)).or_default().push((at, r));
    }

    /// Whether one of radius `r` would run through another here: where two
    /// do, their faces flicker.
    fn taken(&self, at: Vec2, r: f32) -> bool {
        let [x, z] = Self::cell(at);
        let near = (-1..=1).flat_map(|i| (-1..=1).map(move |j| [x + i, z + j]));
        near.filter_map(|c| self.0.get(&c)).flatten().any(|(p, thick)| p.distance(at) < r + thick)
    }
}

/// How far the paving stones reach into the rock.
const SUNK_M: f32 = 0.7;

/// Columns stand up the sides of the crags and the feet of the mountains, in
/// steps, wherever no way of the dungeon has shaped the ground.
fn clad(w: &Warren, realm: &Realm, (sheaf, paved): (&Sheaf, &Sheaf), batches: &mut Batch) -> EngineResult<()> {
    const PARTS: usize = 8;
    let seed = w.file().seed;
    let mut parts: Vec<Mesh> = (0..PARTS).map(|_| Mesh::new()).collect();
    let mut rng = Rng::new(seed ^ 0xBA5A);
    let bare = |x: f32, z: f32| {
        [[0., 0.], [2.6, 0.], [-2.6, 0.], [0., 2.6], [0., -2.6]].iter().all(|d| {
            let (x, z) = (x + d[0], z + d[1]);
            (w.realm_height(x, z)).is_some_and(|h| (h - realm.height(seed, x, z)).abs() < 0.05)
        })
    };
    // Beside a way they stay under its floor, and under every bridge.
    let ceiling = |x: f32, z: f32, r: f32| {
        let round = (0..8).map(|k| Vec2::from_angle(TAU * k as f32 / 8.) * r * 1.9);
        let floor = round.filter_map(|d| w.realm_height(x + d.x, z + d.y)).fold(f32::MIN, f32::max);
        w.file().crossings.iter().fold(floor - SUNK_M - 0.05, |low, c| {
            let (a, b) = (Vec3::from_array(c.from), Vec3::from_array(c.to));
            let t = ((v(x, a.y, z) - a).dot(b - a) / (b - a).length_squared()).clamp(-0.08, 1.08);
            let near = flat::dist(a + (b - a) * t, [x, z]) < c.width_m * 0.5 + 3.;
            if near { low.min(a.y - 0.4) } else { low }
        })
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
            let crag = realm.crags.iter().any(|c| flat::dist(c.at, [x, z]) < c.radius_m * 1.5 + 26.) || realm.off_high_lava(seed, x, z) < 26.;
            if away > reach || crag == shore || shore && away < realm.basin_m - 50. || rng.f32() < 0.06 {
                continue;
            }
            if sheaf.taken(Vec2::new(dx, dz), r) {
                continue;
            }
            let ground = |x: f32, z: f32| w.realm_height(x, z).unwrap_or(realm.lava_m);
            let h = ground(x, z);
            let d = r * 1.5;
            let round = [[d, 0.], [-d, 0.], [0., d], [0., -d], [-r, -r]].map(|[a, b]| ground(x + a, z + b));
            let high = round.iter().copied().fold(h, f32::max);
            let fall = high - round.iter().copied().fold(h, f32::min);
            if high < realm.lava_m - 4. || shore && h > realm.lava_m + 46. || fall < r * 1.1 {
                continue;
            }
            // On a sheer face they climb it, each to a step of its own.
            let mut top = h + (rng.range([0.1, 1.9]) * r).max((high - h) * rng.range([0.35, 1.]));
            if !bare(x, z) {
                top = top.min(ceiling(x, z, r));
            }
            let foot = h - fall * 1.5 - 4. * r;
            top = under_covered_ways(w, Vec2::new(x, z), r, [foot, top]);
            let [foot, top] = clear_of_rooms(w, Vec2::new(x, z), r, h, [foot, top]);
            if top < foot + r {
                continue;
            }
            let part = ((dz.atan2(dx) / TAU + 0.5) * PARTS as f32) as usize % PARTS;
            let shade = dimmed(basalt(), rng.range([0.5, 1.]));
            // Beside the paving it stands out of line: no face of it lies in the plane of a paving stone's.
            let out_of_line = if paved.taken(Vec2::new(dx, dz), r) { 0.26 } else { 0. };
            turned_column(&mut parts[part], v(dx, foot, dz), top, r, shade, out_of_line, &mut rng)?;
        }
    }
    for mut m in parts {
        stone_of(STONE, 3.1, &mut m)?;
        batches.push((m.prepare(), vec![Place::new(realm.at[0], 0., realm.at[1])]));
    }
    Ok(())
}

/// How high a column from `foot` to `top` may stand: under the floor of a way
/// with a roof that it would stand in. (The land's height does not show such a
/// way.)
fn under_covered_ways(w: &Warren, at: Vec2, r: f32, [foot, top]: [f32; 2]) -> f32 {
    let mut top = top;
    for p in &w.file().pieces {
        let PieceKind::Tunnel { points, width_m, height_m, .. } = &p.kind else { continue };
        for leg in points.windows(2) {
            let [a, b] = [leg[0], leg[1]].map(Vec3::from_array);
            let t = ((v(at.x, a.y, at.y) - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0., 1.);
            let near = a + (b - a) * t;
            if flat::dist(near, [at.x, at.y]) < width_m * 0.5 + r && foot < near.y + height_m {
                top = top.min(near.y - 0.35);
            }
        }
    }
    top
}

/// Whether a room has the sky for a roof.
fn under_the_sky(room: &PieceDef) -> bool {
    room.form.as_ref().is_some_and(|f| f.roof == Roof::Sky)
}

/// From where to where a column may stand that would run through a room with a
/// roof: in the rock over it, or under its floor where the crag (`ground`
/// high) is too low for that.
fn clear_of_rooms(w: &Warren, column: Vec2, r: f32, ground: f32, [foot, top]: [f32; 2]) -> [f32; 2] {
    const COVER_M: f32 = 1.;
    let (mut foot, mut top) = (foot, top);
    for p in &w.file().pieces {
        let PieceKind::Chamber { at, size, yaw_deg, .. } = &p.kind else { continue };
        if under_the_sky(p) {
            continue;
        }
        let [x, z] = flat::Frame::new(*at, *yaw_deg).to_own(column);
        let over = at[1] + size[1] + COVER_M;
        if x.abs() > size[0] + r + 0.6 || z.abs() > size[2] + r + 0.6 || foot > over || top < at[1] - 0.35 {
            continue;
        }
        if ground > over + r {
            foot = over;
        } else {
            top = top.min(at[1] - 0.35);
        }
    }
    [foot, top]
}

/// The floors: the heads of worn columns, side by side, wherever a way of the
/// dungeon has levelled the rock. Each stands a finger's breadth out of it.
fn pave(w: &Warren, realm: &Realm, paved: &mut Sheaf, batches: &mut Batch) -> EngineResult<()> {
    const PARTS: usize = 6;
    const HEAD_M: f32 = 0.86;
    let seed = w.file().seed;
    let mut rng = Rng::new(seed ^ 0xF1A6);
    let mut parts: Vec<Mesh> = (0..PARTS).map(|_| Mesh::new()).collect();
    let (across, down) = (HEAD_M * 1.75, HEAD_M * 1.52);
    let ground = |x: f32, z: f32| w.realm_height(x, z).unwrap_or(realm.lava_m);
    for c in &realm.crags {
        let n = ((c.radius_m + 4.) / down) as i32;
        for (j, i) in (-n..=n).flat_map(|j| (-n..=n).map(move |i| (j, i))) {
            let shift = if j % 2 == 0 { 0. } else { across * 0.5 };
            let (x, z) = (c.at[0] + i as f32 * across + shift, c.at[1] + j as f32 * down);
            // Where two crags meet, the first one lays the floor.
            let first = realm.crags.iter().find(|c| flat::dist(c.at, [x, z]) < c.radius_m + 3.);
            if first.is_none_or(|f| f.at != c.at) {
                continue;
            }
            let h = ground(x, z);
            let slope = [[HEAD_M, 0.], [-HEAD_M, 0.], [0., HEAD_M], [0., -HEAD_M]].map(|d| ground(x + d[0], z + d[1]) - h);
            let level = slope.iter().all(|d| d.abs() < 0.5);
            if !level || h < realm.lava_m + 8. {
                continue;
            }
            // On a slope it is a step: its head reaches the higher side.
            let rise = slope.iter().fold(0f32, |a, d| a.max(*d)) * 0.4;
            let part = ((x - realm.at[0]).atan2(z - realm.at[1]) / TAU + 0.5) * PARTS as f32;
            let shade = dimmed(basalt(), rng.range([0.58, 0.95]));
            let foot = v(x - realm.at[0], h - SUNK_M, z - realm.at[1]);
            paved.add(Vec2::new(foot.x, foot.z), HEAD_M);
            column(&mut parts[part as usize % PARTS], foot, h + rise + rng.range([0.015, 0.06]), HEAD_M, shade, &mut rng)?;
        }
    }
    for mut m in parts {
        stone_of(STONE, 2.3, &mut m)?;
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
    stone_of(STONE, 2.6, &mut stone)?;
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
    use solvane_rules::quests::QuestBook;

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
        let low = |x: f32| underside(x, 69., 44.);
        assert!((low(0.) + CROWN_M).abs() < 0.01);
        assert_eq!([low(-34.4), low(34.4), low(11.5)], [-44.; 3]);
        assert!(low(5.) < low(0.) && low(5.) > -CROWN_M - RISE_M);
    }
    #[test]
    fn the_first_chain_goes_with_a_quest_of_the_book() {
        let book = QuestBook::load(solvane_base::repo::data().join("world/veridia/quests.json"), solvane_rules::test_rules()).unwrap();
        assert!(book.quest(FREED).is_some());
    }
}
