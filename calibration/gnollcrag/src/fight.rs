//! `GNOLL_FIGHT=<camp>`: the first creature of that camp fights a hero in its
//! room, by the game's own rules: the host moves it, its wings carry it
//! (`bodies::wings`) and its blows show. The hero (another creature's body,
//! `GNOLL_HERO`, unhurt, of the class `GNOLL_CLASS`) starts the fight from
//! `GNOLL_FOE` ("x,z" from the camp) and runs after its foe from the 4th second. At `GNOLL_HALF` seconds (8) it drops to half health,
//! for what a boss does then.
use super::{bad, setting};
use engine::prelude::*;
use solvane_areas::dungeon::Warren;
use solvane_areas::{continent::Continent, Area};
use solvane_base::flat;
use solvane_game::bodies::{heading::Heading, moves::Doing, wings::Wings, CreatureModels};
use solvane_game::encounters::{CreatureLooks, EncountersFile};
use solvane_game::host::{Event, Host, Kit, TICK_HZ};
use solvane_game::intent::{Cheat, Intent, PlayerId};
use solvane_game::space::LandSpace;
use solvane_game::standalone::move_mobs;
use solvane_rules::fight::{Depths, FightEvent};
use std::path::Path;
use std::sync::Arc;

/// How near the hero keeps, and how fast it runs after its foe.
const NEAR_M: f32 = 4.0;
const RUN_MPS: f32 = 6.0;

pub struct Bout {
    host: Host,
    models: CreatureModels,
    warren: Arc<Warren>,
    beast: usize,
    beast_model: String,
    hero_model: String,
    me: PlayerId,
    hero: Vec3,
    bodies: Option<[EntityId; 2]>,
    wings: Wings,
    heading: Heading,
    half_s: f32,
    halved: bool,
    owed: f32,
    now: f32,
}

impl Bout {
    pub fn load(data: &Path, warren: &Arc<Warren>, area: &Arc<Area>, c: &Arc<Continent>) -> EngineResult<Option<Self>> {
        let Some(wanted) = setting("GNOLL_FIGHT") else { return Ok(None) };
        let file = EncountersFile::load(&data.join("encounters.json")).map_err(bad)?;
        let camp = file.sources(warren.id()).into_iter().find(|c| c.id == wanted);
        let mut camp = camp.ok_or_else(|| bad(format!("GNOLL_FIGHT: no camp {wanted}")))?;
        camp.mobs.truncate(1);
        let rules: &'static solvane_rules::Rules =
            Box::leak(Box::new(solvane_rules::Rules::load(data).map_err(bad)?));
        let land = LandSpace { area: area.clone(), continent: Some(c.clone()) };
        let mut host = Host::new(rules, land, "Veridia", vec![]);
        let (level, creature) = (camp.mobs[0].level, camp.mobs[0].creature.clone());
        let (at, near) = camp.home(0);
        let floor = |x: f32, z: f32, y: f32| {
            let steps = [0.0, -1.0, 1.0, -2.0, 2.0];
            steps.iter().find_map(|d| warren.drawn_floor(x, y + d, z)).unwrap_or(y)
        };
        let y = near.unwrap_or(0.0);
        host.spawn_camps(vec![camp], |x, z, y| Ok(floor(x, z, y.unwrap_or(0.0)))).map_err(bad)?;
        let beast = host.mobs().next().ok_or_else(|| bad("an empty camp"))?.unit;
        let off: Vec<f32> = setting("GNOLL_FOE")
            .unwrap_or_else(|| "20,0".into())
            .split(',')
            .map(|n| n.trim().parse().map_err(bad))
            .collect::<EngineResult<_>>()?;
        let (x, z) = (at[0] + off[0], at[1] + off[1]);
        let hero = Vec3::new(x, floor(x, z, y), z);
        let class = setting("GNOLL_CLASS").unwrap_or_else(|| "ranger".into());
        let me = host
            .join_as("Hero", Kit::new(&class, "human", level), hero.to_array(), 0.0)
            .map_err(bad)?;
        host.apply_intent(me, Intent::Cheat(Cheat::God(true)));
        host.apply_intent(me, Intent::Target(Some(beast as u32)));
        host.apply_intent(me, Intent::AutoAttack(true));
        let looks = CreatureLooks::load(&data.join("looks/creatures.json")).map_err(bad)?;
        let hero_is = setting("GNOLL_HERO").unwrap_or_else(|| "ivory_skeleton".into());
        let beast_model = looks.models_of(&creature).map_err(bad)?[0].clone();
        let hero_model = looks.models_of(&hero_is).map_err(bad)?[0].clone();
        let game = super::root().join("../../game");
        let (files, assets) = (game.join("assets/creatures"), game.join("../assets"));
        let models = CreatureModels::load(&files, &assets, looks, &[creature, hero_is])?;
        let half_s = setting("GNOLL_HALF").map_or(Ok(8.0), |s| s.parse().map_err(bad))?;
        let faces = host.mob(beast).expect("one camp, one beast").yaw_deg;
        let heading = Heading::new(faces).tall(models.models[&beast_model].height_m);
        Ok(Some(Self {
            heading,
            host,
            models,
            warren: warren.clone(),
            beast,
            beast_model,
            hero_model,
            me,
            hero,
            bodies: None,
            wings: Wings::default(),
            half_s,
            halved: false,
            owed: 0.0,
            now: 0.0,
        }))
    }

