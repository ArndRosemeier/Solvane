//! Optional machinery in hand-routed excavations. Compile the same parts as a
//! generated delve so server rules, click targets and solid jambs agree.
use super::delves::at_height;
use super::secrets::{MOUTH_WITHIN_M, SET_BACK_M};
use super::*;
use solvane_base::flat::{self, Frame};
#[derive(Clone, Debug, Deserialize, engine_shelf::Keep)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Fitting {
    Cache {
        id: String,
        at: [f32; 3],
        name: String,
        yaw: f32,
        /// What it is kept in.
        look: ChestLook,
    },
    Mark {
        id: String,
        at: [f32; 3],
        label: String,
        name: String,
        /// It is worked, not read, and this is the way it faces.
        #[serde(default)]
        lever: Option<f32>,
        /// What one takes hold of. Only with `lever`.
        #[serde(default)]
        pull: Option<Pull>,
        /// What the writing is on, and the way that faces. Only without `lever`.
        #[serde(default)]
        on: Option<NoteOn>,
        #[serde(default)]
        yaw: Option<f32>,
    },
    Door {
        id: String,
        at: [f32; 3],
        yaw: f32,
        name: String,
        /// `key` (the default), `hand`, `boss` or `mimic`: see [`DoorOpens`].
        #[serde(default)]
        opens: Way,
        /// The mark that opens it, or the key that `boss` drops.
        #[serde(default)]
        key: Option<String>,
        /// Who drops its key, or whose fall opens it.
        #[serde(default)]
        boss: Option<String>,
        /// The only side it opens from. Left out: either.
        #[serde(default)]
        from: Option<DoorSide>,
        /// How often it has to be struck.
        #[serde(default)]
        blows: Option<u8>,
        /// The prompt, the refusal and the line for the party, in its own words.
        #[serde(default)]
        open: String,
        #[serde(default)]
        shut: String,
        #[serde(default)]
        says: String,
        #[serde(default)]
        look: DoorLook,
        /// The camp behind it that comes out at whoever opens it.
        #[serde(default)]
        rouses: Option<String>,
        /// The prompt for shutting it again. Left out: once open, it stays open.
        #[serde(default)]
        close: String,
        /// The bar that can lie across it. Only with `close`.
        #[serde(default)]
        bar: Option<DoorBar>,
        /// The camps whose people go through it and shut it behind them. Only with `close`.
        #[serde(default)]
        used_by: Vec<String>,
        /// Who has its `key` on them.
        #[serde(default)]
        carried_by: Vec<KeyCarrier>,
        /// The winch, lever or rope beside it. Only with `opens: hand`.
        #[serde(default)]
        handle: Option<DoorHandle>,
    },
    /// Something this place hides: see [`Secret`].
    Secret {
        id: String,
        /// For a wall: in the hidden passage, not far behind its mouth.
        at: [f32; 3],
        /// The way it faces: out of the hidden passage, into the room.
        yaw: f32,
        is: Hides,
        /// What gives it away. At least one thing.
        clues: Vec<Clue>,
        /// From how far ordinary cunning notices it (m).
        #[serde(default = "Hides::notices_m")]
        distance_m: f32,
        /// The prompt for whoever has noticed it.
        open: String,
        /// The line for the party when it opens.
        #[serde(default)]
        says: String,
        /// The prompt for shutting it again. Left out: once open, it stays open.
        #[serde(default)]
        close: String,
        /// The camps whose people know of it and go through it. Only with `close`.
        #[serde(default)]
        used_by: Vec<String>,
    },
    /// The ground blows on a beat: it hisses first, then harms whoever stands on it.
    Vent {
        id: String,
        at: [f32; 3],
        radius: f32,
        period: f32,
        /// To a player, a companion or a pet, every half second.
        damage: f32,
        refuge: [f32; 3],
        /// What comes out of it: `melt` (the default) or `steam`.
        #[serde(default)]
        of: VentOf,
        /// To an enemy who is in a fight, every half second. Left out: it spares them.
        #[serde(default)]
        foes: Option<f32>,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum VentOf {
    /// Fire out of cracks with melt in them.
    #[default]
    Melt,
    /// White steam out of an iron valve.
    Steam,
}

/// What treasure is kept in. Its name should fit: a purse lies in no strongbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, serde::Serialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum ChestLook {
    /// The iron-bound box with a round lid.
    Trunk,
    /// Boards that lean out, a flat lid and rope to carry it by.
    SeaChest,
    /// Stone, under a slab that is pushed off.
    Coffer,
    /// Riveted iron.
    Strongbox,
    /// A split and hollowed log, roped.
    Log,
    /// Nailed boards of pale wood.
    Crate,
    /// Bronze on feet, with a lid like a roof.
    Casket,
    /// A tied sack.
    Sack,
    /// A barrel on end.
    Cask,
    /// A glazed pot with a lid.
    Crock,
    /// A small painted tin box.
    Tin,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    #[default]
    Key,
    Hand,
    Boss,
    Mimic,
}

