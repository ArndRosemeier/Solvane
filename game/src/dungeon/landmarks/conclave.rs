//! The drowned academy of the Pale Conclave. Every room has a frame of its
//! own (x across, z along the hall, the origin on the floor of its middle);
//! the stone, the silver and the panes are made once on the land worker.
//! What moves (the sea behind the glass, the door of water, the arcs of the
//! siphons, the glass of the mirrors) is one shader with four looks.
use super::super::tide;
use super::forms::dimmed;
use super::*;
use solvane_areas::noise::Rng;

mod astrolabe;
mod conservatory;
mod halls;
mod meridian;
mod mirrors;
mod seawall;
mod ways;

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn marble() -> Color {
    rgb(206, 208, 212)
}
fn worn_marble() -> Color {
    rgb(158, 164, 172)
}
fn dark_marble() -> Color {
    rgb(74, 82, 96)
}
fn silver() -> Color {
    rgb(176, 190, 204)
}
fn tarnish() -> Color {
    rgb(84, 96, 108)
}
fn brass() -> Color {
    rgb(206, 160, 92)
}
fn violet() -> Color {
    rgb(176, 138, 255)
}
fn sapphire() -> Color {
    rgb(84, 168, 255)
}
fn sea_light() -> Color {
    rgb(84, 196, 214)
}
fn candle() -> Color {
    rgb(255, 190, 112)
}

/// The looks of the one moving shader, as `params[0].x` of the material.
#[derive(Clone, Copy)]
enum Look {
    /// The sea behind panes, seen from the middle of a room.
    Sea,
    /// A standing sheet of water one walks through.
    Curtain,
    /// Lightning between the pylons, and the beam of the siphon.
    Arc,
    /// Old mirrors that show a hall which is not there.
    Mirror,
}

/// The rooms with the sea behind their panes. The shader measures the beasts
/// from the middle of the nearest one, so all share one material.
const SEA_ROOMS: [&str; 3] = ["conservatory", "meridian", "astrolabe"];

impl Look {
    fn name(self) -> &'static str {
        match self {
            Look::Sea => "conclave sea",
            Look::Curtain => "conclave curtain",
            Look::Arc => "conclave arcs",
            Look::Mirror => "conclave mirrors",
        }
    }

    /// `hearts` are the middles of [`SEA_ROOMS`] in the world.
    fn material(self, hearts: &[Vec3; 3]) -> CustomMaterial {
        const CODE: &str = include_str!("conclave/tide.wgsl");
        let mut m =
            CustomMaterial::new(self.name(), CODE).param(0, [self as u32 as f32, 0., 0., 0.]);
        for (i, h) in hearts.iter().enumerate() {
            m = m.param(i + 1, [h.x, h.y, h.z, 0.]);
        }
        match self {
            Look::Sea | Look::Mirror => m,
            Look::Curtain | Look::Arc => m.see_through(),
        }
    }
}

/// A sheet of falling water in its own colours, no magic in it: uv in metres,
/// y up from where it lands.
pub(super) fn waterfall(mesh: Mesh, at: Place) -> Live {
    let material = CustomMaterial::new("falling water", include_str!("conclave/tide.wgsl"))
        .param(0, [Look::Curtain as u32 as f32, 1., 0., 0.])
        .see_through();
    Live { mesh: mesh.prepare(), at, name: "falling water", material }
}

/// The moving shader, to be checked before play.
pub(crate) fn moving() -> CustomMaterial {
    Look::Sea.material(&[Vec3::ZERO; 3])
}

/// Everything the academy adds to the land's rooms.
pub(in crate::dungeon) struct Academy {
    pub live: Vec<Live>,
    pub wheels: Vec<tide::Wheel>,
}

/// One room being furnished: its stone and silver, and its moving faces.
struct Room {
    at: Place,
    m: Casting,
    /// The paving, and how rough it is: low where the sea seeps in.
    floor: Mesh,
    floor_rough: f32,
    sea: Mesh,
    curtain: Mesh,
    arcs: Mesh,
    mirror: Mesh,
    rng: Rng,
    /// The passages in the room's own frame: points, half width, height.
    ways: Vec<(Vec<Vec3>, f32, f32)>,
}