    /// One frame; where the beast is.
    pub fn play(&mut self, world: &mut World, dt: f32) -> EngineResult<Vec3> {
        if self.bodies.is_none() {
            let mut spawn = |name: &str| -> EngineResult<EntityId> {
                let body = world.spawn_animated_shared(self.models.models[name].model.clone(), Place::new(0.0, 0.0, 0.0))?;
                world.set_anim_graph(body, self.models.graph(name))?;
                Ok(body)
            };
            self.bodies = Some([spawn(&self.beast_model)?, spawn(&self.hero_model)?]);
        }
        let [beast, hero] = self.bodies.expect("spawned above");
        self.now += dt;
        let feet = self.host.mob(self.beast).expect("one camp, one beast").feet;
        let far = flat::dist(self.hero, feet);
        let walks = self.now > 4.0 && far > NEAR_M + 1.0;
        if walks {
            let step = flat::ahead(self.hero.to_array(), flat::yaw_to(self.hero, feet), RUN_MPS * dt);
            self.hero = Vec3::from_array(step);
        }
        self.hero.y = self.floor(self.hero.to_array());
        let faces = flat::yaw_to(self.hero, feet);
        self.host.put_player(self.me, self.hero.to_array(), faces);
        if self.now > self.half_s && !self.halved {
            self.halved = true;
            self.host.apply_intent(self.me, Intent::Cheat(Cheat::HalveTarget));
        }
        self.owed += dt * TICK_HZ;
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            self.host.tick();
        }
        let was = feet;
        let warren = self.warren.clone();
        move_mobs(&mut self.host, dt, &|m, [x, _, z]| {
            let y = m.feet[1];
            let floor = [0.0, -0.5, 0.5, -1.0, 1.0, -2.0, 2.0].iter().find_map(|d| warren.drawn_floor(x, y + d, z));
            Depths::dry(floor.unwrap_or(y))
        });
        self.show_blows(world, beast, hero)?;
        let m = self.host.mob(self.beast).expect("one camp, one beast");
        let (look, speed) = (&self.models.models[&self.beast_model], flat::dist(was, m.feet) / dt.max(1e-3));
        world.set_place(beast, Place::new(m.feet[0], m.feet[1], m.feet[2]).with_yaw_deg(self.heading.turn(m.yaw_deg, dt)).with_scale(look.scale))?;
        world.set_anim_value(beast, "speed", speed / look.scale)?;
        let aloft = self.wings.carry(&self.host, m, &self.models.looks.models[&self.beast_model], speed, look.height_m);
        self.models.show_doing(world, beast, &self.beast_model, Doing::of(self.host.fight(), self.beast, aloft, false))?;
        let scale = self.models.models[&self.hero_model].scale;
        world.set_place(hero, Place::new(self.hero.x, self.hero.y, self.hero.z).with_yaw_deg(faces).with_scale(scale))?;
        world.set_anim_value(hero, "speed", if walks { RUN_MPS / scale } else { 0.0 })?;
        println!(
            "bout {:.2} s: {:.1?} {speed:.1} m/s, foe {far:.1} m, aloft {aloft}",
            self.now, m.feet
        );
        Ok(Vec3::from_array(m.feet))
    }

    fn floor(&self, [x, y, z]: [f32; 3]) -> f32 {
        [0.0, -0.5, 0.5, -1.0, 1.0]
            .iter()
            .find_map(|d| self.warren.drawn_floor(x, y + d, z))
            .unwrap_or(y)
    }

    fn show_blows(&mut self, world: &mut World, beast: EntityId, hero: EntityId) -> EngineResult<()> {
        for e in self.host.take_events() {
            let Event::Fight(e) = &e.event else { continue };
            match e {
                FightEvent::Swing { unit, .. } | FightEvent::Used { unit, .. } if *unit == self.beast => {
                    self.models.blow(world, beast, &self.beast_model, self.host.fight(), *unit, e)?;
                }
                FightEvent::Swing { .. } => world.anim_trigger(hero, "attack")?,
                _ => {}
            }
        }
        Ok(())
    }
}
