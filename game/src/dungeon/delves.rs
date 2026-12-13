//! Cyclic mid-level delves in Engine and Host: prepares fitted masonry jamb
//! infill and `#373` dungeon props off the frame thread, installs authoritative
//! `BuiltCover` + `Mechanism` fixtures on the host, and syncs live portcullis,
//! progress-door, lever, key-shrine and reliquary visuals from host state.

use crate::host::{BuiltCover, Host, Mechanism};
use engine::masonry::{Architecture, Masonry};
use engine::prelude::*;
use engine::settlement::solids::SolidBox;
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::{DelvePlan, DoorwayFrame, FixtureKind, InfillBox, Warren};
use solvane_rules::inventory::{Goods, Thing};
use std::path::Path;
use std::sync::Arc;

const IRON: [u8; 3] = [69, 65, 58];
const BRASS: [u8; 3] = [224, 168, 62];
const RAISE_OPEN_M: f32 = 3.25;

/// Pure rules-side description of one delve's static cover and mechanisms.
/// Shared across the primary host, snapshot mirrors, and stand-in hosts.
#[derive(Clone)]
struct SiteRules {
    cover: BuiltCover,
    fixtures: Vec<FixtureRule>,
}

#[derive(Clone)]
enum FixtureRule {
    Grate {
        id: String,
        at: [f32; 3],
        yaw_deg: f32,
        width: f32,
        height: f32,
    },
    KeySource {
        id: String,
        at: [f32; 3],
        label: String,
        key_name: String,
    },
    ProgressDoor {
        id: String,
        at: [f32; 3],
        yaw_deg: f32,
        width: f32,
        height: f32,
        key_source_id: String,
        key_name: String,
    },
    BarredReturn {
        id: String,
        at: [f32; 3],
        yaw_deg: f32,
        width: f32,
        height: f32,
        lever: [f32; 3],
    },
    Reliquary {
        id: String,
        at: [f32; 3],
        reward_id: String,
        reward_name: String,
    },
}

/// Authoritative host rules for all active delves. Mutate only via
/// `DelveSetPlan::prepare` or `DelveRules::from_warrens`.
#[derive(Clone, Default)]
pub struct DelveRules {
    sites: Vec<SiteRules>,
}

fn infill_solid_box(b: &InfillBox) -> SolidBox {
    SolidBox {
        center: b.center.map(f64::from),
        half: b.half.map(f64::from),
        yaw_deg: f64::from(b.yaw_deg),
        pitch_deg: 0.0,
    }
}

impl DelveRules {
    /// Build host cover and mechanism rules directly from any slice of warrens
    /// (zero GPU/mesh/asset I/O; safe for `< 50 ms` headless tests).
    pub fn from_warrens(warrens: &[Arc<Warren>]) -> Self {
        let mut sites = Vec::new();
        for w in warrens {
            let Some(plan) = w.delve() else {
                continue;
            };
            sites.push(SiteRules::from_plan(plan));
        }
        Self { sites }
    }

    pub fn install(&self, host: &mut Host) -> Result<(), String> {
        for site in &self.sites {
            host.install_built_cover(site.cover.clone());
            for fx in &site.fixtures {
                host.install_mechanism(fx.to_mechanism())?;
            }
        }
        Ok(())
    }
}

impl SiteRules {
    fn from_plan(plan: &DelvePlan) -> Self {
        let solids: Vec<SolidBox> = plan.infill_boxes().iter().map(infill_solid_box).collect();
        let cover = BuiltCover::new(solids, plan.floor_y);
        let fixtures = plan
            .fixtures
            .iter()
            .map(|fx| match &fx.kind {
                FixtureKind::Grate { .. } => {
                    let (w, h) = fx.frame.as_ref().map_or((2.6, 3.1), DoorwayFrame::leaf_size);
                    FixtureRule::Grate {
                        id: fx.id.clone(),
                        at: fx.at,
                        yaw_deg: fx.yaw_deg,
                        width: w,
                        height: h,
                    }
                }
                FixtureKind::KeySource { label, key_name } => FixtureRule::KeySource {
                    id: fx.id.clone(),
                    at: fx.at,
                    label: label.clone(),
                    key_name: key_name.clone(),
                },
                FixtureKind::ProgressDoor {
                    key_source_id,
                    key_name,
                } => {
                    let (w, h) = fx.frame.as_ref().map_or((2.6, 3.1), DoorwayFrame::leaf_size);
                    FixtureRule::ProgressDoor {
                        id: fx.id.clone(),
                        at: fx.at,
                        yaw_deg: fx.yaw_deg,
                        width: w,
                        height: h,
                        key_source_id: key_source_id.clone(),
                        key_name: key_name.clone(),
                    }
                }
                FixtureKind::BarredReturn { lever } => {
                    let (w, h) = fx.frame.as_ref().map_or((2.6, 3.1), DoorwayFrame::leaf_size);
                    FixtureRule::BarredReturn {
                        id: fx.id.clone(),
                        at: fx.at,
                        yaw_deg: fx.yaw_deg,
                        width: w,
                        height: h,
                        lever: *lever,
                    }
                }
                FixtureKind::Reliquary {
                    reward_id,
                    reward_name,
                } => FixtureRule::Reliquary {
                    id: fx.id.clone(),
                    at: fx.at,
                    reward_id: reward_id.clone(),
                    reward_name: reward_name.clone(),
                },
            })
            .collect();
        Self { cover, fixtures }
    }
}

