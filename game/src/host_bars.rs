//! The action bars in the world (`solvane_rules::bars`): the host keeps them
//! in the player's kit (saved with the character), settles newly learned
//! abilities into free slots, and lets the player arrange them out of a fight.

use super::{Event, Host};
use crate::intent::PlayerId;
use solvane_rules::bars::ActionBars;

impl Host {
    /// Puts the abilities `who` has that were never placed into free slots
    /// (after joining and whenever the sheet is rebuilt: a level-up, the GM
    /// switch). Tells the player about any that found no room.
    pub(super) fn settle_bars(&mut self, who: PlayerId) {
        let Some(p) = self.players.get(&who) else {
            return;
        };
        let ids: Vec<String> = self
            .fight
            .unit(p.unit)
            .sheet()
            .abilities
            .iter()
            .filter(|a| !a.pastime())
            .map(|a| a.id.clone())
            .collect();
        let Some(p) = self.players.get_mut(&who) else {
            return;
        };
        let before = p.kit.bars.clone();
        let homeless = p.kit.bars.settle(ids.iter().map(|s| s.as_str()));
        if p.kit.bars != before {
            self.emit(Event::BarsSet { who, homeless });
        }
    }

    /// `who` arranged their bars: out of a fight, and only with abilities they have.
    pub(super) fn set_bars(&mut self, who: PlayerId, bars: ActionBars) {
        let why = (|| {
            let p = self.players.get(&who).ok_or("no such player")?;
            if p.dead_since.is_some() {
                return Err("You are dead.".to_string());
            }
            if self.fight.unit(p.unit).engaged() {
                return Err("Not while you are fighting.".to_string());
            }
            // Abilities of the sheet, and any already on the bars that the
            // sheet lacks now (the GM's powers while the switch is off).
            let sheet = self.fight.unit(p.unit).sheet();
            let old = p.kit.bars.slots.iter().flatten().flatten();
            bars.check(
                sheet
                    .abilities
                    .iter()
                    .map(|a| a.id.as_str())
                    .chain(old.map(|s| s.as_str())),
            )
        })();
        match why {
            Ok(()) => {
                if let Some(p) = self.players.get_mut(&who) {
                    let mut bars = bars;
                    // Everything the player has counts as placed once: an
                    // ability they leave off stays off.
                    bars.known.extend(p.kit.bars.known.iter().cloned());
                    p.kit.bars = bars;
                }
                self.emit(Event::BarsSet {
                    who,
                    homeless: vec![],
                });
            }
            Err(why) => self.emit(Event::BarsRefused { who, why }),
        }
    }
}
