//! The gallery of the five shutters: windows of violet crystal between
//! winged buttresses, under a roof of cut scales.
use super::*;

/// Its middle, half its length, and how far out its walls stand.
const MID: Vec3 = Vec3::new(175., BASE, 374.);
const LONG: f32 = 16.;
const WALL: f32 = 3.25;
const HIGH: f32 = 6.1;
/// Where the roof springs, and its ridge.
const EAVES: f32 = 6.75;
const RIDGE: f32 = 11.4;

pub(super) fn build(w: &mut Carving) -> EngineResult<()> {
    // The way through, on to the landing of the first well.
    w.solid.add_box(Vec3::new(178.5, BASE - 0.38, 374.), Vec3::new(39., 0.76, 6.), ivory())?;
    terrace(w, Vec3::new(178.5, BASE, 374.), &oblong(19.5, 3.), 0.76)?;
    let gates: Vec<f32> = crate::sylvaris::locks().iter().map(|l| l.gate[0]).collect();
    let mut pane = Mesh::new();
    for s in [-1., 1.] {
        side(w, &mut pane, s, &gates)?;
    }
    w.stained.push(pane);
    roof(w, &gates)?;
    for end in [-1., 1.] {
        gable(w, end)?;
    }
    under(w, &gates)
}

fn side(w: &mut Carving, pane: &mut Mesh, s: f32, gates: &[f32]) -> EngineResult<()> {
    // Continuous side cheeks prevent walking around locked leaves.
    let wall = MID + Vec3::Z * s * WALL;
    w.solid.add_box(wall + Y * (HIGH * 0.5 - 0.05), Vec3::new(2. * LONG, HIGH, 0.5), ivory())?;
    let out = Vec3::Z * s;
    let mut from = MID.x - LONG;
    for to in gates.iter().copied().chain([MID.x + LONG]) {
        let wide = to - from;
        let bay = Bay {
            foot: Vec3::new((from + to) * 0.5, BASE, wall.z),
            along: Vec3::X,
            out,
            size: Vec3::new(wide, HIGH, 0.5),
            half: if wide > 5. { 1.6 } else { 0.95 },
            sill: 0.95,
            spring: 3.2,
            peak: if wide > 5. { 5.55 } else { 5.1 },
        };
        bay.wall(&mut w.marble)?;
        bay.surround(w, 1.)?;
        bay.surround(w, -1.)?;
        bay.glaze(w, pane, [rgba(176, 104, 255, 150), rgba(120, 150, 255, 128)])?;
        from = to;
    }
    for &x in gates {
        let foot = Vec3::new(x, BASE, MID.z + s * 3.35);
        w.solid.add_box(foot + Y * 3.1, Vec3::new(1.2, 8., 0.77), ivory())?;
        buttress(w, foot, out)?;
    }
    let v = Vec2::new;
    let (a, b) = (wall - Vec3::X * LONG, wall + Vec3::X * LONG);
    // The plinth on the floor's edge, and the cornice the roof stands on.
    course(&mut w.marble, a, b, out, &[v(0.25, 0.62), v(0.33, 0.56), v(0.33, 0.4), v(0.42, 0.24), v(0.42, -0.3), v(0.3, -0.42), v(0.34, -0.55), v(-0.1, -1.), v(-0.9, -1.)])?;
    course(&mut w.marble, a, b, out, &[v(-0.3, 6.95), v(0.3, 6.95), v(0.62, 6.86), v(0.62, 6.66), v(0.42, 6.5), v(0.46, 6.36), v(0.25, 6.05)])?;
    course(&mut w.marble, a, b, -out, &[v(0.3, 6.95), v(0.34, 6.3), v(0.25, 6.05)])?;
    for (h, d) in [(0.44, 0.4), (6.55, 0.52)] {
        rib(&mut w.gilt, &[(a + Y * h + out * d, 0.055), (b + Y * h + out * d, 0.055)], gold())?;
    }
    // A band of light behind the cornice, washing the wall.
    let glow = |p: Vec3| p + Y * 6.02 - out * 0.32;
    rib(&mut w.light, &[(glow(a), 0.03), (glow(b), 0.03)], violet())
}

