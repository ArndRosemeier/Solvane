//! `GNOLL_MOBS=<camp>,<camp>...`: the creatures of these camps (ids of
//! `data/encounters/<place>.json`, or the start of ids: `hall_`) stand in their rooms, so
//! that a boss can be judged against its hall without the whole game.
//! `GNOLL_ACT=cast` or `aloft` shows them casting or in the air. Those that wait under the roof
//! hang there; `GNOLL_DROP=0.4` shows them so far down (0 to 1). Over a bowl stands the light of
//! its rite, `GNOLL_RITE=0.4` so far (0 to 1).
use super::{bad, root, setting};
use engine::prelude::*;
use solvane_areas::dungeon::Warren;
use solvane_game::bodies::hangs::{between, By, Hung, Threads};
use solvane_game::bodies::{lamps_low::LampsLow, moves::Doing, CreatureModels};
use solvane_game::bodies::sweeps::Sweeping;
use solvane_game::encounters::{CreatureLooks, EncountersFile};
use solvane_game::host::sweeps::Sweep;
use solvane_game::fx_bodies::FxBody;
use solvane_game::rites_shown::RiteLights;
use solvane_rules::{Rules, UnitId};
use std::path::Path;

/// One creature: its model and where it stands.
struct Dweller {
    camp: String,
    creature: String,
    model: String,
    at: Vec3,
    yaw_deg: f32,
    /// The roof it waits under.
    roof: Option<f32>,
    /// A bowl over which a rite is sung: how high its light is at the end (m).
    light_m: Option<f32>,
}

/// How the sweep of a camp stands (`Fittings::sweep`).
type SweepOf<'a> = &'a dyn Fn(&str) -> Option<Sweep>;

pub struct Dwellers {
    models: CreatureModels,
    all: Vec<Dweller>,
    doing: Doing,
    /// What each trails, glows or carries (`volumes` of its look).
    bodies: Vec<(EntityId, FxBody)>,
    rules: Rules,
    drop: Option<f32>,
    /// Who drinks the light, and whether it waits.
    eaters: Vec<(Vec3, bool)>,
    lamps: LampsLow,
    /// The rites, nearly sung (`GNOLL_RITE`, 0 to 1).
    rites: RiteLights,
    sung: f32,
}

impl Dwellers {
    /// Those `GNOLL_MOBS` names, or none.
    pub fn load(data: &Path, warren: &Warren) -> EngineResult<Option<Self>> {
        let Some(wanted) = setting("GNOLL_MOBS") else { return Ok(None) };
        let wanted: Vec<&str> = wanted.split(',').map(str::trim).collect();
        let file = EncountersFile::load(&data.join("encounters.json")).map_err(bad)?;
        let looks = CreatureLooks::load(&data.join("looks/creatures.json")).map_err(bad)?;
        let (mut ids, mut all, mut hung) = (vec![], Vec::<Dweller>::new(), vec![]);
        for camp in file.maps.values().flat_map(|m| &m.camps) {
            if !wanted.iter().any(|w| camp.id.starts_with(w)) {
                continue;
            }
            // A camp under the sky has no height: it stands on its terrace.
            let sky = || (warren.file().terraces.is_some()).then(|| warren.shape_height(camp.at[0], camp.at[1], f32::MIN));
            let Some(y) = camp.y.or_else(sky) else { continue };
            // A camp's height is a rough one: the floor within two metres of it.
            let floor = |x, z| {
                [0.0, -1.0, 1.0, -2.0, 2.0]
                    .iter()
                    .find_map(|d| warren.drawn_floor(x, y + d, z))
                    .unwrap_or(y)
            };
            // Of a nest one sees the thing itself: whoever is inside has not come out.
            let seen = if camp.nest.is_some() { 1 } else { camp.mobs.len() };
            for mob in &camp.mobs[..seen] {
                let [dx, dz] = mob.at;
                let (x, z) = (camp.at[0] + dx, camp.at[1] + dz);
                all.push(Dweller {
                    camp: camp.id.clone(),
                    creature: mob.creature.clone(),
                    model: looks.models_of(&mob.creature).map_err(bad)?[0].clone(),
                    at: Vec3::new(x, floor(x, z), z),
                    yaw_deg: mob.yaw_deg,
                    roof: None,
                    light_m: camp.nest.as_ref().and_then(|n| n.rite.as_ref()).map(|r| r.light_m),
                });
                hung.push(mob.hangs.is_some());
                ids.push(mob.creature.clone());
            }
        }
        if all.is_empty() {
            return Err(bad(format!("GNOLL_MOBS: no camp of {wanted:?} under the ground")));
        }
        let game = root().join("../../game");
        let models =
            CreatureModels::load(&game.join("assets/creatures"), &game.join("../assets"), looks, &ids)?;
        for (d, _) in all.iter_mut().zip(hung).filter(|(_, hung)| *hung) {
            let roof = warren.drawn_roof(d.at.to_array(), models.models[&d.model].girth_m * 0.7);
            d.roof = Some(roof.ok_or_else(|| bad(format!("no roof over the {} at {}", d.model, d.at)))?[0]);
        }
        let drop = setting("GNOLL_DROP").map(|t| t.parse().map_err(|e| bad(format!("GNOLL_DROP: {e}")))).transpose()?;
        let rules = Rules::load(data).map_err(bad)?;
        let sung = setting("GNOLL_RITE").map_or(Ok(0.9), |t| t.parse().map_err(|e| bad(format!("GNOLL_RITE: {e}"))))?;
        let act = setting("GNOLL_ACT").unwrap_or_default();
        let doing = Doing { casting: act == "cast", aloft: act == "aloft", ..Doing::default() };
        Ok(Some(Self { models, all, doing, bodies: vec![], rules, drop, eaters: vec![], lamps: LampsLow::default(), rites: RiteLights::default(), sung }))
    }

