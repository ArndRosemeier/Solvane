//! Which stone lies where in a place with more than one: a few boxes, as the
//! ground's shader takes them (Engine `GroundLayers::with_under_land_within`).
use super::{PieceKind, WarrenFile, PAD_M};
use solvane_base::flat::Turn;
use std::collections::BTreeSet;

type Box3 = ([f32; 3], [f32; 3]);

/// A piece's box holds its walls with this much to spare.
const WALL_M: f32 = 2.0;

/// Two boxes round cut rooms become one while it is less than this many times
/// their own size.
const MOSTLY_OWN: f32 = 1.6;

/// A room at least twice as tall as this wears the place's high lining from here up, m.
pub(super) const HIGH_M: f32 = 4.5;

fn over(a: &Box3, b: &Box3) -> bool {
    (0..3).all(|k| a.0[k] < b.1[k] && b.0[k] < a.1[k])
}

fn both(a: &Box3, b: &Box3) -> Box3 {
    let mut out = *a;
    for k in 0..3 {
        out.0[k] = a.0[k].min(b.0[k]);
        out.1[k] = a.1[k].max(b.1[k]);
    }
    out
}

/// The boxes of every piece with a stone of its own, those of one stone made
/// into one wherever no room of another stone lies between. A room of another
/// stone that a box still cuts (a passage runs askew) gets its own on top, small
/// ones last.
pub(super) fn boxes(
    file: &WarrenFile,
    bounds: impl Iterator<Item = Box3>,
) -> Vec<(&str, [f32; 3], [f32; 3])> {
    let whole = file.lining.as_deref();
    // (Its stone, its box, whether it is a room.)
    let pieces: Vec<(Option<&str>, Box3, bool)> = file
        .pieces
        .iter()
        .zip(bounds)
        .map(|(d, (mut lo, mut hi))| {
            for k in 0..3 {
                lo[k] += PAD_M - WALL_M;
                hi[k] -= PAD_M - WALL_M;
            }
            let room = if let PieceKind::Chamber { at, size, .. } = &d.kind {
                // (One open to the sky reaches far over the land.)
                hi[1] = hi[1].min(at[1] + size[1] + WALL_M);
                true
            } else {
                false
            };
            (d.lining.as_deref().or(whole), (lo, hi), room)
        })
        .collect();
    let mut out: Vec<(&str, Box3)> = vec![];
    for &(name, own, _) in pieces.iter().filter(|p| p.0 != whole) {
        let Some(name) = name else { continue };
        let mut grown = own;
        // Take in every box of the same stone that leaves no other room inside.
        while let Some(k) = out.iter().position(|(n, b)| {
            let sum = both(&grown, b);
            *n == name
                && !pieces
                    .iter()
                    .any(|(o, r, room)| *room && *o != Some(name) && over(&sum, r))
        }) {
            grown = both(&grown, &out.swap_remove(k).1);
        }
        out.push((name, grown));
    }
    // A room cut already gets its box anyway: what only such rooms keep apart
    // is one box too, unless it would mostly hold what lies between.
    let size = |b: &Box3| (0..3).map(|k| b.1[k] - b.0[k]).product::<f32>();
    let is_cut = |out: &[(&str, Box3)], name: Option<&str>, r: &Box3| {
        out.iter().any(|(n, o)| Some(*n) != name && over(o, r))
    };
    let mut i = 0;
    while i < out.len() {
        let (name, own) = out[i];
        let join = (i + 1..out.len()).find(|&k| {
            let sum = both(&own, &out[k].1);
            out[k].0 == name
                && size(&sum) < MOSTLY_OWN * (size(&own) + size(&out[k].1))
                && !pieces.iter().any(|(o, r, room)| {
                    *room && *o != Some(name) && over(&sum, r) && !is_cut(&out, *o, r)
                })
        });
        if let Some(k) = join {
            out[i].1 = both(&own, &out.swap_remove(k).1);
            i = 0;
        } else {
            i += 1;
        }
    }
    // The big rooms first: where two of them meet, the small one keeps its own.
    let mut rooms: Vec<(&str, Box3)> = pieces
        .iter()
        .filter_map(|(name, b, room)| room.then_some(((*name)?, *b)))
        .collect();
    rooms.sort_by(|a, b| size(&b.1).total_cmp(&size(&a.1)));
    for (name, own) in rooms {
        if out.iter().any(|(n, o)| *n != name && over(o, &own)) {
            out.push((name, own));
        }
    }
    out.extend(askew(file, whole, &out));
    if let Some(high) = &file.high_lining {
        let tall = pieces.iter().zip(&file.pieces).filter_map(|((name, b, room), d)| {
            let PieceKind::Chamber { at, size, .. } = &d.kind else { return None };
            let up = ([b.0[0], at[1] + HIGH_M, b.0[2]], b.1);
            (*room && *name == whole && size[1] >= 2. * HIGH_M).then_some((high.as_str(), up))
        });
        // Under every other room: a floor beside a tall hall keeps its own.
        out.splice(0..0, tall.collect::<Vec<_>>());
    }
    needed(file, whole, out).into_iter().map(|(n, (lo, hi))| (n, lo, hi)).collect()
}

