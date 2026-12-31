//! The estate's roofed buildings, drawn by Engine's town builder so they
//! match the riverland towns' walls, windows and roofs: the gate lodge, the
//! stables, the coach house, the chapel and the standing part of the house.
//! One furnished plan per house feeds drawing, physical collision and cover.
use super::{Footprint, Site, CHAPEL, COACH_HOUSE, HOUSE, LODGE, STABLES};
use engine::prelude::*;
use engine::settlement::building::{open_building_mesh, BuildingMat, BuildingMesh};
use engine::settlement::draw::{engine_mesh, engine_mesh_grown, split_by_mat};
use engine::settlement::draw::{DAYLIGHT_GLOW_CHANNEL, INSIDE_NEAR, INSIDE_PANE_GLOW};
use engine::settlement::interior::{
    interior_lamps, interior_mesh, plan_interior, InteriorFixture, InteriorFixtureKind as K,
    InteriorPlan, InteriorUse,
};
use engine::settlement::rng::Rng;
use engine::settlement::solids::append_open_building_solids;
use engine::settlement::town::{
    make_building, BuildingKind, RoofCover, RoofFall, RoofKind, Ruin, TownBuilding, TownSite,
    WallKind,
};
use solvane_base::flat;

struct Spec {
    at: Footprint,
    kind: BuildingKind,
    floors: i64,
    pitch: f64,
    wall: WallKind,
    cover: RoofCover,
    ridge_along_u: bool,
}

const SPECS: [Spec; 5] = [
    Spec {
        at: LODGE,
        kind: BuildingKind::Cottage,
        floors: 1,
        pitch: 0.8,
        wall: WallKind::Stone,
        cover: RoofCover::Slate,
        ridge_along_u: true,
    },
    Spec {
        at: STABLES,
        kind: BuildingKind::Stable,
        floors: 1,
        pitch: 0.75,
        wall: WallKind::Stone,
        cover: RoofCover::Slate,
        ridge_along_u: true,
    },
    Spec {
        at: COACH_HOUSE,
        kind: BuildingKind::Barn,
        floors: 1,
        pitch: 0.9,
        wall: WallKind::Stone,
        cover: RoofCover::Slate,
        ridge_along_u: true,
    },
    Spec {
        at: CHAPEL,
        kind: BuildingKind::Temple,
        floors: 1,
        pitch: 1.35,
        wall: WallKind::Stone,
        cover: RoofCover::Slate,
        ridge_along_u: false,
    },
    Spec {
        at: HOUSE,
        kind: BuildingKind::Hall,
        floors: 3,
        pitch: 0.95,
        wall: WallKind::Stone,
        cover: RoofCover::Slate,
        ridge_along_u: true,
    },
];

#[derive(Default, engine_shelf::Keep)]
pub(super) struct Rooms {
    pieces: Vec<(PreparedMesh, Place)>,
    lamps: Vec<Lamp>,
}

impl Rooms {
    pub(super) fn spawn(self, world: &mut World) -> EngineResult<()> {
        for (mesh, place) in self.pieces {
            let lod = world.spawn_lod_prepared(vec![(mesh, INSIDE_NEAR)])?;
            world.set_lod_places(lod, &[place])?;
        }
        for lamp in self.lamps {
            world.add_lamp(lamp)?;
        }
        Ok(())
    }

