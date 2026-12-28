//! Grated street and field shafts and the inn's barred hatch. The cut, rungs,
//! climber and hinged collider all use the same local axes. Forward climbs
//! and back descends as on a wall. A foot on a rung cannot slip.
use crate::host::{Host, LadderStep, MoveOrder};
use engine::prelude::*;
use solvane_areas::dungeon::{TownEntry, Warren};
use solvane_base::flat;
use step::Stepping;

mod art;
pub(crate) mod step;
pub(super) use art::prepare;
#[cfg(test)]
pub(crate) mod tests;

const RAIL_INSET: f32 = 0.18;
/// Where a man of 1.8 m holds on, from the lip ([`step::grip`]).
#[cfg(test)]
pub(crate) const GRIP_INSET: f32 = RAIL_INSET + 0.54;
pub(crate) const LID_HALF: f32 = 0.065;
pub(crate) const CLEARANCE: f32 = 2.7;
pub(crate) const STEP_OUT: f32 = 0.52;
/// Hands of the hanging and climbing clips above the feet, per metre of body.
const REACH_PER_M: f32 = 1.1;

#[derive(engine_shelf::Keep)]
pub(super) struct Prepared {
    entry: TownEntry,
    cover: PreparedMesh,
    posts: PreparedMesh,
}

pub struct Ladder {
    entry: TownEntry,
    pub(super) lid: EntityId,
    /// Two posts to hold on to over the deck, which slide down into the
    /// rails under a shut lid.
    pub(super) posts: EntityId,
    opened: f32,
    synced: bool,
    hold: Option<Hold>,
}

struct Hold {
    y: f32,
    // Walking over the lip facing the rungs must not immediately mantle
    // back out. Wait for the player to release forward once.
    entering: bool,
    // Between the top rung and the deck.
    step: Option<Stepping>,
    // Caught from the deck: going down until the hands hold the top rung,
    // so no part of the body hangs above the hatch holding nothing.
    settling: bool,
}

fn pose(e: &TownEntry, x: f32, y: f32, z: f32) -> Place {
    let [x, z] = e.world_xz(x, z);
    Place::new(x, e.at[1] + y, z).with_yaw_deg(e.yaw_deg)
}

/// A body on a ladder: which way the rungs face, and whether it is stepping
/// off at the top or on from there.
#[derive(Clone, Copy, Debug)]
pub struct OnLadder {
    pub normal: Vec3,
    pub step: Option<LadderStep>,
}

/// The posts come up once the lid has swung clear of them.
fn posts_pose(e: &TownEntry, open: f32) -> Place {
    let out = engine::ease::smoothstep(0.75, 1., open);
    pose(e, 0., (out - 1.) * art::POST_SLIDE_M, 0.)
}

fn lid_pose(e: &TownEntry, open: f32) -> Place {
    // Hinge runs along the left edge. Rotate the planks and their box
    // together, leaving the central line of the ladder clear.
    let angle = engine::ease::s_curve(open) * 90.;
    let (s, c) = angle.to_radians().sin_cos();
    let r = e.width_m * 0.5;
    pose(e, (c - 1.) * r, s * r - LID_HALF, 0.).with_roll_deg(angle)
}

impl Prepared {
    pub(super) fn spawn(self, world: &mut World) -> EngineResult<Ladder> {
        let entry = self.entry;
        let opened = if entry.barred { 0. } else { 1. };
        let lid = world.place_prepared(self.cover, lid_pose(&entry, opened))?;
        let half = Vec3::new(entry.width_m * 0.5, LID_HALF, entry.depth_m * 0.5);
        world.add_body(lid, Body::kinematic().shape(BodyShape::Box(half)))?;
        let posts = world.place_prepared(self.posts, posts_pose(&entry, opened))?;
        world.add_body(posts, Body::kinematic().shape(BodyShape::Mesh))?;
        Ok(Ladder {
            entry,
            lid,
            posts,
            opened,
            synced: false,
            hold: None,
        })
    }
}

/// Keep a standing body's full footprint off the edge when arriving.
/// A traveller on another storey may use the same horizontal coordinates.
pub(crate) fn at_lip(e: &TownEntry, [x, y, z]: [f32; 3]) -> bool {
    if (y - e.at[1]).abs() > 0.5 {
        return false;
    }
    let [u, v] = e.local_xz(x, z);
    let r = crate::land::BODY_RADIUS_M;
    if u.abs() <= e.width_m * 0.5 + r && v.abs() <= e.depth_m * 0.5 + r {
        return true;
    }
    // A save from before the survey may also be inside a new support.
    // These are the same two rotated boxes used by collision.
    crate::dungeon::underways::deep::piers(e).any(|(pier, half)| {
        let [a, b] = e.local_xz(pier.position.x, pier.position.z);
        (u - a).abs() <= half.x + r && (v - b).abs() <= half.z + r
    })
}

