//! Swimming (`world.json` movement: `swim_mult`, `breath_s`, drowning).
//!
//! Engine floats a player in deep water and says so in the motion report
//! (`Motion::swimming`, `Motion::under`). The host then moves them at swim
//! speed (run speed x `swim_mult`, more with a people's `swim_speed_pct`),
//! lets them rise and dive (`Intent::Rise`), and counts their breath while
//! the head is under: past `breath_s` they drown, `drown_pct_per_tick` of
//! their most health every `drown_tick_s`, until they come up or die.

use super::{Event, Host, PlayerId};
use solvane_rules::fight::Cause;
use solvane_rules::{quests::dives, Rules};

/// A player in the water, as the host knows it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Swimming {
    /// Afloat (Engine's report).
    pub swimming: bool,
    /// The head is under the surface.
    pub under: bool,
    /// Seconds of breath used (0 = full lungs).
    pub breath_used_s: f32,
    /// Held rise (+1) or dive (-1).
    pub up: f32,
    /// Seconds since the last drowning tick.
    drown_s: f32,
}

/// How a player's time in the water changed (for sounds and effects).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum WaterChange {
    /// Began to swim (in from the shore, or a fall into deep water).
    Entered,
    /// Stood up in the shallows again.
    Left,
    /// The head went under.
    Dived,
    /// The head came up (a gasp after a long dive).
    Surfaced,
}

/// Breath comes back this many times faster than it is used.
pub const BREATH_BACK_X: f32 = 4.0;

/// One step of breath: `used` seconds so far, `under` or not, `dt` on.
/// Returns the new seconds used (never below 0 or above `breath_s` + dt).
pub fn breath_step(rules: &Rules, used: f32, under: bool, dt: f32) -> f32 {
    let most = rules.world.movement.breath_s;
    if under {
        (used + dt).min(most + 1.0)
    } else {
        (used - dt * BREATH_BACK_X).max(0.0)
    }
}

/// Fraction of breath left, 1 = full.
pub fn breath_left(rules: &Rules, used: f32) -> f32 {
    (1.0 - used / rules.world.movement.breath_s.max(0.1)).clamp(0.0, 1.0)
}

/// Swimming speed as a share of running speed for a people:
/// `swim_mult`, raised by its `swim_speed_pct` perks.
pub fn swim_share(rules: &Rules, race: &str) -> f32 {
    let bonus: f32 = rules
        .race(race)
        .map(|r| {
            r.perks
                .iter()
                .filter_map(|k| k.values.get("swim_speed_pct"))
                .sum()
        })
        .unwrap_or(0.0);
    rules.world.movement.swim_mult * (1.0 + bonus)
}

impl Host {
    /// Current is in world metres per second, independent of heading.
    /// Only an installed open-water survey can produce a current. Neither
    /// paddling at the surface nor swimming through caves below it drifts.
    pub(super) fn coast_current(&self, who: PlayerId) -> f32 {
        let Some(p) = self.players.get(&who) else {
            return 0.;
        };
        if !p.swim.under || p.sheltered || p.kit.quests.anchored(p.walk) {
            return 0.;
        }
        let mut drift = 0.;
        for (id, speed) in dives::CURRENTS {
            if let Some(at) = self.quest_fixture(id) {
                let d = solvane_base::flat::dist(p.feet, at);
                drift += speed * (1. - d / dives::CURRENT_RADIUS).max(0.);
            }
        }
        drift
    }

    /// How fast `who` swims (m/s): their running speed x [`swim_share`].
    pub fn swim_mps(&self, who: PlayerId) -> f32 {
        let Some(p) = self.players.get(&who) else {
            return 0.0;
        };
        let run = self.speeds.run_mps * self.fight.speed(p.unit)
            / self.fight.unit(p.unit).sheet().move_speed.max(0.1);
        run * swim_share(self.rules, &p.kit.race)
    }

    /// Engine's word on the water around `who` (from the motion report).
    pub(super) fn water_report(&mut self, who: PlayerId, swimming: bool, under: bool) {
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        let was = p.swim;
        p.swim.swimming = swimming;
        p.swim.under = under && swimming;
        let long_dive = was.breath_used_s > 4.0;
        let changes = [
            (!was.swimming && swimming, WaterChange::Entered),
            (was.swimming && !swimming, WaterChange::Left),
            (!was.under && p.swim.under, WaterChange::Dived),
            (
                was.under && !p.swim.under && long_dive,
                WaterChange::Surfaced,
            ),
        ];
        for (happened, change) in changes {
            if happened {
                self.emit(Event::Water { who, change });
            }
        }
    }

    /// A co-op guest's own breath (its host tick does not run): counted
    /// the same way for the breath bar, with no harm (the host drowns them).
    pub fn guest_breath(&mut self, dt: f32) {
        if self.mirror {
            self.update_air(dt);
        }
    }

