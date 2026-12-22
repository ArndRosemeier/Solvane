//! Calibration scene for concept plate 07, "Torchlit Dungeon Delve"
//! (`world_bible/art/07_torchlit_dungeon_delve.jpg`).
//!
//! The plate shows a party of five from behind, on wet flagstones at night in
//! the rain, climbing towards a ruined gatehouse with a half-raised portcullis
//! and a cold glow inside. The knight carries a torch; the Pale Crown hangs in
//! a stormy sky over pines on the right.
//!
//! This scene rebuilds that view with what Engine can do today, so the two
//! pictures side by side show what is missing. It is a measuring tool, not
//! game content: blockout shapes, stand-in characters, Engine's own textures.
//!
//! Run: `cargo run --release -p plate07`. Verify run (screenshots):
//! see `calibration/README.md`.
use engine::flat;
use engine::prelude::*;

/// The folder that holds the calibration assets; asset loads stay inside it.
const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets");

/// The plate's size, so screenshots compare one to one.
const WIDTH: u32 = 1376;
const HEIGHT: u32 = 768;

/// The camera: behind the party, a little above head height, looking up the
/// stairs at the gate.
const EYE: (f32, f32, f32) = (0.6, 1.9, -2.4);
const YAW: f32 = 0.0;
const PITCH: f32 = 6.0;
/// Vertical field of view, matched to the plate by eye.
const FOV_Y: f32 = 42.0;

/// Where the moon should stand: ahead, to the right of the gate, high.
/// Facing +Z with Y up, the right of the picture is -X.
const MOON_AIM: (f32, f32, f32) = (-0.2, 0.39, 0.9);

fn weather() -> SkyWeather {
    SkyWeather {
        cover: 0.85,
        density: 0.8,
        dark: 0.45,
        sun: 0.0,
        fog: 0.3,
        rain: 0.8,
    }
}

/// The Pale Crown: the cracked Heart-Shard, full and cold-white, at the
/// densest point of the silver ribbon of its debris, which runs along its
/// path horizon to horizon (bible chapter 01 §2, chapter 05 §2.1).
fn crown_moon(tilt: f32) -> MoonSpec {
    MoonSpec::new(3.0, 29.5, 0.5)
        .tilt(tilt)
        .brightness(2.0)
        .color(rgb(225, 232, 245))
        .cracked(0.6)
        .debris(0.85, 8.0)
}

/// Pick the hour and path tilt that put the moon where the plate has it.
fn aim_moon() -> (f32, MoonSpec) {
    let target = Vec3::new(MOON_AIM.0, MOON_AIM.1, MOON_AIM.2).normalize();
    let mut best = (f32::MIN, 22.0, crown_moon(0.0));
    for h in 0..=60 {
        let hour = 21.0 + h as f32 * 0.1;
        for t in -30..=30 {
            let spec = crown_moon(t as f32 * 2.0);
            let sky = PhysicalSky::at_hour(hour).with_weather(weather());
            let Some(view) = sky.moon_views(&[spec]).into_iter().next() else {
                continue;
            };
            let score = view.moon.dir.dot(target);
            if score > best.0 {
                best = (score, hour, spec);
            }
        }
    }
    (best.1, best.2)
}

/// The gatehouse and its stairs are built about x = -1.4, z = 21 and moved
/// here as a whole: up and to the left of the picture, as on the plate.
const GATE_SHIFT: (f32, f32, f32) = (7.4, 0.0, 1.5);

fn gate_shift() -> Vec3 {
    Vec3::new(GATE_SHIFT.0, GATE_SHIFT.1, GATE_SHIFT.2)
}

/// Spawn a mesh built in gatehouse coordinates.
fn spawn_at_gate(world: &mut World, mesh: Mesh) -> EngineResult<EntityId> {
    let id = world.spawn(mesh);
    let s = gate_shift();
    world.set_place(id, Place::new(s.x, s.y, s.z))?;
    Ok(id)
}

