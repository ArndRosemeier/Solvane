//! The parts of a dungeon that lie under the sky: ledges on a cliff, a wall
//! walk, a bridge of rock, a crater. The land itself is cut down or built up
//! to their floors, so weather, sight, sound and wanderers need nothing of
//! their own there. A sibling of [`Terraces`](super::Terraces), for places
//! that follow their mountain and not a square plan.
use solvane_base::flat;
use super::{fbm2, smoothstep, tunnel_profile, PieceDef, PieceKind, WarrenError, WarrenFile};
use serde::Deserialize;

/// How far from a ledge its walls and drops still shape the land (metres).
const REACH_M: f32 = 90.0;
/// How far the crag's edge wanders in and out (metres).
const WANDER_M: f32 = 2.6;

#[derive(Clone, Debug, Default, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct OpenAir {
    /// The pieces under the sky: level chambers and the ways between them.
    pub ledges: Vec<Ledge>,
    /// Passages that start under rock and come out on a ledge.
    #[serde(default)]
    pub exits: Vec<String>,
    /// Ways through the open air that a crossing carries, not the land.
    #[serde(default)]
    pub spans: Vec<String>,
    /// How much of the ledges' floor is the mountain's bare rock and not
    /// trodden earth (0 to 1), in patches.
    #[serde(default)]
    pub bare_rock: f32,
}

#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(deny_unknown_fields)]
pub struct Ledge {
    /// The piece whose floor this is.
    pub piece: String,
    /// Level ground kept round the piece before the rock rises or falls.
    #[serde(default = "margin")]
    pub margin_m: f32,
    /// How steeply the mountain stands over it (rise per metre).
    #[serde(default = "wall")]
    pub wall: f32,
    /// How steeply it falls away (drop per metre).
    #[serde(default = "fall")]
    pub fall: f32,
    /// A gulf broken out of the mountain on both sides: how deep.
    #[serde(default)]
    pub gulf_m: f32,
    /// How wide the gulf is, from the ledge's edge.
    #[serde(default = "gulf_width")]
    pub gulf_width_m: f32,
    /// A shoulder of rock left standing along the edge: how high.
    #[serde(default)]
    pub rim_m: f32,
}

fn margin() -> f32 {
    1.5
}
fn wall() -> f32 {
    3.0
}
fn fall() -> f32 {
    3.5
}
fn gulf_width() -> f32 {
    26.0
}

/// A ledge's floor as the land asks for it.
struct Near<'a> {
    ledge: &'a Ledge,
    /// Metres outside its level ground; 0 or less on it.
    out: f32,
    floor: f32,
}

impl OpenAir {
    pub(super) fn check(&self, file: &WarrenFile) -> Result<(), WarrenError> {
        let bad = |what: &str| Err(WarrenError(format!("{}: open air: {what}", file.id)));
        for l in &self.ledges {
            let fits = file.pieces.iter().any(|p| {
                p.id == l.piece && matches!(p.kind, PieceKind::Tunnel { .. } | PieceKind::Chamber { .. })
            });
            if !fits {
                return bad(&format!("no ledge {}", l.piece));
            }
            if l.margin_m < 0. || l.wall < 0.5 || l.fall < 0.5 || l.gulf_m < 0. || l.rim_m < 0. || l.gulf_width_m < 4. {
                return bad(&format!("{} is out of measure", l.piece));
            }
        }
        for id in &self.exits {
            let way = |p: &PieceDef| &p.id == id && matches!(p.kind, PieceKind::Tunnel { .. });
            if !file.pieces.iter().any(way) {
                return bad(&format!("no way out {id}"));
            }
        }
        for id in &self.spans {
            if file.crossings.is_empty() || !file.pieces.iter().any(|p| &p.id == id) {
                return bad(&format!("nothing carries {id}"));
            }
        }
        Ok(())
    }

    pub(super) fn holds(&self, id: &str) -> bool {
        self.ledges.iter().any(|l| l.piece == id) || self.spans.iter().any(|s| s == id)
    }

    fn near<'a>(&'a self, pieces: &'a [PieceDef], x: f32, z: f32) -> impl Iterator<Item = Near<'a>> {
        self.ledges.iter().filter_map(move |ledge| {
            let piece = pieces.iter().find(|p| p.id == ledge.piece)?;
            let (out, floor) = footprint(&piece.kind, x, z)?;
            let out = out - ledge.margin_m;
            (out < REACH_M).then_some(Near { ledge, out, floor })
        })
    }

    /// Whether (x, z) is level ground of one of the ledges.
    pub(super) fn on_ledge(&self, pieces: &[PieceDef], x: f32, z: f32) -> bool {
        self.near(pieces, x, z).any(|n| n.out <= 0.)
    }

