//! Below stairs at Duskhollow Keep: the hearth where the cook still has eels
//! on, the bells that called the servants through the walls, the table they
//! have not left, and the baron's own casks.
use super::bellkeeper::cast_bell;
use super::cooper_den::tun;
use super::forms::{dimmed, lathe};
use super::hewn::{axes, block, SAWN};
use super::works::{foot_along, rope, Works};
use super::*;

fn oak() -> Color {
    rgb(118, 82, 56)
}
fn copper() -> Color {
    rgb(206, 118, 72)
}
fn brass() -> Color {
    rgb(214, 170, 92)
}
fn pewter() -> Color {
    rgb(156, 160, 164)
}
/// Cut stone, the darker the longer the fire has been under it.
fn stone(sooty: f32) -> Color {
    dimmed(rgb(188, 180, 168), 1. - 0.62 * sooty)
}

pub(super) fn prepare(mut k: Works) -> EngineResult<Art> {
    hearth(&mut k)?;
    bells(&mut k)?;
    supper(&mut k)?;
    casks(&mut k)?;
    vigil_light(&mut k)?;
    Ok(k.art)
}

/// The floor under a spot, wherever the voxels drew it.
fn ground(room: &super::room::Room, what: &str, p: Vec3) -> EngineResult<Vec3> {
    let found = [0., 0.4, -0.4].into_iter().find_map(|y| room.floor(p.with_y(y)));
    found.ok_or_else(|| bad(format!("{what} has no floor at {p}")))
}

/// The great hearth on the kitchen's south wall: two piers, an oak beam and a
/// hood over the ranges, a cauldron on its hook between them.
fn hearth(k: &mut Works) -> EngineResult<()> {
    let room = k.room("great_kitchen")?;
    let Some(foot) = foot_along(&room, Vec3::new(0., 1.2, 3.), X, 0.) else {
        return Err(bad("the kitchen has no wall for its hearth"));
    };
    let mut m = Casting::default();
    const HALF: f32 = 4.5;
    const LINTEL: f32 = 2.62;
    for s in BOTH {
        for i in 0..4 {
            let half = Vec3::new(0.42 + 0.05 * (i % 2) as f32, 0.33, 0.95 + 0.04 * ((i + 1) % 2) as f32);
            let c = Vec3::new(s * HALF, 0.3 + 0.66 * i as f32, 0.75);
            block(&mut m.stone, c, axes(0.), half, stone(0.12 * i as f32), SAWN, &mut k.rng)?;
        }
        m.stops.push((Vec3::new(s * HALF, 1.3, 0.75), Vec3::new(0.46, 1.32, 0.98)));
    }
    // The beam, blackened, with the house's V cut into its middle and gilded.
    let y = LINTEL + 0.26;
    beam(&mut m.enamel, Vec3::new(-HALF - 0.75, y, 1.5), Vec3::new(HALF + 0.75, y, 1.5), 0.52, dimmed(oak(), 0.6))?;
    for s in BOTH {
        beam(&mut m.bronze, Vec3::new(0., y - 0.2, 1.79), Vec3::new(s * 0.2, y + 0.2, 1.79), 0.055, brass())?;
    }
    // The hood: courses that step back to the wall as they rise.
    for i in 0..6 {
        let t = i as f32 / 5.;
        let (half, deep) = (HALF + 0.35 - 1.7 * t, 1.62 - 1.05 * t);
        let n = 5 - i / 2;
        let wide = half / n as f32;
        for j in 0..n {
            let x = -half + wide * (2 * j + 1) as f32;
            let c = Vec3::new(x, LINTEL + 0.84 + 0.62 * i as f32, deep * 0.5 - 0.35);
            let sooty = 0.55 * (1. - t) * (1. - (x / half).abs()) + 0.07 * ((i + 2 * j) % 3) as f32;
            block(&mut m.stone, c, axes(0.), Vec3::new(wide - 0.012, 0.302, deep * 0.5 + 0.35), stone(sooty), SAWN, &mut k.rng)?;
        }
    }
    copper_rail(k, &mut m, HALF - 0.7, LINTEL - 0.12)?;
    cauldron(&mut m, Vec3::new(0., 0., 0.85), LINTEL + 0.1)?;
    k.lay(m, vec![foot.place(&room)])
}

