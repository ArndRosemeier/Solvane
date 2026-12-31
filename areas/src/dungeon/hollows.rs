//! Small, continuous dungeons. The survey fixes only the entrance, so a change
//! to the biome sampler cannot move a saved character to another cave. All
//! floors, passages, branches and chamber dimensions come from the recipe.
use super::own::{load_own, HollowFile, OwnSite};
use super::layout::{self, PassageKind, RoomKind, RoomShape};
use super::*;
use crate::{continent::Continent, noise::Rng};
use solvane_base::flat::{self, Frame};
use std::collections::{BTreeMap, BTreeSet};

/// Mutate only via Warren::for_continent. Shared by terrain, encounters and dressing.
#[derive(Clone, Debug, engine_shelf::Keep)]
pub struct Hollow {
    pub theme: String,
    pub level: u32,
    pub yaw_deg: f32,
    pub town: String,
    pub(super) axis: [f32; 2],
    // Mutate only via Route::plan during generation.
    roles: Vec<HollowRole>,
}

/// Encounter intent, in the same room order as the carved chambers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, engine_shelf::Keep)]
pub enum HollowRole {
    Watch,
    Quiet,
    Roam,
    Ambush,
    Ward,
    Keeper,
}

impl Hollow {
    /// One that has a file of its own. Its rooms have no roles: who lives in them
    /// is written down.
    pub(super) fn of_file(file: HollowFile, town: &str) -> Self {
        let HollowFile { theme, level, yaw_deg } = file;
        let axis = Frame::new([0., 0.], yaw_deg).turn.to_world([0.0, 1.0]);
        Self { theme, level, yaw_deg, town: town.into(), axis, roles: vec![] }
    }

    pub fn room_role(&self, index: usize) -> HollowRole {
        self.roles[index]
    }
}

/// Scenarios describe how inhabitants use the cave, never a list of room numbers.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Route {
    Refuge,
    Hunt,
    Vigil,
    Smugglers,
}

impl Route {
    /// Resolve roles from the original graph. Extra passages are cut later, so
    /// finding a shortcut never renumbers a saved room, Wonder or named camp.
    fn plan(
        self,
        cells: &[(i32, i32)],
        edges: &[(usize, usize)],
        order: &[usize],
    ) -> Vec<HollowRole> {
        use HollowRole::*;
        let last = order.len() - 1;
        let mut roles = vec![Ward; order.len()];
        roles[0] = Watch;
        roles[last] = Keeper;
        if last == 1 {
            return roles;
        }
        let degree = |i: usize| {
            edges
                .iter()
                .filter(|&&(a, b)| a == order[i] || b == order[i])
                .count()
        };
        let branch = (1..last).find(|&i| degree(i) == 1);
        let turn = (1..last).find(|&i| {
            let (x, z) = cells[order[i]];
            let mut neighbors = edges.iter().filter_map(|&(a, b)| {
                (a == order[i] || b == order[i]).then(|| cells[if a == order[i] { b } else { a }])
            });
            neighbors.clone().any(|(u, _)| u != x) && neighbors.any(|(_, v)| v != z)
        });
        match self {
            Self::Refuge => {
                // A quiet side den, with the brood occupying the busy junction.
                let side = branch.unwrap_or(last - 1);
                roles[side] = Quiet;
                if let Some(i) = (1..last).filter(|&i| i != side).max_by_key(|&i| degree(i)) {
                    roles[i] = if degree(i) > 2 { Ambush } else { Roam };
                }
            }
            Self::Hunt => {
                if last > 2 {
                    roles[0] = Quiet;
                }
                roles[turn.unwrap_or(1)] = Roam;
            }
            Self::Vigil => {
                // Leave the bend momentarily silent before meeting the inner guard.
                let bend = turn.unwrap_or(1);
                roles[bend] = Quiet;
                if bend > 1 {
                    roles[bend - 1] = Ambush;
                }
            }
            Self::Smugglers => {
                roles[0] = Quiet;
                roles[branch.unwrap_or(1)] = Ambush;
                if last > 3 {
                    roles[last - 1] = Roam;
                }
            }
        }
        roles
    }

