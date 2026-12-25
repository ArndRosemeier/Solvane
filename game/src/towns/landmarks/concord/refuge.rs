//! Looking south the sight is on the left. Cross to the paired forks on
//! the right and follow the lamps down five returns to the flooded dial.
use super::*;
use crate::land::add_cylinder;
use std::f32::consts::TAU;

mod instruments;

// In the inspection pier's frame, Y is metres above the waterline.
const ROOM: f32 = 3.;
const FLIGHTS: usize = 5;
const WIDTH: f32 = 3.;
const INNER: f32 = -7.5;
const OUTER: f32 = INNER - FLIGHTS as f32 * WIDTH;
const NORTH: f32 = -17.;
const SOUTH: f32 = -3.;
const TURN: f32 = 4.;
const DOOR: f32 = SOUTH + TURN;
const WINDOW: f32 = 12.;
const BENCH: Vec3 = Vec3::new(12., CLEARANCE, -7.);
const WINDOW_MARK: Vec3 = Vec3::new(-14., ROOM, 5.);
const EYE: f32 = 1.6;
pub(super) const DIAL: Vec3 = Vec3::new(WINDOW_MARK.x, ROOM + 1., 7.6);

fn bearing(mark: Vec3, fire: Vec3, z: f32) -> Vec3 {
    let eye = mark + Vec3::Y * EYE;
    eye.lerp(fire, (z - eye.z) / (fire.z - eye.z))
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn bronze() -> Color {
    rgb(113, 65, 36)
}
fn gold() -> Color {
    rgb(235, 168, 74)
}
fn patina() -> Color {
    rgb(59, 126, 118)
}

pub(super) fn opening(sign: f32) -> [f32; 2] {
    if sign > 0. {
        [LOOKOUT.n, LOOKOUT.s]
    } else {
        [NORTH - TURN, NORTH]
    }
}

// Mutate only via landing. The same rectangles construct and support the turns.
#[derive(Clone, Copy)]
struct Flat {
    w: f32,
    e: f32,
    n: f32,
    s: f32,
    y: f32,
}

const LOOKOUT: Flat = Flat {
    w: HALF,
    e: 18.,
    n: -11.,
    s: 8.,
    y: CLEARANCE,
};
const CHAMBER: Flat = Flat {
    w: OUTER,
    e: INNER,
    n: DOOR,
    s: WINDOW,
    y: ROOM,
};

impl Flat {
    fn contains(self, x: f32, z: f32) -> bool {
        (self.w..=self.e).contains(&x) && (self.n..=self.s).contains(&z)
    }

    fn mid(self) -> Vec3 {
        v((self.w + self.e) * 0.5, self.y, (self.n + self.s) * 0.5)
    }

    fn size(self, h: f32) -> Vec3 {
        v(self.e - self.w, h, self.s - self.n)
    }
}

fn landing(i: usize) -> Flat {
    let edge = INNER - i as f32 * WIDTH;
    let n = if i % 2 == 0 { NORTH - TURN } else { SOUTH };
    Flat {
        w: if i == FLIGHTS { OUTER } else { edge - WIDTH },
        e: if i == 0 { -HALF } else { edge + WIDTH },
        n,
        s: n + TURN,
        y: CLEARANCE - (CLEARANCE - ROOM) * (i as f32 / FLIGHTS as f32),
    }
}

/// Adjacent lanes never overlap in plan. A single walk raster can therefore
/// take a companion to the dial and back without guessing a storey.
fn flight(i: usize) -> (Vec3, Vec3) {
    let x = INNER - WIDTH * (i as f32 + 0.5);
    let (a, b) = if i % 2 == 0 {
        (NORTH, SOUTH)
    } else {
        (SOUTH, NORTH)
    };
    (v(x, landing(i).y, a), v(x, landing(i + 1).y, b))
}

pub(super) fn floor(x: f32, z: f32) -> Option<f32> {
    if LOOKOUT.contains(x, z) {
        return Some(LOOKOUT.y);
    }
    if !(OUTER..=-HALF).contains(&x) || !(NORTH - TURN..=WINDOW).contains(&z) {
        return None;
    }
    if CHAMBER.contains(x, z) && z > DOOR {
        return Some(ROOM);
    }
    if x <= INNER && (NORTH..=SOUTH).contains(&z) {
        let i = (((INNER - x) / WIDTH) as usize).min(FLIGHTS - 1);
        let (a, b) = flight(i);
        return Some(a.lerp(b, (z - a.z) / (b.z - a.z)).y);
    }
    (0..=FLIGHTS)
        .map(landing)
        .find(|p| p.contains(x, z))
        .map(|p| p.y)
}

pub(super) fn build(art: &mut Art, at: Vec3, beacon: Vec3, temple: Vec3) -> EngineResult<()> {
    let mut pier = Section {
        at,
        art,
        stone: Mesh::new(),
        paving: Mesh::new(),
        trim: Mesh::new(),
        glow: Mesh::new(),
    };
    pier.lookout(beacon - at)?;
    pier.staircase()?;
    pier.chamber(temple - at)?;
    pier.stone.set_growth(Growth {
        moss: 0.07,
        lichen: 0.04,
        stains: 0.42,
    })?;
    pier.finish()
}

#[cfg(test)]
fn route() -> Vec<Vec3> {
    let mut path = vec![v(0., CLEARANCE, landing(0).mid().z)];
    for i in 0..FLIGHTS {
        let (a, b) = flight(i);
        path.push(v(a.x, a.y, landing(i).mid().z));
        path.push(a);
        path.push(b);
        path.push(v(b.x, b.y, landing(i + 1).mid().z));
    }
    path.push(v(landing(FLIGHTS).mid().x, ROOM, WINDOW_MARK.z));
    path.push(WINDOW_MARK);
    path.push(v(DIAL.x, ROOM, DIAL.z - 1.3));
    path
}

#[test]
fn inspection_stair_returns_to_the_road_without_lifting_divers() {
    let mut path = route();
    for _ in 0..2 {
        for pair in path.windows(2) {
            for i in 0..=80 {
                let p = pair[0].lerp(pair[1], i as f32 / 80.);
                if p.x < -HALF {
                    let y = floor(p.x, p.z).expect("continuous return");
                    assert!((y - p.y).abs() < 0.001, "step at {p:?}");
                    assert!(y > 0.65);
                }
            }
        }
        path.reverse();
    }
    assert!(path.last().unwrap().distance(DIAL) < 1.8);
    assert_eq!(floor(BENCH.x, BENCH.z), Some(CLEARANCE));
    assert_eq!(floor(OUTER - 0.1, 0.), None);
}

#[cfg(test)]
pub(super) fn check_walk(
    span: Concord,
    towns: &crate::towns::MapTowns,
    cover: &crate::towns::PreparedCover,
) {
    let at = span.refuge();
    let path = route();
    let end = at + *path.last().unwrap();
    let dial = Vec3::from_array(towns.concord_dial().unwrap());
    assert!(end.distance(dial) < 1.8);
    let map = cover.walk.iter().find(|m| m.inside(end.x, end.z)).unwrap();
    for (a, b) in [(at + path[0], end), (end, at + path[0])] {
        let corners = map
            .path([a.x, a.z], [b.x, b.z], 40_000)
            .expect("companion on the stair");
        assert!(corners.len() >= FLIGHTS, "cut across a retaining wall");
    }
    walk(span, towns, cover, at, path);
    for (mark, fire) in [(BENCH, span.beacon), (WINDOW_MARK, span.temple)] {
        let eye = at + mark + Vec3::Y * EYE;
        assert!(!cover.sight.blocks(eye, fire), "blocked sight from {eye:?}");
    }
}

/// Along `path` (measured from `at`) and back again: a floor under every step,
/// head room over it, and nothing that lifts a swimmer up to it.
#[cfg(test)]
pub(super) fn walk(
    span: Concord,
    towns: &crate::towns::MapTowns,
    cover: &crate::towns::PreparedCover,
    at: Vec3,
    mut path: Vec<Vec3>,
) {
    for _ in 0..2 {
        let mut y = at.y + path[0].y;
        for pair in path.windows(2) {
            for i in 0..=80 {
                let p = at + pair[0].lerp(pair[1], i as f32 / 80.);
                let feet = [p.x, y, p.z];
                assert!(
                    (towns.restore_floor(feet) - p.y).abs() < 0.003,
                    "restore {p:?}"
                );
                assert!((towns.body_y(feet, 1.7) - p.y).abs() < 0.003, "walk {p:?}");
                assert!(
                    cover.sight.blocks(p + Vec3::Y * 0.07, p - Vec3::Y * 0.07),
                    "hole {p:?}"
                );
                assert!(
                    !cover.sight.blocks(p + Vec3::Y * 0.32, p + Vec3::Y * 2.),
                    "blocked {p:?}"
                );
                assert!(span.floor([p.x, span.sea, p.z]).is_none());
                y = p.y;
            }
        }
        path.reverse();
    }
}

impl Section<'_> {
    fn masonry(&mut self, p: Vec3, size: Vec3, dye: Color) -> EngineResult<()> {
        self.solid(p, size);
        block(&mut self.stone, p, size, dye)
    }

    fn parapet(&mut self, at: Vec3, dx: f32, dz: f32) -> EngineResult<()> {
        self.masonry(at, v(dx, 1.15, dz), ashlar())?;
        block(
            &mut self.stone,
            at + Vec3::Y * 1.15,
            v(dx + 0.14, 0.16, dz + 0.14),
            coping(),
        )
    }

    fn lookout(&mut self, beacon: Vec3) -> EngineResult<()> {
        let p = LOOKOUT.mid();
        self.masonry(p - Vec3::Y * 1.4, LOOKOUT.size(1.4), coping())?;
        for (dy, grow, h, dye) in [
            (-2.5, 0.25, 0.4, coping()),
            (-2.1, 0.1, 0.7, shadow()),
            (-1.47, 0.64, 0.3, ashlar()),
        ] {
            block(
                &mut self.stone,
                p + Vec3::Y * dy,
                LOOKOUT.size(h) + v(grow, 0., grow),
                dye,
            )?;
        }
        let size = LOOKOUT.size(0.);
        for z in [LOOKOUT.n, LOOKOUT.s] {
            self.parapet(v(p.x, p.y, z), size.x, 0.55)?;
        }
        self.parapet(v(LOOKOUT.e, p.y, p.z), 0.55, size.z)?;
        // A battered ocean footing and four pilasters carry the cornice.
        let bed = v(p.x, -34., p.z);
        self.masonry(bed, v(10., CLEARANCE + 32., 16.8), ashlar())?;
        self.masonry(v(p.x, -6., p.z), v(11.9, 8.3, 18.7), shadow())?;
        for y in [2.3, 3.1, 13., 27.] {
            block(&mut self.stone, v(p.x, y, p.z), v(11.2, 0.6, 18.), coping())?;
        }
        for side in [-1., 1.] {
            for z in [-9.55, 6.55] {
                let base = v(p.x + side * 4.85, 2.3, z);
                self.masonry(base, v(1.38, 27.5, 1.47), ashlar())?;
                block(
                    &mut self.stone,
                    base + Vec3::Y * 26.,
                    v(2., 1.2, 2.1),
                    coping(),
                )?;
            }
        }
        self.sight(beacon)
    }

    fn staircase(&mut self) -> EngineResult<()> {
        for i in 0..=FLIGHTS {
            let pad = landing(i);
            let p = pad.mid();
            self.masonry(v(p.x, -34., p.z), pad.size(34. + p.y), ashlar())?;
            if i == 1 {
                self.parapet(v(pad.e, p.y, p.z), 0.38, TURN)?;
            }
            // The outside end and the high side at each drop. The lowest
            // turn has no end rail: walk directly into the window room.
            if i < FLIGHTS {
                let z = if i % 2 == 0 { pad.n } else { pad.s };
                self.parapet(v(p.x, p.y, z), pad.e - pad.w, 0.42)?;
                self.parapet(v(pad.w, p.y, p.z), 0.38, TURN)?;
                self.flight_steps(i)?;
                self.pilot_lamp(v(pad.w, p.y + 1.31, z), i == 0)?;
            } else {
                self.parapet(v(pad.w, p.y, p.z), 0.42, TURN)?;
            }
        }
        let [n, s] = opening(-1.);
        self.parapet(v((INNER - HALF) * 0.5, CLEARANCE, s), -HALF - INNER, 0.42)?;
        for z in [n, s] {
            Self::fork(&mut self.trim, v(-HALF, CLEARANCE + 1.3, z), Vec3::Z, 0.36)?;
        }
        Ok(())
    }

    fn flight_steps(&mut self, i: usize) -> EngineResult<()> {
        let (a, b) = flight(i);
        // Keep the walker's smooth slope at the midpoint of each worn tread.
        self.rail(a, b, -0.35, WIDTH - 0.04, 0.7, shadow(), true)?;
        const STEPS: usize = 32;
        let run = (SOUTH - NORTH) / STEPS as f32;
        for k in 0..STEPS {
            let p = a.lerp(b, (k as f32 + 0.5) / STEPS as f32);
            let dye = if k % 7 == 1 { ashlar() } else { coping() };
            block(
                &mut self.stone,
                p - Vec3::Y * 0.35,
                v(WIDTH - 0.02, 0.44, run - 0.009),
                dye,
            )?;
        }
        // Leave the return ends free. Above the lower lane the retaining wall
        // reaches all the way up to the neighbouring guard rail.
        let length = SOUTH - NORTH;
        for k in 0..8 {
            let p = a.lerp(b, (k as f32 + 0.5) / 8.);
            self.masonry(
                v(p.x, -34., p.z),
                v(WIDTH, p.y + 33.48, length / 8.),
                ashlar(),
            )?;
            for sign in [-1., 1.] {
                if sign > 0. && i != 0 {
                    continue;
                }
                let x = p.x + sign * WIDTH * 0.5;
                self.masonry(v(x, -3., p.z), v(0.35, p.y + 4.14, length / 8.), shadow())?;
                block(
                    &mut self.stone,
                    v(x, p.y + 1.14, p.z),
                    v(0.42, 0.12, length / 8.),
                    coping(),
                )?;
            }
        }
        for sign in [-1., 1.] {
            let offset = v(sign * (WIDTH * 0.5 - 0.33), 0.94, 0.);
            beam(&mut self.trim, a + offset, b + offset, 0.09, bronze())?;
            for k in 0..=7 {
                let stud = a.lerp(b, k as f32 / 7.) + offset;
                beam(
                    &mut self.trim,
                    stud,
                    stud + Vec3::X * sign * 0.33,
                    0.07,
                    gold(),
                )?;
            }
        }
        Ok(())
    }

    fn chamber(&mut self, temple: Vec3) -> EngineResult<()> {
        let mid = CHAMBER.mid();
        let room = CHAMBER.size(6.);
        self.masonry(v(mid.x, -34., mid.z), CHAMBER.size(35.7), shadow())?;
        // A broad dry ledge on all four sides. The grate keeps the entire wet
        // rectangle out of the walk raster, even with no water material bound.
        let pool = Flat {
            w: DIAL.x - 2.,
            e: DIAL.x + 2.,
            n: DIAL.z - 0.65,
            s: DIAL.z + 2.15,
            y: ROOM,
        };
        // (The landings beside it reach in under the door: the floor's edge lies
        // a finger inside theirs, under the walls.)
        for panel in [
            Flat {
                w: OUTER + 0.02,
                e: pool.w,
                ..CHAMBER
            },
            Flat {
                w: pool.e,
                e: INNER - 0.02,
                ..CHAMBER
            },
            Flat {
                s: pool.n,
                n: DOOR,
                ..pool
            },
            Flat {
                n: pool.s,
                s: WINDOW,
                ..pool
            },
        ] {
            self.masonry(panel.mid() - Vec3::Y * 1.3, panel.size(1.3), ashlar())?;
        }
        self.grate(pool)?;
        for x in [INNER, OUTER] {
            // The walls overhang the pier: each course ends at its own depth below.
            self.masonry(
                v(x, ROOM - 0.3, mid.z),
                v(0.7, room.y + 0.3, room.z),
                shadow(),
            )?;
            for z in [DOOR + 0.8, mid.z, WINDOW - 0.8] {
                self.masonry(v(x, ROOM - 0.46, z), v(1.12, room.y + 0.51, 0.84), ashlar())?;
                for dy in [0., 3.8, 4.12] {
                    block(
                        &mut self.stone,
                        v(x, ROOM + dy, z),
                        v(1.4, 0.28, 1.08),
                        coping(),
                    )?;
                }
            }
        }
        // From the last return the open north door is the width of one lane.
        let north = Flat {
            w: OUTER + WIDTH,
            ..CHAMBER
        };
        self.masonry(
            v(north.mid().x, ROOM, DOOR),
            v(north.e - north.w, room.y, 0.63),
            ashlar(),
        )?;
        let lintel = v(OUTER + WIDTH * 0.5, ROOM + 3., DOOR);
        add_arch(
            &mut self.stone,
            &Mat4::from_translation(lintel),
            v(WIDTH, 3., 0.63),
            coping(),
        )?;
        self.skylight()?;
        self.sea_window(temple)?;
        for x in [OUTER + WIDTH + 0.38, INNER - 1.6] {
            let p = v(x, ROOM + 1.84, DOOR + 0.65);
            block(
                &mut self.trim,
                p - v(0., 0.11, 0.23),
                v(0.55, 0.11, 0.61),
                bronze(),
            )?;
            self.pilot_lamp(p, true)?;
        }
        self.dial(temple)
    }

    fn skylight(&mut self) -> EngineResult<()> {
        let hole = Flat {
            w: DIAL.x - 1.75,
            e: DIAL.x + 1.75,
            n: DIAL.z - 1.75,
            s: DIAL.z + 1.75,
            y: ROOM + 6.,
        };
        for slab in [
            Flat {
                e: hole.w,
                ..CHAMBER
            },
            Flat {
                w: hole.e,
                ..CHAMBER
            },
            Flat {
                n: DOOR,
                s: hole.n,
                ..hole
            },
            Flat {
                n: hole.s,
                s: WINDOW,
                ..hole
            },
        ] {
            self.masonry(slab.mid().with_y(hole.y), slab.size(0.83), ashlar())?;
        }
        // Tie the tide-stained piers into the rim of the light well.
        for (x, rim) in [(OUTER, hole.w), (INNER, hole.e)] {
            for z in [DOOR + 0.8, CHAMBER.mid().z, WINDOW - 0.8] {
                let start = v(x, ROOM + 3.8, z);
                let end = v(rim, hole.y, z);
                beam(&mut self.stone, start, end, 0.46, coping())?;
                beam(
                    &mut self.trim,
                    start - Vec3::Y * 0.24,
                    end - Vec3::Y * 0.24,
                    0.12,
                    bronze(),
                )?;
            }
            beam(
                &mut self.trim,
                v(rim, hole.y, DOOR),
                v(rim, hole.y, WINDOW),
                0.3,
                bronze(),
            )?;
        }
        for i in -3..=3 {
            let z = DIAL.z + i as f32 * 0.5;
            beam(
                &mut self.trim,
                v(hole.w, hole.y, z),
                v(hole.e, hole.y, z),
                0.065,
                patina(),
            )?;
        }
        Ok(())
    }

    fn sea_window(&mut self, temple: Vec3) -> EngineResult<()> {
        let centre = bearing(WINDOW_MARK, temple, WINDOW).with_y(ROOM);
        let half = 2.94;
        for (a, b) in [(OUTER, centre.x - half), (centre.x + half, INNER)] {
            let p = v((a + b) * 0.5, ROOM, WINDOW);
            self.masonry(p - Vec3::Y * 0.3, v(b - a, 6.3, 0.92), ashlar())?;
            block(
                &mut self.stone,
                p - Vec3::Y * 0.36,
                v(b - a + 0.03, 0.91, 1.1),
                shadow(),
            )?;
        }
        self.masonry(centre - Vec3::Y * 0.42, v(half * 2., 1.37, 1.05), coping())?;
        let spring = centre + Vec3::Y * 2.55;
        let arch = Mat4::from_translation(spring);
        add_arch(&mut self.stone, &arch, v(half * 2., 3.45, 0.92), ashlar())?;
        for i in 0..17 {
            let frame = arch
                * Mat4::from_rotation_z(PI * (i as f32 - 8.) / 17.)
                * Mat4::from_translation(Vec3::Y * half);
            add_box(&mut self.stone, &frame, v(0.56, 0.41, 1.26), coping())?;
        }
        for side in [-1., 1.] {
            let jamb = centre + v(side * (half + 0.192), -0.48, 0.);
            block(&mut self.stone, jamb, v(0.4, 3.08, 1.26), coping())?;
        }
        Ok(())
    }

    fn grate(&mut self, pool: Flat) -> EngineResult<()> {
        let p = pool.mid();
        self.solid(p, pool.size(0.82));
        for x in [pool.w, pool.e] {
            block(
                &mut self.trim,
                v(x, ROOM, p.z),
                v(0.12, 0.24, pool.s - pool.n),
                bronze(),
            )?;
        }
        for z in [pool.n, pool.s] {
            block(
                &mut self.trim,
                v(p.x, ROOM, z),
                v(pool.e - pool.w, 0.24, 0.12),
                bronze(),
            )?;
        }
        for i in 1..16 {
            let x = pool.w + (pool.e - pool.w) * i as f32 / 16.;
            block(
                &mut self.trim,
                v(x, ROOM - 0.05, p.z),
                v(0.037, 0.08, pool.s - pool.n),
                patina(),
            )?;
        }
        // A contained surge well under the grate: Engine still water over a
        // floor that shelves from the kerbs to 0.79 m, never a body of water
        // in the terrain simulation.
        let level = self.at.y + ROOM - 0.34;
        let (min, max) = (
            v(pool.w, 0., pool.n) + self.at,
            v(pool.e, 0., pool.s) + self.at,
        );
        let well = StillWater::fill(
            level,
            Vec2::new(min.x, min.z),
            Vec2::new(max.x, max.z),
            0.1,
            |x, z| {
                let edge = (x - min.x).min(max.x - x).min(z - min.z).min(max.z - z);
                Some(level - (edge + 0.04).min(0.79))
            },
        )?;
        self.art.spring(
            Mesh::new(),
            Place {
                position: self.at,
                ..Place::default()
            },
            Vec::new(),
            vec![well],
        );
        Ok(())
    }
}
