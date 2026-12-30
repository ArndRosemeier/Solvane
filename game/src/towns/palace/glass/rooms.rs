//! What each room is furnished with. Room places are metres from the
//! middle of its floor. The ways from the doors to the middle (3 m to
//! either side of both axes) stay open, as do the residents' own spots.
use super::*;

fn walnut() -> Color {
    rgb(122, 78, 48)
}
fn wine() -> Color {
    rgb(112, 40, 56)
}
/// A steady number from 0 to `n` for the `i`-th thing of a row.
fn pick(i: usize, n: usize) -> usize {
    engine::rng::lowbias32(i as u32 ^ 0x13) as usize % n
}

/// What stands on a bookcase's boards.
#[derive(Clone, Copy)]
enum Fill {
    Books,
    Linen,
    Pantry,
    China,
    Study,
    Wares,
}

impl Fill {
    /// Metres from one board to the next.
    fn pitch(self) -> f32 {
        match self {
            Fill::Books => 0.47,
            Fill::Linen | Fill::China | Fill::Pantry => 0.52,
            Fill::Study | Fill::Wares => 0.62,
        }
    }
}

const BOOKS: [&str; 4] = ["books_1", "books_2", "books_3", "books_4"];

impl Cut {
    pub(super) fn furniture(&mut self, h: &Palace) -> EngineResult<()> {
        let at = |key: &str| h.decks[key].center;
        self.kitchen(at("kitchen") + vec(-4., 0., 6.))?;
        self.scullery(at("kitchen"))?;
        self.bakery(at("kitchen"))?;
        self.pantry(at("pantry"))?;
        self.hall(at("rotunda"))?;
        self.gallery(at("gallery"))?;
        for key in ["library", "index"] {
            self.library(at(key), h.decks[key].half)?;
        }
        self.stacks(at("index"))?;
        self.laboratory(at("laboratory"))?;
        self.suite(at("suite"))?;
        self.dressing(at("dressing"))?;
        self.linen(at("linen"))?;
        self.conservatory(at("garden"))?;
        self.rosary(at("roses"))?;
        self.weather(at("storm"), at("winter"))?;
        self.clockroom(at("clock"), at("drum"))?;
        for (key, fill) in [
            ("library", Fill::Books),
            ("index", Fill::Books),
            ("linen", Fill::Linen),
            ("dressing", Fill::Wares),
            ("pantry", Fill::Pantry),
        ] {
            let d = &h.decks[key];
            for side in [-1., 1.] {
                for row in [-1., 1.] {
                    let foot = d.center + vec(side * (d.half.x - 1.3), 0., row * 6.96);
                    self.bookcase(foot, -90. * side, [6.1, 5.1, 0.5], fill)?;
                }
            }
        }
        for (key, fill) in [
            ("library", Fill::Books),
            ("kitchen", Fill::China),
            ("pantry", Fill::Pantry),
            ("suite", Fill::Study),
            ("linen", Fill::Linen),
            ("laboratory", Fill::Study),
        ] {
            let d = &h.decks[key];
            for side in [-1., 1.] {
                let foot = d.center + vec(side * 6.8, 0., 1.05 - d.half.z);
                self.bookcase(foot, 0., [5.8, 4.4, 0.5], fill)?;
            }
        }
        Ok(())
    }

    /// A walnut case with a back, uprights, a plinth and a cornice, and its
    /// boards full. `size`: wide, high, deep.
    fn bookcase(&mut self, foot: Vec3, yaw: f32, size: [f32; 3], fill: Fill) -> EngineResult<()> {
        let [w, h, d] = size;
        let q = Quat::from_rotation_y(yaw.to_radians());
        let p = |x: f32, y: f32, z: f32| foot + q * vec(x, y, z);
        self.boxes
            .push((at(p(0., h * 0.5, 0.)).with_yaw_deg(yaw), vec(w, h, d) * 0.5));
        let dark = rgb(92, 58, 36);
        let mut plank = |c: Vec3, size: Vec3, color| block(&mut self.wood, c, q, size, color);
        plank(
            p(0., h * 0.5, 0.02 - d * 0.5),
            vec(w - 0.02, h - 0.02, 0.03),
            dark,
        )?;
        plank(p(0., 0.09, 0.02), vec(w + 0.08, 0.18, d + 0.02), walnut())?;
        for (y, out, tall) in [(0.06, 0.04, 0.12), (0.16, 0.11, 0.09), (0.235, 0.17, 0.05)] {
            plank(
                p(0., h + y, out * 0.5),
                vec(w + out * 2., tall, d + out),
                walnut(),
            )?;
        }
        let bays = (w / 1.95).round() as usize;
        let bay = w / bays as f32;
        for i in 0..=bays {
            let x = i as f32 * bay - w * 0.5;
            plank(p(x, h * 0.5 + 0.08, 0.), vec(0.07, h - 0.16, d), walnut())?;
            plank(
                p(x, h * 0.5 + 0.08, d * 0.5 + 0.012),
                vec(0.11, h - 0.2, 0.03),
                walnut(),
            )?;
        }
        let rows = ((h - 0.22) / fill.pitch()) as usize;
        let pitch = (h - 0.2) / rows as f32;
        for j in 0..rows {
            let y = 0.19 + pitch * j as f32;
            if j > 0 {
                plank(
                    p(0., y - 0.018, 0.),
                    vec(w - 0.05, 0.036, d - 0.03),
                    walnut(),
                )?;
            }
        }
        for (y, z) in [(0.19, 0.06), (h - 0.02, 0.05), (h + 0.205, 0.16)] {
            line(
                &mut self.metal,
                p(0.04 - w * 0.5, y, d * 0.5 + z - 0.02),
                p(w * 0.5 - 0.04, y, d * 0.5 + z - 0.02),
                0.013,
                gold(),
            )?;
        }
        let seed = (foot.x * 7. + foot.z * 3. + foot.y).abs() as usize;
        for j in 0..rows {
            let y = 0.19 + pitch * j as f32;
            for i in 0..bays {
                let left = i as f32 * bay - w * 0.5 + 0.06;
                self.row(
                    &p,
                    yaw,
                    [left, y, d * 0.5 - 0.2],
                    bay - 0.12,
                    fill,
                    seed + j * 31 + i * 7,
                );
            }
        }
        Ok(())
    }

