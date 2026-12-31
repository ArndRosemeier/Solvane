//! The forge city: furnace halls, domes and chimneys on sheaves of basalt
//! that stand in the gold, heaped up towards one great spire. All of it is
//! scenery beside the ways; nobody walks into these houses.
use super::*;
use crate::dungeon::embers::Embers;
use crate::dungeon::landmarks::forms::{arc_line, beam, hoop, lathe, turned};
use crate::dungeon::landmarks::hewn::{axes, block, SAWN};
use solvane_areas::dungeon::PieceKind;
use solvane_areas::noise::noise2;
use std::collections::BTreeMap;
use std::f32::consts::FRAC_PI_2;

/// The spire the city climbs to, from the middle of the realm, and how wide.
const SPIRE: [f32; 2] = [-138., -96.];
const SPIRE_R: f32 = 25.;
const SPIRE_TOP_M: f32 = 320.;
/// The second heap, round the hammers.
const HEAP: [f32; 2] = [70., -104.];
/// A column of a house's foundation.
const POST_M: f32 = 2.1;
/// Houses keep this far off the ways, beside their own size.
const BERTH_M: f32 = 3.5;
const TRIES: usize = 2600;

pub(super) fn patina(rng: &mut Rng) -> Color {
    dimmed(rgb(88, 128, 114), rng.range([0.62, 1.]))
}

pub(super) fn iron(rng: &mut Rng) -> Color {
    dimmed(rgb(82, 70, 68), rng.range([0.6, 1.]))
}

/// One kind of house, built round its own middle with its front to +z.
#[derive(Clone, Copy)]
enum Kind {
    Hall,
    Rotunda,
    Stacks,
    Works,
    Tower,
}

const KINDS: [(Kind, f32); 5] =
    [(Kind::Hall, 13.), (Kind::Rotunda, 10.5), (Kind::Stacks, 9.), (Kind::Works, 11.), (Kind::Tower, 8.)];
/// Each kind is built this many times over, each time a little differently.
const TAKES: usize = 2;

struct House {
    at: Vec2,
    /// Its floor over the world's zero.
    floor: f32,
    kind: usize,
    take: usize,
    yaw: f32,
    size: f32,
}

impl House {
    fn radius(&self) -> f32 {
        KINDS[self.kind].1 * self.size
    }
}

/// What a house is made of while it is being built.
#[derive(Default)]
pub(super) struct Built {
    pub stone: Mesh,
    /// Green bronze, and rusted iron.
    pub bronze: Mesh,
    pub fire: Mesh,
    /// Where it lights what stands round it: colour, power and reach.
    pub lamps: Vec<(Vec3, Color, f32, f32)>,
}

/// How high the city stands at a place, over the gold.
fn heap(at: Vec2) -> f32 {
    let hill = |c: [f32; 2], high: f32, wide: f32| high * (-(at.distance(c.into()) / wide).powf(1.35)).exp();
    13. + hill(SPIRE, 104., 104.).max(hill(HEAP, 52., 92.))
}

/// Whether the gold lies open at a place, from the middle of the realm: wide
/// bends of it, and all of it round the gate, so that one sees what the
/// bridge crosses.
fn river(seed: u64, at: Vec2) -> bool {
    let bend = |k: u64, wide: f32| (noise2(seed ^ k, at.x / wide, at.y / wide) - 0.5).abs();
    bend(0x51, 105.) < 0.085 || bend(0x52, 160.) < 0.05 || at.distance(Vec2::new(38., 186.)) < 100.
}

/// Where the houses stand: thick round the spire, thin at the shores, and
/// clear of everything one walks on.
fn plan(realm: &Realm, seed: u64, clear: impl Fn(Vec2, f32) -> bool) -> Vec<House> {
    let mut rng = Rng::new(seed ^ 0xC17F);
    let mut out: Vec<House> = vec![];
    for _ in 0..TRIES {
        let a = rng.range([0., TAU]);
        // Thicker towards the heaps than an even throw would be.
        let from = Vec2::from(if rng.f32() < 0.6 { SPIRE } else { HEAP }) * 0.55;
        let local = from + Vec2::from_angle(a) * (realm.basin_m - 30.) * rng.f32();
        // Rivers of gold run between the islands of houses.
        if river(seed, local) {
            continue;
        }
        let kind = [0, 0, 0, 1, 1, 2, 2, 2, 3, 3, 4][(rng.f32() * 10.99) as usize];
        let size = rng.range([0.8, 1.3]);
        let house = House {
            at: local,
            floor: 0.,
            kind,
            take: (rng.f32() * TAKES as f32) as usize % TAKES,
            yaw: 0.,
            size,
        };
        let r = house.radius();
        let far = local.length() / realm.basin_m;
        let off_spire = local.distance(SPIRE.into()) - SPIRE_R;
        if far > 0.93 || off_spire < r * 0.8 || rng.f32() < far * 0.55 {
            continue;
        }
        if realm.off_high_lava(seed, realm.at[0] + local.x, realm.at[1] + local.y) < r + 5. {
            continue;
        }
        let apart = rng.range([0.7, 1.05]);
        if out.iter().any(|h| h.at.distance(local) < (h.radius() + r) * apart) || !clear(local, r + BERTH_M) {
            continue;
        }
        let ground = realm.height(seed, realm.at[0] + local.x, realm.at[1] + local.y) - realm.lava_m;
        let floor = heap(local) * rng.range([0.78, 1.16]) + rng.range([-3., 7.]);
        // Fronts look down the lake to whoever comes.
        let to = Vec2::new(0., 150.) - local;
        let yaw = to.x.atan2(to.y).to_degrees() + rng.range([-38., 38.]);
        out.push(House { floor: realm.lava_m + floor.max(ground + 1.5), yaw, ..house });
    }
    out
}

