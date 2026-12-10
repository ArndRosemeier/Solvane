//! Town musicians: a town's band plays finished pieces on the instruments in
//! their hands (the `song` crate's pieces, `systems/MUSIC.md`), rests, and
//! plays the next. Never music without end.
//!
//! No clip of anyone playing an instrument exists, so nothing here is a
//! clip. An instrument is held by its marks (`game/assets/items/README.md`):
//! a lute, lyre or drum sits at the body where `data/townsfolk.json`
//! (`musicians.holds`) puts one of its marks; a flute, horn or fiddle sits on
//! the head by its `mouth` or `chin` mark. The hands reach the marks (Engine's
//! hand IK onto a place on the own body) and move on the notes of the part
//! being played: a strum across the strings, a beater on the skin, a bow
//! along its length, a pluck.
//!
//! The pieces are made on a thread (a part takes about a second) and each
//! part sounds where its player stands.

use crate::held::{place_of, read_marks, rest};
use actors_core::grip::GripMark;
use engine::anim::{AnimationClip, JointChannels, QuatTrack};
use engine::prelude::*;
use serde::Deserialize;
use solvane_song::{Music, Piece};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;

/// The pieces' sample rate.
const RATE: u32 = 44_100;
/// A human's pelvis-to-head height (m): holds are written for it and
/// scale with the body's own.
const TORSO_M: f32 = 0.62;

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

/// `data/townsfolk.json` `musicians`.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct MusicSpec {
    #[serde(default)]
    pub note: String,
    /// The people of a town's band, in the order of a band's instruments.
    pub players: Vec<PlayerLook>,
    /// Where and when the band plays what.
    pub bands: Vec<BandSpec>,
    /// Seconds of rest between two pieces (from, to).
    pub rest_s: [f32; 2],
    /// How a player puts the instrument down after a piece and takes it up
    /// again before the next.
    pub handling: Handling,
    /// The band starts a piece only with a listener this near (m).
    pub start_m: f32,
    /// The instruments' tier (1 plain workshop wood, 2 inlaid).
    pub tier: u32,
    /// Metres between two players of a band.
    pub spacing_m: f32,
    /// Metres between two players indoors, where room is short.
    pub spacing_inside_m: f32,
    /// How each instrument is held and played.
    pub holds: BTreeMap<String, HoldSpec>,
}

/// Putting an instrument down and taking it up: a clip that bends down to
/// the floor, the moment the instrument leaves or reaches the hands, and how
/// long the whole move takes.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Handling {
    /// A clip of the townsfolk's work clips (`poses`' clip names).
    pub clip: String,
    /// Seconds into the clip when the hands are at the floor.
    pub swap_s: f32,
    /// Seconds the whole move takes.
    pub seconds: f32,
    /// Where an instrument lies while its player rests: metres to the
    /// player's left and in front of their feet.
    pub down_at: [f32; 2],
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct PlayerLook {
    /// "f" or "m".
    pub body: String,
    pub wear: Vec<String>,
    #[serde(default)]
    pub colours: BTreeMap<String, String>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct BandSpec {
    /// A post of the town (`townsfolk::post_spot`).
    pub post: String,
    /// Hours of the day they are there (from, to).
    pub hours: [f32; 2],
    /// A mood of `data/music.json` (`pieces.moods`).
    pub mood: String,
    /// What each player plays (item ids; as many as `players`, or fewer).
    pub instruments: Vec<String>,
    /// Metres to the left of the post's own spot (someone else may stand there).
    #[serde(default)]
    pub aside_m: f32,
    /// They play indoors where the post's house stands open and has a
    /// place for a bard (an inn's hearth): `townsfolk::band_inside`. Where
    /// it does not (a people that builds no walk-in inns), they stand
    /// before it as `post` and `aside_m` say.
    #[serde(default)]
    pub inside: bool,
    /// The share of days the band comes (0 to 1). Which days is fixed by
    /// the town and the day, so a night with music stays one.
    #[serde(default = "every_day")]
    pub days: f32,
    /// Only one player comes, with one of `instruments` (picked by the day).
    #[serde(default)]
    pub alone: bool,
    /// What the players do between pieces, the instrument put down
    /// (work clip names; each rest one of them).
    pub rest_clips: Vec<String>,
}

fn every_day() -> f32 {
    1.0
}

/// Dice for one town, post and day (FNV and splitmix).
fn day_dice(town: &str, post: &str, day: u64) -> u64 {
    let mut seed =
        (town.bytes().chain([0]).chain(post.bytes())).fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
        }) ^ day.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    roll(&mut seed);
    seed
}

impl BandSpec {
    /// How many play (the places a town keeps for them).
    pub fn size(&self) -> usize {
        if self.alone {
            1
        } else {
            self.instruments.len()
        }
    }

