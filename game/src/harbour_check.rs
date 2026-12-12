//! Walk Valenport's actual port street in both directions. No jumps, flight
//! or repositioning after spawning by the market.
use super::*;
use solvane_game::towns::{MapTowns, Planned};

pub(super) struct Walk {
    town: Arc<Planned>,
    goals: Vec<Vec2>,
    next: usize,
    best: f32,
    elapsed: f32,
    progress: f32,
}

impl Walk {
    pub fn new(towns: &MapTowns) -> EngineResult<Self> {
        let town = towns
            .plan_of("valenport")
            .ok_or_else(|| bad("no Valenport"))?;
        let lane = town
            .plan
            .harbour_way()
            .ok_or_else(|| bad("missing port street"))?;
        let mut goals: Vec<_> = lane
            .pts
            .chunks_exact(2)
            .skip(1)
            .map(|p| Vec2::new(p[0] as f32, p[1] as f32))
            .collect();
        let h = town.plan.harbour.as_ref().unwrap();
        if h.piers.is_empty() {
            return Err(bad("no pier"));
        }
        let pair = |p: &[f64]| Vec2::new(p[0] as f32, p[1] as f32);
        let mid = h.edge.len() / 4;
        let street = goals.len() - 1;
        for pier in &h.piers {
            let from = goals.len() - 1;
            let root = Vec2::new(pier.x0 as f32, pier.z0 as f32);
            let head = Vec2::new(pier.x1 as f32, pier.z1 as f32);
            let root_i = h
                .edge
                .chunks_exact(2)
                .position(|p| pair(p) == root)
                .ok_or_else(|| bad("pier disconnected from quay"))?;
            // Follow the inside of the curved promenade past the cargo.
            // A straight chord cuts across dry land behind the quay.
            for step in 1..=mid.abs_diff(root_i) {
                let i = if root_i > mid { mid + step } else { mid - step };
                let a = pair(&h.back[i * 2..]);
                let b = pair(&h.edge[i * 2..]);
                goals.push(a.lerp(b, 0.22));
            }
            goals.extend([root, head + (root - head).normalize() * 3.]);
            for i in (from..goals.len() - 1).rev() {
                goals.push(goals[i]);
            }
        }
        for i in (0..street).rev() {
            goals.push(goals[i]);
        }
        Ok(Self {
            town,
            goals,
            next: 1,
            best: f32::INFINITY,
            elapsed: 0.,
            progress: 0.,
        })
    }

    pub fn start(&self) -> ([f32; 2], f32) {
        let d = self.goals[1] - self.goals[0];
        (self.goals[0].to_array(), d.x.atan2(d.y).to_degrees())
    }

    pub fn step(&mut self, world: &mut World, host: &mut Host, who: PlayerId, dt: f32) {
        self.elapsed += dt;
        if self.elapsed < 2. || self.next == self.goals.len() {
            return;
        }
        let player = host.player(who).unwrap();
        let [x, y, z] = player.feet;
        let delta = self.goals[self.next] - Vec2::new(x, z);
        let distance = delta.length();
        let deck = self
            .town
            .plan
            .harbour
            .as_ref()
            .unwrap()
            .floor(x.into(), z.into());
        let dry = !player.swim.swimming && deck.is_none_or(|h| y >= h as f32 - 0.25);
        if distance < self.best - 0.12 {
            self.best = distance;
            self.progress = self.elapsed;
        }
        let moving = self.elapsed - self.progress < 4.;
        if distance < 0.4 || !moving || !dry {
            println!(
                "harbour {:.1}s goal {}/{} {:?} feet {:?} deck {:?}",
                self.elapsed,
                self.next,
                self.goals.len() - 1,
                self.goals[self.next],
                player.feet,
                deck
            );
            if distance < 0.4 {
                self.next += 1;
                self.best = f32::INFINITY;
            }
        }
        let complete = self.next == self.goals.len();
        world.report("harbour_complete", complete);
        world.report("harbour_waypoint", (self.next - 1) as u32);
        world.report("harbour_walk_s", self.elapsed);
        world.check("the street, gate and pier allow progress", moving);
        world.check(
            "the walker stays above the harbour floor and out of the water",
            dry,
        );
        if complete || !moving || !dry {
            host.apply_intent(
                who,
                Intent::Move {
                    forward: 0.,
                    right: 0.,
                },
            );
            world.check("return to the market from the pier", complete);
            world.request_exit();
        } else {
            let d = self.goals[self.next] - Vec2::new(x, z);
            host.apply_intent(
                who,
                Intent::Face {
                    yaw_deg: d.x.atan2(d.y).to_degrees(),
                },
            );
            host.apply_intent(
                who,
                Intent::Move {
                    forward: 1.,
                    right: 0.,
                },
            );
        }
    }
}