/// The same clear part of the upper deck as the last climbing step.
pub(crate) fn exit(e: &TownEntry) -> [f32; 3] {
    pose(e, 0., 0., e.depth_m * 0.5 + STEP_OUT)
        .position
        .to_array()
}

/// Feet of a body of `height` whose hands hold the top rung, the highest
/// a climber rests below the lip.
pub(crate) fn hang(e: &TownEntry, height: f32) -> f32 {
    let top_rung = e.at[1] - art::first_rung(e.drop_m);
    (top_rung - REACH_PER_M * height).max(e.landing()[1])
}

/// The short step over the lip is still supported. Do not forgive slips
/// elsewhere on the walls of the landing chamber.
pub(crate) fn on_rungs(e: &TownEntry, [x, y, z]: [f32; 3]) -> bool {
    if y < e.landing()[1] - 0.6 || y > e.at[1] + 0.45 {
        return false;
    }
    let [u, v] = e.local_xz(x, z);
    let lip = e.depth_m * 0.5;
    u.abs() < e.width_m * 0.5 && (-lip..=lip + STEP_OUT + 0.15).contains(&v)
}

/// Where a pet is on the rungs of `e`: in the plane of the rails (x and z).
pub fn rungs_xz(e: &TownEntry) -> [f32; 2] {
    e.world_xz(0., e.depth_m * 0.5 - RAIL_INSET)
}

/// The ladder a pet with its feet here is on: between the deck and the foot, at the rungs.
pub fn pet_rungs(entries: &[TownEntry], feet: [f32; 3]) -> Option<&TownEntry> {
    entries.iter().find(|e| {
        let (top, foot) = (e.at[1], e.landing()[1]);
        (foot + 0.1..top - 0.1).contains(&feet[1]) && flat::dist(feet, rungs_xz(e)) < 0.1
    })
}

/// Apply the same latch on a host and its mirrors. Only the local walker
/// (a body `height` tall) needs steering. Return how it holds on, for the usual climb motion report,
/// camera and rig, leaving the actual sweeps to Engine as for transit::Ride.
pub fn drive(
    ladders: &mut [Ladder],
    world: &mut World,
    host: &Host,
    id: EntityId,
    order: &MoveOrder,
    height: f32,
    dt: f32,
    active: bool,
) -> EngineResult<Option<OnLadder>> {
    let mut on = None;
    for ladder in ladders {
        if ladder.entry.barred {
            ladder.sync(world, host.town_hatch_open(&ladder.entry.pin), dt)?;
        }
        if !active || order.teleport.is_some() {
            ladder.hold = None;
        } else if let Some(state) = world.character(id) {
            if let Some(held) = ladder.walk(world, id, state, order, height, dt)? {
                on = Some(held);
            }
        }
    }
    Ok(on)
}

impl Ladder {
    /// One open ladder by itself, with its fittings, for a calibration
    /// scene (`calibration/ladder`).
    pub fn alone(world: &mut World, w: &Warren, e: &TownEntry) -> EngineResult<Ladder> {
        let (mut surfaces, mut lamps) = (vec![], vec![]);
        let mut ladder = prepare(w, e, &mut surfaces, &mut lamps)?.spawn(world)?;
        for (mesh, at) in surfaces {
            world.place_prepared(mesh, at)?;
        }
        ladder.sync(world, true, 0.)?;
        Ok(ladder)
    }

    /// A frame of a walker on a ladder that stands alone, wanting `mps`
    /// toward `yaw_deg`.
    pub fn climb(&mut self, world: &mut World, id: EntityId, yaw_deg: f32, mps: f32, height: f32, dt: f32) -> EngineResult<Option<OnLadder>> {
        let [s, c] = flat::toward(yaw_deg);
        let order = MoveOrder { velocity: [s * mps, 0., c * mps], yaw_deg, jump: None, teleport: None, ride: None, let_go: false };
        let state = world.character(id).unwrap_or_default();
        let on = self.walk(world, id, state, &order, height, dt)?;
        if on.is_none() {
            world.walk(id, Vec3::from_array(order.velocity))?;
        }
        Ok(on)
    }

