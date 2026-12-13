//! The Ossuary sluice runs on the host's fixed clock. Each release starts
//! from an empty lower basin, so replay only needs the current pulse.

use serde::{Deserialize, Serialize};

pub const HZ: u16 = 20;
pub const DT: f32 = 1. / HZ as f32;
pub const CHARGE: f32 = 16.; // m³ held in the upstream tank
pub const FEED: u16 = 2 * HZ;
pub const DRAIN: u16 = 8 * HZ;
pub const RELIEF: u16 = 16 * HZ;
pub const END: u16 = 36 * HZ;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Valve {
    Feed,
    Shut,
    Drain,
    Relief,
}

/// Mutate only via Cycle::pull, Cycle::advance and Cycle::accept.
#[derive(Debug, PartialEq, Eq, Clone, Copy, Serialize, Deserialize, Default)]
#[serde(try_from = "Checkpoint")]
pub struct Cycle {
    releases: u32,
    tick: u16,
    blocked: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Checkpoint {
    releases: u32,
    tick: u16,
    blocked: bool,
}

impl TryFrom<Checkpoint> for Cycle {
    type Error = &'static str;

    fn try_from(c: Checkpoint) -> Result<Self, Self::Error> {
        if c.tick > END || (c.releases == 0 && (c.tick != 0 || c.blocked)) {
            return Err("invalid sluice checkpoint");
        }
        Ok(Self {
            releases: c.releases,
            tick: c.tick,
            blocked: c.blocked,
        })
    }
}

impl Cycle {
    pub fn release(self) -> u32 {
        self.releases
    }

    // Recreate only this pulse. The lower basin finishes draining between
    // releases, so even a world saved after years of use costs at most END steps.
    pub fn start_of_pulse(self) -> Self {
        Self { tick: 0, ..self }
    }

    pub fn can_pull(self) -> bool {
        !self.active() && self.releases < u32::MAX
    }

    pub fn pull(&mut self, blocked: bool) -> bool {
        if !self.can_pull() {
            return false;
        }
        self.releases += 1;
        self.tick = 0;
        self.blocked = blocked;
        true
    }

    /// Accept only a newer snapshot of this world. The chosen drain
    /// stays fixed for a release, even if a later packet disagrees.
    pub fn accept(&mut self, incoming: Self) -> bool {
        if incoming.releases < self.releases
            || (incoming.releases == self.releases
                && (incoming.tick <= self.tick || incoming.blocked != self.blocked))
        {
            return false;
        }
        *self = incoming;
        true
    }

    pub fn active(self) -> bool {
        self.releases > 0 && self.tick < END
    }

    pub fn revealed(self) -> bool {
        self.releases > 1 || self.tick == END
    }

    pub fn tick(self) -> u16 {
        self.tick
    }

