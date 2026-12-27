//! Climbing (`world.json` movement: `climb_mult`, `climb`).
//!
//! Engine takes hold of a wall or cliff the player walks into, climbs it and
//! pulls them up onto the ledge at the top (`Character::climbs`), and says so
//! in the motion report. The host then turns the player to face the wall (so
//! forward climbs up, back climbs down, sideways moves along it), moves them
//! at climbing speed, lets a jump push off, and counts no fall for the height
//! gained by climbing: a fall is measured from where they let go.
//!
//! A climber can slip (Arnd, 2026-12-15): every metre on a wall rolls
//! against the sheet's climbing skill (class, a little DEX, Climbing % on
//! gear; `WorldFile::slip_chance`), and the chance never reaches 0. A slip
//! lets go of the wall ([`MoveOrder::let_go`]); until the climber is down on
//! the ground or in water they move no more, so the hands cannot take hold
//! again on the way down, and the drop is an ordinary fall (host_fall.rs).
//! The roll is made where the character is moved: the host for its own
//! player, a guest's mirror for the guest's.

use super::{Event, Host, Motion, PlayerId};
use serde::{Deserialize, Serialize};
use solvane_base::flat;

/// A step between the top of a ladder and the deck (`dungeon/ladder/step.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LadderStep {
    /// Up and off the ladder, onto the deck.
    Off,
    /// From the deck backwards onto the rungs.
    On,
}

/// A player on a wall, as Engine reports it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Climbing {
    /// Holding on to a wall.
    pub climbing: bool,
    /// Pulling up onto a ledge (a wall top, a box).
    pub mantling: bool,
    /// The facing that looks at the wall, degrees.
    pub wall_yaw_deg: f32,
    /// Let go of a wall or jumped off it and not yet down on walkable
    /// ground or afloat (Engine's `off_wall`): still falling from the wall.
    #[serde(default)]
    pub off_wall: bool,
    /// Stepping off a ladder or onto one from above (`mantling` too).
    #[serde(default)]
    pub step: Option<LadderStep>,
}

impl Climbing {
    /// On a wall or pulling up: no fall is counted, the wall sets the facing.
    pub fn holding(&self) -> bool {
        self.climbing || self.mantling
    }
}

/// A climber's grip: metres on the wall not yet rolled for, and a slip
/// under way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Grip {
    /// Where the feet were at the last report on the wall.
    last: Option<[f32; 3]>,
    /// Metres climbed (any way along the wall) since the last roll.
    metres: f32,
    /// Slipped off and not down yet: no moving, so no new hold.
    pub slipping: bool,
    /// Rolls made so far (each roll's salt).
    rolls: u64,
}

/// Metres climbed between two slip rolls (a roll a frame would only cost).
const ROLL_EVERY_M: f32 = 0.25;

impl Host {
    /// Count the metres a climber moved on the wall, and end a slip once
    /// the feet are on the ground or afloat (from `report_motion`).
    pub(super) fn grip_report(&mut self, who: PlayerId, m: &Motion) {
        // A ladder has positive footholds. Do not accrue wall-slip distance
        // on its rungs, even when the character is in the guest's mirror.
        let wall = m.climb.climbing && !self.town_entries().iter()
            .any(|e| crate::dungeon::ladder::on_rungs(e, m.feet));
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        let g = &mut p.grip;
        if wall {
            if let Some(l) = g.last {
                let d = (0..3)
                    .map(|i| (m.feet[i] - l[i]).powi(2))
                    .sum::<f32>()
                    .sqrt();
                // A jump in place (a portal, a revive) is no climbing.
                if d < 2.0 {
                    g.metres += d;
                }
            }
            g.last = Some(m.feet);
        } else {
            g.last = None;
            g.metres = 0.0;
        }
        // A slip lasts until the feet are on ground one could walk on (not
        // the foot of the face it slid down) or the climber floats.
        if g.slipping && ((m.grounded && !m.climb.off_wall) || m.swimming) {
            g.slipping = false;
        }
    }

    /// Roll for a slip over the metres climbed since the last roll: true
    /// when `who` lost their grip just now (from `move_order`).
    pub(super) fn grip_slips(&mut self, who: PlayerId) -> bool {
        let Some(p) = self.players.get_mut(&who) else {
            return false;
        };
        if !p.climb.climbing || p.grip.metres < ROLL_EVERY_M || p.dead_since.is_some() {
            return false;
        }
        let skill = self.fight.unit(p.unit).sheet().climb;
        let chance = self.rules.world.slip_chance(skill, p.grip.metres);
        p.grip.metres = 0.0;
        p.grip.rolls += 1;
        let roll = engine::rng::unit_of_u64(engine::rng::mix64(
            self.seed ^ (u64::from(who.0) << 40) ^ p.grip.rolls.wrapping_mul(0x9E37_79B9_7F4A_7C15),
        ));
        if roll >= chance {
            return false;
        }
        p.grip = Grip {
            slipping: true,
            ..p.grip
        };
        p.grip.last = None;
        self.emit(Event::Slipped { who });
        true
    }
}

