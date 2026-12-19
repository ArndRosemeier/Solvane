//! Variety for the hand-planned delves (Arnd, 2026-12-16: delves read as a
//! grid painted over). Their graphs, fixtures, doors, grates, drops and stairs
//! stay exactly as planned; around them the rooms grow lobes and bays in the
//! directions no way leaves by, and the open passages that carry no fixture
//! become squeezes, galleries, rifts or swelling tunnels that curve.

use super::{DelveFixture, DelvePassage, DelveRoom};
use crate::dungeon::cyclic::{Beat, LinkKind, RoomSize};
use crate::dungeon::layout::{self, PassageKind, RoomShape, Route};
use crate::dungeon::{excavation::Spur, Lobe};
use crate::noise::Rng;
use std::f32::consts::TAU;

/// Rock left between a new lobe and anything it does not belong to (m).
const LOBE_ROCK_M: f32 = 5.0;
/// A lobe keeps this far (radians) from every way out of its room.
const OFF_WAYS: f32 = 0.75;

/// The lobes of each room and the new route of each passage (or `None`:
/// it stays as planned).
/// A passage's rooms, its line sampled every 2 m and its width.
type Line = (usize, usize, Vec<[f32; 3]>, f32);

pub(super) struct Variety {
    pub lobes: Vec<Vec<Lobe>>,
    pub routes: Vec<Option<Route>>,
}

/// Vary a delve's rooms and open passages. `keep` rooms stay as planned
/// (galleries, two-storey halls, flooded rooms, stair ends); `extra_ways`
/// are more ways out of rooms (room, a point the way runs to), such as the
/// mouth; `roof_limit` is the highest any new roof may reach.
pub(super) fn vary(
    rooms: &[DelveRoom],
    passages: &[DelvePassage],
    fixtures: &[DelveFixture],
    keep: &[usize],
    extra_ways: &[(usize, [f32; 3])],
    roof_limit: f32,
    seed: u64,
) -> Variety {
    let mut rng = Rng::new(seed ^ 0x7a21_d3e5);
    // Everything a lobe must keep clear of: other rooms, all passage lines
    // (sampled) and every fixture.
    let lines: Vec<Line> = passages
        .iter()
        .map(|p| (p.a, p.b, sample(&p.points, 2.0), p.width_m))
        .collect();
    let ways = ways_out(rooms, passages, extra_ways);
    let lobes = grow_lobes(rooms, &lines, fixtures, keep, &ways, roof_limit, &mut rng);
    let routes = vary_passages(
        rooms, passages, fixtures, keep, &lobes, lines, roof_limit, &mut rng,
    );
    Variety { lobes, routes }
}

/// Every way out of each room, as an angle on the map: where each passage
/// leaves it, and the `extra_ways`.
fn ways_out(
    rooms: &[DelveRoom],
    passages: &[DelvePassage],
    extra_ways: &[(usize, [f32; 3])],
) -> Vec<Vec<f32>> {
    let mut ways: Vec<Vec<f32>> = vec![vec![]; rooms.len()];
    for p in passages {
        for (room, inner) in [(p.a, 1usize), (p.b, p.points.len().saturating_sub(2))] {
            let c = rooms[room].center;
            // The first point of the passage well away from the middle.
            let core = rooms[room].half[0].min(rooms[room].half[2]) * 0.6;
            let along: Vec<&[f32; 3]> = if inner == 1 {
                p.points.iter().collect()
            } else {
                p.points.iter().rev().collect()
            };
            let q = along
                .iter()
                .find(|q| (q[0] - c[0]).hypot(q[2] - c[2]) > core)
                .unwrap_or(&along[along.len() - 1]);
            ways[room].push((q[0] - c[0]).atan2(q[2] - c[2]));
        }
    }
    for &(room, to) in extra_ways {
        let c = rooms[room].center;
        ways[room].push((to[0] - c[0]).atan2(to[2] - c[2]));
    }
    ways
}

