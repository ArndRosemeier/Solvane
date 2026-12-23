//! The Long Aqueduct: two tiers of arches that carried water from the hills
//! to the old city, level over the roofs beside the road inland (the Broken
//! Aqueduct in the fields east of the town is the same line). The town grew
//! under and through it: a pier stands only where the plan leaves its foot
//! free, so the missing piers and fallen bays are where houses, streets and
//! the wall took the ground, and wear takes more the further out it runs.

use super::super::super::{beam, Art};
use super::fit::Ground;
use super::stone::{cut, fine, tumbled, Stonework};
use engine::prelude::*;
use engine::rng::{smoothstep, SplitMix64};
use engine::settlement::town::{StreetKind, TownPlan, TownStreet};
use solvane_base::flat;

/// From pier to pier, m.
const PITCH: f32 = 24.;
/// A pier may stand this far off its place to find free ground, m.
const SLACK: [f32; 13] = [0., 1., -1., 2., -2., 3., -3., 4., -4., 5., -5., 6., -6.];
/// A pier along and across the line, m.
const PIER: Vec2 = Vec2::new(6., 8.);
/// The ground a pier's foot is levelled over, m round its middle.
const FOOT_R: f32 = 5.;
/// The lower tier's top above the market's level, m: over the roofs.
const DECK: f32 = 38.;
const CORNICE: f32 = 1.6;
/// The upper tier's piers, m.
const UPPER: f32 = 13.;
const UPPER_PIER: Vec2 = Vec2::new(3.4, 6.2);
/// The water channel on top, m.
const CHANNEL: f32 = 2.;
/// How deep a pier stands in the ground, m.
const SUNK: f32 = 1.2;
/// Bays to a group of stone.
const GROUP: usize = 2;

pub(super) struct Slot {
    /// Where along the line, m.
    pub(super) t: f32,
    /// Whether the plan leaves a pier's foot free here.
    pub(super) stands: bool,
}

/// Pier places from `from` to `to` along a line, each as near its regular
/// place as free ground allows; a place with none is left empty.
pub(super) fn walk(free: impl Fn(f32) -> bool, from: f32, to: f32) -> Vec<Slot> {
    let mut out = vec![];
    let mut t = from;
    while t <= to {
        match SLACK.iter().map(|k| t + k).find(|&s| free(s)) {
            Some(s) => {
                out.push(Slot { t: s, stands: true });
                t = s + PITCH;
            }
            None => {
                out.push(Slot { t, stands: false });
                t += PITCH;
            }
        }
    }
    out
}

/// What a line is worth: piers standing side by side carry arches, a long
/// run of them is the skyline, and the stretch before `heart` (by the
/// market) is where everyone sees it.
pub(super) fn worth(slots: &[Slot], heart: f32) -> f32 {
    let (mut worth, mut run, mut bays) = (0., 0., 0f32);
    for (i, s) in slots.iter().enumerate() {
        if s.stands && i > 0 && slots[i - 1].stands {
            run += if s.t < heart { 3. } else { 1. };
            bays += 1.;
        }
        if !s.stands || i + 1 == slots.len() {
            worth += run * bays.sqrt();
            (run, bays) = (0., 0.);
        }
    }
    worth
}

/// Whether the plan leaves room for a pier at `p` on a line along `dir`:
/// its middle and its four quarters clear, on dry ground.
pub(super) fn fits(ground: &Ground, p: Vec2, dir: Vec2) -> bool {
    let (u, v) = (dir * (PIER.x * 0.25), dir.perp() * (PIER.y * 0.3));
    ground.clear(p) >= PIER.x * 0.5 + 0.2
        && [u + v, u - v, -u + v, -u - v]
            .iter()
            .all(|q| ground.clear(p + *q) >= PIER.x * 0.25 + 0.1)
        && ground.dry(p)
}

pub(super) struct Course {
    pub(super) origin: Vec2,
    pub(super) dir: Vec2,
    pub(super) slots: Vec<Slot>,
    /// Where the line leaves the town wall, m along it.
    pub(super) wall: Option<f32>,
}