impl Room {
    fn new(w: &Warren, id: &str) -> EngineResult<Self> {
        let (p, yaw) = w.chamber_spot(id, [0., 0.]).map_err(bad)?;
        // The planned floor, not the drawn one: the casting is laid level.
        let y = (w.file().pieces.iter())
            .find_map(|d| match &d.kind {
                PieceKind::Chamber { at, .. } if d.id == id => Some(at[1]),
                _ => None,
            })
            .unwrap_or(p[1]);
        let key = id.bytes().fold(w.file().seed, |h, b| {
            h.wrapping_mul(31).wrapping_add(b as u64)
        });
        let mut room = Self::at(Place::new(p[0], y, p[2]).with_yaw_deg(yaw), key);
        let local = room.at.to_matrix().inverse();
        for d in &w.file().pieces {
            if let PieceKind::Tunnel {
                points,
                width_m,
                height_m,
                ..
            } = &d.kind
            {
                let points = points
                    .iter()
                    .map(|q| local.transform_point3(Vec3::from_array(*q)));
                room.ways.push((points.collect(), width_m * 0.5, *height_m));
            }
        }
        Ok(room)
    }

    /// Whether `p` keeps `margin` metres off every passage: what stands by a
    /// wall asks, so that no doorway is ever walled up.
    fn free(&self, p: Vec3, margin: f32) -> bool {
        !self.ways.iter().any(|(points, half, h)| {
            points.windows(2).any(|s| {
                let (a, d) = (s[0], s[1] - s[0]);
                let run = (d.x * d.x + d.z * d.z).max(1e-4);
                let t = (((p.x - a.x) * d.x + (p.z - a.z) * d.z) / run).clamp(0., 1.);
                let q = a + d * t;
                flat::dist(p, q) < half + margin && p.y > q.y - 1.5 && p.y < q.y + h
            })
        })
    }

    /// A floor of square slabs `size` across wherever `inside` says so: worn,
    /// a few gone, none quite level with the next.
    fn pave(
        &mut self,
        w: &Warren,
        half: [f32; 2],
        size: f32,
        colors: [Color; 3],
        inside: impl Fn(f32, f32) -> bool,
    ) -> EngineResult<()> {
        let [nx, nz] = half.map(|h| (h / size).ceil() as i32);
        for i in -nx..=nx {
            for j in -nz..=nz {
                let (x, z) = (i as f32 * size, j as f32 * size);
                // Only the sea lifts slabs: the dry room kept all of its own.
                let lost = self.rng.f32() < 0.07 && self.floor_rough < 0.6;
                if lost || !inside(x, z) {
                    continue;
                }
                let inlaid = i.rem_euclid(4) == 0 && j.rem_euclid(4) == 0;
                let c = if inlaid {
                    colors[2]
                } else {
                    colors[(i + j).rem_euclid(2) as usize]
                };
                let c = dimmed(c, self.rng.range([0.8, 1.05]).min(1.));
                // The slabs cover the rock's own floor, which the voxels
                // draw a hand higher here and there.
                let world = self.at.to_matrix();
                let floor = [[0., 0.], [-1., -1.], [1., -1.], [-1., 1.], [1., 1.]]
                    .into_iter()
                    .filter_map(|[a, b]| {
                        let q =
                            world.transform_point3(v(x + a * size * 0.45, 0., z + b * size * 0.45));
                        w.drawn_floor(q.x, q.y, q.z).map(|y| y - q.y)
                    })
                    .fold(0f32, f32::max);
                if floor > 0.16 {
                    continue; // a heap of rubble or the foot of a wall
                }
                let lift = floor + self.rng.range([0.02, 0.04]);
                let tip =
                    (Y + X * self.rng.range([-0.012, 0.012]) + Z * self.rng.range([-0.012, 0.012]))
                        .normalize();
                let side = tip.cross(Z).normalize();
                let h = size * 0.5 - 0.012;
                add_turned_box(
                    &mut self.floor,
                    v(x, lift - 0.06, z),
                    [side, tip, side.cross(tip)],
                    v(h, 0.06, h),
                    c,
                )?;
                if self.rng.f32() < 0.13 {
                    self.pages(v(x, lift, z), [side, tip, side.cross(tip)], h)?;
                }
            }
        }
        Ok(())
    }

