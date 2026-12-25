//! The Rotunda: the old empire's great domed hall, in the widest clearing
//! the town has left inside its wall. A drum of twelve sides on piers with
//! arches between, an attic with tall windows, and a coffered dome round an
//! oculus, sheeted in copper gone green. The dome has broken open towards
//! the market, and the town works at it from timber scaffolding with a
//! treadwheel crane, a tenth the builders' size.
//! Reference: calibration/valenport_imperial/concept/c7-rotunda.webp.

use super::super::super::{beam, Art};
use super::fit::Ground;
use super::shell::{self, Break, Dome};
use super::stone::{cut, fine, tumbled, Stonework, FAR_M};
use crate::land::add_box;
use engine::prelude::*;
use engine::rng::SplitMix64;
use engine::settlement::town::TownPlan;
use engine::settlement::town_wall::inside_wall;
use solvane_base::flat;

/// Sides of the drum.
const SIDES: usize = 12;
/// Clear ground the Rotunda needs round its middle, and the most it uses, m.
const MIN_CLEAR: f32 = 17.;
const MAX_CLEAR: f32 = 23.;
/// The drum's wall, the openings between its piers, m.
const WALL: f32 = 3.4;
const OPENING: f32 = 5.6;
/// Heights, m: the piers, the entablature on them, the attic, its cornice.
const PIER: f32 = 15.;
const ENTABLATURE: f32 = 1.6;
const ATTIC: f32 = 10.5;
const CORNICE: f32 = 1.4;
/// Where the dome springs, m over the footing.
const SPRING: f32 = PIER + ENTABLATURE + ATTIC + CORNICE;
/// The footing lies this far under the lowest ground.
const SUNK: f32 = 0.6;

/// Where the Rotunda stands.
pub(super) struct Site {
    pub centre: Vec2,
    /// From the middle to the middle of a side's outer face, m.
    pub apothem: f32,
    /// The way the dome broke: towards the market.
    pub toward: Vec2,
}

impl Site {
    /// The ground the whole work takes, m round its middle.
    pub(super) fn reach(&self) -> f32 {
        self.apothem / (180. / SIDES as f32).to_radians().cos() + 1.2
    }

    /// Half a side's length at its outer face.
    fn half(&self) -> f32 {
        self.apothem * (180. / SIDES as f32).to_radians().tan()
    }

    /// Side `k`'s frame: its origin on the footing under the middle of the
    /// hall, +Z out through the side. Side 0 is the one that fell.
    fn side(&self, k: usize, base: f32) -> Place {
        let out =
            Vec2::from_angle((k as f32 * 360. / SIDES as f32).to_radians()).rotate(self.toward);
        Place::new(self.centre.x, base, self.centre.y).with_yaw_deg(flat::yaw_of(out))
    }

    fn dome(&self) -> Dome {
        let outer = self.apothem - 0.9;
        Dome {
            inner: outer - 1.7,
            outer,
            spring: SPRING,
        }
    }
}

/// The widest clearing inside the wall, the nearer the market the better.
pub(super) fn survey(plan: &TownPlan, ground: &Ground) -> Option<Site> {
    let market = Vec2::new(plan.centre[0] as f32, plan.centre[1] as f32);
    let steps = (plan.radius as f32 / 2.).ceil() as i32;
    let mut best: Option<(f32, Vec2, f32)> = None;
    for i in -steps..=steps {
        for j in -steps..=steps {
            let p = market + Vec2::new(i as f32, j as f32) * 2.;
            let clear = ground.clear(p).min(MAX_CLEAR);
            let inside = plan
                .wall
                .as_ref()
                .is_none_or(|w| inside_wall(w, p.x as f64, p.y as f64));
            if clear < MIN_CLEAR || !inside || !ground.dry(p) {
                continue;
            }
            let worth = clear - (p - market).length() * 0.02;
            if best.is_none_or(|(w, _, _)| worth > w) {
                best = Some((worth, p, clear));
            }
        }
    }
    let (_, centre, clear) = best?;
    let apothem = (clear - 1.2) * (180. / SIDES as f32).to_radians().cos();
    Some(Site {
        centre,
        apothem,
        toward: (market - centre).normalize_or(Vec2::X),
    })
}

/// What is left of a side: 0 the side that fell, 1 its neighbours with
/// their attic broken down, 2 and more whole.
fn rank(k: usize) -> usize {
    k.min(SIDES - k)
}

