//! What a creature shows beyond walking and biting: the pose it holds while it
//! casts (a dragon drawing breath, a giant with the axe held high), the clip as
//! the cast goes off, and its flight while a status keeps it off the ground.
//! `creatures.json` names the clips (`casting`, `aloft`); a model without them
//! behaves as before.  Every trigger of a mob's blow goes through [`CreatureModels::blow`],
//! every blow that lands on a body through [`recoil`].
use super::*;
use crate::encounters::ModelLook;
use solvane_rules::fight::{Cause, Fight, FightEvent, UnitId};

/// The tag of a status that keeps its bearer in the air.
const AIRBORNE: &str = "airborne";
/// How hard a tick of a lasting harm shakes a body (a full blow: 1).
const WINCE: f32 = 0.2;

/// What a unit does this frame, as its clips tell it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Doing {
    pub casting: bool,
    pub aloft: bool,
    /// It stands on its guard.
    pub fighting: bool,
}

impl Doing {
    pub fn of(fight: &Fight, unit: UnitId) -> Self {
        let u = fight.unit(unit);
        Self {
            casting: u.alive() && u.casting(),
            aloft: u.alive() && fight.has_tag(unit, AIRBORNE),
            fighting: u.alive() && u.engaged(),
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
    let on_guard = |over: When| When::all([over, When::flag("fighting", true)]);
    let grounded = |mut all: Vec<When>| {
        if look.aloft.is_some() {
            all.push(When::flag("aloft", false));
        }
        When::all(all)
    };
    if let Some(fly) = &look.aloft {
        g = g
            .state(AnimState::looped("aloft", fly.clone()))
            .transition_any(
                "aloft",
                When::all([When::flag("aloft", true), When::flag("dead", false)]),
            )
            .blend(0.7)
            .transition("aloft", "guard", on_guard(When::flag("aloft", false)))
            .blend(0.8)
            .transition("aloft", "idle", When::flag("aloft", false))
            .blend(0.8);
    }
    if let Some(c) = &look.casting {
        g = g
            .state(AnimState::looped("cast", c.hold.clone()))
            .state(AnimState::once("release", c.release.clone()).then("idle"))
            .transition_any("release", When::trigger("release"))
            .blend(0.08)
            .transition("release", "guard", on_guard(When::Finished))
            .blend(0.3)
            .transition_any(
                "cast",
                grounded(vec![
                    When::flag("casting", true),
                    When::flag("dead", false),
                    When::below("speed", STAND_MPS),
                ]),
            )
            .blend(0.5)
            .transition("cast", "guard", on_guard(When::flag("casting", false)))
            .blend(0.4)
            .transition("cast", "idle", When::flag("casting", false))
            .blend(0.4);
    }
    g
}

impl CreatureModels {
    /// Tells a creature's graph whether it fights, casts or flies.
    pub fn show_doing(
        &self,
        world: &mut World,
        entity: EntityId,
        model: &str,
        doing: Doing,
    ) -> EngineResult<()> {
        let look = &self.looks.models[model];
        world.set_anim_flag(entity, "fighting", doing.fighting)?;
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

/// Throws a body the way a blow that lands on it goes: from whoever dealt it,
/// harder the more of its health the blow takes.  What wears it down from
/// inside (a poison, a burn) makes it wince.  The blow that kills it decides
/// which way it falls ([`AnimState::struck`]).  People take no notice, they have
/// filmed flinches.
pub fn recoil(
    world: &mut World,
    bodies: &crate::fx::Bodies,
    fight: &Fight,
    event: &FightEvent,
) -> EngineResult<()> {
    let FightEvent::Hit {
        user,
        target,
        amount,
        crit,
        blocked,
        cause,
        ..
    } = event
    else {
        return Ok(());
    };
    let Some(body) = bodies.get(*target).filter(|_| *amount > 0.0) else {
        return Ok(());
    };
    let feet = |world: &World, id| world.world_transform(id).map(|m| m.w_axis.truncate());
    let at = feet(world, body.entity)?;
    let from = match bodies.get(*user).filter(|_| user != target) {
        Some(b) => feet(world, b.entity)?,
        None => at,
    };
    let share = amount / fight.max_hp(*target).max(1.0);
    let hard = match cause {
        Cause::Status(_) => WINCE,
        _ => (0.35 + 4.0 * share + if *crit { 0.3 } else { 0.0 }).min(1.2),
    };
    // Harm from nowhere in particular presses it down.
    let toward = ((at - from) * Vec3::new(1.0, 0.0, 1.0)).normalize_or(Vec3::NEG_Y);
    let chest = at + Vec3::Y * body.height_m * 0.7;
    world.strike(
        body.entity,
        chest - toward * 0.2 * body.height_m,
        toward,
        if *blocked { hard * 0.5 } else { hard },
    )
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
        let (still, casting) = (
            Doing::default(),
            Doing {
                casting: true,
                ..Doing::default()
            },
        );
        let aloft = Doing {
            casting: true,
            aloft: true,
            fighting: true,
        };
        // Without the clips everything stays the one attack.
        assert_eq!(blow_of(&plain, casting, true), Some("attack"));
        assert_eq!(blow_of(&plain, aloft, false), Some("attack"));
        assert_eq!(blow_of(&mage, still, false), Some("attack"));
        assert_eq!(blow_of(&mage, still, true), Some("release"));
        assert_eq!(
            blow_of(&mage, casting, false),
            None,
            "a swing breaks no cast"
        );
        assert_eq!(
            blow_of(&mage, aloft, true),
            None,
            "in the air it keeps flying"
        );
    }
}
