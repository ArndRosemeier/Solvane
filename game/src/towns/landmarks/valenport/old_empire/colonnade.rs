//! The Sea Road: the processional way from the forum (today's market) down
//! to the harbour, once lined with columns the height of a tower, with a
//! triumphal arch where it left the forum. The street is still the town's
//! way to the port; the columns stand where no house has taken their place,
//! and many of those are snapped, or stumps with their drums beside them.

use super::super::super::Art;
use super::fit::Ground;
use super::stone::{cut, drum, fine, Figure, Stonework};
use engine::masonry::Shear;
use engine::prelude::*;
use engine::rng::SplitMix64;
use engine::settlement::town::TownPlan;
use solvane_base::flat;

/// From column to column along the road, m.
const PITCH: f32 = 10.;
/// The round foot the plan must leave free for a column, m.
const FOOT_R: f32 = 2.3;
const PLINTH: Vec3 = Vec3::new(4., 3., 4.);
const SHAFT_R: [f32; 2] = [1.9, 1.68];
const SHAFT: f32 = 27.;
const CAPITAL: Vec3 = Vec3::new(4.4, 2., 4.4);
/// The beam from capital to capital: high and deep, m.
const BEAM: Vec2 = Vec2::new(2.6, 3.2);

/// The arch: its opening, its piers (across, high, along), m.
const OPENING: f32 = 9.;
const ARCH_PIER: Vec3 = Vec3::new(4.8, 20., 7.6);
const ATTIC: f32 = 8.;
/// The ground an arch pier and its two columns need, m.
const ARCH_FOOT_R: f32 = 5.4;

/// The street the colonnade follows, by distance along it.
struct Way {
    pts: Vec<Vec2>,
    half: f32,
    index: usize,
}

impl Way {
    fn of(plan: &TownPlan) -> Option<Self> {
        let street = plan.harbour_way()?;
        let index = plan.streets.iter().position(|s| std::ptr::eq(s, street))?;
        let pts = street
            .pts
            .chunks_exact(2)
            .map(|p| Vec2::new(p[0] as f32, p[1] as f32))
            .collect();
        Some(Self {
            pts,
            half: street.width as f32 * 0.5,
            index,
        })
    }

    fn length(&self) -> f32 {
        self.pts.windows(2).map(|w| (w[1] - w[0]).length()).sum()
    }

    /// The point `s` m along and the way the street runs there.
    fn at(&self, mut s: f32) -> (Vec2, Vec2) {
        let last = self.pts.len() - 2;
        for (i, w) in self.pts.windows(2).enumerate() {
            let len = (w[1] - w[0]).length();
            if (s <= len || i == last) && len > 1e-3 {
                let dir = (w[1] - w[0]) / len;
                return (w[0] + dir * s, dir);
            }
            s -= len;
        }
        (self.pts[0], Vec2::X)
    }
}