    /// Leaves of the library on a slab, where the water dropped them.
    fn pages(&mut self, p: Vec3, slab: [Vec3; 3], spread: f32) -> EngineResult<()> {
        for i in 0..2 + (self.rng.f32() * 4.) as usize {
            let [x, z] = [0; 2].map(|_| self.rng.range([-spread, spread]));
            let along = round(self.rng.range([0., TAU]));
            let up = (slab[1] + along * self.rng.range([-0.02, 0.02])).normalize();
            let side = up.cross(along).normalize();
            let tint = dimmed(rgb(214, 202, 170), self.rng.range([0.5, 0.95]));
            let half = v(0.11, 0.004, 0.16);
            add_turned_box(
                &mut self.m.cloth,
                p + slab[0] * x + slab[1] * (0.007 + 0.011 * i as f32) + slab[2] * z,
                [side, up, side.cross(up)],
                half,
                tint,
            )?;
        }
        Ok(())
    }

    fn at(at: Place, seed: u64) -> Self {
        Self {
            at,
            m: Casting::default(),
            floor: Mesh::new(),
            floor_rough: 0.24,
            sea: Mesh::new(),
            curtain: Mesh::new(),
            arcs: Mesh::new(),
            mirror: Mesh::new(),
            rng: Rng::new(seed),
            ways: vec![],
        }
    }

    fn publish(
        mut self,
        hearts: &[Vec3; 3],
        live: &mut Vec<Live>,
        batches: &mut Batch,
        lamps: &mut Vec<Lamp>,
        solids: &mut Stops,
    ) -> EngineResult<()> {
        for (mesh, kind) in [
            (self.sea, Look::Sea),
            (self.curtain, Look::Curtain),
            (self.arcs, Look::Arc),
            (self.mirror, Look::Mirror),
        ] {
            if mesh.face_count() > 0 {
                live.push(Live {
                    mesh: mesh.prepare(),
                    at: self.at,
                    name: kind.name(),
                    material: kind.material(hearts),
                });
            }
        }
        if self.floor.face_count() > 0 {
            finish::marble()?.apply_triplanar(&mut self.floor)?;
            self.floor.set_surface_material(SurfaceMaterial {
                roughness: self.floor_rough,
                ..Default::default()
            });
            batches.push((self.floor.prepare(), vec![self.at]));
        }
        if self.m.stone.face_count() > 0 {
            finish::marble()?.apply_triplanar(&mut self.m.stone)?;
        }
        if self.m.bronze.face_count() > 0 {
            finish::silver()?.apply_triplanar(&mut self.m.bronze)?;
            self.m.bronze.set_surface_material(SurfaceMaterial {
                metallic: 0.72,
                roughness: 0.42,
                ..Default::default()
            });
        }
        if self.m.enamel.face_count() > 0 {
            finish::oak()?.apply_triplanar(&mut self.m.enamel)?;
        }
        self.m.publish(vec![self.at], batches, lamps, solids)
    }
}

pub(in crate::dungeon) fn prepare(
    w: &Warren,
    height: &dyn Fn(f32, f32) -> f32,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
) -> EngineResult<Academy> {
    let mut hearts = [Vec3::ZERO; 3];
    for (heart, id) in hearts.iter_mut().zip(SEA_ROOMS) {
        *heart = Room::new(w, id)?.at.position;
    }
    let mut live = vec![];
    let mut wheels = vec![];
    let mut done =
        |room: Room, batches: &mut Batch| room.publish(&hearts, &mut live, batches, lamps, solids);
    done(seawall::build(w, height)?, batches)?;
    done(halls::vestibule(w)?, batches)?;
    done(halls::index(w)?, batches)?;
    done(halls::stacks(w)?, batches)?;
    done(mirrors::nave(w)?, batches)?;
    done(mirrors::scriptorium(w)?, batches)?;
    done(conservatory::well(w, &mut wheels)?, batches)?;
    done(conservatory::works(w)?, batches)?;
    done(meridian::gallery(w)?, batches)?;
    done(meridian::lens_vault(w)?, batches)?;
    done(astrolabe::dome(w, &mut wheels)?, batches)?;
    for room in ways::arches(w)? {
        done(room, batches)?;
    }
    Ok(Academy { live, wheels })
}