    /// Connect the ends of two perpendicular corridors across the unused
    /// corner of their grid square. A four-room square already has a route
    /// around its guards. Never cut a crossing through another occupied cell.
    fn bypasses(
        self,
        cells: &[(i32, i32)],
        edges: &[(usize, usize)],
        order: &[usize],
        roles: &[HollowRole],
    ) -> Vec<(usize, usize, usize)> {
        if matches!(self, Self::Vigil) {
            return vec![];
        }
        let mut routes = vec![];
        for (i, &via) in order.iter().enumerate() {
            let (x, z) = cells[via];
            let adjacent =
                |cell: usize| edges.contains(&(via, cell)) || edges.contains(&(cell, via));
            for a in 0..cells.len() {
                if !adjacent(a) {
                    continue;
                }
                for b in a + 1..cells.len() {
                    let (u, v) = cells[a];
                    let (s, t) = cells[b];
                    if !adjacent(b) || u == s || v == t || cells.contains(&(u + s - x, v + t - z)) {
                        continue;
                    }
                    // A refuge only needs the shoulders of its guarded fork.
                    if matches!(self, Self::Refuge) && roles[i] != HollowRole::Ambush {
                        continue;
                    }
                    routes.push((a, via, b));
                    if !matches!(self, Self::Refuge) || routes.len() == 2 {
                        return routes;
                    }
                }
            }
        }
        routes
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    recipes: BTreeMap<String, Recipe>,
    sites: Vec<SiteSpec>,
    /// Those that have left for a dungeon file of their own.
    own: Vec<OwnSite>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Recipe {
    rooms: [u32; 2],
    /// The kinds of the rooms between the entrance (a chamber) and the
    /// keeper's room, by weight.
    room_kinds: BTreeMap<RoomKind, f32>,
    /// The keeper's room.
    keeper: RoomKind,
    /// The kinds of the passages, by weight.
    passage_kinds: BTreeMap<PassageKind, f32>,
    branch: f32,
    loop_chance: f32,
}

/// How many seeded tries a hollow's layout gets before it is an error.
const LAYOUT_ATTEMPTS: u32 = 80;
/// The highest a roof may reach over the entrance floor: the rock cover
/// of the old hollows on flat ground, so no new room is closer to the sky.
const ROOF_OVER_FLOOR_M: f32 = 8.6;
/// The mouth descends 12.5 m over this run, just under MAX_FLOOR_GRADE.
const MOUTH_RUN_M: f32 = 35.;
const MOUTH_LIMIT_M: f32 = 43.;
const GALLERY_DROP_M: f32 = 12.5;
/// The steepest a passage's ramp between two floors may be.
const RAMP_GRADE: f32 = 0.26;

/// The gap (wall to wall) a link of this kind asks for, in metres.
fn gap_for(kind: PassageKind, rng: &mut Rng) -> f32 {
    rng.range(match kind {
        PassageKind::Squeeze => [5.0, 10.0],
        PassageKind::Tunnel => [8.0, 34.0],
        PassageKind::Gallery => [7.0, 18.0],
        PassageKind::Rift => [10.0, 24.0],
    })
}

/// One seeded realization of a hollow's graph: room kinds and shapes,
/// places without a lattice, floors, and routed passages, or why it
/// leaves too little rock somewhere.
#[allow(clippy::too_many_arguments)]
fn realize(
    r: &Recipe,
    cells: &[(i32, i32)],
    edges: &[(usize, usize)],
    order: &[usize],
    bypasses: &[(usize, usize, usize)],
    world: &impl Fn(f32, f32, f32) -> [f32; 3],
    floor: f32,
    roof_limit: f32,
    rng: &mut Rng,
    site: &SiteSpec,
) -> Result<Vec<PieceDef>, String> {
    let count = cells.len();
    let kinds = site.room_kinds.as_ref().unwrap_or(&r.room_kinds);
    let kinds_w: Vec<(RoomKind, f32)> = kinds.iter().map(|(k, w)| (*k, *w)).collect();
    let ways = site.passage_kinds.as_ref().unwrap_or(&r.passage_kinds);
    let pass_w: Vec<(PassageKind, f32)> = ways.iter().map(|(k, w)| (*k, *w)).collect();
    // Kinds by cell; the entrance is a chamber, the last room the keeper's.
    let mut kind = vec![RoomKind::Chamber; count];
    for (i, &cell) in order.iter().enumerate().skip(1) {
        kind[cell] = if i + 1 == count {
            site.keeper.unwrap_or(r.keeper)
        } else {
            layout::pick(rng, &kinds_w)
        };
    }
    let (shapes, sink) = room_shapes(&kind, order, rng, site);
    let reach: Vec<f32> = shapes.iter().map(|s| s.reach_m()).collect();
    let link_kind: Vec<PassageKind> = edges
        .iter()
        .map(|&(a, b)| {
            let small = [a, b].iter().any(|&x| kind[x] == RoomKind::Nook);
            let mut k = layout::pick(rng, &pass_w);
            if small && k == PassageKind::Gallery {
                k = PassageKind::Tunnel;
            }
            k
        })
        .collect();
    let links: Vec<(usize, usize, f32)> = edges
        .iter()
        .zip(&link_kind)
        .map(|(&(a, b), &k)| (a, b, gap_for(k, rng)))
        .collect();
    // Start from the graph's own cells, loosened, then let sizes and gaps
    // find the places. The entrance stays at the ramp's foot.
    let mut at: Vec<[f32; 2]> = cells
        .iter()
        .map(|&(x, z)| {
            [
                x as f32 * 34. + rng.range([-13., 13.]),
                58. + z as f32 * 34. + rng.range([-13., 13.]),
            ]
        })
        .collect();
    at[order[0]] = [0., MOUTH_LIMIT_M + reach[order[0]] * 0.9];
    let fixed: Vec<bool> = (0..count).map(|c| c == order[0]).collect();
    layout::relax(
        &mut at,
        &reach,
        &links,
        &fixed,
        ([0., -10.], [0., 40.], 12.),
    );
    let floor_of = floors(order, edges, &at, &reach, &sink, &shapes, floor, roof_limit);
    let mid: Vec<[f32; 3]> = (0..count)
        .map(|c| {
            let p = world(at[c][0], 0., at[c][1]);
            [p[0], floor_of[c], p[2]]
        })
        .collect();
    let mut routes = vec![];
    for (&(a, b), &k) in edges.iter().zip(&link_kind) {
        // Whoever cuts to a line cuts straight.
        let straight = if site.build.is_cut() { 0.3 } else { 1.0 };
        let bend = straight * rng.range([0.06, 0.2]) * if rng.chance(0.5) { 1. } else { -1. };
        let route = layout::route(
            k,
            &layout::End {
                at: mid[a],
                shape: &shapes[a],
            },
            &layout::End {
                at: mid[b],
                shape: &shapes[b],
            },
            bend,
            rng,
            roof_limit,
        )
        .ok_or("no room for a ramp between chambers")?;
        routes.push((a, b, route));
    }
    // The side cuts: longer and lower, bending away from the room they
    // go round.
    let mut sides = vec![];
    for &(a, via, b) in bypasses {
        let (p, q, v) = (mid[a], mid[b], mid[via]);
        let side = ((q[0] - p[0]) * (v[2] - p[2]) - (q[2] - p[2]) * (v[0] - p[0])).signum();
        let kind = if rng.chance(0.5) {
            PassageKind::Squeeze
        } else {
            PassageKind::Tunnel
        };
        let route = layout::route(
            kind,
            &layout::End {
                at: p,
                shape: &shapes[a],
            },
            &layout::End {
                at: q,
                shape: &shapes[b],
            },
            side * rng.range([0.25, 0.4]),
            rng,
            roof_limit,
        )
        .ok_or("no room for a side ramp between chambers")?;
        sides.push((a, b, route));
    }
    for (_, _, r) in routes.iter().chain(&sides) {
        let g = layout::steepest(r);
        if g > MAX_FLOOR_GRADE * 0.9 {
            return Err(format!("ramp grade {g:.2}"));
        }
    }
    let rooms: Vec<([f32; 3], &RoomShape)> = mid.iter().copied().zip(shapes.iter()).collect();
    let all: Vec<(usize, usize, &layout::Route)> = routes
        .iter()
        .chain(&sides)
        .map(|(a, b, r)| (*a, *b, r))
        .collect();
    if let Some(why) = layout::crowding(&rooms, &all) {
        return Err(why);
    }
    // The ramp from the mouth keeps clear of every room but the first.
    for (c, shape) in shapes.iter().enumerate() {
        let (d, _) = flat::to_line(at[c], [0., -10.], [0., MOUTH_LIMIT_M]);
        if c != order[0] && d < shape.reach_m() + 10. {
            return Err(format!("room {c} by the ramp ({d:.1} m)"));
        }
    }
    // Keep room positions and the length of the descent fixed. Slide the
    // ramp towards daylight so it lands before the entrance chamber.
    let first = order[0];
    let foot = at[first][1] - shapes[first].landing_m();
    Ok(emit(order, &shapes, &mid, world, foot, routes, sides))
}

/// Each cell's room shape for its kind, and how far its floor sinks below
/// the entrance's. A room may sink to stand taller; none rises.
fn room_shapes(
    kind: &[RoomKind],
    order: &[usize],
    rng: &mut Rng,
    site: &SiteSpec,
) -> (Vec<RoomShape>, Vec<f32>) {
    let count = kind.len();
    let mut sink = vec![0.0f32; count];
    let shapes: Vec<RoomShape> = (0..count)
        .map(|cell| {
            let mut yaw = rng.range([0.0, 360.0]);
            if site.build.is_cut() {
                yaw = site.yaw_deg + (yaw / 90.0).floor() * 90.0;
            }
            if cell != order[0] {
                sink[cell] = rng.range([0.0, 2.5]);
            }
            let mut shape = kind[cell].shape(rng, yaw, ROOF_OVER_FLOOR_M + 6.0);
            if let Some(tall) = site.tall {
                for h in std::iter::once(&mut shape.size).chain(shape.lobes.iter_mut().map(|l| &mut l.size)) {
                    h[1] = (h[1] * tall).clamp(MIN_HEADROOM_M + 0.2, ROOF_OVER_FLOOR_M + 6.0);
                }
            }
            // Tall rooms sink so their roofs stay under the limit.
            sink[cell] = sink[cell].max(shape.top_m() - ROOF_OVER_FLOOR_M);
            if cell == order[0] {
                // The entrance keeps its floor: the ramp lands on it.
                shape = RoomKind::Chamber.shape(rng, yaw, ROOF_OVER_FLOOR_M);
                sink[cell] = 0.0;
            }
            shape.built_as(&site.build.room)
        })
        .collect();
    (shapes, sink)
}

/// Each room's floor: below its parent by its own sink, the ramps no
/// steeper than RAMP_GRADE over the rock between them, and the roof under
/// `roof_limit`.
#[allow(clippy::too_many_arguments)]
fn floors(
    order: &[usize],
    edges: &[(usize, usize)],
    at: &[[f32; 2]],
    reach: &[f32],
    sink: &[f32],
    shapes: &[RoomShape],
    floor: f32,
    roof_limit: f32,
) -> Vec<f32> {
    let count = at.len();
    let mut floor_of = vec![floor; count];
    let rank = |c: usize| order.iter().position(|o| *o == c).unwrap_or(usize::MAX);
    for &cell in order.iter().skip(1) {
        // The neighbour it was reached from (the first in breadth order).
        let parent = edges
            .iter()
            .filter_map(|&(a, b)| match (a == cell, b == cell) {
                (true, _) => Some(b),
                (_, true) => Some(a),
                _ => None,
            })
            .min_by_key(|&n| rank(n))
            .unwrap_or(order[0]);
        let gap = flat::dist(at[cell], at[parent]) - reach[cell] - reach[parent];
        let most = RAMP_GRADE * gap.max(0.0);
        floor_of[cell] = (floor - sink[cell])
            .clamp(floor_of[parent] - most, floor_of[parent] + most)
            .min(roof_limit - shapes[cell].top_m());
    }
    floor_of
}

/// The carved pieces of a realized hollow: its rooms in breadth order, the
/// mouth's ramp to the first, the links and the side cuts.
fn emit(
    order: &[usize],
    shapes: &[RoomShape],
    mid: &[[f32; 3]],
    world: &impl Fn(f32, f32, f32) -> [f32; 3],
    foot: f32,
    routes: Vec<(usize, usize, layout::Route)>,
    sides: Vec<(usize, usize, layout::Route)>,
) -> Vec<PieceDef> {
    let mut pieces = vec![];
    for (i, &cell) in order.iter().enumerate() {
        let shape = &shapes[cell];
        pieces.push(PieceDef::new(format!("room_{i}"), PieceKind::Chamber {
                at: mid[cell],
                size: shape.size,
                yaw_deg: shape.yaw_deg,
                pillars: Some(shape.pillars.clone()),
                lobes: shape.lobes.clone(),
            }));
    }
    pieces.push(PieceDef::new("mouth", PieceKind::Tunnel {
            points: vec![
                world(0., 0., 3.),
                world(0., 0., foot - MOUTH_RUN_M),
                world(0., GALLERY_DROP_M, foot),
                mid[order[0]],
            ],
            width_m: 8.5,
            height_m: 6.,
            daylight: true,
            widths: vec![],
            heights: vec![],
        }));
    for (i, (_, _, route)) in routes.into_iter().enumerate() {
        pieces.push(tunnel_piece(format!("link_{i}"), route));
    }
    for (i, (_, _, route)) in sides.into_iter().enumerate() {
        pieces.push(tunnel_piece(format!("side_cut_{i}"), route));
    }
    pieces
}

/// A routed passage as a carved tunnel.
fn tunnel_piece(id: String, route: layout::Route) -> PieceDef {
    PieceDef::new(id, PieceKind::Tunnel {
            width_m: route.width_m(),
            height_m: route.height_m(),
            points: route.points,
            widths: route.widths,
            heights: route.heights,
            daylight: false,
        })
}
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct SiteSpec {
    id: String,
    name: String,
    town: String,
    theme: String,
    /// The named wall and floor finish, or the land's own rock.
    #[serde(default)]
    lining: Option<String>,
    /// How its rooms and passages are built.
    #[serde(default)]
    build: super::Build,
    /// What sets its rooms apart from its theme's others: their kinds, the
    /// keeper's room, the kinds of its passages (as in [`Recipe`]) and how many
    /// times as tall they stand.
    #[serde(default)]
    room_kinds: Option<BTreeMap<RoomKind, f32>>,
    #[serde(default)]
    keeper: Option<RoomKind>,
    #[serde(default)]
    passage_kinds: Option<BTreeMap<PassageKind, f32>>,
    #[serde(default)]
    tall: Option<f32>,
    route: Route,
    level: u32,
    seed: u64,
    at: [f32; 2],
    yaw_deg: f32,
}
/// The deepest dip the way up to a mouth is filled over, m.
const DIP_M: f32 = 0.5;

impl SiteSpec {
    /// Every number of its own that must be over 0.
    fn weights(&self) -> impl Iterator<Item = f32> + '_ {
        let rooms = self.room_kinds.iter().flat_map(|k| k.values());
        let ways = self.passage_kinds.iter().flat_map(|k| k.values());
        rooms.chain(ways).chain(&self.tall).copied()
    }
}

impl Book {
    fn read(path: &Path) -> Result<Self, WarrenError> {
        let book: Self = solvane_base::files::read_json(path).map_err(WarrenError)?;
        let mut ids = BTreeSet::new();
        for own in &book.own {
            if !ids.insert(&own.id) {
                return Err(WarrenError(format!("{} stands twice in the hollows", own.id)));
            }
        }
        for site in &book.sites {
            if !ids.insert(&site.id)
                || site.id.is_empty()
                || site.name.is_empty()
                || !(1..=60).contains(&site.level)
                || !book.recipes.contains_key(&site.theme)
                || !site.weights().all(|w| w > 0.0)
            {
                return Err(WarrenError(format!("invalid hollow {:?}", site.id)));
            }
        }
        for (id, r) in &book.recipes {
            if r.rooms[0] < 2
                || r.rooms[1] > 6
                || r.rooms[0] > r.rooms[1]
                || r.room_kinds.is_empty()
                || r.passage_kinds.is_empty()
                || r.room_kinds
                    .values()
                    .chain(r.passage_kinds.values())
                    .any(|w| w.is_nan() || *w <= 0.0)
                || ![r.branch, r.loop_chance]
                    .iter()
                    .all(|v| (0.0..=1.0).contains(v))
            {
                return Err(WarrenError(format!("unsafe hollow recipe {id}")));
            }
        }
        Ok(book)
    }
}

impl Warren {
    pub fn hollow(&self) -> Option<&Hollow> {
        self.hollow.as_ref()
    }

