//! Below the throne: the hall where the old thanes stand frozen and stare
//! at the dragons across the fjord, and the king among them. And two rooms
//! nobody is meant to find.
use super::*;
use crate::dungeon::landmarks::hewn::petrified;

fn ice() -> Color {
    rgb(190, 218, 238)
}

/// Where the floor ends at the window over the fjord, in the hall's own
/// metres, and what the thanes look at: the dragons' roosts beyond it.
const LEDGE: Vec3 = v(11.2, 0., 17.2);
const GAZE: Vec3 = v(26., 0., 34.);

/// The thanes who never woke: where each stands. The two gaps in the rows
/// (`hall_sleeper_west`, `hall_sleeper_east`) are kept for those who will.
const ASLEEP: [[f32; 2]; 6] = [[-12.6, -14.], [-12.6, 13.2], [-4.2, 16.4], [6.6, -15.6], [13., -11.6], [13.2, 6.2]];

pub(super) fn long_stare(r: &mut Room, w: &Warren, at: Place) -> EngineResult<()> {
    let rimed = finish::rimed_basalt()?;
    for (i, [x, z]) in ASLEEP.into_iter().enumerate() {
        let foot = v(x, 0., z);
        let yaw = flat::yaw_of([GAZE.x - x, GAZE.z - z]) + [4., -7., 3., -3., 6., -5.][i];
        let clip = ["Watch", "Idle"][i % 2];
        let mut dead = petrified("creature_frost_giant", clip, 0.35 * i as f32, 1.55 + 0.09 * (i * 2 % 3) as f32, rgb(196, 214, 232))?;
        rimed.apply_triplanar(&mut dead)?;
        let mut place = at;
        place.position = at.to_matrix().transform_point3(foot - Y * 0.12);
        place.yaw_degrees += yaw;
        r.still.push((dead, vec![place]));
        r.m.stops.push((foot + Y * 3., v(1.2, 3., 1.2)));
        // Three thousand winters of rime have grown up round its feet.
        for k in 0..7 {
            let a = TAU * (k as f32 + r.rng.range([-0.2, 0.2])) / 7.;
            let d = v(a.cos(), 0., a.sin());
            let (h, thick) = (r.rng.range([0.8, 2.9]), r.rng.range([0.3, 0.55]));
            let out = r.rng.range([1.35, 1.9]);
            ice_fang(r, foot + d * out, h, thick, -d * h * 0.16)?;
        }
        let ahead = (GAZE - foot).normalize();
        let stone = foot + ahead * 3.1;
        let across = v(-ahead.z, 0., ahead.x);
        block(&mut r.m.stone, stone + Y * 0.32, [across, Y, ahead], v(0.85, 0.42, 0.4), 0.09, &mut r.rng, dark())?;
        r.m.stops.push((stone + Y * 0.32, v(0.62, 0.42, 0.62)));
        // Its name, on the side one comes from.
        r.runes(stone + Y * 0.36 - ahead * 0.4, across, Y, -ahead, 0.36, 3)?;
        if i % 2 == 0 {
            r.m.lamps.push((stone + Y * 1.5 - ahead, rune(), 9., 13.));
        }
    }
    hanging(r, w, at)?;
    sill(r)?;
    // Snow has blown in as far as the king's heels.
    for (x, z, wide, h) in [(9.4, 17., 4.6, 0.5), (15., 14., 3.4, 0.7), (4.6, 18.6, 3., 0.45), (-14.8, 17.6, 3.2, 1.), (14.8, -17.4, 3.4, 1.1), (-14.8, -18., 3., 0.9), (15.2, 0.5, 2.6, 0.7)] {
        let seed = r.rng.range([0., 1e6]) as u64;
        heap(&mut r.snow, v(x, -0.12, z), wide, h, seed, rgb(238, 243, 250))?;
    }
    // Spears of those who came down to fetch the king.
    for (x, z, turn) in [(-3., 4.5, 0.4f32), (2.8, -6.2, 2.2), (5.4, 1.8, 4.), (-6.4, -10.4, 5.3)] {
        let d = v(turn.cos(), 0., turn.sin());
        let up = 0.11;
        beam(&mut r.m.enamel, v(x, up, z) - d * 1.9, v(x, up, z) + d * 0.2, 0.14, oak())?;
        beam(&mut r.m.enamel, v(x, up + 0.02, z) + d * 0.5 + v(d.z, 0., -d.x) * 0.5, v(x, up + 0.02, z) + d * 1.9 + v(d.z, 0., -d.x) * 0.9, 0.14, oak())?;
        spike(&mut r.m.bronze, &[(v(x, up + 0.02, z) + d * 1.9 + v(d.z, 0., -d.x) * 0.9, 0.15), (v(x, up, z) + d * 2.7 + v(d.z, 0., -d.x) * 1.1, 0.01)], turn as u64, steel())?;
    }
    r.fire_basket(v(-14.4, 0., -8.4), 3.2, 1.)?;
    for (p, much, reach) in [(v(10., 9., 20.), 26., 26.), (v(0., 12., 0.), 14., 26.), (v(-2., 11., -12.), 12., 22.)] {
        r.m.lamps.push((p, rgb(150, 205, 255), much, reach));
    }
    Ok(())
}

