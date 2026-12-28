//! A character chooses one path in the augment book. A change replaces the
//! entire sheet via sheet_for, just like gear, a lesson, a save or a guest.

use super::{sheet_for, Event, Host, Kit, PlayerId};
use solvane_rules::{data::MasteryDef, save::CharacterSave, Rules};

/// Mutate only via Host::choose_mastery during play.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub(crate) struct Path(Option<String>);

impl Kit {
    pub(super) fn restore_mastery(&mut self, rules: &Rules, save: &CharacterSave) {
        self.mastery = Path(save.mastery.clone());
        self.fit_mastery(rules);
    }

    /// Reconcile old saves, a forced level change, or a new calling in the dojo.
    pub(super) fn fit_mastery(&mut self, rules: &Rules) {
        if self.level < rules.progression.masteries.tier_levels[0]
            || self
                .mastery()
                .is_some_and(|id| rules.mastery(&self.class, id).is_err())
        {
            self.mastery = Path::default();
        }
    }

    pub fn mastery(&self) -> Option<&str> {
        self.mastery.0.as_deref()
    }
}

/// Read the same eligibility for the book and for a received intent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MasteryState {
    Ready,
    Locked(u32),
    Busy,
    Meditate,
}

impl MasteryState {
    pub fn reason(self) -> Option<String> {
        Some(match self {
            Self::Ready => return None,
            Self::Locked(level) => format!("Choose your first path at level {level}."),
            Self::Busy => {
                "Choose a path while alive, between fights, casts and augment changes.".into()
            }
            Self::Meditate => "Meditate to change your path for free.".into(),
        })
    }
}

pub struct MasteryChoice {
    pub current: Option<&'static MasteryDef>,
    pub state: MasteryState,
}

impl Host {
    /// The player's own seat, including an old character with no choice yet.
    pub fn mastery_choice(&self, who: PlayerId) -> MasteryChoice {
        use MasteryState::*;
        let Some(p) = self.player(who) else {
            return MasteryChoice {
                current: None,
                state: Busy,
            };
        };
        let level = self.rules.progression.masteries.tier_levels[0];
        let current = p
            .kit
            .mastery()
            .and_then(|id| self.rules.mastery(&p.kit.class, id).ok());
        let unit = self.fight.unit(p.unit);
        let state = if p.kit.level < level {
            Locked(level)
        } else if !unit.alive()
            || p.dead_since.is_some()
            || p.respec.is_some()
            || unit.engaged()
            || unit.casting()
            || unit.auto_attacking()
        {
            Busy
        } else if current.is_some() && !unit.meditating() {
            Meditate
        } else {
            Ready
        };
        MasteryChoice { current, state }
    }

