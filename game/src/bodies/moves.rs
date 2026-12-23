//! What a creature shows beyond walking and biting: the pose it holds while it
//! casts (a dragon drawing breath, a giant with the axe held high), the clip as
//! the cast goes off, and its flight while a status keeps it off the ground.
//! `creatures.json` names the clips (`casting`, `aloft`); a model without them
//! behaves as before.  Every trigger of a mob's blow goes through [`CreatureModels::blow`].
use super::*;
use crate::encounters::ModelLook;
use solvane_rules::fight::{Fight, FightEvent, UnitId};

/// The tag of a status that keeps its bearer in the air.
const AIRBORNE: &str = "airborne";

/// What a unit does this frame, as its clips tell it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Doing {
    pub casting: bool,
    pub aloft: bool,
}

impl Doing {
    pub fn of(fight: &Fight, unit: UnitId) -> Self {
        let u = fight.unit(unit);
        Self {
            casting: u.alive() && u.casting(),
            aloft: u.alive() && fight.has_tag(unit, AIRBORNE),
        }
    }
}

/// The trigger for a blow, if it shows one: in the air it keeps flying, a weapon
/// swing never breaks the pose of a cast, and what was cast goes off as such.
fn blow_of(look: &ModelLook, doing: Doing, was_cast: bool) -> Option<&'static str> {
    match (&look.aloft, &look.casting) {
        (Some(_), _) if doing.aloft => None,
        (_, Some(_)) if was_cast => Some("release"),
        (_, Some(_)) if doing.casting => None,
        _ => Some("attack"),
    }
}

/// Adds the states its look has clips for.
pub(super) fn install(look: &ModelLook, mut g: AnimGraph) -> AnimGraph {
    let grounded = |mut all: Vec<When>| {
        if look.aloft.is_some() {
            all.push(When::flag("aloft", false));
        }
        When::all(all)
    };
    if let Some(fly) = &look.aloft {
        g = g
            .state(AnimState::looped("aloft", fly.clone()))
            .transition_any("aloft", When::all([When::flag("aloft", true), When::flag("dead", false)]))
            .blend(0.7)
            .transition("aloft", "idle", When::flag("aloft", false))
            .blend(0.8);
    }
    if let Some(c) = &look.casting {
        g = g
            .state(AnimState::looped("cast", c.hold.clone()))
            .state(AnimState::once("release", c.release.clone()).then("idle"))
            .transition_any("release", When::trigger("release"))
            .blend(0.08)
            .transition_any(
                "cast",
                grounded(vec![
                    When::flag("casting", true),
                    When::flag("dead", false),
                    When::below("speed", STAND_MPS),
                ]),
            )
            .blend(0.5)
            .transition("cast", "idle", When::flag("casting", false))
            .blend(0.4);
    }
    g
}

impl CreatureModels {
    /// Tells a creature's graph whether it casts or flies.
    pub fn show_doing(
        &self,
        world: &mut World,
        entity: EntityId,
        model: &str,
        doing: Doing,
    ) -> EngineResult<()> {
        let look = &self.looks.models[model];
        if look.casting.is_some() {
            world.set_anim_flag(entity, "casting", doing.casting)?;
        }
        if look.aloft.is_some() {
            world.set_anim_flag(entity, "aloft", doing.aloft)?;
        }
        Ok(())
    }

    /// A mob swings or an ability of it goes off (`event`).
    pub fn blow(
        &self,
        world: &mut World,
        entity: EntityId,
        model: &str,
        fight: &Fight,
        unit: UnitId,
        event: &FightEvent,
    ) -> EngineResult<()> {
        let used = match event {
            FightEvent::Used { ability, .. } => fight.unit(unit).ability(ability),
            _ => None,
        };
        let was_cast = used.is_some_and(|a| a.cast > 0.0);
        match blow_of(&self.looks.models[model], Doing::of(fight, unit), was_cast) {
            Some(trigger) => world.anim_trigger(entity, trigger),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(extra: &str) -> ModelLook {
        serde_json::from_str(&format!(r#"{{"walk_mps": 1, "run_mps": 4{extra}}}"#)).unwrap()
    }

    #[test]
    fn a_cast_holds_its_pose_and_goes_off_as_a_cast() {
        let plain = look("");
        let mage = look(r#", "casting": {"hold": "Breath", "release": "Breathe"}, "aloft": "Fly""#);
        let (still, casting) = (Doing::default(), Doing { casting: true, aloft: false });
        let aloft = Doing { casting: true, aloft: true };
        // Without the clips everything stays the one attack.
        assert_eq!(blow_of(&plain, casting, true), Some("attack"));
        assert_eq!(blow_of(&plain, aloft, false), Some("attack"));
        assert_eq!(blow_of(&mage, still, false), Some("attack"));
        assert_eq!(blow_of(&mage, still, true), Some("release"));
        assert_eq!(blow_of(&mage, casting, false), None, "a swing breaks no cast");
        assert_eq!(blow_of(&mage, aloft, true), None, "in the air it keeps flying");
    }
}