    /// The one generator used for both the site survey and the live world.
    pub(super) fn hollows(path: &Path, land: &Continent) -> Result<Vec<Self>, WarrenError> {
        let book = Book::read(path)?;
        book.sites
            .iter()
            .map(|s| {
                let town = land
                    .map
                    .places
                    .iter()
                    .find(|p| p.id == s.town)
                    .ok_or_else(|| WarrenError(format!("{}: unknown town {}", s.id, s.town)))?;
                let [x, z] = s.at;
                let dist = flat::dist([x, z], town.at);
                if dist < town.footprint_m.unwrap_or_default() + 90.
                    || dist > 750.
                    || land.outside_patch(x, z) < 60.
                {
                    return Err(WarrenError(format!("{}: outside starter hinterland", s.id)));
                }
                s.build(&book.recipes[&s.theme], land.height(x, z))
            })
            .collect()
    }

    /// Builds every hollow in `path` on flat ground at `ground` m, without
    /// loading a continent (fast tests and offline geometry checks). Those with
    /// a file of their own come last, at the height they have there.
    pub fn hollows_flat(path: &Path, ground: f32) -> Result<Vec<Self>, WarrenError> {
        let book = Book::read(path)?;
        book.sites
            .iter()
            .map(|s| s.build(&book.recipes[&s.theme], ground))
            .chain(load_own(path, &book.own)?.into_iter().map(Ok))
            .collect()
    }

