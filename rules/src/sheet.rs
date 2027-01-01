//! Character sheets: the fixed numbers a unit starts a fight with, built from
//! class, race, level and a gear model (players) or curves (mobs, pets).

use crate::data::*;
use crate::load::{LoadError, Rules};
use crate::pace::Pace;
use std::collections::BTreeMap;
use std::sync::Arc;

impl MasteryDef {
    fn open_tiers(&self, level: u32) -> impl Iterator<Item = &MasteryTier> {
        self.tiers.iter().filter(move |tier| tier.level <= level)
    }

    /// Price an ability in the book before applying the player's draft augments.
    pub fn price_abilities(&self, level: u32, book: &mut [Ability]) {
        for aug in self.open_tiers(level).flat_map(|t| &t.augments) {
            if let Some(ab) = book.iter_mut().find(|a| a.id == aug.ability) {
                aug.scale_ability(ab);
            }
        }
    }
}

impl Augment {
    fn scale_ability(&self, ab: &mut Ability) {
        ab.cooldown *= self.cooldown_mult;
        ab.cast *= self.cast_mult;
        ab.range += self.range_add_m;
        for status in &mut ab.effects.statuses {
            status.duration *= self.duration_mult;
            if status.cc == Some(Cc::Charm) {
                status.charm_break_mult *= self.charm_break_mult;
            }
        }
        for cost in &mut ab.costs {
            cost.scale_by(self.cost_mult);
        }
    }
}

/// The training dummy's creature id and innate tag ([`Rules::training_dummy_sheet`]).
pub const TRAINING_DUMMY: &str = "training_dummy";
/// The tag of a thing that enemies come out of.
pub const SOURCE: &str = "source";
/// A unit with this tag never recovers health out of combat (the dummy).
pub const NO_REGEN: &str = "no_regen";

/// What a player wears in the simulator: every slot at one item level and rarity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GearSpec {
    pub ilvl: u32,
    pub rarity: Rarity,
}

/// A bow class's weapons at close quarters (the Ranger's twin blades): within
/// `within` metres of its foe it swings these instead of shooting
/// ([`crate::data::WeaponDef::close`]).
#[derive(Debug, Clone, PartialEq)]
pub struct CloseArms {
    pub within: f32,
    pub weapon_dps: f32,
    pub delay: f32,
    pub weapon_type: DamageType,
    pub magic_weapon: bool,
    /// The weapon skill they count under (`progression.json` skills).
    pub skill: String,
    /// Multiplier on every hit with them: the class's skill for `skill`
    /// (1 in a [`GearSum`]; the sheet fills it in).
    pub skill_mult: f32,
}

/// What a player's gear adds to the sheet: the simulator's model kit
/// ([`Rules::model_gear`]) or the items really worn ([`Rules::worn_gear`]).
#[derive(Debug, Clone, PartialEq)]
pub struct GearSum {
    /// Primary attributes from gear.
    pub attrs: BTreeMap<Attr, f32>,
    /// Armour value (body armour, shield and bonus armour together).
    pub armor: f32,
    pub weapon_dps: f32,
    pub delay: f32,
    pub weapon_type: DamageType,
    pub magic_weapon: bool,
    pub ranged_weapon: bool,
    /// The weapon skill the weapon in use counts under (`progression.json` skills).
    pub weapon_skill: String,
    /// A bow class's other weapons, for a foe at close quarters.
    pub close: Option<CloseArms>,
    /// A shield is worn: its size against a kite shield (1.0), which scales the class's block.
    pub shield: Option<f32>,
    /// Average item level (Heroic Over-Power reads it).
    pub ilvl: u32,
    /// Secondary stats (everything but attributes and bonus armour), summed.
    pub stats: BTreeMap<crate::items::ItemStat, f32>,
    /// Aspects of the worn items, as toggles the wearer starts every fight with.
    pub passives: Vec<StatusDef>,
}

pub fn rarity_key(r: Rarity) -> &'static str {
    match r {
        Rarity::Worn => "worn",
        Rarity::Common => "common",
        Rarity::Uncommon => "uncommon",
        Rarity::Rare => "rare",
        Rarity::Exquisite => "exquisite",
        Rarity::Mythic => "mythic",
    }
}

pub fn parse_rarity(s: &str) -> Result<Rarity, LoadError> {
    Ok(match s {
        "worn" => Rarity::Worn,
        "common" => Rarity::Common,
        "uncommon" => Rarity::Uncommon,
        "rare" => Rarity::Rare,
        "exquisite" => Rarity::Exquisite,
        "mythic" => Rarity::Mythic,
        _ => return Err(LoadError(format!("unknown rarity `{s}`"))),
    })
}

pub fn parse_rank(s: &str) -> Result<Rank, LoadError> {
    Ok(match s {
        "minion" => Rank::Minion,
        "standard" => Rank::Standard,
        "veteran" => Rank::Veteran,
        "boss" => Rank::Boss,
        "sovereign" => Rank::Sovereign,
        _ => return Err(LoadError(format!("unknown rank `{s}`"))),
    })
}

