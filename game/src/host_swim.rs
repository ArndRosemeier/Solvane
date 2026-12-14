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
use solvane_rules::{Rules, UnitId};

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
    /// Players whose breath never runs out under water (Enduring Breath:
    /// `world.json` utility_tags `water_breathing`).
    fn water_breathers(&self) -> Vec<UnitId> {
        (self.players.values())
            .filter(|p| self.fight.has_tag(p.unit, "water_breathing"))
            .map(|p| p.unit)
            .collect()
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
        if !self.mirror {
            return;
        }
        let gills = self.water_breathers();
        for p in self.players.values_mut() {
            let under = p.swim.under && !gills.contains(&p.unit);
            p.swim.breath_used_s = breath_step(self.rules, p.swim.breath_used_s, under, dt);
        }
    }

    /// Breath and drowning, once a tick.
    pub(super) fn breath_tick(&mut self, dt: f32) {
        let m = self.rules.world.movement.clone();
        let mut drowning = vec![];
        let gills = self.water_breathers();
        for (who, p) in self.players.iter_mut() {
            let gilled = gills.contains(&p.unit);
            let s = &mut p.swim;
            s.breath_used_s = breath_step(self.rules, s.breath_used_s, s.under && !gilled, dt);
            if s.under && s.breath_used_s >= m.breath_s && p.dead_since.is_none() {
                s.drown_s += dt;
                if s.drown_s >= m.drown_tick_s {
                    s.drown_s -= m.drown_tick_s;
                    drowning.push((*who, p.unit));
                }
            } else {
                s.drown_s = 0.0;
            }
        }
        for (_, unit) in drowning {
            let most = self.fight.max_hp(unit);
            self.fight.harm(
                unit,
                most * m.drown_pct_per_tick,
                Cause::Status("drowning".into()),
            );
        }
        self.drain_fight();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::Motion;
    use crate::intent::Intent;

    fn host() -> (Host, PlayerId) {
        static R: std::sync::OnceLock<Rules> = std::sync::OnceLock::new();
        let rules = R.get_or_init(|| {
            Rules::load(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data"))
                .unwrap()
        });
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
