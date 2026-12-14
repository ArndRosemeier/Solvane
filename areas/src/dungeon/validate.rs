//! Two-stage deterministic delve validator (`< 2 ms` per delve).
//!
//! - Stage 1 (`validate_graph`): pure topological checks on [`CyclicGraph`]
//!   (`KeyDeadlock`, `LockBypass`, `IsolatedRoom`, `SealedReturn`,
//!   `StrandedParty`, `BrokenReveal`).
//! - Stage 2 (`validate_geometry`): checks the realized [`Warren`] and
//!   [`DelvePlan`] against `Warren::problems`, 3D `Grate` sightlines +
//!   jamb infill sealing, and dry reachable fixture placement.

use super::cyclic::{CyclicGraph, LinkKind, Pattern};
use super::delves::{DelvePlan, FixtureKind, InfillBox};
use super::Warren;
use std::collections::{BTreeSet, VecDeque};
use std::fmt;

/// Minimum inside lever offset beyond the mechanism leaf half-depth (`0.1 m`).
const LEVER_MIN_SIDE_M: f32 = 0.1;
/// Conservative swim speed used for sump escape validation (`m/s`), well below
/// live swim speed (~3.3 m/s) so `<= 12 s` stays comfortably inside `breath_s: 30`.
pub const CONSERVATIVE_SWIM_MPS: f32 = 2.5;
/// Maximum allowed swim-out duration from a flooded sump (seconds).
pub const MAX_SUMP_SWIM_S: f32 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidationStage {
    Graph,
    Geometry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureRule {
    KeyDeadlock,
    LockBypass,
    IsolatedRoom,
    SealedReturn,
    StrandedParty,
    BrokenReveal,
    WarrenProblem,
    BrokenSight,
    UnreachableFixture,
    InterfloorBreach,
    ImpassableStair,
    UnsafeDrop,
    ClimbableDrop,
    TrappedHazard,
    MandatoryHazard,
}

/// Structured failure diagnostic always recording `site_id`, `seed`, `attempt`,
/// `stage`, and `rule`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeedFailure {
    pub site_id: String,
    pub seed: u64,
    pub attempt: u32,
    pub stage: ValidationStage,
    pub rule: FailureRule,
    pub detail: String,
}

impl fmt::Display for SeedFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (seed={}, attempt={}, {:?}/{:?}): {}",
            self.site_id, self.seed, self.attempt, self.stage, self.rule, self.detail
        )
    }
}

fn fail(
    site_id: &str,
    seed: u64,
    attempt: u32,
    stage: ValidationStage,
    rule: FailureRule,
    detail: impl Into<String>,
) -> SeedFailure {
    SeedFailure {
        site_id: site_id.to_string(),
        seed,
        attempt,
        stage,
        rule,
        detail: detail.into(),
    }
}