impl FixtureRule {
    fn to_mechanism(&self) -> Mechanism {
        match self {
            FixtureRule::Grate {
                id,
                at,
                yaw_deg,
                width,
                height,
            } => Mechanism::grate(id, *at, *yaw_deg, *width, *height),
            FixtureRule::KeySource {
                id,
                at,
                label,
                key_name,
            } => Mechanism::key_source(id, *at, label.clone(), key_name.clone()),
            FixtureRule::ProgressDoor {
                id,
                at,
                yaw_deg,
                width,
                height,
                key_source_id,
                key_name,
            } => Mechanism::progress_door(
                id,
                *at,
                *yaw_deg,
                *width,
                *height,
                key_source_id,
                key_name,
            ),
            FixtureRule::BarredReturn {
                id,
                at,
                yaw_deg,
                width,
                height,
                lever,
            } => Mechanism::barred(id, *at, *yaw_deg, *width, *height, *lever),
            FixtureRule::Reliquary {
                id,
                at,
                reward_id,
                reward_name,
            } => Mechanism::reliquary(
                id,
                *at,
                Thing::Goods(Goods {
                    id: reward_id.clone(),
                    name: reward_name.clone(),
                    kind: "relic".into(),
                    value: 45,
                    weight: 0.4,
                }),
            ),
        }
    }
}

struct PreparedFixture {
    id: String,
    at: Vec3,
    yaw_deg: f32,
    kind: PreparedFixtureKind,
}

enum PreparedFixtureKind {
    Grate {
        leaf_w: f32,
        leaf_h: f32,
    },
    KeySource,
    ProgressDoor {
        open_w: f32,
        open_h: f32,
        leaf_w: f32,
        leaf_h: f32,
    },
    BarredReturn {
        leaf_w: f32,
        leaf_h: f32,
        lever: Vec3,
    },
    Reliquary,
}

/// Off-thread prepared masonry jamb infill, `#373` dungeon props, and host rules.
pub struct DelveSetPlan {
    masonry: Vec<(PreparedMesh, Place)>,
    solids: Vec<(Place, Vec3)>,
    fixtures: Vec<PreparedFixture>,
    portcullis: PreparedMesh,
    cell_door: PreparedMesh,
    altar: PreparedMesh,
    reliquary_base: PreparedMesh,
    reliquary_lid: PreparedMesh,
    lever_mesh: PreparedMesh,
    key_relic: PreparedMesh,
    rules: DelveRules,
}

