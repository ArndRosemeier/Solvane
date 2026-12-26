//! Gates of rock on the sea's bed and the spires behind them
//! (`areas::continent::arch` lays their valley): limestone in level beds,
//! each bed broken into jointed blocks, with fans, sponges and weed on every
//! face, hanging from the roof too. The picture it follows is
//! `calibration/seabed/concept/views/sea-arch.webp`.

use super::coral::{self, ANTLER, BOULDER, BRAIN, FAN, PINNACLE, SPONGES, STAGHORN, TABLE};
use super::floor::{lattice, CRAWLERS, HEAD, MEADOW, WHIPS};
use super::*;
use crate::land::fracture::{Slab, Span, Wash};
use crate::land::strand::{self, SHELLS, SHINGLE};
use engine::solids::Solid;
use solvane_areas::noise::{fbm2, unit};
use std::sync::OnceLock;

/// The rock's forms: the gate, and spires of two kinds.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Form {
    Gate,
    Spire,
    Twin,
}
const FORMS: [(Form, &str); 3] = [(Form::Gate, "sea_gate"), (Form::Spire, "sea_spire"), (Form::Twin, "sea_spire_twin")];

/// How high a spire is drawn, m; one in the world is scaled from it.
const SPIRE: f32 = 9.;
/// The rock goes this deep into the ground.
const FOOT: f32 = -2.6;
/// Half the width of the gate's opening on the ground, and its height, m.
const OPEN: [f32; 2] = [6.4, 9.];

/// How the beds are cut in a level of detail: how much larger than up close
/// the blocks are, and up to how far it is drawn, m.
#[derive(Clone, Copy)]
struct Cut {
    coarse: f32,
    until: f32,
}
/// The coarse blocks that stop a swimmer.
const COARSE: f32 = 1.9;

fn own_cut(form: Form) -> f32 {
    if form == Form::Gate { 1. } else { 0.56 }
}

fn cuts(form: Form) -> [Cut; 3] {
    // (A spire is slim: it needs smaller blocks to come to a point.)
    let (own, near) = (own_cut(form), if form == Form::Gate { 24. } else { 30. });
    [
        Cut { coarse: own, until: near },
        Cut { coarse: 1.35 * own, until: 60. },
        Cut { coarse: COARSE * own, until: 220. },
    ]
}

/// Uneven ground for the forms: about -1 to 1, in all three directions.
fn rough(salt: u64, p: Vec3, wide: f32) -> f32 {
    let q = p / wide;
    1.7 * fbm2(0xA2C4 ^ salt, q.x + 0.83 * q.y, q.z - 0.71 * q.y, 2)
}

/// Is there rock at a point of a form? x lies across the way, y above the
/// sand, z along the way.
fn rock_at(form: Form, p: Vec3) -> bool {
    match form {
        Form::Gate => gate_at(p),
        Form::Spire => pillar_at(p, 0., 2.5, SPIRE) || pillar_at(p - Vec3::new(2., 0., 0.9), 7., 1.5, 4.6)
            || pillar_at(p - Vec3::new(-1.6, 0., -1.5), 13., 1.2, 6.1),
        Form::Twin => {
            pillar_at(p + Vec3::new(1.2, 0., 0.3), 21., 2.1, SPIRE)
                || pillar_at(p - Vec3::new(1.9, 0., -0.5), 33., 1.7, 6.3)
                || pillar_at(p - Vec3::new(-0.4, 0., 2.), 47., 1.9, 2.8)
        }
    }
}

/// A pillar that swells and narrows with its beds and leans a little.
fn pillar_at(p: Vec3, salt: f32, wide: f32, high: f32) -> bool {
    let t = p.y / high;
    if t > 1. {
        return false;
    }
    let bend = 0.7 * Vec2::new((t * 2.6 + salt).sin(), (t * 2.1 + 2. * salt).cos());
    let own = Vec2::new(p.x, p.z) - bend * t.max(0.);
    let q = Vec3::new(p.x + 9. * salt, p.y * 1.6, p.z);
    let foot = 0.5 * (1. - p.y / 1.7).max(0.).min(1.);
    own.length() < wide * (1. - 0.74 * t.max(0.).powf(1.2) + foot + 0.36 * rough(1, q, 3.))
}