    fn sync(&mut self, world: &mut World, open: bool, dt: f32) -> EngineResult<()> {
        // An existing opening belongs to the initial world state on a
        // reload or a late join. Only animate an observed change.
        let next = if !open {
            0.
        } else if self.synced {
            (self.opened + dt * 1.5).min(1.)
        } else {
            1.
        };
        self.synced = true;
        if next != self.opened {
            self.opened = next;
            world.set_place(self.lid, lid_pose(&self.entry, next))?;
            world.set_place(self.posts, posts_pose(&self.entry, next))?;
        }
        Ok(())
    }

    fn walk(
        &mut self,
        world: &mut World,
        id: EntityId,
        state: CharacterState,
        order: &MoveOrder,
        height: f32,
        dt: f32,
    ) -> EngineResult<Option<OnLadder>> {
        let e = &self.entry;
        let p = state.feet;
        if !on_rungs(e, p.to_array()) || state.mantling {
            self.hold = None;
            return Ok(None);
        }
        let [x, z] = e.local_xz(p.x, p.z);
        let lip = e.depth_m * 0.5;
        let grip = lip - step::grip(height);
        let bottom = e.landing()[1];
        let top = e.at[1];
        let [s, c] = flat::toward(e.yaw_deg);
        let face = Vec3::new(s, 0., c);
        let velocity = Vec3::from_array(order.velocity);
        let [s, c] = flat::toward(order.yaw_deg);
        let up = velocity.dot(Vec3::new(s, 0., c)).clamp(-2.5, 2.5);
        let open = self.opened == 1.;
        // The highest a climber goes on the rungs. From there it is a step
        // of its own onto the deck.
        let ceiling = if open { hang(e, height) } else { hang(e, height).min(top - CLEARANCE) };
        let held = |step: Option<LadderStep>| Some(OnLadder { normal: -face, step });
        if self.hold.is_none() {
            // From the deck straight at the ladder: backwards onto the rungs.
            let [ax, az] = e.local_xz(p.x + velocity.x, p.z + velocity.z);
            let at = [x, p.y - top, z];
            let step = (open && state.grounded && step::wants_down(e, at, Vec2::new(ax - x, az - z)))
                .then(|| Stepping::new(e, height, LadderStep::On, at));
            // Catch a walker anywhere in the opening, including on reload.
            // From the room below require an approach to the actual rungs.
            let inside = z < lip && p.y < top - 0.1 && (open || p.y <= ceiling + 0.1);
            let above = p.y > bottom + 0.3;
            let approach = x.abs() < 0.78 && (z - grip).abs() < 0.85 && velocity.dot(face) > 0.2;
            if step.is_none() && (!inside || (!above && !approach)) {
                return Ok(None);
            }
            if state.climbing {
                world.let_go(id)?;
            }
            let settling = above && p.y > ceiling + 0.05;
            self.hold = Some(Hold {
                y: if settling || step.is_some() { ceiling } else { p.y.min(top - 0.8) },
                entering: above && p.y > top - 1. && up > 0.,
                step,
                settling,
            });
        }
        let h = self.hold.as_mut().unwrap();
        // The fall report only changes on a fixed physics step. Share one
        // correction across render frames at higher refresh rates.
        let share = (dt * world.physics_settings().steps_per_second).min(1.);
        h.entering &= up > 0.;
        let up = if h.entering { 0. } else { up };
        // Forward from the top rung, or after the first release, climbs out.
        if h.step.is_none() && open && up > 0. && p.y > ceiling - 0.04 {
            h.settling = false;
            h.step = Some(Stepping::new(e, height, LadderStep::Off, [x, p.y - top, z]));
        }
        if let Some(s) = &mut h.step {
            let (to, mps) = s.go(e, height, dt);
            let how = s.how;
            if s.t < 1. {
                let off = pose(e, to[0], to[1], to[2]).position - p;
                let [vx, vz] = e.world_xz(mps[0], mps[2]);
                let go = Vec3::new(vx - e.at[0], mps[1], vz - e.at[2]) + off * 12.;
                world.walk(id, go.with_y(0.))?;
                world.push_character(id, Vec3::Y * (go.y - state.fall.y) * share)?;
                return Ok(held(Some(how)));
            }
            h.step = None;
            if how == LadderStep::Off {
                self.hold = None;
                world.push_character(id, -Vec3::Y * state.fall.y)?;
                return Ok(None);
            }
        }
        h.settling &= up <= 0. && p.y > h.y + 0.05;
        if p.y <= bottom + 0.15 && up < 0. {
            self.hold = None;
            world.push_character(id, -Vec3::Y * state.fall.y)?;
            return Ok(None);
        }
        let aim = pose(e, 0., 0., grip).position;
        let steer = (aim - p).with_y(0.) * 10.;
        world.walk(id, steer.clamp_length_max(3.5))?;
        // Track the chosen rung instead of accumulating gravity at rest.
        // Keep the target near the feet if an obstacle prevents progress.
        if !h.settling {
            h.y = (h.y + up * dt)
                .clamp(p.y - 0.45, p.y + 0.45)
                .clamp(bottom - 0.1, ceiling);
        }
        let speed = ((h.y - p.y) * 12.).clamp(-2.5, 2.5);
        world.push_character(id, Vec3::Y * (speed - state.fall.y) * share)?;
        Ok(held(None))
    }
}

