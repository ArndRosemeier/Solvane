//! The mended middle. The surge of Year 0 broke three piers and dropped
//! four bays. The Cartels hung goblin iron over the gap: two bow ribs on the
//! old piers, a plank road between them and a fitters' gallery slung below
//! its eastern side, eight metres under the road.
//!
//! In this frame X is across (east positive), Y is metres above the sea and
//! Z runs south from the northern pier that still stands.
use super::*;
use crate::dungeon::landmarks::hewn::{self, Dress, SPLIT};

mod gallery;
mod ruin;
mod works;
pub(super) mod yard;

#[cfg(test)]
pub(super) use gallery::route;
pub(super) use gallery::{floor, STRONGBOX};

/// The bays the iron carries, and the three piers that fell between them.
pub(super) const FROM: usize = 4;
pub(super) const TO: usize = 8;
const GAP: f32 = (TO - FROM) as f32 * BAY;
/// One hanger, one floor beam and one panel of lattice every five metres.
const PANEL: f32 = 5.;
const PANELS: usize = (GAP / PANEL) as usize;
/// The bow ribs stand outside the road and clear of the lamp towers.
const RIB: f32 = 6.85;
const RIB_DEPTH: f32 = 3.;
const SPRINGING: f32 = 25.5;
const CROWN: f32 = CLEARANCE + 29.;
/// The girders along the road are its parapets.
const GIRDER: f32 = 6.18;
const RAIL_TOP: f32 = CLEARANCE + 1.24;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The middle line of a bow rib.
fn bow(z: f32) -> f32 {
    let t = z / (GAP * 0.5) - 1.;
    SPRINGING + (CROWN - SPRINGING) * (1. - t * t)
}

fn brass() -> Color {
    rgb(164, 122, 64)
}
fn copper() -> Color {
    rgb(132, 80, 56)
}
fn verdigris() -> Color {
    rgb(92, 122, 110)
}
fn tarred() -> Color {
    rgb(58, 52, 50)
}

/// No two gangs brought the same iron, and none of it was painted twice.
fn iron(rng: &mut Rng) -> Color {
    const STOCK: [(u8, u8, u8); 9] = [
        (96, 78, 68),
        (104, 80, 66),
        (88, 78, 74),
        (106, 80, 64),
        (116, 76, 56),
        (92, 72, 62),
        (112, 66, 54),
        (84, 80, 80),
        (100, 74, 60),
    ];
    let (r, g, b) = STOCK[rng.count([0, STOCK.len() as u32 - 1]) as usize];
    let k = rng.range([0.86, 1.12]);
    let tone = |c: u8| (c as f32 * k).min(255.) as u8;
    rgb(tone(r), tone(g), tone(b))
}

/// A flat bar from `a` to `b`: `w` across it and `h` through it, each stock a
/// little heavier than the last, so that no two that cross share a plane.
fn bar(m: &mut Mesh, a: Vec3, b: Vec3, w: f32, h: f32, dye: Color) -> EngineResult<()> {
    let stock = m.face_count() / 12;
    let heavier = |size: f32, k: usize| {
        if size < 0.12 {
            size
        } else {
            size + 0.009 * (k % 9) as f32
        }
    };
    let (w, h) = (heavier(w, stock), heavier(h, stock * 4 + 2));
    cut(m, a, b, w, h, dye)
}

/// A bar of exactly this size, where every layer has its own plane.
fn cut(m: &mut Mesh, a: Vec3, b: Vec3, w: f32, h: f32, dye: Color) -> EngineResult<()> {
    let frame = span(a, b, 0.).to_matrix();
    let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|d| frame.transform_vector3(d));
    let half = v(w, h, a.distance(b)) * 0.5;
    crate::dungeon::add_turned_box(m, (a + b) * 0.5, axes, half, dye)
}

