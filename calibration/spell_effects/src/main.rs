//! Calibration scene: the game's spell effects (`game/assets/fx`) side by side
//! on open paving, seen from the front and a little from above, as in play. An
//! effect that sits on one body (`aura_`, `tick_`, ...) gets one person, one
//! that crosses the ground a caster on the left and a target on the right.
//! All start together, so one run compares several.
//!
//! `EFFECTS=<name>,<name>,...` (file names without `.json`; default all of
//! them, `EFFECTS_PAGE=<n>` shows the n-th page). `EFFECTS_POWER` (1 to 1.65 in
//! the game), `EFFECTS_CAST` seconds of the cast phase, `EFFECTS_HOUR`,
//! `EFFECTS_VIEW=player` looks over the caster's shoulder (one effect).
//!
//! Looks that last (`lasting` in `data/fx.json`): `EFFECTS_LASTING=1` shows
//! every one twice, in full on the left and settled to its hint beside it;
//! `a+b+c` puts several on one person. `EFFECTS_LIGHT=day`, `night` or
//! `dungeon` (a roofed hall by the light of the belt lantern) shows them in
//! the game's own light and grade.
use engine::prelude::*;
use solvane_game::bodies::CreatureModels;
use solvane_game::encounters::CreatureLooks;
use solvane_game::fx::{FxTable, Lasting};
use solvane_game::humanoids::{dress_faction, HumanoidSpec};
use solvane_game::look::{LightFile, RegionLight};
use solvane_rules::Rules;
use std::collections::BTreeMap;
use std::path::PathBuf;

const GAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../game");
const TEXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/textures");
/// How far apart caster and target stand.
const APART: f32 = 4.4;
/// How steeply the camera looks down on the stages.
const PITCH_DEG: f32 = 22.0;

/// How the stages of a page are laid out: columns, rows, and a stage's
/// width and the depth from one row to the next.
#[derive(Clone, Copy)]
struct Grid {
    columns: usize,
    rows: usize,
    width: f32,
    depth: f32,
}
/// Effects that sit on one body, and those that go from one to another.
const ON_ONE: Grid = Grid { columns: 4, rows: 2, width: 2.5, depth: 6.0 };
const ACROSS: Grid = Grid { columns: 2, rows: 2, width: 6.8, depth: 8.0 };

/// Whether an effect sits on one body.
fn on_one(name: &str) -> bool {
    ["aura", "tick", "arrive", "light_", "level"]
        .iter()
        .any(|k| name.starts_with(k))
}

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

fn number(key: &str, default: f32) -> f32 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// The effects asked for, in the order they are shown.
fn chosen(dir: &std::path::Path) -> EngineResult<Vec<String>> {
    if let Ok(names) = std::env::var("EFFECTS") {
        return Ok(names.split(',').map(str::to_string).collect());
    }
    let mut names: Vec<String> = std::fs::read_dir(dir)?
        .filter_map(|e| {
            let p = e.ok()?.path();
            let json = p.extension()? == "json";
            json.then(|| p.file_stem()?.to_str().map(String::from))?
        })
        .collect();
    names.sort();
    let (one, across): (Vec<_>, Vec<_>) = names.into_iter().partition(|n| on_one(n));
    let page = number("EFFECTS_PAGE", 0.0) as usize;
    let pages = one
        .chunks(ON_ONE.columns * ON_ONE.rows)
        .chain(across.chunks(ACROSS.columns * ACROSS.rows));
    pages
        .into_iter()
        .nth(page)
        .map(<[String]>::to_vec)
        .ok_or_else(|| bad(format!("no page {page}")))
}

struct Stage {
    fx: Vec<Fx>,
    caster: EntityId,
    target: EntityId,
    /// Shown as it is once it has settled ([`Lasting`]).
    settled: bool,
    playing: Vec<FxHandle>,
}

/// The game's light and grade over the scene (`EFFECTS_LIGHT`).
struct GameLight {
    region: RegionLight,
    hour: f32,
    /// How much a roof takes the night grade away, as in the game's halls.
    roofed: f32,
}

