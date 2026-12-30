//! The ways of the flying china, laid once over the palace's own decks,
//! flights and wells, then only read.
use super::super::super::*;
use solvane_base::ease::smoothstep;
use std::f32::consts::TAU;

/// A place every so many metres.
const EVERY: f32 = 0.25;
/// Corners are cut this far, m.
const SOFT: f32 = 2.2;

/// Over the floor: a cup clears a tall man's head and the camera behind him.
const FLY_M: f32 = 2.35;
/// To the right of the lane's middle: the rail is at 2.65.
const FLY_SIDE: f32 = 1.55;
const MARCH_SIDE: f32 = 1.95;

pub(super) struct Route {
    line: Vec<Vec3>,
    /// Where the china turns round at the table, m along the way.
    pub served: f32,
}

pub(super) struct Step {
    pub at: Vec3,
    /// Where it goes, level.
    pub dir: Vec3,
    /// To the right of it.
    pub side: Vec3,
    /// How hard it turns, -1 to 1.
    pub bank: f32,
}

/// The middle line of a way through the house, with its height over the floor
/// and its distance to the right told apart until the end.
struct Survey<'a> {
    house: &'a Palace,
    line: Vec<Vec3>,
    side: f32,
}

impl Survey<'_> {
    fn deck(&self, key: &str) -> Vec3 {
        self.house.decks[key].center
    }

    fn to(&mut self, p: Vec3) {
        self.line.push(p);
    }

    /// From deck to deck, by the flight between them or up a well of light.
    fn walk(&mut self, keys: &[&str]) {
        for pair in keys.windows(2) {
            let (a, b) = (self.deck(pair[0]), self.deck(pair[1]));
            self.to(a);
            let near = |p: Vec3, q: Vec3| p.distance_squared(q) < 0.01;
            let flight = self.house.walks.iter().find_map(|f| {
                // A flight begins and ends on the rims of its two decks.
                let on = |c: Vec3, half: Vec3, p: Vec3| (p - c).abs().cmple(half + 0.01).all();
                let (da, db) = (self.house.decks[pair[0]].half, self.house.decks[pair[1]].half);
                if on(a, da, f.start) && on(b, db, f.end) {
                    Some([f.start, f.end])
                } else if on(b, db, f.start) && on(a, da, f.end) {
                    Some([f.end, f.start])
                } else {
                    None
                }
            });
            let well = near(a.with_y(0.), b.with_y(0.));
            assert!(flight.is_some() || well, "no way from {} to {}", pair[0], pair[1]);
            for p in flight.into_iter().flatten() {
                self.to(p);
            }
            self.to(b);
        }
    }

    /// The way over the floor made into the way through the air. `closed`: its end is its beginning.
    fn finish(self, high: f32) -> Vec<Vec3> {
        let mut dense: Vec<Vec3> = vec![];
        let n = self.line.len();
        for i in 0..n {
            let (a, b) = (self.line[i], self.line[(i + 1) % n]);
            let steps = (a.distance(b) / EVERY).round() as usize;
            dense.extend((0..steps).map(|k| a.lerp(b, k as f32 / steps as f32)));
        }
        let middle = softened(&dense, SOFT);
        let n = middle.len();
        let mut right = X;
        let moved: Vec<Vec3> = (0..n)
            .map(|i| {
                let d = middle[(i + 2) % n] - middle[(i + n - 2) % n];
                let level = d.with_y(0.);
                // In a well there is no right hand: it winds round the light instead.
                let climbs = smoothstep(1.2, 4., d.y.abs() / level.length().max(1e-3));
                if level.length() > 0.12 {
                    right = level.normalize().cross(Y);
                }
                let wind = Quat::from_rotation_y(TAU * (middle[i].y / 12.));
                let round = wind * right * 1.3;
                middle[i] + Y * high + (right * self.side_at(middle[i])).lerp(round, climbs)
            })
            .collect();
        softened(&moved, 1.4)
    }

    /// Between the pillars round Theodric's table there is less room.
    fn side_at(&self, p: Vec3) -> f32 {
        let c = self.deck("crown");
        let near = if (p.y - c.y).abs() < 1. { smoothstep(16., 11., p.distance(c)) } else { 0. };
        self.side * (1. - 0.68 * near)
    }
}