/// A rolled joist: two flanges and the web between them.
fn joist(m: &mut Mesh, a: Vec3, b: Vec3, w: f32, h: f32, dye: Color) -> EngineResult<()> {
    let up = span(a, b, 0.).to_matrix().transform_vector3(Vec3::Y);
    let plate = (h * 0.12).max(0.035);
    let lift = up * (h - plate) * 0.5;
    bar(m, a + lift, b + lift, w, plate, dye)?;
    bar(m, a - lift, b - lift, w, plate, dye)?;
    bar(m, a, b, plate, h - plate * 1.6, dye)
}

/// Everything of one material goes in one mesh; small things that no one
/// sees from the shore go in `small` and are drawn near by only.
struct Iron<'a, 'b> {
    s: &'a mut Section<'b>,
    metal: Mesh,
    small: Mesh,
    wood: Mesh,
    rubble: Mesh,
    glow: Mesh,
    /// Where the parapet is whole plate: its side, from and to.
    plated: Vec<(f32, f32, f32)>,
    rng: Rng,
}

pub(super) fn build(art: &mut Art, at: Vec3) -> EngineResult<()> {
    let mut section = Section {
        at,
        art,
        stone: Mesh::new(),
        paving: Mesh::new(),
        trim: Mesh::new(),
        glow: Mesh::new(),
    };
    let mut iron = Iron {
        s: &mut section,
        metal: Mesh::new(),
        small: Mesh::new(),
        wood: Mesh::new(),
        rubble: Mesh::new(),
        glow: Mesh::new(),
        plated: vec![],
        rng: Rng::new(402),
    };
    iron.ruin()?;
    iron.road()?;
    iron.girders()?;
    iron.floor_frame()?;
    iron.bows()?;
    iron.hangers()?;
    iron.wind_bracing()?;
    iron.gallery()?;
    iron.works()?;
    iron.finish()?;
    // The stumps' footings and the southern pier.
    section.stone.set_growth(Growth {
        moss: 0.1,
        lichen: 0.16,
        stains: 0.62,
    })?;
    section.finish()
}

impl Iron<'_, '_> {
    fn finish(mut self) -> EngineResult<()> {
        let maps = texture_layer(MedievalLayer::Iron).material_maps();
        for m in [&mut self.metal, &mut self.small] {
            // The forged layer's pits and roughness over the gangs' own colours.
            m.set_surface_material(SurfaceMaterial {
                roughness: 0.62,
                metallic: 0.42,
                ..SurfaceMaterial::METAL.with_variation(71., 3.5)
            });
            m.set_material_maps(maps.clone())?;
        }
        self.metal.set_growth(Growth {
            moss: 0.,
            lichen: 0.02,
            stains: 0.7,
        })?;
        self.glow.set_surface_material(SurfaceMaterial {
            emission: 2.2,
            ..SurfaceMaterial::DEFAULT
        });
        self.small.append_translated(&self.glow, Vec3::ZERO)?;
        crate::towns::landmarks::limestone(&mut self.rubble)?;
        self.rubble.set_growth(Growth {
            moss: 0.22,
            lichen: 0.16,
            stains: 0.6,
        })?;
        let at = Place {
            position: self.s.at,
            ..Place::default()
        };
        let art = &mut *self.s.art;
        art.add(self.metal, at);
        art.add(self.rubble, at);
        art.fixed(self.small, at, true);
        crate::towns::landmarks::valenport::add_oak(art, self.wood, at)
    }

