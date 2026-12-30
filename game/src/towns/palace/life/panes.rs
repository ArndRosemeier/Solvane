//! People who are only a picture, in the glass of the house. Each is a flat
//! sheet just before a pane with a drawing on it that walks (`ghost.wgsl`).
//! Ada (`ada`) goes with whoever walks along the glass, each player's own; the
//! others go by the world's clock.
//!
//! The drawings are drawn, not filmed: the game's own people, projected flat,
//! made a dark cut-out with a face like a smudge, and one wants the lace. So a
//! few poses are drawn in full and the shader bends them as they walk. In a
//! skirt to the floor that is all there is to a walk, and the feet that do
//! show are placed by the way walked. How they are made:
//! calibration/thirteenth_hour/ghosts/README.md.
use super::*;
use engine::mesh::AlbedoMap;
use std::f32::consts::{PI, TAU};

mod ada;
mod runs;
use ada::{Ada, Pose};
use runs::{runs, Run, OFF};

/// Metres walked while one foot goes round once: Ada, Ada running, the footman.
const STRIDE_WALK: f32 = 0.96;
const STRIDE_RUN: f32 = 2.3;
const STRIDE_MAN: f32 = 1.3;
/// Ada is a little larger than life: the rails are up to a grown woman's
/// shoulders, and one wants to see more of her than her head.
const LARGER: f32 = 1.1;
/// The couple in the clock room, and Ada at supper, are thrown on the glass as
/// by a lamp: the rooms are so large that nobody would see them otherwise.
const THROWN: f32 = 2.;
/// From here on nobody can make a figure out (m).
const SEEN_M: f32 = 110.;
/// Where fights go on she stays away; in the crown he still waits for her.
const NOT_HERS: [&str; 8] = ["pantry", "roses", "dressing", "index", "storm", "winter", "drum", "crown"];
/// The long wall of the footman, and the lady he has to let by.
const SERVICE: &str = "rotunda-linen";
/// The rail a cat finds wide enough, over the floor (m).
const RAIL: f32 = 1.296;

/// Who is on a sheet, as the shader counts them.
#[derive(Clone, Copy)]
enum Who {
    Dress = 0,
    Footman = 1,
    Dancers = 2,
    Cat = 3,
    Frost = 4,
}

/// The sheets, in the order they come into the world.
const ADA: usize = 0;
const FROST: usize = 1;
const FOOTMAN: usize = 2;
const LADY: usize = 3;
const DANCERS: usize = 4;
const CAT: usize = 5;

/// What the shader is told of one figure.
#[derive(Clone, Copy)]
struct Look {
    who: Who,
    /// The drawing, the next one, and how far it has turned into that.
    drawn: [f32; 3],
    width: f32,
    steps: f32,
    walk: f32,
    run: f32,
    there: f32,
    /// Between these places along the run there is glass.
    seen: [f32; 2],
    grown: [f32; 2],
    size: f32,
}

impl Look {
    fn of(who: Who, drawing: usize, seen: [f32; 2]) -> Self {
        let drawn = [drawing as f32, 0., 0.];
        Self { who, drawn, width: 1., steps: 0., walk: 1., run: 0., there: 1., seen, grown: [0.; 2], size: 1. }
    }
}

pub(super) struct Panes {
    cast: Cast,
    origin: Vec3,
    runs: Vec<Run>,
    /// Those Ada may be in, by their number in `runs`; none once she is upstairs.
    ada: Ada,
    /// The walls of the others: the footman's, the dancers', the cat's, and
    /// the one in the crown.
    service: Run,
    waltz: Run,
    perch: Run,
    supper: Run,
    /// The middle of the crown.
    table: Vec3,
    looks: Vec<CustomMaterial>,
    materials: Vec<CustomMaterialId>,
    shown: Vec<bool>,
}