impl DelveSetPlan {
    /// Prepare masonry jambs, `#373` dungeon props, and host rules off the
    /// frame thread for every delve registered on `land`.
    pub fn prepare(land: &Continent, props_dir: &Path) -> EngineResult<Self> {
        let rules = DelveRules::from_warrens(&land.dungeons);
        let stone = TextureLayer::load(crate::land::textures_dir().join("concord_face"), 1.4)?;
        let cut = Masonry {
            course: [0.36, 0.52],
            block: [0.62, 1.15],
            depth: 0.14,
            chipped: 0.44,
            variation: 0.32,
            ..Default::default()
        };

        let mut masonry = Vec::new();
        let mut solids = Vec::new();
        let mut fixtures = Vec::new();
        let mut seed = 1401u32;

        for w in &land.dungeons {
            let Some(plan) = w.delve() else {
                continue;
            };
            for fx in &plan.fixtures {
                if let Some(frame) = &fx.frame {
                    for b in &frame.infill {
                        let size = Vec3::new(b.half[0] * 2.0, b.half[1] * 2.0, b.half[2] * 2.0);
                        let part = Architecture::slab(size, &cut, seed)?;
                        seed = seed.wrapping_add(1);
                        let mut mesh = part.into_mesh();
                        stone.apply_scaled(&mut mesh, 1.4)?;
                        mesh.set_growth(Growth {
                            moss: 0.42,
                            lichen: 0.24,
                            stains: 0.52,
                        })?;
                        let bottom_y = b.center[1] - b.half[1];
                        let mut pose = Place::new(b.center[0], bottom_y, b.center[2])
                            .with_yaw_deg(b.yaw_deg);
                        pose.tint = rgb(168, 178, 184);
                        masonry.push((mesh.prepare(), pose));
                        solids.push((
                            Place::new(b.center[0], b.center[1], b.center[2])
                                .with_yaw_deg(b.yaw_deg),
                            Vec3::from_array(b.half),
                        ));
                    }
                }
                let kind = match &fx.kind {
                    FixtureKind::Grate { .. } => {
                        let (leaf_w, leaf_h) = fx
                            .frame
                            .as_ref()
                            .map_or((2.6, 3.1), DoorwayFrame::leaf_size);
                        PreparedFixtureKind::Grate { leaf_w, leaf_h }
                    }
                    FixtureKind::KeySource { .. } => PreparedFixtureKind::KeySource,
                    FixtureKind::ProgressDoor { .. } => {
                        let f = fx.frame.as_ref();
                        let (leaf_w, leaf_h) = f.map_or((2.6, 3.1), DoorwayFrame::leaf_size);
                        PreparedFixtureKind::ProgressDoor {
                            open_w: f.map_or(2.5, |d| d.opening_width_m),
                            open_h: f.map_or(3.0, |d| d.opening_height_m),
                            leaf_w,
                            leaf_h,
                        }
                    }
                    FixtureKind::BarredReturn { lever } => {
                        let (leaf_w, leaf_h) = fx
                            .frame
                            .as_ref()
                            .map_or((2.6, 3.1), DoorwayFrame::leaf_size);
                        PreparedFixtureKind::BarredReturn {
                            leaf_w,
                            leaf_h,
                            lever: Vec3::from_array(*lever),
                        }
                    }
                    FixtureKind::Reliquary { .. } => PreparedFixtureKind::Reliquary,
                };
                fixtures.push(PreparedFixture {
                    id: fx.id.clone(),
                    at: Vec3::from_array(fx.at),
                    yaw_deg: fx.yaw_deg,
                    kind,
                });
            }
        }

        let load_prop = |rel: &str| -> EngineResult<PreparedMesh> {
            Ok(Model::load_with(props_dir.join(rel), props_dir, &EngineLimits::default())?
                .prepare())
        };
        let portcullis = load_prop("dungeon/prop_dungeon_portcullis.glb")?;
        let cell_door = load_prop("dungeon/prop_dungeon_cell_door.glb")?;
        let altar = load_prop("dungeon/prop_shrine_altar.glb")?;
        let reliquary_base = load_prop("dungeon/prop_shrine_reliquary_base.glb")?;
        let reliquary_lid = load_prop("dungeon/prop_shrine_reliquary_lid.glb")?;
        let lever_mesh = lever_geometry()?.prepare();
        let key_relic = key_marker_geometry()?.prepare();

        Ok(Self {
            masonry,
            solids,
            fixtures,
            portcullis,
            cell_door,
            altar,
            reliquary_base,
            reliquary_lid,
            lever_mesh,
            key_relic,
            rules,
        })
    }

    pub fn rules(&self) -> DelveRules {
        self.rules.clone()
    }

