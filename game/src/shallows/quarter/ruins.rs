//! What the sea left of the houses along Lower Copper Street: walls broken
//! off at a slanting skyline, their stones lying at their feet, a toppled
//! consul of the Concord, and the goods nobody came back for. Everything is
//! measured from the bell's bed (x across the street, z down it) and stands
//! on the sand as surveyed, for the scenery and for the host alike.
use super::*;
use crate::dungeon::landmarks::hewn::{self, SAWN, SPLIT};
use solvane_base::flat;

/// The height of the sand at (x, z).
pub(crate) type Land<'a> = &'a dyn Fn(f32, f32) -> f32;

/// A course of stone, and how thick a wall is, m.
const COURSE: f32 = 0.34;
const THICK: f32 = 0.46;
/// How deep the lowest course lies under the lowest sand along its wall, m.
const SUNK: f32 = 0.4;

/// A hole in a wall: its middle along the wall, half its width, its sill and
/// its head over the sand, m.
type Hole = [f32; 4];

pub(super) struct Wall {
    pub from: [f32; 2],
    /// Along z, not x.
    pub down: bool,
    pub long: f32,
    /// The skyline from end to end, m over the sand.
    pub crest: &'static [f32],
    pub holes: &'static [Hole],
}

/// Two houses, one on each side, and the stumps of the gate to the north.
const WALLS: [Wall; 9] = [
    // East: the front with its door and a window, the gable, the back corner.
    Wall { from: [4.62, -12.6], down: true, long: 9.3, crest: &[2.6, 2.95, 2.75, 2.5, 2.8, 1.5, 0.7], holes: &[[4., 0.68, 0., 2.1], [6.4, 0.46, 1., 1.9], [1.5, 0.46, 1., 1.95]] },
    Wall { from: [4.85, -12.37], down: false, long: 4.6, crest: &[2.5, 1.7, 1.1, 2.2, 3.1], holes: &[] },
    Wall { from: [9.22, -12.14], down: true, long: 5., crest: &[3.1, 2.7, 1.6, 0.8, 0.4], holes: &[[1.9, 0.44, 1.05, 2.]] },
    Wall { from: [5.6, -6.9], down: false, long: 2.7, crest: &[1.1, 0.8, 0.35], holes: &[] },
    // West: the house whose floor hides the key.
    Wall { from: [-4.62, -10.1], down: true, long: 8.2, crest: &[0.6, 1.2, 2.5, 2.75, 2.3, 2.6, 2.9], holes: &[[3.6, 0.7, 0., 2.05], [6.2, 0.46, 1., 1.9]] },
    Wall { from: [-9.9, -2.13], down: false, long: 5.05, crest: &[0.6, 1.4, 2.4, 2.2, 2.9], holes: &[[3.3, 0.46, 0.95, 1.85]] },
    Wall { from: [-10.13, -9.9], down: true, long: 4.6, crest: &[2.2, 2.5, 1.5, 0.5], holes: &[] },
    // The street's gate, its arch long gone.
    Wall { from: [2.5, -15.6], down: false, long: 1.3, crest: &[2.3, 2.6, 1.9], holes: &[] },
    Wall { from: [-3.8, -15.6], down: false, long: 1.3, crest: &[0.9, 1.3, 1.1], holes: &[] },
];

impl Wall {
    pub(super) fn at(&self, along: f32, across: f32) -> [f32; 2] {
        let [x, z] = self.from;
        if self.down {
            [x + across, z + along]
        } else {
            [x + along, z + across]
        }
    }

    /// The skyline `along` the wall, in whole courses over the sand.
    fn crest(&self, along: f32) -> f32 {
        let t = (along / self.long).clamp(0., 1.) * (self.crest.len() - 1) as f32;
        let i = (t as usize).min(self.crest.len() - 2);
        let h = self.crest[i] + (self.crest[i + 1] - self.crest[i]) * (t - i as f32);
        (h / COURSE).round() * COURSE
    }