/// The whole city: its houses, their foundations in the gold and the spire.
pub(super) fn raise(w: &Warren, realm: &Realm, sheaf: &mut Sheaf, batches: &mut Batch, lamps: &mut Vec<Lamp>, solids: &mut Stops) -> EngineResult<([Live; 2], Vec<Embers>)> {
    let seed = w.file().seed;
    let clear = |at: Vec2, r: f32| {
        let spots = (0..12).map(|k| Vec2::from_angle(TAU * k as f32 / 12.) * r);
        let kept = spots.chain([Vec2::ZERO]).all(|d| {
            let (x, z) = (realm.at[0] + at.x + d.x, realm.at[1] + at.y + d.y);
            w.realm_height(x, z).is_some_and(|h| (h - realm.height(seed, x, z)).abs() < 0.05)
        });
        // A roofed room stands in the land without showing in its height.
        let rooms = w.file().pieces.iter().all(|p| match &p.kind {
            PieceKind::Chamber { at: c, size, .. } => {
                let off = (at - Vec2::new(c[0] - realm.at[0], c[2] - realm.at[1])).abs() - Vec2::new(size[0], size[2]);
                off.max(Vec2::ZERO).length() > r
            }
            _ => true,
        });
        kept && rooms && w.file().crossings.iter().all(|c| {
            let [a, b] = [c.from, c.to].map(|p| Vec2::new(p[0] - realm.at[0], p[2] - realm.at[1]));
            flat::to_line(at, a, b).0 > r + c.width_m * 0.5
        })
    };
    let mut houses = plan(realm, seed, clear);
    // No rock stands under a house in the way of a mountain's gold.
    let runs = heights::runs(realm, seed);
    houses.retain(|h| runs.iter().all(|(p, half)| p.distance(h.at) > h.radius() + half));
    // Nor in a way under a roof, which does not show in the land's height, and none of its columns.
    let hidden = |id: &str| ["casters_way", "cloak_way", "kings_stair"].contains(&id);
    let ways: Vec<&Vec<[f32; 3]>> = (w.file().pieces.iter().filter(|p| hidden(&p.id)))
        .filter_map(|p| if let PieceKind::Tunnel { points, .. } = &p.kind { Some(points) } else { None })
        .collect();
    let on_map = |h: &House| [h.at.x + realm.at[0], h.at.y + realm.at[1]];
    houses.retain(|h| ways.iter().all(|w| w.windows(2).all(|l| flat::to_line(on_map(h), l[0], l[1]).0 > h.radius() * 1.5 + POST_M)));
    // Its columns reach further than the house: none of them comes down into a room with a roof.
    houses.retain(|h| {
        let reach = h.radius() * 1.5 + POST_M * 2.;
        w.file().pieces.iter().all(|p| match &p.kind {
            PieceKind::Chamber { at, size, yaw_deg, .. } if !under_the_sky(p) => {
                let [x, z] = flat::Frame::new(*at, *yaw_deg).to_own(on_map(h));
                (x.abs() - size[0]).max(0.).hypot((z.abs() - size[2]).max(0.)) > reach
            }
            _ => true,
        })
    });
    let mut rng = Rng::new(seed ^ 0xF0F0);
    let looks = || (0..KINDS.len()).flat_map(|k| (0..TAKES).map(move |t| (k, t)));
    let mut built = vec![];
    for (kind, _) in looks() {
        let mut b = Built::default();
        b.build(KINDS[kind].0, &mut rng)?;
        built.push(b);
    }
    let levels = settle(&mut houses, &built.iter().map(Built::levels).collect::<Vec<_>>());
    for ((kind, take), b) in looks().zip(built) {
        let places: Vec<Place> = (houses.iter())
            .filter(|h| h.kind == kind && h.take == take)
            .map(|h| {
                Place::new(realm.at[0] + h.at.x, h.floor, realm.at[1] + h.at.y).with_yaw_deg(h.yaw).with_scale(h.size)
            })
            .collect();
        if !places.is_empty() {
            b.publish(places, batches)?;
        }
    }
    foundations(realm, (&houses, &levels), sheaf, batches, &mut rng)?;
    for h in &houses {
        let (r, tall) = (h.radius() * 0.72, h.floor - realm.lava_m + 14.);
        let at = Place::new(realm.at[0] + h.at.x, realm.lava_m + tall * 0.5, realm.at[1] + h.at.y);
        solids.push((at.with_yaw_deg(h.yaw), v(r, tall * 0.5, r)));
    }
    spire(realm, batches, &mut rng)?;
    let basins = super::stages::raise(w, realm, batches, lamps, solids)?;
    let mut gold = Mesh::new();
    let mut spray = Mesh::new();
    rising(realm, &houses, &basins, (&mut gold, &mut spray), &mut rng)?;
    super::stages::gutters(w, realm, &mut gold, batches)?;
    heights::climb(w, realm, (&mut gold, &mut spray), lamps)?;
    super::stages::spill(w, realm, &mut gold, (batches, lamps, solids))?;
    let live = |mesh: Mesh, name, material| Live { mesh: mesh.prepare(), at: Place::new(realm.at[0], 0., realm.at[1]), name, material };
    let sheets = [
        live(gold, "gold rise", skin("gold rise", 3.4, [2.4, 0., 0.75]).param(1, [1., 1., 0.07, 0.8])),
        live(spray, "gold spray", torn()),
    ];
    let spouts = basins.iter().map(|b| Embers::rising(*b + v(realm.at[0], 0., realm.at[1]), SPOUT_M, SPOUT_HALF_M));
    Ok((sheets, heights::drops(w, realm).into_iter().chain(spouts).collect()))
}

