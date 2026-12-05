//! Solvane's game rules: data types, the strict data loader, character
//! sheets and the 1-on-1 combat simulation. No Engine dependency, so the
//! simulator stays fast and the game can use the same code.

pub mod data;
pub mod duel;
pub mod fight;
pub mod load;
pub mod rng;
pub mod sheet;

pub use duel::{duel, DuelResult, DuelSpec};
pub use fight::{Fight, Metrics, Refused, Side, Unit, UnitId, Used};
pub use load::{LoadError, Rules};
pub use sheet::{GearSpec, Sheet};