/// The facing (degrees, Solvane's yaw: 0 looks along +Z) that looks into a
/// wall whose outward level normal is `(nx, nz)`.
pub fn yaw_into_wall(nx: f32, nz: f32) -> f32 {
    flat::yaw_of([-nx, -nz]).rem_euclid(360.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::Kit;
    

    use solvane_rules::test_rules as rules;

    fn host(class: &str) -> (Host, PlayerId) {
        let mut h = Host::new(rules(), crate::host::OpenGround, "Downs", vec![]);
        let kit = Kit {
            class: class.into(),
            ..Kit::default()
        };
        let me = h.join_as("climber", kit, [0.0, 0.0, 0.0], 0.0).unwrap();
        (h, me)
    }

    fn on_wall(h: &mut Host, me: PlayerId, y: f32, climbing: bool, grounded: bool) {
        h.report_motion(
            me,
            Motion {
                feet: [0.0, y, 0.0],
                grounded,
                climb: Climbing {
                    climbing,
                    ..Climbing::default()
                },
                ..Motion::default()
            },
        );
    }

    fn climb_skill(class: &str) -> f32 {
        let (h, me) = host(class);
        h.fight.unit(h.players[&me].unit).sheet().climb
    }

    /// Rogues and monks climb best, plate classes worst, and even the best
    /// climber slips now and then: the chance never reaches 0.
    #[test]
    fn the_class_sets_the_grip_and_nobody_is_safe() {
        let w = &rules().world;
        let (rogue, monk, paladin) = (
            climb_skill("rogue"),
            climb_skill("monk"),
            climb_skill("paladin"),
        );
        assert!(rogue >= 1.0 && monk >= 1.0, "{rogue} {monk}");
        assert!(paladin < 0.5, "{paladin}");
        let ten = |s: f32| w.slip_chance(s, 10.0);
        assert!(
            ten(paladin) > 3.0 * ten(rogue),
            "{} {}",
            ten(paladin),
            ten(rogue)
        );
        assert!(
            ten(5.0) > 0.0 && ten(5.0) == ten(1.0),
            "the least chance stays"
        );
        assert!(w.slip_chance(paladin, 20.0) > ten(paladin));
        // DEX helps a little, never more than dex_most.
        let most = w.movement.climb.dex_most;
        assert_eq!(w.climb_from_dex(10.0, 10.0, 1), 0.0);
        assert!((w.climb_from_dex(500.0, 10.0, 1) - most).abs() < 1e-6);
    }

    /// A slip lets go of the wall, and until the feet are down the climber
    /// moves no more (so the hands take no new hold); then all is as before.
    #[test]
    fn a_slip_drops_the_climber_to_the_ground() {
        let (mut h, me) = host("paladin");
        h.players.get_mut(&me).unwrap().forward = 1.0;
        on_wall(&mut h, me, 0.0, false, true);
        let mut y = 0.0;
        let mut slipped = None;
        for step in 0..2000 {
            y += 0.3;
            on_wall(&mut h, me, y, true, false);
            let order = h.move_order(me).unwrap();
            if order.let_go {
                slipped = Some((step, order));
                break;
            }
        }
        let (_, order) = slipped.expect("a plate wearer slips within 600 m of wall");
        assert_eq!(order.velocity, [0.0; 3], "no moving on after a slip");
        assert!(h
            .take_events()
            .iter()
            .any(|e| e.event == Event::Slipped { who: me }));
        // Engine has not let go yet: the order says so again.
        on_wall(&mut h, me, y, true, false);
        assert!(h.move_order(me).unwrap().let_go);
        // Falling: still no moving, no new rolls.
        on_wall(&mut h, me, y - 2.0, false, false);
        let falling = h.move_order(me).unwrap();
        assert!(!falling.let_go && falling.velocity == [0.0; 3]);
        // Caught on a steep foot of the face: Engine says grounded but the
        // fall from the wall is not over, so still no walking into the wall.
        h.report_motion(
            me,
            Motion {
                feet: [0.0, 1.0, 0.0],
                grounded: true,
                climb: Climbing {
                    off_wall: true,
                    ..Climbing::default()
                },
                ..Motion::default()
            },
        );
        assert_eq!(h.move_order(me).unwrap().velocity, [0.0; 3]);
        // Down: free to walk again.
        on_wall(&mut h, me, 0.0, false, true);
        let walking = h.move_order(me).unwrap();
        assert!(!walking.let_go && walking.velocity[2] > 0.0);
    }

    /// Climbing gear on the sheet makes for a surer grip.
    #[test]
    fn climbing_gear_adds_to_the_skill() {
        use solvane_rules::items::ItemStat;
        let r = rules();
        let spec = solvane_rules::sheet::GearSpec {
            ilvl: 10,
            rarity: solvane_rules::data::Rarity::Uncommon,
        };
        let mut gear = r.model_gear("paladin", 10, spec).unwrap();
        let plain = r
            .player_sheet_with("paladin", "human", 10, &gear, "normal")
            .unwrap()
            .climb;
        gear.stats.insert(ItemStat::ClimbPct, 15.0);
        let geared = r
            .player_sheet_with("paladin", "human", 10, &gear, "normal")
            .unwrap()
            .climb;
        assert!((geared - plain - 0.15).abs() < 1e-5, "{plain} {geared}");
    }

    #[test]
    fn facing_looks_into_the_wall() {
        // A wall whose face looks along -X: the climber faces +X (yaw 90).
        assert!((yaw_into_wall(-1.0, 0.0) - 90.0).abs() < 1e-3);
        assert!(yaw_into_wall(0.0, 1.0).abs() % 360.0 - 180.0 < 1e-3);
    }
}
