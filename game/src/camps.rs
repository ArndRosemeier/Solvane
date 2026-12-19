//! Mob camps that are places (`encounters.json` / `life_camps.rs`: a camp with
//! a `site`) and map outposts share a single [`CampPlan`] layout.
//!
//! - [`plan`] / [`plans`] lay out every camp stage's spots, trodden earth,
//!   clearing radius, fires, solids, and props (pure, deterministic).
//! - [`spawn`] settles the camp's mobs onto its spots (Engine-free).
//! - [`CampGrounds`] wears trodden ground bare and keeps wild scatter off the
//!   camp's clearing (tight `~5.5 m` for `bandit_hide` so surrounding cover stays lush).
//! - [`block`] blocks walkers from fires, tents, scaffolds, crates, and parapets.
//! - [`prepare`] builds the geometry on a worker. [`PreparedCamps::spawn`]
//!   places it and the land loader's prepared props in the world.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::encounters::{Camp, CampSite, CreatureLooks};
use crate::habitat_pockets::HABITAT_PROP_FILES;
use crate::host::{Host, LifeLook, Mob, Spot};
use crate::nav::WalkMap;
use crate::pockets::POCKET_PROP_FILES;
use engine::prelude::*;
use engine::settlement::camp::{
    plan_bivouac, BivouacSite, CampPlan as EngineCampPlan, CampSolid, CampSpot, CampSpotKind,
};
use engine::settlement::draw::{prepare_camp, spawn_camp_solids, PreparedCamp};
use solvane_areas::noise;
use solvane_rules::world_rules::SpotKind;

#[path = "encampment.rs"]
mod encampment;
mod outposts;
mod fieldwork;

/// How weathered a bivouac's wood and hides look (0 new .. 1 old).
const AGE: f32 = 0.45;
/// Trees and rocks keep this far outside a camp's own ground (m).
const CLEAR_M: f32 = 2.5;
/// Camp posts have one footprint for spot fitting, pathfinding and collision.
fn post(s: &CampSolid) -> Solid {
    Solid::post(s.foot.map(|v| v as f32), s.radius as f32, s.height as f32)
}

/// One camp fire / brazier / lantern light in a planned camp.
#[derive(Clone, Copy, Debug)]
pub struct CampFire {
    pub pos: Vec3,
    pub flames: bool,
    pub flame_scale: f32,
    pub smoke_scale: f32,
    pub intensity: f32,
    pub range: f32,
}

/// One placed `.glb` or Engine-model prop in a non-bivouac camp stage.
#[derive(Clone, Copy, Debug)]
pub struct CampProp {
    /// Key into `HABITAT_PROP_FILES` / `POCKET_PROP_FILES`, or `"__log"` / `"__parapet"`.
    pub key: &'static str,
    pub place: Place,
}

/// Canonical layout for encounter camps, village camps and permanent outposts.
#[derive(Clone, Debug)]
pub struct CampPlan {
    /// Centre (x, z) in world metres.
    pub centre: [f64; 2],
    /// Radius used for patrol clearance & camp bounds (m).
    pub radius: f64,
    /// Clearing radius for wild trees/rocks (`clear` adds `CLEAR_M` to this).
    pub own_radius: f64,
    /// Spots where camp mobs sit, sleep, guard, cook, chant, or stand.
    /// Mutate only via CampPlan::fit_spots before publication.
    spots: Vec<CampSpot>,
    /// Ground worn bare by feet: circles `(x, z, radius_m)`.
    pub trodden: Vec<[f64; 3]>,
    /// How much of the trodden ground is wet mud, not dry earth: 0 dry ..
    /// 1 all mud (a camp in a bog).
    pub mud: f32,
    /// Fires, braziers, and lantern lights.
    pub fires: Vec<CampFire>,
    /// Walk-blocking solids (used by both `WalkMap` and Engine `World::add_solids`).
    solids: Vec<CampSolid>,
    /// Additional props and fittings, including attachments to Engine bivouacs.
    pub props: Vec<CampProp>,
    /// Underlying Engine bivouac plan when the stage is `Bivouac`.
    bivouac: Option<Arc<EngineCampPlan>>,
}

/// Local `(lx, lz)` -> world `(x, z)` for a camp at `centre` oriented by `yaw_deg`
/// (0 faces +Z, 90 faces +X).
#[inline]
fn camp_world(centre: [f32; 2], yaw_deg: f32, lx: f32, lz: f32) -> (f32, f32) {
    let (sn, cs) = yaw_deg.to_radians().sin_cos();
    (centre[0] + lx * cs + lz * sn, centre[1] - lx * sn + lz * cs)
}

/// Faction-specific banner tint (sRGB) for `prop_camp_banner.glb`.
fn faction_tint(faction: Option<&str>) -> Color {
    match faction.unwrap_or("") {
        f if f.contains("redjaw") || f.contains("blood") => rgb(188, 56, 44),
        f if f.contains("bandit") || f.contains("briar") || f.contains("cliff") => rgb(142, 62, 46),
        f if f.contains("valenport") || f.contains("crown") || f.contains("yeoman") => {
            rgb(62, 108, 178)
        }
        f if f.contains("oakhaven") || f.contains("warden") || f.contains("march") => {
            rgb(72, 132, 74)
        }
        f if f.contains("amber") || f.contains("gold") => rgb(198, 152, 54),
        f if f.contains("iron_tusk") => rgb(158, 58, 38),
        _ => rgb(176, 138, 86),
    }
}

fn is_redjaw_watch(camp: &Camp, faction: Option<&str>, region: Option<&str>) -> bool {
    if faction.is_some_and(|f| f.contains("redjaw") || f.contains("gnoll"))
        || camp.name.to_lowercase().contains("redjaw")
        || camp.mobs.iter().any(|m| m.creature.contains("redjaw"))
    {
        return true;
    }
    if faction.is_none() {
        return matches!(
            region,
            Some("oakhaven_the_pineward_march" | "the_amber_riverlands" | "duskhollow_fen")
        );
    }
    false
}

