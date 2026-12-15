//! Fall damage (`world.json` movement `fall`), kept gentle on purpose
//! (Arnd, 2026-12-15: "falling should not kill characters easily").
//!
//! The host measures a fall from the highest point since the feet left the
//! ground (`report_motion`): height gained on a wall and time afloat are no
//! fall, and a teleport starts a new count. On landing, `Rules::fall_harm`
//! turns the drop into health: nothing up to `safe_m`, then `pct_per_m` of
//! max health per metre, at most `most_pct`, and below `lethal_m` never the
//! last point of health. The class skill `safe_fall` adds safe metres, and
//! a `levitate` utility takes all harm away. The
//! harm goes through the fight like drowning, so it shows as a "Falling" hit.

use super::{Host, PlayerId};
use solvane_rules::fight::Cause;

/// The cause a fall's hit carries (reads "Falling").
pub const FALLING: &str = "falling";

impl Host {
    /// `who` landed after a drop of `fall_m` metres: take what it costs.
    pub(super) fn fall_hurts(&mut self, who: PlayerId, fall_m: f32) {
        let Some(p) = self.players.get(&who) else {
            return;
        };
        // Levitation drifts down from any height (`world.json` utility_tags).
        if p.dead_since.is_some() || self.fight.has_tag(p.unit, "levitate") {
            return;
        }
        let unit = p.unit;
        let skill = (self.rules)
            .skill(&p.kit.class, &p.kit.race, "safe_fall")
            .unwrap_or(0.0);
        let extra_safe_m = skill * self.rules.world.movement.fall.safe_fall_m;
        let hp = self.fight.unit(unit).hp();
        let most = self.fight.max_hp(unit);
        let harm = self.rules.world.fall_harm(fall_m, extra_safe_m, hp, most);
        if harm > 0.0 {
            self.fight.harm(unit, harm, Cause::Status(FALLING.into()));
            self.drain_fight();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{Climbing, Event, Kit, Motion};
    use solvane_rules::fight::FightEvent;
    use solvane_rules::Rules;

    fn rules() -> &'static Rules {
        static R: std::sync::OnceLock<Rules> = std::sync::OnceLock::new();
        R.get_or_init(|| {
            Rules::load(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data"))
                .unwrap()
        })
    }

    fn host(class: &str) -> (Host, PlayerId) {
        let mut h = Host::new(rules(), crate::host::OpenGround, "Downs", vec![]);
        let kit = Kit {
            class: class.into(),
            ..Kit::default()
        };
        let me = h.join_as("faller", kit, [0.0, 0.0, 0.0], 0.0).unwrap();
        (h, me)
    }

    fn at(h: &mut Host, me: PlayerId, y: f32, grounded: bool, swimming: bool, climb: bool) {
        h.report_motion(
            me,
            Motion {
                feet: [0.0, y, 0.0],
                grounded,
                swimming,
                climb: Climbing {
                    climbing: climb,
                    ..Climbing::default()
                },
                ..Motion::default()
            },
        );
    }

    /// Steps off a ledge `height` m up and lands at 0; returns the health lost.
    fn drop(h: &mut Host, me: PlayerId, height: f32) -> f32 {
        let unit = h.players[&me].unit;
        let before = h.fight.unit(unit).hp();
        at(h, me, height, true, false, false);
        at(h, me, height, false, false, false);
        at(h, me, 0.0, true, false, false);
        before - h.fight.unit(unit).hp()
    }

    fn falling_hits(h: &mut Host) -> usize {
        (h.take_events().iter())
            .filter(|e| {
                matches!(&e.event, Event::Fight(FightEvent::Hit { cause: Cause::Status(c), .. })
                    if c == FALLING)
            })
            .count()
    }

    /// Short drops are free, longer ones hurt by the metre up to a cap, and
    /// below the lethal height a fall never takes the last point of health.
    #[test]
    fn falls_hurt_gently_and_only_a_huge_drop_kills() {
        let (mut h, me) = host("paladin");
        let unit = h.players[&me].unit;
        let most = h.fight.max_hp(unit);
        let f = rules().world.movement.fall.clone();
        h.take_events();
        assert_eq!(drop(&mut h, me, 1.2), 0.0, "a jump");
        assert_eq!(drop(&mut h, me, f.safe_m), 0.0, "a safe drop");
        assert_eq!(falling_hits(&mut h), 0);

        let lost = drop(&mut h, me, f.safe_m + 4.0);
        assert!((lost - 4.0 * f.pct_per_m * most).abs() < 0.01, "{lost}");
        assert_eq!(falling_hits(&mut h), 1, "the hit reads Falling");

        // Wounded and a long way down: hurt badly but still standing.
        let hp = h.fight.unit(unit).hp();
        h.fight
            .harm(unit, hp - 0.1 * most, Cause::Status("test".into()));
        drop(&mut h, me, f.lethal_m - 1.0);
        assert!(h.fight.unit(unit).alive() && h.fight.unit(unit).hp() >= 1.0);

        drop(&mut h, me, f.lethal_m + 1.0);
        assert!(
            !h.fight.unit(unit).alive(),
            "a drop past the lethal height kills"
        );
    }

    /// No harm for height that was climbed or for a dive into deep water;
    /// a fall counts from where the climber let go.
    #[test]
    fn water_and_climbing_break_no_bones_but_letting_go_does() {
        let (mut h, me) = host("paladin");
        let unit = h.players[&me].unit;
        let high = rules().world.movement.fall.safe_m + 10.0;
        let full = h.fight.unit(unit).hp();
        // Off a cliff into a lake, swim to shore and walk out.
        at(&mut h, me, high, true, false, false);
        at(&mut h, me, high, false, false, false);
        at(&mut h, me, -1.0, false, true, false);
        at(&mut h, me, 0.0, true, false, false);
        // Up a wall and onto its top.
        at(&mut h, me, high, false, false, true);
        at(&mut h, me, high, true, false, false);
        assert_eq!(h.fight.unit(unit).hp(), full);
        // Let go near the top of the wall.
        at(&mut h, me, high, false, false, true);
        at(&mut h, me, high, false, false, false);
        at(&mut h, me, 0.0, true, false, false);
        assert!(h.fight.unit(unit).hp() < full);
    }

    /// The class skill Safe Fall adds safe metres (monks land more lightly).
    #[test]
    fn safe_fall_softens_a_landing() {
        let height = rules().world.movement.fall.safe_m + 8.0;
        let (mut paladin, p) = host("paladin");
        let (mut monk, m) = host("monk");
        let share =
            |h: &Host, who: PlayerId, lost: f32| lost / h.fight.max_hp(h.players[&who].unit);
        let hurt_paladin = drop(&mut paladin, p, height);
        let hurt_monk = drop(&mut monk, m, height);
        assert!(share(&monk, m, hurt_monk) < share(&paladin, p, hurt_paladin));
    }
}