/// How far apart the places on a room's walls are at which [`needed`] looks, m.
const LOOK_M: f32 = 2.0;

/// Those of the boxes that some wall, floor or roof needs to show its own stone. (A box laid on top
/// to be safe is often one the boxes below it make up for, and all places share `MAX_UNDER_AREAS`.)
fn needed<'a>(file: &'a WarrenFile, whole: Option<&'a str>, mut out: Vec<(&'a str, Box3)>) -> Vec<(&'a str, Box3)> {
    if out.is_empty() {
        return out;
    }
    // Each place on a wall that shows its own stone now: that stone, and the boxes that hold it, first
    // to last. (Most places of a room lie in the same boxes, so there are few different ones.)
    let mut seen: BTreeSet<(&str, Vec<usize>)> = BTreeSet::new();
    for d in &file.pieces {
        let Some(low) = d.lining.as_deref().or(whole) else { continue };
        let places = surface(&d.kind);
        let mut round: Box3 = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in &places {
            round = both(&round, &(*p, *p));
        }
        let near: Vec<usize> = (0..out.len()).filter(|&i| (0..3).all(|k| out[i].1 .0[k] <= round.1[k] && round.0[k] <= out[i].1 .1[k])).collect();
        // (A tall room of the place's own stone wears the high lining from `HIGH_M` up.)
        let high = match (&d.kind, &file.high_lining) {
            (PieceKind::Chamber { at, size, .. }, Some(high)) if Some(low) == whole && size[1] >= 2. * HIGH_M => Some((at[1] + HIGH_M, high.as_str())),
            _ => None,
        };
        let mut last = None;
        for p in places {
            let own = high.filter(|h| p[1] > h.0).map_or(low, |h| h.1);
            let holds: Vec<usize> = near.iter().copied().filter(|&i| (0..3).all(|k| out[i].1 .0[k] <= p[k] && p[k] <= out[i].1 .1[k])).collect();
            let this = Some((own, holds));
            if this != last {
                last.clone_from(&this);
                seen.extend(this.filter(|(own, holds)| holds.last().map_or(whole, |&i| Some(out[i].0)) == Some(own)));
            }
        }
    }
    // The small ones go first: what they held, a big one below may hold as well.
    let size = |b: &Box3| (0..3).map(|k| b.1[k] - b.0[k]).product::<f32>();
    let mut order: Vec<usize> = (0..out.len()).collect();
    order.sort_by(|&a, &b| size(&out[a].1).total_cmp(&size(&out[b].1)));
    let mut gone = vec![false; out.len()];
    for i in order {
        let spare = seen.iter().filter(|(_, holds)| holds.contains(&i)).all(|(own, holds)| {
            let left = holds.iter().rev().find(|&&k| k != i && !gone[k]);
            left.map_or(whole, |&k| Some(out[k].0)) == Some(own)
        });
        gone[i] = spare;
    }
    let mut keep = gone.into_iter().map(|g| !g);
    out.retain(|_| keep.next() == Some(true));
    out
}