/// The plan of `camp`'s site on ground `height`; `None` for a camp that is
/// no place.
pub fn plan(camp: &Camp, height: &(dyn Fn(f64, f64) -> f64 + Sync)) -> Option<CampPlan> {
    let at = camp.at;
    let h_at = |x: f32, z: f32| height(x as f64, z as f64) as f32;
    let make_spot = |kind: CampSpotKind, lx: f32, lz: f32, yaw_deg: f32, rel_yaw: f32| {
        let (x, z) = camp_world(at, yaw_deg, lx, lz);
        let y = h_at(x, z);
        CampSpot {
            kind,
            x: x as f64,
            z: z as f64,
            y: y as f64,
            yaw: (yaw_deg + rel_yaw).to_radians() as f64,
        }
    };

    let mut plan = match camp.site.as_ref()? {
        CampSite::Bivouac {
            seed,
            shelters,
            totem,
            stones,
            mark,
        } => {
            let mut site = BivouacSite::new(*seed, at[0] as f64, at[1] as f64, *shelters, height);
            site.totem = *totem;
            site.stones = *stones;
            let bp = plan_bivouac(&site);
            let reach = bp
                .pieces
                .iter()
                .map(|q| (q.x - bp.centre[0]).hypot(q.z - bp.centre[1]))
                .fold(bp.radius, f64::max);
            let fires = bp
                .fires()
                .into_iter()
                .map(|f| CampFire {
                    pos: Vec3::new(f[0] as f32, f[1] as f32, f[2] as f32),
                    flames: true,
                    flame_scale: 0.45,
                    smoke_scale: 0.5,
                    intensity: 7.0,
                    range: 11.0,
                })
                .collect();
            let solids = bp.solids();
            Some(CampPlan {
                centre: bp.centre,
                radius: bp.radius,
                own_radius: reach,
                spots: bp.spots.clone(),
                trodden: bp.trodden.clone(),
                mud: 0.0,
                fires,
                solids,
                props: fieldwork::marks(&bp, *mark),
                bivouac: Some(Arc::new(bp)),
            })
        }

        // Hidden camp tucked inside a copse, thicket, or gully: tight clearing
        // (~5.5 m including CLEAR_M) so surrounding cover stays lush.
        CampSite::BanditHide {
            seed,
            shelters,
            yaw_deg,
            ..
        } => {
            bandit_hide_plan(at, seed, shelters, yaw_deg, &h_at, &make_spot)
        }

        // Flat roadside patrol rest pad: campfire ring, 1-2 canvas tents,
        // supplies, and faction-tinted banner.
        CampSite::Waycamp {
            seed,
            shelters,
            yaw_deg,
            faction,
        } => {
            waycamp_plan(at, seed, shelters, yaw_deg, faction, &h_at, &make_spot)
        }

        // Perched lookout overlooking a road or pass:
        // - Redjaw / frontier wood: gnoll scaffold + brazier + banner/warning post
        // - Crags / downs / human factions: low stone parapet arc + waypost lantern
        //   + faction banner + campfire ring
        CampSite::WatchPost {
            seed,
            yaw_deg,
            faction,
            region,
        } => {
            watch_post_plan(camp, at, seed, yaw_deg, faction, region, &h_at, &make_spot)
        }

        // A caravan stop that is a village of the map (encampment.rs).
        CampSite::Caravan { seed, yaw_deg, .. } => {
            Some(encampment::caravan(at, *yaw_deg, *seed, &h_at))
        }
        // A fortified watch-camp that is a village of the map (encampment.rs).
        CampSite::WatchCamp { seed, yaw_deg, .. } => {
            Some(encampment::watch_camp(at, *yaw_deg, *seed, &h_at))
        }
        // A drowned village that is a village of the map (encampment.rs).
        CampSite::SunkenVillage { seed, yaw_deg, .. } => {
            Some(encampment::sunken_village(at, *yaw_deg, *seed, &h_at))
        }
    }?;
    plan.fit_spots(height);
    Some(plan)
}

/// A hidden camp in a copse, thicket or gully: a tight clearing, so the cover round it stays lush.
fn bandit_hide_plan(
    at: [f32; 2],
    seed: &u32,
    shelters: &usize,
    yaw_deg: &f32,
    h_at: &dyn Fn(f32, f32) -> f32,
    make_spot: &dyn Fn(CampSpotKind, f32, f32, f32, f32) -> CampSpot,
) -> Option<CampPlan> {
    let yaw = *yaw_deg;
    let mut props = Vec::new();
    let mut solids = Vec::new();
    let mut spots = Vec::new();
    let mut trodden = Vec::new();

    // Central low-smoke campfire ring.
    let fy = h_at(at[0], at[1]);
    props.push(CampProp {
        key: "campfire_ring",
        place: Place::new(at[0], fy - 0.04, at[1]).with_yaw_deg(yaw),
    });
    solids.push(CampSolid {
        foot: [at[0] as f64, fy as f64, at[1] as f64],
        radius: 0.78,
        height: 0.85,
    });
    trodden.push([at[0] as f64, at[1] as f64, 3.8]);
    let fires = vec![CampFire {
        pos: Vec3::new(at[0], fy + 0.24, at[1]),
        flames: true,
        flame_scale: 0.30,
        smoke_scale: 0.20, // low smoke!
        intensity: 5.2,
        range: 9.0,
    }];

    // 1-2 canvas tents pitched in the back half (-Z local), facing the fire.
    let n_tents = (*shelters).clamp(1, 2);
    let tent_coords: &[(f32, f32, f32)] = if n_tents == 1 {
        &[(-0.6, -2.9, 12.0)]
    } else {
        &[(-1.8, -2.7, 26.0), (1.9, -2.5, -28.0)]
    };
    for &(lx, lz, rel_yaw) in tent_coords {
        let (tx, tz) = camp_world(at, yaw, lx, lz);
        let ty = h_at(tx, tz);
        let tyaw = (yaw + rel_yaw).rem_euclid(360.0);
        props.push(CampProp {
            key: "tent_canvas",
            place: Place::new(tx, ty - 0.05, tz).with_yaw_deg(tyaw),
        });
        solids.push(CampSolid {
            foot: [tx as f64, ty as f64, tz as f64],
            radius: 1.15,
            height: 1.4,
        });
        trodden.push([tx as f64, tz as f64, 2.2]);
        // Sleep spot at the tent mouth.
        spots.push(make_spot(
            CampSpotKind::Sleep,
            lx * 0.65,
            lz + 1.45,
            yaw,
            rel_yaw,
        ));
    }

    // Stacked crates & barrels tucked beside the tent.
    let supply_side = if seed & 1 == 0 { 1.0f32 } else { -1.0 };
    for (key, lx, lz, dy, sc, r_yaw) in [
        ("crate_prop", supply_side * 2.1, -0.7, 0.0, 1.05, 18.0),
        ("crate_prop", supply_side * 2.15, -0.65, 0.56, 0.88, 42.0),
        ("barrel", supply_side * 2.45, -1.4, 0.0, 1.0, 0.0),
    ] {
        let (px, pz) = camp_world(at, yaw, lx, lz);
        let py = h_at(px, pz) + dy - 0.03;
        props.push(CampProp {
            key,
            place: Place::new(px, py, pz)
                .with_yaw_deg((yaw + r_yaw).rem_euclid(360.0))
                .with_scale(sc),
        });
    }
    let (sx, sz) = camp_world(at, yaw, supply_side * 2.25, -1.0);
    solids.push(CampSolid {
        foot: [sx as f64, h_at(sx, sz) as f64, sz as f64],
        radius: 0.85,
        height: 1.1,
    });

    // Log seat beside the fire + sitting / cooking / lookout spots.
    let seat_side = -supply_side;
    let (lx, lz) = camp_world(at, yaw, seat_side * 2.0, 0.3);
    let ly = h_at(lx, lz);
    props.push(CampProp {
        key: "__log",
        place: Place::new(lx, ly + 0.14, lz)
            .with_yaw_deg((yaw + 85.0).rem_euclid(360.0))
            .with_stretch(Vec3::new(0.46, 0.68, 0.68)),
    });
    solids.push(CampSolid {
        foot: [lx as f64, ly as f64, lz as f64],
        radius: 0.55,
        height: 0.5,
    });

    spots.push(make_spot(
        CampSpotKind::Sit,
        seat_side * 1.45,
        0.35,
        yaw,
        if seat_side > 0.0 { 270.0 } else { 90.0 },
    ));
    spots.push(make_spot(CampSpotKind::Cook, 0.0, -1.35, yaw, 0.0));
    spots.push(make_spot(CampSpotKind::Guard, 0.4, 3.1, yaw, 0.0));
    spots.push(make_spot(CampSpotKind::Stand, -1.4, 1.9, yaw, 30.0));

    Some(CampPlan {
        centre: [at[0] as f64, at[1] as f64],
        radius: 4.5,
        // Keep total clearing (`own_radius + CLEAR_M`) around ~5.5 m so surrounding
        // woods/thicket hug the bandit hideout tightly.
        own_radius: 3.0,
        spots,
        trodden,
        mud: 0.0,
        fires,
        solids,
        props,
        bivouac: None,
    })
}