impl Course {
    pub(super) fn at(&self, t: f32) -> Vec2 {
        self.origin + self.dir * t
    }

    fn yaw_deg(&self) -> f32 {
        flat::yaw_along_x(self.dir)
    }
}

/// The way a street runs out of town from its end by the market.
fn way_out(s: &TownStreet, centre: Vec2, reach: f32) -> Vec2 {
    let n = s.pts.len() / 2;
    let p = |i: usize| Vec2::new(s.pts[2 * i] as f32, s.pts[2 * i + 1] as f32);
    if n < 2 {
        return Vec2::ZERO;
    }
    let forward = (p(0) - centre).length() <= (p(n - 1) - centre).length();
    let at = |i: usize| if forward { p(i) } else { p(n - 1 - i) };
    let far = (1..n).map(at).find(|q| (*q - at(0)).length() >= reach);
    (far.unwrap_or(at(n - 1)) - at(0)).normalize_or_zero()
}

/// The road inland: the one that leaves most nearly opposite the sea road.
fn inland(plan: &TownPlan) -> Option<Vec2> {
    let centre = Vec2::new(plan.centre[0] as f32, plan.centre[1] as f32);
    let reach = plan.radius as f32;
    let sea = way_out(plan.harbour_way()?, centre, reach);
    plan.streets
        .iter()
        .filter(|s| s.kind == StreetKind::Road)
        .map(|s| way_out(s, centre, reach))
        .min_by(|a, b| a.dot(sea).total_cmp(&b.dot(sea)))
}

/// How far past the town's radius the line is followed, m.
pub(super) const BEYOND: f32 = 170.;

/// The aqueduct's line through the town as planned: beside the road inland,
/// behind its houses, turned and shifted to where the longest row of piers
/// finds its feet.
pub(super) fn survey(plan: &TownPlan, ground: &Ground) -> Option<Course> {
    let out = inland(plan)?;
    let centre = Vec2::new(plan.centre[0] as f32, plan.centre[1] as f32);
    let reach = plan.radius as f32 + BEYOND;
    let mut best: Option<(f32, Course)> = None;
    for turn in (-12..=12).map(|k| k as f32 * 0.5) {
        let dir = Vec2::from_angle(turn.to_radians()).rotate(out);
        for off in (22..80).flat_map(|o| [o as f32, -(o as f32)]) {
            let origin = centre + dir.perp() * off;
            let slots = walk(|t| fits(ground, origin + dir * t, dir), -30., reach);
            // A line that keeps the road's own way is the builders' own.
            let worth = worth(&slots, 220.) - turn.abs() * 0.05;
            if best.as_ref().is_none_or(|(w, _)| worth > *w) {
                let wall = ground.wall_crossing(origin, dir, reach);
                best = Some((
                    worth,
                    Course {
                        origin,
                        dir,
                        slots,
                        wall,
                    },
                ));
            }
        }
    }
    best.map(|(_, course)| course)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Bay {
    /// Nothing spans here.
    Fallen,
    /// The lower arch and its deck.
    Arch,
    /// Both tiers and the channel.
    Arcade,
}

/// What time left standing: each bay, and how much of each pier's height.
pub(super) fn erode(course: &Course, seed: u64) -> (Vec<f32>, Vec<Bay>) {
    let slots = &course.slots;
    let mut rng = SplitMix64::new(seed ^ 0xA9_0ED0_C7);
    let (from, to) = (slots[0].t, slots[slots.len() - 1].t);
    let outside = |t: f32| course.wall.is_some_and(|w| t > w);
    let bays: Vec<Bay> = slots
        .windows(2)
        .map(|w| {
            if !(w[0].stands && w[1].stands) {
                return Bay::Fallen;
            }
            let wear = smoothstep(0.3, 0.95, (w[0].t - from) / (to - from).max(1.));
            let fall = if outside(w[0].t) {
                0.7
            } else {
                0.04 + 0.45 * wear
            };
            if rng.chance(fall) {
                Bay::Fallen
            } else if rng.chance(0.92 - 0.7 * wear) {
                Bay::Arcade
            } else {
                Bay::Arch
            }
        })
        .collect();
    let piers = (0..slots.len())
        .map(|i| {
            let spans = |j: Option<usize>| {
                j.and_then(|j| bays.get(j))
                    .is_some_and(|b| *b != Bay::Fallen)
            };
            if !slots[i].stands {
                0.
            } else if spans(i.checked_sub(1)) || spans(Some(i)) {
                1.
            } else if outside(slots[i].t) {
                rng.range(0.15, 0.6)
            } else {
                rng.range(0.3, 0.85)
            }
        })
        .collect();
    (piers, bays)
}

struct Works<'a> {
    course: &'a Course,
    piers: &'a [f32],
    bays: &'a [Bay],
    /// Each pier's foot over the market's level: the aqueduct is level,
    /// whatever the ground does, so its piers shorten as the land rises
    /// inland until the lower tier runs into the hill.
    feet: Vec<f32>,
    /// The market's level.
    base: f32,
}

