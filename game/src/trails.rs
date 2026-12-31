//! The trails of the open land as one player sees them (docs/overland/trails.md). Whether a
//! trail lies there now and who has the cunning for it the host's side says ([`Host::trail_now`],
//! [`Host::sees_trail`]), alike on every seat; here its prints are laid on the ground, the grass
//! is pressed down along it, and whoever stands over it reads it. Everybody sees what was dug.
mod check;
mod left;
mod lights;
pub mod scene;

use crate::host::trails::{reading, KnownTrail};
use crate::host::Host;
use crate::intent::PlayerId;
use engine::parallel::Job;
use engine::prelude::*;
use left::{earth, Laid, Stretch};
use solvane_areas::continent::Continent;
use solvane_areas::life::trails::{Lead, Round};
use solvane_areas::noise::hash3;
use solvane_areas::overland_cells::OverlandGuidelines;
use solvane_base::flat;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Points of a way in one stretch of prints: 25 m.
const PIECE: usize = 5;
/// A stretch is laid within this of the eye, and taken up beyond the second (m).
const LAID_M: f32 = 75.;
const TAKEN_UP_M: f32 = 95.;
/// The grass lies down along a trail this near (m).
const TRODDEN_M: f32 = 60.;
/// A trail whose end is no farther than its length and this is looked after (m).
const TENDED_M: f32 = 120.;
/// Turned earth is there within this of the eye, and gone beyond the second (m).
const EARTH_M: f32 = 140.;
const EARTH_GONE_M: f32 = 170.;
/// How often one looks again which trails there are (s), and whether it rained on one.
const LOOKS_S: f32 = 1.;
const RAIN_S: f32 = 20.;
/// A print can be read from here (m).
const READS_M: f32 = 2.4;
/// What it tells is shown so long at first, and again for whoever stands still so long (s).
const TOLD_S: f32 = 7.;
const STANDS_S: f32 = 0.6;

/// A trail near the eye that this player sees.
struct Shown {
    round: Round,
    washed: bool,
    rain_in: f32,
    walking: Option<Job<Option<Vec<Vec2>>>>,
    way: Vec<Vec2>,
    /// Its prints. A light that leads has none.
    pieces: Vec<Piece>,
    light: lights::Lead,
}

#[derive(Default)]
struct Piece {
    laid: bool,
    entity: Option<EntityId>,
    sign: Option<Vec3>,
}

/// Disturbed earth, or the hole.
struct Earth {
    at: Vec3,
    open: bool,
    making: Option<Job<EngineResult<PreparedMesh>>>,
    entity: Option<EntityId>,
}

/// The one keeper of what trails add to the drawn world.
pub struct TrailShow {
    land: Arc<Continent>,
    guide: Arc<OverlandGuidelines>,
    shown: BTreeMap<usize, Shown>,
    earths: BTreeMap<(usize, usize), Earth>,
    /// The stretch a thread is laying now: whose, which one, and of which time.
    laying: Option<(usize, usize, (u64, bool), Job<EngineResult<Laid>>)>,
    looks_in: f32,
    trodden: Vec<Trodden>,
    /// The trail underfoot, how long it has been, and how long one has stood still on it.
    underfoot: Option<(usize, f32, f32)>,
    feet: Vec3,
    /// `SOLVANE_DEMO=trail`.
    pub check: Option<check::TrailCheck>,
}

impl TrailShow {
    pub fn new(land: Arc<Continent>, guide: Arc<OverlandGuidelines>) -> Self {
        Self {
            land,
            guide,
            shown: BTreeMap::new(),
            earths: BTreeMap::new(),
            laying: None,
            looks_in: 0.,
            trodden: vec![],
            underfoot: None,
            feet: Vec3::ZERO,
            check: check::TrailCheck::from_settings(),
        }
    }

    /// Once a frame. `tall` says how high a creature stands.
    pub fn update(&mut self, world: &mut World, host: &Host, who: PlayerId, tall: &dyn Fn(&str) -> Option<f32>, dt: f32) -> EngineResult<()> {
        let eye = world.camera().eye();
        self.looks_in -= dt;
        if self.looks_in <= 0. {
            self.looks_in = LOOKS_S;
            self.look_round(world, host, who, eye)?;
            self.tread(world, eye)?;
        }
        self.lay(world, host, eye, tall)?;
        self.lead(world, host, dt)?;
        self.dig(world)?;
        self.stand_over(host, who, dt);
        Ok(())
    }