fn gate_at(p: Vec3) -> bool {
    let n = rough(2, p, 5.5);
    let fine = rough(3, p, 2.3);
    // The crest: highest over the gate, falling in shoulders to both sides.
    let crest = match p.x {
        x if x < -7. => 10.2 - 0.62 * (-7. - x),
        x if x < 6. => 10.6,
        x => 10.6 - 0.44 * (x - 6.) - 2.6 * f32::from(x > 11.),
    };
    let thick = 6.4 - 0.13 * p.y.max(0.) + 1.8 * (1. - p.y / 2.).clamp(0., 1.) - 0.012 * p.x * p.x;
    if p.y > crest + 0.8 * n || p.z.abs() > thick + 1.5 * n + 0.6 * fine {
        return false;
    }
    // The opening: wide and a little crooked, its jambs swelling into it.
    let [half, high] = OPEN;
    let side = (p.x - 0.5 - 0.1 * p.z) / (half + 0.9 * n + 0.45 * fine);
    let up = p.y.max(0.) / (high + 0.7 * n + 0.4 * fine);
    if side * side + up.powf(2.) < 1. {
        return false;
    }
    // A hole in the roof, by which the light falls in.
    let hole = Vec2::new((p.x - 3.8) / 3.7, (p.z - 1.6) / 3.2).length();
    p.y < 5. || hole + 0.22 * fine > 1.
}

/// One block of a bed.
#[derive(Clone, Copy, Debug)]
struct Block {
    middle: Vec3,
    half: Vec3,
    yaw_deg: f32,
    /// Which of its faces are open, by [`FACES`].
    open: [bool; 6],
    key: u64,
}
/// The faces of a block: to both sides, before, behind, over and under it.
const FACES: [Vec3; 6] = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z, Vec3::Y, Vec3::NEG_Y];

impl Block {
    fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.yaw_deg.to_radians())
    }
}

/// The blocks of a form that one sees anything of. Thick beds and thin ones
/// lie on each other; each is broken along two joints of its own.
fn blocks(form: Form, coarse: f32) -> Vec<Block> {
    let reach = if form == Form::Gate { Vec2::new(26., 12.) } else { Vec2::splat(6.) };
    let top = if form == Form::Gate { 12.5 } else { SPIRE + 0.5 };
    let mut rng = Rng::new(0xBED5 + form as u64);
    let mut out = vec![];
    let mut low = FOOT;
    while low < top {
        let thick = coarse * if rng.chance(0.3) { rng.range([0.42, 0.6]) } else { rng.range([0.85, 1.45]) };
        let yaw = 17. + rng.range([-13., 13.]);
        let cell = coarse * Vec2::new(rng.range([1.7, 2.5]), rng.range([1.35, 1.8]));
        let shift = Vec2::new(rng.f32(), rng.f32());
        let bed = rng.next_u64();
        let turn = Quat::from_rotation_y(yaw.to_radians());
        let far = (reach.length() / cell.min_element()).ceil() as i64;
        for i in -far..=far {
            for j in -far..=far {
                let key = hash3(bed, i, j);
                let own = (Vec2::new(i as f32 + 0.45 * unit(hash3(bed, 7, j)), j as f32) + shift) * cell;
                let middle = turn * Vec3::new(own.x, 0., own.y) + Vec3::Y * (low + thick * 0.5);
                if middle.x.abs() > reach.x || middle.z.abs() > reach.y || !rock_at(form, middle) {
                    continue;
                }
                let half = Vec3::new(cell.x, thick, cell.y) * 0.5;
                let open = FACES.map(|f| !rock_at(form, middle + turn * (f * half * 2.05)));
                // (Its corners too: past them one could look in.)
                let corner = |x: f32, z: f32| !rock_at(form, middle + turn * (Vec3::new(x, 0., z) * half * 2.));
                if !open.contains(&true) && ![(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)].iter().any(|c| corner(c.0, c.1)) {
                    continue;
                }
                // Here and there one has slid out, or has worn back.
                let slid = [-0.24, 0., 0., 0.05, 0.1, 0.34][(key % 6) as usize] * coarse;
                let away: Vec3 = FACES.iter().zip(open).take(4).filter(|f| f.1).map(|f| *f.0).sum();
                let middle = middle + turn * (away.normalize_or_zero() * slid);
                out.push(Block { middle, half: half * Vec3::new(1.05, 1.02, 1.05), yaw_deg: yaw, open, key });
            }
        }
        low += thick;
    }
    out
}

