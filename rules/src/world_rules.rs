//! `economy.json`, `death.json`, `ai.json`, `quests.json` and `session.json`
//! as strict types, plus the few rules that are formulas: prices in hours of
//! wage, Ashen XP Debt, aggro radius and the co-op XP split.

use crate::data::{Curve, Rank, Rarity};
use crate::load::{LoadError, Rules};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// economy.json
// ---------------------------------------------------------------------------

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CoinUnit {
    pub id: String,
    pub name: String,
    /// In copper.
    pub value: u64,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Currency {
    pub units: Vec<CoinUnit>,
    pub weightless: bool,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PriceMods {
    /// Per faction standing; `null` = the vendor refuses to trade.
    pub faction: BTreeMap<String, Option<f32>>,
    pub race: BTreeMap<String, f32>,
    pub min: f32,
    pub max: f32,
    pub note: String,
}

/// Which level a price in hours of wage is taken at.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum PriceLevel {
    Fixed(u32),
    /// `ability` (its unlock level), `player` or `item` (its item level).
    Of(String),
}

/// Resolve wage prices only via Rules::price, which applies any level discount.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Price {
    #[serde(default)]
    hours: Option<f32>,
    /// Below this level, charge the fraction level / full_price_level of the hours.
    #[serde(default)]
    full_price_level: Option<std::num::NonZeroU32>,
    #[serde(default)]
    pub value_share: Option<f32>,
    #[serde(default)]
    pub level: Option<PriceLevel>,
    /// Lowest faction standing that may buy it.
    #[serde(default)]
    pub faction: Option<String>,
    #[serde(default)]
    pub note: String,
}

