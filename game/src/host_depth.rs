//! How deep a mob swims. It rests afloat (a bottom dweller on the bottom), and
//! in a fight it dives after a diver and comes up for a swimmer, or nobody
//! farther off than its arms are long would ever feel a blow. Where the ground
//! and the surface are is the caller's to say (`MapTowns::mob_depths`), the
//! rule is the fight's own ([`Depths`]), and pets keep it there.
//! A guest works it out for itself from the same fight.

use super::{Host, Mob};
use solvane_rules::fight::Depths;
use solvane_rules::UnitId;

/// How fast the dead drift up, or a bottom dweller's corpse sinks (m/s).
const DRIFTS_MPS: f32 = 0.8;
/// The dead lie at the surface: this share of their height over their swimming feet.
const DEAD_RISE: f32 = 0.6;
/// Even a slow one changes its depth at this speed (m/s).
const SLOWEST_MPS: f32 = 1.0;

/// A home so far over the water is on something built (m).
const HOME_OVER_M: f32 = 2.0;

impl Mob {
    /// It swims: the water here is deeper than it can stand in.
    pub fn afloat(&self) -> bool {
        self.water == Some(true)
    }

    /// It swims over its home on the bottom, however deep that is. A home on a bridge or a
    /// quay is not reached from the water under it.
    pub(super) fn over_home(&self) -> bool {
        self.afloat() && self.home[1] < self.feet[1] + HOME_OVER_M
    }

    /// Whether its height can change while it stands still.
    pub fn depth_due(&self) -> bool {
        self.water != Some(false) || self.wing.is_some()
    }
}

impl Host {
    /// How high the feet of mob `unit`, `tall` metres high, are after `dt`
    /// seconds in `water`, when they were at `y`. Without `dt` it is there at
    /// once. Call it whenever the mob moved, and every frame
    /// while [`Mob::depth_due`].
    pub fn mob_depth(&mut self, unit: UnitId, y: f32, tall: f32, water: Depths, dt: Option<f32>) -> f32 {
        let Some(m) = self.mobs.get_mut(&unit) else { return y };
        if let Some(y) = m.on_the_wing(y, water.float, dt) {
            return y;
        }
        m.water = Some(water.afloat());
        if !water.afloat() {
            return water.float;
        }
        let u = self.fight.unit(unit);
        let rest = if m.seabed { water.ground } else { water.float };
        let step = |mps: f32| dt.map_or(f32::INFINITY, |dt| mps * dt);
        if !u.alive() {
            let lies = Depths { float: water.float + if m.seabed { 0.0 } else { DEAD_RISE * tall }, ..water };
            return lies.go(y, if m.seabed { rest } else { lies.float }, step(DRIFTS_MPS));
        }
        // Whom it fights, or whose charm it follows.
        let foe = u.target().filter(|t| u.engaged() && self.fight.unit(*t).alive());
        let other = foe.or(u.owner()).filter(|_| !m.returning && self.fight.can_follow(unit));
        let to = other.map_or(rest, |o| water.beside(self.fight.unit(o).pos()[1], tall, m.seabed));
        water.go(y, to, step(self.fight.speed(unit).max(SLOWEST_MPS)))
    }
}

#[cfg(test)]
mod tests {
    use crate::host::{Host, Intent, Kit, Motion, PlayerId, TICK_HZ};
    use solvane_rules::fight::{Depths, FightEvent, PetCommand, Pos, Space};
    use solvane_rules::{test_rules, UnitId};

    /// The open sea, its surface at 0 and its bottom at -20 m.
    struct Sea;
    const BOTTOM: f32 = -20.0;
    fn sea(tall: f32) -> Depths {
        Depths { ground: BOTTOM, float: -0.75 * tall }
    }
    impl Space for Sea {
        fn distance(&self, a: Pos, b: Pos) -> f32 {
            crate::host::OpenGround.distance(a, b)
        }
        fn ground_y(&self, _: Pos) -> f32 {
            sea(1.7).float
        }
        fn depths(&self, _: Pos, tall: f32) -> Depths {
            sea(tall)
        }
    }

    fn at_sea(class: &str, level: u32, y: f32) -> (Host, PlayerId, UnitId) {
        let mut h = Host::new(test_rules(), Sea, "Downs", vec![]);
        let me = h.join_as("Ava", Kit::new(class, "human", level), [0.0, y, 0.0], 0.0).unwrap();
        let unit = h.player(me).unwrap().unit;
        h.fight.set_unhurt(unit, true);
        (h, me, unit)
    }