/// Points along a half round or pointed arch from one spring to the other:
/// `half` across, `rise` up, `point` 0 for round and 1 for lancet.
fn arc_line(n: usize, half: f32, rise: f32, point: f32) -> Vec<(f32, f32)> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let a = PI * (1. - t);
            let (x, y) = (a.cos(), a.sin());
            // A lancet: each side is a quarter of a wider circle.
            let u = 1. - x.abs();
            let sharp = 1. - (1. - u).powf(1.55);
            (x * half, rise * (y + (sharp - y) * point))
        })
        .collect()
}

/// A rib that follows [`arc_line`], standing on `foot` (the middle between
/// its springs), `across` and up.
#[allow(clippy::too_many_arguments)]
fn arch(
    m: &mut Mesh,
    foot: Vec3,
    across: Vec3,
    [half, rise, point]: [f32; 3],
    size: f32,
    n: usize,
    color: Color,
) -> EngineResult<()> {
    let line = arc_line(n, half, rise, point);
    for pair in line.windows(2) {
        let [a, b] = [pair[0], pair[1]].map(|(x, y)| foot + across * x + Y * y);
        beam(m, a, b, size, color)?;
    }
    Ok(())
}

/// One flat pane whose uv runs 0..1 over it, looking to `towards`.
fn pane(m: &mut Mesh, p: [Vec3; 4], towards: Vec3, tint: Color) -> EngineResult<()> {
    #[cfg(test)]
    crate::flicker::note(&p, 0.);
    let n = (p[1] - p[0]).cross(p[3] - p[0]);
    let order = if n.dot(towards) >= 0. {
        [0, 1, 2, 3]
    } else {
        [0, 3, 2, 1]
    };
    let uv = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
    let mut ids = Vec::with_capacity(4);
    for i in order {
        let id = m.add_point(p[i])?;
        m.set_point_uv(id, uv[i])?;
        m.set_point_color(id, tint)?;
        ids.push(id);
    }
    if p[2].distance_squared(p[3]) < 1e-4 {
        // The topmost panes of a dome close in a point.
        let keep: Vec<_> = order
            .iter()
            .zip(&ids)
            .filter(|(i, _)| **i != 3)
            .map(|(_, id)| *id)
            .collect();
        return m.add_triangle(keep[0], keep[1], keep[2]);
    }
    m.add_quad(ids[0], ids[1], ids[2], ids[3])
}

/// A marble column on a plinth with a silver collar, `h` high and `r` thick.
/// `broken` leaves a stump with a jagged head and no capital.
fn column(m: &mut Casting, p: Vec3, h: f32, r: f32, broken: Option<u64>) -> EngineResult<()> {
    m.stops
        .push((p + Y * h * 0.5, v(r * 0.95, h * 0.5, r * 0.95)));
    m.stone.add_box(
        p + Y * (r * 0.1),
        v(r * 2.9, r * 0.9, r * 2.9),
        worn_marble(),
    )?;
    let flute = r * 0.09;
    turned(
        &mut m.stone,
        p,
        [
            (r * 0.5, r * 1.36, 0.),
            (r * 0.7, r * 1.4, 0.),
            (r * 0.86, r * 1.3, 0.),
            (r * 0.98, r * 1.08, 0.),
            (r * 1.15, r * 1.02, flute),
            (h * 0.45, r, flute),
            (h - r * 1.6, r * 0.88, flute),
            (h - r * 1.45, r * 0.94, 0.),
        ],
        20,
        marble(),
    )?;
    let top = p + Y * (h - r * 1.5);
    if let Some(seed) = broken {
        return spike(
            &mut m.stone,
            &[(top - Y * 0.3, r * 0.9), (top + Y * r * 1.1, r * 0.3)],
            seed,
            worn_marble(),
        );
    }
    turned(
        &mut m.stone,
        top,
        [
            (0., r * 0.96, 0.),
            (r * 0.5, r * 1.1, 0.),
            (r * 1.05, r * 1.55, 0.),
            (r * 1.15, r * 1.58, 0.),
        ],
        20,
        marble(),
    )?;
    m.stone.add_box(
        top + Y * (r * 1.33),
        v(r * 3.3, r * 0.42, r * 3.3),
        worn_marble(),
    )?;
    for t in [r * 1.3, h - r * 1.75] {
        hoop(&mut m.bronze, p + Y * t, X, Z, r * 1.01, r * 0.14, silver())?;
    }
    Ok(())
}

