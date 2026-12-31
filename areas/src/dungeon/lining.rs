//! Which stone lies where in a place with more than one: a few boxes, as the
//! ground's shader takes them (Engine `GroundLayers::with_under_land_within`).
use super::{PieceKind, WarrenFile, PAD_M};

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
    if let Some(high) = &file.high_lining {
        let tall = pieces.iter().zip(&file.pieces).filter_map(|((name, b, room), d)| {
            let PieceKind::Chamber { at, size, .. } = &d.kind else { return None };
            let up = ([b.0[0], at[1] + HIGH_M, b.0[2]], b.1);
            (*room && *name == whole && size[1] >= 2. * HIGH_M).then_some((high.as_str(), up))
        });
        // Under every other room: a floor beside a tall hall keeps its own.
        out.splice(0..0, tall.collect::<Vec<_>>());
    }
    out.into_iter().map(|(n, (lo, hi))| (n, lo, hi)).collect()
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
}
