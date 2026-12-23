//! Compile room-relative excavations once, before the ordinary Warren lookup,
//! dressing, navigation and floor queries. No second runtime geometry.
use super::{
    layout::{RoomKind, RoomShape},
    Lobe, PieceDef, PieceKind, RockForm, RoomForm, WayForm, MAX_FLOOR_GRADE, MIN_HEADROOM_M,
};
use serde::{
    de::{
        self,
        value::{MapAccessDeserializer, SeqAccessDeserializer},
    },
    Deserialize, Deserializer,
};
use solvane_base::flat;
use std::collections::BTreeMap;

// A tapered side gallery. Sample a bent centre line in chamber-local metres.
// Keep successive cuts overlapping even around the outside of a tight turn.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Spur {
    pub end: [f32; 2],
    #[serde(default)]
    pub bend_m: f32,
    pub radius_m: f32,
    pub height_m: f32,
}

impl Spur {
    pub fn carve(&self, core: [f32; 3]) -> Result<Vec<Lobe>, String> {
        let [x, z] = self.end;
        let length = x.hypot(z);
        let r = self.radius_m;
        if !(length > 0.
            && r >= 2.
            && self.height_m >= MIN_HEADROOM_M
            && self.bend_m.abs() <= length * 0.5)
        {
            return Err("invalid reach, bend, radius or headroom in spur".into());
        }
        let cuts = crate::excavation::sweep(self.end, self.bend_m, r, core[1], self.height_m);
        let count = cuts.len();
        if count > 16 {
            return Err("spur too long for its width, use a passage".into());
        }
        let mut lobes = Vec::new();
        for (i, cut) in cuts.enumerate() {
            let (at, radius) = (cut.at, cut.radius);
            // Do not pay for domes already buried inside the main room.
            if i + 1 < count
                // seam-ok: how far out on an ellipse, not a distance
                && (at[0] / core[0]).hypot(at[1] / core[2]) + radius / core[0].min(core[2]) < 0.96
            {
                continue;
            }
            lobes.push(Lobe {
                at,
                size: [radius, cut.height, radius],
            });
        }
        Ok(lobes)
    }
}

