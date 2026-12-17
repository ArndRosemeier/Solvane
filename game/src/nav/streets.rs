//! Walks in three dimensions. Only explicit, shared vertices are junctions.
//! Precompute distances between junctions on the planning worker. Keep the
//! original samples between them so a turn never cuts across a rail or trunk.
use engine::prelude::Vec3;
use std::collections::{HashMap, VecDeque};

type Key = [i32; 3];
fn key(p: Vec3) -> Key {
    p.to_array().map(|x| (x * 1000.).round() as i32)
}

struct Link {
    ends: [usize; 2],
    points: Vec<Vec3>,
    distance: Vec<f32>,
}

#[derive(Clone, Copy)]
struct Hop {
    cost: f32,
    link: usize,
}

pub(crate) struct Streets {
    links: Vec<Link>,
    hops: Vec<Vec<Hop>>,
    nearby: HashMap<[i32; 2], Vec<(usize, usize)>>,
}

fn cell(p: Vec3) -> [i32; 2] {
    [p.x, p.z].map(|x| (x / 16.).floor() as i32)
}

impl Streets {
    pub fn new(origin: Vec3, lanes: Vec<Vec<Vec3>>) -> Self {
        let mut count = HashMap::new();
        for p in lanes.iter().flatten() {
            *count.entry(key(*p)).or_insert(0) += 1;
        }
        let mut ids = HashMap::new();
        let mut id = |p| {
            let n = ids.len();
            *ids.entry(key(p)).or_insert(n)
        };
        let mut links = Vec::new();
        let mut nearby = HashMap::<_, Vec<_>>::new();
        for lane in lanes {
            let mut first = 0;
            for i in 1..lane.len() {
                if i + 1 < lane.len() && count[&key(lane[i])] < 2 {
                    continue;
                }
                let ends = [id(lane[first]), id(lane[i])];
                // Long, straight approaches can have only two samples.
                // Keep both steering and rejoining a street local.
                let mut points = vec![lane[first] + origin];
                for pair in lane[first..=i].windows(2) {
                    let steps = (pair[0].distance(pair[1]) / 2.).ceil().max(1.) as usize;
                    for k in 1..steps {
                        points.push(origin + pair[0].lerp(pair[1], k as f32 / steps as f32));
                    }
                    points.push(origin + pair[1]);
                }
                first = i;
                let mut distance = vec![0.];
                for (j, &p) in points.iter().enumerate() {
                    nearby.entry(cell(p)).or_default().push((links.len(), j));
                    if j > 0 {
                        distance.push(distance[j - 1] + p.distance(points[j - 1]));
                    }
                }
                links.push(Link {
                    ends,
                    points,
                    distance,
                });
            }
        }
        let hops = Self::shortest(&links, ids.len());
        Self {
            links,
            hops,
            nearby,
        }
    }

    fn shortest(links: &[Link], n: usize) -> Vec<Vec<Hop>> {
        let mut hops = vec![
            vec![
                Hop {
                    cost: f32::INFINITY,
                    link: usize::MAX
                };
                n
            ];
            n
        ];
        for (i, row) in hops.iter_mut().enumerate() {
            row[i].cost = 0.;
        }
        for (i, l) in links.iter().enumerate() {
            let cost = *l.distance.last().unwrap();
            let [a, b] = l.ends;
            if cost < hops[a][b].cost {
                hops[a][b] = Hop { cost, link: i };
                hops[b][a] = hops[a][b];
            }
        }
        for via in 0..n {
            for a in 0..n {
                let first = hops[a][via];
                if !first.cost.is_finite() {
                    continue;
                }
                for b in 0..n {
                    let cost = first.cost + hops[via][b].cost;
                    if cost < hops[a][b].cost {
                        hops[a][b] = Hop { cost, ..first };
                    }
                }
            }
        }
        hops
    }

    pub fn walks(&self) -> impl Iterator<Item = &[Vec3]> {
        self.links.iter().map(|l| l.points.as_slice())
    }

    pub fn within_reach(&self, at: [f32; 3]) -> bool {
        self.nearest(Vec3::from_array(at)).is_some()
    }

    fn nearest(&self, at: Vec3) -> Option<(usize, usize)> {
        let [x, z] = cell(at);
        let mut best = None;
        let mut dist = 16. * 16.;
        for i in x - 1..=x + 1 {
            for j in z - 1..=z + 1 {
                for &(l, k) in self.nearby.get(&[i, j]).into_iter().flatten() {
                    let d = self.links[l].points[k].distance_squared(at);
                    if d < dist {
                        dist = d;
                        best = Some((l, k));
                    }
                }
            }
        }
        best
    }

