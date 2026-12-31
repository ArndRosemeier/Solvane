//! Interest, not navigation. Two links cover chamber -> passage -> next
//! chamber. A lookout can wake a visible crew without granting a route.
//! Evaluate the local carve once per observer, not once per candidate.
use super::*;
use solvane_areas::dungeon::{PieceKind, Warren};

#[derive(Default)]
pub(in crate::host) struct Rooms(Vec<Site>);

struct Site {
    w: Arc<Warren>,
    near: Vec<BTreeSet<usize>>,
    homes: BTreeMap<String, BTreeSet<usize>>,
}

impl Rooms {
    pub(super) fn build(land: &[Arc<Warren>], book: &EncountersFile) -> Self {
        Self(
            land.iter()
                .filter_map(|w| {
                    let views = w.file.lookouts.as_ref()?;
                    let camps = &book.maps.get(w.id())?.camps;
                    let mut homes = BTreeMap::new();
                    for c in camps {
                        let Some(y) = c.y else { continue };
                        let mut rooms = BTreeSet::new();
                        let mut record = |p| {
                            w.occupied_pieces(p, |i| {
                                rooms.insert(i);
                            })
                        };
                        record([c.at[0], y, c.at[1]]);
                        c.crew.iter().flat_map(|p| &p.posts).for_each(|at| record(*at));
                        if let Some(p) = &c.patrol {
                            for (i, q) in p.route.iter().enumerate() {
                                let floor = p
                                    .floors
                                    .as_ref()
                                    .and_then(|f| f.get(i))
                                    .copied()
                                    .unwrap_or(y);
                                record([c.at[0] + q[0], floor, c.at[1] + q[1]]);
                            }
                        }
                        // An invalid anchor stays subject to the normal bounded
                        // worker validation. Never probe a missing floor on login.
                        if !rooms.is_empty() {
                            homes.insert(c.id.clone(), rooms);
                        }
                    }
                    Some(Site {
                        w: w.clone(),
                        near: neighbours(w, views),
                        homes,
                    })
                })
                .collect(),
        )
    }

    pub(in crate::host) fn visible(&self, players: &[[f32; 3]]) -> Visible<'_> {
        Visible(
            self.0
                .iter()
                .map(|site| {
                    let mut seen = BTreeSet::<usize>::new();
                    for &p in players {
                        site.w.occupied_pieces(p, |i| seen.extend(&site.near[i]));
                    }
                    (site, seen)
                })
                .collect(),
        )
    }
}

pub(in crate::host) struct Visible<'a>(Vec<(&'a Site, BTreeSet<usize>)>);
impl Visible<'_> {
    pub(in crate::host) fn allows(&self, id: &str) -> bool {
        self.0.iter().all(|(site, seen)| {
            site.homes
                .get(id)
                .is_none_or(|rooms| !rooms.is_disjoint(seen))
        })
    }
}

fn neighbours(w: &Warren, views: &[[String; 2]]) -> Vec<BTreeSet<usize>> {
    let pieces = &w.file.pieces;
    let mut links: Vec<_> = (0..pieces.len()).map(|i| BTreeSet::from([i])).collect();
    for (i, p) in pieces.iter().enumerate() {
        if let PieceKind::Tunnel { points, .. } = &p.kind {
            for &at in points {
                w.occupied_pieces(at, |j| {
                    links[i].insert(j);
                    links[j].insert(i);
                });
            }
        }
    }
    let mut near = links.clone();
    for (i, edges) in links.iter().enumerate() {
        for &j in edges {
            near[i].extend(&links[j]);
        }
    }
    let pos = |id: &str| pieces.iter().position(|p| p.id == id);
    for [from, to] in views {
        if let (Some(a), Some(b)) = (pos(from), pos(to)) {
            near[a].insert(b);
            near[b].insert(a);
        }
    }
    near
}

#[test]
fn the_lookout_does_not_wake_a_sealed_floor() {
    let dir = crate::game_root().join("../data");
    let id = "sunken_forge_of_bel_khaz";
    let w = Arc::new(Warren::load(&dir.join("dungeons"), id).unwrap());
    let book = EncountersFile::load(&dir.join("encounters.json")).unwrap();
    let rooms = Rooms::build(&[w], &book);
    assert_eq!(rooms.0[0].homes.len(), book.maps[id].camps.len());
    let gantry = [9766., 129., -140.];
    let foreman = [9837., 100., -77.];
    let upper = rooms.visible(&[gantry]);
    assert!(upper.allows("khaz_brake"));
    assert!(!upper.allows("khaz_foreman"));
    assert!(rooms.visible(&[gantry, foreman]).allows("khaz_foreman"));
    assert!(!rooms.visible(&[]).allows("khaz_brake"));
}