/// Pans by their size on hooks along a rail under the beam.
fn copper_rail(k: &mut Works, m: &mut Casting, half: f32, y: f32) -> EngineResult<()> {
    let z = 1.98;
    beam(&mut m.bronze, Vec3::new(-half, y, z), Vec3::new(half, y, z), 0.04, iron())?;
    for x in [-half + 0.1, 0., half - 0.1] {
        beam(&mut m.bronze, Vec3::new(x, y, z), Vec3::new(x, y + 0.24, z - 0.3), 0.035, iron())?;
    }
    for i in 0..11 {
        let x = half * (0.92 - 1.84 * i as f32 / 10.);
        if x.abs() < 0.5 {
            continue; // the cook's own way to the cauldron
        }
        let r = 0.27 - 0.016 * i as f32;
        let tint = dimmed(copper(), k.rng.range([0.6, 1.05]));
        let hang = Vec3::new(x, y - 0.02, z);
        let c = hang - Y * (0.34 + r);
        beam(&mut m.bronze, hang, c + Y * r * 0.9, 0.035, dimmed(iron(), 0.9))?;
        let profile = [(-0.1, r * 0.86, 0.), (-0.09, r * 0.9, 0.), (0.05, r, 0.), (0.055, r * 0.94, 0.), (-0.06, r * 0.84, 0.), (-0.065, 0.01, 0.)];
        lathe(&mut m.bronze, c, [Z, X], &profile, 18, |_| tint)?;
        lathe(&mut m.bronze, c - Z * 0.1, [Z, X], &[(0., 0.01, 0.), (0.001, r * 0.86, 0.)], 18, |_| dimmed(tint, 0.8))?;
    }
    Ok(())
}

/// Eels, since Year 0.
fn cauldron(m: &mut Casting, at: Vec3, hook: f32) -> EngineResult<()> {
    let rim = at + Y * 1.28;
    turned(
        &mut m.bronze,
        at + Y * 0.62,
        [(0., 0.12, 0.), (0.05, 0.38, 0.), (0.24, 0.52, 0.), (0.5, 0.5, 0.), (0.64, 0.42, 0.), (0.7, 0.5, 0.), (0.72, 0.47, 0.), (0.62, 0.38, 0.), (0.52, 0.42, 0.), (0.51, 0.01, 0.)],
        20,
        dimmed(iron(), 0.8),
    )?;
    let top = at + Y * hook;
    beam(&mut m.bronze, top + Y * 0.5, top - Y * 0.6, 0.05, iron())?;
    for s in BOTH {
        beam(&mut m.bronze, top - Y * 0.56, rim + X * s * 0.46, 0.035, iron())?;
    }
    for i in 0..7 {
        let a = i as f32 * 2.4;
        let d = Vec3::new(a.sin(), 0., a.cos());
        beam(&mut m.enamel, at + d * 0.5 + Y * 0.08, at - d * 0.12 + Y * 0.2, 0.13, dimmed(oak(), 0.4 + 0.05 * (i % 3) as f32))?;
    }
    m.beds.push((at + Y * 0.2, 0.36));
    m.lamps.push((at + Vec3::new(0., 1.1, 1.3), warm(), 12., 13.));
    m.stops.push((at + Y * 0.7, Vec3::new(0.52, 0.7, 0.52)));
    Ok(())
}

/// One bell for each room above, on springs, with a string into the wall.
fn bells(k: &mut Works) -> EngineResult<()> {
    let room = k.room("servants_hall")?;
    let Some(foot) = foot_along(&room, Vec3::new(0., 2.4, -3.), X, 0.) else {
        return Err(bad("the servants' hall has no wall for its bells"));
    };
    let mut m = Casting::default();
    const N: usize = 9;
    let high = 2.75;
    beam(&mut m.enamel, Vec3::new(-2.9, high, 0.1), Vec3::new(2.9, high, 0.1), 0.3, dimmed(oak(), 0.8))?;
    for i in 0..N {
        let x = 2.6 * (2. * i as f32 / (N - 1) as f32 - 1.);
        let r = 0.13 - 0.006 * i as f32;
        // The spring it dances on, bent forward by the bell's weight.
        let root = Vec3::new(x, high + 0.05, 0.24);
        let bow = [root, root + Vec3::new(0., 0.24, 0.12), root + Vec3::new(0., 0.24, 0.3), root + Vec3::new(0., 0.1, 0.38)];
        for w in bow.windows(2) {
            beam(&mut m.bronze, w[0], w[1], 0.026, brass())?;
        }
        let h = r * 1.7;
        cast_bell(&mut m.bronze, bow[3] - Y * h, r, h, dimmed(brass(), k.rng.range([0.65, 1.05])))?;
        beam(&mut m.bronze, bow[3] - Y * h * 0.5, bow[3] - Y * (h + 0.03), 0.02, iron())?;
        rope(&mut m.cloth, bow[1], Vec3::new(x + 0.1, high + 1.1, -0.15), 0.04, 0.012)?;
        // Its room, on a plate too worn to read.
        beam(&mut m.lens, Vec3::new(x - 0.17, high, 0.27), Vec3::new(x + 0.17, high, 0.27), 0.1, rgb(188, 176, 148))?;
    }
    k.lay(m, vec![foot.place(&room)])
}