    pub fn path(&self, start: Vec3, end: Vec3) -> Option<VecDeque<Vec3>> {
        let (a, i) = self.nearest(start)?;
        let (b, j) = self.nearest(end)?;
        let (from, to) = (&self.links[a], &self.links[b]);
        let mut best = if a == b {
            (from.distance[i] - to.distance[j]).abs()
        } else {
            f32::INFINITY
        };
        let mut pair = None;
        for (s, &u) in from.ends.iter().enumerate() {
            for (t, &v) in to.ends.iter().enumerate() {
                let d = from.cost(i, s) + self.hops[u][v].cost + to.cost(j, t);
                if d < best {
                    best = d;
                    pair = Some((s, t));
                }
            }
        }
        let mut path = VecDeque::new();
        if let Some((s, t)) = pair {
            from.append(i, from.last(s), &mut path);
            let mut u = from.ends[s];
            let v = to.ends[t];
            while u != v {
                let link = &self.links[self.hops[u][v].link];
                let side = usize::from(link.ends[1] == u);
                link.append(link.last(side), link.last(1 - side), &mut path);
                u = link.ends[1 - side];
            }
            to.append(to.last(t), j, &mut path);
        } else if a == b {
            from.append(i, j, &mut path);
        } else {
            return None;
        }
        while path.len() > 1 && path[0] == path[1] {
            path.pop_front();
        }
        // Replanning to follow a moving leader must not turn a walker
        // back towards the closest sample they have already passed.
        if path.len() > 1 && (start - path[0]).dot(path[1] - path[0]) > 0. {
            path.pop_front();
        }
        path.push_back(end);
        Some(path)
    }
}

impl Link {
    fn last(&self, side: usize) -> usize {
        side * (self.points.len() - 1)
    }
    fn cost(&self, i: usize, side: usize) -> f32 {
        (self.distance[i] - self.distance[self.last(side)]).abs()
    }
    fn append(&self, a: usize, b: usize, path: &mut VecDeque<Vec3>) {
        if a <= b {
            path.extend(&self.points[a..=b]);
        } else {
            path.extend(self.points[b..=a].iter().rev());
        }
    }
}

pub(super) struct Journey {
    goal: Vec3,
    path: VecDeque<Vec3>,
}

impl Journey {
    pub fn steer(
        current: &mut std::collections::BTreeMap<super::UnitId, Self>,
        unit: super::UnitId,
        streets: &Streets,
        feet: Vec3,
        goal: Vec3,
    ) -> Vec3 {
        if feet.distance_squared(goal) < 2.5 * 2.5 {
            current.remove(&unit);
            return goal;
        }
        if current.get(&unit).is_none_or(|j| {
            j.goal.distance(goal) > super::REPLAN_M
                || j.path.front().is_none_or(|p| p.distance(feet) > 16.)
        }) {
            let Some(path) = streets.path(feet, goal) else {
                current.remove(&unit);
                return feet;
            };
            current.insert(unit, Self { goal, path });
        }
        let route = current.get_mut(&unit).unwrap();
        while route
            .path
            .front()
            .is_some_and(|p| (*p - feet).with_y(0.).length() < 0.28)
        {
            route.path.pop_front();
        }
        route.path.front().copied().unwrap_or(goal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_spans_and_a_moving_leader_keep_the_follower_moving_forward() {
        let start = Vec3::ZERO;
        let end = Vec3::X * 100.;
        let streets = Streets::new(start, vec![vec![start, end]]);
        let mut current = std::collections::BTreeMap::new();
        let mut feet = start;
        for i in 0..300 {
            let goal = Vec3::X * (40. + 2. * (i / 10) as f32);
            let next = Journey::steer(&mut current, 1, &streets, feet, goal);
            assert!(next.x > feet.x && next.x - feet.x <= 2.5);
            feet.x += 0.21;
        }
    }

    #[test]
    fn crossing_walks_require_an_actual_stair() {
        let a = Vec3::ZERO;
        let b = Vec3::Y * 7.;
        let c = Vec3::X * 11.;
        let d = b + c;
        let mut lanes = vec![vec![a, c], vec![b, d]];
        assert!(Streets::new(a, lanes.clone()).path(a, b).is_none());
        lanes.push(vec![c, d]);
        let streets = Streets::new(a, lanes);
        for (from, to) in [(a, b), (b, a)] {
            let path = streets.path(from, to).unwrap();
            assert!(path.contains(&c) && path.contains(&d));
        }
    }
}