    fn furnish(&mut self, site: Site, b: &TownBuilding, plan: &InteriorPlan) -> EngineResult<()> {
        // Keep the near meshes local to their own house. The gate can be
        // over a hundred metres from the player standing inside the manor.
        let origin = [b.cx, b.floor_y, b.cz];
        let place = site.place(b.cx as f32, b.floor_y as f32, b.cz as f32, 0.);
        let inside = interior_mesh(plan, b, origin, true);
        for part in split_by_mat(&inside) {
            let Some(&mat) = part.mat.first() else {
                continue;
            };
            let mut mesh = engine_mesh_grown(&part, mat, Growth::default())?;
            if mat == BuildingMat::Glass {
                mesh.set_surface_material(
                    SurfaceMaterial {
                        emission: INSIDE_PANE_GLOW,
                        ..SurfaceMaterial::DEFAULT
                    }
                    .on_glow_channel(DAYLIGHT_GLOW_CHANNEL),
                );
            } else {
                // Engine bakes indirect window light into the interior tint.
                // Keep a little of it visible even deep under a shadowed roof.
                mesh.set_surface_material(SurfaceMaterial {
                    emission: 0.16,
                    ..mesh.surface_material()
                });
            }
            self.pieces.push((mesh.prepare(), place));
        }
        // A broken line of lanterns across the long rooms. Reuse the
        // actual ceiling hooks, including those shifted out of stairwells.
        let lights = interior_lamps(plan);
        let mut panes = Mesh::new();
        let cold = matches!(b.kind, BuildingKind::Hall | BuildingKind::Temple);
        let tint = if cold {
            rgb(157, 208, 235)
        } else {
            rgb(255, 189, 112)
        };
        let (power, range) = if b.kind == BuildingKind::Temple {
            (26., 9.)
        } else {
            (11., 7.)
        };
        for (k, floor) in plan.storeys.iter().enumerate() {
            let at = plan
                .stairs
                .iter()
                .find(|s| s.storey == k)
                .map_or(floor.entry, |s| [s.a, s.b]);
            let mut lit = Vec::new();
            let mut hook = |a: f64, v: f64| {
                let distance = |p: &[f64; 3]| (p[0] - a).hypot(p[2] - v);
                if let Some((_, pos)) = lights
                    .iter()
                    .filter(|(level, _)| *level == k)
                    .min_by(|(_, a), (_, b)| distance(a).total_cmp(&distance(b)))
                {
                    if !lit.contains(pos) {
                        lit.push(*pos);
                    }
                }
            };
            hook(at[0], at[1]);
            if b.hu > 7. {
                let pairs = (b.hu / 8.) as i32;
                for j in -pairs..=pairs {
                    hook(j as f64 * 9., 0.);
                }
            }
            if b.hv > 7. {
                hook(0., -b.hv * 0.65);
                hook(0., b.hv * 0.65);
            }
            for [a, h, v] in lit {
                let p = crate::towns::in_building(b, a, floor.y + h, v);
                panes.add_box(
                    p - Vec3::from_array(origin.map(|v| v as f32)),
                    [0.16, 0.274, 0.16],
                    tint,
                )?;
                self.lamps.push(
                    Lamp::point(site.point(p.x, p.y - 0.21, p.z), tint, power, range)
                        .shadows(false)
                        .flicker(if cold { 0.025 } else { 0.065 }),
                );
            }
        }
        if panes.point_count() > 0 {
            panes.set_surface_material(SurfaceMaterial {
                emission: 2.4,
                ..SurfaceMaterial::GLOWING
            });
            self.pieces.push((panes.prepare(), place));
        }
        Ok(())
    }
}

/// The roofed buildings' floors, for the bodies the game moves itself
/// (mobs, pets): every storey less its holes, and every flight between
/// them. Heights in world metres; positions in the estate's frame.
pub(crate) struct Floors {
    site: Site,
    houses: Vec<HouseFloors>,
}

struct HouseFloors {
    b: TownBuilding,
    plan: InteriorPlan,
}

impl HouseFloors {
    /// (a, b) in the building's frame of the estate point (u, v).
    fn local(&self, u: f64, v: f64) -> (f64, f64) {
        let (du, dv) = (u - self.b.cx, v - self.b.cz);
        let (ux, uz) = (self.b.angle.cos(), self.b.angle.sin());
        (du * ux + dv * uz, du * self.b.vx + dv * self.b.vz)
    }

    /// Every floor under (a, b) above the building's floor: the storeys
    /// not open there, and a flight's slope.
    fn heights(&self, a: f64, b: f64) -> Vec<f64> {
        let mut out = vec![];
        for (k, st) in self.plan.storeys.iter().enumerate() {
            let inside = |q: &InteriorFixture| {
                (a - q.a).abs() < q.w / 2. && (b - q.b).abs() < q.d / 2.
            };
            let open = self.plan.fixtures.iter().any(|f| {
                f.storey == k && matches!(f.kind, K::Well | K::Fallen) && inside(f)
            });
            if a > st.a0 && a < st.a1 && b > st.b0 && b < st.b1 && !open {
                out.push(st.y);
            }
        }
        for s in &self.plan.stairs {
            let run = s.steps as f64 * s.tread;
            let along = (a - s.a) * s.da + (b - s.b) * s.db;
            let across = (a - s.a) * -s.db + (b - s.b) * s.da;
            if (0.0..=run).contains(&along) && across.abs() <= s.w / 2. {
                out.push(self.plan.storeys[s.storey].y + along / run * s.steps as f64 * s.riser);
            }
        }
        out
    }
}