/// Plates, cups and candles down the long table of the servants' hall.
/// Nobody has cleared them, and nobody has eaten.
fn supper(k: &mut Works) -> EngineResult<()> {
    let room = k.room("servants_hall")?;
    let mut m = Casting::default();
    // The four trestle tables of the look file, along the room's own +z.
    const TOP: f32 = 0.875;
    const ACROSS: f32 = -3.2;
    for (i, z) in [-2.6f32, -0.2, 2.2, 4.6].into_iter().enumerate() {
        let at = ground(&room, "the servants' table", Vec3::new(ACROSS, 0., z))? + Y * TOP;
        for (j, [dx, dz]) in [[-0.26, -0.45], [0.27, -0.4], [-0.25, 0.42], [0.26, 0.48]].into_iter().enumerate() {
            let p = at + Vec3::new(dx, 0., dz);
            let tint = dimmed(pewter(), k.rng.range([0.6, 1.]));
            turned(&mut m.bronze, p, [(-0.01, 0.08, 0.), (0.004, 0.09, 0.), (0.022, 0.15, 0.), (0.026, 0.145, 0.), (0.012, 0.09, 0.), (0.011, 0.005, 0.)], 14, tint)?;
            if (i + j) % 3 != 1 {
                let q = p + Vec3::new(-dx.signum() * 0.1, 0., 0.24);
                turned(&mut m.bronze, q, [(-0.01, 0.042, 0.), (0.01, 0.036, 0.), (0.03, 0.03, 0.), (0.12, 0.045, 0.), (0.12, 0.036, 0.), (0.04, 0.02, 0.), (0.039, 0.002, 0.)], 10, dimmed(tint, 0.9))?;
            }
        }
        if i % 2 == 1 {
            let p = at + Vec3::new(0.02, 0., 0.05);
            turned(&mut m.bronze, p, [(-0.01, 0.09, 0.), (0.015, 0.085, 0.), (0.03, 0.025, 0.), (0.17, 0.02, 0.), (0.18, 0.05, 0.), (0.19, 0.045, 0.), (0.19, 0.002, 0.)], 12, brass())?;
            turned(&mut m.lens, p + Y * 0.18, [(0., 0.024, 0.), (0.13, 0.02, 0.), (0.132, 0.002, 0.)], 8, rgb(226, 214, 184))?;
            turned(&mut m.light, p + Y * 0.32, [(0., 0.005, 0.), (0.025, 0.016, 0.), (0.085, 0.002, 0.)], 6, warm())?;
            m.lamps.push((p + Y * 0.6, warm(), 9., 9.));
        }
    }
    k.lay(m, vec![room.place()])
}

/// The baron's own red: three great casks down the west aisle of the cellar.
fn casks(k: &mut Works) -> EngineResult<()> {
    let room = k.room("wine_cellar")?;
    let mut m = Casting::default();
    for (z, r) in [(-8.2f32, 1.3), (-3.2, 1.42), (3.2, 1.36)] {
        let Some(wall) = room.wall(Vec3::new(-7., 1.2, z), -X, 4.) else {
            return Err(bad("the wine cellar has no wall behind its casks"));
        };
        let p = ground(&room, "a cask", Vec3::new(wall.x + 1.4, 0., z))?;
        tun(k, &mut m, p, X, [r, 2.3], false)?;
    }
    // Candles burn between them (the wax is in the look file).
    for z in [0.0f32, -5.7] {
        m.lamps.push((Vec3::new(-6.6, 1.3, z), warm(), 9., 10.));
    }
    k.lay(m, vec![room.place()])
}

/// The lady had her candles lit for company; the props of the look file are
/// the wax, this is their light.
fn vigil_light(k: &mut Works) -> EngineResult<()> {
    let room = k.room("ladys_rest")?;
    let mut m = Casting::default();
    for [x, z] in [[2.1f32, -5.1], [-4.6, 2.6], [-2.6, -4.6]] {
        m.lamps.push((Vec3::new(x, 1.15, z), warm(), 7., 8.));
    }
    k.lay(m, vec![room.place()])
}
