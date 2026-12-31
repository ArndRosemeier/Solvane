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

use solvane_base::flat;
use std::collections::BTreeMap;
use std::sync::Arc;

use crate::encounters::{Camp, CampSite, CreatureLooks};
use crate::habitat_pockets::HABITAT_PROP_FILES;
use crate::host::{Host, LifeLook, Mob, Spot};
use crate::land::{made_body, rock_body, Footing};
use crate::nav::WalkMap;
use crate::pieces::Pieces;
use crate::pockets::POCKET_PROP_FILES;
use crate::prop_bodies::{solids, CampProps, PropBodies};
use engine::prelude::*;
use engine::settlement::camp::{
    plan_bivouac, BivouacSite, CampPlan as EngineCampPlan, CampSolid, CampSpot, CampSpotKind,
};
use engine::settlement::draw::{prepare_camp, spawn_camp_solids, PreparedCamp};
use solvane_areas::dungeon::VentOf;
use solvane_areas::life::LifeData;
use solvane_areas::nearby::Nearby;
use solvane_areas::noise;
use solvane_areas::world::WorldMap;
use solvane_rules::world_rules::SpotKind;

#[path = "encampment.rs"]
mod encampment;
/// What shows from outside who holds a place that changes hands.
pub mod held;
#[cfg(test)]
mod faults;
mod fieldwork;
mod layout;
pub(crate) mod outposts;
mod war_camp;

use layout::{Burn, Layout};

/// How weathered a bivouac's wood and hides look (0 new .. 1 old).
const AGE: f32 = 0.45;
/// Trees and rocks keep this far outside a camp's own ground (m).
const CLEAR_M: f32 = 2.5;
/// Camp posts have one footprint for spot fitting, pathfinding and collision.
fn post(s: &CampSolid) -> Solid {
    Solid::post(s.foot.map(|v| v as f32), s.radius as f32, s.height as f32)
}

/// One camp fire / brazier / lantern light in a planned camp.
#[derive(Clone, Copy, Debug, engine_shelf::Keep)]
pub struct CampFire {
    pub pos: Vec3,
    pub flames: bool,
    pub flame_scale: f32,
    pub smoke_scale: f32,
    pub intensity: f32,
    pub range: f32,
    pub hue: Hue,
}

/// How bright one of the six orbs is that make a fire's glow, in linear light: a night's land has
/// about 0.02, a day's about 1.
const GLOW: f32 = 0.09;

/// What colour a camp's fires burn in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, engine_shelf::Keep)]
pub enum Hue {
    #[default]
    Warm,
    /// The pale blue fire of the dead.
    Cold,
    /// The green fire of the serpent's people.
    Venom,
    /// The violet fire dragons breathe on stones.
    Rift,
}

impl CampFire {
    fn flames(&self) -> ParticleEmitter {
        let fire = ParticleEmitter::flames(self.pos, self.flame_scale);
        match self.hue {
            Hue::Warm => fire,
            Hue::Cold => fire.with_color(rgba(120, 205, 255, 165)).with_secondary_color(rgba(26, 70, 190, 90)),
            Hue::Venom => fire.with_color(rgba(150, 255, 130, 165)).with_secondary_color(rgba(20, 130, 60, 90)),
            Hue::Rift => fire.with_color(rgba(196, 140, 255, 165)).with_secondary_color(rgba(84, 34, 190, 90)),
        }
    }

    /// The glow in the air round it. By day nobody sees it; at night it carries the fire over the
    /// land, where the flames are a dot.
    fn glow(&self) -> ParticleEmitter {
        let color = match self.hue {
            Hue::Warm => rgb(255, 140, 56),
            Hue::Cold => rgb(112, 190, 255),
            Hue::Venom => rgb(130, 255, 120),
            Hue::Rift => rgb(178, 118, 255),
        };
        ParticleEmitter::new(self.pos + Vec3::Y * 0.9)
            .with_silhouette(ParticleSilhouette::SoftOrb)
            .with_blend(ParticleBlend::Additive)
            .with_spread(Vec3::splat(0.15))
            .with_velocity(Vec3::ZERO)
            .with_velocity_jitter(Vec3::ZERO)
            .with_acceleration(Vec3::ZERO)
            .with_turbulence(0.0)
            .with_rate(1.5)
            .with_lifetime(4.0)
            .with_size(2.6 + 2.0 * self.flame_scale.min(1.5))
            .with_size_over_life(SizeOverLife::FadeInOut)
            .with_color(color)
            .with_secondary_color(color)
            .with_emissive_intensity(GLOW)
    }

