//! Dungeons in Engine: the warren's lights and dressing, and the looks file
//! (`data/looks/dungeons/<id>.json`). The rock itself is the land's: the
//! streamed voxel ground takes the warren out of its density (land.rs).

use crate::host::DoorEnd;
use engine::prelude::*;
use serde::Deserialize;
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::{FrameSpot, LightKind, LightSpot, Pool, Warren};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct DungeonLooks {
    #[serde(default)]
    pub note: String,
    /// Calibration cameras: absolute eye and look points.
    pub views: BTreeMap<String, View>,
    /// The light of its torches, braziers and fires.
    pub lights: Lights,
    /// How far the eye may open up inside, in stops: low, so the dark
    /// between two fires stays dark.
    pub eye_brighter_stops: f32,
    /// What its dwellers built and left in it.
    pub dressing: Dressing,
}

/// A dungeon's dressing: the prop models, which of them the rules use
/// (a torch at each tunnel light, a brazier at each chamber light, a frame
/// across the tunnels), and the pieces placed by hand.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Dressing {
    /// Prop models by name.
    pub props: BTreeMap<String, PropLook>,
    pub torch: String,
    pub brazier: String,
    pub frame: String,
    /// Props are drawn up to this far away, m.
    pub seen_m: f32,
    pub places: Vec<Dress>,
}

/// One prop model: a glb under `game/assets/props/`, feet at its origin,
/// front +z.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct PropLook {
    pub file: String,
    #[serde(default = "one")]
    pub scale: f32,
    /// Half extents (x, y, z; before `scale`) of the box that stops
    /// walkers, standing on the prop's foot. None: one walks through.
    #[serde(default)]
    pub solid: Option<[f32; 3]>,
}

fn one() -> f32 {
    1.0
}

/// One prop placed by hand. With `in` (a chamber's id) `at` is in the
/// chamber's own frame, as fractions of its half width and half depth
/// (-1..1, +z the way the chamber points), and `yaw_deg` turns from the
/// chamber's own yaw. Without, `at` is (x, z) on the land and `yaw_deg`
/// the map's.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Dress {
    pub prop: String,
    #[serde(default, rename = "in")]
    pub chamber: Option<String>,
    pub at: [f32; 2],
    #[serde(default)]
    pub yaw_deg: f32,
    #[serde(default = "one")]
    pub scale: f32,
}

/// The dressing's models, read and made ready for the GPU (call it while
/// loading, off the frame).
pub struct DungeonProps {
    meshes: BTreeMap<String, PreparedMesh>,
}

impl DungeonProps {
    /// `dir`: the game's `assets/props`.
    pub fn load(looks: &DungeonLooks, dir: &Path) -> EngineResult<Self> {
        let d = &looks.dressing;
        for (what, name) in [
            ("torch", &d.torch),
            ("brazier", &d.brazier),
            ("frame", &d.frame),
        ] {
            if !d.props.contains_key(name) {
                return Err(bad(format!("dressing: {what} names no prop ({name:?})")));
            }
        }
        if let Some(p) = d.places.iter().find(|p| !d.props.contains_key(&p.prop)) {
            return Err(bad(format!("dressing: no prop {:?}", p.prop)));
        }
        let mut meshes = BTreeMap::new();
        for (name, look) in &d.props {
            let mesh = Model::load_with(dir.join(&look.file), dir, &EngineLimits::default())?;
            meshes.insert(name.clone(), mesh.prepare());
        }
        Ok(Self { meshes })
    }
}

fn bad(e: impl std::fmt::Display) -> EngineError {
    EngineError::InvalidValue(e.to_string())
}

#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct Lights {
    pub torch: FireLight,
    pub brazier: FireLight,
    pub fire: FireLight,
}

/// One kind of flame: its colour (sRGB), strength and reach.
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct FireLight {
    pub color: [u8; 3],
    pub strength: f32,
    pub reach_m: f32,
}

impl FireLight {
    /// The lamp of one fire, `size` times the usual one.
    fn lamp(&self, at: Vec3, flicker: f32, size: f32) -> Lamp {
        let [r, g, b] = self.color;
        Lamp::point(at, rgb(r, g, b), self.strength * size, self.reach_m * size).flicker(flicker)
    }
}

#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub eye: [f32; 3],
    pub look: [f32; 3],
}

