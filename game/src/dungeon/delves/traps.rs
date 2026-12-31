//! Pits and snares in the open land (`areas/src/life/traps.rs`, docs/overland/traps.md): what of
//! them is seen. A pit is a mat of branches with dead leaves strewn over it, darker and more even
//! than the ground round it, sagging a little, with the earth that came out of the hole heaped
//! beside. A snare is a pale loop held open by two forked twigs, its line on a bent sapling.
//!
//! Each is one of a few models, stood on the slope by its [`Place`]: many share a mesh. The rules
//! are those of anything hidden ([`Hides`]), with the host's own part in `host_traps.rs`.
use super::clues::Clues;
use super::finds::Find;
use super::{DelveSetPlan, FixtureRule, PreparedFixture, PreparedFixtureKind, SiteRules};
use crate::dungeon::landmarks::briar::parts::leaf;
use crate::dungeon::landmarks::forms::{dimmed, root};
use crate::dungeon::landmarks::hewn::{block, tumbled, Dress};
use crate::dungeon::weather;
use crate::host::traps::Trap;
use engine::prelude::*;
use solvane_areas::continent::Continent;
use solvane_areas::dungeon::{Hides, Secret};
use solvane_areas::life::traps::{Hidden, HiddenIs, TrapKind};
use solvane_areas::noise::Rng;
use solvane_areas::pits::{DEEP_M, RADIUS_M};
use std::f32::consts::TAU;

/// So many models of each kind.
const LOOKS: u32 = 3;
/// How far the mat reaches over the rim of the hole (m), and how far it sags in the middle.
const LAPS_M: f32 = 0.4;
const SAGS_M: f32 = 0.13;
const LEAVES: usize = 420;
const STRAWS: usize = 170;
/// The loop: half as wide as it is (m).
const LOOP_M: f32 = 0.34;
/// Where the tip of the bent sapling hangs over the peg, before the loop.
const TIP: Vec3 = Vec3::new(0.1, 1.15, -1.15);

fn polar(a: f32, r: f32, y: f32) -> Vec3 {
    Vec3::new(a.sin() * r, y, a.cos() * r)
}

/// How high the mat lies `r` metres from its middle.
fn mat_up(r: f32) -> f32 {
    let t = (r / RADIUS_M).min(1.);
    0.1 - SAGS_M * (1. - t * t) - 0.12 * ((r - RADIUS_M) / LAPS_M).clamp(0., 1.)
}

fn dead_leaf(rng: &mut Rng) -> Color {
    let of = [rgb(148, 92, 46), rgb(122, 78, 44), rgb(166, 116, 62), rgb(98, 68, 44), rgb(134, 104, 66)];
    dimmed(of[rng.range([0., 4.99]) as usize], rng.range([0.6, 1.]))
}

fn earth(rng: &mut Rng) -> Color {
    dimmed(rgb(104, 80, 58), rng.range([0.65, 1.]))
}

/// What is strewn over the branches.
fn mat(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    const SIDES: usize = 28;
    let far = RADIUS_M + LAPS_M;
    let ragged: Vec<f32> = (0..SIDES).map(|_| rng.range([0.86, 1.06])).collect();
    let mut under: Vec<engine::mesh::PointId> = vec![];
    let mid = m.add_point(Vec3::Y * (mat_up(0.) - 0.02))?;
    m.set_point_color(mid, rgb(62, 46, 32))?;
    for ring in 1..=5 {
        let points = (0..SIDES)
            .map(|i| {
                let r = far * ring as f32 / 5. * if ring == 5 { ragged[i] } else { 1. };
                let p = m.add_point(polar(TAU * i as f32 / SIDES as f32, r, mat_up(r) - 0.02 + rng.range([-0.02, 0.02])))?;
                m.set_point_color(p, dimmed(rgb(92, 68, 46), rng.range([0.6, 1.])))?;
                Ok::<_, EngineError>(p)
            })
            .collect::<EngineResult<Vec<_>>>()?;
        for i in 0..SIDES {
            let j = (i + 1) % SIDES;
            if ring == 1 {
                m.add_triangle(mid, points[i], points[j])?;
            } else {
                m.add_quad(under[i], points[i], points[j], under[j])?;
            }
        }
        under = points;
    }
    let mut strew = |n: usize, size: [[f32; 2]; 2], straw: bool, rng: &mut Rng| -> EngineResult<()> {
        for _ in 0..n {
            let r = far * 1.04 * rng.range([0., 1.]).sqrt();
            let p = polar(rng.range([0., TAU]), r, mat_up(r) + rng.range([0., 0.035]));
            let way = polar(rng.range([0., TAU]), 1., rng.range([-0.12, 0.4])).normalize();
            let c = if straw { dimmed(rgb(176, 156, 96), rng.range([0.55, 0.95])) } else { dead_leaf(rng) };
            leaf(&mut m, p, way, [rng.range(size[0]), rng.range(size[1])], c)?;
        }
        Ok(())
    };
    strew(LEAVES, [[0.1, 0.19], [0.06, 0.12]], false, rng)?;
    strew(STRAWS, [[0.22, 0.42], [0.008, 0.016]], true, rng)?;
    Ok(m)
}