    /// The demo's part of a frame; it may set the world's clock.
    pub fn demo(&mut self, world: &mut World, host: &mut Host, who: PlayerId, clock_s: &mut f64, dt: f32) {
        if let Some(mut check) = self.check.take() {
            check.step(self, world, host, who, clock_s, dt);
            self.check = Some(check);
        }
    }

    /// Nothing is being made at the moment.
    fn settled(&self) -> bool {
        self.laying.is_none() && self.shown.values().all(|s| s.walking.is_none()) && self.earths.values().all(|e| e.making.is_none())
    }

    /// Which trails there are now, and which earth is near.
    fn look_round(&mut self, world: &mut World, host: &Host, who: PlayerId, eye: Vec3) -> EngineResult<()> {
        let book = host.trails().clone();
        let shown_to_all = self.check.as_ref().and_then(|c| c.of);
        for (i, known) in book.trails.iter().enumerate() {
            let near = known.ends.iter().map(|e| flat::dist(eye, *e)).fold(f32::INFINITY, f32::min);
            let long = known.trail.length_m.unwrap_or(book.rules.length_m);
            let round = (near < long + TENDED_M && (shown_to_all == Some(i) || host.sees_trail(who, known))).then(|| host.trail_now(known)).flatten();
            let was = self.shown.get(&i).map(|s| (s.round.n, s.round.end));
            if was.is_some() && was != round.map(|r| (r.n, r.end)) {
                self.forget(world, i)?;
            }
            if let Some(round) = round {
                if let Some(s) = self.shown.get_mut(&i) {
                    s.round = round;
                } else {
                    self.shown.insert(i, self.begin(known, round, book.seed, &book.rules)?);
                }
                self.rain(world, host, i, known);
            }
            self.look_at_earth(world, host, i, known, eye)?;
        }
        Ok(())
    }

    fn begin(&self, known: &KnownTrail, round: Round, seed: u64, rules: &solvane_areas::life::trails::TrailRules) -> EngineResult<Shown> {
        let (land, guide, trail, rules) = (self.land.clone(), self.guide.clone(), known.trail.clone(), rules.clone());
        let walking = Job::start("a trail's way", move || {
            let may = guide.life().trail_ground(&land.map);
            let way = trail.way(&rules, &land, seed, round.n, round.end, &may)?;
            Some(way.into_iter().map(Vec2::from).collect())
        })?;
        Ok(Shown { round, washed: false, rain_in: 0., walking: Some(walking), way: vec![], pieces: vec![], light: Default::default() })
    }

    /// Rain since it was made has washed the prints away. Hair, dung and broken twigs stay.
    fn rain(&mut self, world: &mut World, host: &Host, i: usize, known: &KnownTrail) {
        let Some(s) = self.shown.get_mut(&i) else { return };
        s.rain_in -= LOOKS_S;
        if s.rain_in > 0. {
            return;
        }
        s.rain_in = RAIN_S;
        let old_h = s.round.age * host.trails().rules.lies_h;
        let washed = host.washed_hours_ago(known.ends[s.round.end], old_h).is_some();
        if washed != s.washed {
            s.washed = washed;
            for piece in &mut s.pieces {
                take_up(world, piece);
            }
        }
    }

    fn forget(&mut self, world: &mut World, i: usize) -> EngineResult<()> {
        let Some(mut s) = self.shown.remove(&i) else { return Ok(()) };
        s.pieces.iter_mut().for_each(|piece| take_up(world, piece));
        s.light.put_out(world)
    }

    /// The lights go ahead of whoever is near them.
    fn lead(&mut self, world: &mut World, host: &Host, dt: f32) -> EngineResult<()> {
        let book = host.trails();
        let mut feet: Option<Vec<Vec2>> = None;
        for (&i, s) in &mut self.shown {
            let Some(kind) = book.trails[i].trail.light.filter(|_| s.way.len() > 1) else { continue };
            let feet = feet.get_or_insert_with(|| host.players().map(|(_, p)| Vec2::new(p.feet[0], p.feet[2])).collect());
            s.light.follow(&s.way, kind, feet, dt);
            s.light.show(world, &s.way, &|x, z| self.land.drawn_height(x, z).max(self.land.water_level(x, z).unwrap_or(f32::MIN)))?;
        }
        Ok(())
    }

