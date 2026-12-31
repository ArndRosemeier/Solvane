//! The Shattered Sump of Korrath: a cool hole under the steppe where giants cut
//! columns and then stopped. Beasts lie round its pool, each at the foot of its own
//! broken columns, and at the bottom stands everything that looked at the Matriarch.
use super::briarjaw::{fleece, soft};
use super::ember::broken_columns;
use super::greybough::tracks;
use super::hewn::{axes, column, petrified, posed, stone_of};
use super::room::Room;
use super::works::{drift, roof_over, Works};
use super::*;

/// Black basalt, and a face that broke later and shows brown.
fn basalt() -> [Color; 2] {
    [rgb(150, 158, 178), rgb(168, 158, 160)]
}
/// The dust the wind carries in, as the floor wears it: heaped up dry, and lain on.
fn dust() -> [Color; 2] {
    [rgb(224, 212, 208), rgb(196, 180, 174)]
}

/// Where the beasts of the great hall lie: x and z in the world, and how large they are.
/// The first is the old lion's, the others are where the rounds of the crew begin.
const BEDS: [([f32; 2], f32); 6] =
    [([3506., -46.], 1.7), ([3489., -52.], 1.4), ([3493., -33.], 1.2), ([3508., -62.], 1.6), ([3513., -30.5], 1.), ([3485., -43.], 1.3)];

/// A creature, the clip it was in, how far (s), its size, where it stands (x, z), and which way it looked, in degrees from the well.
type Caught = (&'static str, &'static str, f32, f32, [f32; 2], f32);
/// The garden. Most of them were running. Those without a mark on them never turned round.
const GARDEN: [Caught; 14] = [
    ("wildmesh3d/lioness.glb", "run_fwd_01", 0.2, 1., [3493.5, -87.5], 12.),
    ("wildmesh3d/lioness.glb", "attack_fwd_01", 0.3, 1.05, [3506.5, -91.], 172.),
    ("wildmesh3d/aurochs.glb", "IdleToLying", 1.2, 1., [3487., -105.5], 205.),
    ("wildmesh3d/aurochs.glb", "WalkSlow_60", 0.4, 0.95, [3512.5, -95.5], 20.),
    ("wildmesh3d/warthog.glb", "RunFast_F", 0.2, 1., [3488., -92.5], -8.),
    ("wildmesh3d/warthog.glb", "RunFast_F", 0.35, 0.8, [3490.2, -90.6], 10.),
    ("wildmesh3d/hyena.glb", "RunFast_F", 0.25, 1., [3514.2, -106.], -15.),
    ("wildmesh3d/hyena.glb", "RunFast_F", 0.1, 1., [3496.5, -112.2], 14.),
    ("wildmesh3d/honey-badger.glb", "WalkMedium_F", 0.2, 1.1, [3484.5, -98.8], 180.),
    ("wildmesh3d/lioness.glb", "run_fwd_01", 0.35, 0.95, [3498.2, -91.2], -10.),
    ("wildmesh3d/lioness.glb", "attack_fwd_01", 0.2, 1., [3490.6, -102.6], 168.),
    ("wildmesh3d/aurochs.glb", "WalkSlow_60", 0.9, 1., [3494., -108.], -25.),
    ("wildmesh3d/warthog.glb", "RunFast_F", 0.1, 0.95, [3500.6, -109.4], 6.),
    ("wildmesh3d/hyena.glb", "RunFast_F", 0.4, 1.05, [3506.6, -104.8], 22.),
];

pub(super) fn prepare(mut k: Works, land: &dyn Fn(f32, f32) -> f32) -> EngineResult<Art> {
    cut(&mut k, land)?;
    for (id, n) in [("room_0", 11), ("room_1", 7), ("room_2", 26), ("room_3", 15), ("room_4", 19), ("room_5", 12)] {
        broken_columns(&mut k, id, n, basalt())?;
    }
    lying_places(&mut k)?;
    trails(&mut k)?;
    garden(&mut k)?;
    drum(&mut k)?;
    daylight(&mut k)?;
    Ok(k.art)
}

