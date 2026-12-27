//! The towns' cats: AssetGenerator's house cat in its coats (tabby, grey,
//! ginger, black; `game/assets/creatures`), set up by `data/cats.json`, let
//! loose in every town as it is drawn, each cat's coat drawn by its share.
//! Engine's `Cats` gives them their lives: they wander, sit and groom, loaf,
//! nap (more by day), stalk and pounce, climb barrels, well rims, benches
//! and fence posts (`settlement::perches`), trot over to a player who stands
//! still and rub round their legs, and dart off, up onto a perch when they
//! can, from a player who rushes at them.
//!
//! Cats keep to the houses: some start the day up on a barrel, a bench or a
//! post, the others close by (Engine's `Cats`).
//!
//! No stand-ins: without its model files the game does not start
//! ([`missing_files`] feeds the start-up check).

use engine::prelude::*;
use engine::settlement::perches::{cat_ground, cat_spots};
use engine::settlement::town::TownPlan;
use solvane_areas::continent::Continent;
use solvane_areas::height_memo::Remembered;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// `data/cats.json`.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatsFile {
    #[serde(rename = "_about", default)]
    _about: String,
    /// The coats: one model each (the same cat, recoloured) and its share.
    pub coats: Vec<Coat>,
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

/// One coat of the house cat.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coat {
    pub name: String,
    /// The model, relative to the repository.
    pub file: String,
    /// How common it is against the other coats (any positive number).
    pub share: f32,
}

/// `root` is the game crate's folder; data and assets lie beside it.
fn load_file(root: &Path) -> Result<CatsFile, String> {
    let path = root.join("../data/cats.json");
    let f: CatsFile = solvane_base::files::read_json(&path)?;
    if f.coats.is_empty()
        || f.coats
            .iter()
            .any(|c| !(c.share.is_finite() && c.share > 0.0))
    {
        return Err(
            "data/cats.json: coats needs at least one coat, each with a share above 0".into(),
        );
    }
    Ok(f)
}

