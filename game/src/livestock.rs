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
use std::sync::{Arc, Mutex};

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
    engine::rng::unit_of_u64(engine::rng::mix64(
        seed ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15),
    ))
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
    let file: AnimalsFile = solvane_base::files::read_json(&path)?;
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

/// The animals ready to be put down: models read and far models made, on
/// whatever thread asks first (a town's build thread), so planting in a
/// frame of play only adds what is here. Shared by all towns.
pub struct Shelf {
    specs: BTreeMap<String, StockSpec>,
    dir: PathBuf,
    /// By a stock's key and coat (0 = the stock's own model).
    animals: Mutex<HashMap<(String, usize), Animal>>,
    /// Each model file read, with its far model (coats of two stocks may
    /// share a file).
    models: Mutex<HashMap<String, (Arc<AnimatedModel>, Option<FarModel>)>>,
}

impl Shelf {
    /// A model file, read on first use (with its far model once made).
    fn model(&self, file: &str) -> EngineResult<(Arc<AnimatedModel>, Option<FarModel>)> {
        if let Some(m) = self.models.lock().expect("shelf").get(file) {
            return Ok(m.clone());
        }
        let path = self.dir.join(file);
        let mut model = crate::character::load_model(&path, &self.dir)?;
        // Every stock that wears this file, so its clips are smooth for all.
        let worn = || {
            (self.specs.values())
                .filter(|s| s.files().any(|f| f == file))
                .map(|s| &s.spec)
        };
        model.smooth_clips(
            worn().flat_map(|s| s.round_clips()),
            worn().flat_map(|s| s.once_clips()),
        )?;
        let model = Arc::new(model);
        let mut models = self.models.lock().expect("shelf");
        Ok(models
            .entry(file.to_string())
            .or_insert((model, None))
            .clone())
    }

    /// The animal of a stock in a coat, read and prepared now if it is not
    /// yet (a model file a coat shares is read once).
    fn animal(&self, stock: &str, coat: usize) -> EngineResult<Animal> {
        let key = (stock.to_string(), coat);
        if let Some(a) = self.animals.lock().expect("shelf").get(&key) {
            return Ok(a.clone());
        }
        let s = self.spec(stock)?;
        let mut spec = s.spec.clone();
        if coat > 0 {
            spec.file = s.coats[coat - 1].file.clone();
        }
        let name = if coat == 0 {
            stock.to_string()
        } else {
            format!("{stock}#{coat}")
        };
        let (model, far) = self.model(&spec.file)?;
        let mut animal = spec.animal(&name, model);
        match far {
            Some(f) => animal.far = Some(f),
            None => {
                animal = animal.prepare_far();
                let mut models = self.models.lock().expect("shelf");
                if let Some(m) = models.get_mut(&spec.file) {
                    m.1 = animal.far.clone();
                }
            }
        }
        let mut shelf = self.animals.lock().expect("shelf");
        Ok(shelf.entry(key).or_insert(animal).clone())
    }

    /// An animal of a stock by its key, for a drawn number 0..1: which coat it
    /// wears, and the animal ready to be put down. Call it off the main thread.
    pub fn dressed(&self, stock: &str, u: f32) -> EngineResult<(usize, Animal)> {
        let coat = self.spec(stock)?.coat_for(u);
        Ok((coat, self.animal(stock, coat)?))
    }

    fn spec(&self, stock: &str) -> EngineResult<&StockSpec> {
        let none = || EngineError::InvalidValue(format!("data/animals.json has no stock `{stock}`"));
        self.specs.get(stock).ok_or_else(none)
    }

    /// Which herds a town gets, with every animal they need made ready:
    /// read and simplified here, so call it off the main thread.
    pub fn prepare(&self, plan: &TownPlan) -> EngineResult<Planting> {
        let mut herds = Vec::new();
        for p in plan_livestock(plan) {
            let pen: Vec<Vec2> = (p.pen.chunks(2))
                .map(|c| Vec2::new(c[0] as f32, c[1] as f32))
                .collect();
            let mut animals = Vec::new();
            for (j, &(stock, count)) in p.stock.iter().enumerate() {
                let spec = &self.specs[stock.key()];
                let mut per_coat = vec![0usize; spec.coats.len() + 1];
                for i in 0..count {
                    per_coat
                        [spec.coat_for(draw(u64::from(p.seed) ^ ((j as u64) << 32), i as u64))] +=
                        1;
                }
                for (coat, c) in per_coat.into_iter().enumerate().filter(|(_, c)| *c > 0) {
                    self.animal(stock.key(), coat)?;
                    animals.push((stock, coat, c));
                }
            }
            let draws = (p.draws.iter())
                .map(|d| Vec2::new(d[0] as f32, d[1] as f32))
                .collect();
            herds.push(PlantHerd {
                pen,
                seed: p.seed,
                animals,
                draws,
            });
        }
        Ok(Planting { herds, next: 0 })
    }
}