    /// Who of the band comes to `town` on `day` (indices into `instruments`
    /// and the players), or `None` on a day without them.
    pub fn who(&self, town: &str, day: u64) -> Option<Vec<usize>> {
        let mut seed = day_dice(town, &self.post, day);
        if roll(&mut seed) >= self.days {
            return None;
        }
        Some(if self.alone {
            let n = self.instruments.len();
            vec![((roll(&mut seed) * n as f32) as usize).min(n - 1)]
        } else {
            (0..self.instruments.len()).collect()
        })
    }
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Anchor {
    /// At the body: the `pin` mark lies `at` from the pelvis.
    Body,
    /// On the head: the `pin` mark (a head frame) lies `at` from the head joint.
    Head,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Motion {
    /// Holds still (a hand on a neck, fingers on a pipe).
    #[default]
    Still,
    /// Across the strings and back, one way per note.
    Strum,
    /// Up between the notes, down on each.
    Beat,
    /// One way along the stroke per note, back on the next.
    Bow,
    /// Out from the strings after each note.
    Pluck,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct HoldSpec {
    pub anchor: Anchor,
    /// The mark that is placed.
    pub pin: String,
    /// Where it goes, in the body's axes (x left, y up, z forward), metres
    /// on a human; from the pelvis (body) or the head joint (head).
    pub at: [f32; 3],
    /// Body anchor: where the instrument's +Y and +Z point (body axes).
    #[serde(default)]
    pub up: Option<[f32; 3]>,
    #[serde(default)]
    pub front: Option<[f32; 3]>,
    /// Head anchor: the head frame turned (yaw, pitch, roll in degrees).
    #[serde(default)]
    pub turn_deg: [f32; 3],
    #[serde(default)]
    pub right: Option<HandSpec>,
    #[serde(default)]
    pub left: Option<HandSpec>,
    /// The part the `grip` mark lies on (a beater, a bow): where it plays.
    /// The right hand follows its grip, so a hold has `tool` or `right`.
    #[serde(default)]
    pub tool: Option<ToolSpec>,
}

/// A beater on the skin, a bow on the strings: placed on the instrument (so
/// it meets the instrument whatever the arm does) and moved by the notes.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ToolSpec {
    /// Where its grip mark goes, in the instrument's axes (m).
    pub at: [f32; 3],
    /// Where it points from its grip (the mark's +Y), and where the mark's
    /// +Z faces (a bow's hair, toward the strings); instrument axes.
    pub along: [f32; 3],
    pub edge: [f32; 3],
    pub motion: Motion,
    /// How far the motion carries it, in the instrument's axes (m).
    pub stroke: [f32; 3],
    /// Where the fingers of the hand that holds it point before they close
    /// round it (instrument axes). The thumb side is toward `along`.
    pub fingers: [f32; 3],
    #[serde(default = "half")]
    pub curl: f32,
    /// The wrist moved from where that puts it, in the body's axes (m on a human).
    #[serde(default)]
    pub offset: [f32; 3],
}

fn half() -> f32 {
    0.5
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct HandSpec {
    /// The mark the wrist goes to (none: the instrument's origin).
    #[serde(default)]
    pub mark: Option<String>,
    /// From there, in the instrument's axes (m): the place the palm holds.
    #[serde(default)]
    pub point: [f32; 3],
    /// Where the fingers point before they close, and where the palm
    /// faces (toward what it holds), in the instrument's axes.
    pub fingers: [f32; 3],
    pub palm: [f32; 3],
    /// How far the fingers close (0 flat, 1 a fist).
    #[serde(default = "half")]
    pub curl: f32,
    /// The wrist moved from where that puts it, in the body's axes (x left,
    /// y up, z forward; m on a human).
    #[serde(default)]
    pub offset: [f32; 3],
    #[serde(default)]
    pub motion: Motion,
    /// How far the motion carries the wrist, in the instrument's axes (m).
    #[serde(default)]
    pub stroke: [f32; 3],
}

impl MusicSpec {
    /// Bands name known posts, moods and holds; hours and numbers make sense.
    pub fn check(&self, music: &Music) -> Result<(), String> {
        if self.players.is_empty() {
            return Err("musicians: no players".into());
        }
        for p in &self.players {
            if !matches!(p.body.as_str(), "f" | "m") || p.wear.is_empty() {
                return Err("musicians.players: body is f or m, and they wear something".into());
            }
        }
        for b in &self.bands {
            if b.instruments.is_empty() || b.instruments.len() > self.players.len() {
                return Err(format!(
                    "musicians: the {} band has {} instruments for {} players",
                    b.post,
                    b.instruments.len(),
                    self.players.len()
                ));
            }
            if !solvane_rules::quests::POSTS.contains(&b.post.as_str()) {
                return Err(format!("musicians: no post `{}`", b.post));
            }
            let h = b.hours;
            if !(0.0..=24.0).contains(&h[0]) || !(0.0..=24.0).contains(&h[1]) || h[0] >= h[1] {
                return Err(format!("musicians: hours {h:?} of the {} band", b.post));
            }
            for i in &b.instruments {
                if !self.holds.contains_key(i) {
                    return Err(format!("musicians.holds: nothing says how a {i} is held"));
                }
            }
            let players: Vec<&str> = b.instruments.iter().map(String::as_str).collect();
            let groups: Vec<Vec<&str>> = if b.alone {
                players.iter().map(|p| vec![*p]).collect()
            } else {
                vec![players]
            };
            for g in groups {
                Piece::compose(music, &g, &b.mood, 1)
                    .map_err(|e| format!("musicians: the {} band: {e}", b.post))?;
            }
            if !(0.0..=1.0).contains(&b.days) {
                return Err(format!("musicians: days {} of the {} band", b.days, b.post));
            }
            if b.rest_clips.is_empty() {
                return Err(format!("musicians: the {} band has no rest_clips", b.post));
            }
        }
        let h = &self.handling;
        if !(h.swap_s > 0.0 && h.swap_s < h.seconds) {
            return Err(format!(
                "musicians.handling: swap_s {} within the {} s",
                h.swap_s, h.seconds
            ));
        }
        if self.rest_s[0] < 0.0 || self.rest_s[1] < self.rest_s[0] {
            return Err(format!("musicians.rest_s {:?}", self.rest_s));
        }
        // How loud and how far is the song crate's (`pieces.world`): a piece
        // starts for someone who will hear it.
        let reach = music.pieces.world.range_m;
        if !(self.start_m > 0.0 && self.start_m <= reach) {
            return Err(format!(
                "musicians.start_m {} is not within the {reach} m a band is heard (music.json pieces.world)",
                self.start_m
            ));
        }
        if self.spacing_m < 0.6 || self.spacing_inside_m < 0.6 {
            return Err("musicians: spacing_m and spacing_inside_m at least 0.6".into());
        }
        for (k, h) in &self.holds {
            if h.anchor == Anchor::Body && (h.up.is_none() || h.front.is_none()) {
                return Err(format!(
                    "musicians.holds.{k}: a body hold needs up and front"
                ));
            }
            if h.tool.is_some() && h.right.is_some() {
                return Err(format!(
                    "musicians.holds.{k}: the right hand follows the tool, so not `right` too"
                ));
            }
        }
        Ok(())
    }

    /// Whether `hour` (of the day) is in a band's hours.
    pub fn plays_at(band: &BandSpec, hour: f32) -> bool {
        (band.hours[0]..band.hours[1]).contains(&hour)
    }
}

/// An instrument's model: the instrument, the tool that goes in the hand, its marks.
pub struct Instrument {
    pub body: Vec<Mesh>,
    pub tool: Vec<Mesh>,
    pub marks: BTreeMap<String, GripMark>,
}

impl Instrument {
    /// `file` from the game folder (`ItemLooks::held_model` / `prop_model`).
    pub fn load(root: &Path, file: &str, hold: &HoldSpec) -> EngineResult<Instrument> {
        let path = root.join(file);
        let scene = Model::load_scene_with(&path, root, &EngineLimits::default())?;
        let marks = read_marks(&path)?;
        let (mut body, mut tool) = (vec![], vec![]);
        // The tool is the part the grip mark lies on, and every part that
        // touches it (a beater's head on its stick).
        let mut reach: Option<(Vec3, Vec3)> = match (&hold.tool, marks.get("grip")) {
            (Some(_), Some(m)) => Some((v(m.point), v(m.point))),
            _ => None,
        };
        let mut rest: Vec<Mesh> = scene.parts;
        while let Some((lo, hi)) = reach {
            let e = Vec3::splat(0.008);
            let touching = |p: &Mesh| {
                p.bounds()
                    .is_some_and(|(a, b)| a.cmple(hi + e).all() && b.cmpge(lo - e).all())
            };
            let Some(i) = rest.iter().position(touching) else {
                break;
            };
            let part = rest.remove(i);
            let (a, b) = part.bounds().unwrap_or((lo, hi));
            reach = Some((lo.min(a), hi.max(b)));
            tool.push(part);
        }
        body.append(&mut rest);
        if hold.tool.is_some() && (tool.is_empty() || body.is_empty()) {
            return Err(bad(format!(
                "{file}: no separate part at its grip mark (a beater, a bow)"
            )));
        }
        Ok(Instrument { body, tool, marks })
    }
}

fn v(a: [f64; 3]) -> Vec3 {
    Vec3::new(a[0] as f32, a[1] as f32, a[2] as f32)
}

/// A mark as a frame (x = y cross z).
fn mark_frame(m: &GripMark) -> Mat4 {
    let (y, z) = (v(m.axis).normalize(), v(m.edge).normalize());
    let x = y.cross(z).normalize();
    Mat4::from_cols(
        x.extend(0.0),
        y.extend(0.0),
        z.extend(0.0),
        v(m.point).extend(1.0),
    )
}

/// One hand's place on the instrument, in the space of the bone it hangs on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandPose {
    pub at: Vec3,
    pub stroke: Vec3,
    pub motion: Motion,
    /// The hand's turn from its rest pose (the body's own space).
    pub turn: Quat,
    pub curl: f32,
}

/// A hand in the body's rest pose (the body's own space).
struct HandRest {
    /// Where the fingers point, where the palm faces.
    fingers: Vec3,
    palm: Vec3,
    /// From the wrist to the knuckles.
    reach: f32,
}

fn hand_rest(model: &AnimatedModel, side: &str) -> Result<HandRest, String> {
    let at = |n: &str| {
        rest(model, &format!("{n}_{side}"))
            .map(|m| m.w_axis.truncate())
            .ok_or_else(|| format!("the body has no joint {n}_{side}"))
    };
    let wrist = at("hand")?;
    let (index, pinky) = (at("index_01")?, at("pinky_01")?);
    let knuckles = (index + at("middle_01")? + at("ring_01")? + pinky) * 0.25;
    let fingers = (knuckles - wrist).normalize();
    // The palm is on the thumb's side of the knuckles.
    let mut palm = fingers.cross(index - pinky).normalize();
    if palm.dot(at("thumb_03")? - knuckles) < 0.0 {
        palm = -palm;
    }
    Ok(HandRest {
        fingers,
        palm,
        reach: knuckles.distance(wrist),
    })
}

/// The turn that takes a hand from its rest pose to `fingers` and `palm`
/// (palm made square to the fingers).
fn hand_turn(rest: &HandRest, fingers: Vec3, palm: Vec3) -> Result<(Quat, Vec3, Vec3), String> {
    let f = fingers.normalize();
    let n = (palm - f * palm.dot(f)).normalize();
    if !(f.is_finite() && n.is_finite()) {
        return Err("a hand's palm faces along its fingers".into());
    }
    let frame = |f: Vec3, n: Vec3| engine::glam::Mat3::from_cols(f, n, f.cross(n));
    let turn = Quat::from_mat3(&(frame(f, n) * frame(rest.fingers, rest.palm).transpose()));
    Ok((turn.normalize(), f, n))
}

/// An instrument on a body: the bone it hangs on, its place there, the hands.
#[derive(Clone, Debug)]
pub struct Posed {
    pub bone: &'static str,
    pub local: Mat4,
    /// The instrument in the body's rest pose (model space), for checks.
    pub in_model: Mat4,
    pub right: Option<HandPose>,
    pub left: Option<HandPose>,
    /// The tool at the middle of its stroke, on the same bone (the right
    /// hand's stroke is its stroke).
    pub tool: Option<Mat4>,
}

/// Where `hold` puts an instrument with `marks` on the body of `model`.
///
/// `scale` is the scale the body is drawn at (a tall base shrunk to its
/// look's height): the instrument is made that much bigger in the body's own
/// space, so it keeps its true size in the world.
pub fn pose(
    model: &AnimatedModel,
    marks: &BTreeMap<String, GripMark>,
    hold: &HoldSpec,
    kind: &str,
    scale: f32,
) -> Result<Posed, String> {
    let true_size = Mat4::from_scale(Vec3::splat(1.0 / scale));
    let joint = |n: &str| rest(model, n).ok_or_else(|| format!("the body has no joint {n}"));
    let pin = marks
        .get(&hold.pin)
        .ok_or_else(|| format!("{kind}: no mark `{}`", hold.pin))?;
    let pelvis = joint("pelvis")?.w_axis.truncate();
    let head = joint("head")?.w_axis.truncate();
    let size = (head.y - pelvis.y) / TORSO_M;
    let at = Vec3::from_array(hold.at) * size;
    let (bone, in_model) = match hold.anchor {
        Anchor::Body => {
            let up = Vec3::from_array(hold.up.ok_or("a body hold needs up")?).normalize();
            let front = Vec3::from_array(hold.front.ok_or("a body hold needs front")?);
            let z = (front - up * front.dot(up)).normalize();
            let x = up.cross(z);
            let turn = Mat4::from_cols(
                x.extend(0.0),
                up.extend(0.0),
                z.extend(0.0),
                engine::glam::Vec4::W,
            );
            let turn = turn * true_size;
            let origin = pelvis + at - turn.transform_vector3(v(pin.point));
            ("spine_03", Mat4::from_translation(origin) * turn)
        }
        Anchor::Head => {
            let [yaw, pitch, roll] = hold.turn_deg.map(f32::to_radians);
            let turn = Mat4::from_euler(engine::glam::EulerRot::YXZ, yaw, pitch, roll);
            (
                "head",
                Mat4::from_translation(head + at) * turn * true_size * mark_frame(pin).inverse(),
            )
        }
    };
    let local = joint(bone)?.inverse() * in_model;
    // The instrument's axes in the body's space (its size taken out).
    let axes = engine::glam::Mat3::from_cols(
        in_model.x_axis.truncate().normalize(),
        in_model.y_axis.truncate().normalize(),
        in_model.z_axis.truncate().normalize(),
    );
    // A hand on `point` (instrument space), `thick` metres through.
    let place = |side: &str,
                 point: Vec3,
                 thick: f32,
                 fingers: Vec3,
                 palm: Vec3,
                 offset: [f32; 3]|
     -> Result<(Vec3, Quat), String> {
        let rest = hand_rest(model, side)?;
        let (turn, f, n) =
            hand_turn(&rest, axes * fingers, axes * palm).map_err(|e| format!("{kind}: {e}"))?;
        // What it holds lies in the closed fingers, at the knuckles.
        let wrist =
            in_model.transform_point3(point) - f * rest.reach - n * (thick * 0.5 + 0.012) * size
                + Vec3::from_array(offset) * size;
        Ok((joint(bone)?.inverse().transform_point3(wrist), turn))
    };
    let hand = |side: &str, h: &Option<HandSpec>| -> Result<Option<HandPose>, String> {
        let Some(h) = h else { return Ok(None) };
        let (from, thick) = match &h.mark {
            Some(m) => {
                let m = marks
                    .get(m)
                    .ok_or_else(|| format!("{kind}: no mark `{m}`"))?;
                (v(m.point), m.thickness as f32)
            }
            None => (Vec3::ZERO, 0.02),
        };
        let (at, turn) = place(
            side,
            from + Vec3::from_array(h.point),
            thick,
            Vec3::from_array(h.fingers),
            Vec3::from_array(h.palm),
            h.offset,
        )?;
        Ok(Some(HandPose {
            at,
            stroke: local.transform_vector3(Vec3::from_array(h.stroke)),
            motion: h.motion,
            turn,
            curl: h.curl,
        }))
    };
    let (mut right, mut tool) = (hand("r", &hold.right)?, None);
    if let Some(t) = &hold.tool {
        let grip = marks
            .get("grip")
            .ok_or_else(|| format!("{kind}: no mark `grip` for its tool"))?;
        let y = Vec3::from_array(t.along).normalize();
        let edge = Vec3::from_array(t.edge);
        let z = (edge - y * edge.dot(y)).normalize();
        if !z.is_finite() {
            return Err(format!("{kind}: the tool's edge lies along it"));
        }
        let turn = Mat4::from_cols(
            y.cross(z).extend(0.0),
            y.extend(0.0),
            z.extend(0.0),
            engine::glam::Vec4::W,
        );
        let on_instrument =
            Mat4::from_translation(Vec3::from_array(t.at)) * turn * mark_frame(grip).inverse();
        tool = Some(local * on_instrument);
        // A right hand round a stick: the thumb's side toward its far end.
        let f = Vec3::from_array(t.fingers);
        let f = f - y * f.dot(y);
        let (at, turn) = place(
            "r",
            Vec3::from_array(t.at),
            grip.thickness as f32,
            f,
            -f.cross(y),
            t.offset,
        )?;
        right = Some(HandPose {
            at,
            stroke: local.transform_vector3(Vec3::from_array(t.stroke)),
            motion: t.motion,
            turn,
            curl: t.curl,
        });
    }
    Ok(Posed {
        bone,
        local,
        in_model,
        right,
        left: hand("l", &hold.left)?,
        tool,
    })
}

/// The layer the playing hands are on, and the clip of one instrument.
pub const HANDS: &str = "hands";
pub fn hold_clip_name(kind: &str) -> String {
    format!("hold {kind}")
}

/// How far each finger joint closes in a fist (degrees): fingers, thumb.
const FINGER_DEG: [f32; 3] = [55.0, 75.0, 45.0];
const THUMB_DEG: [f32; 3] = [22.0, 28.0, 40.0];
/// The elbow's bend under the reach (degrees): it says which way elbows point.
const ELBOW_DEG: f32 = 60.0;

/// A still clip for the arms of a body that holds an instrument as `posed`:
/// each hand turned to what it holds, the fingers closed, the elbows bent
/// forward (the reach then puts the wrists in place and keeps the turn).
/// Played on [`HANDS`] over the arms that hold ([`hold_mask`]).
pub fn hold_clip(
    model: &AnimatedModel,
    kind: &str,
    posed: &Posed,
) -> Result<AnimationClip, String> {
    let sk = &model.skeleton;
    let index = |n: &str| {
        sk.joint_index(n)
            .ok_or_else(|| format!("the body has no joint {n}"))
    };
    let world = |j: usize| sk.inverse_bind[j].inverse();
    let spot = |j: usize| world(j).w_axis.truncate();
    let turn_of = |j: usize| world(j).to_scale_rotation_translation().1.normalize();
    let mut rotation: Vec<Option<Quat>> = vec![None; sk.joint_names.len()];
    for (side, hand) in [("r", &posed.right), ("l", &posed.left)] {
        let Some(h) = hand else { continue };
        let upper = index(&format!("upperarm_{side}"))?;
        // Every joint of the arm keeps its rest turn unless said otherwise.
        for (j, turn) in rotation.iter_mut().enumerate() {
            let mut up = Some(j);
            while let Some(k) = up {
                if k == upper {
                    *turn = Some(model.bind_local[j].1);
                    break;
                }
                up = sk.parents[k];
            }
        }
        // `j` bent by `deg` about `axis` (the body's space), about itself.
        let mut bend = |j: usize, axis: Vec3, deg: f32| {
            let own = turn_of(j).inverse() * axis.normalize_or_zero();
            rotation[j] = Some(
                (model.bind_local[j].1 * Quat::from_axis_angle(own, deg.to_radians())).normalize(),
            );
        };
        let (lower, wrist) = (
            index(&format!("lowerarm_{side}"))?,
            index(&format!("hand_{side}"))?,
        );
        let elbow_axis = (spot(wrist) - spot(lower))
            .cross(Vec3::Z)
            .normalize_or_zero();
        bend(lower, elbow_axis, ELBOW_DEG);
        let rest = hand_rest(model, side)?;
        let across = (spot(index(&format!("index_01_{side}"))?)
            - spot(index(&format!("pinky_01_{side}"))?))
        .normalize();
        for finger in ["index", "middle", "ring", "pinky", "thumb"] {
            let joints = [
                index(&format!("{finger}_01_{side}"))?,
                index(&format!("{finger}_02_{side}"))?,
                index(&format!("{finger}_03_{side}"))?,
            ];
            // Fingers close toward the palm, the thumb across it.
            let (toward, degrees) = match finger {
                "thumb" => ((rest.palm - across).normalize(), THUMB_DEG),
                _ => (rest.palm, FINGER_DEG),
            };
            for k in 0..3 {
                let along = spot(joints[(k + 1).min(2)]) - spot(joints[k.min(1)]);
                bend(joints[k], along.cross(toward), degrees[k] * h.curl);
            }
        }
        // The hand's turn under a forearm bent as above.
        let forearm = Quat::from_axis_angle(elbow_axis, ELBOW_DEG.to_radians()) * turn_of(lower);
        rotation[wrist] = Some((forearm.inverse() * h.turn * turn_of(wrist)).normalize());
    }
    Ok(AnimationClip {
        name: hold_clip_name(kind),
        duration: 1.0,
        channels: rotation
            .into_iter()
            .map(|r| JointChannels {
                rotation: r.map(|q| QuatTrack {
                    times: vec![0.0, 1.0],
                    values: vec![q, q],
                }),
                ..Default::default()
            })
            .collect(),
    })
}

/// The hold clip on the arms that hold.
fn hold_play(posed: &Posed, fade: f32) -> LayerPlay {
    let mut play = LayerPlay::looped().fade(fade);
    for (side, hand) in [("r", &posed.right), ("l", &posed.left)] {
        if hand.is_some() {
            play = play.from_joint(format!("upperarm_{side}"));
        }
    }
    play
}

/// How far along its stroke (-1..1) a hand is, `t` seconds into a part with
/// these note starts. Between pieces and in long gaps the hand rests at 0.
pub fn stroke_at(motion: Motion, onsets: &[f32], t: f32) -> f32 {
    if motion == Motion::Still || onsets.is_empty() {
        return 0.0;
    }
    // The note under way: k, from onsets[k] to the next.
    let k = onsets.partition_point(|o| *o <= t);
    if k == 0 {
        // Before the first note: the hand comes up to it in the last half second.
        let lead = ((t - onsets[0] + 0.5) / 0.5).clamp(0.0, 1.0);
        return match motion {
            Motion::Beat => lead,
            Motion::Bow => -lead,
            _ => 0.0,
        };
    }
    let k = k - 1;
    let from = onsets[k];
    let to = onsets.get(k + 1).copied().unwrap_or(from + 0.6);
    let gap = (to - from).max(0.05);
    let u = ((t - from) / gap).clamp(0.0, 1.0);
    let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
    // A long gap: the motion takes its first 0.6 s, then the hand waits.
    let w = ((t - from) / gap.min(0.6)).clamp(0.0, 1.0);
    let pi = std::f32::consts::PI;
    match motion {
        Motion::Still => 0.0,
        // Through the strings at the note, out to one side, back for the next.
        Motion::Strum => sign * (pi * u).sin() * if gap > 0.6 { 1.0 - w } else { 1.0 },
        // Down on the note, up between, down again.
        Motion::Beat => (pi * u).sin().abs().powf(0.6),
        // One way per note.
        Motion::Bow => sign * (2.0 * w - 1.0),
        // Off the strings after the note, back before the next.
        Motion::Pluck => (pi * w).sin().max(0.0),
    }
}

/// What a band plays next, made on a thread.
struct Made {
    parts: Vec<Vec<f32>>,
    onsets: Vec<Vec<f32>>,
    seconds: f32,
    text: String,
}

enum State {
    /// The instruments down, resting until then (the world's seconds).
    Rest(f32),
    /// Taking the instruments up while the piece is made.
    TakingUp {
        since: f32,
        made: Receiver<Result<Made, String>>,
        ready: Option<Made>,
        held: bool,
        stood: bool,
    },
    Playing {
        since: f32,
        seconds: f32,
        onsets: Vec<Vec<f32>>,
        /// The parts sounding, and the volume they play at now.
        sounds: Vec<SoundId>,
        applied: f32,
    },
    /// Putting the instruments down after a piece.
    PuttingDown { since: f32, down: bool },
}

/// A model for one musician (dressed by `townsfolk`).
pub struct PlayerModel {
    pub model: Arc<AnimatedModel>,
    pub face: Vec<(String, f32)>,
    pub scale: f32,
}

/// A part of an instrument: its place on the player's bone while held and
/// in the world while it lies on the floor.
struct Part {
    entity: EntityId,
    held: Mat4,
    down: Mat4,
}

struct Musician {
    entity: EntityId,
    /// The instrument.
    kind: String,
    parts: Vec<Part>,
    /// The beater's or bow's parts (among `parts`).
    tool: Vec<EntityId>,
    posed: Posed,
    feet: Vec3,
    yaw_deg: f32,
}

/// A town's band at one of its posts.
pub struct Band {
    pub town: String,
    pub post: String,
    mood: String,
    /// Indices into the band's instruments and the players: who came.
    who: Vec<usize>,
    instruments: Vec<String>,
    rest_clips: Vec<String>,
    musicians: Vec<Musician>,
    state: State,
    seed: u64,
    /// Pieces begun here (for reports).
    pub pieces: u32,
    /// The piece under way or last played ("market_calm in D dorian, 92 bpm").
    pub playing: String,
}

/// Dice for rests and seeds (splitmix).
fn roll(seed: &mut u64) -> f32 {
    *seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

/// Where the players of a band stand round a post spot (x, z, facing in
/// radians as town plans give it): side by side across the facing, the
/// middle one a little back, each turned toward the listeners in front.
pub fn standing(spot: [f64; 3], n: usize, spacing: f32) -> Vec<(f32, f32, f32)> {
    let (fx, fz) = (spot[2].cos() as f32, spot[2].sin() as f32);
    let (sx, sz) = (-fz, fx);
    (0..n)
        .map(|i| {
            let k = i as f32 - (n as f32 - 1.0) * 0.5;
            let back = if n > 2 && k.abs() < 0.25 { 0.5 } else { 0.0 };
            let x = spot[0] as f32 + sx * k * spacing - fx * back;
            let z = spot[1] as f32 + sz * k * spacing - fz * back;
            // Turned in a little, toward a point 4 m in front of the middle.
            let (tx, tz) = (spot[0] as f32 + fx * 4.0, spot[1] as f32 + fz * 4.0);
            (x, z, (tx - x).atan2(tz - z).to_degrees())
        })
        .collect()
}

/// How an instrument lies on the floor (its own space to the world): its
/// thinnest side down, lengthwise across the player's facing, `at` (left,
/// front) metres from the feet.
pub fn lying(meshes: &[Mesh], feet: Vec3, yaw_deg: f32, at: [f32; 2]) -> Mat4 {
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for m in meshes {
        if let Some((a, b)) = m.bounds() {
            lo = lo.min(a);
            hi = hi.max(b);
        }
    }
    if lo.x > hi.x {
        return Mat4::from_translation(feet);
    }
    let size = hi - lo;
    // The thinnest axis goes up, the longest across the facing (+X here).
    let mut axes = [0usize, 1, 2];
    axes.sort_by(|a, b| size[*a].total_cmp(&size[*b]));
    let unit = |i: usize| Vec3::from_array([0, 1, 2].map(|k| if k == i { 1.0 } else { 0.0 }));
    let (up, long) = (unit(axes[0]), unit(axes[2]));
    let third = long.cross(up);
    // Columns: where the world's x, y, z come from, inverted (a rotation).
    let lay = engine::glam::Mat3::from_cols(long, up, third).transpose();
    let lay = Mat4::from_mat3(lay);
    let middle = (lo + hi) * 0.5;
    let lift = size[axes[0]] * 0.5;
    let yaw = Mat4::from_rotation_y(yaw_deg.to_radians());
    // Left of a body facing +Z is +X.
    let spot = feet + yaw.transform_vector3(Vec3::new(at[0], 0.0, at[1]));
    Mat4::from_translation(spot + Vec3::Y * lift) * yaw * lay * Mat4::from_translation(-middle)
}

impl Band {
    /// A band about to come out: nobody stands yet ([`Self::add_next`]).
    /// `who`: which of its players came ([`BandSpec::who`]).
    pub fn new(band: &BandSpec, town: &str, now: f32, who: Vec<usize>) -> Band {
        let mut seed = town
            .bytes()
            .chain(band.post.bytes())
            .fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
                (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
            });
        // The first piece a while after they are out, not the moment they appear.
        let first = now + 2.0 + roll(&mut seed) * 4.0;
        Band {
            town: town.to_string(),
            post: band.post.clone(),
            mood: band.mood.clone(),
            instruments: who.iter().map(|i| band.instruments[*i].clone()).collect(),
            who,
            rest_clips: band.rest_clips.clone(),
            musicians: vec![],
            state: State::Rest(first),
            seed,
            pieces: 0,
            playing: String::new(),
        }
    }

    /// Everyone is out.
    pub fn complete(&self) -> bool {
        self.musicians.len() == self.instruments.len()
    }

    /// Puts the next player out at their place, resting, the instrument on
    /// the floor beside them. One a frame: a body and its instrument's parts
    /// are enough work for one.
    pub fn add_next(
        &mut self,
        world: &mut World,
        spec: &MusicSpec,
        players: &[PlayerModel],
        instruments: &BTreeMap<String, Arc<Instrument>>,
        places: &[(Vec3, f32)],
    ) -> EngineResult<()> {
        let i = self.musicians.len();
        let Some(kind) = self.instruments.get(i).cloned() else {
            return Ok(());
        };
        let who = self.who[i];
        if players.len() <= who || places.len() <= i {
            return Err(bad(format!("no player or place for the band's {kind}")));
        }
        let (p, (feet, yaw)) = (&players[who], places[i]);
        let hold = &spec.holds[&kind];
        let inst = instruments
            .get(&kind)
            .ok_or_else(|| bad(format!("no model for a {kind}")))?;
        let posed = pose(&p.model, &inst.marks, hold, &kind, p.scale).map_err(bad)?;
        let entity = world.spawn_animated_shared(
            p.model.clone(),
            Place::new(feet.x, feet.y, feet.z)
                .with_yaw_deg(yaw)
                .with_scale(p.scale),
        )?;
        for (m, w) in &p.face {
            world.set_morph_weight(entity, m, *w)?;
        }
        let clip = self.rest_clip();
        world.play_animation(entity, &clip)?;
        // Every part lies where the instrument lies; the tool on it as held.
        let down = lying(&inst.body, feet, yaw, spec.handling.down_at);
        let mut parts = vec![];
        for mesh in &inst.body {
            let e = world.spawn(mesh.clone());
            world.set_place(e, place_of(down))?;
            parts.push(Part {
                entity: e,
                held: posed.local,
                down,
            });
        }
        let mut tool = vec![];
        if let Some(local) = posed.tool {
            let on = down * posed.local.inverse() * local;
            for mesh in &inst.tool {
                let e = world.spawn(mesh.clone());
                world.set_place(e, place_of(on))?;
                parts.push(Part {
                    entity: e,
                    held: local,
                    down: on,
                });
                tool.push(e);
            }
        }
        self.musicians.push(Musician {
            entity,
            kind,
            parts,
            tool,
            posed,
            feet,
            yaw_deg: yaw,
        });
        Ok(())
    }

    /// Puts the whole band out at once (a scene that is still loading).
    #[allow(clippy::too_many_arguments)]
    pub fn spawn(
        world: &mut World,
        spec: &MusicSpec,
        band: &BandSpec,
        town: &str,
        who: Vec<usize>,
        players: &[PlayerModel],
        instruments: &BTreeMap<String, Arc<Instrument>>,
        places: &[(Vec3, f32)],
        now: f32,
    ) -> EngineResult<Band> {
        let mut out = Band::new(band, town, now, who);
        while !out.complete() {
            out.add_next(world, spec, players, instruments, places)?;
        }
        Ok(out)
    }

    fn rest_clip(&mut self) -> String {
        let n = self.rest_clips.len();
        let k = ((roll(&mut self.seed) * n as f32) as usize).min(n.saturating_sub(1));
        self.rest_clips
            .get(k)
            .cloned()
            .unwrap_or_else(|| "idle".into())
    }

    /// Where the band stands (the middle of its players).
    pub fn at(&self) -> Vec3 {
        let n = self.musicians.len().max(1) as f32;
        self.musicians.iter().map(|m| m.feet).sum::<Vec3>() / n
    }

    /// A place `m` metres before the band and `aside` to its left, and the
    /// facing (degrees) that looks at the band from there.
    pub fn before(&self, m: f32, aside: f32) -> (Vec3, f32) {
        let facing = (self.musicians.iter())
            .map(|p| {
                let y = p.yaw_deg.to_radians();
                Vec3::new(y.sin(), 0.0, y.cos())
            })
            .sum::<Vec3>()
            .normalize_or_zero();
        let at = self.at() + facing * m + Vec3::new(facing.z, 0.0, -facing.x) * aside;
        let to = self.at() - at;
        (at, to.x.atan2(to.z).to_degrees())
    }

    pub fn is_playing(&self) -> bool {
        matches!(self.state, State::Playing { .. })
    }

    /// Resting, the instruments down (a band past its hours may go now).
    pub fn is_resting(&self) -> bool {
        matches!(self.state, State::Rest(_))
    }

    /// The instruments are in the players' hands (taking them up, playing,
    /// about to put them down).
    pub fn holds_instruments(&self) -> bool {
        match &self.state {
            State::Rest(_) => false,
            State::TakingUp { held, .. } => *held,
            State::Playing { .. } => true,
            State::PuttingDown { down, .. } => !*down,
        }
    }

    /// What the band does now, in a word (for reports).
    pub fn doing(&self) -> &'static str {
        match self.state {
            State::Rest(_) => "resting",
            State::TakingUp { .. } => "taking up",
            State::Playing { .. } => "playing",
            State::PuttingDown { .. } => "putting down",
        }
    }

    /// The musicians' entities (for cameras and checks).
    pub fn entities(&self) -> Vec<EntityId> {
        self.musicians.iter().map(|m| m.entity).collect()
    }

    /// Takes the band away. A piece under way stops with a short fade.
    pub fn despawn(self, world: &mut World) {
        for m in self.musicians {
            for p in m.parts {
                world.despawn(p.entity);
            }
            world.despawn(m.entity);
        }
    }

    /// Moves the band on: takes the instruments up when rested and someone
    /// is near (`ears`), plays a piece, puts them down when it ends and
    /// rests. `on`: they are in their hours (a band past its hours ends its
    /// piece and starts no other).
    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        world: &mut World,
        spec: &MusicSpec,
        music: &Arc<Music>,
        now: f32,
        ears: Vec3,
        on: bool,
        level: f32,
    ) -> EngineResult<()> {
        if !self.complete() {
            return Ok(());
        }
        let handling = &spec.handling;
        match &mut self.state {
            State::Rest(until) => {
                if on && now >= *until && ears.distance(self.at()) <= spec.start_m {
                    let seed = (roll(&mut self.seed) * 16_777_216.0) as u64;
                    let (tx, rx) = channel();
                    let (music, mood, players) =
                        (music.clone(), self.mood.clone(), self.instruments.clone());
                    std::thread::Builder::new()
                        .name("town piece".into())
                        .spawn(move || {
                            // Frames come first: the piece can take its time.
                            engine::parallel::background_thread();
                            let _ = tx.send(make(&music, &players, &mood, seed));
                        })
                        .map_err(bad)?;
                    for m in &self.musicians {
                        world.play_animation(m.entity, &handling.clip)?;
                    }
                    self.state = State::TakingUp {
                        since: now,
                        made: rx,
                        ready: None,
                        held: false,
                        stood: false,
                    };
                }
            }
            State::TakingUp {
                since,
                made,
                ready,
                held,
                stood,
            } => {
                let t = now - *since;
                if !*held && t >= handling.swap_s {
                    for m in &self.musicians {
                        m.take_up(world)?;
                    }
                    *held = true;
                }
                if !*stood && t >= handling.seconds {
                    for m in &self.musicians {
                        world.play_animation(m.entity, "idle")?;
                    }
                    *stood = true;
                }
                if ready.is_none() {
                    match made.try_recv() {
                        Ok(m) => *ready = Some(m.map_err(bad)?),
                        Err(TryRecvError::Empty) => {}
                        Err(TryRecvError::Disconnected) => {
                            return Err(bad("making a town piece stopped"));
                        }
                    }
                }
                if *stood && ready.is_some() {
                    let made = ready.take().expect("checked");
                    // Quiet, part of the place (music.json `pieces.world`).
                    let heard = &music.pieces.world;
                    let mut sounds = vec![];
                    for (m, part) in self.musicians.iter().zip(made.parts) {
                        let sound = Sound::from_mono(part, RATE)?;
                        sounds.push(
                            world.play_sound(
                                &sound,
                                PlaySound::at(m.feet + Vec3::Y * 1.2)
                                    .volume(heard.volume * level)
                                    .range(heard.near_m, heard.range_m)
                                    .doppler(0.0),
                            ),
                        );
                    }
                    self.pieces += 1;
                    self.playing = made.text;
                    self.state = State::Playing {
                        since: now,
                        seconds: made.seconds,
                        onsets: made.onsets,
                        sounds,
                        applied: heard.volume * level,
                    };
                }
            }
            State::Playing {
                since,
                seconds,
                onsets,
                sounds,
                applied,
            } => {
                let want = music.pieces.world.volume * level;
                if (*applied - want).abs() > 1e-4 {
                    *applied = want;
                    for s in sounds.iter() {
                        world.audio_mut().set_volume(*s, want);
                    }
                }
                let t = now - *since;
                if t >= *seconds {
                    for m in &self.musicians {
                        m.hands(world, &[], 0.0)?;
                        m.let_go(world)?;
                        world.play_animation(m.entity, &handling.clip)?;
                    }
                    self.state = State::PuttingDown {
                        since: now,
                        down: false,
                    };
                } else {
                    for (m, o) in self.musicians.iter().zip(onsets.iter()) {
                        m.hands(world, o, t)?;
                    }
                }
            }
            State::PuttingDown { since, down } => {
                let t = now - *since;
                if !*down && t >= handling.swap_s {
                    for m in &self.musicians {
                        m.put_down(world)?;
                    }
                    *down = true;
                }
                if t >= handling.seconds {
                    let ids = self.entities();
                    for e in ids {
                        let clip = self.rest_clip();
                        world.play_animation(e, &clip)?;
                    }
                    let rest =
                        spec.rest_s[0] + (spec.rest_s[1] - spec.rest_s[0]) * roll(&mut self.seed);
                    self.state = State::Rest(now + rest);
                }
            }
        }
        Ok(())
    }
}

