//! Real items on a character: what the worn items add to the sheet
//! ([`Rules::worn_gear`], the counterpart of the simulator's
//! [`Rules::model_gear`]). A fresh kit rolled for a class comes from
//! [`Rules::loot`] (`LootSource::Kit`, the pin that keeps the two in step).

use crate::data::{Attr, DamageType, Rarity, WeaponStyle, ATTRS};
use crate::inventory::{paperdoll_index, Inventory};
use crate::items::{AspectDef, ItemStat, Slot};
use crate::load::{LoadError, Rules};
use crate::loot::Item;
use crate::sheet::GearSum;
use std::collections::BTreeMap;

/// One worn item and its durability (`items.json` → `durability`).
#[derive(Debug, Clone, Copy)]
pub struct Worn<'a> {
    pub item: &'a Item,
    pub durability: f32,
}

impl<'a> Worn<'a> {
    /// Only intact equipment contributes stats or enchantments to the wearer.
    pub fn intact(&self, rules: &Rules) -> Option<&'a Item> {
        rules.items.durability.intact(self.durability).then_some(self.item)
    }
}

/// A kite shield's block chance: shields scale the class's block by their own against it.
const REFERENCE_SHIELD_BLOCK: f32 = 0.18;

fn attr_of(s: ItemStat) -> Option<Attr> {
    Some(match s {
        ItemStat::Str => Attr::Str,
        ItemStat::Dex => Attr::Dex,
        ItemStat::Res => Attr::Res,
        _ => return None,
    })
}

/// Automatic movement changes from the worn footwear, sampled by the host.
#[derive(serde::Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct GearMotion {
    pub run_multiplier: f32,
    pub jump_multiplier: f32,
    pub fire_steps: bool,
}

impl Default for GearMotion {
    fn default() -> Self {
        Self {
            run_multiplier: 1.0,
            jump_multiplier: 1.0,
            fire_steps: false,
        }
    }
}

/// The id of the status that carries worn gear's combat stats.
pub const GEAR_STATUS: &str = "worn_gear";
/// The tag of a status that is simply part of the unit (worn gear's stats):
/// no HUD icon, no look and no sound (`sounds.json` `quiet_tags`).
pub const PASSIVE_TAG: &str = "passive";

impl crate::data::StatusDef {
    /// Only the permanent enchantment carries this tag. Its triggered effects stand alone.
    pub fn is_enchantment(&self) -> bool {
        self.toggle && self.tags.iter().any(|tag| tag == "aspect")
    }

    /// The buff bar shows changes in combat. Worn bonuses belong on the character sheet.
    pub fn shows_on_buff_bar(&self) -> bool {
        !self.is_enchantment() && !self.tags.iter().any(|tag| tag == PASSIVE_TAG)
    }
}

/// Worn gear's stats that the fight reads (healing power, regeneration,
/// lifesteal, ... see [`ItemStat::takes_effect`]) as one quiet passive status
/// on the sheet: they work through the effects seam like any buff.
pub fn gear_status(stats: &BTreeMap<ItemStat, f32>) -> Option<crate::data::StatusDef> {
    use crate::data::{StatMod, StatusDef, Who};
    use crate::items::StatUse;
    let mods: Vec<StatMod> = stats
        .iter()
        .filter_map(|(s, v)| match s.takes_effect() {
            StatUse::Fight(stat, factor) if *v != 0.0 => Some(StatMod {
                stat,
                value: v * factor,
                per_level: 0.0,
            }),
            _ => None,
        })
        .collect();
    (!mods.is_empty()).then(|| StatusDef {
        id: GEAR_STATUS.into(),
        on: Who::Caster,
        duration: 0.0,
        toggle: true,
        tags: vec![PASSIVE_TAG.into()],
        mods,
        cc: None,
        periodic: None,
        absorb: None,
        upkeep: None,
        procs: vec![],
        group: None,
        max_stacks: 1,
        break_chance_on_hit: 0.0,
        charm_break_mult: 1.0,
        resist: None,
        unresistable: false,
        form: None,
        pastime: None,
        outnumbered: 0.0,
    })
}