/// Lobes and bays for each room not in `keep`, off its ways and clear of
/// everything else (see `fits`).
#[allow(clippy::too_many_arguments)]
fn grow_lobes(
    rooms: &[DelveRoom],
    lines: &[Line],
    fixtures: &[DelveFixture],
    keep: &[usize],
    ways: &[Vec<f32>],
    roof_limit: f32,
    rng: &mut Rng,
) -> Vec<Vec<Lobe>> {
    let mut lobes: Vec<Vec<Lobe>> = vec![vec![]; rooms.len()];
    for (i, room) in rooms.iter().enumerate() {
        if keep.contains(&i) {
            continue;
        }
        let core = room.half[0].max(room.half[2]);
        // (count, radius, height share, distance share of the core, chance
        // of a second lobe running on beyond the first)
        let (count, radius, height, dist, chain) = match room.beat {
            Beat::Climax => (rng.count([2, 4]), [6.5, 9.5], [0.6, 0.85], [0.8, 1.0], 0.5),
            Beat::Build => (2, [5.5, 8.0], [0.7, 0.9], [0.95, 1.2], 0.6),
            Beat::Side => (rng.count([1, 2]), [3.8, 5.0], [0.7, 0.85], [0.85, 1.0], 0.3),
            _ => (rng.count([1, 3]), [4.0, 6.5], [0.65, 0.9], [0.8, 1.0], 0.4),
        };
        // A build room grows into a hall along one axis: its two lobes face.
        let axis = rng.range([0.0, TAU]);
        for k in 0..count {
            for t in 0..32 {
                // Later tries settle for a smaller lobe.
                let shrink = 1.0 - t as f32 / 50.0;
                let a = if room.beat == Beat::Build && t < 16 {
                    axis + k as f32 * std::f32::consts::PI + rng.range([-0.3, 0.3])
                } else {
                    rng.range([0.0, TAU])
                };
                let r = rng.range(radius) * shrink;
                let d = core * rng.range(dist);
                let h = room.half[1] * rng.range(height);
                let at = [room.center[0] + a.sin() * d, room.center[2] + a.cos() * d];
                if !fits(
                    rooms, lines, fixtures, &lobes, &ways[i], i, at, r, h, roof_limit,
                ) {
                    continue;
                }
                // Try a winding side gallery before settling for one alcove.
                // Approve the complete sweep, never just its far end. Otherwise
                // the elbow can tunnel around a gate or into a neighbour.
                if rng.chance(chain) {
                    let spur = side_gallery(room, a, d, r, h, rng);
                    if !spur.is_empty()
                        && spur.iter().all(|l| {
                            fits(
                                rooms,
                                lines,
                                fixtures,
                                &lobes,
                                &ways[i],
                                i,
                                map_of(room, l),
                                l.size[0],
                                l.size[1],
                                roof_limit,
                            )
                        })
                    {
                        lobes[i].extend(spur);
                        break;
                    }
                }
                lobes[i].push(lobe(room, at, r, h, rng));
                break;
            }
        }
    }
    lobes
}

fn side_gallery(room: &DelveRoom, angle: f32, d: f32, r: f32, h: f32, rng: &mut Rng) -> Vec<Lobe> {
    let (s, c) = (angle - room.yaw_deg.to_radians()).sin_cos();
    let reach = d + r * rng.range([1.0, 1.8]);
    let spur = Spur {
        end: [s * reach, c * reach],
        bend_m: reach * rng.range([-0.25, 0.25]),
        radius_m: (r * rng.range([0.65, 0.9])).max(2.6),
        height_m: (h * rng.range([0.75, 0.95])).max(crate::dungeon::MIN_HEADROOM_M + 0.2),
    };
    spur.carve(room.half).unwrap_or_default()
}

