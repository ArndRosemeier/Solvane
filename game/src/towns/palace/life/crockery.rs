//! The china that carries itself: supper floats from the kitchen up to the
//! crown and comes back empty, and a file of wooden spoons marches the low way
//! under the sun stairs, over and over. All of it by the world's clock, but
//! for the step aside for whoever stands in the way.
use super::kitchen::{steam, Plume};
use super::*;
use solvane_base::flat;
use std::f32::consts::TAU;

mod route;
use route::Route;

/// Parties under way on the long way to supper, and files of spoons.
const PARTIES: usize = 6;
const FILES: usize = 4;
const FLY_MPS: f64 = 1.75;
const MARCH_MPS: f64 = 2.3;
/// Beyond this nothing is drawn: a cup is a speck long before.
const SEEN_M: f32 = 95.;
/// How near a piece lets the player come, and how near is a bump.
const SHY_M: f32 = 1.35;
const BUMP_M: f32 = 0.62;

/// A piece of the procession, and its place in it.
#[derive(Clone, Copy)]
struct Bearer {
    model: &'static str,
    scale: f32,
    /// How far behind the first, m; to the side; over the way.
    behind: f32,
    side: f32,
    high: f32,
    /// It falls behind, and hurries.
    dawdles: bool,
}

const fn bearer(model: &'static str, scale: f32, behind: f32, side: f32, high: f32) -> Bearer {
    Bearer { model, scale, behind, side, high, dawdles: false }
}

/// Larger than on a table: the halls are wide, and it is seen against bright glass.
const SUPPER: [Bearer; 9] = [
    bearer("palace_candelabrum", 1.7, 0., 0., -0.1),
    bearer("palace_tureen", 2.1, 1.5, 0.05, 0.),
    bearer("palace_tray", 1.8, 3.2, -0.05, -0.05),
    bearer("palace_cloche", 2., 3.2, -0.05, 0.0),
    bearer("palace_plates", 2., 4.65, 0.08, 0.),
    bearer("palace_teapot", 2.3, 5.7, 0.08, 0.1),
    bearer("palace_cup", 2.5, 6.7, -0.2, 0.22),
    bearer("palace_cup", 2.5, 7.5, 0.22, 0.02),
    Bearer { dawdles: true, ..bearer("palace_cup", 2.5, 8.4, -0.05, 0.16) },
];
/// The cloche rides on the tray.
const TRAY: usize = 2;
const CLOCHE: usize = 3;
const TUREEN: usize = 1;

/// Five spoons, the tallest first.
const SPOONS: [f32; 5] = [3., 2.7, 2.5, 2.3, 1.9];

/// One floating thing: what it keeps between frames is only its shyness.
struct Piece {
    entity: usize,
    aside: Vec3,
    /// How much it still rocks from a bump.
    rock: f32,
    seen: bool,
}

pub(super) struct Crockery {
    cast: Cast,
    origin: Vec3,
    supper: Route,
    low_way: Route,
    parties: Vec<Vec<Piece>>,
    files: Vec<Vec<Piece>>,
    /// Off the nearest tureen on its way up.
    steam: Plume,
    clinked: f64,
}

/// Where a piece is and how it is held, before it minds anybody.
struct Pose {
    at: Vec3,
    turn: Quat,
}

impl Bearer {
    /// `s` is how far the head of the party is along the way.
    fn pose(&self, way: &Route, s: f32, t: f32, k: usize, empty: bool) -> Pose {
        let own = k as f32 * 1.9;
        let mut back = self.behind;
        let mut lean = 0.;
        if self.dawdles {
            // It stops to look at something, sees the others go, and runs.
            let c = (t / 19. + 0.13 * own).rem_euclid(1.);
            let lag = if c < 0.72 { solvane_base::ease::ease(c / 0.72) } else { 1. - solvane_base::ease::ease(((c - 0.72) / 0.2).min(1.)) };
            back += 2.9 * lag;
            lean = if (0.72..0.92).contains(&c) { ((c - 0.72) / 0.2 * TAU * 0.5).sin() } else { 0. };
        }
        let step = way.at(s - back);
        let lively = if empty { 1.7 } else { 1. };
        let bob = (t * 1.7 + own).sin() * 0.055 * lively + (t * 3.1 + own * 2.).sin() * 0.02 * lively;
        let sway = (t * 1.15 + own).sin();
        // Going home the cups are light: they lie over and swing round.
        let tipsy = if empty { 16. + 14. * (t * 1.3 + own).sin() } else { 3. * sway };
        let mut turn = Quat::from_rotation_y(flat::yaw_along_x(step.dir).to_radians());
        if empty && self.model == "palace_cup" {
            turn *= Quat::from_rotation_y(t * 0.9 + own);
        }
        turn *= Quat::from_rotation_x((step.bank * 26. + tipsy * 0.6).to_radians());
        turn *= Quat::from_rotation_z((-24. * lean + 2.5 * sway * lively).to_radians());
        Pose { at: step.at + step.side * (self.side + 0.05 * sway) + Y * (self.high + bob), turn }
    }
}