/// Each place the mean of its neighbours up to `reach` metres off, on a way without ends.
fn softened(line: &[Vec3], reach: f32) -> Vec<Vec3> {
    let (n, r) = (line.len(), (reach / EVERY) as usize);
    let mut sum: Vec3 = (0..=2 * r).map(|k| line[(n + k - r) % n]).sum();
    (0..n)
        .map(|i| {
            let mean = sum / (2 * r + 1) as f32;
            sum += line[(i + r + 1) % n] - line[(i + n - r) % n];
            mean
        })
        .collect()
}

impl Route {
    /// Out of the kitchen, over the landing, up both wells and round the table
    /// in the crown, and the same way back on the other side of the lanes.
    pub fn supper(house: &Palace) -> Self {
        let up = ["landing", "rotunda", "first_foot", "first_lip", "gallery", "clock_foot", "clock_lip", "clock", "dusk", "night", "dawn"];
        let mut s = Survey { house, line: vec![], side: FLY_SIDE };
        let cook = s.deck("kitchen");
        // In from the landing, round over the cook's table, and out again.
        let round = [(0., -17., 0.), (-0.4, -9., 0.), (0.6, -1., 0.), (2.6, 3.6, 0.), (6., 4.6, 0.1), (9.2, 3.2, 0.), (9.6, -0.6, 0.), (6., -3.4, -0.2), (2., -6.5, 0.), (0., -11., 0.), (0., -17., 0.)];
        for (x, z, y) in round {
            s.to(cook + Vec3::new(x, y, z));
        }
        s.walk(&up);
        let crown = s.deck("crown");
        let north = crown - Z * 18.;
        // The last flight begins at the rim of its landing.
        let last = s.deck("dawn") + Z * house.decks["dawn"].half.z;
        s.to(last);
        let table = [(0., -13.), (0., -8.7), (1.6, -6.6), (2.7, -3.), (1.4, -0.2), (-1.4, -0.2), (-2.8, -3.), (-1.6, -6.6), (0., -8.7), (0., -13.)];
        s.to(north);
        for (i, (x, z)) in table.into_iter().enumerate() {
            // They come down to the table to be seen, and up again.
            let low = if (3..=5).contains(&i) { -0.35 } else { 0. };
            s.to(crown + Vec3::new(x, low, z));
        }
        s.to(north);
        s.to(last);
        let mut down = up;
        down.reverse();
        s.walk(&down);
        let line = s.finish(FLY_M);
        let far = crown + Vec3::new(0., 2., 0.5);
        let served = line.iter().enumerate().min_by(|a, b| a.1.distance(far).total_cmp(&b.1.distance(far))).map_or(0, |(i, _)| i);
        Self { served: served as f32 * EVERY, line }
    }

    /// Where the spoons go: out of the library, down at the fork, a look at
    /// the cold bowl, on under the suns to the laboratory, and home over the bridges.
    pub fn low_way(house: &Palace) -> Self {
        let mut s = Survey { house, line: vec![], side: MARCH_SIDE };
        s.walk(&["library", "fork", "spoons", "bowl"]);
        let bowl = s.deck("bowl");
        // Once round it, and off again.
        let stand = bowl + Vec3::new(1., 0., 2.);
        for k in 0..=8 {
            let a = TAU * (k as f32 / 8.);
            s.to(stand + Vec3::new(a.sin() * -0.6, 0., -a.cos() * 0.6));
        }
        s.walk(&["bowl", "spoons", "platter", "basin", "merge", "laboratory", "east_bridge", "gallery", "west_bridge"]);
        let line = s.finish(0.02);
        Self { served: f32::INFINITY, line }
    }

    pub fn long(&self) -> f32 {
        self.line.len() as f32 * EVERY
    }

    /// Where party `g` of `all` is when the first has gone `gone` metres in all.
    pub fn party(&self, gone: f64, g: usize, all: usize) -> f32 {
        let long = f64::from(self.long());
        (gone + long * g as f64 / all as f64).rem_euclid(long) as f32
    }