fn house_floors() -> Vec<HouseFloors> {
    buildings()
        .into_iter()
        .map(|b| HouseFloors {
            plan: layout(&b),
            b,
        })
        .collect()
}

/// The floor under estate (u, v) for feet at `y`, all heights over the
/// gate: the highest built floor not above the knees, else the lowest.
fn floor_in(houses: &[HouseFloors], [u, y, v]: [f64; 3]) -> Option<f64> {
    houses.iter().find_map(|h| {
        let (a, b) = h.local(u, v);
        let all: Vec<f64> = h.heights(a, b).into_iter().map(|f| h.b.floor_y + f).collect();
        all.iter()
            .copied()
            .filter(|&f| f <= y + 0.75)
            .reduce(f64::max)
            .or_else(|| all.iter().copied().reduce(f64::min))
    })
}

impl Floors {
    pub(crate) fn new(estate: solvane_areas::continent::thornwall::Estate) -> Self {
        Self {
            site: Site(estate),
            houses: house_floors(),
        }
    }

    /// The floor a body whose feet are at `y` stands on at world (x, z):
    /// the highest built floor not above its knees, else the lowest one.
    /// None outside the roofed buildings.
    pub(crate) fn floor(&self, [x, y, z]: [f32; 3]) -> Option<f32> {
        let [u, v] = self.site.0.local(x, z);
        let base = self.site.0.floor();
        let at = [u.into(), f64::from(y - base), v.into()];
        floor_in(&self.houses, at).map(|f| base + f as f32)
    }

    /// The manor's upper storeys (world floor height) and the holes in
    /// each (stair wells, where the roof fell through): a body walking
    /// there must keep out of them. Boxes as Engine's solids.
    pub(crate) fn manor_storeys(&self) -> Vec<(f32, Vec<(Place, Vec3)>)> {
        let base = self.site.0.floor();
        let Some(h) = self.houses.iter().find(|h| h.b.kind == BuildingKind::Hall) else {
            return vec![];
        };
        let (b, plan) = (&h.b, &h.plan);
        (1..plan.storeys.len())
            .map(|k| {
                let y = plan.storeys[k].y;
                let holes = plan
                    .fixtures
                    .iter()
                    .filter(|f| f.storey == k && matches!(f.kind, K::Well | K::Fallen))
                    .map(|f| {
                        // As Engine turns a building's boxes (solids::yaw_of).
                        let c = crate::towns::in_building(b, f.a, y + 0.1, f.b);
                        let yaw = flat::yaw_of([b.vx, b.vz]) as f32;
                        let place = self.site.place(c.x, c.y, c.z, yaw);
                        (place, Vec3::new(f.w as f32 / 2., 0.35, f.d as f32 / 2.))
                    })
                    .collect();
                (base + (b.floor_y + y) as f32, holes)
            })
            .collect()
    }
}

/// The estate's roofed buildings, in its frame (heights over the gate).
fn buildings() -> Vec<TownBuilding> {
    use solvane_areas::continent::thornwall::level;
    let height = |u: f64, v: f64| f64::from(level([u as f32, v as f32]));
    let mut town = TownSite::new(0x7407_9a11, 0., 0., 1., &height);
    town.culture.stones = vec![[150, 155, 158], [142, 147, 150], [160, 163, 164]];
    town.culture.ashlar = true;
    // Upper storeys in the same weathered limestone, never a coloured wash.
    town.culture.washes = vec![[150, 155, 158], [142, 147, 150]];
    let mut rng = Rng::new(0x7407_9a11);
    SPECS
        .iter()
        .enumerate()
        .map(|(i, spec)| building(i, spec, &town, &mut rng))
        .collect()
}