/// What tears off a stream, see-through between its strands and drops.
fn torn() -> CustomMaterial {
    CustomMaterial::new("gold spray", include_str!("spray.wgsl")).see_through().param(0, [3.6, 7.5, 0., 0.])
}

/// How far two level faces have to lie apart to be told apart from afar.
const APART_M: f32 = 0.012;

/// Raises or lowers houses, by less than a metre, until no floor, course or sill
/// of one lies level with one of a neighbour it runs into. Gives back the
/// levels of every house, over the world's zero.
fn settle(houses: &mut [House], levels: &[Vec<f32>]) -> Vec<Vec<f32>> {
    let mut out: Vec<Vec<f32>> = vec![];
    for i in 0..houses.len() {
        let h = &houses[i];
        let near: Vec<f32> = (houses[..i].iter().zip(&out))
            .filter(|(n, _)| n.at.distance(h.at) < (n.radius() + h.radius()) * 1.3)
            .flat_map(|(_, l)| l.iter().copied())
            .collect();
        let own = |floor: f32| -> Vec<f32> {
            levels[h.kind * TAKES + h.take].iter().map(|y| floor + y * h.size).chain([floor + SLAB_UP_M]).collect()
        };
        let clash = |floor: &f32| own(*floor).iter().filter(|a| near.iter().any(|b| (*a - b).abs() < APART_M)).count();
        let steps = (0..160).map(|k| h.floor + (k / 2 + k % 2) as f32 * 0.011 * if k % 2 == 0 { 1. } else { -1. });
        let floor = steps.min_by_key(clash).unwrap_or(h.floor);
        out.push(own(floor));
        houses[i].floor = floor;
    }
    out
}

/// How high the slab under a house stands over its floor.
const SLAB_UP_M: f32 = 0.15;

/// The sheaves of columns the houses stand on, down into the gold.
fn foundations(realm: &Realm, (houses, levels): (&[House], &[Vec<f32>]), sheaf: &mut Sheaf, batches: &mut Batch, rng: &mut Rng) -> EngineResult<()> {
    const PARTS: usize = 6;
    let mut parts: Vec<Mesh> = (0..PARTS).map(|_| Mesh::new()).collect();
    let (across, down) = (POST_M * 1.75, POST_M * 1.52);
    // The highest first: its columns carry it down through its neighbours,
    // which stand against them.
    let mut order: Vec<&House> = houses.iter().collect();
    order.sort_by(|a, b| b.floor.total_cmp(&a.floor));
    for h in order {
        let near: Vec<f32> = (houses.iter().zip(levels))
            .filter(|(n, _)| n.at.distance(h.at) < (n.radius() + h.radius()) * 1.3)
            .flat_map(|(_, l)| l.iter().copied())
            .collect();
        let mut own = vec![];
        let part = ((h.at.to_angle() / TAU + 0.5) * PARTS as f32) as usize % PARTS;
        let r = h.radius();
        let n = (r * 1.5 / down) as i32 + 1;
        for (j, i) in (-n..=n).flat_map(|j| (-n..=n).map(move |i| (j, i))) {
            let shift = if j % 2 == 0 { 0. } else { across * 0.5 };
            let d = Vec2::new(i as f32 * across + shift, j as f32 * down);
            // Past the house's edge the columns break off lower and lower.
            let out = (d.length() - r) / POST_M;
            let mut head = || if out < 0. { rng.range([-0.5, -0.05]) } else { -out.powf(1.5) * rng.range([2., 9.]) };
            let level = |top: &f32| near.iter().any(|l| (l - h.floor - top).abs() < APART_M);
            let mut top = head();
            for _ in 0..12 {
                if level(&top) {
                    top = head();
                }
            }
            if out > 3.2 || h.floor + top < realm.lava_m + 1. || out < -4.5 {
                continue;
            }
            let p = h.at + d;
            if sheaf.taken(p, POST_M * 0.9) {
                continue;
            }
            own.push(p);
            let shade = dimmed(basalt(), rng.range([0.55, 1.05]));
            column(&mut parts[part], v(p.x, realm.lava_m - 7., p.y), h.floor + top, POST_M, shade, rng)?;
        }
        for p in own {
            sheaf.add(p, POST_M * 0.9);
        }
        // Its floor closes over the columns in the middle.
        let slab = v(r * 0.78, 0.7, r * 0.78);
        let ax = axes(h.yaw);
        block(&mut parts[part], v(h.at.x, h.floor + SLAB_UP_M - 0.7, h.at.y), ax, slab, dimmed(basalt(), 0.8), SAWN, rng)?;
    }
    for mut m in parts.into_iter().filter(|m| m.face_count() > 0) {
        stone_of(STONE, 3.1, &mut m)?;
        batches.push((m.prepare(), vec![Place::new(realm.at[0], 0., realm.at[1])]));
    }
    Ok(())
}

