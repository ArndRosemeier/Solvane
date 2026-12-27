//! The papers stay put, the performances are read from the world clock.
//! Build on the Cinderwick worker, then move only the little rigid pieces.
use super::*;
use crate::title::{lathe, torus, Facing};

#[derive(Clone, Copy, Debug, PartialEq, Eq, engine_shelf::Keep)]
pub(in crate::towns) enum Part {
    Basket,
    Rope,
    Peg,
    Balloon,
    Tether,
    Bell,
    Dinner(usize),
    Flash,
    Boards,
}

pub(super) struct Piece {
    id: EntityId,
    at: Place,
    part: Part,
    shown: bool,
}

impl Piece {
    pub(super) fn new(id: EntityId, at: Place, part: Part) -> Self {
        Self {
            id,
            at,
            part,
            shown: false,
        }
    }

    pub(super) fn sync(
        &mut self,
        world: &mut World,
        live: Option<usize>,
        time: f32,
    ) -> EngineResult<()> {
        let next = live.and_then(|page| self.part.pose(self.at, page, time));
        if next.is_some() != self.shown {
            self.shown = next.is_some();
            world.set_unseen(self.id, !self.shown)?;
        }
        if let Some(p) = next {
            if !matches!(self.part, Part::Flash | Part::Dinner(_) | Part::Boards) {
                world.set_place(self.id, p)?;
            }
        }
        Ok(())
    }
}

impl Part {
    fn pose(self, mut p: Place, page: usize, time: f32) -> Option<Place> {
        // Whole numbers of cycles per game hour, so a client loading at
        // midnight doesn't reset an in-progress landing.
        let cycle = |n: f32| (time.fract() * n).fract();
        match self {
            Self::Basket | Self::Rope => {
                let drop = 1.48 - 0.88 * (TAU * cycle(15.)).cos();
                if self == Self::Basket {
                    p.position.y -= drop;
                } else {
                    p.stretch.y = drop;
                }
            }
            Self::Peg => p = offset(p, Vec3::X * (0.66 * (time.rem_euclid(24.) - 10.5) / 1.5)),
            Self::Balloon | Self::Tether => {
                let t = (cycle(18.) * 2.).min(1.);
                let rise = 0.8 + 5.8 * 4. * t * (1. - t);
                if self == Self::Balloon {
                    p.position.y += rise;
                } else {
                    p.stretch.y = rise;
                }
            }
            Self::Bell => p.roll_degrees = 28. * (TAU * cycle(90.)).sin(),
            Self::Dinner(index) if page != index => return None,
            Self::Flash if !matches!(cycle(20.), t if t<0.09 || (0.18..0.27).contains(&t)) => {
                return None
            }
            _ => {}
        }
        Some(p)
    }
}

