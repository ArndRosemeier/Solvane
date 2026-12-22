//! The host's side of the bank (`economy.json` bank, `services.json`
//! banker): one vault per character, opened at any banker; the inner
//! sanctum's cells take things only while the player stands Warmly or
//! better with the banker's faction; the Heirloom Chest is shared by the
//! characters of one machine and is laid into the inventory only there
//! ([`Host::set_heirloom`]), never on a host a guest joins.
//!
//! The vault and the chest are inventory places (`Loc::Vault`,
//! `Loc::Heirloom`): moving things in and out is the ordinary `ItemOp`;
//! this file only says when an op that touches them is allowed.

use super::{Host, TRADE_M};
use crate::intent::PlayerId;
use solvane_rules::inventory::{ItemOp, Loc, Stack};

/// The tier the inner sanctum opens at (`economy.json` bank note).
pub const SANCTUM_TIER: &str = "warmly";

/// A banker as a player meets them now.
#[derive(Clone, Debug, PartialEq)]
pub struct BankDoor {
    pub banker: String,
    /// The inner sanctum takes things.
    pub sanctum: bool,
    /// The faction it opens with, by name (`None`: a banker of no faction opens it to all).
    pub sanctum_with: Option<String>,
}

/// The places an op takes from or puts into.
fn op_places(op: &ItemOp) -> Vec<Loc> {
    match op {
        ItemOp::Move { from, to } | ItemOp::Split { from, to, .. } => vec![*from, *to],
        ItemOp::Equip { from }
        | ItemOp::Sell { from, .. }
        | ItemOp::Destroy { from }
        | ItemOp::Give { from, .. } => vec![*from],
        ItemOp::Repair { at } => vec![*at],
        _ => vec![],
    }
}

