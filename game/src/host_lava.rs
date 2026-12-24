//! Lava burns whoever stands in it (`world.json` movement `lava_pct_per_tick`
//! of their most health every `lava_tick_s`): at once on the first touch,
//! and on until they are out. Where it lies is the land's to say
//! (`Space::in_lava`); the harm goes through the fight like drowning.

use super::Host;
use solvane_rules::fight::Cause;

impl Host {
    /// Once a tick.
    pub(super) fn lava_tick(&mut self, dt: f32) {
        let m = &self.rules.world.movement;
        let mut burnt = vec![];
        for p in self.players.values_mut() {
            p.lava_s = (p.lava_s - dt).max(0.0);
            if p.lava_s <= 0.0 && p.dead_since.is_none() && self.fight.in_lava(p.unit) {
                p.lava_s = m.lava_tick_s;
                burnt.push(p.unit);
            }
        }
        for unit in burnt {
            let harm = self.fight.max_hp(unit) * m.lava_pct_per_tick;
            self.fight.harm(unit, harm, Cause::Status("lava".into()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::Kit;
    use solvane_rules::fight::{Pos, Space};
    use solvane_rules::test_rules;

    /// Lava everywhere past x = 0.
    struct Shore;
    impl Space for Shore {
        fn distance(&self, a: Pos, b: Pos) -> f32 {
            (a[0] - b[0]).abs()
        }
        fn in_lava(&self, [x, ..]: Pos) -> bool {
            x > 0.0
        }
    }

    #[test]
    fn lava_burns_at_the_first_touch_and_kills_who_stays() {
        let mut h = Host::new(test_rules(), Shore, "Downs", vec![]);
        let kit = Kit {
            class: "paladin".into(),
            ..Kit::default()
        };
        let me = h.join_as("walker", kit, [-1.0, 0.0, 0.0], 0.0).unwrap();
        let unit = h.players[&me].unit;
        let most = h.fight.max_hp(unit);
        let m = &test_rules().world.movement;
        h.lava_tick(0.1);
        assert_eq!(h.fight.unit(unit).hp(), most, "dry land");
        h.put_player(me, [1.0, 0.0, 0.0], 0.0);
        h.lava_tick(0.1);
        h.lava_tick(0.1);
        let once = most * (1.0 - m.lava_pct_per_tick);
        assert!((h.fight.unit(unit).hp() - once).abs() < 0.5, "one burn");
        for _ in 0..100 {
            h.lava_tick(0.1);
        }
        assert!(!h.fight.unit(unit).alive());
    }
}