/// A flat roadside rest pad for a patrol: fire ring, canvas tents, supplies and a banner.
fn waycamp_plan(
    at: [f32; 2],
    seed: &u32,
    shelters: &usize,
    yaw_deg: &f32,
    faction: &Option<String>,
    h_at: &dyn Fn(f32, f32) -> f32,
    make_spot: &dyn Fn(CampSpotKind, f32, f32, f32, f32) -> CampSpot,
) -> Option<CampPlan> {
    let yaw = *yaw_deg;
    let mut props = Vec::new();
    let mut solids = Vec::new();
    let mut spots = Vec::new();
    let mut trodden = Vec::new();

    let fy = h_at(at[0], at[1]);
    props.push(CampProp {
        key: "campfire_ring",
        place: Place::new(at[0], fy - 0.04, at[1]).with_yaw_deg(yaw),
    });
    solids.push(CampSolid {
        foot: [at[0] as f64, fy as f64, at[1] as f64],
        radius: 0.82,
        height: 0.9,
    });
    trodden.push([at[0] as f64, at[1] as f64, 5.4]);
    let fires = vec![CampFire {
        pos: Vec3::new(at[0], fy + 0.28, at[1]),
        flames: true,
        flame_scale: 0.42,
        smoke_scale: 0.45,
        intensity: 6.8,
        range: 11.0,
    }];

    // 1-2 canvas tents set back from the road (-Z local).
    let n_tents = (*shelters).clamp(1, 2);
    let tent_coords: &[(f32, f32, f32)] = if n_tents == 1 {
        &[(-1.2, -3.5, 16.0)]
    } else {
        &[(-2.5, -3.3, 28.0), (2.4, -3.2, -26.0)]
    };
    for &(lx, lz, rel_yaw) in tent_coords {
        let (tx, tz) = camp_world(at, yaw, lx, lz);
        let ty = h_at(tx, tz);
        let tyaw = (yaw + rel_yaw).rem_euclid(360.0);
        props.push(CampProp {
            key: "tent_canvas",
            place: Place::new(tx, ty - 0.05, tz)
                .with_yaw_deg(tyaw)
                .with_scale(1.06),
        });
        solids.push(CampSolid {
            foot: [tx as f64, ty as f64, tz as f64],
            radius: 1.25,
            height: 1.5,
        });
        trodden.push([tx as f64, tz as f64, 2.6]);
        spots.push(make_spot(
            CampSpotKind::Sleep,
            lx * 0.7,
            lz + 1.55,
            yaw,
            rel_yaw,
        ));
    }

    // Faction banner planted prominently facing the road (+Z local).
    let is_redjaw = faction
        .as_deref()
        .is_some_and(|f| f.contains("redjaw") || f.contains("gnoll"));
    let (bx, bz) = camp_world(at, yaw, 2.8, 2.2);
    let by = h_at(bx, bz);
    let mut bplace = Place::new(bx, by - 0.06, bz)
        .with_yaw_deg(yaw)
        .with_scale(1.08);
    let bkey = if is_redjaw {
        "gnoll_banner"
    } else {
        bplace = bplace.with_tint(faction_tint(faction.as_deref()));
        "camp_banner"
    };
    props.push(CampProp {
        key: bkey,
        place: bplace,
    });
    solids.push(CampSolid {
        foot: [bx as f64, by as f64, bz as f64],
        radius: 0.35,
        height: 2.7,
    });

    // Crates & barrels supply pile.
    for (key, lx, lz, sc, r_yaw) in [
        ("crate_prop", 3.1, -0.5, 1.05, 14.0),
        ("barrel", 3.4, -1.35, 1.02, 0.0),
        ("barrel", 2.75, -1.55, 0.96, 35.0),
    ] {
        let (px, pz) = camp_world(at, yaw, lx, lz);
        props.push(CampProp {
            key,
            place: Place::new(px, h_at(px, pz) - 0.03, pz)
                .with_yaw_deg((yaw + r_yaw).rem_euclid(360.0))
                .with_scale(sc),
        });
    }
    let (sx, sz) = camp_world(at, yaw, 3.1, -1.1);
    solids.push(CampSolid {
        foot: [sx as f64, h_at(sx, sz) as f64, sz as f64],
        radius: 0.9,
        height: 0.95,
    });

    // Log seat beside the fire.
    let (lx, lz) = camp_world(at, yaw, -2.2, 0.6);
    let ly = h_at(lx, lz);
    props.push(CampProp {
        key: "__log",
        place: Place::new(lx, ly + 0.14, lz)
            .with_yaw_deg((yaw + 78.0 + (seed % 15) as f32).rem_euclid(360.0))
            .with_stretch(Vec3::new(0.52, 0.7, 0.7)),
    });
    solids.push(CampSolid {
        foot: [lx as f64, ly as f64, lz as f64],
        radius: 0.55,
        height: 0.5,
    });

    spots.push(make_spot(CampSpotKind::Sit, -1.55, 0.55, yaw, 90.0));
    spots.push(make_spot(CampSpotKind::Sit, 1.65, 0.4, yaw, 270.0));
    spots.push(make_spot(CampSpotKind::Cook, 0.0, -1.45, yaw, 0.0));
    spots.push(make_spot(CampSpotKind::Guard, 0.6, 3.8, yaw, 0.0));
    spots.push(make_spot(CampSpotKind::Guard, -2.0, 3.2, yaw, -18.0));
    spots.push(make_spot(CampSpotKind::Stand, 1.6, 2.2, yaw, 15.0));

    Some(CampPlan {
        centre: [at[0] as f64, at[1] as f64],
        radius: 6.5,
        own_radius: 6.5,
        spots,
        trodden,
        mud: 0.0,
        fires,
        solids,
        props,
        bivouac: None,
    })
}

