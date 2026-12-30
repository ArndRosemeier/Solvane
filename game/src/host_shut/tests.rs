use super::*;
use crate::host::{Intent, Kit, Mechanism, OpenGround, PlayerId, TICK_HZ};
use solvane_areas::dungeon::{DoorLook, DoorOpens, DoorSpec};
use solvane_rules::fight::PetCommand;

const DOOR: &str = "door";

/// A door 2.8 m wide at z = 0 in a passage of 8 m by 6 m. In a cave no map knows a way, and in
/// this scene no body of Engine's stops anybody: only the host knows of the door.
struct Scene {
    h: Host,
    who: PlayerId,
    me: UnitId,
}

impl Scene {
    fn new(gate: Mechanism, feet: Pos) -> Self {
        let mut h = Host::new(solvane_rules::test_rules(), OpenGround, "Barrow", vec![]);
        h.install_mechanism(gate.across(Some([8.0, 6.0]))).unwrap();
        let who = h.join_as("Ava", Kit::new("magician", "human", 10), feet, 180.0).unwrap();
        let me = h.player(who).unwrap().unit;
        h.fight.set_unhurt(me, true);
        Self { h, who, me }
    }

    fn sleeper(&mut self, at: Pos) -> UnitId {
        let mob = self.h.spawn_mob("redjaw_scout", 9, at, 0.0, usize::MAX, 0).unwrap();
        self.h.mobs.get_mut(&mob).unwrap().underground = true;
        mob
    }

    fn pet(&mut self) -> UnitId {
        let pet = self.h.fight.restore_pet(self.me, "earth_elemental").unwrap();
        let beside = self.h.pet_side(self.h.player(self.who).unwrap());
        self.h.fight.set_pos(pet, beside);
        pet
    }

    fn feet(&self, unit: UnitId) -> Pos {
        self.h.mobs.get(&unit).map_or_else(|| self.h.fight.unit(unit).pos(), |m| m.feet)
    }

    /// As the game server moves them: by their orders alone. Says each second who is where.
    fn run(&mut self, s: f32, mut each: impl FnMut(&Self)) {
        let dt = 1.0 / TICK_HZ;
        for _ in 0..(s * TICK_HZ) as u32 {
            self.h.tick();
            for unit in self.h.mobs.awake().iter().copied().collect::<Vec<_>>() {
                let o = self.h.mob_order(unit, dt).unwrap();
                let [x, y, z] = self.feet(unit);
                let to = o.teleport.unwrap_or([x + o.velocity[0] * dt, y, z + o.velocity[2] * dt]);
                self.h.report_mob(unit, to, false);
            }
            each(self);
        }
    }

    fn opens(&mut self) {
        self.h.restore_fixtures(&[DOOR.to_owned()]);
    }
}

fn wicker(blows: u8) -> Mechanism {
    let spec = DoorSpec {
        opens: DoorOpens::Hand { from: None, blows },
        open: "Cut".into(),
        shut: String::new(),
        says: "It swings in".into(),
        look: DoorLook::Withies,
        rouses: None,
        close: String::new(),
        bar: None,
    };
    Mechanism::door(DOOR, [0.0; 3], 0.0, [2.8, 3.2], &spec, false)
}

fn bars() -> Mechanism {
    Mechanism::barred(DOOR, [0.0; 3], 0.0, 2.8, 3.2, [0.0, 0.0, 1.0])
}

/// Arnd (2026-12-29, Barrow-Hill): mobs from behind a shut gate reached him. In the middle of the
/// leaf, and beside it where the wall is.
#[test]
fn a_mob_stops_at_a_shut_door_and_at_the_wall_beside_it() {
    for x in [0.0, 2.6] {
        let mut s = Scene::new(wicker(1), [x, 0.0, 5.0]);
        let mob = s.sleeper([x, 0.0, -6.0]);
        s.h.fight.aggro(mob, s.me);
        s.run(6.0, |s| {
            assert!(s.feet(mob)[2] < 0.0, "through it at {:?}", s.feet(mob));
            assert!(s.h.fight.unit(mob).pos()[2] < 0.0, "it fights from the far side");
        });
        s.opens();
        s.h.fight.aggro(mob, s.me);
        s.run(4.0, |_| ());
        assert!(s.feet(mob)[2] > 0.3, "the door is open, but it stays at {:?}", s.feet(mob));
    }
}

