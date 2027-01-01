//! Class kits: a new character's weapon, quest rewards, the first-return
//! prize, Conjure Armaments and full test kits. Reached only through
//! [`Rules::loot`]: each picks its bases from what the class can use
//! (`kit_bases`) and builds them with the one assembler.

use super::{Craft, Item, ItemSpec};
use crate::data::{Rarity, WeaponStyle};
use crate::inventory::{paperdoll_index, Inventory};
use crate::items::Slot;
use crate::load::{LoadError, Rules};
use crate::rng::{hash_bytes, Rng};

/// A new character's first things.
const PLAIN: (Rarity, Craft) = (Rarity::Common, Craft::Ordinary);

/// The paperdoll slot a class's own weapon sits in.
fn weapon_slot(style: WeaponStyle) -> Slot {
    if style == WeaponStyle::Ranged {
        Slot::Ranged
    } else {
        Slot::MainHand
    }
}

impl Rules {
    /// Bases a fresh kit for `class` picks from in one paperdoll slot: what the class may
    /// use, armour of its own weight, weapons of its fighting style.
    pub(super) fn kit_bases(&self, class: &str, slot: Slot) -> Result<Vec<&str>, LoadError> {
        let cl = self.class(class)?;
        // What the hands hold: a bow class's close arms, else the class weapon.
        let hands = cl
            .weapon
            .close
            .as_ref()
            .map_or(cl.weapon.style, |c| c.style);
        let mut out = vec![];
        for b in self.items.bases.iter().filter(|b| b.drops) {
            let wanted = match (slot, hands) {
                (
                    Slot::MainHand,
                    WeaponStyle::TwoHand | WeaponStyle::Staff | WeaponStyle::Unarmed,
                ) => {
                    let hand = b.weapon.as_ref().map(|w| w.hand.as_str());
                    b.slot == Slot::TwoHand
                        && match hands {
                            WeaponStyle::TwoHand => hand == Some("two_hand"),
                            WeaponStyle::Staff => hand == Some("staff"),
                            _ => hand == Some("unarmed"),
                        }
                }
                (Slot::OffHand, WeaponStyle::OneHandShield) => {
                    b.slot == Slot::OffHand && b.shield.is_some()
                }
                (Slot::OffHand, WeaponStyle::DualWield) => b.slot == Slot::MainHand,
                (Slot::OffHand, _) => false,
                (s, _) => b.slot == s,
            };
            if !wanted || !self.can_use(class, b)? {
                continue;
            }
            if b.armor_weight.is_some_and(|w| w != cl.armor) {
                continue;
            }
            out.push(b.id.as_str());
        }
        Ok(out)
    }

    /// Early drops use the starting kit's fighting style and the class's primary skill.
    pub(super) fn primary_weapon_base(&self, class: &str, roll: u64) -> Result<&str, LoadError> {
        let weapon = &self.class(class)?.weapon;
        let mut choices = Vec::new();
        for id in self.kit_bases(class, weapon_slot(weapon.style))? {
            let b = self.base(id)?;
            if self.progression.skills.weapon_skill(Some(&b.kind)) == Some(weapon.skill.as_str()) {
                choices.push(id);
            }
        }
        if choices.is_empty() {
            return Err(LoadError(format!("no primary weapon fits a {class}")));
        }
        Ok(choices[(roll % choices.len() as u64) as usize])
    }

    fn kit_piece(
        &self,
        base: &str,
        ilvl: u32,
        (rarity, craft): (Rarity, Craft),
        seed: u64,
    ) -> Result<Item, LoadError> {
        self.build_item(
            &ItemSpec {
                base: base.to_owned(),
                rarity,
                ilvl,
                region: None,
                lineage: None,
                quality: None,
                crafted: false,
                craft: Some(craft),
                class: None,
            },
            seed,
        )
    }