impl Rules {
    /// What an item does by being the kind of thing it is (its base's
    /// `property` in `items.json`): plain items too. Worked out from the data
    /// when worn, so every item of the base has it, old ones included.
    pub fn item_property(&self, item: &Item) -> BTreeMap<ItemStat, f32> {
        let mut out = BTreeMap::new();
        let Ok(b) = self.base(&item.base) else {
            return out;
        };
        if b.property.is_empty() {
            return out;
        }
        let points = self.item_budget(item.ilvl, Rarity::Common, self.items.slots[&b.slot].budget)
            * item.quality
            * self.items.property_share;
        for s in &b.property {
            let def = &self.items.stats[&s.stat];
            let mut v = points * s.share / def.cost;
            if def.cap > 0.0 {
                v = v.min(def.cap);
            }
            let m = 10f32.powi(def.decimals as i32);
            // At least the smallest step it shows: a property never reads 0.
            v = ((v * m).round() / m).max(1.0 / m);
            out.insert(s.stat, v);
        }
        out
    }

    /// Resolve once through the same eligibility check used at generation.
    pub fn item_aspect(&self, item: &Item) -> Option<&AspectDef> {
        let id = item.aspect.as_deref()?;
        let aspect = self.loot.aspects.iter().find(|a| a.id == id)?;
        let base = self.base(&item.base).ok()?;
        (item.slot == base.slot && self.aspect_allowed(aspect, base)).then_some(aspect)
    }