    pub fn advance(&mut self) -> Option<Valve> {
        if !self.active() {
            return None;
        }
        let t = self.tick;
        self.tick += 1;
        Some(if t < FEED {
            Valve::Feed
        } else if t < DRAIN {
            Valve::Shut
        } else if !self.blocked {
            Valve::Drain
        } else if t >= RELIEF {
            Valve::Relief
        } else {
            Valve::Shut
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::{CharacterSave, WorldSave, FORMAT};
    use serde_json::json;

    #[test]
    fn the_sluice_ignores_repeat_pulls_and_remembers_the_reveal() {
        for blocked in [false, true] {
            let mut host = Cycle::default();
            assert_eq!(host.advance(), None);
            assert!(host.can_pull());
            assert!(host.pull(blocked));
            let mut charged = 0;
            for t in 0..END {
                assert!(!host.can_pull());
                assert!(!host.pull(!blocked));
                assert!(!host.revealed());
                if t == HZ || t == DRAIN || t == RELIEF {
                    let wire = serde_json::to_string(&host).unwrap();
                    let mut guest: Cycle = serde_json::from_str(&wire).unwrap();
                    assert_eq!(guest, host);
                    while guest.active() {
                        guest.advance();
                    }
                    assert!(guest.revealed());
                    host = serde_json::from_str(&wire).unwrap();
                }
                let action = host.advance().unwrap();
                charged += u16::from(action == Valve::Feed);
                if t == DRAIN {
                    assert_eq!(action, if blocked { Valve::Shut } else { Valve::Drain });
                }
                if t == RELIEF && blocked {
                    assert_eq!(action, Valve::Relief);
                }
            }
            assert_eq!(charged, FEED);
            assert_eq!(host.advance(), None);
            assert!(host.revealed());
            assert!(host.pull(false));
            assert!(host.revealed());
        }
    }

    #[test]
    fn only_a_newer_consistent_sluice_snapshot_can_replace_the_clock() {
        let mut host = Cycle::default();
        let mut guest = host;
        assert!(host.pull(false));
        assert!(guest.accept(host));
        let start = host;
        host.advance();
        assert!(guest.accept(host));

        let mut conflict = Cycle::default();
        assert!(conflict.pull(true));
        conflict.advance();
        conflict.advance();
        for rejected in [Cycle::default(), start, host, conflict] {
            assert!(!guest.accept(rejected));
            assert_eq!(guest, host);
        }
        while host.active() {
            host.advance();
        }
        assert!(guest.accept(host));
        let terminal = host;
        assert!(host.pull(true));
        assert!(guest.accept(host));
        assert!(!guest.accept(terminal));
        assert!(guest.revealed());
        assert_eq!(guest, host);
        let mut late = Cycle::default();
        assert!(late.accept(host));
        assert_eq!(late, host);
    }

    #[test]
    fn invalid_checkpoints_and_release_overflow_cannot_restart_the_sluice() {
        for invalid in [
            json!({"releases":0,"tick":1,"blocked":false}),
            json!({"releases":0,"tick":0,"blocked":true}),
            json!({"releases":1,"tick":END+1,"blocked":true}),
            json!({"releases":1,"tick":1,"blocked":true,"water":[]}),
        ] {
            assert!(serde_json::from_value::<Cycle>(invalid).is_err());
        }
        let mut last: Cycle =
            serde_json::from_value(json!({"releases":u32::MAX,"tick":END,"blocked":false}))
                .unwrap();
        assert!(!last.can_pull());
        assert!(!last.pull(true));
        assert!(last.revealed());
        assert_eq!(last.release(), u32::MAX);
    }

    #[test]
    fn world_saves_resume_the_clock_and_old_worlds_start_dry() {
        let prior = r#"{"format":3,"game":"test","saved_at":17,"name":"Veridia",
                         "clock_s":3.5,"dead":[],"opened_fixtures":["bars"],"sold_off":[]}"#;
        let mut world = WorldSave::from_json(prior, "test").unwrap();
        assert_eq!(world.format, FORMAT);
        assert_eq!(world.opened_fixtures, ["bars"]);
        assert_eq!(world.sluice, Cycle::default());
        assert!(world.sluice.pull(true));
        world.sluice.advance();
        assert_eq!(
            WorldSave::from_json(&world.to_json(), "test").unwrap(),
            world
        );
        assert_eq!(
            serde_json::to_value(world.sluice).unwrap(),
            json!({"releases":1,"tick":1,"blocked":true})
        );
    }

    #[test]
    fn upgrading_to_the_world_clock_format_preserves_a_characters_summon() {
        let mut prior: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/character_format2.json")).unwrap();
        prior["format"] = 3.into();
        prior["pet"] = "air_elemental".into();
        let upgraded = CharacterSave::from_json(&prior.to_string(), "test").unwrap();
        assert_eq!(upgraded.format, FORMAT);
        assert_eq!(upgraded.pet.as_deref(), Some("air_elemental"));
        assert!(upgraded.boss_rewards.contains("war_chief_ironmaw"));
    }
}
