//! A player's body off the ground: a jump, a run off a ledge, a long fall.
//!
//! Physics throws the body and the clips only shape it, so a recorded jump
//! cannot simply play: a jump off a roof lasts longer than one on a meadow, and
//! the feet would land before or after the ground is there. A jump's time in
//! the air is cut into a few poses instead ([`Leap::cut`]), and the body's own
//! rise and fall chooses between them: stretched as it leaves the ground, the
//! knees drawn up at the top, the legs reaching down before it lands. Its
//! landing plays after that, unless the player runs on.
use super::{bad, ClipSet, CANCEL_MPS, RUN_MPS};
use crate::clipbake;
use engine::prelude::*;
use std::collections::BTreeSet;

/// How fast a jump leaves the ground (m/s), as `movement.jump_m` of
/// `data/world.json` gives it: the first pose of a jump belongs to it.
const TAKE_OFF_MPS: f32 = 4.85;
/// Falling this fast (m/s), the body is in the long fall altogether.
const LONG_FALL_MPS: f32 = -8.5;
/// Going up faster than this (m/s) off the ground is a jump, going down
/// faster than [`DROP_MPS`] a fall: a step down a stair is neither.
const JUMP_MPS: f32 = 1.0;
const DROP_MPS: f32 = -2.0;
/// A body that came down faster than this (m/s) bends its knees.
const KNEES_MPS: f32 = 3.0;
/// The poses a jump's time in the air is cut into.
const POSES: usize = 7;
/// How much faster than recorded a landing plays: the player is ready again.
const LANDING_SPEED: f32 = 1.4;

pub const JUMP: &str = "jump";
pub const LEAP: &str = "leap";
pub const LAND: &str = "land";

/// A body off the ground, for its clips: whether it is, and how fast it goes
/// up (m/s, falling below 0).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aloft {
    pub off_ground: bool,
    pub rise_mps: f32,
}

impl Aloft {
    /// From Engine's character state: its own fall and jump, not the rise of
    /// a slope it runs up.
    pub fn of(s: &engine::physics::CharacterState) -> Aloft {
        Aloft { off_ground: !s.grounded, rise_mps: s.fall.dot(s.up) }
    }
}

/// The rise of another player's body, as it is seen here: their place comes a
/// few times a second, so what it does from frame to frame ripples.
#[derive(Clone, Copy, Debug, Default)]
pub struct Seen {
    rise_mps: f32,
}

impl Seen {
    pub fn follow(&mut self, off_ground: bool, rose_mps: f32, dt: f32) -> Aloft {
        self.rise_mps += (rose_mps - self.rise_mps) * (1.0 - (-dt * 14.0).exp());
        Aloft { off_ground, rise_mps: self.rise_mps }
    }
}

/// The jump clips of one way to move, from `data/looks/clips.json`.
pub(super) struct Jumps {
    /// Standing or walking, and landing from it.
    pub stand: Vec<String>,
    /// Running.
    pub run: Vec<String>,
    /// A long fall (a loop).
    pub fall: Vec<String>,
}

/// When a recorded jump leaves the ground and when it is back (seconds).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Leap {
    up_s: f32,
    down_s: f32,
}

fn pose_name(clip: &str, k: usize) -> String {
    format!("{clip} aloft {k}")
}

fn landing_name(clip: &str) -> String {
    format!("{clip} landing")
}

/// The longest stretch of `lowest` (the lower foot's height, evenly spaced)
/// that is clear of the ground, as the samples on the ground on either side.
fn longest_flight(lowest: &[f32], clear_m: f32) -> Option<(usize, usize)> {
    let ground = lowest.iter().copied().fold(f32::INFINITY, f32::min) + clear_m;
    let (mut best, mut up): (Option<(usize, usize)>, usize) = (None, 0);
    for (k, y) in lowest.iter().enumerate() {
        if *y > ground && k + 1 < lowest.len() {
            continue;
        }
        if k > up + 1 && best.is_none_or(|(a, b)| k - up > b - a) {
            best = Some((up, k));
        }
        up = k;
    }
    best
}

