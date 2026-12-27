//! Grated street and field shafts and the inn's barred hatch. The cut, rungs,
//! climber and hinged collider all use the same local axes. Forward climbs
//! and back descends as on a wall. A foot on a rung cannot slip.
use crate::host::{Host, MoveOrder};
use engine::prelude::*;
use solvane_areas::dungeon::TownEntry;
use solvane_base::flat;

mod art;
pub(super) use art::prepare;
#[cfg(test)]
pub(crate) mod tests;

const RAIL_INSET: f32 = 0.18;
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
}

pub struct Ladder {
    entry: TownEntry,
    pub(super) lid: EntityId,
    opened: f32,
    synced: bool,
    hold: Option<Hold>,
}

struct Hold {
    y: f32,
    // Walking over the lip facing the rungs must not immediately mantle
    // back out. Wait for the player to release forward once.
    entering: bool,
    over: bool,
    // Caught from the deck: going down until the hands hold the top rung,
    // so no part of the body hangs above the hatch holding nothing.
    settling: bool,
}

fn pose(e: &TownEntry, x: f32, y: f32, z: f32) -> Place {
    let [x, z] = e.world_xz(x, z);
    Place::new(x, e.at[1] + y, z).with_yaw_deg(e.yaw_deg)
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
        Ok(Ladder {
            entry,
            lid,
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

/// Apply the same latch on a host and its mirrors. Only the local walker
/// (a body `height` tall) needs steering. Return a wall normal for the usual climb motion report,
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
) -> EngineResult<Option<Vec3>> {
    let mut normal = None;
    for ladder in ladders {
        if ladder.entry.barred {
            ladder.sync(world, host.town_hatch_open(&ladder.entry.pin), dt)?;
        }
        if !active || order.teleport.is_some() {
            ladder.hold = None;
        } else if let Some(state) = world.character(id) {
            if let Some(n) = ladder.walk(world, id, state, order, height, dt)? {
                normal = Some(n);
            }
        }
    }
    Ok(normal)
}

impl Ladder {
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
    ) -> EngineResult<Option<Vec3>> {
        let e = &self.entry;
        let p = state.feet;
        if !on_rungs(e, p.to_array()) || state.mantling {
            self.hold = None;
            return Ok(None);
        }
        let [x, z] = e.local_xz(p.x, p.z);
        let lip = e.depth_m * 0.5;
        let grip = lip - GRIP_INSET;
        let bottom = e.landing()[1];
        let top = e.at[1];
        let [s, c] = flat::toward(e.yaw_deg);
        let face = Vec3::new(s, 0., c);
        let velocity = Vec3::from_array(order.velocity);
        let [s, c] = flat::toward(order.yaw_deg);
        let up = velocity.dot(Vec3::new(s, 0., c)).clamp(-2.5, 2.5);
        let open = self.opened == 1.;
        let ceiling = if open { top + 0.22 } else { top - CLEARANCE };
        if self.hold.is_none() {
            // Catch a walker anywhere in the opening, including on reload.
            // From the room below require an approach to the actual rungs.
            let inside = z < lip && p.y < top - 0.1 && (open || p.y <= ceiling + 0.1);
            let above = p.y > bottom + 0.3;
            let approach = x.abs() < 0.78 && (z - grip).abs() < 0.85 && velocity.dot(face) > 0.2;
            if !inside || (!above && !approach) {
                return Ok(None);
            }
            if state.climbing {
                world.let_go(id)?;
            }
            let rest = hang(e, height).min(ceiling);
            let settling = above && p.y > rest + 0.05;
            self.hold = Some(Hold {
                y: if settling { rest } else { p.y.min(top - 0.8) },
                entering: above && p.y > top - 1. && up > 0.,
                over: false,
                settling,
            });
        }
        let h = self.hold.as_mut().unwrap();
        h.entering &= up > 0.;
        let up = if h.entering { 0. } else { up };
        // Forward after the first release climbs straight back out.
        if h.settling && up > 0. {
            h.y = p.y;
        }
        h.settling &= up <= 0. && p.y > h.y + 0.05;
        h.over |= open && p.y > top + 0.13;
        if (h.over && z >= lip + STEP_OUT - 0.03) || (p.y <= bottom + 0.15 && up < 0.) {
            self.hold = None;
            world.push_character(id, -Vec3::Y * state.fall.y)?;
            return Ok(None);
        }
        let z = if h.over { lip + STEP_OUT } else { grip };
        let aim = pose(e, 0., 0., z).position;
        let steer = (aim - p).with_y(0.) * 10.;
        world.walk(id, steer.clamp_length_max(3.5))?;
        // Track the chosen rung instead of accumulating gravity at rest.
        // Keep the target near the feet if an obstacle prevents progress.
        h.y = if h.over {
            ceiling
        } else if h.settling {
            h.y
        } else {
            (h.y + up * dt)
                .clamp(p.y - 0.45, p.y + 0.45)
                .clamp(bottom - 0.1, ceiling)
        };
        let speed = ((h.y - p.y) * 12.).clamp(-2.5, 2.5);
        // The fall report only changes on a fixed physics step. Share one
        // correction across render frames at higher refresh rates.
        let share = (dt * world.physics_settings().steps_per_second).min(1.);
        world.push_character(id, Vec3::Y * (speed - state.fall.y) * share)?;
        Ok(Some(-face))
    }
}

/// A companion has no Engine walker. Follow the mirrored climb one seat
/// behind, then take the same landing. A wait order mid-climb ends on
/// the nearer safe floor. Do not recruit anyone across a shut lid.
pub(crate) fn escort(
    host: &Host,
    who: crate::intent::PlayerId,
    following: bool,
    dt: f32,
) -> Option<crate::host::Motion> {
    use crate::host::{Climbing, Motion};
    let bot = host.player(who)?;
    let hero = host.player(crate::intent::PlayerId(0))?;
    if bot.dead_since.is_some() {
        return None;
    }
    let follow = following && hero.dead_since.is_none();
    let riding = |p: &crate::host::Avatar, e: &TownEntry| p.climb.climbing && on_rungs(e, p.feet);
    let e = host
        .town_entries()
        .iter()
        .find(|e| riding(bot, e) || (follow && riding(hero, e)))?;
    let open = !e.barred || host.town_hatch_open(&e.pin);
    let [x, y, z] = bot.feet;
    let top = e.at[1];
    let bottom = e.landing()[1];
    let middle = (top + bottom) * 0.5;
    let gap = 2.45 * who.0.clamp(1, 3) as f32;
    if !riding(bot, e)
        && (flat::dist([x, z], e.at) > 5.
            || !(gap..=gap + 2.).contains(&(hero.feet[1] - y).abs())
            || (!open && y > top - CLEARANCE))
    {
        return None;
    }
    let lip = e.depth_m * 0.5;
    let together = follow && riding(hero, e);
    let goal = if together {
        let d = hero.feet[1] - y;
        y + d.signum() * (d.abs() - gap).max(0.)
    } else if open && (if follow { hero.feet[1] } else { y }) > middle {
        top
    } else {
        bottom
    };
    let step = (2.5 * dt).clamp(0., 0.25);
    let ceiling = if open {
        top
    } else {
        (top - CLEARANCE).max(bottom)
    };
    let y = (y + (goal - y).clamp(-step, step)).clamp(bottom, ceiling);
    if y <= bottom + 0.01 || y >= top - 0.01 {
        if !riding(bot, e) {
            return None;
        }
        let high = y > middle;
        let z = if high { lip + STEP_OUT } else { 0. };
        let foot = pose(e, 0., if high { 0. } else { -e.drop_m }, z);
        return Some(Motion {
            feet: foot.position.to_array(),
            grounded: true,
            ..Default::default()
        });
    }
    let foot = pose(e, 0., y - top, lip - GRIP_INSET);
    Some(Motion {
        feet: foot.position.to_array(),
        climb: Climbing {
            climbing: true,
            wall_yaw_deg: e.yaw_deg,
            ..Default::default()
        },
        ..Default::default()
    })
}