impl Price {
    pub(crate) fn check_basis(&self, name: &str) -> Result<(), LoadError> {
        if self.hours.is_none() == self.value_share.is_none() {
            return crate::load::err(format!(
                "economy.json: price `{name}` needs hours or value_share, not both"
            ));
        }
        if self.full_price_level.is_some() && self.hours.is_none() {
            return crate::load::err(format!(
                "economy.json: price `{name}` needs hours for full_price_level"
            ));
        }
        Ok(())
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Vendors {
    pub restock: String,
    /// How plain wares are made.
    pub ware_craft: crate::loot::CraftOdds,
    pub procedural_stock: u32,
    pub procedural_rarity: BTreeMap<Rarity, f32>,
    pub procedural_price_mult: f32,
    pub ilvl: String,
    /// What the plain vendor bag is called.
    pub bag_name: String,
    pub note: String,
}

/// One kind of vendor (`economy.json` → `trades`, rules/src/trade.rs).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TradeDef {
    pub name: String,
    /// Item kinds (`items.json` bases' `kind`) it stocks.
    pub wares: Vec<String>,
    /// Pieces laid out each Solvanic day.
    pub count: u32,
    /// In a capital it also carries Loom-Forged pieces.
    pub loom_forged: bool,
    /// The odds its Loom-Forged pieces are rolled by, in place of
    /// `vendors.procedural_rarity`.
    #[serde(default)]
    pub rarity: Option<BTreeMap<Rarity, f32>>,
    /// Sells the plain vendor bag.
    pub bags: bool,
    /// Mends worn gear.
    pub repairs: bool,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Inventory {
    pub backpack_slots: u32,
    pub bag_slots: u32,
    pub bag_sizes: BTreeMap<String, u32>,
    pub stack: BTreeMap<String, u32>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Bank {
    #[serde(rename = "where")]
    pub place: String,
    pub slots: u32,
    pub inner_sanctum_slots: u32,
    pub shared_chest_slots: u32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Phial {
    pub resist: f32,
    pub minutes: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Food {
    pub well_fed_minutes: f32,
    pub needs_campfire: bool,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Fuel {
    pub lamp_oil_minutes: f32,
    pub torch_minutes: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Consumables {
    /// Seconds; all potions share it.
    pub potion_cooldown: f32,
    pub potions: BTreeMap<String, BTreeMap<String, f32>>,
    pub resist_phial: Phial,
    pub food: Food,
    pub light_fuel: Fuel,
    pub ammo: BTreeMap<String, String>,
    pub reagents: BTreeMap<String, String>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Campfire {
    pub duration: f32,
    /// Metres around the fire that rest faster.
    pub radius: f32,
    /// Seconds from empty to full with a campfire (04 §4.7).
    pub recovery_target: [f32; 2],
    pub cost: String,
    pub no_hostile_within: f32,
    pub indoors: bool,
    pub per_party: u32,
    pub note: String,
}

/// `trades` holds a `note` beside the trades themselves.
pub(crate) fn trades<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<BTreeMap<String, TradeDef>, D::Error> {
    use serde::de::Error;
    let mut raw: BTreeMap<String, serde_json::Value> = Deserialize::deserialize(d)?;
    raw.remove("note");
    raw.into_iter()
        .map(|(k, v)| {
            serde_json::from_value(v)
                .map(|t| (k.clone(), t))
                .map_err(|e| D::Error::custom(format!("trades.{k}: {e}")))
        })
        .collect()
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Economy {
    pub note: String,
    pub currency: Currency,
    /// Vendor value of an item: this × budget(iLvl) × rarity value, in copper.
    pub item_value_per_point: f32,
    /// Share of value a vendor pays.
    pub sell_ratio: f32,
    /// Least copper a vendor pays for one piece of anything it takes.
    pub sell_floor: u64,
    pub sell_note: String,
    /// The pace the wage assumes.
    pub kills_per_hour: f32,
    /// Copper per hour of killing at level L.
    pub wage: Curve,
    pub wage_note: String,
    pub price_mods: PriceMods,
    pub prices: BTreeMap<String, Price>,
    pub vendors: Vendors,
    /// Kinds of vendor; `note` explains them.
    #[serde(deserialize_with = "crate::world_rules::trades")]
    pub trades: BTreeMap<String, TradeDef>,
    pub inventory: Inventory,
    pub bank: Bank,
    pub consumables: Consumables,
    pub campfire: Campfire,
}

// ---------------------------------------------------------------------------
// death.json
// ---------------------------------------------------------------------------

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct XpDebt {
    /// Deaths below this level leave no debt (Arnd, 2026-12-12).
    pub from_level: u32,
    /// Debt per death as a share of the level's XP-to-next.
    pub per_death: f32,
    /// Most debt, as a share of the level's XP-to-next.
    pub cap: f32,
    /// Share of each XP gain that pays debt.
    pub absorb: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Gravestones {
    pub max: u32,
    pub on_second_death: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum DebtRemoved {
    Share(f32),
    /// Taken from the resurrection spell.
    From(String),
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Recovery {
    pub clears_penalty: bool,
    pub returns_coin: bool,
    pub debt_removed: DebtRemoved,
    #[serde(default)]
    pub price: Option<String>,
    #[serde(default, rename = "where")]
    pub place: Option<String>,
    /// How close one must come (metres): the walk back to the stone.
    #[serde(default)]
    pub reach: Option<f32>,
    #[serde(default)]
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Release {
    pub wait_limit: f32,
    pub solo_prompt: bool,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Drag {
    pub range: f32,
    pub speed_mult: f32,
    pub who: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SummonRemains {
    pub reagent: String,
    pub range: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DeathCoop {
    pub party_wipe: String,
    pub guest_bind: String,
    pub guest_leaves_with_gravestone: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Death {
    pub note: String,
    pub echo_penalty: f32,
    pub echo_note: String,
    pub xp_debt: XpDebt,
    pub gravestones: Gravestones,
    pub recovery: BTreeMap<String, Recovery>,
    pub release: Release,
    pub drag: Drag,
    pub summon_remains: SummonRemains,
    pub durability: String,
    pub co_op: DeathCoop,
}

// ---------------------------------------------------------------------------
// ai.json
// ---------------------------------------------------------------------------

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Aggro {
    pub radius: BTreeMap<Rank, f32>,
    pub per_level: f32,
    pub min_mult: f32,
    pub max_mult: f32,
    pub gray_ignores: bool,
    pub always_aggro_tags: Vec<String>,
    /// How much darkness, a light and sneaking count: 1 as written, 0 not at all.
    pub senses_strength: f32,
    pub senses_note: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AiLight {
    pub lit_mult: f32,
    /// The same under the open sky at night, where a light is seen from afar.
    pub lit_mult_open: f32,
    pub dark_unlit_mult: f32,
    /// Mobs with one of these tags see as well in the dark.
    pub darkvision_tags: Vec<String>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Stealth {
    pub sneak_mult: f32,
    pub rating_scale: f32,
    pub min_mult: f32,
    pub light_breaks: bool,
    pub detect_rule: String,
    pub perks: BTreeMap<String, f32>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Vision {
    pub normal: f32,
    pub low_light: f32,
    pub infravision: f32,
    pub ultravision: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HelpCall {
    pub tags: Vec<String>,
    pub hp_pct: f32,
    pub radius: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Social {
    pub link_radius: f32,
    /// A pacified mob (Pacify, Harmony of the Wild: the `pacified` tag)
    /// links over this share of `link_radius` only, its camp included.
    pub pacified_link: f32,
    pub link_by: Vec<String>,
    pub help_call: HelpCall,
    /// How far (m) a noise carries to a den that nobody of its own warns.
    pub earshot: f32,
    /// How long (s) an alarm stays up after it was last raised, and until nobody fights.
    pub alarm_s: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Leash {
    pub outdoor: f32,
    /// A hard limit keeps bottom dwellers off the practice lane.
    pub seabed: f32,
    pub dungeon: f32,
    pub no_damage_for: f32,
    pub sanctuary_leash: f32,
    pub reset: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Flee {
    /// Mob family → health share it flees below.
    pub families: BTreeMap<String, f32>,
    pub speed_mult: f32,
    pub distance: f32,
    pub runner_fetch: [u32; 2],
    pub runner_radius: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Named {
    pub placeholder_chance: f32,
    pub dungeon_chance: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Respawn {
    pub outdoor: BTreeMap<Rank, f32>,
    pub dungeon: BTreeMap<Rank, f32>,
    /// Nobody of a dungeon comes back while a visitor is in it, nor sooner than
    /// this (s) after the last one left.
    pub dungeon_absent: f32,
    pub boss: f32,
    pub sovereign: f32,
    /// A start town's ring (`starter_rings.json`): every rank comes back
    /// after this many seconds outdoors.
    pub starter: f32,
    pub spread: f32,
    pub named: Named,
    pub clock: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DayNight {
    pub swap: String,
    pub keep_in_combat: bool,
    pub sight: f32,
    pub note: String,
}

/// What a mob does while nobody fights it (`ai.json` → `camp_life`).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum LifeAct {
    /// Standing at rest (also: fighting, walking home, dead).
    #[default]
    Idle,
    /// On its way to another spot of its camp.
    Walk,
    Sit,
    Eat,
    Talk,
    Laugh,
    /// Standing guard, looking about.
    Watch,
    Chant,
    Sleep,
    /// At the work somebody drives them to (host_captives.rs).
    Work,
    /// Crouching behind cover, in wait for somebody (host_hangs.rs).
    Lurk,
}

impl LifeAct {
    pub const ALL: [LifeAct; 11] = [
        LifeAct::Idle,
        LifeAct::Walk,
        LifeAct::Sit,
        LifeAct::Eat,
        LifeAct::Talk,
        LifeAct::Laugh,
        LifeAct::Watch,
        LifeAct::Chant,
        LifeAct::Sleep,
        LifeAct::Work,
        LifeAct::Lurk,
    ];

    /// Its name in the data files and as an animation state.
    pub fn id(self) -> &'static str {
        match self {
            LifeAct::Idle => "idle",
            LifeAct::Walk => "walk",
            LifeAct::Sit => "sit",
            LifeAct::Eat => "eat",
            LifeAct::Talk => "talk",
            LifeAct::Laugh => "laugh",
            LifeAct::Watch => "watch",
            LifeAct::Chant => "chant",
            LifeAct::Sleep => "sleep",
            LifeAct::Work => "work",
            LifeAct::Lurk => "lurk",
        }
    }

    pub fn is_idle(&self) -> bool {
        *self == LifeAct::Idle
    }
}

/// A place in a camp made for one of its people.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum SpotKind {
    /// By a fire, facing it.
    Sit,
    /// At the spit.
    Cook,
    /// At the camp's edge, looking out.
    Guard,
    /// Free ground to stand about on.
    Stand,
    /// Before the totem.
    Chant,
    /// On a bed.
    Sleep,
    /// Elevated roost, rock crown, or column ledge for flying/perching creatures.
    Perch,
}

impl SpotKind {
    pub const ALL: [SpotKind; 7] = [
        SpotKind::Sit,
        SpotKind::Cook,
        SpotKind::Guard,
        SpotKind::Stand,
        SpotKind::Chant,
        SpotKind::Sleep,
        SpotKind::Perch,
    ];
}

/// Where a role likes to be, by day and by night: weights per spot kind.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RoleLife {
    pub day: BTreeMap<SpotKind, f32>,
    pub night: BTreeMap<SpotKind, f32>,
}

/// The daily round of a camp (`ai.json` → `camp_life`).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CampLife {
    /// Night, in hours of the day: from, until.
    pub night: [f32; 2],
    /// At dusk and dawn everyone moves on within this many seconds.
    pub turn_within_s: f32,
    /// Seconds one stays at a spot of each kind: least, most.
    pub stay_s: BTreeMap<SpotKind, [f32; 2]>,
    /// What one does at a spot of each kind: weights per act.
    pub acts: BTreeMap<SpotKind, BTreeMap<LifeAct, f32>>,
    /// Seconds one act lasts: least, most.
    pub act_s: BTreeMap<LifeAct, [f32; 2]>,
    /// Aggro radius while doing it (a sleeper notices late, a guard early).
    pub aggro_mult: BTreeMap<LifeAct, f32>,
    /// Acts that need someone of the camp sitting within `company_m`.
    pub company: Vec<LifeAct>,
    pub company_m: f32,
    pub roles: BTreeMap<String, RoleLife>,
    pub note: String,
}

impl CampLife {
    pub fn is_night(&self, hour: f32) -> bool {
        let [from, until] = self.night;
        if from <= until {
            hour >= from && hour < until
        } else {
            hour >= from || hour < until
        }
    }

    pub(crate) fn validate(&self) -> Result<(), LoadError> {
        let bad = |m: String| Err(LoadError(format!("ai.json: camp_life: {m}")));
        let span = |what: &str, r: [f32; 2]| {
            if r[0] > 0.0 && r[1] >= r[0] {
                Ok(())
            } else {
                Err(LoadError(format!(
                    "ai.json: camp_life: {what} {r:?} must be least, most (above 0)"
                )))
            }
        };
        for k in SpotKind::ALL {
            let Some(stay) = self.stay_s.get(&k) else {
                return bad(format!("stay_s has no {k:?}"));
            };
            span("stay_s", *stay)?;
            match self.acts.get(&k) {
                Some(a) if a.values().any(|w| *w > 0.0) => {
                    if a.values().any(|w| *w < 0.0) {
                        return bad(format!("acts of {k:?} has a negative weight"));
                    }
                    if a.contains_key(&LifeAct::Walk) {
                        return bad(format!("acts of {k:?}: walk is not done at a spot"));
                    }
                }
                _ => return bad(format!("acts has nothing to do at {k:?}")),
            }
        }
        for a in LifeAct::ALL {
            let Some(m) = self.aggro_mult.get(&a) else {
                return bad(format!("aggro_mult has no {}", a.id()));
            };
            if !(0.0..=3.0).contains(m) {
                return bad(format!("aggro_mult of {} is {m}", a.id()));
            }
            if a != LifeAct::Walk {
                let Some(s) = self.act_s.get(&a) else {
                    return bad(format!("act_s has no {}", a.id()));
                };
                span("act_s", *s)?;
            }
        }
        if self.roles.is_empty() {
            return bad("no roles".into());
        }
        for (id, r) in &self.roles {
            for (half, w) in [("day", &r.day), ("night", &r.night)] {
                if !w.values().any(|v| *v > 0.0) || w.values().any(|v| *v < 0.0) {
                    return bad(format!("role {id} has no place to be by {half}"));
                }
            }
        }
        if !(0.0..24.0).contains(&self.night[0]) || !(0.0..24.0).contains(&self.night[1]) {
            return bad(format!("night {:?} is not hours of the day", self.night));
        }
        if self.turn_within_s <= 0.0 || self.company_m <= 0.0 {
            return bad("turn_within_s and company_m must be above 0".into());
        }
        Ok(())
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ai {
    pub lunge: crate::fight::Lunge,
    pub flight: crate::fight::Flight,
    pub crew: crate::crew::CrewAi,
    pub nests: crate::crew::NestAi,
    pub hangs: crate::crew::HangAi,
    pub prey: crate::prey::PreyAi,
    pub birds: crate::prey::BirdsAi,
    pub dark_hour: crate::crew::DarkHourAi,
    pub vents: VentRules,
    pub traps: TrapRules,
    /// What fog, rain and snow do to everybody's eyes and ears.
    pub weather: crate::sky_sense::WeatherSense,
    pub note: String,
    pub aggro: Aggro,
    pub light: AiLight,
    pub stealth: Stealth,
    pub vision: Vision,
    pub social: Social,
    pub leash: Leash,
    pub flee: Flee,
    pub respawn: Respawn,
    pub day_night: DayNight,
    pub camp_life: CampLife,
    pub factions: FactionAi,
    pub holders: HoldersAi,
}

/// Places of the open land that change hands (`ai.json` → `holders`).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HoldersAi {
    pub note: String,
    /// Others move in only while no player is this near (m).
    pub change_m: f32,
    /// How many days the ordinary groups of the open land stay where they are, before others come.
    pub wild_stays_days: u64,
}

impl Ai {
    pub(crate) fn validate(&self) -> Result<(), LoadError> {
        if let Some(why) = self.weather.faults().into_iter().next() {
            return Err(LoadError(why));
        }
        self.camp_life.validate()?;
        self.flight.validate()?;
        self.crew.validate()?;
        self.nests.validate()?;
        self.hangs.validate()?;
        self.prey.validate()?;
        self.birds.validate()?;
        self.lunge.validate()
    }
}

/// What a pit, a snare and a web of the open land do (`ai.json` `traps`, docs/overland/traps.md).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TrapRules {
    /// What falling into a pit costs, as a share of the most health one can have. Never the last point.
    pub harm: f32,
    /// Holds an enemy who fell in until it has climbed out. Players climb by themselves.
    pub pit: crate::data::StatusDef,
    /// Holds whoever has a foot in the loop.
    pub snare: crate::data::StatusDef,
    /// Holds whoever walked into a web.
    pub web: crate::data::StatusDef,
    /// The moths before a web fly up when somebody comes so near (m) ...
    pub moths_m: f32,
    /// ... and so long their dust shows it to everybody, until they come back (s).
    pub dust_s: f32,
    /// So many of the owners come when they hear it, the nearest first.
    pub come: usize,
    /// They hear it from so far (m).
    pub heard_m: f32,
    /// It is laid out again once no player is within this (m).
    pub resets_m: f32,
    /// Whoever lies in wait beside a road springs up when somebody is this near (m).
    pub springs_m: f32,
    pub note: String,
}

/// What a vent does besides its harm (`ai.json` `vents`, docs/dungeons/steam.md).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct VentRules {
    /// On everybody whom the dust of a puffball catches, friend and foe.
    pub dust: crate::data::StatusDef,
    /// On every player, companion and pet who stands in deep mud.
    pub mud: crate::data::StatusDef,
    pub note: String,
}

/// How faction mobs meet players by standing, and each other (`ai.json` →
/// `factions`).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FactionAi {
    /// A mob that warns (tier `warn`) does so when the player comes within
    /// its aggro radius times this.
    pub warn_mult: f32,
    /// Seconds a warned player may stay that close before it attacks.
    pub warn_s: f32,
    /// Metres within which mobs of enemy factions notice and fight each other.
    pub feud_radius: f32,
    /// Metres within which a faction's people (tier `aid`) join a player's
    /// fight against the faction's foes.
    pub aid_radius: f32,
    /// Two sides that fight each other in one place.
    pub sides: SidesAi,
    pub note: String,
}

/// How the two sides of a place fight each other (`ai.json` → `factions.sides`).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SidesAi {
    /// They begin a fight only with a player this near (m), who hears it.
    pub hear_m: f32,
    /// The share of the harm players must have done for a kill to be theirs.
    pub least_share: f32,
    /// How many each side may lose to the other on one visit, where the
    /// place says nothing else. Then both keep the peace.
    pub may_lose: u32,
    /// A player this near one of their camps (m) is in the place, where it is
    /// no dungeon.
    pub place_m: f32,
    pub clash: ClashAi,
}

/// How a few of each side meet on the ground between them.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ClashAi {
    /// How many of each side come, where the place says nothing else.
    pub size: usize,
    /// So long after one (s, from and to) comes the next.
    pub every_s: [f32; 2],
    /// Nobody comes from farther off (m).
    pub reach_m: f32,
    /// Whoever has not fought by then (s) goes home.
    pub lasts_s: f32,
    /// How fast they come (m/s).
    pub march_mps: f32,
    /// How far apart the two parties stand, and the people of one (m).
    pub apart_m: f32,
    pub beside_m: f32,
}

// ---------------------------------------------------------------------------
// quests.json
// ---------------------------------------------------------------------------

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Journal {
    pub floating_markers: bool,
    pub map_pins: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Dialogue {
    pub mode: String,
    pub turn_in: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum ItemReward {
    Roll {
        choice: u32,
        rarity: Rarity,
        /// How a plain one is made.
        #[serde(default)]
        craft: Option<crate::loot::Craft>,
    },
    Text(String),
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Rewards {
    pub kill_equivalents: BTreeMap<String, f32>,
    pub coin_hours: BTreeMap<String, f32>,
    pub item: BTreeMap<String, ItemReward>,
    pub faction: BTreeMap<String, i32>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct QuestPlan {
    pub share: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Bounty {
    pub repeat: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Trainers {
    #[serde(rename = "where")]
    pub place: String,
    pub faction: String,
    pub price: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RelicStage {
    pub level: u32,
    pub rarity: Rarity,
    pub ilvl: u32,
    pub signature_power: f32,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Relics {
    pub stages: Vec<RelicStage>,
    pub soulbound: bool,
    pub note: String,
    /// One questline per class (QST-03).
    pub lines: Vec<RelicLine>,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RelicLine {
    pub class: String,
    pub relic: String,
    pub steps: Vec<RelicStep>,
}

/// One step of a relic questline. `kind` says what `target` names:
/// explore (zone or dungeon), faction (faction, with `tier`), kill and trial
/// (bestiary boss), craft (tradeskill, with `skill`), collect (zone, with
/// `node` and `count`).
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RelicStep {
    pub stage: u32,
    pub kind: String,
    pub target: String,
    #[serde(default)]
    pub tier: Option<String>,
    #[serde(default)]
    pub skill: Option<u32>,
    #[serde(default)]
    pub node: Option<String>,
    #[serde(default)]
    pub count: Option<u32>,
    /// A party member other than the relic's owner may do it.
    #[serde(default)]
    pub any_party_member: bool,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Quests {
    pub note: String,
    pub types: Vec<String>,
    pub journal: Journal,
    pub dialogue: Dialogue,
    pub rewards: Rewards,
    pub quest_xp_plan: QuestPlan,
    pub bounty: Bounty,
    pub trainers: Trainers,
    pub relics: Relics,
}

// ---------------------------------------------------------------------------
// session.json
// ---------------------------------------------------------------------------

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Party {
    pub companion_return_s: u32,
    /// Only checked on recruitment. Party members may level up together.
    pub companion_level_gap: u32,
    pub max_players: u32,
    pub pets_count: bool,
    pub charmed_count: bool,
    pub group_teleport_radius: f32,
    pub call_of_the_hero: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ownership {
    pub character: String,
    pub world: String,
    pub character_keeps: Vec<String>,
    pub world_keeps: Vec<String>,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GroupXp {
    pub range: f32,
    /// Party size → total XP multiplier, split evenly.
    pub group_total: BTreeMap<u32, f32>,
    pub con_from: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Mentor {
    pub min_gap: u32,
    pub to_within: u32,
    pub gear_ilvl_over: u32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HostLeaves {
    pub warning: f32,
    pub guests: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Join {
    #[serde(rename = "where")]
    pub place: String,
    pub wait_for_out_of_combat: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Pause {
    pub solo: bool,
    pub co_op: bool,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Net {
    pub sim_hz: f32,
    pub snapshot_hz_near: f32,
    pub snapshot_hz_far: f32,
    pub near_radius: f32,
    pub kb_per_s_per_guest: f32,
    pub max_rtt_ms: f32,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Save {
    pub files: Vec<String>,
    pub autosave_seconds: f32,
    pub autosave_events: Vec<String>,
    pub manual: String,
    pub backups: u32,
    pub characters_per_world: String,
    pub home_world: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Versions {
    pub format_field: String,
    pub migrate: String,
    pub newer: String,
    pub content_ids: String,
    pub note: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Session {
    pub note: String,
    pub party: Party,
    pub ownership: Ownership,
    pub loot: String,
    pub xp: GroupXp,
    pub mentor: Mentor,
    pub host_leaves: HostLeaves,
    pub join: Join,
    pub pause: Pause,
    pub net: Net,
    pub save: Save,
    pub versions: Versions,
}

// ---------------------------------------------------------------------------
// The formulas
// ---------------------------------------------------------------------------

/// What decides whether a mob notices a player.
#[derive(Debug, Clone, Default)]
pub struct AggroInput {
    pub rank: Option<Rank>,
    pub mob_level: u32,
    pub player_level: u32,
    pub mob_tags: Vec<String>,
    pub dark: bool,
    /// Under the open sky, where a light is seen from farther off.
    pub open: bool,
    pub player_lit: bool,
    /// The player's skill at sneaking while they do it, 0 while they don't.
    pub sneaking: f32,
    pub stealth: f32,
    pub detection: f32,
    /// `ai.json` → `stealth.perks` keys that apply right now.
    pub perks: Vec<String>,
}

impl Rules {
    /// Copper per hour of killing at `level`.
    pub fn wage(&self, level: u32) -> f64 {
        self.economy.wage.at(level as f32).max(0.0) as f64
    }

    /// A named price (`economy.json` → `prices`) at `level`, in copper.
    pub fn price(&self, name: &str, level: u32) -> Result<u64, LoadError> {
        let p = self
            .economy
            .prices
            .get(name)
            .ok_or_else(|| LoadError(format!("economy.json: no price `{name}`")))?;
        let Some(h) = p.hours else {
            return Err(LoadError(format!(
                "economy.json: price `{name}` is not in hours"
            )));
        };
        let at = match &p.level {
            Some(PriceLevel::Fixed(l)) => *l,
            _ => level,
        };
        let fraction = p.full_price_level.map_or(1.0, |full| {
            f64::from(at.min(full.get())) / f64::from(full.get())
        });
        Ok((h as f64 * fraction * self.wage(at))
            .round()
            .max(if h > 0.0 { 1.0 } else { 0.0 }) as u64)
    }

    /// Vendor price modifier for a faction standing and race; `None` = no trade.
    pub fn price_mod(&self, standing: &str, race: &str) -> Result<Option<f32>, LoadError> {
        let pm = &self.economy.price_mods;
        let f = pm
            .faction
            .get(standing)
            .ok_or_else(|| LoadError(format!("economy.json: unknown standing `{standing}`")))?;
        Ok(f.map(|f| (f + pm.race.get(race).copied().unwrap_or(0.0)).clamp(pm.min, pm.max)))
    }

    /// Ashen XP Debt and new gravestones start at the same level. A capped
    /// debt balance does not protect an experienced character from burial.
    pub fn death_debt_applies(&self, level: u32) -> bool {
        level >= self.death.xp_debt.from_level
    }

    /// Ashen XP Debt after a death at `level` with `debt` already owed.
    pub fn debt_after_death(&self, level: u32, debt: f32) -> f32 {
        let d = &self.death.xp_debt;
        if !self.death_debt_applies(level) {
            return debt;
        }
        let next = self.progression.xp_to_next(level, self.delta_row(0).xp);
        (debt + d.per_death * next).min(d.cap * next)
    }

    /// Splits an XP gain into (XP earned, new debt).
    pub fn absorb_debt(&self, gain: f32, debt: f32) -> (f32, f32) {
        let pay = (gain * self.death.xp_debt.absorb).min(debt);
        (gain - pay, debt - pay)
    }

    /// Each member's share of a kill's XP in a party of `n`.
    pub fn group_xp_share(&self, n: u32) -> Result<f32, LoadError> {
        let t = self
            .session
            .xp
            .group_total
            .get(&n)
            .ok_or_else(|| LoadError(format!("session.json: xp.group_total has no {n}")))?;
        Ok(t / n as f32)
    }

    /// Metres at which a mob notices the player; 0 = it ignores the player.
    pub fn aggro_radius(&self, a: &AggroInput) -> f32 {
        let ai = &self.ai;
        let delta = a.mob_level as i32 - a.player_level as i32;
        let always = a
            .mob_tags
            .iter()
            .any(|t| ai.aggro.always_aggro_tags.contains(t));
        if ai.aggro.gray_ignores && self.delta_row(delta).xp == 0.0 && !always {
            return 0.0;
        }
        let rank = a.rank.unwrap_or(Rank::Standard);
        let mut r = ai.aggro.radius[&rank]
            * (1.0 + ai.aggro.per_level * delta as f32).clamp(ai.aggro.min_mult, ai.aggro.max_mult);
        // Darkness, a light and sneaking, as strongly as the data has them count.
        let felt = |mult: f32| 1.0 + (mult - 1.0) * ai.aggro.senses_strength;
        let darkvision = a.mob_tags.iter().any(|t| ai.light.darkvision_tags.contains(t));
        if a.dark && a.player_lit {
            r *= felt(if a.open { ai.light.lit_mult_open } else { ai.light.lit_mult });
        } else if a.dark && !darkvision {
            r *= felt(ai.light.dark_unlit_mult);
        }
        // A lit light gives the player away: no sneaking, and no stealth rating.
        let unlit = !(a.player_lit && ai.stealth.light_breaks);
        let sneaking = if unlit { a.sneaking.clamp(0.0, 1.0) } else { 0.0 };
        let edge = if unlit { (a.stealth - a.detection).max(0.0) } else { 0.0 };
        if sneaking > 0.0 || edge > 0.0 {
            let s = &ai.stealth;
            let sneak = 1.0 + (felt(s.sneak_mult) - 1.0) * sneaking;
            r *= (sneak * s.rating_scale / (s.rating_scale + edge)).max(s.min_mult);
        }
        for p in &a.perks {
            r *= ai.stealth.perks.get(p).copied().unwrap_or(1.0);
        }
        r
    }
}