    fn lamp(&self) -> Lamp {
        let at = self.pos + Vec3::Y * if self.flames { 0.75 } else { 0.0 };
        let lamp = match self.hue {
            Hue::Warm => Lamp::fire(at),
            Hue::Cold => Lamp::point(at, rgb(112, 190, 255), self.intensity, self.range).flicker(0.12),
            Hue::Venom => Lamp::point(at, rgb(130, 255, 120), self.intensity, self.range).flicker(0.12),
            Hue::Rift => Lamp::point(at, rgb(178, 118, 255), self.intensity, self.range).flicker(0.12),
        };
        // Green reads far brighter than fire of the same strength.
        let share = if self.hue == Hue::Venom { 0.5 } else { 1.0 };
        lamp.intensity(self.intensity * share).range(self.range)
    }
}

/// One placed `.glb` or Engine-model prop in a non-bivouac camp stage.
#[derive(Clone, Copy, Debug, engine_shelf::Keep)]
pub struct CampProp {
    /// Key into `HABITAT_PROP_FILES` / `POCKET_PROP_FILES`, or `"__log"` / `"__parapet"`.
    pub key: &'static str,
    pub place: Place,
}

/// Canonical layout for encounter camps, village camps and permanent outposts.
#[derive(Clone, Debug, engine_shelf::Keep)]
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
    /// 1 all mud.
    pub mud: f32,
    /// Whether it stands in a bog: beds of reeds grow round it.
    pub bog: bool,
    /// Fires, braziers, and lantern lights.
    pub fires: Vec<CampFire>,
    /// Walk-blocking solids (used by both `WalkMap` and Engine `World::add_solids`).
    solids: Vec<CampSolid>,
    /// Additional props and fittings, including attachments to Engine bivouacs.
    pub props: Vec<CampProp>,
    /// Underlying Engine bivouac plan when the stage is `Bivouac`.
    bivouac: Option<Arc<EngineCampPlan>>,
}

/// Faction-specific banner tint (sRGB) for `prop_camp_banner.glb`.
pub(crate) fn faction_tint(faction: Option<&str>) -> Color {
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
    let laid = |yaw_deg: f32| Layout::new(at, yaw_deg, &h_at);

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
                .map(|q| flat::dist([q.x, q.z], bp.centre))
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
                    hue: Hue::Warm,
                })
                .collect();
            let solids = bp.solids();
            CampPlan {
                centre: bp.centre,
                radius: bp.radius,
                own_radius: reach,
                spots: bp.spots.clone(),
                trodden: bp.trodden.clone(),
                mud: 0.0,
                bog: false,
                fires,
                solids,
                props: fieldwork::marks(&bp, *mark),
                bivouac: Some(Arc::new(bp)),
            }
        }

        // Hidden camp tucked inside a copse, thicket, or gully: tight clearing
        // (~5.5 m including CLEAR_M) so surrounding cover stays lush.
        CampSite::BanditHide {
            seed,
            shelters,
            yaw_deg,
            ..
        } => bandit_hide_plan(laid(*yaw_deg), *seed, *shelters),

        // Flat roadside patrol rest pad: campfire ring, 1-2 canvas tents,
        // supplies, and faction-tinted banner.
        CampSite::Waycamp {
            seed,
            shelters,
            yaw_deg,
            faction,
        } => waycamp_plan(laid(*yaw_deg), *seed, *shelters, faction.as_deref()),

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
            if is_redjaw_watch(camp, faction.as_deref(), region.as_deref()) {
                gnoll_watch_post(laid(*yaw_deg))
            } else {
                stone_watch_post(laid(*yaw_deg), *seed, faction.as_deref())
            }
        }

        // A caravan stop that is a village of the map (encampment.rs).
        CampSite::Caravan { seed, yaw_deg, .. } => encampment::caravan(at, *yaw_deg, *seed, &h_at),
        // A fortified watch-camp that is a village of the map (encampment.rs).
        CampSite::WatchCamp { seed, yaw_deg, .. } => {
            encampment::watch_camp(at, *yaw_deg, *seed, &h_at)
        }
        // A drowned village that is a village of the map (encampment.rs).
        CampSite::SunkenVillage { seed, yaw_deg, .. } => {
            encampment::sunken_village(at, *yaw_deg, *seed, &h_at)
        }
    };
    plan.fit_spots(height);
    Some(plan)
}