/// A perched lookout over a road or pass: a gnoll scaffold and brazier, or a stone
/// parapet with a waypost lantern, by who keeps it.
#[allow(clippy::too_many_arguments)]
fn watch_post_plan(
    camp: &Camp,
    at: [f32; 2],
    seed: &u32,
    yaw_deg: &f32,
    faction: &Option<String>,
    region: &Option<String>,
    h_at: &dyn Fn(f32, f32) -> f32,
    make_spot: &dyn Fn(CampSpotKind, f32, f32, f32, f32) -> CampSpot,
) -> Option<CampPlan> {
    let yaw = *yaw_deg;
    let mut props = Vec::new();
    let mut solids = Vec::new();
    let mut spots = Vec::new();
    let mut fires = Vec::new();
    let trodden = vec![[at[0] as f64, at[1] as f64, 4.2]];

    if is_redjaw_watch(camp, faction.as_deref(), region.as_deref()) {
        gnoll_watch_post(
            at,
            yaw,
            h_at,
            make_spot,
            &mut props,
            &mut solids,
            &mut spots,
            &mut fires,
        );
    } else {
        stone_watch_post(
            at,
            yaw,
            seed,
            faction,
            h_at,
            make_spot,
            &mut props,
            &mut solids,
            &mut spots,
            &mut fires,
        );
    }

    Some(CampPlan {
        centre: [at[0] as f64, at[1] as f64],
        radius: 4.5,
        own_radius: 4.2,
        spots,
        trodden,
        mud: 0.0,
        fires,
        solids,
        props,
        bivouac: None,
    })
}

/// Redjaw and frontier-wood lookout: a gnoll scaffold, a flaming brazier and a warning post.
#[allow(clippy::too_many_arguments)]
fn gnoll_watch_post(
    at: [f32; 2],
    yaw: f32,
    h_at: &dyn Fn(f32, f32) -> f32,
    make_spot: &dyn Fn(CampSpotKind, f32, f32, f32, f32) -> CampSpot,
    props: &mut Vec<CampProp>,
    solids: &mut Vec<CampSolid>,
    spots: &mut Vec<CampSpot>,
    fires: &mut Vec<CampFire>,
) {
    // Timber lookout scaffold perched at centre facing the road.
    let sy = h_at(at[0], at[1]);
    props.push(CampProp {
        key: "gnoll_scaffold",
        place: Place::new(at[0], sy - 0.10, at[1]).with_yaw_deg(yaw),
    });
    solids.push(CampSolid {
        foot: [at[0] as f64, sy as f64, at[1] as f64],
        radius: 1.65,
        height: 3.8,
    });

    // Flaming gnoll brazier beside the scaffold.
    let (bx, bz) = camp_world(at, yaw, 2.35, 0.85);
    let by = h_at(bx, bz);
    props.push(CampProp {
        key: "gnoll_brazier",
        place: Place::new(bx, by - 0.05, bz).with_yaw_deg(yaw),
    });
    solids.push(CampSolid {
        foot: [bx as f64, by as f64, bz as f64],
        radius: 0.55,
        height: 1.25,
    });
    fires.push(CampFire {
        pos: Vec3::new(bx, by + 1.12, bz),
        flames: true,
        flame_scale: 0.34,
        smoke_scale: 0.36,
        intensity: 6.2,
        range: 10.5,
    });

    // Gnoll banner & timber warning post flanking the lookout.
    let (nx, nz) = camp_world(at, yaw, -2.4, 1.1);
    let ny = h_at(nx, nz);
    props.push(CampProp {
        key: "gnoll_banner",
        place: Place::new(nx, ny - 0.06, nz)
            .with_yaw_deg((yaw - 14.0).rem_euclid(360.0)),
    });
    solids.push(CampSolid {
        foot: [nx as f64, ny as f64, nz as f64],
        radius: 0.3,
        height: 3.0,
    });

    let (wx, wz) = camp_world(at, yaw, 2.8, 2.4);
    let wy = h_at(wx, wz);
    props.push(CampProp {
        key: "timber_warning_post",
        place: Place::new(wx, wy - 0.06, wz)
            .with_yaw_deg((yaw + 12.0).rem_euclid(360.0)),
    });

    spots.push(make_spot(CampSpotKind::Guard, 0.0, 2.65, yaw, 0.0));
    spots.push(make_spot(CampSpotKind::Guard, -2.0, 2.2, yaw, -18.0));
    spots.push(make_spot(CampSpotKind::Stand, 2.1, -1.2, yaw, 25.0));
    spots.push(make_spot(CampSpotKind::Sit, -1.5, -2.1, yaw, 30.0));
}

