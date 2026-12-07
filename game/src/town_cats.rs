//! The towns' cats: AssetGenerator's house cat (`game/assets/creatures`),
//! set up by `data/cats.json`, let loose in every town as it is drawn.
//! Engine's `Cats` gives them their lives: they wander, sit and groom, loaf,
//! nap (more by day), stalk and pounce, climb barrels, well rims, benches
//! and fence posts (`settlement::perches`), trot over to a player who stands
//! still and rub round their legs, and dart off, up onto a perch when they
//! can, from a player who rushes at them.
//!
//! No stand-ins: without its model file the game does not start
//! ([`missing_files`] feeds the start-up check).

use engine::prelude::*;
use engine::settlement::perches::{cat_ground, cat_spots};
use engine::settlement::town::TownPlan;
use solvane_areas::continent::Continent;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// `data/cats.json`.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatsFile {
    #[serde(rename = "_about", default)]
    _about: String,
    /// The model, relative to the repository.
    pub file: String,
    /// Ground speeds of its walk, trot, run and stalk (m/s).
    pub walk_mps: f32,
    pub trot_mps: f32,
    pub run_mps: f32,
    pub stalk_mps: f32,
    /// Size range.
    pub scale: [f32; 2],
    /// Share of cats that come to a player who stands still.
    pub friendly: f32,
    /// One cat for this many buildings, at least `min`, at most `max` a town.
    pub houses_per_cat: usize,
    pub min: usize,
    pub max: usize,
}

/// `root` is the game crate's folder; data and assets lie beside it.
fn load_file(root: &Path) -> Result<CatsFile, String> {
    let path = root.join("../data/cats.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("data/cats.json: {e}"))
}

/// The model file the towns' cats need, if it is missing.
pub fn missing_files(root: &Path) -> Vec<PathBuf> {
    match load_file(root) {
        Ok(f) => Some(root.join("..").join(&f.file))
            .filter(|p| !p.is_file())
            .into_iter()
            .collect(),
        Err(_) => vec![root.join("../data/cats.json")],
    }
}

/// How many cats a town of `buildings` houses keeps.
pub fn cats_for(f: &CatsFile, buildings: usize) -> usize {
    (buildings / f.houses_per_cat.max(1)).clamp(f.min, f.max)
}

/// The towns' cats.
pub struct TownCats {
    file: CatsFile,
    model: Arc<AnimatedModel>,
    cats: Cats,
    kind: Option<CatKind>,
    land: Arc<Continent>,
    /// The towns planted (for the walkable test).
    plans: Vec<Arc<TownPlan>>,
    /// The player's last feet and how long they have stood still.
    last: Option<Vec3>,
    still_s: f32,
}

impl TownCats {
    /// Reads `data/cats.json` and the model.
    pub fn load(root: &Path, land: Arc<Continent>) -> EngineResult<TownCats> {
        let file = load_file(root).map_err(EngineError::InvalidValue)?;
        let path = root.join("..").join(&file.file);
        let dir = path.parent().unwrap_or(root).to_path_buf();
        let model = Arc::new(AnimatedModel::load_with(
            &path,
            &dir,
            &EngineLimits::default(),
        )?);
        Ok(TownCats {
            file,
            model,
            cats: Cats::new(),
            kind: None,
            land,
            plans: Vec::new(),
            last: None,
            still_s: 0.0,
        })
    }

    fn kind(&mut self) -> EngineResult<CatKind> {
        if let Some(k) = self.kind {
            return Ok(k);
        }
        let f = &self.file;
        let k = self.cats.add_kind(
            Cat::new("house cat", self.model.clone())
                .speeds(f.walk_mps, f.trot_mps, f.run_mps)
                .stalk_speed(f.stalk_mps)
                .scale(f.scale[0], f.scale[1])
                .friendly(f.friendly),
        )?;
        self.kind = Some(k);
        Ok(k)
    }

    /// Lets a town's cats loose (a town just drawn); returns how many.
    pub fn plant(&mut self, world: &mut World, plan: &TownPlan) -> EngineResult<usize> {
        let kind = self.kind()?;
        let land = self.land.clone();
        let height = |x: f64, z: f64| land.height(x as f32, z as f32) as f64;
        let ground = |x: f32, z: f32| land.height(x, z);
        let spots: Vec<CatSpot> = cat_spots(plan, &height)
            .into_iter()
            .filter(|s| dry(&land, s.at.x, s.at.z))
            .collect();
        let [cx, cz] = plan.centre;
        let home = CatHome::new(Vec2::new(cx as f32, cz as f32), plan.radius as f32).spots(spots);
        let n = cats_for(&self.file, plan.buildings.len());
        let free = |x: f32, z: f32| cat_ground(plan, x as f64, z as f64) && dry(&land, x, z);
        self.cats
            .add_town(world, kind, home, n, plan.seed, &ground, &free)?;
        self.plans.push(Arc::new(plan.clone()));
        Ok(n)
    }

    /// Moves the cats on by `dt`: `feet` is the player's, `daylight` 0..1.
    pub fn tick(
        &mut self,
        world: &mut World,
        dt: f32,
        feet: Vec3,
        daylight: f32,
    ) -> EngineResult<()> {
        let velocity = match self.last {
            Some(l) if dt > 0.0 => (feet - l) / dt,
            _ => Vec3::ZERO,
        };
        self.last = Some(feet);
        // A doorway or a respawn moves the feet far in one frame: not a rush.
        let velocity = if velocity.length() > 15.0 {
            Vec3::ZERO
        } else {
            velocity
        };
        if velocity.length() < 0.2 {
            self.still_s += dt;
        } else {
            self.still_s = 0.0;
        }
        let land = self.land.clone();
        let plans = &self.plans;
        let ground = |x: f32, z: f32| land.height(x, z);
        let free = |x: f32, z: f32| {
            dry(&land, x, z)
                && plans
                    .iter()
                    .filter(|p| {
                        (p.centre[0] - x as f64).hypot(p.centre[1] - z as f64) < p.radius + 30.0
                    })
                    .all(|p| cat_ground(p, x as f64, z as f64))
        };
        let me = CatPerson {
            at: feet,
            velocity,
            still_s: self.still_s,
        };
        let scene = CatScene {
            ground: &ground,
            free: &free,
            people: &[me],
            daylight,
        };
        self.cats.tick(world, dt, &scene)
    }

    /// The cats (to report and to shoot).
    pub fn cats(&self) -> &Cats {
        &self.cats
    }
}

/// Not under water.
fn dry(land: &Continent, x: f32, z: f32) -> bool {
    land.water_level(x, z)
        .is_none_or(|w| w < land.height(x, z) + 0.02)
}

/// Daylight 0..1 from the hour of the day: dark before 5 and after 21.
pub fn daylight(hour: f32) -> f32 {
    ((hour - 5.0) / 2.0).clamp(0.0, 1.0) * ((21.0 - hour) / 2.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cat_set_up_reads_and_its_model_is_in_the_assets() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let f = load_file(root).expect("data/cats.json reads");
        assert_eq!(missing_files(root), Vec::<PathBuf>::new());
        assert_eq!(cats_for(&f, 0), f.min);
        assert_eq!(cats_for(&f, 10_000), f.max);
        assert_eq!(daylight(12.0), 1.0);
        assert_eq!(daylight(2.0), 0.0);
    }
}