/// What a secret is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, engine_shelf::Keep)]
#[serde(rename_all = "snake_case")]
pub enum Hides {
    /// A wall across a passage that gives way to whoever leans on it.
    Wall,
}

impl Hides {
    fn notices_m() -> f32 {
        7.
    }
}

#[derive(Clone, Debug, Default, engine_shelf::Keep)]
pub struct Fittings {
    pub secrets: Vec<Secret>,
    pub fixtures: Vec<DelveFixture>,
    pub hazards: Vec<HazardZone>,
    pub drops: Vec<(String, String, String)>,
}

impl Fittings {
    pub(super) fn build(file: &WarrenFile) -> Result<Self, WarrenError> {
        let mut set = Self::default();
        let mut ids = std::collections::BTreeSet::new();
        for f in &file.fittings {
            let (id, at) = match f {
                Fitting::Cache { id, at, .. }
                | Fitting::Mark { id, at, .. }
                | Fitting::Door { id, at, .. }
                | Fitting::Secret { id, at, .. }
                | Fitting::Vent { id, at, .. } => (id, *at),
            };
            let invalid = || WarrenError(format!("{}: invalid fitting {id}", file.id));
            if id.is_empty() || !ids.insert(id) {
                return Err(invalid());
            }
            let (kind, yaw_deg, frame) = match f {
                Fitting::Cache { name, yaw, look, .. } => (
                    FixtureKind::Chest {
                        look: *look,
                        reward_id: format!("{id}_relic"),
                        reward_name: name.clone(),
                    },
                    *yaw,
                    None,
                ),
                Fitting::Mark { label, name, lever, pull, on, yaw, .. } => {
                    if lever.is_some() && (on.is_some() || yaw.is_some()) || lever.is_none() && pull.is_some() {
                        return Err(invalid());
                    }
                    let pull = pull.unwrap_or_default();
                    let mount = lever.map(|yaw_deg| LeverMount { yaw_deg, gap_m: 0., stand: true, pull });
                    let written = lever.is_none().then(|| on.unwrap_or_default());
                    let kind = FixtureKind::KeySource { label: label.clone(), key_name: name.clone(), lever: mount, written };
                    (kind, lever.or(*yaw).unwrap_or_default(), None)
                }
                Fitting::Door { yaw, .. } => (
                    FixtureKind::ProgressDoor(set.door(file, f, &mut ids).ok_or_else(invalid)?),
                    *yaw,
                    Some(DoorwayFrame::fitted(at, *yaw, 2.7, 3.2, 5., 5.)),
                ),
                Fitting::Secret { yaw, .. } => {
                    let (kind, secret) = hidden(f).ok_or_else(invalid)?;
                    set.secrets.push(secret);
                    (kind, *yaw, Some(DoorwayFrame::fitted(at, *yaw, 2.7, 3., 5., 5.).thin(FALSE_WALL_M)))
                }
                Fitting::Vent {
                    radius,
                    period,
                    damage,
                    refuge,
                    of,
                    foes,
                    ..
                } => {
                    if *radius <= 0. || *period < 3. || *damage <= 0. || foes.is_some_and(|f| f <= 0.) {
                        return Err(invalid());
                    }
                    set.hazards.push(HazardZone {
                        id: id.clone(),
                        site: file.id.clone(),
                        kind: match of {
                            VentOf::Melt => HazardKind::ThermalFissure,
                            VentOf::Steam => HazardKind::Steam,
                        },
                        room: 0,
                        center: at,
                        radius_m: *radius,
                        height_m: 2.6,
                        period_s: *period,
                        warn_frac: 0.25,
                        active_frac: 0.23,
                        damage_per_tick: *damage,
                        foes_per_tick: *foes,
                        escape_at: *refuge,
                    });
                    continue;
                }
            };
            set.fixtures.push(DelveFixture {
                id: id.clone(),
                at,
                yaw_deg,
                frame,
                kind,
                room: 0,
                link_id: None,
            });
        }
        Ok(set)
    }

