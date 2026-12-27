//! Follow the bright bowls on the market grate all the way to the fan of
//! stolen spoons. The king's red setting and the blue spare ring are distinct.
//! The cooper's turquoise pitch reappears on the repaired outlet.

use super::{bad, place, Y, Z};
use crate::host::Host;
use crate::towns::landmarks::beam;
use engine::prelude::*;
use solvane_areas::dungeon::Warren;
pub(crate) use solvane_rules::quests::fixtures::WHEEL;
use std::f32::consts::TAU;

pub(crate) const KING: &str = "underways/king";
pub(crate) const RING: &str = "underways/ring";
pub(crate) const BUNG: &str = "underways/bung";
pub(crate) const OUTLET_KEY: &str = "underways/outlet_key";

/// The shared repair ends the hunt for spare parts. Keep the actual finds
/// distinct so a restored throne only shows a ring the King received.
pub(crate) fn retired(id: &str, opened: impl Fn(&str) -> bool) -> bool {
    matches!(id, RING | KING | BUNG | OUTLET_KEY) && opened(WHEEL)
}

// The interaction points are on the approach side. Keep them walkable.
pub(crate) const KING_AT: [f32; 3] = [-1481., -22., 3530.];
pub(crate) const WHEEL_AT: [f32; 3] = [-1486., -22., 3536.];
pub(crate) const BUNG_AT: [f32; 3] = [-1524., -20., 3545.];
pub(crate) const RING_AT: [f32; 3] = [-1532., -17., 3495.];

const X: Vec3 = Vec3::X;

// Ground positions shared by the dressing and mouse targets.
pub(crate) const THRONE: Vec3 = Vec3::new(KING_AT[0] + 1.15, KING_AT[1], KING_AT[2]);
pub(crate) const PIPE: Vec3 = Vec3::new(WHEEL_AT[0], WHEEL_AT[1], WHEEL_AT[2] + 1.1);
pub(crate) const BENCH: Vec3 = Vec3::new(BUNG_AT[0], BUNG_AT[1], BUNG_AT[2] + 1.05);
pub(crate) const NEST: Vec3 = Vec3::new(RING_AT[0] + 0.96, RING_AT[1], RING_AT[2]);

fn floor(w: &Warren, p: Vec3) -> EngineResult<Vec3> {
    let y = w
        .dry_floor_below((p + Y * 1.5).to_array(), 2.5)
        .ok_or_else(|| bad(format!("Underways needs dry footing at {p:?}")))?;
    Ok(Vec3::new(p.x, y, p.z))
}

