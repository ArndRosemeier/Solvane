//! The Sea Gate. Where the Sea Road left the old city for the harbour stood
//! the gate that ships were meant to see first: two piers as high as the
//! aqueduct, an arch over the road between them, and a carved figure before
//! each pier. It still spans the port street a few steps outside today's
//! little gate. The attic has come down over one pier, one figure lies in
//! pieces, and the stumps of the old wall run off from both sides.

use super::super::super::Art;
use super::colonnade::frame;
use super::fit::Ground;
use super::rampart::{BAY, THICK};
use super::stone::{cut, fine, tumbled, Figure, Stonework};
use engine::prelude::*;
use engine::rng::SplitMix64;
use engine::settlement::town::TownPlan;
use engine::settlement::town_wall::inside_wall;

/// A pier: across the road, high, along it, m.
const PIER: Vec3 = Vec3::new(6.6, 22., 7.4);
/// The round foot the plan must leave free for a pier, m.
const FOOT_R: f32 = 4.9;
/// The opening is the road and this much more, and never narrower than
/// `NARROWEST`, m.
const VERGES: f32 = 2.6;
const NARROWEST: f32 = 8.;
/// What is left of the attic over the whole pier, m.
const ATTIC: f32 = 7.5;
/// The pedestal before each pier: across, high, deep, m.
const PEDESTAL: Vec3 = Vec3::new(3.4, 8.6, 2.8);
/// How far outside today's gate the old one may stand, m.
const NEAREST: f32 = 9.;
const FURTHEST: f32 = 22.;

/// Where the gate stands.
pub(super) struct Site {
    /// The middle of the road under the arch, and the way out of the town.
    pub at: Vec2,
    pub out: Vec2,
    /// From pier to pier, m.
    pub opening: f32,
}

impl Site {
    /// From the middle of the road to the middle of a pier, m.
    fn off(&self) -> f32 {
        self.opening * 0.5 + PIER.x * 0.5
    }

    /// The way across the road that the frame's +X runs.
    fn across(&self) -> Vec2 {
        Vec2::new(self.out.y, -self.out.x)
    }

    /// The middle of the pier on `side` (-1 or 1) of the road.
    fn pier(&self, side: f32) -> Vec2 {
        self.at + self.across() * (self.off() * side)
    }
}

/// The nearest place outside the harbour gate where both piers find room
/// beside the port street.
pub(super) fn survey(plan: &TownPlan, ground: &Ground) -> Option<Site> {
    let w = plan.wall.as_ref()?;
    let street = plan.harbour_way()?;
    let road = plan.streets.iter().position(|s| std::ptr::eq(s, street))?;
    let g = w.gates.iter().find(|g| g.road == road)?;
    let gate = Vec2::new(g.x as f32, g.z as f32);
    let mut out = Vec2::new(g.angle.cos() as f32, g.angle.sin() as f32);
    let probe = gate + out * NEAREST;
    if inside_wall(w, probe.x as f64, probe.y as f64) {
        out = -out;
    }
    let opening = (street.width as f32 + VERGES)
        .max(g.half as f32 * 2. + 1.)
        .max(NARROWEST);
    let mut d = NEAREST;
    while d <= FURTHEST {
        let site = Site {
            at: gate + out * d,
            out,
            opening,
        };
        let clear = site.off() - 0.6;
        if [-1f32, 1.]
            .iter()
            .all(|side| ground.free_by(site.pier(*side), FOOT_R, road, clear))
        {
            return Some(site);
        }
        d += 1.;
    }
    None
}

/// The stump of the old wall that runs off from the pier on `side`: bays
/// stepping down, as far as the ground is free.
fn stump(site: &Site, side: f32, ground: &Ground, rng: &mut SplitMix64) -> Vec<(f32, f32)> {
    let mut bays = vec![];
    let mut high = rng.range(12.5, 15.);
    for i in 0..2 {
        let x = side * (site.off() + PIER.x * 0.5 + (i as f32 + 0.5) * BAY);
        if !ground.free(site.at + site.across() * x, THICK * 0.5 + 1.2) {
            break;
        }
        bays.push((x, high));
        high = rng.range(5.5, 8.5);
    }
    bays
}