/// One side of the drum up to the springing, and its part of the dome.
fn side(
    site: &Site,
    k: usize,
    brk: &Break,
    base: f32,
    art: &mut Art,
    seed: u32,
) -> EngineResult<()> {
    let at = site.side(k, base);
    let (a, half, rank) = (site.apothem, site.half(), rank(k));
    let pier = half - OPENING * 0.5;
    let mid = a - WALL * 0.5;
    let mut s = Stonework::new(seed);
    let frame = at.to_matrix();
    // The end nearer the break: local +X lies at fewer degrees round.
    let near = if k <= SIDES / 2 { 1. } else { -1. };
    for end in [-1f32, 1.] {
        let x = end * (half - pier * 0.5);
        let (high, ruin) = match rank {
            0 if end == near => (3.6, 0.9),
            0 => (6.2, 0.9),
            _ => (PIER, 0.),
        };
        s.ashlar(
            Vec3::new(x, 0., mid),
            Vec3::new(pier, high, WALL),
            &cut(ruin),
        )?;
        let middle = frame.transform_point3(Vec3::new(x, high * 0.5, mid));
        art.solid(
            Place {
                position: middle,
                ..at
            },
            Vec3::new(pier, high, WALL) * 0.5,
        );
        if rank > 0 && (k + usize::from(end > 0.)) % 3 == 0 {
            s.climb(
                Vec3::new(x, SUNK, a + 0.03),
                Vec3::X,
                Vec3::Z,
                [pier * 0.9, 11.],
            );
        }
    }
    if rank == 0 {
        return s.publish(art, at);
    }
    let rise = OPENING * 0.5 + 2.2;
    s.arch(
        Vec3::new(0., PIER - rise, mid),
        Vec3::new(OPENING + 0.02, rise, WALL - 0.4),
        &cut(0.),
    )?;
    let lip = |y: f32, out: f32| [Vec3::new(-half, y, a + out), Vec3::new(half, y, a + out)];
    let worn = if rank == 1 { 0.6 } else { 0.15 };
    s.ashlar(
        Vec3::new(0., PIER, mid + 0.3),
        Vec3::new(half * 2. + 0.3, ENTABLATURE, WALL + 0.6),
        &fine(worn),
    )?;
    let [p, q] = lip(PIER + ENTABLATURE, 0.6);
    s.sod(p, q, Vec3::Z, 0.5);
    attic(&mut s, site, rank, near)?;
    if rank > 1 {
        for range in spans(k) {
            let skin = shell::build(site.dome(), brk, k as f32 * 360. / SIDES as f32, range)?;
            s.skin(&skin.cut, &skin.plain)?;
        }
    }
    s.publish(art, at)
}

/// The degrees round the shell that side `k` carries, counted -180..180
/// from the break: the side opposite the break lies on both ends of that.
fn spans(k: usize) -> Vec<[f32; 2]> {
    let step = 360. / SIDES as f32;
    let middle = if k > SIDES / 2 {
        k as f32 - SIDES as f32
    } else {
        k as f32
    } * step;
    let (lo, hi) = (middle - step * 0.5, middle + step * 0.5);
    if hi > 180. {
        vec![[lo, 180.], [-180., hi - 360.]]
    } else {
        vec![[lo, hi]]
    }
}

