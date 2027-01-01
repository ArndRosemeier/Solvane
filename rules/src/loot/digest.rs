//! Every rule of item creation, read out of this code and the data files, for
//! the one-page overview Arnd reads (`cargo run -p solvane_sim --bin
//! loot-rules`, systems/LOOT.md "Tools"). The prose of each source sits here,
//! beside the numbers it quotes, which all come from the loaded data; the
//! example items are rolled by [`Rules::loot`] itself.

use super::{rarity_name, Item, LootSource, RARITIES};
use crate::data::{Rank, Rarity};
use crate::inventory::{Inventory, Owner};
use crate::load::{LoadError, Rules};
use serde_json::{json, Value};

const RANKS: [Rank; 5] = [
    Rank::Minion,
    Rank::Standard,
    Rank::Veteran,
    Rank::Boss,
    Rank::Sovereign,
];

fn pct(p: f32) -> String {
    let v = p * 100.0;
    if (v - v.round()).abs() < 0.05 {
        format!("{v:.0}%")
    } else {
        format!("{v:.1}%")
    }
}

fn key<T: std::fmt::Debug>(v: T) -> String {
    let s = format!("{v:?}");
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// Like [`odds`], where a plain find is always a masterwork.
fn good_odds(map: &std::collections::BTreeMap<Rarity, f32>) -> String {
    odds(map).replacen(rarity_name(Rarity::Common), "plain masterwork", 1)
}

fn craft_odds(map: &super::CraftOdds) -> String {
    let total: f32 = map.values().sum();
    let parts = map.iter().filter(|(_, w)| **w > 0.0).map(|(c, w)| format!("{} {}", key(c), pct(w / total)));
    parts.collect::<Vec<_>>().join(", ")
}

fn odds(map: &std::collections::BTreeMap<Rarity, f32>) -> String {
    let total: f32 = map.values().sum();
    let parts: Vec<String> = RARITIES
        .iter()
        .filter_map(|r| map.get(r).filter(|w| **w > 0.0).map(|w| (r, w)))
        .map(|(r, w)| format!("{} {}", rarity_name(*r), pct(w / total)))
        .collect();
    parts.join(", ")
}

/// One way of finding gear: what decides it, in order, and where the code is.
pub(super) struct Source {
    pub(super) id: &'static str,
    title: &'static str,
    when: String,
    steps: Vec<String>,
    code: &'static str,
    samples: Vec<Item>,
}

impl Rules {
    /// Everything about how items are made, as JSON for the overview page.
    pub fn loot_digest(&self) -> Result<Value, LoadError> {
        let sources: Vec<Value> = self
            .digest_sources()?
            .into_iter()
            .map(|s| {
                json!({
                    "id": s.id,
                    "title": s.title,
                    "when": s.when,
                    "steps": s.steps,
                    "code": s.code,
                    "samples": s.samples.iter().map(|i| self.digest_item(i)).collect::<Vec<_>>(),
                })
            })
            .collect();
        Ok(json!({
            "function": "Rules::loot(&LootSource, seed) in rules/src/loot/source.rs",
            "sources": sources,
            "assembly": self.digest_assembly(),
            "rarities": self.digest_rarities(),
            "ranks": self.digest_ranks(),
            "families": self.digest_families(),
            "curve": self.digest_curve(),
            "slots": self.digest_slots(),
            "stats": self.digest_stats(),
            "tiers": self.digest_tiers(),
            "affixes": self.digest_affixes(),
            "aspects": self.digest_aspects(),
            "regions": self.digest_regions(),
            "seeded": self.digest_seeded()?,
            "bases": self.digest_bases(),
        }))
    }

    fn digest_item(&self, i: &Item) -> Value {
        let stat_name = |s| self.items.stats.get(s).map_or(key(s), |d| d.name.clone());
        let base = self
            .base(&i.base)
            .map(|b| b.name.clone())
            .unwrap_or_default();
        let aspect = (i.aspect.as_ref())
            .and_then(|id| self.loot.aspects.iter().find(|a| &a.id == id))
            .map(|a| json!({"name": a.name, "text": a.description, "note": a.note}));
        json!({
            "name": i.name,
            "rarity": rarity_name(i.rarity),
            "craft": key(i.craft),
            "ilvl": i.ilvl,
            "required": i.required_level,
            "base": base,
            "slot": key(i.slot),
            "armor": i.armor,
            "block": i.block,
            "weapon": i.weapon.as_ref().map(|w| json!({
                "min": w.min, "max": w.max, "dps": w.dps, "delay": w.delay, "type": key(w.damage_type),
            })),
            "stats": i.stats.iter().map(|(s, v)| json!([stat_name(s), v])).collect::<Vec<_>>(),
            "aspect": aspect,
            "magic": i.magic,
            "value": i.value,
        })
    }

    /// The kill source's own words and numbers.
    fn digest_kill(&self) -> Result<Source, LoadError> {
        let std = &self.loot.ranks[&Rank::Standard];
        let plain = &self.items.mundane;
        let s = &self.loot.seeded;
        let runes = &self.augments.runes;
        let rune = |rank| pct(runes.drop_chance.get(&rank).copied().unwrap_or(0.0));
        let mut samples = vec![];
        let mut ctx = super::DropContext::new(20, Rank::Standard, "humanoid");
        ctx.looter_class = Some("warrior".into());
        ctx.region = Some("veridia".into());
        for seed in 0..400u64 {
            samples.extend(self.loot(&LootSource::Kill(&ctx), seed)?.items);
            if samples.len() >= 4 {
                break;
            }
        }
        Ok(Source {
            id: "kill",
            title: "Kills",
            when: "A mob dies. Every player in the party rolls their own drop with their own seed (personal loot); nobody needs or greeds.".into(),
            steps: vec![
                format!("Coin: the level curve × the rank's coin factor × its purse share, spread {:.2}–{:.2}. Families without coin (beasts) carry none.", self.loot.coin_spread[0], self.loot.coin_spread[1]),
                format!("Trophy: the mob family's chance (a pelt, a fang), worth {}× its coin curve.", self.loot.trophy_value),
                format!("Items: what the family carries decides it. Gear carriers drop items with the rank's chance (a Standard mob {} of kills); keepsake carriers drop one small ring or trinket, always magic, {} of kills (from mob level {}); others nothing.", pct(std.item_chance), pct(self.loot.keepsake_chance), plain.max_mob_level + 1),
                format!("Rarity from the rank's table (Standard: {}). A plain find is made as the rank's other table says (Standard: {}). Inside a dungeon each item has {} to be one step better: a plain one better made, a magic one of the next rarity.", odds(&std.rarity), craft_odds(&std.craft), pct(self.loot.dungeon.upgrade_chance)),
                format!("Mobs up to level {} drop only plain things, {}× as often.", plain.max_mob_level, plain.item_mult),
                format!("Item level: mob level + the rarity's offset + a roll of {:+}..{:+}, kept within 1..{}.", self.items.ilvl_roll[0], self.items.ilvl_roll[1], self.items.ilvl_max),
                format!("Base: {} of drops pick from bases the looter's class can use in its own armour weight (their affixes lean to the class's stats, never below {} of their weight); the rest is anything that drops.", pct(self.loot.usable_bias), pct(self.loot.class_affix_floor)),
                format!("Early weapons: from mob level {} to {}, a weapon for a known class is of its own fighting style and primary skill, wearable at the mob's level.", self.character.start.level + 1, self.items.starter_weapon_through),
                "Bonus armour: start-town mobs with a gear chance (bestiary `gear_chance`) add one plain piece of the looter's armour weight; a guaranteed lair cache always holds at least one piece.".into(),
                format!("Named rewards: a boss with a seeded pool gives one named item on each character's first kill ({}), then {} of kills; Sovereigns {} of kills. On top of the normal drops.", pct(s.boss_first_kill), pct(s.boss_repeat), pct(s.sovereign)),
                format!("A boss of a kind that carries gear leaves {} plain masterwork beside its magic find, a Sovereign {}.", self.loot.ranks[&Rank::Boss].masterworks, self.loot.ranks[&Rank::Sovereign].masterworks),
                format!("A veteran rolls at Veteran rank and leaves a keepsake named for it (\"{}\"): {}, a base of its name style that the looter can use.", self.veterans.keepsake.name, good_odds(&self.loot.good_finds.rarity)),
                "Every other mob of Veteran rank leaves something good too, by the same odds, when nothing it rolled is magic or a masterwork.".into(),
                format!("Augment runes: a Minion leaves one in {} of kills, Standard {}, Veteran {}, Boss {}, Sovereign {}, and a Sovereign's comes with a second {} of the time. The foe's level sets the rune level (1 to {}, one for every {} levels): the lowest has {} of the strength, the highest all of it.", rune(Rank::Minion), rune(Rank::Standard), rune(Rank::Veteran), rune(Rank::Boss), rune(Rank::Sovereign), pct(runes.second_chance.get(&Rank::Sovereign).copied().unwrap_or(0.0)), self.top_rune_level(), runes.level_span, pct(runes.level_strength[0])),
                "Augment runes and bags come on their own random streams, so they never change the rest of the drop.".into(),
            ],
            code: "rules/src/loot.rs (kill_drop, roll_item, roll_armour), loot/veteran.rs",
            samples,
        })
    }

    pub(super) fn digest_sources(&self) -> Result<Vec<Source>, LoadError> {
        let mut out = vec![self.digest_kill()?];
        let treasure = (0..3)
            .map(|seed| {
                self.loot(
                    &LootSource::Treasure {
                        level: 12,
                        region: "veridia",
                        great: seed == 2,
                    },
                    seed,
                )?
                .one()
            })
            .collect::<Result<Vec<_>, _>>()?;
        out.push(self.digest_carried()?);
        out.push(Source {
            id: "treasure",
            title: "Treasure chests",
            when: "A discovery chest in a delve, a camp, a sheltered passage or a habitat pocket is opened. Each chest is claimed once per world.".into(),
            steps: vec![
                format!("A chest always holds one good thing: {}.", good_odds(&self.loot.treasure.chest)),
                format!("The great chest at a dungeon's end: {}.", good_odds(&self.loot.treasure.great)),
                "From Exquisite up it is enchanted. That enchantment is chosen first, from the treasure enchantments by weight × the region's bias, then a base it fits, so more sword models never dilute boots.".into(),
                "Item level: the site's level. Budget, material and bonuses are the usual ones.".into(),
            ],
            code: "rules/src/loot/treasure.rs",
            samples: treasure,
        });
        out.push(self.digest_vendor()?);
        out.extend(self.digest_kits()?);
        out.push(Source {
            id: "seeded",
            title: "Named items",
            when: "A boss's named reward, a relic stage, the Library's pages and the cheat menu all make the same named item.".into(),
            steps: vec![
                "Fixed name, base, rarity, item level, material, enchantment, and the one stat (two on a Mythic) it raises with its whole budget.".into(),
            ],
            code: "rules/src/loot.rs (roll_seeded)",
            samples: vec![],
        });
        Ok(out)
    }

    fn digest_carried(&self) -> Result<Source, LoadError> {
        let arms = &self.loot.arms;
        let mut samples = vec![];
        for (seed, level) in [4, 9, 16, 24].into_iter().enumerate() {
            let source = LootSource::Carried {
                creature: "roadside_skeleton",
                level,
                rank: Rank::Standard,
            };
            samples.extend(self.loot(&source, seed as u64)?.items);
        }
        let worn = &self.items.rarities[&Rarity::Worn];
        let names: Vec<&str> = self.items.tiers.iter().map(|t| t.worn_metal.as_str()).collect();
        Ok(Source {
            id: "carried",
            title: "Weapons in their hands",
            when: "A mob that uses weapons comes into the world. What it holds is what lies in its loot, for every player in the party.".into(),
            steps: vec![
                format!("Its kin says how many are armed at all (skeletons {}) and with what; the rest fight with bare hands.", pct(arms.kins.get("bones").map_or(1.0, |k| k.armed))),
                format!("Most weapons are Worn: {} of an ordinary one's damage, {} of its price. By level they are {}.", pct(self.craft_mult(worn.craft)), pct(worn.value), names.join(", ")),
                format!("With {} of its rank's item chance it is a proper find instead, with the rank's odds. Its other finds are that much rarer.", pct(arms.share)),
                "Veterans and bosses never carry Worn weapons.".into(),
            ],
            code: "rules/src/loot/carried.rs",
            samples,
        })
    }

    fn digest_vendor(&self) -> Result<Source, LoadError> {
        let v = &self.economy.vendors;
        let trade = (self.economy.trades.iter())
            .find(|(_, t)| t.loom_forged)
            .map(|(id, _)| id.as_str())
            .ok_or_else(|| LoadError("economy.json: no Loom-Forged trade".into()))?;
        let mut samples = vec![];
        for (seed, loom_forged) in [(1, false), (2, true), (3, true)] {
            let source = LootSource::Ware {
                trade,
                ilvl: 15,
                loom_forged,
            };
            samples.push(self.loot(&source, seed)?.one()?);
        }
        Ok(Source {
            id: "vendor",
            title: "Vendors",
            when: "Each Solvanic day a vendor lays out its trade's wares; the same vendor on the same day shows every player the same table.".into(),
            steps: vec![
                format!("Plain wares: the trade's count of Common pieces of its item kinds ({}), at item levels spread across the market's level band, cheapest first, no two alike.", craft_odds(&v.ware_craft)),
                format!("In a capital a Loom-Forged trade adds {} pieces: {}, with the Veridian bias, at a random level of the band, priced ×{}.", v.procedural_stock, good_odds(&v.procedural_rarity), v.procedural_price_mult),
                "Now and then one augment rune, and the plain vendor bag for trades that sell bags.".into(),
            ],
            code: "rules/src/loot/vendor.rs (the piece), rules/src/trade.rs (the table)",
            samples,
        })
    }

    fn digest_kits(&self) -> Result<Vec<Source>, LoadError> {
        let quest: crate::quests::QuestDef = serde_json::from_value(json!({
            "id": "sample", "title": "A sample quest", "level": 12, "size": "normal",
            "equipment": true, "giver": "nobody", "summary": "", "offer": "",
            "steps": [], "back": "", "done": "",
        }))
        .map_err(|e| LoadError(format!("sample quest: {e}")))?;
        let tiers: Vec<String> = (self.quests.rewards.item.iter())
            .map(|(size, r)| match r {
                crate::world_rules::ItemReward::Roll { choice, rarity, craft } => {
                    let made = craft.map_or(String::new(), |c| format!(" ({})", key(c)));
                    format!("{size}: a choice of {choice}, {}{made}", rarity_name(*rarity))
                }
                crate::world_rules::ItemReward::Text(t) => format!("{size}: {t}"),
            })
            .collect();
        let fresh = Inventory::new_character(
            self,
            Owner {
                class: "warrior".into(),
                level: 1,
            },
            0,
            5,
        )?;
        let start = self.character.start.level;
        let class = "warrior";
        Ok(vec![
            Source {
                id: "quest",
                title: "Quest rewards",
                when: "A quest that offers equipment is handed in; the player picks one piece.".into(),
                steps: vec![
                    format!("Reward sizes: {}.", tiers.join("; ")),
                    "The pieces are the class's own weapon (of its primary skill), a chest and legs piece of its armour weight; casters see armour first.".into(),
                    "Item level: the quest's level. The quest and the class make the seed, so the offer is the same on every preview and reconnect.".into(),
                ],
                code: "rules/src/loot/kits.rs (quest_gear)",
                samples: self.loot(&LootSource::Quest { class, quest: &quest }, 0)?.items,
            },
            Source {
                id: "new_character",
                title: "A new character",
                when: "A character is made.".into(),
                steps: vec![
                    format!("One plain Common weapon of its fighting style at level {start}; a bow for an archer, and a ranger's blade beside its bow."),
                    "No armour: that comes from hunting.".into(),
                ],
                code: "rules/src/loot/kits.rs (new_character_kit)",
                samples: self.loot(&LootSource::NewCharacter { class: "ranger" }, 5)?.items,
            },
            Source {
                id: "first_return",
                title: "The first return",
                when: "A new character comes back to town the first time.".into(),
                steps: vec![
                    format!("One plain Common piece at item level {} that is an upgrade over what is worn: a caster's chest or legs first, a fighter's weapon first.", start + 1),
                    "Returning late never scales the prize.".into(),
                ],
                code: "rules/src/loot/kits.rs (first_upgrade)",
                samples: self.loot(&LootSource::FirstReturn(&fresh), 17)?.items,
            },
            Source {
                id: "conjured",
                title: "Conjure Armaments",
                when: "A magician conjures a weapon for a party member.".into(),
                steps: vec![
                    "A weapon of the holder's fighting style at the caster's level, at the spell's rarity.".into(),
                    "Always Magic (it hurts spectral undead), worth nothing, never sold, banked or traded, gone with the session.".into(),
                ],
                code: "rules/src/loot/kits.rs (conjured_weapon)",
                samples: vec![self.loot(&LootSource::Conjured { class, ilvl: 20, rarity: Rarity::Uncommon }, 3)?.one()?],
            },
            Source {
                id: "kit",
                title: "Full kits (tests)",
                when: "Test characters and the pin that keeps worn gear in step with the combat model.".into(),
                steps: vec![format!("One piece for every paperdoll slot the class can fill, as a character usually wears them: of an Uncommon kit {} are Uncommon, the rest plain.", pct(self.items.kits.magic[&Rarity::Uncommon]))],
                code: "rules/src/loot/kits.rs (roll_kit)",
                samples: vec![],
            },
        ])
    }

    fn digest_assembly(&self) -> Value {
        let b = &self.items.budget;
        let d = &self.items.weapon_dps;
        let q = &self.items.quality;
        let rl = &self.items.required_level;
        json!([
            format!("Budget = ({} + {}·iLvl + {}·iLvl²) × rarity budget × slot share × quality.", b.a, b.b, b.c),
            format!("Quality rolls {:.2}–{:.2} on drops and {:.2}–{:.2} on crafted shells (which also get {} more tempering charges).", q.drop[0], q.drop[1], q.crafted[0], q.crafted[1], q.crafted_extra_tempering),
            "Material: the tier's own name for the base's material, or one of the region's materials of that tier.".to_string(),
            "Bonuses: each affix raises one stat. Uncommon and Exquisite have one, with the whole budget; Rare and Mythic two, which share it. A plain piece has none, so what has no damage, armour or light of its own (rings, amulets, trinkets, class focus items) is always magic.".to_string(),
            "Affixes: allowed for the slot and item level, big enough to feel and not over the stat's cap, weighted by the region's bias, the looter's class and what the kind of thing leans to (a quiver to armour penetration).".to_string(),
            "A bonus = budget points ÷ the stat's cost, then the tier's resist and crit bonus, capped and rounded.".to_string(),
            format!("Craft: a fine piece has {} of an ordinary one's damage, armour, block and light, a masterwork {}. Exquisite pieces are finely made, Mythic ones masterworks, the rest ordinary.", pct(self.craft_mult(super::Craft::Fine)), pct(self.craft_mult(super::Craft::Masterwork))),
            "Armour comes from the armour weight's mitigation at that item level × the slot's armour share × the tier bonus. Shields add block.".to_string(),
            format!("Weapon DPS = ({} + {}·iLvl) × hands × tier bonus × quality × craft; hits spread ±{} around DPS × delay.", d.a, d.b, pct(self.items.hit_spread)),
            "Enchantment: always on Exquisite and Mythic, never on the rest (some named items apart), from those that fit the base, weighted by the region's bias.".to_string(),
            "Magic tag: tiers that are magic, or any non-Common or well made piece from item level 15.".to_string(),
            format!("Required level = item level {:+} (at most {}). Name: [Craft or Prefix] [Material] [Base] [of Suffix].", rl.offset, rl.max),
            "A staff, wand or scepter also has spell power, as a sword has damage: a Common's slot budget, × craft.".to_string(),
        ])
    }

    fn digest_rarities(&self) -> Value {
        Value::Array(
            std::iter::once(&Rarity::Worn)
                .chain(&RARITIES)
                .filter_map(|r| self.items.rarities.get(r).map(|d| (r, d)))
                .map(|(r, d)| {
                    json!({
                        "rarity": rarity_name(*r), "budget": d.budget, "craft": key(d.craft),
                        "ilvl_offset": d.ilvl_offset, "affixes": d.affixes,
                        "enchanted": d.enchanted, "socket": d.socket,
                        "value": d.value, "tempering": d.tempering,
                    })
                })
                .collect(),
        )
    }

    fn digest_ranks(&self) -> Value {
        Value::Array(
            RANKS
                .iter()
                .filter_map(|r| self.loot.ranks.get(r).map(|l| (r, l)))
                .map(|(r, l)| {
                    let rarity: serde_json::Map<String, Value> = RARITIES
                        .iter()
                        .map(|x| {
                            (
                                rarity_name(*x).to_string(),
                                json!(l.rarity.get(x).copied().unwrap_or(0.0)),
                            )
                        })
                        .collect();
                    json!({
                        "rank": key(r), "item_chance": l.item_chance, "items": l.items,
                        "coin": l.coin, "purse_share": l.purse_share, "rarity": rarity,
                        "masterworks": l.masterworks, "craft": craft_odds(&l.craft),
                        "bag_chance": self.loot.bags.drop_chance.get(r).copied().unwrap_or(0.0),
                    })
                })
                .collect(),
        )
    }

    fn digest_families(&self) -> Value {
        Value::Array(
            (self.loot.mob_families.iter())
                .map(|(id, f)| {
                    json!({
                        "family": id, "carry": key(f.carry), "trophy": f.trophy,
                        "trophy_chance": f.trophy_chance, "coin": f.coin,
                    })
                })
                .collect(),
        )
    }

    fn digest_curve(&self) -> Value {
        let levels = [1u32, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 65];
        Value::Array(
            levels
                .iter()
                .filter(|l| **l <= self.items.ilvl_max)
                .map(|&l| {
                    let tier = self.tier_for(l);
                    json!({
                        "ilvl": l,
                        "budget": (self.items.budget.at(l as f32) * 10.0).round() / 10.0,
                        "weapon_dps": (self.items.weapon_dps.at(l as f32) * 10.0).round() / 10.0,
                        "value_common": self.item_value(l, Rarity::Common),
                        "coin": (self.loot.coin.at(l as f32) * 10.0).round() / 10.0,
                        "tier": tier.tier, "metal": tier.metal,
                    })
                })
                .collect(),
        )
    }

    fn digest_slots(&self) -> Value {
        Value::Array(
            (self.items.slots.iter())
                .map(|(s, d)| json!({"slot": key(s), "budget": d.budget, "armor": d.armor, "group": key(d.group)}))
                .collect(),
        )
    }

    fn digest_stats(&self) -> Value {
        Value::Array(
            (self.items.stats.iter())
                .map(|(s, d)| json!({"stat": key(s), "name": d.name, "cost": d.cost, "cap": d.cap}))
                .collect(),
        )
    }

    fn digest_tiers(&self) -> Value {
        Value::Array(
            (self.items.tiers.iter())
                .map(|t| {
                    json!({
                        "tier": t.tier, "ilvl": t.ilvl, "metal": t.metal, "hide": t.hide,
                        "cloth": t.cloth, "wood": t.wood, "magic": t.magic,
                        "armor_pct": t.bonus.armor_pct, "weapon_pct": t.bonus.weapon_pct,
                        "resist_pct": t.bonus.resist_pct, "crit_pct": t.bonus.crit_pct,
                    })
                })
                .collect(),
        )
    }

    fn digest_affixes(&self) -> Value {
        let stat_name = |s| self.items.stats.get(s).map_or(key(s), |d| d.name.clone());
        Value::Array(
            (self.loot.affix_families.iter())
                .map(|f| {
                    let affixes: Vec<Value> = (self.loot.affixes.iter())
                        .filter(|a| a.family == f.id)
                        .map(|a| {
                            json!({
                                "name": a.name, "min_ilvl": a.min_ilvl, "weight": a.weight,
                                "stat": stat_name(&a.stat),
                            })
                        })
                        .collect();
                    json!({
                        "family": f.name, "kind": key(f.kind),
                        "slots": f.slots.iter().map(|s| key(*s)).collect::<Vec<_>>(),
                        "affixes": affixes,
                    })
                })
                .collect(),
        )
    }

    fn digest_aspects(&self) -> Value {
        Value::Array(
            (self.loot.aspects.iter())
                .map(|a| {
                    let fits: Vec<String> = (a.slots.iter().flatten().map(|s| key(*s)))
                        .chain(a.only.iter().flatten().map(|s| key(*s)))
                        .chain(a.kinds.iter().flatten().cloned())
                        .collect();
                    json!({
                        "name": a.name, "tradition": a.tradition, "fits": fits,
                        "weight": a.weight, "signature": a.signature,
                        "text": a.description, "note": a.note, "tags": a.tags,
                    })
                })
                .collect(),
        )
    }

    fn digest_regions(&self) -> Value {
        Value::Array(
            (self.loot.regions.iter())
                .map(|r| {
                    json!({
                        "id": r.id, "kind": r.kind,
                        "materials": r.materials.iter().map(|m| format!("{} (tier {})", m.name, m.tier)).collect::<Vec<_>>(),
                        "affix_mult": r.affix_mult, "aspect_mult": r.aspect_mult,
                    })
                })
                .collect(),
        )
    }

    fn digest_seeded(&self) -> Result<Value, LoadError> {
        let mut out = vec![];
        for sd in &self.loot.seeded_items {
            let item = self.loot(&LootSource::Seeded { id: &sd.id }, 1)?.one()?;
            let source = self
                .boss(&sd.source)
                .map_or(sd.source.clone(), |b| b.name.clone());
            out.push(json!({"source": source, "item": self.digest_item(&item)}));
        }
        Ok(Value::Array(out))
    }

    fn digest_bases(&self) -> Value {
        Value::Array(
            (self.items.bases.iter())
                .map(|b| {
                    json!({
                        "name": b.name, "slot": key(b.slot), "kind": b.kind,
                        "armor_weight": b.armor_weight.map(key),
                        "delay": b.weapon.as_ref().map(|w| w.delay),
                        "damage": b.weapon.as_ref().map(|w| key(w.damage_type)),
                        "drops": b.drops, "classes": b.classes,
                    })
                })
                .collect(),
        )
    }
}