/// A spoon on the march: bowl up, a hop to every step, in time with the others.
fn march(way: &Route, s: f32, t: f32, k: usize, tall: f32) -> Pose {
    let step = way.at(s - 0.62 * k as f32);
    let foot = t * 2. + 0.5 * (k % 2) as f32;
    let hop = (foot * TAU * 0.5).sin().abs();
    let nod = (foot * TAU).sin();
    let stand = Quat::from_rotation_y(flat::yaw_of(step.dir).to_radians())
        * Quat::from_rotation_x((7. + 6. * nod).to_radians())
        * Quat::from_rotation_z((9. * (foot * TAU * 0.5).sin()).to_radians());
    // The bowl of the model lies at -Z: that end goes up, its hollow ahead.
    let upright = Quat::from_rotation_x(TAU / 4.);
    Pose { at: step.at + Y * (0.159 * tall + 0.16 * hop), turn: stand * upright }
}

impl Piece {
    /// Out of the way of the player's body and of their eye. True when it was nearly walked into.
    fn mind(&mut self, at: Vec3, see: &Seen<'_>) -> bool {
        let mut away = Vec3::ZERO;
        let mut bumped = false;
        let chest = see.who.feet.map(|p| (p + Y * 0.9, 1.25));
        for (body, tall) in chest.into_iter().chain([(see.eye, 0.5)]) {
            let d = at + self.aside * 0.5 - body;
            let flat = d.with_y(0.);
            let near = flat.length();
            if d.y.abs() < tall + 0.7 && near < SHY_M {
                let out = if near > 0.05 { flat / near } else { X };
                away += out * (SHY_M - near) + Y * 0.35 * (1. - near / SHY_M);
                bumped |= near < BUMP_M && d.y.abs() < tall;
            }
        }
        let quick = 1. - (-7. * see.dt).exp();
        self.aside += (away.clamp_length_max(1.3) - self.aside) * quick;
        self.rock *= (-1.6 * see.dt).exp();
        if bumped && self.rock < 0.25 {
            self.rock = 1.;
            return true;
        }
        false
    }

    fn put(&mut self, cast: &Cast, world: &mut World, pose: &Pose, scale: f32, t: f32) -> EngineResult<()> {
        if !self.seen {
            self.seen = true;
            cast.show(world, self.entity, true)?;
        }
        let p = pose.at + self.aside;
        let rock = Quat::from_rotation_z((t * 17.).sin() * 0.3 * self.rock) * Quat::from_rotation_x((t * 13.).sin() * 0.2 * self.rock);
        cast.put(world, self.entity, Place::new(p.x, p.y, p.z).with_rotation(rock * pose.turn).with_scale(scale))
    }

    fn hide(&mut self, cast: &Cast, world: &mut World) -> EngineResult<()> {
        if self.seen {
            self.seen = false;
            self.aside = Vec3::ZERO;
            cast.show(world, self.entity, false)?;
        }
        Ok(())
    }
}