    /// A quest's equipment choice for `class` (`quests.json` reward tiers): stable
    /// across reconnects and previews, so the quest and class make the seed.
    /// Only the host grants the chosen item.
    pub(super) fn quest_gear(
        &self,
        class: &str,
        q: &crate::quests::QuestDef,
    ) -> Result<Vec<Item>, LoadError> {
        use crate::world_rules::ItemReward;
        if !q.equipment {
            return Ok(vec![]);
        }
        let Some(ItemReward::Roll { choice, rarity, craft }) = self.quests.rewards.item.get(&q.size)
        else {
            return Err(LoadError(format!("no equipment tier for {}", q.id)));
        };
        let seed = hash_bytes(0, q.id.bytes().chain(class.bytes()));
        let cl = self.class(class)?;
        let weapon = weapon_slot(cl.weapon.style);
        let slots = if cl.attribute_profile == "caster" {
            [Slot::Chest, Slot::Legs, weapon]
        } else {
            [weapon, Slot::Chest, Slot::Legs]
        };
        slots
            .into_iter()
            .take(*choice as usize)
            .enumerate()
            .map(|(i, slot)| {
                let roll = seed.wrapping_add(i as u64);
                let base = if slot == weapon {
                    self.primary_weapon_base(class, roll)?
                } else {
                    let bases = self.kit_bases(class, slot)?;
                    *bases
                        .get((roll % bases.len().max(1) as u64) as usize)
                        .ok_or_else(|| LoadError(format!("no {slot:?} reward for {class}")))?
                };
                self.build_item(
                    &ItemSpec {
                        base: base.to_owned(),
                        rarity: *rarity,
                        ilvl: q.level,
                        region: None,
                        lineage: None,
                        quality: None,
                        crafted: false,
                        craft: *craft,
                        class: Some(class.to_owned()),
                    },
                    roll,
                )
            })
            .collect()
    }

    /// The first return replaces one starting piece. A caster gets protection,
    /// an archer a bow, other fighters their own weapon style. Try armour if the
    /// preferred slot is already improved. Returning late never scales the prize
    /// past the first step, and handing it over still goes through Inventory::apply.
    pub(super) fn first_upgrade(
        &self,
        inventory: &Inventory,
        seed: u64,
    ) -> Result<Option<Item>, LoadError> {
        let class = &inventory.owner.class;
        let cl = self.class(class)?;
        let weapon = weapon_slot(cl.weapon.style);
        let slots = if cl.attribute_profile == "caster" {
            [Slot::Chest, Slot::Legs, weapon]
        } else {
            [weapon, Slot::Chest, Slot::Legs]
        };
        let ilvl = self.character.start.level + 1;
        for slot in slots {
            let worn = inventory
                .worn_at(paperdoll_index(slot))
                .and_then(|s| s.thing.gear());
            if worn.is_some_and(|old| old.ilvl >= ilvl || old.rarity > Rarity::Common) {
                continue;
            }
            let bases = self.kit_bases(class, slot)?;
            // Keep the equipped base so a new weapon doesn't change the skill in use.
            let Some(base) = worn
                .map(|old| old.base.as_str())
                .filter(|id| bases.contains(id))
                .or_else(|| bases.first().copied())
            else {
                continue;
            };
            let piece = self.kit_piece(base, ilvl, PLAIN, seed)?;
            if inventory.is_upgrade(self, &piece) {
                return Ok(Some(piece));
            }
        }
        Ok(None)
    }

    /// What a new character of `class` starts with (Arnd, 2026-12-12): one plain Common
    /// weapon of its fighting style at the start level, as (paperdoll slot, item); a
    /// bow for an archer. No armour: that comes from hunting. Same seed, same weapon.
    fn starting_weapon(&self, class: &str, seed: u64) -> Result<(Slot, Item), LoadError> {
        let cl = self.class(class)?;
        let slot = weapon_slot(cl.weapon.style);
        let bases = self.kit_bases(class, slot)?;
        if bases.is_empty() {
            return Err(LoadError(format!("no starting weapon fits a {class}")));
        }
        let mut rng = Rng::new(seed);
        let base = bases[(rng.next_u64() % bases.len() as u64) as usize];
        let ilvl = self.character.start.level;
        let item = self.kit_piece(base, ilvl, PLAIN, rng.next_u64())?;
        Ok((slot, item))
    }