#[derive(Clone, Copy, engine_shelf::Keep)]
enum Show {
    Always,
    Before(&'static str),
    After(&'static str),
}

impl Show {
    fn active(self, opened: impl Fn(&str) -> bool) -> bool {
        match self {
            Self::Always => true,
            Self::Before(id) => !opened(id) && !retired(id, opened),
            Self::After(id) => opened(id),
        }
    }
}

#[derive(engine_shelf::Keep)]
struct Piece<T> {
    at: Vec3,
    show: Show,
    item: T,
}

#[derive(Default, engine_shelf::Keep)]
pub(super) struct Plan {
    pieces: Vec<Piece<PreparedMesh>>,
}

pub(super) struct Scene(Vec<Piece<EntityId>>);

impl Plan {
    pub(super) fn prepare(w: &Warren, solids: &mut Vec<(Place, Vec3)>) -> EngineResult<Self> {
        let mut plan = Self::default();
        let king = floor(w, THRONE)?;
        let pipe = floor(w, PIPE)?;
        let loft = floor(w, BENCH)?;
        let split = floor(w, NEST)?;
        plan.add(king, throne()?, Show::Always);
        plan.add(
            king,
            trinket(Vec3::new(-0.4, 1.42, 0.42))?,
            Show::After(KING),
        );
        Self::stop(solids, king, [0.46, 0.8, 0.53]);
        plan.add(pipe, culvert()?, Show::Always);
        plan.add(pipe, wheel()?, Show::Before(WHEEL));
        plan.add(pipe, plug(Y * 0.52 - Z * 0.16)?, Show::After(WHEEL));
        Self::stop(solids, pipe + Z * 1.1, [1.34, 0.85, 1.55]);
        plan.add(loft, bench()?, Show::Always);
        plan.add(loft, plug(Y * 1.075)?, Show::Before(BUNG));
        Self::stop(solids, loft, [0.65, 0.425, 0.37]);
        let mut nest = Mesh::cylinder(Y * 0.19, Y, 0.39, 0.47, 9, rgb(92, 80, 74))?;
        nest.add_box(Y * 0.437, [0.56, 0.07, 0.56], rgb(143, 43, 59))?;
        plan.add(split, nest, Show::Always);
        plan.add(split, trinket(Y * 0.66)?, Show::Before(RING));
        Self::stop(solids, split, [0.31, 0.23, 0.31]);
        plan.trail(w)?;
        Ok(plan)
    }

    fn add(&mut self, at: Vec3, mesh: Mesh, show: Show) {
        self.pieces.push(Piece {
            at,
            show,
            item: mesh.prepare(),
        });
    }

    fn stop(solids: &mut Vec<(Place, Vec3)>, at: Vec3, half: [f32; 3]) {
        solids.push((place(at + Y * half[1]), Vec3::from_array(half)));
    }

    fn trail(&mut self, w: &Warren) -> EngineResult<()> {
        let gate = w
            .town_entries()
            .iter()
            .find(|e| e.pin == "underways_market")
            .ok_or_else(|| bad("the stolen spoons need the market grate"))?;
        // A handful caught on the crossbar of the raised lid. Keep the
        // rungs and the step off the ladder free.
        let mut grate = Mesh::new();
        for (z, h) in [(-0.46, 0.63), (0., 0.46), (0.46, 0.55)] {
            let at = Vec3::new(-gate.width_m * 0.5 + 0.14, gate.width_m * 0.5, z);
            beam(&mut grate, at, at - X * 0.13 + Y * 0.108, 0.04, brass())?;
            spoon(&mut grate, at, at - Y * h)?;
        }
        self.add(Vec3::from_array(gate.at), grate, Show::Always);
        // Keep the quarrel's spoon between the guards. The remaining
        // handles follow the runoff and continue beyond the cooper's loft.
        let anchor = Vec3::from_array(BUNG_AT);
        let mut trail = Mesh::new();
        for (x, y, z, dx, dz) in [
            (-1499., -10., 3471., -0.44, -0.23),
            (-1506., -10., 3468.5, -0.5, 0.14),
            (-1520., -13., 3469., -0.4, 0.25),
            (-1535., -17., 3490., -0.35, 0.38),
            (-1547., -22., 3517., 0.49, 0.22),
            (-1524., -20., 3542., 0.54, 0.15),
            (-1505., -22., 3539., 0.38, -0.29),
            (-1491., -22., 3531., 0.45, 0.1),
        ] {
            let p = Vec3::new(x, y, z);
            let raised = Y * 0.035 - anchor;
            spoon(
                &mut trail,
                floor(w, p)? + raised,
                floor(w, p + Vec3::new(dx, 0., dz))? + raised,
            )?;
        }
        self.add(anchor, trail, Show::Always);
        Ok(())
    }

    pub(super) fn spawn(
        self,
        world: &mut World,
        entities: &mut Vec<EntityId>,
    ) -> EngineResult<Scene> {
        let mut pieces = vec![];
        for Piece { at, show, item } in self.pieces {
            let id = world.place_prepared(item, place(at))?;
            world.set_unseen(id, true)?;
            entities.push(id);
            pieces.push(Piece { at, show, item: id });
        }
        Ok(Scene(pieces))
    }
}

impl Scene {
    pub(super) fn sync(&self, world: &mut World, host: &Host) -> EngineResult<()> {
        self.update(world, |id| host.mechanism_open(id))
    }

    fn update(&self, world: &mut World, opened: impl Fn(&str) -> bool) -> EngineResult<()> {
        let eye = world.camera().eye();
        for piece in &self.0 {
            let surface = piece.at.y > 0.;
            let near = surface == (eye.y > 0.) && eye.distance_squared(piece.at) < 120. * 120.;
            let visible = near && piece.show.active(&opened);
            if world.is_unseen(piece.item) == visible {
                world.set_unseen(piece.item, !visible)?;
            }
        }
        Ok(())
    }
}

fn brass() -> Color {
    rgb(255, 179, 42)
}
fn oak() -> Color {
    rgb(137, 74, 40)
}
fn pitch() -> Color {
    rgb(42, 185, 173)
}

fn disc(m: &mut Mesh, p: Vec3, axis: Vec3, r: f32, depth: f32, c: Color) -> EngineResult<()> {
    m.append_translated(&Mesh::cylinder(p, axis, r, depth, 16, c)?, Vec3::ZERO)
}

// A small faceted oval. Its three axes also let a spoon's bowl sit flat
// in the runoff and turn edge-on along the back of the throne.
fn oval(m: &mut Mesh, p: Vec3, radii: [f32; 3], c: Color) -> EngineResult<()> {
    let mut prev = vec![];
    for h in [-0.98f32, -0.6, 0., 0.6, 0.98] {
        let r = (1. - h * h).sqrt();
        let mut row = vec![];
        for i in 0..10 {
            let (s, k) = (TAU * i as f32 / 10.).sin_cos();
            let id = m.add_point(p + Vec3::new(r * k, h, r * s) * Vec3::from_array(radii))?;
            m.set_point_color(id, c)?;
            row.push(id);
        }
        for i in 0..prev.len() {
            let j = (i + 1) % 10;
            m.add_quad(prev[i], row[i], row[j], prev[j])?;
        }
        if h.abs() > 0.95 {
            let pole = m.add_point(p + Y * (h.signum() * radii[1]))?;
            m.set_point_color(pole, c)?;
            for i in 0..10 {
                let (a, b) = (row[i], row[(i + 1) % 10]);
                if h > 0. {
                    m.add_triangle(pole, b, a)?;
                } else {
                    m.add_triangle(pole, a, b)?;
                }
            }
        }
        prev = row;
    }
    Ok(())
}

fn spoon(m: &mut Mesh, a: Vec3, b: Vec3) -> EngineResult<()> {
    let silver = rgb(201, 218, 218);
    beam(m, a, b, 0.043, silver)?;
    if (b.y - a.y).abs() > 0.32 {
        oval(m, b, [0.045, 0.165, 0.104], silver)?;
        oval(m, b - X * 0.022, [0.028, 0.123, 0.077], rgb(102, 136, 149))?;
    } else {
        oval(m, b, [0.108, 0.035, 0.09], silver)?;
    }
    Ok(())
}

fn band(m: &mut Mesh, p: Vec3, a: Vec3, b: Vec3, r: f32) -> EngineResult<()> {
    let edge = |i| {
        let (s, c) = (i as f32 * TAU / 18.).sin_cos();
        p + (a * c + b * s) * r
    };
    for i in 0..18 {
        beam(m, edge(i), edge(i + 1), 0.052, brass())?;
    }
    Ok(())
}

fn trinket(p: Vec3) -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    band(&mut m, p, Y, Z, 0.176)?;
    oval(
        &mut m,
        p + Y * 0.19,
        [0.068, 0.084, 0.083],
        rgb(65, 195, 254),
    )?;
    m.set_surface_material(super::glow(0.55));
    Ok(m)
}

fn throne() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    m.add_box(Y * 0.095, [0.98, 0.28, 1.22], rgb(83, 56, 47))?;
    m.add_box(Y * 0.345, [0.86, 0.23, 1.08], oak())?;
    oval(&mut m, Y * 0.475, [0.47, 0.12, 0.53], rgb(151, 35, 52))?;
    for i in -4..=4 {
        let f = i as f32 / 4.;
        spoon(
            &mut m,
            Vec3::new(0.32, 0.18, f * 0.37),
            Vec3::new(0.42, 2.14 - f * f * 0.61, f * 0.91),
        )?;
    }
    for side in [-1., 1.] {
        let at = Z * side * 0.51;
        beam(
            &mut m,
            at - X * 0.34 + Y * 0.18,
            at - X * 0.34 + Y * 0.8,
            0.12,
            oak(),
        )?;
        beam(
            &mut m,
            at - X * 0.37 + Y * 0.77,
            at + X * 0.36 + Y * 0.77,
            0.14,
            brass(),
        )?;
    }
    king(&mut m)?;
    Ok(m)
}