impl Leap {
    /// Cuts the jump `name` of `model` into its poses in the air and its
    /// landing, each a clip of its own beside it.
    fn cut(model: &mut AnimatedModel, name: &str) -> Result<(), String> {
        const STEP_S: f32 = 1.0 / 60.0;
        let index = model.clips.iter().position(|c| c.name == name).ok_or_else(|| format!("no clip {name} to jump with"))?;
        let joint = |n: &str| model.skeleton.joint_index(n).ok_or_else(|| format!("the body has no {n}"));
        let (hips, feet) = (joint("pelvis")?, [joint("foot_l")?, joint("foot_r")?]);
        let clip = model.clips[index].clone();
        let steps = (clip.duration / STEP_S).ceil() as usize;
        let time = |k: usize| (k as f32 * STEP_S).min(clip.duration);
        let (mut local, mut global, mut skin) = (vec![], vec![], vec![]);
        let (hip, low): (Vec<f32>, Vec<f32>) = (0..=steps)
            .map(|k| {
                engine::anim::write_joint_matrices(model, index, time(k), &mut local, &mut global, &mut skin);
                let y = |j: usize| global[j].w_axis.y;
                (y(hips), y(feet[0]).min(y(feet[1])))
            })
            .unzip();
        let clear_m = 0.05 * hip[0];
        let (up, down) = longest_flight(&low, clear_m).ok_or_else(|| format!("nobody leaves the ground in the clip {name}"))?;
        let at = Leap { up_s: time(up), down_s: time(down) };
        for k in 0..POSES {
            let share = k as f32 / (POSES - 1) as f32;
            let s = at.up_s + (at.down_s - at.up_s) * share;
            let mut pose = clipbake::still(&clip, s, &pose_name(name, k));
            // Physics lifts the body: the hips stay as high as they leave the
            // ground and come back to it, and the legs are drawn up to them.
            let now = hip[((s / STEP_S).round() as usize).min(steps)];
            clipbake::raise(model, &mut pose, hip[up] + (hip[down] - hip[up]) * share - now)?;
            model.clips.push(pose);
        }
        // The landing: down into the knees and up again, without the still tail.
        let deepest = (down..=steps).min_by(|a, b| hip[*a].total_cmp(&hip[*b])).unwrap_or(steps);
        let risen = hip[deepest] + (hip[steps] - hip[deepest]) * 0.9;
        let end = (deepest..=steps).find(|k| hip[*k] >= risen).unwrap_or(steps).max(down + 1).min(steps);
        let rest = clipbake::reversed(&clip, name);
        let rest = clipbake::cut_at(&rest, clip.duration - at.down_s);
        let rest = clipbake::reversed(&rest, &landing_name(name));
        model.clips.push(clipbake::cut_at(&rest, (time(end) - at.down_s).max(STEP_S)));
        Ok(())
    }
}

/// Lets the body of a long fall hang so low that its drawn-up feet are close
/// to where they will land: nothing says beforehand how far off the ground is.
fn hang_low(model: &mut AnimatedModel, name: &str) -> Result<(), String> {
    let index = model.clips.iter().position(|c| c.name == name).ok_or_else(|| format!("no clip {name} to fall with"))?;
    let (mut local, mut global, mut skin) = (vec![], vec![], vec![]);
    engine::anim::write_joint_matrices(model, index, 0.0, &mut local, &mut global, &mut skin);
    let y = |n: &str| model.skeleton.joint_index(n).map(|j| global[j].w_axis.y).ok_or_else(|| format!("the body has no {n}"));
    let down = y("foot_l")?.min(y("foot_r")?) - 0.2 * y("pelvis")?;
    let mut clip = model.clips[index].clone();
    clipbake::raise(model, &mut clip, -down)?;
    model.clips[index] = clip;
    Ok(())
}

/// Cuts every jump of `sets` into its poses and its landing, and lays its long
/// falls, each once.
pub(super) fn cut_jumps<'a>(model: &mut AnimatedModel, sets: impl Iterator<Item = &'a ClipSet>) -> EngineResult<()> {
    let (mut jumps, mut falls) = (BTreeSet::new(), BTreeSet::new());
    for s in sets {
        jumps.extend(s.jumps.stand.iter().chain(&s.jumps.run));
        falls.extend(&s.jumps.fall);
    }
    falls.into_iter().try_for_each(|name| hang_low(model, name)).map_err(bad)?;
    jumps.into_iter().try_for_each(|name| Leap::cut(model, name)).map_err(bad)
}