    /// The top of the highest course that lies whole about `along`, over the
    /// sand.
    pub(super) fn top(&self, along: f32) -> f32 {
        let crest = [-0.3, 0., 0.3].map(|d| self.crest(along + d)).into_iter().fold(f32::MAX, f32::min);
        let rows = ((crest + SUNK - COURSE * 0.5) / COURSE + 1e-3).floor();
        (rows + 1.) * COURSE - SUNK
    }

    /// The sand under the wall: its lowest point.
    pub(super) fn sand(&self, land: Land, bed: Vec3) -> f32 {
        (0..=6)
            .map(|i| {
                let [x, z] = self.at(self.long * i as f32 / 6., 0.);
                land(bed.x + x, bed.z + z)
            })
            .fold(f32::MAX, f32::min)
    }

    /// What is left of a stone from `a` to `b` at the height `y` beside the
    /// holes: cut to their edges, or nothing.
    fn cut(&self, mut a: f32, mut b: f32, y: f32) -> Option<[f32; 2]> {
        for [at, w, sill, head] in self.holes {
            if y > *sill && y < *head && b > at - w && a < at + w {
                if (a + b) * 0.5 < *at {
                    b = b.min(at - w);
                } else {
                    a = a.max(at + w);
                }
            }
        }
        (b - a > 0.18).then_some([a, b])
    }
}

/// Where the ground lies at `off` from the bell.
pub(super) fn stand(land: Land, bed: Vec3, off: [f32; 2], up: f32) -> Vec3 {
    let (x, z) = (bed.x + off[0], bed.z + off[1]);
    Vec3::new(x, land(x, z) + up, z)
}

pub(super) fn dye(rng: &mut Rng) -> Color {
    let dyes = [rgb(176, 188, 170), rgb(158, 178, 160), rgb(190, 190, 168), rgb(146, 164, 154), rgb(198, 184, 164)];
    dyes[rng.count([0, 4]) as usize].lerp(rgb(96, 118, 104), rng.range([0., 0.35]))
}

/// The stones of a wall as far up as it still stands, round `bed`.
pub(super) fn lay_wall(m: &mut Mesh, land: Land, bed: Vec3, w: &Wall, rng: &mut Rng) -> EngineResult<()> {
    // Walls that run down lie a little higher, so no two faces meet in
    // one plane where a corner's stones overlap.
    let sand = w.sand(land, bed) - bed.y + if w.down { 0.016 } else { 0. };
    let run = if w.down { Z } else { X };
    let axes = [run, Y, run.cross(Y)];
    let rows = ((w.crest.iter().copied().fold(0., f32::max) + SUNK) / COURSE).ceil() as usize + 1;
    for row in 0..rows {
        let y = row as f32 * COURSE - SUNK + COURSE * 0.5;
        // Every other course starts with half a stone.
        let mut at = if row % 2 == 0 { 0. } else { -0.32 };
        while at < w.long - 0.12 {
            let long = rng.range([0.5, 0.86]);
            let stone = w.cut(at.max(0.), (at + long).min(w.long), y);
            at += long;
            let Some([a, b]) = stone else { continue };
            let (mid, half) = ((a + b) * 0.5, (b - a) * 0.5);
            let crest = w.crest(mid);
            if y > crest {
                continue;
            }
            let loose = y + COURSE > crest;
            let deep = THICK * 0.5 + rng.range([-0.022, 0.022]);
            let [x, z] = w.at(mid, rng.range([-0.012, 0.012]));
            let turn = if loose { rng.range([-0.1, 0.1]) } else { 0. };
            let axes = axes.map(|v| Quat::from_rotation_y(turn) * v);
            let h = Vec3::new(half - 0.008, COURSE * 0.5 - rng.range([0.004, 0.012]), deep);
            hewn::block(m, Vec3::new(x, sand + y, z), axes, h, dye(rng), SAWN, rng)?;
        }
    }
    for &[at, half, sill, head] in w.holes {
        // A lintel where the wall still stands over the hole, and a sill.
        if w.crest(at) > head + 0.1 {
            let [x, z] = w.at(at, 0.);
            let h = Vec3::new(half + 0.24, 0.13, THICK * 0.5 + 0.05);
            hewn::block(m, Vec3::new(x, sand + head + 0.06, z), axes, h, dye(rng), SAWN, rng)?;
        }
        if sill > 0. {
            let [x, z] = w.at(at, 0.);
            let h = Vec3::new(half + 0.12, 0.07, THICK * 0.5 + 0.08);
            hewn::block(m, Vec3::new(x, sand + sill - 0.03, z), axes, h, dye(rng), SAWN, rng)?;
        }
    }
    Ok(())
}