/// Draw the shells in shared material batches and keep the rooms nearby.
pub(super) fn build(
    site: Site,
    pieces: &mut Vec<(PreparedMesh, Place)>,
    solids: &mut Vec<(Place, Vec3)>,
) -> EngineResult<Rooms> {
    let mut all = BuildingMesh::default();
    let mut rooms = Rooms::default();
    let mut boxes = Vec::new();
    for b in buildings() {
        let plan = layout(&b);
        all.append(&open_building_mesh(&b, [0.; 3], true, false));
        rooms.furnish(site, &b, &plan)?;
        append_open_building_solids(&b, &plan, &mut boxes);
    }
    for block in boxes {
        let [u, y, v] = block.center.map(|c| c as f32);
        let place = site
            .place(u, y, v, block.yaw_deg as f32)
            .with_pitch_deg(-block.pitch_deg as f32);
        solids.push((place, Vec3::from_array(block.half.map(|h| h as f32))));
    }
    let pose = site.place(0., 0., 0., 0.);
    for part in split_by_mat(&all) {
        let Some(&mat) = part.mat.first() else {
            continue;
        };
        // Abandoned: no lamplight behind the panes.
        let mut mesh = if mat == BuildingMat::Ashlar {
            // The same weathering as the ruins' walls: the towns' full stains
            // turn this limestone brown.
            engine_mesh_grown(
                &part,
                mat,
                Growth {
                    moss: 0.2,
                    lichen: 0.025,
                    stains: 0.25,
                },
            )?
        } else {
            engine_mesh(&part, mat, 0.85)?
        };
        if mat == BuildingMat::Glass {
            mesh.set_surface_material(SurfaceMaterial {
                roughness: 0.12,
                ..SurfaceMaterial::DEFAULT
            });
        }
        pieces.push((mesh.prepare(), pose));
    }
    Ok(rooms)
}

// The town planner leaves working barns empty. Dress the sides, keeping
// the central cartway open. All additions join the same collision plan.
fn layout(b: &TownBuilding) -> InteriorPlan {
    let mut plan = plan_interior(b, InteriorUse::Own);
    // The town planner provides household beds even in a chapel. Keep
    // them at the lodge and in the private chambers alone.
    // These are abandoned buildings. Discard the townsfolk's activity
    // spots and routes before moving the furniture they reference.
    plan.spots.clear();
    plan.routes.clear();
    plan.fixtures.retain(|f| match b.kind {
        BuildingKind::Hall if f.storey < 2 => {
            !matches!(f.kind, K::Table | K::Bench | K::Bed | K::Chest)
        }
        BuildingKind::Temple => !matches!(f.kind, K::Bed | K::Chest),
        _ => true,
    });
    let mut add = |storey, kind, a: f64, depth: f64, w: f64, d: f64, h| {
        if plan.fixtures.iter().any(|f| {
            let gap = if kind == K::Partition && f.kind == K::Partition {
                0.
            } else {
                0.12
            };
            f.storey == storey
                && (f.a - a).abs() < (w + f.w) * 0.5 + gap
                && (f.b - depth).abs() < (d + f.d) * 0.5 + gap
        }) {
            return;
        }
        plan.fixtures.push(InteriorFixture {
            kind,
            storey,
            a,
            b: depth,
            w,
            d,
            h,
        });
    };
    if b.kind == BuildingKind::Hall {
        add(2, K::Partition, 0., 5.6, 0.18, 7.98, 4.);
    }
    for side in [-1., 1.] {
        match b.kind {
            BuildingKind::Stable => {
                for j in 0..4 {
                    let a = side * (3.2 + j as f64 * 3.2);
                    add(0, K::Rail, a, 2.45, 0.14, 3.45, 1.33);
                    add(0, K::Tub, a + side * 1.35, 3.35, 1.25, 0.8, 0.64);
                    add(
                        0,
                        if j % 2 == 0 { K::Barrel } else { K::Sack },
                        a,
                        -3.35,
                        0.74,
                        0.74,
                        1.,
                    );
                }
            }
            BuildingKind::Barn => {
                let a = 5.7 * side;
                add(0, K::Workbench, a, 3.55, 3.6, 0.9, 0.96);
                add(0, K::Chest, a, -2.8, 1.55, 0.82, 0.9);
                add(0, K::Woodpile, 7.8 * side, 0., 0.88, 3., 1.);
                for j in 0..3 {
                    add(0, K::Barrel, side * (3.45 + j as f64), 2., 0.72, 0.72, 0.93);
                }
            }
            BuildingKind::Hall => {
                // A formal supper left laid, with an aisle through the
                // middle and room to pass the ends of the benches.
                for j in 0..3 {
                    let a = side * (4.3 + 4.05 * j as f64);
                    add(0, K::Table, a, 0., 3.65, 1.32, 0.83);
                    for v in [-1.22, 1.22] {
                        add(0, K::Bench, a, v, 3.25, 0.46, 0.48);
                    }
                }
                // An open gallery above the hall. Bays along the back
                // wall leave a continuous route between opposing stairs.
                for j in 0..3 {
                    let a = side * (4.6 + j as f64 * 5.7);
                    add(1, K::Shelf, a, 8.95, 4.25, 0.62, 2.45);
                    add(1, K::RoundTable, a, 3.7, 1.5, 1.5, 0.76);
                    add(1, K::Chair, a - 1.26, 3.7, 0.72, 0.78, 1.1);
                    add(1, K::Chair, a + 1.26, 3.7, 0.72, 0.78, 1.1);
                }
                // Private chambers on the top floor behind a screen.
                // The two-metre gaps between panels form the doors.
                add(2, K::Partition, side * 6.5, 1.5, 12.8, 0.18, 4.);
                add(2, K::Partition, side * 18.2, 1.5, 6.6, 0.18, 4.);
                add(2, K::Chest, side * 19.3, 8.9, 1.6, 0.78, 0.84);
                add(2, K::Basin, side * 16.8, 8.8, 0.91, 0.91, 0.88);
                add(2, K::Table, side * 7., 6., 3., 1.25, 0.79);
                add(2, K::Bench, side * 7., 4.8, 2.7, 0.5, 0.5);
                add(2, K::Shelf, side * 4., 8.95, 3.2, 0.64, 2.);
                for j in 0..4 {
                    add(
                        0,
                        K::Shelf,
                        side * (3.4 + 3.45 * j as f64),
                        8.95,
                        2.95,
                        0.6,
                        2.2,
                    );
                }
            }
            _ => {}
        }
    }
    plan
}