/// A side's attic with its tall window, the cornice and the stepped rings
/// the dome springs from; beside the break only what is left of its wall.
fn attic(s: &mut Stonework, site: &Site, rank: usize, near: f32) -> EngineResult<()> {
    let (a, half) = (site.apothem, site.half());
    let (foot, deep) = (PIER + ENTABLATURE, WALL - 0.4);
    let mid = a - 0.2 - deep * 0.5;
    let window = 3.;
    let block = half - window * 0.5;
    for end in [-1f32, 1.] {
        let (high, ruin) = match rank {
            1 if end == near => (3.4, 0.9),
            1 => (7.2, 0.85),
            _ => (ATTIC, 0.),
        };
        let x = end * (half - block * 0.5);
        s.ashlar(
            Vec3::new(x, foot, mid),
            Vec3::new(block, high, deep),
            &cut(ruin),
        )?;
        if rank == 1 {
            let (p, q) = (
                Vec3::new(x - block * 0.5, foot + high - 0.4, mid + deep * 0.5),
                Vec3::new(x + block * 0.5, foot + high - 0.4, mid + deep * 0.5),
            );
            s.sod(p, q, Vec3::Z, deep);
        }
    }
    if rank == 1 {
        return Ok(());
    }
    let rise = window * 0.5 + 1.7;
    s.arch(
        Vec3::new(0., foot + ATTIC - rise, mid),
        Vec3::new(window + 0.02, rise, deep - 0.3),
        &fine(0.),
    )?;
    let top = foot + ATTIC;
    let worn = if rank == 2 { 0.7 } else { 0.25 };
    s.ashlar(
        Vec3::new(0., top, a - WALL * 0.5 + 0.35),
        Vec3::new(half * 2. + 0.35, CORNICE, WALL + 0.7),
        &fine(worn),
    )?;
    s.sod(
        Vec3::new(-half, top + CORNICE, a + 0.7),
        Vec3::new(half, top + CORNICE, a + 0.7),
        Vec3::Z,
        1.1,
    );
    if rank % 2 == 0 {
        s.trail(
            Vec3::new(-half * 0.7, top, a + 0.72),
            Vec3::new(half * 0.5, top, a + 0.72),
            Vec3::Z,
        );
    }
    // Two stepped rings round the dome's foot, as the builders weighted it.
    for (step, (out, high)) in [(0.2, 1.6), (0.75, 1.5)].into_iter().enumerate() {
        let y = SPRING + step as f32 * 1.6;
        let long = (a - out) * (180. / SIDES as f32).to_radians().tan() * 2.;
        s.ashlar(
            Vec3::new(0., y, a - out - 0.6),
            Vec3::new(long, high, 1.2),
            &fine(0.2),
        )?;
    }
    Ok(())
}

/// The oak the town builds with; the oak map carries the colour.
fn oak() -> Color {
    rgb(236, 226, 210)
}

/// A scaffold tower `wide` square on four posts up to `top`: ledgers, braces
/// that change sides stage by stage, a deck on every other stage, a ladder.
fn tower(timber: &mut Mesh, foot: Vec3, wide: f32, top: f32) -> EngineResult<()> {
    let h = wide * 0.5;
    let corners = [
        Vec3::new(-h, 0., -h),
        Vec3::new(h, 0., -h),
        Vec3::new(h, 0., h),
        Vec3::new(-h, 0., h),
    ];
    for c in corners {
        beam(
            timber,
            foot + c - Vec3::Y * 0.4,
            foot + c + Vec3::Y * (top + 1.1),
            0.36,
            oak(),
        )?;
    }
    let stage = 3.1;
    let stages = (top / stage).floor() as usize;
    for i in 1..=stages {
        let y = Vec3::Y * (i as f32 * stage).min(top);
        for k in 0..4 {
            let (p, q) = (foot + corners[k], foot + corners[(k + 1) % 4]);
            beam(timber, p + y, q + y, 0.2, oak())?;
            let (lo, hi) = if (i + k) % 2 == 0 { (p, q) } else { (q, p) };
            beam(timber, lo + y - Vec3::Y * stage, hi + y, 0.15, oak())?;
        }
        if i % 2 == 0 || i == stages {
            let deck = Mat4::from_translation(foot + y + Vec3::Y * 0.1);
            add_box(
                timber,
                &deck,
                Vec3::new(wide + 0.5, 0.09, wide + 0.5),
                oak(),
            )?;
        }
    }
    // The ladder up one face, rung by rung.
    let rail = |x: f32| foot + Vec3::new(x, 0., h + 0.25);
    for x in [-0.3, 0.3] {
        beam(timber, rail(x), rail(x) + Vec3::Y * top, 0.09, oak())?;
    }
    let mut y = 0.5;
    while y < top {
        beam(
            timber,
            rail(-0.3) + Vec3::Y * y,
            rail(0.3) + Vec3::Y * y,
            0.05,
            oak(),
        )?;
        y += 0.5;
    }
    Ok(())
}

/// A wheel of two rims with spokes on an axle along X, `r` m, at `hub`.
fn wheel(timber: &mut Mesh, hub: Vec3, r: f32) -> EngineResult<()> {
    let rim = |k: usize, x: f32| {
        let a = k as f32 / 14. * std::f32::consts::TAU;
        hub + Vec3::new(x, a.sin() * r, a.cos() * r)
    };
    for x in [-0.6, 0.6] {
        for k in 0..14 {
            beam(timber, rim(k, x), rim(k + 1, x), 0.16, oak())?;
            if k % 2 == 0 {
                beam(timber, hub + Vec3::X * x, rim(k, x), 0.1, oak())?;
            }
        }
    }
    for k in 0..14 {
        // The treads the men walk on.
        beam(timber, rim(k, -0.6), rim(k, 0.6), 0.07, oak())?;
    }
    beam(timber, hub - Vec3::X * 1.3, hub + Vec3::X * 1.3, 0.3, oak())
}