/// The two small camps of a road or a wood: how they differ.
struct SmallCamp {
    fire: Burn,
    /// The fire's height, and the footprint of its ring (radius, height; m).
    fire_up: f32,
    ring: (f64, f64),
    /// Ground worn bare round the fire and round each tent (m).
    trod: (f64, f64),
    /// One tent, or two: x, z, turn.
    one_tent: (f32, f32, f32),
    two_tents: [(f32, f32, f32); 2],
    tent_scale: f32,
    tent: (f64, f64),
    /// The sleeper at the tent's mouth: its x as a share of the tent's, and
    /// how far ahead of the tent's middle (m).
    mouth: (f32, f32),
}

impl SmallCamp {
    /// The fire ring in the middle and the tents behind it, doors to it.
    fn pitch(&self, camp: &mut Layout, shelters: usize) {
        let fire = camp.put("campfire_ring", 0.0, 0.0, 0.0, |p| p);
        camp.solid(fire, self.ring.0, self.ring.1);
        camp.trod(fire, self.trod.0);
        camp.fire(fire.over(self.fire_up), self.fire);
        let tents: &[(f32, f32, f32)] = match shelters {
            0 | 1 => &[self.one_tent],
            _ => &self.two_tents,
        };
        for &(lx, lz, turn) in tents {
            let fit = |p: Place| p.with_scale(self.tent_scale);
            let tent = camp.put_sunk("tent_canvas", [lx, lz], turn, 0.05, fit);
            camp.solid(tent, self.tent.0, self.tent.1);
            camp.trod(tent, self.trod.1);
            let (share, ahead) = self.mouth;
            camp.spot(CampSpotKind::Sleep, lx * share, lz + ahead, turn);
        }
    }
}

/// A log to sit on, its size `fit`.
fn log_seat(camp: &mut Layout, at: [f32; 2], turn: f32, fit: Vec3) {
    let log = camp.put_sunk("__log", at, turn, -0.14, |p| p.with_stretch(fit));
    camp.solid(log, 0.55, 0.5);
}

/// A hidden camp in a copse, thicket or gully: a tight clearing, so the cover round it stays lush.
fn bandit_hide_plan(mut camp: Layout, seed: u32, shelters: usize) -> CampPlan {
    SmallCamp {
        fire: Burn {
            flame: 0.30,
            smoke: 0.20, // low smoke!
            intensity: 5.2,
            range: 9.0,
        },
        fire_up: 0.24,
        ring: (0.78, 0.85),
        trod: (3.8, 2.2),
        one_tent: (-0.6, -2.9, 12.0),
        two_tents: [(-1.8, -2.7, 26.0), (1.9, -2.5, -28.0)],
        tent_scale: 1.0,
        tent: (1.15, 1.4),
        mouth: (0.65, 1.45),
    }
    .pitch(&mut camp, shelters);

    // Stacked crates & barrels tucked beside the tent.
    let supply_side = if seed & 1 == 0 { 1.0f32 } else { -1.0 };
    for (key, lx, lz, up, scale, turn) in [
        ("crate_prop", supply_side * 2.1, -0.7, 0.0, 1.05, 18.0),
        ("crate_prop", supply_side * 2.15, -0.65, 0.56, 0.88, 42.0),
        ("barrel", supply_side * 2.45, -1.4, 0.0, 1.0, 0.0),
    ] {
        camp.put_sunk(key, [lx, lz], turn, 0.03 - up, |p| p.with_scale(scale));
    }
    camp.solid(camp.foot(supply_side * 2.25, -1.0), 0.85, 1.1);

    // Log seat beside the fire + sitting / cooking / lookout spots.
    let seat_side = -supply_side;
    log_seat(
        &mut camp,
        [seat_side * 2.0, 0.3],
        85.0,
        Vec3::new(0.46, 0.68, 0.68),
    );
    let to_fire = if seat_side > 0.0 { 270.0 } else { 90.0 };
    camp.spot(CampSpotKind::Sit, seat_side * 1.45, 0.35, to_fire);
    camp.spot(CampSpotKind::Cook, 0.0, -1.35, 0.0);
    camp.spot(CampSpotKind::Guard, 0.4, 3.1, 0.0);
    camp.spot(CampSpotKind::Stand, -1.4, 1.9, 30.0);

    // Keep total clearing (`own_radius + CLEAR_M`) around ~5.5 m so surrounding
    // woods/thicket hug the bandit hideout tightly.
    camp.done(4.5, 3.0)
}