/// A unit's starting numbers. Statuses change them during a fight.
#[derive(Debug, Clone)]
pub struct Sheet {
    pub name: String,
    pub level: u32,
    pub is_player_side: bool,
    pub is_mob: bool,
    pub tags: Vec<String>,
    pub attrs: BTreeMap<Attr, f32>,
    pub max_hp: f32,
    pub armor: f32,
    pub resist: BTreeMap<ResistChannel, f32>,
    /// The resist rating every mob of its level has in every channel (0 for
    /// players and pets). A hit shows as resisted only what resistance takes
    /// off beyond it: spells are tuned against the usual rating.
    pub usual_resist: f32,
    pub weapon_dps: f32,
    pub delay: f32,
    pub weapon_type: DamageType,
    /// Its weapon counts as magic (silvered, enchanted, conjured, natural attacks of spirits).
    pub magic_weapon: bool,
    pub ranged_weapon: bool,
    /// A bow class's weapons for a foe at close quarters ([`CloseArms`]);
    /// the fields above are its bow.
    pub close: Option<CloseArms>,
    pub attack_power: f32,
    pub spell_power: f32,
    /// Mobs and pets: multiplies the level's spell reference.
    pub spell_scale: f32,
    pub crit: f32,
    pub spell_crit: f32,
    pub dodge: f32,
    pub parry: f32,
    pub block: f32,
    pub regen_pct: f32,
    pub pools: Vec<PoolDef>,
    pub pool_max: BTreeMap<Resource, f32>,
    pub reach: f32,
    pub move_speed: f32,
    /// How it comes after somebody and lets go; `None` for players, pets and things.
    pub pace: Option<Pace>,
    // Mutate only via Rules::mob_sheet. Always query Sheet::immune_to.
    immune: Immunity,
    pub weakness: BTreeMap<DamageType, f32>,
    pub needs_magic: bool,
    pub abilities: Vec<Arc<Ability>>,
    pub rotation: Vec<RotationStep>,
    pub behaviour: Behaviour,
    pub threat_mult: f32,
    pub rank: Option<Rank>,
    /// Toggles the unit starts every fight with: item aspects and augments.
    pub passives: Vec<StatusDef>,
    /// The side's flat multipliers (`Rules::power`); `max_hp` already includes `hp`.
    pub power: Power,
    /// Extra effects applied right after an ability's own, by ability id
    /// (mastery and item augments; `Fight::finish` applies them).
    pub augments: BTreeMap<String, Vec<Effects>>,
    /// What pet augments give while a summon lives, by pet kind
    /// (`Rules::pet_boon`; `Fight` puts them on the pet and the caster).
    pub pet_boons: BTreeMap<String, crate::augments::PetBoon>,
    /// Heroic Over-Power: effective levels added on the player's side of
    /// every level-delta lookup (`combat.over_power`).
    pub over_power: f32,
    /// What one attribute point above the baseline gives this unit
    /// (`AttrEffects::rates`); buffs on attributes use it. Empty for mobs and pets.
    pub attr_rates: Vec<(Attr, Derived, f32)>,
    /// Longer Mez and fewer early Charm breaks by this fraction (capped).
    pub cc_duration: f32,
    /// Hostile `cc.resisted` kinds land this much less often on it (capped).
    pub cc_resist: f32,
    /// Cast speed from the sheet (DEX, gear); buffs add on top.
    pub spell_haste: f32,
    /// Multiplier on every weapon hit: the class's weapon skill for the weapon in use.
    pub weapon_skill: f32,
    /// Multiplier on the spell-power part of spells: the class's spellcraft.
    pub spellcraft: f32,
    /// Grip on walls and cliffs: the class's climbing skill, a little DEX
    /// and Climbing % on gear (`Rules::climb_skill`); the higher, the rarer
    /// a slip (`WorldFile::slip_chance`). 0 for mobs and pets.
    pub climb: f32,
}

/// Mutate only via Rules::mob_sheet. A rank ward survives even a specialist's charm.
#[derive(Debug, Clone, Default)]
struct Immunity {
    rank: Vec<Cc>,
    family: Vec<Cc>,
}

impl Sheet {
    /// No spell sets it against its friends.
    pub fn keeps_its_head(&self) -> bool {
        self.immune.rank.contains(&Cc::Charm)
    }

    /// Undead binding pierces the family's charm ward alone. Level limits,
    /// resistance and early breaks still apply in Fight::apply_status.
    pub fn immune_to(&self, status: &StatusDef) -> bool {
        let Some(cc) = status.cc else { return false };
        // Whoever cannot be charmed for what it is can still be set against its friends:
        // only a rank that no charm holds keeps its head.
        if cc == Cc::Turn {
            return self.keeps_its_head();
        }
        self.immune.rank.contains(&cc)
            || (self.immune.family.contains(&cc)
                && !(cc == Cc::Charm
                    && status.tags.iter().any(|tag| tag == "bind_undead")
                    && self.tags.iter().any(|tag| tag == "undead")))
    }

    /// Minimal empty placeholder held by a parked fight slot (`Fight::park_unit`)
    /// so sleeping/dematerialized slots retain negligible heap memory.
    pub fn parked() -> Self {
        Sheet {
            name: String::new(),
            level: 0,
            is_player_side: false,
            is_mob: true,
            tags: Vec::new(),
            attrs: BTreeMap::new(),
            max_hp: 1.0,
            armor: 0.0,
            resist: BTreeMap::new(),
            usual_resist: 0.0,
            weapon_dps: 0.0,
            delay: 2.0,
            weapon_type: DamageType::Blunt,
            magic_weapon: false,
            ranged_weapon: false,
            close: None,
            attack_power: 0.0,
            spell_power: 0.0,
            spell_scale: 0.0,
            crit: 0.0,
            spell_crit: 0.0,
            dodge: 0.0,
            parry: 0.0,
            block: 0.0,
            regen_pct: 0.0,
            pools: Vec::new(),
            pool_max: BTreeMap::new(),
            reach: 0.0,
            move_speed: 0.0,
            pace: None,
            immune: Immunity::default(),
            weakness: BTreeMap::new(),
            needs_magic: false,
            abilities: Vec::new(),
            rotation: Vec::new(),
            behaviour: Behaviour {
                preferred_range: 0.0,
                kite: false,
                kite_from_delta: None,
            },
            threat_mult: 1.0,
            rank: None,
            passives: Vec::new(),
            power: Power::default(),
            augments: BTreeMap::new(),
            pet_boons: BTreeMap::new(),
            over_power: 0.0,
            attr_rates: Vec::new(),
            cc_duration: 0.0,
            cc_resist: 0.0,
            spell_haste: 0.0,
            weapon_skill: 1.0,
            spellcraft: 1.0,
            climb: 0.0,
        }
    }
}