/// The ends of the branches it lies on: they look out all round the rim.
fn branch_ends(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for i in 0..13 {
        let a = TAU * (i as f32 + rng.range([-0.3, 0.3])) / 13.;
        let (from, to) = (RADIUS_M * 0.75, RADIUS_M + LAPS_M + rng.range([0.05, 0.4]));
        let mid = (from + to) * 0.5;
        let thick = rng.range([0.016, 0.034]);
        let bend = rng.range([-0.07, 0.07]);
        let path = [
            (polar(a, from, mat_up(from) - 0.01), thick * 1.1),
            (polar(a + bend, mid, mat_up(mid) + 0.045), thick),
            (polar(a, to, rng.range([0.03, 0.1])), thick * 0.75),
        ];
        root(&mut m, path, 0.35, dimmed(rgb(134, 110, 84), rng.range([0.7, 1.])))?;
    }
    weather::wood().apply_scaled(&mut m, 0.5)?;
    Ok(m)
}

/// The earth that came out of the hole, thrown to one side: what was not carried off.
fn spoil(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let rough = Dress { chip_m: 0.05, worn: 1. };
    for _ in 0..74 {
        // Thickest in the middle of its arc, and lower outwards.
        let (side, out) = (rng.range([-1., 1.]) * rng.range([0.3, 1.]), rng.range([0., 1.]));
        let half = rng.range([0.035, 0.13]) * (1.15 - 0.5 * side.abs()) * (1.1 - 0.5 * out);
        let up = 0.13 * (1. - side.abs()) * (1. - out) + half * 0.25;
        let p = polar(side * 0.75, RADIUS_M + LAPS_M + 0.15 + out * 0.8, up);
        block(&mut m, p, tumbled(35., rng), Vec3::new(half * 1.25, half * 0.8, half), earth(rng), rough, rng)?;
    }
    texture_layer(GroundLayer::Dirt).apply_triplanar(&mut m)?;
    Ok(m)
}

/// The loop on the ground with the end of its line, about its own middle.
fn noose(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let rope = rgb(196, 176, 132);
    let ring: [(Vec3, f32); 17] = std::array::from_fn(|i| {
        let a = TAU * i as f32 / 16.;
        (polar(a, LOOP_M * (1. + 0.05 * (3. * a).sin()), 0.05 + 0.02 * (2. * a).cos()), 0.008)
    });
    root(&mut m, ring, 0., rope)?;
    // The knot, and the line to the peg.
    let knot = ring[8].0;
    root(&mut m, [(knot - Vec3::X * 0.02, 0.014), (knot, 0.018), (knot + Vec3::X * 0.02, 0.014)], 0., dimmed(rope, 0.85))?;
    let peg = Vec3::new(TIP.x, 0.2, TIP.z + 0.03);
    root(&mut m, [(knot, 0.008), (knot.lerp(peg, 0.5) + Vec3::new(rng.range([-0.06, 0.06]), -0.06, 0.), 0.008), (peg, 0.008)], 0., rope)?;
    Ok(m)
}