/// Solvane's own stone and mud, made by `tools/texture_maps.py` from generated
/// photographs (`calibration/assets/textures/`, prompts beside them).
struct Stone {
    rubble: TextureLayer,
    ashlar: TextureLayer,
    flagstone: TextureLayer,
    limestone: TextureLayer,
    mud: TextureLayer,
}

impl Stone {
    fn load() -> EngineResult<Self> {
        let dir = std::path::PathBuf::from(ASSETS).join("textures");
        Ok(Self {
            rubble: TextureLayer::load(dir.join("rubble"), 3.0)?,
            ashlar: TextureLayer::load(dir.join("ashlar"), 5.0)?,
            flagstone: TextureLayer::load(dir.join("flagstone"), 3.0)?,
            limestone: TextureLayer::load(dir.join("limestone"), 2.0)?,
            mud: TextureLayer::load(dir.join("mud"), 3.0)?,
        })
    }
}

/// Stone as it is dry: the texture layer, a light grey tint (the
/// photographs carry their own colour) and its roughness. The rain makes
/// it wet: Engine darkens and glosses what the rain reaches and fills
/// puddles, so the scene no longer fakes wetness with low roughness.
fn textured(
    mut mesh: Mesh,
    layer: &TextureLayer,
    tile_m: f32,
    roughness: f32,
) -> EngineResult<Mesh> {
    layer.apply_scaled(&mut mesh, tile_m)?;
    mesh.set_surface_material(SurfaceMaterial {
        roughness,
        ..SurfaceMaterial::DEFAULT
    });
    Ok(mesh)
}

fn glow(strength: f32) -> SurfaceMaterial {
    SurfaceMaterial {
        emission: strength,
        ..SurfaceMaterial::DEFAULT
    }
}

/// The ground: a flagstone court in front of the gate, mud around it.
fn ground(world: &mut World, stones: &Stone) -> EngineResult<()> {
    let mud = Mesh::box_at((0.0, -0.3, 0.0), (400.0, 0.6, 400.0), rgb(70, 66, 58))?;
    world.spawn(textured(mud, &stones.mud, 3.0, 0.7)?);
    let court = Mesh::box_at((0.0, -0.1, 4.0), (30.0, 0.24, 34.0), rgb(210, 208, 204))?;
    world.spawn(textured(court, &stones.flagstone, 3.0, 0.85)?);
    Ok(())
}

/// Steps up to the gate and the landing in front of it.
fn stairs(world: &mut World, stones: &Stone) -> EngineResult<()> {
    let mut steps = Mesh::new();
    for i in 0..6 {
        let h = 0.22 * (i + 1) as f32;
        steps.add_box(
            Vec3::new(-1.4, h * 0.5, 12.0 + i as f32 * 0.7),
            Vec3::new(8.0 - i as f32 * 0.2, h, 0.7),
            rgb(205, 203, 199),
        )?;
    }
    steps.add_box(
        Vec3::new(-1.4, 0.66, 17.9),
        Vec3::new(7.0, 1.32, 4.2),
        rgb(205, 203, 199),
    )?;
    spawn_at_gate(world, textured(steps, &stones.flagstone, 3.0, 0.85)?)?;
    Ok(())
}