/// A plain piece list stays valid. A plan resolves symbolic links after
/// all rooms are known. Dispatch by JSON shape to preserve field errors.
pub(super) fn pieces<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<PieceDef>, D::Error> {
    struct Reader;
    impl<'de> de::Visitor<'de> for Reader {
        type Value = Vec<PieceDef>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a list of pieces or an excavation plan")
        }
        fn visit_seq<A: de::SeqAccess<'de>>(self, a: A) -> Result<Self::Value, A::Error> {
            Vec::deserialize(SeqAccessDeserializer::new(a))
        }
        fn visit_map<A: de::MapAccess<'de>>(self, a: A) -> Result<Self::Value, A::Error> {
            Plan::deserialize(MapAccessDeserializer::new(a))?
                .compile()
                .map_err(de::Error::custom)
        }
    }
    d.deserialize_any(Reader)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    /// The form of every room that names none. (The place's own `build` comes
    /// after this: a ramp is measured from the walls here.)
    form: Option<RoomForm>,
    rooms: Vec<Room>,
    links: Vec<Link>,
    #[serde(default)]
    fixed: Vec<PieceDef>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Room {
    id: String,
    at: [f32; 3],
    size: [f32; 3],
    #[serde(default)]
    yaw_deg: f32,
    #[serde(default)]
    spurs: Vec<Spur>,
    #[serde(default)]
    pillars: Vec<[f32; 3]>,
    // Where it differs from the others: see `PieceDef`.
    form: Option<RoomForm>,
    rock: Option<RockForm>,
    lining: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Link {
    from: String,
    to: String,
    #[serde(default)]
    via: Vec<Bend>,
    // [width, height] in the open passage and at its two thresholds.
    bore: [f32; 2],
    threshold: Option<[f32; 2]>,
    way: Option<WayForm>,
    rock: Option<RockForm>,
    lining: Option<String>,
}

/// A steer point can also prescribe a pinch or a vaulted stretch.
/// Both use map coordinates, the compiler supplies the ramp height.
#[derive(Deserialize)]
#[serde(untagged)]
enum Bend {
    Point([f32; 2]),
    Section([f32; 4]),
}

impl Bend {
    fn section(&self, bore: [f32; 2]) -> ([f32; 2], [f32; 2]) {
        match *self {
            Self::Point(at) => (at, bore),
            Self::Section([x, z, w, h]) => ([x, z], [w, h]),
        }
    }
}

/// What a piece says of itself beside its shape.
type Own = (Option<RoomForm>, Option<RockForm>, Option<String>);

type Rooms = BTreeMap<String, ([f32; 3], RoomShape)>;

impl Plan {
    fn compile(self) -> Result<Vec<PieceDef>, String> {
        let mut rooms = Rooms::new();
        let mut own: BTreeMap<String, Own> = BTreeMap::new();
        let mut out = self.fixed;
        for r in self.rooms {
            let form = r.form.or_else(|| self.form.clone());
            let plan = form.as_ref().map_or(super::Plan::Cave, |f| f.plan);
            if r.size[1] < MIN_HEADROOM_M || r.size[0].min(r.size[2]) < 2. {
                return Err(format!("{}: chamber too small", r.id));
            }
            let mut lobes = vec![];
            for spur in r.spurs {
                lobes.extend(
                    spur.carve(r.size)
                        .map_err(|why| format!("{}: {why}", r.id))?,
                );
            }
            let shape = RoomShape {
                kind: RoomKind::Chamber,
                size: r.size,
                yaw_deg: r.yaw_deg,
                plan,
                lobes,
                pillars: r.pillars,
            };
            let id = r.id;
            own.insert(id.clone(), (form, r.rock, r.lining));
            if rooms.insert(id.clone(), (r.at, shape)).is_some() {
                return Err(format!("duplicate room {id}"));
            }
        }
        for link in self.links {
            let id = format!("{}_to_{}", link.from, link.to);
            let kind = link.cut(&rooms).map_err(|why| format!("{id}: {why}"))?;
            out.push(PieceDef {
                way: link.way,
                rock: link.rock,
                lining: link.lining,
                ..PieceDef::new(id, kind)
            });
        }
        for (id, (at, s)) in rooms {
            let (form, rock, lining) = own.remove(&id).unwrap_or_default();
            let kind = PieceKind::Chamber {
                at,
                size: s.size,
                yaw_deg: s.yaw_deg,
                lobes: s.lobes,
                pillars: Some(s.pillars),
            };
            out.push(PieceDef {
                form,
                rock,
                lining,
                ..PieceDef::new(id, kind)
            });
        }
        let mut ids = std::collections::BTreeSet::new();
        for p in &out {
            if !ids.insert(&p.id) {
                return Err(format!("duplicate piece {}", p.id));
            }
        }
        Ok(out)
    }
}

impl Link {
    fn cut(&self, rooms: &Rooms) -> Result<PieceKind, String> {
        let (a, sa) = rooms.get(&self.from).ok_or("missing source")?;
        let (b, sb) = rooms.get(&self.to).ok_or("missing destination")?;
        let [w, h] = self.bore;
        let [tw, th] = self.threshold.unwrap_or(self.bore);
        if w.min(tw) < super::layout::MIN_WIDTH_M || h.min(th) < MIN_HEADROOM_M {
            return Err("passage too small".into());
        }
        let mut line = vec![[a[0], a[2]]];
        let mut sections = Vec::new();
        for bend in &self.via {
            let (at, size) = bend.section(self.bore);
            if size[0] < super::layout::MIN_WIDTH_M || size[1] < MIN_HEADROOM_M {
                return Err("pinch too small".into());
            }
            line.push(at);
            sections.push(size);
        }
        line.push([b[0], b[2]]);
        let mut distances = vec![0.];
        for pair in line.windows(2) {
            let span = flat::dist(pair[0], pair[1]);
            if span < 0.1 {
                return Err("duplicate bend".into());
            }
            distances.push(distances.last().unwrap() + span);
        }
        let length = *distances.last().unwrap();
        let first = line[1];
        let last = line[line.len() - 2];
        let start = sa.wall_towards(*a, first[0], first[1]) + 0.75;
        let end = length - sb.wall_towards(*b, last[0], last[1]) - 0.75;
        if end <= start || (b[1] - a[1]).abs() > (end - start) * MAX_FLOOR_GRADE {
            return Err(format!(
                "insufficient ramp run ({:.1} m) for {:.1} m rise",
                end - start,
                b[1] - a[1]
            ));
        }
        if start > distances[1] || end < distances[distances.len() - 2] {
            return Err("bend inside a landing".into());
        }
        let mut points = vec![*a];
        let mut widths = vec![tw];
        let mut heights = vec![th];
        for (j, pair) in line.windows(2).enumerate() {
            let (lo, hi) = (distances[j], distances[j + 1]);
            for d in [start, end, hi] {
                if d <= lo || d > hi || d >= length {
                    continue;
                }
                let t = (d - lo) / (hi - lo);
                let coord = |i: usize| pair[0][i] + t * (pair[1][i] - pair[0][i]);
                let p = [
                    coord(0),
                    a[1] + (b[1] - a[1]) * ((d - start) / (end - start)).clamp(0., 1.),
                    coord(1),
                ];
                if points.last() == Some(&p) {
                    continue;
                }
                points.push(p);
                let [width, height] = if d == hi { sections[j] } else { self.bore };
                widths.push(width);
                heights.push(height);
            }
        }
        points.push(*b);
        widths.push(tw);
        heights.push(th);
        Ok(PieceKind::Tunnel {
            points,
            width_m: widths.iter().copied().fold(w, f32::max),
            height_m: heights.iter().copied().fold(h, f32::max),
            daylight: false,
            widths,
            heights,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scale_a_curved_spur_without_breaking_its_neck() {
        for s in [1., 3.] {
            let spur = Spur {
                end: [14. * s, 0.],
                bend_m: -3. * s,
                radius_m: 3. * s,
                height_m: 5. * s,
            };
            let lobes = spur.carve([8. * s; 3]).unwrap();
            assert!(lobes.len() > 2 && lobes.iter().any(|l| l.at[1] < -2. * s));
            assert_eq!(lobes.last().unwrap().at, spur.end);
            for pair in lobes.windows(2) {
                let [a, b] = [pair[0].at, pair[1].at];
                assert!(flat::dist(a, b) < pair[1].size[0]);
            }
        }
    }

    #[test]
    fn landings_follow_the_rotated_room_and_reject_unwalkable_connections() {
        let plan = || {
            serde_json::from_str::<Plan>(
                r#"{
            "rooms":[{"id":"a","at":[0,0,0],"size":[5,8,14],"yaw_deg":90},
                     {"id":"b","at":[60,-6,0],"size":[6,7,5]}],
            "links":[{"from":"a","to":"b","via":[[30,6,16,14]],"bore":[5,7],"threshold":[9,8]}]
        }"#,
            )
            .unwrap()
        };
        let mut bad = plan();
        bad.rooms.clear();
        assert!(bad.compile().unwrap_err().contains("missing source"));
        let mut narrow = plan();
        narrow.links[0].via[0] = Bend::Section([30., 6., 2., 9.]);
        assert!(narrow.compile().unwrap_err().contains("pinch"));

        let mut steep = plan();
        steep.rooms[1].at[1] = -40.;
        assert!(steep.compile().unwrap_err().contains("ramp run"));

        let pieces = plan().compile().unwrap();
        let PieceKind::Tunnel { points, widths, .. } = &pieces[0].kind else {
            panic!()
        };
        assert!(points[1][0] > 12. && points[1][1] == 0.);
        assert_eq!(points[3][1], -6.);
        assert_eq!(*widths, [9., 5., 16., 5., 9.]);
    }
}