/// A frame at `p` whose local +X points along `dir`.
pub(super) fn frame(p: Vec2, y: f32, dir: Vec2) -> Place {
    Place::new(p.x, y, p.y).with_yaw_deg(flat::yaw_along_x(dir))
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Fate {
    Whole,
    /// Broken off at this height up the shaft.
    Snapped(f32),
    Stump(f32),
}

struct Column {
    at: Vec2,
    /// Its place in the row, and which side of the road.
    slot: usize,
    side: f32,
    fate: Fate,
    /// The way to the road from here.
    inward: Vec2,
}

fn fate(rng: &mut SplitMix64) -> Fate {
    match rng.unit() {
        u if u < 0.5 => Fate::Whole,
        u if u < 0.78 => Fate::Snapped(rng.range(7., 19.)),
        _ => Fate::Stump(rng.range(1.6, 4.2)),
    }
}

/// The columns still standing along the way, clear of `gate` (the arch's
/// place along the road).
fn columns(way: &Way, ground: &Ground, gate: Option<f32>, rng: &mut SplitMix64) -> Vec<Column> {
    // Beyond the verge, with room for the raster's caution.
    let off = way.half + FOOT_R + 1.9;
    let mut out = vec![];
    for side in [1f32, -1.] {
        let (mut s, mut slot) = (8f32, 0);
        while s < way.length() {
            let (p, dir) = way.at(s);
            let at = p + dir.perp() * (off * side);
            let fate = fate(rng);
            let clear = gate.is_none_or(|g| (s - g).abs() > ARCH_PIER.z * 0.5 + FOOT_R + 2.);
            if clear && ground.free(at, FOOT_R) {
                out.push(Column {
                    at,
                    slot,
                    side,
                    fate,
                    inward: dir.perp() * -side,
                });
            }
            s += PITCH;
            slot += 1;
        }
    }
    out
}

/// One column on its plinth; `next` is the whole column after it in its
/// row, which it shares a beam with. A whole column that stands `alone`
/// (no beam either way) still carries its figure.
fn raise(
    c: &Column,
    (next, alone): (Option<Vec2>, bool),
    ground: &Ground,
    art: &mut Art,
    seed: u32,
) -> EngineResult<()> {
    let foot = ground.foot(c.at, FOOT_R) - 0.6;
    let dir = next.map_or(Vec2::X, |n| (n - c.at).normalize_or(Vec2::X));
    let at = frame(c.at, foot, dir);
    let mut s = Stonework::new(seed);
    s.ashlar(Vec3::ZERO, PLINTH, &cut(0.))?;
    let base = Vec3::Y * PLINTH.y;
    let toward = (seed % 360) as f32;
    let top = match c.fate {
        Fate::Whole => {
            s.shaft(base, SHAFT_R, SHAFT, None, &drum())?;
            let ruin = if next.is_some() || alone { 0. } else { 0.6 };
            s.ashlar(base + Vec3::Y * SHAFT, CAPITAL, &fine(ruin))?;
            if alone {
                let feet = Vec3::new(c.at.x, foot + PLINTH.y + SHAFT + CAPITAL.y, c.at.y);
                Figure::pick(seed >> 3).stand(art, feet, c.inward)?;
            }
            PLINTH.y + SHAFT + CAPITAL.y
        }
        Fate::Snapped(low) | Fate::Stump(low) => {
            let shear = Shear {
                low,
                high: low + 2.8,
                toward_deg: toward,
                ragged: 1.6,
            };
            s.shaft(base, SHAFT_R, SHAFT, Some(shear), &drum())?;
            PLINTH.y + low + 1.4
        }
    };
    if let Some(n) = next {
        let len = (n - c.at).length();
        let beam = Vec3::new(len - 0.4, BEAM.x, BEAM.y);
        s.ashlar(Vec3::new(len * 0.5, top, 0.), beam, &cut(0.5))?;
    }
    art.solid(
        Place {
            position: at.position + Vec3::Y * (top * 0.5),
            ..at
        },
        Vec3::new(PLINTH.x * 0.5, top * 0.5, PLINTH.z * 0.5),
    );
    s.publish(art, at)
}

/// Drums of a broken column where they fell: on free ground near its foot.
fn drums(c: &Column, ground: &Ground, art: &mut Art, rng: &mut SplitMix64) -> EngineResult<()> {
    let r = SHAFT_R[0];
    for _ in 0..3 {
        let (reach, turn) = (rng.range(5., 10.), rng.range(0., std::f32::consts::TAU));
        let len = rng.range(1.9, 4.6);
        let lie = Vec2::from_angle(rng.range(0., std::f32::consts::TAU));
        let p = c.at + Vec2::from_angle(turn) * reach;
        // Room for the drum however it lies.
        if !ground.free(p, r.max(len * 0.5) + 0.4) {
            continue;
        }
        let mut s = Stonework::new(rng.next_u64() as u32);
        s.shaft(Vec3::Y * (-len * 0.5), [r, r], len, None, &drum())?;
        // Tipped on its side and settled a hand deep, a little askew.
        let y = ground.foot(p, r) + r - 0.3;
        let at = Place {
            pitch_degrees: 90. + rng.range(-4., 4.),
            ..frame(p, y, lie.perp())
        };
        art.solid(
            Place {
                position: at.position,
                ..frame(p, y, lie)
            },
            Vec3::new(len * 0.5, r, r),
        );
        s.publish(art, at)?;
    }
    Ok(())
}

/// Where along the way the arch finds room for both its piers.
fn gate_place(way: &Way, ground: &Ground) -> Option<f32> {
    let off = OPENING * 0.5 + ARCH_PIER.x * 0.5;
    let fits = |s: f32| {
        let (p, dir) = way.at(s);
        [1f32, -1.].iter().all(|side| {
            let pier = p + dir.perp() * (off * side);
            ground.free_by(pier, ARCH_FOOT_R, way.index, off - 0.6)
        })
    };
    let reach = way.length().min(110.);
    (5..)
        .map(|k| k as f32 * 2.)
        .take_while(|s| *s < reach)
        .find(|s| fits(*s))
}

/// The triumphal arch across the road at `s`: two piers with columns before
/// them, the arch, a heavy cornice and what is left of the attic.
fn gate(way: &Way, s: f32, ground: &Ground, art: &mut Art, seed: u32) -> EngineResult<()> {
    let (p, dir) = way.at(s);
    let off = OPENING * 0.5 + ARCH_PIER.x * 0.5;
    let foot = ground.foot(p, off + ARCH_FOOT_R) - 0.8;
    // Local +X runs across the road, +Z along it.
    let at = frame(p, foot, dir.perp());
    let mut stone = Stonework::new(seed);
    let col_h = ARCH_PIER.y - 1.6;
    for side in [-1f32, 1.] {
        let x = off * side;
        stone.ashlar(Vec3::new(x, 0., 0.), ARCH_PIER, &cut(0.))?;
        for face in [-1f32, 1.] {
            let z = face * (ARCH_PIER.z * 0.5 + 1.25);
            let snapped = side * face > 0. && side > 0.;
            let shear = snapped.then_some(Shear {
                low: 8.5,
                high: 11.5,
                toward_deg: 200.,
                ragged: 1.4,
            });
            stone.shaft(Vec3::new(x, 0., z), [1.15, 1.02], col_h, shear, &drum())?;
            if !snapped {
                stone.ashlar(Vec3::new(x, col_h, z), Vec3::new(2.9, 1.6, 2.9), &fine(0.))?;
            }
        }
        let middle = at
            .to_matrix()
            .transform_point3(Vec3::new(x, ARCH_PIER.y * 0.5, 0.));
        art.solid(
            Place {
                position: middle,
                ..at
            },
            ARCH_PIER * 0.5,
        );
    }
    let rise = OPENING * 0.5 + 2.4;
    stone.arch(
        Vec3::new(0., ARCH_PIER.y - rise, 0.),
        Vec3::new(OPENING + 0.02, rise, ARCH_PIER.z - 0.5),
        &cut(0.),
    )?;
    let wide = OPENING + ARCH_PIER.x * 2.;
    stone.ashlar(
        Vec3::new(0., ARCH_PIER.y, 0.),
        Vec3::new(wide + 1.2, 1.5, ARCH_PIER.z + 4.2),
        &cut(0.25),
    )?;
    stone.ashlar(
        Vec3::new(0., ARCH_PIER.y + 1.5, 0.),
        Vec3::new(wide - 0.8, ATTIC, ARCH_PIER.z - 0.6),
        &cut(0.8),
    )?;
    // Figures on the cornice over the columns; none where the column fell.
    let frame = at.to_matrix();
    for (k, (side, face)) in [(-1f32, -1f32), (-1., 1.), (1., -1.)]
        .into_iter()
        .enumerate()
    {
        let on = Vec3::new(
            off * side,
            ARCH_PIER.y + 1.35,
            face * (ARCH_PIER.z * 0.5 + 1.25),
        );
        let front = frame.transform_vector3(Vec3::Z * face);
        Figure::pick(seed + k as u32).stand(
            art,
            frame.transform_point3(on),
            Vec2::new(front.x, front.z),
        )?;
    }
    stone.publish(art, at)
}

/// Whether the column before `i` in its row lays a beam on it.
fn joined(row: &[Column], i: usize) -> bool {
    let c = &row[i];
    i.checked_sub(1).map(|k| &row[k]).is_some_and(|p| {
        p.fate == Fate::Whole && c.fate == Fate::Whole && p.side == c.side && p.slot + 1 == c.slot
    })
}

pub(super) fn build(plan: &TownPlan, ground: &Ground, art: &mut Art) -> EngineResult<()> {
    let way = Way::of(plan).ok_or_else(|| {
        EngineError::InvalidValue("the Sea Road colonnade needs the street to the harbour".into())
    })?;
    let mut rng = SplitMix64::new(plan.seed as u64 ^ 0x5EA_20AD);
    let gate_at = gate_place(&way, ground);
    if let Some(s) = gate_at {
        gate(&way, s, ground, art, plan.seed ^ 0x7A1C)?;
    }
    let row = columns(&way, ground, gate_at, &mut rng);
    for (i, c) in row.iter().enumerate() {
        // A beam joins two whole columns that are neighbours in their row.
        let next = row.get(i + 1).filter(|n| {
            c.fate == Fate::Whole
                && n.fate == Fate::Whole
                && n.side == c.side
                && n.slot == c.slot + 1
        });
        let alone = c.fate == Fate::Whole && next.is_none() && !joined(&row, i);
        raise(
            c,
            (next.map(|n| n.at), alone),
            ground,
            art,
            plan.seed ^ (i as u32 * 104_729 + 3),
        )?;
        if c.fate != Fate::Whole {
            drums(c, ground, art, &mut rng)?;
        }
    }
    Ok(())
}

/// How many columns stand whole, snapped and as stumps, and where the arch is.
#[cfg(test)]
pub(super) fn census(plan: &TownPlan, ground: &Ground) -> Option<([usize; 3], Option<f32>)> {
    let way = Way::of(plan)?;
    let mut rng = SplitMix64::new(plan.seed as u64 ^ 0x5EA_20AD);
    let gate_at = gate_place(&way, ground);
    let mut count = [0; 3];
    for c in columns(&way, ground, gate_at, &mut rng) {
        count[match c.fate {
            Fate::Whole => 0,
            Fate::Snapped(_) => 1,
            Fate::Stump(_) => 2,
        }] += 1;
    }
    Some((count, gate_at))
}
