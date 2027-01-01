//! A coarse, bounded grid for large networks. A density sample, a point on
//! the minimap and a wing query see exactly the same candidates in file order.
use super::{open_in, Piece, PieceKind, Warren, WarrenFile};

const SIDE: usize = 16;

#[derive(Clone, Debug, engine_shelf::Keep)]
pub(super) struct Lookup {
    cells: Vec<Vec<usize>>,
    scale: [f32; 2],
    labels: Vec<String>,
    wings: Vec<Option<usize>>,
}

impl Lookup {
    pub(super) fn build(file: &WarrenFile, pieces: &[Piece], lo: [f32; 3], hi: [f32; 3]) -> Self {
        let mut index = Self {
            cells: Vec::new(),
            scale: [0, 2].map(|i| SIDE as f32 / (hi[i] - lo[i]).max(1.)),
            labels: file
                .wings
                .iter()
                .map(|w| match w.levels {
                    [low, high] if low == high => format!("{} · {low}", w.name),
                    [low, high] => format!("{} · {low}–{high}", w.name),
                })
                .collect(),
            wings: file
                .pieces
                .iter()
                .map(|p| file.wings.iter().position(|w| w.pieces.contains(&p.id)))
                .collect(),
        };
        if pieces.len() >= 32 {
            index.cells.resize_with(SIDE * SIDE, Vec::new);
            for (i, p) in pieces.iter().enumerate() {
                let [x0, z0] = index.cell(lo, p.min);
                let [x1, z1] = index.cell(lo, p.max);
                for z in z0..=z1 {
                    for x in x0..=x1 {
                        index.cells[z * SIDE + x].push(i);
                    }
                }
            }
        }
        index
    }

    fn cell(&self, lo: [f32; 3], p: [f32; 3]) -> [usize; 2] {
        [0, 1].map(|i| (((p[i * 2] - lo[i * 2]) * self.scale[i]) as usize).min(SIDE - 1))
    }
}

impl Warren {
    // Keep the short flat scan for small caves. In both paths the box is
    // authoritative, including its padding for the rough rock.
    #[inline]
    fn candidates(&self, p: [f32; 3], mut check: impl FnMut(usize, &Piece)) {
        let mut consider = |i: usize, pc: &Piece| {
            if (0..3).all(|k| p[k] >= pc.min[k] && p[k] <= pc.max[k]) {
                check(i, pc);
            }
        };
        if self.lookup.cells.is_empty() {
            for (i, pc) in self.pieces.iter().enumerate() {
                consider(i, pc);
            }
        } else {
            let [x, z] = self.lookup.cell(self.min, p);
            for &i in &self.lookup.cells[z * SIDE + x] {
                consider(i, &self.pieces[i]);
            }
        }
    }

    #[inline]
    pub(super) fn piece_air(&self, p: [f32; 3], left_out: &[usize]) -> f32 {
        let mut best = -100.0f32;
        self.candidates(p, |i, pc| {
            if !left_out.contains(&i) {
                best = best.max(open_in(pc, p, self.file.seed));
            }
        });
        best
    }

    /// The pieces whose air holds `p`.
    pub(super) fn pieces_at(&self, p: [f32; 3]) -> Vec<usize> {
        let mut held = vec![];
        self.candidates(p, |i, pc| {
            if open_in(pc, p, self.file.seed) > 0. {
                held.push(i);
            }
        });
        held
    }

    /// Show the approaching wing while still in the connecting passage.
    /// A chamber keeps its name where several tunnels reach its centre.
    pub fn wing_label(&self, p: [f32; 3]) -> Option<&str> {
        self.wing_index(p).map(|i| self.lookup.labels[i].as_str())
    }

    pub fn wing_index(&self, p: [f32; 3]) -> Option<usize> {
        if self.lookup.labels.is_empty() {
            return None;
        }
        // On a raised walk the tunnel owns the route. The enclosing
        // chamber belongs to the wing on the floor far below.
        let on_walk = self
            .file
            .crossings
            .iter()
            .any(|s| s.below(p, p[1] - 5.).is_some());
        let mut best = None;
        self.candidates(p, |i, pc| {
            if let Some(wing) = self.lookup.wings[i] {
                let chamber = matches!(pc.kind, PieceKind::Chamber { .. });
                if (best.is_none() || chamber != on_walk) && open_in(pc, p, self.file.seed) > 0. {
                    best = Some(wing);
                }
            }
        });
        best
    }
}

#[test]
fn indexing_preserves_the_carve_at_piece_and_cell_boundaries() {
    let file =
        serde_json::from_str(include_str!("../../../data/dungeons/hollow_sun.json")).unwrap();
    let w = Warren::new(file).unwrap();
    let mut flat = w.clone();
    assert!(!flat.lookup.cells.is_empty());
    flat.lookup.cells.clear();
    let check = |p| {
        assert_eq!(w.piece_air(p, &[]), flat.piece_air(p, &[]), "{p:?}");
        assert_eq!(w.wing_label(p), flat.wing_label(p), "{p:?}");
    };
    for pc in &w.pieces {
        check(pc.min);
        check(pc.max);
        for i in 1..10 {
            check(std::array::from_fn(|k| {
                pc.min[k] + (pc.max[k] - pc.min[k]) * (i as f32 * 0.1)
            }));
        }
    }
    for i in 0..=SIDE {
        for j in 0..=SIDE {
            check([
                w.min[0] + i as f32 / w.lookup.scale[0],
                24.,
                w.min[2] + j as f32 / w.lookup.scale[1],
            ]);
        }
    }
}

impl Warren {
    /// Include overlaps. A tunnel mouth may belong to both the room and
    /// the connecting passage, even where the minimap shows just one.
    pub fn occupied_pieces(&self, feet: [f32; 3], mut visit: impl FnMut(usize)) {
        let p = [feet[0], feet[1] + 1., feet[2]];
        self.candidates(p, |i, pc| {
            if open_in(pc, p, self.file.seed) > 0. {
                visit(i)
            }
        });
    }
}
