//! How a pet's body goes up and down a ladder (`host_pet_ladder.rs` says where
//! it is). One on two legs climbs hand over hand with the players' filmed
//! moves (`climbs` in `data/looks/moves.json`), one on four legs or more goes
//! with its walk, its belly to the rungs and head first, and what has neither
//! stays upright.
use super::blows::BlowBook;
use super::filmed::Film;
use super::heading::Heading;
use super::*;
use crate::dungeon::ladder::pet_rungs;
use actors_core::ClipLibraryClips;
use engine::ease::smoothstep;
use serde::Deserialize;
use solvane_areas::dungeon::TownEntry;

/// How far a beast leans to stand on the rungs (degrees).
const STEEP_DEG: f32 = 84.0;
/// A climber's middle keeps so far off the rungs, per metre of its body.
const ARM_PER_M: f32 = 0.24;
/// Slower than this (m/s over its scale) it holds on.
const HOLDS_MPS: f32 = 0.25;
/// How soon it is seen to climb faster or slower (a second).
const SETTLES: f32 = 8.0;

/// Three clips to climb with.
#[derive(Clone, Debug, Deserialize, PartialEq, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct ClimbClips {
    pub hold: String,
    pub up: String,
    pub down: String,
}

/// The filmed ones, and how fast the actor went (leg lengths a second).
pub(super) struct Filmed {
    names: ClimbClips,
    films: [(Film, f32); 3],
}

impl Filmed {
    pub fn load(library: &mut ClipLibraryClips, names: ClimbClips) -> Result<Self, String> {
        let films = [Film::on_wall(library, &names.hold)?, Film::on_wall(library, &names.up)?, Film::on_wall(library, &names.down)?];
        Ok(Self { names, films })
    }
}

/// The lent clips, and the speeds over the body's scale (m/s) at which they go as filmed.
#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub struct HandOverHand {
    clips: ClimbClips,
    up_mps: f32,
    down_mps: f32,
}

/// How one creature climbs.
#[derive(Clone, Debug, PartialEq, engine_shelf::Keep)]
pub enum Climbs {
    HandOverHand(HandOverHand),
    OnAllFours,
    Upright,
}

impl BlowBook {
    /// Lends `model` the filmed climbing.
    pub(super) fn climb(&self, model: &mut AnimatedModel, rig: &LifeRig, stand: &str) -> EngineResult<HandOverHand> {
        let f = &self.climbs;
        for (name, (film, _)) in [&f.names.hold, &f.names.up, &f.names.down].into_iter().zip(&f.films) {
            let lift = film.lift_to(1.0);
            let clip = engine::anim_moves::lend(model, rig, name, stand, film.seconds(), |t| film.afloat(t, lift))?;
            model.clips.push(clip);
        }
        let mps = |k: usize| (f.films[k].1 * rig.leg_m()).max(0.1);
        Ok(HandOverHand { clips: f.names.clone(), up_mps: mps(1), down_mps: mps(2) })
    }
}

impl Climbs {
    /// The clips made for it.
    pub fn clips(&self) -> Vec<&String> {
        match self {
            Climbs::HandOverHand(h) => vec![&h.clips.hold, &h.clips.up, &h.clips.down],
            _ => vec![],
        }
    }

    /// Adds the states "hold", "climb_up" and "climb_down" on the flag
    /// "climb", for a body that has them.
    pub fn install<'a>(&self, mut g: AnimGraph, standing: impl IntoIterator<Item = &'a str>) -> AnimGraph {
        let Climbs::HandOverHand(h) = self else { return g };
        let on = |more: When| When::all([When::flag("climb", true), When::flag("dead", false), more]);
        g = g
            .state(AnimState::looped("hold", h.clips.hold.clone()))
            .state(AnimState::looped("climb_up", h.clips.up.clone()).match_speed("speed", h.up_mps))
            .state(AnimState::looped("climb_down", h.clips.down.clone()).match_speed("speed", h.down_mps));
        for (from, to, when) in [
            ("hold", "climb_up", When::above("rise", HOLDS_MPS)),
            ("hold", "climb_down", When::below("rise", -HOLDS_MPS)),
            ("climb_up", "hold", When::below("rise", HOLDS_MPS * 0.6)),
            ("climb_down", "hold", When::above("rise", -HOLDS_MPS * 0.6)),
        ] {
            g = g.transition(from, to, on(when)).blend(0.25);
        }
        for s in ["hold", "climb_up", "climb_down"] {
            g = g.transition(s, "idle", When::flag("climb", false)).blend(0.3);
        }
        for s in standing {
            g = g.transition(s, "hold", When::all([When::flag("climb", true), When::flag("dead", false)])).blend(0.25);
        }
        g
    }
}

