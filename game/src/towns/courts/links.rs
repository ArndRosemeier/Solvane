//! Cut a walkable lane across an oversized block. Both ends must already
//! be streets. Old buildings, working yards and the market take precedence.
use super::{
    clearance::{self, Space},
    layout, Front, StreetSpan, StreetStyle,
};
use engine::settlement::{
    geom2::{point_in_poly, resample, Poly},
    town::{rect, StreetKind, TownPlan, TownSite, TownStreet},
};
use std::f64::consts::PI;

const HALF: f64 = 2.1;

#[derive(Clone, Copy)]
struct Mouth {
    x: f64,
    z: f64,
    along: [f64; 2],
    edge: bool,
}

struct Link {
    frame: Front,
    length: f64,
    score: f64,
}

fn mouths(plan: &TownPlan, original: usize, lots: &Space) -> Vec<Mouth> {
    let mut out = vec![];
    for road in &plan.streets[..original] {
        if road.pts.len() < 4 || road.kind == StreetKind::Path {
            continue;
        }
        let mut line = road.pts.clone();
        if road.closed {
            line.extend_from_within(..2);
        }
        let samples = resample(&line, if plan.radius < 110. { 2. } else { 3.5 });
        for a in samples.windows(4).step_by(2) {
            let (dx, dz) = (a[2] - a[0], a[3] - a[1]);
            let len = dx.hypot(dz);
            if len < 1. || (a[0] - plan.centre[0]).hypot(a[1] - plan.centre[1]) > plan.radius * 1.35
            {
                continue;
            }
            // The first metre of a junction has to be free in every direction.
            if lots.blocked(&rect(a[0] - 1., a[1] - 1., 1., 0., 0., 1., 2., 2.)) {
                continue;
            }
            out.push(Mouth {
                x: a[0],
                z: a[1],
                along: [dx / len, dz / len],
                edge: road.closed,
            });
        }
    }
    out
}

fn ranked(plan: &TownPlan, original: usize, lots: &Space) -> Vec<Link> {
    let points = mouths(plan, original, lots);
    let mut links = vec![];
    for (i, a) in points.iter().enumerate() {
        for b in &points[..i] {
            let (x, z) = (b.x - a.x, b.z - a.z);
            let length = x.hypot(z);
            if !(28.0..=210.).contains(&length) {
                continue;
            }
            let (dx, dz) = (x / length, z / length);
            // Meet the existing streets across their kerbs, never run along them.
            let skew = |p: &Mouth| (dx * p.along[0] + dz * p.along[1]).abs();
            let turn = skew(a).max(skew(b));
            if turn > 0.85 {
                continue;
            }
            let (mx, mz) = (a.x + x * 0.5, a.z + z * 0.5);
            let gap = plan
                .buildings
                .iter()
                .map(|h| (h.cx - mx).powi(2) + (h.cz - mz).powi(2))
                .fold(f64::INFINITY, f64::min)
                .sqrt();
            if gap < 15. {
                continue;
            }
            // Prefer a broad empty centre, and tie back to an inner street when possible.
            let score = gap.min(48.) - turn * 15. - if a.edge && b.edge { 12. } else { 0. };
            let frame = Front {
                x: a.x,
                z: a.z,
                ux: dz,
                uz: -dx,
                half_road: HALF,
            };
            links.push(Link {
                frame,
                length,
                score,
            });
        }
    }
    links.sort_by(|a, b| b.score.total_cmp(&a.score));
    links
}

impl Link {
    fn strip(&self, inset: f64, half: f64) -> Poly {
        let f = self.frame;
        let [x, z] = f.at(-half, inset);
        rect(
            x,
            z,
            f.ux,
            f.uz,
            -f.uz,
            f.ux,
            half * 2.,
            self.length - inset * 2.,
        )
    }

    fn clear(&self, space: &Space, lots: &Space, site: &TownSite, outline: &Poly) -> bool {
        // Only the two junctions may overlap existing roads.
        if space.blocked(&self.strip(8., HALF + 0.4)) || lots.blocked(&self.strip(0., HALF)) {
            return false;
        }
        let steps = (self.length / 1.5).ceil() as usize;
        let mut last = [0.; 3];
        for i in 0..=steps {
            let t = self.length * i as f64 / steps as f64;
            for (j, u) in [-HALF, 0., HALF].into_iter().enumerate() {
                let [x, z] = self.frame.at(u, t);
                let h = (site.height)(x, z);
                if !h.is_finite()
                    || (i > 0 && (h - last[j]).abs() > 0.47)
                    || site.water.is_some_and(|wet| wet(x, z) > 0.)
                    || (t > 4. && t < self.length - 4. && !point_in_poly(outline, x, z))
                {
                    return false;
                }
                last[j] = h;
            }
        }
        true
    }