impl DungeonLooks {
    pub fn load(dir: &Path, id: &str) -> EngineResult<Self> {
        let path = dir.join(format!("{id}.json"));
        let text = std::fs::read_to_string(&path)
            .map_err(|e| EngineError::InvalidValue(format!("{}: {e}", path.display())))?;
        serde_json::from_str(&text)
            .map_err(|e| EngineError::InvalidValue(format!("{}: {e}", path.display())))
    }
}

/// The warren's permanent doorways (`gates`): the end in the world, the
/// end inside, and the opening's width and height. Give them to
/// `Host::add_gate`.
pub fn gate_ends(warren: &Warren) -> Vec<(DoorEnd, DoorEnd, [f32; 2])> {
    warren
        .file()
        .gates
        .iter()
        .map(|g| {
            let end = |e: &solvane_areas::dungeon::GateEnd| DoorEnd {
                at: e.at,
                yaw_deg: e.yaw_deg,
            };
            (end(&g.outside), end(&g.inside), [g.width_m, g.height_m])
        })
        .collect()
}

/// Where a mob of a dungeon camp stands (`Camp::y` the camp's rough floor
/// height): the warren's floor under it, or the open ground of the yard
/// when that lies near it. An error when neither is there.
pub fn camp_floor(continent: &Continent, x: f32, z: f32, y: f32) -> Result<f32, String> {
    continent
        .dungeon_at(x, z)
        .and_then(|w| w.floor_below([x, y + 2.0, z], 8.0))
        .or_else(|| Some(continent.height(x, z)).filter(|g| (g - y).abs() < 4.0))
        .ok_or_else(|| format!("no floor near ({x:.1}, {y:.1}, {z:.1})"))
}

/// The ground under a mob at `(x, z)` whose feet were at `y`: a warren's
/// floor when it stands in one, else the land when that lies at its feet,
/// else where it stood (a ledge the walk left the floor of).
pub fn ground_under(continent: &Continent, x: f32, z: f32, y: f32) -> f32 {
    let Some(w) = continent.dungeon_at(x, z) else {
        return continent.height(x, z);
    };
    if let Some(floor) = w.floor_below([x, y + 1.5, z], 5.0) {
        return floor;
    }
    let land = continent.height(x, z);
    if (land - y).abs() < 5.0 {
        land
    } else {
        y
    }
}

