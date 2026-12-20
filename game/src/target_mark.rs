//! The sign on the unit a player has targeted (Arnd, 2026-12-11; concepts
//! and paint-overs in project files `target-marker/`): a thin glowing ring
//! on the ground under its feet and a small chevron over its name, both in
//! its stance to the player (`data/ui.json` `target_marker`). In co-op a
//! party member's target has a thinner dashed ring in the party colour.
//!
//! The ring is an Engine decal (moved every frame, no mesh, nothing built
//! while playing); the chevron is Engine's label mark (`Label::mark`) on a
//! named body, or drawn by the HUD over a wild animal without a name.

use crate::fx::Bodies;
use crate::host::{Host, Stance};
use crate::intent::PlayerId;
use crate::pick::Pickable;
use engine::prelude::*;
use solvane_rules::endgame::{hex_rgb, TargetMarker};
use solvane_rules::UnitId;

/// Side of the ring images (texels).
const TEXELS: usize = 256;

/// A unit that carries a sign this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marked {
    pub unit: UnitId,
    /// The player's own target (ring and chevron), else a party member's
    /// (dashed ring only).
    pub own: bool,
    pub stance: Stance,
}

/// Who carries a sign: `mine` (own), then each party member's living
/// target that is not already marked, in order, without repeats.
pub fn choose(mine: Option<UnitId>, party: &[UnitId]) -> Vec<(UnitId, bool)> {
    let mut out: Vec<(UnitId, bool)> = mine.into_iter().map(|u| (u, true)).collect();
    for u in party {
        if !out.iter().any(|(m, _)| m == u) {
            out.push((*u, false));
        }
    }
    out
}

/// This frame's signs for player `who`: their own living target, and in
/// co-op the living targets of the others.
pub fn marked(host: &Host, who: PlayerId) -> Vec<Marked> {
    let f = host.fight();
    let living = |u: UnitId| f.unit(u).alive();
    let me = host.player(who).map(|p| p.unit);
    let mine = me.and_then(|u| f.unit(u).target()).filter(|t| living(*t));
    let party: Vec<UnitId> = host
        .players()
        .filter(|(p, _)| *p != who)
        .filter_map(|(_, a)| f.unit(a.unit).target())
        .filter(|t| living(*t) && Some(*t) != me)
        .collect();
    choose(mine, &party)
        .into_iter()
        .map(|(unit, own)| Marked {
            unit,
            own,
            stance: host.stance(unit, who),
        })
        .collect()
}

/// The colour of a sign.
pub fn color(cfg: &TargetMarker, m: &Marked) -> Color {
    let c = &cfg.colors;
    let hex = if !m.own {
        &c.party
    } else {
        match m.stance {
            Stance::Hostile => &c.hostile,
            Stance::Wary => &c.wary,
            Stance::Calm => &c.calm,
            Stance::Friend => &c.friend,
        }
    };
    let [r, g, b] = hex_rgb(hex).unwrap_or([255, 255, 255]);
    rgb(r, g, b)
}

/// How far the ring's box reaches above and below the feet: the configured
/// reach for slopes, but under the back of a four-footed body (a wolf's back
/// is level and lies within 2 m of its feet, so the ring was printed on it).
pub fn ring_depth(depth_m: f32, height_m: f32) -> f32 {
    depth_m.min((0.45 * height_m).max(0.3))
}