/// The gatehouse: a curtain wall with an arched gate, two towers, a dark
/// passage behind the gate and a half-raised portcullis.
fn gatehouse(world: &mut World, stones: &Stone) -> EngineResult<()> {
    let stone = rgb(205, 203, 199);
    let mut wall = Mesh::new();
    // Wall left and right of the gate (gate opening x -4..1.2, y 1.3..7.5).
    // Right of the picture (-X): lower, broken walls running off towards the pines.
    wall.add_box(Vec3::new(-7.0, 5.5, 21.5), Vec3::new(6.0, 11.0, 3.0), stone)?;
    wall.add_box(Vec3::new(-13.0, 3.5, 22.5), Vec3::new(6.0, 7.0, 2.6), stone)?;
    wall.add_box(Vec3::new(-18.5, 2.2, 24.0), Vec3::new(5.0, 4.4, 2.4), stone)?;
    wall.add_box(Vec3::new(7.6, 7.0, 21.5), Vec3::new(12.8, 14.0, 3.0), stone)?;
    // Above the gate: a stepped head standing in for the pointed arch.
    wall.add_box(Vec3::new(-1.4, 11.0, 21.5), Vec3::new(5.2, 6.0, 3.0), stone)?;
    wall.add_box(Vec3::new(-3.6, 7.6, 21.5), Vec3::new(0.8, 1.0, 3.0), stone)?;
    wall.add_box(Vec3::new(0.8, 7.6, 21.5), Vec3::new(0.8, 1.0, 3.0), stone)?;
    // Crenellations along the top.
    for k in 0..10 {
        let x = -1.5 + k as f32 * 2.0;
        wall.add_box(Vec3::new(x, 14.6, 20.4), Vec3::new(1.0, 1.2, 0.8), stone)?;
    }
    spawn_at_gate(world, textured(wall, &stones.rubble, 3.0, 0.9)?)?;

    // Two round towers flanking the gate, the left one taller.
    for (x, r, h) in [(-5.6, 2.8, 17.0), (4.8, 3.4, 22.0)] {
        let mut tower = Mesh::cylinder((x, h * 0.5, 19.8), Vec3::Y, r, h, 20, stone)?;
        for k in 0..10 {
            let a = k as f32 * std::f32::consts::TAU / 10.0;
            tower.add_box(
                Vec3::new(x + a.cos() * (r - 0.3), h + 0.6, 19.8 + a.sin() * (r - 0.3)),
                Vec3::new(1.0, 1.2, 1.0),
                stone,
            )?;
        }
        spawn_at_gate(world, textured(tower, &stones.ashlar, 5.0, 0.9)?)?;
    }

    // The passage behind the gate: floor, walls and a ceiling, lit cold.
    let mut passage = Mesh::new();
    passage.add_box(Vec3::new(-1.4, 1.2, 28.0), Vec3::new(6.0, 0.2, 10.0), stone)?;
    passage.add_box(Vec3::new(-4.6, 4.5, 28.0), Vec3::new(0.4, 7.0, 10.0), stone)?;
    passage.add_box(Vec3::new(1.8, 4.5, 28.0), Vec3::new(0.4, 7.0, 10.0), stone)?;
    passage.add_box(Vec3::new(-1.4, 8.0, 28.0), Vec3::new(6.4, 0.4, 10.0), stone)?;
    passage.add_box(Vec3::new(-1.4, 4.5, 33.0), Vec3::new(6.4, 7.0, 0.4), stone)?;
    spawn_at_gate(world, textured(passage, &stones.rubble, 3.0, 0.9)?)?;
    for (x, z) in [(-2.8, 26.0), (0.2, 29.5)] {
        let s = gate_shift();
        let (x, z) = (x + s.x, z + s.z);
        world.add_lamp(Lamp::point((x, 2.6, z), rgb(110, 225, 255), 5.0, 9.0).shadows(true))?;
        let mut wisp = Mesh::ball(Vec3::ZERO, 0.12, rgb(150, 235, 255))?;
        wisp.set_surface_material(glow(5.0));
        let id = world.spawn(wisp);
        world.set_place(id, Place::new(x, 2.4, z))?;
        world.set_casts_shadow(id, false)?;
    }

    // The portcullis, raised to about two metres above the landing.
    let mut grate = Mesh::new();
    let iron = rgb(46, 44, 42);
    for k in 0..11 {
        let x = -3.85 + k as f32 * 0.5;
        grate.append_translated(
            &Mesh::cylinder(Vec3::ZERO, Vec3::Y, 0.05, 4.6, 6, iron)?,
            Vec3::new(x, 5.6, 20.1),
        )?;
    }
    for k in 0..6 {
        grate.add_box(
            Vec3::new(-1.4, 3.6 + k as f32 * 0.8, 20.1),
            Vec3::new(5.4, 0.08, 0.08),
            iron,
        )?;
    }
    grate.set_surface_material(SurfaceMaterial {
        roughness: 0.45,
        metallic: 0.85,
        ..SurfaceMaterial::DEFAULT
    });
    spawn_at_gate(world, grate)?;
    Ok(())
}