/// Crags, downs and the human factions' lookout: a low stone parapet arc, a waypost
/// lantern, a faction banner and a fire ring.
#[allow(clippy::too_many_arguments)]
fn stone_watch_post(
    at: [f32; 2],
    yaw: f32,
    seed: &u32,
    faction: &Option<String>,
    h_at: &dyn Fn(f32, f32) -> f32,
    make_spot: &dyn Fn(CampSpotKind, f32, f32, f32, f32) -> CampSpot,
    props: &mut Vec<CampProp>,
    solids: &mut Vec<CampSolid>,
    spots: &mut Vec<CampSpot>,
    fires: &mut Vec<CampFire>,
) {
    // Low dry-stone parapet arc (6 weathered stone blocks) overlooking +Z.
    for i in 0..6 {
        let frac = i as f32 / 5.0 - 0.5;
        let ang = frac * 1.45;
        let rad = 2.65;
        let (rx, rz) = camp_world(at, yaw, rad * ang.sin(), rad * ang.cos());
        let ry = h_at(rx, rz);
        let w = 1.05 + (noise::unit(noise::hash3(*seed as u64, i, 7)) - 0.5) * 0.25;
        let h = 0.88 + (noise::unit(noise::hash3(*seed as u64, i, 9)) - 0.5) * 0.22;
        props.push(CampProp {
            key: "__parapet",
            place: Place::new(rx, ry - h * 0.42, rz)
                .with_yaw_deg((yaw + ang.to_degrees()).rem_euclid(360.0))
                .with_stretch(Vec3::new(w * 1.15, h * 1.15, 0.78))
                .with_tint(rgb(188, 192, 186)),
        });
        solids.push(CampSolid {
            foot: [rx as f64, ry as f64, rz as f64],
            radius: 0.58,
            height: h as f64,
        });
    }

    // Sheltered campfire ring behind the parapet.
    let (fx, fz) = camp_world(at, yaw, -0.3, -1.0);
    let fy = h_at(fx, fz);
    props.push(CampProp {
        key: "campfire_ring",
        place: Place::new(fx, fy - 0.04, fz).with_yaw_deg(yaw),
    });
    solids.push(CampSolid {
        foot: [fx as f64, fy as f64, fz as f64],
        radius: 0.78,
        height: 0.85,
    });
    fires.push(CampFire {
        pos: Vec3::new(fx, fy + 0.24, fz),
        flames: true,
        flame_scale: 0.34,
        smoke_scale: 0.32,
        intensity: 5.8,
        range: 9.5,
    });

    // Waypost lantern + faction-tinted camp banner flanking the parapet.
    let (lx, lz) = camp_world(at, yaw, 2.3, 1.3);
    let ly = h_at(lx, lz);
    props.push(CampProp {
        key: "waypost_lantern",
        place: Place::new(lx, ly - 0.05, lz).with_yaw_deg(yaw),
    });
    fires.push(CampFire {
        pos: Vec3::new(lx, ly + 2.05, lz),
        flames: false,
        flame_scale: 0.0,
        smoke_scale: 0.0,
        intensity: 3.8,
        range: 8.5,
    });

    let (bx, bz) = camp_world(at, yaw, -2.3, 1.2);
    let by = h_at(bx, bz);
    props.push(CampProp {
        key: "camp_banner",
        place: Place::new(bx, by - 0.05, bz)
            .with_yaw_deg(yaw)
            .with_tint(faction_tint(faction.as_deref())),
    });

    let (cx, cz) = camp_world(at, yaw, 1.6, -1.4);
    props.push(CampProp {
        key: "crate_prop",
        place: Place::new(cx, h_at(cx, cz) - 0.03, cz).with_yaw_deg(yaw + 22.0),
    });

    spots.push(make_spot(CampSpotKind::Guard, -0.7, 1.25, yaw, -10.0));
    spots.push(make_spot(CampSpotKind::Guard, 0.85, 1.2, yaw, 12.0));
    spots.push(make_spot(CampSpotKind::Sit, -1.6, -1.1, yaw, 80.0));
    spots.push(make_spot(CampSpotKind::Stand, 0.8, -2.2, yaw, 0.0));
}

impl CampPlan {
    pub fn solids(&self) -> &[CampSolid] {
        &self.solids
    }

    /// Opening a navigation cell cannot make a body fit inside a log.
    /// Keep a valid authored position, otherwise search outwards for
    /// the nearest clear stance before the host reserves it.
    fn fit_spots(&mut self, height: &(dyn Fn(f64, f64) -> f64 + Sync)) {
        use crate::land::BODY_RADIUS_M;
        use engine::glam::Vec2;
        let clear = |p: Vec2| {
            self.solids
                .iter()
                .all(|s| post(s).push_out(p, BODY_RADIUS_M + 0.02).is_none())
        };
        for i in 0..self.spots.len() {
            let spot = &self.spots[i];
            let origin = Vec2::new(spot.x as f32, spot.z as f32);
            if clear(origin) {
                continue;
            }
            // The ring beyond the farthest obstacle always has space.
            let bound = self
                .solids
                .iter()
                .map(|s| {
                    origin.distance(Vec2::new(s.foot[0] as f32, s.foot[2] as f32)) + s.radius as f32
                })
                .chain(
                    self.spots
                        .iter()
                        .map(|s| origin.distance(Vec2::new(s.x as f32, s.z as f32))),
                )
                .fold(0., f32::max);
            'search: for step in 1..=((bound + 2. * BODY_RADIUS_M + 0.1) * 10.).ceil() as usize {
                for turn in 0..16 {
                    let angle = std::f32::consts::TAU * turn as f32 / 16.;
                    let p = origin + Vec2::from_angle(angle) * (step as f32 * 0.1);
                    if !clear(p)
                        || self.spots.iter().enumerate().any(|(j, s)| {
                            j != i
                                && p.distance(Vec2::new(s.x as f32, s.z as f32))
                                    < 2. * BODY_RADIUS_M
                        })
                    {
                        continue;
                    }
                    let spot = &mut self.spots[i];
                    spot.x = p.x as f64;
                    spot.z = p.y as f64;
                    spot.y = height(spot.x, spot.z);
                    break 'search;
                }
            }
        }
    }
}

/// The plan's spots as the host keeps them.
pub fn spots(plan: &CampPlan) -> Vec<Spot> {
    plan.spots
        .iter()
        .map(|s| {
            let kind = match s.kind {
                CampSpotKind::Sit => SpotKind::Sit,
                CampSpotKind::Sleep => SpotKind::Sleep,
                CampSpotKind::Guard => SpotKind::Guard,
                CampSpotKind::Cook => SpotKind::Cook,
                CampSpotKind::Chant => SpotKind::Chant,
                CampSpotKind::Stand => SpotKind::Stand,
            };
            Spot::new(
                kind,
                [s.x as f32, s.y as f32, s.z as f32],
                (s.yaw as f32).to_degrees(),
            )
        })
        .collect()
}

/// What `(creature, variant)`'s model can do in a camp (`looks/creatures.json` `life`).
pub fn life_look_for(
    looks: &CreatureLooks,
    creature: &str,
    variant: usize,
) -> Result<LifeLook, String> {
    let models = looks.models_of(creature).map_err(|e| e.to_string())?;
    let model = &looks.models[&models[variant % models.len()]];
    Ok(LifeLook {
        can: model.life.keys().copied().collect(),
        walk_mps: model.walk_mps * model.scale,
    })
}

/// What mob `m`'s model can do in a camp (`looks/creatures.json` `life`).
pub fn life_look(looks: &CreatureLooks, m: &Mob) -> Result<LifeLook, String> {
    life_look_for(looks, &m.creature, m.variant)
}

/// One ordered list for the renderer, trodden ground, collision and navigation.
pub fn world_plans(camps: &[Camp], land: &solvane_areas::continent::Continent) -> Vec<CampPlan> {
    let height = |x, z| land.height(x, z);
    let mut result = plans(camps, height, |x, z| land.water_level(x, z));
    result.extend(outposts::stations(&land.map, height));
    result
}

/// The plans of the camps that are places, on ground `height`. Props that
/// float (`FLOATING_PROPS`: lily pads, wreckage) are lifted onto the water
/// `water` says lies there, and left out where there is none: lily pads
/// only grow on water.
pub fn plans(
    camps: &[Camp],
    height: impl Fn(f32, f32) -> f32 + Sync,
    water: impl Fn(f32, f32) -> Option<f32>,
) -> Vec<CampPlan> {
    let ground = |x: f64, z: f64| height(x as f32, z as f32) as f64;
    let mut plans: Vec<CampPlan> = camps.iter().filter_map(|c| plan(c, &ground)).collect();
    for p in &mut plans {
        float_props(p, &water);
    }
    plans
}