/// A sheet `x` to each side and from `y` to `top`, seen from both.
fn sheet(x: f32, y: f32, top: f32, drawings: &AlbedoMap) -> EngineResult<PreparedMesh> {
    let mut m = Mesh::new();
    let mut ids = vec![];
    for p in [Vec2::new(-x, y), Vec2::new(x, y), Vec2::new(x, top), Vec2::new(-x, top)] {
        let id = m.add_point(p.extend(0.))?;
        m.set_point_uv(id, p.to_array())?;
        ids.push(id);
    }
    m.add_face(&ids)?;
    ids.reverse();
    m.add_face(&ids)?;
    m.set_albedo_map(drawings.clone())?;
    Ok(m.prepare())
}

/// The lines and the bodies (tools/palace/ghosts.py), laid together.
fn drawings() -> EngineResult<AlbedoMap> {
    let read = |file: &str| {
        let path = crate::pockets::props_dir().join("palace_glass").join(file);
        let image = image::open(&path);
        image.map_err(|e| EngineError::InvalidValue(format!("{}: {e}", path.display())))
    };
    let lines = read("lines.jpg")?.into_luma8();
    let (width, height) = lines.dimensions();
    let bodies = read("bodies.png")?.into_rgb8();
    if bodies.dimensions() != (width / 4, height / 4) {
        return Err(EngineError::InvalidValue("palace_glass: the bodies are not a quarter of the lines".into()));
    }
    let bodies = image::imageops::resize(&bodies, width, height, image::imageops::FilterType::Triangle);
    let rgba: Vec<u8> = lines.pixels().zip(bodies.pixels()).flat_map(|(l, b)| [l[0], b[0], b[2], b[1]]).collect();
    Ok(AlbedoMap { width, height, rgba: rgba.into() })
}

/// The figures' shader.
fn ghost() -> CustomMaterial {
    let strides = format!(
        "const STRIDE_WALK: f32 = {STRIDE_WALK:?};\nconst STRIDE_RUN: f32 = {STRIDE_RUN:?};\nconst STRIDE_MAN: f32 = {STRIDE_MAN:?};\n"
    );
    CustomMaterial::new("Palace glass", strides + include_str!("panes/ghost.wgsl")).see_through()
}

/// The longest glass wall of a room or a bridge on that side.
fn wall(house: &Palace, room: &str, inward: Vec3) -> EngineResult<Run> {
    let mut all: Vec<Run> = runs(house).into_iter().filter(|r| r.place == room && r.inward == inward).collect();
    all.sort_by(|a, b| a.len.total_cmp(&b.len).then(a.a.x.total_cmp(&b.a.x)));
    all.pop().ok_or_else(|| EngineError::InvalidValue(format!("palace: no glass wall {room} towards {inward}")))
}