    pub(super) fn choose_mastery(&mut self, who: PlayerId, id: &str) {
        let result = (|| {
            let choice = self.mastery_choice(who);
            if let Some(why) = choice.state.reason() {
                return Err(why);
            }
            let p = self.player(who).ok_or("Unknown player.")?;
            let path = self
                .rules
                .mastery(&p.kit.class, id)
                .map_err(|_| "That path does not belong to your calling.")?;
            if p.kit.mastery() == Some(id) {
                return Err("You already follow that path.".to_string());
            }
            let mut kit = p.kit.clone();
            kit.mastery = Path(Some(path.id.clone()));
            let sheet = sheet_for(self.rules, &p.inventory, &kit, &p.name, false)?;
            Ok((kit.mastery, sheet, path.name.clone()))
        })();
        match result {
            Ok((path, sheet, name)) => {
                self.players
                    .get_mut(&who)
                    .expect("checked above")
                    .kit
                    .mastery = path;
                self.install_sheet(who, sheet);
                self.emit(Event::MasteryChosen { who, path: name });
            }
            Err(why) => self.emit(Event::MasteryRefused { who, why }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::{OpenGround, XpFrom};
    use crate::intent::Intent;
    use solvane_rules::{sheet::Sheet, test_rules};

    fn sheet(h: &Host, who: PlayerId) -> &Sheet {
        h.fight().unit(h.player(who).unwrap().unit).sheet()
    }

    fn reach(h: &mut Host, who: PlayerId, level: u32) {
        let start = h.player(who).unwrap().kit.level;
        let xp = (start..level).map(|l| h.rules().xp_to_next(l)).sum::<f32>();
        h.grant_xp(
            who,
            xp + 1.,
            XpFrom::Quest {
                id: "mastery".into(),
            },
        );
        assert_eq!(h.player(who).unwrap().kit.level, level);
    }

    fn refused(h: &mut Host, who: PlayerId, path: &str) {
        h.take_events();
        let was = h.player(who).unwrap().kit.mastery().map(str::to_string);
        h.apply_intent(who, Intent::Mastery(path.into()));
        assert!(h.take_events().iter().any(|e| matches!(e.event,
            Event::MasteryRefused { who: w, .. } if w == who)));
        assert_eq!(h.player(who).unwrap().kit.mastery(), was.as_deref());
    }

    #[test]
    fn mastery_requires_an_open_path_of_your_own_and_rest_to_switch() {
        let r = test_rules();
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let me = h
            .join_as("Ava", Kit::new("wizard", "human", 19), [0.; 3], 0.)
            .unwrap();
        let other = h
            .join_as("Linn", Kit::new("wizard", "human", 20), [0.; 3], 0.)
            .unwrap();
        let first = "frost_binder";
        refused(&mut h, me, first);
        reach(&mut h, me, 20);
        refused(&mut h, me, "stone_binder");
        h.apply_intent(me, Intent::Mastery(first.into()));
        assert_eq!(h.player(me).unwrap().kit.mastery(), Some(first));
        assert!(sheet(&h, me).augments.contains_key("spark_lance"));
        assert!(!sheet(&h, other).augments.contains_key("spark_lance"));
        refused(&mut h, me, "pyre_savant");
        h.apply_intent(me, Intent::Meditate);
        h.apply_intent(me, Intent::Mastery("pyre_savant".into()));
        let current = h.fight().unit(h.player(me).unwrap().unit);
        assert!(current
            .statuses(h.time_s())
            .any(|(s, ..)| s.id == "savant_focus"));
        assert!(!current.sheet().augments.contains_key("spark_lance"));
        h.fight.engage();
        refused(&mut h, other, first);
        refused(&mut h, me, first);
    }

    #[test]
    fn mastery_choices_travel_as_intents_and_refits_use_the_live_sheet() {
        let r = test_rules();
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let me = h
            .join_as("Ava", Kit::new("wizard", "human", 50), [0.; 3], 0.)
            .unwrap();
        h.apply_intent(me, Intent::Mastery("pyre_savant".into()));
        h.refit(me);
        assert!(sheet(&h, me)
            .passives
            .iter()
            .any(|s| s.id == "savant_focus"));
        h.bench_class(me, "warrior").unwrap();
        assert_eq!(h.player(me).unwrap().kit.mastery(), None);
        for source in [
            include_str!("augment_ui/mastery.rs"),
            include_str!("host_items.rs"),
            include_str!("host_augments.rs"),
            include_str!("host_training.rs"),
            include_str!("host_xp.rs"),
        ] {
            assert!(!source.contains("kit.mastery ="));
            assert!(!source.contains(".choose_mastery("));
        }
    }

    #[test]
    fn mastery_prices_and_effects_follow_each_tier_and_leave_on_a_swap() {
        let r = test_rules();
        let mut h = Host::new(r, OpenGround, "Downs", vec![]);
        let me = h
            .join_as("Tilla", Kit::new("wizard", "human", 34), [0.; 3], 0.)
            .unwrap();
        let blink = |host: &Host| {
            sheet(host, me)
                .abilities
                .iter()
                .find(|a| a.id == "phase_blink")
                .unwrap()
                .costs
                .clone()
        };
        let bare = blink(&h);
        h.apply_intent(me, Intent::Mastery("frost_binder".into()));
        assert_eq!(blink(&h), bare);
        reach(&mut h, me, 35);
        assert_ne!(blink(&h), bare);
        let mut book = crate::augment_ui::abilities(r, "wizard", sheet(&h, me));
        h.mastery_choice(me)
            .current
            .unwrap()
            .price_abilities(35, &mut book);
        assert_eq!(
            blink(&h),
            book.iter().find(|a| a.id == "phase_blink").unwrap().costs
        );
        reach(&mut h, me, 49);
        assert!(!sheet(&h, me).augments.contains_key("rune_of_the_spire"));
        reach(&mut h, me, 50);
        assert_eq!(sheet(&h, me).augments["rune_of_the_spire"].len(), 1);
        h.apply_intent(me, Intent::Meditate);
        h.apply_intent(me, Intent::Mastery("pyre_savant".into()));
        assert_eq!(blink(&h), bare);
        assert!(!sheet(&h, me).augments.contains_key("rune_of_the_spire"));
    }
}