/// A balustrade from `a` to `b` on a floor: a plinth, turned balusters and a
/// rail, solid to whoever leans on it.
fn balustrade(m: &mut Casting, a: Vec3, b: Vec3) -> EngineResult<()> {
    let d = b - a;
    let n = (d.length() / 0.62).round().max(1.) as usize;
    beam(&mut m.stone, a + Y * 0.1, b + Y * 0.1, 0.34, worn_marble())?;
    beam(&mut m.stone, a + Y * 1.08, b + Y * 1.08, 0.3, marble())?;
    for i in 0..n {
        let p = a + d * ((i as f32 + 0.5) / n as f32) + Y * 0.22;
        turned(
            &mut m.stone,
            p,
            [
                (0., 0.09, 0.),
                (0.12, 0.07, 0.),
                (0.32, 0.13, 0.),
                (0.52, 0.06, 0.),
                (0.74, 0.1, 0.),
            ],
            8,
            marble(),
        )?;
    }
    let mid = (a + b) * 0.5 + Y * 0.6;
    m.turned.push((
        Place::new(mid.x, mid.y, mid.z).with_yaw_deg(flat::yaw_of(d)),
        v(0.17, 0.62, d.length() * 0.5),
    ));
    Ok(())
}

/// A cold light in a silver cage hanging from `hook`, its middle at `p`.
fn orb_lamp(
    m: &mut Casting,
    p: Vec3,
    hook: Vec3,
    r: f32,
    tint: Color,
    power: f32,
    reach: f32,
) -> EngineResult<()> {
    boss(&mut m.light, p, r * 0.62, tint)?;
    for (a, b) in [(X, Y), (Z, Y), (X, Z)] {
        hoop(&mut m.bronze, p, a, b, r, r * 0.12, silver())?;
    }
    if hook.y > p.y {
        beam(&mut m.bronze, p + Y * r, hook, 0.05, tarnish())?;
    }
    m.lamps.push((p - Y * (r + 0.25), tint, power, reach));
    Ok(())
}

/// Candles that have burnt down, with their wax, on a floor or a shelf.
fn candles(m: &mut Casting, p: Vec3, rng: &mut Rng, count: usize) -> EngineResult<()> {
    for i in 0..count {
        let a = i as f32 * 2.4;
        let q = p + v(a.cos(), 0., a.sin()) * (0.09 + 0.06 * i as f32);
        let h = rng.range([0.1, 0.42]);
        turned(
            &mut m.enamel,
            q,
            [
                (-0.02, 0.1, 0.),
                (0.03, 0.075, 0.),
                (0.05, 0.048, 0.),
                (h, 0.042, 0.),
            ],
            8,
            rgb(214, 204, 178),
        )?;
        rib(
            &mut m.light,
            [
                (q + Y * h, 0.012),
                (q + Y * (h + 0.05), 0.026),
                (q + Y * (h + 0.15), 0.002),
            ],
            candle(),
        )?;
    }
    m.lamps.push((p + Y * 0.75, candle(), 1.6, 5.5));
    Ok(())
}

/// Books and loose leaves that slid from the shelves.
fn spilt_books(
    m: &mut Casting,
    p: Vec3,
    rng: &mut Rng,
    count: usize,
    spread: f32,
) -> EngineResult<()> {
    for _ in 0..count {
        let q = p + v(
            rng.range([-spread, spread]),
            0.06,
            rng.range([-spread, spread]),
        );
        let a = rng.range([0., TAU]);
        let (x, z) = (v(a.cos(), 0., a.sin()), v(-a.sin(), 0., a.cos()));
        let lean = (Y + x * rng.range([-0.12, 0.12])).normalize();
        let half = v(
            rng.range([0.13, 0.2]),
            rng.range([0.03, 0.07]),
            rng.range([0.18, 0.27]),
        );
        add_turned_box(
            &mut m.cloth,
            q,
            [lean.cross(z).normalize(), lean, z],
            half,
            spine(rng),
        )?;
    }
    Ok(())
}

