//! What the Quarry keeps from whoever counts there: the hole nine prisoners lay in before they
//! went, the lodge of the masons who cut one stone to our size, and the drift that was walled up
//! with its shift inside. And the blocks that today's prisoners stand at.
use super::*;

pub(super) fn prepare(w: &Warren, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    nines_hide(w, rng, out)?;
    lodge(w, rng, out)?;
    drift(w, out)?;
    // The masons had light from above in both, and it still falls in.
    daylight(w, "masons_lodge", [0.27, -0.09], rng, out)?;
    daylight(w, "walled_drift", [0.2, 0.25], rng, out)?;
    worked(w, rng, out)
}

/// Nine pairs of irons struck open and laid in a row, as one lays out boots.
fn nines_hide(w: &Warren, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    let room = Hall::of(w, "the_nines_hide")?;
    let mut places = vec![];
    for i in 0..9 {
        let local = Vec3::new(1.9 - 0.5 * i as f32, 1., 3.6 + 0.08 * (i % 3) as f32);
        let p = room.world(local);
        let floor = w.floor_below(p.to_array(), 3.).and_then(|y| w.drawn_floor(p.x, y, p.z)).ok_or_else(|| bad("the nine have a floor"))?;
        places.push(Place::new(p.x, floor, p.z).with_yaw_deg(rng.range([-14., 14.])));
    }
    let mut m = Casting::default();
    let rust = rgb(126, 84, 62);
    for k in BOTH {
        // A cuff, open at the front.
        let c = X * k * 0.1 + Y * 0.022;
        for i in 0..7 {
            let at = |i: usize| {
                let a = 0.5 + i as f32 / 7. * (std::f32::consts::TAU - 1.);
                c + Vec3::new(a.sin() * 0.075, 0., a.cos() * 0.075)
            };
            beam(&mut m.bronze, at(i), at(i + 1), 0.034, rust)?;
        }
    }
    for i in 0..6 {
        let at = |i: usize| Vec3::new((i as f32 / 6. - 0.5) * 0.2, 0.014, -0.09 - 0.12 * (i as f32 / 6. * 3.2).sin());
        beam(&mut m.bronze, at(i), at(i + 1), 0.022, rust)?;
    }
    finish(m, places, out)
}

/// A giant's bench with a giant's chisels on it, and in the middle of the floor a finished stone
/// that a grown human can look in the eye.
fn lodge(w: &Warren, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    let room = Hall::of(w, "masons_lodge")?;
    let mut m = Casting::default();
    // The bench stands along the north wall: two blocks and a slab.
    for k in BOTH {
        block(&mut m.stone, Vec3::new(k * 3.1, 1.25, 0.), axes(0.), Vec3::new(0.8, 1.27, 1.1), tone(rng), SPLIT, rng)?;
    }
    block(&mut m.stone, Y * 2.86, axes(0.), Vec3::new(5., 0.36, 1.35), tone(rng), SAWN, rng)?;
    m.stops.push((Y * 1.6, Vec3::new(5., 1.62, 1.35)));
    // Chisels in the order one takes them up, from as long as a man down to a hand.
    for i in 0..7 {
        let (x, long) = (-3.9 + 0.95 * i as f32, 2.1 - 0.24 * i as f32);
        let thick = 0.15 - 0.012 * i as f32;
        let a = Vec3::new(x, 3.21 + thick * 0.5, -long * 0.5);
        beam(&mut m.bronze, a, a + Z * long, thick, gold())?;
    }
    // And one that would fit nobody who worked here, with a mallet to it.
    let small = Vec3::new(3.5, 3.23, 0.3);
    beam(&mut m.bronze, small, small + Vec3::new(0.05, 0., 0.24), 0.028, gold())?;
    beam(&mut m.enamel, small + X * 0.3, small + Vec3::new(0.34, 0., 0.3), 0.034, timber())?;
    // Its great mallet leans at the bench's end.
    let foot = Vec3::new(5.9, 0.42, 0.5);
    beam(&mut m.enamel, foot, Vec3::new(5.15, 3.5, 0.1), 0.17, timber())?;
    block(&mut m.stone, foot, axes(20.), Vec3::new(0.42, 0.42, 0.7), tone(rng), SAWN, rng)?;
    m.stops.push((foot, Vec3::new(0.5, 0.45, 0.75)));
    finish(m, vec![room.place(Vec3::new(0., 0., -room.half.z + 1.75), 0.)], out)?;

    let mut m = Casting::default();
    let half = Vec3::new(0.52, 0.98, 0.3);
    for k in BOTH {
        beam(&mut m.enamel, Vec3::new(k * 0.33, 0.09, -0.62), Vec3::new(k * 0.33, 0.09, 0.62), 0.18, timber())?;
    }
    let c = Y * (0.17 + half.y);
    block(&mut m.stone, c, axes(0.), half, rgb(255, 246, 236), Dress { chip_m: 0.012, worn: 0.3 }, rng)?;
    for k in BOTH {
        for i in 0..4 {
            let at = c + Y * (0.62 - 0.42 * i as f32) + Z * k * (half.z + 0.012);
            carved(&mut m, at, [X * k, Y, Z * k], 0.34, true, rng)?;
        }
    }
    m.stops.push((c, half));
    // It has a light of its own: the bronze kept the day it was poured.
    m.lamps.push((c + Vec3::new(0., 1.5, 1.2), rgb(255, 214, 150), 26., 11.));
    finish(m, vec![room.place(Vec3::new(3.6, 0., 0.), -90.)], out)
}