/// Where the giants began: ranks of columns on both sides of the way in, taller than a
/// house, and a drum they had cut free and never fetched.
fn cut(k: &mut Works, land: &dyn Fn(f32, f32) -> f32) -> EngineResult<()> {
    let Some(mouth) = k.w.mouths().next().map(|m| Place::new(m.at[0], m.at[1], m.at[2]).with_yaw_deg(m.yaw())) else { return Ok(()) };
    let to_world = mouth.to_matrix();
    let ground = |x: f32, z: f32| {
        let p = to_world.transform_point3(Vec3::new(x, 0., z));
        land(p.x, p.z) - mouth.position.y
    };
    let mut m = Casting::default();
    for side in [-1., 1.] {
        for (i, (x, z, r, h)) in [(5.9, 0.4, 1.3, 4.6), (7.4, 2.6, 1.7, 7.4), (6.2, 5.2, 1.4, 9.2), (9.9, 0.8, 1.5, 4.0)].into_iter().enumerate() {
            // (The yard was dug after the land was laid, and falls away: they reach well under it.)
            let foot = Vec3::new(side * x, -5., z);
            let lean = Vec3::new(side * 0.25, 0., k.rng.range([-0.3, 0.1]));
            let tall = 5. + h * k.rng.range([0.85, 1.1]) + ground(side * x, z).clamp(0., 1.5);
            m.columns(foot, r, tall, lean, &mut k.rng, basalt()[i % 2])?;
        }
    }
    let at = Vec3::new(-9.2, ground(-9.2, -7.), -7.);
    let r = 1.35;
    let along = Vec3::new(0.35, 0., 1.).normalize();
    let profile = [(-1.6, 0., 0.), (-1.6, r, 0.), (-0.9, r, 0.), (-0.86, r * 0.93, 0.), (0.86, r * 0.93, 0.), (0.9, r, 0.), (1.5, r * 0.97, 0.), (1.62, r * 0.6, 0.), (1.55, 0., 0.)];
    super::forms::lathe(&mut m.stone, at + Y * (r * 0.8), [along, along.cross(Y)], &profile, 20, |_| basalt()[0])?;
    m.stops.push((at + Y * (r * 0.7), Vec3::new(1.4, r, 1.4)));
    k.lay(m, vec![mouth])
}

/// Dust scraped together into a low wall by one that turns round before it lies down, and its hair.
fn lair([cloth, sand]: [&mut Mesh; 2], room: &Room, at: Vec3, size: f32, seed: u64, k: &mut Works) -> EngineResult<()> {
    let turn = k.rng.f32() * TAU;
    for i in 0..9 {
        let a = turn + TAU * 0.8 * i as f32 / 8.;
        let p = at + Vec3::new(a.sin() * 1.12, 0., a.cos()) * size * k.rng.range([1.12, 1.28]);
        let half = size * k.rng.range([0.5, 0.68]);
        // (The floor is not level: each heap lies on its own bit of it.)
        let Some(p) = room.floor(p.with_y(0.)) else { continue };
        drift(sand, p - Y * 0.02, [half, half * 0.9], 0.16 + 0.08 * size, seed ^ (i + 1), dust())?;
    }
    for _ in 0..3 {
        let a = k.rng.f32() * TAU;
        fleece(cloth, at + Vec3::new(a.sin(), 0., a.cos()) * size * k.rng.range([0.2, 0.6]), 0.3, k)?;
    }
    Ok(())
}