/// A standing volume: only the faces one can see between its neighbours.
fn book(
    m: &mut Mesh,
    c: Vec3,
    [side, up, out]: [Vec3; 3],
    h: Vec3,
    tint: Color,
) -> EngineResult<()> {
    let at = |a: f32, b: f32, k: f32| c + side * (a * h.x) + up * (b * h.y) + out * (k * h.z);
    pane(
        m,
        [
            at(-1., -1., 1.),
            at(1., -1., 1.),
            at(1., 1., 1.),
            at(-1., 1., 1.),
        ],
        out,
        tint,
    )?;
    pane(
        m,
        [
            at(-1., 1., 1.),
            at(1., 1., 1.),
            at(1., 1., -1.),
            at(-1., 1., -1.),
        ],
        up,
        dimmed(rgb(196, 184, 156), 0.7),
    )?;
    for k in BOTH {
        pane(
            m,
            [
                at(k, -1., 1.),
                at(k, 1., 1.),
                at(k, 1., -1.),
                at(k, -1., -1.),
            ],
            side * k,
            tint,
        )?;
    }
    Ok(())
}

fn spine(rng: &mut Rng) -> Color {
    let colors = [
        rgb(92, 82, 100),
        rgb(74, 88, 102),
        rgb(112, 90, 72),
        rgb(138, 122, 98),
        rgb(82, 98, 94),
        rgb(112, 74, 74),
        rgb(158, 148, 126),
        rgb(96, 78, 64),
    ];
    colors[(rng.f32() * colors.len() as f32) as usize % colors.len()]
}

/// A bookcase whose back stands on `foot`, facing `out`, `wide` across and
/// `h` high: shelves, rows of books with gaps, a cornice.
fn bookcase(
    m: &mut Casting,
    foot: Vec3,
    out: Vec3,
    wide: f32,
    h: f32,
    rng: &mut Rng,
) -> EngineResult<()> {
    let side = out.cross(Y).normalize();
    let deep = 0.62;
    let place = |mesh: &mut Mesh, c: Vec3, half: Vec3, tint| {
        add_turned_box(
            mesh,
            foot + side * c.x + Y * c.y + out * c.z,
            [side, Y, -out],
            half,
            tint,
        )
    };
    let oak = rgb(70, 58, 56);
    place(
        &mut m.enamel,
        v(0., h * 0.5, 0.07),
        v(wide * 0.5 - 0.02, h * 0.5, 0.05),
        dimmed(oak, 0.5),
    )?;
    for k in BOTH {
        place(
            &mut m.enamel,
            v(k * (wide * 0.5 - 0.09), h * 0.5, deep * 0.5),
            v(0.1, h * 0.5 + 0.02, deep * 0.5),
            oak,
        )?;
    }
    let rows = (h / 0.62) as usize;
    let step = (h - 0.2) / rows as f32;
    for j in 0..=rows {
        let y = 0.1 + j as f32 * step;
        place(
            &mut m.enamel,
            v(0., y, deep * 0.5 - 0.02),
            v(wide * 0.5 - 0.15, 0.035, deep * 0.5 - 0.03),
            oak,
        )?;
        if j == rows {
            continue;
        }
        let mut x = -wide * 0.5 + 0.22;
        while x < wide * 0.5 - 0.3 {
            if rng.f32() < 0.14 {
                x += rng.range([0.15, 0.7]);
                continue;
            }
            // A run of volumes of one set, each a little out of line.
            let run = rng.range([0.1, 0.42]).min(wide * 0.5 - 0.2 - x);
            let tall = rng.range([0.3, step - 0.1]);
            let back = rng.range([0.18, 0.25]);
            let tint = spine(rng);
            let end = x + run;
            while x < end {
                let thick = rng.range([0.055, 0.12]);
                let up = tall * rng.range([0.9, 1.]);
                let c = v(
                    x + thick * 0.5,
                    y + 0.035 + up * 0.5,
                    back + 0.1 + rng.range([-0.03, 0.02]),
                );
                let half = v(thick * 0.46, up * 0.5, back);
                let shade = dimmed(tint, rng.range([0.65, 1.]));
                book(
                    &mut m.cloth,
                    foot + side * c.x + Y * c.y + out * c.z,
                    [side, Y, out],
                    half,
                    shade,
                )?;
                x += thick;
            }
            x += 0.012;
        }
    }
    place(
        &mut m.enamel,
        v(0., h + 0.09, deep * 0.5 + 0.03),
        v(wide * 0.5 + 0.09, 0.1, deep * 0.5 + 0.07),
        oak,
    )?;
    let mid = foot + out * deep * 0.5 + Y * h * 0.5;
    m.turned.push((
        Place::new(mid.x, mid.y, mid.z).with_yaw_deg(flat::yaw_of(out)),
        v(wide * 0.5, h * 0.5, deep * 0.5),
    ));
    Ok(())
}

