//! What the creatures of the film hold: as their models come, or
//! (`BESTIARY_ARMS=<level>`) the weapon a mob of that level carries.
use super::{bad, num, GAME};
use engine::prelude::*;
use solvane_game::bodies::CreatureModels;
use solvane_game::clips::ClipBook;
use solvane_game::humanoids::{HumanoidSpec, Humanoids};
use solvane_game::items_look::ItemLooks;
use solvane_game::mob_arms::{Coming, MobArms};
use solvane_rules::data::Rank;
use solvane_rules::{LootSource, Rules};
use std::path::PathBuf;
use std::sync::Arc;

pub struct Armoury {
    level: u32,
    rules: &'static Rules,
    arms: MobArms,
    nobody: Humanoids,
}

impl Armoury {
    pub fn open() -> EngineResult<Self> {
        let (root, data) = (PathBuf::from(GAME), PathBuf::from(GAME).join("../data"));
        let rules: &'static Rules = Box::leak(Box::new(Rules::load(&data).map_err(bad)?));
        let items = ItemLooks::load(data.join("looks/items.json")).map_err(bad)?;
        let spec = HumanoidSpec::load(&data).map_err(bad)?;
        let book = ClipBook::load(data.join("looks/clips.json")).map_err(bad)?;
        Ok(Armoury {
            level: num("BESTIARY_ARMS", 0.0) as u32,
            rules,
            arms: MobArms::new(&root, items.clone()),
            nobody: Humanoids::new(&root, spec, book, items, rules),
        })
    }

    /// The `i`th creature's body, how it moves, and the weapon on its way.
    pub fn body(
        &self,
        models: &CreatureModels,
        creature: &str,
        model: &str,
        i: usize,
    ) -> EngineResult<(Arc<AnimatedModel>, AnimGraph, Option<Coming>)> {
        let may = self.level > 0 && !self.rules.arms_of(creature).is_empty();
        let from = LootSource::Carried {
            creature,
            level: self.level,
            rank: Rank::Standard,
        };
        let item = match may {
            true => self
                .rules
                .loot(&from, 7 + i as u64)
                .map_err(bad)?
                .items
                .into_iter()
                .next(),
            false => None,
        };
        if may {
            println!(
                "{creature}: {}",
                item.as_ref().map_or("bare hands", |i| &i.name)
            );
        }
        let b = self
            .arms
            .bearing(self.rules, may, item, model, models, &self.nobody)?;
        Ok((b.model, models.graph_with(model, b.bare), b.coming))
    }

    /// (A film waits for the weapon: `Shelf::settled` reads it at once there.)
    pub fn hang(
        &mut self,
        world: &mut World,
        body: EntityId,
        mut weapon: Option<Coming>,
    ) -> EngineResult<()> {
        self.arms.hang(world, body, &mut weapon, &mut vec![])
    }
}