impl Musician {
    /// The instrument from the floor into the hands: on the bone, the arms'
    /// hold faded in, the hands to their places.
    fn take_up(&self, world: &mut World) -> EngineResult<()> {
        for p in &self.parts {
            world.attach_to_bone(p.entity, self.entity, self.posed.bone, place_of(p.held))?;
        }
        world.play_layer(
            self.entity,
            HANDS,
            &hold_clip_name(&self.kind),
            hold_play(&self.posed, 0.35),
        )?;
        self.hands(world, &[], 0.0)
    }

    /// The hands let go of the instrument (it is still on the body).
    fn let_go(&self, world: &mut World) -> EngineResult<()> {
        world.stop_layer(self.entity, HANDS, 0.35)?;
        for hand in [Hand::Right, Hand::Left] {
            world.set_hand_ik(self.entity, hand, None)?;
        }
        Ok(())
    }

    /// The instrument down on the floor beside the player.
    fn put_down(&self, world: &mut World) -> EngineResult<()> {
        for p in &self.parts {
            world.detach(p.entity)?;
            world.set_place(p.entity, place_of(p.down))?;
        }
        Ok(())
    }

    /// Both hands to their places on the instrument, moved by the part's notes.
    fn hands(&self, world: &mut World, onsets: &[f32], t: f32) -> EngineResult<()> {
        if let (Some(local), Some(r)) = (self.posed.tool, &self.posed.right) {
            let moved = Mat4::from_translation(r.stroke * stroke_at(r.motion, onsets, t)) * local;
            for e in &self.tool {
                world.set_place(*e, place_of(moved))?;
            }
        }
        for (hand, pose) in [
            (Hand::Right, &self.posed.right),
            (Hand::Left, &self.posed.left),
        ] {
            let Some(p) = pose else { continue };
            let at = p.at + p.stroke * stroke_at(p.motion, onsets, t);
            world.set_hand_ik(
                self.entity,
                hand,
                Some(HandIk::to_joint(self.posed.bone, at).response(30.0)),
            )?;
        }
        Ok(())
    }
}

