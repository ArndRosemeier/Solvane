//! The estate's roofed buildings, drawn by Engine's town builder so they
//! match the riverland towns' walls, windows and roofs: the gate lodge, the
//! stables, the coach house, the chapel and the standing part of the house.
//! Closed for now: each is solid up to its eaves. The house is the first to
//! open in a later pass.
use super::{Footprint, Site, CHAPEL, COACH_HOUSE, HOUSE, LODGE, STABLES};
use engine::prelude::*;
use engine::settlement::building::{building_mesh_with, BuildingMat, BuildingMesh};
use engine::settlement::draw::{engine_mesh, engine_mesh_grown, split_by_mat};
use engine::settlement::rng::Rng;
use engine::settlement::town::{
    make_building, BuildingKind, RoofCover, RoofKind, TownBuilding, TownSite, WallKind,
};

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
        pitch: 1.0,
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
        kind: BuildingKind::House,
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

/// Draw the buildings (one batch per material) and add their solids.
pub(super) fn build(
    site: Site,
    pieces: &mut Vec<(PreparedMesh, Place)>,
    solids: &mut Vec<(Place, Vec3)>,
) -> EngineResult<()> {
    let height = |u: f64, v: f64| f64::from(site.level(u as f32, v as f32));
    let mut town = TownSite::new(0x7407_9a11, 0., 0., 1., &height);
    town.culture.stones = vec![[150, 155, 158], [142, 147, 150], [160, 163, 164]];
    town.culture.ashlar = true;
    // Upper storeys in the same weathered limestone, never a coloured wash.
    town.culture.washes = vec![[150, 155, 158], [142, 147, 150]];
    let mut rng = Rng::new(0x7407_9a11);
    let mut all = BuildingMesh::default();
    for (i, spec) in SPECS.iter().enumerate() {
        let b = building(i, spec, &town, &mut rng);
        all.append(&building_mesh_with(&b, [0.; 3], true, true));
        // Closed: a box from the footing to the eaves.
        let eaves = b.floors as f64 * b.floor_h;
        let (lo, hi) = (b.ground_y, b.floor_y + eaves);
        let c = site.point(b.cx as f32, ((lo + hi) * 0.5) as f32, b.cz as f32);
        let yaw = site.yaw() - (b.angle.to_degrees() as f32);
        solids.push((
            Place::new(c.x, c.y, c.z).with_yaw_deg(yaw),
            Vec3::new(b.hu as f32, ((hi - lo) * 0.5) as f32, b.hv as f32),
        ));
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
                    lichen: 0.08,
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
    Ok(())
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
    b.floor_h = if spec.floors > 1 { 4.2 } else { 3.8 };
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
    b
}