impl Rules {
    /// What one attribute point above the baseline gives `class` at `level`: its
    /// profile's rates (`AttrEffects::rates`), less what the class cannot use
    /// (finesse attack power without a bow, two weapons or fists; mana without a
    /// mana pool; parry for a class that never parries).
    pub fn class_attr_rates(
        &self,
        class: &str,
        level: u32,
    ) -> Result<Vec<(Attr, Derived, f32)>, LoadError> {
        let cl = self.class(class)?;
        let finesse = matches!(
            cl.weapon.style,
            WeaponStyle::Ranged | WeaponStyle::DualWield | WeaponStyle::Unarmed
        );
        let has_mana = cl.pools.iter().any(|p| p.resource == Resource::Mana);
        Ok(self
            .combat
            .attributes
            .rates(&cl.attribute_profile, level)
            .into_iter()
            .filter(|(_, d, _)| match d {
                Derived::FinesseAttackPower => finesse,
                Derived::MaxMana => has_mana,
                Derived::Parry => cl.parry > 0.0,
                _ => true,
            })
            .collect())
    }

    /// What `points` of `attr` give `class` at `level`, effect by effect (for
    /// tooltips: "+10 Strength: +150 health, +8 attack power").
    pub fn attribute_worth(
        &self,
        class: &str,
        level: u32,
        attr: Attr,
        points: f32,
    ) -> Result<Vec<(Derived, f32)>, LoadError> {
        Ok(self
            .class_attr_rates(class, level)?
            .into_iter()
            .filter(|(a, _, _)| *a == attr)
            .map(|(_, d, r)| (d, r * points))
            .collect())
    }

    /// A class's fixed skill, with its race's `skill_bonus` on every skill the
    /// class has above 0. Unknown skills are 0. The one place a skill value is made.
    pub fn skill(&self, class: &str, race: &str, skill: &str) -> Result<f32, LoadError> {
        let base = self.class(class)?.skills.get(skill).copied().unwrap_or(0.0);
        if base <= 0.0 {
            return Ok(0.0);
        }
        let bonus: f32 = self
            .race(race)?
            .perks
            .iter()
            .filter_map(|p| p.values.get("skill_bonus"))
            .sum();
        Ok(base + bonus)
    }

    /// Armour value that gives mitigation `m` against an attacker of `level`.
    pub fn armor_for(&self, m: f32, level: f32) -> f32 {
        let c = &self.combat;
        m / (1.0 - m) * (c.armor_c + c.armor_l * level)
    }

    /// Weapon DPS of an ordinary weapon at `ilvl` held in `style`.
    pub fn weapon_dps(&self, ilvl: u32, style: WeaponStyle) -> Result<f32, LoadError> {
        let it = &self.items;
        let hand = it
            .hand
            .get(style.key())
            .ok_or_else(|| LoadError(format!("items.json: hand has no `{}`", style.key())))?;
        Ok(it.weapon_dps.at(ilvl as f32) * hand)
    }

    /// How well a kit of `rarity` is made on average, and the share of its pieces that are of
    /// that rarity at all: the rest are plain (`items.json` → `kits`).
    fn kit_make(&self, rarity: Rarity) -> (f32, f32) {
        let own = self.craft_mult(self.items.rarities[&rarity].craft);
        if rarity < Rarity::Common {
            return (own, 1.0);
        }
        let magic = self.items.kits.magic[&rarity];
        (magic * own + (1.0 - magic) * self.craft_mean(&self.items.kits.craft, |c| c.mult), magic)
    }

    /// The points of `attr` a character of `class` has of itself at `level`: what it starts
    /// with, what each level adds, and its share of `own_share` (`combat.json` → `attributes`).
    pub fn own_points(&self, cl: &crate::data::ClassDef, attr: Attr, level: u32) -> f32 {
        let grown = self.kit_budget(level, Rarity::Common) - self.kit_budget(1, Rarity::Common);
        cl.gift(attr, level)
            + grown * self.combat.attributes.own_share * cl.gear_weights.get(&attr).copied().unwrap_or(0.0)
    }

    /// Budget points of a full kit at one item level and rarity, as the gear
    /// model counts it: every paperdoll slot (rings twice; two-hand counts as
    /// main and off hand; tack has no budget).
    pub fn kit_budget(&self, ilvl: u32, rarity: Rarity) -> f32 {
        use crate::items::Slot;
        self.items
            .slots
            .iter()
            .filter(|(s, _)| **s != Slot::TwoHand)
            .map(|(_, d)| self.item_budget(ilvl, rarity, d.budget) * d.count as f32)
            .sum()
    }

    /// A player of `class` and `race` at `level` wearing `gear`.
    /// Resolve a saved or requested path only within its own class.
    pub fn mastery(&self, class: &str, id: &str) -> Result<&MasteryDef, LoadError> {
        self.class(class)?.masteries.iter().find(|m| m.id == id)
            .ok_or_else(|| LoadError(format!("class `{class}` has no mastery `{id}`")))
    }

    /// Turns on a Mastery Path: every tier unlocked at the sheet's level adds
    /// its passives, scales its abilities and adds augment effects.
    pub fn apply_mastery(
        &self,
        sheet: &mut Sheet,
        class: &str,
        mastery: &str,
    ) -> Result<(), LoadError> {
        let m = self.mastery(class, mastery)?;
        for tier in m.open_tiers(sheet.level) {
            sheet.passives.extend(tier.passives.iter().cloned());
            for aug in &tier.augments {
                // A lesson may still be locked or untrained.
                let Some(slot) = sheet.abilities.iter_mut().find(|a| a.id == aug.ability) else {
                    continue;
                };
                aug.scale_ability(Arc::make_mut(slot));
                if let Some(fx) = &aug.effects {
                    sheet
                        .augments
                        .entry(aug.ability.clone())
                        .or_default()
                        .push(fx.clone());
                }
            }
        }
        Ok(())
    }