/// What a dungeon put into Engine.
pub struct DungeonShown {
    pub lamps: Vec<LampId>,
    pub entities: Vec<EntityId>,
    /// How many props stand in it.
    pub props: usize,
    /// Its flames, for the sound: (emitter kind of `data/sounds.json`, where).
    pub fires: Vec<(&'static str, Vec3)>,
}

/// The frame prop's own width (between the posts' outsides) and height, m.
const FRAME_WIDE_M: f32 = 5.32;
const FRAME_HIGH_M: f32 = 4.87;

/// A torch prop's flame (where the glowing shape goes) and its lamp: the
/// prop's foot, yaw and drawn scale; `size` scales the light.
fn torch_fire(
    lights: &Lights,
    foot: Vec3,
    yaw_deg: f32,
    scale: f32,
    size: f32,
    flicker: f32,
) -> (Place, Lamp) {
    let yaw = yaw_deg.to_radians();
    let flame = foot + Vec3::new(yaw.sin() * 0.18, 2.3, yaw.cos() * 0.18) * scale;
    (
        Place::new(flame.x, flame.y, flame.z)
            .with_stretch(Vec3::new(1.0, 1.9, 1.0))
            .with_scale(scale),
        lights.torch.lamp(flame + Vec3::Y * 0.1, flicker, size),
    )
}

/// A brazier prop's coals and its lamp.
fn brazier_fire(lights: &Lights, foot: Vec3, scale: f32, size: f32, flicker: f32) -> (Place, Lamp) {
    (
        Place::new(foot.x, foot.y + 1.2 * scale, foot.z).with_scale(scale),
        lights
            .brazier
            .lamp(foot + Vec3::Y * (1.2 * scale + 0.3), flicker, size),
    )
}

fn glow(e: f32) -> SurfaceMaterial {
    SurfaceMaterial {
        emission: e,
        ..SurfaceMaterial::DEFAULT
    }
}

/// Lights the warren by its rules (torches, braziers, fires) and dresses
/// it: a torch prop at each tunnel light, a brazier at each chamber light,
/// timber frames across the tunnels and the pieces placed by hand.
/// `land`: the land's height, for pieces that stand outside.
pub fn spawn_dungeon(
    world: &mut World,
    warren: &Warren,
    looks: &DungeonLooks,
    props: &DungeonProps,
    land: &dyn Fn(f32, f32) -> f32,
) -> EngineResult<DungeonShown> {
    let mut shown = DungeonShown {
        lamps: vec![],
        entities: vec![],
        props: 0,
        fires: vec![],
    };
    let (lights, dress) = (&looks.lights, &looks.dressing);
    // Where each prop stands, and the boxes that stop walkers.
    let mut stands: BTreeMap<&str, Vec<Place>> = BTreeMap::new();
    let mut solids: Vec<(Place, Vec3)> = vec![];
    let mut stand = |name: &'_ str, at: Vec3, yaw_deg: f32, scale: f32| {
        let (name, look) = dress
            .props
            .get_key_value(name)
            .expect("checked by DungeonProps::load");
        let s = look.scale * scale;
        stands.entry(name.as_str()).or_default().push(
            Place::new(at.x, at.y, at.z)
                .with_yaw_deg(yaw_deg)
                .with_scale(s),
        );
        if let Some(h) = look.solid {
            let half = Vec3::from_array(h) * s;
            solids.push((
                Place::new(at.x, at.y + half.y, at.z).with_yaw_deg(yaw_deg),
                half,
            ));
        }
        s
    };
    // The flames' and coals' glow: one small shape, many places.
    let mut flames: Vec<Place> = vec![];
    let mut coals: Vec<Place> = vec![];
    for (k, s) in warren.light_spots().iter().enumerate() {
        let LightSpot {
            at,
            yaw_deg,
            kind,
            size,
        } = *s;
        let p = Vec3::from_array(at);
        let flicker = 0.35 + (k % 5) as f32 * 0.05;
        match kind {
            LightKind::Torch => {
                // A torch on a pole at the wall's foot, leaning into the tunnel.
                let foot = warren.floor_below(at, 4.0).ok_or_else(|| {
                    bad(format!(
                        "{}: no floor under the torch at {at:?}",
                        warren.id()
                    ))
                })?;
                let s = stand(&dress.torch, p.with_y(foot), yaw_deg, size);
                let (flame, lamp) = torch_fire(lights, p.with_y(foot), yaw_deg, s, size, flicker);
                shown.fires.push(("torch", flame.position));
                flames.push(flame);
                shown.lamps.push(world.add_lamp(lamp)?);
            }
            LightKind::Brazier => {
                let s = stand(&dress.brazier, p, k as f32 * 47.0, size);
                let (coal, lamp) = brazier_fire(lights, p, s, size, flicker);
                shown.fires.push(("campfire", coal.position));
                coals.push(coal);
                shown.lamps.push(world.add_lamp(lamp.shadows(k % 3 == 0))?);
            }
            LightKind::Fire => {
                let mut ring =
                    Shape::cylinder((0.0, 0.08, 0.0), Vec3::Y, 0.7, 0.16, 12, rgb(90, 86, 80))?;
                let mut embers =
                    Shape::cylinder((0.0, 0.0, 0.0), Vec3::Y, 0.5, 0.05, 10, rgb(255, 120, 40))?;
                embers.set_surface_material(glow(3.0));
                ring.append_translated(&embers, Vec3::new(0.0, 0.17, 0.0))?;
                let e = world.place(ring, Place::new(p.x, p.y, p.z))?;
                shown.entities.push(e);
                shown.fires.push(("campfire", p + Vec3::Y * 0.5));
                let lamp = lights
                    .fire
                    .lamp(p + Vec3::Y * 0.9, flicker, size)
                    .shadows(true);
                shown.lamps.push(world.add_lamp(lamp)?);
            }
        }
    }
    // Timber frames across the tunnels, as wide as the tunnel and no
    // higher than it; the posts' feet a little in the floor.
    let frame = &dress.props[&dress.frame];
    for f in warren.frame_spots() {
        let FrameSpot {
            at,
            yaw_deg,
            width_m,
            height_m,
        } = f;
        let fit = ((width_m + 0.5) / FRAME_WIDE_M).min((height_m - 0.1) / FRAME_HIGH_M);
        stand(
            &dress.frame,
            Vec3::from_array(at) - Vec3::Y * 0.15,
            yaw_deg,
            fit / frame.scale,
        );
    }
    // The pieces placed by hand.
    for d in &dress.places {
        let (at, yaw) = match &d.chamber {
            Some(c) => {
                let (at, yaw) = warren.chamber_spot(c, d.at).map_err(bad)?;
                (Vec3::from_array(at), yaw + d.yaw_deg)
            }
            None => (
                Vec3::new(d.at[0], land(d.at[0], d.at[1]), d.at[1]),
                d.yaw_deg,
            ),
        };
        let s = stand(&d.prop, at, yaw, d.scale);
        // A torch or brazier placed by hand burns like the rules' ones.
        if d.prop == dress.torch {
            let (flame, lamp) = torch_fire(lights, at, yaw, s, d.scale, 0.4);
            shown.fires.push(("torch", flame.position));
            flames.push(flame);
            shown.lamps.push(world.add_lamp(lamp)?);
        } else if d.prop == dress.brazier {
            let (coal, lamp) = brazier_fire(lights, at, s, d.scale, 0.45);
            shown.fires.push(("campfire", coal.position));
            coals.push(coal);
            shown.lamps.push(world.add_lamp(lamp)?);
        }
    }
    for (name, places) in stands {
        let mesh = props.meshes[name].clone();
        let lod = world.spawn_lod_prepared(vec![(mesh, dress.seen_m)])?;
        world.set_lod_places(lod, &places)?;
        shown.props += places.len();
    }
    for (place, half) in solids {
        world.add_collider_box(place, half)?;
    }
    // (Small and not too hot: close by, a brighter one burns out to white.)
    let mut flame = Shape::ball((0.0, 0.0, 0.0), 0.06, rgb(255, 150, 60))?;
    flame.set_surface_material(glow(2.2));
    world.spawn_lod_at(vec![LodLevel::new(flame, dress.seen_m)], &flames)?;
    let mut ember = Shape::cylinder((0.0, 0.0, 0.0), Vec3::Y, 0.3, 0.04, 10, rgb(255, 120, 40))?;
    ember.set_surface_material(glow(3.0));
    world.spawn_lod_at(vec![LodLevel::new(ember, dress.seen_m)], &coals)?;
    // Still water in the pools (the land's water window would pour it down
    // the tunnels): a dark, glassy sheet over the carved air at the pool's
    // level. (Engine's water material on a free mesh draws stray triangles
    // today, so the pools are opaque until Engine has still water for them.)
    for pool in &warren.file().pools {
        let mut sheet = pool_sheet(warren, pool)?;
        sheet.set_surface_material(SurfaceMaterial {
            roughness: 0.04,
            ..SurfaceMaterial::DEFAULT
        });
        let e = world.place(sheet, Place::new(pool.at[0], pool.level, pool.at[1]))?;
        shown.entities.push(e);
    }
    Ok(shown)
}

