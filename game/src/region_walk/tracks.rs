//! The trails of a region (docs/overland/trails.md), and which of them a walk crosses.

use super::walker::ME;
use solvane_areas::continent::Continent;
use solvane_areas::life::trails::{TrailCunning, TrailStep};
use solvane_areas::overland_cells::OverlandGuidelines;
use solvane_areas::world::P2;
use solvane_base::flat;
use solvane_game::host::trails::KnownTrail;
use solvane_game::host::Host;

/// Who comes this near to a line of prints can see it, m.
const CROSSED_M: f32 = 12.0;

/// A trail that lies on the land during a walk.
pub struct Line {
    pub id: String,
    pub way: Vec<P2>,
    /// The walker has the cunning for it.
    pub seen: bool,
}

impl Line {
    pub fn crosses(&self, at: [f32; 3]) -> bool {
        self.way.windows(2).any(|w| flat::to_line(at, w[0], w[1]).0 < CROSSED_M)
    }
}

fn step(known: &KnownTrail) -> &'static str {
    match known.trail.cunning {
        TrailCunning::Step(TrailStep::Easy) => "easy",
        TrailCunning::Step(TrailStep::Sharp) => "sharp",
        TrailCunning::Step(TrailStep::Rare) => "rare",
        TrailCunning::Number(_) => "of its own number",
    }
}

/// The trails that lie near `route` now.
pub fn near(host: &Host, land: &Continent, guide: &OverlandGuidelines, route: &[P2]) -> Vec<Line> {
    let book = host.trails();
    let may = guide.life().trail_ground(&land.map);
    let lies = |known: &KnownTrail| {
        let long = known.trail.length_m.unwrap_or(book.rules.length_m);
        let close = known.ends.iter().any(|e| route.iter().any(|p| flat::dist(*e, *p) < long + CROSSED_M));
        let now = close.then(|| host.trail_now(known)).flatten()?;
        let way = known.trail.way(&book.rules, land, book.seed, now.n, now.end, &may)?;
        Some(Line { id: format!("{}/{}", known.region, known.trail.id), way, seen: host.sees_trail(ME, known) })
    };
    book.trails.iter().filter_map(lies).collect()
}

/// A line for each trail of `region`: what it asks for, whose it is, and its name.
pub fn of_region(host: &Host, region: &str) -> Vec<(String, String)> {
    let one = |k: &KnownTrail| (format!("{}/{}", k.region, k.trail.id), format!("{} (cunning {:.0}): {}, {}", step(k), k.asks, k.title, k.trail.id));
    host.trails().trails.iter().filter(|k| k.region == region).map(one).collect()
}