    /// One board's worth of things, `wide` metres from the left. Books are
    /// pushed together or let out a little, so that a board of them is full.
    fn row(
        &mut self,
        p: &impl Fn(f32, f32, f32) -> Vec3,
        yaw: f32,
        [left, y, z]: [f32; 3],
        wide: f32,
        fill: Fill,
        seed: usize,
    ) {
        let mut x = left;
        for n in seed + 1..seed + 24 {
            // What stands here, how much room it takes and how it is turned.
            let (id, room, turn) = match fill {
                Fill::Books => match pick(n, 11) {
                    k @ 0..=9 => (BOOKS[k % 4], 0.985, 0.),
                    _ => (["vase", "jug"][pick(n, 2)], 0.34, 0.),
                },
                Fill::Linen => match pick(n, 7) {
                    0 => ("hatboxes", 0.5, 20.),
                    1 => ("basket", 0.68, 0.),
                    _ => ("linen", 0.45, [0., 4., -5.][pick(n, 3)]),
                },
                Fill::Pantry => match pick(n, 9) {
                    0 => ("stockpot", 0.6, 15.),
                    1 => ("jug", 0.34, 40.),
                    2 => ("bread", 0.56, 0.),
                    3 | 4 => ("canister", 0.2, 0.),
                    _ => ("preserve", 0.135, 30.),
                },
                Fill::China => match pick(n, 9) {
                    0 => ("tureen", 0.6, 0.),
                    1 => ("teapot", 0.42, 20.),
                    2 | 3 => ("cup", 0.24, 60.),
                    4 | 5 => ("canister", 0.2, 0.),
                    6 => ("jug", 0.34, 200.),
                    _ => ("plates", 0.34, 0.),
                },
                Fill::Study => match pick(n, 8) {
                    0 => ("glassware", 0.6, 0.),
                    1 => ("hatboxes", 0.5, 0.),
                    2 => ("vase", 0.3, 0.),
                    3 => ("candlestick", 0.24, 0.),
                    k => (BOOKS[k % 4], 0.985, 0.),
                },
                Fill::Wares => match pick(n, 8) {
                    0 => ("basket", 0.68, 0.),
                    1 => ("trunk", 1.08, 0.),
                    2 | 3 => ("linen", 0.45, 0.),
                    _ => ("hatboxes", 0.5, 35.),
                },
            };
            let rest = left + wide - x;
            let books = BOOKS.contains(&id);
            let shares = (rest / room).round().max(1.);
            let push = if books { rest / shares / room } else { 1. };
            let room = room * push;
            if room > rest + 0.001 || push < 0.55 {
                continue;
            }
            let deep = match id {
                "trunk" => z - 0.05,
                _ if books => z + 0.04,
                _ => z,
            };
            let small = if id == "trunk" { 0.82 } else { 1. };
            let place = at(p(x + room * 0.5, y, deep)).with_yaw_deg(yaw + turn);
            self.props
                .lay(id, place.with_stretch(vec(push, 1., 1.) * small));
            x += room;
        }
    }

    /// A walnut table on turned feet. `size`: wide, deep.
    fn table(&mut self, p: Vec3, yaw: f32, size: [f32; 2]) -> EngineResult<Vec3> {
        let q = Quat::from_rotation_y(yaw.to_radians());
        let [w, d] = size;
        block(&mut self.wood, p + Y * 0.77, q, vec(w, 0.05, d), walnut())?;
        block(
            &mut self.wood,
            p + Y * 0.735,
            q,
            vec(w - 0.1, 0.03, d - 0.1),
            rgb(92, 58, 36),
        )?;
        for s in [-1., 1.] {
            let edge = q * vec(0., 0., s * d * 0.5);
            let end = q * vec(w * 0.5, 0., 0.);
            line(
                &mut self.metal,
                p + Y * 0.77 + edge - end,
                p + Y * 0.77 + edge + end,
                0.012,
                gold(),
            )?;
            let foot = p + q * vec(if w > 1.6 { s * (w * 0.5 - 0.5) } else { 0. }, 0., 0.);
            if w > 1.6 || s > 0. {
                self.props.put("table_foot", foot, yaw);
            }
        }
        self.boxes
            .push((at(p + Y * 0.4).with_yaw_deg(yaw), vec(w, 0.8, d) * 0.5));
        Ok(p + Y * 0.795)
    }

    /// A carpet with its middle at `p`, `size` wide and deep.
    fn carpet(&mut self, p: Vec3, yaw: f32, [w, d]: [f32; 2]) -> EngineResult<()> {
        let q = Quat::from_rotation_y(yaw.to_radians());
        let m = self.pictures.entry("carpet").or_insert_with(Form::inside);
        let c = |x: f32, y: f32, z: f32| p + q * vec(x * w * 0.5, y, z * d * 0.5);
        let white = rgb(255, 255, 255);
        let (lo, hi) = (0.004, 0.028);
        leaf(
            m,
            p,
            [
                c(-1., hi, 1.),
                c(1., hi, 1.),
                c(1., hi, -1.),
                c(-1., hi, -1.),
            ],
            [[0., 1.], [1., 1.], [1., 0.], [0., 0.]],
            white,
        )?;
        let rim = [(-1., 1.), (1., 1.), (1., -1.), (-1., -1.)];
        for i in 0..4 {
            let (a, b) = (rim[i], rim[(i + 1) % 4]);
            leaf(
                m,
                p,
                [
                    c(a.0, lo, a.1),
                    c(b.0, lo, b.1),
                    c(b.0, hi, b.1),
                    c(a.0, hi, a.1),
                ],
                [[0.004, 0.004]; 4],
                white,
            )?;
        }
        Ok(())
    }

    /// Two armchairs by a small table with something on it.
    fn corner(&mut self, p: Vec3, yaw: f32) -> EngineResult<()> {
        let q = Quat::from_rotation_y(yaw.to_radians());
        self.carpet(p, yaw, [4.4, 2.9])?;
        let top = self.table(p, yaw, [0.9, 0.7])?;
        self.props
            .put("candlestick", top + q * vec(-0.26, 0., -0.12), 0.);
        self.props
            .put("teapot", top + q * vec(0.16, 0., -0.08), yaw + 30.);
        self.props
            .put("cup", top + q * vec(-0.12, 0., 0.18), yaw + 80.);
        for s in [-1., 1.] {
            self.props
                .stand("armchair", p + q * vec(s * 1.3, 0.028, 0.1), yaw - 78. * s);
        }
        Ok(())
    }