pub(super) fn place(art: &mut Art, stand: &Stand, index: usize) -> EngineResult<()> {
    let at = stand.at;
    let mut fixed = paper()?;
    let mut moving =
        |part: Part, mesh: Mesh, at: Place| art.animate(mesh, at, Motion::Quay(index, part));
    match stand.kind {
        Kind::Catch => {
            let hook = Vec3::new(1.05, 2.77, 0.);
            beam(&mut fixed, Vec3::Y * 2.7, hook, 0.12, copper())?;
            beam(
                &mut fixed,
                Vec3::Y * 2.,
                hook * 0.68 + Vec3::Y * 0.84,
                0.076,
                iron(),
            )?;
            drum(&mut fixed, hook, Vec3::Z, 0.134, 0.12, brass())?;
            moving(Part::Rope, line(-1.)?, offset(at, hook));
            moving(Part::Basket, basket()?, offset(at, hook));
            for i in -1..=1 {
                let v = hook + Vec3::new(0.126 * i as f32, -0.609, 0.);
                let pose = offset(at, v).with_roll_deg(83.).with_scale(0.47);
                moving(Part::Basket, crate::shallows::forktail()?, pose);
            }
        }
        Kind::Shade => {
            let rail = Vec3::Y * 1.61;
            block(&mut fixed, rail, Vec3::new(1.58, 0.093, 0.087), brass())?;
            for i in -14..=14 {
                block(
                    &mut fixed,
                    rail + Vec3::new(i as f32 * 0.052, 0., 0.046),
                    Vec3::new(0.013, if i % 3 == 0 { 0.076 } else { 0.039 }, 0.013),
                    iron(),
                )?;
            }
            let mut peg = Mesh::new();
            block(
                &mut peg,
                Vec3::ZERO,
                Vec3::new(0.113, 0.15, 0.128),
                patina(),
            )?;
            drum(&mut peg, Vec3::Y * 0.18, Vec3::Y, 0.034, 0.246, copper())?;
            block(
                &mut peg,
                Vec3::new(0.09, 0.248, 0.),
                Vec3::new(0.182, 0.103, 0.023),
                rgb(203, 30, 17),
            )?;
            moving(Part::Peg, peg, offset(at, rail));
        }
        Kind::Trial => {
            let post = Vec3::Y * 2.78;
            drum(&mut fixed, post, Vec3::Y, 0.124, 0.18, copper())?;
            moving(Part::Tether, line(1.)?, offset(at, post));
            moving(Part::Balloon, balloon()?, offset(at, post));
        }
        Kind::Shift => {
            let arm = Vec3::new(0.61, 2.71, 0.);
            beam(&mut fixed, Vec3::Y * 2.71, arm, 0.075, iron())?;
            beam(
                &mut fixed,
                Vec3::Y * 2.4,
                arm - Vec3::X * 0.18,
                0.048,
                brass(),
            )?;
            moving(Part::Bell, bell()?, offset(at, arm));
            let ledge = Vec3::new(-0.49, 0.858, 0.);
            block(&mut fixed, ledge, Vec3::new(1., 0.071, 0.43), copper())?;
            beam(
                &mut fixed,
                Vec3::Y * 0.32,
                ledge - Vec3::X * 0.31,
                0.063,
                iron(),
            )?;
            for (i, s) in stand.cast.iter().enumerate() {
                moving(
                    Part::Dinner(i),
                    supper(s.after.as_deref())?,
                    offset(at, ledge + Vec3::Y * 0.034),
                );
            }
        }
        Kind::Landing => {
            let hook = Vec3::new(0.44, 2.19, 0.);
            beam(&mut fixed, Vec3::Y * 2.19, hook, 0.088, copper())?;
            let lens = hook - Vec3::Y * 0.34;
            drum(&mut fixed, lens, Vec3::Y, 0.155, 0.514, iron())?;
            for d in [-1., 1.] {
                drum(
                    &mut fixed,
                    lens + Vec3::Y * d * 0.295,
                    Vec3::Y,
                    0.234,
                    0.083,
                    brass(),
                )?;
            }
            let mut flash = Mesh::new();
            drum(
                &mut flash,
                Vec3::ZERO,
                Vec3::Y,
                0.183,
                0.478,
                rgb(68, 247, 140),
            )?;
            flash.set_surface_material(SurfaceMaterial {
                emission: 5.,
                ..SurfaceMaterial::DEFAULT
            });
            moving(Part::Flash, flash, offset(at, lens));
        }
        Kind::Wrack => {
            for i in 1..8 {
                block(
                    &mut fixed,
                    Vec3::new(0., 0.11 * i as f32, 0.069),
                    Vec3::new(0.106, 0.022, 0.04),
                    brass(),
                )?;
            }
            moving(
                Part::Boards,
                wrack()?,
                offset(at, Vec3::new(0.56, 0., 0.18)).with_pitch_deg(-8.),
            );
        }
    }
    metal(&mut fixed);
    art.levels(vec![(fixed, 100.)], at);
    Ok(())
}

fn line(d: f32) -> EngineResult<Mesh> {
    Mesh::cylinder(
        Vec3::Y * (0.5 * d),
        Vec3::Y,
        0.018,
        1.,
        7,
        rgb(193, 149, 84),
    )
}

fn paper() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    drum(&mut m, Vec3::Y * 1.2, Vec3::Y, 0.079, 3.15, iron())?;
    for y in [0.26, 0.83, 1.8, 2.69] {
        drum(&mut m, Vec3::Y * y, Vec3::Y, 0.106, 0.075, brass())?;
    }
    let p = Vec3::new(0., 1.183, 0.103);
    block(&mut m, p, Vec3::new(0.53, 0.57, 0.077), patina())?;
    block(
        &mut m,
        p + Vec3::Z * 0.042,
        Vec3::new(0.434, 0.497, 0.018),
        rgb(249, 225, 171),
    )?;
    for i in 0..5 {
        let w = if i == 0 {
            0.22
        } else {
            0.32 - (i % 3) as f32 * 0.043
        };
        block(
            &mut m,
            p + Vec3::new(w / 2. - 0.16, 0.18 - i as f32 * 0.05, 0.052),
            Vec3::new(w, 0.013, 0.008),
            iron(),
        )?;
    }
    drum(
        &mut m,
        p + Vec3::new(0.08, -0.138, 0.064),
        Vec3::Z,
        0.072,
        0.041,
        rgb(182, 33, 24),
    )?;
    Ok(m)
}