    /// Adds the game master's powers (`gm.json`) to a player's sheet, after
    /// the class's own abilities.
    pub fn add_gm_powers(&self, sheet: &mut Sheet) {
        for a in &self.gm.abilities {
            if !sheet.abilities.iter().any(|b| b.id == a.id) {
                sheet.abilities.push(Arc::new(a.clone()));
            }
        }
    }

    pub fn player_sheet(
        &self,
        class: &str,
        race: &str,
        level: u32,
        gear: GearSpec,
        difficulty: &str,
    ) -> Result<Sheet, LoadError> {
        let g = self.model_gear(class, level, gear)?;
        self.player_sheet_with(class, race, level, &g, difficulty)
    }

    /// A kit picked for `class`: [`Rules::model_gear`] with the rest of
    /// the magic pieces' budget (what raises no attribute, which the model leaves out) also
    /// spent on the class's attributes at their price. The whole budget
    /// counts, so a better grade is always better for the class (the model
    /// alone gave a warrior more from Common than from Rare, Arnd
    /// 2026-12-14). The class overview reads it; the simulator still uses
    /// the model.
    pub fn picked_gear(
        &self,
        class: &str,
        level: u32,
        gear: GearSpec,
    ) -> Result<GearSum, LoadError> {
        let mut g = self.model_gear(class, level, gear)?;
        let share = self.items.rarities[&gear.rarity].attribute_share;
        if share > 0.0 {
            g.attrs.values_mut().for_each(|v| *v /= share);
        }
        Ok(g)
    }

    /// The pool of `resource` a player of `class` has at `level` in the usual
    /// gear for its level (the model kit, Uncommon at its level), before its
    /// people's points: what `pct_of_base` costs are measured against, so a
    /// player with that much pays the listed share and more mana buys more.
    pub fn reference_pool(&self, class: &str, resource: Resource, level: u32) -> Result<f32, LoadError> {
        let cl = self.class(class)?;
        let Some(p) = cl.pools.iter().find(|p| p.resource == resource) else {
            return Err(LoadError(format!("class `{class}` has no {resource:?} pool")));
        };
        let lv = level.max(1) as f32;
        let mut pool = p.max + p.max_per_level * (lv - 1.0);
        if resource == Resource::Mana {
            let spec = GearSpec { ilvl: level, rarity: Rarity::Uncommon };
            let gear = self.model_gear(class, level, spec)?;
            let baseline = self.combat.attributes.baseline;
            for (a, d, rate) in self.class_attr_rates(class, level)? {
                if d == Derived::MaxMana {
                    let points = self.own_points(cl, a, level) + gear.attrs[&a];
                    pool += (points - baseline).max(0.0) * rate;
                }
            }
        }
        Ok(pool)
    }

    /// Binds every `pct_of_base` cost of every class to its reference pool
    /// by level (`reference_pool`). Done once, as the rules load.
    pub(crate) fn bind_base_pools(&mut self) -> Result<(), LoadError> {
        let cap = self.progression.level_cap.max(1);
        let mut tables = BTreeMap::new();
        let pricing = &self.combat.pet_upkeep;
        if pricing.geared_level < 2 || pricing.additional < 0. || pricing.minor < 0. || pricing.default_first < 0.
            || pricing.first.values().any(|v| *v < 0.)
        {
            return Err(LoadError("invalid pet upkeep pricing".into()));
        }
        let mut reference = BTreeMap::new();
        for cl in self.classes.values() {
            let mut pools = BTreeMap::new();
            for p in &cl.pools {
                let by_level: Result<Vec<f32>, LoadError> =
                    (1..=cap).map(|l| self.reference_pool(&cl.id, p.resource, l)).collect();
                pools.insert(p.resource, BasePool(by_level?.into()));
            }
            // Start bare and phase in the reference kit. Real improvements to
            // one's own equipment never raise the price of an existing pet.
            if let Some(p) = cl.pools.first() {
                let mut values = pools[&p.resource].0.to_vec();
                if p.resource == Resource::Mana {
                    for (i, full) in values.iter_mut().enumerate().take(pricing.geared_level as usize - 1) {
                        let level = i as u32 + 1;
                        let mut bare = p.max + i as f32 * p.max_per_level;
                        for (a, d, rate) in self.class_attr_rates(&cl.id, level)? {
                            if d == Derived::MaxMana {
                                bare += (self.own_points(cl, a, level) - self.combat.attributes.baseline).max(0.) * rate;
                            }
                        }
                        *full = bare + (*full - bare) * (i as f32 / (pricing.geared_level - 1) as f32);
                    }
                }
                let first = pricing.first.get(&cl.id).copied().unwrap_or(pricing.default_first);
                reference.insert(cl.id.clone(), (BasePool(values.into()), first));
            }
            tables.insert(cl.id.clone(), pools);
        }
        for (id, cl) in self.classes.iter_mut() {
            if let Some(primary) = cl.pools.first_mut() {
                primary.upkeep = reference.remove(id);
            }
            crate::load::bind_class_pools(cl, &tables[id])?;
        }
        Ok(())
    }