    /// A walnut screen hung with damask and a painting on either side.
    fn screen(&mut self, p: Vec3, yaw: f32, pictures: [&'static str; 2]) -> EngineResult<()> {
        let q = Quat::from_rotation_y(yaw.to_radians());
        let at = |x: f32, y: f32, z: f32| p + q * vec(x, y, z);
        self.boxes.push((
            super::at(at(0., 1.95, 0.)).with_yaw_deg(yaw),
            vec(3.5, 3.9, 0.3) * 0.5,
        ));
        block(
            &mut self.wood,
            at(0., 0.16, 0.),
            q,
            vec(3.5, 0.32, 0.42),
            walnut(),
        )?;
        block(
            &mut self.wood,
            at(0., 3.86, 0.),
            q,
            vec(3.5, 0.14, 0.34),
            walnut(),
        )?;
        block(
            &mut self.wood,
            at(0., 3.96, 0.),
            q,
            vec(3.66, 0.07, 0.46),
            walnut(),
        )?;
        block(
            &mut self.cloth,
            at(0., 2.05, 0.),
            q,
            vec(3.24, 3.5, 0.12),
            wine(),
        )?;
        for s in [-1., 1.] {
            block(
                &mut self.wood,
                at(s * 1.67, 2.05, 0.),
                q,
                vec(0.17, 3.5, 0.26),
                walnut(),
            )?;
            jewel(&mut self.metal, at(s * 1.67, 4.1, 0.), 0.12, gold())?;
        }
        for (s, name) in [1., -1.].into_iter().zip(pictures) {
            let turned = q * Quat::from_rotation_y(if s > 0. { 0. } else { std::f32::consts::PI });
            self.painting(p + Y * 2.15 + turned * Z * 0.062, turned, 1.84, name)?;
            let lamp = p + Y * 3.62 + turned * Z * 0.44;
            rib(
                &mut self.metal,
                &tapered(
                    &bend(lamp - turned * Z * 0.38, lamp + Y * 0.12, lamp, 6),
                    0.014,
                    0.012,
                ),
                gold(),
            )?;
            let along = turned * X * 0.32;
            line(&mut self.metal, lamp - along, lamp + along, 0.036, gold())?;
            line(
                &mut self.glow,
                lamp - along * 0.9 - Y * 0.022,
                lamp + along * 0.9 - Y * 0.022,
                0.022,
                light(),
            )?;
        }
        Ok(())
    }

    /// A picture `wide` metres wide in a gilded frame, its back at `p`.
    fn painting(&mut self, p: Vec3, q: Quat, wide: f32, name: &'static str) -> EngineResult<()> {
        let (w, h) = (wide * 0.5, wide * 0.5 * 512. / 383.);
        let c = |x: f32, y: f32| p + q * vec(x * w, y * h, 0.03);
        leaf(
            self.pictures.entry(name).or_insert_with(Form::inside),
            p,
            [c(-1., -1.), c(1., -1.), c(1., 1.), c(-1., 1.)],
            [[0., 1.], [1., 1.], [1., 0.], [0., 0.]],
            rgb(255, 255, 255),
        )?;
        for (i, (wider, thick, out, color)) in [
            (0.03, 0.07, 0.05, gold()),
            (0.1, 0.09, 0.075, rgb(150, 104, 52)),
            (0.17, 0.06, 0.06, gold()),
        ]
        .into_iter()
        .enumerate()
        {
            // (Each bar's back lies in the wall at a depth of its own.)
            let back = 0.008 * i as f32;
            let (x, y) = (w + wider, h + wider);
            for s in [-1., 1.] {
                let long = vec(x * 2. + thick, thick, out);
                block(
                    &mut self.metal,
                    p + q * vec(0., y * s, out * 0.5 - back),
                    q,
                    long,
                    color,
                )?;
                let tall = vec(thick, y * 2. - thick, out - 0.004);
                block(
                    &mut self.metal,
                    p + q * vec(x * s, 0., out * 0.5 - back),
                    q,
                    tall,
                    color,
                )?;
            }
        }
        Ok(())
    }

    /// Things hung in a row from a rail between `a` and `b`, fronts to `yaw`.
    fn hang(&mut self, a: Vec3, b: Vec3, yaw: f32, ids: &[&'static str]) -> EngineResult<()> {
        line(&mut self.metal, a, b, 0.024, gold())?;
        for (i, id) in ids.iter().enumerate() {
            let p = a.lerp(b, (i as f32 + 0.5) / ids.len() as f32);
            rib(
                &mut self.metal,
                &[
                    (p + Y * 0.02, 0.008),
                    (p - Y * 0.04, 0.007),
                    (p - Y * 0.07, 0.007),
                ],
                gold(),
            )?;
            self.props.put(id, p - Y * 0.055, yaw);
        }
        Ok(())
    }

    /// Kitchen cupboards side by side under one top.
    fn counter(
        &mut self,
        p: Vec3,
        yaw: f32,
        [w, h, d]: [f32; 3],
        top: Option<Color>,
    ) -> EngineResult<Vec3> {
        let q = Quat::from_rotation_y(yaw.to_radians());
        let n = (w / 1.32).round().max(1.);
        let bay = w / n;
        for i in 0..n as usize {
            let c = p + q * vec((i as f32 + 0.5) * bay - w * 0.5, 0., 0.);
            let size = vec((bay - 0.012) / 1.32, (h - 0.06) / 0.82, d / 0.6);
            self.props
                .lay("cabinet", at(c).with_yaw_deg(yaw).with_stretch(size));
        }
        let slab = vec(w + 0.12, 0.07, d + 0.14);
        let c = p + Y * (h - 0.035);
        match top {
            Some(wood) => block(&mut self.wood, c, q, slab, wood)?,
            None => block(&mut self.stone, c, q, slab, rgb(196, 212, 216))?,
        }
        for s in [-1., 1.] {
            let edge = c + q * vec(0., 0., slab.z * 0.5 * s);
            let end = q * vec(slab.x * 0.5, 0., 0.);
            line(&mut self.metal, edge - end, edge + end, 0.014, gold())?;
        }
        self.boxes.push((
            at(p + Y * h * 0.5).with_yaw_deg(yaw),
            vec(w + 0.1, h, d + 0.1) * 0.5,
        ));
        Ok(p + Y * h)
    }

    /// Pella's counter and the great amber oven behind it.
    fn kitchen(&mut self, p: Vec3) -> EngineResult<()> {
        let front = -Z;
        // The worktop comes to Pella's waist. The tall china and the
        // candles stand to the sides of the two speaking posts.
        let work = self.counter(
            p + front * 1.05,
            180.,
            [4.8, 0.49, 0.76],
            Some(rgb(150, 104, 66)),
        )?;
        for s in [-1., 1.] {
            self.props
                .put("setting", work - X * (0.853 + s * 0.31), 180.);
            self.props.put(
                "goblet",
                work - X * (0.853 + s * 0.31 - 0.13) + Z * 0.24,
                0.,
            );
        }
        self.props.put("candelabrum", work - X * 1.72, 10.);
        self.props
            .put("candlestick", work - X * 1.5 + front * 0.22, 0.);
        self.bouquet(work - X * 0.12 + Z * 0.16, 7)?;
        self.props.put("tray", work + X * 1.05, 0.);
        self.props
            .put("teapot", work + vec(0.92, 0.022, 0.02), 160.);
        self.props.put("cup", work + vec(1.27, 0.022, -0.1), 30.);
        self.props.put("cup", work + vec(1.3, 0.022, 0.13), 200.);
        self.props.put("board", work + vec(1.98, 0., 0.02), 6.);
        self.props.put("bread", work + vec(1.97, 0.022, 0.03), 14.);
        self.props.put("bread", work + vec(2.02, 0.12, -0.03), 200.);
        self.props
            .put("towel", work + vec(0.45, 0.002, -0.452), 180.);

        let hearth = p + Z * 2.55;
        self.wood
            .add_box(hearth + Y * 1.89, vec(6., 3.78, 0.33), rgb(128, 82, 50))?;
        self.wood
            .add_box(hearth + Y * 3.83, vec(6.3, 0.1, 0.62), walnut())?;
        self.wood
            .add_box(hearth + Y * 3.93, vec(6.5, 0.1, 0.8), walnut())?;
        self.solid(hearth + Y * 1.89, vec(6., 3.78, 0.33));
        self.oven(hearth)?;
        for s in [-1., 1.] {
            self.pillar(hearth + X * s * 2.65 + Z * 0.25, 5.25)?;
            let shelf = hearth + X * s * 3.02 + front * 0.66;
            let top = self.counter(shelf, 180., [1.95, 0.9, 0.86], None)?;
            self.props.put("stockpot", top + X * s * 0.42, 25. * s);
            self.props.put("jug", top - X * s * 0.2, 90. * s);
            self.props.put("onions", top - X * s * 0.62, 0.);
            let rail = hearth + Y * 2.72 + front * 0.36;
            let [a, b] = [2.02, 3.0].map(|x| rail + X * s * x);
            self.hang(a, b, 180., &["frying_pan", "saucepan", "sauteuse"])?;
            self.lantern(hearth + X * s * 2.65 + vec(0., 3.1, -0.9))?;
            line(
                &mut self.metal,
                hearth + X * s * 2.65 + Y * 3.76,
                hearth + X * s * 2.65 + vec(0., 3.76, -0.9),
                0.036,
                gold(),
            )?;
        }
        self.lamps.extend([
            (p + Y * 1.62 + front * 1.4, 4.2, 8.5),
            (hearth + Y * 1.77 + front * 0.89, 5., 9.),
        ]);
        Ok(())
    }

    /// The bread oven: two leaves of etched amber with the fire behind them,
    /// more of it over their heads, all under one pointed arch.
    fn oven(&mut self, hearth: Vec3) -> EngineResult<()> {
        const HIGH: f32 = 3.9;
        let spring = HIGH * 0.62;
        let amber = rgb(236, 188, 122);
        let foot = hearth - Z * 0.31;
        self.lancet(foot - X * 1.72, foot + X * 1.72, HIGH)?;
        self.post(foot + X * 1.72, spring)?;
        let panel = hearth - Z * 0.2;
        for s in [-1., 1.] {
            let c = panel + X * s * 0.72;
            let top = spring - 0.12;
            self.amber.add_box(
                c + Y * (0.17 + top) * 0.5,
                vec(1.36, top - 0.17, 0.05),
                amber,
            )?;
            for (w, y0, y1) in [
                (0.68, 0.17, top),
                (0.52, 0.34, 0.92),
                (0.52, 1.04, top - 0.17),
            ] {
                for t in [-1., 1.] {
                    let x = c + vec(t * w, 0., -0.03);
                    line(&mut self.metal, x + Y * y0, x + Y * y1, 0.02, gold())?;
                }
                for y in [y0, y1] {
                    let y = c + vec(0., y, -0.03);
                    line(&mut self.metal, y - X * w, y + X * w, 0.02, gold())?;
                }
            }
            let knob = panel + vec(s * 0.11, 1.3, -0.09);
            jewel(&mut self.metal, knob, 0.045, gold())?;
            // The lunette follows the arch in upright strips.
            let arch = bend(
                panel + X * s * 1.72 + Y * spring,
                panel + X * s * 1.72 + Y * (HIGH - 1.04),
                panel + Y * (HIGH - 0.18),
                8,
            );
            for pair in arch.windows(2) {
                let (l, r) = if s > 0. {
                    (pair[0], pair[1])
                } else {
                    (pair[1], pair[0])
                };
                let low = |p: Vec3| p.with_y(panel.y + spring);
                leaf(&mut self.amber, low(l), [low(l), low(r), r, l], [[0.; 2]; 4], amber)?;
            }
        }
        let bar = panel + vec(0., spring - 0.05, -0.06);
        line(&mut self.metal, bar - X * 1.7, bar + X * 1.7, 0.05, gold())
    }

    /// The two washing-up benches with their racks of copper.
    fn scullery(&mut self, cook: Vec3) -> EngineResult<()> {
        // Leave the straight line between the landing, the cook and
        // the pantry open. Keep the tall drying racks against the sides.
        for side in [-1., 1.] {
            let foot = cook + X * side * 10.48 - Z * 6.2;
            self.counter(foot - Z * 0.34, 180., [5.28, 0.88, 0.62], None)?;
            let bench = self.counter(foot + Z * 0.34, 0., [5.28, 0.88, 0.62], None)?;
            let bench = bench - Z * 0.34;
            for s in [-1., 1.] {
                let leg = bench + X * s * 2.52;
                line(&mut self.metal, leg, leg + Y * 1.77, 0.05, gold())?;
                self.lantern(leg + Y * 1.06 + Z * 0.35)?;
                line(
                    &mut self.metal,
                    leg + Y * 1.71,
                    leg + Y * 1.71 + Z * 0.35,
                    0.03,
                    gold(),
                )?;
            }
            for z in [-0.12, 0.12] {
                let y = 1.72;
                self.hang(
                    bench + vec(-2.5, y, z),
                    bench + vec(2.5, y, z),
                    if z > 0. { 0. } else { 180. },
                    &[
                        "frying_pan",
                        "saucepan",
                        "sauteuse",
                        "herbs_lavender",
                        "frying_pan",
                        "herbs_sage",
                        "saucepan",
                        "sauteuse",
                        "frying_pan",
                        "herbs_lavender",
                    ],
                )?;
            }
            for (id, x, z, yaw) in [
                ("plates", -2.2, 0.3, 0.),
                ("plates", -1.8, 0.35, 0.),
                ("plates", -2.0, -0.02, 0.),
                ("tureen", -1.2, 0.2, 10.),
                ("teapot", -0.6, 0.35, 40.),
                ("jug", -0.25, -0.2, 200.),
                ("stockpot", 0.3, 0.12, -20.),
                ("canister", 0.8, -0.25, 0.),
                ("canister", 1.0, -0.22, 40.),
                ("canister", 0.9, 0.02, 80.),
                ("cloche", 1.45, 0.25, 0.),
                ("cup", 1.3, -0.3, 0.),
                ("cup", 1.55, -0.24, 90.),
                ("cup", 1.8, -0.32, 200.),
                ("onions", 2.1, 0.2, 0.),
            ] {
                self.props.put(id, bench + vec(x * side, 0., z), yaw);
            }
            for x in [-1.32, 1.32] {
                self.props.put("towel", bench + vec(x, 0., 0.72), 0.);
            }
        }
        Ok(())
    }

    /// The baker's range, table and herbs.
    fn bakery(&mut self, c: Vec3) -> EngineResult<()> {
        for x in [6.3, 8.4] {
            self.props.stand("range", c + vec(x, 0., 11.6), 180.);
        }
        self.wood.add_box(
            c + vec(7.35, 2.2, 12.1),
            vec(4.6, 4.4, 0.16),
            rgb(128, 82, 50),
        )?;
        self.wood
            .add_box(c + vec(7.35, 4.45, 12.0), vec(5., 0.14, 0.6), walnut())?;
        self.solid(c + vec(7.35, 2.2, 12.1), vec(4.6, 4.4, 0.16));
        for (id, x, yaw) in [
            ("stockpot", 5.9, 20.),
            ("stockpot", 8.0, -30.),
            ("jug", 8.7, 90.),
        ] {
            self.props.put(id, c + vec(x, 0.93, 11.55), yaw);
        }
        self.hang(
            c + vec(5.2, 2.5, 11.92),
            c + vec(9.5, 2.5, 11.92),
            180.,
            &[
                "sauteuse",
                "saucepan",
                "frying_pan",
                "frying_pan",
                "sauteuse",
                "saucepan",
                "frying_pan",
                "saucepan",
            ],
        )?;
        for x in [6.2, 8.5] {
            let shelf = c + vec(x, 2.95, 12.02);
            self.props.put("wall_shelf", shelf, 180.);
            for (i, id) in [
                "canister", "preserve", "canister", "preserve", "preserve", "jug",
            ]
            .into_iter()
            .enumerate()
            {
                self.props
                    .put(id, shelf + vec(i as f32 * 0.24 - 0.62, 0.29, -0.13), 0.);
            }
        }
        self.lamps.push((c + vec(7.3, 1.6, 10.6), 4., 7.));
        let top = self.counter(
            c + vec(9.9, 0., 5.6),
            -90.,
            [3.9, 0.9, 1.1],
            Some(rgb(164, 118, 78)),
        )?;
        for (id, x, z, yaw) in [
            ("board", 0., -1.2, 80.),
            ("bread", 0.02, -1.2, 70.),
            ("bread", -0.1, -0.55, 20.),
            ("bread", 0.25, -0.45, 110.),
            ("spoon", -0.32, 0., 30.),
            ("canister", 0.38, 0.1, 0.),
            ("canister", 0.36, 0.32, 0.),
            ("jug", -0.1, 0.4, 60.),
            ("basket", 0.1, 1.1, 90.),
            ("preserve", -0.35, 1.4, 0.),
            ("preserve", -0.22, 1.5, 0.),
        ] {
            let up = if id == "bread" && z < -1. { 0.022 } else { 0. };
            let spot = top + vec(x, up, z);
            if id == "basket" {
                self.props.stand(id, spot, yaw);
            } else {
                self.props.put(id, spot, yaw);
            }
        }
        // Herbs drying over the table.
        let rail = c + vec(9.9, 2.6, 5.6);
        for x in [-0.3, 0.3] {
            self.hang(
                rail + vec(x, 0., -1.9),
                rail + vec(x, 0., 1.9),
                0.,
                &[
                    "herbs_lavender",
                    "herbs_sage",
                    "herbs_sage",
                    "herbs_lavender",
                    "herbs_sage",
                    "herbs_lavender",
                ],
            )?;
        }
        for z in [-1.9, 1.9] {
            line(
                &mut self.metal,
                rail + vec(-0.3, 0., z),
                rail + vec(0.3, 0., z),
                0.024,
                gold(),
            )?;
            line(
                &mut self.metal,
                rail + Y * 0. + Z * z,
                rail - Y * 2.6 + Z * z * 1.12,
                0.04,
                gold(),
            )?;
        }
        for (x, z, yaw) in [(12.9, 8.2, 20.), (12.6, 9.2, 70.)] {
            self.props.stand("basket", c + vec(x, 0., z), yaw);
        }
        Ok(())
    }

    fn pantry(&mut self, c: Vec3) -> EngineResult<()> {
        // Its guards walk the middle: two long tables, sacks to the walls.
        for (x, z) in [(-15., -3.6), (15., 3.8)] {
            let top = self.counter(
                c + vec(x, 0., z),
                0.,
                [5.3, 0.9, 1.3],
                Some(rgb(150, 104, 66)),
            )?;
            for (i, id) in [
                "stockpot", "preserve", "canister", "onions", "tureen", "jug", "preserve", "bread",
                "canister", "plates", "cloche",
            ]
            .into_iter()
            .enumerate()
            {
                let z = 0.34 * [1., -1., 0.2][i % 3];
                self.props
                    .put(id, top + vec(i as f32 * 0.48 - 2.4, 0., z), i as f32 * 47.);
            }
        }
        for (x, z, yaw) in [
            (-22., -13.6, 10.),
            (-20.8, -14.2, 60.),
            (21., 13.8, 30.),
            (22.2, 13.2, 80.),
            (9., -15., 0.),
            (10.1, -14.6, 45.),
            (-9., 15., 20.),
        ] {
            self.props.stand("basket", c + vec(x, 0., z), yaw);
        }
        for (x, z, yaw) in [(12.6, -15.2, 0.), (-11.6, 15.3, 180.), (-13., 15.1, 172.)] {
            self.props.stand("trunk", c + vec(x, 0., z), yaw);
        }
        Ok(())
    }

    /// The hall one arrives in.
    fn hall(&mut self, c: Vec3) -> EngineResult<()> {
        for (i, (x, z)) in [(-9.2, -8.6), (9.2, -8.6), (9.2, 8.6), (-9.2, 9.6)]
            .into_iter()
            .enumerate()
        {
            self.corner(c + vec(x, 0., z), [40., -40., 220., 140.][i])?;
        }
        for (i, (x, z)) in [
            (-4.9, -14.6),
            (4.9, -14.6),
            (-4.9, 14.6),
            (4.9, 14.6),
            (-14.6, 4.9),
            (-14.6, -4.9),
            (14.6, 4.9),
            (14.6, -4.9),
        ]
        .into_iter()
        .enumerate()
        {
            self.pot(c + vec(x, 0., z), i, 1.);
        }
        for (x, z, yaw) in [
            (-9., 16.6, 180.),
            (9., 16.6, 180.),
            (-9., -16.6, 0.),
            (9., -16.6, 0.),
        ] {
            let p = c + vec(x, 0., z);
            self.props.stand("console", p, yaw);
            self.bouquet(p + vec(0., 0.86, 0.), 7)?;
            self.props.put("candelabrum", p + vec(0.5, 0.86, 0.), 0.);
            self.props.put("candelabrum", p + vec(-0.5, 0.86, 0.), 40.);
        }
        Ok(())
    }

    fn gallery(&mut self, c: Vec3) -> EngineResult<()> {
        let hung = [
            (-9.4, -5.4, 0., ["palace", "watch"]),
            (9.4, -5.4, 0., ["storm", "supper"]),
            (-9.4, 5.6, 180., ["stair", "garden"]),
            (9.4, 5.6, 180., ["supper", "palace"]),
            (-5., -11.4, 90., ["garden", "storm"]),
            (5., 11.4, -90., ["watch", "stair"]),
        ];
        for (x, z, yaw, pictures) in hung {
            self.screen(c + vec(x, 0., z), yaw, pictures)?;
        }
        for (x, z, yaw) in [
            (-9.4, -9.6, 0.),
            (9.4, -9.6, 0.),
            (-9.4, 9.8, 180.),
            (9.4, 9.8, 180.),
        ] {
            self.carpet(c + vec(x, 0., z), 0., [5.4, 3.5])?;
            self.props
                .stand("armchair", c + vec(x - 0.6, 0.028, z), yaw + 8.);
            self.props
                .stand("armchair", c + vec(x + 0.6, 0.028, z), yaw - 8.);
        }
        for (i, (x, z)) in [(-14.4, 0.), (14.4, 0.)].into_iter().enumerate() {
            for s in [-1., 1.] {
                self.pot(c + vec(x, 0., z + s * 4.2), i + 2, 0.9);
            }
        }
        Ok(())
    }

    fn library(&mut self, c: Vec3, half: Vec3) -> EngineResult<()> {
        let wall = half.x - 1.3 - 0.25 - 0.4;
        for (x, z, yaw) in [(-wall, -5.2, 90.), (wall, 8.4, -90.)] {
            self.props.stand("ladder", c + vec(x, 0., z), yaw);
        }
        for (x, z, yaw) in [(7.4, -5.4, 0.), (-7.8, 0.9 + 6.3, 90.)] {
            self.carpet(c + vec(x, 0., z), yaw, [5., 3.3])?;
            let top = self.table(c + vec(x, 0., z), yaw, [2.6, 1.1])?;
            let q = Quat::from_rotation_y(yaw.to_radians());
            for (id, x, z, turn) in [
                ("candelabrum", 0., -0.2, 0.),
                ("book", -0.7, 0.12, 12.),
                ("book", 0.66, 0.18, -20.),
                ("book", 0.95, -0.2, 70.),
                ("cup", 0.3, 0.3, 40.),
            ] {
                self.props.put(id, top + q * vec(x, 0., z), yaw + turn);
            }
            self.props
                .stand("books_2", top + q * vec(-0.62, 0., -0.36), yaw);
            for s in [-1., 1.] {
                self.props.stand(
                    "chair",
                    c + vec(x, 0.028, z) + q * vec(0.45 * s, 0., 0.95 * s),
                    yaw + if s > 0. { 180. } else { 0. },
                );
            }
        }
        self.corner(c + vec(7.4, 0., 4.9), 200.)?;
        for (x, z, yaw) in [(5.2, -9.6, 0.), (-5.2, 10.2, 180.)] {
            self.props.stand("weather_engine", c + vec(x, 0., z), yaw);
        }
        Ok(())
    }

    /// The index's cases stand back to back on the floor, too.
    fn stacks(&mut self, c: Vec3) -> EngineResult<()> {
        for (x, z) in [(-8., -11.6), (8., -12.4), (8.2, 11.8), (-6.4, 14.2)] {
            for (s, yaw) in [(-1., 180.), (1., 0.)] {
                let foot = c + vec(x, 0., z + s * 0.27);
                self.bookcase(foot, yaw, [5.8, 2.9, 0.5], Fill::Study)?;
            }
        }
        self.corner(c + vec(-12.2, 0., -1. + 4.8), 100.)
    }

    fn laboratory(&mut self, c: Vec3) -> EngineResult<()> {
        for (x, z, yaw) in [(-8., -5.6, 0.), (8.2, 5.4, 90.), (-8.2, 8., 0.)] {
            let top = self.table(c + vec(x, 0., z), yaw, [3.2, 1.2])?;
            let q = Quat::from_rotation_y(yaw.to_radians());
            for (id, x, z, turn) in [
                ("glassware", -1.1, -0.25, 5.),
                ("glassware", -0.3, 0.22, -20.),
                ("candlestick", 0.2, -0.35, 0.),
                ("book", 0.6, 0.2, 15.),
                ("jug", 1.2, -0.25, 80.),
                ("preserve", 1.0, 0.3, 0.),
                ("preserve", 1.14, 0.35, 0.),
            ] {
                self.props.put(id, top + q * vec(x, 0., z), yaw + turn);
            }
            self.props.stand(
                "chair",
                c + vec(x, 0., z) + q * vec(0.4, 0., 1.05),
                yaw + 180.,
            );
        }
        for (x, z, yaw) in [
            (-11.4, 0.0 - 4.4, 60.),
            (11.4, -4.2, -60.),
            (4.6, 10.8, 180.),
            (-4.6, 11., 180.),
            (11.2, 10.8, 220.),
        ] {
            self.props.stand("weather_engine", c + vec(x, 0., z), yaw);
        }
        for (x, z, id) in [(-4.4, -10.4, "gear_large"), (4.2, -10.7, "gear_middle")] {
            // Work in progress on trestles.
            let top = self.table(c + vec(x, 0., z), 0., [1.7, 0.9])?;
            self.props
                .lay(id, at(top + Y * 0.02).with_pitch_deg(-90.).with_scale(0.7));
            self.props.put("candlestick", top + vec(-0.72, 0., 0.3), 0.);
        }
        Ok(())
    }

    fn suite(&mut self, c: Vec3) -> EngineResult<()> {
        self.carpet(c + vec(-8.6, 0., 6.8), 90., [5.6, 3.8])?;
        self.props.stand("bed", c + vec(-9.4, 0.01, 6.8), 90.);
        for z in [4.9, 8.7] {
            let top = self.table(c + vec(-10.2, 0., z), 90., [0.8, 0.6])?;
            self.props.put("candlestick", top + vec(0., 0., 0.12), 0.);
            self.props.put("book", top + vec(0.05, 0., -0.14), 70.);
        }
        self.props.stand("wardrobe", c + vec(-5.2, 0., 12.2), 180.);
        self.props.stand("trunk", c + vec(-6.2, 0., 6.8), 90.);
        self.corner(c + vec(8.2, 0., 6.2), 215.)?;
        self.props.stand("wardrobe", c + vec(12., 0., 10.), -90.);
        self.props.stand("console", c + vec(5.6, 0., 12.6), 180.);
        self.bouquet(c + vec(5.6, 0.86, 12.6), 7)?;
        self.props.put("candelabrum", c + vec(6.1, 0.86, 12.6), 0.);
        self.props
            .stand("dress_form", c + vec(-3.7, 0., 10.4), 200.);
        self.props.stand("hatboxes", c + vec(7.6, 0., 12.2), 20.);
        self.props.stand("trunk", c + vec(9.1, 0., 12.3), 176.);
        self.carpet(c + vec(0., 0., -5.), 0., [7., 4.7])?;
        for (i, (x, z)) in [(-8.8, -5.2), (8.8, -5.2), (-11.4, -8.8), (11.4, -8.8)]
            .into_iter()
            .enumerate()
        {
            self.pot(c + vec(x, 0., z), i + 4, 0.8);
        }
        Ok(())
    }

    fn dressing(&mut self, c: Vec3) -> EngineResult<()> {
        for (i, (x, z)) in [
            (-10.4, -5.),
            (-8.9, -6.2),
            (-10.6, 6.6),
            (9.6, 5.4),
            (10.8, 6.8),
            (8.4, 7.4),
            (10.4, -8.),
            (8.6, -9.),
        ]
        .into_iter()
        .enumerate()
        {
            self.props
                .stand("dress_form", c + vec(x, 0., z), i as f32 * 71.);
        }
        for (x, z, yaw) in [
            (-6., 14., 180.),
            (-7.8, 14., 180.),
            (6., 14., 180.),
            (6., -14., 0.),
            (7.8, -14., 0.),
            (-7., -14., 0.),
        ] {
            self.props.stand("wardrobe", c + vec(x, 0., z), yaw);
        }
        for (x, z, yaw) in [
            (-12.6, 9.4, 80.),
            (9.9, -5.2, 80.),
            (4.6, 12.7, 184.),
            (-9.8, -12.8, 10.),
        ] {
            self.props.stand("trunk", c + vec(x, 0., z), yaw);
            self.props.put("hatboxes", c + vec(x, 0.51, z), yaw + 20.);
        }
        self.corner(c + vec(-9., 0., 10.6), 160.)?;
        self.carpet(c + vec(9.4, 0., 6.4), 0., [6., 4.])
    }

    fn linen(&mut self, c: Vec3) -> EngineResult<()> {
        for (x, z, yaw) in [(-8.4, 6.8, 90.), (8.6, 4.8, 90.), (8.2, -5.6, 0.)] {
            let top = self.table(c + vec(x, 0., z), yaw, [3.4, 1.2])?;
            let q = Quat::from_rotation_y(yaw.to_radians());
            for i in 0..7 {
                let p = vec(
                    i as f32 * 0.46 - 1.4,
                    0.,
                    if i % 2 == 0 { 0.25 } else { -0.22 },
                );
                let id = if i == 3 { "basket" } else { "linen" };
                self.props.put(id, top + q * p, yaw + 6. * (i % 3) as f32);
            }
        }
        for (x, z, yaw) in [
            (-6.4, 4.4, 20.),
            (-5.9, 9.6, 60.),
            (6.4, 7.8, 0.),
            (10.8, -4., 0.),
            (-9.4, -5.6, 30.),
            (-8.6, -5., 80.),
        ] {
            self.props.stand("basket", c + vec(x, 0., z), yaw);
        }
        // Sheets on a line between two of the columns.
        for (z, n) in [(-9.4, 5), (10.6, 4)] {
            for s in [-1., 1.] {
                let (a, b) = (c + vec(4.2 * s, 3.05, z), c + vec(10.8 * s, 3.05, z));
                line(&mut self.metal, a, b, 0.018, gold())?;
                self.solid((a + b) * 0.5 - Y * 1.5, vec(6.7, 3.1, 0.16));
                for p in [a, b] {
                    line(&mut self.metal, p.with_y(c.y), p + Y * 0.1, 0.045, gold())?;
                    jewel(&mut self.metal, p + Y * 0.12, 0.075, gold())?;
                }
                for i in 0..n {
                    let w = a.distance(b) / n as f32;
                    let x = a.lerp(b, (i as f32 + 0.5) / n as f32);
                    self.washing(x, w * 0.88, 2. + 0.3 * (i % 2) as f32, i)?;
                }
            }
        }
        Ok(())
    }

    /// A sheet hung over a line, its hem in waves.
    fn washing(&mut self, p: Vec3, wide: f32, long: f32, i: usize) -> EngineResult<()> {
        const N: usize = 18;
        const M: usize = 6;
        let tone = [rgb(236, 230, 214), rgb(168, 186, 204), rgb(226, 206, 200)][i % 3];
        let spot = |a: usize, b: usize| {
            let (u, v) = (a as f32 / N as f32 - 0.5, b as f32 / M as f32);
            let wave = (u * 19. + i as f32 * 1.7).sin() * 0.075 + (u * 7.).cos() * 0.03;
            p + vec(u * wide, 0.02 - v * long, 0.03 + wave * v)
        };
        let mut form = Mesh::new();
        for a in 0..N {
            for b in 0..M {
                let four = [
                    spot(a, b),
                    spot(a, b + 1),
                    spot(a + 1, b + 1),
                    spot(a + 1, b),
                ];
                sheet(&mut form, four, [[0.; 2]; 4], tone)?;
                let [x, y, z, w] = four;
                sheet(&mut form, [w, z, y, x], [[0.; 2]; 4], tone)?;
            }
        }
        form.smooth_normals(60.);
        self.cloth.fine(p, &form)
    }

    /// A great pot with a plant of the warm lands in it.
    fn pot(&mut self, p: Vec3, i: usize, scale: f32) {
        self.props.stand_at(
            "planter",
            at(p).with_yaw_deg(i as f32 * 47.).with_scale(scale),
        );
        let soil = p + Y * 0.8 * scale;
        let (kind, size) = [
            (WildPlant::Monstera, 0.62),
            (WildPlant::Banana, 0.55),
            (WildPlant::ParrotHeliconia, 0.9),
            (WildPlant::TreeFern, 0.5),
            (WildPlant::ElephantEar, 0.55),
            (WildPlant::TorchGinger, 0.62),
            (WildPlant::Philodendron, 1.),
            (WildPlant::HangingHeliconia, 0.6),
        ][i % 8];
        let turned = |yaw: f32, size: f32| at(soil).with_yaw_deg(yaw).with_scale(size * scale);
        self.props
            .plant(kind, (i % 2) as u32, turned(i as f32 * 83., size));
        for k in 0..5 {
            let a = TAU * (k as f32 + 0.3 * i as f32) / 5.;
            let rim = soil + vec(a.sin(), 0., a.cos()) * 0.42 * scale;
            let low = [
                WildPlant::Bromeliad,
                WildPlant::CushionMoss,
                WildPlant::Rockrose,
            ][(k + i) % 3];
            let size = [0.7, 1., 0.45][(k + i) % 3] * scale;
            self.props.plant(
                low,
                (k % 2) as u32,
                at(rim).with_yaw_deg(k as f32 * 97.).with_scale(size),
            );
        }
    }

    /// A raised bed of milk glass along `yaw`, `long` metres, planted by
    /// `kinds` in turn: the plant, its size.
    fn border(
        &mut self,
        p: Vec3,
        yaw: f32,
        long: f32,
        kinds: &[(WildPlant, f32)],
    ) -> EngineResult<()> {
        let q = Quat::from_rotation_y(yaw.to_radians());
        let c = |x: f32, y: f32, z: f32| p + q * vec(x, y, z);
        let (deep, tall) = (1.7, 0.52);
        for s in [-1., 1.] {
            block(
                &mut self.stone,
                c(0., tall * 0.5, s * (deep * 0.5 - 0.08)),
                q,
                vec(long, tall, 0.16),
                milk(),
            )?;
            block(
                &mut self.stone,
                c(s * (long * 0.5 - 0.08), tall * 0.5, 0.),
                q,
                vec(0.15, tall - 0.01, deep - 0.3),
                milk(),
            )?;
            for y in [0.05, tall] {
                let (a, b) = (
                    c(-long * 0.5, y, s * deep * 0.5),
                    c(long * 0.5, y, s * deep * 0.5),
                );
                line(&mut self.metal, a, b, 0.026, gold())?;
                let (a, b) = (
                    c(s * long * 0.5, y, -deep * 0.5),
                    c(s * long * 0.5, y, deep * 0.5),
                );
                line(&mut self.metal, a, b, 0.026, gold())?;
            }
        }
        block(
            &mut self.wood,
            c(0., 0.22, 0.),
            q,
            vec(long - 0.3, 0.4, deep - 0.3),
            rgb(58, 42, 32),
        )?;
        self.boxes.push((
            at(c(0., tall * 0.5, 0.)).with_yaw_deg(yaw),
            vec(long, tall, deep) * 0.5,
        ));
        let n = (long / 0.42) as usize;
        for i in 0..n {
            let x = (i as f32 + 0.5) / n as f32 * (long - 0.7) - (long - 0.7) * 0.5;
            let (kind, size) = kinds[i % kinds.len()];
            let z = [-0.42, 0.36, 0.02][i % 3];
            let place = at(c(x, 0.41, z))
                .with_yaw_deg(pick(i + long as usize, 360) as f32)
                .with_scale(size * (0.85 + 0.3 * pick(i * 3, 10) as f32 / 10.));
            self.props.plant(kind, (i % 2) as u32, place);
            if i % 2 == 0 {
                let edge = at(c(x + 0.2, 0.41, 0.56 * if i % 4 == 0 { 1. } else { -1. }));
                self.props.fern(
                    (i / 2 % 3) as u32,
                    edge.with_yaw_deg(i as f32 * 61.).with_scale(0.6),
                );
            }
        }
        Ok(())
    }

    fn conservatory(&mut self, c: Vec3) -> EngineResult<()> {
        for i in 0..13 {
            let a = TAU * i as f32 / 13.;
            let mut p = vec(a.sin(), 0., a.cos()) * 11.;
            for v in [&mut p.x, &mut p.z] {
                // Off the ways to the doors.
                if v.abs() < 4.2 {
                    *v = if *v < 0. { -4.2 } else { 4.2 };
                }
            }
            // The gardener, the florist and the giants' fork keep their room.
            self.pot(c + p, i, 1.);
        }
        let jungle = [
            (WildPlant::Banana, 0.62),
            (WildPlant::Philodendron, 1.1),
            (WildPlant::Monstera, 0.55),
            (WildPlant::ClawHeliconia, 0.8),
            (WildPlant::ElephantEar, 0.55),
            (WildPlant::ParrotHeliconia, 1.),
            (WildPlant::TreeFern, 0.55),
        ];
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                self.border(c + vec(s * 9.4, 0., t * 15.4), 0., 9.4, &jungle)?;
                self.border(c + vec(s * 15.4, 0., t * 9.0), 90., 8.6, &jungle)?;
            }
        }
        Ok(())
    }