fn raise(site: &Site, ground: &Ground, art: &mut Art, rng: &mut SplitMix64) -> EngineResult<()> {
    let off = site.off();
    let base = ground.foot(site.at, off + FOOT_R) - 0.8;
    // Local +X runs across the road, +Z out of the town towards the sea.
    let at = frame(site.at, base, site.across());
    let turned = at.to_matrix();
    let mut s = Stonework::new(rng.next_u64() as u32);
    let mut solid = |middle: Vec3, size: Vec3| {
        art.solid(
            Place {
                position: turned.transform_point3(middle),
                ..at
            },
            size * 0.5,
        );
    };
    for side in [-1f32, 1.] {
        let x = off * side;
        s.ashlar(Vec3::new(x, 0., 0.), PIER, &cut(0.))?;
        solid(Vec3::new(x, PIER.y * 0.5, 0.), PIER);
        let z = PIER.z * 0.5 + PEDESTAL.z * 0.5;
        // The figure on the left still stands; the other pedestal is a stump.
        let high = if side < 0. {
            PEDESTAL.y
        } else {
            PEDESTAL.y * 0.55
        };
        s.ashlar(
            Vec3::new(x, 0., z),
            Vec3::new(PEDESTAL.x, high, PEDESTAL.z),
            &fine(if side < 0. { 0. } else { 0.9 }),
        )?;
        solid(
            Vec3::new(x, high * 0.5, z),
            Vec3::new(PEDESTAL.x, high, PEDESTAL.z),
        );
        s.climb(
            Vec3::new(x + side * (PIER.x * 0.5 + 0.03), 0.7, 0.),
            Vec3::Z * side,
            Vec3::X * side,
            [PIER.z * 0.8, 13.],
        );
        // Ivy has the town face of the whole pier and the sea face of the other.
        let face = -side;
        s.climb(
            Vec3::new(x, 0.7, face * (PIER.z * 0.5 + 0.03)),
            Vec3::X * face,
            Vec3::Z * face,
            [PIER.x * 0.75, 11.],
        );
        for (bx, bh) in stump(site, side, ground, rng) {
            s.ashlar(Vec3::new(bx, 0., 0.), Vec3::new(BAY, bh, THICK), &cut(0.9))?;
            solid(Vec3::new(bx, bh * 0.5, 0.), Vec3::new(BAY, bh, THICK));
            let top = bh - 0.5;
            s.sod(
                Vec3::new(bx - BAY * 0.5, top, THICK * 0.5),
                Vec3::new(bx + BAY * 0.5, top, THICK * 0.5),
                Vec3::Z,
                THICK,
            );
        }
    }
    let rise = site.opening * 0.5 + 2.6;
    s.arch(
        Vec3::new(0., PIER.y - rise, 0.),
        Vec3::new(site.opening + 0.02, rise, PIER.z - 0.5),
        &cut(0.),
    )?;
    let wide = site.opening + PIER.x * 2.;
    s.ashlar(
        Vec3::new(0., PIER.y, 0.),
        Vec3::new(wide + 1.4, 1.6, PIER.z + 1.6),
        &fine(0.3),
    )?;
    // The attic stands over the left pier and the arch's crown; over the
    // right pier it is a ragged course or two.
    let whole = wide * 0.56;
    let top = PIER.y + 1.6;
    s.ashlar(
        Vec3::new(-wide * 0.5 + whole * 0.5, top, 0.),
        Vec3::new(whole, ATTIC, PIER.z - 0.8),
        &cut(0.85),
    )?;
    s.ashlar(
        Vec3::new(wide * 0.5 - (wide - whole) * 0.5, top, 0.),
        Vec3::new(wide - whole, 2.4, PIER.z - 0.8),
        &cut(1.),
    )?;
    let crest = top + ATTIC - 0.6;
    let deep = (PIER.z - 0.8) * 0.5;
    s.sod(
        Vec3::new(-wide * 0.5, crest, deep),
        Vec3::new(-wide * 0.5 + whole, crest, deep),
        Vec3::Z,
        deep * 2.,
    );
    s.sod(
        Vec3::new(wide * 0.5 - (wide - whole), top + 1.6, deep),
        Vec3::new(wide * 0.5, top + 1.6, deep),
        Vec3::Z,
        deep * 2.,
    );
    s.trail(
        Vec3::new(-wide * 0.5 + whole, top + 2., deep + 0.05),
        Vec3::new(wide * 0.5 - 1., PIER.y - 4., deep + 0.05),
        Vec3::Z,
    );
    let seed = rng.next_u64() as u32;
    let feet = turned.transform_point3(Vec3::new(
        -off,
        PEDESTAL.y - 0.05,
        PIER.z * 0.5 + PEDESTAL.z * 0.5,
    ));
    Figure::pick(seed).stand(art, feet, site.out)?;
    s.publish(art, at)
}

pub(super) fn build(plan: &TownPlan, ground: &mut Ground, art: &mut Art) -> EngineResult<()> {
    let Some(site) = survey(plan, ground) else {
        return Ok(());
    };
    let mut rng = SplitMix64::new(plan.seed as u64 ^ 0x5EA_6A7E);
    raise(&site, ground, art, &mut rng)?;
    for side in [-1f32, 1.] {
        ground.claim(site.pier(side), FOOT_R);
    }
    // What came off the attic and the fallen figure lie before the gate.
    for _ in 0..3 {
        let p = site.at
            + site.out * rng.range(8., 18.)
            + site.across() * rng.range(0.4, 1.6) * site.off();
        if ground.free(p, 2.6) {
            tumbled(art, ground, p, &mut rng)?;
        }
    }
    Ok(())
}