    /// The simulator's gear model as a [`GearSum`]: what a character usually wears in gear of
    /// one iLvl and rarity (`items.json` → `kits`: some pieces are of that rarity, the rest plain).
    /// The rarity's `attribute_share` of the magic pieces' budget becomes primary attributes split
    /// by the class's gear weights; armour and weapon follow its armour weight and style.
    pub fn model_gear(
        &self,
        class: &str,
        level: u32,
        gear: GearSpec,
    ) -> Result<GearSum, LoadError> {
        let cl = self.class(class)?;
        let c = &self.combat;
        let lv = level as f32;
        let attr_cost = self
            .items
            .stats
            .get(&crate::items::ItemStat::Str)
            .ok_or_else(|| LoadError("items.json: stats needs `str`".into()))?
            .cost;
        let (made, magic) = self.kit_make(gear.rarity);
        let gear_points = self.kit_budget(gear.ilvl, gear.rarity)
            * magic
            * self.items.rarities[&gear.rarity].attribute_share
            / attr_cost;
        let mut attrs = BTreeMap::new();
        for a in ATTRS {
            attrs.insert(
                a,
                gear_points * cl.gear_weights.get(&a).copied().unwrap_or(0.0),
            );
        }
        let mit = c.armor_weights[cl.armor.key()];
        Ok(GearSum {
            attrs,
            armor: self.armor_for(mit, lv) * made,
            weapon_dps: self.weapon_dps(gear.ilvl, cl.weapon.style)? * made,
            delay: cl.weapon.delay,
            weapon_type: cl.weapon.damage_type,
            // Uncommon or better from iLvl 15 carries the Magic/Silver tag (06 §3.2).
            magic_weapon: gear.ilvl >= 15 && gear.rarity > Rarity::Common,
            ranged_weapon: matches!(cl.weapon.style, WeaponStyle::Ranged),
            weapon_skill: cl.weapon.skill.clone(),
            close: match &cl.weapon.close {
                Some(c) => Some(CloseArms {
                    within: c.within,
                    weapon_dps: self.weapon_dps(gear.ilvl, c.style)? * made,
                    delay: c.delay,
                    weapon_type: c.damage_type,
                    magic_weapon: gear.ilvl >= 15 && gear.rarity > Rarity::Common,
                    skill: c.skill.clone(),
                    skill_mult: 1.0,
                }),
                None => None,
            },
            shield: matches!(cl.weapon.style, WeaponStyle::OneHandShield).then_some(1.0),
            ilvl: gear.ilvl,
            stats: BTreeMap::new(),
            passives: vec![],
        })
    }

    /// The attributes a player of `class` and `race` has at `level` before
    /// gear: the class's start and growth plus the people's points.
    pub fn natural_attrs(
        &self,
        class: &str,
        race: &str,
        level: u32,
    ) -> Result<BTreeMap<Attr, f32>, LoadError> {
        let cl = self.class(class)?;
        let rc = self.race(race)?;
        Ok(ATTRS
            .iter()
            .map(|&a| (a, self.own_points(cl, a, level) + rc.attributes[&a]))
            .collect())
    }

    /// A player of `class` and `race` at `level` wearing `gear` (the model kit or real items,
    /// see [`GearSum`]). The one place a player's sheet is built.
    pub fn player_sheet_with(
        &self,
        class: &str,
        race: &str,
        level: u32,
        gear: &GearSum,
        difficulty: &str,
    ) -> Result<Sheet, LoadError> {
        use crate::items::ItemStat as S;
        let cl = self.class(class)?;
        let rc = self.race(race)?;
        let c = &self.combat;
        let lv = level as f32;

        let mut attrs = self.natural_attrs(class, race, level)?;
        for (a, v) in attrs.iter_mut() {
            *v += gear.attrs.get(a).copied().unwrap_or(0.0);
        }
        let ae = &c.attributes;
        let above = |a: Attr| (attrs[&a] - ae.baseline).max(0.0);
        let stat = |s: S| gear.stats.get(&s).copied().unwrap_or(0.0);
        let attr_rates = self.class_attr_rates(class, level)?;
        let from = |d: Derived| -> f32 {
            attr_rates
                .iter()
                .filter(|(_, g, _)| *g == d)
                .map(|(a, _, r)| above(*a) * r)
                .sum()
        };

        let max_hp =
            cl.hp_base + cl.hp_per_level * (lv - 1.0) + from(Derived::MaxHp) + stat(S::MaxHp);
        let mut pool_max = BTreeMap::new();
        for p in &cl.pools {
            let mut m = p.max + p.max_per_level * (lv - 1.0);
            if p.resource == Resource::Mana {
                m += from(Derived::MaxMana) + stat(S::MaxMana);
            }
            pool_max.insert(p.resource, m);
        }
        let attack_power =
            from(Derived::AttackPower) + from(Derived::FinesseAttackPower) + stat(S::AttackPower);
        let spell_power = from(Derived::SpellPower) + stat(S::SpellPower);
        let crit = c.crit_base + from(Derived::Crit);
        let spell_crit = crit + stat(S::SpellCritPct) / 100.0;
        let haste = from(Derived::Haste);
        let res_all = from(Derived::ResistAll);
        let cc = &c.cc;

        let mut abilities: Vec<Arc<Ability>> = cl
            .abilities
            .iter()
            .filter(|a| a.level <= level)
            .cloned()
            .map(Arc::new)
            .collect();
        abilities.sort_by_key(|a| a.level);
        let mut tags = vec![
            "player".to_string(),
            format!("class_{}", cl.id),
            format!("race_{}", rc.id),
        ];
        if gear.shield.is_some() {
            tags.push("shield".into());
        }
        let resist = player_resists(&stat, res_all);
        // Swing speed from DEX haste and gear.
        let speed = 1.0 + haste + stat(S::MeleeHastePct) / 100.0;
        Ok(Sheet {
            name: format!("{} {} L{}", rc.name, cl.name, level),
            level,
            is_player_side: true,
            is_mob: false,
            tags,
            max_hp,
            armor: gear.armor,
            resist,
            usual_resist: 0.0,
            weapon_dps: gear.weapon_dps,
            delay: gear.delay / speed,
            weapon_type: gear.weapon_type,
            magic_weapon: gear.magic_weapon,
            ranged_weapon: gear.ranged_weapon,
            close: self.close_on_sheet(class, race, gear, speed)?,
            attack_power,
            spell_power,
            spell_scale: 1.0,
            crit: crit + stat(S::CritPct) / 100.0,
            spell_crit,
            dodge: cl.dodge + from(Derived::Dodge) + stat(S::DodgePct) / 100.0,
            parry: if cl.parry > 0.0 {
                cl.parry + from(Derived::Parry) + stat(S::ParryPct) / 100.0
            } else {
                0.0
            },
            block: match gear.shield {
                Some(size) => cl.block * size + stat(S::BlockPct) / 100.0,
                None => 0.0,
            },
            regen_pct: 0.0,
            pools: cl.pools.clone(),
            pool_max,
            reach: c.melee_reach,
            move_speed: c.run_speed * (1.0 + stat(S::MoveSpeedPct) / 100.0),
            pace: None,
            immune: Immunity::default(),
            weakness: BTreeMap::new(),
            needs_magic: false,
            abilities,
            rotation: cl.rotation.clone(),
            behaviour: cl.behaviour.clone(),
            threat_mult: 1.0 + stat(S::ThreatPct) / 100.0,
            rank: None,
            passives: gear
                .passives
                .iter()
                .cloned()
                .chain(
                    cl.passives
                        .iter()
                        .filter(|p| p.level <= level)
                        .map(|p| p.status.clone()),
                )
                .collect(),
            power: Power::default(),
            augments: BTreeMap::new(),
            pet_boons: BTreeMap::new(),
            over_power: self.combat.over_power.bonus(level, gear.ilvl),
            cc_duration: from(Derived::CcDuration).min(cc.duration_cap),
            cc_resist: from(Derived::CcResist).min(cc.resist_cap),
            spell_haste: haste + stat(S::SpellHastePct) / 100.0,
            weapon_skill: self.skill(class, race, &gear.weapon_skill)?,
            spellcraft: self.skill(class, race, "spellcraft")?,
            climb: self.skill(class, race, "climb")?
                + self
                    .world
                    .climb_from_dex(attrs[&Attr::Dex], ae.baseline, level)
                + stat(S::ClimbPct) / 100.0,
            attr_rates,
            attrs,
        })
        .and_then(|mut s| {
            for m in &rc.mods {
                apply_static_mod(&mut s, m)
                    .map_err(|e| LoadError(format!("races.json `{}`: {e}", rc.id)))?;
            }
            apply_power(&mut s, self.power(Side::Player, difficulty)?);
            Ok(s)
        })
    }