impl GameLight {
    fn load(data: &std::path::Path) -> EngineResult<Option<Self>> {
        let (hour, roofed) = match std::env::var("EFFECTS_LIGHT").as_deref() {
            Err(_) => return Ok(None),
            Ok("day") => (16.4, 0.0),
            Ok("night") => (23.5, 0.0),
            Ok("dungeon") => (23.5, 0.8),
            Ok(other) => return Err(bad(format!("EFFECTS_LIGHT={other}: day, night or dungeon"))),
        };
        let file = LightFile::load(&data.join("looks/light.json")).map_err(bad)?;
        let region = file.region("suncoast_downs").map_err(bad)?.clone();
        Ok(Some(Self { region, hour, roofed }))
    }

    fn set_up(&self, world: &mut World) -> EngineResult<()> {
        let weather = SkyWeather {
            cover: self.region.clouds.cover,
            density: self.region.clouds.density,
            fog: 0.0,
            ..SkyWeather::CLEAR
        };
        world.set_physical_sky(Some(PhysicalSky::at_hour(self.hour).with_weather(weather)));
        world.set_atmosphere(Some(Atmosphere::earth().haze(16.0).distance_scale(12.0)))?;
        world.set_eye_adaptation(Some(EyeAdaptation::default()));
        if self.roofed > 0.0 {
            for (at, size) in [
                // Over the camera, which looks from far back and above.
                ((0.0, 12.0, 0.0), (40.0, 1.0, 60.0)),
                ((0.0, 6.0, -30.0), (40.0, 13.0, 1.0)),
                ((0.0, 6.0, 5.0), (40.0, 13.0, 1.0)),
                ((-9.0, 6.0, 0.0), (1.0, 13.0, 60.0)),
                ((9.0, 6.0, 0.0), (1.0, 13.0, 60.0)),
            ] {
                let mut wall = Shape::box_at(at, size, rgb(150, 144, 134))?;
                TextureLayer::load(PathBuf::from(TEXTURES).join("flagstone"), 3.0)?
                    .apply_triplanar(&mut wall)?;
                world.spawn(wall);
            }
            world.add_lamp(solvane_game::lantern::light(Vec3::new(1.2, 1.1, -2.2)))?;
        }
        Ok(())
    }

    /// Every frame, as the game does it (`apply_grade`).
    fn grade(&self, world: &mut World) -> EngineResult<()> {
        let night = world.physical_sky().map_or(0.0, |s| s.lighting().night) * (1.0 - self.roofed);
        let grade = &self.region.grade;
        let g = grade.at_night(night);
        let eye = EyeAdaptation::default().range(1.0, grade.eye_brighter_at_night(night))?;
        world.set_eye_adaptation(Some(eye));
        world.set_color_grade(ColorGrade {
            exposure: g.exposure,
            contrast: g.contrast,
            saturation: g.saturation,
            temperature: g.temperature,
            tint: 0.0,
            shadows: Vec3::from_array(g.shadows),
            highlights: Vec3::from_array(g.highlights),
            vignette: g.vignette,
            colors: g.color_mix(),
        })
    }
}

/// Settled looks are held at what the game would show of them now.
fn settle(world: &mut World, stages: &[Stage], rule: &Lasting) -> EngineResult<()> {
    let gain = world.light_gain();
    world.report("light_gain", gain);
    for s in stages.iter().filter(|s| s.settled) {
        for h in &s.playing {
            world.set_fx_strength(*h, rule.strength(1.0, s.playing.len() as f32, gain))?;
        }
    }
    Ok(())
}

/// Worn paving under all of them.
fn paving(world: &mut World) -> EngineResult<()> {
    let mut stone = Shape::box_at((0.0, -0.1, 0.0), (80.0, 0.2, 80.0), rgb(200, 196, 188))?;
    TextureLayer::load(PathBuf::from(TEXTURES).join("flagstone"), 3.0)?
        .apply_triplanar(&mut stone)?;
    stone.set_surface_material(SurfaceMaterial {
        roughness: 0.85,
        ..SurfaceMaterial::DEFAULT
    });
    world.spawn(stone);
    Ok(())
}