/// The treadwheel crane at `foot`, its jib leaning out along +Z: a frame of
/// two legs with stays, the wheel between them, and the rope to its load.
/// Says where the load hangs.
fn crane(timber: &mut Mesh, foot: Vec3) -> EngineResult<Vec3> {
    let hub = foot + Vec3::new(0., 2.9, -1.2);
    wheel(timber, hub, 2.4)?;
    let head = foot + Vec3::new(0., 9.4, 0.6);
    for x in [-1.3, 1.3] {
        beam(
            timber,
            foot + Vec3::new(x, -0.3, 0.9),
            head + Vec3::X * x * 0.25,
            0.34,
            oak(),
        )?;
        beam(
            timber,
            foot + Vec3::new(x, -0.3, -3.6),
            head + Vec3::X * x * 0.25,
            0.26,
            oak(),
        )?;
        beam(
            timber,
            foot + Vec3::new(x, 0.15, -3.6),
            foot + Vec3::new(x, 0.15, 0.9),
            0.3,
            oak(),
        )?;
        beam(
            timber,
            hub + Vec3::new(x, -2.9, 0.),
            hub + Vec3::X * x,
            0.26,
            oak(),
        )?;
    }
    beam(
        timber,
        foot + Vec3::new(-1.5, 0.15, 0.9),
        foot + Vec3::new(1.5, 0.15, 0.9),
        0.3,
        oak(),
    )?;
    beam(
        timber,
        foot + Vec3::new(-1.5, 0.15, -3.6),
        foot + Vec3::new(1.5, 0.15, -3.6),
        0.3,
        oak(),
    )?;
    let tip = foot + Vec3::new(0., 14.8, 6.4);
    beam(timber, foot + Vec3::new(0., 0.2, 0.9), tip, 0.32, oak())?;
    beam(timber, head, tip, 0.14, oak())?;
    let rope = rgb(196, 176, 140);
    beam(timber, hub + Vec3::Y * 0.3, head, 0.05, rope)?;
    let load = tip - Vec3::Y * 9.6;
    beam(timber, tip, load + Vec3::Y * 1.3, 0.05, rope)?;
    Ok(load)
}

/// The town's works at the break, in side 0's frame: two scaffold towers by
/// the broken edges tied to the wall, the crane in the opening with a block
/// on its rope.
fn works(site: &Site, base: f32, ground: &Ground, art: &mut Art, seed: u32) -> EngineResult<()> {
    let at = site.side(0, base);
    let frame = at.to_matrix();
    let d = site.dome();
    let floor = ground.height(site.centre) - base;
    let mut timber = Mesh::new();
    for side in [-1f32, 1.] {
        let (sin, cos) = (side * 62f32).to_radians().sin_cos();
        let r = d.inner - 3.;
        let foot = Vec3::new(sin * r, floor, cos * r);
        let top = SPRING - floor + 4.2;
        tower(&mut timber, foot, 3.2, top)?;
        // Ties from the two outer posts back to the attic, either side of
        // its window, and shores up to the broken edge.
        let (ws, wc) = (side * 720. / SIDES as f32).to_radians().sin_cos();
        let post = |z: f32| foot + Vec3::new(side * 1.6, -floor, z * 1.6);
        for y in [PIER + ENTABLATURE + 2., SPRING - 1.] {
            for z in [-1f32, 1.] {
                let along = Vec3::new(-wc, 0., ws) * (side * z * 2.3);
                let wall = Vec3::new(ws, 0., wc) * (site.apothem - WALL + 0.5) + along;
                beam(
                    &mut timber,
                    post(z) + Vec3::Y * y,
                    wall + Vec3::Y * y,
                    0.2,
                    oak(),
                )?;
            }
        }
        let (es, ec) = (side * 70f32).to_radians().sin_cos();
        let edge = Vec3::new(es, 0., ec) * (d.inner * 0.94) + Vec3::Y * (SPRING + d.inner * 0.34);
        for z in [-1., 1.] {
            beam(
                &mut timber,
                post(z) + Vec3::Y * (floor + top),
                edge,
                0.22,
                oak(),
            )?;
        }
        let middle = frame.transform_point3(foot + Vec3::Y * 3.);
        art.solid(
            Place {
                position: middle,
                ..at
            },
            Vec3::new(1.8, 3., 1.8),
        );
    }
    let stand = Vec3::new(-site.apothem * 0.22, floor, site.apothem * 0.52);
    let load = crane(&mut timber, stand)?;
    art.solid(
        Place {
            position: frame.transform_point3(stand + Vec3::new(0., 2.5, -1.3)),
            ..at
        },
        Vec3::new(1.7, 2.5, 2.6),
    );
    super::super::add_oak(art, timber, at)?;
    // The block on the rope: one of the old stones, coming down for a new wall.
    let mut block = Stonework::new(seed);
    block.ashlar(Vec3::ZERO, Vec3::new(2.3, 1.3, 1.5), &cut(0.))?;
    let hang = frame.transform_point3(load);
    block.publish(
        art,
        Place {
            position: hang,
            ..at
        }
        .with_yaw_deg(at.yaw_degrees + 24.),
    )
}