fn king(m: &mut Mesh) -> EngineResult<()> {
    let fur = rgb(117, 87, 77);
    let rose = rgb(233, 139, 125);
    let cream = rgb(236, 209, 161);
    let dark = rgb(31, 20, 24);
    oval(m, Y * 0.934, [0.31, 0.45, 0.36], fur)?;
    oval(m, Vec3::new(-0.178, 0.91, 0.), [0.19, 0.29, 0.25], cream)?;
    let head = Vec3::new(-0.12, 1.38, 0.);
    oval(m, head, [0.318, 0.288, 0.324], fur)?;
    oval(m, head - X * 0.29 - Y * 0.073, [0.22, 0.13, 0.19], cream)?;
    oval(m, head - X * 0.49 - Y * 0.045, [0.073, 0.063, 0.069], rose)?;
    for s in [-1., 1.] {
        let ear = head + Vec3::new(0.04, 0.21, s * 0.282);
        oval(m, ear, [0.074, 0.175, 0.145], fur)?;
        oval(m, ear - X * 0.041, [0.045, 0.136, 0.108], rose)?;
        let eye = head + Vec3::new(-0.26, 0.042, s * 0.155);
        oval(m, eye, [0.053, 0.067, 0.051], dark)?;
        oval(m, eye - X * 0.041 + Y * 0.031, [0.016; 3], cream)?;
        m.add_box(
            head + Vec3::new(-0.435, -0.19, s * 0.03),
            [0.047, 0.094, 0.05],
            cream,
        )?;
        for h in [-0.04, 0.03, 0.076] {
            beam(
                m,
                head + Vec3::new(-0.39, -0.084, s * 0.13),
                head + Vec3::new(-0.47, h - 0.12, s * 0.47),
                0.009,
                cream,
            )?;
        }
        let paw = Vec3::new(-0.4, 1.02, s * 0.42);
        beam(m, Vec3::new(0., 1.16, s * 0.23), paw, 0.109, fur)?;
        oval(m, paw, [0.081, 0.067, 0.066], rose)?;
        oval(
            m,
            Vec3::new(-0.29, 0.627, s * 0.246),
            [0.17, 0.073, 0.077],
            rose,
        )?;
    }
    spoon(m, Vec3::new(-0.4, 0.76, 0.42), Vec3::new(-0.4, 1.74, 0.42))?;
    // The oversized wedding band sits between the ears.
    let crown = head + Y * 0.242;
    band(m, crown, X, Z, 0.201)?;
    oval(
        m,
        crown - X * 0.18 + Y * 0.067,
        [0.086, 0.112, 0.095],
        rgb(217, 28, 44),
    )?;
    let tail = [
        [0.16, 0.65, -0.22],
        [0.12, 0.53, -0.53],
        [-0.14, 0.37, -0.69],
        [-0.49, 0.18, -0.74],
        [-0.66, 0.02, -0.56],
        [-0.63, 0.03, -0.34],
    ];
    for (i, pair) in tail.windows(2).enumerate() {
        beam(
            m,
            Vec3::from_array(pair[0]),
            Vec3::from_array(pair[1]),
            0.075 - 0.011 * i as f32,
            rose,
        )?;
    }
    Ok(())
}