    /// A bow class's close arms on its sheet: swung `speed` times faster,
    /// hitting by the class's skill with them.
    fn close_on_sheet(
        &self,
        class: &str,
        race: &str,
        gear: &GearSum,
        speed: f32,
    ) -> Result<Option<CloseArms>, LoadError> {
        let Some(c) = &gear.close else {
            return Ok(None);
        };
        Ok(Some(CloseArms {
            delay: c.delay / speed,
            skill_mult: self.skill(class, race, &c.skill)?,
            ..c.clone()
        }))
    }

    /// The flat multipliers for one side on a difficulty: `combat.json`
    /// power × the difficulty's. The only place these knobs are read.
    pub fn power(&self, side: Side, difficulty: &str) -> Result<Power, LoadError> {
        let d = self
            .combat
            .difficulty
            .get(difficulty)
            .ok_or_else(|| LoadError(format!("unknown difficulty `{difficulty}`")))?;
        let t = &self.combat.power;
        Ok(match side {
            Side::Player => t.player.times(d.player),
            Side::Mob => t.mob.times(d.mob),
        })
    }

    /// A mob of `family` and `rank` at `level`, on the chosen difficulty.
    pub fn mob_sheet(
        &self,
        family: &str,
        rank: Rank,
        level: u32,
        difficulty: &str,
    ) -> Result<Sheet, LoadError> {
        let f = self.family(family)?;
        let pace = *self.pace(&f.pace)?;
        let r = &self.mobs.ranks[&rank];
        let power = self.power(Side::Mob, difficulty)?;
        let cv = &self.mobs.curves;
        let lv = level as f32;
        let (soft_hp, soft_dmg) = self.mobs.fledgling.at(level);
        let dmg_scale = r.damage * f.damage * soft_dmg;
        let mut resist = BTreeMap::new();
        for ch in [
            ResistChannel::Fire,
            ResistChannel::Cold,
            ResistChannel::Poison,
            ResistChannel::Disease,
            ResistChannel::Arcane,
            ResistChannel::Shadow,
        ] {
            resist.insert(
                ch,
                cv.resist.at(lv) + f.resist.get(&ch).copied().unwrap_or(0.0),
            );
        }
        let immune = Immunity {
            rank: r.immune.clone(),
            family: f.immune.clone(),
        };
        let mut tags = vec!["mob".to_string(), format!("family_{}", f.id)];
        tags.extend(f.tags.iter().cloned());
        let mut abilities: Vec<Arc<Ability>> = f
            .abilities
            .iter()
            .filter(|a| a.level <= level)
            .cloned()
            .map(Arc::new)
            .collect();
        abilities.sort_by_key(|a| a.level);
        let mut s = Sheet {
            name: format!("{} ({:?}) L{}", f.name, rank, level),
            level,
            is_player_side: false,
            is_mob: true,
            tags,
            attrs: BTreeMap::new(),
            max_hp: cv.hp.at(lv) * r.hp * f.hp * soft_hp,
            armor: self.armor_for(cv.mitigation, lv),
            resist,
            usual_resist: cv.resist.at(lv),
            weapon_dps: cv.dps.at(lv) * dmg_scale,
            delay: cv.delay,
            weapon_type: f.damage_type,
            magic_weapon: true,
            ranged_weapon: f.ranged,
            close: None,
            attack_power: 0.0,
            spell_power: 0.0,
            // A mob's 1.0 spell is one of its melee hits, so casters keep pace with fighters.
            spell_scale: cv.dps.at(lv) * cv.delay * dmg_scale / self.combat.spell_reference.at(lv),
            crit: self.combat.crit_base,
            spell_crit: self.combat.crit_base,
            dodge: 0.0,
            parry: 0.0,
            block: 0.0,
            regen_pct: 0.0,
            pools: vec![],
            pool_max: BTreeMap::new(),
            reach: cv.reach,
            move_speed: pace.mps,
            pace: Some(pace),
            immune,
            weakness: f.weakness.clone(),
            needs_magic: f.needs_magic,
            abilities,
            rotation: f.rotation.clone(),
            behaviour: f.behaviour.clone().unwrap_or(Behaviour {
                preferred_range: cv.reach,
                kite: false,
                kite_from_delta: None,
            }),
            threat_mult: 1.0,
            rank: Some(rank),
            passives: f.passives.clone(),
            power: Power::default(),
            augments: BTreeMap::new(),
            pet_boons: BTreeMap::new(),
            over_power: 0.0,
            attr_rates: vec![],
            cc_duration: 0.0,
            cc_resist: 0.0,
            spell_haste: 0.0,
            weapon_skill: 1.0,
            spellcraft: 1.0,
            climb: 0.0,
        };
        apply_power(&mut s, power);
        Ok(s)
    }