/// Ruins in the foreground: a broken column on the right, a low broken wall
/// and fallen blocks on the left.
fn ruins(world: &mut World, stones: &Stone) -> EngineResult<()> {
    let stone = rgb(200, 198, 194);
    let column = Mesh::cylinder((-6.0, 1.7, 7.5), Vec3::Y, 0.7, 3.4, 16, stone)?;
    world.spawn(textured(column, &stones.limestone, 2.0, 0.85)?);
    let mut rubble = Mesh::new();
    for (x, y, z, sx, sy, sz) in [
        (6.0, 0.6, 1.0, 1.4, 1.2, 4.0),
        (6.4, 1.4, 2.5, 1.2, 0.8, 2.0),
        (-6.2, 0.3, 4.6, 1.0, 0.6, 0.8),
        (-8.6, 0.35, 6.5, 1.3, 0.7, 1.1),
        (-5.0, 0.25, 3.0, 0.8, 0.5, 0.9),
    ] {
        rubble.add_box(Vec3::new(x, y, z), Vec3::new(sx, sy, sz), stone)?;
    }
    world.spawn(textured(rubble, &stones.rubble, 3.0, 0.9)?);
    Ok(())
}

/// Spruce and fir to the right of the gate and behind the wall: the dark
/// conifer forest of the concept art (Engine 0.093).
fn forest(world: &mut World) -> EngineResult<()> {
    let kinds = [
        (TreeSpecies::Spruce, 0u32),
        (TreeSpecies::Fir, 0),
        (TreeSpecies::Spruce, 1),
        (TreeSpecies::Fir, 1),
    ];
    let trees = build_all(&kinds, |&(species, k)| tree_model(species, k))?;
    let spots = [
        (-12.0, 30.0),
        (-16.0, 40.0),
        (-20.0, 26.0),
        (-19.0, 52.0),
        (-26.0, 36.0),
        (-30.0, 22.0),
        (-24.0, 60.0),
        (-34.0, 46.0),
        (-13.0, 64.0),
        (-38.0, 30.0),
        (-29.0, 70.0),
        (-42.0, 58.0),
        (16.0, 50.0),
        (8.0, 62.0),
        (22.0, 66.0),
        (14.0, 76.0),
    ];
    for (k, tree) in trees.iter().enumerate() {
        let places: Vec<Place> = spots
            .iter()
            .enumerate()
            .skip(k)
            .step_by(trees.len())
            .map(|(i, (x, z))| {
                let scale = 0.8 + 0.07 * ((i * 7) % 5) as f32;
                Place::new(*x, -0.1, *z)
                    .with_yaw_deg(i as f32 * 47.0)
                    .with_scale(scale)
            })
            .collect();
        world.spawn_lod_at(tree.lod_levels(), &places)?;
    }
    Ok(())
}

/// The party, seen from behind, each a tinted stand-in.
struct Member {
    at: (f32, f32),
    yaw: f32,
    scale: f32,
    tint: Color,
}

fn party() -> [Member; 5] {
    [
        // Ranger, left, turned towards the gate.
        Member {
            at: (3.0, 1.8),
            yaw: -18.0,
            scale: 1.0,
            tint: rgb(120, 95, 70),
        },
        // Knight with the torch, centre.
        Member {
            at: (0.6, 2.6),
            yaw: 0.0,
            scale: 1.05,
            tint: rgb(175, 178, 185),
        },
        // Dwarf, short and broad.
        Member {
            at: (-1.0, 5.4),
            yaw: 5.0,
            scale: 0.78,
            tint: rgb(110, 90, 70),
        },
        // Mage with a staff.
        Member {
            at: (-2.5, 6.0),
            yaw: 8.0,
            scale: 1.0,
            tint: rgb(70, 72, 90),
        },
        // Rogue, crouching to the right.
        Member {
            at: (-4.0, 6.6),
            yaw: 25.0,
            scale: 0.95,
            tint: rgb(60, 58, 55),
        },
    ]
}

