//! Sheets that fold themselves in Guest Linen: one after another rises out of
//! the basket, spreads itself over the table, lays itself together three
//! times, pats itself flat and hops onto the pile. The fifth one done, the
//! whole pile slides home into its shelf.
use super::*;
use engine::MaterialMaps;
use std::sync::Arc;
use supple::{Puppets, Supple};

/// A sheet (m), and the squares it is made of.
const LONG: f32 = 2.0;
const WIDE: f32 = 1.5;
const COLS: usize = 40;
const ROWS: usize = 24;
/// Half the room between two layers.
const PLY: f32 = 0.0065;
/// How far each fold is turned from shape to shape.
const TURNS: usize = 5;
/// Shapes: heap, ghost, sail, flat, then the three folds.
const FLAT: usize = 3;
const SHAPES: usize = FLAT + 1 + 3 * TURNS;
/// Seconds for one sheet, and how many make a pile.
const SHEET_S: f64 = 24.;
const PILE: usize = 5;
/// The top of the table over the floor.
const TOP: f32 = 0.80;
/// A folded sheet is so thick on the pile.
const THICK: f32 = 0.115;

/// The sheet folded `done` times and `turn` (0 to 1) into the next fold.
fn folded(u: f32, v: f32, done: usize, turn: f32) -> Vec3 {
    let mut p = vec((u - 0.5) * LONG, PLY, (v - 0.5) * WIDE);
    // Creases and small billows go out of it with every fold.
    p.y += (0.012 + 0.012 * (u * 9.).sin() * (v * 7. + 2. * u).sin()) / (1. + 2. * done as f32);
    // Across, along, across: each time the right part comes over the left.
    let mut high = 2. * PLY + 0.02;
    for (fold, hinge) in [0., 0., -LONG * 0.25].into_iter().enumerate().take(done + 1) {
        let by = if fold < done { 1. } else { turn };
        let along = |p: Vec3| if fold == 1 { p.z } else { p.x };
        let far = along(p) - hinge;
        let axis = high * 0.5;
        if far > 0. && by > 0. {
            // The cloth hangs through while it is carried over.
            let a = PI * by;
            let sag = 0.10 * (a.sin()) * (far * 5.).sin().abs() * far;
            let (up, out) = (p.y - axis, far);
            let y = axis + up * a.cos() + out * a.sin() - sag;
            let across = hinge + out * a.cos() - up * a.sin();
            p.y = y;
            if fold == 1 {
                p.z = across;
            } else {
                p.x = across;
            }
        }
        high *= 2.;
    }
    p
}

/// Every shape of the sheet, about the middle of the table's top.
fn shape(k: usize, u: f32, v: f32) -> Vec3 {
    let (x, z) = ((u - 0.5) * LONG, (v - 0.5) * WIDE);
    match k {
        // A heap in the basket.
        0 => {
            let a = u * 19. + v * 4.;
            let r = 0.07 + 0.13 * (0.5 + 0.5 * (v * 11. + u * 5.).sin());
            vec(r * a.cos(), 0.05 + 0.26 * v + 0.05 * (u * 23.).sin(), r * a.sin() * 0.8)
        }
        // A ghost: held up by its middle, the hem hanging in folds.
        1 => {
            let (r, a) = ((x * x + z * z).sqrt(), z.atan2(x));
            let drop = (r - 0.16).max(0.);
            let flare = r.min(0.16) + drop * (0.22 + 0.10 * (a * 7.).sin() + 0.05 * (a * 3. + 1.).sin());
            vec(flare * a.cos(), 0.62 - drop * 0.93 - 0.6 * r.min(0.16).powi(2), flare * a.sin())
        }
        // A sail over the table, its middle full of air.
        2 => vec(x * 0.93, 0.62 + 0.24 * (PI * u).sin() * (PI * v).sin() + 0.07 * (u * 8. + 3. * v).sin(), z * 0.93),
        FLAT => folded(u, v, 0, 0.),
        k => {
            let i = k - FLAT - 1;
            folded(u, v, i / TURNS, (i % TURNS + 1) as f32 / TURNS as f32)
        }
    }
}