/// All the masonry of the ruins, round the bell's bed.
pub(in crate::shallows) fn masonry(land: Land, bed: Vec3) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let mut rng = Rng::new(0xC0_99E2);
    for w in &WALLS {
        lay_wall(&mut m, land, bed, w, &mut rng)?;
        fallen(&mut m, land, bed, w, &mut rng)?;
    }
    drums(&mut m, land, bed, &mut rng)?;
    crate::towns::landmarks::limestone(&mut m)?;
    m.set_growth(Growth { moss: 0.62, lichen: 0.55, stains: 0.9 })?;
    Ok(m)
}

/// The stones that came down lie along the foot, most of them half sunk.
fn fallen(m: &mut Mesh, land: Land, bed: Vec3, w: &Wall, rng: &mut Rng) -> EngineResult<()> {
    for _ in 0..(w.long * 2.3) as usize {
        let along = rng.range([0., w.long]);
        let side = if rng.chance(0.5) { 1. } else { -1. };
        let off = w.at(along, side * rng.range([0.45, 1.35]));
        let door = w.holes.iter().any(|h| h[2] == 0. && (along - h[0]).abs() < h[1] + 0.35);
        if door || !clear_of_the_way(off, 0.45) {
            continue;
        }
        let h = Vec3::new(rng.range([0.14, 0.36]), rng.range([0.1, 0.16]), rng.range([0.12, 0.22]));
        let turn = Quat::from_euler(
            engine::glam::EulerRot::YXZ,
            rng.range([0., TAU]),
            rng.range([-0.4, 0.4]),
            rng.range([-0.4, 0.4]),
        );
        let p = stand(land, bed, off, rng.range([-0.05, 0.08])) - bed;
        hewn::block(m, p, [turn * X, turn * Y, turn * Z], h, dye(rng), SPLIT, rng)?;
    }
    Ok(())
}

/// Drums of columns that rolled away from the street.
fn drums(m: &mut Mesh, land: Land, bed: Vec3, rng: &mut Rng) -> EngineResult<()> {
    for (off, turn, long) in DRUMS {
        let way = radial(turn);
        let r = rng.range([0.27, 0.31]);
        let mid = stand(land, bed, off, r * 0.45) - bed + Y * 0.02;
        let mut drum = Mesh::cylinder(mid, (way + Y * rng.range([-0.09, 0.09])).normalize(), r, long, 14, dye(rng))?;
        drum.set_surface_material(SurfaceMaterial::STONE);
        m.append_translated(&drum, Vec3::ZERO)?;
    }
    Ok(())
}

const DRUMS: [([f32; 2], f32, f32); 6] = [
    ([3.7, -2.5], 0.7, 1.1),
    ([-3.85, -11.6], 1.9, 0.9),
    ([1.9, -13.6], 1.2, 0.8),
    ([-6.6, 1.2], 2.6, 1.2),
    ([-1.6, 5.1], 0.4, 0.9),
    ([4.1, 5.4], 1.5, 1.1),
];

/// The other finds that lie about the bell, measured from it.
fn near_finds() -> impl Iterator<Item = [f32; 2]> {
    let finds = solvane_rules::quests::dives::finds();
    let bell = finds.iter().find(|f| f.kind == "bell").map_or([0.; 2], |f| f.at);
    finds
        .iter()
        .filter(move |f| f.wet && f.kind != "bell" && flat::dist(f.at, bell) < 24.)
        .map(move |f| [f.at[0] - bell[0], f.at[1] - bell[1]])
}