/// A pier whose stone opens into feathers towards the sky.
fn buttress(w: &mut Carving, foot: Vec3, out: Vec3) -> EngineResult<()> {
    let at = |h: f32, d: f32| foot + Y * h + out * d;
    let v = Vec2::new;
    let pier = [
        (at(-3.4, -0.5), v(0.05, 0.05)), (at(-1.9, -0.05), v(0.34, 0.3)), (at(-0.7, 0.25), v(0.62, 0.42)),
        (at(0.5, 0.28), v(0.66, 0.44)), (at(0.9, 0.22), v(0.5, 0.36)), (at(4.6, 0.12), v(0.42, 0.32)),
        (at(5.6, 0.18), v(0.56, 0.42)), (at(6.6, 0.3), v(0.6, 0.46)), (at(7.6, 0.4), v(0.3, 0.3)),
    ];
    bar(&mut w.marble, &pier, 8, out, ivory())?;
    // Behind the wall a slim half column carries the shutter's edge.
    rib(&mut w.marble, &[(at(-0.02, -0.62), 0.2), (at(0.5, -0.62), 0.13), (at(5.4, -0.62), 0.13), (at(6.05, -0.6), 0.24)], ivory())?;
    for h in [0.72, 5.1] {
        bar(&mut w.gilt, &[(at(h, 0.24), v(0.6, 0.45)), (at(h + 0.14, 0.24), v(0.6, 0.45))], 8, out, gold())?;
    }
    for k in [-3i32, 3, -2, 2, -1, 1, 0] {
        let (side, far) = (k as f32, k.abs() as f32);
        let x = Vec3::X * side;
        let root = at(3.9 + 0.35 * far, 0.34) + x * 0.09;
        let tip = at(10.5 - 0.9 * far - 0.12 * far * far, 1.35 - 0.1 * far) + x * 0.72;
        let path = bend(root, at(7.4 - 0.35 * far, 1.05) + x * 0.36, tip, 7);
        let n = (path.len() - 1) as f32;
        let feather: Vec<_> = path.iter().enumerate().map(|(i, &p)| {
            let t = i as f32 / n;
            let wide = 0.03 + 0.34 * (t.powf(0.8) * std::f32::consts::PI * 0.93 + 0.15).sin();
            // Each lies on the one beside it, like a wing's.
            (p + out * (0.085 * (3. - far)), v(wide, 0.06))
        }).collect();
        bar(&mut w.marble, &feather, 6, out, ivory())?;
        let quill: Vec<_> = feather.iter().map(|(p, s)| (*p + out * (s.y + 0.004), 0.016)).collect();
        rib(&mut w.gilt, &quill, gold())?;
    }
    Ok(())
}

/// Half the roof's section, from the eaves at `s` up to the ridge.
fn slope(x: f32, s: f32) -> Vec<Vec3> {
    let at = |z: f32, h: f32| Vec3::new(x, BASE + h, MID.z + s * z);
    bend(at(WALL + 0.12, EAVES), at(3.05, 9.9), at(0., RIDGE), 6)
}

fn roof(w: &mut Carving, gates: &[f32]) -> EngineResult<()> {
    let (a, b) = (MID.x - LONG, MID.x + LONG);
    // Head room is what it was. Above it the crystal itself is hard.
    w.solid.add_box(MID + Y * 6.4, Vec3::new(33., 0.8, 7.3), ivory())?;
    let ends = [a, b].map(|x| [Vec3::new(x, BASE + EAVES, MID.z - WALL), Vec3::new(x, BASE + EAVES, MID.z + WALL), Vec3::new(x, BASE + RIDGE, MID.z)]);
    let [[p, q, r], [t, u, v]] = ends;
    quad(&mut w.solid, [p, r, v, t], -Vec3::Z, ivory())?;
    quad(&mut w.solid, [q, r, v, u], Vec3::Z, ivory())?;
    let mut pane = Mesh::new();
    let tints = [rgba(142, 170, 255, 150), rgba(188, 140, 255, 140), rgba(120, 206, 246, 130), rgba(214, 196, 255, 120)];
    let bays = (LONG * 2.) as usize;
    for s in [-1., 1.] {
        for i in 0..bays {
            let (l, m) = (slope(a + i as f32, s), slope(a + i as f32 + 1., s));
            for j in 0..l.len() - 1 {
                let face = [l[j], m[j], m[j + 1], l[j + 1]];
                let mid = (face[0] + face[2]) * 0.5;
                let out = (face[1] - face[0]).cross(face[3] - face[0]).normalize() * -s;
                let peak = mid + out * 0.13 * out.y.signum();
                for k in 0..4 {
                    facet(&mut pane, [face[k], face[(k + 1) % 4], peak], tints[(i * 3 + j * 5 + k) % 4])?;
                }
            }
        }
        for x in gates.iter().copied().chain([a, b]) {
            let path = slope(x, s);
            rib(&mut w.marble, &tapered(&path, 0.17, 0.11), ivory())?;
            let over: Vec<_> = path.iter().map(|p| *p + Y * 0.13 + Vec3::Z * s * 0.1).collect();
            rib(&mut w.gilt, &tapered(&over, 0.07, 0.05), gold())?;
        }
        for j in [2, 4] {
            let (l, m) = (slope(a, s)[j], slope(b, s)[j]);
            rib(&mut w.gilt, &[(l, 0.045), (m, 0.045)], gold())?;
        }
    }
    w.panes.push(pane);
    let ridge = |x: f32, h: f32| Vec3::new(x, BASE + RIDGE + h, MID.z);
    rib(&mut w.marble, &[(ridge(a - 0.2, 0.), 0.16), (ridge(b + 0.2, 0.), 0.16)], ivory())?;
    // A crest of gilded leaves along the ridge, taller over each shutter.
    for i in 0..=bays {
        let x = a + i as f32;
        let tall = if gates.iter().any(|g| (g - x).abs() < 0.1) { 1.5 } else { 0.6 };
        let leaf = [(ridge(x, 0.05), 0.05), (ridge(x, tall * 0.35), 0.1), (ridge(x, tall * 0.7), 0.04), (ridge(x, tall), 0.01)];
        rib(&mut w.gilt, &leaf, gold())?;
    }
    Ok(())
}