/// The sheet: linen with a drawn hem and a blue monogram band. It rests
/// folded, as it lies on the pile, and leans into the other shapes.
fn sheet() -> Arc<AnimatedModel> {
    let maps = MaterialMaps { roughness: 0.9, ..Default::default() };
    let mut m = Supple::new(None, maps).both_sides();
    let shapes: Vec<usize> = (0..SHAPES - 1).map(|_| m.shape()).collect();
    let normal = |k: usize, u: f32, v: f32| {
        let e = 0.004;
        let d = |a: f32, b: f32| shape(k, u + a, v + b) - shape(k, u - a, v - b);
        d(0., e).cross(d(e, 0.)).normalize_or(Y)
    };
    let mut ids = vec![];
    for j in 0..=ROWS {
        for i in 0..=COLS {
            let (u, v) = (i as f32 / COLS as f32, j as f32 / ROWS as f32);
            let rim = (u.min(1. - u) * LONG).min(v.min(1. - v) * WIDE);
            let weave = 0.5 + 0.5 * ((i * 7 + j * 13) % 5) as f32 / 4.;
            let mut color = rgb(236, 230, 216).lerp(rgb(222, 214, 198), weave * 0.6);
            if (0.09..0.16).contains(&rim) {
                color = rgb(96, 126, 176);
            }
            let (p, n) = (shape(SHAPES - 1, u, v), normal(SHAPES - 1, u, v));
            let id = m.point(p, n, color, [u, v]);
            for (k, shape_id) in shapes.iter().enumerate() {
                m.moves(*shape_id, id, shape(k, u, v) - p, normal(k, u, v) - n);
            }
            ids.push(id);
        }
    }
    let row = COLS + 1;
    for j in 0..ROWS {
        for i in 0..COLS {
            let a = j * row + i;
            m.face(ids[a], ids[a + row], ids[a + row + 1]);
            m.face(ids[a], ids[a + row + 1], ids[a + 1]);
        }
    }
    m.finish()
}

/// When a sheet has come to which shape (s): in between it is on its way.
const TIMES: [(f32, f32); 11] = [
    (0., 0.),
    (0.8, 0.),
    (2.6, 1.),
    (3.8, 1.),
    (5.4, 2.),
    (6.6, FLAT as f32),
    (7.6, FLAT as f32),
    (9.8, (FLAT + TURNS) as f32),
    (12.4, (FLAT + 2 * TURNS) as f32),
    (14.8, (FLAT + 3 * TURNS) as f32),
    (99., (FLAT + 3 * TURNS) as f32),
];
/// It pats itself, then jumps.
const PATS_S: f32 = 15.2;
const HOPS_S: f32 = 16.8;
const LANDS_S: f32 = 17.7;
/// The full pile goes to its shelf.
const LEAVES_S: f32 = 19.;
const HOME_S: f32 = 22.6;

/// The shape `t` seconds into its turn.
fn stage(t: f32) -> f32 {
    let i = TIMES.iter().rposition(|(at, _)| *at <= t).unwrap_or(0).min(TIMES.len() - 2);
    let ((a, from), (b, to)) = (TIMES[i], TIMES[i + 1]);
    let share = ((t - a) / (b - a)).clamp(0., 1.);
    // A fold lifts slowly and falls fast.
    let share = if i >= 6 { smoothstep(0.08, 0.92, share) } else { ease(share) };
    from + (to - from) * share
}

fn weights(stage: f32) -> [f32; SHAPES - 1] {
    let mut out = [0.; SHAPES - 1];
    let (k, share) = (stage as usize, stage.fract());
    if k < SHAPES - 1 {
        out[k] = 1. - share;
    }
    if k + 1 < SHAPES - 1 {
        out[k + 1] = share;
    }
    out
}