/// A sheet of light from `a` to `b`, seen from both sides: a spark when `beam`
/// is false, else a steady shaft.
fn sheet_of_light(
    m: &mut Mesh,
    [a, b]: [Vec3; 2],
    side: Vec3,
    wide: f32,
    start: f32,
    tint: Color,
) -> EngineResult<()> {
    let long = a.distance(b);
    let mut ids = vec![];
    for (p, y) in [(a, start), (b, start + long)] {
        for k in BOTH {
            let id = m.add_point(p + side * (k * wide * 0.5))?;
            m.set_point_uv(id, [k, y])?;
            m.set_point_color(id, tint)?;
            ids.push(id);
        }
    }
    m.add_quad(ids[0], ids[1], ids[3], ids[2])?;
    m.add_quad(ids[2], ids[3], ids[1], ids[0])
}

/// A shaft of light with depth: three sheets through one axis.
fn shaft(m: &mut Mesh, a: Vec3, b: Vec3, wide: f32, tint: Color) -> EngineResult<()> {
    let along = (b - a).normalize();
    let one = along.any_orthonormal_vector();
    let two = along.cross(one);
    for i in 0..3 {
        let t = PI * i as f32 / 3.;
        sheet_of_light(m, [a, b], one * t.cos() + two * t.sin(), wide, 91., tint)?;
    }
    Ok(())
}

/// A spark that sags or leaps from `a` to `b` in `n` pieces, `bow` high.
fn spark(m: &mut Mesh, a: Vec3, b: Vec3, bow: f32, wide: f32, tint: Color) -> EngineResult<()> {
    let n = 10;
    let at = |i: usize| {
        let t = i as f32 / n as f32;
        a.lerp(b, t) + Y * (bow * 4. * t * (1. - t))
    };
    let mut start = 0.;
    for i in 0..n {
        let (p, q) = (at(i), at(i + 1));
        let side = (q - p).normalize().cross(Z).normalize_or(X);
        let other = (q - p).normalize().cross(side);
        for s in [side, other] {
            sheet_of_light(m, [p, q], s, wide, start, tint)?;
        }
        start += p.distance(q);
    }
    Ok(())
}

/// The direction round a circle: 0 looks along +z, a quarter along +x.
fn round(a: f32) -> Vec3 {
    v(a.sin(), 0., a.cos())
}

