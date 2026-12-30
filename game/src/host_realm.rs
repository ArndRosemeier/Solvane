//! The rings of ice between Solvane and the realms beyond the Veil. From
//! this side a ring opens for whoever carries the Loom-Key, and for a while
//! anyone of the party may walk through; from the far side it opens to every
//! hand. Where a ring's two ends stand is the realm's own data
//! (`solvane_areas::dungeon::Realm`).
use super::*;
use crate::host::mechanisms::Mechanism;
use solvane_areas::dungeon::Warren;

/// How long a ring stays open, seconds: time for friends to follow.
const OPEN_S: f32 = 60.;
/// The opening inside the ring, metres.
const OPENING_M: [f32; 2] = [8.4, 9.4];
/// One turns the key this far before the opening, at the height of a hand.
const REACH_M: [f32; 2] = [2.2, 1.1];

/// One realm's ring.
#[derive(Clone, Debug, PartialEq)]
pub struct Ring {
    /// The realm's dungeon.
    pub id: String,
    pub outside: DoorEnd,
    pub within: DoorEnd,
}

impl Ring {
    pub fn of(w: &Warren) -> Option<Self> {
        let r = w.realm()?;
        let end = |e: &solvane_areas::dungeon::RingEnd| DoorEnd { at: e.at, yaw_deg: e.yaw_deg };
        Some(Self { id: w.id().to_owned(), outside: end(&r.gate), within: end(&r.back) })
    }

    /// The fixtures that open it: with the key outside, freely within.
    fn fixtures(&self) -> [(String, DoorEnd, bool); 2] {
        [
            (format!("realm/{}/gate", self.id), self.outside, true),
            (format!("realm/{}/back", self.id), self.within, false),
        ]
    }

    /// The `to` of its doorway: a journey of its own in `portals.json`.
    fn to(&self) -> String {
        format!("realm:{}", self.id)
    }
}

impl Host {
    pub fn install_rings(&mut self, rings: &[Ring]) -> Result<(), String> {
        self.portals.rings = rings.to_vec();
        for (id, end, keyed) in rings.iter().flat_map(Ring::fixtures) {
            let [sin, cos] = flat::toward(end.yaw_deg);
            let [x, y, z] = end.at;
            let at = [x + sin * REACH_M[0], y + REACH_M[1], z + cos * REACH_M[0]];
            self.install_mechanism(Mechanism::ring(&id, at, keyed))?;
        }
        Ok(())
    }

    fn ring_of(&self, fixture: &str) -> Option<&Ring> {
        self.portals.rings.iter().find(|r| r.fixtures().iter().any(|f| f.0 == fixture))
    }

    /// Whether the ring that `fixture` opens stands open now.
    pub(in crate::host) fn ring_open(&self, fixture: &str) -> bool {
        self.ring_of(fixture).is_some_and(|r| {
            let to = r.to();
            self.portals.live.iter().any(|d| d.to.as_ref() == Some(&to))
        })
    }

    /// Opens the ring; the caller has checked reach, and the key outside.
    pub(in crate::host) fn open_ring(&mut self, who: PlayerId, fixture: &str) {
        let Some(ring) = self.ring_of(fixture).cloned() else { return };
        let (near, far) = match fixture.ends_with("/gate") {
            true => (ring.outside, ring.within),
            false => (ring.within, ring.outside),
        };
        self.register_door(Doorway {
            id: 0,
            near_up: upward(),
            look: DoorLook::Ley,
            near,
            far,
            by: Some(who),
            to: Some(ring.to()),
            until: Some(self.time_s() + OPEN_S),
            size: Some(OPENING_M),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{Kit, OpenGround, Refused};
    use super::*;
    use crate::intent::Intent;
    use solvane_rules::quests::Keepsake;

    const GATE: &str = "realm/flame/gate";
    const BACK: &str = "realm/flame/back";

    fn before_the_ring() -> (Host, PlayerId) {
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Downs", vec![]);
        let end = |x: f32, yaw_deg| DoorEnd { at: [x, 0., 0.], yaw_deg };
        h.install_rings(&[Ring { id: "flame".into(), outside: end(0., 0.), within: end(900., 180.) }]).unwrap();
        let me = h.join_as("Ava", Kit::new("ranger", "elf", 60), [0., 0., 3.], 0.).unwrap();
        h.take_events();
        (h, me)
    }

    #[test]
    fn the_ring_opens_for_the_key_alone_and_shuts_by_itself() {
        let (mut h, me) = before_the_ring();
        assert_eq!(h.mechanism_hint(me), Some(crate::host::mechanisms::RING_SHUT));
        h.apply_intent(me, Intent::Interact(GATE.into()));
        let refused = |h: &mut Host| {
            h.take_events().into_iter().any(|e| matches!(e.event, Event::Refused { why: Refused::NeedsKey, .. }))
        };
        assert!(refused(&mut h) && h.doorways().is_empty());
        h.give_keepsake(me, Keepsake::LoomKey);
        h.apply_intent(me, Intent::Interact(GATE.into()));
        let door = h.doorways()[0].clone();
        assert_eq!((door.near.at[0], door.far.at[0], door.size), (0., 900., Some(OPENING_M)));
        // One door at a time, whoever asks from whichever side.
        h.apply_intent(me, Intent::Interact(GATE.into()));
        assert_eq!(h.doorways().len(), 1);
        h.portal_tick(h.time_s() + OPEN_S + 1.);
        assert!(h.doorways().is_empty());
    }

    #[test]
    fn from_within_it_opens_to_a_friend_without_the_key() {
        let (mut h, me) = before_the_ring();
        h.put_player(me, [900., 0., -3.], 0.);
        h.apply_intent(me, Intent::Interact(BACK.into()));
        assert_eq!(h.doorways()[0].far.at[0], 0.);
    }
}