/// A flat roadside rest pad for a patrol: fire ring, canvas tents, supplies and a banner.
fn waycamp_plan(mut camp: Layout, seed: u32, shelters: usize, faction: Option<&str>) -> CampPlan {
    SmallCamp {
        fire: Burn {
            flame: 0.42,
            smoke: 0.45,
            intensity: 6.8,
            range: 11.0,
        },
        fire_up: 0.28,
        ring: (0.82, 0.9),
        trod: (5.4, 2.6),
        one_tent: (-1.2, -3.5, 16.0),
        two_tents: [(-2.5, -3.3, 28.0), (2.4, -3.2, -26.0)],
        tent_scale: 1.06,
        tent: (1.25, 1.5),
        mouth: (0.7, 1.55),
    }
    .pitch(&mut camp, shelters);

    // Faction banner planted prominently facing the road (+Z local).
    let is_redjaw = faction.is_some_and(|f| f.contains("redjaw") || f.contains("gnoll"));
    let key = if is_redjaw {
        "gnoll_banner"
    } else {
        "camp_banner"
    };
    let banner = camp.put_sunk(key, [2.8, 2.2], 0.0, 0.06, |p| {
        let p = p.with_scale(1.08);
        if is_redjaw {
            p
        } else {
            p.with_tint(faction_tint(faction))
        }
    });
    camp.solid(banner, 0.35, 2.7);

    // Crates & barrels supply pile.
    for (key, lx, lz, scale, turn) in [
        ("crate_prop", 3.1, -0.5, 1.05, 14.0),
        ("barrel", 3.4, -1.35, 1.02, 0.0),
        ("barrel", 2.75, -1.55, 0.96, 35.0),
    ] {
        camp.put_sunk(key, [lx, lz], turn, 0.03, |p| p.with_scale(scale));
    }
    camp.solid(camp.foot(3.1, -1.1), 0.9, 0.95);

    // Log seat beside the fire.
    let turn = 78.0 + (seed % 15) as f32;
    log_seat(&mut camp, [-2.2, 0.6], turn, Vec3::new(0.52, 0.7, 0.7));

    camp.spot(CampSpotKind::Sit, -1.55, 0.55, 90.0);
    camp.spot(CampSpotKind::Sit, 1.65, 0.4, 270.0);
    camp.spot(CampSpotKind::Cook, 0.0, -1.45, 0.0);
    camp.spot(CampSpotKind::Guard, 0.6, 3.8, 0.0);
    camp.spot(CampSpotKind::Guard, -2.0, 3.2, -18.0);
    camp.spot(CampSpotKind::Stand, 1.6, 2.2, 15.0);
    camp.done(6.5, 6.5)
}

/// Redjaw and frontier-wood lookout: a gnoll scaffold, a flaming brazier and a warning post.
fn gnoll_watch_post(mut camp: Layout) -> CampPlan {
    camp.trod(camp.foot(0.0, 0.0), 4.2);
    // Timber lookout scaffold perched at centre facing the road.
    let scaffold = camp.put_sunk("gnoll_scaffold", [0.0, 0.0], 0.0, 0.10, |p| p);
    camp.solid(scaffold, 1.65, 3.8);

    // Flaming gnoll brazier beside the scaffold.
    let brazier = camp.put_sunk("gnoll_brazier", [2.35, 0.85], 0.0, 0.05, |p| p);
    camp.solid(brazier, 0.55, 1.25);
    camp.fire(
        brazier.over(1.12),
        Burn {
            flame: 0.34,
            smoke: 0.36,
            intensity: 6.2,
            range: 10.5,
        },
    );

    // Gnoll banner & timber warning post flanking the lookout.
    let banner = camp.put_sunk("gnoll_banner", [-2.4, 1.1], -14.0, 0.06, |p| p);
    camp.solid(banner, 0.3, 3.0);
    camp.put_sunk("timber_warning_post", [2.8, 2.4], 12.0, 0.06, |p| p);

    camp.spot(CampSpotKind::Guard, 0.0, 2.65, 0.0);
    camp.spot(CampSpotKind::Guard, -2.0, 2.2, -18.0);
    camp.spot(CampSpotKind::Stand, 2.1, -1.2, 25.0);
    camp.spot(CampSpotKind::Sit, -1.5, -2.1, 30.0);
    camp.done(4.5, 4.2)
}