/// New routes for the open passages that carry no fixture, keep their
/// rooms and run on one floor or a gentle ramp (`None`: as planned).
#[allow(clippy::too_many_arguments)]
fn vary_passages(
    rooms: &[DelveRoom],
    passages: &[DelvePassage],
    fixtures: &[DelveFixture],
    keep: &[usize],
    lobes: &[Vec<Lobe>],
    mut lines: Vec<Line>,
    roof_limit: f32,
    rng: &mut Rng,
) -> Vec<Option<Route>> {
    // Open passages with no fixture, on one floor, become kinds of their own.
    let shapes: Vec<RoomShape> = rooms
        .iter()
        .zip(lobes)
        .map(|(r, l)| RoomShape {
            kind: layout::RoomKind::Chamber,
            size: r.half,
            yaw_deg: r.yaw_deg,
            lobes: l.clone(),
            pillars: vec![],
        })
        .collect();
    let mut routes: Vec<Option<Route>> = vec![None; passages.len()];
    for (k, p) in passages.iter().enumerate() {
        let (a, b) = (&rooms[p.a], &rooms[p.b]);
        // Hand-laid routes (more than one bend) keep their line; so do ways
        // with a door, grate or lever, drops, and the ways into a kept room
        // (a hazard or a swim may be laid along them).
        let plain = p.kind == LinkKind::Open
            && !keep.contains(&p.a)
            && !keep.contains(&p.b)
            && p.points.len() <= 3
            && (a.center[1] - b.center[1]).abs() < 6.0
            && !fixtures.iter().any(|f| f.link_id == Some(p.link_id));
        if !plain {
            continue;
        }
        let small = [a, b].iter().any(|r| r.size == RoomSize::Small);
        let mut weights = vec![
            (PassageKind::Tunnel, 3.0),
            (PassageKind::Squeeze, 2.0),
            (PassageKind::Rift, 2.0),
        ];
        if !small {
            weights.push((PassageKind::Gallery, 2.0));
        }
        // A few tries, each a little straighter than the last.
        for t in 0..6 {
            let kind = layout::pick(rng, &weights);
            let sway = rng.range([0.1, 0.28]) * (1.0 - t as f32 / 6.0);
            let bend = sway * if rng.chance(0.5) { 1.0 } else { -1.0 };
            let ends = (
                layout::End {
                    at: a.center,
                    shape: &shapes[p.a],
                },
                layout::End {
                    at: b.center,
                    shape: &shapes[p.b],
                },
            );
            let Some(route) = layout::route(kind, &ends.0, &ends.1, bend, rng, roof_limit) else {
                continue;
            };
            // Keep rock between it and every room and passage it does not join.
            let pts = sample(&route.points[1..route.points.len() - 1], 2.0);
            let half = route.width_m() * 0.5;
            let clear_rooms = rooms.iter().enumerate().all(|(j, o)| {
                j == p.a
                    || j == p.b
                    || pts
                        .iter()
                        .all(|q| clear_of(o, &shapes[j], q, half + layout::ROCK_BETWEEN_M))
            });
            let clear_lines = lines.iter().enumerate().all(|(m, (pa, pb, line, w))| {
                m == k
                    || [*pa, *pb].iter().any(|x| *x == p.a || *x == p.b)
                    || pts.iter().all(|q| {
                        line.iter().all(|o| {
                            (q[0] - o[0]).hypot(q[2] - o[2])
                                > half + w * 0.5 + layout::ROCK_BETWEEN_M
                        })
                    })
            });
            let gentle = layout::steepest(&route) <= crate::dungeon::MAX_FLOOR_GRADE * 0.85;
            if clear_rooms && clear_lines && gentle {
                lines[k] = (p.a, p.b, sample(&route.points, 2.0), route.width_m());
                routes[k] = Some(route);
                break;
            }
        }
    }
    routes
}