/// A ring image (RGBA8, white, alpha = coverage): a crisp band near the
/// edge with four short notches pointing in; `dashed`, a thinner band cut
/// into sixteen dashes.
pub fn ring_image(dashed: bool) -> Vec<u8> {
    let n = TEXELS;
    let half = n as f32 * 0.5;
    let px = 1.0 / half; // one texel in radius units
    let (inner, outer) = if dashed { (0.90, 0.97) } else { (0.87, 0.97) };
    let edge = |d: f32| (0.5 - d / (1.5 * px)).clamp(0.0, 1.0); // d: distance outside
    let mut out = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5 - half) / half;
            let dy = (y as f32 + 0.5 - half) / half;
            let r = (dx * dx + dy * dy).sqrt();
            let ang = dy.atan2(dx);
            let band = edge((inner - r).max(r - outer));
            let mut a = band;
            if dashed {
                // Sixteen dashes, 60 % on: `outside` is how far (along the
                // circle) a point lies into a gap, negative on a dash.
                let seg = std::f32::consts::TAU / 16.0 * r;
                let t = (ang / std::f32::consts::TAU * 16.0).rem_euclid(1.0);
                let outside = if t >= 0.6 {
                    (t - 0.6).min(1.0 - t) * seg
                } else {
                    -t.min(0.6 - t) * seg
                };
                a *= edge(outside);
            } else {
                // Notches at the four quarters: wedges from the band inwards.
                let q = (ang / std::f32::consts::FRAC_PI_2).round() * std::f32::consts::FRAC_PI_2;
                let off = (ang - q).abs() * r; // distance along the circle
                let depth = 0.13;
                let into = (inner - r).clamp(0.0, depth);
                let width = 0.05 * (1.0 - into / depth);
                let notch = if r <= inner + px && r >= inner - depth {
                    edge(off - width)
                } else {
                    0.0
                };
                // A faint hairline inside, so the ring reads as etched.
                let hair = edge((r - 0.78).abs() - 0.006) * 0.35;
                a = a.max(notch).max(hair);
            }
            let i = (y * n + x) * 4;
            out[i..i + 3].copy_from_slice(&[255, 255, 255]);
            out[i + 3] = (a.clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    out
}

/// The rings on the ground and the chevrons over names, kept in the world.
pub struct TargetMarks {
    solid: DecalKind,
    dashed: DecalKind,
    rings: Vec<DecalId>,
    /// Bodies whose name carries a mark now (to take it off again).
    labelled: Vec<EntityId>,
    /// Own target without a name: where its chevron goes (head top) and colour.
    loose: Option<(Vec3, Color)>,
    pub shown: usize,
}

impl TargetMarks {
    /// Adds the two ring images to the world (once, at setup).
    pub fn new(world: &mut World) -> EngineResult<Self> {
        let solid = world.add_decal_image(&ring_image(false), TEXELS, TEXELS, 0.6)?;
        let dashed = world.add_decal_image(&ring_image(true), TEXELS, TEXELS, 0.6)?;
        Ok(Self {
            solid,
            dashed,
            rings: vec![],
            labelled: vec![],
            loose: None,
            shown: 0,
        })
    }

    /// This frame's signs: `targets` are where every unit stands (the
    /// click list), `bodies` their entities (for the name marks).
    pub fn update(
        &mut self,
        world: &mut World,
        cfg: &TargetMarker,
        marks: &[Marked],
        targets: &[Pickable],
        bodies: &Bodies,
    ) -> EngineResult<()> {
        for id in self.rings.drain(..) {
            world.remove_decal(id);
        }
        let mut now_labelled = vec![];
        self.loose = None;
        for m in marks {
            let Some(p) = targets.iter().find(|p| p.unit == m.unit) else {
                continue;
            };
            let c = color(cfg, m);
            let (scale, glow, opacity, kind) = if m.own {
                (cfg.ring.scale, cfg.ring.glow, cfg.ring.opacity, self.solid)
            } else {
                let r = &cfg.party_ring;
                (r.scale, r.glow, r.opacity, self.dashed)
            };
            let radius = (p.radius_m * scale).clamp(cfg.ring.min_m, cfg.ring.max_m);
            // A slow turn, so the notches live a little.
            let angle = if m.own {
                world.time() * 0.35
            } else {
                -world.time() * 0.2
            };
            self.rings.push(
                world.spawn_decal(
                    Decal::new(kind, p.feet + Vec3::Y * 0.05, Vec3::Y, radius * 2.0)
                        .depth(ring_depth(cfg.ring.depth_m, p.height_m))
                        .angle(angle)
                        .tint(c)
                        .opacity(opacity)
                        .emission(glow),
                )?,
            );
            if !m.own {
                continue;
            }
            let named = bodies
                .get(m.unit)
                .map(|b| b.entity)
                .filter(|e| world.get::<Label>(*e).is_some());
            match named {
                Some(e) => {
                    if let Some(l) = world.get_mut::<Label>(e) {
                        l.mark = Some(c);
                        l.mark_size = cfg.chevron.size;
                    }
                    now_labelled.push(e);
                }
                None => self.loose = Some((p.feet + Vec3::Y * (p.height_m + 0.35), c)),
            }
        }
        for e in self.labelled.drain(..) {
            if !now_labelled.contains(&e) {
                if let Some(l) = world.get_mut::<Label>(e) {
                    l.mark = None;
                }
            }
        }
        self.labelled = now_labelled;
        self.shown = self.rings.len();
        Ok(())
    }