    /// The hollows of the book that have left it, for the one that lists all dungeons
    /// and the one that lists the hollows alone.
    pub(super) fn own_hollows(path: &Path) -> Result<Vec<OwnSite>, WarrenError> {
        Book::read(path).map(|b| b.own)
    }

    // The path slopes down into a small cut. Carry a rocky brow above
    // the first few metres, then hand the roof back to the natural hill.
    pub(super) fn brow(&self, mouth: super::Mouth<'_>, x: f32, z: f32, ground: f32) -> f32 {
        if !mouth.near(x, z, 64.) {
            return ground;
        }
        let (u, v) = mouth.local(x, z);
        let y = mouth.at[1];
        let lateral = u.abs();
        let crag = fbm2(self.file.seed ^ 0xad, x * 0.095, z * 0.095, 3);
        let lip = v + crag * 1.25 + (lateral - 3.).max(0.) * 0.55;
        let bank = smoothstep(5., 12.5, lip).max(smoothstep(5., 14., lateral));
        let apron = (1. - smoothstep(5., 16., lateral))
            * smoothstep(-25., -18., v)
            * (1. - smoothstep(5., 12., v));
        // It climbs or falls as gently as this to the land and fills only a
        // dip: heaped up on low land it was a hump before the door.
        let climb = (-v - 4.).clamp(0., 20.) * 0.25;
        let ramp = (ground + DIP_M).clamp(y - climb, y + climb);
        let cut = ground + (ramp - ground) * apron * (1. - bank);
        let radius = ((v - 19.) * 0.72).hypot(lateral);
        let weight = (1. - smoothstep(12., 29., radius + crag * 3.)) * smoothstep(-9., 4., v);
        let ridge = y + 16.8 + crag * 1.6 - (v - 13.).max(0.) * 0.26;
        cut + (ridge - cut).max(0.) * bank * weight
    }
    pub(super) fn apron(&self, mouth: super::Mouth<'_>, x: f32, z: f32) -> f32 {
        if !mouth.near(x, z, 32.) {
            return 0.;
        }
        let (u, v) = mouth.local(x, z);
        1. - smoothstep(4., 8., u.hypot(v - v.clamp(-22., 6.)))
    }
}

impl SiteSpec {
    fn build(&self, r: &Recipe, ground: f32) -> Result<Warren, WarrenError> {
        let mut rng = Rng::new(self.seed);
        let frame = Frame::new(self.at, self.yaw_deg);
        let y = ground - 5.;
        let world = |u: f32, d: f32, v: f32| {
            let [x, z] = frame.to_world([u, v]);
            [x, y - d, z]
        };
        let yard = world(0., 0., 0.);
        let count = rng.count(r.rooms) as usize;
        // Grow a connected lattice from its open frontier. Separate cells
        // leave rock between unrelated rooms, even at maximum radius and jitter.
        let mut cells = vec![(0i32, 0i32)];
        let mut edges = Vec::new();
        while cells.len() < count {
            let mut options = vec![];
            for (i, &(x, z)) in cells.iter().enumerate() {
                for next in [(x - 1, z), (x + 1, z), (x, z + 1), (x, z - 1)] {
                    if next.1 >= 0 && next.0.abs() <= 2 && next.1 <= 3 && !cells.contains(&next) {
                        options.push((i, next));
                    }
                }
            }
            if !rng.chance(r.branch) && options.last().is_some_and(|p| p.0 + 1 == cells.len()) {
                options.retain(|p| p.0 + 1 == cells.len());
            }
            let (parent, cell) = options[rng.count([0, options.len() as u32 - 1]) as usize];
            edges.push((parent, cells.len()));
            cells.push(cell);
        }
        for (i, &(x, z)) in cells.iter().enumerate() {
            for (j, &(a, b)) in cells.iter().enumerate().skip(i + 1) {
                if (a - x).abs() + (b - z).abs() == 1
                    && !edges.contains(&(i, j))
                    && rng.chance(r.loop_chance)
                {
                    edges.push((i, j));
                }
            }
        }
        // Number the original graph breadth first. The keeper keeps its
        // chamber even if a new side cut shortens the approach.
        let mut order = vec![0];
        for i in 0..count {
            let here = order[i];
            for &(a, b) in &edges {
                let next = if a == here {
                    b
                } else if b == here {
                    a
                } else {
                    continue;
                };
                if !order.contains(&next) {
                    order.push(next)
                }
            }
        }
        let roles = self.route.plan(&cells, &edges, &order);
        let bypasses = self.route.bypasses(&cells, &edges, &order, &roles);
        // The graph above never changes with the realization below, so a
        // room keeps its number, role, Wonder and camps whatever shape it
        // takes. Its kinds, sizes and places come from their own stream.
        let floor = y - GALLERY_DROP_M;
        let roof_limit = floor + ROOF_OVER_FLOOR_M;
        let mut why = String::new();
        for attempt in 0..LAYOUT_ATTEMPTS {
            let mut rng = Rng::new(self.seed ^ 0x1a40 ^ (attempt as u64).wrapping_mul(0x9e37));
            match realize(
                r, &cells, &edges, &order, &bypasses, &world, floor, roof_limit, &mut rng, self,
            ) {
                Ok(pieces) => {
                    return self.finish(
                        pieces,
                        yard,
                        &world,
                        frame.turn.to_world([0.0, 1.0]),
                        roles,
                    );
                }
                Err(e) => why = e,
            }
        }
        Err(WarrenError(format!(
            "{}: no layout in {LAYOUT_ATTEMPTS} tries ({why})",
            self.id
        )))
    }

