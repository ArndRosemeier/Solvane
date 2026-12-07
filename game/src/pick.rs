//! Clicking on a unit in the world (`data/ui.json` controls: "left mouse on
//! a unit or its nameplate"): which body lies under the cursor, and what
//! counts as a click when the same button also drags the camera.
//!
//! Engine-free maths: the game hands in the cursor ray and the bodies, and
//! does the rest (not through walls, the intent, the loot window).

use engine::prelude::{Vec2, Vec3};
use solvane_rules::UnitId;

/// A click is a press and release this quick, seconds...
pub const CLICK_S: f32 = 0.4;
/// ...with the cursor staying this near, pixels. More is a camera drag.
pub const CLICK_PX: f32 = 6.0;
/// Bodies are at least this wide to the cursor (their radius as a share of
/// their distance), so a rabbit or a far gnoll can still be hit.
pub const MIN_ANGLE: f32 = 0.012;

/// A body a click can land on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pickable {
    pub unit: UnitId,
    pub feet: Vec3,
    /// Standing height, metres.
    pub height_m: f32,
    /// Half its width, metres (generous: clicking is not fencing).
    pub radius_m: f32,
    /// Dead bodies lie down: a low mound at the feet.
    pub alive: bool,
}

/// What a click hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Picked {
    pub unit: UnitId,
    pub alive: bool,
    /// Metres along the ray.
    pub distance: f32,
}

/// The nearest points of the ray `eye + t * dir` (`t >= 0`, `dir` a unit
/// vector) and the segment `a..b`: `(t, distance between them)`.
fn ray_segment(eye: Vec3, dir: Vec3, a: Vec3, b: Vec3) -> (f32, f32) {
    let ab = b - a;
    let w = eye - a;
    let (bb, db, dw, bw) = (ab.length_squared(), dir.dot(ab), dir.dot(w), ab.dot(w));
    // s along the segment for the infinite line, clamped, then t for it.
    let denom = bb - db * db;
    let mut s = if denom > 1e-6 {
        ((bw - db * dw) / denom).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut t = db * s - dw;
    if t < 0.0 {
        // Behind the eye: the nearest ray point is the eye itself.
        t = 0.0;
        s = if bb > 1e-6 {
            (bw / bb).clamp(0.0, 1.0)
        } else {
            0.0
        };
    }
    (t, (eye + dir * t).distance(a + ab * s))
}

/// The body the ray hits: a standing body is a capsule from feet to head,
/// a dead one a mound at its feet. A living body wins over a corpse on the
/// same ray (the gnoll standing over its dead packmate); otherwise the
/// nearest wins.
pub fn ray(eye: Vec3, dir: Vec3, max_m: f32, bodies: &[Pickable]) -> Option<Picked> {
    let dir = dir.try_normalize()?;
    let mut best: Option<Picked> = None;
    for b in bodies {
        let r = b.radius_m.max(0.05);
        let (a, c, r) = if b.alive {
            let top = (b.height_m - r).max(r);
            (b.feet + Vec3::Y * r, b.feet + Vec3::Y * top, r)
        } else {
            let r = (b.height_m * 0.45).max(r);
            let at = b.feet + Vec3::Y * r * 0.4;
            (at, at, r)
        };
        let (t, d) = ray_segment(eye, dir, a, c);
        if t > max_m || d > r.max(t * MIN_ANGLE) {
            continue;
        }
        let hit = Picked {
            unit: b.unit,
            alive: b.alive,
            distance: t,
        };
        let better = match best {
            None => true,
            Some(p) if p.alive != hit.alive => hit.alive,
            Some(p) => hit.distance < p.distance,
        };
        if better {
            best = Some(hit);
        }
    }
    best
}

/// A nameplate on screen: the unit, the middle of its text and half the
/// text's width and height, pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plate {
    pub unit: UnitId,
    pub at: Vec2,
    pub half: Vec2,
    /// Metres from the eye (the nearer plate is drawn on top).
    pub distance: f32,
}