    /// What door `f` asks for, with the key its boss drops. `None` for a door that says
    /// too little (its own words are not optional) or too much (blows on a lever's door).
    fn door<'a>(&mut self, file: &WarrenFile, f: &'a Fitting, ids: &mut std::collections::BTreeSet<&'a String>) -> Option<DoorSpec> {
        let Fitting::Door { id, at, name, opens, key, boss, from, blows, open, shut, says, look, rouses, close, bar, used_by, carried_by, handle, .. } = f else {
            return None;
        };
        let by_hand = matches!(opens, Way::Hand | Way::Mimic);
        let wants = [
            // (given, allowed, needed)
            (key.is_some(), *opens == Way::Key, *opens == Way::Key),
            (boss.is_some(), !by_hand, *opens == Way::Boss),
            (from.is_some(), by_hand, false),
            (blows.is_some(), *opens == Way::Hand, false),
            (!open.is_empty(), true, by_hand),
            (!shut.is_empty(), true, !by_hand || from.is_some() || handle.is_some()),
            (!carried_by.is_empty(), *opens == Way::Key && boss.is_none(), false),
            (!used_by.is_empty(), !close.is_empty(), false),
            (handle.is_some(), *opens == Way::Hand && blows.is_none() && from.is_none() && bar.is_none(), false),
        ];
        if wants.iter().any(|&(given, may, must)| given && !may || must && !given) || blows.is_some_and(|n| !(2..=5).contains(&n)) {
            return None;
        }
        if handle.as_ref().is_some_and(|h| flat::dist(h.at, *at) > DoorHandle::NEAR_M) {
            return None;
        }
        // Broken boards and a mimic's teeth do not shut again.
        let shuts = !close.is_empty();
        if shuts && (blows.is_some() || matches!(opens, Way::Boss | Way::Mimic))
            || bar.as_ref().is_some_and(|b| !shuts || b.outside.trim().is_empty() || !(2..=20).contains(&b.blows))
        {
            return None;
        }
        let opens = match (opens, key) {
            (Way::Key, Some(source)) => {
                if let Some(b) = boss {
                    if !ids.insert(source) || b.is_empty() {
                        return None;
                    }
                    self.drops.push((b.clone(), source.clone(), name.clone()));
                } else if !carried_by.is_empty() {
                    if !ids.insert(source) {
                        return None;
                    }
                } else if !file.fittings.iter().any(|q| matches!(q, Fitting::Mark { id, .. } if id == source)) {
                    return None;
                }
                DoorOpens::Key { source: source.clone(), name: name.clone() }
            }
            (Way::Hand, _) => DoorOpens::Hand { from: *from, blows: blows.unwrap_or(1) },
            (Way::Mimic, _) => DoorOpens::Mimic { from: *from },
            (Way::Boss, _) => {
                self.drops.push((boss.clone()?, id.clone(), name.clone()));
                DoorOpens::Boss
            }
            (Way::Key, None) => return None,
        };
        let open = if open.is_empty() { "Unlock door".into() } else { open.clone() };
        Some(DoorSpec {
            opens,
            open,
            shut: shut.clone(),
            says: says.clone(),
            look: *look,
            rouses: rouses.clone(),
            close: close.clone(),
            bar: bar.clone(),
            used_by: used_by.clone(),
            carried_by: carried_by.clone(),
            handle: handle.clone(),
        })
    }

    /// Stand the authored fittings on the carved floor under them: chests,
    /// key pedestals and the posts of levers. The file places them by hand
    /// in the open floor of a hall, so a lever keeps its place on its own
    /// post. A fitting with no floor under it is a mistake in the file.
    pub(super) fn mounted(mut self, warren: &Warren) -> Result<Self, WarrenError> {
        for fx in &mut self.fixtures {
            let id = &fx.id;
            let foot = match &mut fx.kind {
                FixtureKind::KeySource { .. } | FixtureKind::Chest { .. } => Some(&mut fx.at),
                FixtureKind::ProgressDoor(spec) => spec.handle.as_mut().map(|h| &mut h.at),
                _ => None,
            };
            if let Some(foot) = foot {
                let [x, y, z] = *foot;
                foot[1] = warren.dry_floor_below([x, y + 1.5, z], 4.).ok_or_else(|| {
                    WarrenError(format!(
                        "{}: no dry floor under {} at {:?}",
                        warren.id(),
                        id,
                        [x, y, z]
                    ))
                })?;
            }
        }
        for secret in &mut self.secrets {
            secret.at = at_mouth(warren, secret.at, secret.yaw_deg).ok_or_else(|| {
                WarrenError(format!("{}: the wall {} closes no passage that opens within {MOUTH_WITHIN_M} m before it (at {:?}, yaw {})", warren.id(), secret.id, secret.at, secret.yaw_deg))
            })?;
            let fx = self.fixtures.iter_mut().find(|fx| fx.id == secret.id).expect("made together");
            fx.at = secret.at;
        }
        for fx in &mut self.fixtures {
            let FixtureKind::ProgressDoor(door) = &fx.kind else { continue };
            let [wide, high] = across(warren, fx.at, fx.yaw_deg).ok_or_else(|| {
                WarrenError(format!("{}: the door {} does not stand across its passage (at {:?}, yaw {})", warren.id(), fx.id, fx.at, fx.yaw_deg))
            })?;
            fx.frame = Some(if door.look == DoorLook::Wall {
                DoorwayFrame::fitted(fx.at, fx.yaw_deg, 2.7, 3., wide.max(3.4), high.max(3.6)).thin(FALSE_WALL_M)
            } else {
                DoorwayFrame::fitted(fx.at, fx.yaw_deg, 2.7, 3.2, wide.max(5.), high.max(5.))
            });
        }
        Ok(self)
    }
}