/// Places on the walls, the floor and the roof of a piece, [`LOOK_M`] apart or less, and a little way into the stone.
fn surface(kind: &PieceKind) -> Vec<[f32; 3]> {
    let steps = |len: f32| (len / LOOK_M).ceil().max(1.) as i32;
    let mut out = vec![];
    let (points, width_m, height_m) = match kind {
        PieceKind::Chamber { at, size, yaw_deg, lobes, .. } => {
            let turn = Turn::deg(*yaw_deg);
            for (mid, size) in std::iter::once(([0.; 2], size)).chain(lobes.iter().map(|l| (l.at, &l.size))) {
                let (nx, ny, nz) = (steps(size[0] * 2.), steps(size[1]), steps(size[2] * 2.));
                for i in 0..=nx {
                    for k in 0..=nz {
                        let (u, v) = (i as f32 / nx as f32 * 2. - 1., k as f32 / nz as f32 * 2. - 1.);
                        let [x, z] = turn.to_world([mid[0] + u * (size[0] + 0.5), mid[1] + v * (size[2] + 0.5)]);
                        let wall = i == 0 || k == 0 || i == nx || k == nz;
                        out.extend((0..=ny).filter(|j| wall || *j == 0 || *j == ny).map(|j| [at[0] + x, at[1] + size[1] * j as f32 / ny as f32, at[2] + z]));
                    }
                }
            }
            return out;
        }
        PieceKind::Shaft { at, radius_m, ramp_from_y, .. } => {
            let n = steps(ramp_from_y - at[1]);
            for i in 0..=n {
                let y = at[1] + (ramp_from_y - at[1]) * i as f32 / n as f32;
                out.extend((0..24).map(|k| (k as f32 * std::f32::consts::TAU / 24.).sin_cos()).map(|(s, c)| [at[0] + s * radius_m, y, at[2] + c * radius_m]));
            }
            return out;
        }
        PieceKind::Tunnel { points, width_m, height_m, .. } => (points, *width_m, *height_m),
        // (Open to the sky: the walls one sees from its floor.)
        PieceKind::Cut { points, width_m } => (points, *width_m, 12.),
    };
    for (a, b) in points.iter().zip(points.iter().skip(1)) {
        let along = [b[0] - a[0], b[2] - a[2]];
        let len = along[0].hypot(along[1]).max(0.1);
        let side = [along[1] / len * width_m * 0.5, -along[0] / len * width_m * 0.5];
        let n = steps(len);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            for s in [-1., 0., 1.] {
                for up in [0., 0.5, 1.] {
                    out.push([a[0] + along[0] * t + side[0] * s, a[1] + (b[1] - a[1]) * t + height_m * up, a[2] + along[1] * t + side[1] * s]);
                }
            }
        }
    }
    out
}

/// How many slices the box of a room that stands askew is cut into.
const SLICES: usize = 12;

/// The upright box round a room that stands askew reaches far past its walls, into its neighbours.
/// Where a room shows the stone of another one that way, it gets slices on top that keep to its
/// own walls. (Only there: all places of the world together have `MAX_UNDER_AREAS` boxes.)
fn askew<'a>(file: &'a WarrenFile, whole: Option<&'a str>, out: &[(&'a str, Box3)]) -> Vec<(&'a str, Box3)> {
    let mut slices = vec![];
    for d in &file.pieces {
        let PieceKind::Chamber { at, size, yaw_deg, .. } = &d.kind else { continue };
        let Some(name) = d.lining.as_deref().or(whole) else { continue };
        if (yaw_deg.rem_euclid(90.) - 45.).abs() > 35. {
            continue;
        }
        let turn = Turn::deg(*yaw_deg);
        let shows = |p: [f32; 3]| {
            let holds = |b: &&(&str, Box3)| (0..3).all(|k| (b.1 .0[k]..=b.1 .1[k]).contains(&p[k]));
            out.iter().rev().find(holds).is_none_or(|b| b.0 == name)
        };
        const ROUND: [[f32; 2]; 4] = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];
        let c = ROUND.map(|[u, v]| {
            let [x, z] = turn.to_world([u * (size[0] + 1.), v * (size[2] + 1.)]);
            [at[0] + x, at[2] + z]
        });
        let (lo, hi) = (c.iter().map(|p| p[0]).fold(f32::MAX, f32::min), c.iter().map(|p| p[0]).fold(f32::MIN, f32::max));
        let step = (hi - lo) / SLICES as f32;
        for i in 0..SLICES {
            let (a, b) = (lo + step * i as f32, lo + step * (i + 1) as f32);
            // Where the four walls run inside this slice, at its middle.
            let x = (a + b) * 0.5;
            let mut z = [f32::MAX, f32::MIN];
            for k in 0..4 {
                let (p, q) = (c[k], c[(k + 1) % 4]);
                if (p[0] - x) * (q[0] - x) <= 0. && p[0] != q[0] {
                    let at = p[1] + (q[1] - p[1]) * (x - p[0]) / (q[0] - p[0]);
                    z = [z[0].min(at), z[1].max(at)];
                }
            }
            if z.iter().any(|&z| !shows([x, at[1] + size[1] * 0.4, z])) {
                slices.push((name, ([a, at[1] - WALL_M, z[0]], [b, at[1] + size[1] + WALL_M, z[1]])));
            }
        }
    }
    slices
}

