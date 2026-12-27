//! The five shutters of the gallery: leaves of violet crystal in carved
//! marble, half of a seal where the two meet. They open with the seals that
//! are found in the city (`DelveSetPlan::add_shutters`).
use super::carving::*;
use super::*;

/// One leaf as it is modelled (m): `Shutter::prepare` builds it this large.
pub(crate) const LEAF: Vec2 = Vec2::new(3., 6.);

/// One leaf, hinged at -X, its foot at the origin's level. The other is
/// the same leaf turned round, as with every double door.
#[derive(engine_shelf::Keep)]
pub(crate) struct Shutter {
    pub carved: Vec<PreparedMesh>,
    pub glass: Vec<PreparedMesh>,
}

impl Shutter {
    pub fn prepare() -> EngineResult<Self> {
        let mut w = Carving::new();
        let half = LEAF.x * 0.5;
        let at = |x: f32, y: f32| Vec3::new(x - half, y, 0.);
        let (left, seam, foot, head) = (0.14, LEAF.x - 0.09, 0.12, LEAF.y - 0.14);
        let frame = [(at(left, foot), at(left, head), 0.13), (at(seam, foot), at(seam, head), 0.085)];
        for (a, b, r) in frame {
            rib(&mut w.marble, &[(a, r), (b, r)], ivory())?;
        }
        for (y, r) in [(foot, 0.12), (head, 0.13)] {
            rib(&mut w.marble, &[(at(0.02, y), r), (at(LEAF.x - 0.01, y), r)], ivory())?;
        }
        // Half a pointed arch: with the other leaf it makes a whole one.
        let arch = bend(at(left, 3.3), at(left + 0.25, 4.9), at(seam, 5.72), 8);
        rib(&mut w.marble, &tapered(&arch, 0.1, 0.075), ivory())?;
        // The seal, and rays of gold from it.
        let seal = at(seam, 2.45);
        let around = |r: f32, t: f32| seal + Vec3::new(-t.sin(), t.cos(), 0.) * r;
        let turn = std::f32::consts::PI;
        for (r, gauge) in [(0.92, 0.065), (0.52, 0.05)] {
            let ring: Vec<_> = (0..=16).map(|i| (around(r, turn * i as f32 / 16.), gauge)).collect();
            rib(&mut w.gilt, &ring, gold())?;
        }
        rib(&mut w.light, &[(seal - Y * 0.42, 0.012), (seal, 0.13), (seal + Y * 0.42, 0.012)], violet())?;
        let rim = [at(seam, foot), at(1.75, foot), at(left, foot), at(left, 1.3), at(left, 2.45), at(left, 3.3), arch[4], arch[8]];
        let n = rim.len() - 1;
        let mut pane = Mesh::new();
        let tint = |k: usize| match k % 3 {
            0 => rgba(184, 120, 255, 170),
            1 => rgba(130, 170, 255, 160),
            _ => rgba(214, 160, 255, 165),
        };
        for (k, p) in rim.iter().enumerate() {
            let t = turn * (1. - k as f32 / n as f32);
            let near = around(0.52, t);
            if (1..n).contains(&k) {
                rib(&mut w.gilt, &[(near, 0.035), (*p, 0.045)], gold())?;
            }
            if let Some(q) = rim.get(k + 1) {
                let next = around(0.52, turn * (1. - (k + 1) as f32 / n as f32));
                let deep = (near + next + *p + *q) * 0.25 + Vec3::Z * 0.05;
                for (a, b) in [(near, *p), (*p, *q), (*q, next), (next, near)] {
                    facet(&mut pane, [a, b, deep], tint(k))?;
                }
                facet(&mut pane, [near, next, seal], tint(k + 1))?;
            }
        }
        // Cut crystal between the arch and the frame's corner.
        let corner = at(left, head);
        for (k, pair) in arch.windows(2).enumerate() {
            facet(&mut pane, [pair[0], pair[1], corner], tint(k + 1))?;
        }
        facet(&mut pane, [arch[8], at(seam, head), corner], tint(2))?;
        w.stained.push(pane);
        let done = w.finish()?;
        Ok(Self { carved: done.opaque, glass: done.stained })
    }
}