impl Panes {
    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let look = ghost();
        look.check()?;
        let drawings = drawings()?;
        let mut cast = Cast::default();
        for (x, y, top) in [(1.7, -0.25, 2.8), (0.5, -0.5, 0.5), (1.5, -0.125, 2.125), (1.5, -0.125, 2.125), (1.5 * THROWN, -0.125 * THROWN, 2.125 * THROWN), (0.5, -0.25, 0.75)] {
            cast.add(sheet(x, y, top, &drawings)?, Place::new(house.origin.x, house.origin.y, house.origin.z));
        }
        let service = wall(house, SERVICE, -Z)?;
        let theirs = |r: &Run| NOT_HERS.contains(&r.place.as_str()) || r.place == SERVICE && r.inward == service.inward;
        Ok(Self {
            origin: house.origin,
            runs: runs(house).into_iter().filter(|r| !theirs(r)).collect(),
            ada: Ada::default(),
            service,
            waltz: wall(house, "clock", -X)?,
            perch: wall(house, "rotunda", Z)?,
            supper: wall(house, "crown", X)?,
            table: house.decks["crown"].center,
            looks: vec![look; cast.ready.len()],
            materials: vec![],
            shown: vec![true; cast.ready.len()],
            cast,
        })
    }

    /// Puts a figure on its wall, or takes it out of sight.
    fn draw(&mut self, world: &mut World, k: usize, at: Option<(Place, f32, Look)>, see: &Seen<'_>) -> EngineResult<()> {
        let at = at
            .map(|(mut place, s, look)| {
                place.position += self.origin;
                (place, s, look)
            })
            .filter(|(place, _, look)| look.there > 0.01 && place.position.distance(see.eye) < SEEN_M);
        if at.is_some() != self.shown[k] {
            self.shown[k] = at.is_some();
            self.cast.show(world, k, at.is_some())?;
        }
        let Some((place, s, look)) = at else { return Ok(()) };
        self.cast.put(world, k, place)?;
        let [a, b, mix] = look.drawn;
        let params = [
            [a, b, mix, look.width],
            [look.steps, look.walk, look.run, look.there],
            [look.seen[0] - s, look.seen[1] - s, see.daylight, look.who as u32 as f32],
            [look.grown[0], look.grown[1], look.size, 0.],
        ];
        for (i, value) in params.into_iter().enumerate() {
            world.set_material_param(self.materials[k], i, value)?;
        }
        Ok(())
    }

    fn ada(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        if see.who.done(FINALE) {
            // She has come to supper: the candle throws her on the glass
            // beside his seat. She has no eyes for anybody else.
            let s = self.supper.of(self.table + SUPPER).0;
            let look = Look { walk: 0., there: 0.85, size: THROWN, ..Look::of(Who::Dress, Pose::Sit as usize, [0., self.supper.len]) };
            self.draw(world, ADA, Some((self.supper.stand(s, 0., OFF), s, look)), see)?;
            return self.draw(world, FROST, None, see);
        }
        let feet = see.who.feet.map(|p| p - self.origin);
        self.ada.step(&self.runs, see.dt, feet, see.eye - self.origin);
        let ada = &self.ada;
        if let (true, Some(k)) = (ada.touched, ada.run) {
            // A finger on the rim of a glass, hardly to be heard.
            see.heard.push(("glass_rim", self.origin + self.runs[k].stand(ada.s, ada::PALM.y, 0.).position));
        }
        let at = ada.run.map(|k| {
            let run = &self.runs[k];
            let look = Look {
                drawn: [ada.from as usize as f32, ada.to as usize as f32, ada.mix],
                width: ada.width(),
                steps: ada.steps,
                walk: ada.gait(),
                run: 1.,
                there: ada.there,
                size: LARGER,
                ..Look::of(Who::Dress, 0, ada.seen(run))
            };
            (run.stand(ada.s, 0., OFF), ada.s, look)
        });
        let frost = ada.frost;
        let cold = (frost.grown > 0.).then(|| {
            let run = &self.runs[frost.run];
            let look = Look { grown: [frost.grown, frost.left], ..Look::of(Who::Frost, 10, [0., run.len]) };
            // (Behind her hand, before the pane.)
            (run.stand(frost.s, ada::PALM.y, OFF * 0.5), frost.s, look)
        });
        self.draw(world, ADA, at, see)?;
        self.draw(world, FROST, cold, see)
    }

    /// Those who go on by the clock.
    fn others(&mut self, world: &mut World, see: &Seen<'_>) -> EngineResult<()> {
        let now = see.now.seconds;
        let len = self.service.len;
        let glass = [0., len];
        let man = pacing(now, 0.85, len, STRIDE_MAN);
        let lady = pacing(now + 31., 0.5, len, STRIDE_WALK);
        // There is no room for two in a pane: he turns his edge to her.
        let room = engine::rng::smoothstep(0.35, 1.3, (man.s - lady.s).abs());
        let look = Look { width: man.width * room.max(0.03), steps: man.steps, ..Look::of(Who::Footman, 5, glass) };
        self.draw(world, FOOTMAN, Some((self.service.stand(man.s, 0., OFF), man.s, look)), see)?;
        // (She is drawn going the other way.)
        let look = Look { width: -lady.width, steps: lady.steps, ..Look::of(Who::Dress, 6, glass) };
        self.draw(world, LADY, Some((self.service.stand(lady.s, 0., OFF * 1.4), lady.s, look)), see)?;

        let half = self.waltz.len * 0.5;
        let s = half + (half - 3.2) * (now * f64::from(TAU) / 53.).sin() as f32;
        let look = waltz(now, [0., self.waltz.len]);
        self.draw(world, DANCERS, Some((self.waltz.stand(s, 0., OFF), s, look)), see)?;

        let s = self.perch.len * 0.36;
        let look = Look { drawn: cat(now), ..Look::of(Who::Cat, 14, [0., self.perch.len]) };
        // (Before the rail it lies on, or its tail would hang behind it.)
        self.draw(world, CAT, Some((self.perch.stand(s, RAIL, 0.095), s, look)), see)
    }
}