    pub fn spawn(self, world: &mut World, host: &Host) -> EngineResult<DelveSet> {
        for (mesh, place) in self.masonry {
            let lod = world.spawn_lod_prepared(vec![(mesh, 260.0)])?;
            world.set_lod_places(lod, &[place])?;
        }
        for (place, half) in self.solids {
            world.add_collider_box(place, half)?;
        }

        let mut synced = Vec::new();
        for fx in self.fixtures {
            let open = host.mechanism_open(&fx.id);
            match fx.kind {
                PreparedFixtureKind::Grate { leaf_w, leaf_h } => {
                    world.place_prepared(
                        self.portcullis.clone(),
                        Place::new(fx.at.x, fx.at.y, fx.at.z).with_yaw_deg(fx.yaw_deg),
                    )?;
                    world.add_collider_box(
                        Place::new(fx.at.x, fx.at.y + leaf_h * 0.5, fx.at.z)
                            .with_yaw_deg(fx.yaw_deg),
                        Vec3::new(leaf_w * 0.5, leaf_h * 0.5, Mechanism::HALF_DEPTH),
                    )?;
                }
                PreparedFixtureKind::KeySource => {
                    world.place_prepared(
                        self.altar.clone(),
                        Place::new(fx.at.x, fx.at.y, fx.at.z).with_yaw_deg(fx.yaw_deg),
                    )?;
                    world.add_collider_box(
                        Place::new(fx.at.x, fx.at.y + 0.6, fx.at.z).with_yaw_deg(fx.yaw_deg),
                        Vec3::new(0.75, 0.6, 0.4),
                    )?;
                    let marker = world.place_prepared(
                        self.key_relic.clone(),
                        key_marker_pose(fx.at, fx.yaw_deg, open),
                    )?;
                    synced.push(SyncedFixture {
                        id: fx.id,
                        open,
                        state: SyncState::KeySource {
                            at: fx.at,
                            yaw_deg: fx.yaw_deg,
                            marker,
                        },
                    });
                }
                PreparedFixtureKind::ProgressDoor {
                    open_w,
                    open_h,
                    leaf_w,
                    leaf_h,
                } => {
                    let blocker = world.spawn(Shape::box_at(
                        (0.0, 0.0, 0.0),
                        (0.02, 0.02, 0.02),
                        rgb(40, 42, 46),
                    )?);
                    world.set_place(blocker, blocker_pose(fx.at, fx.yaw_deg, leaf_h, open))?;
                    world.add_body(
                        blocker,
                        Body::kinematic().shape(BodyShape::Box(Vec3::new(
                            leaf_w * 0.5,
                            leaf_h * 0.5,
                            Mechanism::HALF_DEPTH,
                        ))),
                    )?;
                    let left = world.place_prepared(
                        self.cell_door.clone(),
                        door_leaf_pose(fx.at, fx.yaw_deg, open_w, open_h, -1.0, open),
                    )?;
                    let right = world.place_prepared(
                        self.cell_door.clone(),
                        door_leaf_pose(fx.at, fx.yaw_deg, open_w, open_h, 1.0, open),
                    )?;
                    synced.push(SyncedFixture {
                        id: fx.id,
                        open,
                        state: SyncState::ProgressDoor {
                            at: fx.at,
                            yaw_deg: fx.yaw_deg,
                            open_w,
                            open_h,
                            leaf_h,
                            blocker,
                            left,
                            right,
                        },
                    });
                }
                PreparedFixtureKind::BarredReturn {
                    leaf_w,
                    leaf_h,
                    lever,
                } => {
                    let blocker = world.spawn(Shape::box_at(
                        (0.0, 0.0, 0.0),
                        (0.02, 0.02, 0.02),
                        rgb(40, 42, 46),
                    )?);
                    world.set_place(blocker, blocker_pose(fx.at, fx.yaw_deg, leaf_h, open))?;
                    world.add_body(
                        blocker,
                        Body::kinematic().shape(BodyShape::Box(Vec3::new(
                            leaf_w * 0.5,
                            leaf_h * 0.5,
                            Mechanism::HALF_DEPTH,
                        ))),
                    )?;
                    let gate = world.place_prepared(
                        self.portcullis.clone(),
                        portcullis_pose(fx.at, fx.yaw_deg, open),
                    )?;
                    let lever_ent = world.place_prepared(
                        self.lever_mesh.clone(),
                        lever_pose(lever, fx.yaw_deg, open),
                    )?;
                    synced.push(SyncedFixture {
                        id: fx.id,
                        open,
                        state: SyncState::BarredReturn {
                            at: fx.at,
                            yaw_deg: fx.yaw_deg,
                            leaf_h,
                            lever,
                            blocker,
                            gate,
                            lever_ent,
                        },
                    });
                }
                PreparedFixtureKind::Reliquary => {
                    let plinth_h = 1.205;
                    world.place_prepared(
                        self.altar.clone(),
                        Place::new(fx.at.x, fx.at.y, fx.at.z).with_yaw_deg(fx.yaw_deg),
                    )?;
                    world.add_collider_box(
                        Place::new(fx.at.x, fx.at.y + 0.6, fx.at.z).with_yaw_deg(fx.yaw_deg),
                        Vec3::new(0.75, 0.6, 0.4),
                    )?;
                    let base_at = fx.at + Vec3::Y * plinth_h;
                    world.place_prepared(
                        self.reliquary_base.clone(),
                        Place::new(base_at.x, base_at.y, base_at.z).with_yaw_deg(fx.yaw_deg),
                    )?;
                    let lid = world.place_prepared(
                        self.reliquary_lid.clone(),
                        reliquary_lid_pose(base_at, fx.yaw_deg, open),
                    )?;
                    synced.push(SyncedFixture {
                        id: fx.id,
                        open,
                        state: SyncState::Reliquary {
                            base_at,
                            yaw_deg: fx.yaw_deg,
                            lid,
                        },
                    });
                }
            }
        }

        Ok(DelveSet { synced })
    }
}

