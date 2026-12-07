//! The farm animals in the towns: which live where comes from Engine's
//! `settlement::livestock::plan_livestock` (paddocks, farm yards, hen houses,
//! the outfield's pastures), how each stock is animated from
//! `data/animals.json`, the models from `assets/wildmesh3d` (WildMesh3D,
//! converted by `tools/animals`, coats by `tools/animals/coats.py`) and
//! `game/assets/creatures` (AssetGenerator's farm sheep and pigs). A stock's
//! `coats` dress a share of each herd in another model of the same animal.
//! Engine's `Herds` walks them.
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
    stock: BTreeMap<String, serde_json::Value>,
}

/// Another coat of a stock: its model and the share of a herd that wears it.
#[derive(Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Coat {
    file: String,
    share: f32,
}

/// One stock's set-up: the animal (Engine's spec) and its other coats.
#[derive(Clone)]
struct StockSpec {
    spec: AnimalSpec,
    coats: Vec<Coat>,
}

impl StockSpec {
    fn read(key: &str, mut raw: serde_json::Value) -> Result<StockSpec, String> {
        let coats = match raw.as_object_mut().and_then(|o| o.remove("coats")) {
            Some(c) => serde_json::from_value::<Vec<Coat>>(c)
                .map_err(|e| format!("stock {key}: coats: {e}"))?,
            None => Vec::new(),
        };
        let total: f32 = coats.iter().map(|c| c.share).sum();
        if coats.iter().any(|c| c.share.is_nan() || c.share <= 0.0) || total >= 1.0 {
            return Err(format!(
                "stock {key}: coat shares must be above 0 and add up to less than 1"
            ));
        }
        let spec = serde_json::from_value(raw).map_err(|e| format!("stock {key}: {e}"))?;
        Ok(StockSpec { spec, coats })
    }

    /// Every model file: the stock's own first, then its coats'.
    fn files(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.spec.file).chain(self.coats.iter().map(|c| &c.file))
    }

    /// Which coat (0 = the stock's own model) the animal drawn `u` (0..1) wears.
    fn coat_for(&self, u: f32) -> usize {
        let mut at = 0.0;
        for (i, c) in self.coats.iter().enumerate() {
            at += c.share;
            if u < at {
                return i + 1;
            }
        }
        0
    }
}

/// A number 0..1 from a herd's seed and an animal's place in it.
fn draw(seed: u64, i: u64) -> f32 {
    let mut z = seed ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

fn data_path(root: &Path) -> PathBuf {
    root.join("../data/animals.json")
}

/// The folder the model paths in `data/animals.json` start from (the repository).
fn models_dir(root: &Path) -> PathBuf {
    root.join("..")
}

/// Every stock's set-up, read from `data/animals.json`; an error names any
/// stock without one.
fn load_specs(root: &Path) -> Result<BTreeMap<String, StockSpec>, String> {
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
    (file.stock.into_iter())
        .map(|(k, v)| StockSpec::read(&k, v).map(|s| (k, s)))
        .collect::<Result<_, _>>()
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// The animal model files the game needs that are not there (and the data
/// file itself when it cannot be read).
pub fn missing_files(root: &Path) -> Vec<PathBuf> {
    let Ok(specs) = load_specs(root) else {
        return vec![data_path(root)];
    };
    let dir = models_dir(root);
    let mut files: Vec<PathBuf> = (specs.values().flat_map(|s| s.files()))
        .map(|f| dir.join(f))
        .collect();
    files.sort();
    files.dedup();
    files.retain(|f| !f.is_file());
    files
}

/// The towns' animals.
pub struct Livestock {
    specs: BTreeMap<String, StockSpec>,
    dir: PathBuf,
    herds: Herds,
    /// By stock and coat (0 = the stock's own model).
    kinds: HashMap<(Stock, usize), AnimalKind>,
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

    fn kind(&mut self, stock: Stock, coat: usize) -> EngineResult<AnimalKind> {
        if let Some(k) = self.kinds.get(&(stock, coat)) {
            return Ok(*k);
        }
        let s = self.specs.get(stock.key()).ok_or_else(|| {
            EngineError::InvalidValue(format!("data/animals.json has no stock {:?}", stock.key()))
        })?;
        let mut spec = s.spec.clone();
        if coat > 0 {
            spec.file = s.coats[coat - 1].file.clone();
        }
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
        let name = if coat == 0 {
            stock.key().to_string()
        } else {
            format!("{}#{coat}", stock.key())
        };
        let kind = self.herds.add_animal(spec.animal(&name, model))?;
        self.kinds.insert((stock, coat), kind);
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
            for (j, &(stock, count)) in p.stock.iter().enumerate() {
                let spec = &self.specs[stock.key()];
                let mut per_coat = vec![0usize; spec.coats.len() + 1];
                for i in 0..count {
                    per_coat
                        [spec.coat_for(draw(u64::from(p.seed) ^ ((j as u64) << 32), i as u64))] +=
                        1;
                }
                for (coat, c) in per_coat.into_iter().enumerate().filter(|(_, c)| *c > 0) {
                    herd = herd.animals(self.kind(stock, coat)?, c);
                }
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

    /// Which stock an animal kind is (any coat).
    pub fn stock_of(&self, kind: AnimalKind) -> Option<Stock> {
        self.kinds.iter().find(|(_, k)| **k == kind).map(|((s, _), _)| *s)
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

    #[test]
    fn coats_are_worn_by_their_share_of_a_herd() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let specs = load_specs(root).expect("data/animals.json reads");
        let cattle = &specs["cattle"];
        let mut worn = vec![0usize; cattle.coats.len() + 1];
        for i in 0..2000 {
            worn[cattle.coat_for(draw(7, i))] += 1;
        }
        for (c, coat) in cattle.coats.iter().enumerate() {
            let share = worn[c + 1] as f32 / 2000.0;
            assert!(
                (share - coat.share).abs() < 0.04,
                "coat {} worn by {share}",
                coat.file
            );
        }
    }
}