/// Less of a pier than this over the ground is a footing, not a pier, m.
const FOOTING: f32 = 2.;

impl<'a> Works<'a> {
    fn new(
        course: &'a Course,
        piers: &'a [f32],
        bays: &'a [Bay],
        ground: &Ground,
        base: f32,
    ) -> Self {
        let feet = course
            .slots
            .iter()
            .map(|s| (ground.foot(course.at(s.t), FOOT_R) - SUNK - base).min(DECK - FOOTING))
            .collect();
        Self {
            course,
            piers,
            bays,
            feet,
            base,
        }
    }

    fn bay(&self, i: Option<usize>) -> Bay {
        i.and_then(|i| self.bays.get(i))
            .copied()
            .unwrap_or(Bay::Fallen)
    }

    /// One pier with its cornice and the stumps of the arches it lost;
    /// `x` is its place in the group's frame.
    fn pier(&self, s: &mut Stonework, art: &mut Art, i: usize, x: f32) -> EngineResult<()> {
        let share = self.piers[i];
        if share <= 0. {
            return Ok(());
        }
        let p = self.course.at(self.course.slots[i].t);
        let foot = self.feet[i];
        let whole = share >= 1.;
        let top = foot + ((DECK - foot) * share).max(FOOTING);
        let size = Vec3::new(PIER.x, top - foot, PIER.y);
        s.ashlar(
            Vec3::new(x, foot, 0.),
            size,
            &cut(if whole { 0. } else { 0.85 }),
        )?;
        if size.y > FOOTING + SUNK {
            art.solid(
                Place::new(p.x, self.base + (foot + top) * 0.5, p.y)
                    .with_yaw_deg(self.course.yaw_deg()),
                size * 0.5,
            );
        }
        self.overgrow(s, i, x, [foot, top]);
        if !whole {
            return Ok(());
        }
        let (left, right) = (self.bay(i.checked_sub(1)), self.bay(Some(i)));
        let bare = left != Bay::Arcade && right != Bay::Arcade;
        s.ashlar(
            Vec3::new(x, DECK, 0.),
            Vec3::new(PIER.x + 0.8, CORNICE, PIER.y + 0.9),
            &cut(if bare { 0.7 } else { 0. }),
        )?;
        // Springers need a pier tall enough to have carried an arch.
        if DECK - foot > 16. {
            for (gone, side) in [(left == Bay::Fallen, -1.), (right == Bay::Fallen, 1.)] {
                if gone {
                    springers(s, x, side)?;
                }
            }
        }
        Ok(())
    }

