//! Optional machinery in hand-routed excavations. Compile the same parts as a
//! generated delve so server rules, click targets and solid jambs agree.
use super::delves::at_height;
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
    Vent {
        id: String,
        at: [f32; 3],
        radius: f32,
        period: f32,
        damage: f32,
        refuge: [f32; 3],
    },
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

#[derive(Clone, Debug, Default, engine_shelf::Keep)]
pub struct Fittings {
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
                Fitting::Vent {
                    radius,
                    period,
                    damage,
                    refuge,
                    ..
                } => {
                    if *radius <= 0. || *period < 3. || *damage <= 0. {
                        return Err(invalid());
                    }
                    set.hazards.push(HazardZone {
                        id: id.clone(),
                        site: file.id.clone(),
                        kind: HazardKind::ThermalFissure,
                        room: 0,
                        center: at,
                        radius_m: *radius,
                        height_m: 2.6,
                        period_s: *period,
                        warn_frac: 0.25,
                        active_frac: 0.23,
                        damage_per_tick: *damage,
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
        for fx in self.fixtures.iter_mut().filter(|fx| matches!(fx.kind, FixtureKind::ProgressDoor(_))) {
            let [wide, high] = across(warren, fx.at, fx.yaw_deg).ok_or_else(|| {
                WarrenError(format!("{}: the door {} does not stand across its passage (at {:?}, yaw {})", warren.id(), fx.id, fx.at, fx.yaw_deg))
            })?;
            fx.frame = Some(DoorwayFrame::fitted(fx.at, fx.yaw_deg, 2.7, 3.2, wide.max(5.), high.max(5.)));
        }
        Ok(self)
    }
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