/// The fixture and the clues of a fitting of kind `secret`. `None` where it says too little.
fn hidden(f: &Fitting) -> Option<(FixtureKind, Secret)> {
    let Fitting::Secret { id, at, yaw, is: Hides::Wall, clues, distance_m, open, says, close, used_by } = f else {
        return None;
    };
    let mut kinds = clues.clone();
    kinds.sort_unstable();
    kinds.dedup();
    let plain = !clues.is_empty() && kinds.len() == clues.len() && *distance_m > 0. && !open.trim().is_empty();
    if !plain || close.is_empty() && !used_by.is_empty() {
        return None;
    }
    let door = DoorSpec {
        opens: DoorOpens::Hand { from: None, blows: 1 },
        open: open.clone(),
        says: says.clone(),
        look: DoorLook::Wall,
        close: close.clone(),
        used_by: used_by.clone(),
        ..DoorSpec::keyed(String::new(), String::new())
    };
    let secret = Secret { id: id.clone(), at: *at, yaw_deg: *yaw, distance_m: *distance_m, clues: clues.clone() };
    Some((FixtureKind::ProgressDoor(door), secret))
}

/// Where the false wall of a passage stands so that its face ends with the walls of the room: from
/// `at` in the passage the way `yaw_deg` looks, a little behind where the passage opens out.
fn at_mouth(warren: &Warren, at: [f32; 3], yaw_deg: f32) -> Option<[f32; 3]> {
    const STEP_M: f32 = 0.1;
    /// So much wider (m, both sides together) is a room than the passage into it.
    const WIDER_M: f32 = 1.2;
    let frame = Frame::new(at, yaw_deg);
    let there = |z: f32| at_height(frame, [0., z], at[1]);
    let wide = |z: f32| across(warren, there(z), yaw_deg).map(|[w, _]| w);
    let passage = wide(0.)?;
    let mouth = (1..).map(|i| i as f32 * STEP_M).take_while(|z| *z <= MOUTH_WITHIN_M).find(|&z| wide(z).is_none_or(|w| w > passage + WIDER_M))?;
    let [x, y, z] = there(mouth - SET_BACK_M - FALSE_WALL_M * 0.5);
    Some([x, warren.dry_floor_below([x, y + 1.5, z], 4.)?, z])
}

