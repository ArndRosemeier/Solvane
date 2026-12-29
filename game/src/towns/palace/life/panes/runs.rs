//! Where in the house one can walk along glass that is taller than a person:
//! the walls of the rooms and the arcades of the level bridges. The same
//! edges and the same bays as `glass` sets its panes by.
use super::*;

/// How far before the pane the pictures lie. The posts and rails stand out
/// farther, so they cut the figures as they do the glass.
pub(super) const OFF: f32 = 0.02;

pub(super) struct Run {
    /// On the floor under one end, local to the house. From there it goes
    /// `along`, which is to the right for who looks at it from `inward`.
    pub a: Vec3,
    pub along: Vec3,
    pub inward: Vec3,
    pub len: f32,
    pub bays: usize,
    /// The room it stands in, or the two that a bridge joins.
    pub place: String,
}

impl Run {
    fn new(p: Vec3, q: Vec3, inward: Vec3, bay_m: f32, place: String) -> Self {
        let along = Y.cross(inward);
        let a = if (q - p).dot(along) > 0. { p } else { q };
        let len = p.distance(q);
        Self { a, along, inward, len, bays: (len / bay_m).ceil() as usize, place }
    }

    /// The post between two panes, or at an end.
    pub fn post(&self, i: usize) -> f32 {
        self.len * i.min(self.bays) as f32 / self.bays as f32
    }

    /// How far along `p` is, and how far before the glass.
    pub fn of(&self, p: Vec3) -> (f32, f32) {
        let d = p - self.a;
        (d.dot(self.along), d.dot(self.inward))
    }

    /// Where a sheet stands `s` along and `up` over the floor.
    pub fn stand(&self, s: f32, up: f32, off: f32) -> Place {
        let p = self.a + self.along * s + Y * up + self.inward * off;
        Place::new(p.x, p.y, p.z).with_yaw_deg(solvane_base::flat::yaw_of(self.inward))
    }
}

pub(super) fn runs(house: &Palace) -> Vec<Run> {
    let mut out = vec![];
    for (key, deck) in &house.decks {
        if !house.source.rooms.contains_key(*key) {
            continue;
        }
        for dir in [X, -X, Z, -Z] {
            let v = dir.cross(Y);
            let edge = deck.center + deck.half * dir;
            let w = deck.half.dot(v.abs());
            let mut wall = |p: f32, q: f32| out.push(Run::new(edge + v * p, edge + v * q, -dir, 4.3, key.to_string()));
            if deck.exits.contains(&dir) {
                wall(-w, -HALF);
                wall(HALF, w);
            } else {
                wall(-w, w);
            }
        }
    }
    // (The stairs have such panes too, but nobody in them walks uphill.)
    let level = |f: &&Flight| f.start.y == f.end.y && f.run > 19. && (0. ..38.).contains(&f.start.y) && f.start.z > -40.;
    for f in house.walks.iter().filter(level) {
        let side = f.dir.cross(Y);
        let at = |p: Vec3| house.decks.iter().find(|(_, d)| (d.center - p).with_y(0.).abs().cmple(d.half + 0.1).all() && d.center.y == p.y);
        let place = [f.start, f.end].map(|p| at(p).map_or("", |(key, _)| *key)).join("-");
        for s in [-1., 1.] {
            let edge = side * s * HALF;
            out.push(Run::new(f.start + edge, f.end + edge, -side * s, 5.5, place.clone()));
        }
    }
    out
}