fn main() -> EngineResult<()> {
    let (hour, moon) = aim_moon();
    // `PLATE07_CHARACTER=<file in calibration/assets or the private MetaHumans>` swaps the party's model,
    // to compare a new character under the plate's light.
    let character =
        std::env::var("PLATE07_CHARACTER").unwrap_or_else(|_| "character.glb".to_string());
    // `PLATE07_CLOSEUP=1` looks the torch-bearer in the face from a metre away.
    let closeup = std::env::var("PLATE07_CLOSEUP").is_ok_and(|v| v == "1");
    // `PLATE07_PARTY=metahuman` casts the party from the two MetaHumans
    // (Celeste and Lorenzo) in their own colours instead of tinted stand-ins.
    // They are Epic MetaHuman content, so they live in the private
    // PrivateAssets repo (`metahuman/solvane/`), not here: next to this repo,
    // or wherever `PRIVATE_ASSETS` points.
    let metahumans = std::env::var("PLATE07_PARTY").is_ok_and(|v| v == "metahuman");
    let private = std::env::var("PRIVATE_ASSETS")
        .unwrap_or_else(|_| format!("{ASSETS}/../../../PrivateAssets"))
        + "/metahuman/solvane";
    // A model from calibration/assets, else from the private MetaHumans.
    let load = |file: &str| -> EngineResult<std::sync::Arc<AnimatedModel>> {
        let dir = if std::path::Path::new(&format!("{ASSETS}/{file}")).exists() {
            ASSETS.to_string()
        } else {
            private.clone()
        };
        Ok(std::sync::Arc::new(AnimatedModel::load_with(
            format!("{dir}/{file}"),
            std::path::PathBuf::from(&dir),
            &EngineLimits::default(),
        )?))
    };
    // One model per party member, in `party()` order.
    // The MetaHumans' skin, hair and clothes, as Engine's surface looks
    // (`PLATE07_LOOKS=off` shows them plain, for a before/after).
    let looks = std::env::var("PLATE07_LOOKS").map_or(true, |v| v != "off");
    let dress = |model: std::sync::Arc<AnimatedModel>| -> std::sync::Arc<AnimatedModel> {
        if !looks {
            return model;
        }
        let mut m = (*model).clone();
        m.set_look("skin", SurfaceLook::skin());
        for hair in ["hair", "eyelashes"] {
            m.set_look(hair, SurfaceLook::hair());
        }
        for cloth in ["shirt", "shorts"] {
            m.set_look(cloth, SurfaceLook::cloth([0.25, 0.25, 0.25]));
        }
        std::sync::Arc::new(m)
    };
    let models = if metahumans {
        let (him, her) = (dress(load("lorenzo.glb")?), dress(load("celeste.glb")?));
        vec![her.clone(), him.clone(), him.clone(), her, him]
    } else {
        vec![load(&character)?; 5]
    };
    let stones = Stone::load()?;
    let daylight = std::env::var("PLATE07_DAYLIGHT").is_ok_and(|v| v == "1");
    // `PLATE07_WEAR=off` shows the stone without worn edges and grime.
    let wear = std::env::var("PLATE07_WEAR").map_or(true, |v| v != "off");
    // The camera's eye adjusts to the dark court, as the game's will;
    // `PLATE07_EYE=off` shows the sky's exposure alone.
    let eye_adapts = std::env::var("PLATE07_EYE").map_or(true, |v| v != "off");
    // Moonlight shafts in the rainy air; `PLATE07_SHAFTS=<strength>` (0 off).
    let shafts: f32 = std::env::var("PLATE07_SHAFTS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3.0);
    let eye = Vec3::new(EYE.0, EYE.1, EYE.2);
    let mut knight: Option<EntityId> = None;
    let mut torch_flames: Vec<EmitterId> = Vec::new();
    let mut torch: Option<(EntityId, LampId)> = None;

    let settings = Settings::default()
        .window(WIDTH, HEIGHT)
        .vsync(false)
        .quality(Quality::High);
    Engine::run_with_settings(
        "Solvane calibration: plate 07",
        settings,
        move |world, frame| {
            if frame.first {
                world.set_moons(vec![moon])?;
                if daylight {
                    // Materials check: the same scene under a late-morning sky, no rain.
                    world.set_physical_sky(Some(PhysicalSky::at_hour(daylight_hour())));
                } else {
                    world
                        .set_physical_sky(Some(PhysicalSky::at_hour(hour).with_weather(weather())));
                }
                world.set_color_grade(ColorGrade::cool())?;
                // Old stone: knocked, paler edges on the blocks and steps, grime
                // where walls meet the court.
                if wear {
                    world.set_weathering(Weathering::new(0.7, 0.8)?.edge_width(0.06)?);
                }
                if eye_adapts {
                    world.set_eye_adaptation(Some(EyeAdaptation::default()));
                }
                world.set_light_shafts(shafts)?;
                ground(world, &stones)?;
                stairs(world, &stones)?;
                gatehouse(world, &stones)?;
                ruins(world, &stones)?;
                forest(world)?;

                for (i, m) in party().iter().enumerate() {
                    // Up close the knight shows its own skin, untinted.
                    let tint = if (closeup && i == 1) || metahumans {
                        Color::WHITE
                    } else {
                        m.tint
                    };
                    let place = Place::new(m.at.0, 0.02, m.at.1)
                        .with_yaw_deg(m.yaw)
                        .with_scale(m.scale)
                        .with_tint(tint);
                    let id = world.spawn_animated_shared(models[i].clone(), place)?;
                    world.play_animation(id, "idle")?;
                    if i == 1 {
                        knight = Some(id);
                    }
                }
                if knight.is_none() {
                    return Err(EngineError::InvalidValue("the party has no knight".into()));
                }
                // The torch: a stick in the left hand, a flickering fire light and flames.
                let stick = world.spawn(Mesh::cylinder(
                    (0.0, 0.0, 0.0),
                    Vec3::Y,
                    0.03,
                    0.6,
                    8,
                    rgb(70, 48, 30),
                )?);
                torch = Some((stick, world.add_lamp(Lamp::fire(eye))?));
                torch_flames = world.particles_mut().start_group([
                    ParticleEmitter::flames(eye, 0.25),
                    ParticleEmitter::smoke(eye, 0.25),
                    ParticleEmitter::embers(eye, 0.25),
                ])?;
                world.report("moon_hour", hour);
                world.report("moon_tilt_deg", moon.tilt_deg);
            }

            // The torch is held upright in the knight's left hand: stick, light
            // and flames follow the hand every frame.
            if let (Some(k), Some((stick, lamp))) = (knight, torch) {
                let hand = world
                    .bone_transform(k, "hand_l")?
                    .transform_point3(Vec3::ZERO);
                let head = hand + Vec3::new(0.0, 0.62, 0.0);
                world.set_place(stick, Place::new(hand.x, hand.y + 0.3, hand.z))?;
                world.set_lamp(lamp, Lamp::fire(head + Vec3::Y * 0.15))?;
                for id in &torch_flames {
                    world.particles_mut().set_emitter_position(*id, head)?;
                }
                world.check("torch above the ground", head.y > 0.8);
                world.report("torch_head_y", head.y);
            }
            world.report("eye_stops", world.eye_adaptation_stops());

            if closeup {
                // In front of the knight, away from the torch smoke, looking back at its face.
                let Some(k) = knight else { return Ok(()) };
                let face = world
                    .bone_transform(k, "head")?
                    .transform_point3(Vec3::ZERO)
                    + Vec3::new(0.0, 0.04, 0.06);
                let cam = face + Vec3::new(-0.3, -0.03, 0.7);
                let d = face - cam;
                let yaw = flat::yaw_of(d);
                let pitch = (d.y / d.length()).asin().to_degrees();
                world.look_first_person(cam, yaw, pitch);
                world.set_camera_lens(28.0, 0.05);
            } else {
                world.look_first_person(eye, YAW, PITCH);
                world.set_camera_lens(FOV_Y, 0.1);
            }
            Ok(())
        },
    )
}

/// Hour of the daylight materials check (`PLATE07_DAYLIGHT=1`): the gate
/// faces the low afternoon sun. `PLATE07_HOUR` overrides it.
fn daylight_hour() -> f32 {
    std::env::var("PLATE07_HOUR")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(16.0)
}