fn main() -> EngineResult<()> {
    let root = PathBuf::from(GAME);
    let dir = root.join("assets/fx");
    let mut names = chosen(&dir)?;
    let lasting = number("EFFECTS_LASTING", 0.0) > 0.0;
    if lasting {
        names = names.into_iter().flat_map(|n| [n.clone(), n]).collect();
    }
    let rule = FxTable::load(&root.join("../data/fx.json")).map_err(bad)?.lasting;
    let light = GameLight::load(&root.join("../data"))?;
    let (power, cast, hour) = (
        number("EFFECTS_POWER", 1.2),
        number("EFFECTS_CAST", 1.0),
        number("EFFECTS_HOUR", 16.0),
    );
    let from_behind = std::env::var("EFFECTS_VIEW").is_ok_and(|v| v == "player");
    let rules: &'static Rules =
        Box::leak(Box::new(Rules::load(root.join("../data")).map_err(bad)?));
    let spec = HumanoidSpec::load(&root.join("../data")).map_err(bad)?;
    let mut looks = CreatureLooks::load(&root.join("../data/looks/creatures.json")).map_err(bad)?;
    spec.register(&mut looks);
    let mut models = CreatureModels {
        models: BTreeMap::new(),
        looks,
    };
    let mut people = vec![];
    for (id, l) in dress_faction(&root, rules, "cliff_bandits").map_err(bad)? {
        people.push(id.clone());
        models.models.insert(id, l.model);
    }
    let grid = if names.iter().all(|n| on_one(n)) { ON_ONE } else { ACROSS };
    let columns = grid.columns.min(names.len());
    let rows = names.len().div_ceil(grid.columns);
    let mut stages: Vec<Stage> = vec![];
    let mut started = false;
    let settings = Settings::default().vsync(false);
    Engine::run_with_settings("spell_effects", settings, move |world, frame| {
        if frame.first {
            match &light {
                Some(l) => l.set_up(world)?,
                None => world.set_physical_sky(Some(PhysicalSky::at_hour(hour))),
            }
            paving(world)?;
            for (i, name) in names.iter().enumerate() {
                let at = Vec3::new(
                    ((i % grid.columns) as f32 - (columns as f32 - 1.0) * 0.5) * -grid.width,
                    0.0,
                    ((rows as f32 - 1.0) * 0.5 - (i / grid.columns) as f32) * grid.depth,
                );
                let mut stand = |x: f32, yaw: f32, who: usize| -> EngineResult<EntityId> {
                    let id = &people[who % people.len()];
                    let m = &models.models[id];
                    let e = world.spawn_animated_shared(
                        m.model.clone(),
                        Place::new(at.x + x, at.y, at.z)
                            .with_yaw_deg(yaw)
                            .with_scale(m.scale),
                    )?;
                    world.set_anim_graph(e, models.graph(id))?;
                    Ok(e)
                };
                // Alone, one shows the face; a pair faces one another.
                let (caster, target) = if on_one(name) {
                    let one = stand(0.0, 160.0, if lasting { i / 2 } else { i })?;
                    (one, one)
                } else {
                    (stand(APART * 0.5, -90.0, 0)?, stand(-APART * 0.5, 90.0, 1)?)
                };
                let settled = lasting && i % 2 == 1;
                let label = if settled { format!("{name}, settled") } else { name.clone() };
                world.set_label(target, Label::new(label).size(15.0).above(2.35))?;
                stages.push(Stage {
                    fx: (name.split('+').map(|n| Fx::load(dir.join(format!("{n}.json")))))
                        .collect::<EngineResult<_>>()?,
                    caster,
                    target,
                    settled,
                    playing: vec![],
                });
            }
            world.report("effects", stages.len());
        }
        if !started && frame.time > 0.5 {
            started = true;
            for (i, s) in stages.iter_mut().enumerate() {
                let play = if s.caster == s.target {
                    FxPlay::on(s.target)
                } else {
                    FxPlay::between(s.caster, s.target).cast_time(cast)
                };
                let play = play.power(power).seed(i as u32 + 1);
                for fx in &s.fx {
                    s.playing.push(world.play_fx(fx, play.clone())?);
                }
            }
        }
        settle(world, &stages, &rule)?;
        if let Some(l) = &light {
            l.grade(world)?;
        }
        if from_behind {
            world.look_first_person(Vec3::new(APART * 0.5 + 4.2, 2.6, -0.9), -80.0, -10.0);
        } else {
            let fov = 16.0_f32;
            world.set_camera_lens(fov, 0.1);
            let pitch = PITCH_DEG.to_radians();
            let deep = (rows as f32 - 1.0) * grid.depth * pitch.sin();
            let high = (deep + 3.1).max(columns as f32 * grid.width * 9.0 / 16.0);
            let back = high * 0.5 / (fov * 0.5).to_radians().tan();
            let eye = Vec3::Y * 1.1 - Vec3::new(0.0, -pitch.sin(), pitch.cos()) * back;
            world.look_first_person(eye, 0.0, -PITCH_DEG);
        }
        Ok(())
    })
}
