//! What a creature shows beyond walking and biting: the pose it holds while it
//! casts (a dragon drawing breath, a giant with the axe held high), the clip as
//! the cast goes off, and its flight while it covers ground on the wing (`wings.rs`:
//! it fights standing).
//! `creatures.json` names the clips (`casting`, `aloft`); a model without them
//! behaves as before.  Every trigger of a mob's blow goes through [`CreatureModels::blow`],
//! every blow that lands on a body through [`recoil`].
use super::*;
use crate::encounters::ModelLook;
use solvane_rules::fight::{Cause, Fight, FightEvent, UnitId};

/// How hard a tick of a lasting harm shakes a body (a full blow: 1).
const WINCE: f32 = 0.2;

/// What a unit does this frame, as its clips tell it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Doing {
    pub casting: bool,
    pub aloft: bool,
    /// It stands on its guard.
    pub fighting: bool,
    /// It swims, dead or alive.
    pub afloat: bool,
    /// It clings to the roof, or is on its way down from there.
    pub hung: bool,
}

impl Doing {
    pub fn hung(self, hung: bool) -> Self {
        Self { hung, ..self }
    }

    /// `aloft`: as [`super::wings::Wings::carry`] says.
    pub fn of(fight: &Fight, unit: UnitId, aloft: bool, afloat: bool) -> Self {
        let u = fight.unit(unit);
        Self {
            casting: u.alive() && u.casting(),
            aloft: u.alive() && aloft,
            fighting: u.alive() && u.engaged(),
            afloat,
            hung: false,
        }
    }
}

/// The trigger for a blow, if it shows one: a weapon swing never breaks the pose of a cast, and what was cast goes off as such.
fn blow_of(look: &ModelLook, doing: Doing, was_cast: bool) -> Option<&'static str> {
    match &look.casting {
        Some(_) if was_cast => Some("release"),
        Some(_) if doing.casting => None,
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
            .transition_any("aloft", When::all([When::flag("aloft", true), When::flag("dead", false)]))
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

/// How near the camera feet look for the ground, and how far off they stop (m).
const FEET_FROM_M: f32 = 35.0;
const FEET_TO_M: f32 = 45.0;

/// Lets the feet of a body go that found the ground: it swims.
pub(crate) fn off_the_ground(world: &mut World, entity: EntityId) -> EngineResult<()> {
    match world.has_footing(entity) {
        true => world.set_footing(entity, None),
        false => Ok(()),
    }
}

/// [`CreatureModels::stand_on_ground`] for any other body, at `at`.
pub(crate) fn stand_on_ground(world: &mut World, entity: EntityId, at: Vec3, rig: &Arc<LifeRig>) -> EngineResult<()> {
    let on = world.has_footing(entity);
    let near = crate::fx::viewer_m(world, at) < if on { FEET_TO_M } else { FEET_FROM_M };
    if near == on {
        return Ok(());
    }
    world.set_footing(entity, near.then(|| rig.clone()))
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
        if doing.hung {
            return off_the_ground(world, entity);
        }
        self.show_afloat(world, entity, model, doing.afloat)
    }

    /// Whether it swims, or has the ground under its feet.
    pub fn show_afloat(&self, world: &mut World, entity: EntityId, model: &str, afloat: bool) -> EngineResult<()> {
        world.set_anim_flag(entity, "swim", afloat)?;
        if afloat {
            return off_the_ground(world, entity);
        }
        self.stand_on_ground(world, entity, model)
    }

    /// Near the player a body stands, and lies when it is dead, on the ground
    /// as it is. Farther off nobody sees that its feet take the land for level.
    pub fn stand_on_ground(&self, world: &mut World, entity: EntityId, model: &str) -> EngineResult<()> {
        let at = world.world_transform(entity)?.w_axis.truncate();
        stand_on_ground(world, entity, at, &self.models[model].rig)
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
        match blow_of(&self.looks.models[model], Doing::of(fight, unit, false, false), was_cast) {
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
    let FightEvent::Hit { user, target, amount, crit, blocked, cause, .. } = event else {
        return Ok(());
    };
    let Some(body) = bodies.get(*target).filter(|_| *amount > 0.0) else {
        return Ok(());
    };
    // A body of water, fire or air has no bones to throw (`ElementBody`).
    if world.anim_state(body.entity).is_none() {
        return Ok(());
    }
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
        let mage = look(r#", "casting": {"hold": "Breath", "release": "Breathe"}"#);
        let (still, casting) = (Doing::default(), Doing { casting: true, ..Doing::default() });
        // Without the clips everything stays the one attack.
        assert_eq!(blow_of(&plain, casting, true), Some("attack"));
        assert_eq!(blow_of(&mage, still, false), Some("attack"));
        assert_eq!(blow_of(&mage, still, true), Some("release"));
        assert_eq!(blow_of(&mage, casting, false), None, "a swing breaks no cast");
    }

    #[test]
    fn a_blow_on_a_body_without_bones_goes_through() {
        use solvane_rules::Side;
        let rules = solvane_rules::test_rules();
        let mut fight = Fight::new(&rules, 1, 0.05);
        let pet = fight.add_unit(rules.pet_sheet("water_elemental", 10).unwrap(), Side::Players, 0.0);
        fight.enable_events();
        fight.harm(pet, 5.0, Cause::Swing);
        let mut world = World::new();
        let entity = world.spawn_pivot(Place::new(0.0, 0.0, 0.0));
        let mut bodies = crate::fx::Bodies::default();
        bodies.units.insert(pet, crate::fx::Body { entity, alive: true, height_m: 1.8 });
        let hits: Vec<_> = fight.take_events().into_iter().filter(|e| matches!(e, FightEvent::Hit { .. })).collect();
        assert_eq!(hits.len(), 1);
        recoil(&mut world, &bodies, &fight, &hits[0]).unwrap();
    }
}
