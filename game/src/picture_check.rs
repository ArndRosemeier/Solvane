//! `SOLVANE_DEMO=painting`: up to a picture of the Grand Athenaeum with the
//! dungeonometer in the bags, into it, and out at the place it shows.
//! `SOLVANE_PAINTING=<id>` names the picture (the Sky-Roost). It hangs in
//! Cinderwick, so start there:
//!
//! ```text
//! SOLVANE_DEMO=painting SOLVANE_START=cinderwick python <Engine>/tools/verify.py solvane_game --manifest-path Cargo.toml --frames 1150 --shots 300,600,900
//! ```

use crate::host::{Event, Host, PictureGate};
use crate::intent::{Intent, PlayerId};
use engine::flat;
use engine::prelude::*;
use solvane_rules::quests::Keepsake;

/// The hall has this long to come in round the player.
const SETTLE_S: f32 = 6.;
/// The walk begins so far before the wall and so far beside the picture, on
/// the gallery, where the picture still sleeps.
const FROM_M: [f32; 2] = [3.6, 7.];
/// Longest walk to the canvas, and longest way through it (s).
const WALK_S: f32 = 8.;
const TRIP_S: f32 = 90.;
/// On the way the player stops so near to the canvas and looks for so long:
/// the picture lets them stand, and its place begins to load.
const LOOKS_M: f32 = 2.6;
const LOOKS_S: f32 = 4.;

pub struct PictureCheck {
    id: String,
    step: u8,
    at: f32,
    looked_from_near: bool,
    /// Since when the player stands and looks.
    looks: Option<f32>,
    refused: Option<String>,
    landed_m: Option<f32>,
}

impl PictureCheck {
    pub fn from_setting(demo: Option<&str>) -> Option<Self> {
        (demo? == "painting").then(|| Self {
            id: engine::env::text("SOLVANE_PAINTING").unwrap_or_else(|| "sky_roost_of_vaelryx".into()),
            step: 0,
            at: 0.,
            looked_from_near: false,
            looks: None,
            refused: None,
            landed_m: None,
        })
    }

    pub fn saw(&mut self, e: &Event, who: PlayerId) {
        if let Event::PictureRefused { who: w, why } = e {
            if *w == who {
                self.refused = Some(why.clone());
            }
        }
    }

    pub fn step(&mut self, host: &mut Host, who: PlayerId, feet: Vec3, now: f32) -> Vec<Intent> {
        let go = |forward: f32| Intent::Move { forward, right: 0. };
        let Some(gate) = host.picture(&self.id).cloned() else { return vec![] };
        let next = |me: &mut Self| {
            me.step += 1;
            me.at = now;
        };
        match self.step {
            0 if now > 3. => {
                let from = before(&gate);
                host.grant_for_demo(who, Keepsake::Dungeonometer);
                host.put_player(who, from.to_array(), flat::yaw_to(from, gate.canvas()));
                next(self);
            }
            1 if now > self.at + SETTLE_S && feet.distance(before(&gate)) < 1.5 => {
                next(self);
                return vec![Intent::Face { yaw_deg: flat::yaw_to(feet, gate.canvas()) }, go(1.)];
            }
            2 => {
                self.looked_from_near |= host.pictures_wake() && host.picture_near(who, 6.).is_some_and(|g| g.id == self.id);
                if feet.distance(Vec3::from_array(gate.far.at)) < 6. || now > self.at + WALK_S + LOOKS_S + TRIP_S {
                    self.landed_m = Some(feet.distance(Vec3::from_array(gate.far.at)));
                    next(self);
                    return vec![go(0.)];
                }
                // In a bend, as one comes along the gallery and turns to it.
                let [sin, cos] = flat::toward(gate.near.yaw_deg);
                let canvas = Vec3::from_array(gate.canvas());
                let aside = (feet - canvas).dot(Vec3::new(cos, 0., -sin)).abs();
                if self.looks.is_none() && flat::dist(feet, canvas) < LOOKS_M {
                    self.looks = Some(now);
                    return vec![go(0.)];
                }
                let walks = self.looks.is_none_or(|since| now > since + LOOKS_S);
                let aim = canvas + Vec3::new(sin, 0., cos) * 0.55 * aside;
                return vec![Intent::Face { yaw_deg: flat::yaw_to(feet, aim) }, go(if walks { 1. } else { 0. })];
            }
            _ => {}
        }
        vec![]
    }

    pub fn check(&self, world: &mut World) {
        world.report("painting step", self.step);
        if let Some(m) = self.landed_m {
            world.check("the picture woke as the player came near", self.looked_from_near);
            world.check("nobody was turned away", self.refused.is_none());
            world.check("the player came out where the picture leads", m < 6.);
        }
    }
}

fn before(gate: &PictureGate) -> Vec3 {
    let [sin, cos] = flat::toward(gate.near.yaw_deg);
    let [out, aside] = FROM_M;
    Vec3::from_array(gate.near.at) + Vec3::new(sin * out + cos * aside, 0., cos * out - sin * aside)
}