// Pax and Cora use the same die. The large wheel leaves a wax imprint
// on the socket so people arriving after the repair can still study it.
fn bell(m: &mut Mesh, p: Vec3) -> EngineResult<()> {
    disc(m, p, Z, 0.179, 0.025, rgb(152, 36, 23))?;
    let p = p - Z * 0.018;
    let wax = rgb(255, 215, 119);
    oval(m, p + Y * 0.03, [0.072, 0.082, 0.016], wax)?;
    m.add_box(p - Y * 0.034, [0.151, 0.078, 0.027], wax)?;
    m.add_box(p - Y * 0.064, [0.205, 0.028, 0.03], wax)?;
    oval(m, p - Y * 0.087, [0.029, 0.032, 0.016], wax)
}

fn wheel() -> EngineResult<Mesh> {
    let c = Y * 0.51 - Z * 0.26;
    let mut m = Mesh::cylinder(c, Z, 0.51, 0.34, 28, rgb(236, 133, 18))?;
    disc(&mut m, c - Z * 0.174, Z, 0.475, 0.013, rgb(255, 209, 71))?;
    for (x, y, r) in [
        (-0.2, 0.24, 0.07),
        (0.14, 0.32, 0.044),
        (0.31, -0.09, 0.061),
        (-0.22, -0.26, 0.05),
    ] {
        disc(
            &mut m,
            c + Vec3::new(x, y, -0.182),
            Z,
            r,
            0.006,
            rgb(206, 112, 26),
        )?;
    }
    bell(&mut m, c - Z * 0.187)?;
    m.set_surface_material(super::glow(0.23));
    Ok(m)
}

