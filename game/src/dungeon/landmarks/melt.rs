//! Lava that runs through a dungeon ([`Warren::lava`]): the melt itself, the
//! stone kerb and iron edge of its bed, the barred culverts where it goes into
//! a wall, the slabs laid over it, and the lip it pours from.
//! The melt is drawn by the volcano's own shader.
use super::hewn::{block, Dress};
use super::*;
use crate::dungeon::weather;
use crate::volcano::{put, quads, skin, Stream};
use solvane_areas::dungeon::melt::{
    Lava, BRIDGE_HIGH_M, CULVERT_HIGH_M, KERB_HIGH_M, KERB_M, LAVA_UNDER_M,
};
use solvane_areas::noise::Rng;

/// Metres of a plate of crust on a canal, and how fast the melt runs in it.
const PLATE_M: f32 = 1.3;
/// How much of the melt lies open between the plates, over a flow on a hill.
const OPEN: f32 = 0.7;
/// Eyes are wide open down here: less than by day.
const GLOW: f32 = 2.6;
const RUNS_MPS: f32 = 0.55;
/// The melt goes on this far under the kerb.
const UNDER_M: f32 = 0.08;
const LAMP_EVERY_M: f32 = 4.5;
const SOUND_EVERY_M: f32 = 11.0;
const LIGHT: [u8; 3] = [255, 142, 62];
/// Heavy work by dwarves: square stones, their edges knocked about.
const HEAVY: Dress = Dress {
    chip_m: 0.07,
    worn: 0.75,
};

fn light() -> Color {
    let [r, g, b] = LIGHT;
    rgb(r, g, b)
}

/// A run in the making, in metres from its first point.
struct Bed<'a> {
    w: &'a Warren,
    lava: &'a Lava,
    foot: Vec3,
    stone: Mesh,
    iron: Mesh,
    slag: Mesh,
    rng: Rng,
}

/// A place on a run: its middle at the floor's height, down the flow, across.
struct Spot {
    at: Vec3,
    down: Vec3,
    across: Vec3,
}

/// A length of kerb or of its iron: its middle, the way it lies, and how far
/// down the run it ends.
struct Stretch {
    mid: Vec3,
    down: Vec3,
    across: Vec3,
    end: f32,
}