    /// Ivy up one side of some piers, turf on a stump's broken top and on
    /// a cornice with nothing left on it.
    fn overgrow(&self, s: &mut Stonework, i: usize, x: f32, [foot, top]: [f32; 2]) {
        let pick = engine::rng::lowbias32(i as u32 ^ 0x1F7) % 100;
        let side = if pick % 2 == 0 { 1. } else { -1. };
        let face = Vec3::Z * side;
        if pick < 75 {
            let reach = (top - foot - SUNK).min(14. + (pick % 17) as f32);
            let at = Vec3::new(x, foot + SUNK, 0.) + face * (PIER.y * 0.5 + 0.08);
            s.climb(at, Vec3::X, face, [PIER.x * 0.9, reach]);
        }
        let bare = self.bay(i.checked_sub(1)) != Bay::Arcade && self.bay(Some(i)) != Bay::Arcade;
        if bare {
            let y = if self.piers[i] >= 1. {
                DECK + CORNICE
            } else {
                top
            };
            for out in [Vec3::Z, Vec3::NEG_Z] {
                let lip = Vec3::new(x, y, 0.) + out * (PIER.y * 0.5);
                let half = Vec3::X * (PIER.x * 0.5);
                s.sod(lip - half, lip + half, out, PIER.y * 0.5);
            }
        }
    }

    /// The arch from pier `i` to the next and what stands on it; `x0` and
    /// `x1` are the two piers in the group's frame.
    fn span(
        &self,
        s: &mut Stonework,
        art: &mut Art,
        i: usize,
        x0: f32,
        x1: f32,
    ) -> EngineResult<()> {
        let bay = self.bays[i];
        if bay == Bay::Fallen {
            return Ok(());
        }
        let gap = x1 - x0 - PIER.x;
        let rise = gap * 0.5 + 2.4;
        let mid = (x0 + x1) * 0.5;
        let foot = self.feet[i].min(self.feet[i + 1]);
        let deep = PIER.y - 0.6;
        if DECK - rise > self.feet[i].max(self.feet[i + 1]) + SUNK + 1.5 {
            s.arch(
                Vec3::new(mid, DECK - rise, 0.),
                Vec3::new(gap + 0.06, rise, deep),
                &cut(0.),
            )?;
        } else {
            // Too low over the rising ground for an arch: a plain wall.
            let size = Vec3::new(gap + 0.06, DECK - foot, deep);
            s.ashlar(Vec3::new(mid, foot, 0.), size, &cut(0.))?;
            let p = self
                .course
                .at((self.course.slots[i].t + self.course.slots[i + 1].t) * 0.5);
            art.solid(
                Place::new(p.x, self.base + (foot + DECK) * 0.5, p.y)
                    .with_yaw_deg(self.course.yaw_deg()),
                size * 0.5,
            );
        }
        let ruin = if bay == Bay::Arch { 0.55 } else { 0. };
        let wide = PIER.y + 0.9;
        s.ashlar(
            Vec3::new(mid, DECK, 0.),
            Vec3::new(gap - 0.8, CORNICE, wide),
            &cut(ruin),
        )?;
        if bay == Bay::Arch {
            // A deck open to the sky for centuries: scrub on top, ivy over
            // the lip.
            for out in [Vec3::Z, Vec3::NEG_Z] {
                let lip = Vec3::new(mid, DECK + CORNICE, 0.) + out * (wide * 0.5);
                let half = Vec3::X * (gap * 0.5 - 0.4);
                s.sod(lip - half, lip + half, out, wide * 0.5);
                s.trail(lip - half, lip + half, out);
            }
        }
        if bay == Bay::Arcade {
            let ends = [
                self.bay(i.checked_sub(1)) != Bay::Arcade,
                self.bay(Some(i + 1)) != Bay::Arcade,
            ];
            upper(s, x0, x1, ends)?;
        }
        Ok(())
    }
}

/// The first stones of a fallen arch, still corbelled out from their pier.
fn springers(s: &mut Stonework, x: f32, side: f32) -> EngineResult<()> {
    for k in 0..3 {
        let len = 1.7 * (k + 1) as f32;
        let foot = Vec3::new(
            x + side * (PIER.x * 0.5 + len * 0.5 - 0.05),
            DECK - 2.1 * (3 - k) as f32,
            0.,
        );
        let ruin = if k == 2 { 0.8 } else { 0. };
        s.ashlar(foot, Vec3::new(len, 2.1, PIER.y - 0.6), &cut(ruin))?;
    }
    Ok(())
}