    fn spot(&self, s: f32) -> Vec3 {
        let i = (s / EVERY).rem_euclid(self.line.len() as f32);
        let k = i as usize % self.line.len();
        self.line[k].lerp(self.line[(k + 1) % self.line.len()], i.fract())
    }

    pub fn at(&self, s: f32) -> Step {
        let (a, b, c) = (self.spot(s - 0.7), self.spot(s), self.spot(s + 0.7));
        let level = |d: Vec3| d.with_y(0.);
        let dir = level(c - a).try_normalize().unwrap_or(X);
        let bend = level(b - a).cross(level(c - b)).y / (level(b - a).length() * level(c - b).length()).max(1e-3);
        Step { at: b, dir, side: dir.cross(Y), bank: (bend * 2.2).clamp(-1., 1.) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Over a floor all the way, or in the middle of a well, and never through
    /// a rail, a wall or a pillar.
    #[test]
    #[ignore = "slow: the whole continent and the palace's own masonry"]
    fn the_china_keeps_to_the_lanes_and_clear_of_the_masonry() {
        let root = solvane_base::repo::data();
        let land = crate::land::game_continent(root, crate::land::game_area().unwrap(), 8.).unwrap();
        let house = Palace::survey(&land).unwrap();
        let build = house.build().unwrap();
        let walls: Vec<_> = build.cover().collect();
        for (name, way, high, clear) in [("supper", Route::supper(&house), FLY_M, 0.3), ("spoons", Route::low_way(&house), 0., 0.12)] {
            println!("{name}: {} m, {} places, served at {}", way.long(), way.line.len(), way.served);
            // For cameras: where it is every five metres.
            println!("{name} {:?}", way.line.iter().step_by(20).map(|p| p.to_array().map(|v| v.round() as i32)).collect::<Vec<_>>());
            let mut bad = vec![];
            for (i, p) in way.line.iter().enumerate() {
                let at = house.origin + *p;
                let floor = house.floor((at - Y * high).to_array());
                let well = house.wells.iter().any(|w| flat_gap(w.foot, at) < 3.4);
                if !well && !floor.is_some_and(|y| (at.y - y - high).abs() < 0.9) {
                    bad.push(format!("{i}: no floor under {p}"));
                }
                for b in &walls {
                    let d = gap(b, at + Y * if high > 0. { 0.1 } else { 0.5 });
                    if d < clear {
                        bad.push(format!("{i}: {d:.2} m from a wall at {p}"));
                        break;
                    }
                }
            }
            assert!(bad.is_empty(), "{name}: {} places\n{}", bad.len(), bad.iter().step_by((bad.len() / 30).max(1)).cloned().collect::<Vec<_>>().join("\n"));
        }
    }

    /// How far `p` is from the box, m; 0 inside.
    fn gap(b: &engine::settlement::solids::SolidBox, p: Vec3) -> f32 {
        let own = p - Vec3::from_array(b.center.map(|v| v as f32));
        let own = Quat::from_rotation_x((b.pitch_deg as f32).to_radians())
            * Quat::from_rotation_y((-b.yaw_deg as f32).to_radians())
            * own;
        (own.abs() - Vec3::from_array(b.half.map(|v| v as f32))).max(Vec3::ZERO).length()
    }

    fn flat_gap(a: Vec3, b: Vec3) -> f32 {
        solvane_base::flat::dist(a, b)
    }

    #[test]
    fn a_way_without_ends_is_even_and_has_no_corner() {
        let square = [Vec3::ZERO, X * 20., X * 20. + Z * 20., Z * 20.];
        let mut dense = vec![];
        for i in 0..4 {
            dense.extend((0..80).map(|k| square[i].lerp(square[(i + 1) % 4], k as f32 / 80.)));
        }
        let way = Route { line: softened(&dense, SOFT), served: 0. };
        assert_eq!(way.long(), 80.);
        let mut was = way.at(-0.1).dir;
        for i in 0..800 {
            let step = way.at(i as f32 * 0.1);
            assert!(step.dir.dot(was) > 0.97, "a corner at {}", i as f32 * 0.1);
            assert!(step.at.distance(way.spot(i as f32 * 0.1 + 0.1)) < 0.12);
            was = step.dir;
        }
    }
}
