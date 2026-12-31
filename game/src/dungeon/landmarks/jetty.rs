//! A jetty over a pool (crossing `jetty`): old planks on piles that stand on the bed, with
//! nothing at its sides that would keep one out of the water.
use super::forms::{beam, dimmed, turned};
use super::works::{cord, decking, standing_wood, wooden};
use super::*;
use solvane_areas::dungeon::Crossing;
use solvane_areas::noise::Rng;
use solvane_base::rng::name_hash;

/// How far apart its piles stand.
const BAY_M: f32 = 3.1;
/// How thick what one walks on is.
const DECK_M: f32 = 0.34;
/// A bed farther down than this has no piles on it.
const DEEPEST_M: f32 = 14.;

fn planks() -> Color {
    rgb(150, 138, 120)
}
fn tarred() -> Color {
    rgb(92, 82, 74)
}

pub(super) fn crossing(w: &Warren, span: &Crossing, batches: &mut Batch, lamps: &mut Vec<Lamp>, solids: &mut Stops) -> EngineResult<()> {
    let (a, b) = (Vec3::from_array(span.from), Vec3::from_array(span.to));
    let mid = (a + b) * 0.5;
    let place = Place::new(mid.x, mid.y, mid.z).with_yaw_deg(flat::yaw_along_x(b - a));
    let at = place.to_matrix();
    let mut rng = Rng::new(name_hash(w.file().seed, &format!("{a}{b}")));
    let (len, half) = (span.length(), span.width_m * 0.5);
    let mut m = Casting::default();
    let mut posts = Mesh::new();
    m.stops.push((-Y * DECK_M * 0.5, Vec3::new(len, DECK_M, span.width_m) * 0.5));
    decking(&mut m.enamel, -X * len * 0.5 - Y * 0.05, X * len * 0.5 - Y * 0.05, span.width_m - 0.1, 0.03, planks(), &mut rng)?;
    // Bearers under the planks, along the way.
    let bearers = (span.width_m / 1.7).ceil() as usize;
    for i in 0..=bearers {
        let z = (half - 0.35) * (2. * i as f32 / bearers as f32 - 1.);
        beam(&mut m.enamel, Vec3::new(-len * 0.5, -0.24, z), Vec3::new(len * 0.5, -0.24, z), 0.24, dimmed(tarred(), rng.range([0.8, 1.05])))?;
    }
    let bays = (len / BAY_M).round().max(1.) as usize;
    for i in 0..=bays {
        let x = (len * 0.5 - 0.4) * (2. * i as f32 / bays as f32 - 1.);
        beam(&mut m.enamel, Vec3::new(x, -0.5, -half - 0.15), Vec3::new(x, -0.5, half + 0.15), 0.28, tarred())?;
        let mut feet = vec![];
        for side in BOTH {
            let top = Vec3::new(x, -0.4, side * (half - 0.3));
            let world = at.transform_point3(top);
            let Some(bed) = w.floor_below(world.to_array(), DEEPEST_M) else { continue };
            // Every third pair rises over the planks, for a boat's rope.
            let head = if i % 3 == 1 { rng.range([0.75, 1.0]) } else { -0.06 };
            let r = rng.range([0.15, 0.19]);
            let lean = Vec3::new(rng.range([-0.12, 0.12]), 0., side * rng.range([0.1, 0.35]));
            let foot = top + lean - Y * (world.y - bed + 0.4);
            // Those that rise stand outside the planks' edge.
            let shift = if head > 0. { Z * side * 0.42 } else { Vec3::ZERO };
            pile(&mut posts, foot + shift, Vec3::new(top.x, head, top.z) + shift, r, &mut rng)?;
            feet.push((foot + shift, top + shift));
            if head > 0. {
                for k in 0..3 {
                    let y = head * 0.35 + 0.05 * k as f32;
                    turned(&mut m.enamel, top + shift + Y * (0.4 + y), [(-0.026, r + 0.012, 0.), (0., r + 0.042, 0.), (0.026, r + 0.012, 0.)], 14, rgb(168, 146, 106))?;
                }
                m.stops.push((top + shift + Y * (0.4 + head * 0.5), Vec3::new(r, head * 0.5, r)));
                if rng.f32() < 0.6 {
                    let end = top + shift + Vec3::new(rng.range([-0.7, 0.7]), -rng.range([0.9, 1.6]), side * rng.range([0.15, 0.4]));
                    cord(&mut m.enamel, top + shift + Y * (0.45 + head * 0.35) + Z * side * r, end, [0.12, 0.022], rgb(150, 132, 98))?;
                }
            }
        }
        // A brace across each second pair, over the water and under it.
        if let ([(a, b), (c, d)], 0) = (&feet[..], i % 2) {
            beam(&mut m.enamel, a.lerp(*b, 0.72), *d - Y * 0.25, 0.15, dimmed(tarred(), 0.9))?;
            beam(&mut m.enamel, c.lerp(*d, 0.72) + X * 0.18, *b - Y * 0.25 + X * 0.18, 0.15, dimmed(tarred(), 0.85))?;
        }
    }
    wooden(&mut m.enamel)?;
    standing_wood(&mut posts)?;
    batches.push((posts.prepare(), vec![place]));
    m.publish(vec![place], batches, lamps, solids)
}

/// A pile: a trunk with its head split by hammers, green where the water stands.
fn pile(m: &mut Mesh, foot: Vec3, head: Vec3, r: f32, rng: &mut Rng) -> EngineResult<()> {
    let run = head - foot;
    let at = |t: f32| foot + run * t;
    let bow = Vec3::new(rng.range([-0.06, 0.06]), 0., rng.range([-0.06, 0.06]));
    super::forms::root(m, [(at(0.), r * 1.12), (at(0.35) + bow, r * 1.08), (at(0.7) + bow, r), (at(0.95), r * 0.97), (at(1.), r * 0.9)], 0.12, dimmed(tarred(), rng.range([0.85, 1.1])))
}