    /// Breath and drowning, once a tick.
    pub(super) fn breath_tick(&mut self, dt: f32) {
        for unit in self.update_air(dt) {
            let hit = self.fight.max_hp(unit) * self.rules.world.movement.drown_pct_per_tick;
            self.fight.harm(unit, hit, Cause::Status("drowning".into()));
        }
        self.drain_fight();
    }

    /// Surface, air dome, spell and regulator all refill the same gauge.
    /// Keep a full-speed drowning clock even when the bucket extends a dive.
    fn update_air(&mut self, dt: f32) -> Vec<solvane_rules::UnitId> {
        let mut drowning = Vec::new();
        let m = &self.rules.world.movement;
        let domes = ["coast/lease", "coast/pipe"].map(|id| self.quest_fixture(id));
        for p in self.players.values_mut() {
            let s = &mut p.swim;
            let rate = if s.under
                && !domes.iter().flatten().any(|&at| dives::in_dome(p.feet, at))
                && !self.fight.has_tag(p.unit, "water_breathing")
            {
                p.kit.quests.air_use()
            } else {
                0.
            };
            let using_air = rate > 0.;
            let elapsed = if using_air { dt * rate } else { dt };
            s.breath_used_s = breath_step(self.rules, s.breath_used_s, using_air, elapsed);
            if !using_air || s.breath_used_s < m.breath_s || p.dead_since.is_some() {
                s.drown_s = 0.;
            } else if !self.mirror {
                s.drown_s += dt;
                if s.drown_s >= m.drown_tick_s {
                    s.drown_s -= m.drown_tick_s;
                    drowning.push(p.unit);
                }
            }
        }
        drowning
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::Motion;
    use crate::intent::Intent;

    fn host() -> (Host, PlayerId) {
        let rules = solvane_rules::test_rules();
        let mut h = Host::new(rules, crate::host::OpenGround, "Downs", vec![]);
        let me = h.join("swimmer", [0.0, 0.0, 0.0], 0.0);
        (h, me)
    }

    fn report(h: &mut Host, me: PlayerId, swimming: bool, under: bool) {
        h.report_motion(
            me,
            Motion {
                feet: [0.0, -2.0, 0.0],
                grounded: false,
                velocity: [0.0; 3],
                swimming,
                under,
                ..Motion::default()
            },
        );
    }

    /// Afloat, a player moves at swim speed and dives when asked; under
    /// water past their breath they drown, and coming up saves them.
    #[test]
    fn swimmers_swim_slower_dive_and_drown_without_air() {
        let (mut h, me) = host();
        report(&mut h, me, true, false);
        h.apply_intent(
            me,
            Intent::Move {
                forward: 1.0,
                right: 0.0,
            },
        );
        h.apply_intent(me, Intent::Rise(-1.0));
        let o = h.move_order(me).unwrap();
        let swim = h.swim_mps(me);
        assert!(swim > 0.5 && swim < h.speeds().run_mps, "{swim}");
        assert!(
            (o.velocity[2] - swim).abs() < 1e-3 && o.velocity[1] < -0.5,
            "{o:?}"
        );
        assert!(h.take_events().iter().any(|e| e.event
            == Event::Water {
                who: me,
                change: WaterChange::Entered
            }));
        // Head under: no harm until the breath runs out.
        report(&mut h, me, true, true);
        let unit = h.player(me).unwrap().unit;
        let full = h.fight().unit(unit).hp();
        let breath = h.rules().world.movement.breath_s;
        let ticks = |s: f32| (s * crate::host::TICK_HZ) as usize;
        for _ in 0..ticks(breath - 1.0) {
            h.tick();
        }
        assert_eq!(h.fight().unit(unit).hp(), full);
        for _ in 0..ticks(5.0) {
            h.tick();
        }
        let hp = h.fight().unit(unit).hp();
        assert!(hp < full, "drowning hurts: {hp} of {full}");
        // Up for air: the harm stops and breath comes back.
        report(&mut h, me, true, false);
        for _ in 0..ticks(3.0) {
            h.tick();
        }
        assert!(h.fight().unit(unit).hp() >= hp);
        assert!(h.player(me).unwrap().swim.breath_used_s < breath);
    }
}

#[cfg(test)]
mod brass_coast {
    use super::*;
    use crate::host::{Kit, Motion, OpenGround, Publisher};
    use crate::intent::Intent;

    fn diver() -> (Host, PlayerId) {
        let mut h = Host::new(
            solvane_rules::test_rules(),
            OpenGround,
            "Cinderwick",
            vec![],
        );
        let me = h
            .join_as("Rill", Kit::new("wizard", "human", 1), [0.; 3], 0.)
            .unwrap();
        (h, me)
    }

    fn swim(h: &mut Host, me: PlayerId, feet: [f32; 3]) {
        h.report_motion(
            me,
            Motion {
                feet,
                swimming: true,
                under: true,
                ..Motion::default()
            },
        );
    }

    fn award(h: &mut Host, me: PlayerId, quest: &str) {
        h.players
            .get_mut(&me)
            .unwrap()
            .kit
            .quests
            .done
            .insert(quest.into());
    }