    /// The chevron over a target without a name (a wild animal): drawn on
    /// the HUD at its head, the way Engine draws a marked name's.
    pub fn draw_loose(&self, frame: &Frame, world: &World, cfg: &TargetMarker) {
        let Some((at, c)) = self.loose else {
            return;
        };
        let ctx = frame.ui.ctx();
        let screen = ctx.screen_rect();
        let Some(p) = world.screen_point(at, screen.width(), screen.height()) else {
            return;
        };
        let bob = (frame.time * std::f32::consts::TAU * cfg.chevron.bob_hz).sin();
        let painter = ctx.layer_painter(engine::egui::LayerId::new(
            engine::egui::Order::Background,
            engine::egui::Id::new("target_chevron"),
        ));
        let tip = engine::egui::pos2(
            screen.min.x + p.x,
            screen.min.y + p.y - 3.0 - (1.0 + bob) * cfg.chevron.bob,
        );
        engine::hud::chevron(&painter, tip, cfg.chevron.size, c, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_target_comes_first_and_party_targets_once() {
        assert_eq!(choose(None, &[]), vec![]);
        assert_eq!(
            choose(Some(4), &[4, 7, 7, 9]),
            vec![(4, true), (7, false), (9, false)]
        );
        assert_eq!(choose(None, &[3]), vec![(3, false)]);
    }

    #[test]
    fn the_ring_never_reaches_a_beasts_back() {
        // A wolf (0.9 m) stands with its back at about 0.7 m.
        assert!(ring_depth(2.0, 0.9) < 0.6);
        // A tall body keeps reach for a slope, but stays below its shoulders.
        let tall = ring_depth(2.0, 1.8);
        assert!(tall > 0.7 && tall < 1.2);
        assert!(ring_depth(2.0, 0.3) >= 0.3);
    }

    #[test]
    fn the_rings_are_rings() {
        let a = |img: &[u8], x: usize, y: usize| img[(y * TEXELS + x) * 4 + 3];
        let c = TEXELS / 2;
        for dashed in [false, true] {
            let img = ring_image(dashed);
            assert_eq!(img.len(), TEXELS * TEXELS * 4);
            assert_eq!(a(&img, c, c), 0, "nothing in the middle");
            assert_eq!(a(&img, 0, 0), 0, "nothing in the corners");
            // On the band, somewhere round the circle, it is solid.
            let on = (0..64)
                .filter(|k| {
                    let t = *k as f32 / 64.0 * std::f32::consts::TAU;
                    let r = 0.94 * TEXELS as f32 * 0.5;
                    let x = (c as f32 + r * t.cos()) as usize;
                    let y = (c as f32 + r * t.sin()) as usize;
                    a(&img, x, y) > 200
                })
                .count();
            if dashed {
                assert!((20..=52).contains(&on), "dashes with gaps: {on} of 64");
            } else {
                assert!(on >= 60, "a closed band: {on} of 64");
            }
        }
    }
}