/// Where Ada sits after the finale, from the middle of the crown: a little
/// beside his seat as one sees him over the table.
const SUPPER: Vec3 = Vec3::new(0., 0., -0.9);

struct Pacing {
    s: f32,
    width: f32,
    steps: f32,
}

/// Up and down a wall for ever, and round on the spot at its ends.
fn pacing(now: f64, pace: f64, len: f32, stride: f32) -> Pacing {
    const END: f32 = 1.4;
    let way = f64::from(len - 2. * END);
    let gone = now * pace;
    let on = gone.rem_euclid(2. * way);
    let back = on > way;
    let s = if back { 2. * way - on } else { on } as f32;
    // Seconds from the nearest turn.
    let turn = (on.min((on - way).abs()).min(2. * way - on) / pace) as f32;
    let width = (turn / 0.4).min(1.) * PI * 0.5;
    Pacing {
        s: END + s,
        width: if back { -width.sin() } else { width.sin() },
        steps: (gone / f64::from(stride)).rem_euclid(1.) as f32,
    }
}

/// Four drawings from four sides, turning like the pages of a book: one round
/// in two bars.
fn waltz(now: f64, glass: [f32; 2]) -> Look {
    const BAR_S: f64 = 2.1;
    const SIDES: [f32; 4] = [7., 8., 107., 9.];
    let round = (now / (2. * BAR_S)).rem_euclid(1.) as f32 * 4.;
    let (k, part) = (round as usize % 4, round.fract());
    // Half of the time it stands almost square, then the next one takes over.
    let mix = ((part - 0.62) / 0.38).clamp(0., 1.);
    Look {
        drawn: [SIDES[k], SIDES[(k + 1) % 4], mix],
        width: 1. - 0.3 * (part * TAU - 0.81 * TAU).cos().max(0.).powi(2),
        steps: (now / BAR_S).rem_euclid(2.) as f32,
        size: THROWN,
        ..Look::of(Who::Dancers, 0, glass)
    }
}

/// Asleep, a good stretch, a look about, asleep.
fn cat(now: f64) -> [f32; 3] {
    const DAY: [(f32, f32); 3] = [(14., 42.), (15., 5.), (11., 17.)];
    let mut t = now.rem_euclid(DAY.iter().map(|d| f64::from(d.1)).sum()) as f32;
    for (i, (drawing, takes)) in DAY.into_iter().enumerate() {
        if t < takes {
            let next = DAY[(i + 1) % 3].0;
            return [drawing, next, ((t - takes + 0.8) / 0.8).max(0.)];
        }
        t -= takes;
    }
    [14., 14., 0.]
}

impl Part for Panes {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        let all = self.cast.enter(world, 1)?;
        if let Some(look) = self.looks.pop() {
            let id = world.add_material(look)?;
            let sheet = self.cast.id(self.materials.len());
            self.materials.push(id);
            world.set_custom_material(sheet, id)?;
            world.set_casts_shadow(sheet, false)?;
        }
        Ok(all && self.looks.is_empty())
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        self.ada(world, see)?;
        self.others(world, see)
    }

    fn indoors(&self) -> Option<Vec<EntityId>> {
        Some(self.cast.all().collect())
    }

    fn leave(&mut self, world: &mut World) {
        self.cast.leave(world);
    }
}

#[cfg(test)]
mod tests;