    #[test]
    fn bucket_and_regulator_travel_with_the_diver_and_the_guest_gauge() {
        let (mut h, me) = diver();
        award(&mut h, me, "bucket_brigade");
        let snap = Publisher::new().snapshot(&h, 0.);
        let mut guest =
            Host::from_snapshot(h.rules, OpenGround, "Cinderwick", vec![], None, &snap, me)
                .unwrap();
        let full = h.rules.world.movement.breath_s;
        for player in [&mut h, &mut guest] {
            swim(player, me, [0., -4., 0.]);
        }
        h.breath_tick(full);
        guest.guest_breath(full);
        let used = h.players[&me].swim.breath_used_s;
        assert!((breath_left(h.rules, used) - 1. / 3.).abs() < 1e-5);
        assert_eq!(guest.players[&me].swim.breath_used_s, used);
        // A bucket eventually runs out. The host alone deals damage.
        let unit = h.players[&me].unit;
        h.breath_tick(full);
        guest.guest_breath(full);
        assert!(h.fight.unit(unit).hp() < guest.fight.unit(unit).hp());
        for player in [&mut h, &mut guest] {
            award(player, me, "second_ocean");
        }
        h.breath_tick(full);
        guest.guest_breath(full);
        assert_eq!(h.players[&me].swim.breath_used_s, 0.);
        assert_eq!(guest.players[&me].swim.breath_used_s, 0.);
    }

    #[test]
    fn both_cabins_refill_only_inside_their_air_columns() {
        let (mut h, me) = diver();
        for (i, id) in ["coast/lease", "coast/pipe"].into_iter().enumerate() {
            let at = [i as f32 * 60., -6., 0.];
            h.install_find(dives::find(id).unwrap(), at, None).unwrap();
            let bed = at[1] - dives::HANDLE_Y;
            for feet in [
                [at[0], bed - 0.1, 0.],
                [at[0], bed + 2.7, 0.],
                [at[0], bed, 2.2],
            ] {
                swim(&mut h, me, feet);
                h.breath_tick(1.);
            }
            assert_eq!(h.players[&me].swim.breath_used_s, 3.);
            swim(&mut h, me, [at[0], bed + 1., 2.]);
            h.breath_tick(1.);
            assert_eq!(h.players[&me].swim.breath_used_s, 0.);
            assert!(h.players[&me].swim.under);
        }
    }

    #[test]
    fn both_currents_fade_before_the_rim_and_walk_engages_the_boots() {
        for (id, mps) in dives::CURRENTS {
            let (mut h, me) = diver();
            let marker = dives::find(id).unwrap();
            let [x, z] = marker.at;
            let at = [x, -4., z];
            h.install_find(marker, at, None).unwrap();
            swim(&mut h, me, at);
            let order = h.move_order(me).unwrap();
            assert_eq!(order.velocity, [mps, 0., 0.]);
            h.water_report(me, true, false);
            assert_eq!(h.move_order(me).unwrap().velocity, [0.; 3]);
            swim(&mut h, me, [x, -4., z + 6.]);
            assert_eq!(h.move_order(me).unwrap().velocity, [mps / 2., 0., 0.]);
            swim(&mut h, me, [x, -4., z + 12.]);
            assert_eq!(h.move_order(me).unwrap().velocity, [0.; 3]);
            swim(&mut h, me, at);
            h.apply_intent(me, Intent::Walk(true));
            h.apply_intent(me, Intent::Rise(-1.));
            let ordinary = h.move_order(me).unwrap().velocity;
            assert_eq!(ordinary[0], mps);
            assert!(ordinary[1] < 0.);
            award(&mut h, me, "two_left_boots");
            let heavy = h.move_order(me).unwrap().velocity;
            assert_eq!(heavy[0], 0.);
            assert!((heavy[1] - ordinary[1] * 1.5).abs() < 0.001);
            h.apply_intent(me, Intent::Walk(false));
            assert_eq!(h.move_order(me).unwrap().velocity[0], mps);
        }
    }

    #[test]
    fn bladder_boosts_only_a_held_unsheltered_ascent() {
        let (mut h, me) = diver();
        swim(&mut h, me, [0., -4., 0.]);
        h.apply_intent(me, Intent::Rise(1.));
        let ordinary = h.move_order(me).unwrap().velocity[1];
        assert!(ordinary > 0.);
        award(&mut h, me, "up_for_air");
        assert!((h.move_order(me).unwrap().velocity[1] - ordinary * 1.5).abs() < 0.001);
        h.apply_intent(me, Intent::Shelter(true));
        assert_eq!(h.move_order(me).unwrap().velocity[1], ordinary);
        h.apply_intent(me, Intent::Rise(0.));
        assert_eq!(h.move_order(me).unwrap().velocity[1], 0.);
        assert_eq!(dives::survey_reach(&h.players[&me].kit.quests), 2.);
        award(&mut h, me, "ocean_window");
        assert_eq!(dives::survey_reach(&h.players[&me].kit.quests), 2.8);
    }
}