    /// The land at (x, z), `ground` before: gulfs broken out first, then the
    /// cuts into the mountain, then what holds each ledge up.
    pub(super) fn height(&self, pieces: &[PieceDef], seed: u64, x: f32, z: f32, ground: f32) -> f32 {
        let near: Vec<Near> = self.near(pieces, x, z).collect();
        if let Some(on) = (near.iter().filter(|n| n.out <= 0.)).min_by(|a, b| a.out.total_cmp(&b.out)) {
            return on.floor;
        }
        if near.is_empty() {
            return ground;
        }
        let wander = fbm2(seed ^ 0x0a1, x * 0.07, z * 0.07, 3) * WANDER_M;
        let steps = fbm2(seed ^ 0x0a2, x * 0.11, z * 0.11, 2);
        // Out past the edge, where the crag's line wanders, never onto it.
        let past = |n: &Near| (n.out + wander * smoothstep(0., 4., n.out)).max(0.);
        let mut h = ground;
        // A gulf ends where the next ledge stands: its rock is not undercut,
        // and a passage into the mountain starts from it.
        let solid = near.iter().filter(|n| n.ledge.gulf_m <= 0.).map(|n| n.out).fold(f32::MAX, f32::min);
        let way_in = (self.exits.iter())
            .filter_map(|id| footprint(&pieces.iter().find(|p| &p.id == id)?.kind, x, z))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or((f32::MAX, ground));
        let uncut = smoothstep(3., 13., solid) * smoothstep(4., 14., way_in.0);
        for n in near.iter().filter(|n| n.ledge.gulf_m > 0.) {
            let (l, d) = (n.ledge, past(n));
            let open = uncut * (1. - smoothstep(l.gulf_width_m, l.gulf_width_m * 1.35, d));
            let bed = n.floor - l.gulf_m * smoothstep(0., 9., d) + steps * 5.;
            h += (h.min(bed) - h) * open;
        }
        for n in &near {
            let d = past(n);
            // Beds of rock: the wall climbs in steps, not in one slope.
            let rise = d * n.ledge.wall;
            let bed = 5.0 + steps * 1.5;
            let step = (rise / bed).floor() * bed + bed * smoothstep(0.35, 0.8, (rise / bed).fract());
            h = h.min(n.floor + (step + steps * 2. * smoothstep(0., 5., d)).max(0.));
        }
        // The step in front of a passage is no lower than its floor.
        if way_in.0 <= 1. {
            h = h.max(way_in.1);
        }
        for n in &near {
            let d = past(n);
            let l = n.ledge;
            // Three metres of shoulder, then the drop.
            let rim = l.rim_m * smoothstep(0., 1.2, n.out) * (0.75 + 0.5 * steps.clamp(-1., 1.));
            h = h.max(n.floor + rim - (d - 3.).max(0.) * l.fall - (l.rim_m <= 0.) as u8 as f32 * d.min(3.) * 0.5);
        }
        h
    }
}

/// How far (x, z) lies outside a piece's floor, and that floor's height there.
fn footprint(kind: &PieceKind, x: f32, z: f32) -> Option<(f32, f32)> {
    match kind {
        PieceKind::Chamber { at, size, .. } => {
            let (u, v) = ((x - at[0]) / size[0], (z - at[2]) / size[2]);
            let q = u.hypot(v); // seam-ok: how far out on an ellipse, not a distance
            Some(((q - 1.) * size[0].min(size[2]), at[1]))
        }
        PieceKind::Tunnel { points, width_m, widths, .. } => {
            let mut best = (f32::MAX, 0.);
            for (i, w) in points.windows(2).enumerate() {
                let (d, t) = flat::to_line([x, z], w[0], w[1]);
                let out = d - tunnel_profile(widths, *width_m, i, t) * 0.5;
                if out < best.0 {
                    best = (out, w[0][1] + (w[1][1] - w[0][1]) * t);
                }
            }
            Some(best)
        }
        _ => None,
    }
}

impl super::Warren {
    /// Whether the piece `id` lies under the sky (a terrace, a ledge).
    pub fn outdoors(&self, id: &str) -> bool {
        let on = |t: &super::Terraces| t.open.iter().any(|o| o == id);
        self.file.terraces.as_ref().is_some_and(on)
            || self.file.pit.as_ref().is_some_and(|p| p.open.iter().any(|o| o == id))
            || self.file.open_air.as_ref().is_some_and(|o| o.holds(id))
    }

    /// Whether the piece `id` comes out from under the rock onto open ground.
    pub(super) fn breaks_out(&self, id: &str) -> bool {
        let exits = |e: &[String]| e.iter().any(|o| o == id);
        self.file.terraces.as_ref().is_some_and(|t| exits(&t.exits))
            || self.file.pit.as_ref().is_some_and(|p| exits(&p.exits))
            || self.file.open_air.as_ref().is_some_and(|o| exits(&o.exits))
    }