impl Host {
    /// The nearest banker `who` stands by, if any.
    pub fn banker_near(&self, who: PlayerId) -> Option<String> {
        let p = self.players.get(&who)?;
        let book = self.quests()?;
        (book.file.people.iter())
            .filter(|n| n.serves.as_deref() == Some("banker"))
            .filter_map(|n| Some((super::interaction_distance(p.feet, self.quest_person(&n.id)?), n)))
            .filter(|(d, _)| *d <= TRADE_M)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, n)| n.id.clone())
    }

    /// Whether `who` may use the bank at `banker` now, and the sanctum's state;
    /// the line for the player if not.
    pub fn bank_counter(&self, who: PlayerId, banker: &str) -> Result<BankDoor, String> {
        let book = self.quests().ok_or(super::Refused::NoOne.message())?;
        let np = book.person(banker).ok_or(super::Refused::NoOne.message())?;
        if np.serves.as_deref() != Some("banker") {
            return Err(format!("{} keeps no vaults", np.name));
        }
        let p = self
            .player(who)
            .ok_or(super::Refused::UnknownPlayer.message())?;
        if p.dead_since.is_some() {
            return Err(super::Refused::Dead.message().into());
        }
        let at = self
            .quest_person(banker)
            .ok_or(super::Refused::NoOne.message())?;
        if super::interaction_distance(p.feet, at) > TRADE_M {
            return Err(format!("You are too far from {}", np.name));
        }
        let standing = np.faction.as_deref().map(|f| self.standing_of(who, f));
        if self.rules.trade_mod(standing, &p.kit.race).is_none() {
            return Err(format!("{} will not open the vaults to you", np.name));
        }
        let warm = (self.rules.factions.tiers.iter())
            .find(|t| t.id == SANCTUM_TIER)
            .map_or(f32::INFINITY, |t| t.min);
        Ok(BankDoor {
            banker: banker.to_string(),
            sanctum: standing.is_none_or(|s| s >= warm),
            sanctum_with: np.faction.as_deref().map(|f| {
                self.rules
                    .faction(f)
                    .map_or(f.to_string(), |d| d.name.clone())
            }),
        })
    }

    /// Whether `op` may run for `who`: an op that touches the bank needs a
    /// banker by them, and puts into the inner sanctum need Warmly.
    pub(super) fn bank_allows(&self, who: PlayerId, op: &ItemOp) -> Result<(), String> {
        let places = op_places(op);
        if !places.iter().any(|l| l.banked()) {
            return Ok(());
        }
        let banker = self
            .banker_near(who)
            .ok_or("You must be at a banker".to_string())?;
        let door = self.bank_counter(who, &banker)?;
        if door.sanctum {
            return Ok(());
        }
        let slots = self.rules.economy.bank.slots as u8;
        let p = self
            .player(who)
            .ok_or(super::Refused::UnknownPlayer.message())?;
        let sanctum = |l: &Loc| matches!(l, Loc::Vault(i) if *i >= slots);
        // What goes into a place: the `to` of a move or split, and the
        // `from` of a move onto something (a swap).
        let puts_in = match op {
            ItemOp::Move { from, to } => {
                sanctum(to) || (sanctum(from) && p.inventory.get(*to).is_some())
            }
            ItemOp::Split { to, .. } => sanctum(to),
            _ => false,
        };
        if puts_in {
            let with = door.sanctum_with.unwrap_or_else(|| "the city".into());
            return Err(format!(
                "The inner sanctum opens to those who stand Warmly with {with}"
            ));
        }
        Ok(())
    }

    /// Lays the machine's Heirloom Chest into `who`'s inventory (the local
    /// player only: a guest's chest stays on their own machine).
    pub fn set_heirloom(&mut self, who: PlayerId, cells: Vec<Option<Stack>>) {
        let rules = self.rules;
        if let Some(p) = self.players.get_mut(&who) {
            p.inventory.set_heirloom(rules, cells);
        }
    }

    /// The Heirloom Chest as `who` holds it now, for the machine's file.
    pub fn heirloom_of(&self, who: PlayerId) -> Option<Vec<Option<Stack>>> {
        let cells = self.players.get(&who)?.inventory.heirloom_cells();
        (!cells.is_empty()).then(|| cells.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{Event, OpenGround};
    use crate::intent::Intent;
    use solvane_rules::quests::QuestBook;
    use solvane_rules::Rules;
    use std::path::PathBuf;
    use std::sync::{Arc, OnceLock};

    fn rules() -> &'static Rules {
        static R: OnceLock<Rules> = OnceLock::new();
        R.get_or_init(|| {
            Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        })
    }

    fn host() -> (Host, PlayerId) {
        let at =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/world/veridia/quests.json");
        let mut h = Host::new(rules(), OpenGround, "Downs", vec![]);
        h.set_quests(Arc::new(QuestBook::load(at, rules()).unwrap()));
        let me = h.join("Ysra", [0.0, 0.0, 0.0], 0.0);
        h.set_quest_person("mercer_quill", [2.0, 0.0, 0.0]);
        (h, me)
    }

    /// A thing in the bags: something worn taken off.
    fn carried(h: &mut Host, me: PlayerId) -> Loc {
        let slot = (0..20u8)
            .find(|i| h.player(me).unwrap().inventory.get(Loc::Worn(*i)).is_some())
            .expect("the default kit wears something");
        h.apply_intent(me, Intent::Item(ItemOp::Unequip { slot }));
        (h.player(me).unwrap().inventory.cells().into_iter())
            .find_map(|(l, s)| s.map(|_| l))
            .expect("taken off into the bags")
    }

    fn refused(h: &mut Host) -> bool {
        (h.take_events().iter()).any(|e| matches!(e.event, Event::ServiceRefused { .. }))
    }

    fn mv(from: Loc, to: Loc) -> Intent {
        Intent::Item(ItemOp::Move { from, to })
    }

    #[test]
    fn the_vault_opens_only_at_a_banker_and_the_sanctum_at_warmly() {
        let (mut h, me) = host();
        let from = carried(&mut h, me);
        let thing = h.player(me).unwrap().inventory.get(from).unwrap().clone();
        // Away from the banker: refused.
        h.put_player(me, [40.0, 0.0, 0.0], 0.0);
        h.take_events();
        h.apply_intent(me, mv(from, Loc::Vault(0)));
        assert!(refused(&mut h));
        // At the banker: into the vault and out again.
        h.put_player(me, [0.0, 0.0, 0.0], 0.0);
        h.apply_intent(me, mv(from, Loc::Vault(0)));
        assert_eq!(
            h.player(me)
                .unwrap()
                .inventory
                .get(Loc::Vault(0))
                .map(|s| s.id),
            Some(thing.id)
        );
        // The sanctum (cell 32 on) takes nothing at their standing.
        h.apply_intent(me, mv(Loc::Vault(0), Loc::Vault(40)));
        assert!(refused(&mut h));
        let f = (h
            .quests()
            .unwrap()
            .person("mercer_quill")
            .unwrap()
            .faction
            .clone())
        .unwrap();
        let increase = 900.0 - h.standing_of(me, &f);
        h.change_standing(me, &[(f, increase)]);
        h.apply_intent(me, mv(Loc::Vault(0), Loc::Vault(40)));
        assert!(h
            .player(me)
            .unwrap()
            .inventory
            .get(Loc::Vault(40))
            .is_some());
    }

    /// What lies in the bank is reached at a banker, not at a shop's counter
    /// or over a trade between players.
    #[test]
    fn banked_things_are_neither_sold_nor_traded_away_from_a_banker() {
        use crate::host::ExchangeOp;
        use crate::host::TradeOp;
        let (mut h, me) = host();
        let from = carried(&mut h, me);
        let bo = h.join("Bo", [0.0, 0.0, 2.0], 180.0);
        let vendor = "odran_flint";
        h.set_quest_person(vendor, [80.0, 0.0, 0.0]);
        // Laid on the table, then taken to the bank: it is not on the table any more.
        let x = |h: &mut Host, who, op| h.apply_intent(who, Intent::Exchange(op));
        x(&mut h, me, ExchangeOp::Ask { with: bo });
        x(&mut h, bo, ExchangeOp::Answer { accept: true });
        x(&mut h, me, ExchangeOp::Put { from, count: 1 });
        h.apply_intent(me, mv(from, Loc::Vault(0)));
        let banked = |h: &Host| h.inventory(me).unwrap().get(Loc::Vault(0)).is_some();
        assert!(banked(&h));
        x(&mut h, me, ExchangeOp::Accept(true));
        x(&mut h, bo, ExchangeOp::Accept(true));
        assert!(banked(&h), "not handed over out of the vault");
        x(&mut h, me, ExchangeOp::Remove { index: 0 });
        x(&mut h, me, ExchangeOp::Put { from: Loc::Vault(0), count: 1 });
        assert!(h.exchange(me).unwrap().sides[0].things.is_empty());
        x(&mut h, me, ExchangeOp::Cancel);
        // Far from the banker, at a shop.
        h.put_player(me, [80.0, 0.0, 0.0], 0.0);
        let sell = |from| Intent::Trade(TradeOp::Sell { vendor: vendor.into(), from, count: 1 });
        h.apply_intent(me, sell(Loc::Vault(0)));
        assert!(banked(&h), "not sold out of the vault");
        // The same thing out of the bags does sell there.
        h.put_player(me, [0.0, 0.0, 0.0], 0.0);
        h.apply_intent(me, mv(Loc::Vault(0), from));
        h.put_player(me, [80.0, 0.0, 0.0], 0.0);
        h.apply_intent(me, sell(from));
        assert!(h.inventory(me).unwrap().get(from).is_none());
    }

    #[test]
    fn the_heirloom_chest_is_only_where_it_was_laid_in() {
        let (mut h, me) = host();
        let from = carried(&mut h, me);
        h.take_events();
        h.apply_intent(me, mv(from, Loc::Heirloom(0)));
        assert!(
            h.player(me)
                .unwrap()
                .inventory
                .get(Loc::Heirloom(0))
                .is_none(),
            "no chest on a guest"
        );
        h.set_heirloom(me, vec![]);
        h.apply_intent(me, mv(from, Loc::Heirloom(0)));
        let kept = h.heirloom_of(me).unwrap();
        assert_eq!(kept.len(), rules().economy.bank.shared_chest_slots as usize);
        assert!(kept[0].is_some());
        // Never part of the character's save.
        let json = serde_json::to_string(&h.player(me).unwrap().inventory).unwrap();
        assert!(!json.contains("heirloom"));
    }
}