/// Composes and renders a piece (on a thread).
fn make(music: &Music, players: &[String], mood: &str, seed: u64) -> Result<Made, String> {
    let names: Vec<&str> = players.iter().map(String::as_str).collect();
    let piece = Piece::compose(music, &names, mood, seed as u32)?;
    let parts = (0..piece.parts.len())
        .map(|i| piece.render_part(music, i, RATE as f32))
        .collect();
    let onsets = piece.parts.iter().map(|p| p.onsets(&piece)).collect();
    Ok(Made {
        parts,
        onsets,
        seconds: piece.seconds(),
        text: format!(
            "{mood} in {}, {:.0} bpm, {} bars",
            piece.key, piece.bpm, piece.bars
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_strike_on_the_notes_and_rest_between_pieces() {
        let onsets = [1.0, 1.5, 2.0, 4.0];
        // A beater is on the skin at every note and up between two.
        for o in onsets {
            assert!(stroke_at(Motion::Beat, &onsets, o).abs() < 0.05, "at {o}");
        }
        assert!(stroke_at(Motion::Beat, &onsets, 1.25) > 0.9);
        // A strum crosses the strings at the notes, one side then the other.
        assert!(stroke_at(Motion::Strum, &onsets, 1.0).abs() < 0.05);
        assert!(stroke_at(Motion::Strum, &onsets, 1.25) > 0.9);
        assert!(stroke_at(Motion::Strum, &onsets, 1.75) < -0.9);
        // A bow goes one way through a note and back through the next.
        let (a, b) = (
            stroke_at(Motion::Bow, &onsets, 1.05),
            stroke_at(Motion::Bow, &onsets, 1.45),
        );
        let (c, d) = (
            stroke_at(Motion::Bow, &onsets, 1.55),
            stroke_at(Motion::Bow, &onsets, 1.95),
        );
        assert!((b - a) * (d - c) < 0.0, "{a} {b} {c} {d}");
        // Every motion stays within its stroke, and nothing moves without notes.
        for m in [
            Motion::Strum,
            Motion::Beat,
            Motion::Bow,
            Motion::Pluck,
            Motion::Still,
        ] {
            for i in 0..600 {
                let x = stroke_at(m, &onsets, i as f32 * 0.01);
                assert!((-1.0..=1.0).contains(&x), "{m:?} at {i}: {x}");
            }
            assert_eq!(stroke_at(m, &[], 3.0), 0.0);
        }
    }

    /// Every instrument of `data/townsfolk.json` on the player's body: the
    /// wrists' places are within the arms' reach, the instrument is in front
    /// of the body and no hand has to go through the torso's middle.
    #[test]
    fn every_instrument_is_held_within_the_arms_reach() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let spec = crate::townsfolk::FolkSpec::load(&root)
            .expect("townsfolk.json loads")
            .musicians;
        let looks =
            crate::items_look::ItemLooks::load(root.join("../data/looks/items.json")).unwrap();
        let dir = crate::bodies::metahumans(&root);
        let model = AnimatedModel::load_with(
            dir.join("actors-player.glb"),
            &dir,
            &EngineLimits::default(),
        )
        .expect("the player's body loads");
        let at = |n: &str| rest(&model, n).unwrap().w_axis.truncate();
        for side in ["r", "l"] {
            println!(
                "shoulder_{side} {:.2?} hand_{side} {:.2?}",
                at(&format!("upperarm_{side}")),
                at(&format!("hand_{side}"))
            );
        }
        println!(
            "pelvis {:.2?} spine_03 {:.2?} head {:.2?}",
            at("pelvis"),
            at("spine_03"),
            at("head")
        );
        // Drawn at a human's size.
        let scale = TORSO_M / (at("head").y - at("pelvis").y);
        let human = |p: Vec3| (p - at("pelvis")) * scale;
        let mut wrong = Vec::new();
        for (kind, hold) in &spec.holds {
            let file = (looks.held_model(kind, 1))
                .or_else(|| looks.prop_model(kind, 1))
                .unwrap();
            let marks = read_marks(&root.join(&file)).unwrap();
            let posed = pose(&model, &marks, hold, kind, scale).unwrap();
            let bone = rest(&model, posed.bone).unwrap();
            let origin = posed.in_model.w_axis.truncate();
            println!(
                "{kind}: origin {:.2?} x {:.2?} y {:.2?} z {:.2?}",
                human(origin),
                posed.in_model.x_axis.truncate().normalize(),
                posed.in_model.y_axis.truncate().normalize(),
                posed.in_model.z_axis.truncate().normalize()
            );
            if origin.z < -0.05 {
                wrong.push(format!("{kind} is behind the body: {origin:?}"));
            }
            for (side, hand) in [("r", &posed.right), ("l", &posed.left)] {
                let Some(h) = hand else { continue };
                let shoulder = at(&format!("upperarm_{side}"));
                let elbow = at(&format!("lowerarm_{side}"));
                let wrist = at(&format!("hand_{side}"));
                let arm = shoulder.distance(elbow) + elbow.distance(wrist);
                for k in [-1.0, 0.0, 1.0] {
                    let p = bone.transform_point3(h.at + h.stroke * k);
                    let d = p.distance(shoulder);
                    println!(
                        "  hand_{side} {:.2?} reach {:.0}% of the arm",
                        human(p),
                        d / arm * 100.0
                    );
                    if d > arm * 0.93 {
                        wrong.push(format!(
                            "{kind}: hand_{side} cannot reach {p:?} ({d:.2} of {arm:.2} m)"
                        ));
                    }
                    if d < arm * 0.3 {
                        wrong.push(format!(
                            "{kind}: hand_{side} is folded into the shoulder at {p:?}"
                        ));
                    }
                    if p.z < 0.02 {
                        wrong.push(format!(
                            "{kind}: hand_{side} is not in front of the body: {p:?}"
                        ));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn a_band_stands_side_by_side_facing_its_listeners() {
        let places = standing([10.0, 20.0, 0.0], 3, 1.2);
        assert_eq!(places.len(), 3);
        // Facing +x (yaw 90): everyone looks roughly that way.
        for (x, _, yaw) in &places {
            assert!((yaw - 90.0).abs() < 25.0, "{yaw}");
            assert!(*x <= 10.01);
        }
        let d = (places[0].1 - places[2].1).abs();
        assert!((d - 2.4).abs() < 0.01, "{d}");
    }

    /// The inn's player comes alone and on some nights only, the same
    /// nights every time it is asked; the market band every day, whole.
    #[test]
    fn the_inn_has_one_player_on_some_nights() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let spec = crate::townsfolk::FolkSpec::load(&root)
            .expect("townsfolk.json loads")
            .musicians;
        let inn = spec.bands.iter().find(|b| b.post == "inn").unwrap();
        let market = spec.bands.iter().find(|b| b.post == "market").unwrap();
        let days = 400u64;
        let mut nights = 0;
        let mut played = std::collections::BTreeSet::new();
        for day in 0..days {
            if let Some(who) = inn.who("oakhaven", day) {
                assert_eq!(who.len(), 1);
                played.insert(who[0]);
                nights += 1;
            }
            assert_eq!(inn.who("oakhaven", day), inn.who("oakhaven", day));
            assert_eq!(market.who("oakhaven", day).map(|w| w.len()), Some(3));
        }
        let share = nights as f32 / days as f32;
        assert!((share - inn.days).abs() < 0.07, "{share}");
        assert_eq!(
            played.len(),
            inn.instruments.len(),
            "every instrument comes some night"
        );
        // Another town has its own nights.
        let same = (0..days)
            .filter(|d| inn.who("oakhaven", *d).is_some() == inn.who("valenport", *d).is_some())
            .count();
        assert!(same < days as usize * 9 / 10);
    }

    /// An instrument put down lies on the floor beside its player, on its
    /// flattest side.
    #[test]
    fn an_instrument_lies_on_the_floor_beside_its_player() {
        let mut lute = Mesh::new();
        lute.add_box(
            Vec3::new(0.0, 0.4, 0.0),
            Vec3::new(0.35, 0.9, 0.1),
            rgb(120, 80, 40),
        )
        .unwrap();
        let feet = Vec3::new(3.0, 1.5, -2.0);
        let m = lying(&[lute.clone()], feet, 90.0, [0.5, 0.25]);
        let (lo, hi) = lute.bounds().unwrap();
        let corners: Vec<Vec3> = (0..8)
            .map(|i| {
                let c = Vec3::new(
                    if i & 1 == 0 { lo.x } else { hi.x },
                    if i & 2 == 0 { lo.y } else { hi.y },
                    if i & 4 == 0 { lo.z } else { hi.z },
                );
                m.transform_point3(c)
            })
            .collect();
        let low = corners.iter().map(|c| c.y).fold(f32::MAX, f32::min);
        let high = corners.iter().map(|c| c.y).fold(f32::MIN, f32::max);
        assert!((low - feet.y).abs() < 1e-3, "on the floor: {low}");
        assert!((high - low - 0.1).abs() < 1e-3, "flat: {}", high - low);
        let mid = corners.iter().sum::<Vec3>() / 8.0;
        let off = mid - feet;
        // Facing +X (yaw 90): left is -Z, in front is +X.
        assert!(
            (off.x - 0.25).abs() < 1e-3 && (off.z + 0.5).abs() < 1e-3,
            "{off}"
        );
    }
}
