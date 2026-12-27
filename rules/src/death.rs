//! Death, the Echo-Gravestone and recovery (`data/death.json`).
//!
//! From the death debt threshold on, a fall leaves a gravestone. The coin in
//! their purse goes into it. While the stone stands they are Tether-Fractured:
//! the stats of what they wear count `echo_penalty` less ([`crate::gear`]).
//! A recovery ends it: walking back to the stone, an inn room, a temple's
//! grave-keeper or a resurrection. Each clears the penalty and returns the
//! coin; some also take away part of the Ashen XP Debt ([`crate::progress`]).
//! Dying again while a stone stands moves its coin into the new stone at the
//! new spot (`gravestones.on_second_death` = `merge`); the old one dissolves.
//!
//! Engine-free: the host keeps the stone on the character's kit and the save.

use crate::world_rules::DebtRemoved;
use crate::{LoadError, Progress, Rules};
use serde::{Deserialize, Serialize};

/// Where a character fell and what lies there.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Gravestone {
    /// The world (a host's save name) it stands in.
    pub world: String,
    /// Where the body fell.
    pub feet: [f32; 3],
    /// Copper that was in the purse.
    pub coin: u64,
}

/// The ways back from a death (`death.json` → `recovery` keys).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Recover {
    /// Touched the gravestone.
    WalkBack,
    /// A temple's grave-keeper recalled it (for a tithe).
    GraveKeeper,
    /// A night at an inn (for a room).
    InnRest,
    /// A resurrection spell; its share of the debt comes from the spell.
    Resurrection,
}

impl Recover {
    pub fn key(self) -> &'static str {
        match self {
            Recover::WalkBack => "walk_back",
            Recover::GraveKeeper => "grave_keeper",
            Recover::InnRest => "inn_rest",
            Recover::Resurrection => "resurrection",
        }
    }

    /// One line for the player.
    pub fn line(self) -> &'static str {
        match self {
            Recover::WalkBack => "You touch your gravestone. Your echo returns to you",
            Recover::GraveKeeper => "The grave-keeper calls your echo home",
            Recover::InnRest => "You wake rested. Your echo has found its way back to you",
            Recover::Resurrection => "You are raised. Your echo returns to you",
        }
    }
}

/// What a death did.
#[derive(Clone, Debug, PartialEq)]
pub struct Fell {
    /// The new stone (it also holds an older stone's coin).
    pub stone: Gravestone,
    /// Copper taken from the purse into it.
    pub from_purse: u64,
    /// An older stone dissolved into this one.
    pub merged: bool,
}

/// What a recovery gave back.
#[derive(Clone, Debug, PartialEq)]
pub struct Recovered {
    pub how: Recover,
    /// Copper back into the purse.
    pub coin: u64,
    /// Debt taken away.
    pub debt_off: f32,
}

impl Rules {
    /// A character fell at `feet` in `world` with `purse` copper. The purse
    /// empties into the new stone; an older stone's coin moves into it.
    pub fn fall(&self, old: Option<&Gravestone>, purse: u64, world: &str, feet: [f32; 3]) -> Fell {
        let merge = self.death.gravestones.on_second_death == "merge";
        let kept = old.filter(|_| merge).map_or(0, |s| s.coin);
        Fell {
            stone: Gravestone {
                world: world.to_string(),
                feet,
                coin: kept + purse,
            },
            from_purse: purse,
            merged: old.is_some(),
        }
    }

    /// The stone is recovered `how`: it goes, its coin comes back (as the
    /// data says), and part of the debt is forgiven. `spell_share`: the
    /// resurrection spell's share of the debt (only for a resurrection).
    /// `None` when there is no stone.
    pub fn recover(
        &self,
        stone: &mut Option<Gravestone>,
        how: Recover,
        progress: &mut Progress,
        spell_share: f32,
    ) -> Result<Option<Recovered>, LoadError> {
        let r = self.recovery(how)?;
        let coin = self.coin_back(stone.as_ref(), how)?;
        if stone.take().is_none() {
            return Ok(None);
        }
        let share = match &r.debt_removed {
            DebtRemoved::Share(x) => *x,
            DebtRemoved::From(_) => spell_share,
        };
        let debt_off = self.forgive_debt(progress, share);
        Ok(Some(Recovered {
            how,
            coin,
            debt_off,
        }))
    }

