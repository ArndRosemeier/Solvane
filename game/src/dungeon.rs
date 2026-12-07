//! Dungeons in Engine: the warren's lights and dressing, and the looks file
//! (`data/looks/dungeons/<id>.json`). The rock itself is the land's: the
//! streamed voxel ground takes the warren out of its density (land.rs).

use crate::host::DoorEnd;
use engine::prelude::*;
use serde::Deserialize;
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::{LightKind, LightSpot, Pool, Warren};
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
    fn lamp(&self, at: Vec3, flicker: f32) -> Lamp {
        let [r, g, b] = self.color;
        Lamp::point(at, rgb(r, g, b), self.strength, self.reach_m).flicker(flicker)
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

/// How far under the land's top a walker's feet are before it counts as
/// inside the land (in a cave), m.
const UNDER_LAND_M: f32 = 2.0;

/// True when `p` lies under the land's top: in a dungeon's carved air.
pub fn under_land(continent: &Continent, p: Vec3) -> bool {
    p.y < continent.height(p.x, p.z) - UNDER_LAND_M
}

/// The ground a walker at `p` stands on: the land, or a dungeon's floor
/// under it when `p` is in the dungeon's carved air under the land.
pub fn ground_under(continent: &Continent, p: Vec3) -> f32 {
    let land = continent.height(p.x, p.z);
    if !under_land(continent, p) {
        return land;
    }
    continent
        .dungeon_at(p.x, p.z)
        .and_then(|w| w.floor_below([p.x, p.y + 1.0, p.z], 8.0))
        .unwrap_or(land)
}

/// What a dungeon put into Engine.
pub struct DungeonShown {
    pub lamps: Vec<LampId>,
    pub entities: Vec<EntityId>,
}

/// Lights the warren by its rules (torches, braziers, fires) and puts a
/// simple body under each flame.
pub fn spawn_dungeon(
    world: &mut World,
    warren: &Warren,
    lights: &Lights,
) -> EngineResult<DungeonShown> {
    let mut shown = DungeonShown {
        lamps: vec![],
        entities: vec![],
    };
    let wood = rgb(58, 40, 26);
    let iron = rgb(46, 44, 42);
    let glow = |e: f32| SurfaceMaterial {
        emission: e,
        ..SurfaceMaterial::DEFAULT
    };
    for (k, s) in warren.light_spots().iter().enumerate() {
        let LightSpot { at, yaw_deg, kind } = *s;
        let p = Vec3::from_array(at);
        let flicker = 0.35 + (k % 5) as f32 * 0.05;
        match kind {
            LightKind::Torch => {
                // A stick leaning out of the wall, the flame on its end.
                let mut stick =
                    Shape::cylinder((0.0, -0.35, -0.12), (0.0, 0.94, 0.34), 0.035, 0.75, 6, wood)?;
                let mut head = Shape::ball((0.0, 0.0, 0.0), 0.09, rgb(255, 170, 80))?;
                head.set_surface_material(glow(4.0));
                stick.append_translated(&head, Vec3::ZERO)?;
                let e = world.place(stick, Place::new(p.x, p.y, p.z).with_yaw_deg(yaw_deg))?;
                shown.entities.push(e);
                let lamp = lights.torch.lamp(p + Vec3::Y * 0.15, flicker);
                shown.lamps.push(world.add_lamp(lamp)?);
            }
            LightKind::Brazier => {
                let mut bowl = Shape::cylinder((0.0, 0.45, 0.0), Vec3::Y, 0.06, 0.9, 6, iron)?;
                bowl.append_translated(
                    &Shape::cylinder((0.0, 0.0, 0.0), Vec3::Y, 0.42, 0.22, 10, iron)?,
                    Vec3::new(0.0, 0.95, 0.0),
                )?;
                let mut coals =
                    Shape::cylinder((0.0, 0.0, 0.0), Vec3::Y, 0.36, 0.06, 10, rgb(255, 120, 40))?;
                coals.set_surface_material(glow(3.0));
                bowl.append_translated(&coals, Vec3::new(0.0, 1.08, 0.0))?;
                let e = world.place(bowl, Place::new(p.x, p.y, p.z))?;
                shown.entities.push(e);
                let lamp = lights
                    .brazier
                    .lamp(p + Vec3::Y * 1.5, flicker)
                    .shadows(k % 3 == 0);
                shown.lamps.push(world.add_lamp(lamp)?);
            }
            LightKind::Fire => {
                let mut ring =
                    Shape::cylinder((0.0, 0.08, 0.0), Vec3::Y, 0.7, 0.16, 12, rgb(90, 86, 80))?;
                let mut coals =
                    Shape::cylinder((0.0, 0.0, 0.0), Vec3::Y, 0.5, 0.05, 10, rgb(255, 120, 40))?;
                coals.set_surface_material(glow(3.0));
                ring.append_translated(&coals, Vec3::new(0.0, 0.17, 0.0))?;
                let e = world.place(ring, Place::new(p.x, p.y, p.z))?;
                shown.entities.push(e);
                let lamp = lights.fire.lamp(p + Vec3::Y * 0.9, flicker).shadows(true);
                shown.lamps.push(world.add_lamp(lamp)?);
            }
        }
    }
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

    /// In a cave the ground is the cave's floor, not the land far above
    /// (the camera and the game's checks go by it); on the land it is the land.
    #[test]
    fn the_ground_in_a_cave_is_its_floor() {
        let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
        let warrens: Vec<Arc<Warren>> = Warren::load_all(&data.join("dungeons"))
            .unwrap()
            .into_iter()
            .map(Arc::new)
            .collect();
        let c = Continent::new(WorldMap::load(&data, "veridia").unwrap(), None, 32.0)
            .with_dungeons(warrens.clone());
        let file = EncountersFile::load(&data.join("encounters.json")).unwrap();
        let mut deep = 0;
        for w in &warrens {
            for camp in &file.maps[w.id()].camps {
                let (x, z) = (camp.at[0], camp.at[1]);
                let y = camp.y.unwrap();
                let Ok(floor) = camp_floor(&c, x, z, y) else {
                    continue;
                };
                let feet = Vec3::new(x, floor, z);
                let land = c.height(x, z);
                if under_land(&c, feet) {
                    deep += 1;
                    let g = ground_under(&c, feet);
                    assert!(
                        (g - floor).abs() < 0.3,
                        "{}: ground {g}, floor {floor}",
                        camp.id
                    );
                    assert!(
                        g < land - 1.5,
                        "{}: the cave's floor lies under the land",
                        camp.id
                    );
                } else {
                    assert_eq!(ground_under(&c, feet), land, "{}", camp.id);
                }
            }
        }
        assert!(deep >= 3, "only {deep} camps lie under the land");
        // High over the land the ground is still the land.
        let p = Vec3::new(0.0, 5000.0, 0.0);
        assert_eq!(ground_under(&c, p), c.height(0.0, 0.0));
    }
}
