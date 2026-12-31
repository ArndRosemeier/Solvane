//! Prisoners as data (`encounters/<map>.json`, `captives`): who they are, where they are kept
//! at work, whose camps guard them and which way they run once those are dead. Loading turns
//! each gang into an ordinary camp. What they do is `host_captives.rs`.

use super::crew::Member;
use super::{Camp, Patrol};
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Captives {
    /// Its camp has this id.
    pub id: String,
    pub name: String,
    /// The camps that keep them. A crew's pair is the camp `<crew>_<pair>`.
    pub guards: Vec<String>,
    /// The way they face at their work.
    pub yaw_deg: f32,
    /// Everybody a `captive` of the bestiary: `at` is metres to their right and behind them, as they
    /// face their work at the first point of `way`.
    pub mobs: Vec<Member>,
    /// Out, `[x, y, z]`, each point in a straight walk from the one before. At the first they
    /// work, and at the last they are gone.
    pub way: Vec<[f32; 3]>,
    /// The crew of which the nearest pair hears them run and comes to look.
    #[serde(default)]
    pub heard_by: Option<String>,
}

/// What a camp of prisoners has to do with others.
#[derive(Clone, Debug, engine_shelf::Keep)]
pub struct CaptivePart {
    pub guards: Vec<String>,
    pub yaw_deg: f32,
    pub heard_by: Option<String>,
    /// The way out. Once the camp is in the world, on the floor.
    pub way: Vec<[f32; 3]>,
}

impl Captives {
    pub fn camp(&self) -> Result<Camp, String> {
        if self.guards.is_empty() || self.mobs.is_empty() || self.way.len() < 2 {
            return Err(format!("captives {}: they have somebody who guards them, and a way out of two points or more", self.id));
        }
        let [x, y, z] = self.way[0];
        Ok(Camp {
            id: self.id.clone(),
            name: self.name.clone(),
            at: [x, z],
            y: Some(y),
            patrol: Some(Patrol {
                route: self.way.iter().map(|p| [p[0] - x, p[2] - z]).collect(),
                pause_s: [0.0; 2],
                floors: Some(self.way.iter().map(|p| p[1]).collect()),
            }),
            mobs: self.mobs.iter().map(Member::mob).collect(),
            captive: Some(CaptivePart { guards: self.guards.clone(), yaw_deg: self.yaw_deg, heard_by: self.heard_by.clone(), way: self.way.clone() }),
            ..Camp::empty()
        })
    }
}