    /// One stretch at a time comes, on a thread beside the frame; far ones go.
    fn lay(&mut self, world: &mut World, host: &Host, eye: Vec3, tall: &dyn Fn(&str) -> Option<f32>) -> EngineResult<()> {
        if let Some(laid) = self.laying.as_ref().and_then(|(.., job)| job.poll()) {
            let (i, k, of, _) = self.laying.take().expect("just polled");
            let laid = laid.map_err(EngineError::InvalidValue)??;
            // (The trail may have gone, or been washed, while it was made.)
            if let Some(s) = self.shown.get_mut(&i).filter(|s| (s.round.n, s.washed) == of) {
                let piece = &mut s.pieces[k];
                piece.sign = laid.sign;
                piece.laid = true;
                if let Some(mesh) = laid.mesh {
                    let id = world.place_prepared(mesh, Place::new(laid.at.x, laid.at.y, laid.at.z))?;
                    world.set_passable(id, true)?;
                    piece.entity = Some(id);
                }
            }
        }
        let book = host.trails().clone();
        let mut next: Option<(f32, usize, usize)> = None;
        for (&i, s) in &mut self.shown {
            if let Some(way) = s.walking.as_ref().and_then(Job::poll) {
                s.walking = None;
                s.way = way.map_err(EngineError::InvalidValue)?.unwrap_or_else(|| {
                    crate::gnote!("trails: {} finds no way", book.trails[i].trail.id);
                    vec![]
                });
                let prints = if book.trails[i].trail.light.is_some() { 0 } else { s.way.len().saturating_sub(1).div_ceil(PIECE) };
                s.pieces = (0..prints).map(|_| Piece::default()).collect();
            }
            for (k, piece) in s.pieces.iter_mut().enumerate() {
                let far = flat::dist(eye, s.way[(k * PIECE + PIECE / 2).min(s.way.len() - 1)]);
                if piece.laid && far > TAKEN_UP_M {
                    take_up(world, piece);
                } else if !piece.laid && far < LAID_M && next.is_none_or(|(d, ..)| far < d) {
                    next = Some((far, i, k));
                }
            }
        }
        if let (None, Some((_, i, k))) = (&self.laying, next) {
            let (s, known) = (&self.shown[&i], &book.trails[i]);
            let stretch = self.stretch(s, k, known, tall);
            let land = self.land.clone();
            let job = Job::start("prints", move || stretch.lay(&|x, z| land.drawn_height(x, z)))?;
            self.laying = Some((i, k, (s.round.n, s.washed), job));
        }
        Ok(())
    }

    fn stretch(&self, s: &Shown, k: usize, known: &KnownTrail, tall: &dyn Fn(&str) -> Option<f32>) -> Stretch {
        let (from, to) = (k * PIECE, (k * PIECE + PIECE).min(s.way.len() - 1));
        let all = (s.way.len() - 1) as f32;
        let first = s.way[from];
        let seed = hash3(s.round.n, first.x as i64, first.y as i64);
        let signs = &known.trail.signs;
        Stretch {
            way: s.way[from..=to].to_vec(),
            share: [from as f32 / all, to as f32 / all],
            prints: known.trail.prints.clone(),
            // Every other stretch or so, and always where the rain has left nothing else.
            sign: signs.get(seed as usize % signs.len().max(1)).copied().filter(|_| s.washed || seed >> 8 & 1 == 0),
            walkers: s.round.count,
            // A man's boots are a man's; a beast's prints go by how high it stands, a wolf being 1 m.
            size: tall(&known.trail.maker).map_or(1., |m| m.clamp(0.75, 2.4)),
            age: s.round.age,
            snow: self.land.snow_role(self.land.region_index(first.x, first.y)).is_some(),
            washed: s.washed,
            seed,
        }
    }

    /// The grass lies down along the nearest trails, and round what was buried.
    fn tread(&mut self, world: &mut World, eye: Vec3) -> EngineResult<()> {
        let mut lines = vec![];
        for s in self.shown.values().filter(|s| !s.washed && !s.pieces.is_empty()) {
            let all = s.way.len().max(2) - 1;
            for (k, part) in s.way.chunks(PIECE).enumerate() {
                // (Each runs on to the first point of the next.)
                let from = k * PIECE;
                let line = s.way[from..(from + part.len() + 1).min(s.way.len())].to_vec();
                let far = line.iter().map(|&p| flat::dist(eye, p)).fold(f32::INFINITY, f32::min);
                if far < TRODDEN_M && line.len() > 1 {
                    let share = from as f32 / all as f32;
                    let half_width = 0.26 + 0.3 * (s.round.count.min(4) - 1) as f32;
                    let flat = (0.6 + 0.35 * share - 0.3 * s.round.age).clamp(0.2, 1.);
                    lines.push((far, Trodden { line, half_width, flat }));
                }
            }
        }
        for e in self.earths.values().filter(|e| e.entity.is_some()) {
            let at = Vec2::new(e.at.x, e.at.z);
            let line = vec![at - Vec2::X * 0.3, at + Vec2::X * 0.3];
            lines.push((flat::dist(eye, at), Trodden { line, half_width: 1.5, flat: 1. }));
        }
        lines.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut left = engine::trodden::MAX_TRODDEN;
        let lines: Vec<_> = (lines.into_iter().map(|(_, l)| l))
            .take_while(|l| {
                let fits = l.line.len() < left;
                left = left.saturating_sub(l.line.len());
                fits
            })
            .collect();
        if lines != self.trodden {
            world.set_trodden(&lines)?;
            self.trodden = lines;
        }
        Ok(())
    }