/// One storey of a round hall: columns against a wall `r` from the middle,
/// arches between them and a moulded cornice over all. Doorways stay open.
fn storey(room: &mut Room, r: f32, y: f32, h: f32, bays: usize, thick: f32) -> EngineResult<()> {
    for i in 0..bays {
        let [a, b] = [i, i + 1].map(|i| TAU * i as f32 / bays as f32);
        let [p, q] = [a, b].map(|a| round(a) * (r - thick * 1.6) + Y * y);
        if room.free(p + Y, thick + 0.5) {
            let broken = (room.rng.f32() < 0.1).then_some(i as u64 + 3);
            let tall = if broken.is_some() {
                h * room.rng.range([0.3, 0.6])
            } else {
                h - 0.75
            };
            column(&mut room.m, p, tall, thick, broken)?;
        }
        let mid = (p + q) * 0.5;
        let across = (q - p).normalize();
        let half = p.distance(q) * 0.5 - thick * 1.1;
        let foot = mid + Y * (h - 1.1 - half * 1.05);
        if room.free(foot, 0.3) {
            arch(
                &mut room.m.stone,
                foot,
                across,
                [half, half * 1.05, 0.],
                thick * 0.9,
                12,
                marble(),
            )?;
            boss(
                &mut room.m.bronze,
                foot + Y * (half * 1.05),
                thick * 0.6,
                silver(),
            )?;
        }
        for (up, out, size, c) in [
            (0.62, 0., 0.5, worn_marble()),
            (0.24, -0.16, 0.62, marble()),
        ] {
            let [p, q] = [a, b].map(|a| round(a) * (r - thick * 1.6 + out) + Y * (y + h - up));
            if room.free((p + q) * 0.5, 0.) {
                beam(&mut room.m.stone, p, q, size, c)?;
            }
        }
    }
    Ok(())
}

/// The edge of a ring walk: a facing of dressed blocks under it and a
/// balustrade on it, broken away in places.
fn ring_edge(room: &mut Room, r: f32, y: f32, n: usize, lost: f32) -> EngineResult<()> {
    for i in 0..n {
        let [p, q] = [i, i + 1].map(|i| round(TAU * i as f32 / n as f32) * r + Y * y);
        let mid = (p + q) * 0.5;
        if !room.free(mid + Y * 0.5, 0.8) {
            continue;
        }
        let out = v(mid.x, 0., mid.z).normalize();
        let tint = dimmed(marble(), room.rng.range([0.75, 1.]));
        let half = v(p.distance(q) * 0.5 - 0.01, 0.42, 0.5);
        add_turned_box(
            &mut room.m.stone,
            mid + out * 0.32 - Y * 0.38,
            [Y.cross(out), Y, out],
            half,
            tint,
        )?;
        if room.rng.f32() > lost {
            balustrade(&mut room.m, p + out * 0.4, q + out * 0.4)?;
        }
    }
    Ok(())
}

/// Weed that hangs from a beam or a cornice.
fn weed(m: &mut Mesh, p: Vec3, long: f32, rng: &mut Rng) -> EngineResult<()> {
    let sway = v(rng.range([-0.2, 0.2]), 0., rng.range([-0.2, 0.2]));
    let c = rgb(46, 74, 58);
    rib(
        m,
        [
            (p, 0.05),
            (p - Y * long * 0.4 + sway * 0.6, 0.08),
            (p - Y * long * 0.75 + sway, 0.05),
            (p - Y * long + sway * 0.7, 0.01),
        ],
        dimmed(c, rng.range([0.6, 1.])),
    )
}

/// Barnacled blocks fallen from the vault.
fn rubble(m: &mut Casting, p: Vec3, rng: &mut Rng, count: usize, spread: f32) -> EngineResult<()> {
    for _ in 0..count {
        let s = 0.18 + 0.62 * rng.f32().powi(2);
        let at = p + v(
            rng.range([-spread, spread]),
            s * 0.32,
            rng.range([-spread, spread]),
        );
        let a = rng.range([0., TAU]);
        let up = (Y + round(a) * rng.range([0., 0.5])).normalize();
        let x = up.cross(round(a + 1.)).normalize();
        let half = v(s, s * rng.range([0.4, 0.8]), s * rng.range([0.5, 1.1]));
        add_turned_box(
            &mut m.stone,
            at,
            [x, up, x.cross(up)],
            half,
            dimmed(marble(), rng.range([0.55, 0.95])),
        )?;
        if s > 0.5 {
            m.stops.push((at, Vec3::splat(s * 0.6)));
        }
    }
    Ok(())
}

#[test]
fn the_sea_and_its_other_looks_are_valid() {
    for kind in [Look::Sea, Look::Curtain, Look::Arc, Look::Mirror] {
        kind.material(&[Vec3::ZERO; 3]).check().unwrap();
    }
}