/// Pale on top, where sand and light lie; dim under a roof and in the gate.
fn dye(form: Form, b: &Block, rng: &mut Rng) -> Color {
    let crusts = [(255, 246, 236), (232, 206, 226), (222, 226, 206), (240, 214, 196)];
    let (r, g, b_) = crusts[(rng.next_u64() % 4) as usize];
    let lit = rgb(r, g, b_).lerp(rgb(150, 158, 172), 0.55 * rng.f32());
    let inside = form == Form::Gate && b.middle.x.abs() < OPEN[0] + 2. && b.middle.z.abs() < 6.;
    let dim = if b.open[5] && !b.open[4] { 0.3 } else if inside { 0.08 } else { 0. };
    lit.lerp(rgb(84, 92, 116), dim)
}

/// A block with two broken corners and worn edges, no face quite plumb.
fn chipped(form: Form, b: &Block) -> Slab {
    let mut rng = Rng::new(b.key ^ 0xC41B);
    let wash = Wash::Plain(dye(form, b, &mut rng));
    let turn = b.turn() * Quat::from_rotation_y(rng.range([-0.09, 0.09])) * Quat::from_rotation_x(rng.range([-0.05, 0.05]));
    let (a, c) = (rng.range([0.15, 0.62]), rng.range([0.15, 0.62]));
    let flip = if rng.chance(0.5) { -1. } else { 1. };
    let foot = [(1., -a), (1. - a, -1.), (-1., -1.), (-1., c), (c - 1., 1.), (1., 1.)];
    let mut rings = [[Vec3::ZERO; 6]; 3];
    let belly = rng.range([0.2, 0.7]);
    for (i, (x, z)) in foot.into_iter().enumerate() {
        let at = |out: f32, up: f32| b.middle + turn * (Vec3::new(x * flip * out, up, z * out) * b.half);
        rings[0][i] = at(rng.range([0.86, 0.98]), -1.);
        rings[1][i] = at(rng.range([0.98, 1.07]), belly);
        rings[2][i] = at(rng.range([0.76, 0.96]), rng.range([0.86, 1.04]));
    }
    Slab { rings, wash, grain: Vec3::new(0.08, 1., 0.05).normalize(), metres: Span::new(rng.f32()) }
}

fn mesh(form: Form, cut: Cut) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for b in blocks(form, cut.coarse) {
        chipped(form, &b).draw(&mut m)?;
    }
    skin::rock(&mut m)?;
    m.set_surface_material(SurfaceMaterial::STONE.with_seed(317.));
    m.set_growth(Growth { moss: 0.3, lichen: 0.4, stains: 0.5 })?;
    Ok(m)
}

pub(super) fn prepare(out: &mut ModelSets) -> EngineResult<()> {
    for (form, name) in FORMS {
        let levels = cuts(form).map(|cut| Ok(LodLevel::new(mesh(form, cut)?, cut.until)));
        let levels = levels.into_iter().collect::<EngineResult<Vec<_>>>()?;
        out.push((name.into(), true, vec![(levels, Footing::None)]));
    }
    Ok(())
}

/// What grows on the tops of the blocks, on their sides and under them, how
/// large, and how often beside the others.
const ON_TOP: [(&str, f32, f32); 10] = [
    (STAGHORN, 0.9, 0.8),
    (ANTLER, 0.9, 0.8),
    (HEAD, 1.2, 1.2),
    (FAN, 1.2, 1.),
    (SPONGES, 0.8, 1.2),
    (KELP, 0.4, 0.3),
    (GRASS, 1.4, 2.4),
    (BRAIN, 0.8, 0.5),
    (TABLE, 0.6, 0.6),
    (WHIPS, 1.6, 0.8),
];
const ON_SIDE: [(&str, f32, f32); 9] = [
    (FAN, 2.1, 3.6),
    (SPONGES, 1.1, 2.4),
    (WHIPS, 2., 1.3),
    (PLATES, 0.9, 0.8),
    (HEAD, 1.2, 1.4),
    (ANTLER, 0.9, 0.5),
    (GRASS, 1.5, 1.6),
    (KELP, 0.36, 0.2),
    (CRAWLERS, 1.2, 0.4),
];
const UNDER: [(&str, f32, f32); 5] = [(WHIPS, 1.9, 2.), (GRASS, 2.3, 4.), (FAN, 1.4, 1.8), (KELP, 0.45, 0.5), (HEAD, 1.2, 0.6)];