/// The shift that was still in there: one at the wall with its pick up, one running for the door.
fn drift(w: &Warren, out: &mut Out) -> EngineResult<()> {
    let room = Hall::of(w, "walled_drift")?;
    let mut m = Casting::default();
    // Two frames of pit props under the roof they were set for.
    for x in [-3.4, 4.6] {
        let top = 4.5;
        for k in BOTH {
            let foot = Vec3::new(x, -0.1, k * 5.2);
            beam(&mut m.enamel, foot, foot + Vec3::new(0., top, -k * 0.35), 0.42, timber())?;
            m.stops.push((foot + Y * 2.2, Vec3::new(0.24, 2.3, 0.3)));
            beam(&mut m.enamel, foot + Vec3::new(0., top - 1.3, -k * 0.2), Vec3::new(x, top + 0.05, k * 3.4), 0.24, timber())?;
        }
        beam(&mut m.enamel, Vec3::new(x, top + 0.1, -5.5), Vec3::new(x, top + 0.1, 5.5), 0.46, timber())?;
    }
    finish(m, vec![room.place(Vec3::ZERO, 0.)], out)?;
    let grey = rgb(206, 200, 194);
    let caught = [("creature_redjaw_gnoll", "Attack", 0.3, 1., [5.4, -4.6], 160.), ("creature_goblin_scavenger", "Run", 0.2, 1.05, [-3.2, 2.6], -80.)];
    for (creature, clip, at_s, scale, [x, z], yaw) in caught {
        let mut mesh = petrified(creature, clip, at_s, scale, grey)?;
        let half = mesh.bounds().map_or(1., |(lo, hi)| (hi.y - lo.y) * 0.5);
        stone_of("granite", 1.6, &mut mesh)?;
        let place = room.place(Vec3::new(x, -0.04, z), yaw);
        let mut stop = place;
        stop.position.y += half;
        out.2.push((stop, Vec3::new(half * 0.32, half, half * 0.32)));
        out.0.push((mesh.prepare(), vec![place]));
    }
    Ok(())
}

/// The blocks the gangs of the saw floor and of the pens are breaking, their chips about them.
fn worked(w: &Warren, rng: &mut Rng, out: &mut Out) -> EngineResult<()> {
    for (id, [x, z], yaw) in [("saw_floor", [-11.8, -11.8], 0.), ("brand_pens", [-3.6, 7.8], 90.)] {
        let room = Hall::of(w, id)?;
        let mut m = Casting::default();
        let half = Vec3::new(1.5, 0.52, 0.72);
        let turn = Place::new(0., 0., 0.).with_roll_deg(2.5).to_matrix();
        let ax = [X, Y, Z].map(|a| turn.transform_vector3(a));
        block(&mut m.stone, Y * (half.y - 0.06), ax, half, tone(rng), Dress { chip_m: 0.2, worn: 1. }, rng)?;
        m.stops.push((Y * half.y, half));
        for i in 0..16 {
            let r = rng.range([0.07, 0.17]);
            let at = Vec3::new(rng.range([-1.9, 1.9]), r * 0.45, 1.0 + rng.range([0., 0.55]));
            let size = Vec3::new(r, r * 0.6, r * rng.range([0.6, 1.1]));
            block(&mut m.stone, at, axes(37. * i as f32), size, tone(rng), Dress { chip_m: 0.06, worn: 1. }, rng)?;
        }
        finish(m, vec![room.place(Vec3::new(x, 0., z), yaw)], out)?;
    }
    Ok(())
}