/// The swimmer's way: down the street, round the bell and in at the doors.
/// Also the finds that lie about here, each with room to reach it.
fn clear_of_the_way(off: [f32; 2], radius: f32) -> bool {
    let [x, z] = off;
    let street = x.abs() < 3.15 + radius && z > -11.2 - radius && z < 0.;
    let round_bell = flat::dist(off, [0., 0.]) < 3.3 + radius;
    let find = near_finds().any(|f| flat::dist(f, off) < 1.45 + radius);
    !(street || round_bell || find)
}

/// What stands about: its file, where, how it leans, its size and how far a
/// swimmer sees it. Heights are over the sand.
pub(in crate::shallows) struct Prop {
    pub file: &'static str,
    pub place: Place,
    pub range: f32,
    /// Half sizes and middle of what stops a swimmer, before it is placed.
    pub(super) solid: Option<[Vec3; 2]>,
}

impl Prop {
    /// The box that stops a swimmer, where it stands.
    pub(super) fn stops(&self) -> Option<(Place, Vec3)> {
        let [half, middle] = self.solid?;
        let position = self.place.to_matrix().transform_point3(middle);
        // The host's boxes turn and nod but never roll.
        let place = Place { position, scale: 1., roll_degrees: 0., ..self.place };
        Some((place, half * self.place.scale))
    }
}

pub(in crate::shallows) fn props(land: Land, bed: Vec3) -> Vec<Prop> {
    let put = |file, off: [f32; 2], up: f32, [yaw, pitch, roll]: [f32; 3], scale, range, solid| {
        let p = stand(land, bed, off, up);
        let place = Place::new(p.x, p.y, p.z)
            .with_yaw_deg(yaw)
            .with_pitch_deg(pitch)
            .with_roll_deg(roll)
            .with_scale(scale);
        Prop { file, place, range, solid }
    };
    let jars = Some([Vec3::new(0.85, 0.38, 0.5), Y * 0.38]);
    const JARS: &str = "marches/prop_marches_jars.glb";
    const GEAR: &str = "litter/prop_strewn_gear.glb";
    vec![
        // The consul has tipped back against the gate he once looked out of.
        put("statues/imperial_consul_broken.glb", [3.1, -18.45], -0.12, [3., 41., 0.], 0.72, 95., Some([Vec3::new(0.5, 2.6, 0.45), Y * 2.8])),
        put("camps/prop_caravan_cart.glb", [6.9, -2.2], -0.34, [38., -7., 13.], 1., 60., Some([Vec3::new(0.9, 0.7, 1.7), Y * 0.7])),
        put("camps/prop_supply_crates.glb", [8.1, -11.2], -0.16, [12., 4., -7.], 0.95, 45., Some([Vec3::new(0.75, 0.6, 0.6), Y * 0.6])),
        put("dungeon/prop_boat_jolly.glb", [-8.3, -14.6], -0.2, [64., 5., -24.], 1.1, 75., Some([Vec3::new(0.7, 0.4, 2.2), Y * 0.45])),
        put(JARS, [5.8, -10.7], -0.12, [82., 0., 5.], 0.95, 42., jars),
        put(JARS, [-5.8, -9.3], -0.1, [-20., 3., 0.], 0.9, 42., jars),
        put(JARS, [-4., -13.4], -0.2, [140., -8., 9.], 1., 42., jars),
        put(GEAR, [4., -13.7], 0.02, [30., 12., 0.], 3.6, 30., None),
        put(GEAR, [-3.8, -0.4], 0.02, [80., 70., 0.], 2.8, 30., None),
        put(GEAR, [6.6, -9.], 0.04, [200., -14., 8.], 2.6, 30., None),
    ]
}