fn culvert() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let stone = rgb(115, 134, 131);
    let dark = rgb(49, 62, 68);
    // A fallen lintel is held up by six wheels either side of the leak.
    for sign in [-1., 1.] {
        for i in 0..3 {
            let at = X * sign * 0.92 + Y * (0.17 + i as f32 * 0.34);
            disc(&mut m, at, Y, 0.397, 0.34, rgb(205, 109, 23))?;
            disc(&mut m, at, Y, 0.405, 0.255, rgb(244, 178, 42))?;
        }
        m.add_box(Vec3::new(sign * 0.95, 0.43, 1.67), [0.87, 1.2, 2.36], stone)?;
    }
    m.add_box([0., 1.16, 1.45], [2.84, 0.28, 3.8], stone)?;
    disc(&mut m, Vec3::new(0., 0.52, 1.8), Z, 0.49, 3.67, dark)?;
    disc(
        &mut m,
        Vec3::new(0., 0.52, -0.05),
        Z,
        0.389,
        0.043,
        rgb(43, 99, 104),
    )?;
    let crack = [
        [-0.24, 1.30, -0.456],
        [-0.04, 1.185, -0.456],
        [-0.095, 1.128, -0.456],
        [0.062, 1.02, -0.456],
    ];
    for ends in crack.windows(2) {
        beam(
            &mut m,
            Vec3::from_array(ends[0]),
            Vec3::from_array(ends[1]),
            0.021,
            dark,
        )?;
    }
    for i in -3..=3 {
        let (s, c) = (i as f32 * TAU / 14.).sin_cos();
        let outward = X * s + Y * c;
        crate::dungeon::add_turned_box(
            &mut m,
            Y * 1.29 + outward * 1.08,
            [X * c - Y * s, outward, Z],
            // The pale voussoirs stand proud of their darker neighbours.
            Vec3::new(0.255, 0.22, if i % 2 == 0 { 0.33 } else { 0.31 }),
            if i % 2 == 0 { stone } else { rgb(90, 107, 115) },
        )?;
    }
    Ok(m)
}