/// How far the carved air reaches to either side of a door's middle, at most: one that
/// finds more stands along its passage, not across it, and closes nothing.
const HALF_PASSAGE_M: f32 = 8.;

/// How wide and high the passage is that the door at `at` stands in, both measured from its
/// middle, in the plane of its leaves. `None` where that is no passage.
fn across(warren: &Warren, at: [f32; 3], yaw_deg: f32) -> Option<[f32; 2]> {
    const STEP_M: f32 = 0.25;
    let frame = Frame::new(at, yaw_deg);
    let air = |x: f32, y: f32| warren.open(at_height(frame, [x, 0.], at[1] + y)) > 0.;
    let far = |y: f32, side: f32| (1..).map(|i| i as f32 * STEP_M).find(|x| *x > HALF_PASSAGE_M || !air(x * side, y));
    let mut half = 0_f32;
    for y in [0.6, 1.4, 2.4, 3.6] {
        if !air(0., y) {
            // Under a low roof only the lower ones count.
            if y < 2. {
                return None;
            }
            break;
        }
        half = half.max(far(y, -1.)?).max(far(y, 1.)?);
    }
    let high = (4..).map(|i| i as f32 * STEP_M).find(|y| !air(0., *y) || *y > 30.)?;
    (half <= HALF_PASSAGE_M).then_some([half * 2., high])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hall with a passage off it that leads to a small chamber, and a false wall in the passage.
    fn place(secret: serde_json::Value) -> Result<Warren, WarrenError> {
        let file: WarrenFile = serde_json::from_value(serde_json::json!({
            "id": "p", "name": "P", "place": "p", "seed": 7,
            "site": {
                "gorge": { "from": [0, 0, -100], "to": [0, 0, -60], "width_m": [10, 20], "wall_steep": 2.5 },
                "yard": { "at": [0, 0, -60], "radius_m": 15, "wall_steep": 2.5 }
            },
            "pieces": [
                { "id": "hall", "kind": "chamber", "at": [0, 0, 0], "size": [12, 7, 12], "pillars": [] },
                { "id": "way", "kind": "tunnel", "points": [[0, 0, 8], [0, 0, 26]], "width_m": 3.4, "height_m": 3.6 },
                { "id": "store", "kind": "chamber", "at": [0, 0, 30], "size": [6, 5, 6], "pillars": [] }
            ],
            "fittings": [secret]
        }))
        .unwrap();
        Warren::new(file)
    }

    fn wall(z: f32, yaw: f32) -> serde_json::Value {
        serde_json::json!({
            "kind": "secret", "is": "wall", "id": "false_wall", "at": [0, 0, z], "yaw": yaw,
            "clues": ["footprints", "scratches"], "open": "Lean on the wall", "says": "It turns."
        })
    }

    #[test]
    fn a_false_wall_stands_where_its_passage_opens_into_the_room() {
        let w = place(wall(14., 180.)).unwrap();
        let secret = &w.fittings.secrets[0];
        let [x, y, z] = secret.at;
        assert!(x.abs() < 0.01 && y.abs() < 0.4 && (10. ..13.).contains(&z), "{:?}", secret.at);
        // Rock on both sides of it, the room before it.
        assert!(w.open([2.6, 1.4, z]) < 0., "beside it");
        assert!(w.open([2.6, 1.4, z - 1.5]) > 0., "before it");
        let door = w.fittings.fixtures.iter().find(|f| f.id == "false_wall").unwrap();
        assert_eq!(door.at, secret.at);
        assert!(door.frame.is_some());
    }

    /// Set deep in a passage, or across no passage at all, it would hide nothing.
    #[test]
    fn a_false_wall_far_from_any_room_is_refused() {
        assert!(place(wall(19., 180.)).is_err());
        assert!(place(wall(0., 180.)).is_err());
    }
}