/// Simulate forward progression from `start`, optionally keeping `sealed_link`
/// permanently impassable, skipping `excluded_rooms`, and starting with
/// `pre_keys` already unlocked. Returns `(visited_rooms, opened_oneway_links)`.
fn simulate_progression_with(
    graph: &CyclicGraph,
    start: usize,
    sealed_link: Option<usize>,
    excluded_rooms: &BTreeSet<usize>,
    pre_keys: &BTreeSet<usize>,
) -> (BTreeSet<usize>, BTreeSet<usize>) {
    let mut visited = BTreeSet::new();
    let mut opened_oneways = BTreeSet::new();
    if start >= graph.rooms.len() || excluded_rooms.contains(&start) {
        return (visited, opened_oneways);
    }
    visited.insert(start);

    loop {
        let mut changed = false;
        for link in &graph.links {
            if sealed_link == Some(link.id) {
                continue;
            }
            if excluded_rooms.contains(&link.a) || excluded_rooms.contains(&link.b) {
                continue;
            }
            match link.kind {
                LinkKind::Open | LinkKind::Door => {
                    if visited.contains(&link.a) && visited.insert(link.b) {
                        changed = true;
                    }
                    if visited.contains(&link.b) && visited.insert(link.a) {
                        changed = true;
                    }
                }
                LinkKind::Grate => {}
                LinkKind::Drop { .. } => {
                    if visited.contains(&link.a) && visited.insert(link.b) {
                        changed = true;
                    }
                }
                LinkKind::OneWay => {
                    if visited.contains(&link.a) {
                        if opened_oneways.insert(link.id) {
                            changed = true;
                        }
                        if visited.insert(link.b) {
                            changed = true;
                        }
                    } else if opened_oneways.contains(&link.id) && visited.contains(&link.b) {
                        if visited.insert(link.a) {
                            changed = true;
                        }
                    }
                }
                LinkKind::Locked { key_room } => {
                    if visited.contains(&key_room) || pre_keys.contains(&key_room) {
                        if visited.contains(&link.a) && visited.insert(link.b) {
                            changed = true;
                        }
                        if visited.contains(&link.b) && visited.insert(link.a) {
                            changed = true;
                        }
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    (visited, opened_oneways)
}

fn simulate_progression(
    graph: &CyclicGraph,
    start: usize,
    sealed_link: Option<usize>,
) -> (BTreeSet<usize>, BTreeSet<usize>) {
    simulate_progression_with(
        graph,
        start,
        sealed_link,
        &BTreeSet::new(),
        &BTreeSet::new(),
    )
}

/// Shortest hop distances from `start` under a fixed set of unlocked keys and
/// open one-way links (never reversing a `Drop` and never crossing a `Grate`).
fn shortest_hops(
    graph: &CyclicGraph,
    start: usize,
    unlocked_keys: &BTreeSet<usize>,
    open_oneways: &BTreeSet<usize>,
    allow_oneway: bool,
) -> Vec<Option<usize>> {
    let n = graph.rooms.len();
    let mut dist = vec![None; n];
    if start >= n {
        return dist;
    }
    dist[start] = Some(0);
    let mut queue = VecDeque::new();
    queue.push_back(start);

    while let Some(u) = queue.pop_front() {
        let du = dist[u].unwrap();
        for link in &graph.links {
            let next = match link.kind {
                LinkKind::Open | LinkKind::Door => link.across(u),
                LinkKind::Grate => None,
                LinkKind::Drop { .. } => (link.a == u).then_some(link.b),
                LinkKind::OneWay => {
                    if !allow_oneway {
                        None
                    } else if open_oneways.contains(&link.id) {
                        link.across(u)
                    } else if link.a == u {
                        Some(link.b)
                    } else {
                        None
                    }
                }
                LinkKind::Locked { key_room } => {
                    if unlocked_keys.contains(&key_room) {
                        link.across(u)
                    } else {
                        None
                    }
                }
            };
            if let Some(v) = next {
                if v < n && dist[v].is_none() {
                    dist[v] = Some(du + 1);
                    queue.push_back(v);
                }
            }
        }
    }
    dist
}

/// Verify whether a single solo player currently in `room` can escape back to
/// `graph.entrance` without reversing any `Drop` and without any other player
/// opening levers or collecting optional-branch keys.
pub fn solo_can_escape(graph: &CyclicGraph, room: usize) -> bool {
    // Only keys strictly required on EVERY path from entrance to `room` are
    // guaranteed to be held by a solo player standing in `room`.
    let mut must_keys = BTreeSet::new();
    for link in &graph.links {
        if let LinkKind::Locked { key_room } = link.kind {
            let (without_lock, _) = simulate_progression(graph, graph.entrance, Some(link.id));
            if !without_lock.contains(&room) {
                must_keys.insert(key_room);
            }
        }
    }
    let (back_reach, _) =
        simulate_progression_with(graph, room, None, &BTreeSet::new(), &must_keys);
    back_reach.contains(&graph.entrance)
}

/// Stage 1: pure graph validation (`KeyDeadlock`, `LockBypass`, `IsolatedRoom`,
/// `SealedReturn`, `StrandedParty`, `BrokenReveal`).
pub fn validate_graph(
    graph: &CyclicGraph,
    site_id: &str,
    seed: u64,
    attempt: u32,
) -> Vec<SeedFailure> {
    let mut out = Vec::new();
    let n = graph.rooms.len();
    if n == 0 || graph.entrance >= n || graph.goal >= n {
        out.push(fail(
            site_id,
            seed,
            attempt,
            ValidationStage::Graph,
            FailureRule::IsolatedRoom,
            "invalid entrance or goal room index",
        ));
        return out;
    }

    // 1. KeyDeadlock & LockBypass on every Locked link.
    for link in &graph.links {
        if let LinkKind::Locked { key_room } = link.kind {
            if key_room >= n {
                out.push(fail(
                    site_id,
                    seed,
                    attempt,
                    ValidationStage::Graph,
                    FailureRule::KeyDeadlock,
                    format!(
                        "locked link {} references out-of-range key_room {key_room}",
                        link.id
                    ),
                ));
                continue;
            }
            let (without_lock, _) = simulate_progression(graph, graph.entrance, Some(link.id));
            if !without_lock.contains(&key_room) {
                out.push(fail(
                    site_id,
                    seed,
                    attempt,
                    ValidationStage::Graph,
                    FailureRule::KeyDeadlock,
                    format!(
                        "key room {key_room} is unreachable without passing locked link {} ({} -> {})",
                        link.id, link.a, link.b
                    ),
                ));
            }
            if without_lock.contains(&link.a) && without_lock.contains(&link.b) {
                out.push(fail(
                    site_id,
                    seed,
                    attempt,
                    ValidationStage::Graph,
                    FailureRule::LockBypass,
                    format!(
                        "both ends ({} and {}) of locked link {} are reachable without unlocking it",
                        link.a, link.b, link.id
                    ),
                ));
            }
        }
    }

    // 2. IsolatedRoom: every room must be reachable from entrance.
    let (visited, opened_oneways) = simulate_progression(graph, graph.entrance, None);
    for room in &graph.rooms {
        if !visited.contains(&room.id) {
            out.push(fail(
                site_id,
                seed,
                attempt,
                ValidationStage::Graph,
                FailureRule::IsolatedRoom,
                format!(
                    "room {} ({}) is unreachable from entrance {}",
                    room.id, room.piece_id, graph.entrance
                ),
            ));
        }
    }

    // 3. StrandedParty: from EVERY forward-reachable room (including Drop
    // landings and every key_room), a single solo player must be able to return
    // to entrance without reversing any Drop and without another player.
    for &r in &visited {
        if !solo_can_escape(graph, r) {
            out.push(fail(
                site_id,
                seed,
                attempt,
                ValidationStage::Graph,
                FailureRule::StrandedParty,
                format!(
                    "solo player in room {r} ({}) cannot return to entrance {} without reversing a drop or relying on another player",
                    graph.rooms[r].piece_id, graph.entrance
                ),
            ));
        }
    }

    // 4. SealedReturn: return from goal to entrance must exist without
    // reversing drops, and if `BarredReturn` is present, a reachable `OneWay`
    // shortcut must make the return strictly shorter than the inbound route.
    let forward_no_shortcut =
        shortest_hops(graph, graph.entrance, &visited, &BTreeSet::new(), false);
    let return_with_shortcut = shortest_hops(graph, graph.goal, &visited, &opened_oneways, true);
    match return_with_shortcut[graph.entrance] {
        None => {
            out.push(fail(
                site_id,
                seed,
                attempt,
                ValidationStage::Graph,
                FailureRule::SealedReturn,
                format!(
                    "goal {} has no walkable return path to entrance {}",
                    graph.goal, graph.entrance
                ),
            ));
        }
        Some(ret_hops) => {
            if graph.patterns.contains(&Pattern::BarredReturn) {
                let has_open_oneway = graph
                    .links
                    .iter()
                    .any(|l| matches!(l.kind, LinkKind::OneWay) && visited.contains(&l.a));
                let inbound = forward_no_shortcut[graph.goal].unwrap_or(usize::MAX);
                if !has_open_oneway || ret_hops >= inbound {
                    out.push(fail(
                        site_id,
                        seed,
                        attempt,
                        ValidationStage::Graph,
                        FailureRule::SealedReturn,
                        format!(
                            "barred-return shortcut failed (open_oneway={has_open_oneway}, return_hops={ret_hops}, inbound_hops={inbound})"
                        ),
                    ));
                }
            }
        }
    }

    // 5. BrokenReveal: for every Grate link (a = viewer, b = target), the
    // viewer must be visited strictly before the target on the inbound run.
    for link in &graph.links {
        if matches!(link.kind, LinkKind::Grate) {
            let da = forward_no_shortcut.get(link.a).copied().flatten();
            let db = forward_no_shortcut.get(link.b).copied().flatten();
            match (da, db) {
                (Some(va), Some(vb)) if va < vb => {}
                _ => {
                    out.push(fail(
                        site_id,
                        seed,
                        attempt,
                        ValidationStage::Graph,
                        FailureRule::BrokenReveal,
                        format!(
                            "grate link {} viewer room {} (dist={da:?}) must be reached before target room {} (dist={db:?})",
                            link.id, link.a, link.b
                        ),
                    ));
                }
            }
        }
    }

    out
}

/// Top walking elevation of a supporting `InfillBox` covering `(x, z)`, if any.
fn landing_slab_top(slabs: &[InfillBox], x: f32, z: f32, expected_y: f32) -> Option<f32> {
    let mut best: Option<f32> = None;
    for b in slabs {
        let (s, c) = b.yaw_deg.to_radians().sin_cos();
        let (dx, dz) = (x - b.center[0], z - b.center[2]);
        let lx = dx * c - dz * s;
        let lz = dx * s + dz * c;
        if lx.abs() <= b.half[0] + 0.2 && lz.abs() <= b.half[2] + 0.2 {
            let top = b.center[1] + b.half[1];
            if best.is_none_or(|prev| (top - expected_y).abs() < (prev - expected_y).abs()) {
                best = Some(top);
            }
        }
    }
    best
}

fn support_elevation(warren: &Warren, slabs: &[InfillBox], p: [f32; 3]) -> Option<f32> {
    let slab_y = landing_slab_top(slabs, p[0], p[2], p[1]);
    let carved_y = warren.floor_below([p[0], p[1] + 1.5, p[2]], 3.5);
    match (slab_y, carved_y) {
        (Some(a), Some(b)) => Some(if (a - p[1]).abs() <= (b - p[1]).abs() {
            a
        } else {
            b
        }),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

/// Stage 2: geometric validation against the carved [`Warren`] and shared
/// [`DelvePlan`].
pub fn validate_geometry(
    warren: &Warren,
    plan: &DelvePlan,
    height: impl Fn(f32, f32) -> f32,
) -> Vec<SeedFailure> {
    let mut out = Vec::new();
    let sid = &plan.id;
    let seed = plan.seed;
    let attempt = plan.attempt;

    // 1. Baseline Warren checks (headroom, rock cover, grade, bounds).
    for prob in warren.problems(height) {
        out.push(fail(
            sid,
            seed,
            attempt,
            ValidationStage::Geometry,
            FailureRule::WarrenProblem,
            prob,
        ));
    }

    let infill = plan.infill_boxes();
    let all_solids = plan.structural_boxes();

    // 2. Fixture dry-floor, open-air, lever side, and infill clearance checks.
    for fx in &plan.fixtures {
        let probe = [fx.at[0], fx.at[1] + 1.6, fx.at[2]];
        match warren.dry_floor_below(probe, 3.5) {
            Some(fl) if (fl - fx.at[1]).abs() < 0.65 => {}
            other => {
                out.push(fail(
                    sid,
                    seed,
                    attempt,
                    ValidationStage::Geometry,
                    FailureRule::UnreachableFixture,
                    format!(
                        "fixture {} not on dry carved floor (got {other:?}, expected {:.2})",
                        fx.id, fx.at[1]
                    ),
                ));
            }
        }

        // Non-doorway fixtures must sit in open air and outside solid infill.
        if fx.frame.is_none() {
            let chest_p = [fx.at[0], fx.at[1] + 1.2, fx.at[2]];
            if warren.open(chest_p) <= 0.2 {
                out.push(fail(
                    sid,
                    seed,
                    attempt,
                    ValidationStage::Geometry,
                    FailureRule::UnreachableFixture,
                    format!("fixture {} is embedded in rock", fx.id),
                ));
            }
            if infill.iter().any(|b| b.contains(chest_p, 0.25)) {
                out.push(fail(
                    sid,
                    seed,
                    attempt,
                    ValidationStage::Geometry,
                    FailureRule::UnreachableFixture,
                    format!("fixture {} overlaps doorway masonry infill", fx.id),
                ));
            }
        }

        match &fx.kind {
            FixtureKind::Grate {
                viewer_room,
                target_room,
                ..
            } => {
                let va = plan.rooms[*viewer_room].center;
                let vb = plan.rooms[*target_room].center;
                let eye_a = [va[0], va[1] + 1.5, va[2]];
                let eye_b = [vb[0], vb[1] + 1.5, vb[2]];
                if !warren.clear_line(eye_a, eye_b) {
                    out.push(fail(
                        sid,
                        seed,
                        attempt,
                        ValidationStage::Geometry,
                        FailureRule::BrokenSight,
                        format!(
                            "grate {} has no clear 3D rock sightline from room {} to room {}",
                            fx.id, viewer_room, target_room
                        ),
                    ));
                }
                if infill.iter().any(|b| b.blocks_segment(eye_a, eye_b)) {
                    out.push(fail(
                        sid,
                        seed,
                        attempt,
                        ValidationStage::Geometry,
                        FailureRule::BrokenSight,
                        format!(
                            "grate {} masonry infill occludes the centre sightline",
                            fx.id
                        ),
                    ));
                }
                if let Some(frame) = &fx.frame {
                    // Verify jamb infill seals outside the opening past the carved passage width.
                    let half_open = frame.opening_width_m * 0.5;
                    let jamb_outer = half_open + frame.infill[0].half[0] * 2.0;
                    if jamb_outer < frame.carved_width_m * 0.5 + 1.0 {
                        out.push(fail(
                            sid,
                            seed,
                            attempt,
                            ValidationStage::Geometry,
                            FailureRule::UnreachableFixture,
                            format!(
                                "grate {} jamb infill outer span {jamb_outer:.2} m does not seal carved half-width {:.2} m",
                                fx.id,
                                frame.carved_width_m * 0.5
                            ),
                        ));
                    }
                }
            }
            FixtureKind::BarredReturn { lever } => {
                let (s, c) = fx.yaw_deg.to_radians().sin_cos();
                let side = (lever[0] - fx.at[0]) * s + (lever[2] - fx.at[2]) * c;
                if side <= LEVER_MIN_SIDE_M {
                    out.push(fail(
                        sid,
                        seed,
                        attempt,
                        ValidationStage::Geometry,
                        FailureRule::UnreachableFixture,
                        format!(
                            "barred return {} lever side {side:.2} <= {LEVER_MIN_SIDE_M}",
                            fx.id
                        ),
                    ));
                }
                let lever_eye = [lever[0], lever[1] + 1.4, lever[2]];
                if warren
                    .dry_floor_below([lever[0], lever[1] + 1.6, lever[2]], 3.5)
                    .is_none()
                    || warren.open(lever_eye) <= 0.2
                    || infill.iter().any(|b| b.contains(lever_eye, 0.15))
                {
                    out.push(fail(
                        sid,
                        seed,
                        attempt,
                        ValidationStage::Geometry,
                        FailureRule::UnreachableFixture,
                        format!(
                            "barred return {} lever at {:?} is blocked or off dry floor",
                            fx.id, lever
                        ),
                    ));
                }
            }
            FixtureKind::KeySource { .. }
            | FixtureKind::ProgressDoor { .. }
            | FixtureKind::Chest { .. }
            | FixtureKind::Reliquary { .. } => {}
        }
    }

    // 3. InterfloorBreach: overlapping non-adjacent multi-storey footprints
    // must keep `upper_floor_y - lower_roof_y >= 3.5 m` with solid mid-slab
    // (`Warren::open <= -0.5`).
    for i in 0..plan.rooms.len() {
        for j in (i + 1)..plan.rooms.len() {
            let si = plan.graph.rooms.get(i).map_or(0, |r| r.storey);
            let sj = plan.graph.rooms.get(j).map_or(0, |r| r.storey);
            if si == sj {
                continue;
            }
            let adjacent = plan
                .graph
                .links
                .iter()
                .any(|l| (l.a == i && l.b == j) || (l.a == j && l.b == i));
            if adjacent {
                continue;
            }
            let (upper, lower) = if plan.rooms[i].center[1] >= plan.rooms[j].center[1] {
                (&plan.rooms[i], &plan.rooms[j])
            } else {
                (&plan.rooms[j], &plan.rooms[i])
            };
            let rx = upper.half[0].max(upper.half[2]) + lower.half[0].max(lower.half[2]);
            let dist_xz =
                (upper.center[0] - lower.center[0]).hypot(upper.center[2] - lower.center[2]);
            if dist_xz < rx {
                let lower_roof_y = lower.center[1] + lower.half[1];
                let upper_floor_y = upper.center[1];
                let slab_gap = upper_floor_y - lower_roof_y;
                let mid = [
                    0.5 * (upper.center[0] + lower.center[0]),
                    0.5 * (upper_floor_y + lower_roof_y),
                    0.5 * (upper.center[2] + lower.center[2]),
                ];
                let mid_open = warren.open(mid);
                if slab_gap < 3.5 || mid_open > -0.5 {
                    out.push(fail(
                        sid,
                        seed,
                        attempt,
                        ValidationStage::Geometry,
                        FailureRule::InterfloorBreach,
                        format!(
                            "non-adjacent storeys {} and {} overlap with gap {slab_gap:.2} m (< 3.5 m) or mid-slab open {mid_open:.2} (> -0.5)",
                            upper.piece_id, lower.piece_id
                        ),
                    ));
                }
            }
        }
    }

    // 4. ImpassableStair: width >= 2.8 m, riser <= 0.20 m, tread >= 0.30 m,
    // headroom >= 3.4 m along the flight, and both landings within ±0.12 m.
    for st in &plan.stairs {
        let riser = st.riser_m();
        let tread = st.tread_m();
        if st.width_m < 2.8 || st.steps == 0 || riser <= 0.0 || riser > 0.20 || tread < 0.30 {
            out.push(fail(
                sid,
                seed,
                attempt,
                ValidationStage::Geometry,
                FailureRule::ImpassableStair,
                format!(
                    "stair {} failed step metrics (width={:.2} m, riser={riser:.3} m, tread={tread:.3} m)",
                    st.id, st.width_m
                ),
            ));
        }
        // Headroom >= 3.4 m along the entire flight.
        let mut headroom_ok = true;
        for k in 0..=8 {
            let t = k as f32 / 8.0;
            let px = st.bottom_at[0] + (st.top_at[0] - st.bottom_at[0]) * t;
            let py = st.bottom_at[1] + (st.top_at[1] - st.bottom_at[1]) * t;
            let pz = st.bottom_at[2] + (st.top_at[2] - st.bottom_at[2]) * t;
            for h in [1.0f32, 2.0, 3.0, 3.4] {
                if warren.open([px, py + h, pz]) <= 0.0 {
                    headroom_ok = false;
                    break;
                }
            }
            if !headroom_ok {
                break;
            }
        }
        if !headroom_ok {
            out.push(fail(
                sid,
                seed,
                attempt,
                ValidationStage::Geometry,
                FailureRule::ImpassableStair,
                format!("stair {} has less than 3.4 m clear headroom", st.id),
            ));
        }
        // Bottom & top landing elevation within ±0.12 m of floor_below or landing slab.
        let (sy, cy) = st.yaw_deg.to_radians().sin_cos();
        let bot_probe = [
            st.bottom_at[0] - sy * 0.35,
            st.bottom_at[1],
            st.bottom_at[2] - cy * 0.35,
        ];
        let top_probe = [
            st.top_at[0] + sy * 0.35,
            st.top_at[1],
            st.top_at[2] + cy * 0.35,
        ];
        match support_elevation(warren, &plan.landing_slabs, bot_probe) {
            Some(fl) if (fl - st.bottom_at[1]).abs() <= 0.12 => {}
            other => {
                out.push(fail(
                    sid,
                    seed,
                    attempt,
                    ValidationStage::Geometry,
                    FailureRule::ImpassableStair,
                    format!(
                        "stair {} bottom landing off by > 0.12 m (got {other:?}, expected {:.2})",
                        st.id, st.bottom_at[1]
                    ),
                ));
            }
        }
        match support_elevation(warren, &plan.landing_slabs, top_probe) {
            Some(fl) if (fl - st.top_at[1]).abs() <= 0.12 => {}
            other => {
                out.push(fail(
                    sid,
                    seed,
                    attempt,
                    ValidationStage::Geometry,
                    FailureRule::ImpassableStair,
                    format!(
                        "stair {} top landing off by > 0.12 m (got {other:?}, expected {:.2})",
                        st.id, st.top_at[1]
                    ),
                ));
            }
        }
    }

    // 5. UnsafeDrop & ClimbableDrop: 2.8 <= Δy <= 4.8 m, overhang >= 1.4 m into
    // open air blocking climb, clear dry landing pad r >= 2.5 m.
    for drop in &plan.drops {
        if !(2.8..=4.8).contains(&drop.drop_m) {
            out.push(fail(
                sid,
                seed,
                attempt,
                ValidationStage::Geometry,
                FailureRule::UnsafeDrop,
                format!(
                    "drop link {} height {:.2} m outside safe one-way band 2.8..=4.8 m",
                    drop.link_id, drop.drop_m
                ),
            ));
        }
        if drop.landing_radius_m < 2.5 {
            out.push(fail(
                sid,
                seed,
                attempt,
                ValidationStage::Geometry,
                FailureRule::UnsafeDrop,
                format!(
                    "drop link {} landing radius {:.2} m < 2.5 m",
                    drop.link_id, drop.landing_radius_m
                ),
            ));
        }
        // Check dry, flat, solid-free landing pad across r = 2.5 m.
        let mut pad_ok = true;
        let mut samples = vec![[drop.landing_at[0], drop.landing_at[2]]];
        for r in [1.25f32, 2.45] {
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                samples.push([
                    drop.landing_at[0] + a.cos() * r,
                    drop.landing_at[2] + a.sin() * r,
                ]);
            }
        }
        for [sx, sz] in samples {
            let probe = [sx, drop.landing_at[1] + 1.8, sz];
            let floor_ok = warren
                .dry_floor_below(probe, 3.5)
                .is_some_and(|fl| (fl - drop.landing_at[1]).abs() <= 0.45);
            let air_ok = warren.open([sx, drop.landing_at[1] + 1.4, sz]) > 0.1;
            let solid_hit = all_solids
                .iter()
                .any(|b| b.contains([sx, drop.landing_at[1] + 1.0, sz], 0.15));
            if !floor_ok || !air_ok || solid_hit {
                pad_ok = false;
                break;
            }
        }
        if !pad_ok {
            out.push(fail(
                sid,
                seed,
                attempt,
                ValidationStage::Geometry,
                FailureRule::UnsafeDrop,
                format!(
                    "drop link {} landing pad at {:?} is wet, rough, or obstructed",
                    drop.link_id, drop.landing_at
                ),
            ));
        }

        // ClimbableDrop: cantilever overhang >= 1.4 m past back_wall into open air.
        let (ds, dc) = drop.yaw_deg.to_radians().sin_cos();
        let slab_front = (drop.slab.center[0] - drop.back_wall.center[0]) * ds
            + (drop.slab.center[2] - drop.back_wall.center[2]) * dc
            + drop.slab.half[2];
        let wall_front = drop.back_wall.half[2];
        let actual_overhang = slab_front - wall_front;
        let underside_y = drop.slab.center[1] - drop.slab.half[1];
        let under_lip_air =
            warren.open([drop.lip_at[0], drop.lip_at[1] - 1.8, drop.lip_at[2]]) > 0.0;
        if drop.overhang_m < 1.4
            || actual_overhang < 1.4
            || !under_lip_air
            || underside_y < drop.landing_at[1] + 2.8
        {
            out.push(fail(
                sid,
                seed,
                attempt,
                ValidationStage::Geometry,
                FailureRule::ClimbableDrop,
                format!(
                    "drop link {} overhang {:.2} m (measured {actual_overhang:.2} m, air_below={under_lip_air}) does not block climbing",
                    drop.link_id, drop.overhang_m
                ),
            ));
        }
    }

    // 6. MandatoryHazard: removing all hazard/flooded rooms must leave a valid
    // `entrance -> goal -> entrance` path.
    let mut hazard_rooms: BTreeSet<usize> = BTreeSet::new();
    for h in &plan.hazards {
        hazard_rooms.insert(h.room);
    }
    for s in &plan.sumps {
        hazard_rooms.insert(s.room);
    }
    for r in &plan.rooms {
        if warren
            .water_level(r.center[0], r.center[2])
            .is_some_and(|w| w > r.center[1] + 0.25)
        {
            hazard_rooms.insert(r.id);
        }
    }
    if !hazard_rooms.is_empty() {
        let (fwd, _) = simulate_progression_with(
            &plan.graph,
            plan.graph.entrance,
            None,
            &hazard_rooms,
            &BTreeSet::new(),
        );
        let (ret, _) =
            simulate_progression_with(&plan.graph, plan.graph.goal, None, &hazard_rooms, &fwd);
        if hazard_rooms.contains(&plan.graph.entrance)
            || hazard_rooms.contains(&plan.graph.goal)
            || !fwd.contains(&plan.graph.goal)
            || !ret.contains(&plan.graph.entrance)
        {
            out.push(fail(
                sid,
                seed,
                attempt,
                ValidationStage::Geometry,
                FailureRule::MandatoryHazard,
                format!(
                    "removing hazard rooms {hazard_rooms:?} breaks entrance -> goal -> entrance path"
                ),
            ));
        }
    }

    // 7. TrappedHazard: every thermal hazard point reaches `escape_at` within
    // <= 6.0 m on dry open floor, and every flooded sump swims to `escape_at`
    // within <= 12.0 s.
    for h in &plan.hazards {
        let dist = (h.escape_at[0] - h.center[0]).hypot(h.escape_at[2] - h.center[2]);
        let worst_m = h.radius_m + dist;
        let esc_dry = warren
            .dry_floor_below([h.escape_at[0], h.escape_at[1] + 1.6, h.escape_at[2]], 3.5)
            .is_some_and(|fl| (fl - h.escape_at[1]).abs() < 0.65);
        let esc_open = warren.open([h.escape_at[0], h.escape_at[1] + 1.4, h.escape_at[2]]) > 0.2;
        let clear = warren.clear_line(
            [h.center[0], h.center[1] + 1.4, h.center[2]],
            [h.escape_at[0], h.escape_at[1] + 1.4, h.escape_at[2]],
        );
        let timing_ok = h.period_s >= 4.0
            && h.warn_frac > 0.0
            && h.active_frac > 0.0
            && h.warn_frac + h.active_frac < 1.0;
        if !esc_dry
            || !esc_open
            || !clear
            || dist <= h.radius_m + 0.25
            || worst_m > 6.0
            || !timing_ok
        {
            out.push(fail(
                sid,
                seed,
                attempt,
                ValidationStage::Geometry,
                FailureRule::TrappedHazard,
                format!(
                    "thermal hazard {} failed escape check (worst={worst_m:.2} m, dist={dist:.2} m, dry={esc_dry}, clear={clear}, timing={timing_ok})",
                    h.id
                ),
            ));
        }
    }
    for s in &plan.sumps {
        let dist = (s.escape_at[0] - s.center[0]).hypot(s.escape_at[2] - s.center[2]);
        let swim_s = (s.radius_m + dist) / CONSERVATIVE_SWIM_MPS;
        let esc_dry = warren
            .dry_floor_below([s.escape_at[0], s.escape_at[1] + 1.6, s.escape_at[2]], 3.5)
            .is_some();
        let clear = warren.clear_line(
            [s.center[0], s.water_level + 1.0, s.center[2]],
            [s.escape_at[0], s.escape_at[1] + 1.4, s.escape_at[2]],
        );
        if !esc_dry || !clear || dist <= s.radius_m + 0.25 || swim_s > MAX_SUMP_SWIM_S {
            out.push(fail(
                sid,
                seed,
                attempt,
                ValidationStage::Geometry,
                FailureRule::TrappedHazard,
                format!(
                    "flooded sump {} failed swim-out escape check (swim={swim_s:.2} s, dry={esc_dry}, clear={clear})",
                    s.id
                ),
            ));
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::cyclic::{Beat, GraphBuilder, RoomSize};

    fn valid_cistern_graph() -> CyclicGraph {
        let mut gb = GraphBuilder::new();
        let r0 = gb.room("room_0", Beat::Entrance, RoomSize::Medium, 0, 1, &[]);
        let r1 = gb.room("room_1", Beat::Build, RoomSize::Medium, 0, 1, &[]);
        let r2 = gb.room("room_2", Beat::Build, RoomSize::Medium, 0, 1, &[]);
        let r3 = gb.room("room_3", Beat::Side, RoomSize::Small, 0, 1, &[]);
        let r4 = gb.room("room_4", Beat::Climax, RoomSize::Large, 0, 1, &[]);
        gb.apply_seen_goal(r0, r4);
        gb.link(r0, r1, LinkKind::Open, &[]);
        gb.link(r1, r2, LinkKind::Open, &[]);
        gb.link(r2, r3, LinkKind::Open, &[]);
        gb.apply_lock_key(r2, r4, r3);
        gb.apply_barred_return(r4, r0);
        gb.finish(r0, r4)
    }

    #[test]
    fn valid_cyclic_graph_passes_stage_one() {
        let g = valid_cistern_graph();
        let errs = validate_graph(&g, "test_cistern", 42, 0);
        assert!(errs.is_empty(), "expected clean graph, got {errs:?}");
    }

    #[test]
    fn key_behind_its_own_lock_is_rejected_with_structured_diagnostic() {
        let mut gb = GraphBuilder::new();
        let r0 = gb.room("room_0", Beat::Entrance, RoomSize::Medium, 0, 1, &[]);
        let r1 = gb.room("room_1", Beat::Build, RoomSize::Medium, 0, 1, &[]);
        let r2 = gb.room("room_2", Beat::Climax, RoomSize::Large, 0, 1, &[]);
        gb.link(r0, r1, LinkKind::Open, &[]);
        // Key placed in r2, which is behind the locked door r1 -> r2!
        gb.apply_lock_key(r1, r2, r2);
        let g = gb.finish(r0, r2);

        let errs = validate_graph(&g, "deadlock_site", 9001, 3);
        let hit = errs
            .iter()
            .find(|e| e.rule == FailureRule::KeyDeadlock)
            .expect("must report KeyDeadlock");
        assert_eq!(hit.site_id, "deadlock_site");
        assert_eq!(hit.seed, 9001);
        assert_eq!(hit.attempt, 3);
        assert_eq!(hit.stage, ValidationStage::Graph);
    }

    #[test]
    fn lock_bypass_isolated_sealed_return_stranded_and_broken_reveal_are_caught() {
        // 1. LockBypass: open side passage bypasses the locked door to goal.
        let mut gb = GraphBuilder::new();
        let r0 = gb.room("r0", Beat::Entrance, RoomSize::Medium, 0, 1, &[]);
        let r1 = gb.room("r1", Beat::Side, RoomSize::Small, 0, 1, &[]);
        let r2 = gb.room("r2", Beat::Climax, RoomSize::Large, 0, 1, &[]);
        gb.link(r0, r1, LinkKind::Open, &[]);
        gb.apply_lock_key(r0, r2, r1);
        gb.link(r1, r2, LinkKind::Open, &[]); // bypasses the lock!
        let errs = validate_graph(&gb.finish(r0, r2), "bypass", 7, 1);
        assert!(errs
            .iter()
            .any(|e| e.rule == FailureRule::LockBypass && e.seed == 7 && e.attempt == 1));

        // 2. IsolatedRoom: disconnected room.
        let mut gb = GraphBuilder::new();
        let r0 = gb.room("r0", Beat::Entrance, RoomSize::Medium, 0, 1, &[]);
        let r1 = gb.room("r1", Beat::Climax, RoomSize::Large, 0, 1, &[]);
        let _r2 = gb.room("r2", Beat::Side, RoomSize::Small, 0, 1, &[]);
        gb.link(r0, r1, LinkKind::Open, &[]);
        let errs = validate_graph(&gb.finish(r0, r1), "iso", 8, 2);
        assert!(errs.iter().any(|e| e.rule == FailureRule::IsolatedRoom));

        // 3. SealedReturn & StrandedParty: one-way drop with no climb/return path back out.
        let mut gb = GraphBuilder::new();
        let r0 = gb.room("r0", Beat::Entrance, RoomSize::Medium, 0, 1, &[]);
        let r1 = gb.room("r1", Beat::Climax, RoomSize::Large, -1, 2, &[]);
        gb.link(r0, r1, LinkKind::Drop { height_m: 4.2 }, &[]);
        let errs = validate_graph(&gb.finish(r0, r1), "pit", 9, 0);
        assert!(errs.iter().any(|e| e.rule == FailureRule::SealedReturn));
        assert!(errs.iter().any(|e| e.rule == FailureRule::StrandedParty));

        // 4. BrokenReveal: grate viewer is deeper than the target (reversed reveal).
        let mut gb = GraphBuilder::new();
        let r0 = gb.room("r0", Beat::Entrance, RoomSize::Medium, 0, 1, &[]);
        let r1 = gb.room("r1", Beat::Build, RoomSize::Medium, 0, 1, &[]);
        let r2 = gb.room("r2", Beat::Climax, RoomSize::Large, 0, 1, &[]);
        gb.link(r0, r1, LinkKind::Open, &[]);
        gb.link(r1, r2, LinkKind::Open, &[]);
        // Grate has viewer=r2, target=r0 -> viewer reached AFTER target!
        gb.apply_seen_goal(r2, r0);
        let errs = validate_graph(&gb.finish(r0, r2), "reveal", 10, 4);
        assert!(errs
            .iter()
            .any(|e| e.rule == FailureRule::BrokenReveal && e.attempt == 4));

        // 5. Separated solo player trap: player drops from r0 to r1 before
        // visiting optional side key room r2, so solo player in r1 is trapped!
        let mut gb = GraphBuilder::new();
        let r0 = gb.room("r0", Beat::Entrance, RoomSize::Medium, 1, 1, &[]);
        let r1 = gb.room("r1", Beat::Climax, RoomSize::Large, 0, 2, &[]);
        let r2 = gb.room("r2", Beat::Side, RoomSize::Small, 1, 1, &[]);
        gb.link(r0, r2, LinkKind::Open, &[]);
        gb.apply_drop_in(r0, r1, 4.2);
        gb.apply_lock_key(r1, r0, r2);
        let errs = validate_graph(&gb.finish(r0, r1), "solo_trap", 11, 5);
        assert!(errs
            .iter()
            .any(|e| e.rule == FailureRule::StrandedParty && e.seed == 11 && e.attempt == 5));
    }

    /// Negative Stage 2 validator proofs: synthetic mutations on real seeded
    /// delves proving exact `SeedFailure` codes (`seed`, `attempt`, `rule`) for
    /// `InterfloorBreach`, `ImpassableStair`, `UnsafeDrop`, `ClimbableDrop`,
    /// `TrappedHazard`, and `MandatoryHazard`.
    #[test]
    fn stage_two_negative_validators_catch_all_phase_2b_failure_rules() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../data/world/veridia/delves.json");
        let delves = Warren::delves_flat(&path, 55.0).unwrap();
        let korrath_w = &delves[1];
        let base_plan = korrath_w.delve().unwrap().clone();
        let height = |x: f32, z: f32| korrath_w.shape_height(x, z, 55.0);

        // 1. InterfloorBreach: overlap non-adjacent upper r0 directly over lower r4
        // with < 3.5 m slab separation.
        {
            let mut p = base_plan.clone();
            p.seed = 4001;
            p.attempt = 2;
            p.rooms[4].center[0] = p.rooms[0].center[0];
            p.rooms[4].center[2] = p.rooms[0].center[2];
            let errs = validate_geometry(korrath_w, &p, height);
            let hit = errs
                .iter()
                .find(|e| e.rule == FailureRule::InterfloorBreach)
                .expect("must report InterfloorBreach");
            assert_eq!(
                (hit.seed, hit.attempt, hit.stage),
                (4001, 2, ValidationStage::Geometry)
            );
        }

        // 2. ImpassableStair: narrow stair with overly steep riser and shifted landing.
        {
            let mut p = base_plan.clone();
            p.seed = 4002;
            p.attempt = 3;
            p.stairs[0].width_m = 2.0;
            p.stairs[0].steps = 10; // riser 0.42 m > 0.20 m
            let errs = validate_geometry(korrath_w, &p, height);
            let hit = errs
                .iter()
                .find(|e| e.rule == FailureRule::ImpassableStair)
                .expect("must report ImpassableStair");
            assert_eq!(
                (hit.seed, hit.attempt, hit.stage),
                (4002, 3, ValidationStage::Geometry)
            );
        }

        // 3. UnsafeDrop: drop exceeds safe threshold (5.6 m > 4.8 m) & tiny pad.
        {
            let mut p = base_plan.clone();
            p.seed = 4003;
            p.attempt = 4;
            p.drops[0].drop_m = 5.6;
            p.drops[0].landing_radius_m = 1.5;
            let errs = validate_geometry(korrath_w, &p, height);
            let hit = errs
                .iter()
                .find(|e| e.rule == FailureRule::UnsafeDrop)
                .expect("must report UnsafeDrop");
            assert_eq!(
                (hit.seed, hit.attempt, hit.stage),
                (4003, 4, ValidationStage::Geometry)
            );
        }

        // 4. ClimbableDrop: insufficient overhang (< 1.4 m) allows climb-back.
        {
            let mut p = base_plan.clone();
            p.seed = 4004;
            p.attempt = 5;
            p.drops[0].overhang_m = 0.8;
            let errs = validate_geometry(korrath_w, &p, height);
            let hit = errs
                .iter()
                .find(|e| e.rule == FailureRule::ClimbableDrop)
                .expect("must report ClimbableDrop");
            assert_eq!(
                (hit.seed, hit.attempt, hit.stage),
                (4004, 5, ValidationStage::Geometry)
            );
        }

        // 5. TrappedHazard: escape point > 6.0 m away from farthest hazard point.
        {
            let mut p = base_plan.clone();
            p.seed = 4005;
            p.attempt = 6;
            p.hazards[0].escape_at[0] += 5.5;
            let errs = validate_geometry(korrath_w, &p, height);
            let hit = errs
                .iter()
                .find(|e| e.rule == FailureRule::TrappedHazard)
                .expect("must report TrappedHazard");
            assert_eq!(
                (hit.seed, hit.attempt, hit.stage),
                (4005, 6, ValidationStage::Geometry)
            );
        }

        // 6. MandatoryHazard: placing the hazard in the climax room makes it unavoidable.
        {
            let mut p = base_plan.clone();
            p.seed = 4006;
            p.attempt = 7;
            p.hazards[0].room = p.graph.goal;
            let errs = validate_geometry(korrath_w, &p, height);
            let hit = errs
                .iter()
                .find(|e| e.rule == FailureRule::MandatoryHazard)
                .expect("must report MandatoryHazard");
            assert_eq!(
                (hit.seed, hit.attempt, hit.stage),
                (4006, 7, ValidationStage::Geometry)
            );
        }
    }
}
