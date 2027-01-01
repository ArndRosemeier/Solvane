//! The rock before false walls, as the world shows it (`areas`' `plug.rs` says what it is). While
//! a wall is shut the land runs on across the passage and the wall behind it is not drawn. When it
//! gives way the land is made anew without that rock, in the background, and only when the
//! new ground stands does the wall turn. The rock comes back to a wall that was shut again once
//! nobody is near to see it.
use super::SyncedFixture;
use crate::host::Host;
use crate::intent::PlayerId;
use engine::prelude::*;
use solvane_areas::dungeon::{Secret, Warren};
use std::sync::Arc;

/// Nobody sees the rock come back from so far away (m).
const BACK_FROM_M: f32 = 45.;
/// Whoever is within this is looked after every frame, all others now and then (m, s).
const NEAR_M: f32 = 12.;
const LOOKS_EVERY_S: f32 = 0.5;
/// The new ground is looked for over everybody's heads (m), and not for longer than this (s).
const LOOKS_AT_M: f32 = 2.6;
const WAITS_S: f32 = 4.;

/// What stands round the part of a false wall that turns.
#[derive(engine_shelf::Keep)]
pub(super) struct PreparedWall {
    pub warren: usize,
    pub secret: Secret,
    pub stands: PreparedMesh,
    pub at: Place,
}

#[derive(Clone, Copy, PartialEq)]
enum Rock {
    There,
    /// For so long the land has been made anew without it (s).
    Going(f32),
    Gone,
}

struct Wall {
    warren: usize,
    secret: Secret,
    foot: Vec3,
    /// Out of its face.
    out: Vec3,
    stands: EntityId,
    leaf: Vec<EntityId>,
    rock: Rock,
}

pub(super) struct Rocks {
    dungeons: Vec<Arc<Warren>>,
    walls: Vec<Wall>,
    since_s: f32,
}

/// Takes the rock before every false wall that `opened` names out of the land, and out of the way
/// of whoever stands at `feet`: before the land is streamed.
pub fn lay(dungeons: &[Arc<Warren>], opened: &[String], feet: Option<[f32; 3]>) {
    for w in dungeons {
        for s in w.false_walls() {
            w.unplug(&s.id, opened.contains(&s.id) || feet.is_some_and(|p| w.plug_buries(&s.id, p)));
        }
    }
}

impl Rocks {
    pub fn spawn(walls: Vec<PreparedWall>, dungeons: &[Arc<Warren>], synced: &[SyncedFixture], world: &mut World, host: &Host) -> EngineResult<Self> {
        let mut rocks = Self { dungeons: dungeons.to_vec(), walls: vec![], since_s: 0. };
        for w in walls {
            let stands = world.place_prepared(w.stands, w.at)?;
            // (Its bodies stand there by themselves.)
            world.set_passable(stands, true)?;
            let leaf = synced.iter().filter(|fx| fx.id == w.secret.id).flat_map(|fx| fx.parts.iter().map(|(id, _)| *id)).collect();
            let foot = Vec3::from_array(w.secret.at);
            let out = Quat::from_rotation_y(w.secret.yaw_deg.to_radians()) * Vec3::Z;
            let mut wall = Wall { warren: w.warren, secret: w.secret, foot, out, stands, leaf, rock: Rock::Gone };
            if !host.mechanism_open(&wall.secret.id) {
                rocks.change(world, &wall, false);
                wall.rock = Rock::There;
                wall.draw(world, false)?;
            } else {
                rocks.change(world, &wall, true);
            }
            rocks.walls.push(wall);
        }
        Ok(rocks)
    }

    /// Takes the rock out of the land (`gone`) or puts it back.
    fn change(&self, world: &mut World, wall: &Wall, gone: bool) {
        if let Some([low, high]) = self.dungeons[wall.warren].unplug(&wall.secret.id, gone) {
            world.refresh_land(low, high);
        }
    }