/// Props that lie on the water, not the ground, and how far below its
/// surface their origin sits (m): pads flat on it, wreckage half sunk.
pub const FLOATING_PROPS: [(&str, f32); 2] = [("lily_pads", -0.02), ("floating_debris", 0.18)];

/// Lifts `plan`'s floating props onto the water and drops those with no
/// water under them (see [`plans`]).
pub fn float_props(plan: &mut CampPlan, water: &dyn Fn(f32, f32) -> Option<f32>) {
    plan.props.retain_mut(|prop| {
        let Some(&(_, sink)) = FLOATING_PROPS.iter().find(|(k, _)| *k == prop.key) else {
            return true;
        };
        let at = prop.place.position;
        match water(at.x, at.z) {
            Some(level) if level > at.y => {
                prop.place.position.y = level - sink;
                true
            }
            _ => false,
        }
    });
}

/// Puts `camps` in the host's world, settles the mobs of every camp that
/// is a place on its spots, sets the patrols on their way and registers
/// sleepy camps (`Camp::sleeps`) lazily without allocating units until a
/// player enters their bubble.
pub fn spawn(
    host: &mut Host,
    camps: Vec<Camp>,
    looks: &CreatureLooks,
    height: impl Fn(f32, f32) -> f32 + Sync,
    floor: impl Fn(f32, f32, Option<f32>) -> Result<f32, String>,
) -> Result<(), String> {
    let ground = |x: f64, z: f64| height(x as f32, z as f32) as f64;
    let mut any_sleepy = false;
    for camp in camps {
        let p = plan(&camp, &ground);
        if camp.sleeps {
            any_sleepy = true;
            let mob_looks: Vec<LifeLook> = camp
                .mobs
                .iter()
                .enumerate()
                .map(|(v, m)| life_look_for(looks, &m.creature, v))
                .collect::<Result<_, _>>()?;
            let site_spots = p.as_ref().map(spots);
            host.register_sleepy_camp(camp, site_spots, mob_looks, &floor)?;
        } else {
            let c = host.camps().len();
            let patrol = camp.patrol.clone();
            let perches = camp.perches.clone();
            host.spawn_camps(vec![camp], &floor)?;
            if let Some(p) = &p {
                host.settle_camp(c, spots(p), |m| life_look(looks, m))?;
            } else if !perches.is_empty() {
                host.register_perch_spots(c, &perches);
            }
            if let Some(patrol) = &patrol {
                host.start_patrol(c, patrol, &floor, |m| life_look(looks, m))?;
            }
            host.start_veterans(c, |m| life_look(looks, m).map(|l| l.walk_mps))?;
        }
    }
    // Wake any sleepy camp if a player is already standing inside its bubble.
    if any_sleepy {
        host.let_camps_sleep(std::iter::empty());
    }
    Ok(())
}

/// Mobs walk round what stands in the camps (fires, tents, scaffolds, logs,
/// totems, stones, parapets).
pub fn block(walk: &mut WalkMap, plans: &[CampPlan]) {
    for p in plans {
        for s in &p.solids {
            walk.block_solid(&post(s));
        }
    }
    // Its spots are made to be stood on, also the bed beside a post.
    for p in plans {
        for s in &p.spots {
            walk.open_at(s.x as f32, s.z as f32);
        }
    }
}

/// A trodden circle this wide or more grows reed beds round it in a bog (m).
const BED_MIN_R: f32 = 8.0;
/// Where a bog camp's reed beds grow: this far beyond its trodden circle's
/// edge, out past the stakes (m).
const BED_FROM_M: f32 = 11.0;
const BED_TO_M: f32 = 20.0;

/// The ground of the camps, for the land: worn bare where it is trodden,
/// no trees or rocks on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CampGrounds {
    /// Trodden circles: x, z, radius (m), mud share (0 dry .. 1 mud).
    trodden: Vec<[f32; 4]>,
    /// Each camp's own ground: x, z, radius (m).
    own: Vec<[f32; 3]>,
}

impl CampGrounds {
    pub fn new(plans: &[CampPlan]) -> Self {
        let mut g = CampGrounds::default();
        for p in plans {
            for t in &p.trodden {
                g.trodden
                    .push([t[0] as f32, t[1] as f32, t[2] as f32, p.mud.clamp(0.0, 1.0)]);
            }
            g.own
                .push([p.centre[0] as f32, p.centre[1] as f32, p.own_radius as f32]);
        }
        g
    }

    /// How bare the ground is worn at (x, z): 0 untouched .. 1 bare earth.
    /// Ragged at the edge, so no camp sits on a drawn circle.
    pub fn worn(&self, x: f32, z: f32) -> f32 {
        self.wear(x, z).0
    }

    /// How bare the ground is worn at (x, z) (0 .. 1), and how much of that
    /// bare ground is mud (0 dry earth .. 1 mud): a camp in a bog churns
    /// its ground to mud, wettest in the hollows of a noise, never evenly.
    pub fn wear(&self, x: f32, z: f32) -> (f32, f32) {
        let mut w: f32 = 0.0;
        let mut mud: f32 = 0.0;
        for t in &self.trodden {
            let d = (x - t[0]).hypot(z - t[1]);
            if d > t[2] + 2.0 {
                continue;
            }
            let ragged = noise::fbm2(0xCA3B, x * 0.45, z * 0.45, 3) * 0.9;
            let edge = t[2] + ragged;
            let here = 1.0 - noise::smoothstep(edge - 1.6, edge + 0.4, d);
            if here > w {
                w = here;
                mud = t[3];
            }
        }
        if mud > 0.0 {
            // Churned where the feet go most, drier in between.
            let wet = 0.5 + 0.5 * noise::fbm2(0x3D7A, x * 0.21, z * 0.21, 3);
            mud = (mud * (0.35 + 1.1 * wet) * (0.4 + 0.6 * w)).clamp(0.0, 1.0);
        }
        (w, mud)
    }

    /// How much a reed bed holds (x, z): 0 none .. 1 thick. A camp in a bog
    /// ([`CampPlan::mud`]) stands among wet hollows: beds of reeds on sodden
    /// ground in clumps round its trodden ground, beyond its stakes.
    pub fn bed(&self, x: f32, z: f32) -> f32 {
        let mut b: f32 = 0.0;
        for t in &self.trodden {
            if t[3] <= 0.0 || t[2] < BED_MIN_R {
                continue;
            }
            let d = (x - t[0]).hypot(z - t[1]);
            let (inner, outer) = (t[2] + BED_FROM_M, t[2] + BED_TO_M);
            if d < inner - 2.0 || d > outer + 1.0 {
                continue;
            }
            let band = noise::smoothstep(inner - 2.0, inner + 1.0, d)
                * (1.0 - noise::smoothstep(outer - 2.5, outer + 1.0, d));
            let clump = 0.5 + 0.5 * noise::fbm2(0x5EED, x * 0.085, z * 0.085, 3);
            b = b.max(band * noise::smoothstep(0.44, 0.6, clump) * t[3].min(1.0));
        }
        b
    }