/// The nameplate under the cursor, the nearest one where they overlap.
pub fn plate(cursor: Vec2, plates: &[Plate]) -> Option<UnitId> {
    plates
        .iter()
        .filter(|p| (cursor.x - p.at.x).abs() <= p.half.x && (cursor.y - p.at.y).abs() <= p.half.y)
        .min_by(|a, b| a.distance.total_cmp(&b.distance))
        .map(|p| p.unit)
}

/// Tells a click from a drag on a button that does both (left mouse turns
/// the camera when held and moved).
#[derive(Clone, Copy, Debug, Default)]
pub struct Click {
    /// Where the press began, how long ago, how far the cursor strayed.
    held: Option<(Vec2, f32, f32)>,
}

impl Click {
    /// Call every frame: `pressed` on the frame the button went down over
    /// the world (not over the HUD), `down` while it is held, `spoiled`
    /// when something else makes this not a click (the other button).
    /// Returns where a click landed, on the frame the button comes up.
    pub fn update(
        &mut self,
        pressed: bool,
        down: bool,
        spoiled: bool,
        cursor: Option<Vec2>,
        dt: f32,
    ) -> Option<Vec2> {
        if pressed {
            self.held = cursor.map(|c| (c, 0.0, 0.0));
            return None;
        }
        let (from, age, strayed) = self.held?;
        let age = age + dt.max(0.0);
        let strayed = match cursor {
            Some(c) => strayed.max(c.distance(from)),
            // Left the window: not a click.
            None => f32::MAX,
        };
        if spoiled || strayed > CLICK_PX || age > CLICK_S {
            self.held = None;
            return None;
        }
        if down {
            self.held = Some((from, age, strayed));
            return None;
        }
        self.held = None;
        Some(from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(unit: UnitId, x: f32, z: f32, alive: bool) -> Pickable {
        Pickable {
            unit,
            feet: Vec3::new(x, 0.0, z),
            height_m: 1.8,
            radius_m: 0.4,
            alive,
        }
    }

    #[test]
    fn a_ray_picks_the_body_it_passes_through() {
        let eye = Vec3::new(0.0, 1.6, 0.0);
        let bodies = [body(1, 0.0, 10.0, true), body(2, 3.0, 10.0, true)];
        let at = |x: f32, y: f32| ray(eye, Vec3::new(x, y - 1.6, 10.0), 80.0, &bodies);
        assert_eq!(at(0.0, 1.0).map(|p| p.unit), Some(1), "the chest");
        assert_eq!(at(0.2, 0.1).map(|p| p.unit), Some(1), "a foot");
        assert_eq!(at(0.0, 1.75).map(|p| p.unit), Some(1), "the head");
        assert_eq!(at(3.0, 1.0).map(|p| p.unit), Some(2));
        assert_eq!(at(1.5, 1.0), None, "between them");
        assert_eq!(at(0.0, 2.6), None, "over its head");
        let d = at(0.0, 1.6).expect("hit").distance;
        assert!((d - 10.0).abs() < 0.5, "about 10 m away: {d}");
        // Not behind the eye, not past the range.
        assert_eq!(ray(eye, Vec3::NEG_Z, 80.0, &bodies), None);
        assert_eq!(ray(eye, Vec3::Z, 5.0, &bodies), None);
    }

    #[test]
    fn the_nearer_body_wins_and_the_living_beat_the_dead() {
        let eye = Vec3::new(0.0, 1.6, 0.0);
        let dir = Vec3::new(0.0, -0.1, 1.0);
        let two = [body(1, 0.0, 12.0, true), body(2, 0.0, 6.0, true)];
        assert_eq!(ray(eye, dir, 80.0, &two).map(|p| p.unit), Some(2));
        // A corpse in front of the gnoll that stands over it.
        let over = [body(1, 0.0, 9.0, false), body(2, 0.0, 10.0, true)];
        let down = Vec3::new(0.0, -1.3, 9.0);
        let hit = ray(eye, down, 80.0, &over).expect("hit");
        assert_eq!((hit.unit, hit.alive), (2, true));
        // A corpse alone is picked low, at its feet, and not where it stood.
        let dead = [body(1, 0.0, 9.0, false)];
        assert_eq!(
            ray(eye, down, 80.0, &dead).map(|p| (p.unit, p.alive)),
            Some((1, false))
        );
        assert_eq!(ray(eye, Vec3::new(0.0, 0.0, 1.0), 80.0, &dead), None);
    }

    #[test]
    fn small_and_far_bodies_keep_a_width_one_can_hit() {
        let eye = Vec3::new(0.0, 1.0, 0.0);
        let rabbit = [Pickable {
            unit: 7,
            feet: Vec3::new(0.0, 0.0, 50.0),
            height_m: 0.3,
            radius_m: 0.15,
            alive: true,
        }];
        // 0.4 m beside it at 50 m (0.008 of the distance): still a hit.
        let near = Vec3::new(0.4, -0.85, 50.0);
        assert_eq!(ray(eye, near, 80.0, &rabbit).map(|p| p.unit), Some(7));
        let wide = Vec3::new(1.5, -0.85, 50.0);
        assert_eq!(ray(eye, wide, 80.0, &rabbit), None);
    }

    #[test]
    fn the_nameplate_under_the_cursor_is_picked() {
        let plates = [
            Plate {
                unit: 1,
                at: Vec2::new(400.0, 200.0),
                half: Vec2::new(50.0, 10.0),
                distance: 20.0,
            },
            Plate {
                unit: 2,
                at: Vec2::new(430.0, 205.0),
                half: Vec2::new(50.0, 10.0),
                distance: 12.0,
            },
        ];
        assert_eq!(plate(Vec2::new(360.0, 195.0), &plates), Some(1));
        assert_eq!(
            plate(Vec2::new(420.0, 203.0), &plates),
            Some(2),
            "the nearer of two"
        );
        assert_eq!(plate(Vec2::new(400.0, 230.0), &plates), None);
    }

    #[test]
    fn a_click_is_quick_and_still_and_a_drag_is_not() {
        let at = Vec2::new(100.0, 100.0);
        let dt = 1.0 / 60.0;
        // Press, hold three frames, release: a click where it began.
        let mut c = Click::default();
        assert_eq!(c.update(true, true, false, Some(at), dt), None);
        for _ in 0..3 {
            assert_eq!(
                c.update(false, true, false, Some(at + Vec2::X * 2.0), dt),
                None
            );
        }
        assert_eq!(c.update(false, false, false, Some(at), dt), Some(at));
        assert_eq!(
            c.update(false, false, false, Some(at), dt),
            None,
            "only once"
        );
        // A drag (the camera turns): no click, even if it comes back.
        let mut c = Click::default();
        c.update(true, true, false, Some(at), dt);
        c.update(false, true, false, Some(at + Vec2::X * 30.0), dt);
        assert_eq!(c.update(false, false, false, Some(at), dt), None);
        // Held too long.
        let mut c = Click::default();
        c.update(true, true, false, Some(at), dt);
        for _ in 0..40 {
            c.update(false, true, false, Some(at), dt);
        }
        assert_eq!(c.update(false, false, false, Some(at), dt), None);
        // The other button joined in (both buttons run forward).
        let mut c = Click::default();
        c.update(true, true, false, Some(at), dt);
        c.update(false, true, true, Some(at), dt);
        assert_eq!(c.update(false, false, false, Some(at), dt), None);
        // A release with no press over the world (it began on the HUD).
        let mut c = Click::default();
        assert_eq!(c.update(false, false, false, Some(at), dt), None);
    }
}