/// The boxes of a wall as far up as it still stands.
pub(super) fn wall_boxes(land: Land, bed: Vec3, w: &Wall, out: &mut Vec<(Place, Vec3)>) {
    let sand = w.sand(land, bed);
    // Split at the holes: a run of wall between two of them, and what is
    // under a sill and over a head.
    let mut cuts = vec![0.];
    let mut holes = w.holes.to_vec();
    holes.sort_by(|a, b| a[0].total_cmp(&b[0]));
    for h in &holes {
        cuts.extend([h[0] - h[1], h[0] + h[1]]);
    }
    cuts.push(w.long);
    let mut lay = |a: f32, b: f32, lo: f32, hi: f32| {
        if hi - lo < 0.12 || b - a < 0.05 {
            return;
        }
        let [x, z] = w.at((a + b) * 0.5, 0.);
        let half = Vec3::new((b - a) * 0.5, (hi - lo) * 0.5, THICK * 0.5);
        let half = if w.down { Vec3::new(half.z, half.y, half.x) } else { half };
        out.push((Place::new(bed.x + x, sand + (lo + hi) * 0.5, bed.z + z), half));
    };
    for (k, run) in cuts.windows(2).enumerate() {
        let (a, b) = (run[0], run[1]);
        if k % 2 == 1 {
            let [at, _, sill, head] = holes[k / 2];
            lay(a, b, -SUNK, sill);
            lay(a, b, head, w.crest(at));
            continue;
        }
        // The skyline in steps a metre long.
        let steps = (b - a).ceil().max(1.);
        for i in 0..steps as usize {
            let t = |i: usize| a + (b - a) * i as f32 / steps;
            lay(t(i), t(i + 1), -SUNK, w.crest((t(i) + t(i + 1)) * 0.5));
        }
    }
}

/// The boxes that stop walkers and swimmers.
pub(in crate::shallows) fn solids(land: Land, bed: Vec3) -> Vec<(Place, Vec3)> {
    let mut out = vec![];
    for w in &WALLS {
        wall_boxes(land, bed, w, &mut out);
    }
    out.extend(props(land, bed).iter().filter_map(Prop::stops));
    out
}

/// A kind of growth, by what the land calls its models.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Growing {
    Grass,
    Fan,
    Plates,
    Kelp,
    Head,
    Meadow,
    Shells,
    Rubble,
}