/// The sapling somebody bent down, and the peg that holds it.
fn sapling(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let bark = rgb(112, 92, 70);
    let foot = Vec3::new(TIP.x + rng.range([-0.2, 0.2]), -0.25, TIP.z - 1.25);
    let up = |t: f32, y: f32| Vec3::new(foot.x + (TIP.x - foot.x) * t, y, foot.z + (TIP.z - foot.z) * t);
    let stem = [(foot, 0.042), (up(0.02, 0.7), 0.036), (up(0.25, 1.55), 0.028), (up(0.65, 1.7), 0.02), (TIP, 0.011)];
    root(&mut m, stem, 0.3, bark)?;
    for t in [0.2, 0.4, 0.55, 0.75, 0.9] {
        let p = up(t, 1.5 + 0.2 * (1. - (t * 2. - 1.1f32).powi(2)));
        let way = Vec3::new(rng.range([-1., 1.]), rng.range([0.1, 0.7]), rng.range([-0.3, 0.6])).normalize();
        let end = p + way * rng.range([0.2, 0.42]);
        root(&mut m, [(p, 0.01), (p.lerp(end, 0.5) + Vec3::Y * 0.03, 0.007), (end, 0.004)], 0., bark)?;
    }
    // Two pegs, one hooked into the other, with the line of the sapling on the upper one.
    let hook = Vec3::new(TIP.x, 0.2, TIP.z);
    root(&mut m, [(hook - Vec3::Y * 0.4, 0.024), (hook, 0.022), (hook + Vec3::Y * 0.07, 0.018)], 0., rgb(188, 154, 108))?;
    root(&mut m, [(hook + Vec3::new(-0.09, 0.03, 0.02), 0.014), (hook + Vec3::new(0.09, 0.045, 0.02), 0.014)], 0., rgb(196, 164, 118))?;
    weather::wood().apply_scaled(&mut m, 0.4)?;
    root(&mut m, [(TIP, 0.007), (TIP.lerp(hook, 0.5), 0.007), (hook + Vec3::Y * 0.05, 0.007)], 0., rgb(196, 176, 132))?;
    Ok(m)
}

/// The forked twigs that hold the loop open, and leaves strewn to hide it.
fn twigs(rng: &mut Rng) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for side in [-1., 1.] {
        let foot = Vec3::new(side * (LOOP_M + 0.015), -0.08, 0.04);
        let fork = foot + Vec3::new(side * 0.02, 0.14, 0.);
        let bark = dimmed(rgb(140, 112, 82), rng.range([0.8, 1.]));
        root(&mut m, [(foot, 0.011), (fork, 0.01)], 0., bark)?;
        for z in [-1., 1.] {
            root(&mut m, [(fork, 0.009), (fork + Vec3::new(side * 0.02, 0.1, z * 0.05), 0.006)], 0., bark)?;
        }
    }
    for _ in 0..26 {
        let p = polar(rng.range([0., TAU]), LOOP_M * rng.range([0.2, 1.7]), 0.02);
        leaf(&mut m, p, polar(rng.range([0., TAU]), 1., rng.range([0., 0.3])).normalize(), [rng.range([0.09, 0.15]), rng.range([0.05, 0.09])], dead_leaf(rng))?;
    }
    Ok(m)
}

/// One look of a pit or a snare.
pub(super) fn make(is: Hides, look: u32) -> EngineResult<Find> {
    let mut rng = Rng::new(0x9175 + u64::from(look));
    let still = Place::new(0., 0., 0.);
    if is == Hides::Pit {
        // On the floor of the hole it is a heap, narrower than it was.
        let down = Place::new(0., 0.16 - DEEP_M, 0.).with_yaw_deg(24.).with_scale(0.66);
        return Ok(Find { stands: vec![spoil(&mut rng)?], moves: Some((mat(&mut rng)?, [still, down])), half: None, sign: branch_ends(&mut rng)? });
    }
    // Up at the tip of the sapling, that sprang back.
    let up = Place::new(TIP.x, TIP.y - 0.45, TIP.z + 0.15).with_pitch_deg(-80.);
    Ok(Find { stands: vec![sapling(&mut rng)?], moves: Some((noose(&mut rng)?, [still, up])), half: None, sign: twigs(&mut rng)? })
}

/// `p` of the model as it lies on ground that rises by `slope` (metres a metre, east and south),
/// for a thing turned by `yaw_deg`.
fn on_slope(p: Place, slope: Vec2, yaw_deg: f32) -> Place {
    let own = Place::new(0., 0., 0.).with_yaw_deg(-yaw_deg).to_matrix();
    let up = own.transform_vector3(Vec3::new(-slope.x, 1., -slope.y).normalize());
    let tilt = Quat::from_rotation_arc(Vec3::Y, up);
    let mut out = p;
    out.position = tilt * p.position;
    if p.pitch_degrees == 0. {
        out.pitch_degrees = up.z.atan2(up.y).to_degrees();
        out.roll_degrees = (-up.x).asin().to_degrees();
    }
    out
}

/// What the prompt says, and what opens.
fn words(is: Hides) -> [&'static str; 2] {
    match is {
        Hides::Pit => ["Pull the branches away", "Pit"],
        _ => ["Spring the snare", "Snare"],
    }
}

