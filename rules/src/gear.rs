//! Real items on a character: what the worn items add to the sheet
//! ([`Rules::worn_gear`], the counterpart of the simulator's
//! [`Rules::model_gear`]) and a fresh kit rolled for a class
//! ([`Rules::roll_kit`]: starting gear, and the pin that keeps the two in step).

use crate::data::{Attr, DamageType, Rarity, WeaponStyle, ATTRS};
use crate::inventory::{paperdoll_index, Inventory};
use crate::items::{AspectDef, ItemStat, Slot};
use crate::load::{LoadError, Rules};
use crate::loot::{Item, ItemSpec};
use crate::rng::Rng;
use crate::sheet::GearSum;
use std::collections::BTreeMap;

/// One worn item and its durability (`items.json` → `durability`).
#[derive(Debug, Clone, Copy)]
pub struct Worn<'a> {
    pub item: &'a Item,
    pub durability: f32,
}

/// A kite shield's block chance: shields scale the class's block by their own against it.
const REFERENCE_SHIELD_BLOCK: f32 = 0.18;

fn weapon_slot(style: WeaponStyle) -> Slot {
    if style == WeaponStyle::Ranged {
        Slot::Ranged
    } else {
        Slot::MainHand
    }
}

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
        resist: None,
        unresistable: false,
        form: None,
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
            .filter(|s| s.durability > self.items.durability.broken_at)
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
            .filter(|w| w.durability > self.items.durability.broken_at)
            .map(|w| w.item)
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

    /// Bases a fresh kit for `class` picks from in one paperdoll slot: what the class may
    /// use, armour of its own weight, weapons of its fighting style.
    fn kit_bases(&self, class: &str, slot: Slot) -> Result<Vec<&str>, LoadError> {
        let cl = self.class(class)?;
        // What the hands hold: a bow class's close arms, else the class weapon.
        let hands = cl.weapon.close.as_ref().map_or(cl.weapon.style, |c| c.style);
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
    pub(crate) fn primary_weapon_base(&self, class: &str, roll: u64) -> Result<&str, LoadError> {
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
        rarity: Rarity,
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
                class: None,
            },
            seed,
        )
    }

    /// Stable across reconnects and previews. Only the host grants the chosen item.
    pub fn quest_gear(
        &self,
        class: &str,
        q: &crate::quests::QuestDef,
    ) -> Result<Vec<Item>, LoadError> {
        use crate::world_rules::ItemReward;
        if !q.equipment {
            return Ok(vec![]);
        }
        let Some(ItemReward::Roll { choice, rarity }) = self.quests.rewards.item.get(&q.size) else {
            return Err(LoadError(format!("no equipment tier for {}", q.id)));
        };
        let seed = q.id.bytes().chain(class.bytes()).fold(0xcbf29ce484222325u64,
            |s, b| (s ^ u64::from(b)).wrapping_mul(0x100000001b3));
        let cl = self.class(class)?;
        let weapon = weapon_slot(cl.weapon.style);
        let slots = if cl.attribute_profile == "caster" {
            [Slot::Chest, Slot::Legs, weapon]
        } else {
            [weapon, Slot::Chest, Slot::Legs]
        };
        slots.into_iter().take(*choice as usize).enumerate().map(|(i, slot)| {
            let roll = seed.wrapping_add(i as u64);
            let base = if slot == weapon {
                self.primary_weapon_base(class, roll)?
            } else {
                let bases = self.kit_bases(class, slot)?;
                *bases.get((roll % bases.len().max(1) as u64) as usize)
                    .ok_or_else(|| LoadError(format!("no {slot:?} reward for {class}")))?
            };
            self.build_item(&ItemSpec {
                base: base.to_owned(),
                rarity: *rarity,
                ilvl: q.level,
                region: None,
                lineage: None,
                quality: None,
                crafted: false,
                class: Some(class.to_owned()),
            }, roll)
        }).collect()
    }

    /// The first return replaces one starting piece. A caster gets protection,
    /// an archer a bow, other fighters their own weapon style. Try armour if the
    /// preferred slot is already improved. Returning late never scales the prize
    /// past the first step, and handing it over still goes through Inventory::apply.
    pub fn first_upgrade(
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
            let piece = self.kit_piece(base, ilvl, Rarity::Common, seed)?;
            if inventory.is_upgrade(self, &piece) {
                return Ok(Some(piece));
            }
        }
        Ok(None)
    }

    /// What a new character of `class` starts with (Arnd, 2026-12-12): one plain Common
    /// weapon of its fighting style at the start level, as (paperdoll slot, item); a
    /// bow for an archer. No armour: that comes from hunting. Same seed, same weapon.
    pub fn starting_weapon(&self, class: &str, seed: u64) -> Result<(Slot, Item), LoadError> {
        let cl = self.class(class)?;
        let slot = weapon_slot(cl.weapon.style);
        let bases = self.kit_bases(class, slot)?;
        if bases.is_empty() {
            return Err(LoadError(format!("no starting weapon fits a {class}")));
        }
        let mut rng = Rng::new(seed);
        let base = bases[(rng.next_u64() % bases.len() as u64) as usize];
        let ilvl = self.character.start.level;
        let item = self.kit_piece(base, ilvl, Rarity::Common, rng.next_u64())?;
        Ok((slot, item))
    }

    /// The blade a new character of a bow class with close arms starts with
    /// beside its bow (the Ranger, Arnd 2026-12-19): one plain Common
    /// main-hand weapon of its close-arms skill. None for other classes.
    pub fn starting_close_weapon(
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
        let item = self.kit_piece(base, self.character.start.level, Rarity::Common, rng.next_u64())?;
        Ok(Some((Slot::MainHand, item)))
    }

    /// A weapon of `class`'s fighting style made by Conjure Armaments: `rarity` at
    /// `ilvl`, Magic/Silver (it hurts spectral undead), never sold, banked or
    /// traded, and gone with the session. Same seed, same weapon.
    pub fn conjured_weapon(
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
        let mut item = self.kit_piece(base, ilvl, rarity, rng.next_u64())?;
        item.name = format!("Conjured {}", item.name);
        item.magic = true;
        item.conjured = true;
        item.value = 0;
        Ok(item)
    }

    /// A full kit for `class` at `ilvl` and `rarity`, one item per paperdoll slot it can
    /// fill (rings twice; a two-hander leaves the off hand empty), as (paperdoll slot, item).
    /// Same seed, same kit. Starting gear and the gear-model pin use it.
    pub fn roll_kit(
        &self,
        class: &str,
        ilvl: u32,
        rarity: Rarity,
        seed: u64,
    ) -> Result<Vec<(Slot, Item)>, LoadError> {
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
            kit.push((slot, self.kit_piece(base, ilvl, rarity, rng.next_u64())?));
        }
        Ok(kit)
    }
}