fn basket() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    let reed = rgb(201, 147, 78);
    for i in 0..8 {
        m.append_translated(
            &torus(0.264 + 0.009 * i as f32, 0.022, 16, 5, reed)?,
            Vec3::Y * (-0.89 + 0.037 * i as f32),
        )?;
    }
    drum(&mut m, -Vec3::Y * 0.883, Vec3::Y, 0.267, 0.04, reed)?;
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let d = Vec3::new(a.sin(), 0., a.cos());
        let lip = d * 0.317 - Vec3::Y * 0.609;
        beam(&mut m, d * 0.259 - Vec3::Y * 0.913, lip, 0.037, copper())?;
        if i % 4 == 0 {
            beam(&mut m, lip, Vec3::ZERO, 0.023, reed)?;
        }
    }
    Ok(m)
}

fn balloon() -> EngineResult<Mesh> {
    let mut m = Mesh::ball(Vec3::Y * 0.91, 0.45, rgb(234, 114, 49))?;
    drum(&mut m, Vec3::Y * 0.135, Vec3::Y, 0.146, 0.272, iron())?;
    drum(&mut m, Vec3::Y * 0.138, Vec3::Y, 0.16, 0.063, brass())?;
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        let side = Vec3::new(a.sin(), 0., a.cos());
        beam(
            &mut m,
            side * 0.12 + Vec3::Y * 0.24,
            side * 0.445 + Vec3::Y * 0.91,
            0.024,
            brass(),
        )?;
    }
    m.append_translated(
        &torus(0.45, 0.035, 20, 6, rgb(244, 212, 111))?,
        Vec3::Y * 0.91,
    )?;
    Ok(m)
}

fn bell() -> EngineResult<Mesh> {
    let mut m = lathe(
        &[
            (0.273, -0.593),
            (0.271, -0.555),
            (0.187, -0.488),
            (0.142, -0.226),
            (0.02, -0.154),
        ],
        20,
        brass(),
        Facing::Out,
        &|_, _| true,
    )?;
    drum(&mut m, -Vec3::Y * 0.32, Vec3::Y, 0.034, 0.65, iron())?;
    m.append_translated(&Mesh::ball(Vec3::Y * -0.644, 0.076, copper())?, Vec3::ZERO)?;
    Ok(m)
}

fn supper(after: Option<&str>) -> EngineResult<Mesh> {
    let c = match after {
        Some("a_debt_in_brass") => rgb(227, 173, 70),
        Some("a_place_at_the_table") => rgb(198, 53, 24),
        Some(_) => rgb(227, 127, 49),
        None => rgb(141, 112, 91),
    };
    let mut m = Mesh::new();
    for x in [-0.202, 0.202] {
        let p = Vec3::X * x;
        m.append_translated(
            &lathe(
                &[(0.108, 0.), (0.122, 0.021), (0.18, 0.14)],
                16,
                patina(),
                Facing::Out,
                &|_, _| true,
            )?,
            p,
        )?;
        drum(&mut m, p + Vec3::Y * 0.128, Vec3::Y, 0.17, 0.02, c)?;
        m.append_translated(&torus(0.18, 0.014, 16, 5, brass())?, p + Vec3::Y * 0.14)?;
        if after.is_some() {
            beam(&mut m, p, p + Vec3::new(0.072, 0.33, 0.), 0.028, copper())?;
        }
    }
    Ok(m)
}

fn wrack() -> EngineResult<Mesh> {
    let mut m = Mesh::new();
    for i in 0..3 {
        block(
            &mut m,
            Vec3::new(i as f32 * 0.239 - 0.24, 0.233, 0.),
            Vec3::new(0.233, 1.02 - 0.055 * i as f32, 0.08),
            rgb(52, 106, 82),
        )?;
    }
    block(
        &mut m,
        Vec3::new(0., 0.277, 0.067),
        Vec3::new(0.625, 0.125, 0.086),
        brass(),
    )?;
    block(
        &mut m,
        Vec3::new(0., 0.277, 0.114),
        Vec3::new(0.495, 0.067, 0.021),
        iron(),
    )?;
    for (x, y, w, h) in [
        (-0.122, 0.51, 0.037, 0.2),
        (0.12, 0.562, 0.035, 0.091),
        (0.018, 0.457, 0.034, 0.085),
        (0.07, 0.608, 0.136, 0.031),
        (0.07, 0.513, 0.136, 0.031),
        (0.07, 0.419, 0.136, 0.031),
    ] {
        block(
            &mut m,
            Vec3::new(x, y, 0.057),
            Vec3::new(w, h, 0.05),
            brass(),
        )?;
    }
    for i in 0..14 {
        let a = i as f32 * 2.41;
        let p = Vec3::new(0.295 * a.sin(), 0.097 + 0.103 * a.cos(), 0.058);
        m.append_translated(&Mesh::ball(p, 0.058, rgb(78, 57, 104))?, Vec3::ZERO)?;
    }
    Ok(m)
}