impl Built {
    /// The heights of its level faces, those one can see from afar.
    fn levels(&self) -> Vec<f32> {
        let mut found: BTreeMap<i32, f32> = BTreeMap::new();
        for m in [&self.stone, &self.bronze].map(Mesh::build) {
            for t in m.indices.chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| m.positions[i as usize]);
                let face = (b - a).cross(c - a) * 0.5;
                if face.y.abs() > 0.02 && face.y.abs() > face.length() * 0.999 {
                    *found.entry((a.y * 200.).round() as i32).or_default() += face.y.abs();
                }
            }
        }
        found.into_iter().filter(|(_, area)| *area > 0.8).map(|(y, _)| y as f32 / 200.).collect()
    }

    pub(super) fn publish(mut self, places: Vec<Place>, batches: &mut Batch) -> EngineResult<()> {
        stone_of(STONE, 2.6, &mut self.stone)?;
        finish::bronze()?.apply_triplanar(&mut self.bronze)?;
        self.bronze.set_surface_material(SurfaceMaterial { metallic: 0.5, roughness: 0.6, ..Default::default() });
        self.fire.set_surface_material(glow(2.3));
        for m in [self.stone, self.bronze, self.fire] {
            if m.face_count() > 0 {
                batches.push((m.prepare(), places.clone()));
            }
        }
        Ok(())
    }

    fn build(&mut self, kind: Kind, rng: &mut Rng) -> EngineResult<()> {
        match kind {
            Kind::Hall => {
                self.storey(v(0., 0., 0.), [10.5, 7.], 11., [3, 2], rng)?;
                self.storey(v(0., 11., -0.5), [8., 5.], 6.5, [4, 2], rng)?;
                self.mouth(v(0., 0.3, 7.5), Z, [6., 8.5], true, rng)?;
                self.dome(v(0., 17.5, -0.5), 4.6, rng)?;
                for s in BOTH {
                    let tall = rng.range([25., 34.]);
                    self.chimney(v(s * 8.6, 6., -4.6), 1.3, tall, rng)?;
                }
                self.pipes(v(0., 3., -7.), 9., rng)
            }
            Kind::Rotunda => {
                self.drum(v(0., 0., 0.), 8.8, 7.5, 8, rng)?;
                self.drum(v(0., 7.5, 0.), 6.9, 6., 10, rng)?;
                self.dome(v(0., 13.5, 0.), 6.4, rng)?;
                self.crane(v(6.2, 7., 2.), rng)
            }
            Kind::Stacks => {
                self.storey(v(0., 0., 0.), [6.4, 5.4], 7., [2, 2], rng)?;
                for (k, p) in [[-3.6, -2.4], [0.4, -1.4], [3.7, -2.6], [2.4, 2.8]].into_iter().enumerate() {
                    let tall = rng.range([17., 30.]) * if k == 1 { 1.35 } else { 1. };
                    self.chimney(v(p[0], 6., p[1]), rng.range([0.95, 1.6]), tall, rng)?;
                }
                self.pipes(v(0., 5., 5.5), 5., rng)
            }
            Kind::Works => {
                self.storey(v(-2., 0., 0.), [7., 6.], 8., [3, 2], rng)?;
                self.storey(v(-4., 8., -1.), [4.2, 4.2], 9., [2, 2], rng)?;
                self.mouth(v(-1., 0.3, 6.4), Z, [4.2, 5.6], true, rng)?;
                self.roof(v(-4., 17., -1.), 4.8, 5., rng)?;
                self.crane(v(5.6, 0., 2.), rng)?;
                self.chimney(v(3., 6., -4.), 1.2, rng.range([18., 26.]), rng)
            }
            Kind::Tower => {
                let (mut y, mut r) = (0., 5.8);
                for k in 0..4 {
                    let tall = rng.range([8., 11.]);
                    self.storey(v(0., y, 0.), [r, r], tall, [2, 2], rng)?;
                    y += tall;
                    r *= if k == 2 { 0.62 } else { 0.84 };
                }
                // A crown of fire bowls, with a stack through the middle.
                for (x, z) in BOTH.into_iter().flat_map(|x| BOTH.map(|z| (x * r, z * r))) {
                    let bowl = [(0., 0.4, 0.), (1.2, 0.45, 0.), (1.7, 1., 0.), (2.1, 1.05, 0.)];
                    turned(&mut self.bronze, v(x, y + 0.3, z), bowl, 10, iron(rng))?;
                    turned(&mut self.fire, v(x, y + 0.3, z), [(1.9, 0.85, 0.), (2.16, 0.85, 0.)], 10, rgb(255, 140, 44))?;
                }
                self.chimney(v(0., y, 0.), r * 0.5, rng.range([9., 15.]), rng)?;
                self.pipes(v(0., 9., 6.6), 5.2, rng)
            }
        }
    }

    /// Four walls with their piers, courses and lit windows, `half` across
    /// and `tall`, with `n` windows to a long and to a short side.
    fn storey(&mut self, foot: Vec3, half: [f32; 2], tall: f32, n: [usize; 2], rng: &mut Rng) -> EngineResult<()> {
        let [hx, hz] = half;
        let grey = dimmed(basalt(), rng.range([0.75, 1.]));
        let mid = foot + Y * (tall * 0.5 - 0.4);
        block(&mut self.stone, mid, [X, Y, Z], v(hx, tall * 0.5 + 0.4, hz), grey, SAWN, rng)?;
        for (up, out, thick) in [(0.6, 0.7, 0.7), (tall * 0.56, 0.34, 0.28), (tall - 0.35, 0.8, 0.42)] {
            let c = foot + Y * up;
            let shade = dimmed(grey, rng.range([0.8, 1.2]));
            block(&mut self.stone, c, [X, Y, Z], v(hx + out, thick, hz + out), shade, SAWN, rng)?;
        }
        for (dir, side, reach, wide, n) in
            [(Z, X, hz, hx, n[0]), (-Z, -X, hz, hx, n[0]), (X, -Z, hx, hz, n[1]), (-X, Z, hx, hz, n[1])]
        {
            let bay = wide * 2. / n as f32;
            for k in 0..=n {
                // A pier of a column at every bay, and a taller one at the corner.
                let along = side * (k as f32 * bay - wide);
                let p = foot + along + dir * (reach + 0.15);
                let top = foot.y + tall + if k == 0 { rng.range([1.2, 3.]) } else { rng.range([0.2, 0.9]) };
                column(&mut self.stone, p - Y * 0.6, top, if k == 0 { 0.95 } else { 0.62 }, grey, rng)?;
            }
            for k in 0..n {
                let c = foot + side * ((k as f32 + 0.5) * bay - wide) + dir * reach;
                let w = (bay - 2.2).clamp(0.9, 3.2);
                for (low, high, lit) in [(1.6, tall * 0.56 - 0.5, 0.55), (tall * 0.56 + 0.7, tall - 1.1, 0.34)] {
                    if high - low > 1.5 {
                        self.mouth(c + Y * low, dir, [w, high - low], rng.f32() < lit, rng)?;
                    }
                }
            }
        }
        // A gutter of green bronze under the eaves.
        let green = patina(rng);
        for (a, b) in [(X, Z), (Z, X)] {
            let (ra, rb) = if a == X { (hx, hz) } else { (hz, hx) };
            for s in BOTH {
                let at = foot + Y * (tall - 1.) + b * s * (rb + 0.85);
                beam(&mut self.bronze, at - a * (ra + 0.8), at + a * (ra + 0.8), 0.42, green)?;
            }
        }
        Ok(())
    }

    /// An arch in a wall, its sill at `sill` and looking out along `out`:
    /// fire behind bars, or (not `lit`) shut with bronze.
    fn mouth(&mut self, sill: Vec3, out: Vec3, [wide, tall]: [f32; 2], lit: bool, rng: &mut Rng) -> EngineResult<()> {
        let side = Y.cross(out);
        let half = wide * 0.5;
        let spring = (tall - half * 1.15).max(tall * 0.35);
        let mut rim = vec![(-half, 0.)];
        rim.extend(arc_line(8, half, tall - spring, 0.45).into_iter().map(|(x, y)| (x, y + spring)));
        rim.push((half, 0.));
        let at = |(x, y): (f32, f32), d: f32| sill + side * x + Y * y + out * d;
        let pane = if lit { &mut self.fire } else { &mut self.bronze };
        let shade = |y: f32| match lit {
            true => rgb(255, 176, 66).lerp(rgb(226, 82, 16), (y / tall).clamp(0., 1.)),
            false => dimmed(rgb(70, 92, 84), 0.5),
        };
        let mut ids = vec![];
        for p in rim.iter().copied().chain([(0., tall * 0.4)]) {
            let id = pane.add_point(at(p, 0.09))?;
            pane.set_point_color(id, shade(p.1))?;
            ids.push(id);
        }
        let hub = ids[ids.len() - 1];
        let round = ids.len() - 1;
        for k in 0..round {
            // The rim runs from -x over the top to +x, clockwise from outside.
            pane.add_triangle(hub, ids[(k + 1) % round], ids[k])?;
        }
        let frame = dimmed(basalt(), rng.range([0.8, 1.15]));
        let thick = (wide * 0.13).clamp(0.3, 0.8);
        for pair in rim.windows(2) {
            let (a, b) = (at(pair[0], thick * 0.4), at(pair[1], thick * 0.4));
            if a.distance(b) > 0.05 {
                beam(&mut self.stone, a, b, thick, frame)?;
            }
        }
        beam(&mut self.stone, at((-half - thick, -0.1), 0.25), at((half + thick, -0.1), 0.25), thick * 1.2, frame)?;
        if lit {
            let bars = (wide / 0.9).round().max(2.) as usize;
            let dark = iron(rng);
            for k in 1..bars {
                let x = wide * k as f32 / bars as f32 - half;
                let up = spring + (tall - spring) * (1. - (x / half).powi(2)).max(0.).sqrt() * 0.96;
                beam(&mut self.bronze, at((x, 0.), 0.2), at((x, up), 0.2), 0.12, dark)?;
            }
            beam(&mut self.bronze, at((-half, spring), 0.22), at((half, spring), 0.22), 0.16, dark)?;
        }
        Ok(())
    }

    /// A round storey with an arch to each of its `n` sides.
    fn drum(&mut self, foot: Vec3, r: f32, tall: f32, n: usize, rng: &mut Rng) -> EngineResult<()> {
        let grey = dimmed(basalt(), rng.range([0.75, 1.]));
        let wall = r * (std::f32::consts::PI / n as f32).cos();
        let turn = |k: f32| Vec2::from_angle(TAU * k / n as f32);
        // Its corners stand between the arches.
        let first = turn(0.5);
        let around = [Y, v(first.x, 0., first.y)];
        let steps = [(-0.5, r + 0.7, 0.), (0.9, r + 0.7, 0.), (1., r, 0.), (tall - 0.9, r, 0.)];
        let steps: Vec<_> = steps.into_iter().chain([(tall - 0.8, r + 0.8, 0.), (tall, r + 0.8, 0.)]).collect();
        lathe(&mut self.stone, foot, around, &steps, n, |_| grey)?;
        let w = (2. * r * (std::f32::consts::PI / n as f32).sin() - 1.5).max(1.);
        for k in 0..n {
            let (d, c) = (turn(k as f32), turn(k as f32 + 0.5));
            let out = v(d.x, 0., d.y);
            self.mouth(foot + out * wall + Y * 1.5, out, [w, tall - 2.9], rng.f32() < 0.75, rng)?;
            let p = foot + v(c.x, 0., c.y) * (r + 0.1) - Y * 0.5;
            column(&mut self.stone, p, foot.y + tall + rng.range([0.2, 1.]), 0.6, grey, rng)?;
        }
        Ok(())
    }

    /// A ribbed dome of green bronze with a lit lantern and a spike on it.
    fn dome(&mut self, foot: Vec3, r: f32, rng: &mut Rng) -> EngineResult<()> {
        let green = patina(rng);
        let grey = dimmed(basalt(), 0.9);
        turned(&mut self.stone, foot, [(-0.3, r + 0.5, 0.), (0.7, r + 0.5, 0.), (0.8, r, 0.), (1.6, r, 0.)], 24, grey)?;
        let line: Vec<(f32, f32, f32)> = (0..=9)
            .map(|k| {
                let a = FRAC_PI_2 * k as f32 / 10.;
                (1.5 + a.sin() * r * 1.02, a.cos() * r * 0.97, 0.)
            })
            .collect();
        lathe(&mut self.bronze, foot, [Y, X], &line, 28, |k| dimmed(green, if k % 2 == 0 { 0.92 } else { 1.05 }))?;
        for k in 0..14 {
            let d = Vec2::from_angle(TAU * k as f32 / 14.);
            let at = |p: &(f32, f32, f32)| foot + v(d.x, 0., d.y) * (p.1 + 0.06) + Y * p.0;
            for pair in line.windows(2).step_by(1) {
                beam(&mut self.bronze, at(&pair[0]), at(&pair[1]), 0.24, dimmed(green, 0.7))?;
            }
        }
        hoop(&mut self.bronze, foot + Y * 1.5, X, Z, r, 0.4, dimmed(green, 0.8))?;
        let top = foot + Y * (line[9].0 - 0.2 - r * 0.05);
        let n = r * 0.2;
        turned(&mut self.fire, top, [(0., n * 0.8, 0.), (n * 1.7, n * 0.8, 0.)], 8, rgb(255, 176, 74))?;
        for k in 0..8 {
            let d = Vec2::from_angle(TAU * k as f32 / 8.) * n;
            beam(&mut self.bronze, top + v(d.x, 0., d.y), top + v(d.x, n * 1.7, d.y), n * 0.24, green)?;
        }
        let cap = [(n * 1.7, n * 1.3, 0.), (n * 2.3, n * 0.8, 0.), (n * 2.9, n * 0.2, 0.), (n * 6.5, 0.04, 0.)];
        turned(&mut self.bronze, top, cap, 10, green)
    }

    /// A steep roof of bronze over a square tower, spiked.
    fn roof(&mut self, foot: Vec3, r: f32, tall: f32, rng: &mut Rng) -> EngineResult<()> {
        let green = patina(rng);
        let corner = v(1., 0., 1.).normalize();
        let line = [(0., r * 1.3, 0.), (0.4, r * 1.3, 0.), (tall * 0.35, r * 0.72, 0.), (tall, r * 0.16, 0.)];
        lathe(&mut self.bronze, foot, [Y, corner], &line, 4, |k| dimmed(green, 0.85 + 0.08 * k as f32))?;
        turned(&mut self.bronze, foot + Y * tall, [(-0.4, r * 0.2, 0.), (0.5, r * 0.2, 0.), (tall * 0.6, 0.05, 0.)], 8, green)
    }

    /// A tapering stack with iron bands and fire at its lip.
    fn chimney(&mut self, foot: Vec3, r: f32, tall: f32, rng: &mut Rng) -> EngineResult<()> {
        let grey = dimmed(basalt(), rng.range([0.7, 1.]));
        let neck = r * 0.66;
        let line = [
            (-1., r * 1.35, 0.),
            (2., r * 1.35, 0.),
            (2.4, r, 0.),
            (tall - 2., neck, 0.),
            (tall - 1.7, neck * 1.35, 0.),
            (tall, neck * 1.3, 0.),
        ];
        turned(&mut self.stone, foot, line, 12, grey)?;
        turned(&mut self.fire, foot, [(tall - 0.4, neck, 0.), (tall + 0.07, neck, 0.)], 12, rgb(255, 128, 40))?;
        let bands = (tall / 4.5) as usize;
        for k in 1..bands {
            let t = k as f32 / bands as f32;
            hoop(&mut self.bronze, foot + Y * (tall * t), X, Z, r + (neck - r) * t + 0.05, 0.26, iron(rng))?;
        }
        Ok(())
    }

    /// Pipes along a wall, held by hoops, with an elbow down at each end.
    fn pipes(&mut self, mid: Vec3, half: f32, rng: &mut Rng) -> EngineResult<()> {
        let out = Z * mid.z.signum();
        for k in 0..3 {
            let c = mid + Y * (k as f32 * 1.05) + out * 0.75;
            let green = if k == 1 { iron(rng) } else { patina(rng) };
            let r = 0.42 - 0.07 * k as f32;
            let long = half - k as f32 * 0.8;
            lathe(&mut self.bronze, c - X * long, [X, Y], &[(0., r, 0.), (long * 2., r, 0.)], 10, |_| green)?;
            for s in BOTH {
                let end = c + X * (s * long);
                turned(&mut self.bronze, v(end.x, -0.6, end.z), [(0., r, 0.), (end.y + 0.6 + r, r, 0.)], 10, green)?;
                hoop(&mut self.bronze, c + X * (s * long * 0.5), Y, Z, r + 0.05, 0.2, dimmed(green, 0.7))?;
            }
        }
        Ok(())
    }

    /// A braced mast with a long arm, its rope and a bucket on the hook.
    fn crane(&mut self, foot: Vec3, rng: &mut Rng) -> EngineResult<()> {
        let (rust, green) = (iron(rng), patina(rng));
        let (tall, h) = (rng.range([13., 17.]), 0.9);
        let post = |k: usize, y: f32| foot + v([h, h, -h, -h][k % 4], y, [h, -h, -h, h][k % 4]);
        for k in 0..4 {
            beam(&mut self.bronze, post(k, -0.5), post(k, tall), 0.3, rust)?;
            for i in 0..6 {
                let (a, b) = (tall * i as f32 / 6., tall * (i + 1) as f32 / 6.);
                beam(&mut self.bronze, post(k, a), post(k + 1, b), 0.14, rust)?;
            }
        }
        let head = foot + Y * tall;
        let arm = v(0.86, 0.12, 0.5).normalize();
        let tip = head + arm * 9.5;
        beam(&mut self.bronze, head - arm * 4., tip, 0.55, green)?;
        beam(&mut self.bronze, head, head + Y * 2.6, 0.4, green)?;
        beam(&mut self.bronze, head + Y * 2.5, tip, 0.13, rust)?;
        beam(&mut self.bronze, head + Y * 2.5, head - arm * 3.8, 0.13, rust)?;
        block(&mut self.stone, head - arm * 3.6 - Y * 0.9, axes(30.), v(1., 0.8, 0.9), basalt(), SAWN, rng)?;
        let hook = tip - arm * 0.4 - Y * rng.range([5., 8.]);
        beam(&mut self.bronze, tip - arm * 0.4, hook, 0.1, rust)?;
        // The bail it hangs by.
        for s in BOTH {
            beam(&mut self.bronze, hook, hook + X * s * 1. - Y * 0.35, 0.1, rust)?;
        }
        turned(&mut self.bronze, hook - Y * 1.9, [(0., 0.7, 0.), (1.4, 1., 0.), (1.5, 1.1, 0.), (1.7, 1.1, 0.)], 12, rust)?;
        turned(&mut self.fire, hook - Y * 1.9, [(1.5, 0.9, 0.), (1.76, 0.9, 0.)], 12, rgb(255, 190, 90))
    }
}