impl Crockery {
    pub fn prepare(house: &Palace) -> EngineResult<Self> {
        let mut cast = Cast::default();
        let origin = house.origin;
        let foot = Place::new(origin.x, origin.y, origin.z);
        let mut group = |models: &[PreparedMesh]| -> Vec<Piece> {
            models
                .iter()
                .map(|m| Piece { entity: cast.add(m.clone(), foot), aside: Vec3::ZERO, rock: 0., seen: true })
                .collect()
        };
        let china = SUPPER.iter().map(|b| Ok(prop(b.model)?.prepare())).collect::<EngineResult<Vec<_>>>()?;
        let spoon = prop("palace_spoon")?.prepare();
        let spoons = vec![spoon; SPOONS.len()];
        Ok(Self {
            supper: Route::supper(house),
            low_way: Route::low_way(house),
            parties: (0..PARTIES).map(|_| group(&china)).collect(),
            files: (0..FILES).map(|_| group(&spoons)).collect(),
            steam: Plume::new(steam(origin, 0.26).with_rate(5.)),
            clinked: 0.,
            cast,
            origin,
        })
    }

    fn supper(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        let t = (see.now.seconds % 3600.) as f32;
        let mut hot: Option<(f32, Vec3)> = None;
        for (g, party) in self.parties.iter_mut().enumerate() {
            let s = self.supper.party(see.now.seconds * FLY_MPS, g, PARTIES);
            let head = self.origin + self.supper.at(s - 3.).at;
            let far = see.eye.distance(head);
            if far > SEEN_M {
                party.iter_mut().try_for_each(|p| p.hide(&self.cast, world))?;
                continue;
            }
            let empty = s > self.supper.served;
            for (k, (piece, bearer)) in party.iter_mut().zip(&SUPPER).enumerate() {
                let mut pose = bearer.pose(&self.supper, s, t + 40. * g as f32, if k == CLOCHE { TRAY } else { k }, empty);
                pose.at += self.origin;
                if k == CLOCHE {
                    pose.at += pose.turn * Y * 0.035;
                }
                let near = piece.mind(pose.at, see);
                if near && see.now.seconds - self.clinked > 0.7 {
                    self.clinked = see.now.seconds;
                    see.heard.push(("china_clink", pose.at));
                }
                // The supper is eaten: what covered it stays with the cook's friends upstairs.
                if k == CLOCHE && empty {
                    piece.hide(&self.cast, world)?;
                    continue;
                }
                piece.put(&self.cast, world, &pose, bearer.scale, t)?;
                if k == TUREEN && !empty && hot.is_none_or(|(d, _)| far < d) {
                    hot = Some((far, pose.at + piece.aside + pose.turn * Y * 0.8));
                }
            }
            // The cup that comes running touches the one before it.
            let c = f64::from((t + 40. * g as f32) / 19. + 0.13 * 7. * 1.9);
            if c.rem_euclid(1.) > 0.92 && see.now.seconds - self.clinked > 4. && far < 16. {
                self.clinked = see.now.seconds;
                see.heard.push(("china_clink", head));
            }
        }
        let hot = hot.filter(|(far, _)| *far < 45.);
        if let Some((_, at)) = hot {
            self.steam.follow(world, at)?;
        }
        self.steam.show(world, hot.is_some())
    }

    fn spoons(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        let t = (see.now.seconds % 3600.) as f32;
        for (g, file) in self.files.iter_mut().enumerate() {
            let s = self.low_way.party(see.now.seconds * MARCH_MPS, g, FILES);
            let far = see.eye.distance(self.origin + self.low_way.at(s - 1.2).at);
            if far > SEEN_M {
                file.iter_mut().try_for_each(|p| p.hide(&self.cast, world))?;
                continue;
            }
            for (k, (piece, tall)) in file.iter_mut().zip(SPOONS).enumerate() {
                let mut pose = march(&self.low_way, s, t, k, tall);
                pose.at += self.origin;
                piece.mind(pose.at, see);
                piece.put(&self.cast, world, &pose, tall, t)?;
            }
            // A wooden foot now and then, while they pass close by.
            if far < 12. && (t * 0.5).rem_euclid(1.) < see.dt * 0.5 {
                see.heard.push(("kitchen_tap", self.origin + self.low_way.at(s).at));
            }
        }
        Ok(())
    }
}

impl Part for Crockery {
    fn enter(&mut self, world: &mut World) -> EngineResult<bool> {
        self.cast.enter(world, 4)
    }

    fn step(&mut self, world: &mut World, see: &mut Seen<'_>) -> EngineResult<()> {
        self.supper(world, see)?;
        self.spoons(world, see)
    }

    fn leave(&mut self, world: &mut World) {
        self.steam.leave(world);
        self.cast.leave(world);
    }
}