struct SyncedFixture {
    id: String,
    open: bool,
    state: SyncState,
}

enum SyncState {
    KeySource {
        at: Vec3,
        yaw_deg: f32,
        marker: EntityId,
    },
    ProgressDoor {
        at: Vec3,
        yaw_deg: f32,
        open_w: f32,
        open_h: f32,
        leaf_h: f32,
        blocker: EntityId,
        left: EntityId,
        right: EntityId,
    },
    BarredReturn {
        at: Vec3,
        yaw_deg: f32,
        leaf_h: f32,
        lever: Vec3,
        blocker: EntityId,
        gate: EntityId,
        lever_ent: EntityId,
    },
    Reliquary {
        base_at: Vec3,
        yaw_deg: f32,
        lid: EntityId,
    },
}

/// Live delve visuals kept in sync with authoritative host `opened_fixtures`.
pub struct DelveSet {
    synced: Vec<SyncedFixture>,
}

impl DelveSet {
    pub fn sync(&mut self, world: &mut World, host: &Host) -> EngineResult<()> {
        for fx in &mut self.synced {
            let open = host.mechanism_open(&fx.id);
            if open == fx.open {
                continue;
            }
            match fx.state {
                SyncState::KeySource {
                    at,
                    yaw_deg,
                    marker,
                } => {
                    world.set_place(marker, key_marker_pose(at, yaw_deg, open))?;
                }
                SyncState::ProgressDoor {
                    at,
                    yaw_deg,
                    open_w,
                    open_h,
                    leaf_h,
                    blocker,
                    left,
                    right,
                } => {
                    world.set_place(blocker, blocker_pose(at, yaw_deg, leaf_h, open))?;
                    world.set_place(left, door_leaf_pose(at, yaw_deg, open_w, open_h, -1.0, open))?;
                    world.set_place(right, door_leaf_pose(at, yaw_deg, open_w, open_h, 1.0, open))?;
                }
                SyncState::BarredReturn {
                    at,
                    yaw_deg,
                    leaf_h,
                    lever,
                    blocker,
                    gate,
                    lever_ent,
                } => {
                    world.set_place(blocker, blocker_pose(at, yaw_deg, leaf_h, open))?;
                    world.set_place(gate, portcullis_pose(at, yaw_deg, open))?;
                    world.set_place(lever_ent, lever_pose(lever, yaw_deg, open))?;
                }
                SyncState::Reliquary {
                    base_at,
                    yaw_deg,
                    lid,
                } => {
                    world.set_place(lid, reliquary_lid_pose(base_at, yaw_deg, open))?;
                }
            }
            fx.open = open;
        }
        Ok(())
    }
}

fn blocker_pose(at: Vec3, yaw_deg: f32, leaf_h: f32, open: bool) -> Place {
    let y = at.y + leaf_h * 0.5 + if open { RAISE_OPEN_M } else { 0.0 };
    Place::new(at.x, y, at.z).with_yaw_deg(yaw_deg)
}

fn portcullis_pose(at: Vec3, yaw_deg: f32, open: bool) -> Place {
    let y = at.y + if open { RAISE_OPEN_M } else { 0.0 };
    Place::new(at.x, y, at.z).with_yaw_deg(yaw_deg)
}