fn pick(from: &[(&'static str, f32, f32)], rng: &mut Rng) -> (&'static str, f32) {
    let mut left = rng.f32() * from.iter().map(|k| k.2).sum::<f32>();
    for (kind, size, often) in from {
        left -= often;
        if left <= 0. {
            return (kind, *size);
        }
    }
    (from[0].0, from[0].1)
}

/// The crimson and gold of the fans and the violet of the sponges, which
/// carry the picture.
fn colour(kind: &str, rng: &mut Rng) -> Color {
    match kind {
        SPONGES if rng.chance(0.7) => rgb(196, 140, 255),
        WHIPS => rgb(206, 120, 226).lerp(rgb(236, 110, 96), rng.f32()),
        KELP | GRASS => rgb(214, 226, 150).lerp(rgb(170, 200, 160), rng.f32()),
        _ => coral::tint(kind, rng),
    }
}

/// One plant or coral on a form, in the form's own metres.
struct Grown {
    kind: &'static str,
    key: u64,
    at: Place,
}

fn grown(form: Form) -> Vec<Grown> {
    let mut out = vec![];
    for b in blocks(form, own_cut(form)).iter().filter(|b| b.middle.y > -0.2) {
        let mut rng = Rng::new(b.key ^ 0x6707);
        let turn = b.turn();
        for (n, face) in FACES.into_iter().enumerate().filter(|(n, _)| b.open[*n]) {
            let out_of = turn * face;
            let gate = form == Form::Gate && b.middle.z.abs() < 9. && b.middle.x.abs() < OPEN[0] + 3.5;
            let (from, often): (&[_], f32) = match n {
                4 => (&ON_TOP, 0.55),
                5 => (&UNDER, 0.75),
                _ if form != Form::Gate => (&ON_SIDE, 0.26),
                _ => (&ON_SIDE, if gate { 0.7 } else { 0.32 }),
            };
            // Low in the gate one swims past: nothing reaches far into it.
            let low = gate && n < 4 && b.middle.y < 3.2;
            for _ in 0..if gate { 2 } else { 1 } {
                if !rng.chance(often) {
                    continue;
                }
                let (kind, size) = pick(from, &mut rng);
                let size = size * rng.range([0.6, 1.3]) * if low { 0.75 } else { 1. };
                let spot = face * 0.9 + (Vec3::ONE - face.abs()) * Vec3::new(rng.range([-0.8, 0.8]), rng.range([-0.7, 0.7]), rng.range([-0.8, 0.8]));
                let at = b.middle + turn * (spot * b.half);
                let yaw = if n < 4 { flat::yaw_of(out_of) + rng.range([-28., 28.]) } else { rng.range([-180., 180.]) };
                let pitch = match n {
                    4 => rng.range([-9., 9.]),
                    5 => 180. + rng.range([-14., 14.]),
                    // Weed droops from the face, tubes grow up to the light.
                    _ if kind == KELP || kind == GRASS => rng.range([95., 140.]),
                    _ if kind == SPONGES => rng.range([24., 46.]),
                    _ => rng.range([38., 72.]),
                };
                let tint = colour(kind, &mut rng);
                let key = if kind == FAN && rng.chance(0.55) { 0 } else { rng.next_u64() };
                let at = Place::new(at.x, at.y, at.z).with_yaw_deg(yaw).with_pitch_deg(pitch).with_scale(size).with_tint(tint);
                out.push(Grown { kind, key, at });
            }
        }
    }
    out
}

/// The same, worked out once.
fn on_form(form: Form) -> &'static [Grown] {
    static ALL: [OnceLock<Vec<Grown>>; 3] = [const { OnceLock::new() }; 3];
    ALL[form as usize].get_or_init(|| grown(form))
}

/// The blocks a swimmer bumps against.
fn stops(form: Form) -> &'static [Block] {
    static ALL: [OnceLock<Vec<Block>>; 3] = [const { OnceLock::new() }; 3];
    ALL[form as usize].get_or_init(|| blocks(form, COARSE * own_cut(form)))
}