/// Whether a lobe of radius `r` and roof `h` over room `i`'s floor, at the
/// map point `at`, leaves every way out of the room open and keeps rock
/// between it and every other room, passage, fixture and lobe.
#[allow(clippy::too_many_arguments)]
fn fits(
    rooms: &[DelveRoom],
    lines: &[Line],
    fixtures: &[DelveFixture],
    lobes: &[Vec<Lobe>],
    ways: &[f32],
    i: usize,
    at: [f32; 2],
    r: f32,
    h: f32,
    roof_limit: f32,
) -> bool {
    let room = &rooms[i];
    let (dx, dz) = (at[0] - room.center[0], at[1] - room.center[2]);
    let a = dx.atan2(dz);
    // Clear of each way by an angle, and by distance from the way's line.
    let off_ways = ways.iter().all(|w| {
        let d = (a - w).rem_euclid(TAU);
        d.min(TAU - d) > OFF_WAYS
    });
    let clear_rooms = rooms.iter().enumerate().all(|(j, o)| {
        j == i
            || (at[0] - o.center[0]).hypot(at[1] - o.center[2])
                > o.half[0].max(o.half[2]) + r + LOBE_ROCK_M + 3.0
    });
    let clear_lines = lines.iter().all(|(pa, pb, pts, w)| {
        // Its own room's ways leave by other sides (`off_ways`), but past
        // the wall they still need rock beside them.
        let own = *pa == i || *pb == i;
        pts.iter().all(|q| {
            let inside = own && (q[0] - room.center[0]).hypot(q[2] - room.center[2]) < dx.hypot(dz);
            inside || (at[0] - q[0]).hypot(at[1] - q[2]) > r + w * 0.5 + LOBE_ROCK_M
        })
    });
    let clear_fixtures = fixtures
        .iter()
        .all(|f| (at[0] - f.at[0]).hypot(at[1] - f.at[2]) > r + 4.0);
    let clear_lobes = lobes.iter().enumerate().all(|(j, ls)| {
        j == i
            || ls.iter().all(|l| {
                let c = map_of(&rooms[j], l);
                (at[0] - c[0]).hypot(at[1] - c[1]) > r + l.size[0].max(l.size[2]) + LOBE_ROCK_M
            })
    });
    h >= crate::dungeon::MIN_HEADROOM_M + 0.2
        && room.center[1] + h <= roof_limit
        && off_ways
        && clear_rooms
        && clear_lines
        && clear_fixtures
        && clear_lobes
}

/// A lobe of room `room` at the map point `at`, in the room's own frame.
fn lobe(room: &DelveRoom, at: [f32; 2], r: f32, h: f32, rng: &mut Rng) -> Lobe {
    let (s, c) = room.yaw_deg.to_radians().sin_cos();
    let (dx, dz) = (at[0] - room.center[0], at[1] - room.center[2]);
    Lobe {
        at: [dx * c - dz * s, dx * s + dz * c],
        size: [r, h, r * rng.range([0.8, 1.25])],
    }
}

/// Whether the map point `q` is at least `margin` outside room `room`'s core
/// and every one of its lobes.
fn clear_of(room: &DelveRoom, shape: &RoomShape, q: &[f32; 3], margin: f32) -> bool {
    let core = (q[0] - room.center[0]).hypot(q[2] - room.center[2])
        > room.half[0].max(room.half[2]) + margin;
    core && shape.lobes.iter().all(|l| {
        let c = map_of(room, l);
        (q[0] - c[0]).hypot(q[2] - c[1]) > l.size[0].max(l.size[2]) + margin
    })
}

/// A lobe's middle on the map (x, z).
fn map_of(room: &DelveRoom, l: &Lobe) -> [f32; 2] {
    let (dx, dz) = crate::dungeon::chamber_to_map(room.yaw_deg, l.at);
    [room.center[0] + dx, room.center[2] + dz]
}

/// Points along a polyline about every `step` metres (plan distance).
fn sample(points: &[[f32; 3]], step: f32) -> Vec<[f32; 3]> {
    let mut out = vec![];
    for w in points.windows(2) {
        let len = (w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2]);
        let n = (len / step).ceil().max(1.0) as usize;
        for k in 0..n {
            let t = k as f32 / n as f32;
            out.push([
                w[0][0] + (w[1][0] - w[0][0]) * t,
                w[0][1] + (w[1][1] - w[0][1]) * t,
                w[0][2] + (w[1][2] - w[0][2]) * t,
            ]);
        }
    }
    if let Some(last) = points.last() {
        out.push(*last);
    }
    out
}