/// A pool's surface around its middle: 0.5 m cells where the carved air
/// reaches below the level, darker where it is deeper, and one more ring of
/// cells round them that lies under the rock, so the sheet's edge is cut
/// by the banks (where the floor rises out of the water) and not by its
/// cells.
fn pool_sheet(warren: &Warren, pool: &Pool) -> EngineResult<Mesh> {
    const CELL: f32 = 0.5;
    let n = (pool.radius_m / CELL).ceil() as i32 + 2;
    let side = (2 * n + 1) as usize;
    let mut mesh = Mesh::new();
    let mut ids: Vec<Option<PointId>> = vec![None; side * side];
    let wet = |x: f32, z: f32| {
        let p = [pool.at[0] + x, pool.level - 0.05, pool.at[1] + z];
        warren
            .floor_below(p, 40.0)
            .map(|f| pool.level - f)
            .filter(|d| *d > 0.0)
    };
    let mut depths: Vec<Option<f32>> = vec![None; side * side];
    for j in -n..=n {
        for i in -n..=n {
            let (x, z) = (i as f32 * CELL, j as f32 * CELL);
            if x.hypot(z) <= pool.radius_m + CELL {
                depths[(j + n) as usize * side + (i + n) as usize] = wet(x, z);
            }
        }
    }
    for j in -n..=n {
        for i in -n..=n {
            let (x, z) = (i as f32 * CELL, j as f32 * CELL);
            let here = depths[(j + n) as usize * side + (i + n) as usize];
            // The bank ring: next to water, under the rock.
            let bank = || {
                (-1..=1).any(|dj: i32| {
                    (-1..=1).any(|di: i32| {
                        let (a, b) = (i + di, j + dj);
                        (-n..=n).contains(&a)
                            && (-n..=n).contains(&b)
                            && depths[(b + n) as usize * side + (a + n) as usize].is_some()
                    })
                })
            };
            let depth = match here {
                Some(d) => d,
                None if bank() => 0.0,
                None => continue,
            };
            let id = mesh.add_point(Vec3::new(x, 0.0, z))?;
            let k = (depth / 3.0).clamp(0.0, 1.0);
            let mix = |a: f32, b: f32| (a + (b - a) * k) as u8;
            mesh.set_point_color(
                id,
                Color::rgb(mix(44.0, 10.0), mix(52.0, 16.0), mix(46.0, 15.0)),
            )?;
            ids[(j + n) as usize * side + (i + n) as usize] = Some(id);
        }
    }
    let at = |i: i32, j: i32| ids[(j + n) as usize * side + (i + n) as usize];
    let mut any = false;
    for j in -n..n {
        for i in -n..n {
            if let (Some(a), Some(b), Some(c), Some(d)) =
                (at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j))
            {
                mesh.add_quad(a, b, c, d)?;
                any = true;
            }
        }
    }
    if !any {
        return Err(EngineError::InvalidValue(format!(
            "pool {}: no carved air at its level",
            pool.id
        )));
    }
    Ok(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encounters::EncountersFile;
    use solvane_areas::world::WorldMap;
    use solvane_areas::Area;
    use std::path::PathBuf;
    use std::sync::Arc;

    /// Every mob of every dungeon camp finds a floor near its camp's height
    /// (the game refuses to start otherwise).
    #[test]
    fn dungeon_camps_stand_on_floors() {
        let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
        let warrens: Vec<Arc<Warren>> = Warren::load_all(&data.join("dungeons"))
            .unwrap()
            .into_iter()
            .map(Arc::new)
            .collect();
        let patch = Arc::new(Area::load(&data.join("areas"), "suncoast_patch").unwrap());
        let c = Continent::new(WorldMap::load(&data, "veridia").unwrap(), Some(patch), 32.0)
            .with_dungeons(warrens.clone());
        let file = EncountersFile::load(&data.join("encounters.json")).unwrap();
        for w in &warrens {
            let camps = &file.maps.get(w.id()).expect("the dungeon has camps").camps;
            for camp in camps {
                let y = camp.y.expect("dungeon camps give a floor height");
                for m in &camp.mobs {
                    let (x, z) = (camp.at[0] + m.at[0], camp.at[1] + m.at[1]);
                    let f = camp_floor(&c, x, z, y).unwrap_or_else(|e| panic!("{}: {e}", camp.id));
                    assert!((f - y).abs() < 6.0, "{}: floor {f} far from {y}", camp.id);
                }
            }
        }
    }

    /// Every dungeon's dressing names props that exist, every piece placed
    /// in a chamber finds the chamber's floor, and the rules stand timber
    /// frames in the tunnels (in the air, on a floor).
    #[test]
    fn dungeon_dressing_finds_its_floors() {
        let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
        let props = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/props");
        for w in Warren::load_all(&data.join("dungeons")).unwrap() {
            let looks = DungeonLooks::load(&data.join("looks/dungeons"), w.id()).unwrap();
            let d = &looks.dressing;
            for (name, look) in &d.props {
                assert!(props.join(&look.file).exists(), "{name}: no {}", look.file);
            }
            for p in &d.places {
                assert!(d.props.contains_key(&p.prop), "no prop {:?}", p.prop);
                if let Some(c) = &p.chamber {
                    w.chamber_spot(c, p.at).unwrap();
                }
            }
            let frames = w.frame_spots();
            assert!(frames.len() >= 8, "{}: {} frames", w.id(), frames.len());
            for f in frames {
                assert!(
                    w.open([f.at[0], f.at[1] + 1.0, f.at[2]]) > 0.0,
                    "{f:?} in rock"
                );
            }
        }
    }
}