/// Where the forms of a valley stand: each with its foot on the sand.
fn stands(c: &Continent) -> impl Iterator<Item = (Form, Place)> + '_ {
    let sea = c.map.frame.sea_level_m;
    c.map.arches().iter().flat_map(move |a| {
        let [x, z] = a.at;
        let gate = (Form::Gate, Place::new(x, sea - a.deep_m, z).with_yaw_deg(a.yaw_deg));
        let spires = a.spires.iter().enumerate().map(move |(n, s)| {
            let [x, z] = a.frame().to_world(s.at);
            let form = if n % 2 == 0 { Form::Spire } else { Form::Twin };
            // (Not lower than where a plain bed would lie.)
            let foot = c.height(x, z).min(sea - a.deep_m + 0.8);
            (form, Place::new(x, foot, z).with_yaw_deg(a.yaw_deg + 77. * n as f32).with_scale(s.height_m / SPIRE))
        });
        std::iter::once(gate).chain(spires)
    })
}

/// A place of a form's own metres out in the world.
fn set_out(form: &Place, own: &Place) -> Place {
    let turn = Quat::from_rotation_y(form.yaw_degrees.to_radians());
    Place {
        position: form.position + turn * own.position * form.scale,
        yaw_degrees: own.yaw_degrees + form.yaw_degrees,
        // Smaller rock does not carry smaller corals.
        scale: own.scale * form.scale.max(0.85),
        ..*own
    }
}

/// Is a spot the valley's own, so that the open floor's dressing keeps off?
pub(super) fn holds(c: &Continent, x: f32, z: f32) -> bool {
    c.vale(x, z).is_some_and(|v| v.share > 0.3)
}

/// Does a valley come within `reach` of a spot?
pub(super) fn within(c: &Continent, x: f32, z: f32, reach: f32) -> bool {
    (0..8).any(|i| {
        let to = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * reach;
        c.vale(x + to.x, z + to.y).is_some()
    })
}

/// The lattices of the big things beside the way and of the small ones, m.
const BIG: f32 = 3.4;
const SMALL: f32 = 1.1;
const SALT: u64 = 0xA2_C4_01;

/// Boulders, tables and broken blocks on the rock beside the way.
fn big(c: &Continent, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
    let v = c.vale(p.x, p.y).filter(|v| v.share > 0.3 && v.path < 0.05)?;
    let near = 1. - solvane_base::ease::smoothstep(8., 20., v.off);
    if rng.f32() > 0.35 + 0.4 * near || v.ahead.abs() < 8. {
        return None;
    }
    let yaw = rng.range([-180., 180.]);
    let y = c.drawn_height(p.x, p.y);
    if rng.chance(0.45) {
        let half = Vec3::new(rng.range([0.7, 1.6]), rng.range([0.35, 0.7]), rng.range([0.6, 1.2]));
        let block = Place { position: Vec3::new(p.x, y + 0.3 * half.y, p.y), yaw_degrees: yaw, pitch_degrees: rng.range([-9., 9.]), ..Place::default() };
        return Some((LEDGE, Place { stretch: half / rock::LEDGE_SIZE, ..block }));
    }
    let (kind, size, sunk) = match rng.f32() {
        r if r < 0.45 => (BOULDER, [0.6, 1.4], 0.35),
        r if r < 0.75 => (PINNACLE, [0.45, 1.], 0.3),
        _ => (TABLE, [0.8, 1.7], 0.06),
    };
    let size = rng.range(size);
    Some((kind, Place::new(p.x, y - sunk * size, p.y).with_yaw_deg(yaw).with_scale(size)))
}

/// Shells and pebbles on the way, sea grass along its edges, corals on the
/// rock beside it.
fn small(c: &Continent, p: Vec2, rng: &mut Rng) -> Option<(&'static str, Place)> {
    let v = c.vale(p.x, p.y).filter(|v| v.share > 0.2)?;
    let verge = solvane_base::ease::smoothstep(0.02, 0.35, 1. - v.path);
    let grove = fbm2(c.map.seed ^ SALT, p.x / 6., p.y / 6., 2);
    let (kind, size, sunk) = if v.path > 0.55 {
        match rng.f32() {
            r if r < 0.035 => (SHELLS, [0.8, 1.5], 0.),
            r if r < 0.05 => (CRAWLERS, [0.8, 1.3], 0.),
            r if r < 0.05 + 0.2 * verge => (SHINGLE, [0.7, 1.5], 0.),
            r if r < 0.05 + 0.32 * verge => (TALUS, [0.3, 0.7], 0.03),
            r if r < 0.05 + 0.6 * verge => (GRASS, [0.9, 1.7], 0.03),
            r if r < 0.05 + 0.85 * verge => (MEADOW, [0.5, 0.9], 0.03),
            _ => return None,
        }
    } else {
        match rng.f32() + 0.5 * grove {
            r if r < 0.12 => (MEADOW, [0.7, 1.1], 0.03),
            r if r < 0.27 => (GRASS, [0.9, 1.6], 0.03),
            r if r < 0.36 => (STAGHORN, [0.5, 1.1], 0.05),
            r if r < 0.44 => (ANTLER, [0.5, 1.2], 0.05),
            r if r < 0.51 => (FAN, [0.6, 1.3], 0.05),
            r if r < 0.57 => (SPONGES, [0.5, 1.], 0.05),
            r if r < 0.65 => (HEAD, [0.7, 1.5], 0.05),
            r if r < 0.7 => (TALUS, [0.4, 0.9], 0.03),
            r if r < 0.74 => (KELP, [0.25, 0.5], 0.05),
            _ => return None,
        }
    };
    let turn = if [KELP, GRASS, MEADOW].contains(&kind) { 40. } else { 180. };
    Some((kind, strand::rest(c, p, rng.range([-turn, turn]), rng.range(size), sunk)))
}

