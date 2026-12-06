//! The view model: what the screens show, built from the host's state.
//!
//! The UI reads, never writes. Each screen draws from one view value and
//! answers with intents. A co-op guest rebuilds the same view from
//! snapshots, so nothing on screen may read the world directly.
//!
//! Engine-free.

use crate::host::{Event, Host, TICK_HZ};
use crate::intent::PlayerId;
use solvane_areas::SiteKind;

/// How long a place name stays on screen, seconds (with its fades).
pub const BANNER_S: f32 = 5.0;

/// The play screen's HUD.
#[derive(Clone, Debug, PartialEq)]
pub struct HudView {
    pub name: String,
    pub region: String,
    /// The named place the player stands at.
    pub site: Option<String>,
    /// Which way the player faces, in Engine's yaw (0 faces +Z = south;
    /// turning right lowers it, so west is 270).
    pub heading_deg: f32,
    pub pace: Pace,
    /// Things on the compass: landmarks always, other named places within
    /// [`COMPASS_NEAR_M`].
    pub marks: Vec<Mark>,
    /// A place name fading in and out as the player arrives.
    pub banner: Option<Banner>,
    /// The last refusal, for a short line ("You are in the air").
    pub refusal: Option<(&'static str, f32)>,
}

/// Named places closer than this show on the compass.
pub const COMPASS_NEAR_M: f32 = 250.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    Standing,
    Walking,
    Running,
    AutoRun,
    InTheAir,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub label: String,
    pub kind: SiteKind,
    /// Bearing from the player, in the same yaw as `heading_deg`.
    pub bearing_deg: f32,
    pub distance_m: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Banner {
    pub title: String,
    pub subtitle: Option<String>,
    /// Seconds since it appeared.
    pub age_s: f32,
}

impl Banner {
    /// 0..1: fades in over half a second, out over the last second.
    pub fn alpha(&self) -> f32 {
        let fade_in = (self.age_s / 0.5).clamp(0.0, 1.0);
        let fade_out = ((BANNER_S - self.age_s) / 1.0).clamp(0.0, 1.0);
        fade_in.min(fade_out)
    }
}

/// The HUD for `who`, or `None` before they joined.
pub fn hud(host: &Host, who: PlayerId) -> Option<HudView> {
    let p = host.player(who)?;
    let pace = if !p.grounded {
        Pace::InTheAir
    } else if p.speed_mps < 0.3 {
        Pace::Standing
    } else if p.auto_run {
        Pace::AutoRun
    } else if p.walk {
        Pace::Walking
    } else {
        Pace::Running
    };
    let (x, z) = (p.feet[0], p.feet[2]);
    let mut marks: Vec<Mark> = host
        .sites()
        .iter()
        .filter_map(|s| {
            let (dx, dz) = (s.at[0] - x, s.at[1] - z);
            let distance_m = s.distance(x, z);
            let show = s.kind == SiteKind::Landmark || distance_m < COMPASS_NEAR_M;
            (show && distance_m > 2.0).then(|| Mark {
                label: s.name.clone(),
                kind: s.kind,
                bearing_deg: dx.atan2(dz).to_degrees().rem_euclid(360.0),
                distance_m,
            })
        })
        .collect();
    marks.sort_by(|a, b| a.distance_m.total_cmp(&b.distance_m));

    let now = host.tick_count();
    let age = |tick: u64| (now - tick.min(now)) as f32 / TICK_HZ;
    // The newest arrival (or the region, when nothing else) that is still showing.
    let mut banner = None;
    let mut refusal = None;
    for e in host.recent_events().iter().rev() {
        let a = age(e.tick);
        if a > BANNER_S {
            break;
        }
        match &e.event {
            Event::Arrived { who: w, site, kind } if *w == who && banner.is_none() && *kind != SiteKind::Poi => {
                banner = Some(Banner { title: site.clone(), subtitle: Some(host.region().to_string()), age_s: a });
            }
            Event::EnteredRegion { who: w, region } if *w == who && banner.is_none() => {
                banner = Some(Banner { title: region.clone(), subtitle: host.continent().map(str::to_string), age_s: a });
            }
            Event::Refused { who: w, why } if *w == who && refusal.is_none() && a < 2.0 => {
                refusal = Some((why.message(), a));
            }
            _ => {}
        }
    }
    Some(HudView {
        name: p.name.clone(),
        region: host.region().to_string(),
        site: p.site.clone(),
        heading_deg: p.yaw_deg.rem_euclid(360.0),
        pace,
        marks,
        banner,
        refusal,
    })
}