    /// The earth over what is buried is there for everybody, trail or none.
    fn look_at_earth(&mut self, world: &mut World, host: &Host, i: usize, known: &KnownTrail, eye: Vec3) -> EngineResult<()> {
        if !matches!(known.trail.leads, Lead::Buried(_)) {
            return Ok(());
        }
        for (end, &at) in known.ends.iter().enumerate() {
            let (far, open) = (flat::dist(eye, at), host.dug_up(known, end));
            let there = self.earths.get(&(i, end)).map(|e| e.open);
            if there.is_some() && far > EARTH_GONE_M {
                let gone = self.earths.remove(&(i, end));
                if let Some(id) = gone.and_then(|e| e.entity) {
                    world.despawn(id);
                }
            } else if far < EARTH_M && there != Some(open) {
                let (land, at) = (self.land.clone(), Vec3::from(at));
                let seed = hash3(at.x.to_bits().into(), at.z.to_bits().into(), 0xEA27);
                let making = Job::start("turned earth", move || earth(&|x, z| land.drawn_height(at.x + x, at.z + z) - at.y, open, seed))?;
                // (The heap stays until the hole is there.)
                let entity = self.earths.remove(&(i, end)).and_then(|e| e.entity);
                self.earths.insert((i, end), Earth { at, open, making: Some(making), entity });
            }
        }
        Ok(())
    }

    fn dig(&mut self, world: &mut World) -> EngineResult<()> {
        for e in self.earths.values_mut() {
            let Some(made) = e.making.as_ref().and_then(Job::poll) else { continue };
            e.making = None;
            let mesh = made.map_err(EngineError::InvalidValue)??;
            let id = world.place_prepared(mesh, Place::new(e.at.x, e.at.y, e.at.z))?;
            world.set_passable(id, true)?;
            if let Some(before) = e.entity.replace(id) {
                world.despawn(before);
            }
        }
        Ok(())
    }

    /// Whose tracks are underfoot, and how long already.
    fn stand_over(&mut self, host: &Host, who: PlayerId, dt: f32) {
        let feet = host.player(who).map_or(self.feet, |p| Vec3::from(p.feet));
        let moved = flat::dist(feet, self.feet) > 0.4 * dt;
        self.feet = feet;
        let here = |s: &Shown| if s.washed {
            s.pieces.iter().any(|p| p.sign.is_some_and(|at| flat::dist(at, feet) < READS_M))
        } else {
            s.pieces.iter().any(|p| p.laid) && s.way.windows(2).any(|w| flat::to_line(feet, w[0], w[1]).0 < READS_M)
        };
        let now = self.shown.iter().find(|(_, s)| here(s)).map(|(&i, _)| i);
        self.underfoot = now.map(|i| match self.underfoot {
            Some((was, told, still)) if was == i => (i, told + dt, if moved { 0. } else { still + dt }),
            _ => (i, 0., 0.),
        });
    }

    /// What the print underfoot tells, while it is new to whoever walks here, or they stand and look.
    pub fn reads(&self, host: &Host) -> Option<String> {
        let (i, told, still) = self.underfoot?;
        let s = self.shown.get(&i).filter(|_| told < TOLD_S || still > STANDS_S)?;
        let k = (0..s.way.len()).min_by(|&a, &b| flat::dist(self.feet, s.way[a]).total_cmp(&flat::dist(self.feet, s.way[b])))?;
        // (A few steps on, so that a bend in it does not turn the whole trail.)
        let (from, to) = (k.min(s.way.len().saturating_sub(4)), (k + 3).min(s.way.len() - 1));
        Some(reading(host.trails().trails.get(i)?, &s.round, flat::yaw_to(s.way[from], s.way[to])))
    }
}

fn take_up(world: &mut World, piece: &mut Piece) {
    if let Some(id) = piece.entity.take() {
        world.despawn(id);
    }
    *piece = Piece::default();
}
