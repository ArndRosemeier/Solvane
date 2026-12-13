//! Two-stage deterministic delve validator (`< 2 ms` per delve).
//!
//! - Stage 1 (`validate_graph`): pure topological checks on [`CyclicGraph`]
//!   (`KeyDeadlock`, `LockBypass`, `IsolatedRoom`, `SealedReturn`,
//!   `StrandedParty`, `BrokenReveal`).
//! - Stage 2 (`validate_geometry`): checks the realized [`Warren`] and
//!   [`DelvePlan`] against `Warren::problems`, 3D `Grate` sightlines +
//!   jamb infill sealing, and dry reachable fixture placement.

use super::cyclic::{CyclicGraph, LinkKind, Pattern};
use super::delves::{DelvePlan, FixtureKind};
use super::Warren;
use std::collections::{BTreeSet, VecDeque};
use std::fmt;

/// Minimum inside lever offset beyond the mechanism leaf half-depth (`0.1 m`).
const LEVER_MIN_SIDE_M: f32 = 0.1;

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
/// permanently impassable. Returns `(visited_rooms, opened_oneway_links)`.
fn simulate_progression(
    graph: &CyclicGraph,
    start: usize,
    sealed_link: Option<usize>,
) -> (BTreeSet<usize>, BTreeSet<usize>) {
    let mut visited = BTreeSet::new();
    let mut opened_oneways = BTreeSet::new();
    if start >= graph.rooms.len() {
        return (visited, opened_oneways);
    }
    visited.insert(start);

    loop {
        let mut changed = false;
        for link in &graph.links {
            if sealed_link == Some(link.id) {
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
                    if visited.contains(&key_room) {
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
                    format!("locked link {} references out-of-range key_room {key_room}", link.id),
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
                format!("room {} ({}) is unreachable from entrance {}", room.id, room.piece_id, graph.entrance),
            ));
        }
    }

    // 3. StrandedParty: from every reachable room, a player must be able to
    // walk back to entrance without reversing any Drop (opening any OneWay
    // lever they can reach along the way).
    for &r in &visited {
        let (back_reach, _) = simulate_progression(graph, r, None);
        // Also allow traversing locks already unlocked during the delve run.
        let dist_back = shortest_hops(graph, r, &visited, &opened_oneways, true);
        if !back_reach.contains(&graph.entrance) && dist_back[graph.entrance].is_none() {
            out.push(fail(
                site_id,
                seed,
                attempt,
                ValidationStage::Graph,
                FailureRule::StrandedParty,
                format!("room {r} cannot return to entrance {} without reversing a drop", graph.entrance),
            ));
        }
    }

    // 4. SealedReturn: return from goal to entrance must exist without
    // reversing drops, and if `BarredReturn` is present, a reachable `OneWay`
    // shortcut must make the return strictly shorter than the inbound route.
    let forward_no_shortcut = shortest_hops(graph, graph.entrance, &visited, &BTreeSet::new(), false);
    let return_with_shortcut = shortest_hops(graph, graph.goal, &visited, &opened_oneways, true);
    match return_with_shortcut[graph.entrance] {
        None => {
            out.push(fail(
                site_id,
                seed,
                attempt,
                ValidationStage::Graph,
                FailureRule::SealedReturn,
                format!("goal {} has no walkable return path to entrance {}", graph.goal, graph.entrance),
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
                    format!("fixture {} not on dry carved floor (got {other:?}, expected {:.2})", fx.id, fx.at[1]),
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
                        format!("grate {} has no clear 3D rock sightline from room {} to room {}", fx.id, viewer_room, target_room),
                    ));
                }
                if infill.iter().any(|b| b.blocks_segment(eye_a, eye_b)) {
                    out.push(fail(
                        sid,
                        seed,
                        attempt,
                        ValidationStage::Geometry,
                        FailureRule::BrokenSight,
                        format!("grate {} masonry infill occludes the centre sightline", fx.id),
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
                        format!("barred return {} lever side {side:.2} <= {LEVER_MIN_SIDE_M}", fx.id),
                    ));
                }
                let lever_eye = [lever[0], lever[1] + 1.4, lever[2]];
                if warren.dry_floor_below([lever[0], lever[1] + 1.6, lever[2]], 3.5).is_none()
                    || warren.open(lever_eye) <= 0.2
                    || infill.iter().any(|b| b.contains(lever_eye, 0.15))
                {
                    out.push(fail(
                        sid,
                        seed,
                        attempt,
                        ValidationStage::Geometry,
                        FailureRule::UnreachableFixture,
                        format!("barred return {} lever at {:?} is blocked or off dry floor", fx.id, lever),
                    ));
                }
            }
            FixtureKind::KeySource { .. }
            | FixtureKind::ProgressDoor { .. }
            | FixtureKind::Reliquary { .. } => {}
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
        assert!(errs.iter().any(|e| e.rule == FailureRule::LockBypass && e.seed == 7 && e.attempt == 1));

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
        assert!(errs.iter().any(|e| e.rule == FailureRule::BrokenReveal && e.attempt == 4));
    }
}