#[cfg(test)]
mod tests {
    use super::super::Warren;
    use super::*;

    /// Two districts of the Under-Vaults lie over and beside each other: every
    /// room still shows the stone of its own, and few boxes carry it.
    #[test]
    fn every_room_shows_its_own_stone() {
        let dir = solvane_base::repo::data().join("dungeons");
        let w = Warren::load(&dir, "cinderwick_under_vaults").unwrap();
        let boxes = w.linings();
        assert!(boxes.len() < 30, "{} boxes", boxes.len());
        for d in &w.file().pieces {
            let PieceKind::Chamber { at, size, .. } = &d.kind else {
                continue;
            };
            let own = d.lining.as_deref().or(w.file().lining.as_deref());
            for [x, y, z] in [
                [0.0, 0.1, 0.0],
                [0.6, 0.5, 0.0],
                [-0.6, 0.5, 0.0],
                [0.0, 0.5, 0.6],
                [0.0, 0.5, -0.6],
            ] {
                let p = [
                    at[0] + size[0] * x,
                    at[1] + size[1] * y,
                    at[2] + size[2] * z,
                ];
                let holds =
                    |lo: [f32; 3], hi: [f32; 3]| (0..3).all(|k| p[k] >= lo[k] && p[k] <= hi[k]);
                let shown = boxes.iter().rev().find(|b| holds(b.1, b.2)).map(|b| b.0);
                assert_eq!(shown, own, "{} at {p:?}", d.id);
            }
        }
    }

    /// Engine's ground holds so many boxes (`engine::ground_paint::MAX_UNDER_AREAS`) for all places
    /// of the world together, and the game does not start with one more.
    // Over budget: without it the game stops at its start, after a merge that looked harmless.
    #[test]
    fn all_places_together_fit_into_the_ground() {
        const MAX_UNDER_AREAS: usize = 512;
        let all = Warren::load_all(&solvane_base::repo::data().join("dungeons")).unwrap();
        let n: usize = all.iter().map(|w| w.linings().len()).sum();
        println!("{n} of {MAX_UNDER_AREAS} boxes of special stone");
        assert!(n <= MAX_UNDER_AREAS, "{n} boxes of special stone, {MAX_UNDER_AREAS} fit: {:?}", all.iter().map(|w| (w.id(), w.linings().len())).filter(|w| w.1 > 5).collect::<Vec<_>>());
    }

    /// The washhouse of Saint Veyn stands askew beside the long ward: its tiles
    /// must not run up the ward's whitewash.
    #[test]
    fn a_room_askew_keeps_its_stone_to_itself() {
        let dir = solvane_base::repo::data().join("dungeons");
        let w = Warren::load(&dir, "saint_veyn_wards").unwrap();
        for d in &w.file().pieces {
            let PieceKind::Chamber { at, size, yaw_deg, .. } = &d.kind else { continue };
            for (u, v) in (0..40).map(|k| (((k % 10) as f32 - 4.5) / 5., k / 10)).map(|(t, side)| [(t, 1.), (t, -1.), (1., t), (-1., t)][side]) {
                let [x, z] = Turn::deg(*yaw_deg).to_world([u * size[0], v * size[2]]);
                let p = [at[0] + x, at[1] + 1.5, at[2] + z];
                assert_eq!(w.lining_at(p), d.lining.as_deref().or(w.file().lining.as_deref()), "{} at {u} {v}", d.id);
            }
        }
    }
}