/// The great spire: a sheaf of columns that rises in terraces to a needle,
/// with fire in the clefts between them.
fn spire(realm: &Realm, batches: &mut Batch, rng: &mut Rng) -> EngineResult<()> {
    const R: f32 = 2.5;
    let mut b = Built::default();
    let low = realm.lava_m - 4.;
    // How high the sheaf stands so far out, in steps.
    let steps = [(0.17, 1.), (0.36, 0.86), (0.55, 0.68), (0.75, 0.47), (1., 0.28)];
    let (across, down) = (R * 1.75, R * 1.52);
    let n = (SPIRE_R / down) as i32 + 1;
    for (j, i) in (-n..=n).flat_map(|j| (-n..=n).map(move |i| (j, i))) {
        let shift = if j % 2 == 0 { 0. } else { across * 0.5 };
        let d = Vec2::new(i as f32 * across + shift, j as f32 * down);
        let share = d.length() / SPIRE_R;
        let Some(k) = steps.iter().position(|s| share <= s.0) else { continue };
        let top = low + (SPIRE_TOP_M - low) * steps[k].1 + rng.range([-9., 5.]) * (1. + share);
        let inner = if k == 0 { 0. } else { steps[k - 1].0 };
        // Nobody sees the feet of those that stand inside.
        let next = steps.get(k + 1).map_or(low, |s| low + (SPIRE_TOP_M - low) * s.1 - 26.);
        let shade = dimmed(basalt(), rng.range([0.55, 1.1]));
        column(&mut b.stone, v(d.x, next, d.y), top, R, shade, rng)?;
        let out = d.normalize_or_zero();
        let edge = share + R * 1.2 / SPIRE_R > steps[k].0;
        if edge && share > inner && k > 0 {
            // Tall slits of fire between the outer columns, floor over floor.
            let side = v(-out.y, 0., out.x);
            let face = v(d.x, 0., d.y) + v(out.x, 0., out.y) * R * 0.9;
            let mut y = next + 30.;
            while y < top - 9. {
                let tall = rng.range([3.5, 8.]);
                if rng.f32() < 0.62 {
                    b.mouth(face + side * rng.range([-0.6, 0.6]) + Y * y, v(out.x, 0., out.y), [1.5, tall], true, rng)?;
                }
                y += tall + rng.range([3., 9.]);
            }
        }
    }
    // A gallery of bronze round the foot of every terrace.
    for w in steps.windows(2) {
        let (r, y) = (w[1].0 * SPIRE_R, low + (SPIRE_TOP_M - low) * w[1].1);
        let green = patina(rng);
        for (up, out) in [(-7., 1.6), (-3.5, 0.9), (-14., 0.9)] {
            hoop(&mut b.bronze, v(0., y + up, 0.), X, Z, r + out, 0.9, green)?;
        }
        let m = (r * 0.9) as usize + 6;
        for k in 0..m {
            let d = Vec2::from_angle(TAU * k as f32 / m as f32);
            let at = |r: f32, y: f32| v(d.x * r, y, d.y * r);
            beam(&mut b.bronze, at(r - 1., y - 13.), at(r + 1.7, y - 7.), 0.5, green)?;
            // From hoop to hoop, so that none of them hangs by itself.
            beam(&mut b.bronze, at(r + 1., y - 14.), at(r + 1.7, y - 7.), 0.3, green)?;
            beam(&mut b.bronze, at(r + 1.7, y - 7.), at(r + 1., y - 3.5), 0.3, green)?;
        }
    }
    b.publish(vec![Place::new(realm.at[0] + SPIRE[0], 0., realm.at[1] + SPIRE[1])], batches)
}

