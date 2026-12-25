//! Which line of code drew a face that fights with another: the few makers all
//! dressing is built from (`add_turned_box`, `add_box`, `rib`, ...) note the box
//! they filled and who called, and [`Flickers`] names the notes a clash lies in.
//! Tests only.
use engine::{
    prelude::*,
    zfight::{Clash, Tri, ZFightCheck, ZFightReport},
};
use std::{backtrace::Backtrace, cell::RefCell, collections::BTreeMap, rc::Rc};

/// A box and the calls that led to it (looked up only when it clashes).
pub(crate) type Note = (Vec3, Vec3, Rc<Backtrace>);

thread_local! {
    /// Boxes in the frame of a mesh still in the making.
    static LOOSE: RefCell<Vec<Note>> = const { RefCell::new(Vec::new()) };
    static PLACED: RefCell<Vec<Note>> = const { RefCell::new(Vec::new()) };
}

/// The caller drew something round `points`, `reach` thick.
pub(crate) fn note(points: &[Vec3], reach: f32) {
    let at = Rc::new(Backtrace::force_capture());
    let (lo, hi) = points.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| {
        (lo.min(*p), hi.max(*p))
    });
    LOOSE.with_borrow_mut(|n| n.push((lo - reach, hi + reach, at)));
}

/// The caller drew something in the box `lo` to `hi` of the frame `m`.
pub(crate) fn note_box(m: &Mat4, lo: Vec3, hi: Vec3) {
    note(&corners(m, lo, hi), 0.);
}

fn corners(m: &Mat4, lo: Vec3, hi: Vec3) -> [Vec3; 8] {
    std::array::from_fn(|i| {
        let pick = |b: usize| if i & b == 0 { lo } else { hi };
        m.transform_point3(Vec3::new(pick(1).x, pick(2).y, pick(4).z))
    })
}

/// What was drawn since the last call went into meshes placed `at`.
pub(crate) fn placed(at: Place) {
    placed_all(&[at]);
}

/// [`placed`], of meshes that stand in several places.
pub(crate) fn placed_all(places: &[Place]) {
    let loose = LOOSE.take();
    let each = places
        .iter()
        .flat_map(|at| loose.iter().map(|n| (at.to_matrix(), n.clone())));
    let moved = each.map(|(m, (lo, hi, line))| {
        let (lo, hi) = (corners(&m, lo, hi).into_iter())
            .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
        (lo, hi, line)
    });
    PLACED.with_borrow_mut(|n| n.extend(moved));
}

/// The notes placed on this thread since the last call.
pub(crate) fn notes() -> Vec<Note> {
    LOOSE.take();
    PLACED.take()
}