/// One herd to put down.
struct PlantHerd {
    pen: Vec<Vec2>,
    seed: u32,
    /// Stock, coat and how many.
    animals: Vec<(Stock, usize, usize)>,
    draws: Vec<Vec2>,
}

/// A town's herds, ready ([`Shelf::prepare`]) and put down a few a frame
/// ([`Livestock::plant_some`]).
pub struct Planting {
    herds: Vec<PlantHerd>,
    next: usize,
}

impl Planting {
    /// How many animals in all.
    pub fn animals(&self) -> usize {
        (self.herds.iter())
            .flat_map(|h| h.animals.iter().map(|a| a.2))
            .sum()
    }
}

/// The towns' animals.
pub struct Livestock {
    shelf: Arc<Shelf>,
    herds: Herds,
    /// By stock and coat (0 = the stock's own model).
    kinds: HashMap<(Stock, usize), AnimalKind>,
}

impl Livestock {
    /// Reads `data/animals.json` (models load when a town first needs them,
    /// on the thread that prepares it: [`Shelf::prepare`]).
    pub fn load(root: &Path) -> EngineResult<Livestock> {
        let specs = load_specs(root).map_err(EngineError::InvalidValue)?;
        Ok(Livestock {
            shelf: Arc::new(Shelf {
                specs,
                dir: models_dir(root),
                animals: Mutex::new(HashMap::new()),
                models: Mutex::new(HashMap::new()),
            }),
            herds: Herds::new(),
            kinds: HashMap::new(),
        })
    }

    /// The animals' shelf, to prepare a town's herds on another thread.
    pub fn shelf(&self) -> Arc<Shelf> {
        self.shelf.clone()
    }

    fn kind(&mut self, stock: Stock, coat: usize) -> EngineResult<AnimalKind> {
        if let Some(k) = self.kinds.get(&(stock, coat)) {
            return Ok(*k);
        }
        let kind = self.herds.add_animal(self.shelf.animal(stock.key(), coat)?)?;
        self.kinds.insert((stock, coat), kind);
        Ok(kind)
    }

    /// Puts down a town's herds in one go (behind the loading screen: it
    /// reads the models it lacks); returns how many animals.
    pub fn plant(
        &mut self,
        world: &mut World,
        plan: &TownPlan,
        ground: &dyn Fn(f32, f32) -> f32,
        herds: &mut Vec<HerdId>,
    ) -> EngineResult<usize> {
        let mut planting = self.shelf.prepare(plan)?;
        while !self.plant_some(world, &mut planting, ground, usize::MAX, herds)? {}
        Ok(planting.animals())
    }

    /// Puts down up to `herds` more of a prepared town's herds; true when
    /// all are down. Cheap: everything was read and made in
    /// [`Shelf::prepare`]. The herds' ids go into `ids` (to take them out
    /// again: [`Livestock::remove`]).
    pub fn plant_some(
        &mut self,
        world: &mut World,
        planting: &mut Planting,
        ground: &dyn Fn(f32, f32) -> f32,
        herds: usize,
        ids: &mut Vec<HerdId>,
    ) -> EngineResult<bool> {
        let end = planting
            .next
            .saturating_add(herds)
            .min(planting.herds.len());
        for k in planting.next..end {
            let p = &planting.herds[k];
            let mut herd = Herd::new(p.pen.clone()).seed(p.seed);
            for &(stock, coat, c) in &p.animals {
                herd = herd.animals(self.kind(stock, coat)?, c);
            }
            for d in &p.draws {
                herd = herd.draw_to(*d);
            }
            ids.push(self.herds.add_herd(world, herd, ground)?);
        }
        planting.next = end;
        Ok(end == planting.herds.len())
    }

    /// Takes herds out of the world (a town left behind).
    pub fn remove(&mut self, world: &mut World, herds: impl IntoIterator<Item = HerdId>) {
        for h in herds {
            self.herds.remove_herd(world, h);
        }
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
        self.kinds
            .iter()
            .find(|(_, k)| **k == kind)
            .map(|((s, _), _)| *s)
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
        let root = solvane_base::repo::game();
        let specs = load_specs(root).expect("data/animals.json reads");
        // Those of no town are the wild ones of the great migration.
        let wild = specs.keys().filter(|k| Stock::ALL.iter().all(|s| s.key() != *k));
        let herd = &solvane_rules::test_rules().events.herd.animals;
        for k in wild {
            assert!(herd.iter().any(|d| d.stock == *k), "nothing uses the stock {k}");
        }
        assert!(herd.iter().all(|d| specs.contains_key(&d.stock)));
        assert_eq!(missing_files(root), Vec::<PathBuf>::new());
    }

    #[test]
    fn coats_are_worn_by_their_share_of_a_herd() {
        let root = solvane_base::repo::game();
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