fn plug(at: Vec3) -> EngineResult<Mesh> {
    let mut m = Mesh::cylinder(at, Z, 0.225, 0.31, 18, oak())?;
    disc(&mut m, at - Z * 0.068, Z, 0.232, 0.063, pitch())?;
    disc(&mut m, at - Z * 0.15, Z, 0.211, 0.03, rgb(222, 152, 91))?;
    bell(&mut m, at - Z * 0.176)?;
    Ok(m)
}

fn bench() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for x in [-0.56, 0.56] {
        for z in [-0.27, 0.27] {
            m.add_box([x, 0.365, z], [0.108, 0.86, 0.108], oak())?;
        }
    }
    m.add_box(Y * 0.785, [1.34, 0.13, 0.76], rgb(175, 106, 65))?;
    for x in [-0.43, 0.43] {
        m.add_box([x, 0.797, 0.], [0.062, 0.128, 0.777], pitch())?;
    }
    m.add_box([-0.447, 0.884, 0.], [0.065, 0.065, 0.53], oak())?;
    m.add_box(
        [-0.447, 0.941, 0.153],
        [0.293, 0.171, 0.144],
        rgb(88, 77, 69),
    )?;
    for i in 0..3 {
        disc(
            &mut m,
            Vec3::new(0.39, 0.878, 0.14 * i as f32 - 0.18),
            Y,
            0.061,
            0.054,
            rgb(232, 176, 118),
        )?;
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    

    #[test]
    fn every_handle_stays_dry_and_clear_of_the_scene() {
        let site = Warren::load(
            &solvane_base::repo::data().join("dungeons"),
            "underways",
        )
        .unwrap();
        let mut solids = vec![];
        let plan = Plan::prepare(&site, &mut solids).unwrap();
        assert_eq!(solids.len(), 4);
        for at in [KING_AT, WHEEL_AT, BUNG_AT, RING_AT] {
            let p = Vec3::from_array(at);
            let foot = floor(&site, p).unwrap();
            assert!(foot.distance(p) < 0.4, "{at:?}");
            assert!(site.open((foot + Y * 1.5).to_array()) > 0.5);
            for (pose, half) in &solids {
                let d = (pose.position - p).abs() - *half;
                assert!(d.x > 0.4 || d.z > 0.4, "blocked at {p:?}");
            }
        }
        let mut world = World::new();
        let mut entities = vec![];
        let scene = plan.spawn(&mut world, &mut entities).unwrap();
        let eye = Vec3::from_array(KING_AT) + Y * 1.6;
        world.look_at_up(eye, eye + X, Y);
        let visible = |world: &World, id, after| {
            scene
                .0
                .iter()
                .find(|p| match p.show {
                    Show::After(k) => k == id && after,
                    Show::Before(k) => k == id && !after,
                    Show::Always => false,
                })
                .is_some_and(|p| !world.is_unseen(p.item))
        };
        scene.update(&mut world, |_| false).unwrap();
        for id in [WHEEL, RING, BUNG] {
            assert!(visible(&world, id, false));
        }
        assert!(!visible(&world, KING, true));
        // A guard-key repair leaves both pickups unused and the throne bare.
        scene.update(&mut world, |id| id == WHEEL).unwrap();
        assert!(visible(&world, WHEEL, true));
        assert!(!visible(&world, KING, true));
        assert!(!visible(&world, RING, false) && !visible(&world, BUNG, false));
        scene.update(&mut world, |_| true).unwrap();
        assert!(visible(&world, KING, true) && visible(&world, WHEEL, true));
        for id in [WHEEL, RING, BUNG] {
            assert!(!visible(&world, id, false));
        }
        let surface = Vec3::new(-1497., 10., 3472.);
        world.look_at_up(surface, surface + Z, Y);
        scene.update(&mut world, |_| true).unwrap();
        assert_eq!(
            entities.iter().filter(|id| !world.is_unseen(**id)).count(),
            1
        );
    }
}
