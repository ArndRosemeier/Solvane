//! The farm animals in the towns: which live where comes from Engine's
//! `settlement::livestock::plan_livestock` (paddocks, farm yards, hen houses,
//! the outfield's pastures), how each stock is animated from
//! `data/animals.json`, the models from `assets/wildmesh3d` (WildMesh3D,
//! converted by `tools/animals`). Engine's `Herds` walks them.
//!
//! No stand-ins: every stock the planner can ask for needs its entry in
//! `data/animals.json` and its model file, or the game does not start
//! ([`missing_files`] feeds the start-up check).

use engine::prelude::*;
use engine::settlement::livestock::{plan_livestock, Stock};
use engine::settlement::town::TownPlan;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// `data/animals.json`.
#[derive(serde::Deserialize)]
struct AnimalsFile {
    stock: BTreeMap<String, AnimalSpec>,
}

fn data_path(root: &Path) -> PathBuf {
    root.join("../data/animals.json")
}

fn models_dir(root: &Path) -> PathBuf {
    root.join("../assets/wildmesh3d")
}

/// Every stock's set-up, read from `data/animals.json`; an error names any
/// stock without one.
fn load_specs(root: &Path) -> Result<BTreeMap<String, AnimalSpec>, String> {
    let path = data_path(root);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let file: AnimalsFile =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let missing: Vec<&str> = (Stock::ALL.iter())
        .map(|s| s.key())
        .filter(|k| !file.stock.contains_key(*k))
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "{} has no set-up for the stock {missing:?}",
            path.display()
        ));
    }
    Ok(file.stock)
}

/// The animal model files the game needs that are not there (and the data
/// file itself when it cannot be read).
pub fn missing_files(root: &Path) -> Vec<PathBuf> {
    let Ok(specs) = load_specs(root) else {
        return vec![data_path(root)];
    };
    let dir = models_dir(root);
    let mut files: Vec<PathBuf> = specs.values().map(|s| dir.join(&s.file)).collect();
    files.sort();
    files.dedup();
    files.retain(|f| !f.is_file());
    files
}

/// The towns' animals.
pub struct Livestock {
    specs: BTreeMap<String, AnimalSpec>,
    dir: PathBuf,
    herds: Herds,
    kinds: HashMap<Stock, AnimalKind>,
    models: HashMap<String, Arc<AnimatedModel>>,
}

impl Livestock {
    /// Reads `data/animals.json` (models load when a town first needs them).
    pub fn load(root: &Path) -> EngineResult<Livestock> {
        let specs = load_specs(root).map_err(EngineError::InvalidValue)?;
        Ok(Livestock {
            specs,
            dir: models_dir(root),
            herds: Herds::new(),
            kinds: HashMap::new(),
            models: HashMap::new(),
        })
    }

    fn kind(&mut self, stock: Stock) -> EngineResult<AnimalKind> {
        if let Some(k) = self.kinds.get(&stock) {
            return Ok(*k);
        }
        let spec = self.specs.get(stock.key()).ok_or_else(|| {
            EngineError::InvalidValue(format!("data/animals.json has no stock {:?}", stock.key()))
        })?;
        let model = match self.models.get(&spec.file) {
            Some(m) => m.clone(),
            None => {
                let path = self.dir.join(&spec.file);
                let m = AnimatedModel::load_with(&path, &self.dir, &EngineLimits::default())?;
                let m = Arc::new(m);
                self.models.insert(spec.file.clone(), m.clone());
                m
            }
        };
        let kind = self.herds.add_animal(spec.animal(stock.key(), model))?;
        self.kinds.insert(stock, kind);
        Ok(kind)
    }

    /// Puts down the herds of a town just drawn; returns how many animals.
    pub fn plant(
        &mut self,
        world: &mut World,
        plan: &TownPlan,
        ground: &dyn Fn(f32, f32) -> f32,
    ) -> EngineResult<usize> {
        let mut n = 0;
        for p in plan_livestock(plan) {
            let pen: Vec<Vec2> = (p.pen.chunks(2))
                .map(|c| Vec2::new(c[0] as f32, c[1] as f32))
                .collect();
            let mut herd = Herd::new(pen).seed(p.seed);
            for &(stock, count) in &p.stock {
                herd = herd.animals(self.kind(stock)?, count);
                n += count;
            }
            for d in &p.draws {
                herd = herd.draw_to(Vec2::new(d[0] as f32, d[1] as f32));
            }
            self.herds.add_herd(world, herd, ground)?;
        }
        Ok(n)
    }

    /// Walks every animal on by `dt`.
    pub fn tick(
        &mut self,
        world: &mut World,
        dt: f32,
        ground: &dyn Fn(f32, f32) -> f32,
    ) -> EngineResult<()> {
        self.herds.tick(world, dt, ground)
    }

    /// The herds (to read where the animals are).
    pub fn herds(&self) -> &Herds {
        &self.herds
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stock_has_a_set_up_and_its_model_is_in_the_assets() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let specs = load_specs(root).expect("data/animals.json reads");
        assert_eq!(specs.len(), Stock::ALL.len());
        assert_eq!(missing_files(root), Vec::<PathBuf>::new());
    }
}
