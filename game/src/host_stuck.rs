//! Stuck (the Esc menu): a player who cannot get on is put down where every
//! journey begins, the market of Cinderwick ([`Host::set_haven`]). It asks
//! nothing of the body: no step, no firm ground, no doorway to walk into. So
//! it works for one who hangs in the air, in a wall or upside down (Arnd,
//! 2026-12-30: "completely stuck, cant move an inch"). A guest asks the host,
//! like everything else.

use super::{Event, Host, Refused};
use crate::intent::PlayerId;

impl Host {
    /// Where a stuck player is put down: feet and facing
    /// ([`crate::gate::Land::haven`]). Until it is known nobody can be.
    pub fn set_haven(&mut self, feet: [f32; 3], yaw_deg: f32) {
        self.haven = Some((feet, yaw_deg));
    }

    /// Why `who` cannot be freed now. Not out of a fight: that would be a way
    /// to run from every one, and whoever loses it wakes at home anyway.
    pub fn may_unstick(&self, who: PlayerId) -> Result<(), Refused> {
        let p = self.player(who).ok_or(Refused::UnknownPlayer)?;
        let unit = self.fight.unit(p.unit);
        if p.dead_since.is_some() || !unit.alive() {
            return Err(Refused::Dead);
        }
        if unit.engaged() {
            return Err(Refused::Fighting);
        }
        Ok(())
    }

    /// Puts `who`, their pet and the companions beside them down at the haven.
    pub(super) fn unstick(&mut self, who: PlayerId) {
        let to = self.may_unstick(who).and_then(|()| self.haven.ok_or(Refused::NotReady));
        let (feet, yaw_deg) = match to {
            Ok(to) => to,
            Err(why) => return self.emit(Event::Refused { who, why }),
        };
        let from = self.players[&who].feet;
        self.fight.stop_cast(self.players[&who].unit);
        self.emit(Event::Unstuck { who });
        self.send_party(self.party_near(who, from), feet, yaw_deg);
        self.drain_fight();
    }
}

#[cfg(test)]
mod tests {
    use crate::host::{Event, Host, Kit, Motion, OpenGround, Publisher, Refused};
    use crate::intent::{Intent, PlayerId};
    use solvane_rules::test_rules as rules;

    const HAVEN: [f32; 3] = [900.0, 12.0, -300.0];
    const HANGS: [f32; 3] = [4.0, 60.0, 7.0];

    fn host() -> (Host, PlayerId, PlayerId) {
        let mut h = Host::new(rules(), OpenGround, "Palace", vec![]);
        let me = h.join_as("Ava", Kit::new("magician", "human", 10), HANGS, 0.0).unwrap();
        let friend = h.join_as("Bo", Kit::new("warrior", "human", 10), HANGS, 0.0).unwrap();
        // In the air, and not falling.
        for who in [me, friend] {
            h.report_motion(who, Motion { feet: HANGS, grounded: false, ..Motion::default() });
        }
        h.take_events();
        (h, me, friend)
    }

    fn refused(h: &mut Host) -> Option<Refused> {
        h.take_events().iter().find_map(|e| match e.event {
            Event::Refused { why, .. } => Some(why),
            _ => None,
        })
    }

    #[test]
    fn one_who_hangs_in_the_air_is_put_down_at_the_haven_and_nobody_else() {
        let (mut h, me, friend) = host();
        h.apply_intent(me, Intent::Unstick);
        assert_eq!(refused(&mut h), Some(Refused::NotReady), "no haven yet");
        h.set_haven(HAVEN, 90.0);
        h.apply_intent(me, Intent::Unstick);
        assert_eq!(h.player(me).unwrap().feet, HAVEN);
        assert_eq!(h.player(friend).unwrap().feet, HANGS);
        let order = h.move_order(me).unwrap();
        assert_eq!((order.teleport, order.yaw_deg), (Some(HAVEN), 90.0));
        assert!(h.move_order(friend).unwrap().teleport.is_none());
    }

    /// Arnd plays with friends: the guest's own copy moves the guest's body.
    #[test]
    fn a_stuck_guest_is_moved_on_their_own_screen_too() {
        let (mut h, me, friend) = host();
        h.set_haven(HAVEN, 0.0);
        let mut publisher = Publisher::new();
        let snap = publisher.snapshot(&h, 0.0);
        let mut guest = Host::from_snapshot(rules(), OpenGround, "Palace", vec![], None, &snap, friend).unwrap();
        guest.move_order(friend);
        assert_eq!(guest.may_unstick(friend), Ok(()), "the button is there for a guest");
        h.apply_intent(friend, Intent::Unstick);
        let events = h.take_events();
        guest.apply_tick(&publisher.tick(&h, &events, 0.0), friend).unwrap();
        assert_eq!(guest.move_order(friend).unwrap().teleport, Some(HAVEN));
        assert!(guest.take_events().iter().any(|e| e.event == Event::Unstuck { who: friend }));
        assert_eq!(h.player(me).unwrap().feet, HANGS);
    }

    #[test]
    fn it_is_no_way_out_of_a_fight_or_of_death() {
        let (mut h, me, _) = host();
        h.set_haven(HAVEN, 0.0);
        let unit = h.player(me).unwrap().unit;
        let foe = h.spawn_mob("redjaw_scout", 9, [4.0, 60.0, 9.0], 0.0, 0, 0).unwrap();
        h.fight_mut_for_test().harm_from(Some(foe), unit, 1.0, solvane_rules::fight::Cause::Swing);
        assert!(h.fight().unit(unit).engaged());
        h.apply_intent(me, Intent::Unstick);
        assert_eq!(refused(&mut h), Some(Refused::Fighting));
        h.fight_mut_for_test().harm_from(Some(foe), unit, 1e6, solvane_rules::fight::Cause::Swing);
        h.tick();
        h.apply_intent(me, Intent::Unstick);
        assert_eq!(refused(&mut h), Some(Refused::Dead));
        assert_ne!(h.player(me).unwrap().feet, HAVEN);
    }
}