/// Gold goes up: from the lake into the mouths of the houses that drink it,
/// and past them, out of the lake, to break into drops far overhead.
fn rising(realm: &Realm, houses: &[House], basins: &[Vec3], (m, spray): Sheets, rng: &mut Rng) -> EngineResult<()> {
    let origin = Vec2::from(realm.at);
    for h in houses {
        let up = h.floor - realm.lava_m;
        if rng.f32() > 0.72 || !(9. ..110.).contains(&up) {
            continue;
        }
        let a = h.yaw.to_radians() + rng.range([-0.5, 0.5]);
        let out = v(a.sin(), 0., a.cos());
        let foot = v(h.at.x, realm.lava_m - 0.5, h.at.y) + out * (h.radius() + POST_M * 2.6);
        let mouth = v(h.at.x, h.floor + 1.5, h.at.y) + out * h.radius() * 0.8;
        stream((&mut *m, &mut *spray), foot, mouth, rng.range([0.8, 2.4]), rng)?;
    }
    // The spire drinks from the pan at its foot.
    if let Some(pan) = realm.pans.iter().find(|p| p.line.iter().any(|q| (Vec2::from(*q) - origin).distance(SPIRE.into()) < SPIRE_R)) {
        let to = (-Vec2::from(SPIRE) - Vec2::Y * 72.).normalize();
        for (turn, mouth, half) in [(-0.62, 163., 2.3), (0.05, 166., 3.4), (0.7, 160., 2.7)] {
            let d = to.rotate(Vec2::from_angle(turn));
            let at = |r: f32, y: f32| v(SPIRE[0] + d.x * r, y, SPIRE[1] + d.y * r);
            stream((&mut *m, &mut *spray), at(SPIRE_R * 0.94, pan.level_m - 0.5), at(SPIRE_R * 0.7, mouth), half, rng)?;
        }
    }
    // Out of a basin it goes straight up, higher than any roof.
    for &foot in basins {
        stream((&mut *m, &mut *spray), foot, foot + v(0.4, SPOUT_M, 0.2), SPOUT_HALF_M, rng)?;
    }
    Ok(())
}