pub(in crate::dungeon) fn lay(
    w: &Warren,
    batches: &mut Batch,
    lamps: &mut Vec<Lamp>,
    solids: &mut Stops,
    sounds: &mut Vec<(&'static str, Vec3)>,
) -> EngineResult<Vec<Live>> {
    let mut live = vec![];
    for (k, lava) in w.lava().iter().enumerate() {
        let mut bed = Bed::new(w, lava, k as u64);
        let melt = bed.build(lamps, solids, sounds)?;
        let at = Place::new(bed.foot.x, bed.foot.y, bed.foot.z);
        let material = skin("lava canal", GLOW, [PLATE_M, 0., OPEN]);
        live.push(Live {
            mesh: melt.prepare(),
            at,
            name: "lava canal",
            material,
        });
        bed.publish(at, batches)?;
    }
    Ok(live)
}

impl<'a> Bed<'a> {
    fn new(w: &'a Warren, lava: &'a Lava, k: u64) -> Self {
        Bed {
            w,
            lava,
            foot: Vec3::from_array(lava.at(0.).0),
            stone: Mesh::new(),
            iron: Mesh::new(),
            slag: Mesh::new(),
            rng: Rng::new(w.file().seed ^ (k + 1) << 8),
        }
    }

    /// Lays everything of the run but the melt, which it gives back.
    fn build(
        &mut self,
        lamps: &mut Vec<Lamp>,
        solids: &mut Stops,
        sounds: &mut Vec<(&'static str, Vec3)>,
    ) -> EngineResult<Mesh> {
        let walls = self.culverts(solids)?;
        self.kerbs(walls, solids)?;
        self.lumps(walls)?;
        for b in &self.lava.run.bridges {
            self.bridge(b.at_m, b.width_m, solids)?;
        }
        let mut melt = self.melt()?;
        if let Some(lip) = self.lava.run.lip {
            self.pour(&mut melt, Vec3::from_array(lip), lamps)?;
        }
        self.lights(walls, lamps, sounds);
        Ok(melt)
    }

    fn spot(&self, down_m: f32) -> Spot {
        let (at, [x, z]) = self.lava.at(down_m);
        Spot {
            at: Vec3::from_array(at) - self.foot,
            down: Vec3::new(x, 0., z),
            across: Vec3::new(z, 0., -x),
        }
    }

    /// The next stretch of a line `off` metres from the middle, `long` metres
    /// as it is walked there: round the inside of a bend that is far less of
    /// the run's own length than round the outside.
    fn stretch(&self, off: f32, from_m: f32, long: f32, to_m: f32) -> Option<Stretch> {
        let point = |d: f32| {
            let s = self.spot(d);
            s.at + s.across * off
        };
        let a = point(from_m);
        let mut end = from_m;
        while end < to_m {
            end += 0.05;
            let b = point(end);
            if a.distance(b) >= long {
                let down = (b - a).normalize();
                return Some(Stretch {
                    mid: (a + b) * 0.5,
                    down,
                    across: Y.cross(down),
                    end,
                });
            }
        }
        None
    }

    fn bends(&self, from_m: f32) -> bool {
        let first = self.spot(from_m).down;
        [0.5, 1., 1.6]
            .iter()
            .any(|d| first.dot(self.spot(from_m + d).down) < 0.999)
    }

    fn half(&self) -> f32 {
        self.lava.run.width_m * 0.5
    }

    /// A box that stops walkers, `h` across, up and down the flow.
    fn stop(&self, solids: &mut Stops, at: Vec3, down: Vec3, h: Vec3) {
        let p = self.foot + at;
        solids.push((
            Place::new(p.x, p.y, p.z).with_yaw_deg(flat::yaw_of(down)),
            h,
        ));
    }

    /// Whether the hall is open over the run here, well above a culvert.
    fn in_hall(&self, down_m: f32) -> bool {
        let p = self.foot + self.spot(down_m).at + Y * 2.6;
        self.w.open(p.to_array()) > 0.
    }

    /// Where the run comes out of a wall and goes into one: its stretch in
    /// the hall. Each of these mouths gets jambs, a lintel and bars.
    fn culverts(&mut self, solids: &mut Stops) -> EngineResult<[f32; 2]> {
        let long = self.lava.length_m();
        let steps = (long / 0.25) as usize;
        let open: Vec<f32> = (0..=steps)
            .map(|i| i as f32 * 0.25)
            .filter(|d| self.in_hall(*d))
            .collect();
        let (Some(&from), Some(&to)) = (open.first(), open.last()) else {
            return Err(bad(format!(
                "lava {} runs through no hall",
                self.lava.run.id
            )));
        };
        if from > 0.5 {
            self.mouth(from, 1., solids)?;
        }
        if to < long - 0.5 {
            self.mouth(to, -1., solids)?;
        }
        Ok([from, to])
    }

    /// The barred mouth in the wall at `down_m`; `into` is the way of the
    /// hall along the flow.
    fn mouth(&mut self, down_m: f32, into: f32, solids: &mut Stops) -> EngineResult<()> {
        let s = self.spot(down_m);
        let out = s.down * into;
        let axes = [s.across, Y, out];
        let face = s.at + out * 0.1;
        let half = self.half();
        let dark = rgb(205, 198, 192);
        for side in BOTH {
            // Two stones to a jamb, the upper one a little behind the lower.
            for (y, h, back) in [(-0.35, 0.85, 0.), (0.9, 0.42, 0.07)] {
                let at = face + s.across * side * (half + 0.62) + Y * y - out * back;
                block(
                    &mut self.stone,
                    at,
                    axes,
                    Vec3::new(0.72, h, 0.62),
                    dark,
                    HEAVY,
                    &mut self.rng,
                )?;
            }
        }
        let lintel = face + Y * (CULVERT_HIGH_M + 0.62);
        block(
            &mut self.stone,
            lintel,
            axes,
            Vec3::new(half + 1.5, 0.46, 0.7),
            rgb(228, 218, 210),
            HEAVY,
            &mut self.rng,
        )?;
        // An iron band across it, and bars down into the melt.
        let band = lintel + out * 0.72 - Y * 0.2;
        add_turned_box(
            &mut self.iron,
            band,
            axes,
            Vec3::new(half + 1.3, 0.1, 0.05),
            iron(),
        )?;
        let bars = (half * 2. / 0.42).round() as usize;
        for i in 0..=bars {
            let x = (i as f32 / bars as f32 * 2. - 1.) * (half - 0.05);
            let at = face + s.across * x + out * 0.35 + Y * (CULVERT_HIGH_M * 0.5 - 0.35);
            add_turned_box(
                &mut self.iron,
                at,
                axes,
                Vec3::new(0.055, CULVERT_HIGH_M * 0.5 + 0.55, 0.055),
                iron(),
            )?;
        }
        let bar = face + out * 0.35 + Y * 0.42;
        add_turned_box(
            &mut self.iron,
            bar,
            axes,
            Vec3::new(half + 0.1, 0.07, 0.075),
            iron(),
        )?;
        self.stop(
            solids,
            face + Y * 0.6,
            s.down,
            Vec3::new(half + 1.3, 1.6, 0.6),
        );
        Ok(())
    }

    /// Stones along both sides, bound by an iron edge over the melt.
    fn kerbs(&mut self, [from, to]: [f32; 2], solids: &mut Stops) -> EngineResult<()> {
        for side in BOTH {
            let mut d = from.max(0.05);
            let mut laid = 0;
            loop {
                // Round a bend the stones are short, or they part from the edge.
                let long = self.rng.range(if self.bends(d) {
                    [0.45, 0.7]
                } else {
                    [0.85, 1.6]
                });
                let Some(s) = self.stretch(side * (self.half() + KERB_M * 0.5), d, long, to) else {
                    break;
                };
                let axes = [s.across, Y, s.down];
                let wide = KERB_M * 0.5 * self.rng.range([0.9, 1.04]);
                // No two near each other as high: they crowd inside a bend.
                let top = KERB_HIGH_M
                    * (0.72 + 0.065 * (laid * 3 % 7) as f32 + self.rng.range([0., 0.02]));
                laid += 1;
                let deep = LAVA_UNDER_M + self.rng.range([0.45, 0.62]);
                let mid = s.mid + Y * (top - deep) * 0.5;
                let shade = self.rng.range([0.78, 1.12]);
                let color = Color::rgb01(0.82 * shade, 0.78 * shade, 0.75 * shade)?;
                let h = Vec3::new(wide, (top + deep) * 0.5, long * 0.5 + 0.004);
                block(&mut self.stone, mid, axes, h, color, HEAVY, &mut self.rng)?;
                self.stop(solids, mid, s.down, h);
                d = s.end;
            }
            self.edge(side, [from, to])?;
        }
        Ok(())
    }

    /// The iron that holds the kerb's inner edge, in lengths with a bolt at
    /// either end; here and there one has gone.
    fn edge(&mut self, side: f32, [from, to]: [f32; 2]) -> EngineResult<()> {
        let mut d = from + 0.4;
        let end_m = to - 0.1;
        loop {
            let long = if self.bends(d) { 0.45 } else { 1.5 };
            let Some(s) = self.stretch(side * (self.half() + 0.02), d, long, end_m) else {
                return Ok(());
            };
            d = s.end;
            if self.rng.chance(0.86) {
                let axes = [s.across, Y, s.down];
                let at = s.mid + Y * (KERB_HIGH_M * self.rng.range([0.55, 0.7]));
                add_turned_box(
                    &mut self.iron,
                    at,
                    axes,
                    Vec3::new(0.055, 0.2, long * 0.5 - 0.03),
                    iron(),
                )?;
                for end in BOTH {
                    let bolt =
                        at + s.down * end * (long * 0.5 - 0.14) - s.across * side * 0.06 + Y * 0.05;
                    add_turned_box(
                        &mut self.iron,
                        bolt,
                        axes,
                        Vec3::new(0.035, 0.05, 0.05),
                        gold(),
                    )?;
                }
            }
        }
    }

    /// Slag that froze to the edge, and what was raked out onto the floor.
    fn lumps(&mut self, [from, to]: [f32; 2]) -> EngineResult<()> {
        let mut d = from + 0.8;
        while d < to - 0.8 {
            let s = self.spot(d);
            let side = if self.rng.chance(0.5) { 1. } else { -1. };
            let heap = self.rng.chance(0.2);
            let (off, low, n) = if heap {
                (self.half() + KERB_M + 0.45, 0.02, self.rng.count([5, 9]))
            } else {
                (self.half() - 0.08, -LAVA_UNDER_M, self.rng.count([1, 3]))
            };
            for _ in 0..n {
                let size = if heap {
                    self.rng.range([0.09, 0.26])
                } else {
                    self.rng.range([0.12, 0.3])
                };
                let spread = if heap { 0.42 } else { 0.12 };
                let at = s.at
                    + s.across * side * (off + self.rng.range([-spread, spread]))
                    + s.down * self.rng.range([-0.6, 0.6])
                    + Y * (low + size * 0.25);
                let turn = Quat::from_euler(
                    engine::glam::EulerRot::YXZ,
                    self.rng.range([0., TAU]),
                    self.rng.range([-0.5, 0.5]),
                    self.rng.range([-0.5, 0.5]),
                );
                let axes = [X, Y, Z].map(|a| turn * a);
                let h = Vec3::new(
                    size,
                    size * self.rng.range([0.5, 0.8]),
                    size * self.rng.range([0.6, 1.1]),
                );
                let grey = self.rng.range([0.12, 0.2]);
                let rust = self.rng.range([0.85, 1.0]);
                block(
                    &mut self.slag,
                    at,
                    axes,
                    h,
                    Color::rgb01(grey, grey * rust, grey * rust * 0.95)?,
                    super::hewn::SPLIT,
                    &mut self.rng,
                )?;
            }
            d += self.rng.range([1.1, 3.0]);
        }
        Ok(())
    }

    /// Three slabs side by side over the run, a step up at either end and a
    /// rail along either side.
    fn bridge(&mut self, down_m: f32, wide: f32, solids: &mut Stops) -> EngineResult<()> {
        let s = self.spot(down_m);
        let axes = [s.down, Y, s.across];
        let reach = self.half() + KERB_M + 0.25;
        for i in 0..3 {
            let x = (i as f32 - 1.) * wide / 3.;
            let shade = self.rng.range([0.9, 1.1]);
            let h = Vec3::new(
                wide / 6. - 0.03,
                0.25,
                reach + self.rng.range([-0.05, 0.05]),
            );
            let at = s.at + s.down * x + Y * (BRIDGE_HIGH_M - 0.25 - self.rng.range([0., 0.02]));
            block(
                &mut self.stone,
                at,
                axes,
                h,
                Color::rgb01(0.88 * shade, 0.85 * shade, 0.82 * shade)?,
                HEAVY,
                &mut self.rng,
            )?;
        }
        let deck = s.at + Y * (BRIDGE_HIGH_M - 0.25);
        self.stop(solids, deck, s.across, Vec3::new(wide * 0.5, 0.25, reach));
        for end in BOTH {
            let step = s.at + s.across * end * (reach + 0.24) - Y * 0.08;
            let h = Vec3::new(wide * 0.5 - 0.1, 0.25, 0.27);
            block(
                &mut self.stone,
                step,
                axes,
                h,
                rgb(205, 198, 192),
                HEAVY,
                &mut self.rng,
            )?;
            self.stop(solids, step, s.across, h);
        }
        for side in BOTH {
            let edge = s.at + s.down * side * (wide * 0.5 - 0.16) + Y * BRIDGE_HIGH_M;
            for (y, thick) in [(0.94, 0.06), (0.5, 0.04)] {
                add_turned_box(
                    &mut self.iron,
                    edge + Y * y,
                    axes,
                    Vec3::new(thick, thick, reach - 0.1),
                    iron(),
                )?;
            }
            for i in 0..4 {
                let z = (i as f32 / 1.5 - 1.) * (reach - 0.25);
                let post = edge + s.across * z;
                add_turned_box(
                    &mut self.iron,
                    post + Y * 0.48,
                    axes,
                    Vec3::new(0.085, 0.55, 0.085),
                    iron(),
                )?;
                add_turned_box(
                    &mut self.iron,
                    post + Y * 1.06,
                    axes,
                    Vec3::new(0.12, 0.07, 0.12),
                    gold(),
                )?;
            }
            self.stop(
                solids,
                edge + Y * 0.5,
                s.across,
                Vec3::new(0.1, 0.5, reach - 0.1),
            );
        }
        Ok(())
    }

    /// The melt in its bed, hottest where it comes in.
    fn melt(&self) -> EngineResult<Mesh> {
        const ACROSS: usize = 6;
        let (long, half) = (self.lava.length_m(), self.half());
        let rows = (long / 0.7).ceil() as usize;
        let mut m = Mesh::new();
        let mut sheet = vec![];
        for i in 0..=rows {
            let d = long * i as f32 / rows as f32;
            let s = self.spot(d);
            let heat = 1. - 0.3 * d / long;
            let row = (0..=ACROSS)
                .map(|k| {
                    let c = (k as f32 / ACROSS as f32 * 2. - 1.) * (half + UNDER_M);
                    let bank = (c.abs() / half).min(1.);
                    let at = s.at + s.across * c - Y * LAVA_UNDER_M;
                    put(
                        &mut m,
                        at,
                        Vec2::new(c, d),
                        [heat, bank, RUNS_MPS * (1. - 0.7 * bank * bank)],
                    )
                })
                .collect::<EngineResult<Vec<_>>>()?;
            sheet.push(row);
        }
        quads(&mut m, &sheet)?;
        Ok(m)
    }

    /// The stream from the iron lip down into the head of the run.
    fn pour(&mut self, m: &mut Mesh, lip: Vec3, lamps: &mut Vec<Lamp>) -> EngineResult<()> {
        let from = lip - self.foot;
        let to = self.spot(0.35).at - Y * LAVA_UNDER_M;
        let out = Vec3::new(to.x - from.x, 0., to.z - from.z).normalize_or(Z);
        let side = Y.cross(out);
        let wide = self.half() * 0.46;
        let rng = &mut self.rng;
        Stream {
            from,
            to,
            wide,
            behind: &[1.7, 0.9, 0.25],
        }
        .draw(m, || rng.range([0.95, 1.05]))?;
        let axes = [side, Y, out];
        let trough = from - out * 1.0 - Y * 0.24;
        add_turned_box(
            &mut self.iron,
            trough,
            axes,
            Vec3::new(wide + 0.22, 0.12, 1.12),
            iron(),
        )?;
        for k in BOTH {
            let wall = trough + side * k * (wide + 0.15) + Y * 0.22;
            add_turned_box(
                &mut self.iron,
                wall,
                axes,
                Vec3::new(0.09, 0.2, 1.2),
                iron(),
            )?;
            // Straps that carry it.
            let foot = trough + side * k * (wide + 0.02) - out * 0.75;
            beam(
                &mut self.iron,
                foot - Y * 0.9,
                foot + out * 1.2,
                0.07,
                gold(),
            )?;
        }
        lamps.push(Lamp::point(
            self.foot + from.lerp(to, 0.55) + out * 0.9,
            light(),
            6.,
            12.,
        ));
        Ok(())
    }

    fn lights(
        &self,
        [from, to]: [f32; 2],
        lamps: &mut Vec<Lamp>,
        sounds: &mut Vec<(&'static str, Vec3)>,
    ) {
        let along = |every: f32| {
            let n = ((to - from) / every).ceil().max(1.) as usize;
            (0..n).map(move |i| from + (to - from) * (i as f32 + 0.5) / n as f32)
        };
        for d in along(LAMP_EVERY_M) {
            lamps.push(Lamp::point(
                self.foot + self.spot(d).at + Y * 1.0,
                light(),
                3.2,
                9.,
            ));
        }
        for d in along(SOUND_EVERY_M) {
            sounds.push(("lava", self.foot + self.spot(d).at));
        }
    }

    fn publish(mut self, at: Place, batches: &mut Batch) -> EngineResult<()> {
        super::hewn::stone_of("forge_basalt", 2.6, &mut self.stone)?;
        if self.slag.face_count() > 0 {
            finish::pitted_iron()?.apply_triplanar(&mut self.slag)?;
        }
        weather::metal().apply_scaled(&mut self.iron, 1.6)?;
        for mesh in [self.stone, self.slag, self.iron] {
            if mesh.face_count() > 0 {
                batches.push((mesh.prepare(), vec![at]));
            }
        }
        Ok(())
    }
}

/// Every run of a warren, looked through for two faces in one plane.
#[cfg(test)]
pub(super) fn no_face_flickers(w: &Warren) {
    for (k, lava) in w.lava().iter().enumerate() {
        let mut bed = Bed::new(w, lava, k as u64);
        let melt = bed.build(&mut vec![], &mut vec![], &mut vec![]).unwrap();
        let mut check = engine::zfight::ZFightCheck::new();
        for (name, mesh) in [
            ("stone", &bed.stone),
            ("iron", &bed.iron),
            ("slag", &bed.slag),
            ("melt", &melt),
        ] {
            check.add(format!("{} {name}", lava.run.id), mesh, Place::default());
        }
        let found = check.run();
        // (A sliver where iron and a chipped stone meet may stay.)
        assert!(
            found.spots(2.).iter().all(|s| s.area < 0.05),
            "{}",
            found.summary(9)
        );
    }
}