    /// The training dummy (`mobs.json` `training_dummy`) at `level`: its
    /// health whatever the level and the difficulty, no armour and no resist
    /// rating, a share of every blow of any type taken off (shown as
    /// resisted), no dodge, parry or block, no regeneration, no weapon. Its
    /// only ability is the chant an interrupt can be tried on.
    pub fn training_dummy_sheet(&self, level: u32) -> Sheet {
        let d = &self.mobs.training_dummy;
        let cv = &self.mobs.curves;
        let weakness = (self.combat.damage_types.keys())
            .map(|t| (*t, 1.0 - d.resist))
            .collect();
        Sheet {
            name: d.name.clone(),
            level,
            is_player_side: false,
            is_mob: true,
            tags: vec![
                "mob".to_string(),
                TRAINING_DUMMY.to_string(),
                NO_REGEN.to_string(),
            ],
            attrs: BTreeMap::new(),
            max_hp: d.hp,
            armor: 0.0,
            resist: BTreeMap::new(),
            usual_resist: 0.0,
            weapon_dps: 0.0,
            delay: cv.delay,
            weapon_type: DamageType::Blunt,
            magic_weapon: false,
            ranged_weapon: false,
            close: None,
            attack_power: 0.0,
            spell_power: 0.0,
            spell_scale: 0.0,
            crit: 0.0,
            spell_crit: 0.0,
            dodge: 0.0,
            parry: 0.0,
            block: 0.0,
            regen_pct: 0.0,
            pools: vec![],
            pool_max: BTreeMap::new(),
            reach: cv.reach,
            move_speed: 0.0,
            pace: None,
            immune: Immunity::default(),
            weakness,
            needs_magic: false,
            abilities: vec![Arc::new(d.chant.clone())],
            rotation: vec![],
            behaviour: Behaviour {
                preferred_range: cv.reach,
                kite: false,
                kite_from_delta: None,
            },
            threat_mult: 1.0,
            rank: Some(Rank::Standard),
            passives: vec![],
            power: Power::default(),
            augments: BTreeMap::new(),
            pet_boons: BTreeMap::new(),
            over_power: 0.0,
            attr_rates: vec![],
            cc_duration: 0.0,
            cc_resist: 0.0,
            spell_haste: 0.0,
            weapon_skill: 1.0,
            spellcraft: 1.0,
            climb: 0.0,
        }
    }

    /// What enemies come out of (`mobs.json` `sources`): it stands there and can be destroyed.
    pub fn source_sheet(&self, source: &SourceDef, level: u32, difficulty: &str) -> Result<Sheet, LoadError> {
        let (soft_hp, _) = self.mobs.fledgling.at(level);
        let mut s = Sheet {
            name: source.name.clone(),
            tags: vec!["mob".into(), SOURCE.into(), NO_REGEN.into()],
            max_hp: self.mobs.curves.hp.at(level as f32) * source.hp * soft_hp,
            immune: Immunity { rank: vec![], family: vec![Cc::Mez, Cc::Charm, Cc::Fear] },
            weakness: source.weakness.clone(),
            abilities: vec![],
            ..self.training_dummy_sheet(level)
        };
        apply_power(&mut s, self.power(Side::Mob, difficulty)?);
        Ok(s)
    }