    fn rosary(&mut self, c: Vec3) -> EngineResult<()> {
        let flowers = [
            (WildPlant::Rockrose, 1.),
            (WildPlant::Lavender, 1.1),
            (WildPlant::Foxglove, 1.),
            (WildPlant::Rockrose, 0.8),
            (WildPlant::Bluebell, 1.2),
        ];
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                self.border(c + vec(s * 9.6, 0., t * 16.2), 0., 9.6, &flowers)?;
                self.border(c + vec(s * 16.2, 0., t * 9.6), 90., 9., &flowers)?;
                // A rose tree in each quarter, off its guards' ground.
                let foot = c + vec(s * 11.6, 0., t * 11.6 * if s * t > 0. { -1. } else { 1. });
                self.rose_tree(foot, (s + 2. * t + 3.) as usize)?;
                self.rose_tree(c + vec(s * 4.9, 0., t * 12.2), (s + 2. * t + 5.) as usize)?;
            }
        }
        // Somewhere to sit among them.
        for (x, z, yaw) in [(9.2, -6.8, 200.), (-9.2, 6.6, 20.)] {
            self.corner(c + vec(x, 0., z), yaw)?;
        }
        Ok(())
    }

    /// A rose grown as a little round tree in a pot.
    fn rose_tree(&mut self, p: Vec3, seed: usize) -> EngineResult<()> {
        self.props
            .stand_at("planter", at(p).with_yaw_deg(seed as f32 * 40.));
        let crown = p + Y * 2.35;
        rib(
            &mut self.wood,
            &[
                (p + Y * 0.7, 0.07),
                (p + vec(0.05, 1.3, 0.02), 0.05),
                (p + vec(-0.02, 1.8, 0.03), 0.045),
                (crown, 0.03),
            ],
            rgb(88, 66, 48),
        )?;
        for (i, y) in [(0, -0.55), (1, -0.4)] {
            let place = at(crown + vec(0.1 * i as f32, y, -0.06 * i as f32));
            self.props.shrub(
                1,
                place
                    .with_yaw_deg(90. * i as f32 + seed as f32 * 31.)
                    .with_scale(0.72),
            );
        }
        for i in 0..38 {
            // Evenly over a ball.
            let y = 1. - 2. * (i as f32 + 0.5) / 38.;
            let a = i as f32 * 2.399963 + seed as f32;
            let r = (1. - y * y).sqrt();
            let out = vec(a.cos() * r, y, a.sin() * r);
            if y < -0.75 {
                continue;
            }
            let head = crown + out * vec(0.66, 0.6, 0.66);
            let id = if (i + seed) % 3 == 0 {
                "rose_plum"
            } else {
                "rose_cream"
            };
            let turn = Quat::from_rotation_arc(Y, out);
            self.props
                .lay(id, at(head).with_rotation(turn).with_scale(1.7));
        }
        for k in 0..6 {
            let a = TAU * k as f32 / 6.;
            let rim = p + vec(a.sin() * 0.4, 0.8, a.cos() * 0.4);
            self.props.plant(
                WildPlant::CushionMoss,
                (k % 2) as u32,
                at(rim).with_yaw_deg(k as f32 * 77.),
            );
        }
        Ok(())
    }

    fn weather(&mut self, storm: Vec3, winter: Vec3) -> EngineResult<()> {
        for c in [storm, winter] {
            for (x, z, yaw) in [
                (-8.6, -8.6, 45.),
                (8.6, -8.6, -45.),
                (8.6, 8.6, 225.),
                (-8.6, 8.6, 135.),
            ] {
                self.props.stand_at(
                    "weather_engine",
                    at(c + vec(x, 0., z)).with_yaw_deg(yaw).with_scale(1.5),
                );
                self.carpet(c + vec(x, 0., z), yaw, [4., 2.7])?;
            }
            for s in [-1., 1.] {
                let top = self.table(c + vec(s * 6.4, 0., 14.2), 0., [2.6, 1.])?;
                self.props.put("glassware", top + X * 0.7, 0.);
                self.props.put("book", top - X * 0.4, 20.);
                self.props.put("candlestick", top + vec(0.1, 0., -0.25), 0.);
                self.props.stand("console", c + vec(s * 6.4, 0., -15.), 0.);
                self.bouquet(c + vec(s * 6.4, 0.86, -15.), 5)?;
                // Small weathers on trial, side by side.
                for t in [-1., 1.] {
                    let top = self.table(c + vec(s * 14.6, 0., t * 5.4), 90., [3.4, 1.])?;
                    for i in 0..4 {
                        let spot = top + Z * (i as f32 * 0.8 - 1.2);
                        let turn = 90. * s + 25. * i as f32;
                        let place = at(spot).with_yaw_deg(turn).with_scale(0.42);
                        self.props.stand_at("weather_engine", place);
                        self.props
                            .put("book", spot + vec(-0.32 * s, 0., 0.36), 80. + turn);
                    }
                }
            }
        }
        Ok(())
    }

    /// Under the great clock and in the drum of its chimes. Both leave the
    /// walls to the works that will turn there.
    fn clockroom(&mut self, clock: Vec3, drum: Vec3) -> EngineResult<()> {
        self.corner(clock + vec(-9.6, 0., -8.8), 30.)?;
        self.corner(clock + vec(9.6, 0., 8.8), 210.)?;
        for (x, z, yaw) in [(9.4, -9.6, -30.), (-9.6, 10., 150.)] {
            self.props.stand_at(
                "weather_engine",
                at(clock + vec(x, 0., z)).with_yaw_deg(yaw).with_scale(1.3),
            );
        }
        for (i, x) in [-14.6, 14.6].into_iter().enumerate() {
            for z in [-4.9, 4.9] {
                self.pot(clock + vec(x, 0., z), i * 2 + (z > 0.) as usize, 0.95);
            }
        }
        for s in [-1., 1.] {
            self.corner(drum + vec(s * 9.6, 0., 9.4), 180. + 30. * s)?;
            for (x, z) in [(10.6, -20.4), (20.4, 9.)] {
                self.pot(drum + vec(s * x, 0., z), (x + s) as usize, 1.1);
            }
            self.props
                .stand("console", drum + vec(s * 7., 0., -21.), 0.);
            self.props
                .put("candelabrum", drum + vec(s * 7., 0.86, -21.), 0.);
        }
        Ok(())
    }
}