    /// Whether (x, z) is a camp's own ground (no wild trees or rocks).
    pub fn clear(&self, x: f32, z: f32) -> bool {
        self.own
            .iter()
            .any(|c| (x - c[0]).hypot(z - c[1]) < c[2] + CLEAR_M)
    }
}

/// What [`PreparedCamps::spawn`] puts into the world.
#[derive(Debug, Default)]
pub struct CampDress {
    /// Where the fires burn (for positional crackle audio).
    pub fires: Vec<Vec3>,
    pub solids: usize,
}

/// Lookup relative `.glb` path for a camp stage prop key (fallback when
/// `dress` is called without `LandLoader::take_camp_props()`).
fn prop_rel_path(key: &str) -> Option<&'static str> {
    HABITAT_PROP_FILES
        .iter()
        .chain(POCKET_PROP_FILES.iter())
        .find(|&&(k, _)| k == key)
        .map(|&(_, rel)| rel)
}

/// A batch is either generated here or already decoded by the land loader.
enum Batch {
    Model(Vec<(PreparedMesh, f32)>, Vec<Place>),
    Prop(&'static str, Vec<Place>),
}

impl Batch {
    fn model(levels: Vec<LodLevel>, places: Vec<Place>) -> Self {
        let levels = levels
            .into_iter()
            .map(|l| (l.mesh.prepare(), l.max_distance))
            .collect();
        Self::Model(levels, places)
    }
}

/// Geometry, collision and lights in plan order. Keep the original bivouac
/// plans for Engine's box colliders without copying them or their meshes.
/// Mutate only via [`prepare`] and [`PreparedCamps::spawn`].
pub struct PreparedCamps {
    bivouacs: Vec<(PreparedCamp, Arc<EngineCampPlan>)>,
    fires: Vec<CampFire>,
    extra_solids: Vec<Solid>,
    batches: Vec<Batch>,
    /// Lettered signposts (prop key [`SIGNPOST`]) with their feet.
    signs: Vec<(crate::signs::PreparedSign, Vec3)>,
}

/// The camp prop key of a lettered road signpost: it is built for where it
/// stands (the roads beside it, the people nearby), not loaded from a file.
pub const SIGNPOST: &str = "signpost";

/// Prepare all procedural geometry and placement lists on a worker while the
/// land loader decodes the shared scene props. Only one camp's raw meshes
/// are needed at a time.
pub fn prepare(
    plans: &[CampPlan],
    height: &(dyn Fn(f64, f64) -> f64 + Sync),
    land: &solvane_areas::continent::Continent,
) -> EngineResult<PreparedCamps> {
    let mut bivouacs = Vec::new();
    let mut fires = Vec::new();
    let mut extra_solids = Vec::new();
    let mut prop_batches: BTreeMap<&'static str, Vec<Place>> = BTreeMap::new();
    let mut sign_spots = Vec::new();
    for (ci, p) in plans.iter().enumerate() {
        if let Some(bp) = &p.bivouac {
            bivouacs.push((prepare_camp(bp, height, AGE)?, Arc::clone(bp)));
        } else {
            extra_solids.extend(p.solids.iter().map(post));
        }
        for (k, prop) in p.props.iter().enumerate() {
            if prop.key == SIGNPOST {
                sign_spots.push((format!("camp_signpost_{ci}_{k}"), prop.place.position));
            } else {
                prop_batches.entry(prop.key).or_default().push(prop.place);
                if let Some(key) = fieldwork::mount(prop.key) {
                    prop_batches.entry(key).or_default().push(prop.place);
                }
            }
        }
        fires.extend_from_slice(&p.fires);
    }

    let mut batches = Vec::new();
    for (key, places) in prop_batches {
        match key {
            "__log" => {
                let model = log_model(TreeSpecies::Oak, 77)?;
                batches.push(Batch::model(model.lod_levels(), places));
            }
            // The drowned village's swamp trees, grown by Engine: two
            // variants (every other tree the second), shrouded in moss.
            encampment::BALD_CYPRESS => {
                let decay = Decay {
                    moss: 0.9,
                    sparse: 0.3,
                    ..Decay::fen()
                };
                for v in 0..2u32 {
                    let mine: Vec<Place> =
                        places.iter().skip(v as usize).step_by(2).copied().collect();
                    if !mine.is_empty() {
                        let model = tree_model_decayed(TreeSpecies::BaldCypress, 61 + v, &decay)?;
                        batches.push(Batch::model(model.lod_levels(), mine));
                    }
                }
            }
            "__parapet" => {
                let mut rock =
                    rock_model_with(RockShape::Block, 701, Some(NaturalLayer::RockFace))?;
                let g = Growth {
                    moss: 0.35,
                    lichen: 0.45,
                    stains: 0.30,
                };
                rock.near.set_growth(g)?;
                rock.mid.set_growth(g)?;
                rock.far.set_growth(g)?;
                batches.push(Batch::model(rock.lod_levels(), places));
            }
            _ => match fieldwork::model(key)? {
                Some(mesh) => batches.push(Batch::Model(vec![(mesh.prepare(), 320.)], places)),
                None => batches.push(Batch::Prop(key, places)),
            },
        }
    }
    Ok(PreparedCamps {
        bivouacs,
        fires,
        extra_solids,
        batches,
        signs: prepare_signs(&sign_spots, land)?,
    })
}

/// Letters the camps' signposts for the roads beside them. A signpost with
/// no road by it is a planning error: a blank board is what this replaced.
fn prepare_signs(
    spots: &[(String, Vec3)],
    land: &solvane_areas::continent::Continent,
) -> EngineResult<Vec<(crate::signs::PreparedSign, Vec3)>> {
    let mut posts = Vec::new();
    for (id, foot) in spots {
        let sp = solvane_areas::pockets::signpost_at(land, id.clone(), [foot.x, foot.z])
            .ok_or_else(|| {
                EngineError::InvalidValue(format!(
                    "camp signpost {id} at ({:.0}, {:.0}) has no road beside it",
                    foot.x, foot.z
                ))
            })?;
        posts.push(sp);
    }
    if posts.is_empty() {
        return Ok(Vec::new());
    }
    let signs = crate::signs::prepare(&posts, &crate::game_root().join("../data"))?;
    Ok(signs.into_iter().zip(spots.iter().map(|s| s.1)).collect())
}

impl PreparedCamps {
    /// Consume the land loader's props to avoid cloning vertex buffers. A
    /// missing prop is a loading error here: no disk reads during handoff.
    pub fn spawn(
        self,
        world: &mut World,
        props: Option<BTreeMap<&'static str, Vec<PreparedMesh>>>,
    ) -> EngineResult<CampDress> {
        let mut props = props.unwrap_or_default();
        for batch in &self.batches {
            if let Batch::Prop(key, _) = batch {
                if !props.contains_key(key) {
                    return Err(EngineError::InvalidValue(format!(
                        "missing prepared camp prop '{key}'"
                    )));
                }
            }
        }
        let mut out = CampDress::default();
        for (camp, bp) in self.bivouacs {
            camp.spawn(world)?;
            out.solids += spawn_camp_solids(world, &bp)?.len();
        }
        for f in self.fires {
            if f.flames {
                world
                    .particles_mut()
                    .start(ParticleEmitter::flames(f.pos, f.flame_scale))?;
                if f.smoke_scale > 0.01 {
                    world.particles_mut().start(ParticleEmitter::smoke(
                        f.pos + Vec3::Y * 0.65,
                        f.smoke_scale,
                    ))?;
                }
                out.fires.push(f.pos);
            }
            world.add_lamp(
                Lamp::fire(f.pos + Vec3::Y * if f.flames { 0.75 } else { 0.0 })
                    .intensity(f.intensity)
                    .range(f.range),
            )?;
        }
        for (sign, foot) in &self.signs {
            crate::signs::spawn_at(world, sign, foot.x, foot.y, foot.z)?;
            for l in &sign.lights {
                crate::signs::light_always(world, *foot + l.at, l)?;
            }
        }
        if !self.extra_solids.is_empty() {
            out.solids += self.extra_solids.len();
            world.add_solids(self.extra_solids)?;
        }
        let mut place = |levels, places: &[Place]| {
            let lod = world.spawn_lod_prepared(levels)?;
            if let Err(e) = world.set_lod_places(lod, places) {
                world.despawn_lod(lod);
                return Err(e);
            }
            Ok(())
        };
        for batch in self.batches {
            match batch {
                Batch::Model(levels, places) => place(levels, &places)?,
                Batch::Prop(key, places) => {
                    // `prepare` groups all placements of a key into one batch.
                    for part in props.remove(key).expect("checked above") {
                        place(vec![(part, 260.0)], &places)?;
                    }
                }
            }
        }
        Ok(out)
    }
}

/// Synchronous convenience for calibration, including its on-disk fallback
/// for props absent from the borrowed set. Game entry uses [`prepare`].
pub fn dress_with_props(
    world: &mut World,
    plans: &[CampPlan],
    height: &(dyn Fn(f64, f64) -> f64 + Sync),
    land: &solvane_areas::continent::Continent,
    prepared_props: Option<&BTreeMap<&'static str, Vec<PreparedMesh>>>,
) -> EngineResult<CampDress> {
    let prepared = prepare(plans, height, land)?;
    let mut props = BTreeMap::new();
    for batch in &prepared.batches {
        let Batch::Prop(key, _) = batch else { continue };
        let parts = if let Some(parts) = prepared_props.and_then(|map| map.get(key)) {
            parts.clone()
        } else if let Some(rel) = prop_rel_path(key) {
            let root = crate::pockets::props_dir();
            crate::pockets::load_scene_prop(&root.join(rel), &root, key)?
        } else {
            Vec::new()
        };
        props.insert(*key, parts);
    }
    prepared.spawn(world, Some(props))
}

/// Builds the camps in the world (convenience wrapper without pre-loaded props).
pub fn dress(
    world: &mut World,
    plans: &[CampPlan],
    height: &(dyn Fn(f64, f64) -> f64 + Sync),
    land: &solvane_areas::continent::Continent,
) -> EngineResult<CampDress> {
    dress_with_props(world, plans, height, land, None)
}

/// A small square of land with one village and no roads, built in a few
/// milliseconds.
#[cfg(test)]
fn roadless_land() -> solvane_areas::continent::Continent {
    let map: solvane_areas::world::WorldMap = serde_json::from_str(
        r##"{
        "id": "t", "seed": 7, "bounds": [-120, -120, 120, 120],
        "frame": {"x": "east", "z": "south", "sea_level_m": 0},
        "land": {"blend_m": 20, "relief_scale_m": 200, "relief_octaves": 1,
                 "shore_m": 20, "cliff_shore_m": 10},
        "coast": [[-110, -110], [110, -110], [110, 110], [-110, 110]],
        "regions": [{"id": "r", "name": "R", "levels": [1, 5], "biome": "r",
            "outline": [[[-120, -120], [120, -120], [120, 120], [-120, 120]]],
            "base_m": 30, "relief_m": 0, "cliffs": false, "colour": "#888888", "alpha": true}],
        "ridges": [], "rivers": [], "lakes": [], "roads": [], "maps": [],
        "places": [{"id": "v", "name": "V", "kind": "settlement", "region": "r",
            "at": [0, 0], "footprint_m": 40, "ground": "pad", "size": "hamlet", "people": "human"}]
    }"##,
    )
    .expect("map");
    solvane_areas::continent::Continent::new(map, None, 32.0)
}