/// A hollow in the dust for each beast of the hall, with a broken rank of columns at its back.
fn lying_places(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_2")?;
    let back = room.place().to_matrix().inverse();
    let pool = back.transform_point3(Vec3::new(3518.5, room.mid.y, -42.));
    let (mut m, mut sand) = (Casting::default(), Mesh::new());
    for (i, (at, size)) in BEDS.into_iter().enumerate() {
        let Some(at) = room.floor(back.transform_point3(Vec3::new(at[0], room.mid.y, at[1])).with_y(0.)) else { continue };
        lair([&mut m.cloth, &mut sand], &room, at, size, 0x4b0a ^ (i as u64) << 4, k)?;
        // Away from the water, so that it is watched over the back of nobody.
        let away = (at - pool).with_y(0.).normalize();
        let side = away.cross(Y);
        for j in 0..7 {
            let across = (j as f32 - 3.) * 0.62;
            let p = at + away * (size * 1.5 + 0.9 - 0.09 * across * across) + side * across;
            let Some(p) = room.floor(p.with_y(0.)).filter(|p| !room.on_a_way(*p, 1.4)) else { continue };
            let r = k.rng.range([0.3, 0.37]);
            let high = k.rng.range([0.5, 1.5]);
            column(&mut m.stone, p - Y * 0.3, axes(k.rng.range([-6., 6.])), [r, high + 0.3], basalt()[j % 2], &mut k.rng)?;
            m.stops.push((p + Y * high * 0.45, Vec3::new(r * 0.95, high * 0.45, r * 0.95)));
        }
    }
    stone_of("red_sand", 3., &mut sand)?;
    k.show(sand, vec![room.place()]);
    soft(&mut m.cloth)?;
    k.lay(m, vec![room.place()])
}

/// The prints of what goes in and out: large ones to the water, and those of a hyena behind them.
fn trails(k: &mut Works) -> EngineResult<()> {
    let runs = [
        ("room_0", [[3543., 0.], [3532., -7.]], 0.3),
        ("room_0", [[3541.5, 1.], [3530.5, -6.]], 0.17),
        ("room_2", [[3508., -28.], [3511., -36.]], 0.3),
        ("room_2", [[3496., -36.], [3508., -40.]], 0.17),
        ("room_5", [[3474., -42.], [3466., -41.]], 0.34),
    ];
    for (id, ends, size) in runs {
        let room = k.room(id)?;
        let back = room.place().to_matrix().inverse();
        let mut m = Mesh::new();
        let ends = ends.map(|[x, z]| back.transform_point3(Vec3::new(x, room.mid.y, z)).with_y(0.));
        tracks(&mut m, ends, size, |p| room.floor(p))?;
        k.show(m, vec![room.place()]);
    }
    Ok(())
}

/// Everything that ever looked at her, as it stood.
fn garden(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_4")?;
    let root = crate::bodies::assets(&crate::game_root());
    let well = Vec3::new(3500., 0., -100.);
    let grey = rgb(255, 250, 240);
    for (file, clip, at_s, scale, [x, z], turn) in GARDEN {
        let cut = posed((&root.join(file), &root), clip, at_s, scale, grey)?;
        stand(k, &room, cut, Vec3::new(x, 0., z), flat::yaw_of(Vec3::new(x, 0., z) - well) + turn)?;
    }
    // Harn, who looked for all the others, before the door of their unfinished room.
    let harn = petrified("creature_hill_giant", "Attack", 0.45, 1.5, grey)?;
    stand(k, &room, harn, Vec3::new(3511., 0., -110.5), flat::yaw_of(well - Vec3::new(3511., 0., -110.5)))
}

/// Set a stone body on the floor of `room` at a place of the world, with a body to walk round.
fn stand(k: &mut Works, room: &Room, mut cut: Mesh, at: Vec3, yaw: f32) -> EngineResult<()> {
    let Some((lo, hi)) = cut.bounds() else { return Ok(()) };
    let back = room.place().to_matrix();
    let local = back.inverse().transform_point3(at.with_y(room.mid.y)).with_y(0.);
    let Some(floor) = room.floor(local) else {
        return Err(super::super::bad(format!("nothing for a stone beast to stand on at {at}")));
    };
    let foot = back.transform_point3(floor);
    stone_of("granite", 1.6, &mut cut)?;
    // Laid as a casting of its own, so that its body turns with it.
    let mut m = Casting::default();
    let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
    let long = Vec3::new(half.x.min(half.z) * 0.8, half.y * 0.8, half.z * 0.42);
    for z in [-0.42, 0.42] {
        m.stops.push((mid + Z * half.z * z - Y * lo.y, long));
    }
    let place = Place::new(foot.x, foot.y - 0.03 - lo.y, foot.z).with_yaw_deg(yaw);
    k.show(cut, vec![place]);
    k.lay(m, vec![place])
}