    /// A pet of `pet` for an owner of `level`.
    pub fn pet_sheet(&self, pet: &str, level: u32) -> Result<Sheet, LoadError> {
        let p = self.pet(pet)?;
        let (level, name) = match self.minion(pet) {
            Some((model, _)) => (
                (level * self.mobs.pet_rules.minion_level_pct / 100).max(1),
                solvane_base::words::title(model),
            ),
            None => (level, p.name.clone()),
        };
        let cv = &self.mobs.curves;
        let lv = level as f32;
        let share = self.minion_share(pet);
        let scale = p.power * p.damage * share.damage;
        let reach = self.mobs.pet_rules.melee_reach_m;
        Ok(Sheet {
            name: format!("{name} L{level}"),
            level,
            is_player_side: true,
            is_mob: false,
            tags: {
                let mut t = vec!["pet".to_string()];
                t.extend(p.tags.iter().cloned());
                t
            },
            attrs: BTreeMap::new(),
            max_hp: cv.pet_hp.at(lv) * p.power * p.hp * share.hp,
            armor: self.armor_for(cv.mitigation, lv),
            resist: BTreeMap::new(),
            usual_resist: 0.0,
            weapon_dps: cv.pet_dps.at(lv) * scale,
            delay: cv.delay,
            weapon_type: p.damage_type,
            magic_weapon: true,
            ranged_weapon: false,
            close: None,
            attack_power: 0.0,
            spell_power: 0.0,
            spell_scale: cv.pet_dps.at(lv) * cv.delay * scale / self.combat.spell_reference.at(lv),
            crit: self.combat.crit_base,
            spell_crit: self.combat.crit_base,
            dodge: 0.03,
            parry: 0.0,
            block: 0.0,
            regen_pct: 0.0,
            pools: vec![],
            pool_max: BTreeMap::new(),
            reach,
            move_speed: self.combat.run_speed,
            pace: None,
            immune: Immunity::default(),
            weakness: BTreeMap::new(),
            needs_magic: false,
            abilities: p
                .abilities
                .iter()
                .filter(|a| a.level <= level)
                .cloned()
                .map(Arc::new)
                .collect(),
            rotation: p.rotation.clone(),
            behaviour: Behaviour {
                preferred_range: reach,
                kite: false,
                kite_from_delta: None,
            },
            threat_mult: share.threat * if p.threat_mult > 0.0 { p.threat_mult } else { 1.0 },
            rank: None,
            passives: p.passives.clone(),
            power: Power::default(),
            augments: BTreeMap::new(),
            pet_boons: BTreeMap::new(),
            over_power: 0.0,
            attr_rates: vec![],
            cc_duration: 0.0,
            cc_resist: 0.0,
            spell_haste: 0.0,
            weapon_skill: 1.0,
            spellcraft: 1.0,
            climb: 0.0,
        })
    }
}

/// Race mods are permanent: only stats a sheet holds directly are allowed.
fn apply_static_mod(s: &mut Sheet, m: &StatMod) -> Result<(), String> {
    match m.stat {
        Stat::Resist(ch) => *s.resist.entry(ch).or_insert(0.0) += m.value,
        Stat::ResistAll => {
            for ch in [
                ResistChannel::Fire,
                ResistChannel::Cold,
                ResistChannel::Poison,
                ResistChannel::Disease,
                ResistChannel::Arcane,
                ResistChannel::Shadow,
            ] {
                *s.resist.entry(ch).or_insert(0.0) += m.value;
            }
        }
        Stat::MaxHpPct => s.max_hp *= 1.0 + m.value,
        Stat::ArmorPct => s.armor *= 1.0 + m.value,
        Stat::Dodge => s.dodge += m.value,
        Stat::CritChance => s.crit += m.value,
        other => return Err(format!("{other:?} cannot be a permanent racial modifier")),
    }
    Ok(())
}

/// Which side a power multiplier belongs to (pets use their owner's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Player,
    Mob,
}

/// Puts a side's flat multipliers on a sheet: health now, damage and
/// healing where the fight deals them (`Fight::deal`, `Fight::heal`).
/// What `a` comes to for a user of `sheet` whose average weapon hit is
/// `avg_hit` and whose spell (or, for a heal, spell plus healing) power is
/// `power`. The one formula: `Fight` passes the numbers with buffs in,
/// [`Rules::amount_for`] the sheet's own (spell descriptions).
pub fn amount_value(
    c: &Combat,
    sheet: &Sheet,
    avg_hit: f32,
    power: f32,
    receiver_max_hp: f32,
    a: &Amount,
    heal: bool,
) -> f32 {
    let lv = sheet.level as f32;
    let mut v = a.flat;
    if a.weapon != 0.0 {
        v += a.weapon * avg_hit;
    }
    if a.spell != 0.0 {
        let reference = if heal {
            c.heal_reference.at(lv)
        } else {
            c.spell_reference.at(lv)
        };
        let scale = if heal { c.hp_scale } else { c.sp_scale };
        v += a.spell * (reference * sheet.spell_scale + power * scale) * sheet.spellcraft;
    }
    if a.max_hp_pct != 0.0 {
        v += a.max_hp_pct * receiver_max_hp;
    }
    v
}

impl Rules {
    /// One average weapon hit of `sheet` as it stands (no buffs).
    pub fn avg_weapon_hit(&self, sheet: &Sheet) -> f32 {
        (sheet.weapon_dps + sheet.attack_power / self.combat.ap_per_dps)
            * sheet.delay
            * sheet.weapon_skill
    }

    /// What `a` comes to for `sheet` as it stands, without buffs or
    /// attribute bonuses from statuses: the number a spell description
    /// shows. `receiver_max_hp` counts for `max_hp_pct` parts.
    pub fn amount_for(&self, sheet: &Sheet, a: &Amount, heal: bool, receiver_max_hp: f32) -> f32 {
        amount_value(
            &self.combat,
            sheet,
            self.avg_weapon_hit(sheet),
            sheet.spell_power,
            receiver_max_hp,
            a,
            heal,
        )
    }
}

pub fn apply_power(s: &mut Sheet, p: Power) {
    s.max_hp *= p.hp;
    s.power = p;
}

/// A player's resist rating per channel: the gear's, plus what the
/// attributes give to all (channels at 0 are left out).
fn player_resists(
    stat: impl Fn(crate::items::ItemStat) -> f32,
    res_all: f32,
) -> BTreeMap<ResistChannel, f32> {
    use crate::items::ItemStat as S;
    let mut resist = BTreeMap::new();
    for (s, ch) in [
        (S::ResFire, ResistChannel::Fire),
        (S::ResCold, ResistChannel::Cold),
        (S::ResPoison, ResistChannel::Poison),
        (S::ResDisease, ResistChannel::Disease),
        (S::ResArcane, ResistChannel::Arcane),
        (S::ResShadow, ResistChannel::Shadow),
    ] {
        if stat(s) + res_all > 0.0 {
            resist.insert(ch, stat(s) + res_all);
        }
    }
    resist
}
