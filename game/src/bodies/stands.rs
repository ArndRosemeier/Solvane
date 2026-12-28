//! How creatures stand and walk. A model of our own comes with a stand in which
//! half its joints never move. Like their blows ([`super::blows`]), what they do
//! instead is in one book (`data/looks/moves.json`) for all that are built alike:
//! on two legs and with arms a creature gets the players' filmed stand, walk and
//! run for what its hands hold, with a guard for a fight. Every other body keeps
//! its own gait and now and then does something as it stands: it looks round,
//! sniffs the ground, drums its feet.
use super::blows::BlowBook;
use super::filmed::Film;
use crate::encounters::CreatureClips;
use actors_core::ClipLibraryClips;
use engine::anim_moves::{self, Move};
use engine::prelude::*;
use serde::Deserialize;

/// Seconds between two of the things a body does as it stands, and between
/// two taunts of one on its guard, about.
const CALM_S: f32 = 8.0;
const TAUNT_S: f32 = 14.0;
/// A body of a person's height moves as the film and the book have it.
const PERSON_M: f32 = 1.8;

/// Something a body does as it stands.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Fidget {
    pub seconds: f32,
    pub r#move: Move,
}

impl Fidget {
    pub fn sides(self) -> impl Iterator<Item = Fidget> {
        let seconds = self.seconds;
        let sides = self.r#move.sides().into_iter();
        sides.map(move |r#move| Fidget { seconds, r#move })
    }
}

/// The clips a body on two legs stands and walks with.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Carriage {
    pub stand: String,
    /// Where what it holds points while it stands and walks at peace (to its
    /// left, up, ahead); without it as the actor's hand has it.
    #[serde(default)]
    pub carry: Option<[f32; 3]>,
    /// What it does now and then as it stands.
    pub looks: Vec<String>,
    /// How it stands in a fight, and what it does there now and then.
    pub guard: String,
    #[serde(default)]
    pub taunts: Vec<String>,
    pub walk: String,
    pub run: String,
}

/// A [`Carriage`] read from the clip library.
pub(super) struct Carried {
    carry: Option<Vec3>,
    stand: Lent,
    looks: Vec<Lent>,
    guard: Lent,
    taunts: Vec<Lent>,
    walk: Lent,
    run: Lent,
}

struct Lent {
    name: String,
    film: Film,
}

impl Carried {
    pub fn load(library: &mut ClipLibraryClips, c: Carriage) -> Result<Self, String> {
        let mut read = |name: String| {
            let film = Film::round(library, &name)?;
            Ok::<_, String>(Lent { name, film })
        };
        let mut all = |names: Vec<String>| names.into_iter().map(&mut read).collect::<Result<Vec<_>, _>>();
        let (looks, taunts) = (all(c.looks)?, all(c.taunts)?);
        Ok(Self {
            carry: c.carry.map(Vec3::from),
            looks,
            taunts,
            stand: read(c.stand)?,
            guard: read(c.guard)?,
            walk: read(c.walk)?,
            run: read(c.run)?,
        })
    }
}

/// How a creature stands, by the names of its clips.
#[derive(Clone, Debug, Default, PartialEq, engine_shelf::Keep)]
pub struct Stands {
    /// Its stand in a fight, where it has another than at peace.
    pub guard: Option<String>,
    /// What it does now and then at peace, and on its guard.
    pub fidgets: Vec<String>,
    pub taunts: Vec<String>,
}

impl Stands {
    /// Roaming animals keep their gait. Teach them the same gestures and falls
    /// as a creature with this skeleton in a camp.
    pub(crate) fn roaming(
        licensed: &std::path::Path,
        model: &mut AnimatedModel,
        rig: &LifeRig,
        idle: &str,
        height_m: f32,
    ) -> EngineResult<Self> {
        let stands = BlowBook::of(licensed)?.gestures(model, rig, idle, height_m)?;
        super::falls(model, rig, idle)?;
        Ok(stands)
    }

