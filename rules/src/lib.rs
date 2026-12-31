//! Solvane's game rules: data types, the strict data loader, character
//! sheets and the combat simulation (duels and skirmishes). No Engine dependency, so the
//! simulator stays fast and the game can use the same code.

pub mod augments;
pub mod bars;
pub mod bestiary;
pub mod chart;
pub mod crafting;
pub mod crew;
pub mod data;
pub mod death;
pub mod duel;
pub mod endgame;
pub mod fight;
pub mod gear;
pub mod happenings;
pub mod inventory;
pub mod items;
pub mod load;
pub mod loot;
pub mod mob_trades;
pub mod pace;
pub mod passage;
pub mod perception;
pub mod prey;
pub mod progress;
pub mod quests;
pub mod rng;
pub mod save;
pub mod services;
pub mod sheet;
pub mod skirmish;
pub mod sky_sense;
pub mod sluice;
pub mod society;
pub mod trade;
pub mod utility_spells;
pub mod veterans;
pub mod world;
pub mod world_rules;

pub use duel::{duel, duel_wearing, DuelResult, DuelSpec, Hero};
pub use fight::{
    Cause, Fight, FightEvent, Metrics, MissKind, MoveKind, Pos, Refused, Side, Space, Unit, UnitId,
    Used,
};
pub use inventory::{Inventory, ItemOp, Loc, Refusal as ItemRefusal};
#[cfg(not(feature = "portable"))]
pub use load::test_rules;
pub use load::{LoadError, Rules};
pub use loot::{Drop, DropContext, Item, ItemSpec, LootSource};
pub use progress::{Gain, Progress, XpRate};
pub use sheet::{GearSpec, GearSum, Sheet};
pub use skirmish::{skirmish, Foe, FoeKind, Outcome, Simulation, Skirmish, SkirmishResult};