/// The places it goes between, in the world's metres.
struct Ways {
    basket: Vec3,
    table: Vec3,
    pile: Vec3,
    shelf: Vec3,
}

impl Ways {
    /// Where sheet `k` is `t` seconds into the turn of sheet `now`, and its
    /// shape; none while it is put away.
    fn sheet(&self, k: usize, now: usize, t: f32) -> Option<(Vec3, f32, f32)> {
        let last = (SHAPES - 1) as f32;
        let level = self.pile + Y * (THICK * k as f32);
        if k > now {
            return None;
        }
        let mut p = level;
        let (mut at_stage, mut flat) = (last, 1.);
        if k == now {
            at_stage = stage(t);
            let over = smoothstep(2.6, 4.4, t);
            let up = smoothstep(0.8, 2.6, t);
            p = (self.basket + Y * 0.85 * up).lerp(self.table, over);
            // Two pats, with nobody's hand.
            flat -= 0.35 * [0., 0.7].into_iter().map(|d| (PI * ((t - PATS_S - d) / 0.4).clamp(0., 1.)).sin()).sum::<f32>();
            let hop = smoothstep(HOPS_S, LANDS_S, t);
            p = p.lerp(level, hop) + Y * 0.42 * (PI * hop).sin();
            flat -= 0.25 * (PI * ((t - LANDS_S) / 0.3).clamp(0., 1.)).sin();
        }
        if now == PILE - 1 && t > LEAVES_S {
            // The pile lifts, crosses to the shelf and slides in, a little
            // behind each other like a tail.
            let t = t - 0.09 * k as f32;
            let lift = smoothstep(LEAVES_S, LEAVES_S + 0.8, t);
            let across = smoothstep(LEAVES_S + 0.5, HOME_S - 1., t);
            let into = smoothstep(HOME_S - 1., HOME_S, t);
            if into >= 1. {
                return None;
            }
            let rise = Y * (THICK * k as f32);
            let front = self.shelf - X * 0.95 + rise;
            p = p.lerp(front, across) + Y * 0.5 * lift * (1. - across);
            p = p.lerp(self.shelf + rise, into);
            // Behind the cornice it is put away for good.
            p.y -= 0.4 * smoothstep(HOME_S - 0.35, HOME_S, t);
        }
        Some((p, at_stage, flat))
    }
}

pub(super) struct Linen {
    cast: Cast,
    sheets: Puppets,
    ways: Ways,
    solids: Vec<Solid>,
    solid: Option<SolidsId>,
    heard: (i64, usize),
}

/// The top of the folding table: thick, with a moulded edge.
fn table_top() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let (wood, dark) = (rgb(126, 82, 50), rgb(92, 58, 38));
    m.add_box(Y * (TOP - 0.022), vec(3.5, 0.044, 1.84), wood)?;
    m.add_box(Y * (TOP - 0.06), vec(3.38, 0.036, 1.72), dark)?;
    // Boards, told apart by their joints and their colour.
    for i in 0..6 {
        let z = (i as f32 - 2.5) * 0.302;
        let tint = [0.1, 0.55, 0.3, 0.75, 0.2, 0.6][i];
        m.add_box(vec(0., TOP + 0.001, z), vec(3.44, 0.008, 0.293), wood.lerp(rgb(158, 110, 70), tint))?;
    }
    m.set_surface_material(SurfaceMaterial { roughness: 0.55, ..Default::default() });
    Ok(m)
}

