//! Deterministic cyclic dungeon graph vocabulary shared by delve generation,
//! geometry, fixture placement and validation.
//!
//! Aligned with `AssetGenerator/packages/dungeon` (`LinkKind`, `RoomSize`,
//! `Beat` and cycle pattern builders), scoped to the patterns used by
//! Solvane's mid-level delves (with `Drop` / `Gallery` ready for Phase 2B).

use serde::{Deserialize, Serialize};

/// How a link between two rooms (`a` and `b`) can be traversed or perceived.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LinkKind {
    /// Open archway or passage.
    Open,
    /// Plain unlocked door.
    Door,
    /// Locked door bound to a shared world-progress key found in `key_room`.
    Locked { key_room: usize },
    /// Barred on one side: passable from `a` to `b` only until its inside
    /// lever (on `a`'s side) is pulled, then permanently open both ways.
    OneWay,
    /// Permanent iron bars: sight passes straight through, walking and
    /// reaching are permanently blocked.
    Grate,
    /// One-way drop from `a` down into `b` (`height_m` vertical drop).
    Drop { height_m: f32 },
}

/// Room size class (mapped to chamber half-extents by the delve builder).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomSize {
    Nook,
    Small,
    Medium,
    Large,
}

/// Pacing beat of a room along the cyclic dungeon loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Beat {
    Entrance,
    Foreshadow,
    Build,
    Safe,
    Reveal,
    Climax,
    Exit,
    Side,
}

/// Cycle patterns composed into a delve graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Pattern {
    SeenGoal,
    LockKey,
    BarredReturn,
    DropIn,
    Gallery,
}

/// One room node in the abstract cyclic graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomNode {
    pub id: usize,
    pub piece_id: String,
    pub beat: Beat,
    pub size: RoomSize,
    pub storey: i32,
    pub height_storeys: u32,
    pub tags: Vec<String>,
}

/// One directed/typed link between rooms `a` and `b`.
#[derive(Clone, Debug, PartialEq)]
pub struct LinkEdge {
    pub id: usize,
    pub a: usize,
    pub b: usize,
    pub kind: LinkKind,
    pub tags: Vec<String>,
}

impl LinkEdge {
    /// The room across this link from `room`, if `room` is one of its ends.
    pub fn across(&self, room: usize) -> Option<usize> {
        if self.a == room {
            Some(self.b)
        } else if self.b == room {
            Some(self.a)
        } else {
            None
        }
    }
}

/// Abstract cyclic dungeon graph built before geometry and shared with
/// validation, fixture installation, and encounter placement.
#[derive(Clone, Debug, PartialEq)]
pub struct CyclicGraph {
    pub rooms: Vec<RoomNode>,
    pub links: Vec<LinkEdge>,
    pub entrance: usize,
    pub goal: usize,
    pub patterns: Vec<Pattern>,
}

/// Composable builder for deterministic cyclic dungeon graphs.
#[derive(Clone, Debug, Default)]
pub struct GraphBuilder {
    rooms: Vec<RoomNode>,
    links: Vec<LinkEdge>,
    patterns: Vec<Pattern>,
    next_link: usize,
}

impl GraphBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn room(
        &mut self,
        piece_id: impl Into<String>,
        beat: Beat,
        size: RoomSize,
        storey: i32,
        height_storeys: u32,
        tags: &[&str],
    ) -> usize {
        let id = self.rooms.len();
        self.rooms.push(RoomNode {
            id,
            piece_id: piece_id.into(),
            beat,
            size,
            storey,
            height_storeys,
            tags: tags.iter().map(|s| (*s).to_string()).collect(),
        });
        id
    }

    pub fn link(&mut self, a: usize, b: usize, kind: LinkKind, tags: &[&str]) -> usize {
        let id = self.next_link;
        self.next_link += 1;
        self.links.push(LinkEdge {
            id,
            a,
            b,
            kind,
            tags: tags.iter().map(|s| (*s).to_string()).collect(),
        });
        id
    }

    pub fn tag_room(&mut self, room: usize, tag: &str) {
        let tags = &mut self.rooms[room].tags;
        if !tags.iter().any(|t| t == tag) {
            tags.push(tag.to_string());
        }
    }

    /// Pattern `seen-goal`: permanent grate between `viewer` and `target` so
    /// the player sights the goal early without being able to cross.
    pub fn apply_seen_goal(&mut self, viewer: usize, target: usize) -> usize {
        self.push_pattern(Pattern::SeenGoal);
        self.tag_room(viewer, "seen-goal-viewer");
        self.tag_room(target, "seen-goal-target");
        self.link(viewer, target, LinkKind::Grate, &["seen-goal"])
    }

    /// Pattern `lock-key`: locked door between `from` and `to` bound to the
    /// progression key placed in `key_room`.
    pub fn apply_lock_key(&mut self, from: usize, to: usize, key_room: usize) -> usize {
        self.push_pattern(Pattern::LockKey);
        self.tag_room(key_room, "key");
        self.link(from, to, LinkKind::Locked { key_room }, &["lock-key"])
    }

    /// Pattern `barred-return`: lever-operated one-way shortcut from `inside`
    /// (`a`) back to `outside` (`b`), operated only from `inside`.
    pub fn apply_barred_return(&mut self, inside: usize, outside: usize) -> usize {
        self.push_pattern(Pattern::BarredReturn);
        self.link(inside, outside, LinkKind::OneWay, &["barred-return"])
    }

    fn push_pattern(&mut self, p: Pattern) {
        if !self.patterns.contains(&p) {
            self.patterns.push(p);
        }
    }

    pub fn finish(self, entrance: usize, goal: usize) -> CyclicGraph {
        CyclicGraph {
            rooms: self.rooms,
            links: self.links,
            entrance,
            goal,
            patterns: self.patterns,
        }
    }
}