/// The watch-camp's signpost is lettered for the roads beside it; where no
/// road passes, preparing the camp fails instead of standing a blank board.
#[test]
fn a_camp_signpost_needs_a_road_to_name() {
    let mut plan = encampment::watch_camp([10., 20.], 30., 11, &|_, _| 3.);
    plan.props.retain(|p| p.key == SIGNPOST);
    assert_eq!(plan.props.len(), 1, "the watch-camp stands one signpost");
    let err = prepare(std::slice::from_ref(&plan), &|_, _| 3., &roadless_land())
        .err()
        .expect("a signpost with no road beside it is an error");
    assert!(err.to_string().contains("has no road beside it"), "{err}");
}

#[test]
fn camp_handoff_requires_loader_props_and_instances_each_material_once() {
    let mut plan = encampment::watch_camp([10., 20.], 30., 11, &|_, _| 3.);
    plan.props.retain(|p| p.key == "wall_tent");
    assert!(plan.props.len() > 1);
    let land = roadless_land();
    let build = || prepare(std::slice::from_ref(&plan), &|_, _| 3., &land).unwrap();
    let mut world = World::new();
    let before = world.entity_count();
    // A real asset key cannot silently trigger synchronous disk fallback.
    let err = build().spawn(&mut world, None).unwrap_err();
    assert!(err
        .to_string()
        .contains("missing prepared camp prop 'wall_tent'"));
    assert_eq!(world.entity_count(), before);

    let part = Shape::box_at(Vec3::ZERO, Vec3::ONE, rgb(110, 75, 43))
        .unwrap()
        .prepare();
    let props = BTreeMap::from([("wall_tent", vec![part.clone(), part])]);
    let dressed = build().spawn(&mut world, Some(props)).unwrap();
    assert_eq!(world.entity_count(), before + 2);
    assert_eq!(dressed.solids, plan.solids.len());
    let fires: Vec<_> = plan
        .fires
        .iter()
        .filter(|f| f.flames)
        .map(|f| f.pos)
        .collect();
    assert_eq!(dressed.fires, fires);
}