/// The lines that drew the largest things inside the box `lo` to `hi`, in the
/// frame of the notes.
pub(crate) fn makers(notes: &[Note], lo: Vec3, hi: Vec3) -> String {
    let mut inside: Vec<&Note> = (notes.iter())
        .filter(|(a, b, _)| a.cmpge(lo - 0.02).all() && b.cmple(hi + 0.02).all())
        .collect();
    inside.sort_by(|a, b| {
        let size = |n: &Note| (n.1 - n.0).length();
        size(b).total_cmp(&size(a))
    });
    let mut lines: Vec<String> = Vec::new();
    for (.., b) in inside.iter().take(12) {
        let line = callers(b);
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    lines.join(", ")
}

/// Clashes smaller than this, m², nobody sees.
const SPECK: f64 = 0.0025;

/// What fights in a report, grouped by who drew it.
pub(crate) struct Flickers {
    rows: Vec<(String, usize, f64, String)>,
}

impl Flickers {
    /// What fights in `check`; the sources that `others` do not begin were
    /// drawn by the makers of `notes`, whose frame is the check's plus
    /// `shift`. `buried` places, in that frame, are inside the ground.
    pub fn new(
        check: &ZFightCheck,
        notes: &[Note],
        shift: Vec3,
        others: &str,
        buried: impl Fn(Vec3) -> bool,
    ) -> Self {
        let extents = |c: &Clash| c.tris.map(|t| extent(check.triangle(t)));
        Self::of(&check.run(), extents, notes, shift, others, buried)
    }

    /// What fights in a world, which knows every piece's texture and tint: two
    /// surfaces of one colour and different stuff flicker too.
    pub fn in_world(
        world: &World,
        notes: &[Note],
        shift: Vec3,
        others: &str,
        buried: impl Fn(Vec3) -> bool,
    ) -> Self {
        let report = world.find_z_fighting_with(&engine::world::WorldScan {
            max_triangles: 60_000_000,
            ..Default::default()
        });
        assert!(report.notes.is_empty(), "{:?}", report.notes);
        Self::of(
            &report,
            |_| Default::default(),
            notes,
            shift,
            others,
            buried,
        )
    }

    fn of(
        report: &ZFightReport,
        extents: impl Fn(&Clash) -> [String; 2],
        notes: &[Note],
        shift: Vec3,
        others: &str,
        buried: impl Fn(Vec3) -> bool,
    ) -> Self {
        let mut of: BTreeMap<String, (usize, f64, f64, String)> = BTreeMap::new();
        for c in report
            .clashes
            .iter()
            .filter(|c| !c.same_look && c.area > SPECK)
        {
            if buried((c.at + c.normal * 0.05).as_vec3() + shift) {
                continue;
            }
            // Cells of one casting: each holds its own copy of the texture they
            // share, laid by the place, so both faces show the same. (A white
            // mesh wears its colours in its texture, and may be anything.)
            let [p, q] = c.sources.map(|k| &report.sources[k as usize]);
            if p == q && c.colors[0] == c.colors[1] && c.colors[0] != [255; 3] {
                continue;
            }
            let e = of.entry(name(report, c, notes, shift, others)).or_default();
            e.0 += 1;
            e.1 += c.area;
            if c.area > e.2 {
                let [a, b] = c.colors.map(engine::zfight::hex);
                e.2 = c.area;
                let [p, q] = extents(c);
                e.3 = format!(
                    "{:.2} n {:.2} gap {:.1} mm, {:.3} m² {a} {p} {b} {q}",
                    c.at,
                    c.normal,
                    c.gap * 1e3,
                    c.area
                );
            }
        }
        let mut rows: Vec<_> = of.into_iter().map(|(k, v)| (k, v.0, v.1, v.3)).collect();
        rows.sort_by(|a, b| b.2.total_cmp(&a.2));
        Self { rows }
    }

    /// Prints every cause and returns those that are no chance touch: more
    /// than `most` pairs or square metres.
    pub fn print(&self, what: &str, most: (usize, f64)) -> usize {
        println!(
            "== {what}: {} pairs",
            self.rows.iter().map(|r| r.1).sum::<usize>()
        );
        for (k, n, area, at) in self.rows.iter().take(60) {
            println!("{n:5} {area:8.2} m²  {k}  e.g. {at}");
        }
        self.rows
            .iter()
            .filter(|r| r.1 > most.0 || r.2 > most.1)
            .count()
    }
}

/// The box round a triangle.
fn extent(t: &Tri) -> String {
    let lo = t.p[0].min(t.p[1]).min(t.p[2]);
    let hi = t.p[0].max(t.p[1]).max(t.p[2]);
    format!("({lo:.2} to {hi:.2})")
}

fn name(report: &ZFightReport, c: &Clash, notes: &[Note], shift: Vec3, others: &str) -> String {
    let at = c.at.as_vec3() + shift;
    let mut names = c.sources.map(|s| report.sources[s as usize].clone());
    let n = names.iter().filter(|n| !n.starts_with(others)).count();
    names.sort();
    // The tightest boxes round the place are the likeliest to have drawn it.
    let size = |a: &&Note| (a.1 - a.0).element_product();
    let mut near: Vec<&Note> = (notes.iter())
        .filter(|(lo, hi, _)| at.cmpge(*lo - 0.004).all() && at.cmple(*hi + 0.004).all())
        .collect();
    near.sort_by(|a, b| size(a).total_cmp(&size(b)));
    let mut lines: Vec<String> = near.iter().take(n).map(|(.., b)| callers(b)).collect();
    lines.sort();
    let facing = match c.normal.y {
        y if y > 0.95 => "up",
        y if y < -0.95 => "down",
        y if y.abs() < 0.05 => "side",
        _ => "slant",
    };
    format!(
        "{} / {} {facing} [{}]",
        names[0],
        names[1],
        lines.join(", ")
    )
}

/// Makers so general that their caller says more than they do.
const MAKERS: [&str; 17] = [
    "add_box",
    "add_box_on_wall",
    "add_arch",
    "add_turned_box",
    "add_turned_box_on_wall",
    "beam",
    "block",
    "drum",
    "facet",
    "note",
    "panel",
    "pipe",
    "rib",
    "sheet",
    "quad",
    "turned_box_faces",
    "wall_piece",
];

/// The two innermost lines of the town that asked for a shape, past the makers.
fn callers(trace: &Rc<Backtrace>) -> String {
    thread_local! {
        static KNOWN: RefCell<std::collections::HashMap<usize, String>> = RefCell::default();
    }
    let key = Rc::as_ptr(trace) as usize;
    if let Some(s) = KNOWN.with_borrow(|k| k.get(&key).cloned()) {
        return s;
    }
    let text = trace.to_string();
    let mut lines = text.lines();
    let mut out: Vec<String> = Vec::new();
    while let Some(function) = lines.next() {
        let Some(at) = lines
            .clone()
            .next()
            .and_then(|l| l.trim().strip_prefix("at "))
        else {
            continue;
        };
        // "  12: path::to::name::<T>"; an inlined one may come without its path.
        let function =
            function.trim_start_matches(|c: char| c.is_ascii_digit() || " :".contains(c));
        let function = function.split("::<").next().unwrap_or(function);
        let name = function.rsplit("::").next().unwrap_or(function);
        let Some(file) = at.split("game/src/").nth(1).or(at.strip_prefix("./src/")) else {
            continue;
        };
        let line = file.rsplit_once(':').map_or(file, |(l, _column)| l);
        let line = line.trim_start_matches("towns/").to_string();
        if !MAKERS.contains(&name) && !line.starts_with("flicker.rs") && !out.contains(&line) {
            out.push(line);
        }
        if out.len() == 2 {
            break;
        }
    }
    let s = out.join(" < ");
    KNOWN.with_borrow_mut(|k| k.insert(key, s.clone()));
    s
}
