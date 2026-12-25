//! How a player's body shows the abilities it uses: the clip baked for each
//! ability ([`PlayerRig::abilities`]) when its cast starts or, for an
//! instant, when it goes off; and for a bow's shot the whole draw: the arrow
//! drawn, the string held while the cast runs (`shot.hold`) and loosed when
//! the shot goes off (`shot.release`), or the hold put down when the cast is
//! stopped. One copy for the own body and for the other players' bodies.
//!
//! What is a shot follows from the ability and the weapon, never from its id
//! ([`crate::fx::is_shot`]).

use crate::bodies::{PlayerRig, UPPER};
use engine::prelude::*;
use solvane_rules::fight::FightEvent;
use std::collections::BTreeSet;

/// The draw of a bow, baked onto a rig whose weapon is a bow.
#[derive(Clone, Debug, Default)]
pub struct ShotClips {
    /// Triggers of the held draw and of the loosing.
    pub hold: String,
    pub release: String,
    /// How long drawing the arrow takes (the ability's own clip).
    pub draw_s: f32,
    /// The abilities that are shots for this rig.
    pub shots: BTreeSet<String>,
}

/// The ability a body is showing: its cast, and the next step of a draw.
#[derive(Clone, Debug, Default)]
pub struct AbilityPose {
    casting: Option<String>,
    hold_at: Option<f32>,
    release_at: Option<f32>,
    held: bool,
}

impl AbilityPose {
    /// The body's own fight events (`CastStarted`, `Used`, `CastStopped`).
    pub fn on_event(
        &mut self,
        world: &mut World,
        body: EntityId,
        rig: &PlayerRig,
        fe: &FightEvent,
        now: f32,
    ) -> EngineResult<()> {
        let shot = |id: &str| rig.shot.as_ref().filter(|s| s.shots.contains(id));
        match fe {
            FightEvent::CastStarted { ability, .. } => {
                if let Some(t) = rig.abilities.get(ability) {
                    world.anim_trigger(body, t)?;
                }
                self.hold_at = shot(ability).map(|s| now + s.draw_s);
                self.casting = Some(ability.clone());
            }
            FightEvent::Used { ability, .. } => {
                let cast = self.casting.take().as_deref() == Some(ability.as_str());
                match shot(ability) {
                    // A drawn shot is loosed now; an instant one is drawn first.
                    Some(s) if cast => {
                        world.anim_trigger(body, &s.release)?;
                        self.hold_at = None;
                        self.held = false;
                    }
                    Some(s) => {
                        self.trigger(world, body, rig, ability)?;
                        self.release_at = Some(now + s.draw_s);
                    }
                    None if !cast => self.trigger(world, body, rig, ability)?,
                    None => {}
                }
            }
            FightEvent::CastStopped { .. } | FightEvent::Interrupted { .. } => {
                self.casting = None;
                self.hold_at = None;
                if std::mem::take(&mut self.held) {
                    world.stop_layer(body, UPPER, 0.25)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Every frame: hold the drawn string, loose an instant shot.
    pub fn tick(
        &mut self,
        world: &mut World,
        body: EntityId,
        rig: &PlayerRig,
        now: f32,
    ) -> EngineResult<()> {
        let Some(s) = &rig.shot else {
            return Ok(());
        };
        if self.hold_at.is_some_and(|t| now >= t) {
            self.hold_at = None;
            self.held = true;
            world.anim_trigger(body, &s.hold)?;
        }
        if self.release_at.is_some_and(|t| now >= t) {
            self.release_at = None;
            world.anim_trigger(body, &s.release)?;
        }
        Ok(())
    }

    fn trigger(
        &self,
        world: &mut World,
        body: EntityId,
        rig: &PlayerRig,
        id: &str,
    ) -> EngineResult<()> {
        match rig.abilities.get(id) {
            Some(t) => world.anim_trigger(body, t),
            None => Ok(()),
        }
    }
}