fn building(i: usize, spec: &Spec, town: &TownSite, rng: &mut Rng) -> TownBuilding {
    let f = spec.at;
    // v points away from the door into the building; u along its front.
    let (vx, vz) = (-f64::from(f.door[0]), -f64::from(f.door[1]));
    let (ux, uz) = (vz, -vx);
    let mut b = make_building(
        i,
        spec.kind,
        f.at[0].into(),
        f.at[1].into(),
        ux,
        uz,
        vx,
        vz,
        f.hu.into(),
        f.hv.into(),
        false,
        true,
        false,
        i as i64,
        town,
        rng,
    );
    b.floors = spec.floors;
    b.floor_h = match spec.kind {
        // The lodge's tall opening admits a walker even on the diagonal
        // half-metre navigation grid. The chapel already has a raised
        // portico (+25 cm), so give it a lower foundation.
        BuildingKind::Cottage => 4.65,
        BuildingKind::Temple => {
            b.floor_y = b.ground_y + 0.05;
            6.4
        }
        BuildingKind::Hall => 4.2,
        _ => 3.8,
    };
    b.pitch = spec.pitch;
    b.wall = spec.wall;
    b.cover = spec.cover;
    b.roof = RoofKind::Gable;
    b.ridge_along_u = spec.ridge_along_u;
    b.style.ashlar = true;
    b.style.stone = Some([156, 160, 162]);
    b.style.stone_base = true;
    b.style.no_jetty = true;
    b.style.shutters = Some(0.5);
    b.style.paint = Some([70, 78, 64]);
    // Never `heavy`: that lays dwarves' dark basalt, not limestone.
    b.style.heavy = false;
    b.style.ruin = Some(ruin(spec.kind));
    b
}

/// Decades empty: worn and littered everywhere, the coach house least (the
/// highwaymen keep it), and the manor's roof fallen in over the front of
/// the great hall, through both upper floors. The hole keeps clear of the
/// stairs at both ends and of the chambers' partitions (b 1.5).
fn ruin(kind: BuildingKind) -> Ruin {
    let decay = match kind {
        BuildingKind::Hall => 0.85,
        BuildingKind::Temple => 0.7,
        BuildingKind::Cottage => 0.6,
        BuildingKind::Stable => 0.5,
        _ => 0.35,
    };
    let fall = (kind == BuildingKind::Hall).then_some(RoofFall {
        a: 9.0,
        b: -3.75,
        ha: 3.0,
        hb: 2.75,
        floors: 2,
    });
    Ruin { decay, fall }
}