/// The upper tier over one bay: two small arches on three piers, and the
/// channel. `ends`: this bay closes the tier on its left, on its right.
fn upper(s: &mut Stonework, x0: f32, x1: f32, ends: [bool; 2]) -> EngineResult<()> {
    let y = DECK + CORNICE;
    let mid = (x0 + x1) * 0.5;
    let pier = Vec3::new(UPPER_PIER.x, UPPER, UPPER_PIER.y);
    let stone = fine(0.);
    s.ashlar(Vec3::new(x0, y, 0.), pier, &stone)?;
    s.ashlar(Vec3::new(mid, y, 0.), pier, &stone)?;
    if ends[1] {
        s.ashlar(Vec3::new(x1, y, 0.), pier, &stone)?;
    }
    for (a, b) in [(x0, mid), (mid, x1)] {
        let gap = b - a - UPPER_PIER.x;
        let rise = gap * 0.5 + 1.6;
        s.arch(
            Vec3::new((a + b) * 0.5, y + UPPER - rise, 0.),
            Vec3::new(gap + 0.02, rise, UPPER_PIER.y - 0.6),
            &stone,
        )?;
    }
    // The channel runs on over a pier that ends the tier.
    let over = UPPER_PIER.x * 0.5;
    let (a, b) = (
        x0 - if ends[0] { over } else { 0. },
        x1 + if ends[1] { over } else { 0. },
    );
    let ruin = if ends[0] || ends[1] { 0.5 } else { 0.2 };
    s.ashlar(
        Vec3::new((a + b) * 0.5, y + UPPER, 0.),
        Vec3::new(b - a, CHANNEL, UPPER_PIER.y - 0.8),
        &fine(ruin),
    )
}

/// Timber under an arch the town no longer trusts: posts from the ground to
/// the ring, railed and braced, the work of people a tenth the builders'
/// size. Stands only where every post finds free ground; says whether it did.
fn shoring(works: &Works, i: usize, ground: &Ground, art: &mut Art) -> EngineResult<bool> {
    let course = works.course;
    let (t0, t1) = (course.slots[i].t, course.slots[i + 1].t);
    let r = (t1 - t0 - PIER.x) * 0.5;
    let spring = DECK - (r + 2.4);
    let middle = course.at((t0 + t1) * 0.5);
    let at = Place::new(middle.x, works.base, middle.y).with_yaw_deg(course.yaw_deg());
    let world = |x: f32, z: f32| middle + course.dir * x + course.dir.perp() * z;
    let rows = [PIER.y * 0.5 - 1.1, -(PIER.y * 0.5 - 1.1)];
    let columns = [-0.62 * r, 0., 0.62 * r];
    let feet = || {
        columns
            .iter()
            .flat_map(|x| rows.iter().map(move |z| (*x, *z)))
    };
    if !feet().all(|(x, z)| ground.free(world(x, z), 0.9)) {
        return Ok(false);
    }
    // The oak map carries the colour: a pale tint keeps it from going black.
    let oak = rgb(236, 226, 210);
    let ring = |x: f32| spring + (r * r - x * x).sqrt() - 0.4;
    let mut timber = Mesh::new();
    let mut low = f32::MAX;
    for (x, z) in feet() {
        let foot = ground.height(world(x, z)) - works.base - 0.3;
        low = low.min(foot);
        beam(
            &mut timber,
            Vec3::new(x, foot, z),
            Vec3::new(x, ring(x), z),
            0.55,
            oak,
        )?;
        let p = world(x, z);
        let half = Vec3::new(0.3, (ring(x) - foot) * 0.5, 0.3);
        art.solid(Place::new(p.x, works.base + foot + half.y, p.y), half);
    }
    for z in rows {
        // The ring's own line from post to post, and rails with braces below.
        for w in columns.windows(2) {
            let (a, b) = (
                Vec3::new(w[0], ring(w[0]), z),
                Vec3::new(w[1], ring(w[1]), z),
            );
            beam(&mut timber, a, b, 0.42, oak)?;
            let mut y = low + 3.2;
            let mut up = true;
            while y + 5.6 < ring(w[0]).min(ring(w[1])) {
                let (ya, yb) = if up { (y, y + 5.6) } else { (y + 5.6, y) };
                beam(
                    &mut timber,
                    Vec3::new(w[0], y, z),
                    Vec3::new(w[1], y, z),
                    0.34,
                    oak,
                )?;
                beam(
                    &mut timber,
                    Vec3::new(w[0], ya, z),
                    Vec3::new(w[1], yb, z),
                    0.28,
                    oak,
                )?;
                (y, up) = (y + 5.6, !up);
            }
        }
    }
    for x in columns {
        let mut y = low + 3.2;
        while y < ring(x) {
            beam(
                &mut timber,
                Vec3::new(x, y, rows[0]),
                Vec3::new(x, y, rows[1]),
                0.3,
                oak,
            )?;
            y += 5.6;
        }
    }
    super::super::add_oak(art, timber, at)?;
    Ok(true)
}