    fn finish(
        &self,
        pieces: Vec<PieceDef>,
        yard: [f32; 3],
        world: &impl Fn(f32, f32, f32) -> [f32; 3],
        axis: [f32; 2],
        roles: Vec<HollowRole>,
    ) -> Result<Warren, WarrenError> {
        let [s, c] = axis;
        let mut w = Warren::new(WarrenFile {
            lining: self.lining.clone(),
            high_lining: None,
            build: self.build.clone(),
            terraces: None,
            raises: vec![],
            pit: None,
            open_air: None,
            realm: None,
            hollow: None,
            delve: None,
            dark_hour: None,
            high_water: None,
            people: vec![],
            crossings: vec![],
            lookouts: None,
            fittings: vec![],
            id: self.id.clone(),
            name: self.name.clone(),
            place: self.town.clone(),
            seed: self.seed,
            site: Site {
                yard: Yard {
                    at: yard,
                    radius_m: 5.,
                    wall_steep: 2.5,
                },
                gorge: Gorge {
                    from: world(0., -5., -24.),
                    to: yard,
                    width_m: [7., 9.],
                    wall_steep: 2.5,
                },
            },
            pieces,
            note: String::new(),
            wings: vec![],
            entrances: vec![],
            town_entries: vec![],
            gates: vec![],
            bridges: vec![],
            pools: vec![],
            lava: vec![],
        })?;
        w.hollow = Some(Hollow {
            theme: self.theme.clone(),
            level: self.level,
            town: self.town.clone(),
            yaw_deg: self.yaw_deg,
            axis: [s, c],
            roles,
        });
        Ok(w)
    }
}

/// Offline survey for new sites. A designer commits the resulting anchors,
/// never a runtime retry order that could relocate an occupied dungeon.
pub fn survey(
    path: &Path,
    land: &Continent,
    avoid: &[crate::places::KeepOut],
) -> Result<Vec<Warren>, WarrenError> {
    let book = Book::read(path)?;
    let mut placed: Vec<Warren> = Vec::new();
    for mut site in book.sites {
        let town = land
            .map
            .places
            .iter()
            .find(|p| p.id == site.town)
            .ok_or_else(|| WarrenError(site.town.clone()))?;
        let mut rng = Rng::new(site.seed ^ 0xb125);
        let mut best = None;
        let mut score = f32::MAX;
        for _ in 0..1800 {
            let angle = rng.range([0., std::f32::consts::TAU]);
            let (s, c) = angle.sin_cos();
            let step = if site.level <= 3 {
                rng.range([town.footprint_m.unwrap_or(200.) + 135., 475.])
            } else {
                rng.range([495., 640.])
            };
            let x = (town.at[0] + s * step).round();
            let z = (town.at[1] + c * step).round();
            if land.outside_patch(x, z) < 130.
                || land.coast_distance(x, z) < 130.
                || land.map.regions[land.region_index(x, z)].id != town.region
                || land
                    .map
                    .places
                    .iter()
                    .any(|p| flat::dist([x, z], p.at) < p.footprint_m.unwrap_or(20.) + 120.)
                || placed
                    .iter()
                    .any(|w| w.mouths().any(|m| m.near(x, z, 280.)))
                || avoid
                    .iter()
                    .any(|p| flat::dist([x, z], p.at) < p.radius_m + 145.)
                || land
                    .road_at(x, z)
                    .is_some_and(|r| r.distance < 60. + r.width_m * 0.5)
                || land
                    .river_at(x, z)
                    .is_some_and(|r| !r.brook && r.distance < 100. + r.width_m * 0.5)
                || land.water_level(x, z).is_some()
            {
                continue;
            }
            let ground = land.height(x, z);
            if ground < 2. || land.slope(x, z) > 0.26 {
                continue;
            }
            site.at = [x, z];
            site.yaw_deg = (angle.to_degrees() + rng.range([-58., 58.])).round();
            let w = site.build(&book.recipes[&site.theme], ground)?;
            let g = w.file.site.gorge.from;
            let approach = (land.height(g[0], g[2]) - ground).abs();
            if approach > 1.3 || land.slope(g[0], g[2]) > 0.28 {
                continue;
            }
            let height = |x, z| w.shape_height(x, z, land.height(x, z));
            if !w.problems(height).is_empty() {
                continue;
            }
            let (lo, hi) = w.bounds();
            let dry = (lo[0] as i32 - 5..=hi[0] as i32 + 5).step_by(9).all(|a| {
                (lo[2] as i32 - 5..=hi[2] as i32 + 5).step_by(9).all(|b| {
                    let (a, b) = (a as f32, b as f32);
                    land.outside_patch(a, b) > 12.
                        && land.water_level(a, b).is_none()
                        && land.coast_distance(a, b) > 25.
                })
            });
            if !dry {
                continue;
            }
            let near_road = land.road_at(x, z).map_or(250., |r| r.distance.min(250.));
            let [s, c] = flat::toward(site.yaw_deg);
            let rise = land.height(x + s * 30., z + c * 30.) - ground;
            let rank = approach + near_road * 0.02 + (rise - 5.).abs() * 0.22;
            if rank < score {
                score = rank;
                best = Some(w);
                if rank < 2.85 {
                    break;
                }
            }
        }
        let w = best.ok_or_else(|| WarrenError(format!("no safe site for {}", site.id)))?;
        placed.push(w);
    }
    Ok(placed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hollows that still come from the generator.
    fn made(path: &Path) -> impl Iterator<Item = Warren> {
        Warren::hollows_flat(path, 55.).unwrap().into_iter().filter(Warren::rolled)
    }

    /// A chamber that extends into a descent cuts the floor out from
    /// under the passage. Probe below the designed path, including bends.
    #[test]
    fn chamber_floors_do_not_cut_steps_into_ramps() {
        let path = solvane_base::repo::data().join("world/veridia/hollows.json");
        for w in made(&path) {
            for piece in &w.file().pieces {
                let PieceKind::Tunnel { points, .. } = &piece.kind else {
                    continue;
                };
                for span in points.windows(2) {
                    let [a, b] = [span[0], span[1]];
                    if a[1] == b[1] {
                        continue;
                    }
                    let n = (flat::dist(b, a) / 0.25).ceil() as usize;
                    for i in 0..=n {
                        let [x, y, z] = lerp3(a, b, i as f32 / n as f32);
                        assert!(
                            w.open([x, y - 0.45, z]) <= 0.,
                            "{} {} missing floor at {x},{y},{z}",
                            w.id(),
                            piece.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn hard_rock_does_not_leave_a_second_floor_in_the_entrance() {
        let path = solvane_base::repo::data().join("world/veridia/hollows.json");
        let book = Book::read(&path).unwrap();
        // This bed used to leave a ledge 1.4 m above the walking surface.
        let site: SiteSpec = serde_json::from_value(serde_json::json!({
            "id": "a", "route": "refuge", "name": "Test", "town": "a", "theme": "den", "level": 6,
            "seed": 764, "at": [-507, -1827], "yaw_deg": 338,
            "build": {"way": {"section": "cleft"}, "rock": {"bed_m": 2.6, "joint_m": 5.5, "jut": 1.2}},
            "room_kinds": {"cavern": 1, "chamber": 2}
        }))
        .unwrap();
        let w = site.build(&book.recipes[&site.theme], 34.28056).unwrap();
        let mouth = w.file().pieces.iter().find(|d| d.id == "mouth").unwrap();
        let PieceKind::Tunnel { points, .. } = &mouth.kind else {
            panic!()
        };
        for i in 0..=50 {
            let [x, y, z] = lerp3(points[1], points[2], i as f32 / 50.);
            let floor = w.floor_below([x, y + 1.5, z], 6.).unwrap();
            assert!(
                (floor - y).abs() < 0.45,
                "step at {i}: expected {y}, got {floor}"
            );
        }
    }

    #[test]
    fn side_passages_offer_real_choices_and_stay_open() {
        use HollowRole::*;
        let path = solvane_base::repo::data().join("world/veridia/hollows.json");
        let mut patterns = BTreeSet::new();
        for w in made(&path) {
            let h = w.hollow().unwrap();
            let mut rooms = vec![];
            let mut links = vec![];
            let mut sides = 0;
            for piece in &w.file().pieces {
                match &piece.kind {
                    PieceKind::Chamber { at, .. } => rooms.push(*at),
                    PieceKind::Tunnel {
                        points,
                        daylight: false,
                        ..
                    } => {
                        let room = |p| rooms.iter().position(|q| *q == p).unwrap();
                        let (a, b) = (room(points[0]), room(*points.last().unwrap()));
                        links.push((a, b));
                        if !piece.id.starts_with("side_cut_") {
                            continue;
                        }
                        sides += 1;
                        for span in points.windows(2) {
                            for n in 0..=24 {
                                // Open along its own floor line, ramps and all.
                                let [x, y, z] = lerp3(span[0], span[1], n as f32 / 24.);
                                assert!(
                                    w.open([x, y + 2., z]) > 0.5,
                                    "{} blocked at {x},{z}",
                                    w.id()
                                );
                            }
                        }
                    }
                    _ => {}
                }
            }
            let roles: Vec<_> = (0..rooms.len()).map(|i| h.room_role(i)).collect();
            let end = rooms.len() - 1;
            assert_eq!(roles[end], Keeper);
            assert!(!roles[..end].contains(&Keeper));
            assert!(roles.iter().filter(|r| **r != Quiet).count() >= 2);
            assert!(patterns.insert(roles.clone()), "repeat at {}", w.id());
            let connected_without = |skip| {
                let mut seen = BTreeSet::from([0]);
                for _ in 0..rooms.len() {
                    for &(a, b) in &links {
                        if a != skip && b != skip && (seen.contains(&a) || seen.contains(&b)) {
                            seen.extend([a, b]);
                        }
                    }
                }
                seen.contains(&end)
            };
            match w.id() {
                "silkroot_grotto" => {
                    assert_eq!(roles, [Watch, Ambush, Quiet, Keeper]);
                    assert!(connected_without(1) && connected_without(2));
                }
                "emberweb_rift" => {
                    assert_eq!(roles, [Watch, Roam, Keeper]);
                    assert!(connected_without(1) && sides == 1);
                }
                _ => {}
            }
        }
        assert_eq!(patterns.len(), Book::read(&path).unwrap().sites.len());
    }

    #[test]
    fn every_starter_has_distinct_seeded_connected_hollows() {
        let dir = solvane_base::repo::data().join("world/veridia");
        let book = Book::read(&dir.join("hollows.json")).unwrap();
        let rings: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("starter_rings.json")).unwrap())
                .unwrap();
        let all = Warren::hollows_flat(&dir.join("hollows.json"), 55.).unwrap();
        for town in rings["towns"].as_object().unwrap().keys() {
            let sites: Vec<_> = all.iter().filter_map(Warren::hollow).filter(|h| &h.town == town).collect();
            assert!(sites.len() >= 2, "{town}");
            assert_ne!(sites[0].theme, sites[1].theme);
            assert!(sites.iter().any(|s| s.level <= 3) && sites.iter().any(|s| s.level >= 5));
        }
        let distinct: BTreeSet<_> = crate::spread::map(&book.sites, |site| {
            let mut site = site.clone();
            let recipe = &book.recipes[&site.theme];
            let mut first = None;
            for i in 0..8 {
                site.seed += i;
                let w = site.build(recipe, 55.).unwrap();
                // Same seed, same hollow: checked on each site's first seed (all eight
                // would double the test past its 100 ms).
                if i == 0 {
                    assert_eq!(w.bounds(), site.build(recipe, 55.).unwrap().bounds());
                }
                let mut rooms = vec![];
                let mut links = vec![];
                for p in &w.file().pieces {
                    match &p.kind {
                        PieceKind::Chamber { at, .. } => rooms.push(*at),
                        PieceKind::Tunnel {
                            points,
                            daylight: false,
                            ..
                        } => {
                            let room = |p| rooms.iter().position(|q| *q == p).unwrap();
                            links.push((room(points[0]), room(*points.last().unwrap())));
                        }
                        PieceKind::Tunnel {
                            points,
                            daylight: true,
                            ..
                        } => assert_eq!(points.last(), rooms.first()),
                        _ => panic!(),
                    }
                }
                assert!((2..=6).contains(&rooms.len()));
                for next in 1..rooms.len() {
                    assert!(links
                        .iter()
                        .any(|&(a, b)| a.min(b) < next && a.max(b) == next));
                }
                if i == 0 {
                    first = Some(links);
                }
            }
            first.unwrap()
        })
        .into_iter()
        .collect();
        assert!(distinct.len() * 3 >= book.sites.len(), "{distinct:?}");
    }
}