#[test]
#[ignore = "slow: build Thornwall and walk six thresholds and both manor stairs"]
fn the_estate_can_be_entered_and_left_on_foot() {
    use crate::land;
    let data = solvane_base::repo::data();
    let land = land::game_continent(&data, land::game_area().unwrap(), 8.).unwrap();
    let site = Site(land.estate().unwrap());
    let estate = super::Plan::prepare(&land).unwrap();
    let rules = estate.rules();
    let mut world = World::new();
    estate.spawn(&mut world).unwrap();
    fn round_trip(world: &mut World, path: &[Vec3]) {
        let from = path[0];
        let me = world.spawn_pivot(Place::new(from.x, from.y + 0.07, from.z));
        world.add_character(me, Character::default()).unwrap();
        let feet = |world: &World| world.world_transform(me).unwrap().w_axis.truncate();
        for &goal in path.iter().skip(1).chain(path.iter().rev().skip(1)) {
            for _ in 0..900 {
                let mut d = goal - feet(world);
                d.y = 0.;
                if d.length() < 0.12 {
                    break;
                }
                world.walk(me, d.normalize() * 3.2).unwrap();
                world.tick_physics(1. / 60.);
            }
            world.walk(me, Vec3::ZERO).unwrap();
            for _ in 0..12 {
                world.tick_physics(1. / 60.);
            }
            let reached = feet(world);
            assert!(
                goal.distance(reached) < 0.27,
                "from {from:?}, stopped at {reached:?} going to {goal:?}"
            );
        }
        world.despawn(me);
    }

    let threshold = |world: &mut World, outer: Vec3, inner: Vec3| {
        // Terrain tiles stream in during play. Sample the flat approach
        // from the continent and supply the same ground to the controller.
        let y = land.height(outer.x, outer.z);
        assert!((outer.y - y).abs() < 0.02);
        world
            .add_collider_box(
                Place::new(outer.x, y - 0.25, outer.z),
                Vec3::new(6., 0.25, 6.),
            )
            .unwrap();
        assert!(
            rules.cover.test_path(outer, inner).is_some(),
            "no route {outer:?} to {inner:?}"
        );
        let eye = Vec3::Y * 1.5;
        assert!(
            !rules.cover.blocks(outer + eye, inner + eye),
            "no sight {outer:?} to {inner:?}"
        );
    };
    for b in buildings() {
        let plan = layout(&b);
        let at = |a, y, v| {
            let p = crate::towns::in_building(&b, a, y, v);
            site.point(p.x, p.y, p.z)
        };
        let outer = at(0., b.ground_y - b.floor_y, -b.hv - 4.);
        let inner = at(0., plan.storeys[0].y, -b.hv + 1.6);
        threshold(&mut world, outer, inner);
        assert_eq!(plan.stairs.len() + 1, b.floors as usize);
        if b.kind == BuildingKind::Hall {
            assert_eq!(
                plan.fixtures
                    .iter()
                    .filter(|f| f.kind == K::Partition && f.storey == 2)
                    .count(),
                5
            );
        }
        let mut path = vec![outer, inner];
        // Actually reach the stairs from the door and cross the gallery
        // between flights round the fallen floor, without teleporting past a piece of furniture.
        for stair in plan.stairs {
            let y = plan.storeys[stair.storey].y;
            let turn = stair.a - stair.a.signum() * 2.;
            if stair.storey > 0 {
                // Along the back of the gallery: the roof fell through its front.
                path.push(at(-turn, y, 1.3));
                path.push(at(turn, y, 1.3));
            }
            path.push(at(turn, y, if stair.storey == 0 { -6. } else { -2. }));
            path.push(at(turn, y, stair.b - 0.54));
            path.push(at(stair.a, y, stair.b - 0.54));
            let run = stair.tread * stair.steps as f64 + 0.82;
            path.push(at(
                stair.a + stair.da * run,
                plan.storeys[stair.storey + 1].y,
                stair.b + stair.db * run,
            ));
        }
        round_trip(&mut world, &path);
    }

    let ([u, v], _) = super::ORANGERY;
    let centre = site
        .place(u, site.level(u, v), v, super::ORANGERY_DOOR_YAW)
        .to_matrix();
    let approach = |d| centre.transform_point3(Vec3::Z * d);
    threshold(&mut world, approach(10.), approach(5.));
    round_trip(&mut world, &[approach(10.), approach(5.)]);
}