/// The states in the air and the landing, and the ways into them from the
/// states `from`; the ways out go with those of walking and standing. Added
/// before those, so that a jump wins over the next step.
pub(super) fn states(mut g: AnimGraph, jumps: &Jumps, from: &[String], model: &AnimatedModel) -> EngineResult<AnimGraph> {
    let clip = |v: &[String], slot: &str| {
        v.first().filter(|c| model.find_clip(c).is_some()).cloned().ok_or_else(|| bad(format!("the clip library lacks a jump clip ({slot} in data/looks/clips.json): {v:?}")))
    };
    let (stand, run, fall) = (clip(&jumps.stand, "jump")?, clip(&jumps.run, "jump.run")?, clip(&jumps.fall, "fall")?);
    for (state, jump) in [(JUMP, &stand), (LEAP, &run)] {
        let mut poses = BlendSpace::new("rise");
        for k in 0..POSES {
            poses = poses.clip(pose_name(jump, k), TAKE_OFF_MPS * (1.0 - 2.0 * k as f32 / (POSES - 1) as f32));
        }
        g = g.state(AnimState::blend(state, poses.clip(fall.clone(), LONG_FALL_MPS)));
    }
    g = g.state(AnimState::once(LAND, landing_name(&stand)).speed(LANDING_SPEED));
    let air = |on: bool| When::flag("air", on);
    for f in from {
        for moving in [When::above("rise", JUMP_MPS), When::below("rise", DROP_MPS)] {
            let ahead = [air(true), moving.clone(), When::flag("back", false), When::above("speed", RUN_MPS)];
            g = g.transition(f.clone(), LEAP, When::all(ahead)).blend(0.12);
            g = g.transition(f.clone(), JUMP, When::all([air(true), moving])).blend(0.12);
        }
    }
    let ashore = || vec![air(false), When::flag("swim", false), When::flag("hold", false)];
    for f in [JUMP, LEAP] {
        let mut stops = ashore();
        stops.extend([When::below("speed", CANCEL_MPS), When::above("fell", KNEES_MPS)]);
        g = g.transition(f, LAND, When::all(stops)).blend(0.08);
    }
    Ok(g)
}

/// Up from the knees into standing, ready for a fight if there is one.
pub(super) fn rise(g: AnimGraph, ready: bool) -> AnimGraph {
    let g = if ready { g.transition(LAND, "ready", When::all([When::Finished, When::flag("fight", true)])).blend(0.3) } else { g };
    g.transition(LAND, "idle", When::Finished).blend(0.3)
}