    // A cross street is a shortcut first. Leave the two exits and a continuous
    // carriageway open even where one side of the block is too shallow to build.
    fn build(
        &self,
        plan: &mut TownPlan,
        site: &TownSite,
        style: StreetStyle,
        space: &Space,
        spans: &mut Vec<StreetSpan>,
    ) -> Vec<Poly> {
        let compact = style == StreetStyle::Terrace;
        let slot = if compact { 11. } else { 15. };
        let count = (((self.length - 12.) / slot) as usize).min(7);
        let mut rng = super::Rng::new(plan.seed ^ plan.buildings.len() as u32);
        let first = plan.buildings.len();
        let mut footprints = vec![];
        let mut span = None;
        let mut stands = vec![];
        for i in 0..count {
            let v = 6. + (self.length - 12.) * (i as f64 + 0.5) / count as f64 - slot * 0.5;
            let [x, z] = self.frame.at(0., v);
            let f = Front { x, z, ..self.frame };
            let pair = plan.buildings.len();
            for side in [-1., 1.] {
                let outer = if compact { 11.3 } else { 12.5 };
                let start = HALF + 0.1;
                let [x, z] = f.at(if side < 0. { -outer } else { start }, 0.);
                let bounds = rect(x, z, f.ux, f.uz, -f.uz, f.ux, outer - start, slot - 0.1);
                if !space.fits(&bounds, site) {
                    continue;
                }
                let tall = rng.chance(0.58);
                let mut plot = if compact {
                    layout::wing(
                        side,
                        1.1,
                        rng.range(5.8, 6.6),
                        4.6,
                        if tall { 2 } else { 1 },
                    )
                } else if tall {
                    layout::wing(side, 1.3, rng.range(8.5, 10.2), 5.9, 2)
                } else {
                    layout::wing(side, 2.4, rng.range(6.6, 8.), 5.3, 1)
                };
                plot.u += side * rng.range(-0.4, 0.6);
                f.house(plan, site, plot);
                if !clearance::walkable(plan.buildings.last().unwrap(), site) {
                    plan.buildings.pop();
                    continue;
                }
                footprints.push(bounds);
                stands.push((f, side, tall));
            }
            if span.is_none() && plan.buildings.len() == pair + 2 {
                span = Some(StreetSpan {
                    first: pair,
                    into: [-f.uz, f.ux],
                    style,
                });
            }
        }
        if footprints.len() < 2 {
            plan.buildings.truncate(first);
            return vec![];
        }
        spans.extend(span);
        use super::FixtureKind::*;
        let pair = match style {
            StreetStyle::WarTent => [Woodpile, Trough],
            StreetStyle::Still => [Barrel, Workbench],
            _ => [Offering, Garden],
        };
        for (f, side, tall) in stands {
            f.fixture(
                plan,
                pair[tall as usize],
                side * 6.7,
                slot - 1.9,
                if side < 0. { 0. } else { PI },
            );
        }
        let f = self.frame;
        let [x, z] = f.at(0., self.length);
        plan.streets.push(TownStreet {
            kind: StreetKind::Lane,
            width: HALF * 2.,
            closed: false,
            pts: vec![f.x, f.z, x, z],
        });
        footprints
    }
}

pub(super) fn connect(
    plan: &mut TownPlan,
    site: &TownSite,
    style: StreetStyle,
    limit: u8,
    original_streets: usize,
    space: &mut Space,
    occupied: &mut Vec<Poly>,
    spans: &mut Vec<StreetSpan>,
) {
    let mut lots = Space::lots(plan);
    let mut made = 0;
    for link in ranked(plan, original_streets, &lots) {
        if !link.clear(space, &lots, site, &plan.outline) {
            continue;
        }
        let plots = link.build(plan, site, style, space, spans);
        if plots.is_empty() {
            continue;
        }
        let lane = link.strip(0., HALF);
        space.reserve(lane.clone());
        occupied.push(lane);
        for p in plots {
            lots.reserve(p.clone());
            space.reserve(p.clone());
            occupied.push(p);
        }
        made += 1;
        if made == limit {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn through_lane_checks_both_verges_and_the_centre() {
        let link = Link {
            frame: Front {
                x: 0.,
                z: 0.,
                ux: 1.,
                uz: 0.,
                half_road: HALF,
            },
            length: 60.,
            score: 0.,
        };
        let outline = rect(-20., 0., 1., 0., 0., 1., 40., 60.);
        let mut lots = Space::empty(outline.clone());
        let mut streets = Space::empty(outline.clone());
        let mut site = TownSite::new(1, 0., 0., 2., &|_, _| 0.);
        for z in [0., 60.] {
            streets.reserve(rect(-20., z - 2., 1., 0., 0., 1., 40., 4.));
        }
        assert!(link.clear(&streets, &lots, &site, &outline));
        site.water = Some(&|x, z| {
            if x > 2. && (z - 21.).abs() < 1. {
                1.
            } else {
                -1.
            }
        });
        assert!(!link.clear(&streets, &lots, &site, &outline));
        site.water = None;
        site.height = &|_, z| if z > 42. { 3. } else { 0. };
        assert!(!link.clear(&streets, &lots, &site, &outline));
        site.height = &|_, _| 0.;
        lots.reserve(rect(-1., 2., 1., 0., 0., 1., 2., 2.));
        assert!(!link.clear(&streets, &lots, &site, &outline));
    }
}