/// A companion has no Engine walker. Follow the mirrored climb one seat
/// behind, then take the same landing. A wait order mid-climb ends on
/// the nearer safe floor. Do not recruit anyone across a shut lid.
pub(crate) fn escort(
    host: &Host,
    who: crate::intent::PlayerId,
    following: bool,
    stepping: &mut Option<Stepping>,
    dt: f32,
) -> Option<crate::host::Motion> {
    use crate::host::{Climbing, Motion};
    let step = stepping.take();
    let bot = host.player(who)?;
    let hero = host.player(crate::intent::PlayerId(0))?;
    if bot.dead_since.is_some() {
        return None;
    }
    let follow = following && hero.dead_since.is_none();
    let riding = |p: &crate::host::Avatar, e: &TownEntry| p.climb.holding() && on_rungs(e, p.feet);
    let e = host
        .town_entries()
        .iter()
        .find(|e| riding(bot, e) || (follow && riding(hero, e)))?;
    let open = !e.barred || host.town_hatch_open(&e.pin);
    let height = bot.look.as_ref().map_or(1.8, |l| l.look.height_m);
    let [x, y, z] = bot.feet;
    let top = e.at[1];
    let bottom = e.landing()[1];
    let middle = (top + bottom) * 0.5;
    let gap = 2.45 * who.0.clamp(1, 3) as f32;
    let on = |feet: [f32; 3], step: Option<LadderStep>| Motion {
        feet: pose(e, feet[0], feet[1], feet[2]).position.to_array(),
        climb: Climbing {
            climbing: step.is_none(),
            mantling: step.is_some(),
            wall_yaw_deg: e.yaw_deg,
            step,
            ..Default::default()
        },
        ..Default::default()
    };
    if let Some(mut s) = step.filter(|_| riding(bot, e)) {
        let (feet, _) = s.go(e, height, dt);
        if s.t < 1. {
            let how = s.how;
            *stepping = Some(s);
            return Some(on(feet, Some(how)));
        }
        return Some(match s.how {
            LadderStep::Off => Motion { feet: exit(e), grounded: true, ..Default::default() },
            LadderStep::On => on(feet, None),
        });
    }
    if !riding(bot, e)
        && (flat::dist([x, z], e.at) > 5.
            || !(gap..=gap + 2.).contains(&(hero.feet[1] - y).abs())
            || (!open && y > top - CLEARANCE))
    {
        return None;
    }
    let mut step = |how| {
        let [u, v] = e.local_xz(x, z);
        let s = Stepping::new(e, height, how, [u, y - top, v]);
        *stepping = Some(s);
        Some(on(s.at(e, height, 0.), Some(how)))
    };
    if !riding(bot, e) && y > middle {
        return step(LadderStep::On);
    }
    let together = follow && riding(hero, e);
    let goal = if together {
        let d = hero.feet[1] - y;
        y + d.signum() * (d.abs() - gap).max(0.)
    } else if open && (if follow { hero.feet[1] } else { y }) > middle {
        top
    } else {
        bottom
    };
    let ceiling = if open { hang(e, height) } else { hang(e, height).min(top - CLEARANCE).max(bottom) };
    let by = (2.5 * dt).clamp(0., 0.25);
    let y = (y + (goal - y).clamp(-by, by)).clamp(bottom, ceiling);
    if open && goal > ceiling && y >= ceiling - 0.01 {
        return step(LadderStep::Off);
    }
    if y <= bottom + 0.01 {
        if !riding(bot, e) {
            return None;
        }
        return Some(Motion { feet: pose(e, 0., -e.drop_m, 0.).position.to_array(), grounded: true, ..Default::default() });
    }
    Some(on([0., y - top, e.depth_m * 0.5 - step::grip(height)], None))
}