/// Sets what the graph asks about the air. On the ground the last rise stays,
/// so that the pose the body lands in does not change under it.
pub(super) fn drive(world: &mut World, body: EntityId, air: Aloft) {
    let _ = world.set_anim_flag(body, "air", air.off_ground);
    if air.off_ground {
        let _ = world.set_anim_value(body, "rise", air.rise_mps);
        let _ = world.set_anim_value(body, "fell", -air.rise_mps);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bodies::{player_rig_as, Afloat, Arms, OnWall};
    use crate::character::Base;
    use crate::clips::ClipBook;

    #[test]
    fn the_flight_is_the_longest_stretch_off_the_ground() {
        // A hop of the run-up, the jump, and the ground again.
        let low = [0.1, 0.2, 0.1, 0.1, 0.3, 0.8, 0.9, 0.4, 0.11, 0.1];
        assert_eq!(longest_flight(&low, 0.05), Some((3, 8)));
        assert_eq!(longest_flight(&[0.1, 0.12, 0.1], 0.05), None);
        // Recorded as a loop, it lands on the last key.
        assert_eq!(longest_flight(&[0.1, 0.5, 0.6, 0.2], 0.05), Some((0, 3)));
    }

    #[test]
    fn a_jump_begins_with_its_first_pose() {
        let jump_m = solvane_rules::test_rules().world.movement.jump_m;
        let leaves = (2.0 * 9.81 * jump_m).sqrt();
        assert!((leaves - TAKE_OFF_MPS).abs() < 0.05, "a jump leaves the ground at {leaves} m/s");
    }

    /// What a body did over a jump or a fall: its states in turn, the lower
    /// foot over the body's own feet at the top, the deepest a foot got into
    /// the ground after landing, and the longest step of a joint in a picture.
    struct Seen {
        states: Vec<String>,
        tucked_m: f32,
        sunk_m: f32,
        step_m: f32,
    }

    fn act(rig: &crate::bodies::PlayerRig, mps: f32, up: f32, from: f32) -> Seen {
        const DT: f32 = 1.0 / 60.0;
        let mut world = World::new();
        let body = world.spawn_animated_shared(rig.model.clone(), Place::default()).unwrap();
        world.set_anim_graph(body, rig.graph()).unwrap();
        let mut seen = Seen { states: vec![], tucked_m: 0.0, sunk_m: 0.0, step_m: 0.0 };
        let mut last: Option<Vec<Vec3>> = None;
        for picture in 0..240 {
            let t = (picture as f32 - 60.0) * DT;
            let y = from + up * t - 0.5 * 9.81 * t * t;
            let off = t >= 0.0 && (y > 0.0 || t == 0.0);
            let air = Aloft { off_ground: off, rise_mps: if off { up - 9.81 * t } else { 0.0 } };
            rig.drive(&mut world, body, mps, false, false, false, Afloat::default(), OnWall::default(), air, false).unwrap();
            world.tick_animations(DT);
            let state = world.anim_state(body).unwrap().to_string();
            if picture > 50 && seen.states.last() != Some(&state) {
                seen.states.push(state);
            }
            let now: Vec<Vec3> = ["head", "pelvis", "hand_r", "foot_l", "foot_r"].iter().map(|j| world.joint_position(body, j).unwrap()).collect();
            let low = now[3].y.min(now[4].y);
            if off && air.rise_mps.abs() < 0.1 {
                seen.tucked_m = low;
            }
            if t > 0.0 && !off {
                seen.sunk_m = seen.sunk_m.max(-low);
            }
            if let Some(last) = last.filter(|_| picture > 50) {
                seen.step_m = now.iter().zip(&last).map(|(a, b)| a.distance(*b)).fold(seen.step_m, f32::max);
            }
            last = Some(now);
        }
        seen
    }

    /// Arnd (2026-12-27): "we are not using a jump animation while jumping".
    /// Every people, with every kind of weapon in hand.
    #[test]
    #[ignore = "slow: loads people's bases and bakes their clips"]
    fn a_jump_takes_off_hangs_and_lands() {
        let root = solvane_base::repo::game();
        let rules = solvane_rules::test_rules();
        let book = ClipBook::load(solvane_base::repo::data().join("looks/clips.json")).unwrap();
        let bases = Base::all(root).unwrap();
        let mut classes = ["warrior", "wizard", "ranger", "monk", "rogue", "bard", "shadowknight"].iter().cycle();
        for (id, base) in &bases {
            let class = classes.next().unwrap();
            let look = crate::townsfolk::rolled_look(base, solvane_rules::save::Body::M, 7, None);
            let arms = Arms::of(rules, &book, class).unwrap();
            let rig = player_rig_as(root, &book, &arms, &[], Some((base, &look))).unwrap();
            for (what, mps, up, from, states) in [
                ("jump", 0.0, TAKE_OFF_MPS, 0.0, &["idle", "jump", "land", "idle"][..]),
                ("running jump", 5.5, TAKE_OFF_MPS, 0.0, &["run", "leap", "run"][..]),
                ("fall", 0.0, 0.0, 4.0, &["idle", "jump", "land", "idle"][..]),
                ("step down", 0.0, 0.0, 0.15, &["idle"][..]),
            ] {
                let s = act(&rig, mps, up, from);
                println!("{id} {class} {what}: {:?}, tucked {:.2} m, sunk {:.2} m, step {:.2} m", s.states, s.tucked_m, s.sunk_m, s.step_m);
                assert_eq!(s.states, states, "{id} {class}: {what}");
                assert!(what != "jump" || s.tucked_m > 0.15, "{id} {class} hangs with straight legs");
            }
        }
    }
}
