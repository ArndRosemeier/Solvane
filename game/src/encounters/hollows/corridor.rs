//! A patrol that walks out of its room along a passage and back, so a cave
//! has movement in its ways and not only in its rooms (Arnd, 2026-12-20:
//! "a few patrols to make the place feel more lively and make players need
//! to actually watch what they are doing").
use super::{CampMob, Patrol};
use solvane_areas::dungeon::Warren;
use solvane_base::flat;

/// The shortest way worth walking; a shorter one stays a room patrol or a post.
const LEAST_M: f32 = 8.0;
/// Where the walk turns: this far short of the far room.
const SHORT_M: f32 = 1.0;
/// The file walks one behind the other: passages are narrow.
const FILE_M: f32 = 2.2;
/// A walker's body: no rock this near its middle, from its knees up.
const BODY_M: f32 = 0.45;
/// How often along the way a walker's place is tried: a body is wider than
/// the gap between two tries.
const SAMPLE_M: f32 = 0.8;
/// How far the floor may lie from the way's own height.
const STEP_M: f32 = 1.0;

/// A walk from the room at `path[0]` along `path` (the passage, room to
/// room), turning `SHORT_M` before `far` says the far room begins. Returns
/// the patrol in the camp's frame (`at`) and puts the mobs in file, or None
/// where the carve does not give every step of it, both ways and for
/// each mob of the file, floor and room enough.
pub(super) fn walk(
    w: &Warren,
    path: &[[f32; 3]],
    far: impl Fn([f32; 3]) -> bool,
    at: [f32; 3],
    mobs: &mut [CampMob],
) -> Option<Patrol> {
    let bends = bends(path, far)?;
    let slots: Vec<[f32; 2]> = (0..mobs.len()).map(|i| [0.0, i as f32 * FILE_M]).collect();
    let floors: Vec<f32> = bends
        .iter()
        .map(|b| w.floor_below([b[0], b[1] + 1.5, b[2]], 3.0))
        .collect::<Option<_>>()?;
    let way: Vec<[f32; 3]> = bends
        .iter()
        .zip(&floors)
        .map(|(b, f)| [b[0], *f, b[2]])
        .collect();
    if !walkable(w, &way, &slots) {
        return None;
    }
    for (m, slot) in mobs.iter_mut().zip(&slots) {
        m.at = *slot;
        m.yaw_deg = 0.0;
    }
    Some(Patrol {
        route: way.iter().map(|p| [p[0] - at[0], p[2] - at[2]]).collect(),
        floors: Some(floors),
        pause_s: [2.0, 6.0],
    })
}

/// The passage's own points up to where it turns, each a metre or more from
/// the last.
fn bends(path: &[[f32; 3]], far: impl Fn([f32; 3]) -> bool) -> Option<Vec<[f32; 3]>> {
    // Walk the passage in half metres to the first step into the far room.
    let mut walked = 0.0f32;
    let mut end = None;
    'out: for seg in path.windows(2) {
        let len = dist(seg[0], seg[1]);
        let n = (len / 0.5).ceil().max(1.0) as usize;
        for k in 1..=n {
            let p = lerp(seg[0], seg[1], k as f32 / n as f32);
            if far(p) {
                end = Some(walked + len * k as f32 / n as f32 - SHORT_M);
                break 'out;
            }
        }
        walked += len;
    }
    let end = end.unwrap_or(walked - SHORT_M);
    if end < LEAST_M {
        return None;
    }
    let mut out = vec![path[0]];
    let mut walked = 0.0;
    for seg in path.windows(2) {
        let len = dist(seg[0], seg[1]);
        if walked + len >= end {
            let p = lerp(seg[0], seg[1], (end - walked) / len);
            if dist(*out.last()?, p) < 1.0 {
                out.pop();
            }
            out.push(p);
            return (out.len() >= 2).then_some(out);
        }
        walked += len;
        if dist(*out.last()?, seg[1]) >= 1.0 {
            out.push(seg[1]);
        }
    }
    None
}

/// Every `SAMPLE_M` of the way, both ways, each mob at its place in the file
/// and turned about, stands on a floor near the way with room round it.
/// (Turned about, the file stands mirrored round the head: walking back,
/// the same places with forward and right both turned. So one way, with
/// each place and its mirror, covers both.)
fn walkable(w: &Warren, way: &[[f32; 3]], slots: &[[f32; 2]]) -> bool {
    way.windows(2).all(|seg| {
        let (a, b) = (seg[0], seg[1]);
        let n = (dist(a, b) / SAMPLE_M).ceil().max(1.0) as usize;
        let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
        let len = dx.hypot(dz);
        let (fx, fz) = (dx / len, dz / len);
        let (rx, rz) = (-fz, fx);
        (0..=n).all(|k| {
            let head = lerp(a, b, k as f32 / n as f32);
            slots.iter().all(|s| {
                let signs: &[f32] = if *s == [0.0, 0.0] {
                    &[1.0]
                } else {
                    &[1.0, -1.0]
                };
                signs.iter().all(|sign| {
                    let x = head[0] + (rx * s[0] - fx * s[1]) * sign;
                    let z = head[2] + (rz * s[0] - fz * s[1]) * sign;
                    stands(w, x, head[1], z)
                })
            })
        })
    })
}

fn stands(w: &Warren, x: f32, y: f32, z: f32) -> bool {
    let Some(f) = w.floor_below([x, y + 1.5, z], 3.0) else {
        return false;
    };
    // Head room, and room for the game's own floor query (`dungeon::camp_floor`
    // asks from 2 m up).
    if (f - y).abs() > STEP_M || w.open([x, f + 2.05, z]) <= 0.0 {
        return false;
    }
    (0..6).all(|k| {
        let a = k as f32 * std::f32::consts::FRAC_PI_3;
        w.open([x + a.cos() * BODY_M, f + 0.6, z + a.sin() * BODY_M]) > 0.0
    })
}

/// How near a walker may come to another home's middle: the reach of a
/// social pull past the edge of that home's group. A walk turns there, so
/// every pull stays the one the player chose.
pub(super) fn keep_off(rules: &solvane_rules::Rules) -> f32 {
    rules.ai.social.link_radius + HOME_SPREAD_M
}

/// How far a home's mobs stand from its middle.
const HOME_SPREAD_M: f32 = 3.2;

/// Whether `p` lies within `keep_off` of a home other than the walker's own.
pub(super) fn near_another(homes: &[[f32; 3]], own: [f32; 3], p: [f32; 3], keep_off: f32) -> bool {
    homes
        .iter()
        .any(|h| *h != own && flat::dist(p, h) < keep_off && (p[1] - h[1]).abs() < 6.0)
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn lerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}