/// What grows on the street, its walls and the ground about them: the kind,
/// a number to vary it, and where, in the world.
pub(crate) fn growth(land: Land, bed: Vec3) -> Vec<(Growing, u64, Place)> {
    use Growing::*;
    let mut rng = Rng::new(0x9A2D);
    let mut out = vec![];
    let mut put = |rng: &mut Rng, kind, at: Vec3, size: [f32; 2]| {
        let turn = if matches!(kind, Meadow | Kelp | Grass) { 28. } else { 180. };
        let place = Place::new(at.x, at.y, at.z).with_yaw_deg(rng.range([-turn, turn])).with_scale(rng.range(size));
        out.push((kind, rng.next_u64(), place));
    };
    for w in &WALLS {
        let sand = w.sand(land, bed);
        // On the skyline, where the light is.
        let mut t = rng.range([0.2, 0.8]);
        while t < w.long - 0.2 {
            let [x, z] = w.at(t, 0.);
            let top = Vec3::new(bed.x + x, sand + w.top(t) - 0.04, bed.z + z);
            // Over a hole there may be a lintel or nothing.
            let open = w.holes.iter().any(|h| (t - h[0]).abs() < h[1] + 0.5);
            if !open && rng.chance(0.7) {
                let kind = [Head, Grass, Grass, Head, Head][rng.count([0, 4]) as usize];
                put(&mut rng, kind, top, [0.5, 0.72]);
            }
            t += rng.range([0.5, 1.3]);
        }
        // Along both feet, thick in the corners.
        let mut t = 0.;
        while t < w.long {
            for side in [-1., 1.] {
                let off = w.at(t + rng.range([-0.3, 0.3]), side * rng.range([0.42, 0.95]));
                if !clear_of_the_way(off, 0.35) {
                    continue;
                }
                let kind = match rng.count([0, 11]) {
                    0..=3 => Grass,
                    4..=5 => Fan,
                    6..=8 => Head,
                    9 => Plates,
                    10 => Rubble,
                    _ if off[0].abs() > 5.2 => Kelp,
                    _ => Grass,
                };
                let size = if kind == Kelp { [0.5, 0.85] } else { [0.7, 1.35] };
                put(&mut rng, kind, stand(land, bed, off, -0.03), size);
            }
            t += rng.range([0.6, 1.1]);
        }
    }
    // Outside each column, and tufts that lifted the paving at its edge.
    for s in [-1., 1.] {
        for j in 0..11 {
            let off = [s * rng.range([3.35, 3.9]), -11.6 + j as f32 * 1.02 + rng.range([-0.3, 0.3])];
            let kind = [Grass, Head, Meadow, Fan, Grass, Shells][rng.count([0, 5]) as usize];
            put(&mut rng, kind, stand(land, bed, off, -0.03), [0.6, 1.1]);
        }
    }
    // The open ground about: forecourt, gardens behind, the square's rim.
    for _ in 0..150 {
        let off = [rng.range([-13., 12.]), rng.range([-20., 8.])];
        let on_wall = WALLS.iter().any(|w| {
            (0..=8).any(|i| {
                flat::dist(w.at(w.long * i as f32 / 8., 0.), off) < 0.75
            })
        });
        if on_wall || !clear_of_the_way(off, 0.5) || flat::dist(off, [0., -16.]) < 2. {
            continue;
        }
        let kind = [Meadow, Meadow, Head, Shells, Rubble, Meadow, Fan, Shells][rng.count([0, 7]) as usize];
        put(&mut rng, kind, stand(land, bed, off, -0.03), [0.75, 1.3]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sand as it falls away to the south.
    fn sand(_: f32, z: f32) -> f32 {
        -6. - 0.05 * z
    }

    #[test]
    fn the_ruins_leave_the_swimmers_way_and_every_find_open() {
        let bed = Vec3::Y * sand(0., 0.);
        let boxes = solids(&sand, bed);
        // How far a body in the way at `at` is from the nearest box.
        let room = |at: Vec3| {
            boxes
                .iter()
                .map(|(place, half)| {
                    let own = place.to_matrix().inverse().transform_point3(at);
                    (own.abs() - *half).max(Vec3::ZERO).length()
                })
                .fold(f32::MAX, f32::min)
        };
        for [x, z] in near_finds() {
            assert!(room(Vec3::new(x, sand(x, z) + 0.9, z)) > 0.9, "the find at {x},{z} is walled in");
        }
        for i in 0..=30 {
            let z = -18. + i as f32 * 0.6;
            assert!(room(Vec3::new(0., sand(0., z) + 1.4, z)) > 1.9, "the street is blocked at {z}");
        }
        for w in &WALLS {
            for [at, half, sill, head] in w.holes {
                let [x, z] = w.at(*at, 0.);
                let mid = Vec3::new(x, w.sand(&sand, bed) + (sill + head) * 0.5, z);
                assert!(room(mid) > half - 0.03, "a hole at {x},{z} is stopped up");
            }
        }
    }

    #[test]
    fn growth_sits_on_the_ruins_and_off_the_street() {
        let bed = Vec3::Y * sand(0., 0.);
        let grown = growth(&sand, bed);
        assert!((160..420).contains(&grown.len()), "{}", grown.len());
        for (kind, _, at) in &grown {
            let p = at.position;
            let up = p.y - sand(p.x, p.z);
            assert!((-0.1..3.6).contains(&up), "{kind:?} hangs {up} m up at {p}");
            assert!(p.x.abs() > 3. || !(-11.2..0.).contains(&p.z), "{kind:?} on the street at {p}");
        }
    }
}