fn door_leaf_pose(
    at: Vec3,
    yaw_deg: f32,
    open_w: f32,
    open_h: f32,
    side: f32,
    open: bool,
) -> Place {
    // Each `prop_dungeon_cell_door.glb` is 1.041 m wide x 2.0 m tall.
    let half_w = open_w * 0.5;
    let sx = half_w / 1.041;
    let sy = open_h / 2.0;
    let rot = Quat::from_rotation_y(yaw_deg.to_radians());
    let hinge = at + rot * Vec3::X * (side * half_w);
    let leaf_yaw = yaw_deg + if open { -side * 95.0 } else { 0.0 };
    let center =
        hinge + Quat::from_rotation_y(leaf_yaw.to_radians()) * Vec3::X * (-side * half_w * 0.5);
    Place::new(center.x, center.y, center.z)
        .with_yaw_deg(leaf_yaw)
        .with_stretch(Vec3::new(sx, sy, 1.35))
}

fn lever_pose(lever: Vec3, yaw_deg: f32, open: bool) -> Place {
    Place::new(lever.x, lever.y + 1.15, lever.z)
        .with_yaw_deg(yaw_deg)
        .with_pitch_deg(if open { 135.0 } else { 45.0 })
}

fn key_marker_pose(at: Vec3, yaw_deg: f32, taken: bool) -> Place {
    // Sink cleanly inside the solid altar plinth once claimed.
    let y = at.y + if taken { 0.2 } else { 1.24 };
    Place::new(at.x, y, at.z)
        .with_yaw_deg(yaw_deg)
        .with_scale(if taken { 0.05 } else { 1.0 })
}

fn reliquary_lid_pose(base_at: Vec3, yaw_deg: f32, open: bool) -> Place {
    Place::new(base_at.x, base_at.y + 0.29, base_at.z)
        .with_yaw_deg(yaw_deg)
        .with_pitch_deg(if open { -95.0 } else { 0.0 })
}

fn lever_geometry() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    m.add_box(
        [0.0, 0.26, 0.0],
        [0.09, 0.6, 0.09],
        rgb(IRON[0], IRON[1], IRON[2]),
    )?;
    m.append_translated(
        &Mesh::ball(Vec3::ZERO, 0.135, rgb(BRASS[0], BRASS[1], BRASS[2]))?,
        Vec3::Y * 0.6,
    )?;
    Ok(m)
}