    /// Whether (x, z) is built ground under the sky: nothing grows on it.
    pub(super) fn bare_court(&self, x: f32, z: f32) -> bool {
        let f = &self.file;
        f.terraces.as_ref().is_some_and(|t| t.distance(x, z) <= 1.)
            || (self.covers(x, z) && f.open_air.as_ref().is_some_and(|o| o.on_ledge(&f.pieces, x, z)))
    }

    /// How much of the ground at (x, z) is a ledge's bare rock (0 to 1).
    pub fn bare_rock(&self, x: f32, z: f32) -> f32 {
        let share = self.file.open_air.as_ref().map_or(0., |o| o.bare_rock);
        if share <= 0. || !self.bare_court(x, z) {
            return 0.;
        }
        // Slabs a few metres across; the earth between them keeps to the hollows.
        let n = 0.5 + 0.5 * fbm2(self.file.seed ^ 0x72, x * 0.28, z * 0.28, 3);
        smoothstep(1. - share - 0.12, 1. - share + 0.12, n * 0.8 + 0.1)
    }

    /// The land over the pieces under the sky.
    pub(super) fn open_air_height(&self, x: f32, z: f32, h: f32) -> f32 {
        let Some(o) = &self.file.open_air else { return h };
        let near = |lo: f32, hi: f32, v: f32| v > lo - REACH_M && v < hi + REACH_M;
        if !near(self.min[0], self.max[0], x) || !near(self.min[2], self.max[2], z) {
            return h;
        }
        o.height(&self.file.pieces, self.file.seed, x, z, h)
    }

    /// Where the pieces under the sky lie, as flat outlines (x, z of the
    /// middle, half across), for finding which floor a mob stands on.
    pub fn open_floor(&self, x: f32, z: f32) -> Option<f32> {
        let o = self.file.open_air.as_ref()?;
        let on = o.near(&self.file.pieces, x, z).filter(|n| n.out <= 0.);
        on.min_by(|a, b| a.out.total_cmp(&b.out)).map(|n| n.floor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ledge(id: &str) -> Ledge {
        serde_json::from_str(&format!(r#"{{"piece": "{id}"}}"#)).unwrap()
    }

    fn court() -> Vec<PieceDef> {
        serde_json::from_str(
            r#"[{"id": "court", "kind": "chamber", "at": [0, 50, 0], "size": [20, 12, 20]},
                {"id": "span", "kind": "tunnel", "points": [[0, 50, 0], [60, 50, 0]], "width_m": 6, "height_m": 8}]"#,
        )
        .unwrap()
    }

    #[test]
    fn a_ledge_is_level_with_a_wall_above_and_a_drop_below() {
        let o = OpenAir { ledges: vec![ledge("court")], ..Default::default() };
        let land = |x: f32| 50. + x * 2.; // a steep mountainside
        let h = |x: f32| o.height(&court(), 7, x, 0., land(x));
        for x in [-20., 0., 20.] {
            assert_eq!(h(x), 50.);
        }
        assert!(h(40.) > 80. && h(40.) <= land(40.), "a wall behind it: {}", h(40.));
        assert!(h(-32.) < 40. && h(-32.) >= land(-32.), "a drop before it: {}", h(-32.));
        assert_eq!(h(-200.), land(-200.));
    }

    #[test]
    fn a_ledge_shows_as_much_of_its_rock_as_its_file_says() {
        let mut w = super::super::Warren::load(&solvane_base::repo::data().join("dungeons"), "griffin_shelf").unwrap();
        let mut shown = |share: f32| {
            w.file.open_air.as_mut().unwrap().bare_rock = share;
            let at = |i: i32| w.bare_rock(-1272. + (i % 20) as f32 - 10., -2998. + (i / 20) as f32 * 0.5 - 5.);
            (0..400).map(at).sum::<f32>() / 400.
        };
        assert_eq!(shown(0.), 0.);
        let (some, most) = (shown(0.4), shown(0.7));
        assert!(some > 0.1 && most > some + 0.15 && most < 1., "{some} {most}");
        assert_eq!(w.bare_rock(-1272., -2900.), 0., "only on the ledges");
    }

    #[test]
    fn a_bridge_of_rock_stands_over_the_gulf_it_was_cut_from() {
        let span = Ledge { gulf_m: 40., ..ledge("span") };
        let o = OpenAir { ledges: vec![span], ..Default::default() };
        let h = |z: f32| o.height(&court(), 7, 40., z, 52.);
        assert_eq!(h(0.), 50.);
        assert!(h(18.) < 25. && h(-18.) < 25., "{} {}", h(18.), h(-18.));
        assert_eq!(h(60.), 52.);
    }
}