/// The solid gold, and what tears off it.
pub(super) type Sheets<'a> = (&'a mut Mesh, &'a mut Mesh);

/// How high the gold goes out of a basin, and half its width.
const SPOUT_M: f32 = 52.;
const SPOUT_HALF_M: f32 = 1.9;

/// One stream from `foot` up to `mouth`, wide where it leaves the lake: a core
/// that thins on its way, in torn curtains that cross in its middle, so it
/// frays whichever side one sees it from.
fn stream((gold, spray): Sheets, foot: Vec3, mouth: Vec3, half: f32, rng: &mut Rng) -> EngineResult<()> {
    const SIDES: usize = 10;
    const CURTAINS: usize = 3;
    /// Points across a curtain, and how much wider than the core it is.
    const ACROSS: usize = 5;
    const WIDER: f32 = 2.1;
    let tall = mouth.y - foot.y;
    let out = v(mouth.x - foot.x, 0., mouth.z - foot.z);
    let front = out.normalize();
    let side = Y.cross(front);
    let rows = (tall / 1.2) as usize + 8;
    let sway = rng.range([0., TAU]);
    let seed = (sway * 1e6) as u64;
    let mut core = vec![];
    let mut curtains = vec![vec![]; CURTAINS];
    for i in 0..=rows {
        let t = i as f32 / rows as f32;
        // Straight up, then over the lip and in.
        let bend = ((t - 0.86) / 0.14).clamp(0., 1.);
        let y = foot.y + tall * (t / 0.9).min(1.) + 0.8 * (bend * std::f32::consts::PI).sin();
        let c = v(foot.x, y, foot.z) + out * bend * bend + side * (0.25 * (t * 9. + sway).sin());
        let wide = half * (1. + 1.9 * (-t * tall / 2.2).exp()) * (0.8 + 0.4 * noise2(seed, t * tall * 0.16, 1.));
        let ring = (0..=SIDES).map(|k| {
            let round = TAU / SIDES as f32;
            let a = round * (k % SIDES) as f32;
            let r = wide * (0.8 - 0.4 * t);
            put(gold, c + side * (a.cos() * r) + front * (a.sin() * r * 0.6), Vec2::new(half * round * k as f32, t * tall), [1., 0., 1.])
        });
        core.push(ring.collect::<EngineResult<Vec<_>>>()?);
        for (n, curtain) in curtains.iter_mut().enumerate() {
            let (sin, cos) = (TAU * 0.5 * n as f32 / CURTAINS as f32).sin_cos();
            let along = side * cos + front * sin;
            let row = (0..ACROSS).map(|k| {
                let u = 2. * k as f32 / (ACROSS - 1) as f32 - 1.;
                let at = Vec2::new(wide * WIDER * u + 31. * n as f32, t * tall);
                put(spray, c + along * (wide * WIDER * u), at, [1., u.abs(), t])
            });
            curtain.push(row.collect::<EngineResult<Vec<_>>>()?);
        }
    }
    quads(gold, &core)?;
    curtains.iter().try_for_each(|c| quads(spray, c))
}


#[cfg(test)]
mod tests {
    use super::*;

    /// Each kind of house is closed and looks out, wherever it stands.
    #[test]
    fn what_tears_off_the_gold_is_a_valid_material() {
        torn().check().unwrap();
    }

    #[test]
    #[ignore = "slow: builds every kind of house and looks through all its faces"]
    fn every_house_of_the_forge_city_looks_out() {
        for (kind, reach) in KINDS {
            let mut b = Built::default();
            b.build(kind, &mut Rng::new(7)).unwrap();
            assert!(b.fire.face_count() > 0);
            for m in [b.stone, b.bronze] {
                let (low, high) = m.bounds().unwrap();
                let wide = low.abs().max(high.abs());
                let wide = wide.x.max(wide.z);
                assert!(wide < reach * 1.9, "a house {wide} m out on a foundation of {reach} m");
                assert!(engine::inside_out::find(&m.build()).is_empty());
            }
        }
    }
}