    /// `s` seconds of the host and its mobs. Says who swung at whom, and the
    /// longest way a mob went up or down in one tick.
    fn swim(h: &mut Host, s: f32) -> (Vec<(UnitId, UnitId)>, f32) {
        let (mut swings, mut jump) = (vec![], 0.0f32);
        for _ in 0..(s * TICK_HZ) as usize {
            h.tick();
            let before: Vec<_> = h.mobs().map(|m| (m.unit, m.feet[1])).collect();
            crate::standalone::move_mobs(h, 1.0 / TICK_HZ, &|_, _| sea(1.6));
            for (u, y) in before {
                jump = jump.max((h.mob(u).unwrap().feet[1] - y).abs());
            }
            swings.extend(h.take_events().into_iter().filter_map(|e| match e.event {
                crate::host::Event::Fight(FightEvent::Swing { unit, target }) => Some((unit, target)),
                _ => None,
            }));
        }
        (swings, jump)
    }

    #[test]
    fn a_floating_mob_dives_after_a_diver_and_strikes_back() {
        let (mut h, _, me) = at_sea("warrior", 9, -9.0);
        let mob = h.spawn_mob("redjaw_scout", 9, [6.0, -1.2, 0.0], 0.0, 0, 0).unwrap();
        h.fight.aggro(mob, me);
        let (swings, jump) = swim(&mut h, 8.0);
        let y = h.mob(mob).unwrap().feet[1];
        assert!((y - -8.9).abs() < 0.2, "level with the diver, not at {y}");
        assert!(swings.iter().filter(|s| **s == (mob, me)).count() >= 2, "{swings:?}");
        assert!(jump < 0.6, "it swims down, it does not drop: {jump}");
        // Straight over the diver it stays where it is.
        let at = h.mob(mob).unwrap().feet;
        swim(&mut h, 1.0);
        let now = h.mob(mob).unwrap().feet;
        assert!(solvane_base::flat::dist(at, now) < 0.3, "{at:?} {now:?}");
    }

    #[test]
    fn a_bottom_dweller_comes_up_for_a_swimmer_and_goes_home_again() {
        let (mut h, who, me) = at_sea("wizard", 3, -1.35);
        let crab = h.spawn_mob("reef_crab", 3, [3.0, BOTTOM, 0.0], 0.0, 0, 0).unwrap();
        swim(&mut h, 1.0);
        assert_eq!(h.mob(crab).unwrap().feet[1], BOTTOM, "it lets a swimmer be");
        h.fight.aggro(crab, me);
        let (swings, _) = swim(&mut h, 30.0);
        assert!(swings.contains(&(crab, me)), "it is up at {:?}", h.mob(crab).unwrap().feet);
        // The swimmer is gone: down it goes, all the way home.
        h.put_player(who, [90.0, -1.35, 0.0], 0.0);
        h.fight.reset(crab);
        h.mobs.get_mut(&crab).unwrap().returning = true;
        swim(&mut h, 30.0);
        let m = h.mob(crab).unwrap();
        assert!(!m.returning && (m.feet[1] - BOTTOM).abs() < 0.01, "{:?}", m.feet);
    }

    #[test]
    fn the_dead_drift_up_to_where_they_can_be_searched() {
        let (mut h, _, me) = at_sea("warrior", 9, -9.0);
        let mob = h.spawn_mob("redjaw_scout", 9, [2.0, -9.0, 0.0], 0.0, 0, 0).unwrap();
        h.fight.aggro(mob, me);
        swim(&mut h, 3.0);
        h.fight.lay_dead(mob);
        swim(&mut h, 14.0);
        let y = h.mob(mob).unwrap().feet[1];
        assert!((-0.5..0.0).contains(&y), "{y}");
    }

    #[test]
    fn a_pet_dives_with_its_owner_and_fights_down_there() {
        let (mut h, who, me) = at_sea("magician", 10, -1.35);
        let pet = h.fight.restore_pet(me, "earth_elemental").unwrap();
        swim(&mut h, 1.0);
        assert!((h.fight.unit(pet).pos()[1] - sea(1.7).float).abs() < 0.01, "it swims beside its owner");
        let dive = |h: &mut Host, y: f32| {
            let motion = Motion { feet: [0.0, y, 0.0], swimming: true, under: true, ..Default::default() };
            h.report_motion(who, motion);
        };
        dive(&mut h, -9.0);
        swim(&mut h, 4.0);
        assert!((h.fight.unit(pet).pos()[1] - -9.0).abs() < 0.2, "{:?}", h.fight.unit(pet).pos());
        let crab = h.spawn_mob("reef_crab", 6, [8.0, BOTTOM, 0.0], 0.0, 0, 0).unwrap();
        h.apply_intent(who, Intent::Target(Some(crab as u32)));
        h.apply_intent(who, Intent::Pet(PetCommand::Attack));
        let (swings, _) = swim(&mut h, 6.0);
        assert!(swings.contains(&(pet, crab)), "{:?} {swings:?}", h.fight.unit(pet).pos());
        assert!(swings.contains(&(crab, pet)), "the crab strikes back");
    }
}