/// Ice grown up from the floor, broken in flat faces.
fn ice_fang(r: &mut Room, foot: Vec3, h: f32, thick: f32, lean: Vec3) -> EngineResult<()> {
    let seed = r.rng.range([0., 1e6]) as u64;
    let path = [(foot - Y * 0.5, thick * 1.15), (foot + Y * h * 0.35 + lean * 0.25, thick * 0.86), (foot + Y * h * 0.75 + lean * 0.7, thick * 0.45), (foot + Y * h + lean, 0.04)];
    spike(&mut r.ice, &path, seed, ice())
}

/// Icicles under the roof, longest over the window.
fn hanging(r: &mut Room, w: &Warren, at: Place) -> EngineResult<()> {
    let to = at.to_matrix();
    for i in 0..58 {
        let near = i % 3 == 0;
        // The land's own slope cuts the roof off along x + z = 25.
        let p = if near {
            let x = r.rng.range([5., 14.]);
            v(x, 9., 23.8 - x - r.rng.range([0., 3.]))
        } else {
            v(r.rng.range([-15., 15.]), 9., r.rng.range([-18., 16.]))
        };
        if p.x + p.z > 24. {
            continue;
        }
        let open = |y: f32| w.drawn_open(to.transform_point3(v(p.x, y, p.z)).to_array()) > 0.;
        if !open(p.y) {
            continue;
        }
        let Some(roof) = (0..80).map(|k| p.y + 0.25 * k as f32).find(|&y| !open(y)) else { continue };
        let h = r.rng.range(if near { [2.4, 5.4] } else { [1.2, 3.8] }).min(roof - 5.);
        if h < 0.8 {
            continue;
        }
        let (top, thick) = (v(p.x, roof, p.z), h * r.rng.range([0.09, 0.14]));
        let sway = v(r.rng.range([-0.05, 0.05]), 0., r.rng.range([-0.05, 0.05])) * h;
        spike(&mut r.ice, &[(top + Y * 0.8, thick * 1.25), (top - Y * h * 0.3, thick * 0.72), (top - Y * h * 0.72 + sway * 0.5, thick * 0.34), (top - Y * h + sway, 0.02)], i as u64, ice())?;
    }
    Ok(())
}

/// A wall of fallen ice across the window's foot, breast-high to a man: the
/// slope behind it ends in the fjord.
fn sill(r: &mut Room) -> EngineResult<()> {
    let out = v(0.72, 0., 0.69).normalize();
    let across = v(out.z, 0., -out.x);
    // The wind has worn a gap one can step out through.
    for i in (-5..=5).filter(|i| ![-1, 0].contains(i)) {
        for row in 0..2 {
            let mid = LEDGE + across * (1.35 * i as f32 + 0.6 * row as f32) + out * r.rng.range([-0.25, 0.25]);
            let half = v(r.rng.range([0.66, 0.84]), r.rng.range([0.42, 0.56]), r.rng.range([0.55, 0.85]));
            let c = mid + Y * (0.4 + 0.86 * row as f32);
            let turn = Vec2::from_angle(r.rng.range([-0.2, 0.2]));
            let along = (across * turn.x + out * turn.y).normalize();
            let off = along.cross(Y).normalize();
            block(&mut r.ice, c, [along, Y, off], half, 0.14, &mut r.rng, ice())?;
        }
    }
    let yaw = flat::yaw_of([out.x, out.z]);
    for (mid, half) in [(-4.75, 2.85), (4.1, 3.5)] {
        let c = LEDGE + across * mid;
        r.m.turned.push((Place::new(c.x, 0.8, c.z).with_yaw_deg(yaw), v(half, 0.95, 0.8)));
    }
    for k in BOTH {
        for j in 0..3 {
            let h = 3.6 - j as f32;
            ice_fang(r, LEDGE + across * (k * (5.6 - 0.9 * j as f32)) - out * (0.9 + 0.5 * j as f32), h, 0.62 - 0.1 * j as f32, across * (-k * 0.4))?;
        }
    }
    Ok(())
}

/// Where the berserkers cut away their names: a stone with every line struck
/// out but one, and the chips still lying round it.
pub(super) fn struck_names(r: &mut Room, _: &Warren, _: Place) -> EngineResult<()> {
    let c = v(0., 0., -2.6);
    r.m.stone_block(c + Y * 1.9, v(1.7, 2.3, 0.5), &mut r.rng, basalt())?;
    for (j, y) in [3.4, 2.7, 2.0, 1.3].into_iter().enumerate() {
        let face = c + v(0., y, 0.5);
        if j == 3 {
            r.runes(face, X, Y, Z, 0.42, 5)?;
            continue;
        }
        // Struck out: a gouge along the whole line, and broken staves.
        for i in -3..=3 {
            let x = i as f32 * 0.42;
            beam(&mut r.m.bronze, face + v(x, -0.17, 0.), face + v(x + r.rng.range([-0.1, 0.1]), 0.17, 0.02), 0.05, dark())?;
        }
        beam(&mut r.m.bronze, face + v(-1.45, r.rng.range([-0.08, 0.08]), 0.03), face + v(1.45, r.rng.range([-0.08, 0.08]), 0.03), 0.1, rgb(52, 48, 52))?;
    }
    heap(&mut r.loose, c + v(0.2, -0.1, 1.5), 1.6, 0.36, 77, basalt())?;
    r.m.lamps.push((c + v(0., 2., 2.4), rune(), 5., 8.));
    r.fire_basket(v(3.6, 0., -1.6), 2., 0.6)
}