/// The end of the gallery at `end` (-1 west, 1 east): a pointed arch to walk
/// through and a fan of crystal over it.
fn gable(w: &mut Carving, end: f32) -> EngineResult<()> {
    let x = MID.x + LONG * end;
    let at = |z: f32, h: f32| Vec3::new(x, BASE + h, MID.z + z);
    let mut pane = Mesh::new();
    for s in [-1., 1.] {
        let arch = bend(at(2.95 * s, 3.1), at(2.8 * s, 5.0), at(0., 5.95), 7);
        rib(&mut w.marble, &tapered(&arch, 0.16, 0.13), ivory())?;
        let within: Vec<_> = arch.iter().map(|p| *p + Vec3::X * end * 0.13).collect();
        rib(&mut w.gilt, &tapered(&within, 0.05, 0.05), gold())?;
        rib(&mut w.marble, &[(at(3.25 * s, -0.4), 0.36), (at(3.25 * s, 0.5), 0.34), (at(3.25 * s, 0.8), 0.25), (at(3.25 * s, 5.2), 0.24), (at(3.25 * s, 6.3), 0.42), (at(3.25 * s, 7.), 0.44), (at(3.3 * s, 7.8), 0.2), (at(3.4 * s, 9.6), 0.02)], ivory())?;
        for h in [0.62, 5.4] {
            rib(&mut w.gilt, &[(at(3.25 * s, h), 0.32), (at(3.25 * s, h + 0.13), 0.32)], gold())?;
        }
        let edge: Vec<_> = slope(x, s);
        let hub = at(0., 8.3) + Vec3::X * end * 0.06;
        let mut last = at(0., 6.75);
        for (k, p) in edge.iter().enumerate() {
            let tint = if k % 2 == 0 { rgba(184, 120, 255, 150) } else { rgba(130, 170, 255, 140) };
            facet(&mut pane, [last, *p, hub], tint)?;
            if k % 2 == 0 {
                rib(&mut w.marble, &[(*p, 0.07), (hub, 0.05)], ivory())?;
            }
            last = *p;
        }
    }
    w.stained.push(pane);
    rib(&mut w.marble, &[(at(-3.3, 6.5), 0.26), (at(0., 6.5), 0.2), (at(3.3, 6.5), 0.26)], ivory())?;
    // A stem from the beam holds the rose.
    rib(&mut w.marble, &[(at(0., 6.6), 0.09), (at(0., 8.25), 0.05)], ivory())?;
    let hub = at(0., 8.3) + Vec3::X * end * 0.06;
    let upright = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    hoop(&mut w.gilt, hub, 0.5, 0.06, upright, gold())?;
    for d in [Y, Vec3::Z] {
        rib(&mut w.gilt, &[(hub - d * 0.5, 0.03), (hub, 0.06), (hub + d * 0.5, 0.03)], gold())?;
    }
    rib(&mut w.light, &[(hub - Y * 0.34, 0.01), (hub, 0.17), (hub + Y * 0.34, 0.01)], violet())?;
    // Its spire.
    rib(&mut w.marble, &[(at(0., RIDGE - 0.4), 0.3), (at(0., RIDGE + 0.7), 0.24), (at(0., RIDGE + 1.1), 0.36), (at(0., RIDGE + 1.7), 0.12), (at(0., RIDGE + 4.6), 0.015)], ivory())?;
    hoop(&mut w.gilt, at(0., RIDGE + 1.15), 0.5, 0.06, Quat::IDENTITY, gold())
}

/// Vaulting below the floor, a crystal hanging under every shutter.
fn under(w: &mut Carving, gates: &[f32]) -> EngineResult<()> {
    let mut pane = Mesh::new();
    for &x in gates {
        pendant(w, &mut pane, Vec3::new(x, BASE - 0.86, MID.z), &oblong(3.5, 3.9), 1, 3.6)?;
    }
    w.panes.push(pane);
    Ok(())
}