    /// The copper that recovering `stone` this way puts back into the purse.
    /// It can pay for the recovery itself: whoever fell has an empty purse.
    pub fn coin_back(&self, stone: Option<&Gravestone>, how: Recover) -> Result<u64, LoadError> {
        let returns = self.recovery(how)?.returns_coin;
        Ok(stone.filter(|_| returns).map_or(0, |s| s.coin))
    }

    fn recovery(&self, how: Recover) -> Result<&crate::world_rules::Recovery, LoadError> {
        self.death
            .recovery
            .get(how.key())
            .ok_or_else(|| LoadError(format!("death.json: no recovery `{}`", how.key())))
    }

    /// What a recovery costs at `level` (copper), if it has a price.
    pub fn recovery_price(&self, how: Recover, level: u32) -> Result<u64, LoadError> {
        match &self.recovery(how)?.price {
            Some(p) => self.price(p, level),
            None => Ok(0),
        }
    }

    /// How close to the stone a walk back must come (metres).
    pub fn walk_back_reach(&self) -> f32 {
        self.recovery(Recover::WalkBack)
            .ok()
            .and_then(|r| r.reach)
            .unwrap_or(3.0)
    }

    /// Seconds a fallen character may wait at the body before they are
    /// released on their own.
    pub fn release_wait(&self) -> f32 {
        self.death.release.wait_limit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    

    use crate::test_rules as rules;

    #[test]
    fn a_death_puts_the_purse_in_the_stone_and_a_second_merges() {
        let r = rules();
        let f = r.fall(None, 250, "w", [1.0, 0.0, 2.0]);
        assert_eq!(f.stone.coin, 250);
        assert!(!f.merged);
        let g = r.fall(Some(&f.stone), 40, "w", [9.0, 0.0, 9.0]);
        assert_eq!(g.stone.coin, 290, "the old stone's coin moves over");
        assert_eq!(
            g.stone.feet,
            [9.0, 0.0, 9.0],
            "the new stone is where they fell again"
        );
        assert!(g.merged);
    }

    #[test]
    fn recoveries_return_coin_and_forgive_as_the_data_says() {
        let r = rules();
        let stone = || Some(r.fall(None, 100, "w", [0.0; 3]).stone);
        let p0 = Progress {
            level: 20,
            xp: 0.0,
            debt: 1000.0,
        };
        // Walking back: coin back, half the debt gone.
        let (mut s, mut p) = (stone(), p0);
        let got = r
            .recover(&mut s, Recover::WalkBack, &mut p, 0.0)
            .unwrap()
            .unwrap();
        assert_eq!(got.coin, 100);
        assert!((p.debt - 500.0).abs() < 1e-3, "{p:?}");
        assert!(s.is_none());
        // An inn and the grave-keeper keep the debt.
        for how in [Recover::InnRest, Recover::GraveKeeper] {
            let (mut s, mut p) = (stone(), p0);
            let got = r.recover(&mut s, how, &mut p, 0.0).unwrap().unwrap();
            assert_eq!((got.coin, p.debt), (100, 1000.0));
        }
        // A resurrection takes the spell's share.
        let (mut s, mut p) = (stone(), p0);
        r.recover(&mut s, Recover::Resurrection, &mut p, 0.96)
            .unwrap()
            .unwrap();
        assert!((p.debt - 40.0).abs() < 1e-2, "{p:?}");
        // Nothing to recover without a stone.
        let mut none = None;
        let mut p = p0;
        assert!(r
            .recover(&mut none, Recover::WalkBack, &mut p, 0.0)
            .unwrap()
            .is_none());
        assert_eq!(p.debt, 1000.0);
    }

    #[test]
    fn the_paid_recoveries_cost_coin_and_walking_back_is_free() {
        let r = rules();
        assert_eq!(r.recovery_price(Recover::WalkBack, 20).unwrap(), 0);
        assert!(r.recovery_price(Recover::InnRest, 20).unwrap() > 0);
        let inn = r.recovery_price(Recover::InnRest, 20).unwrap();
        let keeper = r.recovery_price(Recover::GraveKeeper, 20).unwrap();
        assert!(
            keeper > inn,
            "the grave-keeper's quick recall costs more than a night"
        );
        assert!(r.walk_back_reach() > 1.0);
    }
}