impl DelveSetPlan {
    /// The pits and snares of the land, for the host and for the eye. Each is a site of its own.
    pub fn add_traps(&mut self, c: &Continent, hidden: &[Hidden]) -> EngineResult<()> {
        let looks = |is| -> EngineResult<Vec<_>> {
            (0..LOOKS)
                .map(|i| {
                    let f = make(is, i)?;
                    let (moves, lies) = f.moves.expect("both kinds move");
                    let stands: Vec<_> = f.stands.into_iter().map(Mesh::prepare).collect();
                    Ok((stands, moves.prepare(), lies, f.sign.prepare()))
                })
                .collect()
        };
        let (pits, snares) = (looks(Hides::Pit)?, looks(Hides::Snare)?);
        for h in hidden {
            let HiddenIs::Trap(kind) = h.is else { continue };
            let is = if kind == TrapKind::Pit { Hides::Pit } else { Hides::Snare };
            let [x, z] = h.at;
            let at = [x, c.drawn_height(x, z), z];
            let made = &if is == Hides::Pit { &pits } else { &snares }[(h.seed % LOOKS) as usize];
            let secret = Secret { id: h.id.clone(), is, within: None, at, yaw_deg: h.yaw_deg, wide_m: 0., distance_m: is.notices_m(), clues: vec![] };
            let slope = {
                let rises = |dx: f32, dz: f32| (c.drawn_height(x + dx, z + dz) - c.drawn_height(x - dx, z - dz)) / (2. * RADIUS_M);
                Vec2::new(rises(RADIUS_M, 0.), rises(0., RADIUS_M))
            };
            let base = Place::new(at[0], at[1], at[2]).with_yaw_deg(h.yaw_deg);
            let lies = |p: Place| on_slope(p, slope, h.yaw_deg);
            for mesh in &made.0 {
                self.scenery.push((mesh.clone(), super::leaves::on(base, lies(Place::new(0., 0., 0.)))));
            }
            self.fixtures.push(PreparedFixture {
                id: h.id.clone(),
                at: Vec3::from_array(at),
                yaw_deg: h.yaw_deg,
                kind: PreparedFixtureKind::Hidden { is, moves: Some((made.1.clone(), made.2.map(lies))) },
            });
            self.clues.push(Clues::lying(&secret, made.3.clone(), lies(Place::new(0., 0., 0.))));
            let [label, name] = words(is).map(str::to_owned);
            let mut site = SiteRules::new(&h.id, 1, vec![], &[], &[]);
            site.fixtures.push(FixtureRule::Hidden { id: h.id.clone(), at, is, label, name });
            site.secrets.push(secret);
            site.traps.push(Trap { id: h.id.clone(), is, at, camp: h.camp.clone() });
            self.rules.sites.push(site);
        }
        Ok(())
    }
}

/// A pit and a snare as they lie, and behind them both sprung: `SIGHT=traps`.
pub(crate) fn show(art: &mut crate::towns::landmarks::Art, at: Place) -> EngineResult<()> {
    for (i, is) in [Hides::Pit, Hides::Snare].into_iter().enumerate() {
        for open in [false, true] {
            let place = Place { position: at.position + Vec3::new(5. * i as f32, 0.01, if open { -6. } else { 0. }), ..at };
            let find = make(is, i as u32)?;
            for m in find.stands {
                art.add(m, place);
            }
            let (mesh, lies) = find.moves.expect("both kinds move");
            // There is no hole in the paved square: the heap lies on it.
            let lies = lies.map(|p| Place { position: p.position.max(Vec3::new(-9., 0., -9.)), ..p });
            art.add(mesh, super::leaves::hung(place, super::Motion::Slide(lies)).at(if open { 1. } else { 0. }));
            if !open {
                art.add(find.sign, place);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mat_lies_along_the_slope_whichever_way_it_is_turned() {
        for (slope, yaw) in [(Vec2::new(0.3, 0.), 0.), (Vec2::new(-0.2, 0.25), 70.), (Vec2::new(0.1, -0.3), 200.)] {
            let lies = on_slope(Place::new(0., 0., 0.), slope, yaw);
            let up = super::super::leaves::on(Place::new(0., 0., 0.).with_yaw_deg(yaw), lies).to_matrix().transform_vector3(Vec3::Y);
            let ground = Vec3::new(-slope.x, 1., -slope.y).normalize();
            assert!(up.distance(ground) < 0.02, "{slope} {yaw}: {up} on {ground}");
        }
    }
}