/// Plant the valley between `min` and `max`, on the world's own lattice.
fn grow(c: &Continent, min: Vec2, max: Vec2, put: &mut dyn FnMut(&'static str, u64, Place)) {
    if c.map.arches().is_empty() {
        return;
    }
    for (side, salt) in [(BIG, 1u64), (SMALL, 2)] {
        let (a, b) = lattice(min, max, side);
        for i in a.x - 1..=b.x {
            for j in a.y - 1..=b.y {
                let mut rng = Rng::new(hash3(c.map.seed ^ SALT ^ (salt << 40), i, j));
                let p = Vec2::new(i as f32 + rng.range([0.08, 0.92]), j as f32 + rng.range([0.08, 0.92])) * side;
                if p.x < min.x || p.x >= max.x || p.y < min.y || p.y >= max.y {
                    continue;
                }
                let some = if side == BIG { big(c, p, &mut rng) } else { small(c, p, &mut rng) };
                if let Some((kind, place)) = some {
                    let tint = colour(kind, &mut rng);
                    put(kind, rng.next_u64(), place.with_tint(tint));
                }
            }
        }
    }
}

pub(super) fn stream(land: &Land, c: &Continent, tile: &mut Tile) {
    let (min, max) = (tile.min(), tile.max());
    grow(c, min, max, &mut |kind, key, at| {
        let Some(model) = land.models.by_kind(kind, key) else { return };
        tile.place(model, at);
        if let Some(solid) = coral::solid(kind, &at) {
            tile.add_solid(solid);
        }
        if kind == LEDGE {
            tile.add_solid(rock::ledge_solid(&at));
        }
    });
    for (form, at) in stands(c) {
        // (Nothing of a form lies farther from its middle than this.)
        let near = Vec2::new(at.position.x, at.position.z);
        if (near.clamp(min, max) - near).length() > 30. {
            continue;
        }
        if tile.contains(near.x, near.y) {
            let name = FORMS[form as usize].1;
            if let Some(model) = land.models.by_kind(name, 0) {
                tile.place(model, at);
            }
        }
        for g in on_form(form) {
            let place = set_out(&at, &g.at);
            if tile.contains(place.position.x, place.position.z) {
                if let Some(model) = land.models.by_kind(g.kind, g.key) {
                    tile.place(model, place);
                }
            }
        }
        for b in stops(form) {
            let own = set_out(&at, &Place { position: b.middle, yaw_degrees: b.yaw_deg, ..Place::default() });
            if tile.contains(own.position.x, own.position.z) {
                tile.add_solid(Solid::cuboid(own.position, b.half * at.scale * 0.94, own.yaw_degrees));
            }
        }
    }
}

/// Where the yellow shoal pours through the gate: the middle of its long
/// round and the way it runs, for the corner of the lattice the shoals live
/// on that is nearest to the gate.
pub(crate) fn stream_through(c: &Continent, i: i64, j: i64) -> Option<(u64, Vec3, f32)> {
    c.map.arches().iter().enumerate().find_map(|(n, a)| {
        if nearby(Vec3::new(a.at[0], 0., a.at[1])) != [i, j] {
            return None;
        }
        let [x, z] = a.frame().to_world([0.4, 15.]);
        let y = c.map.frame.sea_level_m - a.deep_m + 4.9;
        Some((c.map.seed ^ SALT ^ n as u64, Vec3::new(x, y, z), a.yaw_deg))
    })
}

/// From where the light of the sand outside comes back into the gate whose
/// shoal has this `seed`.
pub(crate) fn lit_from(c: &Continent, seed: u64) -> Vec<Vec3> {
    let gate = c.map.arches().get((seed ^ c.map.seed ^ SALT) as usize);
    gate.map_or(vec![], |a| {
        [(-3.6, 3.2, -4.), (4.2, 3.6, -2.4), (-1.5, 4.8, 3.6)]
            .map(|(side, up, ahead)| {
                let [x, z] = a.frame().to_world([side, ahead]);
                Vec3::new(x, c.map.frame.sea_level_m - a.deep_m + up, z)
            })
            .to_vec()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One can swim through the gate, over the sand and under its roof, and
    /// light falls in by the hole; the rock ends under the surface.
    #[test]
    fn the_gate_is_open_and_its_roof_has_a_hole() {
        for z in -9..=9 {
            for x in -3..=4 {
                for y in [0.5, 2., 4., 5.5] {
                    let p = Vec3::new(x as f32, y, z as f32);
                    assert!(!gate_at(p), "rock in the way at {p}");
                }
            }
        }
        assert!((0..12).all(|y| !gate_at(Vec3::new(3.6, y as f32, 1.6))), "the hole is shut");
        let roof = (-5..=0).filter(|x| gate_at(Vec3::new(*x as f32, 9.6, 0.))).count();
        assert!(roof >= 5, "roof over {roof} of 6 m");
        for x in [-11., 11.] {
            assert!(gate_at(Vec3::new(x, 3., 0.)), "no jamb at {x}");
        }
    }

    #[test]
    #[ignore = "slow: builds the rock's meshes"]
    fn the_rock_looks_out_stays_light_and_is_grown_over() {
        for (form, name) in FORMS {
            for cut in cuts(form) {
                let mesh = mesh(form, cut).unwrap();
                println!("{name} to {} m: {} faces", cut.until, mesh.face_count());
                assert!(mesh.face_count() < 48_000);
                let wrong = engine::inside_out::find(&mesh.build());
                assert!(wrong.is_empty(), "{name}: {} pieces inside out", wrong.len());
            }
            let all = blocks(form, own_cut(form));
            let top = all.iter().map(|b| b.middle.y + b.half.y).fold(f32::MIN, f32::max);
            let own = on_form(form);
            println!("{name}: {} blocks to {top} m, {} grown, {} stops", all.len(), own.len(), stops(form).len());
            assert!(top < if form == Form::Gate { 12. } else { SPIRE + 1. }, "{name} ends at {top}");
            assert!(own.len() * 3 > all.len(), "{name} is bare: {}", own.len());
            for g in own {
                let on = all.iter().any(|b| ((g.at.position - b.middle).abs() - Vec3::splat(b.half.max_element() * 1.45)).max_element() < 0.);
                assert!(on, "{} hangs in the water at {}", g.kind, g.at.position);
            }
        }
    }

    #[test]
    #[ignore = "slow: builds the continent"]
    fn the_way_through_the_gate_stays_clear_and_the_valley_is_grown() {
        let data = solvane_base::repo::data();
        let c = crate::land::game_continent(data, crate::land::game_area().unwrap(), 8.).unwrap();
        for a in c.map.arches() {
            let reach = a.half_m + a.ahead_m.max(a.back_m);
            let mut all = 0;
            let at = Vec2::from(a.at);
            grow(&c, at - reach, at + reach, &mut |kind, _, place| {
                all += 1;
                let v = c.vale(place.position.x, place.position.z).unwrap();
                let small = [SHELLS, CRAWLERS, SHINGLE, TALUS, GRASS, MEADOW].contains(&kind);
                assert!(small || v.path < 0.56, "{kind} on the way at {}", place.position);
            });
            println!("{}: {all} things in the valley", a.id);
            assert!(all > 1200);
            for (form, place) in stands(&c) {
                let [x, _, z] = place.position.to_array();
                let v = c.vale(x, z).unwrap();
                assert!(form == Form::Gate || v.off > a.path_m + 1.5, "{form:?} in the way at {x}, {z}: {v:?}");
                let top = place.position.y + place.scale * if form == Form::Gate { 11.8 } else { SPIRE };
                let sea = c.water_level(x, z).unwrap();
                assert!(top < sea - 1., "{form:?} ends at {top} under a sea at {sea}");
            }
        }
    }
}