    /// The blade a new character of a bow class with close arms starts with
    /// beside its bow (the Ranger, Arnd 2026-12-19): one plain Common
    /// main-hand weapon of its close-arms skill. None for other classes.
    fn starting_close_weapon(
        &self,
        class: &str,
        seed: u64,
    ) -> Result<Option<(Slot, Item)>, LoadError> {
        let Some(close) = &self.class(class)?.weapon.close else {
            return Ok(None);
        };
        let mut bases = vec![];
        for id in self.kit_bases(class, Slot::MainHand)? {
            let kind = &self.base(id)?.kind;
            if self.progression.skills.weapon_skill(Some(kind)) == Some(close.skill.as_str()) {
                bases.push(id);
            }
        }
        if bases.is_empty() {
            return Err(LoadError(format!("no starting blade fits a {class}")));
        }
        let mut rng = Rng::new(seed ^ 0x9e37_79b9_7f4a_7c15);
        let base = bases[(rng.next_u64() % bases.len() as u64) as usize];
        let item = self.kit_piece(
            base,
            self.character.start.level,
            PLAIN,
            rng.next_u64(),
        )?;
        Ok(Some((Slot::MainHand, item)))
    }

    /// A weapon of `class`'s fighting style made by Conjure Armaments: `rarity` at
    /// `ilvl`, Magic/Silver (it hurts spectral undead), never sold, banked or
    /// traded, and gone with the session. Same seed, same weapon.
    pub(super) fn conjured_weapon(
        &self,
        class: &str,
        ilvl: u32,
        rarity: Rarity,
        seed: u64,
    ) -> Result<Item, LoadError> {
        let cl = self.class(class)?;
        let slot = weapon_slot(cl.weapon.style);
        let bases = self.kit_bases(class, slot)?;
        if bases.is_empty() {
            return Err(LoadError(format!("no weapon fits a {class}")));
        }
        let mut rng = Rng::new(seed);
        let base = bases[(rng.next_u64() % bases.len() as u64) as usize];
        let mut item = self.kit_piece(base, ilvl, (rarity, Craft::Ordinary), rng.next_u64())?;
        item.name = format!("Conjured {}", item.name);
        item.magic = true;
        item.conjured = true;
        item.value = 0;
        Ok(item)
    }

    /// What a character of `class` in `rarity` gear usually wears at `ilvl` (`items.json` →
    /// `kits`: some pieces are of that rarity, the rest plain), one item per paperdoll slot it can
    /// fill (rings twice; a two-hander leaves the off hand empty), in paperdoll order
    /// ([`Inventory::wear_new`] puts them on). Same seed, same kit. Test characters and the
    /// gear-model pin use it.
    pub(super) fn roll_kit(
        &self,
        class: &str,
        ilvl: u32,
        rarity: Rarity,
        seed: u64,
    ) -> Result<Vec<Item>, LoadError> {
        let mut rng = Rng::new(seed);
        let mut kit = vec![];
        for slot in crate::inventory::PAPERDOLL {
            if self.items.slots[&slot].budget <= 0.0 {
                continue;
            }
            let bases = self.kit_bases(class, slot)?;
            if bases.is_empty() {
                continue;
            }
            let base = bases[(rng.next_u64() % bases.len() as u64) as usize];
            let magic = rng.chance(self.items.kits.magic[&rarity]);
            let craft = super::pick_craft(&mut rng, &self.items.kits.craft);
            let kind = if magic || rarity < Rarity::Common { rarity } else { Rarity::Common };
            // No magic ring here, and there are no plain ones: the finger stays bare.
            if self.plain_on(self.base(base)?, kind) != kind {
                continue;
            }
            kit.push(self.kit_piece(base, ilvl, (kind, craft), rng.next_u64())?);
        }
        Ok(kit)
    }

    /// A new character's things (Arnd, 2026-12-12): its plain starting weapon, and a
    /// bow class's blade beside its bow. No armour: that comes from hunting.
    pub(super) fn new_character_kit(&self, class: &str, seed: u64) -> Result<Vec<Item>, LoadError> {
        let (_, first) = self.starting_weapon(class, seed)?;
        let blade = self.starting_close_weapon(class, seed)?;
        Ok(std::iter::once(first)
            .chain(blade.map(|(_, b)| b))
            .collect())
    }
}