    pub fn aspect_tags<'a>(&'a self, item: &Item) -> impl Iterator<Item = &'a str> {
        self.item_aspect(item)
            .into_iter()
            .flat_map(|aspect| aspect.tags.iter().map(String::as_str))
    }

    pub fn gear_motion(&self, inventory: &Inventory) -> GearMotion {
        inventory
            .worn_at(paperdoll_index(Slot::Feet))
            .filter(|s| self.items.durability.intact(s.durability))
            .and_then(|s| s.thing.gear())
            .and_then(|item| self.item_aspect(item))
            .and_then(|a| a.motion)
            .unwrap_or_default()
    }

    /// What `worn` adds to a sheet of `class`. Broken items (durability at
    /// `broken_at`) add nothing; `fractured` (the death echo, `death.json`) scales everything
    /// worn by `1 - echo_penalty`. Bare hands hit like a Common weapon of level 1.
    pub fn worn_gear(
        &self,
        class: &str,
        worn: &[Worn],
        fractured: bool,
    ) -> Result<GearSum, LoadError> {
        let cl = self.class(class)?;
        let cu = self
            .items
            .class_use
            .get(class)
            .ok_or_else(|| LoadError(format!("items.json: class_use has no `{class}`")))?;
        let mult = if fractured {
            1.0 - self.death.echo_penalty
        } else {
            1.0
        };
        let live: Vec<&Item> = worn
            .iter()
            .filter_map(|w| w.intact(self))
            .collect();
        let mut attrs: BTreeMap<Attr, f32> = ATTRS.iter().map(|a| (*a, 0.0)).collect();
        let mut stats: BTreeMap<ItemStat, f32> = BTreeMap::new();
        let mut armor = 0.0;
        let mut passives = vec![];
        for it in &live {
            armor += it.armor * mult;
            let property = self.item_property(it);
            for (s, v) in it.stats.iter().chain(&property) {
                match (attr_of(*s), s) {
                    (Some(a), _) => *attrs.get_mut(&a).expect("all attrs") += v * mult,
                    (None, ItemStat::Armor) => armor += v * mult,
                    (None, _) => *stats.entry(*s).or_insert(0.0) += v * mult,
                }
            }
            if let Some(a) = self.item_aspect(it) {
                passives.push(a.status.clone());
            }
        }
        passives.extend(gear_status(&stats));
        let in_slot = |s: Slot| live.iter().find(|i| i.slot == s).copied();
        let main = live
            .iter()
            .find(|i| matches!(i.slot, Slot::MainHand | Slot::TwoHand) && i.weapon.is_some())
            .copied();
        let off_weapon = live
            .iter()
            .filter(|i| i.slot == Slot::MainHand && i.weapon.is_some())
            .nth(1)
            .copied();
        let ranged = in_slot(Slot::Ranged).filter(|i| i.weapon.is_some());
        let shield = live
            .iter()
            .find(|i| i.slot == Slot::OffHand && i.block > 0.0)
            .map(|i| i.block / REFERENCE_SHIELD_BLOCK);

        // The weapon the class fights with: its bow for an archer, else what is in the hands.
        let (weapon, ranged_weapon) = match (cl.weapon.style, ranged, main) {
            (WeaponStyle::Ranged, Some(r), _) => (Some(r), true),
            (_, _, Some(m)) => (Some(m), false),
            (_, Some(r), None) => (Some(r), true),
            _ => (None, false),
        };
        let (dps, delay, dtype, magic, weapon_skill) =
            self.hands_arms(weapon, off_weapon.filter(|_| !ranged_weapon && cu.dual_wield))?;
        // A bow class with blades too: what it swings at a foe up close. Bare
        // hands when the hands are empty; nothing when it has no bow at all.
        let close = match (&cl.weapon.close, ranged_weapon) {
            (Some(c), true) => {
                let off = off_weapon.filter(|_| cu.dual_wield);
                let (dps, delay, dtype, magic, skill) = self.hands_arms(main, off)?;
                Some(crate::sheet::CloseArms {
                    within: c.within,
                    weapon_dps: dps * mult,
                    delay,
                    weapon_type: dtype,
                    magic_weapon: magic,
                    skill,
                    skill_mult: 1.0,
                })
            }
            _ => None,
        };
        let with_budget: Vec<u32> = live
            .iter()
            .filter(|i| self.items.slots[&i.slot].budget > 0.0)
            .map(|i| i.ilvl)
            .collect();
        let ilvl = if with_budget.is_empty() {
            0
        } else {
            (with_budget.iter().sum::<u32>() as f32 / with_budget.len() as f32).round() as u32
        };
        Ok(GearSum {
            attrs,
            armor,
            weapon_dps: dps * mult,
            delay,
            weapon_type: dtype,
            magic_weapon: magic,
            ranged_weapon,
            weapon_skill,
            close,
            shield,
            ilvl,
            stats,
            passives,
        })
    }

    /// What one weapon (and a second one in the off hand, for a class that
    /// fights with two) hits with: DPS, delay, damage type, magic and the
    /// weapon skill it counts under. Bare hands hit like a Common weapon of
    /// level 1.
    fn hands_arms(
        &self,
        weapon: Option<&Item>,
        off: Option<&Item>,
    ) -> Result<(f32, f32, DamageType, bool, String), LoadError> {
        let kind = match weapon {
            Some(w) => Some(self.base(&w.base)?.kind.as_str()),
            None => None,
        };
        let skill = self
            .progression
            .skills
            .weapon_skill(kind)
            .unwrap_or("hand_to_hand")
            .to_string();
        let (mut dps, delay, dtype, magic) = match weapon {
            Some(w) => {
                let ws = w.weapon.as_ref().expect("filtered on weapon");
                (ws.dps, ws.delay, ws.damage_type, w.magic)
            }
            None => (
                self.items.weapon_dps.at(1.0) * self.items.rarities[&Rarity::Common].weapon,
                2.0,
                DamageType::Blunt,
                false,
            ),
        };
        if let Some(off) = off {
            dps += off.weapon.as_ref().expect("filtered on weapon").dps * self.items.off_hand_weapon;
        }
        Ok((dps, delay, dtype, magic, skill))
    }
}