/// The copper that still clings to the dome, as one piece.
fn copper(site: &Site, brk: &Break, base: f32, art: &mut Art) -> EngineResult<()> {
    let mut sheets = shell::build(site.dome(), brk, 0., [-180., 180.])?.sheets;
    if sheets.face_count() == 0 {
        return Ok(());
    }
    sheets.set_surface_material(SurfaceMaterial {
        roughness: 0.62,
        metallic: 0.35,
        ..SurfaceMaterial::METAL
    });
    sheets.set_growth(Growth {
        moss: 0.,
        lichen: 0.25,
        stains: 0.9,
    })?;
    art.levels(vec![(sheets, FAR_M)], site.side(0, base));
    Ok(())
}

pub(super) fn build(plan: &TownPlan, ground: &mut Ground, art: &mut Art) -> EngineResult<()> {
    let site = survey(plan, ground).ok_or_else(|| {
        EngineError::InvalidValue(format!(
            "the Rotunda needs {MIN_CLEAR} m of clear ground inside the wall"
        ))
    })?;
    ground.claim(site.centre, site.reach());
    let base = ground.foot(site.centre, site.reach()) - SUNK;
    let seed = plan.seed as u32 ^ 0x0D0_3E;
    let brk = Break {
        foot: 45.,
        lean: 1.6,
        hole: [148., 44., 9.],
        seed,
    };
    for k in 0..SIDES {
        side(&site, k, &brk, base, art, seed.wrapping_add(k as u32 * 977))?;
    }
    copper(&site, &brk, base, art)?;
    works(&site, base, ground, art, seed ^ 0xB10C)?;
    // What fell lies where it fell: inside under the break and out before it.
    let mut rng = SplitMix64::new(seed as u64 ^ 0xFA11);
    let across = site.toward.perp();
    let mut heaps: Vec<Vec2> = vec![];
    for _ in 0..40 {
        let p = site.centre
            + site.toward * rng.range(-0.25, 1.75) * site.apothem
            + across * rng.range(-0.8, 0.8) * site.apothem;
        let ring = (p - site.centre).length();
        let inside = ring < site.apothem - WALL - 2.5;
        let before = ring > site.apothem + 3. && ground.free(p, 2.6);
        let apart = heaps.iter().all(|q| (*q - p).length() > 5.5);
        let works = site.centre + site.toward * site.apothem * 0.42 - across * site.apothem * 0.22;
        if (inside || before) && apart && (p - works).length() > 6. && heaps.len() < 9 {
            tumbled(art, ground, p, &mut rng)?;
            heaps.push(p);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sides_share_out_the_whole_shell_and_the_break_faces_side_nought() {
        let mut all: Vec<[f32; 2]> = (0..SIDES).flat_map(spans).collect();
        all.sort_by(|a, b| a[0].total_cmp(&b[0]));
        assert_eq!(all.first().unwrap()[0], -180.);
        assert_eq!(all.last().unwrap()[1], 180.);
        assert!(
            all.windows(2).all(|w| (w[0][1] - w[1][0]).abs() < 1e-3),
            "{all:?}"
        );
        assert_eq!(spans(0), vec![[-15., 15.]]);
        assert_eq!([rank(0), rank(1), rank(11), rank(6)], [0, 1, 1, 6]);
        // Side k's frame looks k twelfths of a turn round from the break.
        let site = Site {
            centre: Vec2::new(10., -4.),
            apothem: 16.,
            toward: Vec2::new(0., -1.),
        };
        let out = |k: usize| site.side(k, 0.).to_matrix().transform_vector3(Vec3::Z);
        assert!((out(0) - Vec3::new(0., 0., -1.)).length() < 1e-4);
        assert!(out(6).z > 0.999 && out(3).x.abs() > 0.999);
    }
}
