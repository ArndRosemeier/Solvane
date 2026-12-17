//! One entry for player abilities. A specialised intent supplies choices.
//! Combat, costs, conditions, timing and augments belong to Fight.
//! Host world effects commit on Used, never at input time.

use super::{Event, Host, Refused};
use crate::intent::PlayerId;
use solvane_rules::data::TargetKind;

/// Extra choices for an ability. The wire intents supply these, never a
/// separate implementation of the ability.
#[derive(Default)]
pub(super) struct Aim {
    pub node: Option<String>,
    pub people: Option<String>,
}

impl Host {
    /// The only player entry to Fight::use_ability, including guest intents.
    /// Spell, stance, song, melee skill and utility follow the same path.
    pub(super) fn use_player_ability(&mut self, who: PlayerId, id: String, aim: Aim) {
        if let Err(why) = self.try_use_ability(who, id, aim) {
            self.emit(Event::Refused { who, why });
        }
        self.drain_fight();
    }

    fn try_use_ability(&mut self, who: PlayerId, id: String, aim: Aim) -> Result<(), Refused> {
        let unit = self.players[&who].unit;
        let caster = self.fight.unit(unit);
        let target = caster.target();
        let ab = caster.ability(&id).ok_or(Refused::UnknownAbility)?;
        let fx = &ab.effects;
        if (aim.people.is_some() && !fx.illusion) || (aim.node.is_some() && fx.portal.is_none()) {
            return Err(Refused::UnknownAbility);
        }
        self.world_spell_check(who, fx)?;
        if fx.illusion {
            let people = aim.people.as_ref().ok_or(Refused::ChooseLook)?;
            if !self.rules.races.contains_key(people) {
                return Err(Refused::UnknownPeople);
            }
        }
        if let Some(portal) = &fx.portal {
            self.check_portal(
                who,
                portal.network,
                aim.node.as_deref().ok_or(Refused::ChoosePlace)?,
            )?;
        }
        let fallen = fx
            .resurrect
            .as_ref()
            .map(|r| self.fallen_near(who, r.range).ok_or(Refused::NoFallen))
            .transpose()?;
        if ab.target == TargetKind::Enemy
            && target.is_some_and(|t| self.fight.unit(t).side() == solvane_rules::Side::Players)
        {
            return Err(Refused::NotAFoe);
        }
        let hostile = ab.target == TargetKind::Enemy;
        self.fight
            .use_ability(unit, &id, target)
            .map_err(|r| Refused::from_fight(&r))?;

        // Even instant casts queue Used. Save the choices only on success,
        // before draining events, so a refused retry cannot retarget a cast.
        let p = self.players.get_mut(&who).unwrap();
        if hostile {
            p.ride.mounted = false;
        }
        if let Some(fallen) = fallen {
            p.raising = Some((id.clone(), fallen));
        }
        if let Some(node) = aim.node {
            p.portal = Some(super::portal::PortalAim { ability: id, node });
        }
        if let Some(people) = aim.people {
            self.illusion_aims.insert(who, people);
        }
        Ok(())
    }
}