/// Crags, downs and the human factions' lookout: a low stone parapet arc, a waypost
/// lantern, a faction banner and a fire ring.
fn stone_watch_post(mut camp: Layout, seed: u32, faction: Option<&str>) -> CampPlan {
    camp.trod(camp.foot(0.0, 0.0), 4.2);
    // Low dry-stone parapet arc (6 weathered stone blocks) overlooking +Z.
    for i in 0..6 {
        let frac = i as f32 / 5.0 - 0.5;
        let ang = frac * 1.45;
        let rad = 2.65;
        let w = 1.05 + (noise::unit(noise::hash3(seed as u64, i, 7)) - 0.5) * 0.25;
        let h = 0.88 + (noise::unit(noise::hash3(seed as u64, i, 9)) - 0.5) * 0.22;
        let at = [rad * ang.sin(), rad * ang.cos()];
        let block = camp.put_sunk("__parapet", at, ang.to_degrees(), h * 0.42, |p| {
            p.with_stretch(Vec3::new(w * 1.15, h * 1.15, 0.78))
                .with_tint(rgb(188, 192, 186))
        });
        camp.solid(block, 0.58, h as f64);
    }

    // Sheltered campfire ring behind the parapet.
    let fire = camp.put("campfire_ring", -0.3, -1.0, 0.0, |p| p);
    camp.solid(fire, 0.78, 0.85);
    camp.fire(
        fire.over(0.24),
        Burn {
            flame: 0.34,
            smoke: 0.32,
            intensity: 5.8,
            range: 9.5,
        },
    );

    // Waypost lantern + faction-tinted camp banner flanking the parapet.
    let lantern = camp.put_sunk("waypost_lantern", [2.3, 1.3], 0.0, 0.05, |p| p);
    camp.lantern(lantern.over(2.05), 3.8, 8.5);
    camp.put_sunk("camp_banner", [-2.3, 1.2], 0.0, 0.05, |p| {
        p.with_tint(faction_tint(faction))
    });
    camp.put_sunk("crate_prop", [1.6, -1.4], 22.0, 0.03, |p| p);

    camp.spot(CampSpotKind::Guard, -0.7, 1.25, -10.0);
    camp.spot(CampSpotKind::Guard, 0.85, 1.2, 12.0);
    camp.spot(CampSpotKind::Sit, -1.6, -1.1, 80.0);
    camp.spot(CampSpotKind::Stand, 0.8, -2.2, 0.0);
    camp.done(4.5, 4.2)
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
    let id = looks
        .model_for(creature, variant)
        .map_err(|e| e.to_string())?;
    let model = &looks.models[id];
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
pub fn world_plans(
    camps: &[Camp],
    fronts: &[solvane_areas::fronts::Front],
    land: &solvane_areas::continent::Continent,
) -> Vec<CampPlan> {
    let height = |x, z| land.drawn_height(x, z);
    let mut result = plans(camps, height, |x, z| land.water_level(x, z));
    result.extend(outposts::stations(&land.map, height));
    result.extend(fronts.iter().flat_map(|f| war_camp::country(f, &land.map, &height)));
    result
}

/// What stands on one war front, its two camps first.
pub fn front_plans(front: &solvane_areas::fronts::Front, map: &WorldMap, height: &dyn Fn(f32, f32) -> f32) -> Vec<CampPlan> {
    let own = |p: &CampPlan| front.at.iter().any(|at| flat::dist(p.centre, [f64::from(at[0]), f64::from(at[1])]) < 1.0);
    let camps = outposts::stations(map, height).filter(own);
    camps.chain(war_camp::country(front, map, height)).collect()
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

/// How far past a trodden circle its ragged edge may reach (m).
const WEAR_EDGE_M: f32 = 2.0;

/// Round a vent the ground is bare this far past what it scalds (m), and so wet.
const SCALDED_M: f32 = 1.4;
const SCALDED_MUD: f32 = 0.45;

/// The ground of the camps, for the land: worn bare where it is trodden,
/// no trees or rocks on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CampGrounds {
    /// Trodden circles: x, z, radius (m), mud share (0 dry .. 1 mud).
    trodden: Vec<[f32; 4]>,
    /// Trodden circles among a bog's reed beds, as above.
    reedy: Vec<[f32; 4]>,
    /// Each camp's own ground: x, z, radius (m).
    own: Vec<[f32; 3]>,
    /// Which of each list may reach a point.
    near: [Nearby; 3],
}

impl CampGrounds {
    pub fn new(plans: &[CampPlan]) -> Self {
        let mut g = CampGrounds::default();
        for p in plans {
            for t in &p.trodden {
                let circle = [t[0] as f32, t[1] as f32, t[2] as f32, p.mud.clamp(0.0, 1.0)];
                g.trodden.push(circle);
                if p.bog && circle[2] >= BED_MIN_R {
                    g.reedy.push(circle);
                }
            }
            g.own
                .push([p.centre[0] as f32, p.centre[1] as f32, p.own_radius as f32]);
        }
        g.indexed()
    }

    /// With the ground round the steam vents of the open land: scalded bare, wet, and
    /// nothing grows out of a cone.
    pub fn with_vents(mut self, life: &LifeData, map: &WorldMap) -> Self {
        for v in life.regions.values().flat_map(|r| &r.vents).filter(|v| matches!(v.of, VentOf::Steam | VentOf::Melt | VentOf::Gas)) {
            let [x, z] = v.at(map).expect("checked when the region's file was read");
            self.trodden.push([x, z, v.radius + SCALDED_M, if v.of == VentOf::Steam { SCALDED_MUD } else { 0.0 }]);
            self.own.push([x, z, v.radius]);
        }
        self.indexed()
    }

    fn indexed(self) -> Self {
        let mut g = self;
        let reaching = |c: &[f32; 4], more: f32| [c[0], c[1], c[2] + more];
        g.near = [
            Nearby::new(g.trodden.iter().map(|c| reaching(c, WEAR_EDGE_M))),
            Nearby::new(g.reedy.iter().map(|c| reaching(c, BED_TO_M + 1.0))),
            Nearby::new(g.own.iter().map(|c| [c[0], c[1], c[2] + CLEAR_M])),
        ];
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
        for t in self.near[0].at(x, z).map(|i| &self.trodden[i]) {
            let d = flat::dist([x, z], [t[0], t[1]]);
            if d > t[2] + WEAR_EDGE_M {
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
    /// ([`CampPlan::bog`]) stands among wet hollows: beds of reeds on sodden
    /// ground in clumps round its trodden ground, beyond its stakes.
    pub fn bed(&self, x: f32, z: f32) -> f32 {
        let mut b: f32 = 0.0;
        for t in self.near[1].at(x, z).map(|i| &self.reedy[i]) {
            let d = flat::dist([x, z], [t[0], t[1]]);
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
        self.near[2]
            .at(x, z)
            .map(|i| self.own[i])
            .any(|c| flat::dist([x, z], [c[0], c[1]]) < c[2] + CLEAR_M)
    }
}

/// A fire with this much smoke or more is a beacon: its smoke stands over the
/// land as a dark pillar.
const PILLAR_SMOKE: f32 = 2.0;

/// The smoke of a camp's fire.
fn smoke_over(f: &CampFire) -> ParticleEmitter {
    // Big smoke begins a hand over its fire like small smoke does, not a
    // man's height up in the air.
    let lift = 0.65 - 0.6 * (f.smoke_scale - 0.5).max(0.0);
    let at = f.pos + Vec3::Y * lift;
    let smoke = ParticleEmitter::smoke(at, f.smoke_scale);
    if f.smoke_scale < PILLAR_SMOKE {
        return smoke;
    }
    // About 45 m high, leaning with the wind.
    smoke
        .with_rate(14.0)
        .with_lifetime(17.0)
        .with_velocity(Vec3::new(0.0, 3.4, 0.0))
        .with_velocity_jitter(Vec3::new(0.35, 0.5, 0.35))
        .with_acceleration(Vec3::new(0.16, 0.12, 0.06))
        .with_drag(0.06)
        .with_color(rgba(38, 34, 31, 130))
        .with_secondary_color(rgba(84, 76, 71, 60))
}

/// What [`PreparedCamps::spawn`] puts into the world.
#[derive(Debug, Default)]
pub struct CampDress {
    /// Where the fires burn (for positional crackle audio).
    pub fires: Vec<Vec3>,
    /// Where the war drums stand (their beat carries over the front).
    pub drums: Vec<Vec3>,
    pub solids: usize,
}

/// Lookup relative `.glb` path for a camp stage prop key (fallback when
/// `dress` is called without `LandLoader::take_camp_props()`).
fn prop_rel_path(key: &str) -> Option<&'static str> {
    prop_file(key).map(|(_, rel)| rel)
}

/// A prop of the camps and the small places by its name: its key and its file.
fn prop_file(key: &str) -> Option<(&'static str, &'static str)> {
    HABITAT_PROP_FILES.iter().chain(POCKET_PROP_FILES.iter()).find(|&&(k, _)| k == key).copied()
}

/// A batch is either generated here or already decoded by the land loader.
enum Batch {
    /// Its levels of detail, where it stands, and what of it stops a walker.
    Model(Vec<(PreparedMesh, f32)>, Vec<Place>, Vec<Footing>),
    Prop(&'static str, Vec<Place>),
}

impl Batch {
    fn model(levels: Vec<LodLevel>, places: Vec<Place>, body: Footing) -> Self {
        let levels = levels
            .into_iter()
            .map(|l| (l.mesh.prepare(), l.max_distance))
            .collect();
        Self::Model(levels, places, vec![body])
    }
}

/// Geometry, collision and lights in plan order. Keep the original bivouac
/// plans for Engine's box colliders without copying them or their meshes.
/// Mutate only via [`prepare`] and [`PreparedCamps::spawn`].
pub struct PreparedCamps {
    bivouacs: Vec<(PreparedCamp, Arc<EngineCampPlan>)>,
    fires: Vec<CampFire>,
    drums: Vec<Vec3>,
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
    let mut drums = Vec::new();
    for (ci, p) in plans.iter().enumerate() {
        if let Some(bp) = &p.bivouac {
            bivouacs.push((prepare_camp(bp, height, AGE)?, Arc::clone(bp)));
        } else {
            extra_solids.extend(p.solids.iter().map(post));
        }
        for (k, prop) in p.props.iter().enumerate() {
            if prop.key == "war_drum" {
                drums.push(prop.place.position + Vec3::Y * 1.5);
            }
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
                let levels = log_model(TreeSpecies::Oak, 77)?.lod_levels();
                let body = levels.last().map_or(Footing::None, |l| made_body(&l.mesh.build(), 0.35));
                batches.push(Batch::model(levels, places, body));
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
                        let trunk = Footing::Trunk { radius: model.trunk_radius, height: 5. };
                        batches.push(Batch::model(model.lod_levels(), mine, trunk));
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
                let body = rock_body(&rock.far);
                batches.push(Batch::model(rock.lod_levels(), places, body));
            }
            _ => match fieldwork::model(key)? {
                Some(mesh) => {
                    let mesh = mesh.prepare();
                    let body = made_body(mesh.built(), 0.3);
                    batches.push(Batch::Model(vec![(mesh, 320.)], places, vec![body]));
                }
                None => batches.push(Batch::Prop(key, places)),
            },
        }
    }
    Ok(PreparedCamps {
        bivouacs,
        fires,
        drums,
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
    pub fn spawn(self, world: &mut World, props: Option<CampProps>) -> EngineResult<CampDress> {
        self.pieces(props)?.all(world, &mut ())
    }

    /// The same cut into pieces, for frames that are seen.
    pub fn pieces(self, props: Option<CampProps>) -> EngineResult<Pieces<CampDress>> {
        let CampProps { meshes: mut props, bodies } = props.unwrap_or_default();
        let mut coming = Pieces::new(CampDress { drums: self.drums, ..CampDress::default() });
        for (mut camp, bp) in self.bivouacs {
            coming.put(0, move |world, _, out: &mut CampDress| {
                world.add_solids(camp.take_bodies())?;
                camp.spawn(world)?;
                out.solids += spawn_camp_solids(world, &bp)?.len();
                Ok(())
            });
        }
        for f in self.fires {
            coming.put(0, move |world, _, out| {
                if f.flames {
                    world.particles_mut().start(f.flames())?;
                    world.particles_mut().start(f.glow())?;
                    if f.smoke_scale > 0.01 {
                        world.particles_mut().start(smoke_over(&f))?;
                    }
                    out.fires.push(f.pos);
                }
                world.add_lamp(f.lamp()).map(|_| ())
            });
        }
        for (sign, foot) in self.signs {
            coming.put(0, move |world, _, _| {
                crate::signs::spawn_at(world, &sign, foot.x, foot.y, foot.z)?;
                for l in &sign.lights {
                    crate::signs::light_always(world, foot + l.at, l)?;
                }
                Ok(())
            });
        }
        let solid = |coming: &mut Pieces<CampDress>, solids: Vec<Solid>, counted: bool| {
            for some in solids.chunks(SOLIDS_IN_A_PIECE) {
                let some = some.to_vec();
                coming.put(0, move |world, _, out| {
                    out.solids += if counted { some.len() } else { 0 };
                    world.add_solids(some).map(|_| ())
                });
            }
        };
        solid(&mut coming, self.extra_solids, true);
        for batch in self.batches {
            match batch {
                Batch::Model(levels, places, body) => {
                    let stops = solids(&body, &places);
                    stand(&mut coming, "model", levels, places);
                    solid(&mut coming, stops, false);
                }
                Batch::Prop(key, places) => {
                    // `prepare` groups all placements of a key into one batch.
                    let parts = props.remove(key).ok_or_else(|| {
                        EngineError::InvalidValue(format!("missing prepared camp prop '{key}'"))
                    })?;
                    for part in parts {
                        stand(&mut coming, key, vec![(part, 260.0)], places.clone());
                    }
                    solid(&mut coming, bodies.solids(key, &places), false);
                }
            }
        }
        Ok(coming)
    }
}

/// Shapes that only stop a walker in one piece: they are cheap.
const SOLIDS_IN_A_PIECE: usize = 512;

/// One model of the camps, wherever it stands.
fn stand(coming: &mut Pieces<CampDress>, name: &'static str, levels: Vec<(PreparedMesh, f32)>, places: Vec<Place>) {
    let vertices = levels.iter().map(|(mesh, _)| mesh.vertex_count()).sum();
    coming.put(vertices, move |world, _, _| {
        let lod = world.spawn_lod_prepared(levels)?;
        for level in world.lod_levels(lod)? {
            world.set_name(level, name);
            world.set_passable(level, crate::prop_bodies::soft(name))?;
        }
        if let Err(e) = world.set_lod_places(lod, &places) {
            world.despawn_lod(lod);
            return Err(e);
        }
        Ok(())
    });
}

/// Synchronous convenience for calibration, including its on-disk fallback
/// for props absent from the borrowed set. Game entry uses [`prepare`].
pub fn dress_with_props(
    world: &mut World,
    plans: &[CampPlan],
    height: &(dyn Fn(f64, f64) -> f64 + Sync),
    land: &solvane_areas::continent::Continent,
    prepared_props: Option<&CampProps>,
) -> EngineResult<CampDress> {
    let prepared = prepare(plans, height, land)?;
    let mut props = CampProps::default();
    let mut files = vec![];
    for batch in &prepared.batches {
        let Batch::Prop(key, _) = batch else { continue };
        let parts = if let Some(parts) = prepared_props.and_then(|p| p.meshes.get(key)) {
            parts.clone()
        } else if let Some(rel) = prop_rel_path(key) {
            let root = crate::pockets::props_dir();
            crate::pockets::load_scene_prop(&root.join(rel), &root, key)?
        } else {
            Vec::new()
        };
        props.meshes.insert(*key, parts);
        files.extend(prop_rel_path(key).map(|rel| (*key, rel)));
    }
    props.bodies = PropBodies::of_files(&files, &props.meshes)?;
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
/// An emitter that Engine refuses stops the game where such a camp comes near.
#[test]
fn every_camp_fire_can_burn() {
    for hue in [Hue::Warm, Hue::Cold, Hue::Venom, Hue::Rift] {
        for (flame_scale, smoke_scale) in [(0.3, 0.2), (1.0, 1.0), (3.0, 2.5)] {
            let f = CampFire { pos: Vec3::ZERO, flames: true, flame_scale, smoke_scale, intensity: 3.0, range: 9.0, hue };
            for e in [f.flames(), f.glow(), smoke_over(&f)] {
                e.validate().unwrap();
            }
        }
    }
}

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
    let meshes = BTreeMap::from([("wall_tent", vec![part.clone(), part])]);
    let props = CampProps { meshes, ..CampProps::default() };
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