/// How a body hangs on a ladder, from one frame to the next.
#[derive(Clone, Copy, Debug)]
pub struct OnRungs {
    /// On the rungs now, and up them (m/s, smoothed).
    on: bool,
    rise: f32,
    head_up: bool,
    lean: Heading,
    /// How much of the way off the rungs it keeps (0 to 1).
    off: f32,
    face: Vec3,
}

impl Default for OnRungs {
    fn default() -> Self {
        Self { on: false, rise: 0.0, head_up: true, lean: Heading::new(0.0), off: 0.0, face: Vec3::Z }
    }
}

impl OnRungs {
    /// The body's feet are at `feet` and rise at `mps`; `entries` are the ladders
    /// there are. Says where it looks (degrees) while it is on one.
    pub fn follow(&mut self, entries: &[TownEntry], feet: Vec3, mps: f32, how: &Climbs, dt: f32) -> Option<f32> {
        let e = pet_rungs(entries, feet.to_array());
        let all_fours = matches!(how, Climbs::OnAllFours);
        if let (Some(e), false) = (e, self.on) {
            // From the deck head first, from below head up.
            self.head_up = feet.y < e.at[1] - e.drop_m * 0.5;
            self.rise = 0.0;
        }
        self.on = e.is_some();
        self.rise += (if self.on { mps } else { 0.0 } - self.rise) * (1.0 - (-dt * SETTLES).exp());
        if self.rise.abs() > HOLDS_MPS {
            self.head_up = self.rise > 0.0;
        }
        // Level again just over the floor, before the nose is in it.
        let steep = e.map_or(0.0, |e| smoothstep(0.1, 0.9, feet.y - e.landing()[1]));
        let to = if !all_fours { 0.0 } else if self.head_up { -STEEP_DEG } else { STEEP_DEG };
        self.lean.turn(to * steep, dt);
        let off = if self.on && matches!(how, Climbs::HandOverHand(_)) { 1.0 } else { 0.0 };
        self.off += (off - self.off) * (1.0 - (-dt * SETTLES).exp());
        let e = e?;
        let [s, c] = solvane_base::flat::toward(e.yaw_deg);
        self.face = Vec3::new(s, 0.0, c);
        Some(if all_fours && !self.head_up { e.yaw_deg + 180.0 } else { e.yaw_deg })
    }

    pub fn on(self) -> bool {
        self.on
    }

    /// How fast its legs go (m/s).
    pub fn mps(self) -> f32 {
        self.rise.abs()
    }

    /// `place` of a body `tall` metres high, as it hangs there. In the water
    /// it lies at `swims_deg` ([`super::swims::Afloat::pitch_deg`]).
    pub fn hangs(self, place: Place, tall: f32, swims_deg: f32) -> Place {
        let mut p = place.with_pitch_deg(self.lean.deg() + swims_deg);
        p.position -= self.face * (self.off * ARM_PER_M * tall);
        p
    }

    /// Tells the graph of `entity` that it climbs. The speed is over the body's `scale`.
    pub fn show(self, world: &mut World, entity: EntityId, how: &Climbs, scale: f32) -> EngineResult<()> {
        if let Climbs::HandOverHand(_) = how {
            world.set_anim_flag(entity, "climb", self.on)?;
            world.set_anim_value(entity, "rise", self.rise / scale)?;
        }
        if self.on {
            moves::off_the_ground(world, entity)?;
        }
        Ok(())
    }
}