/// Blocks of a fallen bay where they came down and nobody carted them off:
/// on free ground under the gap between slots `i` and `i + 1`.
fn rubble(
    course: &Course,
    i: usize,
    ground: &Ground,
    art: &mut Art,
    rng: &mut SplitMix64,
) -> EngineResult<()> {
    let (a, b) = (course.slots[i].t, course.slots[i + 1].t);
    for _ in 0..4 {
        let p = course.at(rng.range(a + 2., b - 2.)) + course.dir.perp() * rng.range(-7., 7.);
        if !ground.free(p, 2.6) {
            continue;
        }
        tumbled(art, ground, p, rng)?;
    }
    Ok(())
}

pub(super) fn build(plan: &TownPlan, ground: &Ground, art: &mut Art) -> EngineResult<()> {
    let course = survey(plan, ground).ok_or_else(|| {
        EngineError::InvalidValue("the Long Aqueduct needs a sea road and a road inland".into())
    })?;
    let (piers, bays) = erode(&course, plan.seed as u64);
    let centre = Vec2::new(plan.centre[0] as f32, plan.centre[1] as f32);
    let works = Works::new(&course, &piers, &bays, ground, ground.height(centre));
    let slots = &course.slots;
    let mut rng = SplitMix64::new(plan.seed as u64 ^ 0x0B10_C5);
    for first in (0..slots.len()).step_by(GROUP) {
        let t0 = slots[first].t;
        let mut stone = Stonework::new(plan.seed ^ (first as u32 * 7919 + 17));
        for i in first..(first + GROUP).min(slots.len()) {
            let x = slots[i].t - t0;
            works.pier(&mut stone, art, i, x)?;
            if i + 1 < slots.len() {
                works.span(&mut stone, art, i, x, slots[i + 1].t - t0)?;
                // Stone lies where a bay fell beside one that still stands.
                let stands = |j: usize| piers[j] >= 1.;
                if bays[i] == Bay::Fallen && (stands(i) || stands(i + 1)) {
                    rubble(&course, i, ground, art, &mut rng)?;
                }
            }
        }
        let o = course.at(t0);
        let at = Place::new(o.x, works.base, o.y).with_yaw_deg(course.yaw_deg());
        stone.publish(art, at)?;
    }
    // The town props what it fears for most: a bay that has lost its upper
    // tier, or the last one standing beside a gap. Two at most.
    let in_town = |i: &usize| course.wall.is_none_or(|w| slots[*i].t < w);
    let beside_gap = |i: usize| {
        let gone = |j: Option<usize>| {
            j.and_then(|j| bays.get(j))
                .is_none_or(|b| *b == Bay::Fallen)
        };
        gone(i.checked_sub(1)) || gone(Some(i + 1))
    };
    let bare = (0..bays.len()).filter(|i| bays[*i] == Bay::Arch);
    let ends = (0..bays.len()).filter(|i| bays[*i] == Bay::Arcade && beside_gap(*i));
    let mut shored = 0;
    for i in bare.chain(ends).filter(in_town) {
        if shored < 2 && shoring(&works, i, ground, art)? {
            shored += 1;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn course(slots: Vec<Slot>, wall: Option<f32>) -> Course {
        Course {
            origin: Vec2::ZERO,
            dir: Vec2::X,
            slots,
            wall,
        }
    }

    #[test]
    fn piers_step_aside_for_a_house_and_leave_a_gap_where_none_fits() {
        // A house takes 46..52 m (a pier steps aside) and 86..100 m (no room).
        let free = |t: f32| !(46. ..=52.).contains(&t) && !(86. ..=100.).contains(&t);
        let slots = walk(free, 0., 160.);
        let at: Vec<(f32, bool)> = slots.iter().map(|s| (s.t, s.stands)).collect();
        // 48 m is taken: the nearest free foot is 45 m. From there the next
        // regular place is 69 m, then 93 m has no free ground within reach:
        // that slot stays empty and the row goes on.
        assert_eq!(at[..3], [(0., true), (24., true), (45., true)]);
        assert_eq!(at[3..6], [(69., true), (93., false), (117., true)]);
        for w in slots.windows(2) {
            let step = w[1].t - w[0].t;
            assert!((PITCH - 6. ..=PITCH + 6.).contains(&step), "{step}");
        }
        // A long row is worth more than the same piers in pieces, and a gap
        // by the market costs more than one far out.
        let row = |missing: &[usize]| {
            let slots: Vec<Slot> = (0..12)
                .map(|i| Slot {
                    t: i as f32 * PITCH,
                    stands: !missing.contains(&i),
                })
                .collect();
            worth(&slots, 100.)
        };
        assert!(row(&[]) > row(&[11]) && row(&[11]) > row(&[6]));
        assert!(row(&[9]) > row(&[2]));
        assert!(row(&[5, 11]) > row(&[3, 7]));
        assert_eq!(row(&[1, 3, 5, 7, 9, 11]), 0., "lone piers carry nothing");
    }

    #[test]
    fn an_arch_needs_both_its_piers_and_wear_grows_outward() {
        let slots = |missing: &[usize]| -> Vec<Slot> {
            (0..40)
                .map(|i| Slot {
                    t: i as f32 * PITCH,
                    stands: !missing.contains(&i),
                })
                .collect()
        };
        let line = course(slots(&[3, 20]), Some(30. * PITCH));
        let (piers, bays) = erode(&line, 7);
        assert_eq!((piers.len(), bays.len()), (40, 39));
        for i in [2, 3, 19, 20] {
            assert_eq!(bays[i], Bay::Fallen, "bay {i} has lost a pier");
        }
        assert_eq!((piers[3], piers[20]), (0., 0.));
        for (i, bay) in bays.iter().enumerate() {
            if *bay != Bay::Fallen {
                assert_eq!(
                    (piers[i], piers[i + 1]),
                    (1., 1.),
                    "bay {i} stands on whole piers"
                );
            }
        }
        // A pier that carries nothing is a stump, lower than the deck.
        let lone = (0..40).filter(|&i| piers[i] > 0. && piers[i] < 1.).count();
        assert!(lone > 0);
        // Over many seeds the far half loses more than the half in town.
        let fallen = |range: std::ops::Range<usize>| -> usize {
            (0..40u64)
                .map(|seed| {
                    let (_, bays) = erode(&course(slots(&[]), Some(30. * PITCH)), seed);
                    bays[range.clone()]
                        .iter()
                        .filter(|b| **b == Bay::Fallen)
                        .count()
                })
                .sum()
        };
        assert!(fallen(20..39) > fallen(0..19) * 2);
    }
}