    /// Cross planks, never two of one age, with iron runners for the carts.
    fn road(&mut self) -> EngineResult<()> {
        self.s
            .solid(v(0., CLEARANCE - 0.7, GAP * 0.5), v(HALF * 2., 0.7, GAP));
        let rng = &mut self.rng;
        let mut z = 0.02;
        while z < GAP - 0.1 {
            let w = rng.range([0.3, 0.52]).min(GAP - z);
            let joint = rng.range([-3.2, 3.2]);
            for (a, b) in [(-HALF + 0.08, joint - 0.012), (joint + 0.012, HALF - 0.08)] {
                let k = rng.range([0.62, 1.1]);
                let grey = rng.range([0.8, 1.15]);
                let dye = rgb(
                    (186. * k) as u8,
                    (178. * k * grey.min(1.05)) as u8,
                    (172. * k * grey) as u8,
                );
                let sunk = rng.range([0.004, 0.03]);
                let twist = rng.range([-0.004, 0.004]);
                let mid = v((a + b) * 0.5, CLEARANCE - sunk - 0.06, z + w * 0.5);
                let axes = [
                    Vec3::X + Vec3::Y * twist,
                    Vec3::Y - Vec3::X * twist,
                    Vec3::Z,
                ];
                crate::dungeon::add_turned_box(
                    &mut self.wood,
                    mid,
                    axes,
                    v(b - a, 0.12, w - 0.022) * 0.5,
                    dye,
                )?;
            }
            z += w;
        }
        // Runner plates, bolted down where there was iron left over.
        for x in [-2.35, 2.35] {
            let mut z = 0.4;
            while z < GAP - 3. {
                let long = rng.range([1.9, 3.4]);
                if rng.chance(0.86) {
                    let turn = rng.range([-0.9, 0.9]);
                    let axes = hewn::axes(turn);
                    let c = v(
                        x + rng.range([-0.05, 0.05]),
                        CLEARANCE + 0.004,
                        z + long * 0.5,
                    );
                    let dye = iron(rng);
                    crate::dungeon::add_turned_box(
                        &mut self.metal,
                        c,
                        axes,
                        v(0.47, 0.012, long * 0.5 - 0.03),
                        dye,
                    )?;
                    for (sx, sz) in [
                        (-0.38, -0.4),
                        (0.38, -0.4),
                        (-0.38, 0.4),
                        (0.38, 0.4),
                        (-0.38, 0.),
                        (0.38, 0.),
                    ] {
                        rivet(
                            &mut self.small,
                            c + v(sx, 0.012, sz * long),
                            Vec3::Y,
                            0.032,
                            tarred(),
                        )?;
                    }
                }
                z += long;
            }
        }
        Ok(())
    }