/// The gate of Barrow-Hill sent the sleepers at whoever cut its first knot.
#[test]
fn the_first_cuts_wake_nobody() {
    let mut s = Scene::new(wicker(3), [0.0, 0.0, 1.4]);
    let mob = s.sleeper([0.0, 0.0, -4.0]);
    for _ in 0..2 {
        s.h.apply_intent(s.who, Intent::Interact(DOOR.into()));
        s.run(0.5, |s| assert!(!s.h.fight.unit(mob).engaged()));
    }
    assert!(!s.h.mechanism_open(DOOR));
}

#[test]
fn a_mob_behind_a_shut_door_gives_up_and_goes_home() {
    let mut s = Scene::new(wicker(1), [0.0, 0.0, 3.0]);
    let mob = s.sleeper([0.0, 0.0, -6.0]);
    s.h.fight.aggro(mob, s.me);
    s.run(30.0, |_| ());
    assert!(!s.h.fight.unit(mob).engaged());
    assert!(flat::dist(s.feet(mob), [0.0, 0.0, -6.0]) < 1.1, "at {:?}", s.feet(mob));
}

/// Bars let the eyes through, a door does not. Nobody comes out for either.
#[test]
fn nobody_notices_through_a_shut_gate() {
    for gate in [wicker(1), bars()] {
        let mut s = Scene::new(gate, [0.0, 0.0, 2.0]);
        let mob = s.sleeper([0.0, 0.0, -2.5]);
        s.run(1.0, |s| assert!(!s.h.fight.unit(mob).engaged()));
        s.opens();
        s.run(1.0, |_| ());
        assert!(s.h.fight.unit(mob).engaged(), "with the gate open it sees who stands there");
    }
}

/// Arnd's pet "had no problem going through".
#[test]
fn a_pet_sent_at_a_foe_behind_bars_comes_back_and_goes_once_they_are_open() {
    let mut s = Scene::new(bars(), [0.0, 0.0, 6.0]);
    let pet = s.pet();
    let mob = s.sleeper([0.0, 0.0, -9.0]);
    s.h.fight.set_unhurt(mob, true);
    // It cannot come to the bars itself.
    let stays = |s: &mut Scene| s.h.report_mob(mob, [0.0, 0.0, -9.0], true);
    let send = |s: &mut Scene| {
        s.h.apply_intent(s.who, Intent::Target(Some(mob as u32)));
        s.h.apply_intent(s.who, Intent::Pet(PetCommand::Attack));
        assert_eq!(s.h.fight.unit(pet).target(), Some(mob));
    };
    send(&mut s);
    let mut nearest = f32::MAX;
    for _ in 0..200 {
        s.h.tick();
        stays(&mut s);
        let z = s.feet(pet)[2];
        assert!(z > 0.0, "through the bars at {:?}", s.feet(pet));
        nearest = nearest.min(z);
    }
    assert!(nearest < 1.0, "it went up to the bars, not only to {nearest}");
    assert!(flat::dist(s.feet(pet), [0.0, 0.0, 6.0]) < 2.5, "it is back beside its owner, not at {:?}", s.feet(pet));
    s.opens();
    send(&mut s);
    for _ in 0..120 {
        s.h.tick();
        stays(&mut s);
    }
    assert!(s.feet(pet)[2] < -6.0, "the way is open, but it is at {:?}", s.feet(pet));
}

/// The place beside its owner can be on the far side of the door they stand at.
#[test]
fn a_pet_waits_on_its_owners_side() {
    for yaw in [0.0, 90.0, 180.0, 270.0] {
        let mut s = Scene::new(wicker(1), [0.0, 0.0, 0.6]);
        s.h.put_player(s.who, [0.0, 0.0, 0.6], yaw);
        let pet = s.pet();
        s.run(1.0, |s| assert!(s.feet(pet)[2] > 0.0, "beyond the door at {:?}", s.feet(pet)));
    }
}

#[test]
fn a_rail_stops_feet_and_not_eyes() {
    let mut s = Scene::new(wicker(1), [0.0, 0.0, 40.0]);
    s.h.install_mechanism(Mechanism::grate("rail", [0.0, 0.0, 20.0], 0.0, 6.0, 1.1)).unwrap();
    let (a, b) = ([0.0, 0.0, 19.8], [0.0, 0.0, 20.1]);
    assert!(s.h.into_gate(a, b) && !s.h.gate_between(a, b));
    assert!(!s.h.into_gate(a, [0.0, 0.0, 19.5]), "one can always leave");
}