/// The giants' room: a drum as wide as a cart is long, with half of the storm's eye cut round it.
fn drum(k: &mut Works) -> EngineResult<()> {
    let room = k.room("giants_cell")?;
    let (r, high) = (2.3, 3.1);
    let mut stone = Mesh::new();
    turned(&mut stone, Vec3::ZERO, [(-0.3, r, 0.), (0.5, r, 0.), (0.56, r * 0.95, 0.), (high - 0.5, r * 0.95, 0.), (high - 0.44, r, 0.), (high - 0.06, r, 0.), (high, r * 0.96, 0.), (high, 0., 0.)], 28, rgb(236, 226, 216))?;
    stone_of("korrath_wall", 3., &mut stone)?;
    // The eye looks at whoever comes in: a spiral of three turns, of which one and a half are cut.
    let door = room.place().to_matrix().inverse().transform_point3(Vec3::new(3505., room.mid.y, -121.)).with_y(0.).normalize();
    let mut line = Mesh::new();
    let on = |across: f32, y: f32, out: f32| {
        let turn = Quat::from_rotation_y(across / r);
        turn * door * (r * 0.95 + out) + Y * y
    };
    let eye: [(Vec3, f32); 40] = std::array::from_fn(|i| {
        let a = 0.35 * i as f32;
        let out = 0.08 + 0.024 * i as f32;
        (on(out * a.cos(), high * 0.52 + out * a.sin(), 0.01), 0.045)
    });
    root(&mut line, eye, 0., rgb(214, 196, 178))?;
    for row in 0..2 {
        let y = [0.28, high - 0.25][row];
        let wave: [(Vec3, f32); 60] = std::array::from_fn(|i| {
            let a = i as f32 / 59. * TAU * 0.62 - TAU * 0.31;
            (on(a * r, y + 0.09 * (a * 14.).sin(), r * 0.05), 0.035)
        });
        root(&mut line, wave, 0., rgb(214, 196, 178))?;
    }
    stone_of("korrath_wall", 1.6, &mut line)?;
    k.show(stone, vec![room.place()]);
    k.show(line, vec![room.place()]);
    let mut m = Casting::default();
    m.stops.push((Y * high * 0.5, Vec3::new(r * 0.72, high * 0.5, r * 0.72)));
    m.stops.push((Y * high * 0.5, Vec3::new(r * 0.95, high * 0.5, r * 0.36)));
    m.stops.push((Y * high * 0.5, Vec3::new(r * 0.36, high * 0.5, r * 0.95)));
    let top = room.place().to_matrix().transform_point3(Y * (roof_over(&room, 0., 0.) - 0.5));
    k.light(day(top, 40., 90., 16.));
    k.lay(m, vec![room.place()])
}

/// Day that has come down through a crack in columns: hard, and white against the red.
fn day(from: Vec3, wide: f32, power: f32, reach: f32) -> Lamp {
    let mut lamp = Lamp::spot(from, -Y, wide, rgb(255, 238, 212), power, reach);
    if let LampShape::Spot { softness, .. } = &mut lamp.shape {
        *softness = 0.7;
    }
    lamp
}

fn daylight(k: &mut Works) -> EngineResult<()> {
    let room = k.room("room_2")?;
    let at = room.place().to_matrix();
    let back = at.inverse();
    for ([x, z], power, wide) in [([3516., -42.], 420., 26.), ([3504., -47.], 160., 30.), ([3492., -50.], 90., 34.)] {
        let p = back.transform_point3(Vec3::new(x, room.mid.y, z));
        k.light(day(at.transform_point3(p.with_y(roof_over(&room, p.x, p.z) - 0.6)), wide, power, 34.));
    }
    Ok(())
}