    pub fn spawn(&mut self, world: &mut World) -> EngineResult<()> {
        let mut threads = Threads::default();
        for (i, d) in (1..).zip(&self.all) {
            let m = &self.models.models[&d.model];
            let place = Place::new(d.at.x, d.at.y, d.at.z).with_yaw_deg(d.yaw_deg).with_scale(m.scale);
            let place = match d.roof {
                Some(roof) => {
                    let ai = &self.rules.ai.hangs;
                    let boss = self.rules.bestiary.bosses.iter().find(|b| b.id == d.creature);
                    let family = boss.map_or_else(|| self.rules.creature(&d.creature).map(|c| &c.family), |b| Ok(&b.family));
                    let kind = family.and_then(|f| self.rules.family(f)).map_err(bad)?;
                    let by = By::of(ai, |tag| kind.tags.iter().any(|t| t == tag));
                    if by == By::Feet {
                        self.eaters.push((d.at, self.drop.is_none()));
                    }
                    let up = Hung::default().pose(world, &mut threads, (ai, by), (i, true), place, m.height_m, 0., || Some(roof))?;
                    self.drop.map_or(up, |down| between(by, place, roof, m.height_m, down))
                }
                None => place,
            };
            let body = world.spawn_animated_shared(m.model.clone(), place)?;
            world.set_anim_graph(body, self.models.graph(&d.model))?;
            world.report(format!("dweller_{}", d.model), format!("{:.2?}", d.at));
            self.models.show_doing(world, body, &d.model, self.doing.hung(d.roof.is_some()))?;
            if let Some(smoke) = self.rules.mobs.sources.kinds.get(&d.creature).and_then(|s| s.smoke.as_ref()) {
                world.local_fog_mut().spawn(solvane_game::nests_shown::smoke_pool(d.at, smoke.radius_m))?;
            }
            self.bodies.push((body, FxBody::default()));
        }
        world.report("dwellers", self.all.len());
        Ok(())
    }

    /// Every frame: the volumes follow their bodies.
    pub fn update(&mut self, world: &mut World, frame: &Frame, sweep: SweepOf) -> EngineResult<()> {
        for (i, (d, (body, fx))) in self.all.iter().zip(&mut self.bodies).enumerate() {
            let medium = self.models.looks.medium_of(&d.creature, &d.model);
            let scale = self.models.models[&d.model].scale;
            if let Some(s) = sweep(&d.camp) {
                let perch = Place::new(d.at.x, d.at.y, d.at.z).with_yaw_deg(d.yaw_deg).with_scale(scale);
                let mut flies = Sweeping::default();
                // Its heading is the way it came in the last tenth of a second.
                flies.pose(Some(Sweep { since_s: s.since_s - 0.1, ..s }), perch, 0.);
                world.set_place(*body, flies.pose(Some(s), perch, 0.))?;
                self.models.show_doing(world, *body, &d.model, Doing { aloft: true, ..Doing::default() })?;
            }
            fx.update(world, *body, medium, d.at, d.yaw_deg, scale, true, frame.time, frame.dt, i as u32)?;
        }
        let lights: Vec<_> = (0..).zip(&self.all).filter_map(|(i, d)| Some((i as UnitId, d.at, self.sung, d.light_m?))).collect();
        self.rites.show(world, &lights, 1.0)?;
        self.lamps.update(world, &self.rules.ai.hangs.fire_eaters, &self.eaters, frame.dt)
    }
}