    /// Whether the door `id` has to wait: it is a false wall and the rock is still before it.
    pub fn holds(&self, id: &str) -> bool {
        self.walls.iter().any(|w| w.rock != Rock::Gone && w.secret.id == id)
    }

    /// The false walls that the rock hides just now.
    pub fn there(&self, id: &str) -> bool {
        self.walls.iter().any(|w| w.rock == Rock::There && w.secret.id == id)
    }

    /// `who` looks on.
    pub fn sync(&mut self, world: &mut World, host: &Host, who: PlayerId, dt: f32) -> EngineResult<()> {
        let Some(feet) = host.player(who).map(|p| p.feet) else { return Ok(()) };
        self.since_s += dt;
        let all = self.since_s >= LOOKS_EVERY_S;
        if all {
            self.since_s = 0.;
        }
        for i in 0..self.walls.len() {
            let wall = &self.walls[i];
            let far = wall.foot.distance(Vec3::from_array(feet));
            if !all && far > NEAR_M && !matches!(wall.rock, Rock::Going(_)) {
                continue;
            }
            let open = host.mechanism_open(&wall.secret.id);
            let next = match wall.rock {
                // (Somebody may have been carried into the hidden way, or left off there.)
                Rock::There if open || self.dungeons[wall.warren].plug_buries(&wall.secret.id, feet) => {
                    self.change(world, wall, true);
                    wall.draw(world, true)?;
                    Rock::Going(0.)
                }
                Rock::Going(s) if s > WAITS_S || wall.stands_free(world) => {
                    wall.dust(world)?;
                    Rock::Gone
                }
                Rock::Going(s) => Rock::Going(s + dt),
                Rock::Gone if !open && far > BACK_FROM_M => {
                    self.change(world, wall, false);
                    wall.draw(world, false)?;
                    Rock::There
                }
                same => same,
            };
            self.walls[i].rock = next;
        }
        Ok(())
    }
}

impl Wall {
    fn draw(&self, world: &mut World, drawn: bool) -> EngineResult<()> {
        self.leaf.iter().chain([&self.stands]).try_for_each(|id| world.set_unseen(*id, !drawn))
    }

    /// Whether the new ground is there: whoever looks at it from the room sees the wall that turns.
    fn stands_free(&self, world: &World) -> bool {
        let before = self.secret.rock_m[1] + 0.4;
        let eye = self.foot + Vec3::Y * LOOKS_AT_M + self.out * before;
        world.cast_ray(eye, -self.out, before + 0.5).is_none_or(|hit| hit.entity.is_some_and(|id| self.leaf.contains(&id)))
    }

    /// What held it for years comes down: dust along its edges, and crumbs.
    fn dust(&self, world: &mut World) -> EngineResult<()> {
        const HALF_M: f32 = 1.25;
        const HIGH_M: f32 = 2.7;
        let side = self.out.cross(Vec3::Y);
        let spot = |x: f32, y: f32| self.foot + side * x + Vec3::Y * y + self.out * (self.secret.rock_m[1].max(0.3) + 0.1);
        let sides = (0..6).flat_map(|i| [-1., 1.].map(|x| (x * HALF_M, 0.2 + i as f32 * 0.5)));
        let over = (0..5).map(|i| ((i as f32 - 2.) * 0.5, HIGH_M));
        for (x, y) in sides.chain(over) {
            let puff = ParticleEmitter::dust(spot(x, y), 0.2, rgb(132, 104, 74)).with_burst_count(5).with_lifetime(1.8);
            world.particles_mut().burst(puff.with_velocity(self.out * 0.3 - Vec3::Y * 0.35))?;
        }
        for x in [-0.8, 0., 0.8] {
            world.particles_mut().burst(ParticleEmitter::debris(spot(x, HIGH_M - 0.3), rgb(112, 96, 78), 9, 0.9))?;
        }
        Ok(())
    }
}