    fn stand(model: &AnimatedModel, name: &str, clip: &str, every_s: f32, variants: &[String]) -> AnimState {
        let round = model.find_clip(clip).map_or(0.0, |c| c.duration);
        AnimState::looped(name, clip).now_and_then((round / every_s).min(0.7), variants)
    }

    pub(crate) fn idle(&self, model: &AnimatedModel, idle: &str) -> AnimState {
        Self::stand(model, "idle", idle, CALM_S, &self.fidgets)
    }

    /// The states of standing: at peace, and on guard while the flag
    /// "fighting" is set.
    pub(super) fn install(&self, g: AnimGraph, model: &AnimatedModel, idle: &str) -> AnimGraph {
        let guard = self.guard.as_deref().unwrap_or(idle);
        g.state(self.idle(model, idle))
            .state(Self::stand(model, "guard", guard, TAUNT_S, &self.taunts))
            .transition("idle", "guard", When::flag("fighting", true))
            .blend(0.25)
            .transition("guard", "idle", When::flag("fighting", false))
            .blend(0.6)
    }
}

/// How fast (m/s at scale 1) a creature's walk and run go, as filmed.
pub(super) struct Paces {
    pub walk: f32,
    pub run: f32,
}

impl BlowBook {
    fn gestures(&self, model: &mut AnimatedModel, rig: &LifeRig, idle: &str, height_m: f32) -> EngineResult<Stands> {
        let mut fidgets = Vec::new();
        for f in self.fidgets.iter().filter(|f| f.r#move.suits(rig)) {
            let clip = f.r#move.bake(model, rig, idle, f.seconds * swing_time(height_m))?;
            fidgets.push(clip.name.clone());
            model.clips.push(clip);
        }
        Ok(Stands { fidgets, ..Stands::default() })
    }

    /// Gives `model`, which stands `height_m` tall, its ways to stand and walk:
    /// adds the clips and puts their names into `clips`. The paces are those of
    /// a lent walk and run; `None` for a body that keeps its own.
    pub(super) fn carry(
        &self,
        model: &mut AnimatedModel,
        rig: &LifeRig,
        clips: &mut CreatureClips,
        height_m: f32,
    ) -> EngineResult<(Stands, Option<Paces>)> {
        if !(rig.plan() == BodyPlan::Biped && rig.armed()) {
            return Ok((self.gestures(model, rig, &clips.idle, height_m)?, None));
        }
        let slow = swing_time(height_m);
        let c = &self.hold(model, rig)?.carried;
        let from = clips.idle.clone();
        let mut lend = |l: &Lent, carry: Option<Vec3>, slow: f32| {
            if model.find_clip(&l.name).is_none() {
                let body = |t: f32| {
                    let mut p = l.film.body(t);
                    if let Some(to) = carry {
                        p.arms.iter_mut().for_each(|a| a.held = Some(to));
                    }
                    p
                };
                let clip = anim_moves::lend(model, rig, &l.name, &from, l.film.seconds() * slow, body)?;
                model.clips.push(clip);
            }
            Ok::<_, EngineError>(l.name.clone())
        };
        clips.idle = lend(&c.stand, c.carry, slow)?;
        let fidgets = c.looks.iter().map(|l| lend(l, c.carry, slow)).collect::<Result<_, _>>()?;
        let guard = Some(lend(&c.guard, None, slow)?);
        let taunts = c.taunts.iter().map(|l| lend(l, None, slow)).collect::<Result<_, _>>()?;
        clips.walk = lend(&c.walk, c.carry, 1.0)?;
        clips.run = lend(&c.run, None, 1.0)?;
        let paces = Paces {
            walk: c.walk.film.pace() * rig.leg_m(),
            run: c.run.film.pace() * rig.leg_m(),
        };
        Ok((Stands { guard, fidgets, taunts }, Some(paces)))
    }
}

/// The larger a body, the slower it swings.
fn swing_time(height_m: f32) -> f32 {
    (height_m / PERSON_M).sqrt().clamp(0.8, 1.6)
}
