//! The dungeon's doors, levers, notes and chests, as the game makes them.
//! `GNOLL_OPEN=<id>,...` works these first: a door from the side it opens from (as many
//! blows as it takes), a lever and its door with it. `GNOLL_TIME=<s>`: the clock its vents go by stands
//! there (0; a vent hisses first, then blows). `GNOLL_TIME=9,11,12.5`: one second for each view of a
//! tour in turn (the last holds on), so that one run shows how a danger comes and goes.
use super::{bad, setting};
use engine::prelude::*;
use solvane_areas::dungeon::{DoorOpens, DoorSide, FixtureKind, Warren};
use solvane_areas::{continent::Continent, Area};
use solvane_base::flat;
use solvane_game::dungeon::delves::{DelveSet, DelveSetPlan};
use solvane_game::encounters::EncountersFile;
use solvane_game::host::{sweeps::Sweep, Host};
use solvane_game::intent::{Intent, PlayerId};
use solvane_game::space::LandSpace;
use std::path::Path;
use std::sync::Arc;

pub struct Fittings {
    host: Host,
    warren: Arc<Warren>,
    plan: Option<DelveSetPlan>,
    set: Option<DelveSet>,
    /// Who looks on, and has noticed what `GNOLL_NOTICED` names.
    who: PlayerId,
    /// The seconds of `GNOLL_TIME`, one for each view.
    times: Vec<f32>,
}

impl Fittings {
    pub fn load(data: &Path, props: &Path, warren: &Arc<Warren>, area: &Arc<Area>, c: &Arc<Continent>) -> EngineResult<Self> {
        let plan = DelveSetPlan::prepare(std::slice::from_ref(warren), props)?;
        let rules: &'static solvane_rules::Rules = Box::leak(Box::new(solvane_rules::Rules::load(data).map_err(bad)?));
        let land = LandSpace { area: area.clone(), continent: Some(c.clone()) };
        let mut host = Host::new(rules, land, "Veridia", vec![]);
        plan.rules().install(&mut host).map_err(bad)?;
        // Who sweeps over a bridge sits on a crag: without that camp the air stays empty.
        let fly = |id: &str| warren.fittings.hazards.iter().any(|z| z.flies.as_ref().is_some_and(|f| f.by == id));
        let camps = EncountersFile::load(&data.join("encounters.json")).map_err(bad)?.sources(warren.id());
        let camps = camps.into_iter().filter(|camp| fly(&camp.id)).collect();
        host.spawn_camps(camps, |x, z, y| y.and_then(|y| warren.drawn_floor(x, y, z)).ok_or("no floor".into())).map_err(bad)?;
        for id in setting("GNOLL_OPEN").iter().flat_map(|ids| ids.split(',')) {
            open(&mut host, warren, id.trim())?;
        }
        let who = host.join("Eve", warren.bounds().0, 0.);
        for id in setting("GNOLL_NOTICED").iter().flat_map(|ids| ids.split(',')) {
            stand_at(&mut host, warren, who, id.trim(), 1.2, 10)?;
            if !host.noticed(who, id.trim()) {
                return Err(bad(format!("GNOLL_NOTICED: {id} is not noticed from a step before it")));
            }
        }
        let second = |at: &str| at.trim().parse::<f32>().map_err(|_| bad(format!("GNOLL_TIME: {at} is not a number of seconds")));
        let times = setting("GNOLL_TIME").iter().flat_map(|list| list.split(',')).map(second).collect::<EngineResult<Vec<_>>>()?;
        let mut all = Self { warren: warren.clone(), host, plan: Some(plan), set: None, who, times };
        all.clock(0);
        Ok(all)
    }

    /// The sweep that the first of this camp is flying.
    pub fn sweep(&self, camp: &str) -> Option<Sweep> {
        self.host.mobs().filter(|m| self.host.camps()[m.camp].id == camp).find_map(|m| self.host.sweep_of(m))
    }

    /// Moves the clock on to the second that `GNOLL_TIME` names for this view.
    pub fn clock(&mut self, view: usize) {
        let Some(at) = self.times.get(view).or(self.times.last()).copied() else { return };
        while self.host.time_s() < at {
            self.host.tick();
        }
    }

    /// The second its clock stands at.
    pub fn time_s(&self) -> f32 {
        self.host.time_s()
    }

    /// Every frame.
    pub fn show(&mut self, world: &mut World, dt: f32) -> EngineResult<()> {
        if let Some(plan) = self.plan.take() {
            self.set = Some(plan.spawn(world, &self.host, std::slice::from_ref(&self.warren))?);
        }
        // (Whoever looks on stands where the camera is: what gives a secret away is shown to them.)
        let eye = world.camera().eye();
        self.host.put_player(self.who, [eye.x, eye.y - 1.7, eye.z], 0.);
        self.set.as_mut().map_or(Ok(()), |set| set.sync(world, &self.host, self.who, dt))
    }
}

/// Puts `who` `out` metres before the secret `id` for so many ticks.
fn stand_at(host: &mut Host, warren: &Warren, who: PlayerId, id: &str, out: f32, ticks: u32) -> EngineResult<()> {
    let s = warren.fittings.secrets.iter().find(|s| s.id == id).ok_or_else(|| bad(format!("no secret {id} in {}", warren.id())))?;
    let room = flat::ahead(s.at, s.yaw_deg, 9.);
    host.put_player(who, s.before(room, out), 0.);
    for _ in 0..ticks {
        host.tick();
    }
    Ok(())
}

fn open(host: &mut Host, warren: &Warren, id: &str) -> EngineResult<()> {
    let fixture = warren.fittings.fixtures.iter().find(|f| f.id == id);
    let fixture = fixture.ok_or_else(|| bad(format!("GNOLL_OPEN: no {id} in {}", warren.id())))?;
    let behind = matches!(&fixture.kind, FixtureKind::ProgressDoor(spec)
        if matches!(spec.opens, DoorOpens::Hand { from: Some(DoorSide::Behind), .. } | DoorOpens::Mimic { from: Some(DoorSide::Behind) }));
    let feet = flat::ahead(fixture.at, fixture.yaw_deg, if behind { -1.4 } else { 1.4 });
    let who = host.join("Ada", feet, fixture.yaw_deg);
    // A false wall is leaned on.
    if warren.false_walls().any(|s| s.id == id) {
        stand_at(host, warren, who, id, 0.3, 30)?;
    }
    for _ in 0..5 {
        if host.mechanism_open(id) {
            break;
        }
        host.apply_intent(who, Intent::Interact(id.into()));
    }
    host.leave(who);
    if host.mechanism_open(id) {
        return Ok(());
    }
    Err(bad(format!("GNOLL_OPEN: {id} does not open: it waits for a boss, or for a key or a lever to name here first")))
}