impl Linen {
    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let room = &house.decks["linen"];
        let c = house.origin + room.center;
        let foot = c + vec(10.6, 0., 8.6);
        let basket = foot + vec(-2.5, 0., 0.35);
        let mut cast = Cast::default();
        cast.add(table_top()?.prepare(), at(foot));
        let leg = prop("table_foot")?;
        for x in [-1.15, 1.15] {
            cast.add(leg.clone(), at(foot + X * x));
        }
        cast.add(prop("basket")?, at(basket).with_yaw_deg(12.).with_scale(1.25));
        let sheet = sheet();
        let mut sheets = Puppets::default();
        for _ in 0..PILE {
            sheets.add(&sheet, at(house.origin - Y * 150.));
        }
        let ways = Ways {
            basket: basket + Y * 0.2,
            table: foot + vec(-0.62, TOP + 0.006, 0.),
            // The folded sheet lies to one side of its own middle.
            pile: foot + vec(1.95, TOP + 0.006, 0.375),
            // The top of the case beside it, over the cornice.
            shelf: c + vec(room.half.x - 1.32, 5.1 + 0.25, 7.8),
        };
        let solids = vec![Solid::cuboid(foot + Y * TOP * 0.5, vec(1.75, TOP * 0.5, 0.92), 0.), Solid::post(basket, 0.36, 0.5)];
        Ok(Self { cast, sheets, ways, solids, solid: None, heard: (i64::MIN, 0) })
    }
}

impl Part for Linen {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        let there = self.cast.enter(world, 1)? && self.sheets.enter(world, 2)?;
        if there {
            self.solid = Some(world.add_solids(std::mem::take(&mut self.solids))?);
        }
        Ok(there)
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        let n = see.now.seconds.div_euclid(SHEET_S) as i64;
        let t = see.now.seconds.rem_euclid(SHEET_S) as f32;
        let now = n.rem_euclid(PILE as i64) as usize;
        for k in 0..PILE {
            let spot = self.ways.sheet(k, now, t);
            self.sheets.show(world, k, spot.is_some())?;
            let Some((p, stage, flat)) = spot else { continue };
            self.sheets.put(world, k, at(p).with_stretch(vec(1., flat, 1.)))?;
            self.sheets.lean(world, k, &weights(stage))?;
        }
        // Cloth over cloth, once for the spreading and once for each fold.
        let moments = [4.6, 8.2, 10.6, 13., HOPS_S];
        let past = moments.iter().filter(|at| **at <= t).count();
        if self.heard != (n, past) {
            if past > 0 && t - moments[past - 1] < 0.3 {
                see.heard.push(("palace_linen_fold", self.ways.table));
            }
            self.heard = (n, past);
        }
        Ok(())
    }

    fn indoors(&self) -> Option<Vec<EntityId>> {
        Some(self.cast.all().chain(self.sheets.all()).collect())
    }

    fn leave(&mut self, world: &mut World) {
        if let Some(id) = self.solid.take() {
            world.remove_solids(id);
        }
        self.sheets.leave(world);
        self.cast.leave(world);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sheet_folds_small_and_never_jumps() {
        let last = SHAPES - 1;
        let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
        for i in 0..=20 {
            for j in 0..=20 {
                let p = shape(last, i as f32 / 20., j as f32 / 20.);
                (lo, hi) = (lo.min(p), hi.max(p));
            }
        }
        let size = hi - lo;
        assert!(size.x < LONG * 0.27 && size.z < WIDE * 0.53, "folded it is {size}");
        assert!((0.05..THICK + 0.02).contains(&size.y) && lo.y > -0.002, "from {lo}, {size}");
        let ways = Ways { basket: X * -2.5, table: Y * 0.8, pile: vec(1.5, 0.8, 0.), shelf: vec(6., 1.5, 0.) };
        for now in 0..PILE {
            for k in 0..PILE {
                let mut before = ways.sheet(k, now, 0.);
                for i in 1..(SHEET_S * 60.) as usize {
                    let here = ways.sheet(k, now, i as f32 / 60.);
                    if let (Some(a), Some(b)) = (before, here) {
                        assert!(a.0.distance(b.0) < 0.09 && (a.1 - b.1).abs() < 0.2, "sheet {k} of {now} at {i}: {a:?} {b:?}");
                    }
                    before = here;
                }
            }
        }
    }
}