#[test]
#[ignore = "slow: 100 to 180 ms on a cloud container (2026-12-20)"]
fn every_manor_storey_is_haunted_and_its_mobs_stand_on_a_whole_floor() {
    let data = solvane_base::repo::data();
    let file = crate::encounters::EncountersFile::load(&data.join("encounters.json")).unwrap();
    let houses = house_floors();
    let manor = houses.iter().find(|h| h.b.kind == BuildingKind::Hall).unwrap();
    let mut haunted = vec![false; manor.plan.storeys.len()];
    for camp in file.maps["thornwall_estate"].camps.iter().filter(|c| c.crew.is_none()) {
        let Some(y) = camp.y else { continue };
        for mob in &camp.mobs {
            let [u, v] = [camp.at[0] + mob.at[0], camp.at[1] + mob.at[1]].map(f64::from);
            let y = f64::from(y);
            let floor = floor_in(&houses, [u, y, v]).unwrap_or(f64::NAN);
            assert!((floor - y).abs() < 0.3, "{} stands at {y}, its floor is {floor}", camp.id);
            let (a, b) = manor.local(u, v);
            let k = manor
                .plan
                .storeys
                .iter()
                .position(|s| (manor.b.floor_y + s.y - y).abs() < 0.3)
                .unwrap();
            haunted[k] = true;
            for f in manor.plan.fixtures.iter().filter(|f| f.storey == k) {
                let clear = if f.kind == K::Wreck { 2.0 } else { 0.3 };
                let inside = (a - f.a).abs() < f.w / 2. + clear && (b - f.b).abs() < f.d / 2. + clear;
                assert!(!inside, "{} stands in a {:?}", camp.id, f.kind);
            }
        }
    }
    assert_eq!(haunted, vec![true; haunted.len()], "a storey of the manor stands empty");
}

/// Both crews walk their rounds past walls, hedges, the fountain and the furniture, never through
/// them, and never far round about.
#[test]
#[ignore = "slow: builds the continent and the estate"]
fn everybody_of_the_estate_can_walk_their_round() {
    use crate::land;
    use solvane_base::flat;
    let data = solvane_base::repo::data();
    let land = land::game_continent(&data, land::game_area().unwrap(), 8.).unwrap();
    let rules = super::Plan::prepare(&land).unwrap().rules();
    let file = crate::encounters::EncountersFile::load(&data.join("encounters.json")).unwrap();
    let mut faults = vec![];
    let mut walk = |who: &str, a: [f32; 3], b: [f32; 3]| {
        let way = rules.cover.test_path(a.into(), b.into());
        let mut at = [a[0], a[2]];
        let long: f32 = way.iter().flatten().map(|p| flat::dist(std::mem::replace(&mut at, *p), *p)).sum();
        let straight = flat::dist(a, b);
        if way.is_none() || long > straight * 1.5 + 2. {
            let [from, to] = [a, b].map(|p| rules.site.0.local(p[0], p[2]).map(|x| x.round()));
            faults.push(format!("{who}: {from:?} to {to:?}, {straight:.0} m, walks {long:.0} m"));
        }
        for p in [a, b] {
            let [u, v] = rules.site.0.local(p[0], p[2]);
            let floor = floor_in(&house_floors(), [u, p[1] - rules.site.0.floor(), v].map(f64::from));
            let ground = floor.unwrap_or(f64::from(rules.site.level(u, v)));
            if (ground - f64::from(p[1] - rules.site.0.floor())).abs() > 0.3 {
                faults.push(format!("{who}: [{u:.0}, {v:.0}] is at {ground:.2}, not {:.2}", p[1] - rules.site.0.floor()));
            }
        }
    };
    let map = &file.maps[super::SITE];
    for crew in &map.crews {
        for pair in &crew.pairs {
            walk(&pair.id, crew.home.at, pair.round[0]);
            for leg in pair.round.windows(2) {
                walk(&pair.id, leg[0], leg[1]);
            }
        }
    }
    for camp in rules.population_sources(&file).iter().filter(|c| c.crew.is_none()) {
        let y = |p: [f32; 2]| {
            let [u, v] = rules.site.0.local(p[0], p[1]);
            rules.site.0.floor() + rules.site.level(u, v)
        };
        let Some(route) = camp.patrol.as_ref().map(|p| &p.route) else { continue };
        for leg in route.windows(2) {
            let [a, b] = [leg[0], leg[1]].map(|p| [camp.at[0] + p[0], camp.at[1] + p[1]]);
            walk(&camp.id, [a[0], y(a), a[1]], [b[0], y(b), b[1]]);
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