fn key_marker_geometry() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let gold = rgb(BRASS[0], BRASS[1], BRASS[2]);
    m.add_box([0.0, 0.08, 0.0], [0.34, 0.06, 0.08], gold)?;
    m.add_box([0.14, 0.08, 0.07], [0.06, 0.06, 0.1], gold)?;
    m.append_translated(&Mesh::ball(Vec3::ZERO, 0.09, gold)?, Vec3::new(-0.18, 0.08, 0.0))?;
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::Intent;
    use solvane_rules::fight::{Pos, Space};
    use solvane_rules::Rules;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    /// Headless carved-rock space matching `LandSpace::sees` for a single Warren.
    struct WarrenSpace {
        warren: Arc<Warren>,
    }

    impl Space for WarrenSpace {
        fn ground_y(&self, p: Pos) -> f32 {
            self.warren
                .floor_below([p[0], p[1] + 1.5, p[2]], 4.0)
                .unwrap_or(p[1])
        }

        fn distance(&self, a: Pos, b: Pos) -> f32 {
            ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
        }

        fn sees(&self, a: Pos, b: Pos) -> bool {
            let ea = [a[0], a[1] + 1.5, a[2]];
            let eb = [b[0], b[1] + 1.5, b[2]];
            self.warren.clear_line(ea, eb)
        }
    }

    fn rules() -> &'static Rules {
        static RULES: OnceLock<Rules> = OnceLock::new();
        RULES.get_or_init(|| {
            Rules::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data")).unwrap()
        })
    }

    /// Real collision, sight and reach geometry proof on the actual seeded
    /// `amber_weir_cistern` Warren + masonry jamb infill + Host mechanisms.
    #[test]
    fn weir_sluice_cistern_real_collision_sight_and_reach_geometry_proof() {
        let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
        let warrens: Vec<Arc<Warren>> =
            Warren::delves_flat(&data.join("world/veridia/delves.json"), 55.0)
                .unwrap()
                .into_iter()
                .map(Arc::new)
                .collect();
        let cistern = warrens[0].clone();
        let plan = cistern.delve().expect("cistern delve plan");
        let delve_rules = DelveRules::from_warrens(&warrens);

        let mut host = Host::new(
            rules(),
            WarrenSpace {
                warren: cistern.clone(),
            },
            "Weir-Sluice Cistern",
            vec![],
        );
        delve_rules.install(&mut host).unwrap();

        let grate = plan.fixture("amber_weir_cistern/grate_0").unwrap();
        let key_src = plan.fixture("amber_weir_cistern/key_source_0").unwrap();
        let door = plan.fixture("amber_weir_cistern/keyed_door_0").unwrap();
        let ret = plan.fixture("amber_weir_cistern/barred_return_0").unwrap();
        let reliq = plan.fixture("amber_weir_cistern/climax_reliquary").unwrap();
        let FixtureKind::BarredReturn { lever } = ret.kind else {
            panic!("expected barred return lever");
        };

        let (gs, gc) = grate.yaw_deg.to_radians().sin_cos();
        let grate_offset = |u: f32, v: f32| -> Pos {
            [
                grate.at[0] + u * gc + v * gs,
                grate.at[1],
                grate.at[2] + v * gc - u * gs,
            ]
        };

        let r0_center = plan.rooms[0].center;
        let r4_center = plan.rooms[4].center;
        let ada = host.join("Ada", r0_center, plan.yaw_deg);
        let bea = host.join("Bea", r4_center, (plan.yaw_deg + 180.0).rem_euclid(360.0));
        let u_ada = host.player(ada).unwrap().unit;
        let u_bea = host.player(bea).unwrap().unit;

        // 1. Sight from room_0 straight through the 2.5 m grate into room_4 PASSES.
        assert!(
            host.fight().sees(u_ada, u_bea),
            "player in room_0 must see straight through the seen-goal grate into room_4"
        );
        assert!(cistern.clear_line(
            [r0_center[0], r0_center[1] + 1.5, r0_center[2]],
            [r4_center[0], r4_center[1] + 1.5, r4_center[2]],
        ));

        // 2. Sight through the left/right masonry jamb infill piers is BLOCKED.
        for side in [-1.8f32, 1.8] {
            let p_out = grate_offset(side, -2.0);
            let p_in = grate_offset(side, 2.0);
            host.put_player(ada, p_out, grate.yaw_deg);
            host.put_player(bea, p_in, grate.yaw_deg);
            assert!(
                !host.fight().sees(u_ada, u_bea),
                "masonry jamb infill at lateral {side} m must block sight"
            );
        }

        // 3. Crossing through the grate AND flanking through the jamb infill is BLOCKED.
        for lateral in [0.0f32, -1.0, 1.0, -1.45, 1.45, -2.0, 2.0] {
            let start = grate_offset(lateral, -1.5);
            let goal = grate_offset(lateral, 1.5);
            assert_ne!(
                host.route_steer(u_ada, start, goal),
                goal,
                "crossing across grate/jamb at lateral {lateral} m must be blocked"
            );
        }

        // 4. Reaching through the bars to interact with a fixture right behind
        // the grate (within LOOT_RANGE_M) OR with the grate itself is BLOCKED.
        let behind_grate = grate_offset(0.0, 1.0);
        host.install_mechanism(Mechanism::chest(
            "test/behind_grate_probe",
            behind_grate,
            Thing::Goods(Goods {
                id: "probe".into(),
                name: "Probe".into(),
                kind: "quest".into(),
                value: 0,
                weight: 0.0,
            }),
        ))
        .unwrap();
        host.put_player(ada, grate_offset(0.0, -1.0), grate.yaw_deg);
        assert_eq!(host.near_mechanism(ada), None, "cannot prompt or reach through grate bars");
        host.apply_intent(ada, Intent::Interact(grate.id.clone()));
        host.apply_intent(ada, Intent::Interact("test/behind_grate_probe".into()));
        assert!(!host.mechanism_open(&grate.id));
        assert!(!host.mechanism_open("test/behind_grate_probe"));

        // 5. Walking the long route reaches the key source cleanly and records progress.
        host.put_player(ada, [key_src.at[0], key_src.at[1], key_src.at[2]], 0.0);
        assert_eq!(host.near_mechanism(ada), Some(key_src.id.as_str()));
        host.apply_intent(ada, Intent::Interact(key_src.id.clone()));
        assert!(host.mechanism_open(&key_src.id));

        // 6. Progress door blocks sight and crossing while locked, opens once with key.
        let (ds, dc) = door.yaw_deg.to_radians().sin_cos();
        let door_outside = [door.at[0] - ds * 1.4, door.at[1], door.at[2] - dc * 1.4];
        let door_inside = [door.at[0] + ds * 1.4, door.at[1], door.at[2] + dc * 1.4];
        host.put_player(ada, door_outside, door.yaw_deg);
        host.put_player(bea, door_inside, door.yaw_deg);
        assert!(!host.fight().sees(u_ada, u_bea), "closed progress door blocks sight");
        assert_ne!(
            host.route_steer(u_ada, door_outside, door_inside),
            door_inside,
            "closed progress door blocks crossing"
        );
        assert_eq!(host.mechanism_hint(ada), Some("Unlock door"));
        host.apply_intent(ada, Intent::Interact(door.id.clone()));
        assert!(host.mechanism_open(&door.id));
        assert!(host.fight().sees(u_ada, u_bea), "opened progress door admits sight");
        assert_eq!(
            host.route_steer(u_ada, door_outside, door_inside),
            door_inside,
            "opened progress door admits crossing"
        );

        // 7. Climax reliquary in room_4 is reachable and claims reward once.
        host.put_player(ada, reliq.at, 0.0);
        assert_eq!(host.near_mechanism(ada), Some(reliq.id.as_str()));
        host.apply_intent(ada, Intent::Interact(reliq.id.clone()));
        assert!(host.mechanism_open(&reliq.id));

        // 8. Barred return rejects outside interact and opens from the inside lever.
        let (rs, rc) = ret.yaw_deg.to_radians().sin_cos();
        let ret_outside = [ret.at[0] - rs * 1.4, ret.at[1], ret.at[2] - rc * 1.4];
        let ret_inside = [ret.at[0] + rs * 1.4, ret.at[1], ret.at[2] + rc * 1.4];
        host.put_player(ada, ret_outside, ret.yaw_deg);
        assert_eq!(host.near_mechanism(ada), None, "cannot pull barred return from outside");
        host.apply_intent(ada, Intent::Interact(ret.id.clone()));
        assert!(!host.mechanism_open(&ret.id));
        assert_ne!(
            host.route_steer(u_ada, ret_inside, ret_outside),
            ret_outside,
            "closed barred return blocks crossing"
        );

        host.put_player(ada, lever, ret.yaw_deg);
        assert_eq!(host.mechanism_hint(ada), Some("Pull lever"));
        host.apply_intent(ada, Intent::Interact(ret.id.clone()));
        assert!(host.mechanism_open(&ret.id));
        assert_eq!(
            host.route_steer(u_ada, ret_inside, ret_outside),
            ret_outside,
            "opened barred return allows direct shortcut back to room_0"
        );
    }

    #[test]
    fn delve_dressing_recipe_resolves_and_all_props_exist() {
        let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
        let delves = Warren::delves_flat(&data.join("world/veridia/delves.json"), 55.0).unwrap();
        let cistern = &delves[0];
        let looks = crate::dungeon::DungeonLooks::for_warren(
            &data.join("looks/dungeons"),
            cistern,
        )
        .unwrap();
        let props_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/props");
        for (name, look) in &looks.dressing.props {
            let rel = if look.file.is_empty() {
                crate::dungeon::hollow::prop_path(name).unwrap()
            } else {
                look.file.as_str()
            };
            assert!(
                props_dir.join(rel).is_file(),
                "missing delve prop {name}: {rel}"
            );
        }
        // Also verify every #373 prop loaded by DelveSetPlan exists on disk.
        for rel in [
            "dungeon/prop_dungeon_portcullis.glb",
            "dungeon/prop_dungeon_cell_door.glb",
            "dungeon/prop_shrine_altar.glb",
            "dungeon/prop_shrine_reliquary_base.glb",
            "dungeon/prop_shrine_reliquary_lid.glb",
        ] {
            assert!(props_dir.join(rel).is_file(), "missing delve prop {rel}");
        }
    }

    #[test]
    #[ignore = "slow: loads real Veridia continent and verifies Weir-Sluice Cistern on live terrain"]
    fn real_map_weir_sluice_cistern_survey() {
        let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data");
        let area = crate::land::game_area().unwrap();
        let land = crate::land::game_continent(&data, area, 8.0).unwrap();
        let cistern = land
            .dungeons
            .iter()
            .find(|w| w.id() == "amber_weir_cistern")
            .expect("amber_weir_cistern loaded on Veridia");
        let plan = cistern.delve().expect("delve plan");
        let errs = solvane_areas::dungeon::validate_geometry(cistern, plan, |x, z| {
            cistern.shape_height(x, z, land.height(x, z))
        });
        assert!(errs.is_empty(), "live terrain errors: {errs:?}");
    }
}