/// The model files the towns' cats need that are missing.
pub fn missing_files(root: &Path) -> Vec<PathBuf> {
    match load_file(root) {
        Ok(f) => f
            .coats
            .iter()
            .map(|c| root.join("..").join(&c.file))
            .filter(|p| !p.is_file())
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
    /// One model per coat, in the file's order.
    models: Vec<Arc<AnimatedModel>>,
    cats: Cats,
    /// The coats as kinds with their shares, once the first town is planted.
    kinds: Vec<(CatKind, f32)>,
    land: Arc<Continent>,
    /// The ground as drawn, which the cats stand and walk on.
    ground: Remembered,
    /// The towns planted (for the walkable test).
    plans: Vec<(CatTownId, Arc<TownPlan>)>,
    /// The player's last feet and how long they have stood still.
    last: Option<Vec3>,
    still_s: f32,
}

impl TownCats {
    /// Reads `data/cats.json` and the coats' models.
    pub fn load(root: &Path, land: Arc<Continent>) -> EngineResult<TownCats> {
        let file = load_file(root).map_err(EngineError::InvalidValue)?;
        let mut models = Vec::new();
        for coat in &file.coats {
            let path = root.join("..").join(&coat.file);
            let dir = path.parent().unwrap_or(root).to_path_buf();
            let mut model = crate::character::load_model(&path, &dir)?;
            let clips = CatClips::default();
            model.smooth_clips(clips.round_clips(), clips.once_clips())?;
            models.push(Arc::new(model));
        }
        Ok(TownCats {
            file,
            models,
            cats: Cats::new(),
            kinds: Vec::new(),
            ground: Remembered::new(land.clone()),
            land,
            plans: Vec::new(),
            last: None,
            still_s: 0.0,
        })
    }

    fn kinds(&mut self) -> EngineResult<Vec<(CatKind, f32)>> {
        if self.kinds.is_empty() {
            let f = &self.file;
            for (coat, model) in f.coats.iter().zip(&self.models) {
                let k = self.cats.add_kind(
                    Cat::new(format!("{} cat", coat.name), model.clone())
                        .speeds(f.walk_mps, f.trot_mps, f.run_mps)
                        .stalk_speed(f.stalk_mps)
                        .scale(f.scale[0], f.scale[1])
                        .friendly(f.friendly),
                )?;
                self.kinds.push((k, coat.share));
            }
        }
        Ok(self.kinds.clone())
    }

    /// Makes the crowd of one more coat (about 10 ms): while loading.
    /// Whether all of them are there.
    pub fn prepare_one(&mut self, world: &mut World) -> EngineResult<bool> {
        self.kinds()?;
        self.cats.prepare_one(world)
    }

    /// Lets a town's cats loose (a town just drawn) among `spots` (the
    /// town's own, from [`spots`]); returns how many: fewer than its houses
    /// call for where the town has no dry open ground for them (Engine
    /// leaves those out; it is not an error).
    pub fn plant(
        &mut self,
        world: &mut World,
        plan: &TownPlan,
        spots: &[CatSpot],
    ) -> EngineResult<(CatTownId, usize)> {
        let kinds = self.kinds()?;
        let land = self.land.clone();
        let stands = &self.ground;
        let ground = |x: f32, z: f32| stands.drawn_height(x, z);
        let spots = spots.to_vec();
        let [cx, cz] = plan.centre;
        let home = CatHome::new(Vec2::new(cx as f32, cz as f32), plan.radius as f32).spots(spots);
        let n = cats_for(&self.file, plan.buildings.len());
        let free = |x: f32, z: f32| cat_ground(plan, x as f64, z as f64) && dry(&land, x, z);
        let town = self
            .cats
            .add_town_of(world, &kinds, home, n, plan.seed, &ground, &free)?;
        self.plans.push((town, Arc::new(plan.clone())));
        Ok((town, self.cats.count(town)))
    }

    /// Takes a town's cats out of the world (a town left behind).
    pub fn remove(&mut self, world: &mut World, town: CatTownId) {
        self.cats.remove_town(world, town);
        self.plans.retain(|(t, _)| *t != town);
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
        let stands = &self.ground;
        let ground = |x: f32, z: f32| stands.drawn_height(x, z);
        let free = |x: f32, z: f32| {
            dry(&land, x, z)
                && plans
                    .iter()
                    .map(|(_, p)| p)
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

    /// A cat's coat by name ("tabby", "ginger").
    pub fn coat(&self, cat: &CatView) -> &str {
        self.kinds
            .iter()
            .position(|k| k.0 == cat.kind)
            .map_or("?", |i| self.file.coats[i].name.as_str())
    }
}

/// The dry raised places of a planned town its cats climb: barrel lids, well
/// rims, benches, fence posts. Slow in a big town (Valenport's 1600 take
/// 130 ms): made with the town's plan, off the main thread.
pub fn spots(plan: &TownPlan, land: &Continent) -> Vec<CatSpot> {
    let height = |x: f64, z: f64| land.height(x as f32, z as f32) as f64;
    cat_spots(plan, &height)
        .into_iter()
        .filter(|s| dry(land, s.at.x, s.at.z))
        .collect()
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
    fn the_cat_set_up_reads_and_its_models_are_in_the_assets() {
        let root = solvane_base::repo::game();
        let f = load_file(root).expect("data/cats.json reads");
        assert_eq!(missing_files(root), Vec::<PathBuf>::new());
        assert!(f.coats.len() >= 3, "a town's cats differ");
        let mut names: Vec<&str> = f.coats.iter().map(|c| c.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), f.coats.len(), "coat names are told apart");
        assert_eq!(cats_for(&f, 0), f.min);
        assert_eq!(cats_for(&f, 10_000), f.max);
        assert_eq!(daylight(12.0), 1.0);
        assert_eq!(daylight(2.0), 0.0);
    }

    /// The game stopped at the second town a walk from Oakhaven reached
    /// ("no free ground for a cat", Engine 0.177): every town of the map
    /// must take its cats, however little open ground it has.
    #[test]
    #[ignore = "slow"]
    fn every_town_on_the_map_takes_its_cats() {
        let root = solvane_base::repo::game();
        let map = solvane_areas::world::WorldMap::load(&root.join("../data"), "veridia")
            .expect("the Veridia map loads");
        let land = Arc::new(Continent::new(map, None, 16.0));
        let towns = crate::towns::MapTowns::new(land.clone());
        let mut cats = TownCats::load(root, land.clone()).expect("the cats load");
        let mut world = World::new();
        while !cats.prepare_one(&mut world).expect("the coats' crowds") {}
        let (mut planted, mut total) = (0, 0);
        let ids: Vec<String> = land.map.places.iter().map(|p| p.id.clone()).collect();
        for id in ids {
            let Some(town) = towns.plan_of(&id) else {
                continue;
            };
            let want = cats_for(&cats.file, town.plan.buildings.len());
            let t0 = std::time::Instant::now();
            let (_, got) = cats
                .plant(&mut world, &town.plan, &town.cat_spots)
                .unwrap_or_else(|e| panic!("{id}: {e}"));
            // On the main thread, in one frame: it must stay small.
            let ms = t0.elapsed().as_secs_f32() * 1000.0;
            assert!(ms < 5.0, "{id}: letting the cats loose took {ms:.1} ms");
            assert!(got <= want, "{id}: {got} cats for {want}");
            assert!(got > 0, "{id} has room for no cat at all");
            println!("{id}: {got} of {want} cats in {ms:.2} ms");
            planted += 1;
            total += got;
        }
        assert!(planted > 5, "{planted} towns took cats");
        assert_eq!(cats.cats().cats().count(), total);
        for v in cats.cats().cats() {
            assert!(v.at.is_finite());
        }
    }
}