    /// Riveted parapet girders. Every panel is what the gang had: whole
    /// plate, crossed flats, or a patch over a patch.
    fn girders(&mut self) -> EngineResult<()> {
        for sign in [-1., 1.] {
            let x = GIRDER * sign;
            for i in 0..PANELS * 2 {
                let (a, b) = (i as f32 * 2.5, (i + 1) as f32 * 2.5);
                if gallery::gate(sign, (a + b) * 0.5) {
                    continue;
                }
                let dye = iron(&mut self.rng);
                self.s
                    .solid(v(x, CLEARANCE, (a + b) * 0.5), v(0.42, 1.24, b - a));
                let lip = 0.045 + 0.007 * (i % 2) as f32;
                bar(
                    &mut self.metal,
                    v(x, RAIL_TOP - lip, a),
                    v(x, RAIL_TOP - lip, b),
                    0.4,
                    0.09,
                    dye,
                )?;
                bar(
                    &mut self.metal,
                    v(x, CLEARANCE - 0.1, a),
                    v(x, CLEARANCE - 0.1, b),
                    0.36 + lip * 0.3,
                    0.12,
                    dye,
                )?;
                // A stiffener at each joint.
                bar(
                    &mut self.metal,
                    v(x, CLEARANCE - 0.9, a),
                    v(x, RAIL_TOP - 0.02, a),
                    0.3,
                    0.13,
                    iron(&mut self.rng),
                )?;
                if self.rng.chance(0.62) {
                    self.plated.push((sign, a + 0.3, b - 0.3));
                    self.plate(x, sign, a, b)?;
                } else {
                    let (lo, hi) = (CLEARANCE + 0.04, RAIL_TOP - 0.12);
                    for (k, (p, q)) in [(lo, hi), (hi, lo)].into_iter().enumerate() {
                        let off = 0.03 * (k as f32 * 2. - 1.);
                        for half in 0..2 {
                            let s = a + 1.25 * half as f32 + 0.08;
                            bar(
                                &mut self.metal,
                                v(x + off, p, s),
                                v(x + off, q, s + 1.1),
                                0.045,
                                0.11,
                                dye,
                            )?;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn plate(&mut self, x: f32, sign: f32, a: f32, b: f32) -> EngineResult<()> {
        let (lo, hi) = (CLEARANCE + 0.02, RAIL_TOP - 0.1);
        let mid = v(x, (lo + hi) * 0.5, (a + b) * 0.5);
        let dye = iron(&mut self.rng);
        block(
            &mut self.metal,
            mid.with_y(lo),
            v(0.05, hi - lo, b - a - 0.16),
            dye,
        )?;
        for z in 0..9 {
            for y in [lo + 0.09, hi - 0.07] {
                let p = v(x - sign * 0.026, y, a + 0.24 + z as f32 * 0.25);
                rivet(&mut self.small, p, -Vec3::X * sign, 0.028, tarred())?;
            }
        }
        if self.rng.chance(0.22) {
            // The patch is a different age, and seldom straight.
            let turn = self.rng.range([-0.16, 0.16]);
            let (s, c) = turn.sin_cos();
            let axes = [Vec3::X, v(0., c, s), v(0., -s, c)];
            let size = v(
                0.05,
                self.rng.range([0.24, 0.42]),
                self.rng.range([0.3, 0.8]),
            );
            let dye = if self.rng.chance(0.4) {
                copper()
            } else {
                iron(&mut self.rng)
            };
            let p = mid
                + v(
                    -sign * 0.032,
                    self.rng.range([-0.1, 0.1]),
                    self.rng.range([-0.6, 0.6]),
                );
            crate::dungeon::add_turned_box(&mut self.metal, p, axes, size * v(0.5, 1., 1.), dye)?;
        }
        Ok(())
    }

    /// Floor beams, stringers and the lattice girders below the road: the
    /// ceiling of the gallery and what a passing ship looks up at.
    fn floor_frame(&mut self) -> EngineResult<()> {
        for x in [-4.9, -2.9, -0.95, 0.95, 2.9, 4.9] {
            let dye = iron(&mut self.rng);
            joist(
                &mut self.metal,
                v(x, 31.56, 0.),
                v(x, 31.56, GAP),
                0.26,
                0.5,
                dye,
            )?;
        }
        for i in 0..=PANELS {
            let z = (i as f32 * PANEL).clamp(0.3, GAP - 0.3);
            let dye = iron(&mut self.rng);
            joist(
                &mut self.metal,
                v(-7.37, 30.85, z),
                v(7.37, 30.85, z),
                0.36,
                0.86,
                dye,
            )?;
        }
        for sign in [-1., 1.] {
            let x = sign * 5.362;
            for i in 0..PANELS {
                let (a, b) = (i as f32 * PANEL, (i + 1) as f32 * PANEL);
                let sag = |z: f32| 27.1 - 0.9 * (std::f32::consts::PI * z / GAP).sin();
                let dye = iron(&mut self.rng);
                joist(
                    &mut self.metal,
                    v(x, sag(a), a),
                    v(x, sag(b), b),
                    0.42,
                    0.4,
                    dye,
                )?;
                let (lo, hi) = if i % 2 == 0 { (a, b) } else { (b, a) };
                bar(
                    &mut self.metal,
                    v(x, sag(lo), lo),
                    v(x, 30.5, hi),
                    0.2,
                    0.24,
                    iron(&mut self.rng),
                )?;
                bar(
                    &mut self.metal,
                    v(x + 0.13 * sign, sag(a), a),
                    v(x + 0.13 * sign, 30.5, a),
                    0.16,
                    0.16,
                    dye,
                )?;
            }
        }
        for i in 1..PANELS / 2 {
            let z = i as f32 * PANEL * 2.;
            let y = 27.05 - 0.9 * (std::f32::consts::PI * z / GAP).sin();
            let dye = iron(&mut self.rng);
            bar(
                &mut self.metal,
                v(-5.35, y, z),
                v(5.35, y, z),
                0.24,
                0.24,
                dye,
            )?;
            let side = if i % 2 == 0 { 1. } else { -1. };
            bar(
                &mut self.metal,
                v(-5.2 * side, y + 0.1, z),
                v(5.2 * side, 30.4, z),
                0.14,
                0.14,
                dye,
            )?;
        }
        Ok(())
    }

    /// Two bow ribs, each a box of lattice between a top and a bottom plate.
    fn bows(&mut self) -> EngineResult<()> {
        for sign in [-1., 1.] {
            let x = RIB * sign;
            self.shoe(x, sign)?;
            for i in 0..PANELS {
                let (a, b) = (i as f32 * PANEL, (i + 1) as f32 * PANEL);
                let edge = |z: f32, side: f32| {
                    let slope = (bow(z + 0.1) - bow(z - 0.1)) / 0.2;
                    let out = v(0., 1., -slope).normalize();
                    v(x, bow(z), z) + out * (side * RIB_DEPTH * 0.5)
                };
                let dye = iron(&mut self.rng);
                // Where two panels meet, each layer of the one lies 6 mm
                // outside the same layer of the other.
                let odd = 0.012 * (i % 2) as f32;
                for side in [-1., 1.] {
                    let (p, q) = (edge(a, side), edge(b, side));
                    cut(&mut self.metal, p, q, 1.16 + odd, 0.2 + odd, dye)?;
                    for e in [-0.42, 0.42] {
                        let in_ = (edge(a, -side) - p).normalize() * 0.25;
                        let off = Vec3::X * e + in_;
                        cut(
                            &mut self.metal,
                            p + off,
                            q + off,
                            0.16 + odd,
                            0.36 + odd,
                            dye,
                        )?;
                    }
                    // A splice over the joint, now and then in brass.
                    let along = (q - p).normalize() * self.rng.range([0.5, 0.95]);
                    let splice = if self.rng.chance(0.14) {
                        brass()
                    } else {
                        iron(&mut self.rng)
                    };
                    cut(&mut self.metal, p - along, p + along, 1.26, 0.28, splice)?;
                    for k in -3..=3 {
                        for e in [-0.4, 0.4] {
                            let up = (p - edge(a, -side)).normalize();
                            let at = p + along * (k as f32 / 3.4) + Vec3::X * e + up * 0.14;
                            rivet(&mut self.small, at, up, 0.045, tarred())?;
                        }
                    }
                }
                for e in [-0.36, 0.36] {
                    let off = Vec3::X * e;
                    let (lo, hi) = if (i + (e > 0.) as usize) % 2 == 0 {
                        (a, b)
                    } else {
                        (b, a)
                    };
                    let lace = iron(&mut self.rng);
                    cut(
                        &mut self.metal,
                        edge(lo, -1.) + off,
                        edge(hi, 1.) + off,
                        0.09 + odd,
                        0.3,
                        lace,
                    )?;
                    cut(
                        &mut self.metal,
                        edge(a, -1.) + off,
                        edge(a, 1.) + off,
                        0.124,
                        0.36,
                        dye,
                    )?;
                }
            }
        }
        Ok(())
    }

    /// The cast shoes that sit in the flanks of the two old piers.
    fn shoe(&mut self, x: f32, sign: f32) -> EngineResult<()> {
        for (z, way) in [(0., 1.), (GAP, -1.)] {
            let dye = iron(&mut self.rng);
            for (dy, w, h, long) in [
                (-5.2, 0.9, 1.1, 2.6),
                (-4.1, 1.25, 1.5, 3.4),
                (-2.6, 1.7, 1.5, 4.2),
            ] {
                block(
                    &mut self.metal,
                    v(x - sign * 0.35, SPRINGING + dy, z - way * 0.4),
                    v(w, h, long),
                    dye,
                )?;
            }
            for k in 0..3 {
                let p = v(
                    x + sign * 0.42,
                    SPRINGING - 2.1,
                    z - way * 1.4 + way * k as f32,
                );
                bar(
                    &mut self.metal,
                    p,
                    p + v(0., 2.2, way * 0.35),
                    0.16,
                    0.34,
                    dye,
                )?;
            }
        }
        Ok(())
    }

    /// Rods from the bow to the ends of the floor beams, with their
    /// tightening boxes at the height of a hand.
    fn hangers(&mut self) -> EngineResult<()> {
        for sign in [-1., 1.] {
            for i in 1..PANELS {
                let z = i as f32 * PANEL;
                let top = bow(z) - RIB_DEPTH * 0.5;
                if top < RAIL_TOP + 0.6 || gallery::gate(sign, z) {
                    continue;
                }
                let x = RIB * sign;
                let dye = iron(&mut self.rng);
                for e in [-0.17, 0.17] {
                    cut(
                        &mut self.metal,
                        v(x + e, 31.1, z),
                        v(x + e, top, z),
                        0.1,
                        0.124,
                        dye,
                    )?;
                }
                let grip = CLEARANCE + self.rng.range([1.5, 2.1]);
                let nut = if i % 3 == 0 { brass() } else { tarred() };
                if grip + 0.5 < top {
                    block(&mut self.metal, v(x, grip, z), v(0.52, 0.46, 0.2), nut)?;
                }
                block(
                    &mut self.metal,
                    v(x, 31.29, z),
                    v(0.62, 0.16, 0.44),
                    tarred(),
                )?;
            }
        }
        Ok(())
    }

    /// Between the bows, wherever a loaded cart still fits under.
    fn wind_bracing(&mut self) -> EngineResult<()> {
        let frames = [
            25., 35., 45., 55., 65., 75., 85., 95., 105., 115., 125., 135.,
        ];
        for (i, &z) in frames.iter().enumerate() {
            let y = bow(z) + 0.75;
            let low = bow(z) - 0.95;
            let dye = iron(&mut self.rng);
            joist(&mut self.metal, v(-RIB, y, z), v(RIB, y, z), 0.42, 0.5, dye)?;
            bar(
                &mut self.metal,
                v(-RIB, low, z),
                v(RIB, low, z),
                0.24,
                0.26,
                dye,
            )?;
            for k in 0..8 {
                let w = RIB * 2. / 8.;
                let p = -RIB + k as f32 * w;
                let (s, t) = if k % 2 == 0 { (low, y) } else { (y, low) };
                bar(&mut self.metal, v(p, s, z), v(p + w, t, z), 0.1, 0.12, dye)?;
            }
            if let Some(&next) = frames.get(i + 1) {
                let end = bow(next) + 0.75;
                let lace = iron(&mut self.rng);
                bar(
                    &mut self.metal,
                    v(-RIB, y, z),
                    v(RIB, end, next),
                    0.17,
                    0.13,
                    lace,
                )?;
                bar(
                    &mut self.metal,
                    v(RIB, y + 0.14, z),
                    v(-RIB, end + 0.14, next),
                    0.17,
                    0.13,
                    lace,
                )?;
            }
        }
        Ok(())
    }
}

/// A four-sided stud: enough to catch the light.
fn rivet(m: &mut Mesh, p: Vec3, up: Vec3, r: f32, dye: Color) -> EngineResult<()> {
    let a = up.any_orthonormal_vector();
    let b = up.cross(a);
    let mut ids = Vec::with_capacity(5);
    for q in [a, b, -a, -b]
        .map(|d| p + d * r)
        .into_iter()
        .chain([p + up * r * 0.7])
    {
        let id = m.add_point(q)?;
        m.set_point_color(id, dye)?;
        ids.push(id);
    }
    for i in 0..4 {
        m.add_triangle(ids[i], ids[(i + 1) % 4], ids[4])?;
    }
    Ok(())
}
