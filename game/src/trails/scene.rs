//! One trail without the rest of the game, for the calibration scene of the land
//! (`calibration/continent`, view `trail`): the way it goes, what lies along it, and what a
//! camera behind whoever follows it sees.
use super::TrailShow;
use crate::host::trails::TrailBook;
use crate::host::{Host, Kit, OpenGround};
use crate::intent::{Intent, PlayerId};
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::life::trails::Lead;
use solvane_areas::life::{LevelField, LifeData};
use solvane_areas::overland_cells::{FixedCampMask, OverlandGuidelines};
use solvane_base::flat;
use solvane_rules::Rules;
use std::path::Path;
use std::sync::Arc;

pub struct TrailScene {
    host: Host,
    show: TrailShow,
    who: PlayerId,
    known: usize,
    end: usize,
    way: Vec<[f32; 2]>,
    /// Eye and what it looks at, one after the other.
    pub views: Vec<(Vec3, Vec3)>,
}

impl TrailScene {
    /// The trail `<region>/<id>`, at an hour in which it lies there.
    pub fn new(data: &Path, land: &Arc<Continent>, of: &str) -> Result<Self, String> {
        let rules: &'static Rules = Box::leak(Box::new(Rules::load(data).map_err(|e| e.to_string())?));
        let life = LifeData::load(data, &land.map).map_err(|e| e.to_string())?;
        let field = LevelField::new(&land.map, &life);
        let guide = Arc::new(OverlandGuidelines::new(land.map.seed, life, field, FixedCampMask::default()));
        let book = TrailBook::new(&guide, land, rules)?;
        let known = (book.trails.iter()).position(|k| format!("{}/{}", k.region, k.trail.id) == of).ok_or_else(|| format!("no trail {of}"))?;
        let mut host = Host::new(rules, OpenGround, "Veridia", vec![]).with_world_map(Arc::new(land.map.clone()));
        host.know_trails(book)?;
        let book = host.trails().clone();
        let trail = &book.trails[known];
        while host.trail_now(trail).is_none_or(|r| !(0.05..0.3).contains(&r.age)) {
            host.set_clock(host.clock_s() + 60.0);
        }
        let round = host.trail_now(trail).ok_or("it is gone again")?;
        // Eyes that miss nothing.
        let who = host.join_as("Tracker", Kit::new("rogue", "human", 60), trail.ends[round.end], 0.0)?;
        let may = guide.life().trail_ground(&land.map);
        let way = trail.trail.way(&book.rules, land, book.seed, round.n, round.end, &may).ok_or_else(|| format!("it finds no way to {:?} the {}th time", trail.ends[round.end], round.n))?;
        let over = |p: [f32; 2], up: f32| Vec3::new(p[0], land.drawn_height(p[0], p[1]) + up, p[1]);
        let mut views = vec![];
        for share in [0.3, 0.7, 0.93] {
            let k = 1 + ((way.len() - 3) as f32 * share) as usize;
            if trail.trail.light.is_some() {
                // After the light, which goes ahead of whoever follows it.
                let ahead = way[k..].iter().find(|p| flat::dist(way[k], **p) > 13.0).or(way.last());
                views.extend(ahead.map(|&a| (over(way[k], 2.2), over(a, 1.2))));
                continue;
            }
            // As the camera behind a player sees it, then as somebody who bends down.
            views.push((over(way[k - 1], 3.0), over(way[k + 1], 0.0)));
            let near = flat::ahead([way[k][0], 0.0, way[k][1]], flat::yaw_to(way[k], way[k + 1]), 1.6);
            views.push((over(way[k], 1.5), over([near[0], near[2]], 0.0)));
        }
        let (last, before) = (way[way.len() - 1], way[way.len() - 2]);
        for _ in 0..2 {
            views.push((over(before, 2.2), over(last, 0.0)));
        }
        let show = TrailShow::new(land.clone(), guide.clone());
        Ok(Self { host, show, who, known, end: round.end, way, views })
    }

    /// Everything near the eye, at once: a picture does not wait for it. The last view is the
    /// one after somebody has dug.
    pub fn update(&mut self, world: &mut World, view: usize) -> EngineResult<()> {
        let book = self.host.trails().clone();
        let known = &book.trails[self.known];
        if view + 1 == self.views.len() && matches!(known.trail.leads, Lead::Buried(_)) && !self.host.dug_up(known, self.end) {
            self.host.apply_intent(self.who, Intent::Interact(known.buried_id(self.end)));
        }
        for _ in 0..400 {
            self.show.update(world, &self.host, self.who, &|_| None, super::LOOKS_S)?;
            if self.show.settled() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        // A light goes ahead of whoever has walked here from where it hung.
        if known.trail.light.is_some() {
            let eye = self.views[view].0;
            let here = self.way.iter().position(|p| flat::dist(*p, eye) < 0.1).unwrap_or(0);
            for p in &self.way[..=here] {
                self.host.put_player(self.who, [p[0], eye.y, p[1]], 0.0);
                (0..4).try_for_each(|_| self.show.update(world, &self.host, self.who, &|_| None, 0.5))?;
            }
        }
        world.report("trail_pieces", self.show.shown.values().flat_map(|s| &s.pieces).filter(|p| p.laid).count());
        world.report("trail_reads", self.show.reads(&self.host).unwrap_or_default());
        world.check("the trail is there", !self.show.shown.is_empty());
        Ok(())
    }
}
